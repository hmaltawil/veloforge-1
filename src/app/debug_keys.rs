//! The free camera's keys, each of which can be changed in the debugging
//! menu. Kept in a file of their own beside the saved data, so a version
//! without this menu neither reads nor loses them.

use eframe::egui::Key;
use std::collections::BTreeMap;
use std::path::Path;

/// What a key does while the camera flies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Do {
    Ahead,
    Back,
    Left,
    Right,
    Up,
    Down,
    TurnLeft,
    TurnRight,
    LookUp,
    LookDown,
    Faster,
    Slower,
    RoadOn,
    RoadBack,
    BringRider,
    ToRider,
    RiderOn,
    RiderBack,
    RiderLeft,
    RiderRight,
    Pedals,
    Ride,
    Time,
    Report,
    Hide,
}

/// Each with the name it is saved under, what the menu calls it, and its
/// usual keys.
const ALL: [(Do, &str, &str, &[Key]); 25] = [
    (Do::Ahead, "ahead", "Fly ahead", &[Key::W]),
    (Do::Back, "back", "Fly back", &[Key::S]),
    (Do::Left, "left", "Fly left", &[Key::A]),
    (Do::Right, "right", "Fly right", &[Key::D]),
    (Do::Up, "up", "Fly up", &[Key::E]),
    (Do::Down, "down", "Fly down", &[Key::Q]),
    (Do::TurnLeft, "turn-left", "Look left", &[Key::ArrowLeft]),
    (
        Do::TurnRight,
        "turn-right",
        "Look right",
        &[Key::ArrowRight],
    ),
    (Do::LookUp, "look-up", "Look up", &[Key::ArrowUp]),
    (Do::LookDown, "look-down", "Look down", &[Key::ArrowDown]),
    (
        Do::Faster,
        "faster",
        "Higher speed",
        &[Key::Plus, Key::Equals],
    ),
    (Do::Slower, "slower", "Lower speed", &[Key::Minus]),
    (
        Do::RoadOn,
        "road-on",
        "250 m on along the road",
        &[Key::CloseBracket, Key::PageUp],
    ),
    (
        Do::RoadBack,
        "road-back",
        "250 m back along the road",
        &[Key::OpenBracket, Key::PageDown],
    ),
    (
        Do::BringRider,
        "bring-rider",
        "Bring the rider here",
        &[Key::R],
    ),
    (Do::ToRider, "to-rider", "Jump to the rider", &[Key::G]),
    (Do::RiderOn, "rider-on", "Roll the rider on", &[Key::Period]),
    (
        Do::RiderBack,
        "rider-back",
        "Roll the rider back",
        &[Key::Comma],
    ),
    (
        Do::RiderLeft,
        "rider-left",
        "Rider to their left",
        &[Key::J],
    ),
    (
        Do::RiderRight,
        "rider-right",
        "Rider to their right",
        &[Key::K],
    ),
    (Do::Pedals, "pedals", "Turn their pedals", &[Key::O]),
    (Do::Ride, "ride", "Ride on / pause", &[Key::Space]),
    (Do::Time, "time", "Time of day", &[Key::T]),
    (Do::Report, "report", "Report this spot", &[Key::P]),
    (Do::Hide, "hide", "Hide the panels", &[Key::H]),
];

/// Not to be given away: they start and stop the camera and open the menu.
const KEPT: [Key; 3] = [Key::L, Key::B, Key::Escape];

const FILE: &str = "debug-keys.json";

/// Which keys do what.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Keys([Vec<Key>; ALL.len()]);

impl Default for Keys {
    fn default() -> Keys {
        Keys(ALL.map(|(_, _, _, usual)| usual.to_vec()))
    }
}

impl Keys {
    /// Everything a key can do, and what the menu calls it.
    pub(super) fn all() -> impl Iterator<Item = (Do, &'static str)> {
        ALL.iter().map(|&(what, _, label, _)| (what, label))
    }

    pub(super) fn of(&self, what: Do) -> &[Key] {
        &self.0[what as usize]
    }

    pub(super) fn uses(&self, key: Key) -> bool {
        self.0.iter().any(|k| k.contains(&key))
    }

    /// The keys that do `what`, as they are written on them.
    pub(super) fn words(&self, what: Do) -> String {
        let names: Vec<&str> = self.of(what).iter().map(|&k| cap(k)).collect();
        names.join(" or ")
    }

    /// `key` does `what` from now on. Whatever it did before gets the keys
    /// `what` had, so nothing is left without one. False if `key` is kept.
    pub(super) fn set(&mut self, what: Do, key: Key) -> bool {
        if KEPT.contains(&key) {
            return false;
        }
        let had = std::mem::replace(&mut self.0[what as usize], vec![key]);
        for (i, keys) in self.0.iter_mut().enumerate() {
            if i != what as usize && keys.contains(&key) {
                keys.retain(|&k| k != key);
                if keys.is_empty() {
                    *keys = had;
                }
                break;
            }
        }
        true
    }

    /// The keys saved in `dir`, the usual ones where none are.
    pub(super) fn load(dir: &Path) -> Keys {
        std::fs::read(dir.join(FILE))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .map_or_else(Keys::default, |saved| Keys::from_saved(&saved))
    }

    pub(super) fn save(&self, dir: &Path) -> std::io::Result<()> {
        let bytes = serde_json::to_vec_pretty(&self.saved())?;
        crate::disk::write(&dir.join(FILE), &bytes)
    }

    /// Only what was changed.
    fn saved(&self) -> BTreeMap<String, Vec<String>> {
        ALL.iter()
            .zip(&self.0)
            .filter(|((_, _, _, usual), keys)| keys.as_slice() != *usual)
            .map(|((_, id, _, _), keys)| {
                let names = keys.iter().map(|k| k.name().to_string()).collect();
                (id.to_string(), names)
            })
            .collect()
    }

    fn from_saved(saved: &BTreeMap<String, Vec<String>>) -> Keys {
        let mut all = Keys::default();
        for ((_, id, _, _), keys) in ALL.iter().zip(&mut all.0) {
            let names = saved.get(*id).into_iter().flatten();
            let read: Vec<Key> = names
                .filter_map(|n| Key::from_name(n))
                .filter(|k| !KEPT.contains(k))
                .collect();
            if !read.is_empty() {
                *keys = read;
            }
        }
        all
    }
}

/// What is written on a key.
pub(super) fn cap(key: Key) -> &'static str {
    match key {
        Key::ArrowLeft => "Left",
        Key::ArrowRight => "Right",
        Key::ArrowUp => "Up",
        Key::ArrowDown => "Down",
        Key::PageUp => "Page Up",
        Key::PageDown => "Page Down",
        Key::Space => "Space",
        k => k.symbol_or_name(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_is_in_order_and_no_key_does_two_things() {
        let keys = Keys::default();
        let mut seen = Vec::new();
        for (i, (what, _, _, usual)) in ALL.iter().enumerate() {
            assert_eq!(*what as usize, i);
            assert_eq!(keys.of(*what), *usual);
            for k in *usual {
                assert!(!seen.contains(k) && !KEPT.contains(k), "{k:?}");
                seen.push(*k);
            }
        }
    }

    #[test]
    fn a_key_taken_from_something_else_is_swapped() {
        let mut keys = Keys::default();
        assert!(keys.set(Do::Up, Key::W));
        assert_eq!(keys.of(Do::Up), [Key::W]);
        assert_eq!(keys.of(Do::Ahead), [Key::E]);
        // One of two keys taken: the other stays, and is enough.
        assert!(keys.set(Do::Time, Key::Equals));
        assert_eq!(keys.of(Do::Faster), [Key::Plus]);
        // The same key again changes nothing.
        let before = keys.clone();
        assert!(keys.set(Do::Up, Key::W));
        assert_eq!(keys, before);
        assert!(!keys.set(Do::Up, Key::L));
        assert_eq!(keys, before);
    }

    #[test]
    fn changed_keys_are_kept_and_the_rest_stay_usual() {
        let mut keys = Keys::default();
        assert!(keys.saved().is_empty());
        keys.set(Do::RoadOn, Key::I);
        keys.set(Do::Ahead, Key::ArrowUp);
        assert_eq!(keys.saved().len(), 3);
        assert_eq!(Keys::from_saved(&keys.saved()), keys);
    }
}
