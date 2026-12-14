//! On Linux, how the window reaches the screen: as a Wayland window, or as an
//! X11 window through XWayland.
//!
//! On a laptop whose dedicated graphics card draws for a screen wired to the
//! other graphics chip (NVIDIA's render offload, which the desktop starts
//! VeloForge with: `PrefersNonDefaultGPU`), a Wayland window's frames reach
//! the screen a refresh late: on an MX250 under GNOME the app could not draw
//! faster than 30 frames a second however little it drew (on Low, 30.6 a
//! second as a Wayland window, 58.5 through XWayland), and on High a frame
//! waited 10 ms to be shown instead of 5. So there, unless Settings says
//! otherwise, the window is opened through XWayland.

// Chosen between only on Linux; elsewhere the window is the system's own.
#![cfg_attr(not(target_os = "linux"), allow(dead_code))]

use eframe::egui;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

/// `Settings::window_system`: let the app choose, or always one way.
pub const AUTOMATIC: u8 = 0;
pub const WAYLAND: u8 = 1;
pub const X11: u8 = 2;

/// How the window was opened this time, and why: for the log and Settings.
pub static CHOSEN: OnceLock<String> = OnceLock::new();

/// What the session offers.
#[derive(Clone, Copy, Debug)]
pub struct Session {
    /// A Wayland desktop.
    pub wayland: bool,
    /// XWayland is running in it, and the X11 libraries the window needs are
    /// installed.
    pub x11: bool,
    /// The NVIDIA card draws for a screen on the other graphics chip.
    pub nvidia_offload: bool,
}

/// Whether to open the window through XWayland, given the choice in
/// Settings, and how it is opened, in words.
pub fn decide(choice: u8, s: Session) -> (bool, &'static str) {
    if !s.wayland {
        return (false, "X11");
    }
    if !s.x11 {
        return (false, "Wayland (XWayland or its libraries are not there)");
    }
    match choice {
        X11 => (true, "X11 through XWayland (chosen in Settings)"),
        WAYLAND => (false, "Wayland (chosen in Settings)"),
        _ if s.nvidia_offload => (
            true,
            "X11 through XWayland (the NVIDIA card draws for the screen: its frames are shown \
             sooner this way)",
        ),
        _ => (false, "Wayland"),
    }
}

/// The session the app is starting in.
#[cfg(target_os = "linux")]
pub fn session() -> Session {
    let set = |name: &str| std::env::var_os(name).is_some_and(|v| !v.is_empty());
    Session {
        wayland: set("WAYLAND_DISPLAY"),
        x11: set("DISPLAY") && x11_libraries(),
        nvidia_offload: std::env::var("__NV_PRIME_RENDER_OFFLOAD").is_ok_and(|v| v == "1"),
    }
}

/// Whether the libraries an X11 window loads are installed (the window
/// library stops the app if one is missing, rather than falling back).
#[cfg(target_os = "linux")]
fn x11_libraries() -> bool {
    use std::ffi::{c_char, c_int, c_void, CString};
    extern "C" {
        fn dlopen(file: *const c_char, mode: c_int) -> *mut c_void;
        fn dlclose(handle: *mut c_void) -> c_int;
    }
    const RTLD_LAZY: c_int = 1;
    [
        "libX11.so.6",
        "libX11-xcb.so.1",
        "libXcursor.so.1",
        "libXrandr.so.2",
        "libXi.so.6",
        "libxkbcommon-x11.so.0",
    ]
    .iter()
    .all(|name| {
        let name = CString::new(*name).expect("no NUL in a library name");
        // SAFETY: dlopen with a valid C string; a library it opens is closed
        // again at once (they are opened for good when the window is made).
        unsafe {
            let handle = dlopen(name.as_ptr(), RTLD_LAZY);
            if handle.is_null() {
                false
            } else {
                dlclose(handle);
                true
            }
        }
    })
}

/// The saved settings, read before the window opens (so before the rest of
/// the app reads them).
#[cfg(target_os = "linux")]
fn saved_settings() -> serde_json::Value {
    let path = crate::store::Paths::new().state_file();
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .map_or(serde_json::Value::Null, |mut v| v["settings"].take())
}

/// The window choice saved in Settings.
#[cfg(target_os = "linux")]
pub fn saved_choice() -> u8 {
    saved_settings()["window_system"]
        .as_u64()
        .map_or(AUTOMATIC, |c| c.min(X11 as u64) as u8)
}

/// Whether the window is an X11 one (on an X11 desktop, or through
/// XWayland).
pub fn is_x11() -> bool {
    CHOSEN.get().is_some_and(|how| how.starts_with("X11"))
}

/// Where the window was, in points: `Settings::window_place`.
///
/// An X11 window can't be opened maximized: it opens at its normal size and
/// is maximized once it is on the screen, so it grows after its first frame
/// is drawn. Under XWayland with the NVIDIA card drawing (render offload),
/// the card then sometimes keeps drawing at the old size: only the left part
/// of the window is drawn, the rest stays black, for as long as the app
/// runs. So a window that was maximized is opened at the size it had
/// maximized, where it is maximized again, and doesn't change size.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Place {
    /// Inside the frame, maximized.
    pub maximized_size: Option<[f32; 2]>,
    /// The frame's top left corner, maximized.
    pub maximized_at: Option<[f32; 2]>,
    /// Inside the frame, neither maximized nor full screen.
    pub normal_size: Option<[f32; 2]>,
}

impl Place {
    /// Follows the window, given whether it is maximized and full screen, the
    /// size inside its frame and where its frame's corner is. Says whether
    /// anything changed (to be saved).
    pub fn follow(
        &mut self,
        maximized: bool,
        fullscreen: bool,
        size: egui::Vec2,
        at: Option<egui::Pos2>,
    ) -> bool {
        let before = *self;
        let round = |v: f32| v.round();
        let size = [round(size.x), round(size.y)];
        if fullscreen || size[0] < 1.0 || size[1] < 1.0 {
            return false;
        }
        if maximized {
            self.maximized_size = Some(size);
            if let Some(at) = at {
                self.maximized_at = Some([round(at.x), round(at.y)]);
            }
        } else if !self.at_maximized_size(size) {
            // Not while it is at its maximized size: before it is maximized
            // again on opening, or just after it stops being maximized.
            self.normal_size = Some(size);
        }
        *self != before
    }

    /// Whether a size is (within a couple of points) the maximized size.
    fn at_maximized_size(&self, size: [f32; 2]) -> bool {
        self.maximized_size
            .is_some_and(|m| (size[0] - m[0]).abs() <= 2.0 && (size[1] - m[1]).abs() <= 2.0)
    }

    /// The size to give a window that has just stopped being maximized, if
    /// the window manager left it at the size it had maximized (as it does
    /// with a window that opened at that size).
    pub fn size_after_unmaximizing(&self, size: egui::Vec2) -> Option<egui::Vec2> {
        let normal = self.normal_size?;
        (self.at_maximized_size([size.x, size.y]) && !self.at_maximized_size(normal))
            .then(|| egui::vec2(normal[0], normal[1]))
    }
}

/// The window, opened at its maximized size when it is to be maximized
/// (eframe restores the maximized state; on X11 it maximizes the window once
/// it is shown).
pub fn open_at(builder: egui::ViewportBuilder, place: Place) -> egui::ViewportBuilder {
    match (builder.maximized, place.maximized_size) {
        (Some(true), Some(size)) => {
            let builder = builder.with_inner_size(size);
            match place.maximized_at {
                Some(at) => builder.with_position(at),
                None => builder,
            }
        }
        _ => builder,
    }
}

/// The saved `Place`.
#[cfg(target_os = "linux")]
pub fn saved_place() -> Place {
    serde_json::from_value(saved_settings()["window_place"].take()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAPTOP: Session = Session {
        wayland: true,
        x11: true,
        nvidia_offload: true,
    };

    #[test]
    fn a_maximized_window_opens_at_its_maximized_size() {
        let mut place = Place::default();
        assert!(place.follow(false, false, egui::vec2(1125.0, 800.0), None));
        assert!(place.follow(
            true,
            false,
            egui::vec2(2560.0, 1372.0),
            Some(egui::pos2(0.0, 32.0))
        ));
        assert!(!place.follow(true, false, egui::vec2(2560.0, 1372.0), None));
        assert!(!place.follow(false, true, egui::vec2(2560.0, 1440.0), None));
        // Opened at the maximized size, not yet maximized: not a normal size.
        assert!(!place.follow(false, false, egui::vec2(2560.0, 1372.0), None));
        let b = open_at(egui::ViewportBuilder::default().with_maximized(true), place);
        assert_eq!(b.inner_size, Some(egui::vec2(2560.0, 1372.0)));
        assert_eq!(b.position, Some(egui::pos2(0.0, 32.0)));
        let b = open_at(
            egui::ViewportBuilder::default().with_inner_size([1125.0, 800.0]),
            place,
        );
        assert_eq!(
            b.inner_size,
            Some(egui::vec2(1125.0, 800.0)),
            "not maximized"
        );
        // Un-maximized at the maximized size: back to the normal size.
        assert_eq!(
            place.size_after_unmaximizing(egui::vec2(2560.0, 1372.0)),
            Some(egui::vec2(1125.0, 800.0))
        );
        assert_eq!(
            place.size_after_unmaximizing(egui::vec2(1125.0, 800.0)),
            None
        );
    }

    #[test]
    fn an_nvidia_laptop_on_wayland_opens_through_xwayland() {
        assert!(decide(AUTOMATIC, LAPTOP).0);
    }

    #[test]
    fn otherwise_wayland_stays_wayland() {
        let one_chip = Session {
            nvidia_offload: false,
            ..LAPTOP
        };
        assert!(!decide(AUTOMATIC, one_chip).0);
        assert!(decide(X11, one_chip).0, "unless Settings asks for X11");
    }

    #[test]
    fn settings_can_keep_wayland() {
        assert!(!decide(WAYLAND, LAPTOP).0);
    }

    #[test]
    fn never_x11_where_it_cannot_open() {
        for s in [
            Session {
                x11: false,
                ..LAPTOP
            },
            Session {
                wayland: false,
                ..LAPTOP
            },
        ] {
            for choice in [AUTOMATIC, WAYLAND, X11] {
                assert!(!decide(choice, s).0, "{s:?}, choice {choice}");
            }
        }
    }
}
