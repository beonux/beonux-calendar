// SPDX-License-Identifier: GPL-3.0-or-later
//! Colours and labels, as a person chooses them from the compact colour popover.

use std::fs;
use std::time::{Duration, Instant};

use beonux_calendar_core::{Calendar, Colour, Day, Event, Moment, Task, When, write};
use gtk::gio;
use gtk::prelude::*;

use crate::seen::{Seen, all, kept, until};
use crate::widths::{look, shoot};

fn dot(seen: &Seen) -> gtk::MenuButton {
    seen.of_class::<gtk::MenuButton>("colour-dot").remove(0)
}

fn popover_root(seen: &Seen) -> gtk::Widget {
    let button = dot(seen);
    button.popup();
    let child = button.popover().unwrap().child().unwrap();
    until("the colour popover is open", || child.is_visible() && child.width() > 0);
    child
}

/// The buttons for the colours inside the colour popover, in their order.
fn buttons(seen: &Seen) -> Vec<gtk::ToggleButton> {
    let parts = all(&popover_root(seen));
    let buttons: Vec<gtk::ToggleButton> = parts
        .into_iter()
        .filter_map(|part| part.downcast::<gtk::ToggleButton>().ok())
        .filter(|button| button.has_css_class("colour"))
        .collect();
    assert_eq!(buttons.len(), 8);
    buttons
}

/// The field for the label inside the colour popover.
fn label(seen: &Seen) -> gtk::Entry {
    let parts = all(&popover_root(seen));
    parts
        .into_iter()
        .filter_map(|part| part.downcast::<gtk::Entry>().ok())
        .next()
        .unwrap()
}

/// Press this colour, and the others are not chosen any more.
fn press(seen: &Seen, at: usize) {
    let buttons = buttons(seen);
    buttons[at].emit_clicked();
    let chosen = buttons.iter().map(gtk::ToggleButton::is_active);
    assert_eq!(chosen.filter(|is_on| *is_on).count(), 1);
    assert!(buttons[at].is_active());
}

pub fn choose(seen: &Seen) {
    seen.add("Letter", 0);
    assert!(
        !fs::read_to_string(kept()).unwrap().contains("COLOR"),
        "nobody chose one"
    );
    seen.open_event("Letter");
    assert!(buttons(seen)[0].is_active(), "indigo, as before");
    label(seen).set_text("Never mind");
    press(seen, 1);
    assert_eq!(label(seen).text(), "");
    label(seen).set_text("Work");
    press(seen, 0);
    assert_eq!(label(seen).text(), "Never mind");
    press(seen, 1);
    assert_eq!(label(seen).text(), "Work");
    // The key saves, as in the title.
    label(seen).emit_activate();
    assert!(seen.piece("Letter").has_css_class("blue"));
    assert!(seen.piece("Letter").tooltip_text().unwrap().ends_with(", Work"));
    let text = fs::read_to_string(kept()).unwrap();
    assert!(
        text.contains("COLOR:blue") && text.contains("LABEL;COLOR=blue:Work"),
        "{text}"
    );
    assert!(!text.contains("Never mind"));
    // The next event of this colour has the label, and a new name is for both.
    seen.add("Call", 0);
    seen.open_event("Call");
    assert!(
        buttons(seen)[0].is_active() && label(seen).text().is_empty(),
        "a new event is indigo"
    );
    press(seen, 1);
    assert_eq!(label(seen).text(), "Work");
    label(seen).set_text("Office");
    dot(seen).popdown();
    seen.press("Done");
    assert!(seen.piece("Call").tooltip_text().unwrap().ends_with(", Office"));
    assert!(seen.piece("Letter").tooltip_text().unwrap().ends_with(", Office"));
    found(seen);
    seen.act("undo");
    assert!(seen.piece("Letter").tooltip_text().unwrap().ends_with(", Work"));
    keeps_unknown_colour(seen);
}

/// An unknown colour stays until a person chooses another, and a colour inside an alarm stays always.
fn keeps_unknown_colour(seen: &Seen) {
    let text = fs::read_to_string(kept()).unwrap();
    let other = "SUMMARY:Visit\r\nCOLOR:turquoise\r\nBEGIN:VALARM\r\nCOLOR:gold\r\nEND:VALARM";
    fs::write(kept(), text.replace("SUMMARY:Call", other)).unwrap();
    until("the change is seen", || {
        seen.of_class::<gtk::Button>("piece")
            .iter()
            .any(|piece| piece.tooltip_text().is_some_and(|text| text.starts_with("Visit")))
    });
    seen.open_event("Visit");
    seen.entry("What is it?").set_text("Walk");
    seen.press("Done");
    let text = fs::read_to_string(kept()).unwrap();
    assert!(
        text.contains("COLOR:turquoise") && text.contains("COLOR:gold"),
        "{text}"
    );
    seen.open_event("Walk");
    press(seen, 3);
    dot(seen).popdown();
    seen.press("Done");
    let text = fs::read_to_string(kept()).unwrap();
    assert!(
        text.contains("COLOR:green") && !text.contains("COLOR:turquoise"),
        "{text}"
    );
    assert!(text.contains("COLOR:gold"), "{text}");
}

/// The search finds the events of a label.
fn found(seen: &Seen) {
    seen.act("search");
    let search = &seen.parts::<gtk::SearchEntry>()[0];
    search.set_text("offi");
    until("both are found", || {
        seen.texts("chosen-day").contains(&"Found".to_owned()) && seen.rows().len() == 2
    });
    seen.act("cancel");
}

/// All is large enough for a finger, and no name is cut off, in each width and with the largest letters.
pub fn fit(seen: &Seen) {
    let settings = gtk::Settings::default().unwrap();
    let usual = settings.gtk_xft_dpi();
    for (size, letters) in [(usual, ""), (usual * 3 / 2, "-large")] {
        settings.set_gtk_xft_dpi(size);
        for width in [987, 612, 302] {
            seen.0.set_default_size(width, 610);
            until("the window has this width", || seen.0.width() == width);
            seen.view("day");
            seen.view("new");
            press(seen, 2);
            label(seen).set_text("École et musique");
            names_are_whole(seen);
            dot(seen).popdown();
            seen.view("line");
            look(seen, "colours");
            shoot(seen, &format!("{width}-colours{letters}"));
            seen.act("cancel");
        }
    }
    settings.set_gtk_xft_dpi(usual);
}

fn names_are_whole(seen: &Seen) {
    let buttons = buttons(seen);
    let end = Instant::now() + Duration::from_millis(120);
    until("the colour popover has laid out", || Instant::now() > end);
    for button in buttons {
        let parts = all(button.upcast_ref()).into_iter();
        for name in parts.filter_map(|part| part.downcast::<gtk::Label>().ok()) {
            let wanted = name.layout().pixel_size().0;
            assert!(
                name.width() >= wanted,
                "{} has {} of {wanted}",
                name.label(),
                name.width()
            );
        }
    }
}

/// Switch between the light and the dark look when the desktop schema is there.
fn theme(dark: bool) {
    const ID: &str = "org.gnome.desktop.interface";
    const KEY: &str = "color-scheme";
    let schema = gio::SettingsSchemaSource::default().and_then(|source| source.lookup(ID, true));
    if schema.is_some_and(|schema| schema.has_key(KEY)) {
        let settings = gio::Settings::new(ID);
        let value = if dark { "prefer-dark" } else { "default" };
        let _ = settings.set_string(KEY, value);
    }
}

/// A week full of all eight colours, with labels and an all-day event, starting on `monday`.
fn sample(monday: Day, with_clash: bool) -> Calendar {
    let at = |day: Day, hour: u16| Moment::new(day, hour * 60).unwrap();
    let mut calendar = Calendar::default();
    calendar.call(Colour::Blue, "Work");
    calendar.call(Colour::Teal, "Health");
    calendar.call(Colour::Orange, "Focus");
    calendar.call(Colour::Pink, "Family");
    let items = [
        ("standup", "Stand-up", Colour::Indigo, monday, 9, 10, false),
        ("review", "Design review", Colour::Blue, monday, 10, 12, false),
        ("swim", "Swim", Colour::Teal, monday, 13, 14, false),
        ("lunch", "Lunch with Jo", Colour::Green, monday.plus(1), 11, 13, false),
        ("piano", "Piano", Colour::Yellow, monday.plus(2), 10, 12, false),
        ("dentist", "Dentist", Colour::Red, monday.plus(3), 9, 11, false),
        ("dinner", "Dinner", Colour::Pink, monday.plus(4), 11, 13, false),
        ("focus", "Write report", Colour::Orange, monday.plus(1), 9, 11, true),
    ];
    for (id, title, colour, day, from, to, is_task) in items {
        let mut event = Event::new(id, title, When::times(at(day, from), at(day, to)));
        event.colour = colour;
        if is_task {
            event.task = Some(Task::default());
        }
        calendar.put(event);
    }
    if with_clash {
        let mut clash = Event::new(
            "clash",
            "Team call",
            When::times(at(monday.plus(1), 9), at(monday.plus(1), 10)),
        );
        clash.colour = Colour::Blue;
        calendar.put(clash);
    }
    let mut trip = Event::new("trip", "Conference", When::days(monday, monday.plus(2)));
    trip.colour = Colour::Green;
    calendar.put(trip);
    let mut rest = Event::new("rest", "Day off", When::days(monday.plus(5), monday.plus(5)));
    rest.colour = Colour::Teal;
    calendar.put(rest);
    calendar
}

fn write_calendar(calendar: &Calendar, today: Day) {
    let stamp = Moment::new(today, 0).unwrap();
    let file = kept();
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    let staging = file.with_extension("other");
    fs::write(&staging, write(calendar, stamp)).unwrap();
    fs::rename(staging, &file).unwrap();
}

/// Scroll the hours to `hour` so those events are in sight.
fn scroll_to(seen: &Seen, hour: f64) {
    let mut hours = seen.parts::<gtk::ScrolledWindow>();
    hours.retain(|part| part.vadjustment().upper() > 2_000.0);
    if let Some(scroll) = hours.first() {
        scroll.vadjustment().set_value(hour * 89.0);
    }
}

fn pause(ms: u64) {
    let end = Instant::now() + Duration::from_millis(ms);
    until("the window has settled", || Instant::now() > end);
}

fn check_views(seen: &Seen, dark: bool, mode: &str) {
    theme(dark);
    pause(150);
    for page in ["day", "week", "month", "year"] {
        seen.view(page);
        pause(100);
        scroll_to(seen, 8.0);
        pause(80);
        look(seen, &format!("{page}-{mode}"));
        shoot(seen, &format!("colour-{page}-{mode}"));
    }
    seen.view("day");
    scroll_to(seen, 8.0);
    pause(80);
    seen.open_event("Design review");
    pause(100);
    look(seen, &format!("fields-{mode}"));
    shoot(seen, &format!("colour-fields-{mode}"));
    seen.act("cancel");
}

fn check_plan(seen: &Seen, monday: Day, today: Day) {
    write_calendar(&sample(monday, true), today);
    seen.view("week");
    until("the plan is offered", || {
        !seen.of_class::<gtk::Box>("offer").is_empty()
            && seen
                .of_class::<gtk::Button>("piece")
                .iter()
                .any(|piece| piece.has_css_class("new"))
    });
    for (dark, mode) in [(false, "light"), (true, "dark")] {
        theme(dark);
        pause(200);
        scroll_to(seen, 12.0);
        pause(80);
        look(seen, &format!("plan-{mode}"));
        shoot(seen, &format!("colour-plan-{mode}"));
    }
}

/// Day, week, month, year, the compact inspector and a plan in colour, in light and in dark.
pub fn pages(seen: &Seen) {
    let now = gtk::glib::DateTime::now_local().unwrap();
    let today = Day::new(now.year(), now.month() as u32, now.day_of_month() as u32).unwrap();
    let monday = today.week_start(0).plus(7);
    write_calendar(&sample(monday, false), today);
    seen.view("week");
    seen.act("on");
    until("the coloured events are seen", || {
        seen.of_class::<gtk::Button>("piece").len() >= 8
    });
    seen.of_class::<gtk::Button>("head")[0].emit_clicked();
    until("the day is open", || seen.of_class::<gtk::Button>("head").is_empty());
    for (dark, mode) in [(false, "light"), (true, "dark")] {
        check_views(seen, dark, mode);
    }
    check_plan(seen, monday, today);
    theme(false);
}
