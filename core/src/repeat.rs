//! How an event comes back.

use crate::day::Day;

/// The most times that can be counted. One that comes back more often is said with its last day.
pub const MOST: u32 = 1_000;

/// After what an event comes back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Every {
    /// Every day.
    Day,
    /// Every week, on these weekdays: one bit for each, Monday first.
    Week(u8),
    /// Every month on the same date. A month without that date is left out.
    Month,
    /// Every month on the same weekday, such as the second Tuesday. A month without a fifth one is left out.
    Place,
    /// Every month on the last such weekday.
    LastPlace,
    /// Every year on the same date. 29 February comes back in leap years.
    Year,
}

/// When it stops coming back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// Never.
    Never,
    /// With this day.
    With(Day),
    /// After so many times, the first one counted.
    After(u32),
}

/// How an event comes back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Repeat {
    /// After what.
    pub every: Every,
    /// Only each second time, or each third. At least 1.
    pub step: u32,
    /// Until when.
    pub end: End,
}

impl Repeat {
    /// Every time, without an end.
    #[must_use]
    pub fn new(every: Every) -> Self {
        Self {
            every,
            step: 1,
            end: End::Never,
        }
    }

    /// The days on which an event begins again that began on `first`, from one day to another.
    #[must_use]
    pub fn starts(&self, first: Day, from: Day, to: Day) -> Vec<Day> {
        let (to, most) = self.limits(to);
        // Whoever counts has to begin at the beginning. Otherwise the rounds before are left out.
        let round = most.map_or_else(|| self.round_before(first, from), |_| 0);
        let rounds = (round..).take_while(|round| self.begin(first, *round) <= to && !self.is_over(first, *round));
        let days = rounds.flat_map(|round| self.round(first, round));
        let counted = days.filter(|day| *day <= to).take(most.unwrap_or(u32::MAX) as usize);
        counted.filter(|day| *day >= from).collect()
    }

    /// The last day on which it can begin, and how many times it is counted.
    fn limits(&self, to: Day) -> (Day, Option<u32>) {
        match self.end {
            End::Never => (to, None),
            End::With(last) => (to.min(last), None),
            End::After(times) => (to, Some(times.min(MOST))),
        }
    }

    /// The days between two rounds of days or weeks.
    fn days(&self) -> i64 {
        let one = if self.every == Every::Day { 1 } else { 7 };
        one * i64::from(self.step.max(1))
    }

    fn months(&self) -> i64 {
        let one = if self.every == Every::Year { 12 } else { 1 };
        one * i64::from(self.step.max(1))
    }

    /// A round that is not after `from`, and few of them lie between.
    fn round_before(&self, first: Day, from: Day) -> i64 {
        let days = (from.number() - first.number()).max(0);
        let long = match self.every {
            Every::Day | Every::Week(_) => self.days(),
            // No month and no year is longer, so nothing is left out.
            _ => self.months() * 31,
        };
        days / long
    }

    /// The first day on which this round can have something.
    fn begin(&self, first: Day, round: i64) -> Day {
        match self.every {
            Every::Day => first.plus(round * self.days()),
            Every::Week(_) => first.week_start(0).plus(round * self.days()),
            _ => month_later(first, round * self.months()).unwrap_or(first),
        }
    }

    /// Whether the calendar ends before this round.
    fn is_over(&self, first: Day, round: i64) -> bool {
        match self.every {
            Every::Day | Every::Week(_) => round > 0 && self.begin(first, round) == self.begin(first, round - 1),
            _ => month_later(first, round * self.months()).is_none(),
        }
    }

    /// Every day of this round, oldest first. None is before `first`.
    fn round(&self, first: Day, round: i64) -> Vec<Day> {
        let begin = self.begin(first, round);
        let weekday = weekday_in(begin, first.weekday());
        let later = |weeks: i64| same_month(weekday.plus(weeks * 7), begin);
        let one = match self.every {
            Every::Day => Some(begin),
            Every::Week(days) => return week(days, begin).filter(|day| *day >= first).collect(),
            Every::Month | Every::Year => first.plus_months(round * self.months()),
            Every::Place => later(i64::from((first.date().day - 1) / 7)),
            Every::LastPlace => later(4).or_else(|| later(3)),
        };
        one.into_iter().filter(|day| *day >= first).collect()
    }
}

/// The days of the week that begins here, one bit for each.
fn week(days: u8, begin: Day) -> impl Iterator<Item = Day> {
    let named = (0..7_i64).filter(move |day| days >> day & 1 == 1);
    named.map(move |day| begin.plus(day))
}

/// The first day of a month so many months after this day.
fn month_later(day: Day, months: i64) -> Option<Day> {
    day.month_start().plus_months(months)
}

/// The first such weekday of the month that begins here.
fn weekday_in(month: Day, weekday: u32) -> Day {
    month.plus(i64::from((weekday + 7 - month.weekday()) % 7))
}

fn same_month(day: Day, month: Day) -> Option<Day> {
    (day.month_start() == month).then_some(day)
}
