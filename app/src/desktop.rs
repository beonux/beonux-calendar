// SPDX-License-Identifier: GPL-3.0-or-later
//! The windows of the desktop: which ones stand beside this calendar, and how they come back. It asks the window manager
//! of Beonux on its own line. There is no portal for this. On another desktop nobody answers, and nothing is offered.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::Duration;

use beonux_calendar_core::desk::{self, Open, Spot};
use gtk::prelude::*;
use gtk::{gio, glib};

use crate::words::say;

/// The name by which the desktop knows this window.
pub const ME: &str = "org.beonux.Calendar";
/// An answer comes in a few milliseconds, or not at all.
const PATIENCE: Duration = Duration::from_secs(1);
/// So often it is looked whether an app has opened, and so many times.
const LOOK: Duration = Duration::from_millis(250);
const LOOKS: u32 = 60;

/// Ask one thing.
fn ask(request: &str) -> Option<String> {
    let socket = std::env::var_os("NIRI_SOCKET").map(PathBuf::from)?;
    let mut line = UnixStream::connect(socket).ok()?;
    line.set_read_timeout(Some(PATIENCE)).ok()?;
    line.set_write_timeout(Some(PATIENCE)).ok()?;
    writeln!(line, "{request}").ok()?;
    let mut answer = String::new();
    BufReader::new(line).read_line(&mut answer).ok()?;
    Some(answer)
}

fn windows() -> Vec<Open> {
    ask("\"Windows\"").map_or_else(Vec::new, |answer| desk::windows(&answer))
}

/// Whether the window manager can bring windows back.
pub fn is_here() -> bool {
    std::env::var_os("NIRI_SOCKET").is_some()
}

/// The windows that stand beside this calendar now.
pub fn beside() -> Vec<Spot> {
    let screen = ask("\"FocusedOutput\"").and_then(|answer| desk::screen(&answer));
    screen.map_or_else(Vec::new, |screen| desk::desk(&windows(), ME, screen))
}

/// The app with this name.
fn app(name: &str) -> Option<gio::AppInfo> {
    let plain = |text: &str| -> String {
        let signs = text.chars().filter(|sign| sign.is_alphanumeric());
        signs.flat_map(char::to_lowercase).collect()
    };
    let wanted = plain(name);
    let id = |app: &gio::AppInfo| {
        let id = app.id()?;
        Some(plain(id.strip_suffix(".desktop").unwrap_or(&id)))
    };
    let all = gio::AppInfo::all();
    let same = all.iter().find(|app| id(app).as_ref() == Some(&wanted));
    // `google-chrome` has the file `com.google.Chrome.desktop`.
    let near = || all.iter().find(|app| id(app).is_some_and(|id| id.ends_with(&wanted)));
    same.or_else(near).cloned()
}

/// How a person knows an app.
pub fn name(id: &str) -> String {
    app(id).map_or_else(|| id.to_owned(), |app| app.name().into())
}

/// The names of the apps of a desk, in one line.
pub fn names(spots: &[Spot]) -> String {
    spots.iter().map(|spot| name(&spot.app)).collect::<Vec<_>>().join(", ")
}

/// What a person reads when these apps did not come.
pub fn did_not_open(apps: &[String]) -> String {
    let names: Vec<_> = apps.iter().map(|app| name(app)).collect();
    say(&format!("{} did not open.", names.join(", ")))
}

/// The file that describes an app.
fn described(app: &gio::AppInfo) -> Option<PathBuf> {
    let name = PathBuf::from("applications").join(app.id()?);
    let folders = std::iter::once(glib::user_data_dir()).chain(glib::system_data_dirs());
    folders.map(|folder| folder.join(&name)).find(|file| file.exists())
}

/// Start an app in a place of its own. Otherwise systemd ends it together with the card that has started it.
fn launch(app: &gio::AppInfo) -> bool {
    let tools = ["systemd-run", "gio"].map(glib::find_program_in_path);
    let alone = described(app)
        .filter(|_| tools.iter().all(Option::is_some))
        .and_then(|file| {
            let words = [
                "systemd-run",
                "--user",
                "--quiet",
                "--collect",
                "--scope",
                "gio",
                "launch",
            ];
            let words: Vec<_> = words.iter().map(AsRef::as_ref).chain([file.as_os_str()]).collect();
            gio::Subprocess::newv(&words, gio::SubprocessFlags::NONE).ok()
        });
    alone.is_some() || app.launch(&[], gio::AppLaunchContext::NONE).is_ok()
}

/// Start the apps of these that are not open. The answer has those that did start.
fn start(missing: Vec<String>) -> Vec<String> {
    let starts = |name: &String| app(name).is_some_and(|app| launch(&app));
    missing.into_iter().filter(starts).collect()
}

/// Bring the windows of a desk back. `done` hears which apps did not come.
pub fn bring_back(spots: Vec<Spot>, done: impl FnOnce(Vec<String>) + 'static) {
    let coming = start(desk::found(&spots, &windows()).1);
    let (mut looks, mut done) = (0, Some(done));
    let mut look = move || {
        let (here, missing) = desk::found(&spots, &windows());
        looks += 1;
        // Nobody waits for an app that did not even start.
        if looks <= LOOKS && missing.iter().any(|name| coming.contains(name)) {
            return glib::ControlFlow::Continue;
        }
        if !here.is_empty() {
            ask(&desk::place(&here));
        }
        done.take().into_iter().for_each(|done| done(missing.clone()));
        glib::ControlFlow::Break
    };
    if look() == glib::ControlFlow::Continue {
        glib::timeout_add_local(LOOK, look);
    }
}
