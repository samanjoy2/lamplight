//! Monitors on Windows: a laptop's own screen through its driver, others
//! through the display cable (DDC/CI), and a dark layer for the rest.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock, mpsc};
use std::time::Duration;

use ::windows::Win32::Devices::Display::*;
use ::windows::Win32::Foundation::*;
use ::windows::Win32::Graphics::Gdi::*;
use ::windows::Win32::Storage::FileSystem::*;
use ::windows::Win32::System::IO::DeviceIoControl;
use ::windows::Win32::System::LibraryLoader::GetModuleHandleW;
use ::windows::Win32::System::Threading::GetCurrentThreadId;
use ::windows::Win32::UI::WindowsAndMessaging::*;
use ::windows::core::{BOOL, HSTRING, w};

use crate::screens::Method;

/// The monitor's brightness, in the list of settings that DDC/CI defines.
const BRIGHTNESS: u8 = 0x10;
const QUERY_BRIGHTNESS: u32 = 0x23_0498;
const SET_BRIGHTNESS: u32 = 0x23_049C;
/// Applies both on battery and on mains power.
const POLICY_BOTH: u8 = 3;
/// Monitors drop requests that follow each other too closely.
const PAUSE: Duration = Duration::from_millis(50);

pub struct Monitor {
    pub id: String,
    pub name: String,
    handle: HMONITOR,
    area: RECT,
    built_in: bool,
}

struct Target {
    path: String,
    name: String,
    built_in: bool,
}

fn text(wide: &[u16]) -> String {
    let end = wide.iter().position(|&unit| unit == 0);
    String::from_utf16_lossy(&wide[..end.unwrap_or(wide.len())])
}

/// What is connected to each of the desktop's displays, by its GDI name.
fn targets() -> HashMap<String, Target> {
    let mut found = HashMap::new();
    let (mut path_count, mut mode_count) = (0, 0);
    unsafe {
        if GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut path_count, &mut mode_count)
            != ERROR_SUCCESS
        {
            return found;
        }
        let mut paths = vec![DISPLAYCONFIG_PATH_INFO::default(); path_count as usize];
        let mut modes = vec![DISPLAYCONFIG_MODE_INFO::default(); mode_count as usize];
        if QueryDisplayConfig(
            QDC_ONLY_ACTIVE_PATHS,
            &mut path_count,
            paths.as_mut_ptr(),
            &mut mode_count,
            modes.as_mut_ptr(),
            None,
        ) != ERROR_SUCCESS
        {
            return found;
        }
        for path in &paths[..path_count as usize] {
            let mut source = DISPLAYCONFIG_SOURCE_DEVICE_NAME::default();
            source.header.r#type = DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME;
            source.header.size = size_of_val(&source) as u32;
            source.header.adapterId = path.sourceInfo.adapterId;
            source.header.id = path.sourceInfo.id;
            let mut target = DISPLAYCONFIG_TARGET_DEVICE_NAME::default();
            target.header.r#type = DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME;
            target.header.size = size_of_val(&target) as u32;
            target.header.adapterId = path.targetInfo.adapterId;
            target.header.id = path.targetInfo.id;
            if DisplayConfigGetDeviceInfo(&mut source.header) != 0
                || DisplayConfigGetDeviceInfo(&mut target.header) != 0
            {
                continue;
            }
            let built_in = [
                DISPLAYCONFIG_OUTPUT_TECHNOLOGY_INTERNAL,
                DISPLAYCONFIG_OUTPUT_TECHNOLOGY_LVDS,
                DISPLAYCONFIG_OUTPUT_TECHNOLOGY_DISPLAYPORT_EMBEDDED,
                DISPLAYCONFIG_OUTPUT_TECHNOLOGY_UDI_EMBEDDED,
            ]
            .contains(&target.outputTechnology);
            found
                .entry(text(&source.viewGdiDeviceName))
                .or_insert(Target {
                    path: text(&target.monitorDevicePath),
                    name: text(&target.monitorFriendlyDeviceName),
                    built_in,
                });
        }
    }
    found
}

pub fn monitors() -> Vec<Monitor> {
    unsafe extern "system" fn collect(
        handle: HMONITOR,
        _: HDC,
        _: *mut RECT,
        list: LPARAM,
    ) -> BOOL {
        unsafe { (*(list.0 as *mut Vec<HMONITOR>)).push(handle) };
        true.into()
    }
    let mut handles: Vec<HMONITOR> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(collect), LPARAM(&raw mut handles as isize));
    }

    let mut targets = targets();
    handles
        .into_iter()
        .filter_map(|handle| {
            let mut info = MONITORINFOEXW::default();
            info.monitorInfo.cbSize = size_of_val(&info) as u32;
            if !unsafe { GetMonitorInfoW(handle, (&raw mut info).cast()) }.as_bool() {
                return None;
            }
            let device = text(&info.szDevice);
            let target = targets.remove(&device);
            let built_in = target.as_ref().is_some_and(|target| target.built_in);
            let name = target.as_ref().map(|target| target.name.clone());
            Some(Monitor {
                id: target
                    .map(|target| target.path)
                    .filter(|path| !path.is_empty())
                    .unwrap_or(device),
                name: match name.filter(|name| !name.is_empty()) {
                    _ if built_in => "Built-in screen".into(),
                    Some(name) => name,
                    None => "Monitor".into(),
                },
                handle,
                area: info.monitorInfo.rcMonitor,
                built_in,
            })
        })
        .collect()
}

impl Monitor {
    /// Asks up to `tries` times, because monitors now and then miss a request.
    pub fn read(&self, tries: u32) -> Option<(Method, u8)> {
        if self.built_in
            && let Some(level) = self.driver_level()
        {
            return Some((Method::BuiltIn, level));
        }
        let (level, max) = self.over_cable(|monitor| retry(tries, || read_ddc(monitor)))?;
        let percent = (f64::from(level) * 100.0 / f64::from(max)).round();
        Some((Method::Cable, percent.clamp(1.0, 100.0) as u8))
    }

    pub fn write(&self, method: Method, level: u8) -> bool {
        match method {
            Method::BuiltIn => self.set_driver_level(level),
            Method::Cable => self
                .over_cable(|monitor| {
                    let (_, max) = retry(4, || read_ddc(monitor))?;
                    std::thread::sleep(PAUSE);
                    let value = (f64::from(level) * f64::from(max) / 100.0).round() as u32;
                    retry(4, || {
                        (unsafe { SetVCPFeature(monitor, BRIGHTNESS, value) } != 0).then_some(())
                    })
                })
                .is_some(),
            Method::Overlay => false,
        }
    }

    /// Runs `ask` on every monitor behind this part of the desktop, which is
    /// more than one when they show the same picture.
    fn over_cable<T>(&self, ask: impl Fn(HANDLE) -> Option<T>) -> Option<T> {
        unsafe {
            let mut count = 0;
            GetNumberOfPhysicalMonitorsFromHMONITOR(self.handle, &mut count).ok()?;
            let mut list = vec![PHYSICAL_MONITOR::default(); count as usize];
            GetPhysicalMonitorsFromHMONITOR(self.handle, &mut list).ok()?;
            let mut answer = None;
            for monitor in &list {
                let result = ask(monitor.hPhysicalMonitor);
                answer = answer.or(result);
            }
            let _ = DestroyPhysicalMonitors(&list);
            answer
        }
    }

    fn driver<T>(&self, ask: impl FnOnce(HANDLE) -> Option<T>) -> Option<T> {
        unsafe {
            let file = CreateFileW(
                &HSTRING::from(&self.id),
                (GENERIC_READ | GENERIC_WRITE).0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                None,
                OPEN_EXISTING,
                FILE_FLAGS_AND_ATTRIBUTES(0),
                None,
            )
            .ok()?;
            let answer = ask(file);
            let _ = CloseHandle(file);
            answer
        }
    }

    fn driver_level(&self) -> Option<u8> {
        self.driver(|file| {
            // The policy, then the levels on mains power and on battery.
            let mut answer = [0u8; 3];
            let mut size = 0;
            unsafe {
                DeviceIoControl(
                    file,
                    QUERY_BRIGHTNESS,
                    None,
                    0,
                    Some(answer.as_mut_ptr().cast()),
                    answer.len() as u32,
                    Some(&mut size),
                    None,
                )
            }
            .ok()?;
            let level = if answer[0] == 2 { answer[2] } else { answer[1] };
            Some(level.clamp(1, 100))
        })
    }

    fn set_driver_level(&self, level: u8) -> bool {
        self.driver(|file| {
            let wanted = [POLICY_BOTH, level, level];
            let mut size = 0;
            unsafe {
                DeviceIoControl(
                    file,
                    SET_BRIGHTNESS,
                    Some(wanted.as_ptr().cast()),
                    wanted.len() as u32,
                    None,
                    0,
                    Some(&mut size),
                    None,
                )
            }
            .ok()
        })
        .is_some()
    }
}

fn retry<T>(tries: u32, ask: impl Fn() -> Option<T>) -> Option<T> {
    for attempt in 0..tries {
        if attempt > 0 {
            std::thread::sleep(PAUSE);
        }
        if let Some(answer) = ask() {
            return Some(answer);
        }
    }
    None
}

/// The current brightness and the highest one.
fn read_ddc(monitor: HANDLE) -> Option<(u32, u32)> {
    let (mut level, mut max) = (0, 0);
    let answered = unsafe {
        GetVCPFeatureAndVCPFeatureReply(monitor, BRIGHTNESS, None, &mut level, Some(&mut max))
    };
    (answered != 0 && max > 0).then_some((level, max))
}

/// The dark layers that should be on screen: where, and how dark.
static LAYERS: Mutex<Vec<(RECT, u8)>> = Mutex::new(Vec::new());
const CHANGED: u32 = WM_APP + 1;

/// Puts a dark layer over each monitor in the list and removes all others.
pub fn dim(monitors: &[(&Monitor, f64)]) {
    static THREAD: OnceLock<u32> = OnceLock::new();
    let layers: Vec<_> = monitors
        .iter()
        .map(|(monitor, darkness)| (monitor.area, (darkness * 255.0).round() as u8))
        .filter(|(_, alpha)| *alpha > 0)
        .collect();
    if layers.is_empty() && THREAD.get().is_none() {
        return;
    }
    *LAYERS.lock().unwrap() = layers;
    let thread = *THREAD.get_or_init(|| {
        let (ready, started) = mpsc::channel();
        std::thread::spawn(move || run_layers(ready));
        started.recv().unwrap_or(0)
    });
    unsafe {
        let _ = PostThreadMessageW(thread, CHANGED, WPARAM(0), LPARAM(0));
    }
}

unsafe extern "system" fn layer_events(
    window: HWND,
    message: u32,
    first: WPARAM,
    second: LPARAM,
) -> LRESULT {
    unsafe { DefWindowProcW(window, message, first, second) }
}

/// Owns the layers. Windows are tied to the thread that made them.
fn run_layers(ready: mpsc::Sender<u32>) {
    unsafe {
        let instance = GetModuleHandleW(None).unwrap_or_default();
        let class = w!("LamplightLayer");
        RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(layer_events),
            hInstance: instance.into(),
            lpszClassName: class,
            hbrBackground: HBRUSH(GetStockObject(BLACK_BRUSH).0),
            ..Default::default()
        });
        let mut message = MSG::default();
        // Creates the message queue, before anyone posts to it.
        let _ = PeekMessageW(&mut message, None, WM_USER, WM_USER, PM_NOREMOVE);
        // The taskbar and menus open above the layers, which then go back on top.
        SetTimer(None, 0, 1000, None);
        let _ = ready.send(GetCurrentThreadId());

        let mut windows: Vec<HWND> = Vec::new();
        while GetMessageW(&mut message, None, 0, 0).as_bool() {
            if message.hwnd.is_invalid() && [CHANGED, WM_TIMER].contains(&message.message) {
                let layers = LAYERS.lock().unwrap().clone();
                while windows.len() > layers.len() {
                    let _ = DestroyWindow(windows.pop().unwrap());
                }
                while windows.len() < layers.len() {
                    // Never takes a click or the focus.
                    let Ok(window) = CreateWindowExW(
                        WS_EX_LAYERED
                            | WS_EX_TRANSPARENT
                            | WS_EX_TOPMOST
                            | WS_EX_TOOLWINDOW
                            | WS_EX_NOACTIVATE,
                        class,
                        w!("Lamplight dimming"),
                        WS_POPUP,
                        0,
                        0,
                        0,
                        0,
                        None,
                        None,
                        Some(instance.into()),
                        None,
                    ) else {
                        break;
                    };
                    windows.push(window);
                }
                for (&window, (area, alpha)) in windows.iter().zip(&layers) {
                    let _ = SetLayeredWindowAttributes(window, COLORREF(0), *alpha, LWA_ALPHA);
                    let _ = SetWindowPos(
                        window,
                        Some(HWND_TOPMOST),
                        area.left,
                        area.top,
                        area.right - area.left,
                        area.bottom - area.top,
                        SWP_NOACTIVATE | SWP_SHOWWINDOW,
                    );
                }
            }
            DispatchMessageW(&message);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Uses the faintest layer there is, which nobody can see.
    #[test]
    #[ignore = "puts layers on the real screens"]
    fn layers_cover_the_screens_and_go_away() {
        let find = || unsafe { FindWindowW(w!("LamplightLayer"), None) }.ok();
        let monitors = monitors();
        for monitor in &monitors {
            dim(&[(monitor, 0.004)]);
            std::thread::sleep(Duration::from_millis(300));
            let layer = find().expect("a layer");
            let mut area = RECT::default();
            unsafe { GetWindowRect(layer, &mut area) }.unwrap();
            assert!(unsafe { IsWindowVisible(layer) }.as_bool());
            assert_eq!(area, monitor.area);
        }
        dim(&[]);
        std::thread::sleep(Duration::from_millis(300));
        assert!(find().is_none());
    }
}
