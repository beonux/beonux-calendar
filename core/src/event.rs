//! One event.

use crate::day::{Day, Moment};
use crate::repeat::{Every, Repeat};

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
    /// Optional event colour name (RFC 7986 `COLOR`, empty for default accent).
    pub colour: String,
    /// When it is for the first time.
    pub when: When,
    /// Whether and how it comes back.
    pub repeat: Option<Repeat>,
    /// Days on which it does not come back.
    pub skipped: Vec<Day>,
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
            colour: String::new(),
            when,
            repeat: None,
            skipped: Vec::new(),
            other: Vec::new(),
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
        let kept = starts
            .into_iter()
            .filter(|day| seen(day) && !self.skipped.contains(day));
        kept.map(|day| self.when.plus(day.number() - start.number())).collect()
    }
}
