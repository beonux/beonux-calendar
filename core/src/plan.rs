//! Finds a place for what has to be done, and says why something moves. It only proposes.
//!
//! What has a fixed time is never moved. A place that is found covers nothing, lies in the hours that the person allows,
//! and ends before the thing is due. What is free is in the module `free`.

use crate::calendar::Calendar;
use crate::day::Moment;
use crate::event::{Event, When};
use crate::free::{Room, Span, Taken, WHOLE, closed, is_over, joined, moment, round, sorted, span, to_a_quarter};

/// So many days ahead a place is looked for.
const AHEAD: i64 = 28;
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
    /// No free place is nearer to the old one. Of what is new, it says nothing.
    pub is_nearest: bool,
}

/// A proposal. Nothing has changed until somebody accepts it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    /// What moves, in the order of the clock.
    pub moves: Vec<Move>,
    /// The names of what has no room before it is due. It stays where it is.
    pub left: Vec<String>,
    /// Something is left, and there were too many tasks to try every order.
    pub is_partly: bool,
}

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
        Self {
            now: begin,
            full: joined(sorted(all.map(to_a_quarter))),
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

    /// Whether nothing nearer to the old place is free when all the others have theirs.
    fn is_nearest(&self, piece: &Piece<'_>, place: Span, all: &[Span]) -> bool {
        let others: Vec<Span> = all.iter().copied().filter(|other| *other != place).collect();
        let taken = Taken {
            all: joined(sorted(
                self.full
                    .iter()
                    .copied()
                    .chain(others.iter().copied().map(to_a_quarter)),
            )),
            placed: others,
        };
        self.place(piece, &taken, true) == Some(place)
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
        Laid {
            places,
            left,
            is_partly: false,
        }
    }

    /// A place for each of these, when an order is found in which all have one.
    /// Without one, the other plan says whether every order was tried.
    fn lay_all<'a>(&self, pieces: &[Piece<'a>], stay: &[Span], other: Laid<'a>) -> Laid<'a> {
        let mut search = Search {
            desk: self,
            steps: STEPS,
            places: Vec::new(),
            is_partly: false,
        };
        if search.is_done(pieces, &self.taken(stay)) {
            Laid {
                places: search.places,
                ..Laid::default()
            }
        } else {
            Laid {
                is_partly: search.is_partly,
                ..other
            }
        }
    }
}

/// What is known while an order is looked for in which everything has a place.
struct Search<'a, 'b> {
    desk: &'b Desk,
    steps: usize,
    places: Vec<(Piece<'a>, Span)>,
    /// It ended before every order was tried.
    is_partly: bool,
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
        self.is_partly |= self.steps < rest.len();
        self.steps = self.steps.checked_sub(rest.len())?;
        let places = rest.iter().map(|piece| self.desk.place(piece, taken, false));
        places.collect()
    }
}

/// What got a place, and what did not.
#[derive(Debug, Default)]
struct Laid<'a> {
    places: Vec<(Piece<'a>, Span)>,
    left: Vec<Piece<'a>>,
    is_partly: bool,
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
    let (mut kept, mut left, mut is_partly) = (Vec::new(), Vec::new(), false);
    loop {
        let (laid, lost) = best(desk, &pieces, &kept);
        pieces.retain(|piece| !laid.left.iter().any(|other| other.event.id == piece.event.id));
        kept.extend(laid.left.iter().filter_map(|piece| piece.old));
        is_partly |= laid.is_partly;
        let is_found = laid.left.iter().all(|piece| piece.old.is_none());
        left.extend(laid.left.iter().map(|piece| piece.event.id.clone()));
        if is_found {
            let moves = told(desk, laid.places, &lost, &kept);
            return Plan { moves, left, is_partly };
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
    let best = laid.into_iter().min_by_key(|laid| laid.left.len()).unwrap_or_default();
    if best.left.is_empty() {
        return (best, lost);
    }
    (desk.lay_all(pieces, kept, best), lost)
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
fn told(desk: &Desk, places: Vec<(Piece<'_>, Span)>, lost: &[Piece<'_>], kept: &[Span]) -> Vec<Move> {
    let is_lost = |piece: &Piece<'_>| lost.iter().any(|other| other.event.id == piece.event.id);
    let all: Vec<Span> = places
        .iter()
        .map(|(_, place)| *place)
        .chain(kept.iter().copied())
        .collect();
    let moved = places.into_iter().filter(|(piece, place)| piece.old != Some(*place));
    let mut moves: Vec<Move> = moved
        .map(|(piece, place)| Move {
            id: piece.event.id.clone(),
            from: piece.old.map(|_| piece.event.when),
            to: When::times(moment(place.0), moment(place.1)),
            why: why(desk, &piece, is_lost(&piece)),
            is_nearest: desk.is_nearest(&piece, place, &all),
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
