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

/// The room at both sides of the bar, and in the narrowest window, as the style sheet has it.
const EDGES: (i32, i32) = (26, 10);
/// The room between two parts of a row.
const BETWEEN: i32 = 5;

/// The bar above the page.
pub fn bar(title: &gtk::Label) -> Bar {
    let bar = gtk::Box::builder().css_classes(["bar"]).spacing(5).build();
    let (first, second) = (
        gtk::Box::new(gtk::Orientation::Horizontal, 5),
        gtk::Box::new(gtk::Orientation::Horizontal, 5),
    );
    first.set_hexpand(true);
    first.append(&menu());
    // In a narrow window with large letters the month and the year stand below each other.
    title.set_wrap(true);
    first.append(title);
    bar.append(&first);
    bar.append(&second);
    let [steps, pages] = [(), ()].map(|()| gtk::Box::new(gtk::Orientation::Horizontal, 5));
    second.append(&steps);
    second.append(&pages);
    let press = |row: &gtk::Box, button: &gtk::Button, action: &str| {
        button.set_action_name(Some(action));
        row.append(button);
    };
    press(&steps, &round("go-previous-symbolic", &say("Back")), "win.back");
    let today = gtk::Button::builder()
        .label(say("Today"))
        .css_classes(["plain"])
        .valign(gtk::Align::Center)
        .build();
    press(&steps, &today, "win.today");
    press(&steps, &round("go-next-symbolic", &say("Forward")), "win.on");
    for (symbol, name, action) in [
        ("view-paged-symbolic", say("Day"), "win.day"),
        ("view-dual-symbolic", say("Week"), "win.week"),
        ("view-grid-symbolic", say("Month"), "win.month"),
    ] {
        press(&pages, toggle(symbol, &name).upcast_ref(), action);
    }
    let day = pages.first_child().and_then(|button| button.first_child());
    day.and_downcast::<gtk::Image>()
        .into_iter()
        .for_each(|image| image.set_from_gicon(&gtk::gio::ThemedIcon::from_names(&SHEET)));
    let search = round("search-symbolic", &say("Search"));
    press(&second, &search, "win.search");
    Bar {
        all: bar,
        rows: [first, second],
        search,
    }
}

/// One sheet with its heading. Only Beonux has the first, and a desktop of GNOME the second.
const SHEET: [&str; 2] = ["view-top-pane-symbolic", "view-paged-symbolic"];

impl Bar {
    /// Where the window is too narrow for one row, the name of the month and the buttons are two. The search then
    /// stands beside the name, because the buttons need the whole width.
    pub fn fit(&self, width: i32) {
        let need = |row: &gtk::Box| {
            let parts = std::iter::successors(row.first_child(), WidgetExt::next_sibling);
            let each = parts.map(|part| part.measure(gtk::Orientation::Horizontal, -1).1 + BETWEEN);
            each.sum::<i32>()
        };
        let is_narrow = need(&self.rows[0]) + need(&self.rows[1]) - BETWEEN + EDGES.0 > width;
        let side = if is_narrow {
            gtk::Orientation::Vertical
        } else {
            gtk::Orientation::Horizontal
        };
        if self.all.orientation() != side {
            self.all.set_orientation(side);
            self.rows[usize::from(is_narrow)].remove(&self.search);
            self.rows[usize::from(!is_narrow)].append(&self.search);
        }
        // With large letters and long words the pages get a row of their own.
        let second = &self.rows[1];
        second.set_orientation(if need(second) - BETWEEN + EDGES.1 > width {
            gtk::Orientation::Vertical
        } else {
            gtk::Orientation::Horizontal
        });
    }
}

fn menu() -> gtk::MenuButton {
    let (new, undo, back, hours, open, copy) = (
        say("New Event"),
        say("Undo"),
        say("Take the Last Plan Back"),
        say("Planning Hours"),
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
            line("edit-undo-symbolic", &back, "", "win.plan-back"),
            line("preferences-system-time-symbolic", &hours, "", "win.planning"),
            line("document-open-symbolic", &open, "Ctrl O", "win.open"),
            line("document-save-as-symbolic", &copy, "", "win.copy"),
        ],
    )
}
