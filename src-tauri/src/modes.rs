//! Modes such as Night: one click sets the lights, the screens, the wallpaper
//! and the light or dark look together.

use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;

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

impl Mode {
    /// Whether both do the same, whatever they are called.
    fn does_the_same(&self, other: &Self) -> bool {
        self.lights == other.lights
            && self.screens == other.screens
            && self.wallpaper == other.wallpaper
            && self.look == other.look
    }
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
    dressing: Mutex<()>,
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
            dressing: Mutex::new(()),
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

    /// Adds the mode, or replaces the one with the same id. The mode that is on
    /// is no longer on once it would do something else.
    pub fn save(&self, mode: Mode) {
        let mut saved = self.saved.lock().unwrap();
        match saved.modes.iter().position(|old| old.id == mode.id) {
            Some(index) => {
                if !saved.modes[index].does_the_same(&mode) {
                    saved.active.take_if(|active| *active == mode.id);
                }
                saved.modes[index] = mode;
            }
            None => saved.modes.push(mode),
        }
        self.store(&saved);
    }

    /// Ends the mode that is on if `differs` says that things are no longer
    /// the way it set them. Returns whether it ended.
    pub fn end_if(&self, differs: impl Fn(&Mode) -> bool) -> bool {
        let mut saved = self.saved.lock().unwrap();
        let ended = saved
            .modes
            .iter()
            .any(|mode| saved.active.as_ref() == Some(&mode.id) && differs(mode));
        if ended {
            saved.active = None;
            self.store(&saved);
        }
        ended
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

    fn has_ours(&self, now: &Original) -> bool {
        let folder = self.folder.join("wallpapers");
        now.pictures
            .iter()
            .any(|(_, picture)| PathBuf::from(picture).starts_with(&folder))
    }

    /// Returns when the picture is on the desktop. The system changes it a
    /// moment after it was asked to, and forgets a change that came too soon
    /// after another.
    fn put(path: &str) {
        for _ in 0..3 {
            desktop::set_picture(path);
            for _ in 0..15 {
                if desktop::shows(path) {
                    return;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
        }
    }

    /// Puts the user's own wallpaper back in place of `ours`, one step at a
    /// time, as Windows changes the wallpaper a moment after it was asked to.
    fn put_back(original: &Original, ours: &str) {
        // A slideshow that finds no picture falls back to the last one that
        // was set for all monitors, which must not be ours.
        if !original.slideshow.is_empty()
            && let Some((_, own)) = original.pictures.iter().find(|(_, path)| !path.is_empty())
        {
            Self::put(own);
        }
        let shows_ours = |now: &Original| {
            now.pictures
                .iter()
                .any(|(_, picture)| picture.eq_ignore_ascii_case(ours))
        };
        // The user may have had this very picture before.
        let same = shows_ours(original);
        let gone = || {
            for _ in 0..15 {
                std::thread::sleep(Duration::from_millis(100));
                if same || !desktop::capture().is_some_and(|now| shows_ours(&now)) {
                    return true;
                }
            }
            false
        };
        for _ in 0..3 {
            desktop::restore(original);
            if gone() {
                break;
            }
        }
        if original.slideshow.is_empty() {
            return;
        }
        desktop::start_slides(original);
        std::thread::sleep(Duration::from_millis(500));
        if !gone() {
            desktop::next_slide();
        }
    }

    /// Changes the wallpaper and the look. The wallpaper from before the modes
    /// is saved first, and nothing is changed if that is not possible.
    pub fn dress(&self, mode: &Mode) {
        // One change at a time. The modes themselves stay free meanwhile, as
        // Windows may take seconds and the lights must not wait for it.
        let _one = self.dressing.lock().unwrap();
        let (mut original, mut picture, mut original_look) = {
            let saved = self.saved.lock().unwrap();
            (
                saved.original.clone(),
                saved.picture.clone(),
                saved.original_look,
            )
        };
        let keep = |original: &Option<Original>, picture: &Option<String>, look| {
            let mut saved = self.saved.lock().unwrap();
            saved.original = original.clone();
            saved.picture = picture.clone();
            saved.original_look = look;
            self.store(&saved);
        };

        // Someone who changed the wallpaper by hand has a new one to go back to.
        let ours = picture.clone().filter(|path| desktop::shows(path));
        match mode.wallpaper.as_str() {
            "keep" => {}
            "mine" => {
                if let (Some(ours), Some(original)) = (&ours, &original) {
                    Self::put_back(original, ours);
                }
                picture = None;
            }
            name => {
                if let Some(path) = self.picture(name) {
                    if ours.is_none() {
                        let now = desktop::capture();
                        // Never takes a picture of ours for the user's own.
                        let mixed = now.as_ref().is_some_and(|now| self.has_ours(now));
                        if !(mixed && original.is_some()) {
                            original = now;
                        }
                    }
                    if original.is_some() {
                        picture = Some(path.clone());
                        keep(&original, &picture, original_look);
                        Self::put(&path);
                    }
                }
            }
        }

        let wanted = match mode.look {
            Look::Keep => None,
            Look::Mine => original_look.take(),
            Look::Light => Some([true; 2]),
            Look::Dark => Some([false; 2]),
        };
        if let Some(wanted) = wanted {
            if mode.look != Look::Mine && original_look.is_none() {
                original_look = desktop::look();
            }
            keep(&original, &picture, original_look);
            desktop::set_look(wanted);
        }
        keep(&original, &picture, original_look);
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
        assert_eq!(modes.view().active, None, "it does something else now");
        modes.choose("night");
        night.icon = "star".into();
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
    fn a_change_by_hand_ends_the_mode() {
        let modes = modes("ends");
        assert!(!modes.end_if(|_| true), "no mode is on");
        modes.choose("night");
        assert!(!modes.end_if(|mode| mode.lights.is_some_and(|level| level != 1)));
        assert_eq!(modes.view().active.as_deref(), Some("night"));
        assert!(modes.end_if(|mode| mode.lights.is_some_and(|level| level != 50)));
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
            "pictures: {} ({} from Lamplight), slideshow sources: {}, shuffle: {}, tick: {}, look: {:?}",
            now.pictures.len(),
            now.pictures
                .iter()
                .filter(|(_, path)| path.contains("lamplight"))
                .count(),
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
        // A whole folder, then a few chosen pictures.
        let folder = std::env::temp_dir().join("lamplight-own-pictures");
        fs::create_dir_all(&folder).unwrap();
        let chosen = BUILT_IN.map(|(name, bytes)| {
            let path = folder.join(format!("my-{name}.jpg"));
            fs::write(&path, bytes).unwrap();
            path.to_string_lossy().into_owned()
        });
        for (slideshow, shuffle) in [
            // Has pictures in folders of its own only.
            (vec![r"C:\Windows\Web\Wallpaper".to_string()], true),
            (vec![r"C:\Windows\Web\Wallpaper\Windows".to_string()], true),
            (chosen.to_vec(), false),
        ] {
            println!("slideshow of {slideshow:?}");
            desktop::start_slides(&Original {
                slideshow,
                shuffle,
                tick: 1_800_000,
                position: 4,
                pictures: Vec::new(),
            });
            std::thread::sleep(Duration::from_secs(3));
            assert!(!desktop::capture().unwrap().slideshow.is_empty());
            there_and_back();
        }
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
        std::thread::sleep(Duration::from_secs(3));
        let after = (desktop::capture().unwrap(), desktop::look());
        println!("after: {after:?}");
        assert_eq!(before.1, after.1);
        assert_eq!(before.0.slideshow, after.0.slideshow);
        assert!(
            !modes.has_ours(&after.0),
            "a picture of ours is still there"
        );
        if before.0.slideshow.is_empty() {
            // A fresh Windows names no picture, and then finds its own.
            let named = before.0.pictures.iter().any(|(_, path)| !path.is_empty());
            assert!(!named || before.0 == after.0);
        } else {
            assert_eq!(before.0.tick, after.0.tick);
            assert_eq!(before.0.shuffle, after.0.shuffle);
        }
        let _ = fs::remove_dir_all(&modes.folder);
    }
}
