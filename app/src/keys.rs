// SPDX-License-Identifier: GPL-3.0-or-later
//! Events are drawn anew with every change, and once a minute. The one that has the keys keeps them.
//!
//! A button that goes away with the keys makes GTK look for another place, and scrolls the hours on the way.

use std::cell::Cell;

use beonux_calendar_core::Day;
use gtk::glib;
use gtk::prelude::*;

/// The name of an event on a page. With it the same one is found again. A press does not take the keys.
pub fn mark(event: &gtk::Button, page: &str, id: &str, first: Day) {
    event.set_focus_on_click(false);
    event.set_widget_name(&format!("{page} event {id} {}", first.number()));
}

/// Draw the events anew.
pub fn keep(window: &gtk::ApplicationWindow, draw: impl FnOnce()) {
    let had = GtkWindowExt::focus(window).map(|widget| widget.widget_name());
    let had = had.filter(|name| name.contains(" event "));
    if had.is_some() {
        GtkWindowExt::set_focus(window, None::<&gtk::Widget>);
    }
    draw();
    had.into_iter().for_each(|name| give_back(window, name));
}

/// When everything has its place, this event has the keys again, unless something else took them.
fn give_back(window: &gtk::ApplicationWindow, name: glib::GString) {
    let is_laid = Cell::new(false);
    window.add_tick_callback(move |window, _| {
        // The first call comes before the new button has its place.
        if !is_laid.replace(true) {
            return glib::ControlFlow::Continue;
        }
        if GtkWindowExt::focus(window).is_none() {
            find(window.upcast_ref(), &name).iter().for_each(|event| {
                event.grab_focus();
            });
        }
        glib::ControlFlow::Break
    });
}

/// The part with this name that is seen.
fn find(inside: &gtk::Widget, name: &str) -> Option<gtk::Widget> {
    if inside.widget_name() == name && inside.is_mapped() {
        return Some(inside.clone());
    }
    let parts = std::iter::successors(inside.first_child(), WidgetExt::next_sibling);
    parts.into_iter().find_map(|part| find(&part, name))
}
