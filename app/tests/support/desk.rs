// SPDX-License-Identifier: GPL-3.0-or-later
//! The windows of an event and the card that tells of it, with a window manager and a systemd that only take notes.

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use beonux_calendar_core::Day;
use gtk::prelude::*;
use gtk::{gio, glib};

use crate::seen::{Seen, kept, until};
use crate::widths::{look, shoot};

const WINDOWS: &str = r#"{"Ok":{"Windows":[
{"id":1,"title":"Calendar","app_id":"org.beonux.Calendar","workspace_id":1,"layout":{"pos_in_scrolling_layout":[1,1],"window_size":[776,600]}},
{"id":2,"title":"A letter to Ana","app_id":"org.example.Writer","workspace_id":1,"layout":{"pos_in_scrolling_layout":[3,1],"window_size":[304,600]}},
{"id":3,"title":"A shell","app_id":"org.example.Shell","workspace_id":1,"layout":{"pos_in_scrolling_layout":[2,1],"window_size":[776,600]}}]}}"#;
const SCREEN: &str = r#"{"Ok":{"FocusedOutput":{"logical":{"width":1280}}}}"#;

fn home() -> PathBuf {
    glib::user_data_dir()
}

/// A home with programs that only write down how they were started.
pub fn prepare(home: &Path) {
    let (bin, apps) = (home.join("bin"), home.join("applications"));
    fs::create_dir_all(&bin).unwrap();
    fs::create_dir_all(&apps).unwrap();
    for name in ["systemctl", "systemd-run", "beonux-calendar", "writer"] {
        let program = bin.join(name);
        fs::write(
            &program,
            // What gets a place of its own is started. The four words before it are for systemd.
            format!(
                "#!/bin/sh\necho {name} \"$@\" >> '{}'\ncase \"$*\" in *--scope*) shift 4; exec \"$@\";; esac\n",
                home.join("ran").display()
            ),
        )
        .unwrap();
        fs::set_permissions(&program, fs::Permissions::from_mode(0o700)).unwrap();
    }
    let writer = format!(
        "[Desktop Entry]\nType=Application\nName=Writer\nExec={}\n",
        bin.join("writer").display()
    );
    fs::write(apps.join("org.example.Writer.desktop"), writer).unwrap();
}

fn noted(name: &str) -> String {
    fs::read_to_string(home().join(name)).unwrap_or_default()
}

/// The window manager. The letter is closed while the file `closed` is there, and comes back once its app was started.
pub fn open() {
    let socket = home().join("desktop");
    let _ = fs::remove_file(&socket);
    let desktop = UnixListener::bind(socket).unwrap();
    std::thread::spawn(move || desktop.incoming().flatten().for_each(answer));
}

fn answer(mut line: UnixStream) {
    let mut request = String::new();
    BufReader::new(line.try_clone().unwrap())
        .read_line(&mut request)
        .unwrap();
    let text = match request.trim() {
        "\"Windows\"" if home().join("closed").exists() && !noted("ran").contains("\nwriter") => {
            WINDOWS.replace("org.example.Writer", "org.example.Other")
        }
        "\"Windows\"" => WINDOWS.to_owned(),
        "\"FocusedOutput\"" => SCREEN.to_owned(),
        _ => {
            fs::write(home().join("placed"), &request).unwrap();
            r#"{"Ok":"Handled"}"#.to_owned()
        }
    };
    writeln!(line, "{}", text.replace('\n', "")).unwrap();
}

const PLACED: &str = r#"{"id":3,"width":61.8},{"id":2,"width":25.0}"#;

fn is_placed() -> bool {
    noted("placed").contains(PLACED)
}

fn labels(seen: &Seen) -> Vec<String> {
    let labels = seen.parts::<gtk::Label>();
    labels.iter().map(|label| label.label().into()).collect()
}

/// The windows beside the calendar are kept with an event, without their titles, and one press brings them back.
pub fn windows(seen: &Seen) {
    seen.add("Report", 0);
    seen.of_class::<gtk::Button>("row")[0].emit_clicked();
    let has = |text: &str| labels(seen).iter().any(|label| label == text);
    assert!(has("The windows beside Calendar can come back when this begins."));
    seen.press("Keep These Windows");
    assert!(has("org.example.Shell, Writer"), "{:?}", labels(seen));
    small_and_large(seen);
    seen.press("Done");
    let file = fs::read_to_string(kept()).unwrap();
    assert!(file.contains("X-BEONUX-WINDOW;WIDTH=618:org.example.Shell\r\n"));
    assert!(file.contains("X-BEONUX-WINDOW;WIDTH=250:org.example.Writer\r\n"));
    assert!(
        !file.contains("Ana") && !file.contains("A shell"),
        "a title is never kept"
    );
    seen.of_class::<gtk::Button>("row")[0].emit_clicked();
    fs::write(home().join("closed"), "").unwrap();
    seen.press("Open My Windows");
    until("the app is started and both stand side by side", is_placed);
    assert!(noted("ran").contains("systemd-run --user --quiet --collect --scope gio launch "));
    fs::remove_file(home().join("placed")).unwrap();
    seen.press("Forget These Windows");
    seen.press("Done");
    assert!(!fs::read_to_string(kept()).unwrap().contains("X-BEONUX-WINDOW"));
    until("the next beginning is planned", || {
        noted("ran").contains("beonux-calendar plan")
    });
}

/// The fields for the windows have room in a narrow window and with the largest letters.
fn small_and_large(seen: &Seen) {
    let settings = gtk::Settings::default().unwrap();
    let usual = settings.gtk_xft_dpi();
    for (width, letters, name) in [
        (302, 3, "windows-302-large"),
        (987, 3, "windows-large"),
        (987, 2, "windows"),
    ] {
        settings.set_gtk_xft_dpi(usual * letters / 2);
        seen.0.set_default_size(width, 610);
        until("the window has this width", || seen.0.width() == width);
        let end = Instant::now() + Duration::from_millis(300);
        until("the fields have their places", || Instant::now() > end);
        look(seen, name);
        shoot(seen, name);
    }
}

/// The card fits with the largest letters too.
fn large_card(card: impl Fn() -> Seen) {
    let settings = gtk::Settings::default().unwrap();
    let usual = settings.gtk_xft_dpi();
    settings.set_gtk_xft_dpi(usual * 3 / 2);
    write_a_task("X-BEONUX-WINDOW;WIDTH=618:org.example.Shell\r\nX-BEONUX-WINDOW;WIDTH=250:org.example.Writer\r\n");
    let large = card();
    look(&large, "the card with large letters");
    shoot(&large, "card-large");
    large.press("Close");
    settings.set_gtk_xft_dpi(usual);
}

/// An event that goes on now, with a task and windows.
fn write_a_task(windows: &str) {
    let now = glib::DateTime::now_local().unwrap();
    let at = |minutes| now.add_minutes(minutes).unwrap().format("%Y%m%dT%H%M00").unwrap();
    let text = format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:1\r\nDTSTART:{}\r\nDTEND:{}\r\nSUMMARY:Report\r\n\
         X-BEONUX-TASK:OPEN\r\n{windows}END:VEVENT\r\nEND:VCALENDAR\r\n",
        at(-1),
        at(59)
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
    write_a_task("");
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
    write_a_task("");
    let program = env!("CARGO_BIN_EXE_beonux-calendar");
    let mut program = Command::new(program).arg("due").spawn().unwrap();
    until("the card is there", || {
        home().join("state/beonux-calendar/told").exists()
    });
    program.kill().unwrap();
    program.wait().unwrap();
}

/// An app that is not on this computer is named by the card, which stays.
fn names_what_did_not_open(card: &impl Fn() -> Seen) {
    write_a_task("X-BEONUX-WINDOW;WIDTH=618:org.example.Nobody\r\n");
    let card = card();
    card.press("Open My Windows");
    let fault = || labels(&card).contains(&"org.example.Nobody did not open.".to_owned());
    until("the card says so", || fault() && card.0.is_visible());
    look(&card, "the card with a fault");
    shoot(&card, "card-fault");
    card.press("Close");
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
    write_a_task("X-BEONUX-WINDOW;WIDTH=618:org.example.Shell\r\nX-BEONUX-WINDOW;WIDTH=250:org.example.Writer\r\n");
    let first = card();
    assert_eq!(first.text("title"), "It is time: Report");
    assert!(labels(&first).contains(&"org.example.Shell, Writer".to_owned()));
    look(&first, "the card");
    shoot(&first, "card");
    first.press("Open My Windows");
    until("the windows come and the card goes", || is_placed() && gone());
    app.activate();
    assert!(gone(), "it is told once");
    write_a_task("");
    let second = card();
    shoot(&second, "card-without-windows");
    second.press("15 Minutes Later");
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
    names_what_did_not_open(&card);
    until("the card with the fault goes", gone);
    large_card(card);
    until("the large card goes", gone);
    write_a_task("");
    card().press("Close");
    until("the card goes", gone);
}
