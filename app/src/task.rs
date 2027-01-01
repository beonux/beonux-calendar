// SPDX-License-Identifier: GPL-3.0-or-later
//! The fields that make an event a task: whether a plan may move it, until when it has to be done, and that it is.

use std::rc::Rc;

use beonux_calendar_core::{Moment, Task, When};
use gtk::prelude::*;

use crate::edit::switch;
use crate::when::{DayField, TimeField};
use crate::words::say;

/// The fields of a task.
pub struct TaskFields {
    /// Everything.
    pub all: gtk::Box,
    may_move: gtk::Switch,
    more: gtk::Box,
    has_due: gtk::Switch,
    day: Rc<DayField>,
    time: Rc<TimeField>,
    is_done: gtk::Switch,
}

impl TaskFields {
    /// Fields for an event that is no task.
    pub fn new() -> Rc<Self> {
        let column = || gtk::Box::new(gtk::Orientation::Vertical, 0);
        let this = Rc::new(Self {
            all: column(),
            may_move: gtk::Switch::new(),
            more: column(),
            has_due: gtk::Switch::new(),
            day: DayField::new(&say("Day on which it is due")),
            time: TimeField::new(&say("Time at which it is due")),
            is_done: gtk::Switch::new(),
        });
        this.all.append(&switch(&say("A plan may move it"), &this.may_move));
        this.all.append(&this.more);
        this.more
            .append(&switch(&say("It has to be done by a day"), &this.has_due));
        this.more.append(&this.day.button);
        this.more.append(&this.time.all);
        this.more.append(&switch(&say("I have done it"), &this.is_done));
        for part in [&this.may_move, &this.has_due] {
            let weak = Rc::downgrade(&this);
            part.connect_active_notify(move |_| weak.upgrade().iter().for_each(|this| this.shows()));
        }
        this
    }

    /// Only the fields that mean something are seen.
    fn shows(&self) {
        self.more.set_visible(self.may_move.is_active());
        self.day.button.set_visible(self.has_due.is_active());
        self.time.all.set_visible(self.has_due.is_active());
    }

    /// Show this task, or that the event at this time is none.
    pub fn set(&self, task: Option<Task>, when: When) {
        let due = task.and_then(|task| task.due);
        self.may_move.set_active(task.is_some());
        self.has_due.set_active(due.is_some());
        self.is_done.set_active(task.is_some_and(|task| task.is_done));
        // Should the person want a date, it is the evening of that day.
        let evening = || Moment::new(when.touches().1, 1_080).expect("a day has an evening");
        let due = due.unwrap_or_else(evening);
        self.day.set(due.day);
        self.time.set(due.minute);
        self.shows();
    }

    /// An event for whole days, or one that comes back, is no task.
    pub fn allow(&self, is_allowed: bool) {
        self.all.set_visible(is_allowed);
    }

    /// What the fields say.
    pub fn get(&self) -> Option<Task> {
        let is_task = self.may_move.is_active() && self.all.get_visible();
        is_task.then(|| Task {
            due: self.has_due.is_active().then(|| {
                let midnight = Moment::new(self.day.get(), 0).expect("every day has a midnight");
                midnight.plus(i64::from(self.time.get()))
            }),
            is_done: self.is_done.is_active(),
            was: None,
        })
    }
}
