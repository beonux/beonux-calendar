// SPDX-License-Identifier: GPL-3.0-or-later
//! Seven days beside each other, with their hours from top to bottom, or one day alone.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use beonux_calendar_core::{Calendar, Day, Event, Lane, Moment, Shown, When, lanes};
use gtk::accessible::Property;
use gtk::prelude::*;

use crate::month::{empty, line, set_class, title, touches};
use crate::words::{clock, long_date, say, short, week_begins};

/// The height of an hour, so that half of one has room for a finger.
const HOUR: i32 = 89;
/// So much is seen above and below an event that was just written.
const AROUND: f64 = 8.0;
/// The shortest event is drawn as long as this, in minutes.
const LEAST: i64 = 30;

/// Hears an event that is pressed, by its name and the day on which it begins this time.
pub type Open = Rc<dyn Fn(&str, Day)>;
/// Hears a free span that is pressed or dragged.
pub type Add = Rc<dyn Fn(Moment, Moment)>;

/// What a plan would change, by the names of the events.
#[derive(Clone, Debug, Default)]
pub struct Marks {
    /// They would have this time.
    pub new: Vec<String>,
    /// This is where they are now.
    pub old: Vec<String>,
}

impl Marks {
    /// The class of an event, when a plan has one for it. Such an event cannot be pressed.
    pub fn class(&self, event: &Event) -> Option<&'static str> {
        let is_in = |names: &[String]| names.contains(&event.id);
        let new = is_in(&self.new).then_some("new");
        new.or_else(|| is_in(&self.old).then_some("old"))
    }

    /// Show on this widget what the event is.
    pub fn mark(&self, widget: &impl IsA<gtk::Widget>, event: &Event) {
        if let Some(class) = self.class(event) {
            widget.add_css_class(class);
            widget.set_can_target(false);
            widget.set_focusable(false);
        }
        set_class(widget, "done", event.task.is_some_and(|task| task.is_done));
    }
}

/// The page of a week.
pub struct Week {
    /// Everything.
    pub all: gtk::Box,
    columns: Vec<Column>,
    scroll: gtk::ScrolledWindow,
    open: Open,
    begun: Cell<bool>,
    /// What was just written, from top to bottom. It is in sight when the hours come onto the screen.
    sight: Rc<Cell<Option<[f64; 2]>>>,
    /// How many days are seen. A narrow window has room for three.
    days: Cell<i64>,
}

/// Where each part of a day lies: its first and last minute, and its lane.
type Places = Rc<RefCell<Vec<(gtk::Widget, i64, i64, Lane)>>>;

/// One day of the week.
struct Column {
    /// What stands above the hours: the next two.
    top: gtk::Box,
    head: gtk::Button,
    number: gtk::Label,
    name: gtk::Label,
    whole: gtk::Box,
    hours: gtk::Overlay,
    places: Places,
    day: Rc<Cell<Day>>,
}

impl Week {
    /// An empty page.
    pub fn new(choose: impl Fn(Day) + Clone + 'static, open: Open, add: &Add) -> Self {
        let columns: Vec<_> = (0..7).map(|_| Column::new(add.clone())).collect();
        let (top, hours) = (row(), row());
        top.append(&gtk::Label::builder().css_classes(["hour"]).build());
        hours.append(&scale());
        let days = [(); 2].map(|()| gtk::Box::builder().homogeneous(true).hexpand(true).build());
        for column in &columns {
            column.top.append(&column.head);
            column.top.append(&column.whole);
            days[0].append(&column.top);
            days[1].append(&column.hours);
            let (day, choose) = (column.day.clone(), choose.clone());
            column.head.connect_clicked(move |_| choose(day.get()));
        }
        top.append(&days[0]);
        hours.append(&days[1]);
        let scroll = gtk::ScrolledWindow::builder()
            .child(&hours)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vexpand(true)
            .build();
        let all = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .css_classes(["week"])
            .build();
        all.append(&top);
        all.append(&scroll);
        Self {
            all,
            columns,
            scroll,
            open,
            begun: Cell::new(false),
            sight: Rc::default(),
            days: Cell::new(7),
        }
    }

    /// How many days one page has.
    pub fn days(&self) -> i64 {
        self.days.get()
    }

    /// Show only so many days.
    pub fn take(&self, days: i64) {
        for (at, column) in self.columns.iter().enumerate() {
            let seen = (at as i64) < days;
            column.top.set_visible(seen);
            column.hours.set_visible(seen);
            column.head.set_visible(days > 1);
        }
        self.days.set(days);
    }

    /// Show the week of this day, or the days that begin with it.
    pub fn show(&self, calendar: &Calendar, marks: &Marks, chosen: Day, now: Moment) {
        let first = if self.days.get() == 7 {
            chosen.week_start(week_begins())
        } else {
            chosen
        };
        let events = calendar.between(first, first.plus(6));
        for (at, column) in self.columns.iter().enumerate() {
            let day = first.plus(at as i64);
            let on: Vec<_> = events.iter().filter(|shown| touches(shown, day)).copied().collect();
            column.show(day, &on, marks, now, &self.open);
            set_class(&column.head, "chosen", day == chosen);
        }
        if !self.begun.replace(true) {
            let is_seen = (0..self.days.get()).any(|at| first.plus(at) == now.day);
            self.begin(is_seen.then_some(i64::from(now.minute)));
        }
    }

    /// The day begins at seven at first. Earlier hours are above it. On a page with today, now and the next hour are in
    /// sight too.
    fn begin(&self, now: Option<i64>) {
        let (done, sight) = (Cell::new(false), self.sight.clone());
        self.scroll.vadjustment().connect_changed(move |place| {
            // The hours have no height before the page is on the screen.
            if place.page_size() > 0.0 && place.upper() > place.page_size() && !done.replace(true) {
                // GTK puts its own value there while it lays out the page, so this one comes after it.
                let (place, sight) = (place.clone(), sight.clone());
                gtk::glib::idle_add_local_once(move || {
                    place.set_value(f64::from(7 * HOUR));
                    let now = now.map(|minute| minute as f64 * f64::from(HOUR) / 60.0);
                    now.iter()
                        .for_each(|now| place.clamp_page(now - AROUND, now + f64::from(HOUR) + AROUND));
                    sight.take().iter().for_each(|[from, to]| place.clamp_page(*from, *to));
                });
            }
        });
    }

    /// Bring what was just written into sight, whole. The line that says so takes height away first.
    pub fn reveal(&self, when: When) {
        // What lasts whole days stands above the hours, and is always seen.
        if matches!(when, When::Days(..)) {
            return;
        }
        let (from, to) = minutes(when, when.touches().0);
        let [from, to] = [from, to.max(from + LEAST)].map(|minute| minute as f64 * f64::from(HOUR) / 60.0);
        if !self.scroll.is_mapped() {
            self.sight.set(Some([from - AROUND, to + AROUND]));
            return;
        }
        let is_laid = Cell::new(false);
        self.scroll.add_tick_callback(move |scroll, _| {
            // The first call comes before the page has its new height.
            if !is_laid.replace(true) {
                return gtk::glib::ControlFlow::Continue;
            }
            scroll.vadjustment().clamp_page(from - AROUND, to + AROUND);
            gtk::glib::ControlFlow::Break
        });
    }
}

fn row() -> gtk::Box {
    gtk::Box::new(gtk::Orientation::Horizontal, 5)
}

/// The hours beside the days.
fn scale() -> gtk::Box {
    let all = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .css_classes(["hour"])
        .build();
    for hour in 0..24 {
        let name = gtk::Label::builder()
            .label(clock(hour * 60))
            .yalign(0.0)
            .xalign(1.0)
            .css_classes(["quiet"])
            .build();
        name.set_size_request(-1, HOUR);
        all.append(&name);
    }
    all
}

impl Column {
    fn new(add: Add) -> Self {
        let (name, number) = (
            gtk::Label::builder().css_classes(["quiet"]).build(),
            gtk::Label::builder()
                .css_classes(["number"])
                .valign(gtk::Align::Center)
                .build(),
        );
        let both = gtk::Box::builder().spacing(5).halign(gtk::Align::Center).build();
        both.append(&name);
        both.append(&number);
        let places = Places::default();
        let hours = hours(places.clone());
        let day = Rc::new(Cell::new(Day::from_number(0)));
        bind_drag_create(&hours, day.clone(), add);
        Self {
            top: gtk::Box::new(gtk::Orientation::Vertical, 2),
            head: gtk::Button::builder().child(&both).css_classes(["head"]).build(),
            number,
            name,
            whole: gtk::Box::builder()
                .orientation(gtk::Orientation::Vertical)
                .spacing(2)
                .css_classes(["wholes"])
                .build(),
            hours,
            places,
            day,
        }
    }

    fn show(&self, day: Day, events: &[Shown<'_>], marks: &Marks, now: Moment, open: &Open) {
        self.day.set(day);
        self.name.set_label(&short(day));
        self.number.set_label(&day.date().day.to_string());
        self.head.update_property(&[Property::Label(&long_date(day, now.day))]);
        set_class(&self.head, "today", day == now.day);
        empty(&self.whole);
        for (part, ..) in self.places.take() {
            self.hours.remove_overlay(&part);
        }
        // What lasts the whole of this day stands above the hours.
        let (whole, timed): (Vec<_>, Vec<_>) = events.iter().partition(|shown| minutes(shown.when, day) == (0, 1_440));
        for shown in whole {
            self.whole.append(&button(&line(shown, day), shown, day, open));
        }
        let pieces: Vec<_> = timed
            .iter()
            .map(|shown| minutes(shown.when, day))
            .map(|(from, to)| (from, to.max(from + LEAST)))
            .collect();
        let mut parts: Vec<_> = timed
            .iter()
            .zip(pieces.iter().zip(lanes(&pieces)))
            .map(|(shown, (&(from, to), lane))| {
                let piece = button(&text(shown, day), shown, day, open);
                marks.mark(&piece, shown.event);
                (piece.upcast::<gtk::Widget>(), from, to, lane)
            })
            .collect();
        if day == now.day {
            let now_bar = now_indicator();
            let minute = i64::from(now.minute);
            parts.push((now_bar.upcast(), minute, minute, Lane { at: 0, of: 1 }));
        }
        // Their places are known before GTK asks for them.
        self.places.replace(parts.clone());
        parts.iter().for_each(|(part, ..)| self.hours.add_overlay(part));
    }
}

/// The minutes of this day that an event takes.
fn minutes(when: When, day: Day) -> (i64, i64) {
    match when {
        When::Days(..) => (0, 1_440),
        When::Times(from, to) => {
            let start = day.number() * 1_440;
            ((from.minutes() - start).max(0), (to.minutes() - start).min(1_440))
        }
    }
}

/// An event between its hours. In a narrow day its end goes below its beginning, and is not cut off.
fn text(shown: &Shown<'_>, on: Day) -> gtk::Box {
    let all = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .css_classes(["event"])
        .build();
    let name = gtk::Label::builder()
        .label(title(&shown.event.title))
        .xalign(0.0)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .build();
    let time = gtk::Label::builder()
        .label(crate::words::time(shown.when, on))
        .xalign(0.0)
        .wrap(true)
        .css_classes(["time"])
        .build();
    all.append(&name);
    all.append(&time);
    let (from, to) = minutes(shown.when, on);
    // So high is it with the usual letters. Larger ones need more.
    let high = beonux_look::style::room(((to - from) * i64::from(HOUR) / 60) as i32);
    if !shown.label.is_empty() && high >= HOUR {
        let label = gtk::Label::builder().label(shown.label).xalign(0.0);
        let label = label.ellipsize(gtk::pango::EllipsizeMode::End);
        all.append(&label.css_classes(["time", "label"]).build());
    }
    all
}

fn button(text: &impl IsA<gtk::Widget>, shown: &Shown<'_>, on: Day, open: &Open) -> gtk::Button {
    let button = gtk::Button::builder()
        .child(text)
        .css_classes(["piece"])
        .overflow(gtk::Overflow::Hidden)
        .build();
    crate::colour::paint(&button, shown.event.colour);
    let about = [
        &title(&shown.event.title),
        &crate::words::time(shown.when, on),
        shown.label,
    ];
    let about = about.map(str::to_owned).into_iter().filter(|part| !part.is_empty());
    let about = about.collect::<Vec<_>>().join(", ");
    button.set_tooltip_text(Some(&about));
    button.update_property(&[Property::Label(&about), Property::Description(&say("Open this event"))]);
    let (id, first, open) = (shown.event.id.clone(), shown.when.touches().0, open.clone());
    crate::keys::mark(&button, "hours", &id, on);
    button.connect_clicked(move |_| open(&id, first));
    button
}

/// Mouse clicks or drags create an event; with a finger, a swipe scrolls and a tap creates an event.
fn bind_drag_create(hours: &gtk::Overlay, day: Rc<Cell<Day>>, add: Add) {
    bind_mouse_drag(hours, day.clone(), add.clone());
    bind_touch_tap(hours, day, add);
}

fn bind_mouse_drag(hours: &gtk::Overlay, day: Rc<Cell<Day>>, add: Add) {
    let drag = gtk::GestureDrag::new();
    drag.set_button(1);
    drag.connect_begin(|drag, seq| {
        if is_touch_event(drag, seq) {
            drag.set_state(gtk::EventSequenceState::Denied);
        }
    });
    let start_y = Rc::new(Cell::new(0.0_f64));
    let begin_y = start_y.clone();
    drag.connect_drag_begin(move |_, _, y| begin_y.set(y));
    drag.connect_drag_end(move |drag, _, dy| {
        let seq = drag.last_updated_sequence();
        if is_touch_event(drag, seq.as_ref()) || is_denied(drag, seq.as_ref()) {
            return;
        }
        if let Some((from, to)) = drag_span(day.get(), start_y.get(), dy) {
            add(from, to);
        }
    });
    hours.add_controller(drag);
}

fn bind_touch_tap(hours: &gtk::Overlay, day: Rc<Cell<Day>>, add: Add) {
    let tap = gtk::GestureClick::new();
    tap.set_touch_only(true);
    let origin = Rc::new(Cell::new((0.0_f64, 0.0_f64)));
    let press_origin = origin.clone();
    tap.connect_pressed(move |_, _, x, y| press_origin.set((x, y)));
    tap.connect_released(move |tap, _, x, y| {
        let seq = tap.last_updated_sequence();
        let (x0, y0) = origin.get();
        if is_denied(tap, seq.as_ref()) || (x - x0).hypot(y - y0) >= 12.0 {
            return;
        }
        let start = ((y as i32 * 2 / HOUR).clamp(0, 47) * 30) as u16;
        if let Some(from) = Moment::new(day.get(), start) {
            add(from, from.plus(60));
        }
    });
    hours.add_controller(tap);
}

fn drag_span(day: Day, y0: f64, dy: f64) -> Option<(Moment, Moment)> {
    let (top, bottom) = if dy >= 0.0 { (y0, y0 + dy) } else { (y0 + dy, y0) };
    let start = ((top as i32 * 2 / HOUR).clamp(0, 47) * 30) as u16;
    let from = Moment::new(day, start)?;
    let span = if dy.abs() < 12.0 {
        60
    } else {
        let end_q = ((bottom as i32 * 4 / HOUR).clamp(1, 96) * 15) as i64;
        (end_q - i64::from(start)).max(30)
    };
    Some((from, from.plus(span)))
}

fn is_touch_event(gesture: &impl IsA<gtk::Gesture>, seq: Option<&gtk::gdk::EventSequence>) -> bool {
    if seq.is_some() {
        return true;
    }
    let Some(event) = gesture.last_event(seq) else {
        return false;
    };
    let touch_type = matches!(
        event.event_type(),
        gtk::gdk::EventType::TouchBegin
            | gtk::gdk::EventType::TouchUpdate
            | gtk::gdk::EventType::TouchEnd
            | gtk::gdk::EventType::TouchCancel
    );
    touch_type
        || event
            .device()
            .is_some_and(|dev| dev.source() == gtk::gdk::InputSource::Touchscreen)
}

fn is_denied(gesture: &impl IsA<gtk::Gesture>, seq: Option<&gtk::gdk::EventSequence>) -> bool {
    seq.is_some_and(|s| gesture.sequence_state(s) == gtk::EventSequenceState::Denied)
}

/// The current-time accent line with a subtle leading dot.
fn now_indicator() -> gtk::Box {
    let row = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .css_classes(["now-wrap"])
        .can_target(false)
        .valign(gtk::Align::Center)
        .build();
    let dot = gtk::Box::builder()
        .css_classes(["now-dot"])
        .valign(gtk::Align::Center)
        .can_target(false)
        .build();
    let line = gtk::Box::builder()
        .css_classes(["now"])
        .hexpand(true)
        .valign(gtk::Align::Center)
        .can_target(false)
        .build();
    row.append(&dot);
    row.append(&line);
    row
}

/// The hours of a day, with each event at its place, and those at the same time beside each other.
fn hours(places: Places) -> gtk::Overlay {
    let room = gtk::Box::builder().css_classes(["hours"]).build();
    room.set_size_request(44, 24 * HOUR);
    let all = gtk::Overlay::builder().child(&room).build();
    all.connect_get_child_position(move |all, part| {
        let places = places.borrow();
        let (_, from, to, lane) = places.iter().find(|(widget, ..)| widget == part)?;
        let place = |minute: i64| (minute * i64::from(HOUR) / 60) as i32;
        let one = all.width() / lane.of as i32;
        // GTK wants every part measured before it gets its place.
        let least = part.measure(gtk::Orientation::Horizontal, -1).0;
        let tall = (place(*to) - place(*from)).max(2);
        Some(gtk::gdk::Rectangle::new(
            one * lane.at as i32,
            place(*from),
            one.max(least),
            tall,
        ))
    });
    all
}
