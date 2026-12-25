//! Sizes that say how sure they are.

use serde::{Deserialize, Serialize};

/// A size on the disk. "Could not be read" is never shown as zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Size {
    /// Everything was counted.
    Known {
        /// The bytes.
        bytes: u64,
    },
    /// About right: a part could not be read, or the number comes from the app's own installer.
    Partial {
        /// The bytes that are known.
        bytes: u64,
    },
    /// Nothing could be read.
    Unknown,
}
