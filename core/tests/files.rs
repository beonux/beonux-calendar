//! Calendar files, of this calendar and of others.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use beonux_calendar_core::{
    Calendar, Day, End, Event, Every, Fault, Moment, Repeat, Task, Was, When, Zone, read, write,
};

fn day(year: i32, month: u32, day: u32) -> Day {
    Day::new(year, month, day).unwrap()
}

fn at(day: Day, hour: u16, minute: u16) -> Moment {
    Moment::new(day, hour * 60 + minute).unwrap()
}

/// A clock in a place that is one hour ahead of the world. It knows Tokyo, and no other place.
fn clock(zone: Zone<'_>, moment: Moment) -> Option<Moment> {
    match zone {
        Zone::World => Some(moment.plus(60)),
        Zone::Place("Asia/Tokyo") => Some(moment.plus(-8 * 60)),
        Zone::Place(_) => None,
    }
}

fn inside(lines: &str) -> Calendar {
    let text = format!("BEGIN:VCALENDAR\nBEGIN:VEVENT\nUID:x\n{lines}\nEND:VEVENT\nEND:VCALENDAR\n");
    read(&text, &clock).unwrap()
}

fn one(lines: &str) -> Event {
    inside(lines).events.remove(0)
}

/// What only this calendar knows of an event.
fn ours(number: usize, first: Day) -> Option<Task> {
    let done = Task {
        due: Some(at(first, 18, 0)),
        is_done: true,
        was: Some(Was::At(at(first, 8, 15))),
    };
    let new = Task {
        was: Some(Was::New),
        ..Task::default()
    };
    [None, Some(Task::default()), Some(done), Some(new)][number % 4]
}

#[test]
fn what_is_written_is_read_again() {
    let first = day(2026, 5, 25);
    let (days, times) = (
        When::days(first, first.plus(2)),
        When::times(at(first, 9, 5), at(first.plus(1), 0, 30)),
    );
    let last = End::With(day(2027, 1, 1));
    let mut calendar = Calendar::default();
    for (number, (when, every, step, end)) in [
        (days, None, 1, End::Never),
        (times, Some(Every::Day), 3, End::After(9)),
        (times, Some(Every::Week(0b100_0001)), 1, last),
        (days, Some(Every::Month), 1, last),
        (days, Some(Every::Place), 2, End::Never),
        (times, Some(Every::LastPlace), 1, End::Never),
        (times, Some(Every::Year), 1, End::Never),
    ]
    .into_iter()
    .enumerate()
    {
        let mut event = Event::new(
            &format!("{number};,\\"),
            "Élodie, 5; \\ 7:30\nnext 🎂 ".repeat(9).as_str(),
            when,
        );
        event.place = "Rue de l’Église; 3".into();
        event.notes = "https://example.org/?a=b:c".into();
        event.repeat = every.map(|every| Repeat { every, step, end });
        event.skipped = vec![first.plus(7), first.plus(70)];
        event.task = ours(number, first);
        event.other = vec![
            "BEGIN:VALARM".into(),
            "UID:alarm".into(),
            "TRIGGER:-PT15M".into(),
            "END:VALARM".into(),
            "X-THING;A=\"b:c\":d".into(),
        ];
        calendar.put(event);
    }
    let text = write(&calendar, at(first, 1, 2));
    assert!(
        text.lines().all(|line| line.len() <= 75),
        "no line is longer than the format allows"
    );
    assert!(text.contains("DTSTAMP:20260525T010200Z\r\n"));
    assert_eq!(read(&text, &clock).unwrap(), calendar);
}

#[test]
fn a_task_that_nobody_understands_stays_in_its_file() {
    let begin = "DTSTART:20260714T080000\nDTEND:20260714T093000\n";
    let strange = one(&format!("{begin}X-BEONUX-TASK:LATER"));
    assert_eq!((strange.task, strange.other.len()), (None, 1));
    // A day is no moment, and the task has no due time then.
    for due in ["20260715", "soon"] {
        let whole = one(&format!("{begin}X-BEONUX-TASK;DUE={due}:OPEN"));
        assert_eq!(whole.task, Some(Task::default()));
    }
}

#[test]
fn a_file_of_another_calendar_comes_in_the_time_of_the_wall() {
    let on = day(2026, 7, 14);
    for (lines, when) in [
        (
            "DTSTART:20260714T080000Z\nDTEND:20260714T093000Z",
            When::times(at(on, 9, 0), at(on, 10, 30)),
        ),
        (
            "DTSTART;TZID=Asia/Tokyo:20260714T080000\nDURATION:PT1H30M",
            When::times(at(on, 0, 0), at(on, 1, 30)),
        ),
        (
            "DTSTART;TZID=\"Mars/Base\":20260714T080000",
            When::times(at(on, 8, 0), at(on, 8, 0)),
        ),
        (
            "DTSTART:20260714T0800\nDTEND;VALUE=DATE:20260715",
            When::times(at(on, 8, 0), at(on, 8, 0)),
        ),
        ("DTSTART;VALUE=DATE:20260714", When::days(on, on)),
        (
            "DTSTART;VALUE=DATE:20260714\nDTEND;VALUE=DATE:20260717",
            When::days(on, on.plus(2)),
        ),
        ("DTSTART;VALUE=DATE:20260714\nDURATION:+P1W", When::days(on, on.plus(6))),
        (
            "DTSTART:20260714T080000\nDURATION:P1DT0H0M59S",
            When::times(at(on, 8, 0), at(on.plus(1), 8, 0)),
        ),
        (
            "DTSTART:20260714T080000\nDURATION:soon",
            When::times(at(on, 8, 0), at(on, 8, 0)),
        ),
        (
            "DTSTART:20260714T080000\nDURATION:P3X",
            When::times(at(on, 8, 0), at(on, 8, 0)),
        ),
        (
            "DTSTART:20260714T080000\nDURATION:P99999999999999999999W",
            When::times(at(on, 8, 0), at(on, 8, 0)),
        ),
        (
            "DTSTART:20260714T080000\nDURATION:P999999999999999999W",
            When::times(at(on, 8, 0), at(on, 8, 0)),
        ),
        (
            "DTSTART:20260714T080000\nDURATION:P914000000000000WT9000000000000000000M",
            When::times(at(on, 8, 0), at(on, 8, 0)),
        ),
    ] {
        assert_eq!(one(lines).when, when, "{lines}");
    }
}

#[test]
fn an_event_without_a_day_is_none() {
    for start in [
        "",
        "DTSTART:soon",
        "DTSTART:20260230",
        "DTSTART:20260714X",
        "DTSTART:2026ab14",
        "DTSTART:202607cd",
        "DTSTART:20260714T08xx",
        "DTSTART:20260714T0860",
        "DTSTART:20260714T2500",
        "DTSTART:20260714T08",
        "DTSTART:2026071é",
        "DTSTART:2026é714",
        "DTSTART:+0260714",
        "DTSTART:20260714Té800",
    ] {
        assert_eq!(inside(start).events, [], "{start}");
    }
}

/// An event that begins on this day, and comes back by this rule.
fn every(start: &str, rule: &str) -> Event {
    one(&format!("DTSTART:{start}T080000\nRRULE:{rule}"))
}

#[test]
fn a_rule_is_understood() {
    // 14 July 2026 is the second Tuesday, and 28 July the last one.
    let tuesday = 0b10;
    for (start, rule, repeat) in [
        ("20260714", "FREQ=DAILY", Repeat::new(Every::Day)),
        ("20260714", "freq=weekly;wkst=su;", Repeat::new(Every::Week(tuesday))),
        (
            "20260714",
            "FREQ=WEEKLY;WKST=SU;BYDAY=TU,SU",
            Repeat::new(Every::Week(0b100_0010)),
        ),
        ("20260714", "FREQ=MONTHLY;BYMONTHDAY=14", Repeat::new(Every::Month)),
        ("20260714", "FREQ=MONTHLY;BYDAY=2TU", Repeat::new(Every::Place)),
        // Many programs name the first day of the week also where it changes nothing.
        ("20260714", "FREQ=MONTHLY;WKST=SU", Repeat::new(Every::Month)),
        (
            "20260714",
            "FREQ=WEEKLY;INTERVAL=2;WKST=SU;BYDAY=TU",
            Repeat {
                step: 2,
                ..Repeat::new(Every::Week(tuesday))
            },
        ),
        ("20260728", "FREQ=MONTHLY;BYDAY=-1TU", Repeat::new(Every::LastPlace)),
        (
            "20260714",
            "FREQ=YEARLY;BYMONTH=7;BYMONTHDAY=14",
            Repeat::new(Every::Year),
        ),
        (
            "20260714",
            "FREQ=DAILY;INTERVAL=2;COUNT=5",
            Repeat {
                every: Every::Day,
                step: 2,
                end: End::After(5),
            },
        ),
        // The last moment of the world is after midnight here.
        (
            "20260714",
            "FREQ=DAILY;UNTIL=20260720T233000Z",
            Repeat {
                every: Every::Day,
                step: 1,
                end: End::With(day(2026, 7, 21)),
            },
        ),
    ] {
        let event = every(start, rule);
        assert_eq!((event.repeat, event.other.len()), (Some(repeat), 0), "{rule}");
    }
}

#[test]
fn a_strange_rule_is_kept_as_it_is() {
    for rule in [
        "",
        "DAILY",
        "FREQ=HOURLY",
        "FREQ=DAILY;BYDAY=MO",
        "FREQ=WEEKLY;BYDAY=MO",
        "FREQ=WEEKLY;BYDAY=XX,TU",
        "FREQ=WEEKLY;INTERVAL=2;WKST=SU;BYDAY=TU,SU",
        "FREQ=MONTHLY;BYDAY=3TU",
        "FREQ=MONTHLY;BYDAY=-1TU",
        "FREQ=MONTHLY;BYDAY=TU",
        "FREQ=MONTHLY;BYDAY=2WE",
        "FREQ=MONTHLY;BYMONTHDAY=1,14",
        "FREQ=MONTHLY;BYMONTH=7",
        "FREQ=YEARLY;BYMONTH=8",
        "FREQ=YEARLY;BYDAY=2TU",
        "FREQ=MONTHLY;BYSETPOS=1",
        "FREQ=DAILY;INTERVAL=0",
        "FREQ=DAILY;INTERVAL=x",
        "FREQ=DAILY;COUNT=0",
        "FREQ=DAILY;COUNT=1001",
        "FREQ=DAILY;COUNT=2;UNTIL=20270101",
        "FREQ=DAILY;UNTIL=never",
        "FREQ=DAILY;INTERVAL=1001",
    ] {
        let event = every("20260714", rule);
        assert_eq!(event.repeat, None, "{rule}");
        assert_eq!(event.other, [format!("RRULE:{rule}")]);
    }
}

#[test]
fn a_new_rhythm_takes_the_place_of_a_rule_that_was_only_kept() {
    let mut calendar = inside(
        "UID:a\nDTSTART:20260706T080000\nRRULE:FREQ=MONTHLY;BYDAY=MO,TU\nBEGIN:VALARM\nTRIGGER:-PT5M\nEND:VALARM",
    );
    let weekly = Some(Repeat::new(Every::Week(1)));
    calendar.events[0].repeat = weekly;
    let text = write(&calendar, at(day(2026, 7, 1), 9, 0));
    assert_eq!(text.matches("RRULE:").count(), 1, "{text}");
    assert_eq!(read(&text, &clock).unwrap().events[0].repeat, weekly);
    assert!(text.contains("BEGIN:VALARM\r\nTRIGGER:-PT5M\r\nEND:VALARM"), "{text}");
}

#[test]
fn a_time_that_was_moved_stands_beside_the_others() {
    let text = "\u{feff}BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:a\r\nRECURRENCE-ID:20260721T080000\r\nDTSTART:20260722T080000\r\nSUMMARY:Later\r\nRRULE:FREQ=DAILY\r\nEND:VEVENT\r\n\
        BEGIN:VEVENT\r\nUID:a\r\nDTSTART:20260714T080000\r\nRRULE:FREQ=WEEKLY\r\nEXDATE:20260728T080000,20260804T080000\r\nSUMMARY:Cho\r\n ir\r\nEND:VEVENT\r\nEND:VCALENDAR";
    let calendar = read(text, &clock).unwrap();
    let seen: Vec<_> = calendar
        .between(day(2026, 7, 14), day(2026, 8, 11))
        .iter()
        .map(|shown| (shown.when.touches().0.date().day, shown.event.title.as_str()))
        .collect();
    assert_eq!(seen, [(14, "Choir"), (22, "Later"), (11, "Choir")]);
    let again = read(&write(&calendar, at(day(2026, 1, 1), 0, 0)), &clock).unwrap();
    assert_eq!(again, calendar);
}

#[test]
fn what_is_no_calendar_is_refused() {
    for text in ["", "hello", "BEGIN:VCARD\nEND:VCARD", ":", "é"] {
        assert_eq!(read(text, &clock), Err(Fault::Strange), "{text}");
    }
    assert_eq!(read(&" ".repeat((32 << 20) + 1), &clock), Err(Fault::TooLarge));
    let event = "BEGIN:VEVENT\nDTSTART:20260101\nEND:VEVENT\n";
    let many = |count| read(&format!("BEGIN:VCALENDAR\n{}", event.repeat(count)), &clock);
    let full = many(50_000).unwrap();
    assert_eq!(full.events.len(), 50_000);
    assert_ne!(full.events[0].id, full.events[1].id, "each one gets a name");
    assert_eq!(many(50_001), Err(Fault::TooLarge));
    let open = format!(
        "BEGIN:VCALENDAR\n{}BEGIN:VEVENT\nDTSTART:20260101\n",
        event.repeat(50_000)
    );
    assert_eq!(read(&open, &clock), Err(Fault::TooLarge));
    assert_eq!(Fault::Strange.to_string(), "not a calendar file");
    assert_eq!(Fault::TooLarge.to_string(), "too large for a calendar file");
}

#[test]
fn a_file_that_ends_too_early_gives_what_it_has() {
    let event = read(
        "BEGIN:VCALENDAR\nBEGIN:VEVENT\nSUMMARY:A\\nb\\\\c\\,\nDTSTART:20260101\nBEGIN:VALARM\nEND",
        &clock,
    )
    .unwrap();
    assert_eq!(event.events[0].title, "A\nb\\c,");
    assert_eq!(event.events[0].other, ["BEGIN:VALARM"]);
    let mut bell = Event::new("a\u{7}", "b", When::days(day(2026, 1, 1), day(2026, 1, 1)));
    bell.other.clear();
    let text = write(
        &Calendar {
            events: vec![bell],
            ..Calendar::default()
        },
        at(day(2026, 1, 1), 0, 0),
    );
    assert!(text.contains("UID:a\r\n"), "a sign that nobody types is left out");
}

#[test]
fn changed_times_only_skip_repeating_events_once_within_limit() {
    let single = "BEGIN:VEVENT\nUID:s\nDTSTART:20270104\nEND:VEVENT\n".repeat(4);
    let overrides = "BEGIN:VEVENT\nUID:s\nDTSTART:20270104\nRECURRENCE-ID:20270104\nEND:VEVENT\n".repeat(3);
    let repeat = "BEGIN:VEVENT\nUID:r\nDTSTART:20270104\nRRULE:FREQ=DAILY\nEXDATE:20270105\nEND:VEVENT\n";
    let dup = "BEGIN:VEVENT\nUID:r\nDTSTART:20270105\nRECURRENCE-ID:20270105\nEND:VEVENT\n".repeat(3);
    let cal = read(
        &format!("BEGIN:VCALENDAR\n{single}{overrides}{repeat}{dup}END:VCALENDAR\n"),
        &clock,
    )
    .unwrap();
    assert!(
        cal.events
            .iter()
            .filter(|e| e.repeat.is_none())
            .all(|e| e.skipped.is_empty()),
        "non-repeating events get no skipped days"
    );
    let repeating = cal.events.iter().find(|e| e.repeat.is_some()).unwrap();
    assert_eq!(repeating.skipped, [day(2027, 1, 5)], "each skipped day is stored once");
    // Per-event EXDATE cap (2,000) and whole-file EXDATE cap (50,000).
    let dates: String = (0..2_005)
        .map(|k| {
            let d = day(2020, 1, 1).plus(k).date();
            format!("{:04}{:02}{:02}", d.year, d.month, d.day)
        })
        .collect::<Vec<_>>()
        .join(",");
    let one_ex = format!("BEGIN:VEVENT\nUID:e\nDTSTART:20200101\nRRULE:FREQ=DAILY\nEXDATE:{dates}\nEND:VEVENT\n");
    assert_eq!(
        read(&format!("BEGIN:VCALENDAR\n{one_ex}END:VCALENDAR\n"), &clock)
            .unwrap()
            .events[0]
            .skipped
            .len(),
        2_000
    );
    assert_eq!(
        read(
            &format!("BEGIN:VCALENDAR\n{}END:VCALENDAR\n", one_ex.repeat(26)),
            &clock
        ),
        Err(Fault::TooLarge)
    );
    // Whole-file cap on skipped days across repeating events sharing a UID.
    let many_repeats = "BEGIN:VEVENT\nUID:m\nDTSTART:20200101\nRRULE:FREQ=DAILY\nEND:VEVENT\n".repeat(120);
    let many_changes: String = (0..600)
        .map(|k| {
            let d = day(2020, 1, 1).plus(k).date();
            format!(
                "BEGIN:VEVENT\nUID:m\nDTSTART:{:04}{:02}{:02}\nRECURRENCE-ID:{:04}{:02}{:02}\nEND:VEVENT\n",
                d.year, d.month, d.day, d.year, d.month, d.day
            )
        })
        .collect();
    let bounded = read(
        &format!("BEGIN:VCALENDAR\n{many_repeats}{many_changes}END:VCALENDAR\n"),
        &clock,
    );
    assert_eq!(bounded, Err(Fault::TooLarge), "whole-file skip explosion is refused");
}

#[test]
fn too_many_lines_or_parameters_are_refused() {
    let many_lines = format!("BEGIN:VCALENDAR\n{}END:VCALENDAR\n", "a:\n".repeat(1_000_001));
    assert_eq!(read(&many_lines, &clock), Err(Fault::TooLarge));
    let many_params = format!("BEGIN:VCALENDAR\nA{}:b\nEND:VCALENDAR\n", ";a=".repeat(65));
    assert_eq!(read(&many_params, &clock), Err(Fault::TooLarge));
}

#[test]
fn taking_many_events_stays_fast() {
    let d = day(2027, 1, 4);
    let make = |prefix: &str, count: usize| Calendar {
        events: (0..count)
            .map(|k| Event::new(&format!("{prefix}{k}"), "t", When::days(d, d)))
            .collect(),
        ..Calendar::default()
    };
    let mut cal = make("a", 15_000);
    let mut other = make("b", 15_000);
    other.events.push(Event::new("a0", "updated", When::days(d, d)));
    let start = std::time::Instant::now();
    cal.take(other);
    assert!(
        start.elapsed() < std::time::Duration::from_millis(500),
        "take was too slow: {:?}",
        start.elapsed()
    );
    assert_eq!(cal.events.len(), 30_000);
    assert_eq!(cal.find("a0").unwrap().title, "updated");
}

#[test]
fn orphan_folded_lines_do_not_break_round_trip() {
    let text = "BEGIN:VCALENDAR\nBEGIN:VEVENT\nDTSTART:20260714T0800\n\n :orphan\n\t:tab\nEND:VEVENT\nEND:VCALENDAR\n";
    let cal = read(text, &clock).unwrap();
    let written = write(&cal, Moment::new(day(2026, 7, 14), 0).unwrap());
    let again = read(&written, &clock).unwrap();
    assert_eq!(again, cal);
}
