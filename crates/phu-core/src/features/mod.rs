//! The list of features. Each one gets its own module here when it is built.

pub mod apps;
pub mod cleanup;
pub mod extensions;
pub mod finder;
pub mod found;
pub mod leftovers;
pub mod startup;

use serde::{Deserialize, Serialize};

/// The name of a feature. The interface uses the same names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FeatureId {
    /// Installed apps.
    Apps,
    /// Files of apps that are gone.
    Leftovers,
    /// Caches, logs and build output.
    Cleanup,
    /// Programs that start with the computer.
    Startup,
    /// Browser extensions, old installers, plug-ins.
    Extensions,
    /// Newer versions of installed apps.
    Updates,
    /// What was removed, and putting it back.
    History,
}

/// How far a feature is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Stage {
    /// Finished and tested.
    Stable,
    /// Works, but the interface marks it as new.
    Preview,
    /// Planned. The engine refuses to start it.
    Off,
}

/// One entry of the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Feature {
    /// Its name.
    pub id: FeatureId,
    /// How far it is.
    pub stage: Stage,
}

/// Every feature, in the order of the side bar.
pub const FEATURES: [Feature; 7] = [
    // Preview until it was tried on many real computers.
    Feature {
        id: FeatureId::Apps,
        stage: Stage::Preview,
    },
    Feature {
        id: FeatureId::Leftovers,
        stage: Stage::Preview,
    },
    Feature {
        id: FeatureId::Cleanup,
        stage: Stage::Preview,
    },
    Feature {
        id: FeatureId::Startup,
        stage: Stage::Preview,
    },
    Feature {
        id: FeatureId::Extensions,
        stage: Stage::Preview,
    },
    planned(FeatureId::Updates),
    Feature {
        id: FeatureId::History,
        stage: Stage::Preview,
    },
];

const fn planned(id: FeatureId) -> Feature {
    Feature {
        id,
        stage: Stage::Off,
    }
}
