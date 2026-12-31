// SPDX-License-Identifier: GPL-3.0-or-later
//! The window in each of its widths: nothing is cut off, and all has room for a finger.

use std::time::{Duration, Instant};

use gtk::prelude::*;

use crate::seen::{Seen, until};

/// Every button is large enough, and nothing is cut off.
pub fn look(seen: &Seen, page: &str) {
    until("all have their size", || {
        seen.parts::<gtk::Button>().iter().all(|button| button.width() > 0)
    });
    for button in seen.parts::<gtk::Button>() {
        let place = button.compute_bounds(&seen.0).unwrap();
        // Seven days of 44 are wider than a quarter of a small screen.
        let least = if button.has_css_class("day") {
            (seen.0.width() as f32 / 7.0).floor().min(44.0)
        } else {
            44.0
        };
        assert!(
            place.width() >= least && place.height() >= 44.0,
            "{page}: {button:?}: {place:?}"
        );
        assert!(
            place.x() >= 0.0 && place.x() + place.width() <= seen.0.width() as f32,
            "{page}: {:?} {:?} {place:?} is cut off",
            button.label(),
            button.tooltip_text()
        );
    }
}

/// Save what the window looks like, when somebody wants to see it.
fn shoot(seen: &Seen, name: &str) {
    let Some(folder) = std::env::var_os("SHOTS") else {
        return;
    };
    let (width, height) = (f64::from(seen.0.width()), f64::from(seen.0.height()));
    let snapshot = gtk::Snapshot::new();
    snapshot.scale(2.0, 2.0);
    gtk::WidgetPaintable::new(Some(&seen.0)).snapshot(&snapshot, width, height);
    // GTK gives nothing while it draws.
    let Some(node) = snapshot.to_node() else { return };
    let texture = seen.0.renderer().unwrap().render_texture(node, None);
    let language = std::env::var("LC_ALL").unwrap_or_default();
    let file = format!("{}-{name}.png", language.get(..2).unwrap_or("en"));
    texture.save_to_png(std::path::Path::new(&folder).join(file)).unwrap();
}

/// Half of a screen of 1280 points is 612 wide. This was once cut off.
pub fn half(seen: &Seen) {
    for (width, page) in [
        (987, "month"),
        (612, "month"),
        (612, "week"),
        (987, "week"),
        (302, "week"),
        (302, "month"),
    ] {
        seen.0.set_default_size(width, 610);
        until("the window has this width", || seen.0.width() == width);
        seen.act(page);
        let end = Instant::now() + Duration::from_millis(100);
        until("the parts have their places", || Instant::now() > end);
        look(seen, &format!("{page} at {width}"));
        shoot(seen, &format!("{width}-{page}"));
        let is_wide = seen.of_class::<gtk::Box>("body")[0].orientation() == gtk::Orientation::Horizontal;
        assert_eq!(is_wide, width == 987, "{page} at {width}");
    }
}

/// The size of a phone.
pub fn narrow(seen: &Seen) {
    seen.0.set_default_size(377, 610);
    let small = || seen.0.width() <= 377 && seen.0.height() <= 610;
    until("the parts stand below each other", || {
        seen.0.width() <= 377 && seen.of_class::<gtk::Box>("body")[0].orientation() == gtk::Orientation::Vertical
    });
    let end = Instant::now() + Duration::from_millis(100);
    until("they have their places", || Instant::now() > end);
    look(seen, "narrow month");
    assert!(small(), "{} x {}", seen.0.width(), seen.0.height());
    seen.act("week");
    assert_eq!(seen.of_class::<gtk::Button>("head").len(), 3);
    look(seen, "narrow days");
    let shown = seen.texts("number");
    seen.act("on");
    assert_ne!(seen.texts("number"), shown);
    seen.act("new");
    let end = Instant::now() + Duration::from_millis(100);
    until("the fields have the whole window", || Instant::now() > end);
    look(seen, "narrow editor");
    until("the window has the size of a phone", small);
}
