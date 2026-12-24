//! Makes plans and keeps the newest one, so that the interface needs only ids.

use std::num::NonZero;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;

use super::{ItemKind, ItemSize, Plan, PlanId, builder};
use crate::error::{EngineError, ErrorCode};
use crate::features::apps::Apps;
use crate::jobs::JobContext;
use crate::measure::measure;
use crate::model::app::{App, AppId};
use crate::model::size::Size;
use crate::model::target::Target;
use crate::platform::Platform;

/// More threads do not help, because each one waits for another program or for the disk.
const MAX_THREADS: usize = 4;

/// Makes plans.
pub struct Plans {
    platform: Arc<dyn Platform>,
    apps: Arc<Apps>,
    newest: Mutex<Option<Plan>>,
}

impl Plans {
    /// Uses the given system and its apps.
    pub fn new(platform: Arc<dyn Platform>, apps: Arc<Apps>) -> Self {
        Self {
            platform,
            apps,
            newest: Mutex::default(),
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
        let mut all = self.apps.everything()?;
        self.fill_publishers(&mut all.apps);
        let app = all
            .apps
            .iter()
            .find(|app| app.id == *id)
            .ok_or_else(|| EngineError::new(ErrorCode::AppNotFound, id.as_str()))?;
        let plan = builder::build(self.platform.as_ref(), app, &all)?;
        *self.lock() = Some(plan.clone());
        Ok(plan)
    }

    /// Measures every file and folder of a plan and sends the sizes to the job.
    ///
    /// # Errors
    ///
    /// `PlanNotFound` if there is a newer plan.
    pub fn measure(&self, id: &PlanId, job: &JobContext) -> Result<(), EngineError> {
        let plan = self
            .lock()
            .clone()
            .filter(|plan| plan.id == *id)
            .ok_or_else(|| EngineError::new(ErrorCode::PlanNotFound, "there is a newer plan"))?;
        for item in &plan.items {
            let size = match &item.target {
                Target::File(path) => match measure(path, || job.is_cancelled()) {
                    Some(size) => size,
                    None => return Ok(()),
                },
                Target::RegistryKey(_) => continue,
            };
            debug_assert_eq!(item.kind, ItemKind::File);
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

    fn lock(&self) -> MutexGuard<'_, Option<Plan>> {
        self.newest.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
