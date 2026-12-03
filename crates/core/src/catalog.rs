//! The MacSuites application catalog.

use serde::{Deserialize, Serialize};

pub const GITHUB_OWNER: &str = "skyjuice";
pub const LAUNCHER_ID: &str = "macsuites";
pub const LAUNCHER_REPO: &str = "skyjuice/MacSuites";
pub const LAUNCHER_BUNDLE_ID: &str = "com.macsuites.launcher";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AppCategory {
    Input,
    Audio,
    Productivity,
    System,
}

impl AppCategory {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Input => "Input",
            Self::Audio => "Audio",
            Self::Productivity => "Productivity",
            Self::System => "System",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct SuiteApp {
    /// Machine identifier (`macmouse`, `mackeys`, ...).
    pub id: &'static str,
    /// Human-readable application name (`MacMouse`).
    pub name: &'static str,
    /// Short card tagline.
    pub tagline: &'static str,
    /// Detailed description shown in the details drawer.
    pub description: &'static str,
    /// Category pill.
    pub category: AppCategory,
    /// GitHub `owner/repo`.
    pub repo: &'static str,
    /// Primary macOS `.app` bundle stem (without `.app`).
    pub bundle_name: &'static str,
    /// Primary macOS `CFBundleIdentifier`.
    pub bundle_id: &'static str,
    /// Alternate/legacy bundle IDs accepted during detection.
    pub former_bundle_ids: &'static [&'static str],
    /// Accent color (hex) for light theme surfaces.
    pub accent_light: &'static str,
    /// Accent color (hex) for dark theme surfaces.
    pub accent_dark: &'static str,
    /// Key highlights shown in the Details drawer.
    pub highlights: &'static [&'static str],
    /// Foundation alignment badge.
    pub foundation_stage: &'static str,
}

impl SuiteApp {
    pub fn repo_url(&self) -> String {
        format!("https://github.com/{}", self.repo)
    }

    pub fn releases_url(&self) -> String {
        format!("https://github.com/{}/releases", self.repo)
    }

    pub fn matches_bundle_id(&self, id: &str) -> bool {
        self.bundle_id.eq_ignore_ascii_case(id)
            || self
                .former_bundle_ids
                .iter()
                .any(|alt| alt.eq_ignore_ascii_case(id))
    }
}

/// Official MacSuites applications managed by MacSuites Launcher.
pub const SUITE_APPS: &[SuiteApp] = &[
    SuiteApp {
        id: "macmouse",
        name: "MacMouse",
        tagline: "Mouse tuning, 360° 3D button tester & Trackpad studio",
        description: "Native macOS Liquid Glass mouse configuration, 360° 3D button tester, custom shortcuts, precision sensor engine, and MacBook Trackpad utility.",
        category: AppCategory::Input,
        repo: "skyjuice/MacMouse",
        bundle_name: "MacMouse",
        bundle_id: "com.macmouse.app",
        former_bundle_ids: &["dev.macmouse.app"],
        accent_light: "#2563EB",
        accent_dark: "#60A5FA",
        highlights: &[
            "360° 3D interactive mouse & button tester",
            "Per-button custom shortcuts & gaming remapping",
            "Precision sensor curve & MacBook Trackpad controls",
        ],
        foundation_stage: "Liquid Glass Foundation",
    },
    SuiteApp {
        id: "mackeys",
        name: "MacKeys",
        tagline: "Keyboard remapper, Copy/Paste Doctor & Persistence Guardian",
        description: "Native macOS Liquid Glass keyboard utility with Auto-Heal Persistence Guardian, modifier & key remapping, Copy/Paste Doctor, and interactive key tester.",
        category: AppCategory::Input,
        repo: "skyjuice/MacKeys",
        bundle_name: "MacKeys",
        bundle_id: "com.mackeys.app",
        former_bundle_ids: &["dev.mackeys.app"],
        accent_light: "#7C3AED",
        accent_dark: "#A78BFA",
        highlights: &[
            "Auto-Heal Persistence Guardian across macOS sleep/wake",
            "Modifier & key remapping with per-keyboard profiles",
            "Copy/Paste Doctor & real-time interactive key tester",
        ],
        foundation_stage: "Liquid Glass Foundation",
    },
    SuiteApp {
        id: "mactunes",
        name: "MacTunes",
        tagline: "System-wide 10-band EQ, headset HID & acoustic tester",
        description: "Native macOS headphone & audio peripheral controller featuring HP OMEN Mindframe FrostCap/RGB HID control, system-wide 10-band EQ, noise cancellation, acoustic tester, and Auto-Heal Persistence Guardian.",
        category: AppCategory::Audio,
        repo: "skyjuice/MacTunes",
        bundle_name: "MacTunes",
        bundle_id: "com.mactunes.app",
        former_bundle_ids: &["dev.mactunes.app"],
        accent_light: "#0284C7",
        accent_dark: "#38BDF8",
        highlights: &[
            "Core Audio Process Tap system-wide 10-band EQ & crossfeed",
            "HP OMEN Mindframe FrostCap cooling & RGB HID control",
            "Live 20-band FFT spectrum & acoustic headset tester",
        ],
        foundation_stage: "Liquid Glass Foundation",
    },
    SuiteApp {
        id: "macsweep",
        name: "MacSweep",
        tagline: "Promo sender finder, one-click unsubscribe & inbox sweeper",
        description: "Native macOS Gmail cleaner that finds sales & promotional senders, unsubscribes automatically, and sweeps your inbox cleanly with safe undo.",
        category: AppCategory::Productivity,
        repo: "skyjuice/MacSweep",
        bundle_name: "MacSweep",
        bundle_id: "com.skyjuice.macsweep",
        former_bundle_ids: &["com.macsweep.app"],
        accent_light: "#059669",
        accent_dark: "#34D399",
        highlights: &[
            "Detects promotional & marketing senders automatically",
            "One-click unsubscribe & archive with undo history",
            "Native Rust IMAP/SMTP engine with Liquid Glass UI",
        ],
        foundation_stage: "Liquid Glass Foundation",
    },
    SuiteApp {
        id: "macbar",
        name: "MacBar",
        tagline: "Floating developer system monitor in Liquid Glass",
        description: "Native macOS Liquid Glass & Frosted Glass floating developer system monitor delivering live CPU, memory, network, and thermal telemetry from your menu bar.",
        category: AppCategory::System,
        repo: "skyjuice/MacBar",
        bundle_name: "MacBar",
        bundle_id: "dev.macbar.app",
        former_bundle_ids: &["com.macbar.app"],
        accent_light: "#D97706",
        accent_dark: "#FBBF24",
        highlights: &[
            "Floating Liquid & Frosted Glass telemetry overlay",
            "Low-overhead native Rust system metrics & menu bar widget",
            "Instant glanceable CPU, memory, and network graphs",
        ],
        foundation_stage: "Liquid Glass Foundation",
    },
    SuiteApp {
        id: "macfiles",
        name: "MacFiles",
        tagline: "Dual-pane Liquid Glass commander & dynamic multi-cloud bridge",
        description: "Native macOS Liquid Glass dual-pane file commander (FileZilla+) with deep breadcrumb drill-downs, directory diff & smart sync, categorized linked projects, dynamic multi-cloud detection & custom online storages (Google Drive, SharePoint, OneDrive, iCloud, Dropbox, NAS), batch Inbound Inbox, configurable multi-AI launchers, and verified Windows → Server handoff scripts.",
        category: AppCategory::Productivity,
        repo: "skyjuice/MacFiles",
        bundle_name: "MacFiles",
        bundle_id: "com.macfiles.app",
        former_bundle_ids: &["dev.macfiles.app"],
        accent_light: "#0D9488",
        accent_dark: "#2DD4BF",
        highlights: &[
            "Dual-pane commander with tabs, interactive deep breadcrumb drill-downs, directory diff & smart sync",
            "Dynamic multi-cloud bridge (Google Drive, SharePoint, OneDrive, iCloud, Dropbox & custom) with SHA-256 & Windows .ps1 handoff",
            "Categorized linked projects, collapsible sidebar management, batch Inbound Inbox & configurable AI launchers",
        ],
        foundation_stage: "Liquid Glass Foundation",
    },
];

pub fn find_app(id: &str) -> Option<&'static SuiteApp> {
    SUITE_APPS.iter().find(|app| app.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_suite_apps_have_unique_ids_and_bundle_ids() {
        let mut ids = std::collections::HashSet::new();
        let mut bundles = std::collections::HashSet::new();
        for app in SUITE_APPS {
            assert!(ids.insert(app.id), "duplicate id: {}", app.id);
            assert!(
                bundles.insert(app.bundle_id),
                "duplicate bundle_id: {}",
                app.bundle_id
            );
            assert!(app.repo.contains('/'));
        }
        assert_eq!(SUITE_APPS.len(), 6);
    }
}
