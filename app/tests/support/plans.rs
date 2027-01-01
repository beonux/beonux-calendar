// SPDX-License-Identifier: GPL-3.0-or-later
//! The line at the foot, and the plan that it asks for: nothing moves before a yes.

use std::fs;

use gtk::prelude::*;

use crate::seen::{Seen, kept, until};
use crate::widths::{look, shoot};

const LINE: &str = "For example: 2 hours for the report by Friday";

fn file() -> String {
    fs::read_to_string(kept()).unwrap_or_default()
}

fn pieces(seen: &Seen, class: &str) -> usize {
    let mut pieces = seen.of_class::<gtk::Button>("piece");
    pieces.retain(|piece| piece.has_css_class(class));
    pieces.len()
}

/// The sentence of the card, when it is there.
fn offer(seen: &Seen) -> Option<String> {
    let card = seen.of_class::<gtk::Box>("offer").pop()?;
    Some(card.first_child().and_downcast::<gtk::Label>()?.label().into())
}

/// What a person types is understood before it is kept.
pub fn line(seen: &Seen) {
    seen.act("line");
    let line = seen.entry(LINE);
    line.set_text("the slides");
    let about = || {
        seen.of_class::<gtk::Box>("ask")[0]
            .first_child()
            .and_downcast::<gtk::Label>()
    };
    assert_eq!(about().unwrap().label(), "Say also when it is, or how long it takes.");
    line.emit_activate();
    assert!(line.has_css_class("wrong") && !kept().exists());
    line.set_text("Lunch with Ana tomorrow at 1pm");
    assert!(about().unwrap().label().starts_with("Lunch with Ana: "));
    assert!(about().unwrap().label().ends_with("13:00 – 14:00"));
    seen.press("Add");
    assert_eq!((seen.note().as_str(), line.text().as_str()), ("Saved.", ""));
    assert!(file().contains("T130000") && !about().unwrap().is_visible());
    assert!(!seen.piece("Lunch with Ana").has_css_class("new"));
}

fn in_fields(seen: &Seen) -> bool {
    let all = seen.parts::<gtk::Entry>();
    all.iter()
        .any(|entry| entry.placeholder_text().is_some_and(|text| text == "What is it?"))
}

/// One question at a time: the plan waits behind the fields of an event.
fn steps_back(seen: &Seen) {
    seen.act("new");
    until("only the fields are seen", || offer(seen).is_none() && in_fields(seen));
    seen.press("Cancel");
    until("the plan is back", || offer(seen).is_some() && !in_fields(seen));
}

/// A task gets a time, and only a yes keeps it.
pub fn task(seen: &Seen) {
    seen.act("week");
    seen.write(LINE, "2 hours for the slides");
    assert!(offer(seen).unwrap().starts_with("Slides fits on "));
    until("it is in the week", || pieces(seen, "new") == 1);
    assert!(!kept().exists(), "nothing is kept before a yes");
    assert_eq!(seen.entry(LINE).text(), "2 hours for the slides");
    seen.press("Why?");
    let first = offer(seen);
    let others = || {
        let mut others = seen.of_class::<gtk::Button>("plain");
        others.retain(|button| button.action_name().is_some_and(|name| name == "win.other"));
        others
    };
    until("three other times are open", || {
        others().len() == 3 && others()[2].height() >= 34
    });
    look(seen, "plan");
    shoot(seen, "plan-new");
    others()[1].emit_clicked();
    assert_ne!(offer(seen), first);
    steps_back(seen);
    seen.act("cancel");
    assert!(offer(seen).is_none() && !kept().exists());
    assert_eq!(pieces(seen, "new"), 0);
    seen.entry(LINE).emit_activate();
    seen.press("Accept");
    assert!(offer(seen).is_none() && file().contains("X-BEONUX-TASK:OPEN"));
    assert_eq!(
        (seen.note().as_str(), seen.entry(LINE).text().as_str()),
        ("Planned.", "")
    );
    assert_eq!((pieces(seen, "new"), pieces(seen, "old")), (0, 0));
}

/// Something lies on a task. The plan says why it moves, and goes back later.
pub fn moved(seen: &Seen) {
    seen.act("week");
    seen.write(LINE, "2 hours for the slides");
    seen.press("Accept");
    let begin = |text: &str| {
        let line = text.lines().find(|line| line.starts_with("DTSTART:")).unwrap();
        line.trim().to_owned()
    };
    let old = begin(&file());
    // Another program writes something at the same time.
    let text = file();
    let other = text
        .replace("SUMMARY:Slides", "SUMMARY:Team")
        .replace("X-BEONUX-TASK:OPEN", "X-FROM:ELSEWHERE")
        .replace("UID:", "UID:z");
    let event = |text: &str| {
        let (from, to) = (text.find("BEGIN:VEVENT").unwrap(), text.find("END:VCALENDAR").unwrap());
        text[from..to].to_owned()
    };
    let both = text.replace("END:VCALENDAR", &format!("{}END:VCALENDAR", event(&other)));
    let new = kept().with_extension("other");
    fs::write(&new, both).unwrap();
    fs::rename(new, kept()).unwrap();
    until("a plan is offered", || offer(seen).is_some());
    assert!(offer(seen).unwrap().starts_with("Slides could move to "));
    // The new place can be in the week after this one.
    until("the old place is shown", || pieces(seen, "old") == 1);
    seen.press("Why?");
    until("the reason is told", || {
        let mut told = seen.parts::<gtk::Label>().into_iter().map(|label| label.label());
        told.any(|text| text.ends_with("Team is at its old time."))
    });
    shoot(seen, "plan-move");
    seen.press("Not Now");
    assert!(offer(seen).is_none() && file().matches(&old).count() == 2);
    // The same plan comes only when something has changed.
    seen.write(LINE, "Walk tomorrow at 6am");
    assert!(offer(seen).is_none());
    seen.write(LINE, "30 min for the letter");
    assert!(offer(seen).unwrap().starts_with("2 tasks"));
    seen.press("Accept");
    assert_eq!(file().matches(&old).count(), 1);
    assert!(file().contains("WAS="));
    seen.act("plan-back");
    assert_eq!(file().matches(&old).count(), 2);
    assert!(!file().contains("WAS="));
    seen.act("cancel");
    seen.act("plan-back");
    assert_eq!(seen.note(), "There is no plan to take back.");
}

/// The hours in which something is planned are the person's, and count at once.
pub fn hours(seen: &Seen) {
    seen.act("planning");
    look(seen, "planning");
    shoot(seen, "planning");
    for day in ["Saturday", "Sunday"] {
        seen.press(day);
    }
    seen.write("Planning begins at", "20:00");
    seen.write("Planning ends at", "21:00");
    let rules = gtk::glib::user_config_dir().join("beonux-calendar/rules");
    let text = fs::read_to_string(&rules).unwrap();
    assert_eq!(text, "from=1200\nto=1260\ndays=127\nmoves=nothing\n");
    seen.press("Done");
    seen.write(LINE, "1 hour for the slides");
    assert!(offer(seen).unwrap().ends_with("20:00 – 21:00."));
    seen.act("cancel");
    seen.write(LINE, "3 hours for the slides by tomorrow");
    assert_eq!(offer(seen).unwrap(), "There is no room for Slides before it is due.");
    seen.press("Close");
    fs::remove_file(rules).unwrap();
}
