//! Runs the scans that need no chosen app, keeps what they found, and turns a choice into a plan.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use serde::Serialize;

use super::FeatureId;
use super::extensions::{self, BrowserProfile};
use super::found::{Found, Group, GroupKind, KeptFound};
use super::{cleanup, leftovers};
use crate::error::{EngineError, ErrorCode};
use crate::features::apps::Everything;
use crate::jobs::JobContext;
use crate::journal::{Journals, State};
use crate::measure::measure;
use crate::model::size::Size;
use crate::model::target::Target;
use crate::plan::store::{Kept, Plans, VALID, ids};
use crate::plan::{About, Item, ItemId, Plan, PlanId};
use crate::platform::Platform;

/// What a scan sends to the interface.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum FoundRow {
    /// A group with its items.
    Group(Group),
    /// What else there is to say about the scan.
    #[serde(rename_all = "camelCase")]
    Summary {
        /// Apps that must be closed before their caches can be cleared.
        open_apps: Vec<String>,
        /// False if the system could not name apps in unusual places.
        is_certain: bool,
        /// Places that could not be read, as text.
        unreadable: Vec<String>,
    },
    /// The extensions of one profile of a browser.
    Browser(BrowserProfile),
    /// The size of the bin of the system.
    Bin {
        /// Its size.
        size: Size,
    },
    /// The size of an item that was sent before.
    Size {
        /// The item.
        id: ItemId,
        /// Its size.
        size: Size,
    },
}

/// Finds things to remove that belong to no chosen app.
pub struct Finder {
    platform: Arc<dyn Platform>,
    plans: Arc<Plans>,
    journals: Journals,
}

impl Finder {
    /// Uses the given system and the history in `journals`.
    pub(crate) fn new(platform: Arc<dyn Platform>, plans: Arc<Plans>, journals: Journals) -> Self {
        Self {
            platform,
            plans,
            journals,
        }
    }

    /// Scans, sends what it finds, and measures it. Nothing is changed.
    ///
    /// # Errors
    ///
    /// `FeatureUnavailable` for a feature that finds nothing to remove, and the errors of the
    /// feature.
    pub fn scan(
        &self,
        feature: FeatureId,
        is_expert: bool,
        job: &JobContext,
    ) -> Result<(), EngineError> {
        let about = about(feature)?;
        let all = self.plans.everything()?;
        let found = self.find(about, is_expert, &all, &|count| {
            if count % 50 == 0 {
                job.progress(count);
            }
            !job.is_cancelled()
        })?;
        if job.is_cancelled() {
            return Ok(());
        }
        self.plans.keep_found(
            about,
            KeptFound {
                found: found.clone(),
                sizes: HashMap::new(),
                is_expert,
                made: Instant::now(),
            },
        );
        for group in &found.groups {
            send(job, &FoundRow::Group(group.clone()));
        }
        let mut unreadable = found.unreadable.clone();
        if about == About::Extensions {
            let browsers = self.platform.browser_extensions();
            unreadable.extend(browsers.unreadable);
            for profile in browsers.profiles {
                send(job, &FoundRow::Browser(profile));
            }
        }
        send(
            job,
            &FoundRow::Summary {
                open_apps: found.open_apps.clone(),
                is_certain: found.is_certain,
                unreadable,
            },
        );
        self.platform.work_in_background();
        for item in found.items() {
            let Target::File(path) = &item.target else {
                continue;
            };
            let Some(size) = measure(path, || job.is_cancelled()) else {
                return Ok(());
            };
            self.plans.keep_size(about, &item.id, size);
            let id = item.id.clone();
            send(job, &FoundRow::Size { id, size });
        }
        if about == About::Cleanup {
            let size = self.platform.bin_size();
            send(job, &FoundRow::Bin { size });
        }
        Ok(())
    }

    /// Looks again. Also used right before a removal.
    pub(crate) fn find(
        &self,
        about: About,
        is_expert: bool,
        all: &Everything,
        checked: &dyn Fn(u64) -> bool,
    ) -> Result<Found, EngineError> {
        if about == About::Cleanup {
            return cleanup::find(self.platform.as_ref(), all, checked);
        }
        if about == About::Extensions {
            return extensions::find(self.platform.as_ref(), all, checked);
        }
        let removed: Vec<_> = self
            .journals
            .all()?
            .0
            .into_iter()
            .filter(|removal| {
                removal.uninstaller_ran
                    || removal
                        .records
                        .iter()
                        .any(|it| matches!(it.state, State::Moved(_) | State::Purged))
            })
            .filter_map(|removal| Some((removal.app?, removal.time)))
            .collect();
        leftovers::find(self.platform.as_ref(), all, &removed, is_expert, checked)
    }

    /// Makes a plan of the items that the user chose in the newest scan.
    ///
    /// # Errors
    ///
    /// `PlanExpired` if there is no scan or it is too old, `ItemNotFound` if an item is not in it,
    /// `OnlyOne` if there is an item with an unknown owner and another one.
    pub fn choose(&self, feature: FeatureId, wanted: &[ItemId]) -> Result<Plan, EngineError> {
        let about = about(feature)?;
        let kept = self
            .plans
            .found(about)
            .filter(|kept| kept.made.elapsed() <= VALID)
            .ok_or_else(|| EngineError::new(ErrorCode::PlanExpired, "scan again"))?;
        let mut items: Vec<Item> = Vec::new();
        let mut names: Vec<&str> = Vec::new();
        let mut has_unknown = false;
        let mut sizes = HashMap::new();
        for group in &kept.found.groups {
            for item in group.items.iter().filter(|it| wanted.contains(&it.id)) {
                has_unknown |= group.kind == GroupKind::Unknown;
                let name = match &group.kind {
                    GroupKind::Removed { name, .. }
                    | GroupKind::BrokenEntry { name }
                    | GroupKind::MissingProgram { name }
                    | GroupKind::NoApp { name } => name,
                    GroupKind::Unknown => &item.name,
                    GroupKind::Cleanup { .. } => "",
                };
                if !names.contains(&name) {
                    names.push(name);
                }
                let id = ItemId::new();
                if let Some(size) = kept.sizes.get(&item.id) {
                    sizes.insert(id.clone(), *size);
                }
                items.push(Item {
                    id,
                    // Not a guess of the engine: the user has just chosen it.
                    is_ticked: true,
                    ..item.clone()
                });
            }
        }
        if items.is_empty() || items.len() != wanted.len() {
            return Err(EngineError::new(ErrorCode::ItemNotFound, "not in the scan"));
        }
        if has_unknown && items.len() > 1 {
            return Err(EngineError::new(
                ErrorCode::OnlyOne,
                "an item with an unknown owner goes alone",
            ));
        }
        let app_name = match names[..] {
            [name] => name.to_owned(),
            _ => String::new(),
        };
        let plan = Plan {
            id: PlanId::new(),
            about,
            app_id: None,
            app_name,
            uninstaller: None,
            items,
            is_list_complete: true,
            unreadable: Vec::new(),
            refused: 0,
        };
        self.plans.keep(Kept {
            plan: plan.clone(),
            app: None,
            is_expert: kept.is_expert,
            known: ids(&self.plans.everything()?),
            sizes,
            made: Instant::now(),
        });
        Ok(plan)
    }
}

fn about(feature: FeatureId) -> Result<About, EngineError> {
    match feature {
        FeatureId::Leftovers => Ok(About::Leftovers),
        FeatureId::Cleanup => Ok(About::Cleanup),
        FeatureId::Extensions => Ok(About::Extensions),
        _ => Err(EngineError::new(
            ErrorCode::FeatureUnavailable,
            format!("{feature:?} finds nothing"),
        )),
    }
}

fn send(job: &JobContext, row: &FoundRow) {
    // Ids, texts and numbers always become JSON.
    job.row(serde_json::to_value(row).unwrap_or_default());
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::features::extensions::{Browser, BrowserExtension};
    use crate::features::found::Category;
    use crate::matching::rules::Evidence;
    use crate::plan::ItemKind;

    #[test]
    fn what_the_interface_gets_has_the_agreed_form() {
        let item = |name: &str, place: &str, reason: Evidence, needs_admin| Item {
            id: ItemId::new(),
            name: name.into(),
            place: place.into(),
            kind: ItemKind::File,
            confidence: reason.confidence(),
            reason,
            shared_with: Vec::new(),
            holds_data: false,
            is_ticked: false,
            needs_admin,
            target: Target::File(place.into()),
            file_id: None,
        };
        let group = |kind, items| FoundRow::Group(Group { kind, items });
        let name = |text: &str| text.to_owned();
        let category = Category::AppCaches;
        let mut sent = json!([
            group(
                GroupKind::Removed {
                    name: name("Harbor Notes"),
                    date: name("2026-12-24T14:30:00Z")
                },
                vec![item(
                    "Harbor Notes",
                    r"C:\ProgramData\Harbor Notes",
                    Evidence::SameName,
                    true
                )]
            ),
            group(
                GroupKind::BrokenEntry {
                    name: name("Old Player")
                },
                Vec::new()
            ),
            group(
                GroupKind::MissingProgram {
                    name: name("Old Editor")
                },
                vec![item(
                    "Old Editor.lnk",
                    r"C:\Old Editor.lnk",
                    Evidence::MissingProgram(name(r"C:\Program Files\Old Editor\editor.exe")),
                    false
                )]
            ),
            group(
                GroupKind::NoApp {
                    name: name("com.maple.editor")
                },
                Vec::new()
            ),
            group(
                GroupKind::Unknown,
                vec![item(
                    "Zebra",
                    r"C:\ProgramData\Zebra",
                    Evidence::NoOwner,
                    true
                )]
            ),
            group(
                GroupKind::Cleanup { category },
                vec![item(
                    "Cache",
                    r"C:\Users\Sam\Cache",
                    Evidence::Cleanup(category),
                    false
                )]
            ),
            group(
                GroupKind::Cleanup {
                    category: Category::Installers
                },
                vec![item(
                    "Maple Setup.exe",
                    r"C:\Users\Sam\Downloads\Maple Setup.exe",
                    Evidence::AddOn(Category::Installers),
                    false
                )]
            ),
            FoundRow::Browser(BrowserProfile {
                browser: Browser::Firefox,
                profile: name("Work"),
                extensions: vec![
                    BrowserExtension {
                        name: name("Maple Tabs"),
                        version: Some(name("2.1")),
                        is_on: Some(false),
                    },
                    BrowserExtension {
                        name: name("Harbor Notes"),
                        version: None,
                        is_on: None,
                    },
                ],
            }),
            FoundRow::Summary {
                open_apps: vec![name("Tidal Chat")],
                is_certain: false,
                unreadable: vec![name(r"C:\ProgramData")]
            },
            FoundRow::Bin {
                size: Size::Known { bytes: 2048 }
            },
            FoundRow::Size {
                id: ItemId::new(),
                size: Size::Unknown
            },
        ]);
        // The ids are new every time.
        let same = json!("00000000-0000-0000-0000-000000000000");
        for row in sent.as_array_mut().unwrap() {
            for item in row
                .get_mut("items")
                .and_then(Value::as_array_mut)
                .into_iter()
                .flatten()
            {
                item["id"] = same.clone();
            }
            if row["type"] == "size" {
                row["id"] = same.clone();
            }
        }
        let file = include_str!("../../../../tests/ipc/found-rows.json");
        assert_eq!(sent, serde_json::from_str::<Value>(file).unwrap());
    }
}
