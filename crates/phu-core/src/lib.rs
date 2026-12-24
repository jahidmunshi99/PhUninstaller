//! The engine of PhUninstaller. It has no code for one operating system and starts no programs;
//! `phu-platform` does that. See `docs/04-ARCHITECTURE.md`.

pub mod error;
pub mod features;
pub mod jobs;
pub mod measure;
pub mod model;
pub mod platform;
pub mod settings;
