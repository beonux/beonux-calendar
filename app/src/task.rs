// SPDX-License-Identifier: GPL-3.0-or-later
//! The fields of a flexible task: optional deadline and completion state.

use std::rc::Rc;

use beonux_calendar_core::{Moment, Task, When};
use gtk::prelude::*;

use crate::edit::switch;
use crate::when::{DayField, TimeField};
use crate::words::say;

/// The fields shown when the inspector is in Task mode.
pub struct TaskFields {
    /// Everything.
    pub all: gtk::Box,
    has_due: gtk::Switch,
    day: Rc<DayField>,
    time: Rc<TimeField>,
    done_row: gtk::Box,
    is_done: gtk::Switch,
}

impl TaskFields {
    /// Fields for an optional due date and done switch.
    pub fn new() -> Rc<Self> {
        let all = gtk::Box::new(gtk::Orientation::Vertical, 5);
        let has_due = gtk::Switch::new();
        let day = DayField::new(&say("Due date"));
        let time = TimeField::new(&say("Due time"));
        let is_done = gtk::Switch::new();
        let done_row = switch(&say("Mark as done"), &is_done);
        let this = Rc::new(Self {
            all,
            has_due,
            day,
            time,
            done_row,
            is_done,
        });
        this.all.append(&switch(&say("Has a due date"), &this.has_due));
        this.all.append(&this.day.button);
        this.all.append(&this.time.all);
        this.all.append(&this.done_row);
        let weak = Rc::downgrade(&this);
        this.has_due
            .connect_active_notify(move |_| weak.upgrade().iter().for_each(|this| this.shows()));
        this
    }

    fn shows(&self) {
        let due = self.has_due.is_active();
        self.day.button.set_visible(due);
        self.time.all.set_visible(due);
    }

    /// Show this task's deadline and done state. `is_existing` controls whether "Mark as done" appears.
    pub fn set(&self, task: Option<Task>, when: When, is_existing: bool) {
        let due = task.and_then(|task| task.due);
        self.has_due.set_active(due.is_some());
        self.is_done.set_active(task.is_some_and(|task| task.is_done));
        self.done_row.set_visible(is_existing);
        let evening = || Moment::new(when.touches().1, 1_080).expect("a day has an evening");
        let due = due.unwrap_or_else(evening);
        self.day.set(due.day);
        self.time.set(due.minute);
        self.shows();
    }

    /// Show or hide the task fields.
    pub fn allow(&self, is_visible: bool) {
        self.all.set_visible(is_visible);
    }

    /// What the fields say when in Task mode.
    pub fn get(&self, is_task: bool) -> Option<Task> {
        (is_task && self.all.get_visible()).then(|| Task {
            due: self.has_due.is_active().then(|| {
                let midnight = Moment::new(self.day.get(), 0).expect("every day has a midnight");
                midnight.plus(i64::from(self.time.get()))
            }),
            is_done: self.done_row.is_visible() && self.is_done.is_active(),
            was: None,
        })
    }
}
