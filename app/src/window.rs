// SPDX-License-Identifier: GPL-3.0-or-later
//! One window: a day with its hours and a small month beside it, a week, or a month.

mod bar;
mod files;
mod note;
mod pages;

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use beonux_calendar_core::{Calendar, Day, Event, Moment};
use gtk::prelude::*;
use gtk::{gio, glib};

use crate::day::List;
use crate::edit::Editor;
use crate::month::Month;
use crate::store::Store;
use crate::week::{Add, Open, Week};
use crate::words::{month, now, say};
use bar::{Bar, bar};
use note::Note;
use pages::{VIEWS, View};

/// The keys of each action.
pub const KEYS: [(&str, &[&str]); 13] = [
    ("win.new", &["<Control>n"]),
    ("win.today", &["<Control>t"]),
    ("win.back", &["Page_Up"]),
    ("win.on", &["Page_Down"]),
    ("win.day", &["<Control>1"]),
    ("win.week", &["<Control>2"]),
    ("win.month", &["<Control>3"]),
    ("win.search", &["<Control>f"]),
    ("win.undo", &["<Control>z"]),
    ("win.open", &["<Control>o"]),
    ("win.save", &["<Control>s"]),
    ("win.cancel", &["Escape"]),
    ("window.close", &["<Control>w", "<Control>q"]),
];

/// Below this width the days take the space at the edges. A quarter of a screen of 1280 points is 304 wide.
const SLIM: i32 = 377;

/// The width and the height at first: the golden ratio.
const SIZE: (i32, i32) = (987, 610);

type Does = fn(&Rc<Window>);

/// What each action does.
const DOES: [(&str, Does); 16] = [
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
    ("save-all", |this| this.save(true)),
    ("save-one", |this| this.save(false)),
    ("delete-all", |this| this.delete(true)),
    ("delete-one", |this| this.delete(false)),
    // Whoever ends with a key is asked when an event has more than one time.
    ("enter", Window::enter),
    ("save", Window::enter),
];

/// Everything in one window.
pub struct Window {
    window: gtk::ApplicationWindow,
    store: Store,
    chosen: Cell<Day>,
    view: Cell<View>,
    title: gtk::Label,
    page: gtk::Stack,
    /// The month as a page, and the small one beside a day.
    month: Rc<Month>,
    small: Rc<Month>,
    week: Week,
    /// How many days the page has, as it was drawn last.
    shown: Cell<i64>,
    bar: Bar,
    both: gtk::Box,
    /// The least width in which the parts stand beside each other, once it was measured.
    least: Cell<Option<i32>>,
    beside: gtk::Box,
    side: gtk::Stack,
    search: gtk::SearchEntry,
    list: List,
    editor: Rc<Editor>,
    note: Note,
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
        let choose = hears(weak, Self::choose);
        let open_day = hears(weak, Self::open_day);
        let on = weak.clone();
        let open: Open = Rc::new(move |id, at| on.upgrade().iter().for_each(|this| this.edit(id, at)));
        let add: Add = Rc::new(hears(weak, Self::write_new));
        let new = add.clone();
        let on_day = move |day| new(at_a_good_hour(day));
        let title = gtk::Label::builder().css_classes(["title"]).xalign(0.0).build();
        let month = Month::new(false, open_day.clone(), |_| {});
        let small = Month::new(true, choose, on_day);
        let week = Week::new(open_day, open.clone(), &add);
        let page = stack(&[("week", &week.all), ("month", &month.all)]);
        page.set_hexpand(true);
        page.set_vexpand(true);
        let (list, editor) = (List::new(open), Editor::new());
        let side = stack(&[("day", &list.all), ("event", &editor.all)]);
        side.add_css_class("panel");
        let search = gtk::SearchEntry::builder()
            .placeholder_text(say("Search"))
            .css_classes(["field"])
            .visible(false)
            .build();
        let beside = beside(&search, &small.all, &side);
        let both = gtk::Box::builder()
            .spacing(13)
            .vexpand(true)
            .css_classes(["body"])
            .build();
        both.append(&page);
        both.append(&beside);
        let note = Note::new();
        let bar = bar(&title);
        let window = framed(app, &[&bar.all, &both, &note.all]);
        Self {
            window,
            store: Store::of_person(),
            chosen: Cell::new(now().day),
            view: Cell::new(View::Day),
            title,
            page,
            month,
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
        self.focus(self.chosen.get());
    }

    fn listen(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        self.search
            .connect_search_changed(move |_| weak.upgrade().iter().for_each(Self::show));
        // Once a minute the line for now moves on, and at midnight the day does.
        let weak = Rc::downgrade(self);
        let minute = glib::timeout_add_seconds_local(60, move || {
            weak.upgrade().iter().for_each(Self::show);
            glib::ControlFlow::Continue
        });
        let held = RefCell::new(Some((self.watch(), minute)));
        self.window.connect_destroy(move |_| {
            if let Some((_, minute)) = held.take() {
                minute.remove();
            }
        });
        let weak = Rc::downgrade(self);
        self.window.connect_realize(move |window| {
            window.surface().iter().for_each(|surface| fits(surface, &weak));
        });
    }

    /// Another program, such as the top bar, may write the same file.
    fn watch(self: &Rc<Self>) -> Option<gio::FileMonitor> {
        let folder = gio::File::for_path(self.store.file().parent()?);
        let watch = folder.monitor_directory(gio::FileMonitorFlags::WATCH_MOVES, gio::Cancellable::NONE);
        let weak = Rc::downgrade(self);
        let looks = move |this: &Rc<Self>| {
            if this.store.look() {
                this.show();
            }
        };
        watch
            .inspect(|watch| {
                watch.connect_changed(move |_, _, _, _| weak.upgrade().iter().for_each(looks));
            })
            .ok()
    }

    fn show(self: &Rc<Self>) {
        let (chosen, now) = (self.chosen.get(), now());
        self.title.set_label(&month(chosen));
        self.store.with(|calendar| {
            if self.view.get() == View::Month {
                self.month.show(calendar, chosen, now.day);
            } else {
                self.week.show(calendar, chosen, now);
            }
            self.small.show(calendar, chosen, now.day);
            self.list_events(calendar, now.day);
        });
    }

    /// The events of the chosen day, or those with the words of the search.
    fn list_events(&self, calendar: &Calendar, today: Day) {
        let words = self.search.text();
        if self.search.is_visible() && !words.trim().is_empty() {
            self.list.found(calendar, &words, today);
        } else {
            self.list.show(calendar, self.chosen.get(), today);
        }
    }

    fn choose(self: &Rc<Self>, day: Day) {
        self.chosen.set(day);
        self.turn_side("day");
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
        self.arrange();
    }

    fn write_new(self: &Rc<Self>, at: Moment) {
        self.choose(at.day);
        self.editor.begin(at);
        self.turn_side("event");
    }

    fn edit(self: &Rc<Self>, id: &str, at: Day) {
        self.choose(at);
        self.store.with(|calendar| {
            calendar
                .find(id)
                .into_iter()
                .for_each(|event| self.editor.open(event, at))
        });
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
            calendar.put(event);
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
            }
            Err(_) => self.note.say(
                &say("Your change could not be saved. Your other events are safe. Try again."),
                None,
            ),
        }
    }

    fn undo(self: &Rc<Self>) {
        if self.store.can_undo() {
            let done = self.store.undo().is_ok();
            let text = if done {
                say("Taken back.")
            } else {
                say("Your change could not be saved. Your other events are safe. Try again.")
            };
            self.note.say(&text, None);
            self.choose(self.chosen.get());
        }
    }

    /// Escape closes what lies on top: the note, the fields, or the search.
    fn cancel(self: &Rc<Self>) {
        self.offered.take();
        if self.side.visible_child_name().as_deref() == Some("event") {
            self.turn_side("day");
            self.focus(self.chosen.get());
        } else if self.search.is_visible() {
            self.search();
        }
        self.note.all.set_visible(false);
    }

    fn search(self: &Rc<Self>) {
        let on = !self.search.is_visible();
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

/// Tell the window when it has another size.
fn fits(surface: &gtk::gdk::Surface, weak: &Weak<Window>) {
    let weak = weak.clone();
    surface.connect_layout(move |_, width, _| {
        let weak = weak.clone();
        // The parts have their new size after this.
        glib::idle_add_local_once(move || weak.upgrade().iter().for_each(|this| this.fit(width)));
    });
}

/// Pages of which one is seen.
fn stack(pages: &[(&str, &gtk::Box)]) -> gtk::Stack {
    let stack = gtk::Stack::builder().vhomogeneous(false).hhomogeneous(false).build();
    for (name, page) in pages {
        stack.add_named(*page, Some(name));
    }
    stack
}

/// What stands beside the page: the small month, and the chosen day or the fields of an event.
fn beside(search: &gtk::SearchEntry, month: &gtk::Box, side: &gtk::Stack) -> gtk::Box {
    let beside = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(8)
        // The page has all the room that is left.
        .hexpand(false)
        .css_classes(["beside"])
        .build();
    beside.append(search);
    beside.append(month);
    beside.append(side);
    beside
}

/// The window around its parts.
fn framed(app: &gtk::Application, parts: &[&gtk::Box]) -> gtk::ApplicationWindow {
    let all = gtk::Box::new(gtk::Orientation::Vertical, 0);
    for part in parts {
        all.append(*part);
    }
    // It lets the window become narrower than its parts, which then stand below each other.
    let room = gtk::ScrolledWindow::builder()
        .child(&all)
        .hscrollbar_policy(gtk::PolicyType::External)
        .vscrollbar_policy(gtk::PolicyType::Never)
        .build();
    gtk::ApplicationWindow::builder()
        .application(app)
        .title(say("Calendar"))
        .default_width(SIZE.0)
        .default_height(SIZE.1)
        .decorated(false)
        .child(&room)
        .css_classes(["beonux"])
        .build()
}

/// The day on which this event begins next, from this day on.
fn next(event: &Event, from: Day) -> Day {
    let times = event.between(from, from.plus(366));
    times.first().map_or(from, |when| when.touches().0)
}

/// The next full hour on this day, or nine o'clock when that would be tomorrow.
fn at_a_good_hour(day: Day) -> Moment {
    let hour = now().minute / 60 + 1;
    let hour = if hour < 23 { hour } else { 9 };
    Moment::new(day, hour * 60).expect("a day has this hour")
}
