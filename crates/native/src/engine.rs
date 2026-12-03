//! Central thread-safe `LauncherEngine` coordinating catalog detection, GitHub update checks,
//! verified DMG installs, announcements state, and persisted Liquid Glass settings.

use crate::actions;
use crate::detect;
use crate::github::{self, FetchedReleases};
use crate::install::{self, InstallDestination};
use macsuites_core::catalog::{find_app, SUITE_APPS};
use macsuites_core::{
    default_announcements, is_newer, AppStatus, CpuArch, InstalledInfo, JobPhase, JobProgress,
    Notice, PackageKind, ReleaseInfo, SelectedAsset,
};
use macsuites_foundation::{AppearanceMode, GlassTheme, JsonStore, LoginItemConfig, SurfaceStyle};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

const APP_DATA_DIR: &str = "MacSuites";
const SETTINGS_FILE: &str = "settings.json";
const LOGIN_LABEL: &str = "com.macsuites.launcher";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum InstallScope {
    #[default]
    System,
    User,
}

impl InstallScope {
    fn to_dest(self) -> InstallDestination {
        match self {
            Self::System => InstallDestination::SystemApplications,
            Self::User => InstallDestination::UserApplications,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LauncherSettings {
    pub theme: GlassTheme,
    pub view_mode: String,
    pub install_scope: InstallScope,
    pub auto_check_updates: bool,
    pub keep_in_menu_bar: bool,
    pub read_notices: HashSet<String>,
    pub dismissed_notices: HashSet<String>,
    pub dismissed_banner: bool,
}

impl Default for LauncherSettings {
    fn default() -> Self {
        Self {
            theme: GlassTheme::default(),
            view_mode: "grid".to_string(),
            install_scope: InstallScope::System,
            auto_check_updates: true,
            keep_in_menu_bar: true,
            read_notices: HashSet::new(),
            dismissed_notices: HashSet::new(),
            dismissed_banner: false,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ReleaseSnapshot {
    pub tag_name: String,
    pub name: String,
    pub clean_version: String,
    pub body: String,
    pub html_url: String,
    pub published_at: Option<String>,
    pub prerelease: bool,
    pub asset_name: Option<String>,
    pub asset_size: Option<u64>,
    pub package_kind: Option<PackageKind>,
    pub sha256_verified_available: bool,
}

impl ReleaseSnapshot {
    fn from_release(rel: &ReleaseInfo, selected: Option<&SelectedAsset>) -> Self {
        Self {
            tag_name: rel.tag_name.clone(),
            name: rel.name.clone(),
            clean_version: rel.clean_version().to_string(),
            body: rel.body.clone(),
            html_url: rel.html_url.clone(),
            published_at: rel.published_at.clone(),
            prerelease: rel.prerelease,
            asset_name: selected.map(|s| s.asset.name.clone()),
            asset_size: selected.map(|s| s.asset.size),
            package_kind: selected.map(|s| s.kind),
            sha256_verified_available: selected
                .and_then(|s| s.expected_sha256.as_ref())
                .is_some(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct AppSnapshot {
    pub id: String,
    pub name: String,
    pub tagline: String,
    pub description: String,
    pub category: String,
    pub repo: String,
    pub repo_url: String,
    pub releases_url: String,
    pub bundle_id: String,
    pub accent_light: String,
    pub accent_dark: String,
    pub highlights: Vec<String>,
    pub foundation_stage: String,
    pub status: AppStatus,
    pub installed: Option<InstalledInfo>,
    pub latest: Option<ReleaseSnapshot>,
    pub history: Vec<ReleaseSnapshot>,
    pub release_error: Option<String>,
    pub job: Option<JobProgress>,
}

#[derive(Debug, Clone, Serialize)]
pub struct NoticeSnapshot {
    pub id: String,
    pub title: String,
    pub body: String,
    pub link: Option<String>,
    pub published_at: String,
    pub pinned_banner: bool,
    pub read: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct UiSnapshot {
    pub launcher_version: String,
    pub arch: String,
    pub checking_updates: bool,
    pub last_checked_epoch: Option<u64>,
    pub login_item_enabled: bool,
    pub settings: LauncherSettings,
    pub apps: Vec<AppSnapshot>,
    pub notices: Vec<NoticeSnapshot>,
    pub unread_notices: usize,
    pub toast: Option<ToastMessage>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ToastMessage {
    pub id: u64,
    pub text: String,
    pub is_error: bool,
}

struct EngineState {
    settings: LauncherSettings,
    installed: HashMap<String, InstalledInfo>,
    releases: HashMap<String, FetchedReleases>,
    jobs: HashMap<String, JobProgress>,
    cancel_flags: HashMap<String, Arc<AtomicBool>>,
    checking_updates: bool,
    last_checked_epoch: Option<u64>,
    toast: Option<ToastMessage>,
    toast_seq: u64,
}

pub struct LauncherEngine {
    state: Arc<Mutex<EngineState>>,
    store: Arc<JsonStore<LauncherSettings>>,
    login: LoginItemConfig,
    on_change: Arc<dyn Fn() + Send + Sync>,
}

impl LauncherEngine {
    pub fn new<F>(on_change: F) -> Self
    where
        F: Fn() + Send + Sync + 'static,
    {
        let store = Arc::new(JsonStore::<LauncherSettings>::for_app(
            APP_DATA_DIR,
            SETTINGS_FILE,
        ));
        let settings = store.load();
        let login = LoginItemConfig {
            label: LOGIN_LABEL.to_string(),
            installed_app_path: "/Applications/MacSuites.app".to_string(),
            installed_binary_path: "/Applications/MacSuites.app/Contents/MacOS/macsuites"
                .to_string(),
        };

        let engine = Self {
            state: Arc::new(Mutex::new(EngineState {
                settings,
                installed: HashMap::new(),
                releases: HashMap::new(),
                jobs: HashMap::new(),
                cancel_flags: HashMap::new(),
                checking_updates: false,
                last_checked_epoch: None,
                toast: None,
                toast_seq: 0,
            })),
            store,
            login,
            on_change: Arc::new(on_change),
        };
        engine.scan_local_installs();
        engine
    }

    pub fn settings(&self) -> LauncherSettings {
        self.state.lock().unwrap().settings.clone()
    }

    pub fn scan_local_installs(&self) {
        let mut found = HashMap::new();
        for app in SUITE_APPS {
            if let Some(info) = detect::detect_installed(app) {
                found.insert(app.id.to_string(), info);
            }
        }
        {
            let mut st = self.state.lock().unwrap();
            st.installed = found;
        }
        (self.on_change)();
    }

    pub fn refresh_releases_async(&self) {
        {
            let mut st = self.state.lock().unwrap();
            if st.checking_updates {
                return;
            }
            st.checking_updates = true;
        }
        (self.on_change)();

        let state = Arc::clone(&self.state);
        let on_change = Arc::clone(&self.on_change);

        std::thread::spawn(move || {
            let mut local = HashMap::new();
            for app in SUITE_APPS {
                if let Some(info) = detect::detect_installed(app) {
                    local.insert(app.id.to_string(), info);
                }
            }

            let client = github::build_http_client();
            let mut fetched_all = HashMap::new();

            for app in SUITE_APPS {
                let res = match &client {
                    Ok(c) => github::fetch_app_releases(c, app),
                    Err(err) => FetchedReleases {
                        error: Some(err.clone()),
                        ..FetchedReleases::empty()
                    },
                };
                fetched_all.insert(app.id.to_string(), res);
            }

            let now_epoch = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .ok();

            {
                let mut st = state.lock().unwrap();
                st.installed = local;
                st.releases = fetched_all;
                st.checking_updates = false;
                st.last_checked_epoch = now_epoch;
            }
            (on_change)();
        });
    }

    pub fn start_install_or_update(&self, app_id: &str, tag_override: Option<String>) {
        let Some(app) = find_app(app_id) else {
            self.push_toast(format!("Unknown app: {app_id}"), true);
            return;
        };

        let (selected_opt, install_scope) = {
            let mut st = self.state.lock().unwrap();
            if st.jobs.contains_key(app_id) {
                return;
            }
            let selected = st.releases.get(app_id).and_then(|rel_data| {
                if let Some(ref tag) = tag_override {
                    rel_data
                        .history
                        .iter()
                        .find(|r| &r.tag_name == tag)
                        .and_then(|r| {
                            macsuites_core::select_macos_asset(
                                r,
                                CpuArch::current(),
                                &rel_data.checksums,
                            )
                        })
                } else {
                    rel_data.selected_asset.clone()
                }
            });

            if selected.is_none() {
                drop(st);
                let _ = actions::open_url(&app.releases_url());
                self.push_toast(
                    format!(
                        "No macOS release asset published yet for {} — opened GitHub Releases.",
                        app.name
                    ),
                    false,
                );
                return;
            }

            let cancel = Arc::new(AtomicBool::new(false));
            st.cancel_flags.insert(app_id.to_string(), cancel);
            st.jobs.insert(
                app_id.to_string(),
                JobProgress {
                    app_id: app_id.to_string(),
                    phase: JobPhase::Preparing,
                    fraction: Some(0.02),
                    message: format!("Starting {} install…", app.name),
                    downloaded_bytes: 0,
                    total_bytes: None,
                },
            );
            (selected, st.settings.install_scope)
        };
        (self.on_change)();

        let selected = selected_opt.unwrap();
        let state = Arc::clone(&self.state);
        let on_change = Arc::clone(&self.on_change);
        let app_id_owned = app_id.to_string();

        std::thread::spawn(move || {
            let cancel = {
                let st = state.lock().unwrap();
                st.cancel_flags
                    .get(&app_id_owned)
                    .cloned()
                    .unwrap_or_else(|| Arc::new(AtomicBool::new(false)))
            };

            let state_prog = Arc::clone(&state);
            let notify_prog = Arc::clone(&on_change);
            let res = install::install_selected_asset(
                app,
                &selected,
                install_scope.to_dest(),
                &cancel,
                move |progress| {
                    {
                        let mut st = state_prog.lock().unwrap();
                        st.jobs.insert(progress.app_id.clone(), progress);
                    }
                    (notify_prog)();
                },
            );

            let detected = detect::detect_installed(app);

            {
                let mut st = state.lock().unwrap();
                st.jobs.remove(&app_id_owned);
                st.cancel_flags.remove(&app_id_owned);
                if let Some(info) = detected {
                    st.installed.insert(app_id_owned.clone(), info);
                }
                st.toast_seq += 1;
                let seq = st.toast_seq;
                match res {
                    Ok(path) => {
                        st.toast = Some(ToastMessage {
                            id: seq,
                            text: format!("{} installed at {}", app.name, path.display()),
                            is_error: false,
                        });
                    }
                    Err(err) if err == "Cancelled" => {
                        st.toast = Some(ToastMessage {
                            id: seq,
                            text: format!("{} install cancelled", app.name),
                            is_error: false,
                        });
                    }
                    Err(err) => {
                        st.toast = Some(ToastMessage {
                            id: seq,
                            text: format!("{} install failed: {err}", app.name),
                            is_error: true,
                        });
                    }
                }
            }
            (on_change)();
        });
    }

    pub fn cancel_job(&self, app_id: &str) {
        let st = self.state.lock().unwrap();
        if let Some(flag) = st.cancel_flags.get(app_id) {
            flag.store(true, Ordering::Relaxed);
        }
    }

    pub fn open_app(&self, app_id: &str) {
        let Some(app) = find_app(app_id) else { return };
        let path_opt = {
            let st = self.state.lock().unwrap();
            st.installed.get(app_id).map(|i| i.path.clone())
        };
        if let Some(path) = path_opt {
            match actions::open_app(&path) {
                Ok(()) => {
                    self.push_toast(format!("Launched {}", app.name), false);
                    let state = Arc::clone(&self.state);
                    let on_change = Arc::clone(&self.on_change);
                    std::thread::spawn(move || {
                        std::thread::sleep(std::time::Duration::from_millis(900));
                        if let Some(info) = detect::detect_installed(app) {
                            let mut st = state.lock().unwrap();
                            st.installed.insert(app.id.to_string(), info);
                        }
                        (on_change)();
                    });
                }
                Err(e) => self.push_toast(e, true),
            }
        } else {
            self.push_toast(format!("{} is not installed yet", app.name), true);
        }
    }

    pub fn quit_app(&self, app_id: &str) {
        let Some(app) = find_app(app_id) else { return };
        let _ = actions::quit_app(app.bundle_name);
        self.push_toast(format!("Sent quit to {}", app.name), false);
        let state = Arc::clone(&self.state);
        let on_change = Arc::clone(&self.on_change);
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(650));
            if let Some(info) = detect::detect_installed(app) {
                let mut st = state.lock().unwrap();
                st.installed.insert(app.id.to_string(), info);
            }
            (on_change)();
        });
    }

    pub fn reveal_app(&self, app_id: &str) {
        let path_opt = {
            let st = self.state.lock().unwrap();
            st.installed.get(app_id).map(|i| i.path.clone())
        };
        if let Some(path) = path_opt {
            if let Err(e) = actions::reveal_in_finder(&path) {
                self.push_toast(e, true);
            }
        }
    }

    pub fn uninstall_app(&self, app_id: &str) {
        let Some(app) = find_app(app_id) else { return };
        let path_opt = {
            let st = self.state.lock().unwrap();
            st.installed.get(app_id).map(|i| i.path.clone())
        };
        let Some(path) = path_opt else { return };

        match actions::uninstall_app(app.bundle_name, &path) {
            Ok(()) => {
                {
                    let mut st = self.state.lock().unwrap();
                    st.installed.remove(app_id);
                }
                self.push_toast(format!("Moved {}.app to Trash", app.bundle_name), false);
            }
            Err(e) => self.push_toast(format!("Uninstall failed: {e}"), true),
        }
    }

    pub fn open_url(&self, url: &str) {
        if let Err(e) = actions::open_url(url) {
            self.push_toast(e, true);
        }
    }

    pub fn set_appearance(&self, appearance: AppearanceMode) {
        self.mutate_settings(|s| s.theme.appearance = appearance);
    }

    pub fn set_surface(&self, surface: SurfaceStyle) {
        self.mutate_settings(|s| s.theme.surface = surface);
    }

    pub fn set_opacity(&self, opacity: f32) {
        self.mutate_settings(|s| s.theme.opacity = opacity.clamp(0.20, 0.95));
    }

    pub fn set_view_mode(&self, mode: String) {
        let normalized = if mode == "table" { "table" } else { "grid" };
        self.mutate_settings(|s| s.view_mode = normalized.to_string());
    }

    pub fn set_install_scope(&self, scope: InstallScope) {
        self.mutate_settings(|s| s.install_scope = scope);
    }

    pub fn set_auto_check_updates(&self, on: bool) {
        self.mutate_settings(|s| s.auto_check_updates = on);
    }

    pub fn set_keep_in_menu_bar(&self, on: bool) {
        self.mutate_settings(|s| s.keep_in_menu_bar = on);
    }

    pub fn set_login_item(&self, on: bool) {
        match self.login.set_enabled(on) {
            Ok(()) => {
                self.push_toast(
                    if on {
                        "MacSuites will open at login".into()
                    } else {
                        "Removed MacSuites from login items".into()
                    },
                    false,
                );
            }
            Err(e) => self.push_toast(format!("Login item error: {e}"), true),
        }
    }

    pub fn mark_all_notices_read(&self) {
        let ids: Vec<String> = default_announcements().into_iter().map(|n| n.id).collect();
        self.mutate_settings(|s| {
            for id in ids {
                s.read_notices.insert(id);
            }
        });
    }

    pub fn dismiss_notice(&self, id: &str) {
        let id = id.to_string();
        self.mutate_settings(|s| {
            s.read_notices.insert(id.clone());
            s.dismissed_notices.insert(id);
        });
    }

    pub fn dismiss_banner(&self) {
        self.mutate_settings(|s| s.dismissed_banner = true);
    }

    fn mutate_settings<F>(&self, f: F)
    where
        F: FnOnce(&mut LauncherSettings),
    {
        let updated = {
            let mut st = self.state.lock().unwrap();
            f(&mut st.settings);
            st.settings.clone()
        };
        let _ = self.store.save(&updated);
        (self.on_change)();
    }

    fn push_toast(&self, text: String, is_error: bool) {
        {
            let mut st = self.state.lock().unwrap();
            st.toast_seq += 1;
            let id = st.toast_seq;
            st.toast = Some(ToastMessage { id, text, is_error });
        }
        (self.on_change)();
    }

    pub fn snapshot(&self) -> UiSnapshot {
        let st = self.state.lock().unwrap();

        let apps: Vec<AppSnapshot> = SUITE_APPS
            .iter()
            .map(|app| {
                let installed = st.installed.get(app.id).cloned();
                let rel_data = st.releases.get(app.id);
                let job = st.jobs.get(app.id).cloned();

                let latest = rel_data.and_then(|r| {
                    r.latest
                        .as_ref()
                        .map(|rel| ReleaseSnapshot::from_release(rel, r.selected_asset.as_ref()))
                });

                let history = rel_data
                    .map(|r| {
                        r.history
                            .iter()
                            .map(|rel| {
                                let sel = macsuites_core::select_macos_asset(
                                    rel,
                                    CpuArch::current(),
                                    &r.checksums,
                                );
                                ReleaseSnapshot::from_release(rel, sel.as_ref())
                            })
                            .collect()
                    })
                    .unwrap_or_default();

                let status = if job.is_some() {
                    AppStatus::Working
                } else if let Some(ref inst) = installed {
                    if let Some(ref lat) = latest {
                        if is_newer(&inst.version, &lat.tag_name) {
                            AppStatus::UpdateAvailable
                        } else {
                            AppStatus::Installed
                        }
                    } else {
                        AppStatus::Installed
                    }
                } else {
                    AppStatus::NotInstalled
                };

                AppSnapshot {
                    id: app.id.to_string(),
                    name: app.name.to_string(),
                    tagline: app.tagline.to_string(),
                    description: app.description.to_string(),
                    category: app.category.label().to_string(),
                    repo: app.repo.to_string(),
                    repo_url: app.repo_url(),
                    releases_url: app.releases_url(),
                    bundle_id: app.bundle_id.to_string(),
                    accent_light: app.accent_light.to_string(),
                    accent_dark: app.accent_dark.to_string(),
                    highlights: app.highlights.iter().map(|s| (*s).to_string()).collect(),
                    foundation_stage: app.foundation_stage.to_string(),
                    status,
                    installed,
                    latest,
                    history,
                    release_error: rel_data.and_then(|r| r.error.clone()),
                    job,
                }
            })
            .collect();

        let notices: Vec<NoticeSnapshot> = default_announcements()
            .into_iter()
            .filter(|n| !st.settings.dismissed_notices.contains(&n.id))
            .map(|n: Notice| {
                let read = st.settings.read_notices.contains(&n.id);
                NoticeSnapshot {
                    id: n.id,
                    title: n.title,
                    body: n.body,
                    link: n.link,
                    published_at: n.published_at,
                    pinned_banner: n.pinned_banner,
                    read,
                }
            })
            .collect();

        let unread_notices = notices.iter().filter(|n| !n.read).count();

        UiSnapshot {
            launcher_version: env!("CARGO_PKG_VERSION").to_string(),
            arch: match CpuArch::current() {
                CpuArch::Arm64 => "Apple Silicon (arm64)".to_string(),
                CpuArch::X86_64 => "Intel (x86_64)".to_string(),
            },
            checking_updates: st.checking_updates,
            last_checked_epoch: st.last_checked_epoch,
            login_item_enabled: self.login.is_enabled(),
            settings: st.settings.clone(),
            apps,
            notices,
            unread_notices,
            toast: st.toast.clone(),
        }
    }
}
