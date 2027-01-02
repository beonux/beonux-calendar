// SPDX-License-Identifier: GPL-3.0-or-later
//! The same few steps many times: nothing drifts, neither the page nor a time, and a no leaves nothing behind.

use std::fs;

use beonux_calendar_core::{Calendar, Moment, Task, When, read, write};
use gtk::prelude::*;

use crate::seen::{Seen, kept, until};

const LINE: &str = "Example: 2 hours for the report by Friday";

fn file() -> String {
    fs::read_to_string(kept()).unwrap_or_default()
}

fn events() -> Calendar {
    read(&file(), &|_, _| None).unwrap()
}

fn begin(title: &str) -> Moment {
    let all = events();
    let event = all.events.iter().find(|event| event.title == title).unwrap();
    match event.when {
        When::Times(from, _) => from,
        When::Days(..) => panic!("{title} has hours"),
    }
}

/// What the card does when somebody presses "Snooze 15 min", in a program of its own.
fn snooze(title: &str) {
    let mut all = events();
    let event = all.events.iter_mut().find(|event| event.title == title).unwrap();
    let When::Times(from, to) = event.when else { panic!() };
    event.when = When::times(from.plus(15), to.plus(15));
    event.task = Some(Task {
        was: None,
        ..event.task.unwrap()
    });
    let new = kept().with_extension("card");
    fs::write(&new, write(&all, from)).unwrap();
    fs::rename(new, kept()).unwrap();
}

fn hours(seen: &Seen) -> gtk::Adjustment {
    let mut all = seen.parts::<gtk::ScrolledWindow>();
    all.retain(|part| part.vadjustment().upper() > 2_000.0);
    all[0].vadjustment()
}

/// Snooze, a look at the event, a plan, a yes and its undo, again and again at the end of a day.
pub fn drift(seen: &Seen) {
    seen.act("week");
    seen.write(LINE, "1 hour for the letter");
    seen.press("Accept");
    until("the events are read", || !events().events.is_empty());
    seen.view("week");
    let (first, hours) = (begin("Letter"), hours(seen));
    let end = hours.upper() - hours.page_size();
    for round in 1..=12 {
        hours.set_value(end);
        snooze("Letter");
        let wanted = first.plus(15 * round);
        let time = clock(wanted);
        until("the window shows the new time", || {
            seen.texts("time").iter().any(|text| text.starts_with(&time))
        });
        seen.piece("Letter").emit_clicked();
        seen.view("cancel");
        // Without the line that said "Scheduled." the page is higher, and its end comes sooner.
        let end = end.min(hours.upper() - hours.page_size());
        assert!(
            (hours.value() - end).abs() < 1.0,
            "round {round}: {} and not {end}",
            hours.value()
        );
        let before = events();
        seen.write(LINE, "45 min for the slides");
        seen.press("Accept");
        assert_eq!(events().events.len(), 2);
        // A yes brings the new time into sight, a moment later.
        seen.view("plan-back");
        assert_eq!(
            events(),
            before,
            "round {round}: a plan and its undo leave the events as they were"
        );
        assert_eq!(begin("Letter"), wanted, "round {round}: no time drifts");
    }
}

fn clock(at: Moment) -> String {
    format!("{:02}:{:02}", at.minute / 60, at.minute % 60)
}

/// The line that says "Saved." goes away alone: a plan waits on, and fields keep what was typed.
pub fn hushed(seen: &Seen) {
    seen.act("week");
    seen.write(LINE, "1 hour for the letter");
    seen.press("Accept");
    seen.write(LINE, "2 hours for the slides");
    seen.press("Close this line");
    seen.press("Not Now");
    seen.act("undo");
    until("it is undone", || events().events.is_empty());
    seen.act("new");
    seen.entry("What is it?").set_text("Dentist");
    seen.press("Close this line");
    assert_eq!(seen.entry("What is it?").text(), "Dentist");
    seen.press("Cancel");
}

/// A no changes no letter of the file, and there is nothing to undo.
pub fn refused(seen: &Seen) {
    seen.add("Dentist", 0);
    let before = file();
    for line in ["2 hours for the slides", "30 min for the letter by Friday"] {
        seen.write(LINE, line);
        seen.press("Not Now");
        assert_eq!(file(), before);
        seen.entry(LINE).set_text("");
    }
    seen.act("plan-back");
    assert_eq!(seen.note(), "There is no plan to undo.");
    assert_eq!(file(), before);
    // The last change is the event, and not a plan that nobody took.
    seen.act("undo");
    assert!(events().events.is_empty());
}
