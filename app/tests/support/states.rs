// SPDX-License-Identifier: GPL-3.0-or-later
//! States beside the happy path: a power cut while writing, a file that cannot be read, and a fresh first start.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use gtk::prelude::*;
use gtk::{gio, glib};

use crate::seen::{Seen, kept, until};

/// Run all three edge-state checks: fresh start, unreadable files, and power-cut leftover.
pub fn check(app: &gtk::Application) {
    first_start();
    power_cut_leftover(app);
    unreadable_files(app);
}

fn fresh_home(name: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("beonux-calendar-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(&home).unwrap();
    home
}

fn isolated(program: &str, home: &Path) -> Command {
    let mut cmd = Command::new(program);
    cmd.env("HOME", home)
        .env("XDG_DATA_HOME", home.join("data"))
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("XDG_STATE_HOME", home.join("state"))
        .env("XDG_CACHE_HOME", home.join("cache"))
        .env("TZ", "Europe/London");
    cmd
}

/// First start of the program itself on a completely empty home writes nothing.
fn first_start() {
    let home = fresh_home("first-start");
    let program = env!("CARGO_BIN_EXE_beonux-calendar");
    let list = isolated(program, &home).arg("list").output().unwrap();
    assert!(list.status.success(), "{:?}", list.status);
    assert_eq!(String::from_utf8(list.stdout).unwrap(), "[]\n");
    let plan = isolated(program, &home).arg("plan").output().unwrap();
    assert!(plan.status.success(), "{:?}", plan.status);
    let mut child = isolated(program, &home).spawn().unwrap();
    std::thread::sleep(Duration::from_secs(1));
    assert!(child.try_wait().unwrap().is_none(), "it ended on first start");
    child.kill().unwrap();
    child.wait().unwrap();
    assert!(!home.join("data/beonux-calendar/calendar.ics").exists());
    assert!(!home.join("config/beonux-calendar/rules").exists());
    assert!(!home.join("state/beonux-calendar/told").exists());
    let _ = fs::remove_dir_all(&home);
}

/// A half-written calendar.new left by a power cut does not hide existing events.
fn power_cut_leftover(app: &gtk::Application) {
    let file = kept();
    let new = file.with_extension("new");
    let _ = fs::remove_file(&file);
    let _ = fs::remove_file(&new);
    app.activate();
    let seen = Seen(app.windows().remove(0));
    until("the window has its size", || seen.0.width() > 0);
    seen.add("Doctor", 0);
    seen.0.close();
    until("the window is closed", || app.windows().is_empty());
    fs::write(&new, "BEGIN:VCALENDAR\r\nTRUNCATED").unwrap();
    app.activate();
    let seen = Seen(app.windows().remove(0));
    until("the window has its size", || seen.0.width() > 0);
    assert!(seen.piece("Doctor").is_visible());
    seen.add("Lunch", 0);
    assert!(!new.exists(), "next save removes leftover temp file");
    seen.0.close();
    until("the window is closed", || app.windows().is_empty());
    let _ = fs::remove_file(&file);
}

/// An unreadable calendar.ics or opened .ics file fails loudly and never destroys events.
fn unreadable_files(app: &gtk::Application) {
    let file = kept();
    let _ = fs::remove_file(&file);
    app.activate();
    let seen = Seen(app.windows().remove(0));
    until("the window has its size", || seen.0.width() > 0);
    seen.add("Keep", 0);
    seen.0.close();
    until("the window is closed", || app.windows().is_empty());
    let original = fs::read_to_string(&file).unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o000)).unwrap();
    if fs::read(&file).is_err() {
        check_unreadable_cli();
        check_unreadable_window(app);
    }
    fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), original);
    let _ = fs::remove_file(&file);
}

fn check_unreadable_cli() {
    let program = env!("CARGO_BIN_EXE_beonux-calendar");
    let list = Command::new(program).arg("list").output().unwrap();
    assert!(
        !list.status.success(),
        "list must fail when calendar.ics cannot be read"
    );
    assert!(String::from_utf8_lossy(&list.stderr).contains("cannot be read"));
    let plan = Command::new(program).arg("plan").output().unwrap();
    assert!(
        !plan.status.success(),
        "plan must fail when calendar.ics cannot be read"
    );
    assert!(String::from_utf8_lossy(&plan.stderr).contains("cannot be read"));
}

fn check_unreadable_window(app: &gtk::Application) {
    let sent = glib::user_data_dir().join("closed.ics");
    fs::write(&sent, "BEGIN:VCALENDAR\r\nEND:VCALENDAR\r\n").unwrap();
    fs::set_permissions(&sent, fs::Permissions::from_mode(0o000)).unwrap();
    app.activate();
    let seen = Seen(app.windows().remove(0));
    until("the window has its size", || seen.0.width() > 0);
    assert!(!kept().with_file_name("calendar-damaged.ics").exists());
    seen.add("Blocked", 0);
    assert!(seen.note().contains("could not be saved"));
    app.open(&[gio::File::for_path(&sent)], "");
    until("unreadable file is refused", || {
        app.windows().iter().any(|window| {
            let w = Seen(window.clone());
            !w.of_class::<gtk::Box>("note").is_empty() && w.note() == "There is no event in this file."
        })
    });
    app.windows().iter().for_each(gtk::Window::close);
    until("all windows closed", || app.windows().is_empty());
    let _ = fs::set_permissions(&sent, fs::Permissions::from_mode(0o600));
    let _ = fs::remove_file(&sent);
}
