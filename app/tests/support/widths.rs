// SPDX-License-Identifier: GPL-3.0-or-later
//! The window in each of its widths: nothing is cut off, and all has room for a finger.

use std::time::{Duration, Instant};

use gtk::prelude::*;

use crate::seen::{Seen, until};

/// The texts as they are seen: no word of another language, no two spaces, and French marks with their own space.
fn reads_well(seen: &Seen, page: &str) {
    let labels = seen.parts::<gtk::Label>().into_iter().map(|label| label.label());
    let about = seen
        .parts::<gtk::Button>()
        .into_iter()
        .filter_map(|button| button.tooltip_text());
    let is_french = std::env::var("LC_ALL").is_ok_and(|language| language.starts_with("fr"));
    for text in labels.chain(about) {
        assert!(!text.contains("  "), "{page}: two spaces in {text}");
        let is_loose = [" :", " ;", " ?", " !", " %", " »", "« "]
            .into_iter()
            .any(|mark| text.contains(mark));
        assert!(!is_loose, "{page}: an ordinary space beside a mark in {text}");
        if is_french {
            is_all_french(&text, page);
        }
    }
}

fn is_all_french(text: &str, page: &str) {
    let marks = text.chars().zip(text.chars().skip(1));
    let is_bare = marks
        .into_iter()
        .any(|(one, next)| one.is_alphabetic() && ":;?!".contains(next));
    assert!(!is_bare, "{page}: no space before the mark in {text}");
    let mut table = include_str!("../../languages/fr.txt")
        .lines()
        .filter_map(|line| line.split_once(" = "));
    let is_english = table.any(|(english, french)| english == text && french != english);
    assert!(!is_english, "{page}: {text} is not French");
}

/// Every button is large enough, and nothing is cut off.
pub fn look(seen: &Seen, page: &str) {
    reads_well(seen, page);
    let fits = |button: &gtk::Button| {
        let place = button.compute_bounds(&seen.0);
        let right = place.map_or(f32::MAX, |place| place.x() + place.width());
        button.width() > 0 && right <= seen.0.width() as f32
    };
    // GTK gives the places a little later than the width. What is still cut off after a second stays so.
    let end = Instant::now() + Duration::from_secs(1);
    until("all have their places", || {
        seen.parts::<gtk::Button>().iter().all(fits) || Instant::now() > end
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
pub fn shoot(seen: &Seen, name: &str) {
    let Some(folder) = std::env::var_os("SHOTS") else {
        return;
    };
    let (width, height) = (f64::from(seen.0.width()), f64::from(seen.0.height()));
    // GTK gives nothing while it draws.
    let node = std::cell::OnceCell::new();
    until("the window is drawn", || {
        let snapshot = gtk::Snapshot::new();
        snapshot.scale(2.0, 2.0);
        gtk::WidgetPaintable::new(Some(&seen.0)).snapshot(&snapshot, width, height);
        snapshot.to_node().is_some_and(|drawn| node.set(drawn).is_ok())
    });
    let texture = seen.0.renderer().unwrap().render_texture(node.get().unwrap(), None);
    let language = std::env::var("LC_ALL").unwrap_or_default();
    let file = format!("{}-{name}.png", language.get(..2).unwrap_or("en"));
    texture.save_to_png(std::path::Path::new(&folder).join(file)).unwrap();
}

/// Half of a screen of 1280 points is 612 wide. This was once cut off. All fits with the usual letters and with the
/// largest that System Settings offers.
pub fn half(seen: &Seen) {
    let settings = gtk::Settings::default().unwrap();
    let usual = settings.gtk_xft_dpi();
    each_width(seen, "");
    plans_fit(seen, "");
    settings.set_gtk_xft_dpi(usual * 3 / 2);
    each_width(seen, "-large");
    plans_fit(seen, "-large");
    settings.set_gtk_xft_dpi(usual);
}

/// What a plan proposes stands below the days, whole, in each width. So does the page with the planning hours.
fn plans_fit(seen: &Seen, letters: &str) {
    let is_french = std::env::var("LC_ALL").is_ok_and(|language| language.starts_with("fr"));
    // In French, "20 heures" is a time of the day.
    let lines = if is_french {
        ["2 heures pour les diapos", "600 min pour le livre"]
    } else {
        ["2 hours for the slides", "20 hours for the book"]
    };
    let entry = || {
        let all = seen.of_class::<gtk::Box>("ask")[0].clone();
        crate::seen::all(all.upcast_ref())
            .into_iter()
            .find_map(|part| part.downcast::<gtk::Entry>().ok())
    };
    for width in [987, 612, 302] {
        seen.0.set_default_size(width, 610);
        until("the window has this width", || seen.0.width() == width);
        seen.view("week");
        for (name, line) in ["fits", "none"].into_iter().zip(lines) {
            let entry = entry().unwrap();
            entry.set_text(line);
            entry.emit_activate();
            let why = seen.of_class::<gtk::Box>("offer")[0].clone();
            let why = crate::seen::all(why.upcast_ref())
                .into_iter()
                .find_map(|part| part.downcast::<gtk::ToggleButton>().ok());
            why.unwrap().set_active(true);
            let end = Instant::now() + Duration::from_millis(400);
            until("the reasons are open", || Instant::now() > end);
            let about = format!("a plan that {name} at {width}{letters}");
            look(seen, &about);
            stands_below_the_days(seen, &about);
            shoot(seen, &format!("{width}-plan-{name}{letters}"));
            seen.act("not-now");
            entry.set_text("");
        }
        seen.view("planning");
        look(seen, &format!("planning hours at {width}{letters}"));
        shoot(seen, &format!("{width}-planning{letters}"));
        seen.act("cancel");
    }
}

fn stands_below_the_days(seen: &Seen, about: &str) {
    let place = |class: &str| seen.of_class::<gtk::Box>(class)[0].compute_bounds(&seen.0).unwrap();
    let (days, card, line) = (place("body"), place("offer"), place("ask"));
    no_empty_line(seen, about);
    assert!(days.y() + days.height() <= card.y(), "{about}: {days:?} {card:?}");
    assert!(card.y() + card.height() <= line.y(), "{about}: {card:?} {line:?}");
    assert!(line.y() + line.height() <= seen.0.height() as f32, "{about}: {line:?}");
    assert!(days.height() > 89.0, "{about}: an hour is seen: {days:?}");
}

/// Where all words have room, the buttons come right after them.
fn no_empty_line(seen: &Seen, about: &str) {
    let card: gtk::Widget = seen.of_class::<gtk::Box>("offer")[0].clone().upcast();
    let parts = crate::seen::all(&card);
    let scroll = parts
        .into_iter()
        .find_map(|part| part.downcast::<gtk::ScrolledWindow>().ok())
        .unwrap();
    let words = scroll.child().and_then(|port| port.first_child()).unwrap();
    let room = scroll.height() - words.measure(gtk::Orientation::Vertical, words.width()).1;
    assert!(room <= 0, "{about}: {room} points are empty under the words");
}

fn each_width(seen: &Seen, letters: &str) {
    for (width, page) in [
        (987, "day"),
        (987, "year"),
        (770, "day"),
        (770, "month"),
        (612, "day"),
        (612, "week"),
        (612, "month"),
        (612, "year"),
        (302, "month"),
        (302, "week"),
        (302, "day"),
        (302, "year"),
    ] {
        seen.0.set_default_size(width, 610);
        until("the window has this width", || seen.0.width() == width);
        seen.view(page);
        let end = Instant::now() + Duration::from_millis(120);
        until("the parts have their places", || Instant::now() > end);
        look(seen, &format!("{page} at {width}{letters}"));
        keeps_shapes(seen);
        shoot(seen, &format!("{width}-{page}{letters}"));
        seen.view("new");
        look(seen, &format!("an event beside {page} at {width}{letters}"));
        seen.act("cancel");
    }
}

/// The ground of a number is a circle, no time is cut off, and the full date is whole on wide and medium screens.
fn keeps_shapes(seen: &Seen) {
    for number in seen.of_class::<gtk::Label>("number") {
        let (wide, high) = (number.width(), number.height());
        assert!((wide - high).abs() <= 1, "{} is {wide} x {high}", number.label());
    }
    for time in seen.of_class::<gtk::Label>("time") {
        assert!(!time.layout().is_ellipsized(), "{}", time.label());
    }
    if seen.0.width() >= 612 {
        let title = &seen.of_class::<gtk::Label>("title")[0];
        assert!(!title.layout().is_ellipsized(), "full date cut off: {}", title.label());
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
    look(seen, "narrow day");
    seen.view("month");
    look(seen, "narrow month");
    assert!(small(), "{} x {}", seen.0.width(), seen.0.height());
    seen.view("week");
    assert_eq!(seen.of_class::<gtk::Button>("head").len(), 3);
    look(seen, "narrow days");
    let shown = seen.texts("number");
    seen.act("on");
    assert_ne!(seen.texts("number"), shown);
    seen.view("year");
    look(seen, "narrow year");
    seen.act("new");
    let end = Instant::now() + Duration::from_millis(100);
    until("the fields have the whole window", || Instant::now() > end);
    look(seen, "narrow editor");
    until("the window has the size of a phone", small);
}
