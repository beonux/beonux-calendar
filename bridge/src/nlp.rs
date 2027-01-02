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
        let trimmed =
            raw.trim_matches(|ch: char| matches!(ch, '(' | ')' | '[' | ']' | '<' | '>' | ',' | ';' | '.' | '"' | '\''));
        let lower = trimmed.to_ascii_lowercase();
        let url = if lower.starts_with("https://") || lower.starts_with("http://") {
            trimmed.to_owned()
        } else if lower.starts_with("meet.google.com/")
            || lower.starts_with("meet.jit.si/")
            || lower.starts_with("facetime.apple.com/")
        {
            format!("https://{trimmed}")
        } else {
            continue;
        };
        if let Some(provider) = classify_provider(&url.to_ascii_lowercase()) {
            return Some(MeetingLink { provider, url });
        }
    }
    None
}

fn classify_provider(lower_url: &str) -> Option<&'static str> {
    let host = lower_url
        .strip_prefix("https://")
        .or_else(|| lower_url.strip_prefix("http://"))?
        .split('/')
        .next()?;
    if host == "zoom.us" || host.ends_with(".zoom.us") {
        Some("Zoom")
    } else if host == "meet.google.com" {
        Some("Google Meet")
    } else if host == "teams.microsoft.com" || host == "teams.live.com" {
        Some("Microsoft Teams")
    } else if host == "webex.com" || host.ends_with(".webex.com") {
        Some("Webex")
    } else if host == "facetime.apple.com" {
        Some("FaceTime")
    } else if host == "meet.jit.si" {
        Some("Jitsi")
    } else {
        None
    }
}

/// Parse a natural-language phrase such as `"Lunch with Sarah next Friday at 12:30 for 1h"`.
#[must_use]
pub fn parse_natural_event(input: &str, reference_day: Day, reference_minute: u16) -> NaturalDraft {
    let tokens: Vec<&str> = input.split_whitespace().collect();
    let mut consumed = vec![false; tokens.len()];
    let mut chosen_day = reference_day;
    let mut start_minute: Option<u16> = None;
    let mut end_minute_explicit: Option<u16> = None;
    let mut duration_minutes: i64 = 60;
    let mut all_day = false;
    let mut colour = String::new();
    let mut place = String::new();

    let mut idx = 0;
    while idx < tokens.len() {
        let lower = clean_token(tokens[idx]);
        let next_lower = tokens.get(idx + 1).map(|t| clean_token(t));

        // Colour tag: #blue, #green, #amber, #red, #purple
        if let Some(tag) = tokens[idx].strip_prefix('#') {
            let candidate = tag.to_ascii_lowercase();
            if matches!(candidate.as_str(), "blue" | "green" | "amber" | "red" | "purple") {
                colour = candidate;
                consumed[idx] = true;
                idx += 1;
                continue;
            }
        }

        // Place tag: @Location
        if let Some(loc) = tokens[idx].strip_prefix('@') {
            if !loc.is_empty() {
                place = loc.replace('_', " ");
                consumed[idx] = true;
                idx += 1;
                continue;
            }
        }

        // All-day marker: "all day", "all-day", "whole day"
        if lower == "all-day" {
            all_day = true;
            consumed[idx] = true;
            idx += 1;
            continue;
        }
        if (lower == "all" || lower == "whole") && next_lower.as_deref() == Some("day") {
            all_day = true;
            consumed[idx] = true;
            consumed[idx + 1] = true;
            idx += 2;
            continue;
        }

        // Explicit ISO date: YYYY-MM-DD (optionally preceded by "on")
        if let Some(parsed) = parse_date(&lower) {
            chosen_day = parsed;
            consumed[idx] = true;
            if idx > 0 && clean_token(tokens[idx - 1]) == "on" {
                consumed[idx - 1] = true;
            }
            idx += 1;
            continue;
        }

        // Relative day: today / tomorrow / demain
        if lower == "today" || lower == "aujourd'hui" {
            chosen_day = reference_day;
            consumed[idx] = true;
            idx += 1;
            continue;
        }
        if lower == "tomorrow" || lower == "demain" {
            chosen_day = reference_day.plus(1);
            consumed[idx] = true;
            idx += 1;
            continue;
        }

        // "in N days"
        if lower == "in" && idx + 2 < tokens.len() {
            if let Ok(days) = tokens[idx + 1].parse::<i64>() {
                let unit = clean_token(tokens[idx + 2]);
                if unit == "day" || unit == "days" {
                    chosen_day = reference_day.plus(days);
                    consumed[idx] = true;
                    consumed[idx + 1] = true;
                    consumed[idx + 2] = true;
                    idx += 3;
                    continue;
                }
            }
        }

        // "next <weekday>" or "<weekday>"
        if lower == "next" {
            if let Some(target_wd) = next_lower.as_deref().and_then(parse_weekday) {
                chosen_day = advance_to_weekday(reference_day, target_wd, true);
                consumed[idx] = true;
                consumed[idx + 1] = true;
                idx += 2;
                continue;
            }
        }
        if let Some(target_wd) = parse_weekday(&lower) {
            chosen_day = advance_to_weekday(reference_day, target_wd, false);
            consumed[idx] = true;
            if idx > 0 && clean_token(tokens[idx - 1]) == "on" {
                consumed[idx - 1] = true;
            }
            idx += 1;
            continue;
        }

        // Duration: "for 1h", "for 30m", "for 1h30m", "for 2 hours", "for 45 min"
        if lower == "for" && idx + 1 < tokens.len() {
            if let Some((mins, used)) = parse_duration(&tokens[idx + 1..]) {
                duration_minutes = mins;
                consumed[idx] = true;
                for offset in 1..=used {
                    consumed[idx + offset] = true;
                }
                idx += 1 + used;
                continue;
            }
        }

        // Time range: "9am-10:30am" or "14:00-15:30"
        if let Some((from_m, to_m)) = parse_time_range(tokens[idx]) {
            start_minute = Some(from_m);
            end_minute_explicit = Some(to_m);
            consumed[idx] = true;
            if idx > 0 && clean_token(tokens[idx - 1]) == "at" {
                consumed[idx - 1] = true;
            }
            idx += 1;
            continue;
        }

        // "at <time>" or standalone time token containing ':' / 'am' / 'pm' / 'h'
        if lower == "at" && idx + 1 < tokens.len() {
            let two_part = if idx + 2 < tokens.len() && matches!(clean_token(tokens[idx + 2]).as_str(), "am" | "pm") {
                Some(format!("{} {}", tokens[idx + 1], tokens[idx + 2]))
            } else {
                None
            };
            if let Some(combined) = two_part {
                if let Some(minute) = parse_minute(&combined) {
                    start_minute = Some(minute);
                    consumed[idx] = true;
                    consumed[idx + 1] = true;
                    consumed[idx + 2] = true;
                    idx += 3;
                    continue;
                }
            }
            if let Some(minute) = parse_minute(tokens[idx + 1]) {
                start_minute = Some(minute);
                consumed[idx] = true;
                consumed[idx + 1] = true;
                idx += 2;
                continue;
            }
        }

        if looks_like_standalone_time(tokens[idx]) {
            if let Some(minute) = parse_minute(tokens[idx]) {
                start_minute = Some(minute);
                consumed[idx] = true;
                idx += 1;
                continue;
            }
        }

        idx += 1;
    }

    let title_words: Vec<&str> = tokens
        .iter()
        .enumerate()
        .filter(|(i, _)| !consumed[*i])
        .map(|(_, &word)| word)
        .collect();
    let title = title_words.join(" ").trim().to_owned();

    let default_hour = ((reference_minute / 60) + 1).min(22);
    let from_minute = start_minute.unwrap_or(default_hour * 60);
    let (to_day, to_minute) = if all_day {
        (chosen_day, 600_u16)
    } else if let Some(explicit_end) = end_minute_explicit {
        if explicit_end >= from_minute {
            (chosen_day, explicit_end)
        } else {
            (chosen_day.plus(1), explicit_end)
        }
    } else {
        let total = chosen_day.number() * 1_440 + i64::from(from_minute) + duration_minutes.max(15);
        let end_day = Day::from_number(total.div_euclid(1_440));
        let end_min = total.rem_euclid(1_440) as u16;
        (end_day, end_min)
    };

    NaturalDraft {
        title,
        place,
        colour,
        all_day,
        from_day: chosen_day,
        from_minute,
        to_day,
        to_minute,
    }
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

fn clean_token(token: &str) -> String {
    token
        .trim_matches(|ch: char| matches!(ch, ',' | ';' | '.' | '!' | '?'))
        .to_ascii_lowercase()
}

fn parse_weekday(word: &str) -> Option<u32> {
    match word {
        "mon" | "monday" | "lundi" => Some(0),
        "tue" | "tues" | "tuesday" | "mardi" => Some(1),
        "wed" | "wednesday" | "mercredi" => Some(2),
        "thu" | "thur" | "thurs" | "thursday" | "jeudi" => Some(3),
        "fri" | "friday" | "vendredi" => Some(4),
        "sat" | "saturday" | "samedi" => Some(5),
        "sun" | "sunday" | "dimanche" => Some(6),
        _ => None,
    }
}

fn advance_to_weekday(from: Day, target_weekday: u32, force_next_week: bool) -> Day {
    let current = from.weekday();
    let mut delta = (i64::from(target_weekday) - i64::from(current)).rem_euclid(7);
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
    // Compact form: "1h30m", "1h", "45m", "90min"
    if let Some(minutes) = parse_compact_duration(&first) {
        return Some((minutes, 1));
    }
    // Two-token form: "2 hours", "30 minutes", "45 mins"
    if let (Ok(amount), Some(unit_raw)) = (first.parse::<i64>(), slice.get(1)) {
        let unit = clean_token(unit_raw);
        if matches!(
            unit.as_str(),
            "h" | "hr" | "hrs" | "hour" | "hours" | "heure" | "heures"
        ) {
            return Some((amount.clamp(1, 24) * 60, 2));
        }
        if matches!(unit.as_str(), "m" | "min" | "mins" | "minute" | "minutes") {
            return Some((amount.clamp(5, 1_440), 2));
        }
    }
    None
}

fn parse_compact_duration(text: &str) -> Option<i64> {
    if let Some(pos) = text.find('h') {
        let hours: i64 = text[..pos].parse().ok()?;
        let rest = &text[pos + 1..];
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
    if let Some(num) = text
        .strip_suffix("mins")
        .or_else(|| text.strip_suffix("min"))
        .or_else(|| text.strip_suffix('m'))
    {
        let mins: i64 = num.parse().ok()?;
        return Some(mins.clamp(5, 1_440));
    }
    None
}

fn parse_time_range(token: &str) -> Option<(u16, u16)> {
    let (left, right) = token.split_once('-')?;
    if left.is_empty() || right.is_empty() {
        return None;
    }
    if !looks_like_standalone_time(left) && !looks_like_standalone_time(right) {
        return None;
    }
    let from = parse_minute(left)?;
    let to = parse_minute(right)?;
    Some((from, to))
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
