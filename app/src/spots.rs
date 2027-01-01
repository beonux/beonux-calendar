// SPDX-License-Identifier: GPL-3.0-or-later
//! The windows of an event among its fields: keep those that stand beside the calendar, open them, or forget them.

use std::cell::RefCell;
use std::rc::Rc;

use beonux_calendar_core::desk::Spot;
use beonux_look::button::wrap;
use gtk::prelude::*;

use crate::desktop;
use crate::words::say;

/// The fields for the windows.
pub struct Windows {
    /// Everything. It is only seen where windows can come back.
    pub all: gtk::Box,
    about: gtk::Label,
    open: gtk::Button,
    forget: gtk::Button,
    spots: RefCell<Vec<Spot>>,
}

impl Windows {
    /// No windows yet.
    pub fn new() -> Rc<Self> {
        let button = |name: &str| {
            let button = gtk::Button::builder().label(name).css_classes(["plain"]).build();
            wrap(&button);
            button
        };
        let keep = button(&say("Keep These Windows"));
        let label = |text: &str| gtk::Label::builder().label(text).xalign(0.0).wrap(true);
        let this = Rc::new(Self {
            all: gtk::Box::builder()
                .orientation(gtk::Orientation::Vertical)
                .visible(desktop::is_here())
                .build(),
            about: label("").build(),
            open: button(&say("Open My Windows")),
            forget: button(&say("Forget These Windows")),
            spots: RefCell::default(),
        });
        this.all.append(&label(&say("Windows")).css_classes(["quiet"]).build());
        this.all.append(&this.about);
        for button in [&keep, &this.open, &this.forget] {
            this.all.append(button);
        }
        this.open.set_action_name(Some("win.windows"));
        let weak = Rc::downgrade(&this);
        keep.connect_clicked(move |_| weak.upgrade().iter().for_each(|this| this.keep()));
        let weak = Rc::downgrade(&this);
        this.forget
            .connect_clicked(move |_| weak.upgrade().iter().for_each(|this| this.set(Vec::new())));
        this
    }

    /// Only a press reads which windows are open.
    fn keep(&self) {
        let beside = desktop::beside();
        if beside.is_empty() {
            self.about.set_label(&say("There is no other window on this desktop."));
        } else {
            self.set(beside);
        }
    }

    /// Show these windows.
    pub fn set(&self, spots: Vec<Spot>) {
        let text = if spots.is_empty() {
            say("The windows beside Calendar can come back when this begins.")
        } else {
            desktop::names(&spots)
        };
        self.about.set_label(&text);
        self.open.set_visible(!spots.is_empty());
        self.forget.set_visible(!spots.is_empty());
        self.spots.replace(spots);
    }

    /// The windows that are kept.
    pub fn get(&self) -> Vec<Spot> {
        self.spots.borrow().clone()
    }
}
