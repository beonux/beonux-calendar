//! Reads a calendar file, of this calendar or of another one.

use crate::calendar::Calendar;
use crate::day::{Day, Moment};
use crate::event::{Event, When};
use crate::lines::{Fault, Line, lines, plain};
use crate::repeat::{End, Every, MOST, Repeat};
use crate::write::WEEKDAYS;

/// The largest file in bytes, and the most events that are taken from one.
const LARGEST: usize = 32 << 20;
const EVENTS: usize = 50_000;
/// The most days on which one event may be left out.
const SKIPS: usize = 2_000;

/// Whose clock a moment of a file follows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone<'a> {
    /// The one of the whole world, UTC.
    World,
    /// The one of a place, such as `Europe/Paris`.
    Place(&'a str),
}

/// Turns a moment of a zone into the time on the wall here. Nothing when the zone is not known.
pub type Clock<'a> = &'a dyn Fn(Zone<'_>, Moment) -> Option<Moment>;

/// The calendar in a file.
///
/// # Errors
///
/// When it is no calendar file, or too large.
pub fn read(text: &str, clock: Clock<'_>) -> Result<Calendar, Fault> {
    if text.len() > LARGEST {
        return Err(Fault::TooLarge);
    }
    let all = lines(text.strip_prefix('\u{feff}').unwrap_or(text));
    if !all.first().is_some_and(|line| line.is("BEGIN", "VCALENDAR")) {
        return Err(Fault::Strange);
    }
    let mut calendar = Calendar::default();
    // Times that differ from the others of their event. Their event may come later in the file.
    let mut changed = Vec::new();
    let mut rest = all.as_slice();
    while let Some(at) = rest.iter().position(|line| line.is("BEGIN", "VEVENT")) {
        rest = &rest[at + 1..];
        let end = rest
            .iter()
            .position(|line| line.is("END", "VEVENT"))
            .unwrap_or(rest.len());
        let (event, instead) = Found::new(&rest[..end], clock).event(calendar.events.len());
        rest = &rest[end..];
        let Some(event) = event else { continue };
        if calendar.events.len() == EVENTS {
            return Err(Fault::TooLarge);
        }
        changed.extend(instead.map(|day| (event.id.clone(), day)));
        calendar.events.push(match instead {
            Some(day) => Event {
                id: format!("{}-{}", event.id, day.number()),
                repeat: None,
                ..event
            },
            None => event,
        });
    }
    let mut names: std::collections::HashMap<&str, Vec<Day>> = std::collections::HashMap::new();
    changed
        .iter()
        .for_each(|(id, day)| names.entry(id).or_default().push(*day));
    for event in &mut calendar.events {
        event
            .skipped
            .extend(names.get(event.id.as_str()).into_iter().flatten().take(SKIPS));
    }
    Ok(calendar)
}

/// What the lines of one event say.
struct Found<'a> {
    clock: Clock<'a>,
    event: Event,
    from: Option<Time>,
    to: Option<Time>,
    /// Minutes that it takes.
    long: Option<i64>,
    /// The day of the time that this one stands for.
    instead: Option<Day>,
    rule: Option<String>,
}

/// A day, or a minute of one.
#[derive(Clone, Copy)]
enum Time {
    Day(Day),
    Minute(Moment),
}

impl Time {
    fn day(self) -> Day {
        match self {
            Self::Day(day) => day,
            Self::Minute(moment) => moment.day,
        }
    }
}

impl<'a> Found<'a> {
    fn new(lines: &[Line], clock: Clock<'a>) -> Self {
        let empty = When::Days(Day::from_number(0), Day::from_number(0));
        let mut found = Self {
            clock,
            event: Event::new("", "", empty),
            from: None,
            to: None,
            long: None,
            instead: None,
            rule: None,
        };
        // Parts of an event, such as an alarm, have lines with the same names.
        let mut inside = 0_usize;
        for line in lines {
            inside += usize::from(line.name == "BEGIN");
            if inside > 0 || !found.take(line) {
                found.event.other.push(line.all.clone());
            }
            inside = inside.saturating_sub(usize::from(line.name == "END"));
        }
        found
    }

    /// Whether this line is one that the calendar knows.
    fn take(&mut self, line: &Line) -> bool {
        let text = || plain(&line.value);
        match line.name.as_str() {
            "UID" => self.event.id = text(),
            "SUMMARY" => self.event.title = text(),
            "LOCATION" => self.event.place = text(),
            "DESCRIPTION" => self.event.notes = text(),
            "COLOR" => self.event.colour = text(),
            "DTSTART" => self.from = self.time(line, &line.value),
            "DTEND" => self.to = self.time(line, &line.value),
            "DURATION" => self.long = duration(&line.value),
            "RECURRENCE-ID" => self.instead = self.time(line, &line.value).map(Time::day),
            "RRULE" => self.rule = Some(line.value.clone()),
            "EXDATE" => {
                let days = line
                    .value
                    .split(',')
                    .filter_map(|one| self.time(line, one))
                    .map(Time::day);
                let days: Vec<_> = days.take(SKIPS.saturating_sub(self.event.skipped.len())).collect();
                self.event.skipped.extend(days);
            }
            // The moment of writing is said anew each time.
            "DTSTAMP" => {}
            _ => return false,
        }
        true
    }

    /// A time as a line has it, on the wall of the person.
    fn time(&self, line: &Line, value: &str) -> Option<Time> {
        let value = value.trim();
        let (date, time) = value.split_at_checked(8)?;
        let number = |text: &str| {
            text.bytes()
                .all(|sign| sign.is_ascii_digit())
                .then(|| text.parse().ok())?
        };
        let part = |from: usize, to: usize| date.get(from..to).and_then(number);
        let day = Day::new(part(0, 4)? as i32, part(4, 6)?, part(6, 8)?)?;
        let Some(clock) = time.strip_prefix(['T', 't']) else {
            return time.is_empty().then_some(Time::Day(day));
        };
        let part = |from: usize, to: usize| clock.get(from..to).and_then(number);
        let (hour, minute) = (part(0, 2)?, part(2, 4)?);
        // No hour has more than 59 minutes, and no day has a minute with this number.
        let minute = if minute < 60 { hour * 60 + minute } else { 1_440 };
        let moment = Moment::new(day, minute as u16)?;
        let zone = match line.about("TZID") {
            _ if clock.ends_with(['Z', 'z']) => Some(Zone::World),
            place => place.map(Zone::Place),
        };
        // A time of an unknown zone stays as it is written.
        let here = zone.and_then(|zone| (self.clock)(zone, moment)).unwrap_or(moment);
        Some(Time::Minute(here))
    }

    /// The event, if it has a time, and the day that it stands for.
    fn event(self, number: usize) -> (Option<Event>, Option<Day>) {
        let mut event = self.event;
        let when = match (self.from, self.to) {
            (None, _) => return (None, None),
            (Some(Time::Day(first)), to) => {
                let after = to
                    .map(Time::day)
                    .or_else(|| self.long.map(|long| first.plus(long / 1_440)));
                When::days(first, after.map_or(first, |day| day.plus(-1)))
            }
            (Some(Time::Minute(from)), Some(Time::Minute(to))) => When::times(from, to),
            (Some(Time::Minute(from)), _) => When::times(from, from.plus(self.long.unwrap_or(0))),
        };
        event.when = when;
        if event.id.is_empty() {
            event.id = format!("without-name-{number}");
        }
        let rule = self.rule.map(|text| (rule(&text, when.touches().0, self.clock), text));
        match rule {
            Some((Some(repeat), _)) => event.repeat = Some(repeat),
            // Kept in the file, so that nothing is lost. Here it is shown once.
            Some((None, text)) => event.other.push(format!("RRULE:{text}")),
            None => {}
        }
        (Some(event), self.instead)
    }
}

/// Minutes in a text such as `P1DT2H30M`. Seconds are left out.
fn duration(value: &str) -> Option<i64> {
    let mut all = 0_i64;
    let mut number = String::new();
    for sign in value.trim().trim_start_matches('+').strip_prefix('P')?.chars() {
        let minutes = match sign {
            '0'..='9' => {
                number.push(sign);
                continue;
            }
            'T' => continue,
            'W' => 10_080,
            'D' => 1_440,
            'H' => 60,
            'M' => 1,
            'S' => 0,
            _ => return None,
        };
        let count: i64 = number.parse().ok()?;
        all = all.checked_add(count.checked_mul(minutes)?)?;
        number.clear();
    }
    Some(all)
}

/// What a rule says, or nothing when this calendar cannot show it.
fn rule(text: &str, first: Day, clock: Clock<'_>) -> Option<Repeat> {
    let upper = text.trim().to_ascii_uppercase();
    let mut parts = std::collections::HashMap::new();
    for part in upper.split(';').filter(|part| !part.is_empty()) {
        let (name, value) = part.split_once('=')?;
        parts.insert(name, value);
    }
    let mut take = |name: &str| parts.remove(name);
    let step = take("INTERVAL").map_or(Some(1), |text| text.parse().ok())?;
    let days = take("BYDAY");
    let end = match (take("COUNT"), take("UNTIL")) {
        (None, None) => End::Never,
        (Some(count), None) => End::After(count.parse().ok().filter(|count| (1..=MOST).contains(count))?),
        (None, Some(last)) => End::With(last_day(last, clock)?),
        _ => return None,
    };
    let (often, week) = (take("FREQ")?, take("WKST").unwrap_or("MO"));
    let date = first.date();
    let is_same = |value: Option<&str>, wanted: u32| value.is_none_or(|value| value.parse() == Ok(wanted));
    let same_date = is_same(take("BYMONTHDAY"), date.day);
    let same_month = is_same(take("BYMONTH"), date.month);
    let every = match (often, days) {
        ("DAILY", None) => Every::Day,
        ("WEEKLY", None) => Every::Week(1 << first.weekday()),
        ("WEEKLY", Some(days)) if step == 1 || week == "MO" => Every::Week(weekdays(days, first)?),
        ("MONTHLY", None) => Every::Month,
        ("MONTHLY", Some(day)) => place(day, first)?,
        ("YEARLY", None) => Every::Year,
        _ => return None,
    };
    let is_whole = same_date && (same_month && every == Every::Year || !upper.contains("BYMONTH="));
    let known = parts.is_empty() && is_whole && (1..=1_000).contains(&step);
    known.then_some(Repeat { every, step, end })
}

/// The last day of a rule. One in UTC can be another day here.
fn last_day(value: &str, clock: Clock<'_>) -> Option<Day> {
    let line = Line {
        name: String::new(),
        about: Vec::new(),
        value: String::new(),
        all: String::new(),
    };
    Found::new(&[], clock).time(&line, value).map(Time::day)
}

/// Weekdays such as `MO,WE`, with the one of the first day among them.
fn weekdays(days: &str, first: Day) -> Option<u8> {
    let mut all = 0;
    for day in days.split(',') {
        all |= 1 << WEEKDAYS.iter().position(|known| *known == day)?;
    }
    (all >> first.weekday() & 1 == 1).then_some(all)
}

/// `2TU` is the second Tuesday, when the first day is one, and `-1TU` the last.
fn place(day: &str, first: Day) -> Option<Every> {
    let number = day.strip_suffix(WEEKDAYS[first.weekday() as usize])?;
    let is_last = first.plus(7).month_start() != first.month_start();
    match number.parse::<i32>().ok()? {
        -1 if is_last => Some(Every::LastPlace),
        place if place == (first.date().day as i32 - 1) / 7 + 1 => Some(Every::Place),
        _ => None,
    }
}
