// SPDX-License-Identifier: GPL-3.0-or-later
//! The chosen day beside the page, with everything that is on it. The same list shows what a search has found.

use beonux_calendar_bridge::nlp::extract_meeting_link;
use beonux_calendar_core::{Calendar, Day, Event, When};
use gtk::gio;
use gtk::prelude::*;

use crate::month::{empty, title};
use crate::week::Open;
use crate::words::{long_date, say, time};

/// The list.
pub struct List {
    /// Everything.
    pub all: gtk::Box,
    head: gtk::Label,
    list: gtk::Box,
    open: Open,
}

impl List {
    /// A list without a day.
    pub fn new(open: Open) -> Self {
        let head = gtk::Label::builder()
            .xalign(0.0)
            .wrap(true)
            .css_classes(["heading", "chosen-day"])
            .build();
        let list = gtk::Box::new(gtk::Orientation::Vertical, 5);
        let room = gtk::ScrolledWindow::builder()
            .child(&list)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vexpand(true)
            .build();
        let add = gtk::Button::builder()
            .label(say("New Event"))
            .css_classes(["main"])
            .action_name("win.new")
            .build();
        let all = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(8)
            .build();
        all.append(&head);
        all.append(&room);
        all.append(&add);
        Self { all, head, list, open }
    }

    /// Show what is on this day.
    pub fn show(&self, calendar: &Calendar, day: Day, today: Day) {
        self.head.set_label(&long_date(day, today));
        empty(&self.list);
        let all = calendar.between(day, day);
        for shown in &all {
            self.row(shown.event, &time(shown.when, day), shown.when.touches().0);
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
            self.row(event, &long_date(*day, today), *day);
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

    fn row(&self, event: &Event, about: &str, first: Day) {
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
        if !event.place.is_empty() {
            parts.append(&line(&event.place, "quiet"));
        }
        let button = gtk::Button::builder().child(&parts).css_classes(["row"]).build();
        if !event.colour.is_empty() {
            button.add_css_class(&format!("colour-{}", event.colour));
        }
        let (id, open) = (event.id.clone(), self.open.clone());
        button.connect_clicked(move |_| open(&id, first));
        self.list.append(&button);
        if let Some(link) = extract_meeting_link(&event.place, &event.notes) {
            let join = gtk::Button::builder()
                .label(format!("{} {}", say("Join"), link.provider))
                .css_classes(["main"])
                .build();
            let url = link.url;
            join.connect_clicked(move |_| {
                gtk::UriLauncher::new(&url).launch(gtk::Window::NONE, gio::Cancellable::NONE, |_| ());
            });
            self.list.append(&join);
        }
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
