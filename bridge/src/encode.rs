// SPDX-License-Identifier: MIT OR Apache-2.0
//! JSON encoding of calendar snapshots, events, week lanes, and CLI listings.

use beonux_calendar_core::{Calendar, Day, Event, Lane, Moment, Shown, When, lanes};

use crate::json::quote;
use crate::nlp::extract_meeting_link;
use crate::repeat::repeat_choice;

/// Parameters describing the visible window state for a snapshot.
#[derive(Clone, Copy, Debug)]
pub struct ViewWindow<'a> {
    /// Selected day.
    pub chosen: Day,
    /// Today's local date.
    pub today: Day,
    /// First weekday of the locale (`0` = Monday .. `6` = Sunday).
    pub first_weekday: u32,
    /// Number of days visible in week view (`1`, `3`, or `7`).
    pub week_days: i64,
    /// Active view mode (`day`, `week`, `month`, `year`, or empty for all).
    pub mode: &'a str,
    /// Active search text (empty when not searching).
    pub query: &'a str,
}

/// Format a day as `YYYY-MM-DD`.
#[must_use]
pub fn format_date(day: Day) -> String {
    let date = day.date();
    format!("{:04}-{:02}-{:02}", date.year, date.month, date.day)
}

/// Format a moment as `YYYY-MM-DDTHH:MM`.
#[must_use]
pub fn format_moment(at: Moment) -> String {
    format!("{}T{:02}:{:02}", format_date(at.day), at.minute / 60, at.minute % 60)
}

/// Parse `YYYY-MM-DD` into a [`Day`].
#[must_use]
pub fn parse_date(text: &str) -> Option<Day> {
    let mut parts = text.splitn(3, '-').map(str::parse::<u32>);
    let year = i32::try_from(parts.next()?.ok()?).ok()?;
    let month = parts.next()?.ok()?;
    let day = parts.next()?.ok()?;
    Day::new(year, month, day)
}

/// Encode the CLI `list` JSON array, identical to the Linux binary.
#[must_use]
pub fn encode_cli_list(calendar: &Calendar, from: Day, to: Day) -> String {
    let items: Vec<String> = calendar.between(from, to).into_iter().map(encode_cli_entry).collect();
    format!("[{}]", items.join(","))
}

fn encode_cli_entry(shown: Shown<'_>) -> String {
    let (all_day, begin, end) = match shown.when {
        When::Days(first, last) => (true, format_date(first), format_date(last)),
        When::Times(from, to) => (false, format_moment(from), format_moment(to)),
    };
    let event = shown.event;
    format!(
        "{{\"id\":{},\"title\":{},\"place\":{},\"notes\":{},\"all_day\":{all_day},\"from\":\"{begin}\",\"to\":\"{end}\"}}",
        quote(&event.id),
        quote(&event.title),
        quote(&event.place),
        quote(&event.notes)
    )
}

/// Encode a complete UI snapshot for the macOS window.
#[must_use]
pub fn encode_snapshot(
    calendar: &Calendar,
    view: ViewWindow<'_>,
    can_undo: bool,
    can_redo: bool,
    damaged: bool,
    revision: &str,
) -> String {
    let all = view.mode.is_empty();
    let month = if all || view.mode == "month" {
        encode_month_page(calendar, view.chosen, view.first_weekday)
    } else {
        "[]".to_owned()
    };
    let week = if all || view.mode == "day" || view.mode == "week" {
        encode_week_page(calendar, view.chosen, view.first_weekday, view.week_days)
    } else {
        "[]".to_owned()
    };
    let year_busy = if view.mode == "year" {
        encode_year_busy(calendar, view.chosen)
    } else {
        "[]".to_owned()
    };
    let side = if view.query.trim().is_empty() {
        encode_day_list(calendar, view.chosen)
    } else {
        encode_search_list(calendar, view.query, view.today)
    };
    let today_events = encode_day_list(calendar, view.today);
    format!(
        "{{\"ok\":true,\"revision\":{},\"can_undo\":{can_undo},\"can_redo\":{can_redo},\
         \"damaged\":{damaged},\"month\":{month},\"week\":{week},\"year_busy\":{year_busy},\
         \"side\":{side},\"today_events\":{today_events}}}",
        quote(revision)
    )
}

/// Encode a single raw [`Event`] for the editor panel.
#[must_use]
pub fn encode_event(event: &Event) -> String {
    let (all_day, from_day, from_minute, to_day, to_minute) = match event.when {
        When::Days(first, last) => (true, first, 540_u16, last, 600_u16),
        When::Times(from, to) => (false, from.day, from.minute, to.day, to.minute),
    };
    let (choice, end_day) = repeat_choice(event);
    let end_json = end_day.map_or_else(|| "null".to_owned(), |day| day.number().to_string());
    let repeating = event.repeat.is_some();
    format!(
        "{{\"ok\":true,\"id\":{},\"title\":{},\"place\":{},\"notes\":{},\"colour\":{},\"all_day\":{all_day},\
         \"from_day\":{},\"from_minute\":{from_minute},\"to_day\":{},\"to_minute\":{to_minute},\
         \"repeat_choice\":{choice},\"repeat_end_day\":{end_json},\"repeating\":{repeating}}}",
        quote(&event.id),
        quote(&event.title),
        quote(&event.place),
        quote(&event.notes),
        quote(event.colour.name()),
        from_day.number(),
        to_day.number(),
    )
}

fn encode_month_page(calendar: &Calendar, chosen: Day, first_weekday: u32) -> String {
    let days = chosen.month_page(first_weekday);
    let events = calendar.between(days[0], days[41]);
    let cells: Vec<String> = days.iter().map(|&day| encode_month_cell(day, &events)).collect();
    format!("[{}]", cells.join(","))
}

fn encode_month_cell(day: Day, events: &[Shown<'_>]) -> String {
    let date = day.date();
    let items: Vec<String> = events
        .iter()
        .filter(|shown| touches_day(shown, day))
        .map(|shown| encode_occurrence(*shown, day))
        .collect();
    format!(
        "{{\"day\":{},\"year\":{},\"month\":{},\"date\":{},\"weekday\":{},\"events\":[{}]}}",
        day.number(),
        date.year,
        date.month,
        date.day,
        day.weekday(),
        items.join(",")
    )
}

fn encode_week_page(calendar: &Calendar, chosen: Day, first_weekday: u32, count: i64) -> String {
    let clamped = match count {
        1 => 1,
        3 => 3,
        _ => 7,
    };
    let start = if clamped == 7 {
        chosen.week_start(first_weekday)
    } else {
        chosen
    };
    let events = calendar.between(start, start.plus(clamped - 1));
    let columns: Vec<String> = (0..clamped)
        .map(|offset| encode_week_column(start.plus(offset), &events))
        .collect();
    format!("[{}]", columns.join(","))
}

fn encode_year_busy(calendar: &Calendar, chosen: Day) -> String {
    let year = chosen.date().year;
    let Some(jan_first) = Day::new(year, 1, 1) else {
        return "[]".to_owned();
    };
    let Some(dec_last) = Day::new(year, 12, 31) else {
        return "[]".to_owned();
    };
    let mut busy = Vec::new();
    for shown in calendar.between(jan_first, dec_last) {
        let (first, last) = shown.when.touches();
        let start = first.max(jan_first).number();
        let end = last.min(dec_last).number();
        busy.extend(start..=end);
    }
    busy.sort_unstable();
    busy.dedup();
    let encoded: Vec<String> = busy.into_iter().map(|day| day.to_string()).collect();
    format!("[{}]", encoded.join(","))
}

fn encode_week_column(day: Day, events: &[Shown<'_>]) -> String {
    let date = day.date();
    let day_events: Vec<Shown<'_>> = events.iter().copied().filter(|shown| touches_day(shown, day)).collect();
    let (whole, timed): (Vec<_>, Vec<_>) = day_events
        .into_iter()
        .partition(|shown| day_minutes(shown.when, day) == (0, 1_440));
    let whole_json: Vec<String> = whole.into_iter().map(|shown| encode_occurrence(shown, day)).collect();
    let spans: Vec<(i64, i64)> = timed
        .iter()
        .map(|shown| day_minutes(shown.when, day))
        .map(|(from, to)| (from, to.max(from + 30)))
        .collect();
    let computed = lanes(&spans);
    let timed_json: Vec<String> = timed
        .into_iter()
        .zip(spans.into_iter().zip(computed))
        .map(|(shown, ((from, to), lane))| encode_timed_block(shown, from, to, lane))
        .collect();
    format!(
        "{{\"day\":{},\"year\":{},\"month\":{},\"date\":{},\"weekday\":{},\"whole\":[{}],\"timed\":[{}]}}",
        day.number(),
        date.year,
        date.month,
        date.day,
        day.weekday(),
        whole_json.join(","),
        timed_json.join(",")
    )
}

fn encode_timed_block(shown: Shown<'_>, from: i64, to: i64, lane: Lane) -> String {
    let first = shown.when.touches().0;
    let meeting = encode_meeting_fields(&shown.event.place, &shown.event.notes);
    format!(
        "{{\"id\":{},\"title\":{},\"place\":{},\"colour\":{},\"occurrence_day\":{},\"from_minute\":{from},\"to_minute\":{to},\"lane\":{},\"lanes\":{}{meeting}}}",
        quote(&shown.event.id),
        quote(&shown.event.title),
        quote(&shown.event.place),
        quote(shown.event.colour.name()),
        first.number(),
        lane.at,
        lane.of
    )
}

fn encode_day_list(calendar: &Calendar, day: Day) -> String {
    let items: Vec<String> = calendar
        .between(day, day)
        .into_iter()
        .map(|shown| encode_occurrence(shown, day))
        .collect();
    format!("[{}]", items.join(","))
}

fn encode_search_list(calendar: &Calendar, query: &str, today: Day) -> String {
    let mut matches: Vec<(Day, &Event)> = calendar
        .search(query)
        .map(|event| (next_occurrence(event, today), event))
        .collect();
    matches.sort_by_key(|(day, _)| (*day < today, (day.number() - today.number()).abs()));
    let items: Vec<String> = matches
        .into_iter()
        .take(100)
        .map(|(day, event)| encode_search_hit(event, day))
        .collect();
    format!("[{}]", items.join(","))
}

fn encode_search_hit(event: &Event, day: Day) -> String {
    let date = day.date();
    let meeting = encode_meeting_fields(&event.place, &event.notes);
    format!(
        "{{\"id\":{},\"title\":{},\"place\":{},\"colour\":{},\"all_day\":true,\"occurrence_day\":{},\
         \"year\":{},\"month\":{},\"date\":{},\"from_minute\":null,\"to_minute\":null,\
         \"starts_on_day\":true,\"ends_on_day\":true{meeting}}}",
        quote(&event.id),
        quote(&event.title),
        quote(&event.place),
        quote(event.colour.name()),
        day.number(),
        date.year,
        date.month,
        date.day
    )
}

fn encode_occurrence(shown: Shown<'_>, on: Day) -> String {
    let (first, last) = shown.when.touches();
    let date = first.date();
    let (all_day, from_json, to_json) = match shown.when {
        When::Days(..) => (true, "null".to_owned(), "null".to_owned()),
        When::Times(from, to) => (false, from.minute.to_string(), to.minute.to_string()),
    };
    let meeting = encode_meeting_fields(&shown.event.place, &shown.event.notes);
    format!(
        "{{\"id\":{},\"title\":{},\"place\":{},\"colour\":{},\"all_day\":{all_day},\"occurrence_day\":{},\
         \"year\":{},\"month\":{},\"date\":{},\"from_minute\":{from_json},\"to_minute\":{to_json},\
         \"starts_on_day\":{},\"ends_on_day\":{}{meeting}}}",
        quote(&shown.event.id),
        quote(&shown.event.title),
        quote(&shown.event.place),
        quote(shown.event.colour.name()),
        first.number(),
        date.year,
        date.month,
        date.day,
        first == on,
        last == on
    )
}

fn encode_meeting_fields(place: &str, notes: &str) -> String {
    match extract_meeting_link(place, notes) {
        Some(link) => format!(
            ",\"meeting_url\":{},\"meeting_provider\":{}",
            quote(&link.url),
            quote(link.provider)
        ),
        None => String::new(),
    }
}

fn touches_day(shown: &Shown<'_>, day: Day) -> bool {
    let (first, last) = shown.when.touches();
    (first..=last).contains(&day)
}

fn day_minutes(when: When, day: Day) -> (i64, i64) {
    match when {
        When::Days(..) => (0, 1_440),
        When::Times(from, to) => {
            let start = day.number() * 1_440;
            ((from.minutes() - start).max(0), (to.minutes() - start).min(1_440))
        }
    }
}

fn next_occurrence(event: &Event, today: Day) -> Day {
    let first = |when: &When| when.touches().0;
    let coming = event.between(today, today.plus(3_660));
    let past = || event.between(event.when.touches().0, today).last().map(first);
    coming
        .first()
        .map(first)
        .or_else(past)
        .unwrap_or(event.when.touches().0)
}
