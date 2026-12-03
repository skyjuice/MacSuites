//! Suite announcements & foundation notices (displayed in the header bell & banner).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Notice {
    /// Stable ID so read/dismiss state persists across launches.
    pub id: String,
    pub title: String,
    pub body: String,
    /// Optional `https://` link shown alongside the notice.
    pub link: Option<String>,
    /// ISO-8601 publication timestamp.
    pub published_at: String,
    /// Whether this notice should also surface as the pinned foundation banner until dismissed.
    pub pinned_banner: bool,
}

/// Built-in MacSuites announcements, led by the shared-foundation update notice.
pub fn default_announcements() -> Vec<Notice> {
    vec![
        Notice {
            id: "macsuites-fresh-foundation-2026-12".to_string(),
            title: "A fresh foundation for the MacSuites apps".to_string(),
            body: "We're rebuilding all MacSuites apps on a shared foundation, so they look and feel the same and get better together. It's a big job, and it has taken longer than we hoped. Thank you for your patience while we get there. Right now we're focused on making every app steady and reliable on the new foundation. If something seems off along the way, it's being worked on, and the next update should bring it closer.".to_string(),
            link: Some("https://github.com/skyjuice/MacSuites".to_string()),
            published_at: "2026-12-03T00:00:00Z".to_string(),
            pinned_banner: true,
        },
        Notice {
            id: "macsuites-single-launcher-launch-2026-12".to_string(),
            title: "Welcome to MacSuites Launcher".to_string(),
            body: "One native Liquid Glass hub to install, verify with SHA-256, update, and open MacMouse, MacKeys, MacTunes, MacSweep, MacBar, and MacFiles—from the window or right from your macOS Menu Bar.".to_string(),
            link: None,
            published_at: "2026-12-03T00:00:00Z".to_string(),
            pinned_banner: false,
        },
    ]
}
