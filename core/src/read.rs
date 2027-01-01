//! Reads a calendar file, of this calendar or of another one.

use std::collections::HashMap;

use crate::calendar::Calendar;
use crate::colour::Colour;
use crate::day::{Day, Moment};
use crate::event::{Event, Task, Was, When};
use crate::lines::{Fault, Line, each_line, plain};
use crate::repeat::{End, Every, MOST, Repeat};
use crate::write::WEEKDAYS;

/// The largest file in bytes.
pub const LARGEST: usize = 32 << 20;
/// The most events that a calendar may hold.
pub const EVENTS: usize = 50_000;
/// The most days on which one event may be left out, and the most across a whole file.
const SKIPS: usize = 2_000;
const ALL_SKIPS: usize = 50_000;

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
    let mut reader = Reader::new(clock);
    each_line(text.strip_prefix('\u{feff}').unwrap_or(text), |line| reader.take(line))?;
    reader.finish()
}

struct Reader<'a> {
    clock: Clock<'a>,
    calendar: Calendar,
    changed: Vec<(String, Day)>,
    current: Option<Found<'a>>,
    seen_first: bool,
    seen_event: bool,
}

impl<'a> Reader<'a> {
    fn new(clock: Clock<'a>) -> Self {
        Self {
            clock,
            calendar: Calendar::default(),
            changed: Vec::new(),
            current: None,
            seen_first: false,
            seen_event: false,
        }
    }

    fn take(&mut self, line: Line) -> Result<(), Fault> {
        if !self.seen_first {
            self.seen_first = true;
            return line.is("BEGIN", "VCALENDAR").then_some(()).ok_or(Fault::Strange);
        }
        if let Some(found) = self.current.as_mut() {
            if line.is("END", "VEVENT") {
                let done = self.current.take().expect("just checked");
                return self.push(done);
            }
            found.feed(&line);
        } else if line.is("BEGIN", "VEVENT") {
            self.seen_event = true;
            self.current = Some(Found::new(self.clock));
        } else if !self.seen_event && line.name == "X-BEONUX-LABEL" {
            let colour = line.about("COLOR").and_then(Colour::named);
            colour
                .iter()
                .for_each(|colour| self.calendar.call(*colour, &plain(&line.value)));
        }
        Ok(())
    }

    fn push(&mut self, found: Found<'a>) -> Result<(), Fault> {
        let (event, instead) = found.event(self.calendar.events.len());
        let Some(event) = event else { return Ok(()) };
        if self.calendar.events.len() == EVENTS {
            return Err(Fault::TooLarge);
        }
        self.changed.extend(instead.map(|day| (event.id.clone(), day)));
        self.calendar.events.push(match instead {
            Some(day) => Event {
                id: format!("{}-{}", event.id, day.number()),
                repeat: None,
                ..event
            },
            None => event,
        });
        Ok(())
    }

    fn finish(mut self) -> Result<Calendar, Fault> {
        if !self.seen_first {
            return Err(Fault::Strange);
        }
        if let Some(found) = self.current.take() {
            self.push(found)?;
        }
        leave_out(&mut self.calendar, &self.changed)?;
        Ok(self.calendar)
    }
}

/// Repeating events do not come back on the days for which the file has another time of them.
fn leave_out(calendar: &mut Calendar, changed: &[(String, Day)]) -> Result<(), Fault> {
    let mut names: HashMap<&str, Vec<Day>> = HashMap::new();
    for (id, day) in changed {
        let days = names.entry(id.as_str()).or_default();
        if days.len() < SKIPS && !days.contains(day) {
            days.push(*day);
        }
    }
    let mut total: usize = calendar.events.iter().map(|event| event.skipped.len()).sum();
    if total > ALL_SKIPS {
        return Err(Fault::TooLarge);
    }
    for event in calendar.events.iter_mut().filter(|event| event.repeat.is_some()) {
        if let Some(days) = names.get(event.id.as_str()) {
            skip_days(event, days, &mut total)?;
        }
    }
    Ok(())
}

fn skip_days(event: &mut Event, days: &[Day], total: &mut usize) -> Result<(), Fault> {
    for &day in days {
        if event.skipped.len() >= SKIPS || event.skipped.contains(&day) {
            continue;
        }
        *total += 1;
        if *total > ALL_SKIPS {
            return Err(Fault::TooLarge);
        }
        event.skipped.push(day);
    }
    Ok(())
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
    /// A colour line that this calendar does not know. Only the last `COLOR` line counts.
    colour: Option<String>,
    /// Nesting depth of subcomponents such as alarms.
    inside: usize,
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
    fn new(clock: Clock<'a>) -> Self {
        let empty = When::Days(Day::from_number(0), Day::from_number(0));
        Self {
            clock,
            event: Event::new("", "", empty),
            from: None,
            to: None,
            long: None,
            instead: None,
            rule: None,
            colour: None,
            inside: 0,
        }
    }

    fn feed(&mut self, line: &Line) {
        // Parts of an event, such as an alarm, have lines with the same names.
        self.inside += usize::from(line.name == "BEGIN");
        if self.inside > 0 || !self.take(line) {
            self.event.other.push(line.all.clone());
        }
        self.inside = self.inside.saturating_sub(usize::from(line.name == "END"));
    }

    /// Whether this line is one that the calendar knows.
    fn take(&mut self, line: &Line) -> bool {
        self.take_text(line) || self.take_time(line) || self.take_task(line) || self.take_colour(line)
    }

    /// Whether a plan may move it. A state that is not known stays in the file as it is.
    fn take_task(&mut self, line: &Line) -> bool {
        let is_done = match (line.name.as_str(), line.value.as_str()) {
            ("X-BEONUX-TASK", "OPEN") => false,
            ("X-BEONUX-TASK", "DONE") => true,
            _ => return false,
        };
        let minute = |name| match self.time(line, line.about(name)?)? {
            Time::Minute(minute) => Some(minute),
            Time::Day(_) => None,
        };
        let is_new = line.about("WAS") == Some("NEW");
        self.event.task = Some(Task {
            due: minute("DUE"),
            is_done,
            was: if is_new {
                Some(Was::New)
            } else {
                minute("WAS").map(Was::At)
            },
        });
        true
    }

    /// A colour that this calendar does not have stays in the file as it is.
    fn take_colour(&mut self, line: &Line) -> bool {
        if line.name != "COLOR" {
            return false;
        }
        let colour = Colour::named(&line.value);
        self.event.colour = colour.unwrap_or_default();
        self.colour = colour.is_none().then(|| line.all.clone());
        true
    }

    fn take_text(&mut self, line: &Line) -> bool {
        let text = match line.name.as_str() {
            "UID" => &mut self.event.id,
            "SUMMARY" => &mut self.event.title,
            "LOCATION" => &mut self.event.place,
            "DESCRIPTION" => &mut self.event.notes,
            _ => return false,
        };
        *text = plain(&line.value);
        true
    }

    fn take_time(&mut self, line: &Line) -> bool {
        match line.name.as_str() {
            "DTSTART" => self.from = self.time(line, &line.value),
            "DTEND" => self.to = self.time(line, &line.value),
            "DURATION" => self.long = duration(&line.value),
            "RECURRENCE-ID" => self.instead = self.time(line, &line.value).map(Time::day),
            "RRULE" => self.rule = Some(line.value.clone()),
            "EXDATE" => self.skip(line),
            // The moment of writing is said anew each time.
            "DTSTAMP" => {}
            _ => return false,
        }
        true
    }

    fn skip(&mut self, line: &Line) {
        let clock = self.clock;
        for one in line.value.split(',') {
            if self.event.skipped.len() >= SKIPS {
                break;
            }
            if let Some(day) = parse_time(clock, line, one)
                .map(Time::day)
                .filter(|day| !self.event.skipped.contains(day))
            {
                self.event.skipped.push(day);
            }
        }
    }

    /// A time as a line has it, on the wall of the person.
    fn time(&self, line: &Line, value: &str) -> Option<Time> {
        parse_time(self.clock, line, value)
    }

    /// When the event is, if the file says it.
    fn when(&self) -> Option<When> {
        let from = match self.from? {
            Time::Day(first) => {
                let after = self.to.map(Time::day);
                let after = after.or_else(|| self.long.map(|long| first.plus(long / 1_440)));
                return Some(When::days(first, after.map_or(first, |day| day.plus(-1))));
            }
            Time::Minute(from) => from,
        };
        Some(match self.to {
            Some(Time::Minute(to)) => When::times(from, to),
            _ => When::times(from, from.plus(self.long.unwrap_or(0))),
        })
    }

    /// The event, if it has a time, and the day that it stands for.
    fn event(self, number: usize) -> (Option<Event>, Option<Day>) {
        let Some(when) = self.when() else {
            return (None, None);
        };
        let mut event = self.event;
        event.when = when;
        if event.id.is_empty() {
            event.id = format!("without-name-{number}");
        }
        if let Some(text) = self.rule {
            event.repeat = rule(&text, when.touches().0, self.clock);
            // A strange one is kept in the file, so that nothing is lost. Here it is shown once.
            let strange = event.repeat.is_none().then(|| format!("RRULE:{text}"));
            event.other.extend(strange);
        }
        event.other.extend(self.colour);
        (Some(event), self.instead)
    }
}

/// A time as a line has it, on the wall of the person.
fn parse_time(clock: Clock<'_>, line: &Line, value: &str) -> Option<Time> {
    let (date, time) = value.trim().split_at_checked(8)?;
    let day = date_of(date)?;
    let Some(wall) = time.strip_prefix(['T', 't']) else {
        return time.is_empty().then_some(Time::Day(day));
    };
    let moment = Moment::new(day, minute_of(wall)?)?;
    let zone = if wall.ends_with(['Z', 'z']) {
        Some(Zone::World)
    } else {
        line.about("TZID").map(Zone::Place)
    };
    // A time of an unknown zone stays as it is written.
    let here = zone.and_then(|zone| clock(zone, moment)).unwrap_or(moment);
    Some(Time::Minute(here))
}

/// A number of digits only. A sign before them is none.
fn number(text: &str) -> Option<u32> {
    let is_plain = text.bytes().all(|sign| sign.is_ascii_digit());
    is_plain.then(|| text.parse().ok())?
}

/// The day in a text such as `20261230`.
fn date_of(text: &str) -> Option<Day> {
    let part = |from: usize, to: usize| text.get(from..to).and_then(number);
    Day::new(part(0, 4)? as i32, part(4, 6)?, part(6, 8)?)
}

/// The minute of the day in a text such as `143000`.
fn minute_of(text: &str) -> Option<u16> {
    let part = |from: usize, to: usize| text.get(from..to).and_then(number);
    let (hour, minute) = (part(0, 2)?, part(2, 4)?);
    // No hour has more than 59 minutes, and no day has a minute with this number.
    let minute = if minute < 60 { hour * 60 + minute } else { 1_440 };
    Some(minute as u16)
}

/// Minutes in each part of a length.
const LENGTHS: [(char, i64); 5] = [('W', 10_080), ('D', 1_440), ('H', 60), ('M', 1), ('S', 0)];

/// Minutes in a text such as `P1DT2H30M`. Seconds are left out.
fn duration(value: &str) -> Option<i64> {
    let mut all = 0_i64;
    let mut number = String::new();
    let parts = value.trim().trim_start_matches('+').strip_prefix('P')?;
    for sign in parts.chars().filter(|sign| *sign != 'T') {
        if sign.is_ascii_digit() {
            number.push(sign);
            continue;
        }
        let (_, minutes) = LENGTHS.iter().find(|(name, _)| *name == sign)?;
        let count: i64 = number.parse().ok()?;
        all = all.checked_add(count.checked_mul(*minutes)?)?;
        number.clear();
    }
    Some(all)
}

/// The parts of a rule by their names. What is taken out is understood, and nothing may be left.
struct Rule<'a>(HashMap<&'a str, &'a str>);

impl<'a> Rule<'a> {
    fn new(text: &'a str) -> Option<Self> {
        let parts = text.split(';').filter(|part| !part.is_empty());
        parts.map(|part| part.split_once('=')).collect::<Option<_>>().map(Self)
    }

    fn take(&mut self, name: &str) -> Option<&'a str> {
        self.0.remove(name)
    }

    /// Whether this part is this number, or is not there.
    fn is_same(&mut self, name: &str, wanted: u32) -> bool {
        self.take(name).is_none_or(|value| value.parse() == Ok(wanted))
    }

    fn step(&mut self) -> Option<u32> {
        let step = self.take("INTERVAL").map_or(Some(1), |text| text.parse().ok());
        step.filter(|step| (1..=1_000).contains(step))
    }

    fn end(&mut self, clock: Clock<'_>) -> Option<End> {
        match (self.take("COUNT"), self.take("UNTIL")) {
            (None, None) => Some(End::Never),
            (Some(count), None) => {
                let count = count.parse().ok().filter(|count| (1..=MOST).contains(count));
                count.map(End::After)
            }
            (None, Some(last)) => last_day(last, clock).map(End::With),
            _ => None,
        }
    }

    fn every(&mut self, first: Day) -> Option<Every> {
        let days = self.take("BYDAY");
        match self.take("FREQ")? {
            "DAILY" => days.is_none().then_some(Every::Day),
            "WEEKLY" => days
                .map_or(Some(1 << first.weekday()), |days| weekdays(days, first))
                .map(Every::Week),
            "MONTHLY" => days.map_or(Some(Every::Month), |day| place(day, first)),
            "YEARLY" => days.is_none().then_some(Every::Year),
            _ => None,
        }
    }
}

/// What a rule says, or nothing when this calendar cannot show it.
fn rule(text: &str, first: Day, clock: Clock<'_>) -> Option<Repeat> {
    let upper = text.trim().to_ascii_uppercase();
    let mut rule = Rule::new(&upper)?;
    let step = rule.step()?;
    let end = rule.end(clock)?;
    let every = rule.every(first)?;
    // Here a week begins on Monday. With another first day, each second week has other days.
    let is_monday = rule.take("WKST").is_none_or(|day| day == "MO");
    if !is_monday && step > 1 && matches!(every, Every::Week(days) if days.count_ones() > 1) {
        return None;
    }
    is_same_date(&mut rule, every, first).then_some(Repeat { every, step, end })
}

/// Whether the rule says the date of the first day, or none, and nothing more.
fn is_same_date(rule: &mut Rule<'_>, every: Every, first: Day) -> bool {
    let date = first.date();
    let is_month = every != Every::Year || rule.is_same("BYMONTH", date.month);
    is_month && rule.is_same("BYMONTHDAY", date.day) && rule.0.is_empty()
}

/// The last day of a rule. One in UTC can be another day here.
fn last_day(value: &str, clock: Clock<'_>) -> Option<Day> {
    let line = Line {
        name: String::new(),
        about: Vec::new(),
        value: String::new(),
        all: String::new(),
    };
    Found::new(clock).time(&line, value).map(Time::day)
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
