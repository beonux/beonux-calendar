// SPDX-License-Identifier: GPL-3.0-or-later
//! What begins now, and who tells the person. A timer of systemd starts this program when the next thing begins, so no
//! program of ours waits all day.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use beonux_calendar_core::{Calendar, Event, Moment, When};
use gtk::{gio, glib};

use crate::store::Store;
use crate::words::now;

/// How the name of each timer begins. The second in which it ends follows.
const UNIT: &str = "beonux-calendar-next";
/// So many days ahead the next beginning is looked for. Each sign-in and each change looks again.
const AHEAD: i64 = 8;
/// A computer that slept tells of what still goes on, and looks back so many minutes.
const BACK: i64 = 1_440;

/// What began while the computer was off is told so many seconds after the sign-in.
const SOON: i64 = 5;

/// Something that has begun.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    /// The event.
    pub event: Event,
    /// When it is this time.
    pub when: When,
}

/// What began after the last time that somebody was told, and still goes on.
pub fn due(calendar: &Calendar, told: Option<Moment>, now: Moment) -> Vec<Call> {
    let first = now.plus(-BACK);
    let after = told.map_or(first, |told| told.max(first).min(now));
    let begun = calendar.calls(after, now).into_iter();
    let on = begun.filter(|(_, to, _)| *to > now);
    on.map(|(from, to, event)| Call {
        event: event.clone(),
        when: When::times(from, to),
    })
    .collect()
}

fn file() -> PathBuf {
    glib::user_state_dir().join("beonux-calendar/told")
}

/// The minute up to which the person was told.
pub fn told() -> Option<Moment> {
    let text = fs::read_to_string(file()).ok()?;
    let minutes = text.trim().parse::<i64>().ok()?;
    let day = beonux_calendar_core::Day::from_number(minutes.div_euclid(1_440));
    Moment::new(day, minutes.rem_euclid(1_440) as u16)
}

/// Remember that the person was told up to now. Without it a card comes a second time, and nothing is lost.
pub fn remember() {
    let file = file();
    let folder = file.parent().map_or(Ok(()), fs::create_dir_all);
    let _ = folder.and_then(|()| fs::write(&file, format!("{}\n", now().minutes())));
}

/// The second in which this minute of the wall clock begins.
fn second(at: Moment) -> Option<i64> {
    let date = at.day.date();
    let (hour, minute) = (i32::from(at.minute / 60), i32::from(at.minute % 60));
    let there = glib::DateTime::from_local(date.year, date.month as i32, date.day as i32, hour, minute, 0.0);
    there.ok().map(|there| there.to_unix())
}

/// The commands that plan the next call, each as its words. Without one the old plan is only taken away.
fn commands(next: Option<i64>) -> Vec<String> {
    let away = format!("systemctl --user --quiet stop {UNIT}-*.timer");
    let call = next.map(|next| {
        format!(
            "systemd-run --user --quiet --collect --unit={UNIT}-{next} --on-calendar=@{next} \
             --timer-property=AccuracySec=1s beonux-calendar due"
        )
    });
    std::iter::once(away).chain(call).collect()
}

/// When somebody has to look again: at the next beginning, or after the days that were looked at. Never, when nothing
/// in this calendar calls.
pub fn next(calendar: &Calendar) -> Option<Moment> {
    let now = now();
    let end = now.plus(AHEAD * 1_440 - i64::from(now.minute));
    let first = calendar.calls(now, end).first().map(|(from, ..)| *from);
    first.or_else(|| calendar.events.iter().any(Event::calls).then_some(end))
}

/// Plan the next call after a sign-in. What began while the computer was off is told in a moment. A file that nobody can read stays as it is, and the journal hears of it.
#[must_use]
pub fn of_person() -> glib::ExitCode {
    let store = Store::of_person();
    if store.is_closed() {
        eprintln!("beonux-calendar: {} cannot be read", store.file().display());
        return glib::ExitCode::FAILURE;
    }
    store.with(|calendar| {
        let waits = !due(calendar, told(), now()).is_empty();
        let soon = glib::DateTime::now_utc().ok().filter(|_| waits);
        let soon = soon.map(|now| now.to_unix() + SOON);
        run(commands(soon.or_else(|| next(calendar).and_then(second))));
    });
    glib::ExitCode::SUCCESS
}

/// Plan the next call, and wait until it is planned.
pub fn plan(calendar: &Calendar) {
    run(commands(next(calendar).and_then(second)));
}

fn run(commands: Vec<String>) {
    for command in commands {
        let mut words = command.split(' ');
        let mut program = Command::new(words.next().unwrap_or_default());
        let silent = program.args(words).stdin(Stdio::null()).stdout(Stdio::null());
        // Without systemd nobody tells the person, and the calendar works all the same.
        let _ = silent.stderr(Stdio::null()).status();
    }
}

/// Let a program of its own plan, so that no window waits and a window that closes stops nothing.
pub fn plan_beside() {
    let silent = gio::SubprocessFlags::STDOUT_SILENCE | gio::SubprocessFlags::STDERR_SILENCE;
    let _ = gio::Subprocess::newv(&["beonux-calendar".as_ref(), "plan".as_ref()], silent);
}

#[cfg(test)]
mod tests {
    use super::*;
    use beonux_calendar_core::{Day, Task};

    #[test]
    fn what_has_begun_is_told_once_and_only_while_it_goes_on() {
        let day = Day::new(2027, 1, 6).unwrap();
        let at = |hour: u16, minute| Moment::new(day, hour * 60 + minute).unwrap();
        let task = |id: &str, hour| {
            let mut event = Event::new(id, id, When::times(at(hour, 0), at(hour + 2, 0)));
            event.task = Some(Task::default());
            event
        };
        let calendar = Calendar {
            events: vec![task("letter", 9), task("report", 13), task("call", 16)],
            ..Calendar::default()
        };
        let names = |told, now| {
            let due = due(&calendar, told, now).into_iter();
            due.map(|call| call.event.id).collect::<Vec<_>>()
        };
        assert_eq!(names(None, at(13, 0)), ["report"]);
        assert!(names(Some(at(13, 0)), at(13, 0)).is_empty(), "it is told once");
        // It slept from 8 until 14:30: the letter is over, and the report still goes on.
        assert_eq!(names(Some(at(8, 0)), at(14, 30)), ["report"]);
        // Somebody has set the clock back.
        assert!(names(Some(at(20, 0)), at(13, 0)).is_empty());
    }

    #[test]
    fn the_next_call_takes_the_place_of_the_old_one() {
        let away = "systemctl --user --quiet stop beonux-calendar-next-*.timer";
        assert_eq!(commands(None), [away]);
        let both = commands(Some(1_799_240_400));
        assert_eq!(both[0], away);
        assert!(both[1].contains("--unit=beonux-calendar-next-1799240400 --on-calendar=@1799240400 "));
        assert!(both[1].ends_with(" beonux-calendar due"));
    }
}
