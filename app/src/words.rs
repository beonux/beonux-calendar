// SPDX-License-Identifier: GPL-3.0-or-later
//! What the app says, in the language of the person, and how it writes days and times.

use std::sync::LazyLock;

use beonux_calendar_core::{Day, Moment, Tongue, When, first_weekday};
use beonux_texts::Language;
use gtk::gio;
use gtk::prelude::*;

const FRENCH: &str = include_str!("../languages/fr.txt");

static LANGUAGE: LazyLock<Language> = LazyLock::new(|| Language::chosen(FRENCH));

/// The months, January first.
pub const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// The days of a week, Monday first.
pub const WEEKDAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

/// A text of the app in the language of the person.
pub fn say(text: &str) -> String {
    LANGUAGE.say(text)
}

/// Whether the person reads French.
pub fn is_french() -> bool {
    LANGUAGE.is_other()
}

/// The language in which the person types.
pub fn tongue() -> Tongue {
    if is_french() { Tongue::French } else { Tongue::English }
}

/// The moment in which something begins.
pub fn begin(when: When) -> Moment {
    match when {
        When::Times(from, _) => from,
        When::Days(first, _) => Moment { day: first, minute: 0 },
    }
}

/// What stands between a name and what is said about it.
pub fn colon() -> &'static str {
    if is_french() { "\u{a0}: " } else { ": " }
}

/// The region that writes the times and begins the weeks.
fn region() -> String {
    let chosen = ["LC_ALL", "LC_TIME", "LANG"].map(|name| std::env::var(name).unwrap_or_default());
    chosen.into_iter().find(|locale| !locale.is_empty()).unwrap_or_default()
}

/// The first day of the person's week.
pub fn week_begins() -> u32 {
    first_weekday(&region())
}

/// Whether the desktop counts twice to twelve.
fn is_twelve() -> bool {
    const ID: &str = "org.gnome.desktop.interface";
    let schema = gio::SettingsSchemaSource::default().and_then(|source| source.lookup(ID, true));
    schema
        .is_some_and(|schema| schema.has_key("clock-format") && gio::Settings::new(ID).string("clock-format") == "12h")
}

/// `December 2026`.
pub fn month(day: Day) -> String {
    let date = day.date();
    format!("{} {}", say(MONTHS[date.month as usize - 1]), date.year)
}

/// `1 January 2027`, or `January 1, 2027` where people write it like this.
pub fn full_date(day: Day) -> String {
    full_date_in(day, &region())
}

fn full_date_in(day: Day, locale: &str) -> String {
    let year = day.date().year;
    if !LANGUAGE.is_other() && locale.starts_with("en_US") {
        format!("{}, {year}", date_in(day, locale))
    } else {
        format!("{} {year}", date_in(day, locale))
    }
}

/// What stands over the page. One day alone has the name of its weekday there, as nothing else says it. Where there is
/// little room, this year goes without saying.
pub fn heading(day: Day, today: Day, is_alone: bool, is_slim: bool) -> String {
    let is_this_year = day.date().year == today.date().year;
    let date = if is_slim && is_this_year {
        date(day)
    } else {
        full_date(day)
    };
    match (is_alone, is_slim) {
        (false, _) => date,
        (true, true) => format!("{} {date}", short(day)),
        (true, false) => format!("{} {date}", weekday(day)),
    }
}

/// The day of the week, such as `Wednesday`.
pub fn weekday(day: Day) -> String {
    say(WEEKDAYS[day.weekday() as usize])
}

/// Its first three letters.
pub fn short(day: Day) -> String {
    weekday(day).chars().take(3).collect()
}

/// `30 December`, or `December 30` where people write it like this.
pub fn date(day: Day) -> String {
    date_in(day, &region())
}

fn date_in(day: Day, locale: &str) -> String {
    let parts = day.date();
    let month = say(MONTHS[parts.month as usize - 1]);
    if is_french() {
        let first = if parts.day == 1 { "er" } else { "" };
        return format!("{}{first} {month}", parts.day);
    }
    if locale.starts_with("en_US") {
        format!("{month} {}", parts.day)
    } else {
        format!("{} {month}", parts.day)
    }
}

/// `Wednesday 30 December`, with the year when it is not this one.
pub fn long_date(day: Day, today: Day) -> String {
    let year = day.date().year;
    let year = if year == today.date().year {
        String::new()
    } else {
        format!(" {year}")
    };
    format!("{} {}{year}", weekday(day), date(day))
}

/// `09:05`, or `9:05 am`.
pub fn clock(minute: u16) -> String {
    clock_as(minute, is_twelve())
}

fn clock_as(minute: u16, twelve: bool) -> String {
    let (hour, minute) = (minute / 60, minute % 60);
    if twelve {
        let half = if hour < 12 { "am" } else { "pm" };
        format!("{}:{minute:02} {half}", (hour + 11) % 12 + 1)
    } else {
        format!("{hour:02}:{minute:02}")
    }
}

/// When an event is on one day: `09:00 – 10:30`, `All day`, or `Until 10:30`.
pub fn time(when: When, on: Day) -> String {
    let When::Times(from, to) = when else {
        return say("All day");
    };
    let (first, last) = when.touches();
    match (first == on, last == on) {
        (true, true) if from == to => clock(from.minute),
        (true, true) => format!("{} – {}", clock(from.minute), clock(to.minute)),
        (true, false) => say(&format!("From {}", clock(from.minute))),
        (false, true) => say(&format!("Until {}", clock(to.minute))),
        (false, false) => say("All day"),
    }
}

/// The minute that a person typed: `9`, `930`, `9:30`, `21h15`, `9.30 pm`.
pub fn minute(typed: &str) -> Option<u16> {
    let typed = typed.trim().to_lowercase();
    let digits: String = typed.chars().filter(char::is_ascii_digit).collect();
    let rest = typed.trim_start_matches(|sign: char| sign.is_ascii_digit() || ":.h ".contains(sign));
    let half = half(rest)?;
    let (hour, minute) = parts(&digits)?;
    let hour = match half {
        Some(half) => (1..=12).contains(&hour).then_some(hour % 12 + half)?,
        None => hour,
    };
    (hour < 24 && minute < 60).then_some(hour * 60 + minute)
}

/// The hours that half a day adds, or none when nobody typed one.
fn half(typed: &str) -> Option<Option<u16>> {
    match typed {
        "" => Some(None),
        "am" | "a" | "a.m." => Some(Some(0)),
        "pm" | "p" | "p.m." => Some(Some(12)),
        _ => None,
    }
}

/// An hour alone, or with its two digits for the minute.
fn parts(digits: &str) -> Option<(u16, u16)> {
    let (hour, minute) = match digits.len() {
        1 | 2 => (digits, "0"),
        3 | 4 => digits.split_at(digits.len() - 2),
        _ => return None,
    };
    Some((
        hour.parse().expect("ascii digits"),
        minute.parse().expect("ascii digits"),
    ))
}

/// This moment, on the wall of the person.
pub fn now() -> Moment {
    let now = gtk::glib::DateTime::now_local().expect("a computer has a clock");
    let day = Day::new(now.year(), now.month() as u32, now.day_of_month() as u32).expect("a day of our years");
    Moment::new(day, (now.hour() * 60 + now.minute()) as u16).expect("a minute of a day")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every text that the app says, as it stands in the code.
    fn texts() -> Vec<String> {
        let code = [
            include_str!("ask.rs"),
            include_str!("colour.rs"),
            include_str!("day.rs"),
            include_str!("edit.rs"),
            include_str!("edit_parts.rs"),
            include_str!("hours.rs"),
            include_str!("lib.rs"),
            include_str!("month.rs"),
            include_str!("offer.rs"),
            include_str!("store.rs"),
            include_str!("task.rs"),
            include_str!("week.rs"),
            include_str!("when.rs"),
            include_str!("window.rs"),
            include_str!("window/bar.rs"),
            include_str!("window/files.rs"),
            include_str!("window/note.rs"),
            include_str!("window/plan.rs"),
            include_str!("year.rs"),
        ];
        let said = |code: &str| -> Vec<String> {
            let pieces = code.split("say(\"").skip(1);
            pieces
                .map(|piece| piece.split('"').next().unwrap().to_owned())
                .collect()
        };
        code.into_iter().flat_map(said).collect()
    }

    #[test]
    fn every_text_has_a_french_one() {
        let line = |text: &str| {
            let known = FRENCH.lines().any(|line| line.starts_with(&format!("{text} = ")));
            assert!(known, "no French for {text}");
        };
        let texts = texts();
        assert!(texts.len() > 30, "{texts:?}");
        texts.iter().for_each(|text| line(text));
        let named = MONTHS.iter().chain(&WEEKDAYS).chain(&crate::edit::REPEATS);
        named.for_each(|name| line(name));
        let with_gaps = [
            "All day",
            "Indigo",
            "Blue",
            "Teal",
            "Green",
            "Yellow",
            "Orange",
            "Red",
            "Pink",
            "Until {}",
            "From {}",
            "{} by {}. Calendar will find a time.",
            "{}. Calendar will find a time.",
            "{} fits on {}.",
            "{} could move to {}.",
            "{} tasks could move to another time.",
            "No free time found for {} before its deadline.",
            "No free time found for {} in your planning hours.",
            "Time for: {}",
            "{} could move to {} (conflict: {}).",
            "{} overlaps its current time.",
            "{} needs {} by {}.",
            "{} needs {}.",
        ];
        with_gaps.into_iter().for_each(line);
        let french = Language::new("fr", FRENCH);
        assert_eq!(french.say("Until 10:30"), "Jusqu’à 10:30");
        let entry = include_str!("../../share/org.beonux.Calendar.desktop");
        assert!(entry.contains(&format!("\nName[fr]={}\n", french.say("Calendar"))));
    }

    /// A line never begins with a mark: the space before it does not break.
    #[test]
    fn french_marks_stay_with_their_word() {
        let (_, french): (Vec<_>, Vec<_>) = FRENCH.lines().filter_map(|line| line.split_once(" = ")).unzip();
        for text in french {
            let is_loose = [" :", " ;", " ?", " !", " %", " »", "« "]
                .iter()
                .any(|mark| text.contains(mark));
            assert!(!is_loose, "a usual space in {text}");
        }
    }

    #[test]
    fn a_time_is_understood_as_people_type_it() {
        for (typed, wanted) in [
            ("9", 540),
            ("09", 540),
            ("930", 570),
            ("9:30", 570),
            (" 21h15 ", 1_275),
            ("21.15", 1_275),
            ("0", 0),
            ("2359", 1_439),
            ("9 pm", 1_260),
            ("9:30 AM", 570),
            ("12 am", 0),
            ("12pm", 720),
            ("1 p.m.", 780),
        ] {
            assert_eq!(minute(typed), Some(wanted), "{typed}");
        }
        for typed in ["", "noon", "24", "9:60", "13 pm", "0 am", "12345", "9 x", "-"] {
            assert_eq!(minute(typed), None, "{typed}");
        }
        for minute_of_day in 0..1_440 {
            for twelve in [false, true] {
                assert_eq!(minute(&clock_as(minute_of_day, twelve)), Some(minute_of_day));
            }
        }
    }

    #[test]
    fn an_event_says_when_it_is_on_each_of_its_days() {
        let day = Day::new(2026, 12, 30).unwrap();
        let at = |plus, minute| Moment::new(day.plus(plus), minute).unwrap();
        let long = When::times(at(0, 1_200), at(2, 90));
        let said = [0, 1, 2].map(|plus| time(long, day.plus(plus)));
        assert_eq!(said, ["From 20:00", "All day", "Until 01:30"]);
        assert_eq!(time(When::times(at(0, 540), at(0, 600)), day), "09:00 – 10:00");
        assert_eq!(time(When::times(at(0, 540), at(0, 540)), day), "09:00");
        assert_eq!(time(When::days(day, day), day), "All day");
        assert_eq!(long_date(day, day), "Wednesday 30 December");
        assert_eq!(long_date(day.plus(2), day), "Friday 1 January 2027");
        assert_eq!(month(day), "December 2026");
        let next = day.plus(2);
        assert_eq!(heading(next, day, true, false), "Friday 1 January 2027");
        assert_eq!(heading(next, day, false, false), "1 January 2027");
        assert_eq!(heading(next, next, true, true), "Fri 1 January");
        assert_eq!(heading(next, day, false, true), "1 January 2027");
        assert_eq!(full_date(day.plus(2)), "1 January 2027");
        assert_eq!(full_date_in(day.plus(2), "en_US.UTF-8"), "January 1, 2027");
        assert_eq!(date_in(day, "en_US.UTF-8"), "December 30");
        assert_eq!(begin(When::days(day, day)), at(0, 0));
    }
}
