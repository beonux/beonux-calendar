// SPDX-License-Identifier: GPL-3.0-or-later
//! The line at the foot, and the plan that it asks for: nothing moves before a yes.

use std::fs;

use gtk::prelude::*;

use crate::seen::{Seen, all, kept, until};
use crate::widths::{look, shoot};

const LINE: &str = "Example: 2 hours for the report by Friday";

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
    let mut words = all(card.upcast_ref()).into_iter();
    Some(
        words
            .find_map(|word| word.downcast::<gtk::Label>().ok())?
            .label()
            .into(),
    )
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
    assert_eq!(about().unwrap().label(), "Include when it is or how long it takes.");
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

/// Whether one of the lines says this.
fn tells(seen: &Seen, text: &str) -> bool {
    seen.parts::<gtk::Label>().iter().any(|label| label.label() == text)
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
    let first = offer(seen);
    // It is not in the calendar yet, so there is nothing to open.
    seen.of_class::<gtk::Button>("new")
        .iter()
        .for_each(ButtonExt::emit_clicked);
    assert!(!in_fields(seen) && offer(seen) == first);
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
    assert!(tells(seen, "First open slot in your planning hours."));
    let second = others()[1].label();
    others()[1].emit_clicked();
    assert_ne!(offer(seen), first);
    assert!(tells(seen, "You chose this time."), "it is the first one no more");
    assert!(others().iter().all(|other| other.label() != second));
    let first = first.unwrap();
    assert!(
        first.contains(others()[0].label().unwrap().as_str()),
        "in the order of the days"
    );
    steps_back(seen);
    seen.act("cancel");
    assert!(offer(seen).is_none() && !kept().exists());
    assert_eq!(pieces(seen, "new"), 0);
    seen.entry(LINE).emit_activate();
    seen.press("Accept");
    assert!(offer(seen).is_none() && file().contains("X-BEONUX-TASK;WAS=NEW:OPEN"));
    assert_eq!(
        (seen.note().as_str(), seen.entry(LINE).text().as_str()),
        ("Scheduled.", "")
    );
    assert_eq!((pieces(seen, "new"), pieces(seen, "old")), (0, 0));
    seen.act("undo");
    assert_eq!(seen.note(), "Taken back.");
    assert!(
        !file().contains("X-BEONUX-TASK"),
        "it came with the plan, and goes with it"
    );
}

/// The old place is the task itself: it opens with all that it has.
fn opens(seen: &Seen) {
    seen.of_class::<gtk::Button>("old")[0].emit_clicked();
    assert!(in_fields(seen) && seen.entry("What is it?").text() == "Slides");
    assert_eq!(seen.parts::<gtk::Switch>().len(), 3, "it can be marked as done");
    seen.act("cancel");
    until("the plan is asked again", || offer(seen).is_some());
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
        .replace("X-BEONUX-TASK;WAS=NEW:OPEN", "X-FROM:ELSEWHERE")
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
    let moves = offer(seen).unwrap();
    assert!(moves.starts_with("Slides could move to ") && moves.ends_with(" (conflict: Team)."));
    // The new place can be in the week after this one.
    until("the old place is shown", || pieces(seen, "old") == 1);
    until("the reason is told", || {
        let mut told = seen.parts::<gtk::Label>().into_iter().map(|label| label.label());
        told.any(|text| text == "Team overlaps its current time. Nearest open slot in your planning hours.")
    });
    opens(seen);
    shoot(seen, "plan-move");
    let whole = file();
    seen.press("Not Now");
    assert!(
        offer(seen).is_none() && file() == whole,
        "no letter of the file has changed"
    );
    // The same plan comes only when something has changed.
    seen.write(LINE, "Walk tomorrow at 6am");
    assert!(offer(seen).is_none());
    seen.write(LINE, "30 min for the letter");
    assert!(offer(seen).unwrap().starts_with("2 tasks"));
    assert_eq!(file().matches(&old).count(), 2);
    seen.press("Accept");
    assert_eq!(file().matches(&old).count(), 1);
    assert!(file().contains("WAS="));
    // Another program changes something. What this window did before is no more to be taken back, but the plan is.
    let new = kept().with_extension("other");
    fs::write(&new, file().replace("X-FROM:ELSEWHERE", "X-FROM:ANYWHERE")).unwrap();
    fs::rename(new, kept()).unwrap();
    seen.act("undo");
    assert_eq!(seen.note(), "Last plan undone.");
    assert!(file().contains("X-FROM:ANYWHERE"), "what the other one wrote stays");
    assert_eq!(file().matches(&old).count(), 2);
    assert!(!file().contains("WAS="));
}

/// The hours in which something is planned are the person's, and count at once.
pub fn hours(seen: &Seen) {
    seen.act("planning");
    look(seen, "planning");
    shoot(seen, "planning");
    for day in ["Saturday", "Sunday"] {
        seen.press(day);
    }
    seen.write("Starts at", "20:00");
    seen.write("Ends at", "21:00");
    let rules = gtk::glib::user_config_dir().join("beonux-calendar/rules");
    let text = fs::read_to_string(&rules).unwrap();
    assert_eq!(text, "from=1200\nto=1260\ndays=127\nmoves=nothing\n");
    seen.press("Done");
    seen.write(LINE, "1 hour for the slides");
    assert!(offer(seen).unwrap().ends_with("20:00 – 21:00."));
    seen.act("cancel");
    seen.write(LINE, "3 hours for the slides by tomorrow");
    assert_eq!(
        offer(seen).unwrap(),
        "No free time found for Slides before its deadline."
    );
    until("it says what is needed", || {
        let told = seen.parts::<gtk::Label>();
        told.iter()
            .any(|label| label.label().starts_with("Slides needs 3 h by "))
            && told
                .iter()
                .any(|label| label.label().starts_with("Planning Hours: 20:00 – 21:00, "))
    });
    seen.press("Close");
    fs::remove_file(rules).unwrap();
}

/// Hours that cannot be saved do not count, and the fields show the ones that do.
pub fn unsaved_hours(seen: &Seen) {
    let folder = gtk::glib::user_config_dir().join("beonux-calendar/rules");
    fs::create_dir_all(&folder).unwrap();
    seen.act("planning");
    assert!(seen.texts("quiet").iter().any(|text| text == "Starts at"));
    seen.write("Starts at", "20:00");
    assert_eq!(seen.note(), "Couldn’t save your planning hours. Please try again.");
    assert_eq!(seen.entry("Starts at").text(), "09:00");
    let moves = || seen.parts::<gtk::Switch>()[0].clone();
    moves().set_active(true);
    assert!(!moves().is_active(), "tasks would move without a question");
    seen.press("Done");
    seen.write(LINE, "1 hour for the slides");
    assert!(!offer(seen).unwrap().contains("20:00"));
    seen.press("Not Now");
    fs::remove_dir(folder).unwrap();
}
