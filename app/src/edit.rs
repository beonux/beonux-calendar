// SPDX-License-Identifier: GPL-3.0-or-later
//! Where an event is written and changed, in the place of the list of its day.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use beonux_calendar_core::{Day, End, Event, Every, Moment, Repeat, When};
use beonux_look::choice::Choice;
use beonux_look::{field, row};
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
const AS_NOW: usize = 7;

/// Event colour choices (empty is the default theme accent).
pub const COLOURS: [(&str, &str); 6] = [
    ("", "Default"),
    ("blue", "Blue"),
    ("green", "Green"),
    ("amber", "Amber"),
    ("red", "Red"),
    ("purple", "Purple"),
];

/// The fields of one event.
pub struct Editor {
    /// Everything.
    pub all: gtk::Box,
    title: gtk::Entry,
    whole: gtk::Switch,
    from: (Rc<DayField>, Rc<TimeField>),
    to: (Rc<DayField>, Rc<TimeField>),
    repeat: RefCell<Choice>,
    repeat_room: gtk::Box,
    ends: gtk::Switch,
    last: Rc<DayField>,
    ends_row: gtk::Box,
    place: gtk::Entry,
    colour: RefCell<String>,
    swatches: Vec<(String, gtk::ToggleButton)>,
    notes: gtk::TextView,
    /// Minutes, or days when it lasts whole ones. They stay when the start moves.
    long: Cell<i64>,
    /// The event as it was, and the day on which it begins this time.
    was: RefCell<Option<(Event, Day)>>,
    alone: gtk::Box,
    many: gtk::Box,
    duplicate: gtk::Button,
    save_template: gtk::Button,
    delete: gtk::Button,
}

impl Editor {
    /// Empty fields.
    pub fn new() -> Rc<Self> {
        let entry = |name: &str| {
            let entry = field::field(name, name);
            entry.set_hexpand(true);
            entry
        };
        let moment = |day: &str, time: &str| (DayField::new(day), TimeField::new(time));
        let this = Rc::new(Self {
            all: gtk::Box::builder()
                .orientation(gtk::Orientation::Vertical)
                .spacing(5)
                .css_classes(["editor"])
                .build(),
            title: entry(&say("What is it?")),
            whole: gtk::Switch::new(),
            from: moment(&say("First day"), &say("Beginning")),
            to: moment(&say("Last day"), &say("End")),
            repeat: RefCell::new(rhythms(0, |_| ())),
            repeat_room: gtk::Box::new(gtk::Orientation::Vertical, 0),
            ends: gtk::Switch::new(),
            last: DayField::new(&say("Last time on")),
            ends_row: gtk::Box::builder().orientation(gtk::Orientation::Vertical).build(),
            place: entry(&say("Place")),
            colour: RefCell::new(String::new()),
            swatches: make_swatches(),
            notes: gtk::TextView::builder()
                .wrap_mode(gtk::WrapMode::WordChar)
                .accepts_tab(false)
                .css_classes(["notes"])
                .build(),
            long: Cell::new(60),
            was: RefCell::default(),
            alone: gtk::Box::builder().spacing(8).homogeneous(true).build(),
            many: gtk::Box::builder().orientation(gtk::Orientation::Vertical).build(),
            duplicate: action(&say("Duplicate"), "win.duplicate", "plain"),
            save_template: action(&say("Save Template"), "win.save-template", "plain"),
            delete: action(&say("Delete Event"), "win.delete-all", "danger"),
        });
        this.build();
        this.listen();
        this
    }

    /// The fields from top to bottom.
    fn build(&self) {
        let fields = gtk::Box::new(gtk::Orientation::Vertical, 0);
        fields.append(&self.title);
        fields.append(&switch(&say("All day"), &self.whole));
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
        fields.append(&self.repeat_room);
        self.ends_row.append(&switch(&say("Ends on a date"), &self.ends));
        self.ends_row.append(&self.last.button);
        fields.append(&self.ends_row);
        fields.append(&self.place);
        fields.append(
            &gtk::Label::builder()
                .label(say("Colour"))
                .xalign(0.0)
                .css_classes(["quiet"])
                .build(),
        );
        fields.append(&swatch_row(&self.swatches));
        fields.append(
            &gtk::Label::builder()
                .label(say("Notes"))
                .xalign(0.0)
                .css_classes(["quiet"])
                .build(),
        );
        self.notes.update_property(&[Property::Label(&say("Notes"))]);
        fields.append(&self.notes);
        fields.append(&self.save_template);
        fields.append(&self.duplicate);
        fields.append(&self.delete);
        let room = gtk::ScrolledWindow::builder()
            .child(&fields)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vexpand(true)
            .build();
        self.all.append(&room);
        self.alone.append(&action(&say("Cancel"), "win.cancel", "plain"));
        self.alone.append(&action(&say("Done"), "win.save-all", "main"));
        for (name, does, class) in [
            ("Delete Only This One", "win.delete-one", "danger"),
            ("Cancel", "win.cancel", "plain"),
            ("Change Only This One", "win.save-one", "plain"),
            ("Change All", "win.save-all", "main"),
        ] {
            self.many.append(&action(&say(name), does, class));
        }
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
        self.ends.connect_active_notify(move |_| shows());
        self.title.connect_activate(|title| {
            // The first button of the window that saves. An event that repeats asks for a choice.
            let _ = title.activate_action("win.enter", None);
        });
        for (key, button) in &self.swatches {
            let weak = Rc::downgrade(self);
            let chosen = key.clone();
            button.connect_toggled(move |button| {
                if button.is_active() {
                    if let Some(this) = weak.upgrade() {
                        this.colour.replace(chosen.clone());
                    }
                }
            });
        }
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

    /// Show how the event comes back. Only an event with a rhythm of its own has the last line.
    fn offer(self: &Rc<Self>, chosen: usize) {
        let weak = Rc::downgrade(self);
        let choice = rhythms(chosen, move |_| weak.upgrade().iter().for_each(|this| this.shows()));
        self.repeat_room
            .first_child()
            .iter()
            .for_each(|old| self.repeat_room.remove(old));
        choice.widen();
        self.repeat_room.append(&choice.button);
        self.repeat.replace(choice);
    }

    /// Only the fields that mean something are seen.
    fn shows(&self) {
        let whole = self.whole.is_active();
        self.from.1.all.set_visible(!whole);
        self.to.1.all.set_visible(!whole);
        let chosen = self.repeat.borrow().chosen();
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
    pub fn begin(self: &Rc<Self>, at: Moment) {
        self.was.replace(None);
        self.fill(
            &Event::new("", "", When::times(at, at.plus(60))),
            When::times(at, at.plus(60)),
        );
        self.duplicate.set_visible(false);
        self.delete.set_visible(false);
    }

    /// Fields for the time of this event that begins on a day.
    pub fn open(self: &Rc<Self>, event: &Event, at: Day) {
        let first = event.when.touches().0;
        self.was.replace(Some((event.clone(), at)));
        self.fill(event, event.when.plus(at.number() - first.number()));
        let name = if event.repeat.is_some() {
            say("Delete All")
        } else {
            say("Delete Event")
        };
        self.delete.set_label(&name);
        self.duplicate.set_visible(true);
        self.delete.set_visible(true);
    }

    /// Turn the open event into a fresh unsaved copy so pressing Done creates a duplicate.
    pub fn duplicate_as_new(&self) {
        self.was.replace(None);
        self.duplicate.set_visible(false);
        self.delete.set_visible(false);
        self.shows();
        self.title.grab_focus();
    }

    fn fill(self: &Rc<Self>, event: &Event, when: When) {
        self.title.set_text(&event.title);
        self.place.set_text(&event.place);
        self.select_colour(&event.colour);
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
        self.offer(choice);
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
        event.colour = self.colour.borrow().clone();
        let notes = self.notes.buffer();
        event.notes = notes
            .text(&notes.start_iter(), &notes.end_iter(), false)
            .trim_end()
            .to_owned();
        let (known, last) = choice(&event);
        let chosen = self.repeat.borrow().chosen();
        let ends = self.ends.is_active().then(|| self.last.get().max(when.touches().0));
        let alone = self.was.borrow().is_some() && !all;
        if !alone && (chosen, ends) != (known, last) && chosen != AS_NOW {
            event.repeat = repeat(chosen, event.when.touches().0, ends);
            // Another rhythm has other days.
            event.skipped.clear();
        }
        event
    }

    fn select_colour(&self, wanted: &str) {
        self.colour.replace(wanted.to_owned());
        for (key, button) in &self.swatches {
            button.set_active(key == wanted);
        }
    }
}

fn make_swatches() -> Vec<(String, gtk::ToggleButton)> {
    let mut group: Option<gtk::ToggleButton> = None;
    COLOURS
        .iter()
        .map(|&(key, label)| {
            let button = gtk::ToggleButton::builder()
                .css_classes(["swatch"])
                .tooltip_text(say(label))
                .build();
            if !key.is_empty() {
                button.add_css_class(&format!("colour-{key}"));
            }
            if let Some(first) = &group {
                button.set_group(Some(first));
            } else {
                button.set_active(true);
                group = Some(button.clone());
            }
            (key.to_owned(), button)
        })
        .collect()
}

fn swatch_row(swatches: &[(String, gtk::ToggleButton)]) -> gtk::Box {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 5);
    for (_, button) in swatches {
        row.append(button);
    }
    row
}

/// The line of the list for how an event comes back, and its last day.
fn choice(event: &Event) -> (usize, Option<Day>) {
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
fn repeat(choice: usize, first: Day, last: Option<Day>) -> Option<Repeat> {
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

/// The list for how an event comes back.
fn rhythms(chosen: usize, heard: impl Fn(usize) + 'static) -> Choice {
    let names = REPEATS[..AS_NOW.max(chosen + 1)].iter().map(|name| say(name));
    Choice::new(&say("Repeat"), &names.collect::<Vec<_>>(), chosen, heard)
}

/// A name with a switch at its right.
fn switch(name: &str, switch: &gtk::Switch) -> gtk::Box {
    switch.update_property(&[Property::Label(name)]);
    row::line(name, switch)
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
