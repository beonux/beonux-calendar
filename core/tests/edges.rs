// SPDX-License-Identifier: GPL-3.0-or-later
//! The edges of a plan: the last minute of a deadline, a gap of just the right length, and more tasks than can be tried
//! in every order.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use beonux_calendar_core::{
    Calendar, Day, Event, Hours, Moment, Plan, Task, Tongue, When, Why, Wish, plan, understand, write,
};

/// Monday, 4 January 2027.
fn at(day: i64, hour: i64) -> Moment {
    let monday = Moment::new(Day::new(2027, 1, 4).unwrap(), 0).unwrap();
    monday.plus(day * 1_440 + hour * 60)
}

fn fixed(title: &str, from: Moment, hours: i64) -> Event {
    Event::new(title, title, When::times(from, from.plus(hours * 60)))
}

fn task(title: &str, from: Moment, hours: i64, due: Option<Moment>) -> Event {
    let mut event = fixed(title, from, hours);
    event.task = Some(Task { due, ..Task::default() });
    event
}

fn planned(events: Vec<Event>, new: &[Event]) -> Plan {
    plan(
        &Calendar {
            events,
            ..Calendar::default()
        },
        new,
        Hours::default(),
        at(0, 8),
    )
}

/// The task of a line that somebody types on Monday at 8.
fn typed(line: &str, tongue: Tongue) -> Event {
    match understand(line, at(0, 8), tongue) {
        Some(Wish::Task { long, from, due, .. }) => task("Taxes", from, long / 60, due),
        other => panic!("{line}: {other:?}"),
    }
}

#[test]
fn by_a_day_has_that_day_and_before_it_has_not() {
    // Only Friday has room.
    let full = || (0..4).map(|day| fixed("Course", at(day, 9), 9)).collect::<Vec<_>>();
    let friday = When::times(at(4, 9), at(4, 11));
    for (tongue, by, before) in [
        (
            Tongue::English,
            "2 hours for the taxes by Friday",
            "2 hours for the taxes before Friday",
        ),
        (
            Tongue::French,
            "2 heures pour les impôts d’ici vendredi",
            "2 heures pour les impôts avant vendredi",
        ),
    ] {
        assert_eq!(planned(full(), &[typed(by, tongue)]).moves[0].to, friday, "{by}");
        let none = planned(full(), &[typed(before, tongue)]);
        assert_eq!(
            (none.moves.len(), none.left.len(), none.is_partly),
            (0, 1, false),
            "{before}"
        );
    }
    // By Friday lasts to the last of the planning hours, and before Friday to the last of Thursday.
    for (line, day) in [
        ("2 hours for the taxes by Friday", 4),
        ("2 hours for the taxes before Friday", 3),
    ] {
        let mut full: Vec<_> = (0..day).map(|day| fixed("Course", at(day, 9), 9)).collect();
        full.push(fixed("Course", at(day, 9), 7));
        let to = planned(full, &[typed(line, Tongue::English)]).moves[0].to;
        assert_eq!(to, When::times(at(day, 16), at(day, 18)), "{line}");
    }
}

#[test]
fn a_gap_of_just_the_right_length_is_filled() {
    let day = || vec![fixed("Course", at(0, 9), 3), fixed("Team", at(0, 14), 4)];
    let to = |hours, due| {
        let plan = planned(day(), &[task("Slides", at(0, 8), hours, due)]);
        plan.moves.first().map(|one| one.to)
    };
    assert_eq!(to(2, Some(at(0, 14))), Some(When::times(at(0, 12), at(0, 14))));
    assert_eq!(to(3, None), Some(When::times(at(1, 9), at(1, 12))), "it covers nothing");
    // It is due at the last minute of the planning hours, and at their first one.
    let whole = |due| planned(Vec::new(), &[task("Slides", at(0, 8), 9, Some(due))]);
    assert_eq!(whole(at(0, 18)).moves[0].to, When::times(at(0, 9), at(0, 18)));
    assert_eq!(whole(at(1, 9)).moves[0].to, When::times(at(0, 9), at(0, 18)));
    assert_eq!(whole(at(0, 17)).left, ["Slides"]);
}

#[test]
fn what_lies_on_a_task_is_named_and_the_file_stays() {
    let events = vec![task("Report", at(1, 9), 2, None), fixed("Visit of Jo", at(1, 9), 1)];
    let all = Calendar {
        events,
        ..Calendar::default()
    };
    let text = write(&all, at(0, 8));
    let plan = plan(&all, &[], Hours::default(), at(0, 8));
    let [one] = plan.moves.as_slice() else {
        panic!("{plan:?}")
    };
    assert_eq!(one.why, Why::Covered("Visit of Jo".to_owned()));
    assert_eq!((one.to, one.is_nearest), (When::times(at(1, 10), at(1, 12)), true));
    assert_eq!(write(&all, at(0, 8)), text, "a plan alone changes nothing");
}

#[test]
fn a_plan_says_when_it_did_not_try_every_order() {
    // Nine tasks of two hours are due in a day that has room for four.
    let many = |count: i64| -> Vec<Event> {
        let all = (0..count).map(|number| task(&number.to_string(), at(0, 8), 2, Some(at(0, 18))));
        all.collect()
    };
    let (few, lots) = (planned(Vec::new(), &many(5)), planned(Vec::new(), &many(9)));
    assert_eq!((few.moves.len(), few.left.len(), few.is_partly), (4, 1, false));
    assert_eq!((lots.moves.len(), lots.left.len()), (4, 5));
    assert!(lots.is_partly, "nine tasks have too many orders");
    assert!(!planned(Vec::new(), &many(4)).is_partly, "all have a place");
}
