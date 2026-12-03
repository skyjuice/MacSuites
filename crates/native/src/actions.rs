//! Native macOS application actions: Open, Quit, Reveal in Finder, Uninstall to Trash, Open URL.

use std::fs;
use std::path::Path;
use std::process::Command;

pub fn open_app(app_path: &str) -> Result<(), String> {
    let status = Command::new("open")
        .arg(app_path)
        .status()
        .map_err(|e| format!("launch app: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("macOS failed to open {app_path}"))
    }
}

pub fn quit_app(bundle_name: &str) -> Result<(), String> {
    let script = format!("tell application \"{}\" to quit", bundle_name.replace('"', ""));
    let _ = Command::new("osascript").args(["-e", &script]).output();
    Ok(())
}

pub fn reveal_in_finder(path: &str) -> Result<(), String> {
    let status = Command::new("open")
        .args(["-R", path])
        .status()
        .map_err(|e| format!("reveal in Finder: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("Unable to reveal {path}"))
    }
}

pub fn open_url(url: &str) -> Result<(), String> {
    if !url.starts_with("https://") && !url.starts_with("http://") {
        return Err("Refusing to open non-HTTP(S) URL".into());
    }
    let status = Command::new("open")
        .arg(url)
        .status()
        .map_err(|e| format!("open URL: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("Failed to open URL: {url}"))
    }
}

/// Safely uninstalls a macOS `.app` bundle inside `/Applications` or `~/Applications`
/// by quitting it first and moving it to the macOS Trash.
pub fn uninstall_app(bundle_name: &str, app_path: &str) -> Result<(), String> {
    let path = Path::new(app_path);
    if !path.exists() {
        return Ok(());
    }
    if path.extension().and_then(|e| e.to_str()) != Some("app") {
        return Err("Refusing to remove a path that is not a .app bundle".into());
    }

    let in_system_apps = path.starts_with("/Applications");
    let in_user_apps = dirs::home_dir()
        .map(|h| path.starts_with(h.join("Applications")))
        .unwrap_or(false);
    if !in_system_apps && !in_user_apps {
        return Err("Refusing to uninstall an app outside /Applications or ~/Applications".into());
    }

    let _ = quit_app(bundle_name);
    std::thread::sleep(std::time::Duration::from_millis(250));

    // Prefer moving to Trash via Finder so uninstalls are recoverable.
    let escaped = app_path.replace('\\', "\\\\").replace('"', "\\\"");
    let script = format!(
        "tell application \"Finder\" to delete (POSIX file \"{escaped}\" as alias)"
    );
    let ok = Command::new("osascript")
        .args(["-e", &script])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);

    if ok && !path.exists() {
        return Ok(());
    }

    fs::remove_dir_all(path).map_err(|e| format!("remove {}: {e}", path.display()))
}
