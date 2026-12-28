#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg_attr(windows, path = "desktop_windows.rs")]
#[cfg_attr(target_os = "macos", path = "desktop_mac.rs")]
mod desktop;
mod device;
mod discovery;
#[cfg_attr(windows, path = "display_windows.rs")]
#[cfg_attr(target_os = "macos", path = "display_mac.rs")]
mod display;
mod home;
mod modes;
mod screens;
mod store;
mod windows;

use std::sync::Arc;

use device::{Action, Failure, Kind};
use home::{Home, Snapshot, View};
use modes::{Mode, Modes};
use screens::{Screen, Screens};
use store::{Account, Store};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, WindowEvent};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};
use tauri_plugin_dialog::DialogExt;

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
async fn set_brightness(app: AppHandle, home: Shared<'_>, id: String, value: u8) -> Result<(), ()> {
    lights_changed(&app, Some(value));
    home.run(&id, Action::Brightness(value)).await;
    Ok(())
}

#[tauri::command]
async fn set_power(app: AppHandle, home: Shared<'_>, id: String, on: bool) -> Result<(), ()> {
    if !is_plug(&home, &id) {
        lights_changed(&app, (!on).then_some(0));
    }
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
fn screens(screens: tauri::State<'_, Arc<Screens>>) -> Vec<Screen> {
    screens.snapshot()
}

/// Takes the mark off the mode that is on when its lights are changed by hand.
/// Without a level the light is only switched on.
fn lights_changed(app: &AppHandle, level: Option<u8>) {
    mode_changed(app, |mode| {
        mode.lights.is_some_and(|set| match level {
            Some(level) => set != level,
            None => set == 0,
        })
    });
}

fn mode_changed(app: &AppHandle, differs: impl Fn(&Mode) -> bool) {
    if app.state::<Arc<Modes>>().end_if(differs) {
        modes_changed(app);
    }
}

fn is_plug(home: &Home, id: &str) -> bool {
    let devices = home.snapshot().devices;
    devices
        .iter()
        .any(|view| view.device.id == id && !is_light(view))
}

/// Runs work that waits for a monitor or the desktop off the async threads.
async fn blocking(work: impl FnOnce() + Send + 'static) {
    let _ = tauri::async_runtime::spawn_blocking(work).await;
}

/// Asks every screen for its brightness. The answer is a `screens` event.
#[tauri::command]
async fn refresh_screens(screens: tauri::State<'_, Arc<Screens>>) -> Result<(), ()> {
    let screens = screens.inner().clone();
    blocking(move || screens.refresh()).await;
    Ok(())
}

#[tauri::command]
async fn set_screen(
    app: AppHandle,
    screens: tauri::State<'_, Arc<Screens>>,
    id: String,
    value: u8,
) -> Result<(), ()> {
    mode_changed(&app, |mode| mode.screens.is_some_and(|set| set != value));
    let screens = screens.inner().clone();
    blocking(move || screens.set(Some(&id), value)).await;
    Ok(())
}

#[tauri::command]
fn modes(modes: tauri::State<'_, Arc<Modes>>) -> modes::View {
    modes.view()
}

/// Shows the modes as they are now in the windows and the tray menu.
fn modes_changed(app: &AppHandle) {
    let _ = app.emit("modes", app.state::<Arc<Modes>>().view());
    if let (Some(tray), Ok(menu)) = (app.tray_by_id(windows::TRAY), tray_menu(app)) {
        let _ = tray.set_menu(Some(menu));
    }
}

#[tauri::command]
async fn save_mode(app: AppHandle, mode: Mode) {
    app.state::<Arc<Modes>>().save(mode);
    modes_changed(&app);
}

#[tauri::command]
async fn remove_mode(app: AppHandle, id: String) {
    app.state::<Arc<Modes>>().remove(&id);
    modes_changed(&app);
}

#[tauri::command]
async fn apply_mode(app: AppHandle, id: String) {
    let modes = app.state::<Arc<Modes>>().inner().clone();
    let Some(mode) = modes.choose(&id) else {
        return;
    };
    modes_changed(&app);
    let home = app.state::<Arc<Home>>().inner().clone();
    let screens = app.state::<Arc<Screens>>().inner().clone();
    let (lights, brightness) = (mode.lights, mode.screens);
    // All at once, so that a light that is offline holds nothing up.
    tokio::join!(
        async {
            if let Some(level) = lights {
                home.run_all(level_action(level), is_light).await;
            }
        },
        blocking(move || {
            if let Some(level) = brightness {
                screens.set(None, level);
            }
        }),
        blocking(move || modes.dress(&mode)),
    );
}

/// Lets the user pick a picture for a mode, and returns its path.
#[tauri::command]
async fn choose_picture(app: AppHandle) -> Option<String> {
    let mut dialog = app
        .dialog()
        .file()
        .add_filter("Pictures", &["jpg", "jpeg", "png", "bmp"]);
    if let Some(window) = app.get_webview_window(windows::SETTINGS) {
        dialog = dialog.set_parent(&window);
    }
    let path = dialog.blocking_pick_file()?.into_path().ok()?;
    Some(path.to_string_lossy().into_owned())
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

fn level_action(level: u8) -> Action {
    match level {
        0 => Action::Power(false),
        level => Action::Brightness(level),
    }
}

/// Marks the ids of modes in the tray menu.
const MODE: &str = "mode:";

fn tray_menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let menu = Menu::new(app)?;
    let modes = app.state::<Arc<Modes>>().view().modes;
    for mode in &modes {
        let id = format!("{MODE}{}", mode.id);
        menu.append(&MenuItem::with_id(app, id, &mode.name, true, None::<&str>)?)?;
    }
    if !modes.is_empty() {
        menu.append(&PredefinedMenuItem::separator(app)?)?;
    }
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
    Ok(menu)
}

fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    let menu = tray_menu(app)?;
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
            if let Some(id) = event.id().as_ref().strip_prefix(MODE) {
                tauri::async_runtime::spawn(apply_mode(app.clone(), id.to_string()));
                return;
            }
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
            let level = match action {
                Action::Brightness(level) => level,
                _ => 0,
            };
            lights_changed(&app, Some(level));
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
        .plugin(tauri_plugin_dialog::init())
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
            app.manage(Arc::new(Modes::load(app.path().app_config_dir()?)));
            let emitter = app.clone();
            let screens = Arc::new(Screens::new(move |list| {
                let _ = emitter.emit("screens", list);
            }));
            app.manage(screens.clone());
            let owner = app.clone();
            tauri::async_runtime::spawn_blocking(move || {
                screens.refresh();
                // A darkened picture is bright again after a restart.
                let now = screens.snapshot();
                mode_changed(&owner, |mode| {
                    mode.screens
                        .is_some_and(|set| now.iter().any(|screen| screen.brightness != set))
                });
            });
            build_tray(app)?;
            if let Some(panel) = app.get_webview_window(windows::PANEL) {
                windows::finish_edges(&panel);
            }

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
            screens,
            refresh_screens,
            set_screen,
            modes,
            save_mode,
            remove_mode,
            apply_mode,
            choose_picture,
            open_settings,
            close_panel,
            resize_panel,
            starts_with_windows,
            start_with_windows
        ])
        .run(tauri::generate_context!())
        .expect("Lamplight could not start");
}
