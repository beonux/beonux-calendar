// SPDX-License-Identifier: GPL-3.0-or-later
//! One window: a day with its hours and a small month beside it, a week, or a month.

mod bar;
mod files;
mod hears;
mod note;
mod pages;
mod plan;

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use beonux_calendar_core::{Calendar, Day, Event, Moment};
use gtk::prelude::*;
use gtk::{gio, glib};

use crate::about;
use crate::ask::Ask;
use crate::day::List;
use crate::edit::Editor;
use crate::hours::Planning;
use crate::month::Month;
use crate::offer::Offer;
use crate::rules::{self, Rules};
use crate::store::Store;
use crate::week::{Add, Marks, Open, Week};
use crate::words::{month, now, say};
use crate::year::Year;
use bar::{Bar, bar, date_popover};
use note::Note;
use pages::{VIEWS, View, beside, body, framed, search, stack};
use plan::{Question, WAS, Waiting};

/// The keys of each action.
pub const KEYS: [(&str, &[&str]); 17] = [
    ("win.line", &["<Control>l", "<Control>k"]),
    ("win.new", &["<Control>n"]),
    ("win.today", &["<Control>t"]),
    ("win.back", &["Page_Up"]),
    ("win.on", &["Page_Down"]),
    ("win.day", &["<Control>1"]),
    ("win.week", &["<Control>2"]),
    ("win.month", &["<Control>3"]),
    ("win.year", &["<Control>4"]),
    ("win.search", &["<Control>f"]),
    ("win.undo", &["<Control>z"]),
    ("win.open", &["<Control>o"]),
    ("win.save", &["<Control>s"]),
    ("win.cancel", &["Escape"]),
    ("win.guide", &["F1"]),
    ("window.close", &["<Control>w"]),
    ("app.quit", &["<Control>q"]),
];

/// Below this width the days take the space at the edges. A quarter of a screen of 1280 points is 304 wide.
const SLIM: i32 = 377;

/// The width and the height at first: the golden ratio.
const SIZE: (i32, i32) = (987, 610);

type Does = fn(&Rc<Window>);

/// What each action does.
const DOES: [(&str, Does); 24] = [
    ("new", |this| this.write_new(at_a_good_hour(this.chosen.get()))),
    ("today", |this| this.choose(now().day)),
    ("back", |this| this.turn(-1)),
    ("on", |this| this.turn(1)),
    ("search", Window::search),
    ("undo", Window::undo),
    ("take", Window::take),
    ("open", Window::open_file),
    ("copy", Window::save_copy),
    ("cancel", Window::cancel),
    // Only the line that says what was done. A plan and open fields stay.
    ("hush", |this| this.note.all.set_visible(false)),
    ("save-all", |this| this.save(true)),
    ("save-one", |this| this.save(false)),
    ("delete-all", |this| this.delete(true)),
    ("delete-one", |this| this.delete(false)),
    // Whoever ends with a key is asked when an event has more than one time.
    ("enter", Window::enter),
    ("save", Window::enter),
    ("line", |this| {
        this.ask.entry.grab_focus();
    }),
    ("ask", Window::ask),
    ("accept", Window::accept),
    ("not-now", Window::not_now),
    ("planning", Window::open_planning),
    ("guide", |this| {
        about::guide(&this.window);
    }),
    ("about", |this| {
        about::open(&this.window);
    }),
];

/// Everything in one window.
pub struct Window {
    window: gtk::ApplicationWindow,
    store: Store,
    chosen: Cell<Day>,
    view: Cell<View>,
    title: gtk::Label,
    /// The month heading inside the date-jumper popover.
    jump_head: gtk::Label,
    /// Which month is shown inside the date-jumper popover.
    jump_month: Cell<Day>,
    page: gtk::Stack,
    /// The month as a page, the year as a page, and the small month inside the date popover.
    month: Rc<Month>,
    year: Year,
    small: Rc<Month>,
    week: Week,
    /// How many days the page has, as it was drawn last.
    shown: Cell<i64>,
    bar: Bar,
    both: gtk::Box,
    /// The least width in which the parts stand beside each other, once it was measured.
    least: Cell<Option<i32>>,
    beside: gtk::ScrolledWindow,
    side: gtk::Stack,
    search: gtk::SearchEntry,
    list: List,
    editor: Rc<Editor>,
    note: Note,
    ask: Rc<Ask>,
    offer: Offer,
    planning: Rc<Planning>,
    rules: Cell<Rules>,
    /// The plan that waits for a yes, and the question of the last one that got a no.
    waiting: RefCell<Option<Waiting>>,
    refused: RefCell<Option<Question>>,
    /// The next beginning that somebody tells of, as it was planned last.
    next: Cell<Option<Moment>>,
    /// The events of a file that wait for a yes.
    offered: RefCell<Option<Calendar>>,
}

impl Window {
    /// The window of this app, or a new one.
    pub fn present(app: &gtk::Application) -> Rc<Self> {
        let this = Rc::new_cyclic(|weak: &Weak<Self>| Self::build(app, weak));
        this.add_actions();
        this.listen();
        this.window.present();
        // The window holds itself until it is closed.
        let held = RefCell::new(Some(this.clone()));
        this.window.connect_destroy(move |_| drop(held.take()));
        this
    }

    fn build(app: &gtk::Application, weak: &Weak<Self>) -> Self {
        let (open, add) = (open_handler(weak), add_handler(weak));
        let (month, year, small, week) = build_views(weak, &open, &add);
        let (jump_popover, jump_head) = date_popover(&small.all, hears(weak, Self::step_jump_month));
        let title = gtk::Label::builder().css_classes(["title"]).xalign(0.0).build();
        let page = stack(&[("week", &week.all), ("month", &month.all), ("year", &year.all)]);
        page.set_hexpand(true);
        page.set_vexpand(true);
        let (list, editor) = (List::new(open), Editor::new());
        let (ask, planning) = (Ask::new(), Planning::new());
        let side = stack(&[("day", &list.all), ("event", &editor.all), ("planning", &planning.all)]);
        side.add_css_class("panel");
        let search = search();
        let beside = beside(&search, &side);
        let both = body(&page, &beside);
        let (note, offer) = (Note::new(), Offer::new());
        let bar = bar(&title, &jump_popover);
        let window = framed(app, &[&bar.all, &both, &offer.all, &note.all, &ask.all]);
        let today = now().day;
        Self {
            window,
            store: Store::of_person(),
            chosen: Cell::new(today),
            view: Cell::new(View::Day),
            title,
            jump_head,
            jump_month: Cell::new(today),
            page,
            month,
            year,
            small,
            week,
            shown: Cell::default(),
            bar,
            both,
            least: Cell::default(),
            beside,
            side,
            search,
            list,
            editor,
            note,
            ask,
            offer,
            planning,
            rules: Cell::new(Rules::read(&rules::file())),
            waiting: RefCell::default(),
            refused: RefCell::default(),
            next: Cell::new(None),
            offered: RefCell::default(),
        }
    }

    /// Show today, and say what the person must know.
    pub fn start(self: &Rc<Self>) {
        if self.store.was_damaged() {
            self.note.say(
                &say("Your calendar file could not be read. It is kept as calendar-damaged.ics, and a new one begins."),
                None,
            );
        }
        self.arrange();
        self.show();
        self.check();
        self.focus(self.chosen.get());
    }

    fn show(self: &Rc<Self>) {
        crate::keys::keep(&self.window, || self.draw());
    }

    fn draw(&self) {
        let (chosen, now) = (self.chosen.get(), now());
        self.name(self.window.width());
        let (calendar, marks) = self.store.with(|calendar| self.preview(calendar));
        match self.view.get() {
            View::Month => self.month.show(&calendar, chosen, now.day),
            View::Year => self.year.show(&calendar, chosen, now.day),
            View::Day | View::Week => self.week.show(&calendar, &marks, chosen, now),
        }
        let jump = self.jump_month.get();
        self.jump_head.set_label(&month(jump));
        self.small.show(&calendar, jump, now.day);
        self.list_events(&calendar, &marks, now.day);
    }

    /// The events of the chosen day, or those with the words of the search.
    fn list_events(&self, calendar: &Calendar, marks: &Marks, today: Day) {
        let words = self.search.text();
        if self.search.get_visible() && !words.trim().is_empty() {
            self.list.found(calendar, &words, today);
        } else {
            self.list.show(calendar, marks, self.chosen.get(), today);
        }
    }

    fn choose(self: &Rc<Self>, day: Day) {
        self.chosen.set(day);
        self.jump_month.set(day);
        self.turn_side("day");
        self.show();
    }

    fn choose_from_popover(self: &Rc<Self>, day: Day) {
        self.bar.popdown_date();
        self.choose(day);
    }

    fn step_jump_month(self: &Rc<Self>, months: i64) {
        let next = self
            .jump_month
            .get()
            .month_start()
            .plus_months(months)
            .unwrap_or_else(|| self.jump_month.get());
        self.jump_month.set(next);
        self.show();
    }

    /// The chosen day with the keys, in the month that is seen.
    fn focus(&self, day: Day) {
        let months = [&self.small, &self.month];
        months
            .iter()
            .filter(|month| month.all.is_mapped())
            .for_each(|month| month.focus(day));
    }

    /// Show the day beside the page, or the fields of an event.
    fn turn_side(self: &Rc<Self>, name: &str) {
        self.side.set_visible_child_name(name);
        self.step_back();
        self.arrange();
    }

    fn write_new(self: &Rc<Self>, at: Moment) {
        self.write_span(at, at.plus(60));
    }

    fn write_span(self: &Rc<Self>, from: Moment, to: Moment) {
        self.bar.popdown_date();
        self.choose(from.day);
        self.store.with(|calendar| self.editor.begin_span(calendar, from, to));
        self.turn_side("event");
    }

    fn edit(self: &Rc<Self>, id: &str, at: Day) {
        // While a plan is asked, its tasks are seen at a new and an old place. Both are the same task.
        let id = id.strip_suffix(WAS).unwrap_or(id);
        let Some(event) = self.store.with(|calendar| calendar.find(id).cloned()) else {
            // A task that only the plan has is not there yet.
            return;
        };
        let own = event.when.touches().0;
        let at = if event.repeat.is_some() { at } else { own };
        self.choose(at);
        self.store.with(|calendar| self.editor.open(calendar, &event, at));
        self.turn_side("event");
    }

    /// Keep what the fields say, for every time of the event or for this one alone.
    fn save(self: &Rc<Self>, all: bool) {
        if self.side.visible_child_name().as_deref() != Some("event") {
            return;
        }
        let was = self.editor.was();
        let (whole, alone) = if all { (was, None) } else { (None, was) };
        let id = whole
            .as_ref()
            .map_or_else(|| glib::uuid_string_random().into(), |(event, _)| event.id.clone());
        let event = self.editor.read(&id, all);
        let when = event.when;
        let day = whole.map_or(when.touches().0, |(_, at)| next(&event, at));
        let kept = self.store.change(|calendar| {
            alone.iter().for_each(|(event, at)| calendar.skip(&event.id, *at));
            self.editor.put(calendar, event);
        });
        self.after(kept, &say("Saved."), day);
        self.week.reveal(when);
    }

    fn delete(self: &Rc<Self>, all: bool) {
        let Some((event, at)) = self.editor.was() else { return };
        let kept = self.store.change(|calendar| {
            if all {
                calendar.remove(&event.id);
            } else {
                calendar.skip(&event.id, at);
            }
        });
        self.after(kept, &say("Deleted."), at);
    }

    /// Say how a change went. One that failed leaves the fields as they are.
    fn after(self: &Rc<Self>, kept: std::io::Result<()>, text: &str, day: Day) {
        match kept {
            Ok(()) => {
                self.choose(day);
                self.note.say(text, Some((&say("Undo"), "win.undo")));
                self.focus(day);
                self.check();
            }
            Err(_) => self.note.say(
                &say("Your change could not be saved. Your other events are safe. Try again."),
                None,
            ),
        }
    }

    fn undo(self: &Rc<Self>) {
        self.store.look();
        if self.store.can_undo() {
            let done = self.store.undo().is_ok();
            let text = if done {
                say("Taken back.")
            } else {
                say("Your change could not be saved. Your other events are safe. Try again.")
            };
            self.note.say(&text, None);
            self.choose(self.chosen.get());
            self.check();
        } else {
            // A plan can be taken back also days after it, when nothing else was changed in this window.
            self.plan_back();
        }
    }

    /// Whether the days are seen, and no fields.
    fn is_at_days(&self) -> bool {
        self.side.visible_child_name().as_deref() == Some("day")
    }

    /// Escape closes what lies on top: the note, the fields, the plan, or the search.
    fn cancel(self: &Rc<Self>) {
        self.offered.take();
        if !self.is_at_days() {
            self.turn_side("day");
            self.focus(self.chosen.get());
        } else if self.waiting.borrow().is_some() {
            self.not_now();
        } else if self.search.get_visible() {
            self.search();
        }
        self.note.all.set_visible(false);
    }

    fn search(self: &Rc<Self>) {
        let on = !self.search.get_visible();
        self.search.set_visible(on);
        self.search.set_text("");
        self.turn_side("day");
        if on {
            self.search.grab_focus();
        }
        self.show();
    }

    fn add_actions(self: &Rc<Self>) {
        for (name, work) in DOES {
            let action = gio::SimpleAction::new(name, None);
            let weak = Rc::downgrade(self);
            action.connect_activate(move |_, _| weak.upgrade().iter().for_each(work));
            self.window.add_action(&action);
        }
        let other = gio::SimpleAction::new("other", Some(glib::VariantTy::INT32));
        let weak = Rc::downgrade(self);
        other.connect_activate(move |_, at| {
            let at = at.and_then(glib::Variant::get::<i32>).unwrap_or_default();
            weak.upgrade().iter().for_each(|this| this.other(at as usize));
        });
        self.window.add_action(&other);
        for (name, view) in VIEWS {
            let action = gio::SimpleAction::new_stateful(name, None, &(view == View::Day).to_variant());
            let weak = Rc::downgrade(self);
            action.connect_activate(move |_, _| weak.upgrade().iter().for_each(|this| this.view(view)));
            self.window.add_action(&action);
        }
    }

    fn enter(self: &Rc<Self>) {
        if self.editor.was().is_some_and(|(event, _)| event.repeat.is_some()) {
            self.note.say(
                &say("Choose whether this is for all of them, or only for this one."),
                None,
            );
        } else {
            self.save(true);
        }
    }
}

/// What a part of the window calls. It does nothing when the window is gone.
fn hears<T: Copy + 'static>(weak: &Weak<Window>, does: fn(&Rc<Window>, T)) -> impl Fn(T) + Clone + 'static {
    let weak = weak.clone();
    move |what| weak.upgrade().iter().for_each(|this| does(this, what))
}

fn open_handler(weak: &Weak<Window>) -> Open {
    let on = weak.clone();
    Rc::new(move |id, at| on.upgrade().iter().for_each(|this| this.edit(id, at)))
}

fn add_handler(weak: &Weak<Window>) -> Add {
    let on = weak.clone();
    Rc::new(move |from, to| on.upgrade().iter().for_each(|this| this.write_span(from, to)))
}

fn build_views(weak: &Weak<Window>, open: &Open, add: &Add) -> (Rc<Month>, Year, Rc<Month>, Week) {
    let choose = hears(weak, Window::choose_from_popover);
    let open_day = hears(weak, Window::open_day);
    let open_month = hears(weak, Window::open_month);
    let new = add.clone();
    let on_day = move |day| {
        let from = at_a_good_hour(day);
        new(from, from.plus(60));
    };
    let month = Month::new(false, open_day.clone(), None::<fn(Day)>);
    let year = Year::new(open_month, open_day.clone());
    let small = Month::new(true, choose, Some(on_day));
    let week = Week::new(open_day, open.clone(), add);
    (month, year, small, week)
}

/// The day on which this event begins next, from this day on.
fn next(event: &Event, from: Day) -> Day {
    let times = event.between(from, from.plus(366));
    times.first().map_or(from, |when| when.touches().0)
}

/// The next full hour on this day, or nine o'clock when that would be tomorrow.
fn at_a_good_hour(day: Day) -> Moment {
    at_a_good_hour_at(day, now().minute / 60 + 1)
}

pub(crate) fn at_a_good_hour_at(day: Day, next_hour: u16) -> Moment {
    let hour = if next_hour < 23 { next_hour } else { 9 };
    Moment::new(day, hour * 60).expect("a day has this hour")
}
