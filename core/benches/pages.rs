// SPDX-License-Identifier: MIT OR Apache-2.0
//! How long a page takes with ten years of a full calendar. Passing a limit is a failure.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::hint::black_box;
use std::process::ExitCode;
use std::time::Instant;

use beonux_calendar_core::{
    Calendar, Colour, Day, End, Event, Every, Hours, Moment, Repeat, Task, Tongue, When, lanes, plan, read, understand,
    write,
};

/// The fastest of five rounds, so that another program does not count.
fn is_fast(name: &str, limit: f64, mut work: impl FnMut()) -> bool {
    let fastest = (0..5)
        .map(|_| {
            let start = Instant::now();
            work();
            start.elapsed().as_secs_f64() * 1e3
        })
        .fold(f64::INFINITY, f64::min);
    let good = fastest <= limit;
    let word = if good { "" } else { "  TOO SLOW" };
    println!("{name:<42} {fastest:>10.3} of {limit:>7.1} milliseconds{word}");
    good
}

/// 10,000 events in ten years, and each tenth comes back every week.
fn full() -> Calendar {
    let first = Day::new(2017, 1, 1).expect("a day");
    let one = |number: i64| {
        let from = Moment::new(first.plus(number * 3_650 / 10_000), (number % 24 * 60) as u16).expect("a moment");
        let mut event = Event::new(
            &number.to_string(),
            "Meeting about the garden",
            When::times(from, from.plus(60)),
        );
        event.notes = "Bring the plan and something to write.".into();
        event.colour = Colour::ALL[(number as usize) % Colour::ALL.len()];
        event.repeat = (number % 10 == 0).then(|| Repeat::new(Every::Week(1 << from.day.weekday())));
        event
    };
    let mut calendar = Calendar {
        events: (0..10_000).map(one).collect(),
        ..Calendar::default()
    };
    calendar.call(Colour::Blue, "Work");
    calendar.call(Colour::Green, "Personal");
    calendar
}

/// Whether merging another 10,000 events stays linear with a UID index.
fn merging(calendar: &Calendar) -> bool {
    let mut other = calendar.clone();
    for (at, event) in other.events.iter_mut().enumerate().skip(5_000) {
        event.id = format!("extra-{at}");
    }
    is_fast("merge 10,000 events into 10,000", 120.0, || {
        let mut target = calendar.clone();
        target.take(other.clone());
        black_box(target.events.len());
    })
}

/// Whether reading and writing are fast.
fn files(calendar: &Calendar, now: Moment) -> bool {
    let clock = |_: beonux_calendar_core::Zone<'_>, moment| Some(moment);
    let text = write(calendar, now);
    let read = is_fast("read a file of 10,000 events", 350.0, || {
        black_box(read(black_box(&text), &clock)).ok();
    });
    let written = is_fast("write it", 150.0, || {
        black_box(write(calendar, now));
    });
    read && written
}

/// Whether the rules of one event, and the places of many, are found fast.
fn rules(from: Day, to: Day) -> bool {
    let pieces: Vec<_> = (0..1_000).map(|number| (number, number + 30)).collect();
    let first = Day::new(1, 1, 1).expect("a day");
    let counted = Repeat {
        every: Every::Day,
        step: 1,
        end: End::After(1_000),
    };
    let beside = is_fast("1,000 events that overlap", 10.0, || {
        black_box(lanes(&pieces));
    });
    let longest = is_fast("the longest rule that is counted", 0.2, || {
        black_box(counted.starts(first, from, to));
    });
    beside && longest
}

/// Whether a plan is there before anybody waits: 200 tasks between 10,000 events.
fn plans(calendar: &Calendar, now: Moment) -> bool {
    let task = |number: i64| {
        let mut event = Event::new(&format!("t{number}"), "Letter", When::times(now, now.plus(45)));
        event.task = Some(Task::default());
        event
    };
    let tasks: Vec<_> = (0..200).map(task).collect();
    let planned = is_fast("a plan for 200 tasks", 15.0, || {
        black_box(plan(calendar, &tasks, Hours::default(), now));
    });
    let line = "two hours for the slides before friday";
    let understood = is_fast("a typed line", 0.1, || {
        black_box(understand(black_box(line), now, Tongue::English));
    });
    planned && understood
}

fn main() -> ExitCode {
    let calendar = full();
    let page = Day::new(2026, 12, 30).expect("a day").month_page(0);
    let year_from = Day::new(2026, 1, 1).expect("a day");
    let year_to = Day::new(2026, 12, 31).expect("a day");
    let good = [
        is_fast("a month of 10,000 events", 15.0, || {
            black_box(calendar.between(page[0], page[41]));
        }),
        is_fast("a full year of 10,000 events", 120.0, || {
            black_box(calendar.between(year_from, year_to));
        }),
        is_fast("search in it", 60.0, || {
            black_box(calendar.search("something else").count());
        }),
        merging(&calendar),
        files(&calendar, Moment::new(page[0], 0).expect("midnight")),
        rules(page[0], page[41]),
        plans(&calendar, Moment::new(page[0], 480).expect("a moment")),
    ];
    if good.iter().all(|one| *one) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
