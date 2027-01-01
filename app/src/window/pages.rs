// SPDX-License-Identifier: GPL-3.0-or-later
//! Which page is shown, and what stands beside it: a day with the small month, a week, or a month. The last two have
//! the whole width, until an event is written or a search is open.

use std::rc::Rc;
use std::time::Duration;

use beonux_calendar_core::Day;
use gtk::glib;
use gtk::prelude::*;

use super::{SLIM, Window};

/// A second press of the same finger is over after this, as GTK counts.
const PRESS: Duration = Duration::from_millis(400);

/// What the window shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum View {
    /// The hours of one day.
    Day,
    /// Seven days, or three in a narrow window.
    Week,
    /// Six weeks.
    Month,
}

/// Each page, and its action.
pub(super) const VIEWS: [(&str, View); 3] = [("day", View::Day), ("week", View::Week), ("month", View::Month)];

impl Window {
    /// Show this page.
    pub(super) fn view(self: &Rc<Self>, view: View) {
        self.view.set(view);
        for (name, other) in VIEWS {
            self.window.change_action_state(name, &(other == view).to_variant());
        }
        // A day and a week are the same page with another number of days.
        let page = if view == View::Month { "month" } else { "week" };
        self.page.set_visible_child_name(page);
        self.arrange();
        self.show();
    }

    /// A day of the week or of the large month is pressed: show it alone.
    pub(super) fn open_day(self: &Rc<Self>, day: Day) {
        self.chosen.set(day);
        self.side.set_visible_child_name("day");
        self.view(View::Day);
        // The second press of two would go to whatever is there now.
        self.both.set_can_target(false);
        let both = self.both.downgrade();
        glib::timeout_add_local_once(PRESS, move || {
            both.upgrade().iter().for_each(|both| both.set_can_target(true));
        });
    }

    /// Go so many pages on.
    pub(super) fn turn(self: &Rc<Self>, pages: i64) {
        let chosen = self.chosen.get();
        let day = if self.view.get() == View::Month {
            // A shorter month has its last day instead.
            let first = chosen.month_start().plus_months(pages).unwrap_or(chosen);
            let after = first.plus_months(1).unwrap_or(first.plus(31));
            first.plus(i64::from(chosen.date().day) - 1).min(after.plus(-1))
        } else {
            chosen.plus(pages * self.week.days())
        };
        self.choose(day);
    }

    /// Something else stands beside the page, or nothing. What fits is measured anew.
    pub(super) fn arrange(self: &Rc<Self>) {
        let (writes, searches) = (self.has_fields(), self.search.is_visible());
        let is_day = self.view.get() == View::Day;
        self.beside.set_visible(is_day || writes || searches);
        // The fields need the height.
        self.small.all.set_visible(is_day && !searches && !writes);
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

    /// The least width in which all stands beside each other. It counts while it does, and is kept after that.
    fn least(&self) -> i32 {
        if self.least.get().is_none() {
            self.lay(gtk::Orientation::Horizontal);
        }
        if self.both.orientation() == gtk::Orientation::Horizontal {
            let room = self.both.measure(gtk::Orientation::Horizontal, -1).0;
            self.least.set(Some(room));
        }
        self.least.get().unwrap_or_default()
    }

    /// Put the parts beside or below each other.
    fn lay(&self, side: gtk::Orientation) {
        let is_narrow = side == gtk::Orientation::Vertical;
        let is_day = self.view.get() == View::Day;
        self.both.set_orientation(side);
        // In a narrow window the small month with its list is the day, and an event that is written has all the room.
        self.page.set_visible(!is_narrow || !(is_day || self.has_fields()));
        self.list
            .head
            .set_visible(is_narrow || !is_day || self.search.is_visible());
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
        self.bar.fit(width);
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
