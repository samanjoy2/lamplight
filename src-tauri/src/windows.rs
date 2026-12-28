//! The panel that opens at the tray icon, and the settings window.

use std::sync::Mutex;
use std::time::{Duration, Instant};

#[cfg(target_os = "macos")]
use tauri::window::{Effect, EffectState, EffectsBuilder};
use tauri::{
    AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, Rect, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};

pub const PANEL: &str = "panel";
pub const SETTINGS: &str = "settings";
pub const TRAY: &str = "tray";

/// The gap between the panel and the edges of the screen, in logical pixels.
const MARGIN: f64 = 12.0;
pub const PANEL_WIDTH: f64 = 340.0;
/// A click on the tray icon first takes the focus from the panel, which hides
/// it. A panel hidden this recently was closed by that same click.
const SAME_CLICK: Duration = Duration::from_millis(300);

#[derive(Default)]
pub struct PanelState {
    hidden_at: Mutex<Option<Instant>>,
    /// Whether the panel was open when the mouse went down on the icon.
    was_open: Mutex<bool>,
    /// The icon that the panel was last opened at.
    icon: Mutex<Option<Rect>>,
}

fn panel(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window(PANEL)
}

/// Windows gives a window without a title bar square corners and a light
/// frame. This asks for the ones that its own menus have.
pub fn finish_edges(window: &WebviewWindow) {
    #[cfg(windows)]
    if let Ok(handle) = window.hwnd() {
        use ::windows::Win32::Foundation::HWND;
        use ::windows::Win32::Graphics::Dwm::*;
        let set = |attribute, value: u32| unsafe {
            let value = (&raw const value).cast();
            let _ = DwmSetWindowAttribute(HWND(handle.0), attribute, value, 4);
        };
        set(DWMWA_USE_IMMERSIVE_DARK_MODE, 1);
        set(DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND.0 as u32);
        set(DWMWA_BORDER_COLOR, 0x0045_403E);
    }
    #[cfg(not(windows))]
    let _ = window;
}

pub fn hide_panel(app: &AppHandle) {
    if let Some(panel) = panel(app)
        && panel.is_visible().unwrap_or(false)
    {
        let _ = panel.hide();
        let _ = panel.emit("panel-hidden", ());
        *app.state::<PanelState>().hidden_at.lock().unwrap() = Some(Instant::now());
    }
}

pub fn tray_pressed(app: &AppHandle) {
    let state = app.state::<PanelState>();
    let just_hidden = state
        .hidden_at
        .lock()
        .unwrap()
        .is_some_and(|at| at.elapsed() < SAME_CLICK);
    let visible = panel(app).is_some_and(|panel| panel.is_visible().unwrap_or(false));
    *state.was_open.lock().unwrap() = visible || just_hidden;
}

pub fn tray_released(app: &AppHandle, icon: Rect) {
    if *app.state::<PanelState>().was_open.lock().unwrap() {
        hide_panel(app);
    } else {
        open_panel(app, Some(icon));
    }
}

pub fn show_panel(app: &AppHandle) {
    let icon = app
        .tray_by_id(TRAY)
        .and_then(|tray| tray.rect().ok().flatten());
    open_panel(app, icon);
}

fn open_panel(app: &AppHandle, icon: Option<Rect>) {
    let Some(panel) = panel(app) else { return };
    *app.state::<PanelState>().icon.lock().unwrap() = icon;
    let _ = place(&panel, icon);
    let _ = panel.emit("panel-shown", ());
    let _ = panel.show();
    let _ = panel.set_focus();
}

/// Makes the panel as tall as what it shows, keeping it beside the taskbar.
pub fn resize_panel(app: &AppHandle, height: f64) {
    let Some(panel) = panel(app) else { return };
    let _ = panel.set_size(LogicalSize::new(PANEL_WIDTH, height));
    let icon = *app.state::<PanelState>().icon.lock().unwrap();
    let _ = place(&panel, icon);
}

/// Centres the panel on the icon, then moves it inside the part of the screen
/// that the taskbar leaves free. That puts it right beside the taskbar,
/// whichever edge the taskbar is on.
fn place(panel: &WebviewWindow, icon: Option<Rect>) -> tauri::Result<()> {
    let icon = icon.map(|icon| {
        let position = icon.position.to_physical::<f64>(1.0);
        let size = icon.size.to_physical::<f64>(1.0);
        (
            position.x + size.width / 2.0,
            position.y + size.height / 2.0,
        )
    });
    let monitor = match icon {
        Some((x, y)) => panel.monitor_from_point(x, y)?,
        None => None,
    };
    let Some(monitor) = monitor.or(panel.primary_monitor()?) else {
        return Ok(());
    };

    let area = monitor.work_area();
    let (left, top) = (f64::from(area.position.x), f64::from(area.position.y));
    let (right, bottom) = (
        left + f64::from(area.size.width),
        top + f64::from(area.size.height),
    );
    let (x, y) = icon.unwrap_or((right, bottom));

    // Moving first gives the panel the scale of the screen it will be on.
    panel.set_position(PhysicalPosition::new(left, top))?;
    let size = panel.outer_size()?;
    let (width, height) = (f64::from(size.width), f64::from(size.height));
    let margin = MARGIN * monitor.scale_factor();
    panel.set_position(PhysicalPosition::new(
        fit(x - width / 2.0, left + margin, right - width - margin),
        fit(y - height / 2.0, top + margin, bottom - height - margin),
    ))
}

fn fit(value: f64, low: f64, high: f64) -> f64 {
    value.min(high).max(low)
}

/// Opens the settings, or brings them to the front, with the search for new
/// devices already open when `add` is set. The window is built from a
/// task because building one inside an event handler hangs on Windows.
pub fn show_settings(app: &AppHandle, add: bool) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Some(window) = app.get_webview_window(SETTINGS) {
            let _ = window.unminimize();
            let _ = window.set_focus();
            if add {
                let _ = app.emit("show-add", ());
            }
            return;
        }
        let page = if add { "index.html#add" } else { "index.html" };
        let window = WebviewWindowBuilder::new(&app, SETTINGS, WebviewUrl::App(page.into()))
            .title("Lamplight settings")
            .inner_size(460.0, 680.0)
            .theme(Some(tauri::Theme::Dark))
            .transparent(true)
            .resizable(false)
            .maximizable(false)
            .center();
        #[cfg(not(target_os = "macos"))]
        let window = window.decorations(false);
        // Keeps the Mac's own window buttons, on top of the glass.
        #[cfg(target_os = "macos")]
        let window = window
            .title_bar_style(tauri::TitleBarStyle::Overlay)
            .hidden_title(true);
        if let Ok(window) = window.build() {
            let _ = window.set_theme(Some(tauri::Theme::Dark));
            finish_edges(&window);
            // Windows would back a window this large with flat light grey, so
            // there the page paints its own dark glass.
            #[cfg(target_os = "macos")]
            let _ = window.set_effects(
                EffectsBuilder::new()
                    .effect(Effect::Popover)
                    .state(EffectState::Active)
                    .build(),
            );
            let _ = window.set_focus();
        }
    });
}
