//! Writes the calendar into a file that every other calendar can read.

use std::fmt::Write;

use crate::calendar::Calendar;
use crate::day::{Day, Moment};
use crate::event::{Event, When};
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
    for event in &calendar.events {
        one(event, now, &mut text);
    }
    fold("END:VCALENDAR", &mut text);
    text
}

fn one(event: &Event, now: Moment, into: &mut String) {
    let mut line = |text: &str| fold(text, into);
    line("BEGIN:VEVENT");
    line(&format!("UID:{}", escaped(&event.id)));
    line(&format!("DTSTAMP:{}Z", moment(now)));
    let (from, to) = match event.when {
        // A file names the day after the last one.
        When::Days(first, last) => (
            format!(";VALUE=DATE:{}", day(first)),
            format!(";VALUE=DATE:{}", day(last.plus(1))),
        ),
        When::Times(from, to) => (format!(":{}", moment(from)), format!(":{}", moment(to))),
    };
    line(&format!("DTSTART{from}"));
    line(&format!("DTEND{to}"));
    if let Some(repeat) = &event.repeat {
        line(&format!("RRULE:{}", rule(repeat, event)));
    }
    for skipped in &event.skipped {
        line(&match event.when {
            When::Days(..) => format!("EXDATE;VALUE=DATE:{}", day(*skipped)),
            When::Times(from, _) => format!("EXDATE:{}", moment(Moment { day: *skipped, ..from })),
        });
    }
    for (name, text) in [
        ("SUMMARY", &event.title),
        ("LOCATION", &event.place),
        ("DESCRIPTION", &event.notes),
        ("COLOR", &event.colour),
    ] {
        if !text.is_empty() {
            line(&format!("{name}:{}", escaped(text)));
        }
    }
    // Parts of the event, such as an alarm, keep all their lines.
    let mut inside = 0_usize;
    for other in &event.other {
        let name = other.split([':', ';']).next().unwrap_or_default();
        inside += usize::from(name.eq_ignore_ascii_case("BEGIN"));
        // A rule that was only kept gives way to the one that the person chose since.
        if inside > 0 || name != "RRULE" || event.repeat.is_none() {
            line(other);
        }
        inside = inside.saturating_sub(usize::from(name.eq_ignore_ascii_case("END")));
    }
    line("END:VEVENT");
}

fn day(day: Day) -> String {
    let date = day.date();
    format!("{:04}{:02}{:02}", date.year, date.month, date.day)
}

fn moment(at: Moment) -> String {
    format!("{}T{:02}{:02}00", day(at.day), at.minute / 60, at.minute % 60)
}

fn rule(repeat: &Repeat, event: &Event) -> String {
    let first = event.when.touches().0;
    let weekday = WEEKDAYS[first.weekday() as usize];
    let mut text = match repeat.every {
        Every::Day => "FREQ=DAILY".to_owned(),
        Every::Week(days) => {
            let named = (0..7).filter(|day| days >> day & 1 == 1).map(|day| WEEKDAYS[day]);
            format!("FREQ=WEEKLY;BYDAY={}", named.collect::<Vec<_>>().join(","))
        }
        Every::Month => "FREQ=MONTHLY".to_owned(),
        Every::Place => format!("FREQ=MONTHLY;BYDAY={}{weekday}", (first.date().day - 1) / 7 + 1),
        Every::LastPlace => format!("FREQ=MONTHLY;BYDAY=-1{weekday}"),
        Every::Year => "FREQ=YEARLY".to_owned(),
    };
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
