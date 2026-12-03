//! App installation status, active job progress, and installed bundle metadata.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstalledInfo {
    /// Detected semantic version from `Contents/Info.plist`.
    pub version: String,
    /// Full path to the `.app` bundle (e.g., `/Applications/MacMouse.app`).
    pub path: String,
    /// Actual `CFBundleIdentifier` read from `Info.plist`.
    pub bundle_id: String,
    /// Whether the app process is currently running.
    pub is_running: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AppStatus {
    NotInstalled,
    Installed,
    UpdateAvailable,
    Working,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobPhase {
    Preparing,
    Downloading,
    Verifying,
    Mounting,
    Installing,
    Removing,
    Done,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JobProgress {
    pub app_id: String,
    pub phase: JobPhase,
    /// `0.0..=1.0`, or `None` when indeterminate.
    pub fraction: Option<f32>,
    pub message: String,
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
}
