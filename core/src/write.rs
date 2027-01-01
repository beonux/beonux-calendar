//! Writes the calendar into a file that every other calendar can read.

use std::fmt::Write;

use crate::calendar::Calendar;
use crate::colour::Colour;
use crate::day::{Day, Moment};
use crate::event::{Event, Task, Was, When};
use crate::lines::{escaped, fold};
use crate::repeat::{End, Every, Repeat};

/// The weekdays as a file names them, Monday first.
pub const WEEKDAYS: [&str; 7] = ["MO", "TU", "WE", "TH", "FR", "SA", "SU"];

/// The whole calendar as a file. `now` is the moment of writing, which the format asks for.
#[must_use]
pub fn write(calendar: &Calendar, now: Moment) -> String {
    let mut text = String::new();
    for line in ["BEGIN:VCALENDAR", "VERSION:2.0", "PRODID:-//Beonux//Calendar//EN"] {
        fold(line, &mut text);
    }
    for colour in Colour::ALL {
        name(colour, calendar.label(colour), &mut text);
    }
    for event in &calendar.events {
        one(event, now, &mut text);
    }
    fold("END:VCALENDAR", &mut text);
    text
}

/// What the person calls a colour. Other calendars leave this line out.
fn name(colour: Colour, label: &str, into: &mut String) {
    if !label.is_empty() {
        fold(
            &format!("X-BEONUX-LABEL;COLOR={}:{}", colour.name(), escaped(label)),
            into,
        );
    }
}

fn one(event: &Event, now: Moment, into: &mut String) {
    let mut line = |text: &str| fold(text, into);
    line("BEGIN:VEVENT");
    line(&format!("UID:{}", escaped(&event.id)));
    line(&format!("DTSTAMP:{}Z", moment(now)));
    let (from, to) = times(event.when);
    line(&format!("DTSTART{from}"));
    line(&format!("DTEND{to}"));
    if let Some(repeat) = &event.repeat {
        line(&format!("RRULE:{}", rule(repeat, event)));
    }
    for day in &event.skipped {
        line(&format!("EXDATE{}", at(event.when, *day)));
    }
    let texts = [
        ("SUMMARY", &event.title),
        ("LOCATION", &event.place),
        ("DESCRIPTION", &event.notes),
    ];
    for (name, text) in texts.iter().filter(|(_, text)| !text.is_empty()) {
        line(&format!("{name}:{}", escaped(text)));
    }
    if event.colour != Colour::default() {
        line(&format!("COLOR:{}", event.colour.name()));
    }
    event.task.iter().for_each(|task| line(&todo(*task)));
    kept(event).for_each(line);
    fold("END:VEVENT", into);
}

/// What makes an event a task. Other calendars keep this line, and do not show it.
fn todo(task: Task) -> String {
    let due = task.due.map_or_else(String::new, |due| format!(";DUE={}", moment(due)));
    let was = match task.was {
        None => String::new(),
        Some(Was::New) => ";WAS=NEW".to_owned(),
        Some(Was::At(was)) => format!(";WAS={}", moment(was)),
    };
    let state = if task.is_done { "DONE" } else { "OPEN" };
    format!("X-BEONUX-TASK{due}{was}:{state}")
}

/// When an event begins, and when it is over. A file names the day after the last one.
fn times(when: When) -> (String, String) {
    match when {
        When::Days(first, last) => (at(when, first), at(when, last.plus(1))),
        When::Times(from, to) => (at(when, from.day), format!(":{}", moment(to))),
    }
}

/// The time on this day at which the event begins, as the end of a line.
fn at(when: When, begin: Day) -> String {
    match when {
        When::Days(..) => format!(";VALUE=DATE:{}", day(begin)),
        When::Times(from, _) => format!(":{}", moment(Moment { day: begin, ..from })),
    }
}

/// The lines that this calendar does not know. Parts of the event, such as an alarm, keep all of theirs.
fn kept(event: &Event) -> impl Iterator<Item = &str> {
    let mut inside = 0_usize;
    event.other.iter().map(String::as_str).filter(move |line| {
        let name = line.split([':', ';']).next().unwrap_or_default();
        inside += usize::from(name.eq_ignore_ascii_case("BEGIN"));
        // A rule or a colour that was only kept gives way to the one that the person chose since.
        let is_over = match name.to_ascii_uppercase().as_str() {
            "RRULE" => event.repeat.is_some(),
            "COLOR" => event.colour != Colour::default(),
            _ => false,
        };
        let is_kept = inside > 0 || !is_over;
        inside = inside.saturating_sub(usize::from(name.eq_ignore_ascii_case("END")));
        is_kept
    })
}

fn day(day: Day) -> String {
    let date = day.date();
    format!("{:04}{:02}{:02}", date.year, date.month, date.day)
}

fn moment(at: Moment) -> String {
    format!("{}T{:02}{:02}00", day(at.day), at.minute / 60, at.minute % 60)
}

/// After what an event comes back, as a file says it.
fn often(every: Every, first: Day) -> String {
    let weekday = WEEKDAYS[first.weekday() as usize];
    match every {
        Every::Day => "FREQ=DAILY".to_owned(),
        Every::Week(days) => {
            let named = (0..7).filter(|day| days >> day & 1 == 1).map(|day| WEEKDAYS[day]);
            format!("FREQ=WEEKLY;BYDAY={}", named.collect::<Vec<_>>().join(","))
        }
        Every::Month => "FREQ=MONTHLY".to_owned(),
        Every::Place => format!("FREQ=MONTHLY;BYDAY={}{weekday}", (first.date().day - 1) / 7 + 1),
        Every::LastPlace => format!("FREQ=MONTHLY;BYDAY=-1{weekday}"),
        Every::Year => "FREQ=YEARLY".to_owned(),
    }
}

fn rule(repeat: &Repeat, event: &Event) -> String {
    let mut text = often(repeat.every, event.when.touches().0);
    if repeat.step > 1 {
        // Writing into a text cannot fail.
        let _ = write!(text, ";INTERVAL={}", repeat.step);
    }
    match (repeat.end, event.when) {
        (End::Never, _) => {}
        (End::After(times), _) => text.push_str(&format!(";COUNT={times}")),
        (End::With(last), When::Days(..)) => text.push_str(&format!(";UNTIL={}", day(last))),
        (End::With(last), When::Times(from, _)) => {
            text.push_str(&format!(";UNTIL={}", moment(Moment { day: last, ..from })));
        }
    }
    text
}
