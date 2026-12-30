// SPDX-License-Identifier: GPL-3.0-or-later
//! Where an event is written and changed, in the place of the list of its day.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use beonux_calendar_core::{Day, End, Event, Every, Moment, Repeat, When};
use gtk::accessible::Property;
use gtk::prelude::*;

use crate::when::{DayField, TimeField};
use crate::words::say;

/// How an event can come back. The last one is shown only for an event that comes back in another way.
pub const REPEATS: [&str; 8] = [
    "Never",
    "Every day",
    "Every week",
    "Every two weeks",
    "Every month on this date",
    "Every month on this weekday",
    "Every year",
    "As it is now",
];
const AS_NOW: u32 = 7;

/// The fields of one event.
pub struct Editor {
    /// Everything.
    pub all: gtk::Box,
    title: gtk::Entry,
    whole: gtk::Switch,
    from: (Rc<DayField>, Rc<TimeField>),
    to: (Rc<DayField>, Rc<TimeField>),
    repeat: gtk::DropDown,
    ends: gtk::Switch,
    last: Rc<DayField>,
    ends_row: gtk::Box,
    place: gtk::Entry,
    notes: gtk::TextView,
    /// Minutes, or days when it lasts whole ones. They stay when the start moves.
    long: Cell<i64>,
    /// The event as it was, and the day on which it begins this time.
    was: RefCell<Option<(Event, Day)>>,
    alone: gtk::Box,
    many: gtk::Box,
    delete: gtk::Button,
}

impl Editor {
    /// Empty fields.
    pub fn new() -> Rc<Self> {
        let entry = |name: &str| {
            let entry = gtk::Entry::builder()
                .placeholder_text(name)
                .css_classes(["field"])
                .hexpand(true)
                .build();
            entry.update_property(&[Property::Label(name)]);
            entry
        };
        let names = REPEATS.map(say);
        let choices: Vec<&str> = names.iter().map(String::as_str).collect();
        let moment = |day: &str, time: &str| (DayField::new(day), TimeField::new(time));
        let this = Rc::new(Self {
            all: gtk::Box::builder()
                .orientation(gtk::Orientation::Vertical)
                .spacing(8)
                .css_classes(["editor"])
                .build(),
            title: entry(&say("What is it?")),
            whole: gtk::Switch::builder()
                .valign(gtk::Align::Center)
                .halign(gtk::Align::End)
                .build(),
            from: moment(&say("First day"), &say("Beginning")),
            to: moment(&say("Last day"), &say("End")),
            repeat: gtk::DropDown::builder()
                .model(&gtk::StringList::new(&choices))
                .css_classes(["field"])
                .hexpand(true)
                .build(),
            ends: gtk::Switch::builder()
                .valign(gtk::Align::Center)
                .halign(gtk::Align::End)
                .build(),
            last: DayField::new(&say("Last time on")),
            ends_row: gtk::Box::builder()
                .orientation(gtk::Orientation::Vertical)
                .spacing(8)
                .build(),
            place: entry(&say("Place")),
            notes: gtk::TextView::builder()
                .wrap_mode(gtk::WrapMode::WordChar)
                .accepts_tab(false)
                .css_classes(["notes"])
                .build(),
            long: Cell::new(60),
            was: RefCell::default(),
            alone: gtk::Box::builder().spacing(8).homogeneous(true).build(),
            many: gtk::Box::builder()
                .orientation(gtk::Orientation::Vertical)
                .spacing(5)
                .build(),
            delete: action(&say("Delete Event"), "win.delete-all", "plain"),
        });
        this.build();
        this.listen();
        this
    }

    /// The fields from top to bottom.
    fn build(&self) {
        let fields = gtk::Box::new(gtk::Orientation::Vertical, 8);
        fields.append(&self.title);
        fields.append(&row(&say("All day"), &self.whole));
        for (name, (day, time)) in [(say("From"), &self.from), (say("Until"), &self.to)] {
            fields.append(
                &gtk::Label::builder()
                    .label(name)
                    .xalign(0.0)
                    .css_classes(["quiet"])
                    .build(),
            );
            fields.append(&day.button);
            fields.append(&time.all);
        }
        fields.append(
            &gtk::Label::builder()
                .label(say("Repeat"))
                .xalign(0.0)
                .css_classes(["quiet"])
                .build(),
        );
        fields.append(&self.repeat);
        self.repeat.update_property(&[Property::Label(&say("Repeat"))]);
        self.ends_row.append(&row(&say("Has a last day"), &self.ends));
        self.ends_row.append(&self.last.button);
        fields.append(&self.ends_row);
        fields.append(&self.place);
        fields.append(
            &gtk::Label::builder()
                .label(say("Notes"))
                .xalign(0.0)
                .css_classes(["quiet"])
                .build(),
        );
        self.notes.update_property(&[Property::Label(&say("Notes"))]);
        fields.append(&self.notes);
        fields.append(&self.delete);
        let room = gtk::ScrolledWindow::builder()
            .child(&fields)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vexpand(true)
            .build();
        self.all.append(&room);
        self.alone.append(&action(&say("Cancel"), "win.cancel", "plain"));
        self.alone.append(&action(&say("Done"), "win.save-all", "main"));
        self.many.append(&action(&say("Change All"), "win.save-all", "main"));
        self.many
            .append(&action(&say("Change Only This One"), "win.save-one", "plain"));
        self.many
            .append(&action(&say("Delete Only This One"), "win.delete-one", "plain"));
        self.many.append(&action(&say("Cancel"), "win.cancel", "plain"));
        self.all.append(&self.alone);
        self.all.append(&self.many);
    }

    fn listen(self: &Rc<Self>) {
        let with = |work: fn(&Self)| {
            let weak = Rc::downgrade(self);
            move || weak.upgrade().iter().for_each(|this| work(this))
        };
        self.from.0.listen(with(Self::begins));
        self.from.1.listen(with(Self::begins));
        self.to.0.listen(with(Self::stops));
        self.to.1.listen(with(Self::stops));
        let shows = with(Self::shows);
        self.whole.connect_active_notify(move |_| shows());
        let shows = with(Self::shows);
        self.repeat.connect_selected_notify(move |_| shows());
        let shows = with(Self::shows);
        self.ends.connect_active_notify(move |_| shows());
        self.title.connect_activate(|title| {
            // The first button of the window that saves. An event that repeats asks for a choice.
            let _ = title.activate_action("win.enter", None);
        });
    }

    /// The start has moved, and the end goes with it.
    fn begins(&self) {
        let (from, _) = self.moments();
        let to = from.plus(self.long.get());
        self.to.0.set(to.day);
        self.to.1.set(to.minute);
    }

    /// The end has moved. Before the start there is none.
    fn stops(&self) {
        let (from, to) = self.moments();
        self.long.set((to.minutes() - from.minutes()).max(0));
        self.begins();
    }

    fn moments(&self) -> (Moment, Moment) {
        let at = |(day, time): &(Rc<DayField>, Rc<TimeField>)| {
            let midnight = Moment::new(day.get(), 0).expect("every day has a midnight");
            midnight.plus(i64::from(time.get()))
        };
        (at(&self.from), at(&self.to))
    }

    /// Only the fields that mean something are seen.
    fn shows(&self) {
        let whole = self.whole.is_active();
        self.from.1.all.set_visible(!whole);
        self.to.1.all.set_visible(!whole);
        let chosen = self.repeat.selected();
        self.ends_row.set_visible(chosen != 0 && chosen != AS_NOW);
        self.last.button.set_visible(self.ends.is_active());
        let many = self
            .was
            .borrow()
            .as_ref()
            .is_some_and(|(event, _)| event.repeat.is_some());
        self.many.set_visible(many);
        self.alone.set_visible(!many);
    }

    /// Fields for a new event, one hour long.
    pub fn begin(&self, at: Moment) {
        self.was.replace(None);
        self.fill(
            &Event::new("", "", When::times(at, at.plus(60))),
            When::times(at, at.plus(60)),
        );
        self.delete.set_visible(false);
    }

    /// Fields for the time of this event that begins on a day.
    pub fn open(&self, event: &Event, at: Day) {
        let first = event.when.touches().0;
        self.was.replace(Some((event.clone(), at)));
        self.fill(event, event.when.plus(at.number() - first.number()));
        let name = if event.repeat.is_some() {
            say("Delete All")
        } else {
            say("Delete Event")
        };
        self.delete.set_label(&name);
        self.delete.set_visible(true);
    }

    fn fill(&self, event: &Event, when: When) {
        self.title.set_text(&event.title);
        self.place.set_text(&event.place);
        self.notes.buffer().set_text(&event.notes);
        let (from, to) = match when {
            When::Times(from, to) => (from, to),
            // Should the person want hours, they begin at nine.
            When::Days(first, last) => {
                let nine = |day| Moment::new(day, 540).expect("a day has a ninth hour");
                (nine(first), nine(last).plus(60))
            }
        };
        self.whole.set_active(matches!(when, When::Days(..)));
        for ((day, time), moment) in [(&self.from, from), (&self.to, to)] {
            day.set(moment.day);
            time.set(moment.minute);
        }
        self.long.set(to.minutes() - from.minutes());
        let (choice, last) = choice(event);
        self.repeat.set_selected(choice);
        self.ends.set_active(last.is_some());
        self.last
            .set(last.unwrap_or_else(|| from.day.plus_months(12).unwrap_or(from.day)));
        self.shows();
        self.title.grab_focus();
    }

    /// The event that is changed, and the day on which it begins this time.
    pub fn was(&self) -> Option<(Event, Day)> {
        self.was.borrow().clone()
    }

    /// What the fields say, as an event with this name. `all` is for every time of it, and otherwise it is for one.
    pub fn read(&self, id: &str, all: bool) -> Event {
        let (from, to) = self.moments();
        let when = if self.whole.is_active() {
            When::days(from.day, to.day)
        } else {
            When::times(from, to)
        };
        let mut event = match self.was() {
            None => Event::new(id, "", when),
            Some((mut event, at)) if all => {
                event.move_all(at, when);
                event
            }
            Some((event, _)) => Event {
                id: id.to_owned(),
                when,
                repeat: None,
                skipped: Vec::new(),
                ..event
            },
        };
        event.title = self.title.text().trim().to_owned();
        event.place = self.place.text().trim().to_owned();
        let notes = self.notes.buffer();
        event.notes = notes
            .text(&notes.start_iter(), &notes.end_iter(), false)
            .trim_end()
            .to_owned();
        let (known, last) = choice(&event);
        let chosen = self.repeat.selected();
        let ends = self.ends.is_active().then(|| self.last.get().max(when.touches().0));
        let alone = self.was.borrow().is_some() && !all;
        if !alone && (chosen, ends) != (known, last) && chosen != AS_NOW {
            event.repeat = repeat(chosen, event.when.touches().0, ends);
            // Another rhythm has other days.
            event.skipped.clear();
        }
        event
    }
}

/// The line of the list for how an event comes back, and its last day.
fn choice(event: &Event) -> (u32, Option<Day>) {
    let Some(repeat) = event.repeat else { return (0, None) };
    let first = event.when.touches().0;
    let last = match repeat.end {
        End::With(day) => Some(day),
        _ => None,
    };
    let known = (1..AS_NOW).find(|&choice| self::repeat(choice, first, last) == Some(repeat));
    known.map_or((AS_NOW, None), |choice| (choice, last))
}

/// How an event comes back that begins on this day, by its line in the list.
fn repeat(choice: u32, first: Day, last: Option<Day>) -> Option<Repeat> {
    let week = Every::Week(1 << first.weekday());
    let is_last = first.plus(7).month_start() != first.month_start();
    let (every, step) = match choice {
        1 => (Every::Day, 1),
        2 => (week, 1),
        3 => (week, 2),
        4 => (Every::Month, 1),
        // Few months have a fifth one, and people mean the last.
        5 if is_last && first.date().day > 28 => (Every::LastPlace, 1),
        5 => (Every::Place, 1),
        6 => (Every::Year, 1),
        _ => return None,
    };
    let end = last.map_or(End::Never, End::With);
    Some(Repeat { every, step, end })
}

fn action(name: &str, action: &str, class: &str) -> gtk::Button {
    gtk::Button::builder()
        .label(name)
        .action_name(action)
        .css_classes([class])
        .build()
}

/// A name with a switch at its right.
fn row(name: &str, switch: &gtk::Switch) -> gtk::Box {
    let row = gtk::Box::builder().css_classes(["switch"]).build();
    row.append(&gtk::Label::builder().label(name).xalign(0.0).hexpand(true).build());
    row.append(switch);
    switch.update_property(&[Property::Label(name)]);
    row
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_choice_in_the_list_is_found_again() {
        for date in [1, 8, 15, 28, 29, 31] {
            let first = Day::new(2026, 12, date).unwrap();
            let mut event = Event::new("a", "", When::days(first, first));
            assert_eq!(choice(&event), (0, None));
            for last in [None, Some(first.plus(90))] {
                for line in 1..AS_NOW {
                    event.repeat = repeat(line, first, last);
                    assert_eq!(choice(&event), (line, last), "{date}");
                    assert_eq!(event.between(first, first).len(), 1, "it begins with its first day");
                }
            }
            event.repeat = Some(Repeat {
                every: Every::Day,
                step: 3,
                end: End::Never,
            });
            assert_eq!(choice(&event), (AS_NOW, None));
        }
        assert_eq!(repeat(AS_NOW, Day::from_number(0), None), None);
    }
}
