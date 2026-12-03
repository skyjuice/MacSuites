//! Pure, platform-agnostic domain logic for MacSuites Launcher:
//! - App catalog (`catalog`)
//! - Lenient SemVer parsing & comparison (`version`)
//! - GitHub Release parsing, `SHA256SUMS.txt` parsing & macOS asset selection (`release`)
//! - App status & job progress types (`status`)
//! - Announcements & foundation notices (`notices`)

pub mod catalog;
pub mod notices;
pub mod release;
pub mod status;
pub mod version;

pub use catalog::{AppCategory, SuiteApp, SUITE_APPS};
pub use notices::{default_announcements, Notice};
pub use release::{
    parse_sha256sums, select_macos_asset, CpuArch, PackageKind, ReleaseAsset, ReleaseInfo,
    SelectedAsset,
};
pub use status::{AppStatus, InstalledInfo, JobPhase, JobProgress};
pub use version::{is_newer, parse_version};
