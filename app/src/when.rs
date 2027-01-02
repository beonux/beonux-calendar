// SPDX-License-Identifier: GPL-3.0-or-later
//! The fields for a day and for a time. Both work with a finger alone, and a time can be typed too.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use beonux_calendar_core::Day;
use beonux_look::button::round;
use beonux_look::field;
use gtk::accessible::Property;
use gtk::prelude::*;

use crate::month::set_class;
use crate::words::{clock, date, long_date, minute, month, now, say, week_begins};

type Hears = RefCell<Option<Box<dyn Fn()>>>;

fn tell(hears: &Hears) {
    hears.borrow().iter().for_each(|tell| tell());
}

/// A button that shows a day, and a month to choose another one from.
pub struct DayField {
    /// The button.
    pub button: gtk::MenuButton,
    day: Cell<Day>,
    /// Any day of the month that is open.
    page: Cell<Day>,
    head: gtk::Label,
    days: Vec<gtk::Button>,
    hears: Hears,
}

/// Buttons for the days of a month's page, in their grid.
fn six_weeks() -> (gtk::Grid, Vec<gtk::Button>) {
    let grid = gtk::Grid::builder()
        .row_homogeneous(true)
        .column_homogeneous(true)
        .build();
    let day = |at: i32| {
        let day = gtk::Button::builder().css_classes(["small-day"]).build();
        grid.attach(&day, at % 7, at / 7, 1, 1);
        day
    };
    let days = (0..42).map(day).collect();
    (grid, days)
}

impl DayField {
    /// A field with this name for a screen reader.
    pub fn new(name: &str) -> Rc<Self> {
        let head = gtk::Label::builder()
            .hexpand(true)
            .css_classes(["heading"])
            .accessible_role(gtk::AccessibleRole::Heading)
            .build();
        let (grid, days) = six_weeks();
        let (back, on) = (
            round("go-previous-symbolic", &say("Month before")),
            round("go-next-symbolic", &say("Next month")),
        );
        let top = gtk::Box::new(gtk::Orientation::Horizontal, 5);
        for part in [back.upcast_ref::<gtk::Widget>(), head.upcast_ref(), on.upcast_ref()] {
            top.append(part);
        }
        let all = gtk::Box::new(gtk::Orientation::Vertical, 5);
        all.append(&top);
        all.append(&grid);
        let popover = gtk::Popover::builder()
            .child(&all)
            .has_arrow(false)
            .css_classes(["lines"])
            .build();
        let button = gtk::MenuButton::builder()
            .popover(&popover)
            .css_classes(["choice"])
            .hexpand(true)
            .build();
        button.set_tooltip_text(Some(name));
        let today = now().day;
        let this = Rc::new(Self {
            button,
            day: Cell::new(today),
            page: Cell::new(today),
            head,
            days,
            hears: RefCell::default(),
        });
        this.hear([(back, -1), (on, 1)]);
        this.set(today);
        this
    }

    fn hear(self: &Rc<Self>, turns: [(gtk::Button, i64); 2]) {
        for (button, months) in turns {
            let weak = Rc::downgrade(self);
            button.connect_clicked(move |_| weak.upgrade().iter().for_each(|this| this.turn(months)));
        }
        for (at, button) in self.days.iter().enumerate() {
            let weak = Rc::downgrade(self);
            button.connect_clicked(move |_| {
                weak.upgrade().iter().for_each(|this| {
                    this.set(this.page.get().month_page(week_begins())[at]);
                    this.button.popdown();
                    tell(&this.hears);
                });
            });
        }
    }

    /// The day that it shows.
    pub fn get(&self) -> Day {
        self.day.get()
    }

    /// Show this day.
    pub fn set(&self, day: Day) {
        self.day.set(day);
        let year = day.date().year;
        self.button.set_label(&format!("{} {year}", date(day)));
        self.button
            .update_property(&[Property::Label(&long_date(day, now().day))]);
        self.page.set(day);
        self.draw();
    }

    /// Hear when a person has chosen another one.
    pub fn listen(&self, hears: impl Fn() + 'static) {
        self.hears.replace(Some(Box::new(hears)));
    }

    fn turn(&self, months: i64) {
        self.page.set(
            self.page
                .get()
                .month_start()
                .plus_months(months)
                .unwrap_or(self.page.get()),
        );
        self.draw();
    }

    fn draw(&self) {
        let (page, today) = (self.page.get(), now().day);
        self.head.set_label(&month(page));
        for (button, day) in self.days.iter().zip(page.month_page(week_begins())) {
            button.set_label(&day.date().day.to_string());
            button.update_property(&[Property::Label(&long_date(day, today))]);
            set_class(button, "other", day.month_start() != page.month_start());
            set_class(button, "today", day == today);
            set_class(button, "chosen", day == self.day.get());
        }
    }
}

/// A time between two buttons that move it by a quarter of an hour.
pub struct TimeField {
    /// All three.
    pub all: gtk::Box,
    text: gtk::Entry,
    minute: Cell<u16>,
    hears: Hears,
}

impl TimeField {
    /// A field with this name for a screen reader.
    pub fn new(name: &str) -> Rc<Self> {
        let text = field::field("", name);
        EntryExt::set_alignment(&text, 0.5);
        text.add_css_class("clock");
        text.set_width_chars(5);
        text.set_max_width_chars(8);
        text.set_tooltip_text(Some(name));
        let all = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        let (less, more) = (
            round("list-remove-symbolic", &say("A quarter of an hour earlier")),
            round("list-add-symbolic", &say("A quarter of an hour later")),
        );
        for part in [less.upcast_ref::<gtk::Widget>(), text.upcast_ref(), more.upcast_ref()] {
            all.append(part);
        }
        let this = Rc::new(Self {
            all,
            text,
            minute: Cell::new(0),
            hears: RefCell::default(),
        });
        this.hear([(less, -1), (more, 1)]);
        this
    }

    fn hear(self: &Rc<Self>, steps: [(gtk::Button, i32); 2]) {
        for (button, step) in steps {
            let weak = Rc::downgrade(self);
            button.connect_clicked(move |_| weak.upgrade().iter().for_each(|this| this.step(step)));
        }
        let weak = Rc::downgrade(self);
        self.text.connect_activate(move |text| match minute(&text.text()) {
            Some(_) => weak.upgrade().iter().for_each(|this| this.typed()),
            None => field::refuse(text),
        });
        let leaves = gtk::EventControllerFocus::new();
        let weak = Rc::downgrade(self);
        leaves.connect_leave(move |_| weak.upgrade().iter().for_each(|this| this.typed()));
        self.text.add_controller(leaves);
    }

    /// The minute that it shows.
    pub fn get(&self) -> u16 {
        // What is typed counts, also before the field is left.
        minute(&self.text.text()).unwrap_or(self.minute.get())
    }

    /// Show this minute.
    pub fn set(&self, minute: u16) {
        self.minute.set(minute);
        self.text.set_text(&clock(minute));
        self.text.remove_css_class("wrong");
    }

    /// Hear when a person has changed it.
    pub fn listen(&self, hears: impl Fn() + 'static) {
        self.hears.replace(Some(Box::new(hears)));
    }

    /// To the next full quarter. Midnight comes after the last one.
    fn step(&self, step: i32) {
        let now = i32::from(self.get());
        let quarter = if step > 0 { now / 15 + 1 } else { (now + 14) / 15 - 1 };
        self.set((quarter.rem_euclid(96) * 15) as u16);
        tell(&self.hears);
    }

    /// A time that cannot be read becomes the one from before, once the person has left the field.
    fn typed(&self) {
        let new = self.get();
        let changed = new != self.minute.get();
        self.set(new);
        if changed {
            tell(&self.hears);
        }
    }
}
