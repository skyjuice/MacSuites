//! Detects installed MacSuites `.app` bundles on macOS by inspecting `Contents/Info.plist`.

use macsuites_core::{InstalledInfo, SuiteApp};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Standard candidate `.app` bundle locations on macOS.
pub fn candidate_paths(app: &SuiteApp) -> Vec<PathBuf> {
    let bundle = format!("{}.app", app.bundle_name);
    let mut out = vec![PathBuf::from("/Applications").join(&bundle)];
    if let Some(home) = dirs::home_dir() {
        out.push(home.join("Applications").join(&bundle));
    }
    out
}

/// Scans standard macOS Applications folders and returns metadata if `app` is installed.
/// Checks expected `<BundleName>.app` paths first, then falls back to scanning all `.app`
/// bundles in `/Applications` and `~/Applications` by `CFBundleIdentifier`.
pub fn detect_installed(app: &SuiteApp) -> Option<InstalledInfo> {
    for path in candidate_paths(app) {
        if let Some(info) = read_bundle(app, &path) {
            return Some(info);
        }
    }

    let mut dirs_to_scan = vec![PathBuf::from("/Applications")];
    if let Some(home) = dirs::home_dir() {
        dirs_to_scan.push(home.join("Applications"));
    }
    for dir in dirs_to_scan {
        let Ok(entries) = std::fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("app") {
                if let Some(info) = read_bundle(app, &path) {
                    return Some(info);
                }
            }
        }
    }
    None
}

/// Reads and verifies `Contents/Info.plist` for an `.app` bundle.
pub fn read_bundle(app: &SuiteApp, app_path: &Path) -> Option<InstalledInfo> {
    let plist_path = app_path.join("Contents/Info.plist");
    if !plist_path.exists() {
        return None;
    }
    let val = plist::Value::from_file(&plist_path).ok()?;
    let dict = val.as_dictionary()?;

    let bundle_id = dict.get("CFBundleIdentifier")?.as_string()?.to_string();
    if !app.matches_bundle_id(&bundle_id) {
        return None;
    }

    let version = dict
        .get("CFBundleShortVersionString")
        .and_then(plist::Value::as_string)
        .or_else(|| dict.get("CFBundleVersion").and_then(plist::Value::as_string))
        .unwrap_or("0.0.0")
        .to_string();

    let is_running = is_app_running(app);

    Some(InstalledInfo {
        version,
        path: app_path.to_string_lossy().to_string(),
        bundle_id,
        is_running,
    })
}

/// Returns `true` if a process from `<BundleName>.app/Contents/MacOS/` is currently running.
pub fn is_app_running(app: &SuiteApp) -> bool {
    let needle = format!("{}.app/Contents/MacOS/", app.bundle_name);
    Command::new("pgrep")
        .args(["-f", &needle])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use macsuites_core::catalog::find_app;

    #[test]
    fn reads_valid_macos_bundle_info_plist() {
        let app = find_app("mactunes").expect("mactunes in catalog");
        let tmp = std::env::temp_dir().join(format!(
            "macsuites-detect-test-{}/MacTunes.app",
            std::process::id()
        ));
        let contents = tmp.join("Contents");
        std::fs::create_dir_all(&contents).unwrap();
        let plist = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleIdentifier</key><string>com.mactunes.app</string>
  <key>CFBundleShortVersionString</key><string>0.2.1</string>
</dict>
</plist>"#;
        std::fs::write(contents.join("Info.plist"), plist).unwrap();

        let info = read_bundle(app, &tmp).expect("should detect valid MacTunes bundle");
        assert_eq!(info.version, "0.2.1");
        assert_eq!(info.bundle_id, "com.mactunes.app");

        let wrong_app = find_app("macmouse").expect("macmouse in catalog");
        assert!(read_bundle(wrong_app, &tmp).is_none());

        let _ = std::fs::remove_dir_all(tmp.parent().unwrap());
    }
}
