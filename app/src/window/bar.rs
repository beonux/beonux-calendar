// SPDX-License-Identifier: GPL-3.0-or-later
//! The bar above the page, with the menu of the b.

use beonux_look::button::{round, toggle};
use beonux_look::menu::{self, Line};
use gtk::prelude::*;

use crate::words::say;

/// The upper edge of the window.
#[derive(Debug)]
pub struct Bar {
    /// All of it.
    pub all: gtk::Box,
    rows: [gtk::Box; 2],
    search: gtk::Button,
}

/// The bar above the page.
pub fn bar(title: &gtk::Label) -> Bar {
    let bar = gtk::Box::builder().css_classes(["bar"]).spacing(5).build();
    let (first, second) = (
        gtk::Box::new(gtk::Orientation::Horizontal, 5),
        gtk::Box::new(gtk::Orientation::Horizontal, 5),
    );
    first.set_hexpand(true);
    first.append(&menu());
    first.append(title);
    bar.append(&first);
    bar.append(&second);
    let press = |button: &gtk::Button, action: &str| {
        button.set_action_name(Some(action));
        second.append(button);
    };
    press(&round("go-previous-symbolic", &say("Back")), "win.back");
    let today = gtk::Button::builder()
        .label(say("Today"))
        .css_classes(["plain"])
        .valign(gtk::Align::Center)
        .build();
    press(&today, "win.today");
    press(&round("go-next-symbolic", &say("Forward")), "win.on");
    for (symbol, name, action) in [
        ("view-grid-symbolic", say("Month"), "win.month"),
        ("view-dual-symbolic", say("Week"), "win.week"),
    ] {
        press(toggle(symbol, &name).upcast_ref(), action);
    }
    let search = round("search-symbolic", &say("Search"));
    press(&search, "win.search");
    Bar {
        all: bar,
        rows: [first, second],
        search,
    }
}

impl Bar {
    /// Where the window is narrow, the name of the month and the buttons are two rows. The search then stands beside
    /// the name, because the buttons need the whole width.
    pub fn turn(&self, side: gtk::Orientation) {
        if self.all.orientation() != side {
            self.all.set_orientation(side);
            let is_narrow = side == gtk::Orientation::Vertical;
            self.rows[usize::from(is_narrow)].remove(&self.search);
            self.rows[usize::from(!is_narrow)].append(&self.search);
        }
    }
}

fn menu() -> gtk::MenuButton {
    let (new, undo, open, copy) = (
        say("New Event"),
        say("Undo"),
        say("Open a Calendar File"),
        say("Save a Copy"),
    );
    let line = |symbol, name, keys, action| Line {
        symbol,
        name,
        keys,
        action,
    };
    menu::of(
        &say("App menu"),
        &[
            line("list-add-symbolic", &new, "Ctrl N", "win.new"),
            line("edit-undo-symbolic", &undo, "Ctrl Z", "win.undo"),
            line("document-open-symbolic", &open, "Ctrl O", "win.open"),
            line("document-save-as-symbolic", &copy, "", "win.copy"),
        ],
    )
}
