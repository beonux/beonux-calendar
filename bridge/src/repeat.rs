// SPDX-License-Identifier: MIT OR Apache-2.0
//! Recurrence menu choices and human time-of-day parsing.

use beonux_calendar_core::{Day, End, Event, Every, Repeat};

/// Choice index representing a custom recurrence rule kept as-is.
pub const CUSTOM_CHOICE: usize = 7;

/// Map an event's recurrence to its menu choice (`0..=7`) and optional end day.
#[must_use]
pub fn repeat_choice(event: &Event) -> (usize, Option<Day>) {
    let Some(rule) = event.repeat else {
        return (0, None);
    };
    let first = event.when.touches().0;
    let last = match rule.end {
        End::With(day) => Some(day),
        _ => None,
    };
    let known = (1..CUSTOM_CHOICE).find(|&choice| repeat_from_choice(choice, first, last) == Some(rule));
    known.map_or((CUSTOM_CHOICE, None), |choice| (choice, last))
}

/// Build a [`Repeat`] from a menu choice (`1..=6`), start day, and optional end day.
#[must_use]
pub fn repeat_from_choice(choice: usize, first: Day, last: Option<Day>) -> Option<Repeat> {
    let week = Every::Week(1 << first.weekday());
    let is_last = first.plus(7).month_start() != first.month_start();
    let place = if is_last && first.date().day > 28 {
        Every::LastPlace
    } else {
        Every::Place
    };
    let table = [
        (Every::Day, 1),
        (week, 1),
        (week, 2),
        (Every::Month, 1),
        (place, 1),
        (Every::Year, 1),
    ];
    let &(every, step) = choice.checked_sub(1).and_then(|idx| table.get(idx))?;
    let end = last.map_or(End::Never, End::With);
    Some(Repeat { every, step, end })
}

/// Parse a time typed by a person (`9`, `930`, `9:30`, `21h15`, `9.30 pm`) into minutes since midnight.
#[must_use]
pub fn parse_minute(typed: &str) -> Option<u16> {
    let lower = typed.trim().to_lowercase();
    let digits: String = lower.chars().filter(char::is_ascii_digit).collect();
    let suffix = lower.trim_start_matches(|symbol: char| symbol.is_ascii_digit() || ":.h ".contains(symbol));
    let half = parse_half(suffix)?;
    let (hour, minute) = split_digits(&digits)?;
    let adjusted = apply_half(hour, half)?;
    (adjusted < 24 && minute < 60).then_some(adjusted * 60 + minute)
}

fn parse_half(suffix: &str) -> Option<Option<u16>> {
    match suffix {
        "" => Some(None),
        "am" | "a" | "a.m." => Some(Some(0)),
        "pm" | "p" | "p.m." => Some(Some(12)),
        _ => None,
    }
}

fn split_digits(digits: &str) -> Option<(u16, u16)> {
    match digits.len() {
        1 | 2 => Some((digits.parse().ok()?, 0)),
        3 | 4 => {
            let (hour_text, minute_text) = digits.split_at(digits.len() - 2);
            Some((hour_text.parse().ok()?, minute_text.parse().ok()?))
        }
        _ => None,
    }
}

fn apply_half(hour: u16, half: Option<u16>) -> Option<u16> {
    match half {
        Some(offset) if (1..=12).contains(&hour) => Some(hour % 12 + offset),
        Some(_) => None,
        None => Some(hour),
    }
}
