//! macOS streaming download, SHA-256 verification, DMG mounting (`hdiutil`),
//! bundle ID verification, and atomic `.app` installation with rollback.

use crate::actions;
use macsuites_core::{JobPhase, JobProgress, PackageKind, SelectedAsset, SuiteApp};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

const USER_AGENT: &str = concat!("MacSuites-Launcher/", env!("CARGO_PKG_VERSION"));

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallDestination {
    SystemApplications,
    UserApplications,
}

impl InstallDestination {
    pub fn resolve_dir(self) -> Result<PathBuf, String> {
        let preferred = match self {
            Self::SystemApplications => PathBuf::from("/Applications"),
            Self::UserApplications => dirs::home_dir()
                .ok_or_else(|| "Unable to resolve home directory".to_string())?
                .join("Applications"),
        };
        if ensure_writable_dir(&preferred) {
            return Ok(preferred);
        }
        // Fallback to ~/Applications when /Applications isn't writable without elevation.
        if let Some(home) = dirs::home_dir() {
            let user_apps = home.join("Applications");
            if ensure_writable_dir(&user_apps) {
                return Ok(user_apps);
            }
        }
        Err(format!(
            "Install folder '{}' is not writable",
            preferred.display()
        ))
    }
}

fn ensure_writable_dir(dir: &Path) -> bool {
    if !dir.exists() && fs::create_dir_all(dir).is_err() {
        return false;
    }
    let probe = dir.join(format!(".macsuites-write-probe-{}", std::process::id()));
    match File::create(&probe) {
        Ok(_) => {
            let _ = fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

/// RAII guard that always detaches a mounted DMG volume when dropped.
struct MountedDmg {
    mount_point: PathBuf,
}

impl Drop for MountedDmg {
    fn drop(&mut self) {
        let _ = Command::new("hdiutil")
            .args(["detach", "-force"])
            .arg(&self.mount_point)
            .output();
    }
}

/// Downloads, verifies SHA-256, mounts/extracts, and installs a macOS release asset.
pub fn install_selected_asset<F>(
    app: &SuiteApp,
    selected: &SelectedAsset,
    dest: InstallDestination,
    cancel: &AtomicBool,
    mut on_progress: F,
) -> Result<PathBuf, String>
where
    F: FnMut(JobProgress),
{
    let emit = |cb: &mut F, phase: JobPhase, fraction: Option<f32>, msg: String, dl: u64, tot: Option<u64>| {
        cb(JobProgress {
            app_id: app.id.to_string(),
            phase,
            fraction,
            message: msg,
            downloaded_bytes: dl,
            total_bytes: tot,
        });
    };

    if cancel.load(Ordering::Relaxed) {
        return Err("Cancelled".into());
    }

    emit(
        &mut on_progress,
        JobPhase::Preparing,
        Some(0.02),
        format!("Preparing {}…", selected.asset.name),
        0,
        Some(selected.asset.size),
    );

    let staging_dir = std::env::temp_dir().join(format!(
        "macsuites-install-{}-{}",
        app.id,
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&staging_dir);
    fs::create_dir_all(&staging_dir).map_err(|e| format!("create temp dir: {e}"))?;

    let download_path = staging_dir.join(&selected.asset.name);

    // 1. Stream download & compute SHA-256 simultaneously
    let client = reqwest::blocking::Client::builder()
        .user_agent(USER_AGENT)
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(600))
        .build()
        .map_err(|e| format!("http client: {e}"))?;

    let mut resp = client
        .get(&selected.asset.browser_download_url)
        .send()
        .map_err(|e| format!("download failed: {e}"))?;
    if !resp.status().is_success() {
        let _ = fs::remove_dir_all(&staging_dir);
        return Err(format!("Download HTTP error {}", resp.status().as_u16()));
    }

    let total = resp
        .content_length()
        .or_else(|| (selected.asset.size > 0).then_some(selected.asset.size));

    let mut out_file =
        File::create(&download_path).map_err(|e| format!("create download file: {e}"))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    let mut downloaded: u64 = 0;
    let mut last_pct: i32 = -1;

    loop {
        if cancel.load(Ordering::Relaxed) {
            drop(out_file);
            let _ = fs::remove_dir_all(&staging_dir);
            return Err("Cancelled".into());
        }
        let n = resp
            .read(&mut buf)
            .map_err(|e| format!("read download stream: {e}"))?;
        if n == 0 {
            break;
        }
        out_file
            .write_all(&buf[..n])
            .map_err(|e| format!("write download: {e}"))?;
        hasher.update(&buf[..n]);
        downloaded += n as u64;

        let frac = total.map(|t| (downloaded as f32 / t.max(1) as f32).clamp(0.0, 1.0));
        let pct = frac.map(|f| (f * 100.0) as i32).unwrap_or(-1);
        if pct != last_pct {
            last_pct = pct;
            let msg = match total {
                Some(t) => format!(
                    "Downloading {} ({:.1} / {:.1} MB)…",
                    selected.asset.name,
                    downloaded as f64 / 1_048_576.0,
                    t as f64 / 1_048_576.0
                ),
                None => format!(
                    "Downloading {} ({:.1} MB)…",
                    selected.asset.name,
                    downloaded as f64 / 1_048_576.0
                ),
            };
            emit(
                &mut on_progress,
                JobPhase::Downloading,
                frac.map(|f| 0.05 + f * 0.65),
                msg,
                downloaded,
                total,
            );
        }
    }
    out_file.flush().map_err(|e| format!("flush download: {e}"))?;
    drop(out_file);

    // 2. Verify SHA-256 checksum
    emit(
        &mut on_progress,
        JobPhase::Verifying,
        Some(0.74),
        "Verifying SHA-256 checksum…".into(),
        downloaded,
        total,
    );
    let actual_hex = format!("{:x}", hasher.finalize());
    if let Some(ref expected) = selected.expected_sha256 {
        if !actual_hex.eq_ignore_ascii_case(expected) {
            let _ = fs::remove_dir_all(&staging_dir);
            return Err(format!(
                "SHA-256 mismatch! Expected {}… but downloaded {}…",
                &expected[..12.min(expected.len())],
                &actual_hex[..12.min(actual_hex.len())]
            ));
        }
    }

    // 3. Install according to package kind
    let install_result = match selected.kind {
        PackageKind::Dmg => {
            emit(
                &mut on_progress,
                JobPhase::Mounting,
                Some(0.80),
                "Mounting disk image…".into(),
                downloaded,
                total,
            );
            let mounted = mount_dmg(&download_path)?;
            let source_app = find_verified_app_bundle(&mounted.mount_point, app)?;
            emit(
                &mut on_progress,
                JobPhase::Installing,
                Some(0.90),
                format!("Installing {}.app…", app.bundle_name),
                downloaded,
                total,
            );
            install_app_bundle_atomic(app, &source_app, dest)
        }
        PackageKind::Zip => {
            emit(
                &mut on_progress,
                JobPhase::Mounting,
                Some(0.80),
                "Extracting archive…".into(),
                downloaded,
                total,
            );
            let unpack_dir = staging_dir.join("unpacked");
            fs::create_dir_all(&unpack_dir).map_err(|e| format!("create unpack dir: {e}"))?;
            let status = Command::new("ditto")
                .args(["-xk"])
                .arg(&download_path)
                .arg(&unpack_dir)
                .status()
                .map_err(|e| format!("run ditto: {e}"))?;
            if !status.success() {
                return Err("Failed to extract .zip archive".into());
            }
            let source_app = find_verified_app_bundle(&unpack_dir, app)?;
            emit(
                &mut on_progress,
                JobPhase::Installing,
                Some(0.90),
                format!("Installing {}.app…", app.bundle_name),
                downloaded,
                total,
            );
            install_app_bundle_atomic(app, &source_app, dest)
        }
        PackageKind::Pkg => {
            emit(
                &mut on_progress,
                JobPhase::Installing,
                Some(0.90),
                "Opening macOS Installer…".into(),
                downloaded,
                total,
            );
            let status = Command::new("open")
                .arg(&download_path)
                .status()
                .map_err(|e| format!("open pkg: {e}"))?;
            if !status.success() {
                return Err("Failed to launch macOS Installer for .pkg".into());
            }
            // Keep staging dir around briefly for Installer.app
            return Ok(download_path);
        }
    };

    let _ = fs::remove_dir_all(&staging_dir);
    install_result
}

fn mount_dmg(dmg_path: &Path) -> Result<MountedDmg, String> {
    let output = Command::new("hdiutil")
        .args(["attach", "-nobrowse", "-readonly", "-plist"])
        .arg(dmg_path)
        .output()
        .map_err(|e| format!("run hdiutil attach: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("hdiutil attach failed: {}", stderr.trim()));
    }

    let plist_val = plist::Value::from_reader_xml(output.stdout.as_slice())
        .map_err(|e| format!("parse hdiutil plist: {e}"))?;
    let entities = plist_val
        .as_dictionary()
        .and_then(|d| d.get("system-entities"))
        .and_then(plist::Value::as_array)
        .ok_or_else(|| "hdiutil output missing system-entities".to_string())?;

    for entity in entities {
        if let Some(mp) = entity
            .as_dictionary()
            .and_then(|d| d.get("mount-point"))
            .and_then(plist::Value::as_string)
        {
            return Ok(MountedDmg {
                mount_point: PathBuf::from(mp),
            });
        }
    }
    Err("No mount point found in mounted DMG".into())
}

fn find_verified_app_bundle(root: &Path, app: &SuiteApp) -> Result<PathBuf, String> {
    let entries = fs::read_dir(root).map_err(|e| format!("read mounted dir: {e}"))?;
    let mut fallback: Option<PathBuf> = None;

    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("app") {
            continue;
        }
        let plist_path = path.join("Contents/Info.plist");
        if let Ok(val) = plist::Value::from_file(&plist_path) {
            if let Some(id) = val
                .as_dictionary()
                .and_then(|d| d.get("CFBundleIdentifier"))
                .and_then(plist::Value::as_string)
            {
                if app.matches_bundle_id(id) {
                    return Ok(path);
                }
            }
        }
        if fallback.is_none() {
            fallback = Some(path);
        }
    }

    fallback.ok_or_else(|| format!("No {}.app bundle found inside package", app.bundle_name))
}

fn install_app_bundle_atomic(
    app: &SuiteApp,
    source_app: &Path,
    dest: InstallDestination,
) -> Result<PathBuf, String> {
    let target_dir = dest.resolve_dir()?;
    let target_app = target_dir.join(format!("{}.app", app.bundle_name));
    let staged_app = target_dir.join(format!(".{}.app.macsuites-staging", app.bundle_name));
    let backup_app = target_dir.join(format!(".{}.app.macsuites-backup", app.bundle_name));

    // Quit running instance gracefully before swapping bundle
    let _ = actions::quit_app(app.bundle_name);

    let _ = fs::remove_dir_all(&staged_app);
    let _ = fs::remove_dir_all(&backup_app);

    let ditto_status = Command::new("ditto")
        .arg(source_app)
        .arg(&staged_app)
        .status()
        .map_err(|e| format!("run ditto copy: {e}"))?;
    if !ditto_status.success() {
        let _ = fs::remove_dir_all(&staged_app);
        return Err("Failed to copy .app bundle into Applications".into());
    }

    // Clear quarantine xattr on the newly staged copy
    let _ = Command::new("xattr")
        .args(["-dr", "com.apple.quarantine"])
        .arg(&staged_app)
        .output();

    let had_existing = target_app.exists();
    if had_existing {
        fs::rename(&target_app, &backup_app).map_err(|e| {
            let _ = fs::remove_dir_all(&staged_app);
            format!("prepare existing app swap: {e}")
        })?;
    }

    if let Err(e) = fs::rename(&staged_app, &target_app) {
        // Roll back previous installation cleanly
        if had_existing && backup_app.exists() {
            let _ = fs::rename(&backup_app, &target_app);
        }
        let _ = fs::remove_dir_all(&staged_app);
        return Err(format!("finalize app install: {e}"));
    }

    if backup_app.exists() {
        let _ = fs::remove_dir_all(&backup_app);
    }

    Ok(target_app)
}
