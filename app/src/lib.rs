// SPDX-License-Identifier: GPL-3.0-or-later
//! The window of Beonux Calendar.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod day;
mod edit;
mod month;
mod store;
mod tell;
mod week;
mod when;
mod window;
mod words;

use gtk::prelude::*;
use gtk::{gio, glib};

pub use tell::told;

/// The app, ready to run.
#[must_use]
pub fn app() -> gtk::Application {
    let app = gtk::Application::builder()
        .application_id("org.beonux.Calendar")
        .flags(gio::ApplicationFlags::HANDLES_OPEN)
        .build();
    app.set_option_context_summary(Some(
        "  beonux-calendar list [FIRST [LAST]]   Write the events of these days as JSON, without a window",
    ));
    app.connect_startup(|app| {
        glib::set_application_name(&words::say("Calendar"));
        beonux_look::style::install(include_str!("style.css"));
        for (action, keys) in window::KEYS {
            app.set_accels_for_action(action, keys);
        }
    });
    app.connect_activate(|app| window::Window::present(app).start());
    app.connect_open(|app, files, _| {
        let window = window::Window::present(app);
        window.start();
        files.iter().for_each(|file| window.offer(file));
    });
    app
}
