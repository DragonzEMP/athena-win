use std::thread;
use std::time::Duration;

use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, TrayIconBuilder, TrayIconEvent},
    App, AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, Monitor, WebviewUrl,
    WebviewWindow, WebviewWindowBuilder,
};

use crate::settings::{MonitorTarget, Settings};

const OVERLAY_LABEL: &str = "overlay";
const SCREENSAVER_LABEL: &str = "screensaver";
const BLACKOUT_LABEL_PREFIX: &str = "screensaver-blackout-";

pub fn setup_secondary_windows(app: &App, settings: &Settings) -> tauri::Result<()> {
    create_overlay_window(app.handle(), settings)?;
    create_screensaver_window(app.handle())?;
    Ok(())
}

pub fn create_overlay_window(app: &AppHandle, settings: &Settings) -> tauri::Result<()> {
    if app.get_webview_window(OVERLAY_LABEL).is_some() {
        return Ok(());
    }

    let (width, height, x, y) = overlay_geometry(app, settings.monitor_target)?;

    let builder = WebviewWindowBuilder::new(app, OVERLAY_LABEL, WebviewUrl::App("overlay.html".into()))
        .title("Athena Overlay")
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .focused(false)
        .focusable(false)
        .visible(false)
        .resizable(false)
        .inner_size(width, height)
        .position(x, y);

    let window = builder.build()?;
    apply_overlay_pass_through(&window);
    Ok(())
}

fn apply_overlay_pass_through(window: &WebviewWindow) {
    let _ = window.set_ignore_cursor_events(true);
}

pub fn create_screensaver_window(app: &AppHandle) -> tauri::Result<()> {
    if app.get_webview_window(SCREENSAVER_LABEL).is_some() {
        return Ok(());
    }

    WebviewWindowBuilder::new(app, SCREENSAVER_LABEL, WebviewUrl::App("screensaver.html".into()))
        .title("Athena Screensaver")
        .decorations(false)
        .fullscreen(false)
        .always_on_top(true)
        .visible(false)
        .focusable(true)
        .skip_taskbar(true)
        .inner_size(1280.0, 720.0)
        .build()?;
    Ok(())
}

fn monitor_logical_rect(monitor: &Monitor) -> (f64, f64, f64, f64) {
    let scale = monitor.scale_factor();
    let size = monitor.size().to_logical::<f64>(scale);
    let pos = monitor.position().to_logical(scale);
    (size.width, size.height, pos.x, pos.y)
}

fn monitors_equal(a: &Monitor, b: &Monitor) -> bool {
    a.position() == b.position() && a.size() == b.size()
}

fn resolve_target_monitor(app: &AppHandle, target: MonitorTarget) -> tauri::Result<Option<Monitor>> {
    match target {
        MonitorTarget::Primary => app.primary_monitor(),
        MonitorTarget::Cursor => resolve_cursor_monitor(app),
        MonitorTarget::Secondary => resolve_secondary_monitor(app),
        MonitorTarget::All => app.primary_monitor(),
    }
}

fn resolve_secondary_monitor(app: &AppHandle) -> tauri::Result<Option<Monitor>> {
    let monitors = app.available_monitors()?;
    let primary = app.primary_monitor()?;
    if let Some(ref p) = primary {
        if let Some(sec) = monitors.iter().find(|m| !monitors_equal(p, m)) {
            return Ok(Some(sec.clone()));
        }
    }
    Ok(primary.or_else(|| monitors.into_iter().next()))
}

fn resolve_cursor_monitor(app: &AppHandle) -> tauri::Result<Option<Monitor>> {
    if let Ok(pos) = app.cursor_position() {
        if let Some(m) = app.monitor_from_point(pos.x, pos.y)? {
            return Ok(Some(m));
        }
    }
    if let Some(main) = app.get_webview_window("main") {
        if let Ok(Some(m)) = main.current_monitor() {
            return Ok(Some(m));
        }
    }
    app.primary_monitor()
}

fn overlay_geometry(app: &AppHandle, target: MonitorTarget) -> tauri::Result<(f64, f64, f64, f64)> {
    if target == MonitorTarget::All {
        return union_monitor_geometry(app);
    }
    if let Some(monitor) = resolve_target_monitor(app, target)? {
        return Ok(monitor_logical_rect(&monitor));
    }
    Ok((1920.0, 1080.0, 0.0, 0.0))
}

fn union_monitor_geometry(app: &AppHandle) -> tauri::Result<(f64, f64, f64, f64)> {
    let monitors = app.available_monitors()?;
    if monitors.is_empty() {
        return Ok((1920.0, 1080.0, 0.0, 0.0));
    }
    let mut min_x = f64::MAX;
    let mut min_y = f64::MAX;
    let mut max_x = f64::MIN;
    let mut max_y = f64::MIN;
    for monitor in &monitors {
        let (w, h, x, y) = monitor_logical_rect(monitor);
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x + w);
        max_y = max_y.max(y + h);
    }
    Ok((max_x - min_x, max_y - min_y, min_x, min_y))
}

fn place_on_monitor(window: &WebviewWindow, monitor: &Monitor) -> tauri::Result<()> {
    let (width, height, x, y) = monitor_logical_rect(monitor);
    let _ = window.set_fullscreen(false);
    let _ = window.set_size(LogicalSize::new(width, height));
    let _ = window.set_position(LogicalPosition::new(x, y));
    Ok(())
}

fn hide_blackout_windows(app: &AppHandle) {
    for label in app.webview_windows().keys().cloned().collect::<Vec<_>>() {
        if label.starts_with(BLACKOUT_LABEL_PREFIX) {
            if let Some(w) = app.get_webview_window(&label) {
                let _ = w.set_always_on_top(false);
                let _ = w.hide();
            }
        }
    }
}

fn hide_overlay_for_screensaver(app: &AppHandle) {
    if let Some(w) = app.get_webview_window(OVERLAY_LABEL) {
        let _ = w.hide();
    }
}

fn focus_screensaver_if_visible(app: &AppHandle) {
    if let Some(w) = app.get_webview_window(SCREENSAVER_LABEL) {
        if w.is_visible().unwrap_or(false) {
            let _ = w.set_focus();
        }
    }
}

fn schedule_screensaver_focus(app: &AppHandle) {
    const DELAYS_MS: &[u64] = &[0, 80, 200, 500, 900];
    for &delay in DELAYS_MS {
        let app_bg = app.clone();
        thread::spawn(move || {
            if delay > 0 {
                thread::sleep(Duration::from_millis(delay));
            }
            focus_screensaver_if_visible(&app_bg);
        });
    }
}

fn emit_screensaver_opened(app: &AppHandle) {
    if let Some(w) = app.get_webview_window(SCREENSAVER_LABEL) {
        let _ = w.emit("screensaver-opened", ());
    }
    for label in app.webview_windows().keys().cloned().collect::<Vec<_>>() {
        if label.starts_with(BLACKOUT_LABEL_PREFIX) {
            if let Some(w) = app.get_webview_window(&label) {
                if w.is_visible().unwrap_or(false) {
                    let _ = w.emit("screensaver-opened", ());
                }
            }
        }
    }
}

fn ensure_blackout_window(app: &AppHandle, index: usize, monitor: &Monitor) -> tauri::Result<()> {
    let label = format!("{BLACKOUT_LABEL_PREFIX}{index}");
    if app.get_webview_window(&label).is_none() {
        let (width, height, x, y) = monitor_logical_rect(monitor);
        WebviewWindowBuilder::new(app, &label, WebviewUrl::App("blackout.html".into()))
            .title("Athena Blackout")
            .decorations(false)
            .transparent(true)
            .shadow(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .focused(false)
            .focusable(true)
            .visible(false)
            .resizable(false)
            .inner_size(width, height)
            .position(x, y)
            .build()?;
    }
    if let Some(w) = app.get_webview_window(&label) {
        place_on_monitor(&w, monitor)?;
        let _ = w.set_always_on_top(true);
        let _ = w.show();
    }
    Ok(())
}

pub fn sync_overlay_monitor(app: &AppHandle) -> tauri::Result<()> {
    let settings = app.state::<crate::AppState>().settings.get();
    if !settings.overlay_enabled {
        return Ok(());
    }
    if let Some(w) = app.get_webview_window(OVERLAY_LABEL) {
        if w.is_visible().unwrap_or(false) {
            let (width, height, x, y) = overlay_geometry(app, settings.monitor_target)?;
            let _ = w.set_size(LogicalSize::new(width, height));
            let _ = w.set_position(LogicalPosition::new(x, y));
            apply_overlay_pass_through(&w);
        }
    }
    Ok(())
}

pub fn set_overlay_visible(app: &AppHandle, visible: bool) -> tauri::Result<()> {
    if let Some(w) = app.get_webview_window(OVERLAY_LABEL) {
        if visible {
            let settings = app.state::<crate::AppState>().settings.get();
            let (width, height, x, y) = overlay_geometry(app, settings.monitor_target)?;
            let _ = w.set_size(LogicalSize::new(width, height));
            let _ = w.set_position(LogicalPosition::new(x, y));
            let _ = w.show();
            let _ = w.set_always_on_top(true);
            apply_overlay_pass_through(&w);
            ensure_main_visible(app);
        } else {
            let _ = w.hide();
            ensure_main_visible(app);
        }
    }
    Ok(())
}

/// Show, unminimize, and focus the main player window.
pub fn ensure_main_visible(app: &AppHandle) {
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.unminimize();
        let _ = main.show();
        let _ = main.set_focus();
    }
}

fn schedule_main_window_focus(app: &AppHandle) {
    const DELAYS_MS: &[u64] = &[0, 80, 200, 500, 900];
    for &delay in DELAYS_MS {
        let app_bg = app.clone();
        thread::spawn(move || {
            if delay > 0 {
                thread::sleep(Duration::from_millis(delay));
            }
            ensure_main_visible(&app_bg);
        });
    }
}

/// Focus main and optionally show overlay after the player webview can invoke commands.
pub fn finish_startup(app: &AppHandle, settings: &Settings) -> tauri::Result<()> {
    schedule_main_window_focus(app);

    let show_overlay = settings.overlay_enabled && settings.start_overlay_on_launch;
    if show_overlay {
        let app_bg = app.clone();
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(400));
            let _ = set_overlay_visible(&app_bg, true);
            thread::sleep(Duration::from_millis(150));
            ensure_main_visible(&app_bg);
        });
    }

    Ok(())
}

fn open_screensaver_single(app: &AppHandle, target: MonitorTarget) -> tauri::Result<()> {
    hide_overlay_for_screensaver(app);
    hide_blackout_windows(app);
    if app.get_webview_window(SCREENSAVER_LABEL).is_none() {
        create_screensaver_window(app)?;
    }
    let monitor = resolve_target_monitor(app, target)?;
    if let Some(w) = app.get_webview_window(SCREENSAVER_LABEL) {
        if let Some(ref m) = monitor {
            place_on_monitor(&w, m)?;
        }
        let _ = w.unminimize();
        let _ = w.set_always_on_top(true);
        let _ = w.show();
        emit_screensaver_opened(app);
        schedule_screensaver_focus(app);
    }
    Ok(())
}

fn open_screensaver_all_monitors(app: &AppHandle) -> tauri::Result<()> {
    hide_overlay_for_screensaver(app);

    let monitors = app.available_monitors()?;
    if monitors.is_empty() {
        return open_screensaver_single(app, MonitorTarget::Primary);
    }

    let primary = app.primary_monitor()?.or_else(|| monitors.first().cloned());

    if app.get_webview_window(SCREENSAVER_LABEL).is_none() {
        create_screensaver_window(app)?;
    }

    let mut blackout_index = 0usize;
    for monitor in &monitors {
        let on_primary = primary
            .as_ref()
            .map(|p| monitors_equal(p, monitor))
            .unwrap_or(false);

        if on_primary {
            if let Some(w) = app.get_webview_window(SCREENSAVER_LABEL) {
                place_on_monitor(&w, monitor)?;
                let _ = w.unminimize();
                let _ = w.set_always_on_top(true);
                let _ = w.show();
            }
        } else {
            ensure_blackout_window(app, blackout_index, monitor)?;
            blackout_index += 1;
        }
    }

    emit_screensaver_opened(app);
    schedule_screensaver_focus(app);

    // Hide blackouts that are no longer needed (monitor count shrunk).
    for label in app.webview_windows().keys().cloned().collect::<Vec<_>>() {
        if label.starts_with(BLACKOUT_LABEL_PREFIX) {
            if let Ok(idx) = label[BLACKOUT_LABEL_PREFIX.len()..].parse::<usize>() {
                if idx >= blackout_index {
                    if let Some(w) = app.get_webview_window(&label) {
                        let _ = w.hide();
                    }
                }
            }
        }
    }

    Ok(())
}

pub fn open_screensaver(app: &AppHandle) -> tauri::Result<()> {
    let settings = app.state::<crate::AppState>().settings.get();
    match settings.monitor_target {
        MonitorTarget::All => open_screensaver_all_monitors(app),
        target => open_screensaver_single(app, target),
    }
}

pub fn close_screensaver(app: &AppHandle) -> tauri::Result<()> {
    if let Some(w) = app.get_webview_window(SCREENSAVER_LABEL) {
        let _ = w.set_fullscreen(false);
        let _ = w.set_always_on_top(false);
        let _ = w.hide();
    }
    hide_blackout_windows(app);

    let settings = app.state::<crate::AppState>().settings.get();
    if settings.overlay_enabled {
        let _ = set_overlay_visible(app, true);
    }
    ensure_main_visible(app);
    Ok(())
}

pub fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    let show_i = MenuItem::with_id(app, "show", "Show Athena", true, None::<&str>)?;
    let toggle_overlay_i =
        MenuItem::with_id(app, "toggle_overlay", "Toggle Overlay", true, None::<&str>)?;
    let screensaver_i = MenuItem::with_id(app, "screensaver", "Open Screensaver", true, None::<&str>)?;
    let quit_i = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show_i, &toggle_overlay_i, &screensaver_i, &quit_i])?;

    let icon = app.default_window_icon().cloned();

    let _tray = TrayIconBuilder::with_id("main-tray")
        .icon(icon.expect("app icon"))
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => focus_main(app),
            "toggle_overlay" => {
                let enabled = app.state::<crate::AppState>();
                let current = enabled.settings.get().overlay_enabled;
                let _ = crate::windows::toggle_overlay(app, !current);
            }
            "screensaver" => {
                let _ = open_screensaver(app);
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                ..
            } = event
            {
                focus_main(tray.app_handle());
            }
        })
        .build(app)?;

    Ok(())
}

pub fn toggle_overlay(app: &AppHandle, enabled: bool) -> tauri::Result<()> {
    let state = app.state::<crate::AppState>();
    let _ = state
        .settings
        .update(app, crate::settings::SettingsPatch {
            overlay_enabled: Some(enabled),
            ..Default::default()
        });
    set_overlay_visible(app, enabled)
}

pub fn focus_main_public(app: &AppHandle) {
    focus_main(app);
}

fn focus_main(app: &AppHandle) {
    ensure_main_visible(app);
}