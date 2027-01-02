//! Days as every wall calendar has them.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use beonux_calendar_core::{Date, Day, Moment, When, first_weekday};

fn day(year: i32, month: u32, day: u32) -> Day {
    Day::new(year, month, day).unwrap()
}

#[test]
fn every_day_from_the_first_to_the_last_follows_the_one_before() {
    let (first, last) = (day(1, 1, 1), day(9999, 12, 31));
    let mut before = first;
    assert_eq!(first.weekday(), 0, "1 January of the year 1 was a Monday");
    while before < last {
        let next = before.plus(1);
        let (old, new) = (before.date(), next.date());
        assert_eq!(Day::new(new.year, new.month, new.day), Some(next));
        let same_month = (old.year, old.month, old.day + 1);
        let next_month = (old.year + (old.month / 12) as i32, old.month % 12 + 1, 1);
        assert!(
            [same_month, next_month].contains(&(new.year, new.month, new.day)),
            "{new:?}"
        );
        assert!(
            new.day != 1 || Day::new(old.year, old.month, old.day + 1).is_none(),
            "{old:?}"
        );
        assert_eq!(next.weekday(), (before.weekday() + 1) % 7);
        before = next;
    }
    assert_eq!((first.plus(-1), last.plus(1)), (first, last), "the calendar ends here");
    assert_eq!(first.plus(i64::MIN), first);
}

#[test]
fn a_date_that_no_calendar_has_is_none() {
    for (year, month, date) in [
        (2026, 2, 29),
        (1900, 2, 29),
        (2026, 4, 31),
        (2026, 13, 1),
        (2026, 0, 1),
        (2026, 1, 0),
        (0, 1, 1),
        (10_000, 1, 1),
    ] {
        assert_eq!(Day::new(year, month, date), None, "{year}-{month}-{date}");
    }
    assert!(Day::new(2000, 2, 29).is_some() && Day::new(2028, 2, 29).is_some());
    assert_eq!(day(1970, 1, 1).number(), 0);
}

#[test]
fn weeks_have_the_number_of_the_wall_calendar() {
    // From the examples of ISO 8601 itself, and years with 53 weeks.
    for ((year, month, date), week) in [
        ((2005, 1, 1), 53),
        ((2007, 12, 31), 1),
        ((2008, 12, 29), 1),
        ((2010, 1, 3), 53),
        ((2026, 1, 1), 1),
        ((2026, 12, 30), 53),
        ((2027, 1, 4), 1),
        ((1, 1, 1), 1),
    ] {
        assert_eq!(day(year, month, date).week(), week, "{year}-{month}-{date}");
    }
}

#[test]
fn a_month_is_shown_with_the_days_around_it() {
    let page = day(2026, 12, 30).month_page(0);
    assert_eq!(
        (page.len(), page[0], page[41]),
        (42, day(2026, 11, 30), day(2027, 1, 10))
    );
    let american = day(2026, 12, 30).month_page(6);
    assert_eq!(american[0], day(2026, 11, 29));
    for first in 0..7 {
        let page = day(2026, 2, 14).month_page(first);
        assert_eq!(page[0].weekday(), first);
        assert!(page[0] <= day(2026, 2, 1) && page[6] >= day(2026, 2, 1));
    }
}

#[test]
fn a_month_later_is_the_same_date_or_none() {
    assert_eq!(day(2026, 12, 30).plus_months(1), Some(day(2027, 1, 30)));
    assert_eq!(day(2026, 12, 30).plus_months(2), None, "February has no 30th");
    assert_eq!(day(2026, 1, 15).plus_months(-1), Some(day(2025, 12, 15)));
    assert_eq!(day(9999, 12, 1).plus_months(1), None);
    assert_eq!(day(2026, 1, 1).plus_months(i64::from(i32::MAX) * 24), None);
}

#[test]
fn each_country_begins_its_week_on_its_own_day() {
    for (locale, first) in [
        ("en_GB.UTF-8", 0),
        ("fr_FR.UTF-8", 0),
        ("en_US.UTF-8", 6),
        ("pt-BR", 6),
        ("ar_EG", 5),
        ("dv_MV", 4),
        ("C", 0),
        ("", 0),
    ] {
        assert_eq!(first_weekday(locale), first, "{locale}");
    }
}

#[test]
fn an_hour_before_midnight_ends_on_the_next_day() {
    let late = Moment::new(day(2026, 12, 31), 23 * 60 + 30).unwrap();
    assert_eq!(late.plus(60), Moment::new(day(2027, 1, 1), 30).unwrap());
    assert_eq!(late.plus(60).plus(-60), late);
    assert_eq!(Moment::new(day(2026, 1, 1), 1_440), None);
    let to = |minutes| When::times(late, late.plus(minutes)).touches();
    assert_eq!(to(30), (late.day, late.day), "what ends at midnight is over");
    assert_eq!(to(31), (late.day, late.day.plus(1)));
    assert_eq!(to(0), (late.day, late.day));
    assert_eq!(to(-90), (late.day, late.day), "no event ends before it begins");
    let days = When::days(late.day, late.day.plus(-3));
    assert_eq!(days.touches(), (late.day, late.day));
    assert_eq!(
        Date {
            year: 2026,
            month: 12,
            day: 31
        },
        late.day.date()
    );
}
