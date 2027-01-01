// SPDX-License-Identifier: GPL-3.0-or-later
//! The card that comes when something begins. Nothing opens by itself: one press brings the windows back.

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

/// The program that tells what begins now. It ends with its last card. The desktop knows it as the calendar, and it goes
/// on beside the window of the calendar.
#[must_use]
pub fn app() -> gtk::Application {
    let app = gtk::Application::builder()
        .application_id(desktop::ME)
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
    let fault = line("", "name");
    fault.set_visible(false);
    all.append(&fault);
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
            open(card, &fault, desk.clone())
        }));
    }
    if call.event.task.is_some() && call.event.repeat.is_none() {
        let (store, call) = (store.clone(), call.clone());
        hands.append(&button("15 Minutes Later", "plain", &window, move |card| {
            later(&store, &call);
            card.close();
        }));
    }
    let class = if has_windows { "plain" } else { "main" };
    hands.append(&button("Close", class, &window, gtk::Window::close));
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

/// The windows come while the card goes. When an app did not come, the card says so.
fn open(card: &gtk::Window, fault: &gtk::Label, desk: Vec<Spot>) {
    card.set_visible(false);
    let (card, fault) = (card.clone(), fault.clone());
    desktop::bring_back(desk, move |missing| {
        if missing.is_empty() {
            card.close();
            return;
        }
        fault.set_label(&desktop::did_not_open(&missing));
        fault.set_visible(true);
        card.present();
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
