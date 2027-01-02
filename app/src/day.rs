// SPDX-License-Identifier: GPL-3.0-or-later
//! The chosen day beside the page, with everything that is on it. The same list shows what a search has found.

use beonux_calendar_core::{Calendar, Day, Event, When};
use gtk::prelude::*;

use crate::month::{empty, title};
use crate::week::{Marks, Open};
use crate::words::{long_date, say, time};

/// The list.
pub struct List {
    /// Everything.
    pub all: gtk::Box,
    /// The day, or that something was found.
    pub head: gtk::Label,
    list: gtk::Box,
    open: Open,
}

/// The name of a day, as large as a heading.
pub fn heading() -> gtk::Label {
    gtk::Label::builder()
        .xalign(0.0)
        .wrap(true)
        .css_classes(["heading", "chosen-day"])
        .accessible_role(gtk::AccessibleRole::Heading)
        .build()
}

impl List {
    /// A list without a day.
    pub fn new(open: Open) -> Self {
        let head = heading();
        let list = gtk::Box::new(gtk::Orientation::Vertical, 5);
        let room = gtk::ScrolledWindow::builder()
            .child(&list)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vexpand(true)
            .build();
        let all = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(8)
            .build();
        all.append(&head);
        all.append(&room);
        Self { all, head, list, open }
    }

    /// Show what is on this day.
    pub fn show(&self, calendar: &Calendar, marks: &Marks, day: Day, today: Day) {
        self.head.set_label(&long_date(day, today));
        empty(&self.list);
        let all = calendar.between(day, day);
        for shown in &all {
            let row = self.row(shown.event, shown.label, &time(shown.when, day), shown.when.touches().0);
            marks.mark(&row, shown.event);
        }
        if all.is_empty() {
            self.say(&say("Nothing on this day."));
        }
    }

    /// Show the events that have this text, each with the next time that it happens, or the last one.
    pub fn found(&self, calendar: &Calendar, text: &str, today: Day) {
        self.head.set_label(&say("Found"));
        empty(&self.list);
        let mut all: Vec<_> = calendar.search(text).map(|event| (next(event, today), event)).collect();
        // What comes next stands first, and then what is over, newest first.
        all.sort_by_key(|(day, _)| (*day < today, (day.number() - today.number()).abs()));
        for (day, event) in all.iter().take(100) {
            self.row(event, calendar.label(event.colour), &long_date(*day, today), *day);
        }
        if all.is_empty() {
            self.say(&say("No event has these words."));
        }
    }

    fn say(&self, text: &str) {
        let label = gtk::Label::builder()
            .label(text)
            .xalign(0.0)
            .wrap(true)
            .css_classes(["quiet"])
            .build();
        self.list.append(&label);
    }

    fn row(&self, event: &Event, label: &str, about: &str, first: Day) -> gtk::Button {
        let line = |text: &str, class: &str| {
            let line = gtk::Label::builder()
                .label(text)
                .xalign(0.0)
                .wrap(true)
                .css_classes([class]);
            line.wrap_mode(gtk::pango::WrapMode::WordChar).build()
        };
        let parts = gtk::Box::new(gtk::Orientation::Vertical, 2);
        parts.append(&line(&title(&event.title), "name"));
        parts.append(&line(about, "quiet"));
        let more = [event.place.as_str(), label].into_iter();
        more.filter(|text| !text.is_empty())
            .for_each(|text| parts.append(&line(text, "quiet")));
        let button = gtk::Button::builder().child(&parts).css_classes(["row"]).build();
        crate::colour::paint(&button, event.colour);
        let (id, open) = (event.id.clone(), self.open.clone());
        crate::keys::mark(&button, "list", &id, first);
        button.connect_clicked(move |_| open(&id, first));
        self.list.append(&button);
        button
    }
}

/// The next day on which it begins, up to ten years from now. Without one, the last time that it began.
fn next(event: &Event, today: Day) -> Day {
    let first = |when: &When| when.touches().0;
    let coming = event.between(today, today.plus(3_660));
    let past = || event.between(event.when.touches().0, today).last().map(first);
    coming
        .first()
        .map(first)
        .or_else(past)
        .unwrap_or(event.when.touches().0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn past_event_returns_its_last_occurrence() {
        let today = Day::new(2027, 1, 10).unwrap();
        let past_day = Day::new(2026, 12, 1).unwrap();
        let event = Event::new("p", "Old", When::days(past_day, past_day));
        assert_eq!(next(&event, today), past_day);
    }
}
