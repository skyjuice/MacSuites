//! Native macOS AppKit Liquid Glass window + Menu Bar tray + IPC bridge for MacSuites Launcher.

use macsuites_core::catalog::SUITE_APPS;
use macsuites_core::AppStatus;
use macsuites_foundation::single_instance;
use macsuites_foundation::theme::{AppearanceMode, SurfaceStyle, SHARED_GLASS_CSS};
use macsuites_foundation::tray::IconCanvas;
use macsuites_foundation::window as ms_window;
use macsuites_native::{InstallScope, LauncherEngine, UiSnapshot};
use serde::Deserialize;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tao::dpi::{LogicalPosition, LogicalSize};
use tao::event::{Event, StartCause, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::platform::macos::WindowBuilderExtMacOS;
use tao::window::WindowBuilder;
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};
use wry::WebViewBuilder;

const INDEX_HTML: &str = include_str!("index.html");

const ICON_MACMOUSE: &[u8] = include_bytes!("../../assets/icons/macmouse.png");
const ICON_MACKEYS: &[u8] = include_bytes!("../../assets/icons/mackeys.png");
const ICON_MACTUNES: &[u8] = include_bytes!("../../assets/icons/mactunes.png");
const ICON_MACSWEEP: &[u8] = include_bytes!("../../assets/icons/macsweep.png");
const ICON_MACBAR: &[u8] = include_bytes!("../../assets/icons/macbar.png");
const ICON_MACFILES: &[u8] = include_bytes!("../../assets/icons/macfiles.png");

fn base64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 { TABLE[((n >> 6) & 63) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { TABLE[(n & 63) as usize] as char } else { '=' });
    }
    out
}

fn embedded_icons_json() -> String {
    let entries = [
        ("macmouse", ICON_MACMOUSE),
        ("mackeys", ICON_MACKEYS),
        ("mactunes", ICON_MACTUNES),
        ("macsweep", ICON_MACSWEEP),
        ("macbar", ICON_MACBAR),
        ("macfiles", ICON_MACFILES),
    ];
    let mut map = serde_json::Map::new();
    for (id, bytes) in entries {
        map.insert(
            id.to_string(),
            serde_json::Value::String(format!("data:image/png;base64,{}", base64_encode(bytes))),
        );
    }
    serde_json::Value::Object(map).to_string()
}

#[derive(Debug)]
enum UserEvent {
    Ipc(String),
    PushState,
    TrayMenu(String),
    ShowWindow,
    LocalPoll,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
enum UiCommand {
    Ready,
    Refresh,
    WindowDrag,
    OpenApp { app_id: String },
    QuitApp { app_id: String },
    RevealApp { app_id: String },
    InstallApp { app_id: String, tag: Option<String> },
    CancelJob { app_id: String },
    UninstallApp { app_id: String },
    OpenUrl { url: String },
    SetAppearance { value: AppearanceMode },
    SetSurface { value: SurfaceStyle },
    SetOpacity { value: f32 },
    SetViewMode { value: String },
    SetInstallScope { value: InstallScope },
    SetAutoCheck { value: bool },
    SetKeepInMenuBar { value: bool },
    SetLoginItem { value: bool },
    MarkNoticesRead,
    DismissNotice { id: String },
    DismissBanner,
}

struct TrayHandles {
    _tray: Option<TrayIcon>,
    app_items: HashMap<String, MenuItem>,
    item_updates: MenuItem,
}

pub fn run(start_hidden: bool, socket_path: PathBuf) -> Result<(), String> {
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    // Single-instance listener so clicking MacSuites.app in Dock/Spotlight wakes the window.
    let wake_proxy = proxy.clone();
    single_instance::spawn_listener(socket_path, move || {
        let _ = wake_proxy.send_event(UserEvent::ShowWindow);
    });

    let engine_proxy = proxy.clone();
    let engine = Arc::new(LauncherEngine::new(move || {
        let _ = engine_proxy.send_event(UserEvent::PushState);
    }));

    let initial_settings = engine.settings();

    let window = WindowBuilder::new()
        .with_title("MacSuites")
        .with_inner_size(LogicalSize::new(1040.0, 720.0))
        .with_min_inner_size(LogicalSize::new(820.0, 560.0))
        .with_visible(!start_hidden)
        .with_transparent(true)
        .with_titlebar_transparent(true)
        .with_title_hidden(true)
        .with_fullsize_content_view(true)
        .with_traffic_light_inset(LogicalPosition::new(18.0, 18.0))
        .build(&event_loop)
        .map_err(|e| format!("create window: {e}"))?;

    ms_window::install_macos_menu_bar("MacSuites");

    let initial_snapshot_json = serde_json::to_string(&engine.snapshot())
        .unwrap_or_else(|_| "null".to_string())
        .replace("</", "<\\/");
    let icons_json = embedded_icons_json();
    let html = INDEX_HTML
        .replace("/*__MACSUITES_FOUNDATION_CSS__*/", SHARED_GLASS_CSS)
        .replace("/*__MACSUITES_INITIAL_STATE__*/null", &initial_snapshot_json)
        .replace("/*__MACSUITES_ICONS__*/{}", &icons_json);

    let ipc_proxy = proxy.clone();
    let webview = WebViewBuilder::new()
        .with_transparent(true)
        .with_html(html)
        .with_ipc_handler(move |req| {
            let _ = ipc_proxy.send_event(UserEvent::Ipc(req.body().to_string()));
        })
        .build(&window)
        .map_err(|e| format!("create webview: {e}"))?;

    ms_window::install_glass_backdrop(
        &window,
        initial_settings.theme.surface,
        initial_settings.theme.appearance,
    );

    let tray_handles = build_menu_bar_tray(&proxy);

    // Lightweight background poll every 5s while window is open to keep Running dots live.
    let window_visible = Arc::new(AtomicBool::new(!start_hidden));
    let poll_visible = Arc::clone(&window_visible);
    let poll_proxy = proxy.clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_secs(5));
        if poll_visible.load(Ordering::Relaxed) {
            let _ = poll_proxy.send_event(UserEvent::LocalPoll);
        }
    });

    if initial_settings.auto_check_updates {
        engine.refresh_releases_async();
    }

    let engine_loop = Arc::clone(&engine);
    let visible_loop = Arc::clone(&window_visible);

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::NewEvents(StartCause::Init) => {
                let snap = engine_loop.snapshot();
                sync_tray_menu(&tray_handles, &snap);
                push_state(&webview, &snap);
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                if engine_loop.settings().keep_in_menu_bar {
                    window.set_visible(false);
                    visible_loop.store(false, Ordering::Relaxed);
                } else {
                    *control_flow = ControlFlow::Exit;
                }
            }
            Event::WindowEvent {
                event: WindowEvent::Resized(_),
                ..
            } => {
                ms_window::sync_backdrop_frame(&window);
            }
            Event::UserEvent(UserEvent::ShowWindow) => {
                ms_window::show_and_activate(&window);
                visible_loop.store(true, Ordering::Relaxed);
                engine_loop.scan_local_installs();
            }
            Event::UserEvent(UserEvent::LocalPoll) => {
                engine_loop.scan_local_installs();
            }
            Event::UserEvent(UserEvent::PushState) => {
                let snap = engine_loop.snapshot();
                ms_window::apply_window_appearance(
                    &window,
                    snap.settings.theme.surface,
                    snap.settings.theme.appearance,
                );
                sync_tray_menu(&tray_handles, &snap);
                push_state(&webview, &snap);
            }
            Event::UserEvent(UserEvent::TrayMenu(id)) => {
                if id == "open_launcher" {
                    ms_window::show_and_activate(&window);
                    visible_loop.store(true, Ordering::Relaxed);
                    engine_loop.scan_local_installs();
                } else if id == "check_updates" {
                    engine_loop.refresh_releases_async();
                } else if id == "quit" {
                    *control_flow = ControlFlow::Exit;
                } else if let Some(app_id) = id.strip_prefix("app:") {
                    let snap = engine_loop.snapshot();
                    let is_installed = snap
                        .apps
                        .iter()
                        .find(|a| a.id == app_id)
                        .and_then(|a| a.installed.as_ref())
                        .is_some();
                    if is_installed {
                        engine_loop.open_app(app_id);
                    } else {
                        ms_window::show_and_activate(&window);
                        visible_loop.store(true, Ordering::Relaxed);
                        let js = format!(
                            "window.__macsuitesFocusApp && window.__macsuitesFocusApp({:?});",
                            app_id
                        );
                        let _ = webview.evaluate_script(&js);
                    }
                }
            }
            Event::UserEvent(UserEvent::Ipc(raw)) => {
                if let Ok(cmd) = serde_json::from_str::<UiCommand>(&raw) {
                    handle_command(&engine_loop, &window, &webview, cmd);
                }
            }
            _ => {}
        }
    });
}

fn handle_command(
    engine: &LauncherEngine,
    window: &tao::window::Window,
    webview: &wry::WebView,
    cmd: UiCommand,
) {
    match cmd {
        UiCommand::Ready => {
            let snap = engine.snapshot();
            push_state(webview, &snap);
        }
        UiCommand::Refresh => engine.refresh_releases_async(),
        UiCommand::WindowDrag => {
            let _ = window.drag_window();
        }
        UiCommand::OpenApp { app_id } => engine.open_app(&app_id),
        UiCommand::QuitApp { app_id } => engine.quit_app(&app_id),
        UiCommand::RevealApp { app_id } => engine.reveal_app(&app_id),
        UiCommand::InstallApp { app_id, tag } => engine.start_install_or_update(&app_id, tag),
        UiCommand::CancelJob { app_id } => engine.cancel_job(&app_id),
        UiCommand::UninstallApp { app_id } => engine.uninstall_app(&app_id),
        UiCommand::OpenUrl { url } => engine.open_url(&url),
        UiCommand::SetAppearance { value } => engine.set_appearance(value),
        UiCommand::SetSurface { value } => engine.set_surface(value),
        UiCommand::SetOpacity { value } => engine.set_opacity(value),
        UiCommand::SetViewMode { value } => engine.set_view_mode(value),
        UiCommand::SetInstallScope { value } => engine.set_install_scope(value),
        UiCommand::SetAutoCheck { value } => engine.set_auto_check_updates(value),
        UiCommand::SetKeepInMenuBar { value } => engine.set_keep_in_menu_bar(value),
        UiCommand::SetLoginItem { value } => engine.set_login_item(value),
        UiCommand::MarkNoticesRead => engine.mark_all_notices_read(),
        UiCommand::DismissNotice { id } => engine.dismiss_notice(&id),
        UiCommand::DismissBanner => engine.dismiss_banner(),
    }
}

fn push_state(webview: &wry::WebView, snap: &UiSnapshot) {
    if let Ok(json) = serde_json::to_string(snap) {
        let js = format!("window.__macsuitesOnState && window.__macsuitesOnState({json});");
        let _ = webview.evaluate_script(&js);
    }
}

fn build_menu_bar_tray(proxy: &EventLoopProxy<UserEvent>) -> TrayHandles {
    let menu = Menu::new();
    let item_open = MenuItem::with_id("open_launcher", "Open MacSuites Launcher", true, None);
    let _ = menu.append(&item_open);
    let _ = menu.append(&PredefinedMenuItem::separator());

    let mut app_items = HashMap::new();
    for app in SUITE_APPS {
        let item = MenuItem::with_id(format!("app:{}", app.id), app.name, true, None);
        let _ = menu.append(&item);
        app_items.insert(app.id.to_string(), item);
    }

    let _ = menu.append(&PredefinedMenuItem::separator());
    let item_updates = MenuItem::with_id("check_updates", "Check for Updates", true, None);
    let _ = menu.append(&item_updates);
    let item_quit = MenuItem::with_id("quit", "Quit MacSuites", true, None);
    let _ = menu.append(&item_quit);

    let tray = render_macsuites_tray_icon().ok().and_then(|icon| {
        TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("MacSuites Launcher")
            .with_icon(icon)
            .with_icon_as_template(true)
            .build()
            .ok()
    });

    let menu_proxy = proxy.clone();
    std::thread::spawn(move || {
        let rx = MenuEvent::receiver();
        while let Ok(ev) = rx.recv() {
            let _ = menu_proxy.send_event(UserEvent::TrayMenu(ev.id.0));
        }
    });

    TrayHandles {
        _tray: tray,
        app_items,
        item_updates,
    }
}

fn sync_tray_menu(handles: &TrayHandles, snap: &UiSnapshot) {
    let mut update_count = 0usize;
    for app in &snap.apps {
        if app.status == AppStatus::UpdateAvailable {
            update_count += 1;
        }
        if let Some(item) = handles.app_items.get(&app.id) {
            let label = match (&app.installed, app.status) {
                (Some(inst), AppStatus::UpdateAvailable) => {
                    format!("{}  (v{} → Update)", app.name, inst.version)
                }
                (Some(inst), _) if inst.is_running => {
                    format!("● {}  (v{})", app.name, inst.version)
                }
                (Some(inst), _) => format!("{}  (v{})", app.name, inst.version),
                (None, _) => format!("{}  (Install…)", app.name),
            };
            item.set_text(label);
        }
    }

    if snap.checking_updates {
        handles.item_updates.set_text("Checking for Updates…");
    } else if update_count > 0 {
        handles
            .item_updates
            .set_text(format!("Check for Updates ({update_count} available)"));
    } else {
        handles.item_updates.set_text("Check for Updates");
    }
}

/// Renders a crisp 36x36 (@2x Retina) 2×2 rounded-square MacSuites mark for the macOS Menu Bar.
fn render_macsuites_tray_icon() -> Result<Icon, String> {
    let mut canvas = IconCanvas::new(36);
    // 2x2 suite grid mark: top-left solid, top-right solid, bottom-left solid, bottom-right outlined
    canvas.fill_rounded_rect(11.5, 11.5, 5.2, 5.2, 2.2);
    canvas.fill_rounded_rect(24.5, 11.5, 5.2, 5.2, 2.2);
    canvas.fill_rounded_rect(11.5, 24.5, 5.2, 5.2, 2.2);
    canvas.stroke_rounded_rect(24.5, 24.5, 4.6, 4.6, 2.0, 2.1);
    canvas.into_icon()
}
