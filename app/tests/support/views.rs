// SPDX-License-Identifier: GPL-3.0-or-later
//! The three pages: a day, a week and a month.

use std::fs;

use gtk::prelude::*;

use crate::seen::{Seen, kept, until};

/// Seven is the first hour, unless now or the next hour would be out of sight.
fn begins_well(hours: &gtk::Adjustment) -> bool {
    let now = gtk::glib::DateTime::now_local().unwrap();
    let now = f64::from(now.hour() * 60 + now.minute()) * 89.0 / 60.0;
    let (top, end) = (hours.value(), hours.value() + hours.page_size());
    let next = (now + 89.0).min(hours.upper());
    let is_early = now - 9.0 < 623.0;
    let is_late = now + 98.0 > 623.0 + hours.page_size();
    let is_seven = (top - 623.0).abs() < 1.0;
    top <= now && next <= end + 2.0 && (is_seven || is_early || is_late)
}

pub fn week(seen: &Seen) {
    seen.add("Dentist", 0);
    seen.act("new");
    seen.write("Beginning", "9:30");
    seen.entry("What is it?").set_text("Call");
    seen.press("Done");
    seen.act("new");
    seen.parts::<gtk::Switch>()[0].set_active(true);
    seen.entry("What is it?").set_text("Trip");
    seen.press("Done");
    seen.act("week");
    assert_eq!(seen.of_class::<gtk::Button>("head").len(), 7);
    let pieces = || seen.of_class::<gtk::Button>("piece");
    until("the events have their place", || {
        pieces().len() == 3 && pieces().iter().all(|piece| piece.width() > 0)
    });
    let mut hours = seen.parts::<gtk::ScrolledWindow>();
    hours.retain(|part| part.vadjustment().upper() > 2_000.0);
    let first_hour = hours[0].vadjustment();
    until("the day begins at seven, or now is in sight", || {
        begins_well(&first_hour)
    });
    let place = |title| seen.place(title);
    until("they lie between their hours", || {
        place("Dentist").height() > 80.0 && place("Call").height() > 80.0
    });
    let (first, second) = (place("Dentist"), place("Call"));
    assert!(
        (second.y() - first.y() - 44.5).abs() < 2.0,
        "half an hour later: {first:?} {second:?}"
    );
    assert!(
        second.x() >= first.x() + first.width() - 2.0,
        "beside each other: {first:?} {second:?}"
    );
    assert!((first.y() - 9.0 * 89.0).abs() < 3.0, "{first:?}");
    seen.piece("Dentist").emit_clicked();
    assert_eq!(seen.entry("What is it?").text(), "Dentist");
    seen.act("cancel");
    let numbers = seen.texts("number");
    seen.act("on");
    assert!(seen.of_class::<gtk::Button>("piece").is_empty());
    seen.act("back");
    assert_eq!(seen.texts("number"), numbers);
    seen.act("month");
    assert!([35, 42].contains(&seen.of_class::<gtk::Button>("day").len()));
}

/// The line that says "Saved." takes height away, and the event of a late hour is still seen whole.
pub fn saved(seen: &Seen) {
    for (title, hour) in [("Lunch", "13"), ("Supper", "22"), ("Swim", "6")] {
        seen.act("new");
        seen.write("Beginning", hour);
        seen.entry("What is it?").set_text(title);
        seen.press("Done");
        let mut hours = seen.parts::<gtk::ScrolledWindow>();
        hours.retain(|part| part.vadjustment().upper() > 2_000.0);
        until(title, || {
            let place = seen.piece(title).compute_bounds(&hours[0]).unwrap();
            place.height() > 80.0 && place.y() >= 0.0 && place.y() + place.height() <= hours[0].height() as f32
        });
    }
}

/// A day of the large month is no longer than the golden ratio, and the year shows all twelve months.
pub fn squares(seen: &Seen) {
    seen.0.set_default_size(770, 680);
    until("it has its size in the row", || {
        (seen.0.width(), seen.0.height()) == (770, 680)
    });
    let days = || {
        let days = seen.of_class::<gtk::Button>("day").into_iter();
        days.map(|day| (day.width() as f32, day.height() as f32))
            .collect::<Vec<_>>()
    };
    seen.view("day");
    let pages = &seen.of_class::<gtk::Box>("week")[0];
    assert!(pages.width() > 600, "full-bleed day view uses the full width");
    seen.view("month");
    let large = days();
    assert!(
        large
            .iter()
            .all(|(wide, high)| (0.618..=1.618).contains(&(wide / high))),
        "{large:?}"
    );
    seen.view("year");
    assert_eq!(seen.of_class::<gtk::Button>("year-month-head").len(), 12);
}

pub fn open_day(seen: &Seen) {
    for (page, class) in [("month", "day"), ("week", "head")] {
        seen.view(page);
        let other = seen.of_class::<gtk::Button>(class);
        let other = other.iter().rfind(|day| !day.has_css_class("chosen")).unwrap();
        let number = Seen::number(other);
        other.emit_clicked();
        assert!(seen.of_class::<gtk::Button>("head").is_empty(), "one day alone");
        assert!(seen.text("title").contains(&number), "{}", seen.text("title"));
        let body = &seen.of_class::<gtk::Box>("body")[0];
        assert!(!body.can_target(), "a second press goes nowhere");
        until("the next press counts again", || body.can_target());
    }
    seen.view("year");
    let june = seen.of_class::<gtk::Button>("year-month-head").remove(5);
    june.emit_clicked();
    assert!([35, 42].contains(&seen.of_class::<gtk::Button>("day").len()));
    assert!(seen.text("title").contains("June"), "{}", seen.text("title"));
}

/// The hours stay where they are when fields close and when the menu does. A pressed event gives the keys to its title.
pub fn stays(seen: &Seen) {
    seen.add("Dentist", 0);
    seen.view("week");
    let mut hours = seen.parts::<gtk::ScrolledWindow>();
    hours.retain(|part| part.vadjustment().upper() > 2_000.0);
    let hours = hours[0].vadjustment();
    let wait = || {
        let end = std::time::Instant::now() + std::time::Duration::from_millis(500);
        until("GTK had time to scroll", || std::time::Instant::now() > end);
    };
    let menu = &seen.parts::<gtk::MenuButton>()[0];
    for _ in 0..2 {
        let piece = seen.piece("Dentist");
        assert!(!piece.gets_focus_on_click());
        piece.grab_focus();
        wait();
        let stood = hours.value();
        piece.emit_clicked();
        wait();
        let title = seen.entry("What is it?");
        assert!(title.focus_child().is_some(), "the title has the keys");
        seen.act("cancel");
        wait();
        menu.popup();
        wait();
        menu.popdown();
        wait();
        assert!((hours.value() - stood).abs() < 1.0, "from {stood} to {}", hours.value());
    }
}

/// A finger swipe over the hours or year scrolls instead of opening an event or day; a tap still works.
pub fn touch_swipe(seen: &Seen) {
    seen.view("day");
    let hours = seen.of_class::<gtk::Box>("hours")[0].parent().unwrap();
    let tap = hours
        .observe_controllers()
        .into_iter()
        .filter_map(|item| item.ok()?.downcast::<gtk::GestureClick>().ok())
        .find(|c| c.is_touch_only())
        .expect("hours must have a touch-only click gesture for finger taps");
    tap.emit_by_name::<()>("pressed", &[&1_i32, &40.0_f64, &80.0_f64]);
    tap.emit_by_name::<()>("released", &[&1_i32, &40.0_f64, &260.0_f64]);
    assert!(seen.of_class::<gtk::Box>("editor").is_empty());
    tap.emit_by_name::<()>("pressed", &[&1_i32, &40.0_f64, &80.0_f64]);
    tap.emit_by_name::<()>("released", &[&1_i32, &40.0_f64, &82.0_f64]);
    assert!(!seen.of_class::<gtk::Box>("editor").is_empty());
    seen.act("cancel");
    let drag = hours
        .observe_controllers()
        .into_iter()
        .filter_map(|item| item.ok()?.downcast::<gtk::GestureDrag>().ok())
        .next()
        .expect("hours must have a mouse drag gesture");
    drag.emit_by_name::<()>("drag-begin", &[&40.0_f64, &800.0_f64]);
    drag.emit_by_name::<()>("drag-end", &[&0.0_f64, &90.0_f64]);
    assert!(!seen.of_class::<gtk::Box>("editor").is_empty());
    seen.act("cancel");
    check_year_and_month_touch(seen);
}

fn check_year_and_month_touch(seen: &Seen) {
    seen.view("year");
    let year_grid = seen.of_class::<gtk::Grid>("year-days").remove(0);
    let year_click = year_grid
        .observe_controllers()
        .into_iter()
        .filter_map(|item| item.ok()?.downcast::<gtk::GestureClick>().ok())
        .next()
        .expect("year month grid has a click gesture");
    year_click.emit_by_name::<()>("pressed", &[&1_i32, &40.0_f64, &60.0_f64]);
    year_click.emit_by_name::<()>("released", &[&1_i32, &40.0_f64, &200.0_f64]);
    assert_eq!(seen.of_class::<gtk::Button>("year-month-head").len(), 12);
    // Tapping a day cell in Year view opens that day.
    let (w, h) = (f64::from(year_grid.width()), f64::from(year_grid.height()));
    year_click.emit_by_name::<()>("pressed", &[&1_i32, &(w * 0.5), &(h * 0.5)]);
    year_click.emit_by_name::<()>("released", &[&1_i32, &(w * 0.5), &(h * 0.5)]);
    assert!(seen.of_class::<gtk::Button>("head").is_empty());
    seen.view("month");
    let month = seen.of_class::<gtk::Grid>("month").remove(0);
    assert_no_drag(&month);
    let anchor = seen.of_class::<gtk::MenuButton>("date-anchor").remove(0);
    anchor.popup();
    let pop = anchor.popover().unwrap().child().unwrap();
    until("small month is open", || pop.is_visible());
    let small = crate::seen::all(&pop)
        .into_iter()
        .filter_map(|p| p.downcast::<gtk::Grid>().ok())
        .find(|g| g.has_css_class("month"))
        .unwrap();
    assert_no_drag(&small);
    anchor.popdown();
}

fn assert_no_drag(grid: &gtk::Grid) {
    let drags = grid
        .observe_controllers()
        .into_iter()
        .filter_map(|item| item.ok()?.downcast::<gtk::GestureDrag>().ok())
        .count();
    assert_eq!(drags, 0);
}

/// An event that is drawn anew keeps the keys, in the week and day hours.
pub fn keys(seen: &Seen) {
    seen.add("Dentist", 0);
    for (page, class) in [("week", "piece"), ("day", "piece")] {
        seen.view(page);
        let event = || seen.of_class::<gtk::Button>(class).into_iter().next();
        until("the event is seen", || event().is_some_and(|event| event.width() > 0));
        let was = event().unwrap();
        assert!(was.grab_focus());
        // Another program changes something.
        let new = kept().with_extension("other");
        let text = fs::read_to_string(kept()).unwrap();
        fs::write(&new, text.replace("SUMMARY:", "SUMMARY:A ")).unwrap();
        fs::rename(new, kept()).unwrap();
        until("the new one has the keys", || {
            event().is_some_and(|event| event != was && event.is_focus())
        });
    }
}
