// SPDX-License-Identifier: GPL-3.0-or-later
//! Compact, progressive-disclosure event & task inspector: 4 calm essentials upfront, advanced details on demand.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use beonux_calendar_core::{Calendar, Day, Event, Moment, Task, Was, When, Wish, understand};
use beonux_look::choice::Choice;
use gtk::accessible::Property;
use gtk::prelude::*;

use crate::ask::moment;
use crate::colour::ColourFields;
#[cfg(test)]
pub use crate::edit_parts::REPEATS;
pub use crate::edit_parts::switch;
use crate::edit_parts::{
    AS_NOW, action, choice, drop_colours, mode_switch, notes_view, quiet_hint, quiet_label, repeat, rhythms, wide_entry,
};
use crate::task::TaskFields;
use crate::when::{DayField, TimeField};
use crate::words::{now, say, tongue};

/// The inspector for creating or editing one event or task.
pub struct Editor {
    /// Everything.
    pub all: gtk::Box,
    mode_row: gtk::Box,
    event_mode: gtk::ToggleButton,
    task_mode: gtk::ToggleButton,
    title: gtk::Entry,
    nlp_hint: gtk::Label,
    colour: Rc<ColourFields>,
    whole: gtk::Switch,
    from: (Rc<DayField>, Rc<TimeField>),
    to: (Rc<DayField>, Rc<TimeField>),
    times_box: gtk::Box,
    end_day_box: gtk::Box,
    more_toggle: gtk::ToggleButton,
    more_box: gtk::Revealer,
    repeat: RefCell<Choice>,
    repeat_room: gtk::Box,
    ends: gtk::Switch,
    last: Rc<DayField>,
    ends_row: gtk::Box,
    task: Rc<TaskFields>,
    place: gtk::Entry,
    notes: gtk::TextView,
    long: Cell<i64>,
    manual_time: Cell<bool>,
    was: RefCell<Option<(Event, Day)>>,
    alone: gtk::Box,
    many: gtk::Box,
    delete: gtk::Button,
}

impl Editor {
    /// Empty fields.
    pub fn new() -> Rc<Self> {
        let (mode_row, event_mode, task_mode) = mode_switch();
        let more_toggle = gtk::ToggleButton::builder()
            .label(say("More options"))
            .css_classes(["more-toggle"])
            .build();
        let more_box = gtk::Revealer::builder()
            .transition_type(gtk::RevealerTransitionType::SlideDown)
            .build();
        let this = Rc::new(Self {
            all: gtk::Box::builder()
                .orientation(gtk::Orientation::Vertical)
                .spacing(5)
                .css_classes(["editor"])
                .build(),
            mode_row,
            event_mode,
            task_mode,
            title: wide_entry(&say("What is it?")),
            nlp_hint: quiet_hint(),
            colour: ColourFields::new(),
            whole: gtk::Switch::new(),
            from: (DayField::new(&say("First day")), TimeField::new(&say("Beginning"))),
            to: (DayField::new(&say("Last day")), TimeField::new(&say("End"))),
            times_box: gtk::Box::new(gtk::Orientation::Vertical, 4),
            end_day_box: gtk::Box::new(gtk::Orientation::Vertical, 3),
            more_toggle,
            more_box,
            repeat: RefCell::new(rhythms(0, |_| ())),
            repeat_room: gtk::Box::new(gtk::Orientation::Vertical, 0),
            ends: gtk::Switch::new(),
            last: DayField::new(&say("Last time on")),
            ends_row: gtk::Box::new(gtk::Orientation::Vertical, 0),
            task: TaskFields::new(),
            place: wide_entry(&say("Place")),
            notes: notes_view(),
            long: Cell::new(60),
            manual_time: Cell::new(false),
            was: RefCell::default(),
            alone: gtk::Box::builder().spacing(8).homogeneous(true).build(),
            many: gtk::Box::new(gtk::Orientation::Vertical, 0),
            delete: action(&say("Delete Event"), "win.delete-all", "danger"),
        });
        this.build();
        this.listen();
        this
    }

    fn build(self: &Rc<Self>) {
        let fields = gtk::Box::new(gtk::Orientation::Vertical, 4);
        fields.append(&self.mode_row);
        let title_row = gtk::Box::new(gtk::Orientation::Horizontal, 5);
        title_row.append(&self.title);
        title_row.append(&self.colour.button);
        fields.append(&title_row);
        fields.append(&self.nlp_hint);
        fields.append(&self.build_when());
        fields.append(&self.task.all);
        fields.append(&self.place);
        fields.append(&self.more_toggle);
        fields.append(&self.more_box);
        self.build_more();
        fields.append(&self.delete);
        let room = gtk::ScrolledWindow::builder()
            .child(&fields)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vexpand(true)
            .build();
        self.all.append(&room);
        self.build_actions();
    }

    fn build_actions(&self) {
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

    fn build_when(self: &Rc<Self>) -> gtk::Box {
        let when = gtk::Box::new(gtk::Orientation::Vertical, 4);
        when.append(&self.from.0.button);
        when.append(&switch(&say("All day"), &self.whole));
        for (name, field) in [("Beginning", &self.from.1), ("End", &self.to.1)] {
            let word = gtk::Label::builder().label(say(name)).xalign(0.0).hexpand(true).build();
            let line = gtk::Box::new(gtk::Orientation::Horizontal, 5);
            line.append(&word);
            line.append(&field.all);
            self.times_box.append(&line);
        }
        self.times_box.append(&self.duration_chips());
        when.append(&self.times_box);
        self.end_day_box.append(&quiet_label(&say("Until")));
        self.end_day_box.append(&self.to.0.button);
        when.append(&self.end_day_box);
        when
    }

    fn duration_chips(self: &Rc<Self>) -> gtk::Box {
        let chips = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .spacing(5)
            .homogeneous(true)
            .css_classes(["chips"])
            .build();
        for (text, minutes) in [("30 min", 30_i64), ("1 h", 60), ("2 h", 120)] {
            let chip = gtk::Button::builder().label(text).css_classes(["chip"]).build();
            let weak = Rc::downgrade(self);
            chip.connect_clicked(move |_| {
                weak.upgrade().iter().for_each(|this| {
                    this.manual_time.set(true);
                    this.long.set(minutes);
                    this.begins();
                });
            });
            chips.append(&chip);
        }
        chips
    }

    fn build_more(&self) {
        let more = gtk::Box::new(gtk::Orientation::Vertical, 5);
        more.append(&quiet_label(&say("Repeat")));
        more.append(&self.repeat_room);
        self.ends_row.append(&switch(&say("Ends on a date"), &self.ends));
        self.ends_row.append(&self.last.button);
        more.append(&self.ends_row);
        more.append(&quiet_label(&say("Notes")));
        self.notes.update_property(&[Property::Label(&say("Notes"))]);
        more.append(&self.notes);
        self.more_box.set_child(Some(&more));
        self.more_toggle
            .bind_property("active", &self.more_box, "reveal-child")
            .bidirectional()
            .build();
    }

    fn listen(self: &Rc<Self>) {
        self.listen_times();
        self.listen_toggles();
        let weak = Rc::downgrade(self);
        self.title
            .connect_changed(move |_| weak.upgrade().iter().for_each(|this| this.preview_nlp()));
        self.title.connect_activate(|title| {
            let _ = title.activate_action("win.enter", None);
        });
    }

    fn listen_times(self: &Rc<Self>) {
        let call = |work: fn(&Self)| {
            let weak = Rc::downgrade(self);
            move || {
                weak.upgrade().iter().for_each(|this| {
                    this.manual_time.set(true);
                    work(this);
                });
            }
        };
        self.from.0.listen(call(Self::begins));
        self.from.1.listen(call(Self::begins));
        self.to.0.listen(call(Self::stops));
        self.to.1.listen(call(Self::stops));
    }

    fn listen_toggles(self: &Rc<Self>) {
        let shows = || {
            let weak = Rc::downgrade(self);
            move || weak.upgrade().iter().for_each(|this| this.shows())
        };
        let on_whole = shows();
        self.whole.connect_active_notify(move |_| on_whole());
        let on_ends = shows();
        self.ends.connect_active_notify(move |_| on_ends());
        let on_task = shows();
        self.task_mode.connect_toggled(move |_| on_task());
        let on_more = shows();
        self.more_toggle.connect_toggled(move |_| on_more());
    }

    fn preview_nlp(&self) {
        if self.was.borrow().is_some() || self.manual_time.get() {
            self.nlp_hint.set_visible(false);
            return;
        }
        let Some(wish) = understand(&self.title.text(), now(), tongue()) else {
            self.nlp_hint.set_visible(false);
            return;
        };
        let summary = match &wish {
            Wish::Event { when, .. } => moment(*when, now().day),
            Wish::Task { long, .. } => format!("{} · {}", say("Task"), crate::ask::length(*long)),
        };
        self.nlp_hint.set_label(&summary);
        self.nlp_hint.set_visible(true);
    }

    fn begins(&self) {
        let (from, _) = self.moments();
        let to = from.plus(self.long.get());
        self.to.0.set(to.day);
        self.to.1.set(to.minute);
        self.shows();
    }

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

    fn shows(&self) {
        let whole = self.whole.is_active();
        let chosen = self.repeat.borrow().chosen();
        let multi_day = self.from.0.get() != self.to.0.get();
        let more_open = self.more_toggle.is_active();
        self.times_box.set_visible(!whole);
        self.end_day_box.set_visible(whole || multi_day || more_open);
        self.ends_row.set_visible(chosen != 0 && chosen != AS_NOW);
        self.last.button.set_visible(self.ends.is_active());
        let allow_task = !whole && chosen == 0;
        self.mode_row.set_visible(allow_task);
        if !allow_task {
            self.event_mode.set_active(true);
        }
        self.task.allow(allow_task && self.task_mode.is_active());
        let many = self
            .was
            .borrow()
            .as_ref()
            .is_some_and(|(event, _)| event.repeat.is_some());
        self.many.set_visible(many);
        self.alone.set_visible(!many);
    }

    /// Fields for a new event spanning `from..to`.
    pub fn begin_span(self: &Rc<Self>, calendar: &Calendar, from: Moment, to: Moment) {
        self.was.replace(None);
        let when = When::times(from, to);
        self.fill(calendar, &Event::new("", "", when), when, false);
        self.delete.set_visible(false);
    }

    /// Fields for the time of this event that begins on a day.
    pub fn open(self: &Rc<Self>, calendar: &Calendar, event: &Event, at: Day) {
        let first = event.when.touches().0;
        self.was.replace(Some((event.clone(), at)));
        self.fill(calendar, event, event.when.plus(at.number() - first.number()), true);
        let name = if event.repeat.is_some() {
            say("Delete All")
        } else {
            say("Delete Event")
        };
        self.delete.set_label(&name);
        self.delete.set_visible(true);
    }

    fn fill(self: &Rc<Self>, calendar: &Calendar, event: &Event, when: When, is_existing: bool) {
        self.manual_time.set(false);
        self.colour.set(&calendar.labels, event.colour);
        self.title.set_text(&event.title);
        self.nlp_hint.set_visible(false);
        self.place.set_text(&event.place);
        self.notes.buffer().set_text(&event.notes);
        let from = self.fill_when(when);
        self.fill_details(event, when, from, is_existing);
        self.shows();
        self.title.grab_focus();
    }

    fn fill_when(&self, when: When) -> Moment {
        let (from, to) = match when {
            When::Times(from, to) => (from, to),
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
        self.long.set((to.minutes() - from.minutes()).max(0));
        from
    }

    fn fill_details(self: &Rc<Self>, event: &Event, when: When, from: Moment, is_existing: bool) {
        let mode = if event.task.is_some() {
            &self.task_mode
        } else {
            &self.event_mode
        };
        mode.set_active(true);
        self.task.set(event.task, when, is_existing);
        let (choice, last) = choice(event);
        self.offer(choice);
        self.ends.set_active(last.is_some());
        self.last
            .set(last.unwrap_or_else(|| from.day.plus_months(12).unwrap_or(from.day)));
        self.more_toggle
            .set_active(event.repeat.is_some() || !event.notes.is_empty());
    }

    /// The event that is changed, and the day on which it begins this time.
    pub fn was(&self) -> Option<(Event, Day)> {
        self.was.borrow().clone()
    }

    /// Put this event in, and call its colour as the person does.
    pub fn put(&self, calendar: &mut Calendar, event: Event) {
        calendar.call(event.colour, &self.colour.get().1);
        calendar.put(event);
    }

    fn when(&self) -> When {
        let (from, to) = self.moments();
        if self.whole.is_active() {
            When::days(from.day, to.day)
        } else {
            When::times(from, to)
        }
    }

    fn stays(&self, when: When) -> bool {
        self.was.borrow().as_ref().is_some_and(|(event, _)| event.when == when)
    }

    fn read_texts(&self, event: &mut Event) {
        event.title = self.title.text().trim().to_owned();
        let colour = self.colour.get().0;
        if colour != event.colour {
            event.colour = colour;
            drop_colours(&mut event.other);
        }
        event.place = self.place.text().trim().to_owned();
        let notes = self.notes.buffer();
        let notes = notes.text(&notes.start_iter(), &notes.end_iter(), false);
        event.notes = notes.trim_end().to_owned();
    }

    /// What the fields say, as an event with this name. `all` is for every time of it, and otherwise it is for one.
    pub fn read(&self, id: &str, all: bool) -> Event {
        let (parsed_title, parsed_when, parsed_task) = self.parsed_wish();
        let when = parsed_when.unwrap_or_else(|| self.when());
        let mut event = self.timed(id, when, all);
        self.read_texts(&mut event);
        if let Some(title) = parsed_title {
            event.title = title;
        }
        let was = event.task.and_then(|task| task.was).filter(|_| all);
        event.task = parsed_task.or_else(|| self.task(was, when));
        if all || self.was.borrow().is_none() {
            self.read_rhythm(&mut event);
        }
        event
    }

    fn parsed_wish(&self) -> (Option<String>, Option<When>, Option<Task>) {
        if self.was.borrow().is_some() || self.manual_time.get() || self.whole.is_active() {
            return (None, None, None);
        }
        match understand(&self.title.text(), now(), tongue()) {
            Some(Wish::Event { title, when }) => (Some(title), Some(when), None),
            Some(Wish::Task { title, long, from, due }) => (
                Some(title),
                Some(When::times(from, from.plus(long))),
                Some(Task { due, ..Task::default() }),
            ),
            None => (None, None, None),
        }
    }

    fn task(&self, was: Option<Was>, when: When) -> Option<Task> {
        let was = was.filter(|was| *was != Was::New && self.stays(when));
        self.task
            .get(self.task_mode.is_active())
            .map(|task| Task { was, ..task })
    }

    fn timed(&self, id: &str, when: When, all: bool) -> Event {
        let Some((mut event, at)) = self.was() else {
            return Event::new(id, "", when);
        };
        if all {
            event.move_all(at, when);
            return event;
        }
        Event {
            id: id.to_owned(),
            when,
            repeat: None,
            skipped: Vec::new(),
            ..event
        }
    }

    fn read_rhythm(&self, event: &mut Event) {
        let (from, chosen) = (event.when.touches().0, self.repeat.borrow().chosen());
        let last = self.ends.is_active().then(|| self.last.get().max(from));
        if (chosen, last) != choice(event) && chosen != AS_NOW {
            event.repeat = repeat(chosen, from, last);
            event.skipped.clear();
        }
    }
}
