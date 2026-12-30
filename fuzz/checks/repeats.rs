// SPDX-License-Identifier: MIT OR Apache-2.0
//! The days of a page are those that a person would count one after another from the first.

use beonux_calendar_core::{Day, End, Every, Repeat};

/// The check itself. It panics when something is wrong.
pub fn check(bytes: &[u8]) {
    let &[kind, days, step, end, count, a, b, c, d, ..] = bytes else {
        return;
    };
    let first = Day::from_number(i64::from(u16::from_be_bytes([a, b])) * 40);
    let every = match kind % 6 {
        0 => Every::Day,
        1 => Every::Week((days & 127) | 1 << first.weekday()),
        2 => Every::Month,
        3 => Every::Place,
        4 => Every::LastPlace,
        _ => Every::Year,
    };
    let end = match end % 3 {
        0 => End::Never,
        1 => End::With(first.plus(i64::from(count) * 9)),
        _ => End::After(u32::from(count)),
    };
    let repeat = Repeat {
        every,
        step: u32::from(step) % 9 + 1,
        end,
    };
    let from = first.plus(i64::from(u16::from_be_bytes([c, d])) / 8 - 50);
    let to = from.plus(41);
    let all = repeat.starts(first, first, to);
    assert!(all.is_sorted_by(|one, next| one < next), "{repeat:?} {all:?}");
    let page: Vec<Day> = all.into_iter().filter(|day| *day >= from).collect();
    assert_eq!(repeat.starts(first, from, to), page, "{repeat:?} from {first:?}");
}
