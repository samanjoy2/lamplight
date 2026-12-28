//! The wallpaper and the light or dark look of Windows.

use ::windows::Win32::Foundation::{LPARAM, WPARAM};
use ::windows::Win32::System::Com::*;
use ::windows::Win32::System::Registry::*;
use ::windows::Win32::UI::Shell::Common::ITEMIDLIST;
use ::windows::Win32::UI::Shell::*;
use ::windows::Win32::UI::WindowsAndMessaging::*;
use ::windows::core::{HSTRING, PCWSTR, PWSTR, Result, w};

use crate::modes::Original;

struct Com;

impl Com {
    fn start() -> Self {
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        Self
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        unsafe { CoUninitialize() };
    }
}

fn desktop() -> Result<IDesktopWallpaper> {
    unsafe { CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL) }
}

fn take(text: PWSTR) -> String {
    let copy = unsafe { text.to_string() }.unwrap_or_default();
    unsafe { CoTaskMemFree(Some(text.0.cast())) };
    copy
}

/// Everything that is needed to put the wallpaper back later.
pub fn capture() -> Option<Original> {
    let _com = Com::start();
    read(&desktop().ok()?).ok()
}

fn read(desktop: &IDesktopWallpaper) -> Result<Original> {
    let mut original = Original::default();
    unsafe {
        original.position = desktop.GetPosition()?.0;
        for index in 0..desktop.GetMonitorDevicePathCount()? {
            let Ok(monitor) = desktop.GetMonitorDevicePathAt(index) else {
                continue;
            };
            // Fails for a monitor that is remembered but not connected.
            if let Ok(picture) = desktop.GetWallpaper(PCWSTR(monitor.0)) {
                original
                    .pictures
                    .push((monitor.to_string().unwrap_or_default(), take(picture)));
            }
            CoTaskMemFree(Some(monitor.0.cast()));
        }
        if desktop
            .GetStatus()
            .is_ok_and(|status| status.contains(DSS_SLIDESHOW))
        {
            let items = desktop.GetSlideshow()?;
            for index in 0..items.GetCount()? {
                let path = items.GetItemAt(index)?.GetDisplayName(SIGDN_FILESYSPATH)?;
                original.slideshow.push(take(path));
            }
            let mut options = DESKTOP_SLIDESHOW_OPTIONS::default();
            desktop.GetSlideshowOptions(&mut options, &mut original.tick)?;
            original.shuffle = options == DSO_SHUFFLEIMAGES;
        }
    }
    Ok(original)
}

/// Puts back the pictures that `capture` found.
pub fn restore(original: &Original) {
    let _com = Com::start();
    let Ok(desktop) = desktop() else { return };
    unsafe {
        let _ = desktop.SetPosition(DESKTOP_WALLPAPER_POSITION(original.position));
        for (monitor, picture) in &original.pictures {
            let _ = desktop.SetWallpaper(&HSTRING::from(monitor), &HSTRING::from(picture));
        }
    }
}

/// Starts the slideshow that `capture` found.
pub fn start_slides(original: &Original) {
    let _com = Com::start();
    if let Ok(desktop) = desktop() {
        let _ = unsafe { start_slideshow(&desktop, original) };
    }
}

unsafe fn start_slideshow(desktop: &IDesktopWallpaper, original: &Original) -> Result<()> {
    unsafe {
        let mut items: Vec<*const ITEMIDLIST> = Vec::new();
        for path in &original.slideshow {
            let mut item = std::ptr::null_mut();
            if SHParseDisplayName(&HSTRING::from(path), None, &mut item, 0, None).is_ok() {
                items.push(item);
            }
        }
        let result = SHCreateShellItemArrayFromIDLists(&items)
            .and_then(|array| desktop.SetSlideshow(&array));
        for item in items {
            CoTaskMemFree(Some(item.cast()));
        }
        result?;
        let options = if original.shuffle {
            DSO_SHUFFLEIMAGES
        } else {
            DESKTOP_SLIDESHOW_OPTIONS(0)
        };
        desktop.SetSlideshowOptions(options, original.tick)
    }
}

pub fn next_slide() {
    let _com = Com::start();
    if let Ok(desktop) = desktop() {
        let _ = unsafe { desktop.AdvanceSlideshow(PCWSTR::null(), DSD_FORWARD) };
    }
}

pub fn set_picture(path: &str) -> bool {
    let _com = Com::start();
    let set = || unsafe {
        let desktop = desktop()?;
        desktop.SetPosition(DWPOS_FILL)?;
        desktop.SetWallpaper(PCWSTR::null(), &HSTRING::from(path))
    };
    set().is_ok()
}

/// Whether every monitor still shows the picture at `path`.
pub fn shows(path: &str) -> bool {
    capture().is_some_and(|now| {
        now.slideshow.is_empty()
            && !now.pictures.is_empty()
            && now
                .pictures
                .iter()
                .all(|(_, picture)| picture.eq_ignore_ascii_case(path))
    })
}

const THEME: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
const LIGHT_VALUES: [PCWSTR; 2] = [w!("AppsUseLightTheme"), w!("SystemUsesLightTheme")];

/// Whether the apps and the taskbar are light.
pub fn look() -> Option<[bool; 2]> {
    let read = |name| {
        let mut value = 0u32;
        let mut size = 4;
        unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                THEME,
                name,
                RRF_RT_REG_DWORD,
                None,
                Some((&raw mut value).cast()),
                Some(&mut size),
            )
        }
        .ok()
        .ok()
        .map(|()| value != 0)
    };
    Some([read(LIGHT_VALUES[0])?, read(LIGHT_VALUES[1])?])
}

pub fn set_look(light: [bool; 2]) {
    if look() == Some(light) {
        return;
    }
    for (name, light) in LIGHT_VALUES.into_iter().zip(light) {
        let value = u32::from(light);
        let _ = unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                THEME,
                name,
                REG_DWORD.0,
                Some((&raw const value).cast()),
                4,
            )
        };
    }
    // Tells running apps and the taskbar to take over the new look.
    let area = w!("ImmersiveColorSet");
    unsafe {
        SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            WPARAM(0),
            LPARAM(area.0 as isize),
            SMTO_ABORTIFHUNG,
            200,
            None,
        );
    }
}
