// SPDX-License-Identifier: MIT OR Apache-2.0
//! A typed line is understood or not, and the plan for it covers nothing and moves nothing that is fixed.

use beonux_calendar_core::{Calendar, Day, Event, Hours, Moment, Task, Tongue, When, Wish, plan, understand};

/// Words of both languages. Random bytes seldom spell one, so each byte picks one.
const WORDS: [&str; 64] = [
    "slides",
    "Élodie",
    "for",
    "the",
    "a",
    "an",
    "half",
    "hour",
    "hours",
    "h",
    "minutes",
    "min",
    "and",
    "two",
    "12",
    "90",
    "1h30",
    "2h",
    "13:00",
    "13h",
    "25:99",
    "1pm",
    "12am",
    "pm",
    "am",
    "noon",
    "at",
    "on",
    "from",
    "to",
    "until",
    "by",
    "before",
    "today",
    "tomorrow",
    "monday",
    "fri",
    "friday",
    "january",
    "12th",
    "2027-01-12",
    "9-5",
    "-",
    "9–",
    "pour",
    "une",
    "un",
    "demi-heure",
    "demie",
    "et",
    "heures",
    "d’ici",
    "avant",
    "à",
    "le",
    "vendredi",
    "août",
    "1er",
    "demain",
    "midi",
    "99999999999999999999",
    "",
    "🎂",
    "day",
];

fn is_over(one: When, other: When) -> bool {
    match (one, other) {
        (When::Times(from, to), When::Times(first, last)) => from < last && first < to,
        _ => false,
    }
}

/// Some events of these days, two bytes for each, and every other one is a task that a plan may move.
fn some(now: Moment, bytes: &[u8]) -> Calendar {
    let one = |(number, pair): (usize, [u8; 2])| {
        let from = now.plus(i64::from(pair[0]) * 30 - 600);
        let when = When::times(from, from.plus(i64::from(pair[1]) + 1));
        let mut event = Event::new(&number.to_string(), "b", when);
        event.task = (number % 2 == 1).then(Task::default);
        event
    };
    let events = bytes
        .chunks(2)
        .filter_map(|pair| pair.try_into().ok())
        .take(12)
        .enumerate()
        .map(one);
    Calendar {
        events: events.collect(),
        ..Calendar::default()
    }
}

/// Check whatever these bytes ask for.
pub fn check(bytes: &[u8]) {
    let now = Day::new(2027, 1, 1).unwrap();
    let now = Moment::new(now, 860).unwrap();
    let (words, events) = bytes.split_at(bytes.len().min(12));
    let line: Vec<_> = words.iter().map(|byte| WORDS[usize::from(byte % 64)]).collect();
    let line = line.join(" ") + &String::from_utf8_lossy(events);
    let calendar = some(now, events);
    for tongue in [Tongue::English, Tongue::French] {
        let Some(Wish::Task { title, long, from, due }) = understand(&line, now, tongue) else {
            continue;
        };
        assert!(!title.is_empty() && (1..=1_440).contains(&long) && from >= now);
        let mut task = Event::new("new", &title, When::times(from, from.plus(long)));
        task.task = Some(Task { due, ..Task::default() });
        check_plan(&calendar, task, now);
    }
}

fn check_plan(calendar: &Calendar, task: Event, now: Moment) {
    let new = [task];
    let plan = plan(calendar, &new, Hours::default(), now);
    let mut after = calendar.clone();
    after.accept(&plan, &new);
    for (at, one) in plan.moves.iter().enumerate() {
        let is_met = |event: &Event| event.task.is_none() && is_over(one.to, event.when);
        assert!(!after.events.iter().any(is_met), "{one:?} covers what is fixed");
        assert!(
            plan.moves[at + 1..].iter().all(|other| !is_over(one.to, other.to)),
            "two share a time"
        );
        assert!(one.to.touches().0 >= now.day, "nothing moves into the past");
    }
    let is_same = |event: &&Event| event.task.is_none() && after.find(&event.id) != Some(event);
    assert_eq!(calendar.events.iter().find(is_same), None, "what is fixed stays");
}
