// SPDX-License-Identifier: GPL-3.0-or-later
//! The card that tells of a task, with a systemd that only takes notes.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use beonux_calendar_core::Day;
use gtk::prelude::*;
use gtk::{gio, glib};

use crate::seen::{Seen, kept, until};
use crate::widths::{look, shoot};

fn home() -> PathBuf {
    glib::user_data_dir()
}

/// A home with programs that only write down how they were started.
pub fn prepare(home: &Path) {
    let bin = home.join("bin");
    fs::create_dir_all(&bin).unwrap();
    for name in ["systemctl", "systemd-run", "beonux-calendar"] {
        let program = bin.join(name);
        fs::write(
            &program,
            format!("#!/bin/sh\necho {name} \"$@\" >> '{}'\n", home.join("ran").display()),
        )
        .unwrap();
        fs::set_permissions(&program, fs::Permissions::from_mode(0o700)).unwrap();
    }
}

fn noted(name: &str) -> String {
    fs::read_to_string(home().join(name)).unwrap_or_default()
}

/// The card fits with the largest letters too.
fn large_card(card: impl Fn() -> Seen) {
    let settings = gtk::Settings::default().unwrap();
    let usual = settings.gtk_xft_dpi();
    settings.set_gtk_xft_dpi(usual * 3 / 2);
    write_a_task();
    let large = card();
    look(&large, "the card with large letters");
    shoot(&large, "card-large");
    large.press("Close");
    settings.set_gtk_xft_dpi(usual);
}

/// A task that goes on now.
fn write_a_task() {
    write("Report", -1, "X-BEONUX-TASK:OPEN\r\n");
}

/// Something that begins in so many minutes and lasts an hour.
fn write(name: &str, begins: i32, more: &str) {
    let now = glib::DateTime::now_local().unwrap();
    let at = |minutes| now.add_minutes(minutes).unwrap().format("%Y%m%dT%H%M00").unwrap();
    let text = format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:1\r\nDTSTART:{}\r\nDTEND:{}\r\nSUMMARY:{name}\r\n\
         {more}END:VEVENT\r\nEND:VCALENDAR\r\n",
        at(begins),
        at(begins + 60)
    );
    fs::create_dir_all(kept().parent().unwrap()).unwrap();
    fs::write(kept(), text).unwrap();
    let _ = fs::remove_file(home().join("state/beonux-calendar/told"));
}

/// What began while the computer was off is told a moment after the sign-in, and only once.
fn after_a_sign_in() {
    let soon = || {
        let _ = fs::remove_file(home().join("ran"));
        let program = env!("CARGO_BIN_EXE_beonux-calendar");
        assert!(Command::new(program).arg("plan").status().unwrap().success());
        let now = glib::DateTime::now_utc().unwrap().to_unix();
        let ran = noted("ran");
        (now - 5..=now + 6).any(|second| ran.contains(&format!("--on-calendar=@{second} ")))
    };
    write_a_task();
    assert!(soon(), "{}", noted("ran"));
    let minutes = glib::DateTime::now_local().unwrap();
    let (year, month, day) = (minutes.year(), minutes.month() as u32, minutes.day_of_month() as u32);
    let day = Day::new(year, month, day).unwrap();
    let told = day.number() * 1_440 + i64::from(minutes.hour() * 60 + minutes.minute());
    fs::write(home().join("state/beonux-calendar/told"), told.to_string()).unwrap();
    assert!(!soon(), "it was told: {}", noted("ran"));
}

/// systemd starts the program itself, and not a function of it.
fn starts_as_systemd_does() {
    write_a_task();
    let program = env!("CARGO_BIN_EXE_beonux-calendar");
    let mut program = Command::new(program).arg("due").spawn().unwrap();
    until("the card is there", || {
        home().join("state/beonux-calendar/told").exists()
    });
    program.kill().unwrap();
    program.wait().unwrap();
}

/// A card comes once for what has begun, and each of its buttons does what it says.
pub fn card(_: &Seen) {
    let app = beonux_calendar::due();
    // In this one process the name belongs to the calendar already.
    app.set_application_id(Some("org.beonux.Calendar.Card"));
    app.register(gio::Cancellable::NONE).unwrap();
    let card = || {
        app.activate();
        let card = Seen(app.windows().remove(0));
        until("the card has its size", || card.0.width() > 0);
        card
    };
    let gone = || app.windows().is_empty();
    write_a_task();
    let first = card();
    assert_eq!(first.text("title"), "Time for: Report");
    look(&first, "the card");
    shoot(&first, "card");
    first.press("Close");
    until("the card goes", gone);
    write("Dentist", 10, "LOCATION:High Street 3\r\n");
    let before = card();
    assert!(["In 10 minutes: Dentist", "In 9 minutes: Dentist"].contains(&before.text("title").as_str()));
    look(&before, "the card of an appointment");
    shoot(&before, "card-appointment");
    assert!(
        before
            .parts::<gtk::Label>()
            .iter()
            .any(|label| label.label() == "High Street 3")
    );
    before.press("Close");
    until("the card goes", gone);
    write("Call", 1, "");
    let soon = card();
    assert!(["In 1 minute: Call", "Time for: Call"].contains(&soon.text("title").as_str()));
    soon.press("Close");
    until("the card goes", gone);
    app.activate();
    assert!(gone(), "it is told once");
    write_a_task();
    let second = card();
    second.press("Snooze 15 min");
    until("the card goes", gone);
    let later = glib::DateTime::now_local().unwrap().add_minutes(15).unwrap();
    let text = fs::read_to_string(kept()).unwrap();
    assert!(
        text.contains(later.format("DTSTART:%Y%m%dT%H%M").unwrap().as_str()),
        "{text}"
    );
    assert!(noted("ran").contains("systemd-run --user --quiet --collect --unit=beonux-calendar-next-"));
    starts_as_systemd_does();
    after_a_sign_in();
    large_card(card);
    until("the large card goes", gone);
}
