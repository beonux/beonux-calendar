// SPDX-License-Identifier: GPL-3.0-or-later
//! What other parts of the desktop may ask, such as the top bar: the events of some days, as JSON.

use std::fmt::Write;

use beonux_calendar_core::{Calendar, Day, Moment, When};

use crate::store::Store;
use crate::words::now;

/// The answer to `list [FIRST [LAST]]`, with days such as `2026-12-30`. Nothing when nobody asked, so a
/// window opens. An error when the file is there and cannot be read.
#[must_use]
pub fn told(words: &[String]) -> Option<Result<String, String>> {
    let (first, days) = words.split_first()?;
    if first != "list" {
        return None;
    }
    let store = Store::of_person();
    if store.is_closed() {
        return Some(Err(format!(
            "beonux-calendar: {} cannot be read",
            store.file().display()
        )));
    }
    let today = now().day;
    let from = days.first().and_then(|text| day(text)).unwrap_or(today);
    let to = days.get(1).and_then(|text| day(text)).unwrap_or(from);
    Some(Ok(store.with(|calendar| list(calendar, from, to)) + "\n"))
}

fn day(text: &str) -> Option<Day> {
    let mut parts = text.splitn(3, '-').map(str::parse::<u32>);
    let mut next = || parts.next()?.ok();
    Day::new(i32::try_from(next()?).ok()?, next()?, next()?)
}

/// One object for each time that an event happens.
fn list(calendar: &Calendar, from: Day, to: Day) -> String {
    let all = calendar.between(from, to).into_iter().map(|shown| {
        let (all_day, begin, end) = match shown.when {
            When::Days(first, last) => (true, date(first), date(last)),
            When::Times(from, to) => (false, moment(from), moment(to)),
        };
        let event = shown.event;
        format!(
            "{{\"id\":{},\"title\":{},\"place\":{},\"notes\":{},\"all_day\":{all_day},\"from\":\"{begin}\",\"to\":\"{end}\"}}",
            quoted(&event.id), quoted(&event.title), quoted(&event.place), quoted(&event.notes)
        )
    });
    format!("[{}]", all.collect::<Vec<_>>().join(","))
}

fn date(day: Day) -> String {
    let date = day.date();
    format!("{:04}-{:02}-{:02}", date.year, date.month, date.day)
}

fn moment(at: Moment) -> String {
    format!("{}T{:02}:{:02}", date(at.day), at.minute / 60, at.minute % 60)
}

/// A text as JSON has it.
fn quoted(text: &str) -> String {
    let mut all = String::from("\"");
    for sign in text.chars() {
        match sign {
            '"' | '\\' => all.extend(['\\', sign]),
            sign if sign < ' ' => {
                // Writing into a text cannot fail.
                let _ = write!(all, "\\u{:04x}", u32::from(sign));
            }
            sign => all.push(sign),
        }
    }
    all.push('"');
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use beonux_calendar_core::Event;

    #[test]
    fn the_top_bar_hears_every_event_of_its_days() {
        let on = day("2026-12-30").unwrap();
        let from = Moment::new(on, 545).unwrap();
        let mut calendar = Calendar::default();
        let mut event = Event::new("a", "Say \"hi\"\n\\", When::times(from, from.plus(60)));
        event.place = "Café".into();
        calendar.put(event);
        calendar.put(Event::new("b", "Trip", When::days(on, on.plus(2))));
        let wanted = "[{\"id\":\"b\",\"title\":\"Trip\",\"place\":\"\",\"notes\":\"\",\"all_day\":true,\"from\":\"2026-12-30\",\"to\":\"2027-01-01\"},\
            {\"id\":\"a\",\"title\":\"Say \\\"hi\\\"\\u000a\\\\\",\"place\":\"Café\",\"notes\":\"\",\"all_day\":false,\"from\":\"2026-12-30T09:05\",\"to\":\"2026-12-30T10:05\"}]";
        assert_eq!(list(&calendar, on, on), wanted);
        assert_eq!(list(&calendar, on.plus(9), on.plus(9)), "[]");
    }

    #[test]
    fn only_a_question_is_answered() {
        let ask = |words: &[&str]| told(&words.iter().map(|word| (*word).to_owned()).collect::<Vec<_>>());
        assert_eq!(ask(&[]), None);
        assert_eq!(ask(&["/home/ada/holidays.ics"]), None);
        assert!(
            ask(&["list", "2026-12-30", "nonsense"]).is_some_and(|answer| answer.is_ok_and(|a| a.starts_with('[')))
        );
        assert!(
            day("2026-12").is_none()
                && day("2026-12-x").is_none()
                && day("2026-02-30").is_none()
                && day("3000000000-01-01").is_none()
        );
    }
}
