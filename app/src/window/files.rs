// SPDX-License-Identifier: GPL-3.0-or-later
//! Files that a person opens, and copies that they save.

use std::cell::RefCell;
use std::rc::Rc;

use beonux_calendar_core::{LARGEST, write};
use gtk::prelude::*;
use gtk::{gio, glib};

use super::Window;
use crate::store::others;
use crate::words::{now, say};

impl Window {
    /// A calendar file that somebody sent. Its events are added after a yes.
    pub fn offer(self: &Rc<Self>, file: &gio::File) {
        let weak = Rc::downgrade(self);
        load_offer_bytes(file, move |bytes| {
            let Some(this) = weak.upgrade() else { return };
            let found = bytes.and_then(|bytes| others(&bytes).ok());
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
        let kept = self.store.change(|calendar| calendar.take(new));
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
        self.note.say(&save_copy_text(file, &text), None);
    }
}

fn save_copy_text(file: &gio::File, text: &str) -> String {
    let done = file.replace_contents(
        text.as_bytes(),
        None,
        false,
        gio::FileCreateFlags::PRIVATE,
        gio::Cancellable::NONE,
    );
    if done.is_ok() {
        say("The copy is saved.")
    } else {
        say("Your change could not be saved. Your other events are safe. Try again.")
    }
}

fn dialog() -> gtk::FileDialog {
    let filter = gtk::FileFilter::new();
    filter.set_name(Some(&say("Calendar files")));
    filter.add_mime_type("text/calendar");
    filter.add_suffix("ics");
    gtk::FileDialog::builder().modal(true).default_filter(&filter).build()
}

const CHUNK: usize = 64 * 1024;

fn finish<F: FnOnce(Option<Vec<u8>>)>(done: &RefCell<Option<F>>, value: Option<Vec<u8>>) {
    if let Some(call) = done.take() {
        call(value);
    }
}

/// Read at most `LARGEST + 1` bytes so huge or endless files never fill memory.
fn load_offer_bytes(file: &gio::File, done: impl FnOnce(Option<Vec<u8>>) + 'static) {
    let done = RefCell::new(Some(done));
    file.read_async(
        glib::Priority::DEFAULT,
        gio::Cancellable::NONE,
        move |opened| match opened {
            Ok(stream) => read_chunk(stream, Vec::new(), done),
            Err(_) => finish(&done, None),
        },
    );
}

fn read_chunk(
    stream: gio::FileInputStream,
    mut bytes: Vec<u8>,
    done: RefCell<Option<impl FnOnce(Option<Vec<u8>>) + 'static>>,
) {
    let ask = (LARGEST + 1).saturating_sub(bytes.len()).min(CHUNK);
    let next = stream.clone();
    stream.read_bytes_async(ask, glib::Priority::DEFAULT, gio::Cancellable::NONE, move |read| {
        let Ok(chunk) = read else {
            return finish(&done, None);
        };
        if chunk.is_empty() {
            return finish(&done, Some(bytes));
        }
        bytes.extend_from_slice(&chunk);
        if bytes.len() > LARGEST {
            finish(&done, None);
        } else {
            read_chunk(next, bytes, done);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    fn read_file(path: &std::path::Path) -> Option<usize> {
        let ctx = glib::MainContext::default();
        let _guard = ctx.acquire().unwrap();
        let got: Rc<Cell<Option<Option<usize>>>> = Rc::new(Cell::new(None));
        let slot = got.clone();
        load_offer_bytes(&gio::File::for_path(path), move |bytes| {
            slot.set(Some(bytes.map(|b| b.len())));
        });
        while got.get().is_none() {
            ctx.iteration(true);
        }
        got.get().unwrap()
    }

    #[test]
    fn offer_read_stops_at_limit() {
        let dir = std::env::temp_dir().join(format!("beonux-calendar-offer-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let big = dir.join("big.ics");
        std::fs::write(&big, vec![b' '; LARGEST + 4096]).unwrap();
        assert_eq!(read_file(&big), None, "files over 32 MiB stop reading");
        let small = dir.join("small.ics");
        std::fs::write(&small, b"hello").unwrap();
        assert_eq!(read_file(&small), Some(5));
        assert_eq!(read_file(&dir.join("missing.ics")), None);
        assert_eq!(read_file(std::path::Path::new("/dev/zero")), None);
        // Save copy reports success on writable file and safe error on unwritable path.
        let copy = dir.join("copy.ics");
        assert_eq!(
            save_copy_text(&gio::File::for_path(&copy), "BEGIN:VCALENDAR\r\n"),
            say("The copy is saved.")
        );
        assert!(save_copy_text(&gio::File::for_path(&dir), "x").contains("could not be saved"));
        // Dialog builds with Calendar files filter.
        assert!(gtk::init().is_ok());
        assert!(dialog().default_filter().is_some());
        // Calling finish twice invokes the callback at most once.
        let calls = Cell::new(0_usize);
        let slot = RefCell::new(Some(|_| calls.set(calls.get() + 1)));
        finish(&slot, None);
        finish(&slot, None);
        assert_eq!(calls.get(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
