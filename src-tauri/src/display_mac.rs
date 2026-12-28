//! Monitors on a Mac: its own screen and Apple's displays through the system,
//! and others by darkening the picture that is sent to them.

use std::ffi::{CStr, c_char, c_int, c_void};
use std::sync::OnceLock;

use crate::screens::Method;

type Display = u32;

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGGetActiveDisplayList(max: u32, displays: *mut Display, count: *mut u32) -> i32;
    fn CGDisplayIsBuiltin(display: Display) -> u32;
    fn CGDisplayVendorNumber(display: Display) -> u32;
    fn CGDisplayModelNumber(display: Display) -> u32;
    fn CGDisplaySerialNumber(display: Display) -> u32;
    fn CGDisplayUnitNumber(display: Display) -> u32;
    fn CGDisplayRestoreColorSyncSettings();
    #[rustfmt::skip]
    fn CGSetDisplayTransferByFormula(
        display: Display,
        red_min: f32,
        red_max: f32,
        red_gamma: f32,
        green_min: f32,
        green_max: f32,
        green_gamma: f32,
        blue_min: f32,
        blue_max: f32,
        blue_gamma: f32,
    ) -> i32;
}

unsafe extern "C" {
    fn dlopen(path: *const c_char, mode: c_int) -> *mut c_void;
    fn dlsym(library: *mut c_void, name: *const c_char) -> *mut c_void;
}

type Get = unsafe extern "C" fn(Display, *mut f32) -> i32;
type Set = unsafe extern "C" fn(Display, f32) -> i32;

/// The system's own brightness control. It is not in Apple's public headers,
/// so it is looked up while running and may be missing.
fn control() -> Option<(Get, Set)> {
    static CONTROL: OnceLock<Option<(Get, Set)>> = OnceLock::new();
    *CONTROL.get_or_init(|| {
        let path = c"/System/Library/PrivateFrameworks/DisplayServices.framework/DisplayServices";
        let find = |library, name: &CStr| {
            let found = unsafe { dlsym(library, name.as_ptr()) };
            (!found.is_null()).then_some(found)
        };
        let library = unsafe { dlopen(path.as_ptr(), 1) };
        if library.is_null() {
            return None;
        }
        let get = find(library, c"DisplayServicesGetBrightness")?;
        let set = find(library, c"DisplayServicesSetBrightness")?;
        Some(unsafe {
            (
                std::mem::transmute::<*mut c_void, Get>(get),
                std::mem::transmute::<*mut c_void, Set>(set),
            )
        })
    })
}

pub struct Monitor {
    pub id: String,
    pub name: String,
    display: Display,
}

pub fn monitors() -> Vec<Monitor> {
    let mut displays = [0; 16];
    let mut count = 0;
    unsafe {
        if CGGetActiveDisplayList(16, displays.as_mut_ptr(), &mut count) != 0 {
            return Vec::new();
        }
    }
    let mut external = 0;
    displays[..count as usize]
        .iter()
        .map(|&display| unsafe {
            let built_in = CGDisplayIsBuiltin(display) != 0;
            external += u32::from(!built_in);
            Monitor {
                id: format!(
                    "{}-{}-{}-{}",
                    CGDisplayVendorNumber(display),
                    CGDisplayModelNumber(display),
                    CGDisplaySerialNumber(display),
                    CGDisplayUnitNumber(display)
                ),
                name: match (built_in, external) {
                    (true, _) => "Built-in screen".into(),
                    (_, 1) => "Monitor".into(),
                    (_, number) => format!("Monitor {number}"),
                },
                display,
            }
        })
        .collect()
}

impl Monitor {
    pub fn read(&self, _tries: u32) -> Option<(Method, u8)> {
        let (get, _) = control()?;
        let mut level = -1.0;
        let answered = unsafe { get(self.display, &mut level) } == 0;
        (answered && (0.0..=1.0).contains(&level)).then(|| {
            let percent = (level * 100.0).round().clamp(1.0, 100.0);
            (Method::BuiltIn, percent as u8)
        })
    }

    pub fn write(&self, method: Method, level: u8) -> bool {
        method == Method::BuiltIn
            && control()
                .is_some_and(|(_, set)| unsafe { set(self.display, f32::from(level) / 100.0) == 0 })
    }
}

/// Darkens the picture on each monitor in the list and restores all others.
/// macOS undoes this by itself when the app quits.
pub fn dim(monitors: &[(&Monitor, f64)]) {
    use std::sync::atomic::{AtomicBool, Ordering};
    static DIMMED: AtomicBool = AtomicBool::new(false);
    let any = monitors.iter().any(|(_, darkness)| *darkness > 0.0);
    if DIMMED.swap(any, Ordering::Relaxed) || any {
        unsafe { CGDisplayRestoreColorSyncSettings() };
    }
    for (monitor, darkness) in monitors.iter().filter(|(_, darkness)| *darkness > 0.0) {
        let top = 1.0 - *darkness as f32;
        unsafe {
            CGSetDisplayTransferByFormula(
                monitor.display,
                0.0,
                top,
                1.0,
                0.0,
                top,
                1.0,
                0.0,
                top,
                1.0,
            );
        }
    }
}
