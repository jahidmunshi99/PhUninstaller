//! Makes plans and keeps the newest one, so that the interface needs only ids.

use std::collections::{HashMap, HashSet};
use std::num::NonZero;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use super::{About, ItemId, ItemKind, ItemSize, Plan, PlanId, builder};
use crate::error::{EngineError, ErrorCode};
use crate::features::apps::{Apps, Everything};
use crate::features::found::KeptFound;
use crate::jobs::JobContext;
use crate::measure::measure;
use crate::model::app::{App, AppId};
use crate::model::size::Size;
use crate::model::target::Target;
use crate::platform::Platform;

/// More threads do not help, because each one waits for another program or for the disk.
const MAX_THREADS: usize = 4;
/// After this time the user should look again before anything is removed.
pub(crate) const VALID: Duration = Duration::from_secs(15 * 60);

/// Makes plans.
pub struct Plans {
    platform: Arc<dyn Platform>,
    apps: Arc<Apps>,
    newest: Mutex<Option<Kept>>,
    /// The newest scan of each kind.
    found: Mutex<HashMap<About, KeptFound>>,
}

/// A plan and what is needed to carry it out.
#[derive(Debug, Clone)]
pub struct Kept {
    /// The plan as the user sees it.
    pub plan: Plan,
    /// The app as it was then. After its own uninstaller ran it is in no list any more.
    /// `None` for a choice from a scan.
    pub app: Option<App>,
    /// If the scan also asked for folders with an unknown owner.
    pub is_expert: bool,
    /// All apps of that moment. An app that is new since then could own an item.
    pub known: HashSet<AppId>,
    /// The sizes that were measured.
    pub sizes: HashMap<ItemId, Size>,
    /// When the user got it.
    pub made: Instant,
}

impl Plans {
    /// Uses the given system and its apps.
    pub fn new(platform: Arc<dyn Platform>, apps: Arc<Apps>) -> Self {
        Self {
            platform,
            apps,
            newest: Mutex::default(),
            found: Mutex::default(),
        }
    }

    /// Finds everything that belongs to an app. The list of apps is read again, because an app
    /// that was installed a moment ago can share a folder with it.
    ///
    /// # Errors
    ///
    /// `AppNotFound` if the app is gone, `AppsUnreadable` if no list could be read, `PlacesUnknown`
    /// if the system does not name its folders.
    pub fn create(&self, id: &AppId) -> Result<Plan, EngineError> {
        let all = self.everything()?;
        let app = all
            .apps
            .iter()
            .find(|app| app.id == *id)
            .ok_or_else(|| EngineError::new(ErrorCode::AppNotFound, id.as_str()))?;
        let plan = builder::build(self.platform.as_ref(), app, &all)?;
        self.keep(Kept {
            plan: plan.clone(),
            app: Some(app.clone()),
            is_expert: false,
            known: ids(&all),
            sizes: HashMap::new(),
            made: Instant::now(),
        });
        Ok(plan)
    }

    /// Reads all apps again, with their publishers.
    ///
    /// # Errors
    ///
    /// `AppsUnreadable` if no list could be read.
    pub fn everything(&self) -> Result<Everything, EngineError> {
        let mut all = self.apps.everything()?;
        self.fill_publishers(&mut all.apps);
        Ok(all)
    }

    /// The apps that the plans are about.
    pub(crate) fn apps(&self) -> &Apps {
        &self.apps
    }

    /// Makes this the newest plan.
    pub(crate) fn keep(&self, kept: Kept) {
        *self.lock() = Some(kept);
    }

    /// Remembers a scan.
    pub(crate) fn keep_found(&self, about: About, found: KeptFound) {
        self.lock_found().insert(about, found);
    }

    /// Remembers the size of something in the newest scan.
    pub(crate) fn keep_size(&self, about: About, id: &ItemId, size: Size) {
        if let Some(kept) = self.lock_found().get_mut(&about) {
            kept.sizes.insert(id.clone(), size);
        }
    }

    /// The newest scan.
    pub(crate) fn found(&self, about: About) -> Option<KeptFound> {
        self.lock_found().get(&about).cloned()
    }

    fn lock_found(&self) -> MutexGuard<'_, HashMap<About, KeptFound>> {
        self.found.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Looks at a plan that is about to be carried out.
    ///
    /// # Errors
    ///
    /// `PlanNotFound` if there is a newer one or it was used, `PlanExpired` if it is too old,
    /// `ItemNotFound` if an item is not in it.
    pub(crate) fn peek(&self, id: &PlanId, items: &[ItemId]) -> Result<Kept, EngineError> {
        let kept = self.find(id)?;
        if kept.made.elapsed() > VALID {
            return Err(EngineError::new(ErrorCode::PlanExpired, "too old"));
        }
        let is_known = |id: &ItemId| kept.plan.items.iter().any(|item| item.id == *id);
        match items.iter().find(|id| !is_known(id)) {
            Some(id) => Err(EngineError::new(
                ErrorCode::ItemNotFound,
                id.uuid().to_string(),
            )),
            None => Ok(kept),
        }
    }

    /// Takes a plan away, because it can be used only once.
    ///
    /// # Errors
    ///
    /// `PlanNotFound` if somebody else was faster.
    pub(crate) fn take(&self, id: &PlanId) -> Result<Kept, EngineError> {
        self.lock()
            .take_if(|kept| kept.plan.id == *id)
            .ok_or_else(not_found)
    }

    fn find(&self, id: &PlanId) -> Result<Kept, EngineError> {
        self.lock()
            .clone()
            .filter(|kept| kept.plan.id == *id)
            .ok_or_else(not_found)
    }

    /// Measures every file and folder of a plan and sends the sizes to the job.
    ///
    /// # Errors
    ///
    /// `PlanNotFound` if there is a newer plan.
    pub fn measure(&self, id: &PlanId, job: &JobContext) -> Result<(), EngineError> {
        let Kept { plan, sizes, .. } = self.find(id)?;
        for item in &plan.items {
            let size = match &item.target {
                Target::File(_) if sizes.contains_key(&item.id) => sizes[&item.id],
                Target::File(path) => match measure(path, || job.is_cancelled()) {
                    Some(size) => size,
                    None => return Ok(()),
                },
                Target::RegistryKey(_) => continue,
            };
            debug_assert_eq!(item.kind, ItemKind::File);
            if let Some(kept) = self.lock().as_mut().filter(|kept| kept.plan.id == *id) {
                kept.sizes.insert(item.id.clone(), size);
            }
            let row = ItemSize {
                id: item.id.clone(),
                size,
            };
            // Ids and numbers always become JSON.
            job.partial(vec![serde_json::to_value(row).unwrap_or_default()]);
        }
        Ok(())
    }

    /// The size of one item, for the command line.
    pub fn size(&self, target: &Target) -> Size {
        match target {
            Target::File(path) => measure(path, || false).unwrap_or(Size::Unknown),
            Target::RegistryKey(_) => Size::Unknown,
        }
    }

    /// On macOS only the signature names the publisher, and that takes a moment for each app.
    fn fill_publishers(&self, apps: &mut [App]) {
        let threads = thread::available_parallelism()
            .map_or(1, NonZero::get)
            .min(MAX_THREADS);
        let missing: Vec<Mutex<&mut App>> = apps
            .iter_mut()
            .filter(|app| app.publisher.is_none())
            .map(Mutex::new)
            .collect();
        let next = AtomicUsize::new(0);
        thread::scope(|scope| {
            for _ in 0..threads {
                scope.spawn(|| {
                    while let Some(app) = missing.get(next.fetch_add(1, Ordering::Relaxed)) {
                        let mut app = app.lock().unwrap_or_else(PoisonError::into_inner);
                        app.publisher = self.platform.publisher(&app);
                    }
                });
            }
        });
    }

    fn lock(&self) -> MutexGuard<'_, Option<Kept>> {
        self.newest.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The ids of all apps, also of those that are not shown.
pub(crate) fn ids(all: &Everything) -> HashSet<AppId> {
    let apps = all.apps.iter().chain(&all.hidden);
    apps.map(|app| app.id.clone()).collect()
}

fn not_found() -> EngineError {
    EngineError::new(ErrorCode::PlanNotFound, "there is a newer plan")
}
