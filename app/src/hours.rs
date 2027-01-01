// SPDX-License-Identifier: GPL-3.0-or-later
//! Where a person says when something may be planned. Each change counts at once.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use beonux_calendar_core::Hours;
use gtk::accessible::Property;
use gtk::prelude::*;

use crate::day::heading;
use crate::edit::switch;
use crate::rules::Rules;
use crate::when::TimeField;
use crate::words::{WEEKDAYS, say, week_begins};

/// So many days stand in one line.
const ROW: i32 = 4;

/// The page.
pub struct Planning {
    /// Everything.
    pub all: gtk::Box,
    from: Rc<TimeField>,
    to: Rc<TimeField>,
    /// The days of the week as the person begins it, each with its bit.
    days: Vec<(gtk::ToggleButton, u8)>,
    free: gtk::Switch,
    /// While it shows something, nobody has pressed anything.
    is_shown: Cell<bool>,
    hears: RefCell<Option<Box<dyn Fn()>>>,
}

impl Planning {
    /// A page that shows nothing yet.
    pub fn new() -> Rc<Self> {
        let this = Rc::new(Self {
            all: gtk::Box::new(gtk::Orientation::Vertical, 8),
            from: TimeField::new(&say("Planning begins at")),
            to: TimeField::new(&say("Planning ends at")),
            days: days(),
            free: gtk::Switch::new(),
            is_shown: Cell::new(false),
            hears: RefCell::default(),
        });
        this.build();
        this.listen_to_the_parts();
        this
    }

    fn build(&self) {
        let head = heading();
        head.set_label(&say("Planning Hours"));
        let text = |text: &str| {
            let label = gtk::Label::builder().label(text).xalign(0.0).wrap(true);
            label.css_classes(["quiet"]).build()
        };
        let fields = gtk::Box::new(gtk::Orientation::Vertical, 5);
        fields.append(&head);
        fields.append(&text(&say(
            "A plan uses only these hours. What has a fixed time never moves.",
        )));
        for (name, field) in [(say("From"), &self.from), (say("Until"), &self.to)] {
            fields.append(&text(&name));
            fields.append(&field.all);
        }
        let week = gtk::Grid::builder()
            .column_homogeneous(true)
            .column_spacing(5)
            .row_spacing(5)
            .css_classes(["weekdays"])
            .build();
        for (at, (day, _)) in self.days.iter().enumerate() {
            week.attach(day, at as i32 % ROW, at as i32 / ROW, 1, 1);
        }
        fields.append(&week);
        fields.append(&switch(&say("Move my tasks without asking"), &self.free));
        let room = gtk::ScrolledWindow::builder()
            .child(&fields)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vexpand(true)
            .build();
        self.all.append(&room);
        let done = gtk::Button::builder()
            .label(say("Done"))
            .action_name("win.cancel")
            .css_classes(["main"])
            .build();
        self.all.append(&done);
    }

    fn listen_to_the_parts(self: &Rc<Self>) {
        let tell = || {
            let weak = Rc::downgrade(self);
            move || weak.upgrade().iter().for_each(|this| this.tell())
        };
        self.from.listen(tell());
        self.to.listen(tell());
        for (day, _) in &self.days {
            let tell = tell();
            day.connect_toggled(move |_| tell());
        }
        let tell = tell();
        self.free.connect_active_notify(move |_| tell());
    }

    fn tell(&self) {
        if !self.is_shown.get() {
            self.hears.borrow().iter().for_each(|hears| hears());
        }
    }

    /// Hear when a person has changed something.
    pub fn listen(&self, hears: impl Fn() + 'static) {
        self.hears.replace(Some(Box::new(hears)));
    }

    /// Show these rules.
    pub fn show(&self, rules: Rules) {
        self.is_shown.set(true);
        self.from.set(rules.hours.from);
        // Midnight is the end of a day here.
        self.to.set(rules.hours.to % 1_440);
        for (button, day) in &self.days {
            button.set_active(rules.hours.days & day != 0);
        }
        self.free.set_active(rules.is_free);
        self.is_shown.set(false);
    }

    /// What the page says. An end before the beginning is midnight.
    pub fn read(&self) -> Rules {
        let (from, to) = (self.from.get(), self.to.get());
        let days = self.days.iter().filter(|(button, _)| button.is_active());
        Rules {
            hours: Hours {
                from,
                to: if to > from { to } else { 1_440 },
                days: days.map(|(_, day)| day).sum(),
            },
            is_free: self.free.is_active(),
        }
    }
}

fn days() -> Vec<(gtk::ToggleButton, u8)> {
    let day = |at: u32| {
        let weekday = (week_begins() + at) % 7;
        let name = say(WEEKDAYS[weekday as usize]);
        let short: String = name.chars().take(3).collect();
        let button = gtk::ToggleButton::builder()
            .label(short)
            .tooltip_text(&name)
            .css_classes(["plain"])
            .build();
        button.update_property(&[Property::Label(&name)]);
        (button, 1 << weekday)
    };
    (0..7).map(day).collect()
}
