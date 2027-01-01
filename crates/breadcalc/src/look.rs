//! Colours, sizes and motion: Knead's when it is there, else the wallpaper's,
//! else the defaults in bread-ui's `theme.slint` (which are Knead's).

use bread_ui::{apply_knead, apply_wallpaper, follow};
use serde_json::Value;
use slint::{ComponentHandle, Timer};

use crate::{Calculator, Theme};

/// Take the look from Knead.
pub fn from_knead(window: &Calculator, all: &Value) {
    let theme = window.global::<Theme>();
    apply_knead!(theme, all);
    window.invoke_match_tone();
}

/// Take the look from a wallpaper palette when Knead is not running.
fn from_wallpaper(window: &Calculator, all: &Value) {
    let theme = window.global::<Theme>();
    apply_wallpaper!(theme, all);
    window.invoke_match_tone();
}

/// Take the look and keep it current. The returned timer must be kept for as
/// long as the window, or the wallpaper is no longer followed.
pub fn follow(window: &Calculator) -> Option<Timer> {
    let knead = window.as_weak();
    let wallpaper = window.as_weak();
    follow!(
        move |all| {
            let weak = knead.clone();
            let _ = weak.upgrade_in_event_loop(move |window| from_knead(&window, &all));
        },
        move |all| {
            if let Some(window) = wallpaper.upgrade() {
                from_wallpaper(&window, &all);
            }
        }
    )
}
