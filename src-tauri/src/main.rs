#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod device;
mod discovery;
mod home;
mod store;
mod windows;

use std::sync::Arc;

use device::{Action, Failure, Kind};
use home::{Home, Snapshot, View};
use store::{Account, Store};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, WindowEvent};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};

/// Passed when Windows starts the app, which then stays in the tray.
const HIDDEN: &str = "--hidden";

type Shared<'a> = tauri::State<'a, Arc<Home>>;

#[tauri::command]
fn snapshot(home: Shared<'_>) -> Snapshot {
    home.snapshot()
}

/// Asks every device for its state. The answers arrive as `home` events.
#[tauri::command]
async fn refresh(home: Shared<'_>) -> Result<(), ()> {
    home.run_all(Action::Read, |_| true).await;
    Ok(())
}

#[tauri::command]
async fn refresh_device(home: Shared<'_>, id: String) -> Result<(), ()> {
    home.run(&id, Action::Read).await;
    Ok(())
}

#[tauri::command]
async fn set_brightness(home: Shared<'_>, id: String, value: u8) -> Result<(), ()> {
    home.run(&id, Action::Brightness(value)).await;
    Ok(())
}

#[tauri::command]
async fn set_power(home: Shared<'_>, id: String, on: bool) -> Result<(), ()> {
    home.run(&id, Action::Power(on)).await;
    Ok(())
}

/// Sends a `found` event for each device, and returns when the search ends.
#[tauri::command]
async fn discover(app: AppHandle) {
    discovery::search(|found| app.emit("found", found).is_ok()).await;
}

#[tauri::command]
async fn add_device(home: Shared<'_>, ip: String, account: Option<Account>) -> Result<(), Failure> {
    home.add(ip, account).await
}

#[tauri::command]
async fn sign_in(home: Shared<'_>, account: Account) -> Result<(), Failure> {
    home.sign_in(account).await
}

#[tauri::command]
fn remove_device(home: Shared<'_>, id: String) {
    home.remove(&id);
}

#[tauri::command]
fn sign_out(home: Shared<'_>) {
    home.sign_out();
}

#[tauri::command]
async fn open_settings(app: AppHandle, add: bool) {
    windows::hide_panel(&app);
    windows::show_settings(&app, add);
}

#[tauri::command]
async fn close_panel(app: AppHandle) {
    windows::hide_panel(&app);
}

#[tauri::command]
async fn resize_panel(app: AppHandle, height: f64) {
    windows::resize_panel(&app, height);
}

#[tauri::command]
async fn starts_with_windows(app: AppHandle) -> bool {
    app.autolaunch().is_enabled().unwrap_or(false)
}

/// Returns whether the app now starts with Windows.
#[tauri::command]
async fn start_with_windows(app: AppHandle, enabled: bool) -> bool {
    let autostart = app.autolaunch();
    let _ = if enabled {
        autostart.enable()
    } else {
        autostart.disable()
    };
    autostart.is_enabled().unwrap_or(false)
}

/// A plug may power anything, so the tray menu leaves plugs alone.
fn is_light(view: &View) -> bool {
    view.device.kind != Kind::Plug
}

fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    let menu = Menu::new(app)?;
    for (id, label) in [
        ("100", "All lights 100%"),
        ("75", "All lights 75%"),
        ("50", "All lights 50%"),
        ("25", "All lights 25%"),
        ("1", "All lights 1%"),
        ("off", "All lights off"),
    ] {
        menu.append(&MenuItem::with_id(app, id, label, true, None::<&str>)?)?;
    }
    menu.append(&PredefinedMenuItem::separator(app)?)?;
    menu.append(&MenuItem::with_id(
        app,
        "settings",
        "Settings",
        true,
        None::<&str>,
    )?)?;
    menu.append(&MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?)?;

    let mut tray = TrayIconBuilder::with_id(windows::TRAY)
        .tooltip("Lamplight")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state,
                rect,
                ..
            } = event
            {
                match button_state {
                    MouseButtonState::Down => windows::tray_pressed(tray.app_handle()),
                    MouseButtonState::Up => windows::tray_released(tray.app_handle(), rect),
                }
            }
        })
        .on_menu_event(|app, event| {
            let action = match event.id().as_ref() {
                "settings" => return windows::show_settings(app, false),
                "quit" => return app.exit(0),
                "off" => Action::Power(false),
                level => match level.parse() {
                    Ok(value) => Action::Brightness(value),
                    Err(_) => return,
                },
            };
            let app = app.clone();
            tauri::async_runtime::spawn(async move {
                let home = app.state::<Arc<Home>>().inner().clone();
                home.run_all(action, is_light).await;
                // The panel explains what went wrong.
                let failed = |view: &View| is_light(view) && view.failure.is_some();
                if home.snapshot().devices.iter().any(failed) {
                    windows::show_panel(&app);
                }
            });
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            windows::show_panel(app)
        }))
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec![HIDDEN]),
        ))
        .manage(windows::PanelState::default())
        .setup(|app| {
            // In the menu bar only, not in the Dock.
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let app = app.handle();
            let store = Store {
                service: "Lamplight",
                file: app.path().app_config_dir()?.join("devices.json"),
            };
            let emitter = app.clone();
            let home = Arc::new(Home::new(store, move |snapshot| {
                let _ = emitter.emit("home", snapshot);
            }));
            app.manage(home.clone());
            build_tray(app)?;

            if home.snapshot().devices.is_empty() {
                windows::show_settings(app, true);
            } else if !std::env::args().any(|argument| argument == HIDDEN) {
                windows::show_panel(app);
            }
            // Logging in now makes the first click as quick as the others.
            tauri::async_runtime::spawn(async move {
                home.run_all(Action::Read, |_| true).await;
            });
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() != windows::PANEL {
                return;
            }
            match event {
                // A click anywhere else puts the panel away.
                WindowEvent::Focused(false) => windows::hide_panel(window.app_handle()),
                WindowEvent::CloseRequested { api, .. } => {
                    api.prevent_close();
                    windows::hide_panel(window.app_handle());
                }
                _ => {}
            }
        })
        .invoke_handler(tauri::generate_handler![
            snapshot,
            refresh,
            refresh_device,
            set_brightness,
            set_power,
            discover,
            add_device,
            sign_in,
            remove_device,
            sign_out,
            open_settings,
            close_panel,
            resize_panel,
            starts_with_windows,
            start_with_windows
        ])
        .run(tauri::generate_context!())
        .expect("Lamplight could not start");
}
