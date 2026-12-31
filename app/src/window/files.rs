// SPDX-License-Identifier: GPL-3.0-or-later
//! Files that a person opens, and copies that they save.

use std::rc::Rc;

use beonux_calendar_core::write;
use gtk::gio;
use gtk::prelude::*;

use super::Window;
use crate::store::others;
use crate::words::{now, say};

impl Window {
    /// A calendar file that somebody sent. Its events are added after a yes.
    pub fn offer(self: &Rc<Self>, file: &gio::File) {
        let weak = Rc::downgrade(self);
        file.load_contents_async(gio::Cancellable::NONE, move |read| {
            let Some(this) = weak.upgrade() else { return };
            let found = read.ok().and_then(|(bytes, _)| others(&bytes).ok());
            match found.filter(|calendar| !calendar.events.is_empty()) {
                Some(calendar) => {
                    let text = say(&format!("This file has {} events.", calendar.events.len()));
                    this.offered.replace(Some(calendar));
                    this.note.say(&text, Some((&say("Add Them"), "win.take")));
                }
                None => this.note.say(&say("There is no event in this file."), None),
            }
        });
    }

    /// Add the events that wait.
    pub(super) fn take(self: &Rc<Self>) {
        let Some(new) = self.offered.take() else { return };
        let day = new.events[0].when.touches().0;
        let kept = self
            .store
            .change(|calendar| new.events.into_iter().for_each(|event| calendar.put(event)));
        self.after(kept, &say("Added."), day);
    }

    pub(super) fn open_file(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        dialog().open(Some(&self.window), gio::Cancellable::NONE, move |chosen| {
            weak.upgrade()
                .iter()
                .zip(&chosen.ok())
                .for_each(|(this, file)| this.offer(file));
        });
    }

    pub(super) fn save_copy(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        let dialog = dialog();
        dialog.set_initial_name(Some("calendar.ics"));
        dialog.save(Some(&self.window), gio::Cancellable::NONE, move |chosen| {
            weak.upgrade()
                .iter()
                .zip(&chosen.ok())
                .for_each(|(this, file)| this.copy_to(file));
        });
    }

    /// Write all events into a file of the person.
    fn copy_to(self: &Rc<Self>, file: &gio::File) {
        let text = self.store.with(|calendar| write(calendar, now()));
        let done = file.replace_contents(
            text.as_bytes(),
            None,
            false,
            gio::FileCreateFlags::PRIVATE,
            gio::Cancellable::NONE,
        );
        let said = if done.is_ok() {
            say("The copy is saved.")
        } else {
            say("Your change could not be saved. Your other events are safe. Try again.")
        };
        self.note.say(&said, None);
    }
}

fn dialog() -> gtk::FileDialog {
    let filter = gtk::FileFilter::new();
    filter.set_name(Some(&say("Calendar files")));
    filter.add_mime_type("text/calendar");
    filter.add_suffix("ics");
    gtk::FileDialog::builder().modal(true).default_filter(&filter).build()
}
