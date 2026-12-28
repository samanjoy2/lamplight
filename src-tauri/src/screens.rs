//! The brightness of the computer's screens.

use std::sync::Mutex;

use serde::Serialize;

use crate::display::{self, Monitor};

/// How a screen's brightness is changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Method {
    /// Through the system, for a screen that is part of the computer.
    BuiltIn,
    /// Through the display cable. Never used on a Mac.
    #[cfg_attr(target_os = "macos", allow(dead_code))]
    Cable,
    /// The screen offers no control, so its picture is darkened instead.
    Overlay,
}

#[derive(Clone, Debug, Serialize)]
pub struct Screen {
    pub id: String,
    pub name: String,
    pub method: Method,
    /// From 1 to 100.
    pub brightness: u8,
}

/// Leaves something to see at 1%, or the way back could not be found.
const DARKEST: f64 = 0.85;

fn darkness(brightness: u8) -> f64 {
    f64::from(100 - brightness.clamp(1, 100)) / 99.0 * DARKEST
}

pub struct Screens {
    /// Held during all work, because monitors answer one request at a time.
    list: Mutex<Vec<Screen>>,
    shown: Mutex<Vec<Screen>>,
    on_change: Box<dyn Fn(Vec<Screen>) + Send + Sync>,
}

impl Screens {
    pub fn new(on_change: impl Fn(Vec<Screen>) + Send + Sync + 'static) -> Self {
        Self {
            list: Mutex::default(),
            shown: Mutex::default(),
            on_change: Box::new(on_change),
        }
    }

    /// What is known already, without waiting for a monitor.
    pub fn snapshot(&self) -> Vec<Screen> {
        self.shown.lock().unwrap().clone()
    }

    fn finish(&self, list: &[Screen], monitors: &[Monitor]) {
        let layers: Vec<_> = monitors
            .iter()
            .filter_map(|monitor| {
                let screen = list.iter().find(|screen| screen.id == monitor.id)?;
                (screen.method == Method::Overlay).then(|| (monitor, darkness(screen.brightness)))
            })
            .collect();
        display::dim(&layers);
        *self.shown.lock().unwrap() = list.to_vec();
        (self.on_change)(list.to_vec());
    }

    /// Looks which screens there are, and asks each for its brightness.
    pub fn refresh(&self) {
        let mut list = self.list.lock().unwrap();
        let monitors = display::monitors();
        *list = monitors
            .iter()
            .map(|monitor| {
                let before = list.iter().find(|screen| screen.id == monitor.id);
                let tries = if before.is_some() { 1 } else { 4 };
                let (method, brightness) = monitor
                    .read(tries)
                    // One missed answer does not change what is known.
                    .or(before.map(|screen| (screen.method, screen.brightness)))
                    .unwrap_or((Method::Overlay, 100));
                Screen {
                    id: monitor.id.clone(),
                    name: monitor.name.clone(),
                    method,
                    brightness,
                }
            })
            .collect();
        self.finish(&list, &monitors);
    }

    /// Sets the screen `id`, or every screen without one.
    pub fn set(&self, id: Option<&str>, brightness: u8) {
        let brightness = brightness.clamp(1, 100);
        if self.list.lock().unwrap().is_empty() {
            self.refresh();
        }
        let mut list = self.list.lock().unwrap();
        let monitors = display::monitors();
        for screen in list
            .iter_mut()
            .filter(|screen| id.is_none_or(|id| screen.id == id))
        {
            let Some(monitor) = monitors.iter().find(|monitor| monitor.id == screen.id) else {
                continue;
            };
            if screen.method == Method::Overlay || monitor.write(screen.method, brightness) {
                screen.brightness = brightness;
            }
        }
        self.finish(&list, &monitors);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dimming_never_hides_the_picture() {
        assert_eq!(darkness(100), 0.0);
        assert!(darkness(50) > 0.4 && darkness(50) < 0.45);
        assert_eq!(darkness(1), DARKEST);
        assert_eq!(darkness(0), DARKEST);
    }

    /// Sets each real screen to the brightness it already has.
    #[test]
    #[ignore = "talks to the real screens"]
    fn real_screens_answer() {
        let screens = Screens::new(|_| {});
        screens.refresh();
        let before = screens.snapshot();
        println!("{before:#?}");
        assert!(!before.is_empty());
        for screen in &before {
            screens.set(Some(&screen.id), screen.brightness);
        }
        screens.refresh();
        for (old, new) in before.iter().zip(screens.snapshot()) {
            assert_eq!((old.method, old.brightness), (new.method, new.brightness));
        }
    }
}
