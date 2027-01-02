//! Understands a line that a person types, such as "two hours for the slides before Friday", by rules and without any AI.
//!
//! What it understood is shown before anything is kept, so a wrong guess costs one look and nothing else.

mod clock;
mod words;

use crate::day::{Day, Moment};
use crate::event::When;
use clock::{clock, iso, length, of_twelve};
use words::{ENGLISH, FRENCH, Words};

/// The language of the line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tongue {
    /// English.
    English,
    /// French.
    French,
}

/// What a person wants.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Wish {
    /// Something at a fixed time.
    Event {
        /// What it is.
        title: String,
        /// When it is.
        when: When,
    },
    /// Something that takes so long, and still needs its place.
    Task {
        /// What it is.
        title: String,
        /// It takes so many minutes.
        long: i64,
        /// It does not begin before this.
        from: Moment,
        /// It has to be over then.
        due: Option<Moment>,
    },
}

/// From this hour on, "8h" in French is a time and no length.
const MORNING: i64 = 7;
/// What has a time and no end takes an hour.
const USUAL: i64 = 60;
/// Nothing is longer than a day.
const WHOLE: i64 = 1_440;

/// What a line says, or nothing when it has no day, no time and no length, or no title.
#[must_use]
pub fn understand(text: &str, now: Moment, tongue: Tongue) -> Option<Wish> {
    let line = Line::new(text, now, tongue);
    let mut found = Found::default();
    let mut at = 0;
    while at < line.low.len() {
        at = line.take(at, &mut found).unwrap_or_else(|| {
            found.title.push(at);
            at + 1
        });
    }
    line.wish(&found)
}

/// A line in words: as they were typed, and in small letters.
#[derive(Debug)]
struct Line<'a> {
    words: Vec<&'a str>,
    low: Vec<String>,
    all: &'static Words,
    now: Moment,
}

/// What was found in it so far.
#[derive(Debug, Default)]
struct Found {
    title: Vec<usize>,
    day: Option<Day>,
    /// The minute of the day, and the one at which it ends.
    from: Option<i64>,
    to: Option<i64>,
    long: Option<i64>,
    due: Option<Moment>,
}

/// Something that was read, and the place of the word after it.
type Read<T> = Option<(T, usize)>;

impl<'a> Line<'a> {
    fn new(text: &'a str, now: Moment, tongue: Tongue) -> Self {
        let words: Vec<_> = text
            .split_whitespace()
            .map(|word| word.trim_matches([',', ';', '.', '!', '?']))
            .filter(|word| !word.is_empty())
            .collect();
        let low = words.iter().map(|word| word.to_lowercase().replace('’', "'"));
        Self {
            low: low.collect(),
            words,
            all: match tongue {
                Tongue::English => &ENGLISH,
                Tongue::French => &FRENCH,
            },
            now,
        }
    }

    fn word(&self, at: usize) -> &str {
        self.low.get(at).map_or("", String::as_str)
    }

    fn is_one_of(&self, at: usize, words: &[&str]) -> bool {
        words.contains(&self.word(at))
    }

    /// Read what begins here. The answer is the place after it.
    fn take(&self, at: usize, found: &mut Found) -> Option<usize> {
        self.take_due(at, found)
            .or_else(|| self.take_range(at, found))
            .or_else(|| self.take_day(at, found))
            .or_else(|| self.take_time(at, found))
            .or_else(|| self.take_long(at, found))
    }

    /// "before Friday" ends with the day before, and "by Friday" with Friday.
    fn take_due(&self, at: usize, found: &mut Found) -> Option<usize> {
        let words = [self.all.before, self.all.by];
        let days = words.iter().position(|words| self.is_one_of(at, words));
        let days = days.filter(|_| found.due.is_none())? as i64;
        let (day, next) = self.day(at + 1, true)?;
        let time = self.time(next, true);
        let (due, next) = time.map_or((start(day.plus(days)), next), |(minute, next)| {
            (start(day).plus(minute), next)
        });
        found.due = Some(due);
        Some(next)
    }

    /// "13-14", "from 13 to 14".
    fn take_range(&self, at: usize, found: &mut Found) -> Option<usize> {
        let is_said = self.is_one_of(at, self.all.from);
        let at = at + usize::from(is_said);
        let range = self.joined(at);
        let (times, next) = range.or_else(|| self.apart(at, is_said || found.day.is_some()))?;
        (found.from, found.to) = (Some(times.0), Some(times.1));
        Some(next)
    }

    /// Two times in one word.
    fn joined(&self, at: usize) -> Read<(i64, i64)> {
        let (from, to) = self.word(at).split_once(['-', '–'])?;
        let times = clock(from, true).zip(clock(to, true));
        times.map(|times| (times, at + 1))
    }

    /// Two times with a word between them.
    fn apart(&self, at: usize, is_sure: bool) -> Read<(i64, i64)> {
        let (from, next) = self.time(at, is_sure)?;
        let to = self.is_one_of(next, self.all.to).then_some(next + 1);
        let to = to.and_then(|at| self.time(at, true));
        to.map(|(to, next)| ((from, to), next))
    }

    fn take_day(&self, at: usize, found: &mut Found) -> Option<usize> {
        let is_said = self.is_one_of(at, self.all.on);
        let (day, next) = self
            .day(at + usize::from(is_said), is_said)
            .filter(|_| found.day.is_none())?;
        found.day = Some(day);
        // A number right after a day is its hour.
        let time = self.take_range(next, found);
        Some(time.unwrap_or_else(|| {
            self.time(next, true).map_or(next, |(minute, next)| {
                found.from = Some(minute);
                next
            })
        }))
    }

    fn take_time(&self, at: usize, found: &mut Found) -> Option<usize> {
        let is_said = self.is_one_of(at, self.all.at);
        let (minute, next) = self
            .time(at + usize::from(is_said), is_said)
            .filter(|_| found.from.is_none())?;
        found.from = Some(minute);
        Some(next)
    }

    fn take_long(&self, at: usize, found: &mut Found) -> Option<usize> {
        let (long, next) = self
            .long(at)
            .filter(|(long, _)| (1..=WHOLE).contains(long) && found.long.is_none())?;
        found.long = Some(long);
        Some(next)
    }

    /// A day: its name, its weekday or its date. Short names are only read where a day is expected.
    fn day(&self, at: usize, is_sure: bool) -> Read<Day> {
        let (word, today) = (self.word(at), self.now.day);
        let named = [self.all.today, self.all.tomorrow]
            .iter()
            .position(|name| *name == word);
        let named = named.map(|days| today.plus(days as i64));
        let day = named.or_else(|| self.weekday(at, is_sure)).or_else(|| iso(word));
        day.map(|day| (day, at + 1)).or_else(|| self.date(at))
    }

    /// "friday", and "fri" where a day is expected or a time follows.
    fn weekday(&self, at: usize, is_sure: bool) -> Option<Day> {
        let word = self.word(at);
        let is_short = is_sure || self.word(at + 1).starts_with(|sign: char| sign.is_ascii_digit());
        let is_named = |name: &&str| *name == word || is_short && name.chars().take(3).eq(word.chars());
        let weekday = self.all.weekdays.iter().position(is_named);
        weekday.map(|weekday| self.next(weekday as i64))
    }

    /// The next day with this weekday, and never today.
    fn next(&self, weekday: i64) -> Day {
        let today = self.now.day;
        today.plus((weekday - i64::from(today.weekday()) - 1).rem_euclid(7) + 1)
    }

    /// "12 January" or "January 12", this year or the next.
    fn date(&self, at: usize) -> Read<Day> {
        let first = self.number_of_day(at).zip(self.month(at + 1));
        let (day, month) = first.or_else(|| self.number_of_day(at + 1).zip(self.month(at)))?;
        let (today, year) = (self.now.day, self.now.day.date().year);
        let mut days = [year, year + 1]
            .into_iter()
            .filter_map(|year| Day::new(year, month, day));
        days.find(|day| *day >= today).map(|day| (day, at + 2))
    }

    fn month(&self, at: usize) -> Option<u32> {
        let month = self.all.months.iter().position(|name| *name == self.word(at));
        month.map(|month| month as u32 + 1)
    }

    /// "12", "12th" or "1er".
    fn number_of_day(&self, at: usize) -> Option<u32> {
        self.word(at).trim_end_matches(char::is_alphabetic).parse().ok()
    }

    /// A minute of the day. Where a time is expected, a number alone is one.
    fn time(&self, at: usize, is_sure: bool) -> Read<i64> {
        let noon = (self.word(at) == self.all.noon).then_some((720, at + 1));
        noon.or_else(|| self.half_of_day(at))
            .or_else(|| self.hour(at, is_sure))
            .or_else(|| self.minute(at, is_sure))
    }

    /// "1 pm", in two words.
    fn half_of_day(&self, at: usize) -> Read<i64> {
        let half = ["am", "pm"].iter().position(|half| *half == self.word(at + 1))?;
        of_twelve(self.word(at)).map(|minute| (minute + half as i64 * 720, at + 2))
    }

    /// "13 heures", and not "two hours".
    fn hour(&self, at: usize, is_sure: bool) -> Read<i64> {
        let hour = self.word(at).parse().ok().filter(|hour| (0..24).contains(hour));
        let is_hour = self.is_french() && self.is_one_of(at + 1, self.all.hours);
        let hour = hour.filter(|hour| is_hour && (is_sure || self.is_late(*hour)));
        hour.map(|hour| (hour * 60, at + 2))
    }

    fn minute(&self, at: usize, is_sure: bool) -> Read<i64> {
        let word = self.word(at);
        // "2h" is a length as long as nobody says that it is a time.
        let is_time = |minute: &i64| is_sure || !word.contains('h') || self.is_late(minute / 60);
        clock(word, is_sure).filter(is_time).map(|minute| (minute, at + 1))
    }

    fn is_french(&self) -> bool {
        std::ptr::eq(self.all, &FRENCH)
    }

    fn is_late(&self, hour: i64) -> bool {
        self.is_french() && hour >= MORNING
    }

    /// Minutes in "two hours", "1h30", "90 min", "half an hour" or "an hour and a half".
    fn long(&self, at: usize) -> Read<i64> {
        let word = length(self.word(at)).map(|minutes| (minutes, at + 1));
        word.or_else(|| self.half_an_hour(at).map(|next| (30, next)))
            .or_else(|| self.counted(at))
    }

    /// The place after "half an hour" or "une demi-heure".
    fn half_an_hour(&self, at: usize) -> Option<usize> {
        let is_one = self.number(at) == Some(1);
        if is_one && self.word(at + 1) == "demi-heure" {
            return Some(at + 2);
        }
        let hour = at + 1 + usize::from(self.is_one_of(at + 1, self.all.one));
        let is_half = self.is_one_of(at, self.all.half) && self.is_one_of(hour, self.all.hours);
        is_half.then_some(hour + 1)
    }

    /// A number with its hours or minutes.
    fn counted(&self, at: usize) -> Read<i64> {
        let (number, next) = (self.number(at)?, at + 2);
        let minutes = self.is_one_of(at + 1, self.all.minutes).then_some((number, next));
        let hours = || {
            (
                number * 60 + i64::from(self.half(next).is_some()) * 30,
                self.half(next).unwrap_or(next),
            )
        };
        minutes.or_else(|| self.is_one_of(at + 1, self.all.hours).then(hours))
    }

    /// The place after "and a half".
    fn half(&self, at: usize) -> Option<usize> {
        let at = self.is_one_of(at, &["and", "et"]).then_some(at + 1)?;
        let at = at + usize::from(self.is_one_of(at, self.all.one));
        self.is_one_of(at, self.all.half).then_some(at + 1)
    }

    fn number(&self, at: usize) -> Option<i64> {
        let named = self.all.numbers.iter().position(|name| *name == self.word(at));
        let one = self.is_one_of(at, self.all.one).then_some(1);
        let digits = || self.word(at).parse().ok().filter(|number| (1..=WHOLE).contains(number));
        named.map(|at| at as i64 + 1).or(one).or_else(digits)
    }

    fn wish(&self, found: &Found) -> Option<Wish> {
        let title = self.title(found)?;
        if let Some(from) = found.from {
            return Some(Wish::Event {
                title,
                when: self.when(found, from),
            });
        }
        let Some(long) = found.long else {
            let day = found.day.or_else(|| found.due.map(|due| due.plus(-1).day))?;
            return Some(Wish::Event {
                title,
                when: When::days(day, day),
            });
        };
        let end = found.day.map(|day| start(day.plus(1)));
        Some(Wish::Task {
            title,
            long,
            from: found.day.map_or(self.now, start).max(self.now),
            due: found.due.or(end),
        })
    }

    /// What has a time and no day is today, or tomorrow when that time is over.
    fn when(&self, found: &Found, from: i64) -> When {
        let is_over = from <= i64::from(self.now.minute);
        let day = found.day.unwrap_or_else(|| self.now.day.plus(i64::from(is_over)));
        let long = found
            .to
            .map_or(found.long.unwrap_or(USUAL), |to| (to - from).rem_euclid(WHOLE));
        When::times(start(day).plus(from), start(day).plus(from + long))
    }

    /// The words that are left, without those that only join, and with a capital.
    fn title(&self, found: &Found) -> Option<String> {
        // "Team for", when what follows was a length, and "Taxes by" while the day is not typed yet.
        let last = found.title.iter().rposition(|at| !self.is_loose(*at))?;
        let is_join = |at: &&usize| self.is_one_of(**at, self.all.join) && found.from.is_none();
        let kept = found.title[..=last].iter().skip_while(is_join);
        let text = kept.map(|at| self.words[*at]).collect::<Vec<_>>().join(" ");
        let mut signs = text.chars();
        let first = signs.next().map(char::to_uppercase);
        first.map(|first| first.chain(signs).collect())
    }

    /// Whether this word needs another one after it.
    fn is_loose(&self, at: usize) -> bool {
        let all = [
            self.all.join,
            self.all.at,
            self.all.on,
            self.all.from,
            self.all.before,
            self.all.by,
        ];
        all.iter().any(|words| self.is_one_of(at, words))
    }
}

fn start(day: Day) -> Moment {
    Moment { day, minute: 0 }
}
