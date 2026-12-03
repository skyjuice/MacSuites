//! Native macOS backend for MacSuites Launcher.

pub mod actions;
pub mod detect;
pub mod engine;
pub mod github;
pub mod install;

pub use engine::{
    AppSnapshot, InstallScope, LauncherEngine, LauncherSettings, ReleaseSnapshot, UiSnapshot,
};
