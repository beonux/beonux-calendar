//! Days and moments of the calendar that most of the world uses, from the year 1 to 9999.

/// The first day that there is: 1 January of the year 1.
const FIRST: i32 = -719_162;
/// The last one: 31 December 9999.
const LAST: i32 = 2_932_896;
/// Minutes of a day.
pub(crate) const MINUTES: u16 = 1_440;

/// A day, counted from 1 January 1970.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Day(i32);

/// A day as people write it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Date {
    /// From 1 to 9999.
    pub year: i32,
    /// From 1 to 12.
    pub month: u32,
    /// From 1 to 31.
    pub day: u32,
}

/// How many days this month has.
fn length(year: i32, month: u32) -> u32 {
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl Day {
    /// This date, if there is one.
    #[must_use]
    pub fn new(year: i32, month: u32, day: u32) -> Option<Self> {
        let is_date =
            (1..=9999).contains(&year) && (1..=12).contains(&month) && (1..=length(year, month)).contains(&day);
        // Years begin in March here, so that a leap day is the last one of its year.
        let years = if month <= 2 { year - 1 } else { year };
        let months = (month + 9) % 12;
        let days = years.div_euclid(400) * 146_097 + years.rem_euclid(400) * 1_461 / 4 - years.rem_euclid(400) / 100;
        is_date.then(|| Self(days + ((153 * months + 2) / 5 + day) as i32 - 719_469))
    }

    /// The day with this number. One before the first or after the last day becomes that one.
    #[must_use]
    pub fn from_number(number: i64) -> Self {
        Self(number.clamp(i64::from(FIRST), i64::from(LAST)) as i32)
    }

    /// Days since 1 January 1970.
    #[must_use]
    pub fn number(self) -> i64 {
        i64::from(self.0)
    }

    /// The year, the month and the day.
    #[must_use]
    pub fn date(self) -> Date {
        let days = self.0 + 719_468;
        let (ages, left) = (days.div_euclid(146_097), days.rem_euclid(146_097));
        let years = (left - left / 1_460 + left / 36_524 - left / 146_096) / 365;
        let left = left - (365 * years + years / 4 - years / 100);
        let months = (5 * left + 2) / 153;
        let month = (months + 2) % 12 + 1;
        Date {
            year: ages * 400 + years + i32::from(month <= 2),
            month: month as u32,
            day: (left - (153 * months + 2) / 5 + 1) as u32,
        }
    }

    /// From 0 for Monday to 6 for Sunday.
    #[must_use]
    pub fn weekday(self) -> u32 {
        (self.0 + 3).rem_euclid(7) as u32
    }

    /// The day so many days later, or earlier.
    #[must_use]
    pub fn plus(self, days: i64) -> Self {
        Self::from_number(self.number().saturating_add(days))
    }

    /// The same day so many months later, unless that month is shorter.
    #[must_use]
    pub fn plus_months(self, months: i64) -> Option<Self> {
        let date = self.date();
        let all = i64::from(date.year) * 12 + i64::from(date.month) - 1 + months;
        Self::new(
            i32::try_from(all.div_euclid(12)).ok()?,
            all.rem_euclid(12) as u32 + 1,
            date.day,
        )
    }

    /// The first day of its month.
    #[must_use]
    pub fn month_start(self) -> Self {
        self.plus(1 - i64::from(self.date().day))
    }

    /// The first day of its week, when weeks begin on this day (0 is Monday).
    #[must_use]
    pub fn week_start(self, first: u32) -> Self {
        self.plus(-i64::from((self.weekday() + 7 - first % 7) % 7))
    }

    /// The number of its week as ISO 8601 counts them: week 1 has the first Thursday of the year.
    #[must_use]
    pub fn week(self) -> u32 {
        let thursday = self.plus(3 - i64::from(self.weekday()));
        let year = Self::new(thursday.date().year, 1, 1).unwrap_or(thursday);
        ((thursday.number() - year.number()) / 7 + 1) as u32
    }

    /// The six weeks that show its month.
    #[must_use]
    pub fn month_page(self, first: u32) -> Vec<Self> {
        let start = self.month_start().week_start(first);
        (0..42).map(|day| start.plus(day)).collect()
    }
}

/// A minute of a day, on the clock on the wall.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Moment {
    /// The day.
    pub day: Day,
    /// Minutes since midnight, less than 1,440.
    pub minute: u16,
}

impl Moment {
    /// This minute of this day, if a day has it.
    #[must_use]
    pub fn new(day: Day, minute: u16) -> Option<Self> {
        (minute < MINUTES).then_some(Self { day, minute })
    }

    /// Minutes since the start of 1970.
    #[must_use]
    pub fn minutes(self) -> i64 {
        self.day.number() * i64::from(MINUTES) + i64::from(self.minute)
    }

    /// So many minutes later.
    #[must_use]
    pub fn plus(self, minutes: i64) -> Self {
        let all = self.minutes().saturating_add(minutes);
        Self {
            day: Day::from_number(all.div_euclid(i64::from(MINUTES))),
            minute: all.rem_euclid(i64::from(MINUTES)) as u16,
        }
    }
}
