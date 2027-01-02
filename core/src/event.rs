//! One event.

use crate::colour::Colour;
use crate::day::{Day, Moment};
use crate::repeat::{Every, Repeat};

/// So many minutes before an appointment the person is told.
pub const AHEAD: i64 = 10;

/// When an event is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum When {
    /// Whole days, from the first to the last one.
    Days(Day, Day),
    /// From one moment to another.
    Times(Moment, Moment),
}

impl When {
    /// Whole days. The last one is never before the first.
    #[must_use]
    pub fn days(first: Day, last: Day) -> Self {
        Self::Days(first, last.max(first))
    }

    /// Two moments. The end is never before the start.
    #[must_use]
    pub fn times(from: Moment, to: Moment) -> Self {
        Self::Times(from, to.max(from))
    }

    /// The first and the last day that it touches. What ends at midnight does not touch the next day.
    #[must_use]
    pub fn touches(self) -> (Day, Day) {
        match self {
            Self::Days(first, last) => (first, last),
            Self::Times(from, to) => (from.day, to.plus(-1).day.max(from.day)),
        }
    }

    /// The same, so many days later.
    #[must_use]
    pub fn plus(self, days: i64) -> Self {
        let later = |moment: Moment| Moment {
            day: moment.day.plus(days),
            ..moment
        };
        match self {
            Self::Days(first, last) => Self::Days(first.plus(days), last.plus(days)),
            Self::Times(from, to) => Self::Times(later(from), later(to)),
        }
    }
}

/// What makes an event a task: a plan may give it another time.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Task {
    /// It has to be over at this moment.
    pub due: Option<Moment>,
    /// The person has done it.
    pub is_done: bool,
    /// Where the last plan that was accepted found it, so that it can go back.
    pub was: Option<Was>,
}

/// Where something was before a plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Was {
    /// It came into the calendar with the plan.
    New,
    /// It began then.
    At(Moment),
}

/// One event of the calendar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    /// Its name among all events of the world.
    pub id: String,
    /// What it is.
    pub title: String,
    /// Where it is.
    pub place: String,
    /// What a person wrote about it.
    pub notes: String,
    /// Its colour, and with it the label that it has.
    pub colour: Colour,
    /// When it is for the first time.
    pub when: When,
    /// Whether and how it comes back.
    pub repeat: Option<Repeat>,
    /// Days on which it does not come back.
    pub skipped: Vec<Day>,
    /// Whether a plan may move it, and until when it has to be done.
    pub task: Option<Task>,
    /// Lines of its file that this calendar does not know. They are kept as they are.
    pub other: Vec<String>,
}

impl Event {
    /// An event that happens once.
    #[must_use]
    pub fn new(id: &str, title: &str, when: When) -> Self {
        Self {
            id: id.to_owned(),
            title: title.to_owned(),
            place: String::new(),
            notes: String::new(),
            colour: Colour::default(),
            when,
            repeat: None,
            skipped: Vec::new(),
            task: None,
            other: Vec::new(),
        }
    }

    /// Whether other people are invited, as its file says. What they see never moves by itself.
    #[must_use]
    pub fn has_others(&self) -> bool {
        let is_guest = |line: &String| {
            let name = line.split([':', ';']).next().unwrap_or_default();
            name.eq_ignore_ascii_case("ATTENDEE")
        };
        self.other.iter().any(is_guest)
    }

    /// So many minutes before it begins the person is told: at once for what is still to do, and early enough to get to
    /// an appointment. Never for what is done, and for what lasts whole days.
    #[must_use]
    pub fn lead(&self) -> Option<i64> {
        match (self.when, self.task) {
            (When::Days(..), _) => None,
            (_, Some(task)) => (!task.is_done).then_some(0),
            (_, None) => Some(AHEAD),
        }
    }

    /// Give every time new days or hours. A person saw the time that begins on `at`, and gave it this one.
    pub fn move_all(&mut self, at: Day, when: When) {
        let first = self.when.touches().0;
        let days = when.touches().0.number() - at.number();
        self.when = when.plus(first.number() - at.number());
        self.skipped.iter_mut().for_each(|day| *day = day.plus(days));
        if let Some(Repeat {
            every: Every::Week(on), ..
        }) = &mut self.repeat
        {
            // The weekdays go round with it: seven bits in a circle.
            let round = days.rem_euclid(7) as u32;
            *on = ((u32::from(*on) << round | u32::from(*on) >> (7 - round)) & 127) as u8;
        }
    }

    /// Every time that it touches one of these days, oldest first.
    #[must_use]
    pub fn between(&self, first: Day, last: Day) -> Vec<When> {
        let (start, end) = self.when.touches();
        let long = end.number() - start.number();
        let seen = |day: &Day| *day <= last && day.plus(long) >= first;
        let starts = match &self.repeat {
            None => vec![start],
            Some(repeat) => repeat.starts(start, first.plus(-long), last),
        };
        let kept = |day: &Day| seen(day) && !self.skipped.contains(day);
        let days = starts.into_iter().filter(kept);
        days.map(|day| self.when.plus(day.number() - start.number())).collect()
    }
}
