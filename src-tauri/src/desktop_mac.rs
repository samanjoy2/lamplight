//! The wallpaper and the light or dark look of macOS, through System Events.

use std::process::Command;

use crate::modes::Original;

/// `arguments` reach the script as `argv`, so a path is never read as code.
fn script(lines: &[&str], arguments: &[&str]) -> Option<String> {
    let mut command = Command::new("/usr/bin/osascript");
    for line in lines {
        command.args(["-e", line]);
    }
    let output = command.arg("--").args(arguments).output().ok()?;
    let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    output.status.success().then_some(text)
}

pub fn capture() -> Option<Original> {
    let paths = script(
        &[
            "on run argv",
            "set AppleScript's text item delimiters to linefeed",
            "tell application \"System Events\" to set found to picture of every desktop",
            "return found as text",
            "end run",
        ],
        &[],
    )?;
    let pictures: Vec<_> = paths
        .lines()
        .enumerate()
        .map(|(index, path)| ((index + 1).to_string(), path.to_string()))
        .collect();
    (!pictures.is_empty()).then(|| Original {
        pictures,
        ..Original::default()
    })
}

pub fn restore(original: &Original) {
    for (desktop, picture) in &original.pictures {
        script(
            &[
                "on run argv",
                "tell application \"System Events\" to set picture of desktop ((item 1 of argv) as integer) to (item 2 of argv)",
                "end run",
            ],
            &[desktop, picture],
        );
    }
}

/// Only Windows tells about its slideshow, so a Mac has none to start.
pub fn start_slides(_: &Original) {}
pub fn next_slide() {}

pub fn set_picture(path: &str) -> bool {
    script(
        &[
            "on run argv",
            "tell application \"System Events\" to set picture of every desktop to (item 1 of argv)",
            "end run",
        ],
        &[path],
    )
    .is_some()
}

pub fn shows(path: &str) -> bool {
    capture().is_some_and(|now| now.pictures.iter().all(|(_, picture)| picture == path))
}

/// Whether macOS is light. Both values are the same here.
pub fn look() -> Option<[bool; 2]> {
    let dark = script(
        &["tell application \"System Events\" to tell appearance preferences to get dark mode"],
        &[],
    )?;
    Some([dark != "true"; 2])
}

pub fn set_look(light: [bool; 2]) {
    let dark = if light[0] { "false" } else { "true" };
    script(
        &[
            "on run argv",
            "tell application \"System Events\" to tell appearance preferences to set dark mode to ((item 1 of argv) is \"true\")",
            "end run",
        ],
        &[dark],
    );
}
