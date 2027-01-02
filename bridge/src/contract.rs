// SPDX-License-Identifier: MIT OR Apache-2.0
//! App Contract v1 helpers: self-describing manifest, conflict checks, and untrusted-content quarantine.

use std::collections::BTreeMap;
use std::fs;

use beonux_calendar_core::{Calendar, Day, Event, Moment, When, Zone};

use crate::json::{Object, quote, text_field};
use crate::store::read_external;

/// Self-describing typed capability manifest for Beonux Launcher and AI Agents.
#[must_use]
pub fn manifest_json() -> String {
    "{\"ok\":true,\"app\":\"org.beonux.Calendar\",\"contract\":\"v1\",\"uri_scheme\":\"beonux-calendar\",\
     \"views\":[\"day\",\"week\",\"month\",\"year\"],\
     \"operations\":[\
       {\"op\":\"snapshot\",\"effect\":\"read\"},\
       {\"op\":\"event\",\"effect\":\"read\"},\
       {\"op\":\"audit\",\"effect\":\"read\"},\
       {\"op\":\"inspect_ics\",\"effect\":\"read\",\"untrusted_output\":true},\
       {\"op\":\"save\",\"effect\":\"mutate_local\",\"supports_dry_run\":true,\"supports_if_match\":true},\
       {\"op\":\"delete\",\"effect\":\"mutate_local\",\"supports_dry_run\":true,\"supports_if_match\":true},\
       {\"op\":\"import_ics\",\"effect\":\"mutate_local\",\"supports_dry_run\":true,\"supports_if_match\":true},\
       {\"op\":\"undo\",\"effect\":\"mutate_local\",\"supports_if_match\":true},\
       {\"op\":\"redo\",\"effect\":\"mutate_local\",\"supports_if_match\":true},\
       {\"op\":\"export_ics\",\"effect\":\"mutate_local\"},\
       {\"op\":\"lock\",\"effect\":\"stage\"},\
       {\"op\":\"save_view\",\"effect\":\"stage\"},\
       {\"op\":\"load_view\",\"effect\":\"read\"},\
       {\"op\":\"save_draft\",\"effect\":\"stage\"},\
       {\"op\":\"load_draft\",\"effect\":\"read\"}\
     ]}"
    .to_owned()
}

/// Find existing events that overlap a candidate event's first occurrence.
#[must_use]
pub fn encode_conflicts(calendar: &Calendar, candidate: &Event, ignore_id: Option<&str>) -> String {
    let (first, last) = candidate.when.touches();
    let mut found = Vec::new();
    for shown in calendar.between(first, last) {
        if ignore_id == Some(shown.event.id.as_str()) || shown.event.id == candidate.id {
            continue;
        }
        if spans_overlap(candidate.when, shown.when) {
            found.push(format!(
                "{{\"id\":{},\"title\":{}}}",
                quote(&shown.event.id),
                quote(&shown.event.title)
            ));
        }
    }
    format!("[{}]", found.join(","))
}

/// Encode quarantined, truncated previews of untrusted external `.ics` events.
#[must_use]
pub fn encode_untrusted_preview(calendar: &Calendar) -> String {
    let items: Vec<String> = calendar
        .events
        .iter()
        .take(25)
        .map(|event| {
            let safe_title: String = event.title.chars().take(120).collect();
            format!(
                "{{\"id\":{},\"title\":{},\"origin\":\"untrusted\"}}",
                quote(&event.id),
                quote(&safe_title)
            )
        })
        .collect();
    format!("[{}]", items.join(","))
}

fn spans_overlap(one: When, other: When) -> bool {
    match (one, other) {
        (When::Times(a_from, a_to), When::Times(b_from, b_to)) => {
            a_from.minutes() < b_to.minutes() && b_from.minutes() < a_to.minutes()
        }
        _ => {
            let (a_first, a_last) = one.touches();
            let (b_first, b_last) = other.touches();
            a_first <= b_last && b_first <= a_last
        }
    }
}

/// Build the lookup key for an external timezone moment (`"Zone|day|minute"`).
#[must_use]
pub fn zone_key(name: &str, moment: Moment) -> String {
    format!("{name}|{}|{}", moment.day.number(), moment.minute)
}

/// Load and parse an external `.ics` file using an optional newline-delimited timezone map.
#[must_use]
pub fn load_external_calendar(fields: &Object) -> Option<Calendar> {
    let path = text_field(fields, "path")?;
    let bytes = fs::read(path).ok()?;
    let map = parse_zone_map(text_field(fields, "zones").unwrap_or(""));
    let clock = |zone: Zone<'_>, moment: Moment| {
        let name = match zone {
            Zone::World => "UTC",
            Zone::Place(place) => place,
        };
        map.get(&zone_key(name, moment)).copied()
    };
    read_external(&bytes, &clock).ok()
}

/// Collect unique timezone keys needed to convert an external `.ics` file.
#[must_use]
pub fn zones_reply(fields: &Object) -> String {
    let Some(path) = text_field(fields, "path") else {
        return "{\"ok\":false,\"error\":\"missing path\"}".to_owned();
    };
    let Ok(bytes) = fs::read(path) else {
        return "{\"ok\":false,\"error\":\"read failed\"}".to_owned();
    };
    let needed = std::cell::RefCell::new(Vec::<String>::new());
    let collect = |zone: Zone<'_>, moment: Moment| {
        let name = match zone {
            Zone::World => "UTC",
            Zone::Place(place) => place,
        };
        needed.borrow_mut().push(quote(&zone_key(name, moment)));
        Some(moment)
    };
    if read_external(&bytes, &collect).is_err() {
        return "{\"ok\":false,\"error\":\"not a calendar\"}".to_owned();
    }
    let mut keys = needed.into_inner();
    keys.sort();
    keys.dedup();
    format!("{{\"ok\":true,\"keys\":[{}]}}", keys.join(","))
}

/// Inspect an external `.ics` file and return a quarantined preview.
#[must_use]
pub fn inspect_ics_reply(fields: &Object) -> String {
    let Some(calendar) = load_external_calendar(fields) else {
        return "{\"ok\":false,\"error\":\"not a calendar\"}".to_owned();
    };
    let preview = encode_untrusted_preview(&calendar);
    format!(
        "{{\"ok\":true,\"origin\":\"untrusted\",\"count\":{},\"preview\":{preview}}}",
        calendar.events.len()
    )
}

fn parse_zone_map(raw: &str) -> BTreeMap<String, Moment> {
    let mut map = BTreeMap::new();
    for entry in raw.split('\n').filter(|line| !line.is_empty()) {
        let Some((key, target)) = entry.split_once('=') else {
            continue;
        };
        let Some((day_text, minute_text)) = target.split_once(':') else {
            continue;
        };
        if let (Ok(day_number), Ok(minute)) = (day_text.parse::<i64>(), minute_text.parse::<u16>()) {
            if let Some(moment) = Moment::new(Day::from_number(day_number), minute) {
                map.insert(key.to_owned(), moment);
            }
        }
    }
    map
}
