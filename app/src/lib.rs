// SPDX-License-Identifier: GPL-3.0-or-later
//! The window of Beonux Calendar.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod app_menu;
mod ask;
mod calls;
mod card;
mod colour;
mod day;
mod edit;
mod edit_parts;
mod high;
mod hours;
mod keys;
mod month;
mod offer;
mod rules;
mod store;
mod task;
mod tell;
mod week;
mod week_input;
mod when;
mod window;
mod words;
mod year;

use gtk::prelude::*;
use gtk::{gio, glib};

pub use calls::of_person as plan;
pub use card::app as due;
pub use tell::told;

/// The app, ready to run.
#[must_use]
pub fn app() -> gtk::Application {
    let app = gtk::Application::builder()
        .application_id("org.beonux.Calendar")
        .flags(gio::ApplicationFlags::HANDLES_OPEN)
        .build();
    app.set_option_context_summary(Some(
        "  beonux-calendar list [FIRST [LAST]]   Write the events of these days as JSON, without a window\n  \
           beonux-calendar due                   Show a card for what begins now\n  \
           beonux-calendar plan                  Ask systemd to start that card when the next thing begins",
    ));
    let quit = gio::SimpleAction::new("quit", None);
    let weak = app.downgrade();
    quit.connect_activate(move |_, _| {
        weak.upgrade().iter().for_each(|app| app.quit());
    });
    app.add_action(&quit);
    app.connect_startup(|app| {
        glib::set_application_name(&words::say("Calendar"));
        beonux_look::style::install(include_str!("style.css"));
        colour::install();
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
