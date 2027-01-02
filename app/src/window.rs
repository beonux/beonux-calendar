// SPDX-License-Identifier: GPL-3.0-or-later
//! One window: a month or a week, and beside it the chosen day.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use beonux_calendar_bridge::Store as BridgeStore;
use beonux_calendar_bridge::nlp::parse_natural_event;
use beonux_calendar_bridge::templates::{EventTemplate, upsert_template};
use beonux_calendar_core::{Calendar, Day, Event, Moment, When, write};
use beonux_look::button::{round, toggle};
use beonux_look::menu::{self, Line};
use gtk::prelude::*;
use gtk::{gio, glib};

use crate::day::List;
use crate::edit::Editor;
use crate::month::Month;
use crate::store::{Store, others};
use crate::week::{Add, Open, Week};
use crate::words::{month, now, say};

/// The keys of each action.
pub const KEYS: [(&str, &[&str]); 14] = [
    ("win.new", &["<Control>n"]),
    ("win.quick", &["<Control>k"]),
    ("win.duplicate", &["<Control>d"]),
    ("win.today", &["<Control>t"]),
    ("win.back", &["Page_Up"]),
    ("win.on", &["Page_Down"]),
    ("win.month", &["<Control>1"]),
    ("win.week", &["<Control>2"]),
    ("win.search", &["<Control>f"]),
    ("win.undo", &["<Control>z"]),
    ("win.open", &["<Control>o"]),
    ("win.save", &["<Control>s"]),
    ("win.cancel", &["Escape"]),
    ("window.close", &["<Control>w", "<Control>q"]),
];

/// The width and the height at first: the golden ratio.
const SIZE: (i32, i32) = (987, 610);
/// Below this width the day goes under the month.
const NARROW: i32 = 610;

type Does = fn(&Rc<Window>);

/// Everything in one window.
pub struct Window {
    window: gtk::ApplicationWindow,
    store: Store,
    chosen: Cell<Day>,
    is_week: Cell<bool>,
    title: gtk::Label,
    page: gtk::Stack,
    month: Rc<Month>,
    week: Week,
    bar: gtk::Box,
    both: gtk::Box,
    side: gtk::Stack,
    search: gtk::SearchEntry,
    quick: gtk::Entry,
    list: List,
    editor: Rc<Editor>,
    note: Note,
    /// The events of a file that wait for a yes.
    offered: RefCell<Option<Calendar>>,
}

/// One line at the foot of the window, with one button.
struct Note {
    all: gtk::Box,
    text: gtk::Label,
    button: gtk::Button,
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
        let on = weak.clone();
        let choose = move |day| on.upgrade().iter().for_each(|this| this.choose(day));
        let on = weak.clone();
        let open: Open = Rc::new(move |id, at| on.upgrade().iter().for_each(|this| this.edit(id, at)));
        let on = weak.clone();
        let add: Add = Rc::new(move |at| on.upgrade().iter().for_each(|this| this.write_new(at)));
        let new = add.clone();
        let on_day = move |day| new(at_a_good_hour(day));
        let title = gtk::Label::builder().css_classes(["title"]).xalign(0.0).build();
        let month = Month::new(choose.clone(), on_day);
        let week = Week::new(choose, open.clone(), &add);
        let page = gtk::Stack::builder()
            .vhomogeneous(false)
            .hexpand(true)
            .vexpand(true)
            .build();
        page.add_named(&month.all, Some("month"));
        page.add_named(&week.all, Some("week"));
        let (list, editor) = (List::new(open), Editor::new());
        let side = gtk::Stack::builder().vhomogeneous(false).css_classes(["panel"]).build();
        side.add_named(&list.all, Some("day"));
        side.add_named(&editor.all, Some("event"));
        let search = gtk::SearchEntry::builder()
            .placeholder_text(say("Search"))
            .css_classes(["field"])
            .visible(false)
            .build();
        let quick = gtk::Entry::builder()
            .placeholder_text(say("Lunch with Sarah next Friday at 12:30 for 1h"))
            .css_classes(["field"])
            .visible(false)
            .build();
        let beside = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(8)
            .css_classes(["beside"])
            .build();
        beside.append(&quick);
        beside.append(&search);
        beside.append(&side);
        let both = gtk::Box::builder()
            .spacing(13)
            .vexpand(true)
            .css_classes(["body"])
            .build();
        both.append(&page);
        both.append(&beside);
        let note = Note::new();
        let all = gtk::Box::new(gtk::Orientation::Vertical, 0);
        let bar = bar(&title);
        for part in [&bar, &both, &note.all] {
            all.append(part);
        }
        // It lets the window become narrower than its parts, which then stand below each other.
        let room = gtk::ScrolledWindow::builder()
            .child(&all)
            .hscrollbar_policy(gtk::PolicyType::External)
            .vscrollbar_policy(gtk::PolicyType::Never)
            .build();
        let window = gtk::ApplicationWindow::builder()
            .application(app)
            .title(say("Calendar"))
            .default_width(SIZE.0)
            .default_height(SIZE.1)
            .decorated(false)
            .child(&room)
            .css_classes(["beonux"])
            .build();
        Self {
            window,
            store: Store::of_person(),
            chosen: Cell::new(now().day),
            is_week: Cell::new(false),
            title,
            page,
            month,
            week,
            bar,
            both,
            side,
            search,
            quick,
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
        self.show();
        self.month.focus(self.chosen.get());
    }

    fn listen(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        self.search
            .connect_search_changed(move |_| weak.upgrade().iter().for_each(Self::show));
        let weak = Rc::downgrade(self);
        self.quick
            .connect_activate(move |_| weak.upgrade().iter().for_each(Self::commit_quick));
        // Another program, such as the top bar, may write the same file.
        let folder = self.store.file().parent().map(gio::File::for_path);
        let watch = folder.and_then(|folder| {
            folder
                .monitor_directory(gio::FileMonitorFlags::WATCH_MOVES, gio::Cancellable::NONE)
                .ok()
        });
        let weak = Rc::downgrade(self);
        if let Some(watch) = &watch {
            watch.connect_changed(move |_, _, _, _| {
                weak.upgrade()
                    .iter()
                    .filter(|this| this.store.look())
                    .for_each(Self::show);
            });
        }
        // Once a minute the line for now moves on, and at midnight the day does.
        let weak = Rc::downgrade(self);
        let minute = glib::timeout_add_seconds_local(60, move || {
            weak.upgrade().iter().for_each(Self::show);
            glib::ControlFlow::Continue
        });
        let held = RefCell::new(Some((watch, minute)));
        self.window.connect_destroy(move |_| {
            if let Some((_, minute)) = held.take() {
                minute.remove();
            }
        });
        let weak = Rc::downgrade(self);
        self.window.connect_realize(move |window| {
            let weak = weak.clone();
            window.surface().iter().for_each(|surface| {
                let weak = weak.clone();
                surface.connect_layout(move |_, width, _| {
                    let weak = weak.clone();
                    // The parts have their new size after this.
                    glib::idle_add_local_once(move || weak.upgrade().iter().for_each(|this| this.fit(width)));
                });
            });
        });
    }

    /// While an event is written, a narrow window has only room for its fields.
    fn make_room(&self) {
        let narrow = self.both.orientation() == gtk::Orientation::Vertical;
        let writes = self.side.visible_child_name().as_deref() == Some("event");
        self.page.set_visible(!(narrow && writes));
    }

    /// The window has another size.
    fn fit(self: &Rc<Self>, width: i32) {
        let side = if width < NARROW {
            gtk::Orientation::Vertical
        } else {
            gtk::Orientation::Horizontal
        };
        self.both.set_orientation(side);
        self.bar.set_orientation(side);
        self.make_room();
        let other_days = self.week.take(if width < NARROW { 3 } else { 7 });
        if self.month.measure() || other_days {
            self.show();
        }
    }

    fn show(self: &Rc<Self>) {
        let (chosen, now) = (self.chosen.get(), now());
        self.title.set_label(&month(chosen));
        let words = self.search.text();
        self.store.with(|calendar| {
            if self.is_week.get() {
                self.week.show(calendar, chosen, now);
            } else {
                self.month.show(calendar, chosen, now.day);
            }
            if self.search.is_visible() && !words.trim().is_empty() {
                self.list.found(calendar, &words, now.day);
            } else {
                self.list.show(calendar, chosen, now.day);
            }
        });
    }

    fn choose(self: &Rc<Self>, day: Day) {
        self.chosen.set(day);
        self.side.set_visible_child_name("day");
        self.show();
    }

    /// Go so many pages on.
    fn turn(self: &Rc<Self>, pages: i64) {
        let chosen = self.chosen.get();
        let day = if self.is_week.get() {
            chosen.plus(pages * self.week.days())
        } else {
            // A shorter month has its last day instead.
            let first = chosen.month_start().plus_months(pages).unwrap_or(chosen);
            let after = first.plus_months(1).unwrap_or(first.plus(31));
            first.plus(i64::from(chosen.date().day) - 1).min(after.plus(-1))
        };
        self.choose(day);
    }

    fn view(self: &Rc<Self>, is_week: bool) {
        self.is_week.set(is_week);
        let (name, other) = if is_week { ("week", "month") } else { ("month", "week") };
        self.page.set_visible_child_name(name);
        self.window.change_action_state(name, &true.to_variant());
        self.window.change_action_state(other, &false.to_variant());
        self.show();
    }

    fn write_new(self: &Rc<Self>, at: Moment) {
        self.choose(at.day);
        self.editor.begin(at);
        self.side.set_visible_child_name("event");
    }

    fn edit(self: &Rc<Self>, id: &str, at: Day) {
        self.choose(at);
        self.store.with(|calendar| {
            calendar
                .find(id)
                .into_iter()
                .for_each(|event| self.editor.open(event, at))
        });
        self.side.set_visible_child_name("event");
    }

    /// Keep what the fields say, for every time of the event or for this one alone.
    fn save(self: &Rc<Self>, all: bool) {
        if self.side.visible_child_name().as_deref() != Some("event") {
            return;
        }
        let was = self.editor.was();
        let id = match &was {
            Some((event, _)) if all => event.id.clone(),
            _ => glib::uuid_string_random().to_string(),
        };
        let event = self.editor.read(&id, all);
        let day = match &was {
            Some((_, at)) if all => event
                .between(*at, at.plus(366))
                .first()
                .map_or(*at, |when| when.touches().0),
            _ => event.when.touches().0,
        };
        let kept = self.store.change(|calendar| {
            if let Some((event, at)) = was.filter(|_| !all) {
                calendar.skip(&event.id, at);
            }
            calendar.put(event);
        });
        self.after(kept, &say("Saved."), day);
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
                self.month.focus(day);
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

    /// Escape closes what lies on top: the note, the fields, quick entry, or the search.
    fn cancel(self: &Rc<Self>) {
        self.offered.take();
        if self.side.visible_child_name().as_deref() == Some("event") {
            self.side.set_visible_child_name("day");
            self.month.focus(self.chosen.get());
        } else if self.quick.is_visible() {
            self.quick.set_visible(false);
            self.quick.set_text("");
        } else if self.search.is_visible() {
            self.search();
        }
        self.note.all.set_visible(false);
    }

    fn toggle_quick(self: &Rc<Self>) {
        let on = !self.quick.is_visible();
        self.quick.set_visible(on);
        self.quick.set_text("");
        if on {
            self.quick.grab_focus();
        }
    }

    fn commit_quick(self: &Rc<Self>) {
        let text = self.quick.text().trim().to_owned();
        if text.is_empty() {
            return;
        }
        let now = now();
        let draft = parse_natural_event(&text, self.chosen.get(), now.minute);
        let when = if draft.all_day {
            When::days(draft.from_day, draft.to_day)
        } else {
            let from = Moment::new(draft.from_day, draft.from_minute).unwrap_or(now);
            let to = Moment::new(draft.to_day, draft.to_minute).unwrap_or_else(|| from.plus(60));
            When::times(from, to)
        };
        let id = glib::uuid_string_random().to_string();
        let mut event = Event::new(&id, if draft.title.is_empty() { &text } else { &draft.title }, when);
        event.place = draft.place;
        event.colour = draft.colour;
        let focus = draft.from_day;
        let kept = self.store.change(|calendar| calendar.put(event));
        self.quick.set_text("");
        self.quick.set_visible(false);
        self.after(kept, &say("Saved."), focus);
    }

    fn duplicate(self: &Rc<Self>) {
        if self.side.visible_child_name().as_deref() != Some("event") {
            return;
        }
        self.editor.duplicate_as_new();
        self.note.say(&say("Duplicated. Press Done to save the copy."), None);
    }

    fn save_template(self: &Rc<Self>) {
        if self.side.visible_child_name().as_deref() != Some("event") {
            return;
        }
        let id = glib::uuid_string_random().to_string();
        let event = self.editor.read(&id, true);
        let name = if event.title.is_empty() {
            say("New Event")
        } else {
            event.title.clone()
        };
        let (all_day, duration_minutes) = match event.when {
            When::Days(..) => (true, 60),
            When::Times(from, to) => (false, (to.minutes() - from.minutes()).clamp(15, 1_440)),
        };
        let template = EventTemplate {
            id,
            name,
            title: event.title,
            place: event.place,
            notes: event.notes,
            colour: event.colour,
            all_day,
            duration_minutes,
            repeat_choice: 0,
        };
        let bridge_store = BridgeStore::at(self.store.file().to_path_buf());
        let text = if upsert_template(&bridge_store, template).is_ok() {
            say("Template saved.")
        } else {
            say("Your change could not be saved. Your other events are safe. Try again.")
        };
        self.note.say(&text, None);
    }

    fn search(self: &Rc<Self>) {
        let on = !self.search.is_visible();
        self.search.set_visible(on);
        self.search.set_text("");
        self.side.set_visible_child_name("day");
        if on {
            self.search.grab_focus();
        }
        self.show();
    }

    /// A calendar file that somebody sent. Its events are added after a yes.
    pub fn offer(self: &Rc<Self>, file: &gio::File) {
        let weak = Rc::downgrade(self);
        file.load_contents_async(gio::Cancellable::NONE, move |read| {
            let Some(this) = weak.upgrade() else { return };
            let found = read.ok().and_then(|(bytes, _)| others(&bytes).ok());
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
    fn take(self: &Rc<Self>) {
        let Some(new) = self.offered.take() else { return };
        let day = new.events[0].when.touches().0;
        let kept = self
            .store
            .change(|calendar| new.events.into_iter().for_each(|event| calendar.put(event)));
        self.after(kept, &say("Added."), day);
    }

    fn open_file(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        dialog().open(Some(&self.window), gio::Cancellable::NONE, move |chosen| {
            weak.upgrade()
                .iter()
                .zip(&chosen.ok())
                .for_each(|(this, file)| this.offer(file));
        });
    }

    fn save_copy(self: &Rc<Self>) {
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
        let done = file.replace_contents(
            text.as_bytes(),
            None,
            false,
            gio::FileCreateFlags::PRIVATE,
            gio::Cancellable::NONE,
        );
        let said = if done.is_ok() {
            say("The copy is saved.")
        } else {
            say("Your change could not be saved. Your other events are safe. Try again.")
        };
        self.note.say(&said, None);
    }

    fn add_actions(self: &Rc<Self>) {
        let does: [(&str, Does); 19] = [
            ("new", |this| this.write_new(at_a_good_hour(this.chosen.get()))),
            ("quick", Self::toggle_quick),
            ("duplicate", Self::duplicate),
            ("save-template", Self::save_template),
            ("today", |this| this.choose(now().day)),
            ("back", |this| this.turn(-1)),
            ("on", |this| this.turn(1)),
            ("search", Self::search),
            ("undo", Self::undo),
            ("take", Self::take),
            ("open", Self::open_file),
            ("copy", Self::save_copy),
            ("cancel", Self::cancel),
            ("save-all", |this| this.save(true)),
            ("save-one", |this| this.save(false)),
            ("delete-all", |this| this.delete(true)),
            ("delete-one", |this| this.delete(false)),
            // Whoever ends with a key is asked when an event has more than one time.
            ("enter", Self::enter),
            ("save", Self::enter),
        ];
        for (name, work) in does {
            let action = gio::SimpleAction::new(name, None);
            let weak = Rc::downgrade(self);
            action.connect_activate(move |_, _| weak.upgrade().iter().for_each(work));
            self.window.add_action(&action);
        }
        for (name, is_week) in [("month", false), ("week", true)] {
            let action = gio::SimpleAction::new_stateful(name, None, &(!is_week).to_variant());
            let weak = Rc::downgrade(self);
            action.connect_activate(move |_, _| weak.upgrade().iter().for_each(|this| this.view(is_week)));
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

/// The next full hour on this day, or nine o'clock when that would be tomorrow.
fn at_a_good_hour(day: Day) -> Moment {
    let hour = now().minute / 60 + 1;
    let hour = if hour < 23 { hour } else { 9 };
    Moment::new(day, hour * 60).expect("a day has this hour")
}

fn dialog() -> gtk::FileDialog {
    let filter = gtk::FileFilter::new();
    filter.set_name(Some(&say("Calendar files")));
    filter.add_mime_type("text/calendar");
    filter.add_suffix("ics");
    gtk::FileDialog::builder().modal(true).default_filter(&filter).build()
}

impl Note {
    fn new() -> Self {
        let text = gtk::Label::builder().xalign(0.0).wrap(true).hexpand(true).build();
        let button = gtk::Button::builder().css_classes(["plain"]).build();
        let close = round("window-close-symbolic", &say("Close this line"));
        close.set_action_name(Some("win.cancel"));
        let all = gtk::Box::builder()
            .spacing(8)
            .css_classes(["note"])
            .visible(false)
            .build();
        all.append(&text);
        all.append(&button);
        all.append(&close);
        Self { all, text, button }
    }

    fn say(&self, text: &str, button: Option<(&str, &str)>) {
        self.text.set_label(text);
        self.button.set_visible(button.is_some());
        if let Some((name, action)) = button {
            self.button.set_label(name);
            self.button.set_action_name(Some(action));
        }
        self.all.set_visible(true);
        self.text.announce(text, gtk::AccessibleAnnouncementPriority::Medium);
    }
}

/// The bar above the page.
fn bar(title: &gtk::Label) -> gtk::Box {
    let bar = gtk::Box::builder().css_classes(["bar"]).spacing(5).build();
    let (first, second) = (
        gtk::Box::new(gtk::Orientation::Horizontal, 5),
        gtk::Box::new(gtk::Orientation::Horizontal, 5),
    );
    first.set_hexpand(true);
    first.append(&menu());
    first.append(title);
    bar.append(&first);
    bar.append(&second);
    let press = |button: &gtk::Button, action: &str| {
        button.set_action_name(Some(action));
        second.append(button);
    };
    press(&round("go-previous-symbolic", &say("Back")), "win.back");
    let today = gtk::Button::builder()
        .label(say("Today"))
        .css_classes(["plain"])
        .valign(gtk::Align::Center)
        .build();
    press(&today, "win.today");
    press(&round("go-next-symbolic", &say("Forward")), "win.on");
    for (symbol, name, action) in [
        ("view-grid-symbolic", say("Month"), "win.month"),
        ("view-dual-symbolic", say("Week"), "win.week"),
    ] {
        press(toggle(symbol, &name).upcast_ref(), action);
    }
    press(&round("search-symbolic", &say("Search")), "win.search");
    bar
}

fn menu() -> gtk::MenuButton {
    let (new, quick, undo, open, copy) = (
        say("New Event"),
        say("Quick Entry"),
        say("Undo"),
        say("Open a Calendar File"),
        say("Save a Copy"),
    );
    let line = |symbol, name, keys, action| Line {
        symbol,
        name,
        keys,
        action,
    };
    menu::of(
        &say("App menu"),
        &[
            line("list-add-symbolic", &new, "Ctrl N", "win.new"),
            line("starred-symbolic", &quick, "Ctrl K", "win.quick"),
            line("edit-undo-symbolic", &undo, "Ctrl Z", "win.undo"),
            line("document-open-symbolic", &open, "Ctrl O", "win.open"),
            line("document-save-as-symbolic", &copy, "", "win.copy"),
        ],
    )
}
