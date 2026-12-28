//! Modes such as Night: one click sets the lights, the screens, the wallpaper
//! and the light or dark look together.

use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::desktop;

/// The wallpaper as it was before a mode changed it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Original {
    /// The picture on each monitor.
    pub pictures: Vec<(String, String)>,
    pub position: i32,
    /// The folder or the pictures of a slideshow, if there was one.
    pub slideshow: Vec<String>,
    pub shuffle: bool,
    pub tick: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Look {
    Keep,
    /// The one from before the modes.
    Mine,
    Light,
    Dark,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mode {
    pub id: String,
    pub name: String,
    pub icon: String,
    /// 0 is off, and `None` leaves the lights as they are.
    pub lights: Option<u8>,
    /// `None` leaves the screens as they are.
    pub screens: Option<u8>,
    /// "keep", "mine", the name of a built-in picture, or the path of one.
    pub wallpaper: String,
    pub look: Look,
}

const BUILT_IN: [(&str, &[u8]); 3] = [
    ("black", include_bytes!("../wallpapers/black.jpg")),
    ("midnight", include_bytes!("../wallpapers/midnight.jpg")),
    ("ember", include_bytes!("../wallpapers/ember.jpg")),
];

#[derive(Clone, Serialize, Deserialize)]
struct Saved {
    modes: Vec<Mode>,
    active: Option<String>,
    /// What to go back to, while a mode's own picture is on the desktop.
    original: Option<Original>,
    /// The picture that a mode put there.
    picture: Option<String>,
    original_look: Option<[bool; 2]>,
}

#[derive(Clone, Serialize)]
pub struct View {
    pub modes: Vec<Mode>,
    /// The mode that was chosen last.
    pub active: Option<String>,
}

fn defaults() -> Saved {
    let mode = |id: &str, name: &str, lights, screens, wallpaper: &str, look| Mode {
        id: id.into(),
        name: name.into(),
        icon: id.into(),
        lights: Some(lights),
        screens: Some(screens),
        wallpaper: wallpaper.into(),
        look,
    };
    Saved {
        modes: vec![
            mode("day", "Day", 100, 80, "mine", Look::Mine),
            mode("work", "Work", 75, 60, "mine", Look::Mine),
            mode("movie", "Movie", 1, 50, "black", Look::Dark),
            mode("night", "Night", 1, 20, "midnight", Look::Dark),
        ],
        active: None,
        original: None,
        picture: None,
        original_look: None,
    }
}

pub struct Modes {
    folder: PathBuf,
    saved: Mutex<Saved>,
}

impl Modes {
    pub fn load(folder: PathBuf) -> Self {
        let saved = fs::read_to_string(folder.join("modes.json"))
            .ok()
            .and_then(|json| serde_json::from_str(&json).ok())
            .unwrap_or_else(defaults);
        Self {
            folder,
            saved: Mutex::new(saved),
        }
    }

    fn store(&self, saved: &Saved) {
        let _ = fs::create_dir_all(&self.folder);
        if let Ok(json) = serde_json::to_string_pretty(saved) {
            let _ = fs::write(self.folder.join("modes.json"), json);
        }
    }

    pub fn view(&self) -> View {
        let saved = self.saved.lock().unwrap();
        View {
            modes: saved.modes.clone(),
            active: saved.active.clone(),
        }
    }

    /// Adds the mode, or replaces the one with the same id.
    pub fn save(&self, mode: Mode) {
        let mut saved = self.saved.lock().unwrap();
        match saved.modes.iter_mut().find(|old| old.id == mode.id) {
            Some(old) => *old = mode,
            None => saved.modes.push(mode),
        }
        self.store(&saved);
    }

    pub fn remove(&self, id: &str) {
        let mut saved = self.saved.lock().unwrap();
        saved.modes.retain(|mode| mode.id != id);
        saved.active.take_if(|active| active == id);
        self.store(&saved);
    }

    /// Marks the mode as chosen and returns it.
    pub fn choose(&self, id: &str) -> Option<Mode> {
        let mut saved = self.saved.lock().unwrap();
        let mode = saved.modes.iter().find(|mode| mode.id == id)?.clone();
        saved.active = Some(mode.id.clone());
        self.store(&saved);
        Some(mode)
    }

    /// The file of a picture, written out first if it is a built-in one.
    fn picture(&self, name: &str) -> Option<String> {
        let path = match BUILT_IN.iter().find(|(built_in, _)| *built_in == name) {
            Some((_, bytes)) => {
                let folder = self.folder.join("wallpapers");
                let path = folder.join(format!("{name}.jpg"));
                if !path.exists() {
                    fs::create_dir_all(&folder).ok()?;
                    fs::write(&path, bytes).ok()?;
                }
                path
            }
            None => PathBuf::from(name),
        };
        path.is_file().then(|| path.to_string_lossy().into_owned())
    }

    /// Changes the wallpaper and the look. The wallpaper from before the modes
    /// is saved first, and nothing is changed if that is not possible.
    pub fn dress(&self, mode: &Mode) {
        let mut saved = self.saved.lock().unwrap();
        // Someone who changed the wallpaper by hand has a new one to go back to.
        let ours = saved.picture.as_deref().is_some_and(desktop::shows);
        match mode.wallpaper.as_str() {
            "keep" => {}
            "mine" => {
                if ours && let Some(original) = &saved.original {
                    desktop::restore(original);
                }
                saved.picture = None;
            }
            name => {
                if let Some(path) = self.picture(name) {
                    if !ours {
                        saved.original = desktop::capture();
                    }
                    if saved.original.is_some() {
                        saved.picture = Some(path.clone());
                        self.store(&saved);
                        desktop::set_picture(&path);
                    }
                }
            }
        }

        let wanted = match mode.look {
            Look::Keep => None,
            Look::Mine => saved.original_look.take(),
            Look::Light => Some([true; 2]),
            Look::Dark => Some([false; 2]),
        };
        if let Some(wanted) = wanted {
            if mode.look != Look::Mine && saved.original_look.is_none() {
                saved.original_look = desktop::look();
            }
            self.store(&saved);
            desktop::set_look(wanted);
        }
        self.store(&saved);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn modes(name: &str) -> Modes {
        let folder = std::env::temp_dir().join(format!("lamplight-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        Modes::load(folder)
    }

    #[test]
    fn edits_are_kept() {
        let modes = modes("edits");
        let mut night = modes.choose("night").unwrap();
        night.name = "Sleep".into();
        night.lights = None;
        modes.save(night.clone());
        modes.save(Mode {
            id: "new".into(),
            ..night.clone()
        });
        modes.remove("movie");

        let again = Modes::load(modes.folder.clone()).view();
        let ids: Vec<_> = again.modes.iter().map(|mode| mode.id.as_str()).collect();
        assert_eq!(ids, ["day", "work", "night", "new"]);
        assert_eq!(again.modes[2], night);
        assert_eq!(again.active.as_deref(), Some("night"));
        modes.remove("night");
        assert_eq!(modes.view().active, None);
        let _ = fs::remove_dir_all(&modes.folder);
    }

    #[test]
    fn a_missing_picture_changes_nothing() {
        let modes = modes("missing");
        assert_eq!(modes.picture("C:/no/such/picture.jpg"), None);
        assert!(modes.picture("midnight").unwrap().ends_with("midnight.jpg"));
        let _ = fs::remove_dir_all(&modes.folder);
    }

    #[test]
    #[ignore = "reads the real wallpaper"]
    fn reads_the_desktop() {
        let now = desktop::capture().expect("a wallpaper");
        println!(
            "pictures: {}, slideshow sources: {}, shuffle: {}, tick: {}, look: {:?}",
            now.pictures.len(),
            now.slideshow.len(),
            now.shuffle,
            now.tick,
            desktop::look()
        );
        assert!(!now.pictures.is_empty() || !now.slideshow.is_empty());
    }

    /// Only for a machine nobody is working on.
    #[test]
    #[ignore = "changes the real wallpaper"]
    fn night_and_back() {
        there_and_back();
    }

    /// Only for a machine nobody is working on.
    #[cfg(windows)]
    #[test]
    #[ignore = "changes the real wallpaper"]
    fn a_slideshow_comes_back() {
        desktop::restore(&Original {
            slideshow: vec![r"C:\Windows\Web\Wallpaper".into()],
            shuffle: true,
            tick: 1_800_000,
            position: 4,
            pictures: Vec::new(),
        });
        std::thread::sleep(std::time::Duration::from_secs(2));
        assert!(!desktop::capture().unwrap().slideshow.is_empty());
        there_and_back();
    }

    fn there_and_back() {
        let modes = modes("night");
        let before = (desktop::capture().unwrap(), desktop::look());
        println!("before: {before:?}");
        for id in ["night", "movie"] {
            modes.dress(&modes.choose(id).unwrap());
            let picture = modes.saved.lock().unwrap().picture.clone().unwrap();
            assert!(desktop::shows(&picture), "{id}: {:?}", desktop::capture());
            assert_eq!(desktop::look(), Some([false; 2]));
        }
        modes.dress(&modes.choose("day").unwrap());
        std::thread::sleep(std::time::Duration::from_secs(1));
        let after = (desktop::capture().unwrap(), desktop::look());
        println!("after: {after:?}");
        assert_eq!(before.1, after.1);
        assert_eq!(before.0.slideshow, after.0.slideshow);
        if before.0.slideshow.is_empty() {
            assert_eq!(before.0, after.0);
        } else {
            assert_eq!(before.0.tick, after.0.tick);
            assert_eq!(before.0.shuffle, after.0.shuffle);
        }
        let _ = fs::remove_dir_all(&modes.folder);
    }
}
