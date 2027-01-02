// SPDX-License-Identifier: GPL-3.0-or-later
//! Which page is shown: a full-bleed day, a week, a month, or a year. The side panel appears only when editing,
//! searching, or setting planning hours.

use std::rc::Rc;
use std::time::Duration;

use beonux_calendar_core::Day;
use gtk::glib;
use gtk::prelude::*;

use super::{SLIM, Window};

/// Below this width the name of the day is short.
const MEDIUM: i32 = 612;

/// A second press of the same finger is over after this, as GTK counts.
const PRESS: Duration = Duration::from_millis(400);

/// What the window shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum View {
    /// The hours of one day, full bleed.
    Day,
    /// Seven days, or three in a narrow window.
    Week,
    /// Six weeks.
    Month,
    /// Twelve months of the year.
    Year,
}

impl View {
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Day => "Day",
            Self::Week => "Week",
            Self::Month => "Month",
            Self::Year => "Year",
        }
    }
}

/// Each page, and its action.
pub(super) const VIEWS: [(&str, View); 4] = [
    ("day", View::Day),
    ("week", View::Week),
    ("month", View::Month),
    ("year", View::Year),
];

impl Window {
    /// Show this page.
    pub(super) fn view(self: &Rc<Self>, view: View) {
        self.view.set(view);
        self.bar.set_view_name(view.name());
        for (name, other) in VIEWS {
            self.window.change_action_state(name, &(other == view).to_variant());
        }
        let page = match view {
            View::Day | View::Week => "week",
            View::Month => "month",
            View::Year => "year",
        };
        self.page.set_visible_child_name(page);
        self.arrange();
        self.show();
    }

    /// A day of the week, month or year is pressed: show it alone.
    pub(super) fn open_day(self: &Rc<Self>, day: Day) {
        self.chosen.set(day);
        self.bar.popdown_date();
        self.side.set_visible_child_name("day");
        self.view(View::Day);
        // The second press of two would go to whatever is there now.
        self.both.set_can_target(false);
        let both = self.both.downgrade();
        glib::timeout_add_local_once(PRESS, move || {
            both.upgrade().iter().for_each(|both| both.set_can_target(true));
        });
    }

    /// A month of the year is pressed: open Month view on it.
    pub(super) fn open_month(self: &Rc<Self>, day: Day) {
        self.chosen.set(day);
        self.side.set_visible_child_name("day");
        self.view(View::Month);
    }

    /// Go so many pages on.
    pub(super) fn turn(self: &Rc<Self>, pages: i64) {
        let chosen = self.chosen.get();
        let day = match self.view.get() {
            View::Month => shift_months(chosen, pages),
            View::Year => shift_months(chosen, pages * 12),
            View::Day | View::Week => chosen.plus(pages * self.week.days()),
        };
        self.choose(day);
    }

    /// Write over the page which day it shows. A window of this width may only have room for the short form.
    pub(super) fn name(&self, width: i32) {
        let is_short = (1..MEDIUM).contains(&width);
        let is_alone = self.view.get() == View::Day;
        let text = crate::words::heading(self.chosen.get(), crate::words::now().day, is_alone, is_short);
        self.title.set_label(&text);
        // Another day can have a longer name, and the bar must still fit.
        if width > 0 {
            self.bar.fit(width);
        }
    }

    /// Something stands beside the page only while editing, searching, or setting planning hours.
    pub(super) fn arrange(self: &Rc<Self>) {
        let (writes, searches) = (self.has_fields(), self.search.get_visible());
        let is_day = self.view.get() == View::Day;
        self.beside.set_visible(writes || searches);
        self.week.take(if is_day { 1 } else { 7 });
        self.least.set(None);
        if self.window.width() > 0 {
            self.fit(self.window.width());
        }
    }

    /// The fields of an event, or the planning hours.
    fn has_fields(&self) -> bool {
        self.side.visible_child_name().is_some_and(|name| name != "day")
    }

    /// The least width in which the page and the inspector stand beside each other.
    fn least(&self) -> i32 {
        if self.least.get().is_none() {
            self.lay(gtk::Orientation::Horizontal);
        }
        if self.both.orientation() == gtk::Orientation::Horizontal {
            let room = self.both.measure(gtk::Orientation::Horizontal, -1).0;
            self.least.set(Some(room.max(600)));
        }
        self.least.get().unwrap_or(600)
    }

    /// Put the parts beside or below each other.
    fn lay(&self, side: gtk::Orientation) {
        let is_narrow = side == gtk::Orientation::Vertical;
        let showing_side = self.has_fields() || self.search.get_visible();
        self.both.set_orientation(side);
        // In a narrow window an open inspector or search takes the full window.
        self.page.set_visible(!is_narrow || !showing_side);
        self.list.head.set_visible(self.search.get_visible());
    }

    /// The window has this width now.
    pub(super) fn fit(self: &Rc<Self>, width: i32) {
        let is_narrow = width < self.least();
        let side = if is_narrow {
            gtk::Orientation::Vertical
        } else {
            gtk::Orientation::Horizontal
        };
        self.lay(side);
        self.bar.name_week(is_narrow, self.view.get() == View::Week);
        self.name(width);
        if width < SLIM {
            self.window.add_css_class("slim");
        } else {
            self.window.remove_css_class("slim");
        }
        let days = match self.view.get() {
            View::Day => 1,
            _ if is_narrow => 3,
            _ => 7,
        };
        self.week.take(days);
        let other_days = self.shown.replace(days) != days;
        if self.month.measure() || other_days {
            self.show();
        }
    }
}

/// Shift a day by `months`, clamping to the last day of a shorter month.
fn shift_months(chosen: Day, months: i64) -> Day {
    let first = chosen.month_start().plus_months(months).unwrap_or(chosen);
    let after = first.plus_months(1).unwrap_or(first.plus(31));
    first.plus(i64::from(chosen.date().day) - 1).min(after.plus(-1))
}

/// Pages of which one is seen.
pub(super) fn stack(pages: &[(&str, &gtk::Box)]) -> gtk::Stack {
    let stack = gtk::Stack::builder().vhomogeneous(false).hhomogeneous(false).build();
    for (name, page) in pages {
        stack.add_named(*page, Some(name));
    }
    stack
}

/// The page, and what stands beside it.
pub(super) fn body(page: &gtk::Stack, beside: &gtk::ScrolledWindow) -> gtk::Box {
    let body = gtk::Box::builder().spacing(13).vexpand(true);
    let body = body.css_classes(["body"]).build();
    body.append(page);
    body.append(beside);
    body
}

/// The field of the search. It comes when somebody asks for it.
pub(super) fn search() -> gtk::SearchEntry {
    let search = gtk::SearchEntry::builder().placeholder_text(crate::words::say("Search"));
    search.css_classes(["field"]).visible(false).build()
}

/// What stands beside the page while editing, searching, or setting planning hours.
pub(super) fn beside(search: &gtk::SearchEntry, side: &gtk::Stack) -> gtk::ScrolledWindow {
    let beside = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(8)
        .css_classes(["beside"])
        .build();
    beside.append(search);
    beside.append(side);
    gtk::ScrolledWindow::builder()
        .child(&beside)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .propagate_natural_height(true)
        .hexpand(false)
        .build()
}

/// The window around its parts.
pub(super) fn framed(app: &gtk::Application, parts: &[&gtk::Box]) -> gtk::ApplicationWindow {
    let all = gtk::Box::new(gtk::Orientation::Vertical, 0);
    for part in parts {
        all.append(*part);
    }
    let room = gtk::ScrolledWindow::builder()
        .child(&all)
        .hscrollbar_policy(gtk::PolicyType::External)
        .vscrollbar_policy(gtk::PolicyType::Never)
        .build();
    gtk::ApplicationWindow::builder()
        .application(app)
        .title(crate::words::say("Calendar"))
        .default_width(super::SIZE.0)
        .default_height(super::SIZE.1)
        .decorated(false)
        .child(&room)
        .css_classes(["beonux"])
        .build()
}
