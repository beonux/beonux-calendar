//! Events that come back.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use beonux_calendar_core::{Calendar, Day, End, Event, Every, Lane, Moment, Repeat, When, lanes};

fn day(year: i32, month: u32, day: u32) -> Day {
    Day::new(year, month, day).unwrap()
}

/// The dates in the year 2026 and 2027 on which it begins.
fn dates(first: Day, repeat: Repeat) -> Vec<(i32, u32, u32)> {
    let all = repeat.starts(first, day(2026, 1, 1), day(2027, 12, 31));
    all.into_iter()
        .map(|day| day.date())
        .map(|date| (date.year, date.month, date.day))
        .collect()
}

fn every(every: Every, step: u32, end: End) -> Repeat {
    Repeat { every, step, end }
}

#[test]
fn an_event_comes_back_after_days_weeks_months_or_years() {
    let first = day(2026, 1, 31);
    let twice = |kind, step| dates(first, every(kind, step, End::After(3)));
    assert_eq!(twice(Every::Day, 1), [(2026, 1, 31), (2026, 2, 1), (2026, 2, 2)]);
    assert_eq!(twice(Every::Day, 10), [(2026, 1, 31), (2026, 2, 10), (2026, 2, 20)]);
    assert_eq!(
        twice(Every::Month, 1),
        [(2026, 1, 31), (2026, 3, 31), (2026, 5, 31)],
        "no 31 February"
    );
    assert_eq!(
        twice(Every::LastPlace, 1),
        [(2026, 1, 31), (2026, 2, 28), (2026, 3, 28)]
    );
    assert_eq!(
        twice(Every::Place, 1),
        [(2026, 1, 31), (2026, 5, 30), (2026, 8, 29)],
        "each fifth Saturday"
    );
    let monday_and_saturday = Every::Week(0b010_0001);
    assert_eq!(
        twice(monday_and_saturday, 1),
        [(2026, 1, 31), (2026, 2, 2), (2026, 2, 7)]
    );
    assert_eq!(
        twice(monday_and_saturday, 2),
        [(2026, 1, 31), (2026, 2, 9), (2026, 2, 14)]
    );
    assert_eq!(dates(day(2024, 2, 29), Repeat::new(Every::Year)), []);
    let leap = Repeat::new(Every::Year).starts(day(2024, 2, 29), day(2024, 1, 1), day(2033, 1, 1));
    assert_eq!(leap, [day(2024, 2, 29), day(2028, 2, 29), day(2032, 2, 29)]);
}

#[test]
fn it_stops_with_its_last_day_or_never() {
    let first = day(2026, 3, 2);
    let until = every(Every::Day, 1, End::With(day(2026, 3, 4)));
    assert_eq!(dates(first, until), [(2026, 3, 2), (2026, 3, 3), (2026, 3, 4)]);
    assert_eq!(dates(first, every(Every::Day, 1, End::With(day(2026, 3, 1)))), []);
    assert_eq!(dates(first, every(Every::Day, 1, End::After(0))), []);
    let far = day(9999, 12, 1);
    for kind in [
        Every::Day,
        Every::Week(1),
        Every::Month,
        Every::Place,
        Every::LastPlace,
        Every::Year,
    ] {
        let all = Repeat::new(kind).starts(first, far, day(9999, 12, 31));
        assert!(
            all.len() <= 31 && all.iter().all(|day| *day >= far),
            "{kind:?} ends with the calendar"
        );
        let last = Repeat::new(kind).starts(day(9999, 12, 27), far, day(9999, 12, 31));
        assert!(!last.is_empty() && last.len() <= 5, "{kind:?} {last:?}");
    }
}

#[test]
fn a_part_of_the_years_has_the_same_days_as_all_of_them() {
    let first = day(2020, 1, 29);
    let end = day(2031, 12, 31);
    for kind in [
        Every::Day,
        Every::Week(0b111_0100),
        Every::Month,
        Every::Place,
        Every::LastPlace,
        Every::Year,
    ] {
        for step in 1..=5 {
            for stop in [End::Never, End::After(40), End::With(day(2028, 6, 1))] {
                let repeat = every(kind, step, stop);
                let all = repeat.starts(first, first, end);
                assert!(
                    all.is_sorted_by(|one, next| one < next) && all[0] == first,
                    "{repeat:?}"
                );
                for from in (0..4_000).step_by(97).map(|days| first.plus(days)) {
                    let to = from.plus(41);
                    let wanted: Vec<_> = all.iter().copied().filter(|day| (from..=to).contains(day)).collect();
                    assert_eq!(repeat.starts(first, from, to), wanted, "{repeat:?} {from:?}");
                }
            }
        }
    }
}

#[test]
fn an_event_of_several_days_is_seen_on_each_of_them() {
    let mut event = Event::new("a", "Fair", When::days(day(2026, 5, 30), day(2026, 6, 2)));
    let seen = |event: &Event, on: Day| event.between(on, on).len();
    assert_eq!([29, 30, 31].map(|date| seen(&event, day(2026, 5, date))), [0, 1, 1]);
    assert_eq!([1, 2, 3].map(|date| seen(&event, day(2026, 6, date))), [1, 1, 0]);
    event.repeat = Some(Repeat::new(Every::Year));
    assert_eq!(
        event.between(day(2027, 6, 2), day(2027, 6, 9)),
        [When::days(day(2027, 5, 30), day(2027, 6, 2))]
    );
    event.skipped = vec![day(2027, 5, 30)];
    assert_eq!(seen(&event, day(2027, 6, 1)), 0);
}

#[test]
fn a_day_is_read_from_top_to_bottom() {
    let on = day(2026, 7, 1);
    let at = |hour: u16, long: i64| {
        let from = Moment::new(on, hour * 60).unwrap();
        When::times(from, from.plus(long))
    };
    let mut calendar = Calendar::default();
    for (id, when) in [
        ("late", at(18, 60)),
        ("short", at(9, 30)),
        ("whole", When::days(on, on)),
        ("long", at(9, 90)),
        ("week", When::days(on.plus(-2), on.plus(4))),
    ] {
        calendar.put(Event::new(id, id, when));
    }
    let ids = |calendar: &Calendar| {
        calendar
            .between(on, on)
            .iter()
            .map(|shown| shown.event.id.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(&calendar), ["week", "whole", "long", "short", "late"]);
    calendar.put(Event::new("late", "Dinner", at(8, 60)));
    assert_eq!(ids(&calendar), ["week", "whole", "late", "long", "short"]);
    assert_eq!(calendar.find("late").unwrap().title, "Dinner");
    assert_eq!(calendar.remove("late").unwrap().title, "Dinner");
    assert!(calendar.remove("late").is_none() && calendar.find("late").is_none());
}

#[test]
fn one_time_can_go_without_the_others() {
    let on = day(2026, 7, 1);
    let mut calendar = Calendar::default();
    let mut event = Event::new("a", "Choir", When::days(on, on));
    event.repeat = Some(Repeat::new(Every::Week(0b000_0100)));
    calendar.put(event);
    calendar.put(Event::new("b", "Once", When::days(on, on)));
    calendar.skip("a", on.plus(7));
    calendar.skip("a", on.plus(7));
    assert_eq!(calendar.find("a").unwrap().skipped, [on.plus(7)]);
    let count = |calendar: &Calendar, week: i64| calendar.between(on.plus(week * 7), on.plus(week * 7)).len();
    assert_eq!([0, 1, 2].map(|week| count(&calendar, week)), [2, 0, 1]);
    calendar.skip("b", on);
    calendar.skip("nobody", on);
    assert_eq!(calendar.events.len(), 1);
}

#[test]
fn a_word_finds_its_events_in_any_letters() {
    let on = day(2026, 7, 1);
    let mut calendar = Calendar::default();
    let mut event = Event::new("a", "Élodie", When::days(on, on));
    event.place = "Lyon".into();
    event.notes = "Bring the MAP".into();
    calendar.put(event);
    for (word, count) in [("éLO", 1), (" lyon ", 1), ("map", 1), ("paris", 0)] {
        assert_eq!(calendar.search(word).count(), count, "{word}");
    }
}

#[test]
fn events_at_the_same_time_stand_beside_each_other() {
    let lane = |at, of| Lane { at, of };
    assert_eq!(lanes(&[]), []);
    let day = [(540, 600), (540, 570), (570, 630), (630, 660), (700, 700), (700, 720)];
    let wanted = [lane(0, 2), lane(1, 2), lane(1, 2), lane(0, 1), lane(0, 2), lane(1, 2)];
    assert_eq!(lanes(&day), wanted);
}

/// Whether two pieces of time overlap. One without a length takes its minute.
fn overlap(one: (i64, i64), other: (i64, i64)) -> bool {
    one.0 < other.1.max(other.0 + 1) && other.0 < one.1.max(one.0 + 1)
}

#[test]
fn no_two_events_ever_lie_on_each_other() {
    let mut seed = 7_u64;
    for _ in 0..200 {
        let mut next = |most: u64| {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            ((seed >> 33) % most) as i64
        };
        let mut all: Vec<_> = (0..12)
            .map(|_| (next(1_300), next(180)))
            .map(|(from, long)| (from, from + long))
            .collect();
        all.sort_unstable();
        let found = lanes(&all);
        for (one, a) in all.iter().zip(&found) {
            assert!(a.at < a.of);
            let same = all
                .iter()
                .zip(&found)
                .filter(|(other, b)| overlap(*one, **other) && a.at == b.at);
            assert_eq!(
                same.count(),
                all.iter().filter(|other| *other == one).count().min(1),
                "{all:?}"
            );
        }
    }
}

#[test]
fn all_times_move_with_the_one_that_a_person_moved() {
    let monday = day(2026, 6, 1);
    let mut event = Event::new("a", "Class", When::days(monday, monday));
    event.repeat = Some(Repeat::new(Every::Week(0b100_0001)));
    event.skipped = vec![monday.plus(7)];
    // The third Monday goes to Wednesday, and takes a second day.
    event.move_all(monday.plus(14), When::days(monday.plus(16), monday.plus(17)));
    assert_eq!(event.when, When::days(monday.plus(2), monday.plus(3)));
    assert_eq!(
        event.repeat,
        Some(Repeat::new(Every::Week(0b000_0110))),
        "Sunday becomes Tuesday"
    );
    assert_eq!(event.skipped, [monday.plus(9)]);
    event.move_all(monday.plus(2), When::days(monday, monday));
    assert_eq!(event.repeat, Some(Repeat::new(Every::Week(0b100_0001))));
    event.repeat = Some(Repeat::new(Every::Month));
    event.move_all(monday, When::days(monday.plus(1), monday.plus(1)));
    assert_eq!(
        (event.when.touches().0, event.repeat),
        (monday.plus(1), Some(Repeat::new(Every::Month)))
    );
}
