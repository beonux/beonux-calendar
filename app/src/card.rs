// SPDX-License-Identifier: GPL-3.0-or-later
//! The card that comes when something begins. Nothing opens by itself: one press brings the windows back.

use std::cell::RefCell;
use std::rc::Rc;

use beonux_calendar_core::When;
use beonux_calendar_core::desk::Spot;
use beonux_look::button::wrap;
use gtk::prelude::*;
use gtk::{gio, glib};

use crate::ask::moment;
use crate::calls::{self, Call};
use crate::desktop;
use crate::month::title;
use crate::store::Store;
use crate::words::{now, say};

/// So many minutes later it comes again.
const LATER: i64 = 15;

/// The program that tells what begins now. It ends with its last card.
#[must_use]
pub fn app() -> gtk::Application {
    let app = gtk::Application::builder()
        .application_id("org.beonux.Calendar.Due")
        .build();
    app.connect_startup(|_| {
        glib::set_application_name(&say("Calendar"));
        beonux_look::style::install(include_str!("style.css"));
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
    let line = gtk::Label::builder().label(text).xalign(0.0).wrap(true);
    line.css_classes([class]).build()
}

/// A card for one event.
fn show(app: &gtk::Application, store: &Rc<Store>, call: &Call) {
    let has_windows = !call.event.desk.is_empty() && desktop::is_here();
    let all = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(13)
        .css_classes(["due"])
        .width_request(377)
        .build();
    let head = line(&say(&format!("It is time: {}", title(&call.event.title))), "title");
    head.set_accessible_role(gtk::AccessibleRole::Heading);
    all.append(&head);
    all.append(&line(&moment(call.when, now().day), "quiet"));
    if has_windows {
        all.append(&line(&desktop::names(&call.event.desk), "name"));
    }
    let hands = gtk::Box::new(gtk::Orientation::Vertical, 0);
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
    if has_windows {
        let desk = call.event.desk.clone();
        hands.append(&button("Open My Windows", "main", &window, move |card| {
            open(card, desk.clone())
        }));
    }
    if call.event.task.is_some() && call.event.repeat.is_none() {
        let (store, call) = (store.clone(), call.clone());
        hands.append(&button("15 Minutes Later", "plain", &window, move |_| {
            later(&store, &call)
        }));
    }
    let class = if has_windows { "plain" } else { "main" };
    hands.append(&button("Close", class, &window, |_| {}));
    close_with_escape(&window);
    window.present();
}

/// A button that does this, and then closes the card.
fn button(name: &str, class: &str, card: &gtk::Window, does: impl Fn(&gtk::Window) + 'static) -> gtk::Button {
    let button = gtk::Button::builder().label(say(name)).css_classes([class]).build();
    wrap(&button);
    let card = card.downgrade();
    button.connect_clicked(move |_| {
        card.upgrade().iter().for_each(|card| {
            does(card);
            card.close();
        });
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

/// The windows come while the card goes. An app that did not come is told in a message of the desktop.
fn open(card: &gtk::Window, desk: Vec<Spot>) {
    let app = card.application();
    // The program does not end before the windows are there.
    let held = RefCell::new(app.as_ref().map(gio::prelude::ApplicationExtManual::hold));
    desktop::bring_back(desk, move |missing| {
        let app = app.as_ref().filter(|_| !missing.is_empty());
        app.iter().for_each(|app| {
            let note = gio::Notification::new(&say("Calendar"));
            note.set_body(Some(&desktop::did_not_open(&missing)));
            app.send_notification(None, &note);
        });
        drop(held.take());
    });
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
            calendar.put(event);
        }
    });
    if kept.is_ok() {
        store.with(calls::plan);
    }
}
