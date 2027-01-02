// SPDX-License-Identifier: GPL-3.0-or-later
//! The card that comes when a task begins, and ten minutes before an appointment. It makes no sound, and opens nothing.
//! It looks like the card of Clock.

use std::rc::Rc;

use beonux_calendar_core::{Task, When};
use beonux_look::button::wrap;
use gtk::prelude::*;
use gtk::{gio, glib};

use crate::ask::moment;
use crate::calls::{self, Call};
use crate::month::title;
use crate::store::Store;
use crate::words::{begin, clock, now, say};

/// The name by which the desktop knows the calendar.
const ME: &str = "org.beonux.Calendar";
/// So many minutes later it comes again.
const LATER: i64 = 15;

/// The program that tells what begins now. It ends with its last card. The desktop knows it as the calendar, and it goes
/// on beside the window of the calendar.
#[must_use]
pub fn app() -> gtk::Application {
    let app = gtk::Application::builder()
        .application_id(ME)
        .flags(gio::ApplicationFlags::HANDLES_COMMAND_LINE | gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.connect_startup(|_| {
        glib::set_application_name(&say("Calendar"));
        beonux_look::style::install(include_str!("style.css"));
    });
    // The word `due` is no name of a file.
    app.connect_command_line(|app, _| {
        app.activate();
        glib::ExitCode::SUCCESS
    });
    app.connect_activate(|app| {
        let store = Rc::new(Store::of_person());
        let due = store.with(|calendar| calls::due(calendar, calls::told(), now()));
        calls::remember();
        store.with(calls::plan);
        due.iter().for_each(|call| show(app, &store, call));
    });
    app
}

fn line(text: &str, class: &str) -> gtk::Label {
    let line = gtk::Label::builder()
        .label(text)
        .halign(gtk::Align::Center)
        .justify(gtk::Justification::Center)
        .wrap(true);
    line.css_classes([class]).build()
}

/// What the card says: how long it is until an appointment, or that it is time.
fn news(call: &Call) -> String {
    let name = title(&call.event.title);
    match call.left {
        0 => say(&format!("Time for: {name}")),
        1 => say(&format!("In 1 minute: {name}")),
        left => say(&format!("In {left} minutes: {name}")),
    }
}

/// A card for one event.
fn show(app: &gtk::Application, store: &Rc<Store>, call: &Call) {
    let all = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(13)
        .css_classes(["due"])
        .width_request(476)
        .height_request(294)
        .build();
    let time = line(&clock(begin(call.when).minute), "clock");
    time.set_vexpand(true);
    time.set_valign(gtk::Align::End);
    all.append(&time);
    let head = line(&news(call), "title");
    head.set_accessible_role(gtk::AccessibleRole::Heading);
    all.append(&head);
    all.append(&line(&moment(call.when, now().day), "quiet"));
    if !call.event.place.trim().is_empty() {
        all.append(&line(&call.event.place, "quiet"));
    }
    let hands = gtk::Box::builder()
        .spacing(13)
        .homogeneous(true)
        .vexpand(true)
        .valign(gtk::Align::Start)
        .build();
    all.append(&hands);
    let window = gtk::Window::builder()
        .application(app)
        .title(say("Calendar"))
        .child(&all)
        .decorated(false)
        // A window of one size floats in the middle.
        .resizable(false)
        .css_classes(["beonux"])
        .build();
    // What ends it stands on the left, as in Clock.
    hands.append(&button("Close", "main", &window, gtk::Window::close));
    if call.event.task.is_some() && call.event.repeat.is_none() {
        let (store, call) = (store.clone(), call.clone());
        hands.append(&button("Snooze 15 min", "plain", &window, move |card| {
            later(&store, &call);
            card.close();
        }));
    }
    close_with_escape(&window);
    window.present();
}

/// A button that does this with the card.
fn button(name: &str, class: &str, card: &gtk::Window, does: impl Fn(&gtk::Window) + 'static) -> gtk::Button {
    let button = gtk::Button::builder().label(say(name)).css_classes([class]).build();
    wrap(&button);
    let card = card.downgrade();
    button.connect_clicked(move |_| {
        card.upgrade().iter().for_each(&does);
    });
    button
}

fn close_with_escape(card: &gtk::Window) {
    let keys = gtk::EventControllerKey::new();
    let weak = card.downgrade();
    keys.connect_key_pressed(move |_, key, _, _| {
        let is_escape = key == gtk::gdk::Key::Escape;
        weak.upgrade().iter().filter(|_| is_escape).for_each(gtk::Window::close);
        glib::Propagation::Proceed
    });
    card.add_controller(keys);
}

/// It begins a little later, and is told again then. What lies there now moves with the next plan.
fn later(store: &Store, call: &Call) {
    let kept = store.change(|calendar| {
        let Some(mut event) = calendar.find(&call.event.id).cloned() else {
            return;
        };
        if let When::Times(from, to) = event.when {
            let more = now().minutes() + LATER - from.minutes();
            event.when = When::times(from.plus(more), to.plus(more));
            // The person has moved it, so the last plan is not taken back for it.
            event.task = event.task.map(|task| Task { was: None, ..task });
            calendar.put(event);
        }
    });
    if kept.is_ok() {
        store.with(calls::plan);
    }
}
