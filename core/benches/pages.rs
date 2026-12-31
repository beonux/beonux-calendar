// SPDX-License-Identifier: MIT OR Apache-2.0
//! How long a page takes with ten years of a full calendar. Passing a limit is a failure.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::hint::black_box;
use std::process::ExitCode;
use std::time::Instant;

use beonux_calendar_core::{Calendar, Day, End, Event, Every, Moment, Repeat, When, lanes, read, write};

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
        event.repeat = (number % 10 == 0).then(|| Repeat::new(Every::Week(1 << from.day.weekday())));
        event
    };
    Calendar {
        events: (0..10_000).map(one).collect(),
    }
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

fn main() -> ExitCode {
    let calendar = full();
    let page = Day::new(2026, 12, 30).expect("a day").month_page(0);
    let good = [
        is_fast("a month of 10,000 events", 15.0, || {
            black_box(calendar.between(page[0], page[41]));
        }),
        is_fast("search in it", 60.0, || {
            black_box(calendar.search("something else").count());
        }),
        files(&calendar, Moment::new(page[0], 0).expect("midnight")),
        rules(page[0], page[41]),
    ];
    if good.iter().all(|one| *one) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
