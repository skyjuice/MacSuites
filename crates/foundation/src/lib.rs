//! Shared native macOS Liquid Glass foundation for the MacSuites ecosystem.
//!
//! Every MacSuites app (`MacMouse`, `MacKeys`, `MacTunes`, `MacSweep`, `MacBar`, `MacFiles`, and the
//! `MacSuites` Launcher itself) can depend on this crate to share:
//! - Unified Liquid / Frosted Glass window chrome (`window`)
//! - Shared theme tokens & appearance state (`theme`)
//! - Crash-safe atomic JSON settings persistence (`storage`)
//! - Single-instance Unix socket wake-on-relaunch (`single_instance`)
//! - `SMAppService` + LaunchAgent login-item management (`autostart`)
//! - Retina @2x monochrome template menu-bar icon rasterizer (`tray`)

pub mod autostart;
pub mod single_instance;
pub mod storage;
pub mod theme;
pub mod tray;
pub mod window;

pub use autostart::LoginItemConfig;
pub use storage::JsonStore;
pub use theme::{AppearanceMode, GlassTheme, SurfaceStyle};
