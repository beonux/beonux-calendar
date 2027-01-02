//! Days, times and lengths that are one word.

use crate::day::Day;

/// A day such as 2027-01-12.
pub(super) fn iso(word: &str) -> Option<Day> {
    let parts: Option<Vec<u32>> = word.splitn(3, '-').map(|part| part.parse().ok()).collect();
    let [year, month, day] = parts?.try_into().ok()?;
    Day::new(year as i32, month, day)
}

/// A time such as "13:00", "13h30", "1pm", "1:30pm", and "13" where a time is expected.
pub(super) fn clock(word: &str, is_sure: bool) -> Option<i64> {
    let half = |name, more| word.strip_suffix(name).map(|rest| (rest, more));
    if let Some((rest, more)) = half("am", 0).or_else(|| half("pm", 720)) {
        return of_twelve(rest).map(|minute| minute + more);
    }
    let is_alone = word.bytes().all(|sign| sign.is_ascii_digit());
    (is_sure || !is_alone).then_some(word).and_then(hour_and_minute)
}

/// The minutes of a clock that goes round twice a day. It begins with twelve.
pub(super) fn of_twelve(word: &str) -> Option<i64> {
    let minute = hour_and_minute(word).filter(|minute| (60..780).contains(minute));
    minute.map(|minute| minute % 720)
}

fn hour_and_minute(word: &str) -> Option<i64> {
    let (hour, minute) = word.split_once([':', 'h']).unwrap_or((word, "00"));
    let minute = if word.ends_with('h') { "00" } else { minute };
    let hour = digits(hour).filter(|hour| *hour < 24);
    let minute = digits(minute).filter(|found| minute.len() == 2 && *found < 60);
    hour.zip(minute).map(|(hour, minute)| hour * 60 + minute)
}

/// One or two digits.
fn digits(text: &str) -> Option<i64> {
    let is_short = text.len() <= 2 && text.bytes().all(|sign| sign.is_ascii_digit());
    is_short.then(|| text.parse().ok()).flatten()
}

/// A length such as "2h", "1h30" or "90min".
pub(super) fn length(word: &str) -> Option<i64> {
    let minutes = word.strip_suffix("min").or_else(|| word.strip_suffix("mn"));
    let in_hours = || word.contains('h').then_some(word).and_then(hour_and_minute);
    minutes.map_or_else(in_hours, |minutes| minutes.parse().ok())
}
