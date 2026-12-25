//! Everything the interface may ask. Commands check the input, call `phu-core` and return its
//! answer; they hold no rules of their own.

pub mod apps;
pub mod info;
pub mod jobs;
pub mod plans;
pub mod removals;
pub mod settings;
pub mod startup;
pub mod system;
pub mod updates;
