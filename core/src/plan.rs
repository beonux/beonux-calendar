//! Finds a place for what has to be done, and says why something moves. It only proposes.
//!
//! What has a fixed time is never moved. A place that is found covers nothing, lies in the hours that the person allows,
//! and ends before the thing is due. The proofs in `proofs/CalendarProofs/Plan.lean` are about [`first_free`].

use crate::calendar::Calendar;
use crate::day::{Day, Moment};
use crate::event::{Event, When};

/// Places begin at a quarter of an hour.
const STEP: i64 = 15;
/// So many days ahead a place is looked for.
const AHEAD: i64 = 28;
/// Minutes in a day.
const WHOLE: i64 = 1_440;
/// So many places are looked for to find an order in which everything has one. They are enough for each order of six.
const STEPS: usize = 2_000;
/// What is due at no time comes after everything that is due.
const NEVER: i64 = i64::MAX;

/// When something may be planned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hours {
    /// The first minute of a day.
    pub from: u16,
    /// The minute after the last one.
    pub to: u16,
    /// The weekdays, Monday as the lowest bit.
    pub days: u8,
}

impl Default for Hours {
    /// From 9 to 18, Monday to Friday.
    fn default() -> Self {
        Self {
            from: 540,
            to: 1_080,
            days: 0b001_1111,
        }
    }
}

/// Why something has this place in a plan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    /// It is new, and this is the first place that is free.
    New,
    /// Something with this title has its old place.
    Covered(String),
    /// Its old place was after the time at which it is due.
    Late,
    /// Something that is due earlier needs the room.
    Room,
    /// Its time is over, and it is not done.
    Over,
}

/// One thing that gets another place, or its first one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Move {
    /// The name of the event.
    pub id: String,
    /// Where it was.
    pub from: Option<When>,
    /// Where it would be.
    pub to: When,
    /// Why.
    pub why: Why,
}

/// A proposal. Nothing has changed until somebody accepts it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    /// What moves, in the order of the clock.
    pub moves: Vec<Move>,
    /// The names of what has no room before it is due. It stays where it is.
    pub left: Vec<String>,
}

/// A piece of time: its first minute, and the one after its last.
type Span = (i64, i64);

/// Something that may move.
#[derive(Clone, Debug)]
struct Piece<'a> {
    event: &'a Event,
    long: i64,
    due: i64,
    /// Nothing for what is new.
    old: Option<Span>,
    /// It does not begin before this.
    first: i64,
}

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
fn round(minute: i64) -> i64 {
    minute + (-minute).rem_euclid(STEP)
}

/// The quarter of an hour that has begun.
fn floor(minute: i64) -> i64 {
    minute - minute.rem_euclid(STEP)
}

fn is_over(one: Span, other: Span) -> bool {
    one.0 < other.1 && other.0 < one.1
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

/// What is known while a plan is made.
#[derive(Debug)]
struct Desk {
    now: i64,
    /// All in which nothing is planned: the closed hours and what has a fixed time.
    full: Vec<Span>,
    /// What has a fixed time, with its title.
    fixed: Vec<(Span, String)>,
}

impl Desk {
    fn new(calendar: &Calendar, hours: Hours, now: Moment) -> Self {
        let last = now.day.plus(AHEAD);
        let begin = round(now.minutes());
        let shown = calendar.between(now.day.plus(-1), last).into_iter();
        let fixed = shown.filter(|shown| !may_move(shown.event, begin));
        let fixed = fixed.filter_map(|shown| Some((span(shown.when)?, shown.event.title.clone())));
        let fixed: Vec<(Span, String)> = fixed.collect();
        let spans = fixed.iter().map(|(span, _)| *span);
        let all = closed(hours, now.day, last).into_iter().chain(spans);
        let mut full: Vec<Span> = all.map(on_quarters).collect();
        full.sort_unstable();
        Self {
            now: begin,
            full: joined(full),
            fixed,
        }
    }

    /// What is taken when these have their places.
    fn taken(&self, placed: &[Span]) -> Taken {
        let mut taken = Taken {
            placed: Vec::new(),
            all: self.full.clone(),
        };
        placed.iter().for_each(|place| taken.add(*place));
        taken
    }

    /// The title of what has a fixed time and lies over this.
    fn over(&self, piece: Span) -> Option<&str> {
        let mut fixed = self.fixed.iter();
        fixed
            .find(|(other, _)| is_over(piece, *other))
            .map(|(_, title)| title.as_str())
    }

    /// A free place for this, beside what was placed already: the nearest one to the old place, or the first one.
    fn place(&self, piece: &Piece<'_>, taken: &Taken, is_near: bool) -> Option<Span> {
        let old = piece.old.filter(|_| is_near);
        let same = old.filter(|old| self.is_free(*old, &taken.placed) && old.1 <= piece.due);
        let first = piece.first.max(self.now);
        let room = Room {
            first,
            last: piece.due.min(self.now + AHEAD * WHOLE),
            long: piece.long,
            near: old.map_or(first, |(from, _)| from.max(first)),
        };
        same.or_else(|| room.nearest(&taken.all))
    }

    /// A person may have put it at any minute and in any hour. Where nothing is in its way, and it is not over, it stays.
    fn is_free(&self, old: Span, placed: &[Span]) -> bool {
        old.0 >= self.now && self.over(old).is_none() && !placed.iter().any(|other| is_over(old, *other))
    }

    /// Give these their places, what is due first at first. Whatever finds none is left.
    fn lay<'a>(&self, pieces: &[Piece<'a>], stay: &[Span], is_near: bool) -> Laid<'a> {
        let (mut taken, mut places, mut left) = (self.taken(stay), Vec::new(), Vec::new());
        for piece in pieces {
            let Some(place) = self.place(piece, &taken, is_near) else {
                left.push(piece.clone());
                continue;
            };
            taken.add(place);
            places.push((piece.clone(), place));
        }
        Laid { places, left }
    }

    /// A place for each of these, when an order is found in which all have one.
    fn lay_all<'a>(&self, pieces: &[Piece<'a>], stay: &[Span]) -> Option<Laid<'a>> {
        let mut search = Search {
            desk: self,
            steps: STEPS,
            places: Vec::new(),
        };
        search.is_done(pieces, &self.taken(stay)).then_some(Laid {
            places: search.places,
            left: Vec::new(),
        })
    }
}

/// What is known while an order is looked for in which everything has a place.
struct Search<'a, 'b> {
    desk: &'b Desk,
    steps: usize,
    places: Vec<(Piece<'a>, Span)>,
}

impl<'a> Search<'a, '_> {
    /// Whether the rest finds places, in one order or another.
    fn is_done(&mut self, rest: &[Piece<'a>], taken: &Taken) -> bool {
        let places = self.places_now(rest, taken).into_iter().flatten();
        for (at, (piece, place)) in rest.iter().zip(places).enumerate() {
            let mut taken = taken.clone();
            taken.add(place);
            self.places.push((piece.clone(), place));
            if self.is_done(&[&rest[..at], &rest[at + 1..]].concat(), &taken) {
                return true;
            }
            self.places.pop();
        }
        rest.is_empty()
    }

    /// A place for each of these, as if it were the next. What has none now has none later: the room only shrinks.
    fn places_now(&mut self, rest: &[Piece<'a>], taken: &Taken) -> Option<Vec<Span>> {
        self.steps = self.steps.checked_sub(rest.len())?;
        let places = rest.iter().map(|piece| self.desk.place(piece, taken, false));
        places.collect()
    }
}

/// What has a place, as it is, and all that is taken: on quarters, in the order of the clock, and nothing over another.
#[derive(Clone, Debug)]
struct Taken {
    placed: Vec<Span>,
    all: Vec<Span>,
}

impl Taken {
    fn add(&mut self, place: Span) {
        self.placed.push(place);
        let at = self.all.partition_point(|(from, _)| *from < place.0);
        self.all.insert(at, on_quarters(place));
        self.all = joined(std::mem::take(&mut self.all));
    }
}

/// So that a place begins at a quarter.
fn on_quarters((from, to): Span) -> Span {
    (floor(from), round(to))
}

/// What touches or lies over another becomes one. They come in the order of the clock.
fn joined(all: Vec<Span>) -> Vec<Span> {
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
struct Room {
    /// It does not begin before this, and is over then.
    first: i64,
    last: i64,
    long: i64,
    /// The place where it would best begin.
    near: i64,
}

impl Room {
    /// The free place whose beginning is the nearest. Of two it is the earlier one.
    fn nearest(&self, taken: &[Span]) -> Option<Span> {
        let places = [self.before(taken), first_free(taken, round(self.near), self.long)];
        let places = places.map(|from| (from, from + self.long)).into_iter();
        places
            .filter(|place| self.first <= place.0 && place.1 <= self.last)
            .min_by_key(|(from, _)| self.near.abs_diff(*from))
    }

    /// The last free place up to the best one: the same search, with the clock turned round.
    fn before(&self, taken: &[Span]) -> i64 {
        let turned: Vec<Span> = taken.iter().rev().map(|(from, to)| (-to, -from)).collect();
        let end = floor((self.near + self.long).min(self.last));
        -first_free(&turned, -end, self.long) - self.long
    }
}

/// What got a place, and what did not.
#[derive(Debug, Default)]
struct Laid<'a> {
    places: Vec<(Piece<'a>, Span)>,
    left: Vec<Piece<'a>>,
}

/// Each stretch of these days in which nothing is planned.
fn closed(hours: Hours, first: Day, last: Day) -> Vec<Span> {
    let days = first.plus(-1).number()..=last.plus(1).number();
    let parts = days.flat_map(|number| {
        let (day, begin) = (Day::from_number(number), number * WHOLE);
        let is_open = hours.days >> day.weekday() & 1 == 1 && hours.from < hours.to;
        let (from, to) = if is_open { (hours.from, hours.to) } else { (0, 0) };
        [(begin, begin + i64::from(from)), (begin + i64::from(to), begin + WHOLE)]
    });
    parts.filter(|(from, to)| from < to).collect()
}

/// Whether a plan may move this: it is a task that is not done, comes once, does not go on just now, and has no guests.
fn may_move(event: &Event, now: i64) -> bool {
    let is_open = event.task.is_some_and(|task| !task.is_done) && event.repeat.is_none();
    is_open && !event.has_others() && span(event.when).is_some_and(|(from, to)| from >= now || to <= now)
}

/// A new one begins at the earliest at its time. The due time of one that is known does not count any more when it is
/// over: the task still has to be done.
fn piece(event: &Event, now: i64, is_new: bool) -> Option<Piece<'_>> {
    let (from, to) = span(event.when)?;
    let due = event.task?.due.map(Moment::minutes);
    Some(Piece {
        event,
        long: to - from,
        due: due.filter(|due| is_new || *due > now).unwrap_or(NEVER),
        old: (!is_new).then_some((from, to)),
        first: if is_new { from } else { 0 },
    })
}

/// A plan for these new tasks, and for every task whose place is taken or too late. Of a new one, `when` says how long
/// it is and when it may begin at the earliest. Without need nothing moves.
#[must_use]
pub fn plan(calendar: &Calendar, new: &[Event], hours: Hours, now: Moment) -> Plan {
    let desk = Desk::new(calendar, hours, now);
    let known = calendar.events.iter().filter(|event| may_move(event, desk.now));
    let mut pieces: Vec<_> = known.filter_map(|event| piece(event, desk.now, false)).collect();
    pieces.extend(new.iter().filter_map(|event| piece(event, desk.now, true)));
    pieces.sort_by_key(|piece| (piece.due, piece.old, &piece.event.id));
    arranged(&desk, pieces)
}

/// Places for all of these. What finds none stays where it is, and nothing comes over it.
fn arranged(desk: &Desk, mut pieces: Vec<Piece<'_>>) -> Plan {
    let (mut kept, mut left) = (Vec::new(), Vec::new());
    loop {
        let (laid, lost) = best(desk, &pieces, &kept);
        pieces.retain(|piece| !laid.left.iter().any(|other| other.event.id == piece.event.id));
        kept.extend(laid.left.iter().filter_map(|piece| piece.old));
        let is_found = laid.left.iter().all(|piece| piece.old.is_none());
        left.extend(laid.left.iter().map(|piece| piece.event.id.clone()));
        if is_found {
            let moves = told(desk, laid.places, &lost);
            return Plan { moves, left };
        }
    }
}

/// Places for these beside what is kept, and which of them have to move.
fn best<'a>(desk: &Desk, pieces: &[Piece<'a>], kept: &[Span]) -> (Laid<'a>, Vec<Piece<'a>>) {
    let (stay, lost) = settled(desk, pieces, kept);
    let stays = stay.iter().filter_map(|piece| piece.old).chain(kept.iter().copied());
    let stays: Vec<Span> = stays.collect();
    // First only what has to move. When that does not fit, everything that may move makes room.
    let tries = [
        (&lost[..], &stays[..], true),
        (pieces, kept, true),
        (pieces, kept, false),
    ];
    let laid = tries.map(|(pieces, stay, is_near)| desk.lay(pieces, stay, is_near));
    let best = laid.into_iter().min_by_key(|laid| laid.left.len());
    let all = best.as_ref().filter(|best| !best.left.is_empty());
    let all = all.and_then(|_| desk.lay_all(pieces, kept));
    (all.or(best).unwrap_or_default(), lost)
}

/// What can stay where it is, and what cannot.
fn settled<'a>(desk: &Desk, pieces: &[Piece<'a>], kept: &[Span]) -> (Vec<Piece<'a>>, Vec<Piece<'a>>) {
    let mut stay: Vec<Piece<'a>> = Vec::new();
    let mut lost = Vec::new();
    for piece in pieces {
        let placed = stay.iter().filter_map(|other| other.old).chain(kept.iter().copied());
        let placed: Vec<Span> = placed.collect();
        let can_stay = piece
            .old
            .is_some_and(|old| desk.is_free(old, &placed) && old.1 <= piece.due);
        if can_stay { &mut stay } else { &mut lost }.push(piece.clone());
    }
    (stay, lost)
}

/// What moves, in the order of the clock.
fn told(desk: &Desk, places: Vec<(Piece<'_>, Span)>, lost: &[Piece<'_>]) -> Vec<Move> {
    let is_lost = |piece: &Piece<'_>| lost.iter().any(|other| other.event.id == piece.event.id);
    let moved = places.into_iter().filter(|(piece, place)| piece.old != Some(*place));
    let mut moves: Vec<Move> = moved
        .map(|(piece, (from, to))| Move {
            id: piece.event.id.clone(),
            from: piece.old.map(|_| piece.event.when),
            to: When::times(moment(from), moment(to)),
            why: why(desk, &piece, is_lost(&piece)),
        })
        .collect();
    moves.sort_by_key(|one| span(one.to));
    moves
}

fn why(desk: &Desk, piece: &Piece<'_>, is_lost: bool) -> Why {
    let Some(old) = piece.old else {
        return Why::New;
    };
    if old.0 < desk.now {
        return Why::Over;
    }
    match desk.over(old) {
        Some(title) => Why::Covered(title.to_owned()),
        None if is_lost && old.1 > piece.due => Why::Late,
        None => Why::Room,
    }
}

/// Other places in which this would fit, the nearest first, on different days.
#[must_use]
pub fn places(calendar: &Calendar, event: &Event, hours: Hours, now: Moment, most: usize) -> Vec<When> {
    let mut others = calendar.clone();
    others.remove(&event.id);
    let desk = Desk::new(&others, hours, now);
    let known = others.events.iter().filter(|event| may_move(event, desk.now));
    let known: Vec<Span> = known.filter_map(|event| span(event.when)).collect();
    let mut taken = desk.taken(&known);
    let Some(piece) = piece(event, desk.now, false) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    while found.len() < most {
        let Some((from, to)) = desk.place(&piece, &taken, true) else {
            break;
        };
        // The next one is on another day.
        let midnight = from - from.rem_euclid(WHOLE);
        taken.add((midnight, midnight + WHOLE));
        found.push(When::times(moment(from), moment(to)));
    }
    found
}
