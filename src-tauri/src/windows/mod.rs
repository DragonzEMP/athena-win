use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, TrayIconBuilder, TrayIconEvent},
    App, AppHandle, Manager, WebviewUrl, WebviewWindowBuilder,
};

use crate::settings::Settings;

const OVERLAY_LABEL: &str = "overlay";
const SCREENSAVER_LABEL: &str = "screensaver";

pub fn setup_secondary_windows(app: &App, settings: &Settings) -> tauri::Result<()> {
    create_overlay_window(app.handle(), settings)?;
    create_screensaver_window(app.handle())?;
    Ok(())
}

pub fn create_overlay_window(app: &AppHandle, settings: &Settings) -> tauri::Result<()> {
    if app.get_webview_window(OVERLAY_LABEL).is_some() {
        return Ok(());
    }

    let (width, height, x, y) = monitor_geometry(app)?;

    let visible = settings.overlay_enabled && settings.start_overlay_on_launch;
    let builder = WebviewWindowBuilder::new(app, OVERLAY_LABEL, WebviewUrl::App("overlay.html".into()))
        .title("Athena Overlay")
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .focused(false)
        .focusable(false)
        .visible(visible)
        .resizable(false)
        .no_redirection_bitmap(true)
        .inner_size(width, height)
        .position(x, y);

    let window = builder.build()?;
    let _ = window.set_ignore_cursor_events(true);
    if visible {
        let _ = window.set_always_on_top(true);
    }
    Ok(())
}

pub fn create_screensaver_window(app: &AppHandle) -> tauri::Result<()> {
    if app.get_webview_window(SCREENSAVER_LABEL).is_some() {
        return Ok(());
    }

    WebviewWindowBuilder::new(app, SCREENSAVER_LABEL, WebviewUrl::App("screensaver.html".into()))
        .title("Athena Screensaver")
        .decorations(false)
        .fullscreen(true)
        .always_on_top(true)
        .visible(false)
        .focusable(true)
        .build()?;
    Ok(())
}

fn monitor_geometry(app: &AppHandle) -> tauri::Result<(f64, f64, f64, f64)> {
    if let Some(monitor) = app.primary_monitor()? {
        let size = monitor.size();
        let pos = monitor.position();
        Ok((
            size.width as f64,
            size.height as f64,
            pos.x as f64,
            pos.y as f64,
        ))
    } else {
        Ok((1920.0, 1080.0, 0.0, 0.0))
    }
}

pub fn set_overlay_visible(app: &AppHandle, visible: bool) -> tauri::Result<()> {
    if let Some(w) = app.get_webview_window(OVERLAY_LABEL) {
        if visible {
            let _ = w.show();
            let _ = w.set_always_on_top(true);
            let _ = w.set_ignore_cursor_events(true);
        } else {
            let _ = w.hide();
        }
    }
    Ok(())
}

pub fn open_screensaver(app: &AppHandle) -> tauri::Result<()> {
    if app.get_webview_window(SCREENSAVER_LABEL).is_none() {
        create_screensaver_window(app)?;
    }
    if let Some(w) = app.get_webview_window(SCREENSAVER_LABEL) {
        let _ = w.show();
        let _ = w.set_focus();
        let _ = w.set_always_on_top(true);
    }
    Ok(())
}

pub fn close_screensaver(app: &AppHandle) -> tauri::Result<()> {
    if let Some(w) = app.get_webview_window(SCREENSAVER_LABEL) {
        let _ = w.hide();
    }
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
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.set_focus();
    }
}

fn focus_main(app: &AppHandle) {
    focus_main_public(app);
}