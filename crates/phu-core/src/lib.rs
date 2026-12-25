//! The engine of PhUninstaller. It has no code for one operating system and starts no programs;
//! `phu-platform` does that. See `docs/04-ARCHITECTURE.md`.

pub mod actions;
pub mod elevated;
pub mod error;
pub mod execute;
pub mod features;
pub mod jobs;
pub mod journal;
pub mod matching;
pub mod measure;
pub mod model;
pub mod plan;
pub mod platform;
pub mod safety;
pub mod settings;
