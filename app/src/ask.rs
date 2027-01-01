// SPDX-License-Identifier: GPL-3.0-or-later
//! The line at the foot of the window. A person types what they want to do, and reads what was understood before
//! anything is kept.

use std::rc::Rc;

use beonux_calendar_core::{Day, Moment, When, Wish, understand};
use beonux_look::button::round;
use beonux_look::field;
use gtk::prelude::*;

use crate::words::{clock, colon, long_date, now, say, time, tongue};

/// The line, and what it has understood.
pub struct Ask {
    /// Everything.
    pub all: gtk::Box,
    /// Where a person types.
    pub entry: gtk::Entry,
    about: gtk::Label,
    add: gtk::Button,
}

impl Ask {
    /// An empty line.
    pub fn new() -> Rc<Self> {
        let entry = field::field(
            &say("Example: 2 hours for the report by Friday"),
            &say("What would you like to do?"),
        );
        entry.set_hexpand(true);
        let about = gtk::Label::builder()
            .xalign(0.0)
            .wrap(true)
            .css_classes(["quiet"])
            .visible(false)
            .build();
        let add = gtk::Button::builder()
            .label(say("Add"))
            .action_name("win.ask")
            .css_classes(["main"])
            .valign(gtk::Align::Center)
            .visible(false)
            .build();
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        // Whoever would rather fill in fields has them here.
        let fields = round("list-add-symbolic", &say("New Event"));
        fields.set_action_name(Some("win.new"));
        row.append(&fields);
        row.append(&entry);
        row.append(&add);
        let all = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(5)
            .css_classes(["ask"])
            .build();
        all.append(&about);
        all.append(&row);
        let this = Rc::new(Self { all, entry, about, add });
        let weak = Rc::downgrade(&this);
        this.entry
            .connect_changed(move |_| weak.upgrade().iter().for_each(|this| this.tell()));
        this.entry.connect_activate(|entry| {
            // The window has this action as long as it is there.
            let _ = entry.activate_action("win.ask", None);
        });
        this
    }

    /// What the line says now.
    pub fn wish(&self) -> Option<Wish> {
        understand(&self.entry.text(), now(), tongue())
    }

    /// Say what was understood.
    fn tell(&self) {
        let wish = self.wish();
        let about = match &wish {
            Some(wish) => about(wish, now().day),
            None => say("Include when it is or how long it takes."),
        };
        self.about.set_label(&about);
        self.about.set_visible(!self.entry.text().trim().is_empty());
        self.add.set_visible(wish.is_some());
    }

    /// While a plan waits for its answer, the line says nothing and has no button.
    pub fn wait(&self, is_waiting: bool) {
        self.tell();
        if is_waiting {
            self.about.set_visible(false);
            self.add.set_visible(false);
        }
    }

    /// Nobody understood the line. The next letter takes the mark away.
    pub fn refuse(&self) {
        if !self.entry.text().trim().is_empty() {
            field::refuse(&self.entry);
        }
    }

    /// Ready for the next thing.
    pub fn clear(&self) {
        self.entry.set_text("");
    }
}

/// What a wish is, in a sentence.
fn about(wish: &Wish, today: Day) -> String {
    let (title, rest) = match wish {
        Wish::Event { title, when } => (title, moment(*when, today)),
        Wish::Task { title, long, due, .. } => {
            let long = length(*long);
            let text = match due {
                Some(due) => format!("{long} by {}. Calendar will find a time.", until(*due, today)),
                None => format!("{long}. Calendar will find a time."),
            };
            (title, say(&text))
        }
    };
    format!("{title}{}{rest}", colon())
}

/// The day on which something is due, with its time. Midnight belongs to the day that ends with it.
pub fn until(due: Moment, today: Day) -> String {
    match due.minute {
        0 => long_date(due.day.plus(-1), today),
        minute => format!("{}, {}", long_date(due.day, today), clock(minute)),
    }
}

/// `45 min`, `2 h` or `1 h 30`.
pub fn length(minutes: i64) -> String {
    match (minutes / 60, minutes % 60) {
        (0, minutes) => format!("{minutes} min"),
        (hours, 0) => format!("{hours} h"),
        (hours, minutes) => format!("{hours} h {minutes:02}"),
    }
}

/// When something is, with its day.
pub fn moment(when: When, today: Day) -> String {
    let day = when.touches().0;
    format!("{}, {}", long_date(day, today), time(when, day))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_was_understood_is_said() {
        let monday = Day::new(2027, 1, 4).unwrap();
        let at = |day: i64, minute| Moment::new(monday.plus(day), minute).unwrap();
        let task = |long, due| Wish::Task {
            title: "Report".into(),
            long,
            from: at(0, 0),
            due,
        };
        let lunch = When::times(at(1, 780), at(1, 840));
        let lunch = Wish::Event {
            title: "Lunch".into(),
            when: lunch,
        };
        for (wish, wanted) in [
            (lunch, "Lunch: Tuesday 5 January, 13:00 – 14:00"),
            (task(45, None), "Report: 45 min. Calendar will find a time."),
            (
                task(120, Some(at(5, 0))),
                "Report: 2 h by Friday 8 January. Calendar will find a time.",
            ),
            (
                task(65, Some(at(4, 720))),
                "Report: 1 h 05 by Friday 8 January, 12:00. Calendar will find a time.",
            ),
        ] {
            assert_eq!(about(&wish, monday), wanted);
        }
    }
}
