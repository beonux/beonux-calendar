// SPDX-License-Identifier: GPL-3.0-or-later
//! Time that is free and time that is taken, in minutes: what a plan looks for its places in.
//!
//! The proofs in `proofs/CalendarProofs/Plan.lean` are about [`first_free`].

use crate::day::{Day, Moment};
use crate::event::When;
use crate::plan::Hours;

/// Places begin at a quarter of an hour.
const STEP: i64 = 15;
/// Minutes in a day.
pub(crate) const WHOLE: i64 = 1_440;

/// A piece of time: its first minute, and the one after its last.
pub(crate) type Span = (i64, i64);

/// The first minute from `start` on at which so much time is free. The taken pieces come sorted by their first minute.
#[must_use]
pub fn first_free(taken: &[(i64, i64)], start: i64, long: i64) -> i64 {
    let mut at = start;
    for &(from, to) in taken {
        if from < at + long && at < to {
            at = to;
        }
    }
    at
}

/// The next quarter of an hour.
pub(crate) fn round(minute: i64) -> i64 {
    minute + (-minute).rem_euclid(STEP)
}

/// The quarter of an hour that has begun.
fn floor(minute: i64) -> i64 {
    minute - minute.rem_euclid(STEP)
}

pub(crate) fn is_over(one: Span, other: Span) -> bool {
    crate::overlap::overlaps(one.0, one.1, other.0, other.1)
}

pub(crate) fn span(when: When) -> Option<Span> {
    match when {
        When::Days(..) => None,
        When::Times(from, to) => Some((from.minutes(), to.minutes())),
    }
}

pub(crate) fn moment(minute: i64) -> Moment {
    Moment {
        day: Day::from_number(0),
        minute: 0,
    }
    .plus(minute)
}

/// What has a place, as it is, and all that is taken: each up to a quarter, in the order of the clock, and nothing over another.
#[derive(Clone, Debug)]
pub(crate) struct Taken {
    pub(crate) placed: Vec<Span>,
    pub(crate) all: Vec<Span>,
}

impl Taken {
    pub(crate) fn add(&mut self, place: Span) {
        self.placed.push(place);
        let at = self.all.partition_point(|(from, _)| *from < place.0);
        self.all.insert(at, to_a_quarter(place));
        self.all = joined(std::mem::take(&mut self.all));
    }
}

/// It ends on a quarter, so that what comes after it begins on one.
pub(crate) fn to_a_quarter((from, to): Span) -> Span {
    (from, round(to))
}

pub(crate) fn sorted(all: impl Iterator<Item = Span>) -> Vec<Span> {
    let mut all: Vec<Span> = all.collect();
    all.sort_unstable();
    all
}

/// What touches or lies over another becomes one. They come in the order of the clock.
pub(crate) fn joined(all: Vec<Span>) -> Vec<Span> {
    let mut joined: Vec<Span> = Vec::new();
    for (from, to) in all {
        match joined.last_mut().filter(|last| from <= last.1) {
            Some(last) => last.1 = last.1.max(to),
            None => joined.push((from, to)),
        }
    }
    joined
}

/// Where a place is looked for.
#[derive(Debug)]
pub(crate) struct Room {
    /// It does not begin before this, and is over then.
    pub(crate) first: i64,
    pub(crate) last: i64,
    pub(crate) long: i64,
    /// The place where it would best begin.
    pub(crate) near: i64,
}

impl Room {
    /// The free place whose beginning is the nearest. Of two it is the earlier one.
    pub(crate) fn nearest(&self, taken: &[Span]) -> Option<Span> {
        let places = [self.before(taken), first_free(taken, round(self.near), self.long)];
        let places = places.map(|from| (from, from + self.long)).into_iter();
        places
            .filter(|place| self.first <= place.0 && place.1 <= self.last)
            .min_by_key(|(from, _)| self.near.abs_diff(*from))
    }

    /// The last free place up to the best one: the same search, with the clock turned round.
    fn before(&self, taken: &[Span]) -> i64 {
        let turned: Vec<Span> = taken.iter().rev().map(|(from, to)| (-to, -from)).collect();
        let end = (self.near + self.long).min(self.last);
        // What is taken ends on a quarter, so the quarter before this beginning is free too.
        floor(-first_free(&turned, -end, self.long) - self.long)
    }
}

/// Each stretch of these days in which nothing is planned.
pub(crate) fn closed(hours: Hours, first: Day, last: Day) -> Vec<Span> {
    let days = first.plus(-1).number()..=last.plus(1).number();
    let parts = days.flat_map(|number| {
        let (day, begin) = (Day::from_number(number), number * WHOLE);
        let is_open = hours.days >> day.weekday() & 1 == 1 && hours.from < hours.to;
        let (from, to) = if is_open { (hours.from, hours.to) } else { (0, 0) };
        [(begin, begin + i64::from(from)), (begin + i64::from(to), begin + WHOLE)]
    });
    parts.filter(|(from, to)| from < to).collect()
}
