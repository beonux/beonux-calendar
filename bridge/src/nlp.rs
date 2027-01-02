// SPDX-License-Identifier: MIT OR Apache-2.0
//! Zero-dependency natural-language event parser and video-call link detector.

use beonux_calendar_core::Day;

use crate::encode::parse_date;
use crate::json::quote;
use crate::repeat::parse_minute;

/// Detected video-conferencing link attached to an event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MeetingLink {
    /// Human-readable provider name (`Zoom`, `Google Meet`, `Microsoft Teams`, `Webex`, `FaceTime`, `Jitsi`).
    pub provider: &'static str,
    /// Clean join URL.
    pub url: String,
}

/// Structured draft extracted from a natural-language quick-entry string.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NaturalDraft {
    /// Cleaned event title.
    pub title: String,
    /// Optional extracted place (from `@Place`).
    pub place: String,
    /// Optional colour tag (`#blue`, `#green`, `#amber`, `#red`, `#purple`).
    pub colour: String,
    /// True when the phrase specifies an all-day event.
    pub all_day: bool,
    /// Start day.
    pub from_day: Day,
    /// Start minute since midnight (`0..1440`).
    pub from_minute: u16,
    /// End day.
    pub to_day: Day,
    /// End minute since midnight (`0..1440`).
    pub to_minute: u16,
}

/// Extract the first recognised video-call link from an event's place or notes.
#[must_use]
pub fn extract_meeting_link(place: &str, notes: &str) -> Option<MeetingLink> {
    find_link_in(place).or_else(|| find_link_in(notes))
}

fn find_link_in(text: &str) -> Option<MeetingLink> {
    for raw in text.split_whitespace() {
        let trimmed = raw.trim_matches(|ch: char| "()[]<>,;.\"'".contains(ch));
        let Some(url) = normalize_url(trimmed) else {
            continue;
        };
        if let Some(provider) = classify_provider(&url.to_ascii_lowercase()) {
            return Some(MeetingLink { provider, url });
        }
    }
    None
}

fn normalize_url(trimmed: &str) -> Option<String> {
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("https://") || lower.starts_with("http://") {
        return Some(trimmed.to_owned());
    }
    const BARE_PREFIXES: [&str; 3] = ["meet.google.com/", "meet.jit.si/", "facetime.apple.com/"];
    BARE_PREFIXES
        .iter()
        .any(|prefix| lower.starts_with(prefix))
        .then(|| format!("https://{trimmed}"))
}

fn classify_provider(lower_url: &str) -> Option<&'static str> {
    let host = lower_url
        .strip_prefix("https://")
        .or_else(|| lower_url.strip_prefix("http://"))?
        .split('/')
        .next()?;
    const EXACT: [(&str, &str); 4] = [
        ("meet.google.com", "Google Meet"),
        ("teams.microsoft.com", "Microsoft Teams"),
        ("teams.live.com", "Microsoft Teams"),
        ("facetime.apple.com", "FaceTime"),
    ];
    if let Some(&(_, provider)) = EXACT.iter().find(|&&(domain, _)| host == domain) {
        return Some(provider);
    }
    const SUFFIX: [(&str, &str); 3] = [("zoom.us", "Zoom"), ("webex.com", "Webex"), ("meet.jit.si", "Jitsi")];
    SUFFIX
        .iter()
        .find(|&&(domain, _)| host == domain || host.ends_with(&format!(".{domain}")))
        .map(|&(_, provider)| provider)
}

/// Parse a natural-language phrase such as `"Lunch with Sarah next Friday at 12:30 for 1h"`.
#[must_use]
pub fn parse_natural_event(input: &str, reference_day: Day, reference_minute: u16) -> NaturalDraft {
    let tokens: Vec<&str> = input.split_whitespace().collect();
    let mut state = ParseState::new(tokens.len(), reference_day);
    let mut idx = 0;
    while idx < tokens.len() {
        let step = state
            .try_tag(&tokens, idx)
            .or_else(|| state.try_day(&tokens, idx))
            .or_else(|| state.try_time(&tokens, idx))
            .unwrap_or(1);
        idx += step;
    }
    state.finish(&tokens, reference_minute)
}

/// Encode a [`NaturalDraft`] as a JSON response object.
#[must_use]
pub fn encode_natural_draft(draft: &NaturalDraft) -> String {
    format!(
        "{{\"ok\":true,\"title\":{},\"place\":{},\"colour\":{},\"all_day\":{},\
         \"from_day\":{},\"from_minute\":{},\"to_day\":{},\"to_minute\":{}}}",
        quote(&draft.title),
        quote(&draft.place),
        quote(&draft.colour),
        draft.all_day,
        draft.from_day.number(),
        draft.from_minute,
        draft.to_day.number(),
        draft.to_minute
    )
}

struct ParseState {
    consumed: Vec<bool>,
    reference_day: Day,
    chosen_day: Day,
    start_minute: Option<u16>,
    end_minute: Option<u16>,
    duration_minutes: i64,
    all_day: bool,
    colour: String,
    place: String,
}

impl ParseState {
    fn new(len: usize, reference_day: Day) -> Self {
        Self {
            consumed: vec![false; len],
            reference_day,
            chosen_day: reference_day,
            start_minute: None,
            end_minute: None,
            duration_minutes: 60,
            all_day: false,
            colour: String::new(),
            place: String::new(),
        }
    }

    fn mark(&mut self, start: usize, count: usize) -> Option<usize> {
        for slot in &mut self.consumed[start..start + count] {
            *slot = true;
        }
        Some(count)
    }

    fn try_tag(&mut self, tokens: &[&str], idx: usize) -> Option<usize> {
        const COLOURS: [&str; 8] = ["indigo", "blue", "teal", "green", "yellow", "orange", "amber", "red"];
        if let Some(tag) = tokens[idx].strip_prefix('#') {
            let lower = tag.to_ascii_lowercase();
            if COLOURS.contains(&lower.as_str()) || lower == "purple" || lower == "pink" {
                self.colour = lower;
                return self.mark(idx, 1);
            }
        }
        if let Some(loc) = tokens[idx].strip_prefix('@').filter(|s| !s.is_empty()) {
            self.place = loc.replace('_', " ");
            return self.mark(idx, 1);
        }
        self.try_all_day(tokens, idx)
    }

    fn try_all_day(&mut self, tokens: &[&str], idx: usize) -> Option<usize> {
        let lower = clean_token(tokens[idx]);
        if lower == "all-day" {
            self.all_day = true;
            return self.mark(idx, 1);
        }
        let next = tokens.get(idx + 1).map(|t| clean_token(t));
        if matches!(lower.as_str(), "all" | "whole") && next.as_deref() == Some("day") {
            self.all_day = true;
            return self.mark(idx, 2);
        }
        None
    }

    fn try_day(&mut self, tokens: &[&str], idx: usize) -> Option<usize> {
        let lower = clean_token(tokens[idx]);
        if let Some(parsed) = parse_date(&lower) {
            self.chosen_day = parsed;
            self.consume_prefix(tokens, idx, "on");
            return self.mark(idx, 1);
        }
        if let Some(step) = self.try_relative_day(tokens, idx, &lower) {
            return Some(step);
        }
        self.try_weekday(tokens, idx, &lower)
    }

    fn try_relative_day(&mut self, tokens: &[&str], idx: usize, lower: &str) -> Option<usize> {
        if matches!(lower, "today" | "aujourd'hui") {
            self.chosen_day = self.reference_day;
            return self.mark(idx, 1);
        }
        if matches!(lower, "tomorrow" | "demain") {
            self.chosen_day = self.reference_day.plus(1);
            return self.mark(idx, 1);
        }
        if lower == "in" && idx + 2 < tokens.len() {
            let days = tokens[idx + 1].parse::<i64>().ok()?;
            let unit = clean_token(tokens[idx + 2]);
            if matches!(unit.as_str(), "day" | "days") {
                self.chosen_day = self.reference_day.plus(days);
                return self.mark(idx, 3);
            }
        }
        None
    }

    fn try_weekday(&mut self, tokens: &[&str], idx: usize, lower: &str) -> Option<usize> {
        if lower == "next" {
            let target = parse_weekday(&clean_token(tokens.get(idx + 1)?))?;
            self.chosen_day = advance_to_weekday(self.reference_day, target, true);
            return self.mark(idx, 2);
        }
        let target = parse_weekday(lower)?;
        self.chosen_day = advance_to_weekday(self.reference_day, target, false);
        self.consume_prefix(tokens, idx, "on");
        self.mark(idx, 1)
    }

    fn try_time(&mut self, tokens: &[&str], idx: usize) -> Option<usize> {
        let lower = clean_token(tokens[idx]);
        self.try_duration(tokens, idx, &lower)
            .or_else(|| self.try_range(tokens, idx))
            .or_else(|| self.try_clock_token(tokens, idx, &lower))
    }

    fn try_duration(&mut self, tokens: &[&str], idx: usize, lower: &str) -> Option<usize> {
        if lower != "for" || idx + 1 >= tokens.len() {
            return None;
        }
        let (mins, used) = parse_duration(&tokens[idx + 1..])?;
        self.duration_minutes = mins;
        self.mark(idx, 1 + used)
    }

    fn try_range(&mut self, tokens: &[&str], idx: usize) -> Option<usize> {
        let (from_m, to_m) = parse_time_range(tokens[idx])?;
        self.start_minute = Some(from_m);
        self.end_minute = Some(to_m);
        self.consume_prefix(tokens, idx, "at");
        self.mark(idx, 1)
    }

    fn try_clock_token(&mut self, tokens: &[&str], idx: usize, lower: &str) -> Option<usize> {
        if lower == "at" && idx + 1 < tokens.len() {
            if let Some((minute, used)) = parse_at_time(&tokens[idx + 1..]) {
                self.start_minute = Some(minute);
                return self.mark(idx, 1 + used);
            }
        }
        if looks_like_standalone_time(tokens[idx]) {
            let minute = parse_minute(tokens[idx])?;
            self.start_minute = Some(minute);
            return self.mark(idx, 1);
        }
        None
    }

    fn consume_prefix(&mut self, tokens: &[&str], idx: usize, word: &str) {
        if idx > 0 && clean_token(tokens[idx - 1]) == word {
            self.consumed[idx - 1] = true;
        }
    }

    fn finish(self, tokens: &[&str], reference_minute: u16) -> NaturalDraft {
        let title_words: Vec<&str> = tokens
            .iter()
            .enumerate()
            .filter(|(i, _)| !self.consumed[*i])
            .map(|(_, &word)| word)
            .collect();
        let default_hour = ((reference_minute / 60) + 1).min(22);
        let from_minute = self.start_minute.unwrap_or(default_hour * 60);
        let (to_day, to_minute) = resolve_end(
            self.chosen_day,
            from_minute,
            self.end_minute,
            self.duration_minutes,
            self.all_day,
        );
        NaturalDraft {
            title: title_words.join(" ").trim().to_owned(),
            place: self.place,
            colour: self.colour,
            all_day: self.all_day,
            from_day: self.chosen_day,
            from_minute,
            to_day,
            to_minute,
        }
    }
}

fn resolve_end(day: Day, from_minute: u16, end_minute: Option<u16>, duration: i64, all_day: bool) -> (Day, u16) {
    if all_day {
        return (day, 600);
    }
    if let Some(explicit) = end_minute {
        let end_day = if explicit >= from_minute { day } else { day.plus(1) };
        return (end_day, explicit);
    }
    let total = day.number() * 1_440 + i64::from(from_minute) + duration.max(15);
    (
        Day::from_number(total.div_euclid(1_440)),
        total.rem_euclid(1_440) as u16,
    )
}

fn parse_at_time(slice: &[&str]) -> Option<(u16, usize)> {
    if slice.len() >= 2 && matches!(clean_token(slice[1]).as_str(), "am" | "pm") {
        let combined = format!("{} {}", slice[0], slice[1]);
        if let Some(minute) = parse_minute(&combined) {
            return Some((minute, 2));
        }
    }
    parse_minute(slice[0]).map(|minute| (minute, 1))
}

fn clean_token(token: &str) -> String {
    token.trim_matches(|ch: char| ",;.!?".contains(ch)).to_ascii_lowercase()
}

fn parse_weekday(word: &str) -> Option<u32> {
    const TABLE: [(&str, u32); 25] = [
        ("mon", 0),
        ("monday", 0),
        ("lundi", 0),
        ("tue", 1),
        ("tues", 1),
        ("tuesday", 1),
        ("mardi", 1),
        ("wed", 2),
        ("wednesday", 2),
        ("mercredi", 2),
        ("thu", 3),
        ("thur", 3),
        ("thurs", 3),
        ("thursday", 3),
        ("jeudi", 3),
        ("fri", 4),
        ("friday", 4),
        ("vendredi", 4),
        ("sat", 5),
        ("saturday", 5),
        ("samedi", 5),
        ("sun", 6),
        ("sunday", 6),
        ("dimanche", 6),
        ("dim", 6),
    ];
    TABLE.iter().find(|&&(key, _)| key == word).map(|&(_, day)| day)
}

fn advance_to_weekday(from: Day, target_weekday: u32, force_next_week: bool) -> Day {
    let mut delta = (i64::from(target_weekday) - i64::from(from.weekday())).rem_euclid(7);
    if delta == 0 {
        delta = 7;
    }
    if force_next_week && delta < 7 {
        delta += 7;
    }
    from.plus(delta)
}

fn parse_duration(slice: &[&str]) -> Option<(i64, usize)> {
    let first = clean_token(slice.first()?);
    if let Some(minutes) = parse_compact_duration(&first) {
        return Some((minutes, 1));
    }
    let amount = first.parse::<i64>().ok()?;
    let unit = clean_token(slice.get(1)?);
    if matches!(
        unit.as_str(),
        "h" | "hr" | "hrs" | "hour" | "hours" | "heure" | "heures"
    ) {
        return Some((amount.clamp(1, 24) * 60, 2));
    }
    if matches!(unit.as_str(), "m" | "min" | "mins" | "minute" | "minutes") {
        return Some((amount.clamp(5, 1_440), 2));
    }
    None
}

fn parse_compact_duration(text: &str) -> Option<i64> {
    if let Some((h, rest)) = text.split_once('h') {
        let hours: i64 = h.parse().ok()?;
        let extra = if rest.is_empty() {
            0
        } else {
            let trimmed = rest
                .strip_suffix("min")
                .or_else(|| rest.strip_suffix('m'))
                .unwrap_or(rest);
            trimmed.parse::<i64>().ok()?
        };
        return Some((hours * 60 + extra).clamp(15, 1_440));
    }
    let num = text
        .strip_suffix("mins")
        .or_else(|| text.strip_suffix("min"))
        .or_else(|| text.strip_suffix('m'))?;
    Some(num.parse::<i64>().ok()?.clamp(5, 1_440))
}

fn parse_time_range(token: &str) -> Option<(u16, u16)> {
    let (left, right) = token.split_once('-')?;
    if !looks_like_standalone_time(left) && !looks_like_standalone_time(right) {
        return None;
    }
    Some((parse_minute(left)?, parse_minute(right)?))
}

fn looks_like_standalone_time(token: &str) -> bool {
    let lower = clean_token(token);
    let has_digit = lower.chars().any(|ch| ch.is_ascii_digit());
    has_digit
        && (lower.contains(':')
            || lower.ends_with("am")
            || lower.ends_with("pm")
            || (lower.contains('h') && lower.chars().all(|ch| ch.is_ascii_digit() || ch == 'h')))
}
