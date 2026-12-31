// SPDX-License-Identifier: GPL-3.0-or-later
//! The app as a person uses it, in a real GTK on a screen that nobody sees.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![cfg_attr(not(target_os = "linux"), allow(missing_docs))]

#[cfg(not(target_os = "linux"))]
fn main() {}

#[cfg(target_os = "linux")]
fn main() {
    linux::main();
}

#[cfg(target_os = "linux")]
mod linux {
    use std::fs;
    use std::path::PathBuf;
    use std::process::Command;
    use std::time::{Duration, Instant};

    use gtk::prelude::*;
    use gtk::{gio, glib};

    type Try = fn(&Seen);

    pub fn main() {
        // A home of its own, so that no try sees the events of a person.
        if std::env::var_os("BEONUX_TRY").is_none() {
            let home = std::env::temp_dir().join(format!("beonux-calendar-window-{}", std::process::id()));
            let mut again = Command::new(std::env::current_exe().unwrap());
            let done = again
                .env("BEONUX_TRY", "1")
                .env("XDG_DATA_HOME", &home)
                .env("TZ", "Europe/London")
                .status();
            let _ = fs::remove_dir_all(home);
            std::process::exit(done.unwrap().code().unwrap_or(1));
        }
        let work = glib::MainContext::default();
        let _owner = work.acquire().unwrap();
        let app = beonux_calendar::app();
        app.set_flags(app.flags() | gio::ApplicationFlags::NON_UNIQUE);
        app.register(gio::Cancellable::NONE).unwrap();
        let tries: [(&str, Try); 14] = [
            ("today is chosen at the start", start),
            ("every button has room for a finger", room_for_a_finger),
            ("a narrow window has everything below each other", narrow),
            ("a new event is written, seen, changed and deleted", life),
            ("a mistake is taken back", undo),
            ("the end moves with the beginning, and is never before it", hours),
            ("one time of an event changes alone", one),
            ("all times of an event change together", many),
            ("another rhythm has a last day", rhythm),
            ("a day is chosen from a month", dates),
            ("a week shows its hours", week),
            ("an event is found by its words", search),
            ("a calendar file is added after a yes", file),
            ("a change of the top bar is seen", other),
        ];
        for (name, attempt) in tries {
            let _ = fs::remove_file(kept());
            app.activate();
            let seen = Seen(app.windows().remove(0));
            until("the window has its size", || seen.0.width() > 0);
            attempt(&seen);
            seen.0.close();
            until("the window is closed", || app.windows().is_empty());
            println!("ok    {name}");
        }
        damaged(&app);
        println!("ok    a damaged file is kept, and said");
        program();
        println!("ok    the program starts, and answers the top bar");
    }

    fn kept() -> PathBuf {
        glib::user_data_dir().join("beonux-calendar/calendar.ics")
    }

    /// Let GTK work until this holds.
    fn until(what: &str, holds: impl Fn() -> bool) {
        let end = Instant::now() + Duration::from_secs(20);
        while !holds() {
            assert!(Instant::now() < end, "still not: {what}");
            glib::MainContext::default().iteration(false);
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// Everything in a widget that is seen.
    fn all(inside: &gtk::Widget) -> Vec<gtk::Widget> {
        let mut found = vec![inside.clone()];
        let mut child = inside.first_child();
        while let Some(widget) = child {
            if widget.is_child_visible() && widget.is_visible() {
                found.extend(all(&widget));
            }
            child = widget.next_sibling();
        }
        found
    }

    /// The lines of a list, however deep they are.
    fn lines(inside: &gtk::Widget) -> Vec<gtk::ToggleButton> {
        let children = std::iter::successors(inside.first_child(), gtk::Widget::next_sibling);
        children
            .flat_map(|child| {
                child
                    .clone()
                    .downcast()
                    .map_or_else(|_| lines(&child), |line| vec![line])
            })
            .collect()
    }

    struct Seen(gtk::Window);

    impl Seen {
        fn parts<T: IsA<gtk::Widget>>(&self) -> Vec<T> {
            let parts = all(self.0.upcast_ref()).into_iter();
            parts.filter_map(|part| part.downcast().ok()).collect()
        }

        fn of_class<T: IsA<gtk::Widget>>(&self, class: &str) -> Vec<T> {
            let mut parts = self.parts::<T>();
            parts.retain(|part| part.has_css_class(class));
            parts
        }

        fn text(&self, class: &str) -> String {
            self.of_class::<gtk::Label>(class)[0].label().into()
        }

        /// What the words of all labels with this class are.
        fn texts(&self, class: &str) -> Vec<String> {
            self.of_class::<gtk::Label>(class)
                .iter()
                .map(|label| label.label().into())
                .collect()
        }

        fn act(&self, name: &str) {
            WidgetExt::activate_action(&self.0, &format!("win.{name}"), None).unwrap();
        }

        fn press(&self, name: &str) {
            let mut buttons = self.parts::<gtk::Button>().into_iter();
            let named = |button: &gtk::Button| {
                button.label().is_some_and(|text| text == name)
                    || button.tooltip_text().is_some_and(|text| text == name)
            };
            buttons
                .find(named)
                .unwrap_or_else(|| panic!("no button {name}"))
                .emit_clicked();
        }

        /// The field with this name: a day, a title or a time.
        fn entry(&self, name: &str) -> gtk::Entry {
            let mut entries = self.parts::<gtk::Entry>().into_iter();
            let named = |entry: &gtk::Entry| {
                entry.placeholder_text().is_some_and(|text| text == name)
                    || entry.tooltip_text().is_some_and(|text| text == name)
            };
            entries.find(named).unwrap_or_else(|| panic!("no field {name}"))
        }

        fn day(&self, name: &str) -> gtk::MenuButton {
            let mut days = self.parts::<gtk::MenuButton>().into_iter();
            days.find(|day| day.tooltip_text().is_some_and(|text| text == name))
                .unwrap()
        }

        fn write(&self, name: &str, text: &str) {
            let entry = self.entry(name);
            entry.set_text(text);
            entry.emit_activate();
        }

        /// The chosen line of the list for the rhythm, and how many there are. A person can choose another one.
        fn repeats(&self, press: Option<usize>) -> (usize, usize) {
            let choices = self.of_class::<gtk::MenuButton>("choice").into_iter();
            let lists = choices.filter_map(|button| Some(lines(&button.popover()?.child()?)));
            let lines = lists
                .into_iter()
                .find(|lines| !lines.is_empty())
                .expect("a list with lines");
            press.iter().for_each(|&at| lines[at].emit_clicked());
            let chosen = lines.iter().position(gtk::ToggleButton::is_active).unwrap();
            (chosen, lines.len())
        }

        /// A new event with this title that begins at nine.
        fn add(&self, title: &str, repeat: usize) {
            self.act("new");
            self.entry("Beginning").set_text("9");
            self.entry("Beginning").emit_activate();
            self.repeats(Some(repeat));
            self.entry("What is it?").set_text(title);
            self.press("Done");
        }

        /// The rows of the chosen day: title, and when it is.
        fn rows(&self) -> Vec<String> {
            let rows = self.of_class::<gtk::Button>("row");
            let text = |row: &gtk::Button| {
                let parts = all(row.upcast_ref())
                    .into_iter()
                    .filter_map(|part| part.downcast::<gtk::Label>().ok());
                parts
                    .map(|label| label.label().to_string())
                    .collect::<Vec<_>>()
                    .join(" | ")
            };
            rows.iter().map(text).collect()
        }

        fn note(&self) -> String {
            let note = &self.of_class::<gtk::Box>("note")[0];
            note.first_child().and_downcast::<gtk::Label>().unwrap().label().into()
        }

        /// How many days of the page show an event with this title.
        fn days_with(&self, title: &str) -> usize {
            self.texts("event").iter().filter(|text| text.ends_with(title)).count()
        }

        fn sizes(&self) {
            until("the days know how many events fit", || {
                self.of_class::<gtk::Button>("day").iter().all(|day| day.height() > 55)
            });
            // One more turn, in which the number of events is counted.
            let end = Instant::now() + Duration::from_millis(100);
            until("the page is drawn again", || Instant::now() > end);
        }
    }

    fn start(seen: &Seen) {
        let now = glib::DateTime::now_local().unwrap();
        assert_eq!(seen.of_class::<gtk::Button>("day").len(), 42);
        let today = &seen.of_class::<gtk::Button>("today")[0];
        assert!(today.has_css_class("chosen"));
        assert_eq!(seen.text("title"), now.format("%B %Y").unwrap());
        assert!(
            seen.text("chosen-day")
                .ends_with(now.format("%-d %B").unwrap().as_str())
        );
        assert!(seen.texts("quiet").contains(&"Nothing on this day.".to_owned()));
        // The keys go through the pages, and a shorter month has its last day.
        (0..12).for_each(|_| seen.act("on"));
        assert_eq!(
            seen.text("title"),
            format!("{} {}", now.format("%B").unwrap(), now.year() + 1)
        );
        seen.act("back");
        assert_ne!(seen.text("title"), now.format("%B %Y").unwrap());
        seen.act("today");
        assert_eq!(seen.text("title"), now.format("%B %Y").unwrap());
        assert!(!kept().exists(), "looking writes nothing");
    }

    /// Every button is large enough, and nothing is cut off.
    fn look(seen: &Seen, page: &str) {
        until("all have their size", || {
            seen.parts::<gtk::Button>().iter().all(|button| button.width() > 0)
        });
        for button in seen.parts::<gtk::Button>() {
            let place = button.compute_bounds(&seen.0).unwrap();
            assert!(
                place.width() >= 44.0 && place.height() >= 44.0,
                "{page}: {button:?}: {place:?}"
            );
            assert!(
                place.x() >= 0.0 && place.x() + place.width() <= seen.0.width() as f32,
                "{page}: {button:?} is cut off"
            );
        }
    }

    fn narrow(seen: &Seen) {
        seen.0.set_default_size(377, 610);
        let small = || seen.0.width() <= 377 && seen.0.height() <= 610;
        until("the parts stand below each other", || {
            seen.0.width() <= 377 && seen.of_class::<gtk::Box>("body")[0].orientation() == gtk::Orientation::Vertical
        });
        let end = Instant::now() + Duration::from_millis(100);
        until("they have their places", || Instant::now() > end);
        look(seen, "narrow month");
        assert!(small(), "{} x {}", seen.0.width(), seen.0.height());
        seen.act("week");
        assert_eq!(seen.of_class::<gtk::Button>("head").len(), 3);
        look(seen, "narrow days");
        let shown = seen.texts("number");
        seen.act("on");
        assert_ne!(seen.texts("number"), shown);
        seen.act("new");
        let end = Instant::now() + Duration::from_millis(100);
        until("the fields have the whole window", || Instant::now() > end);
        look(seen, "narrow editor");
        until("the window has the size of a phone", small);
    }

    fn room_for_a_finger(seen: &Seen) {
        look(seen, "month");
        seen.act("week");
        look(seen, "week");
        seen.act("new");
        look(seen, "editor");
        assert!(
            seen.0.width() <= 987 && seen.0.height() <= 610,
            "{} x {}",
            seen.0.width(),
            seen.0.height()
        );
    }

    fn life(seen: &Seen) {
        seen.sizes();
        seen.add("Dentist", 0);
        assert_eq!(seen.note(), "Saved.");
        assert_eq!(seen.rows(), ["Dentist | 09:00 – 10:00"]);
        assert_eq!(seen.texts("event"), ["09:00 Dentist"]);
        let text = fs::read_to_string(kept()).unwrap();
        assert!(text.contains("SUMMARY:Dentist"), "{text}");
        seen.of_class::<gtk::Button>("row")[0].emit_clicked();
        assert_eq!(seen.entry("Beginning").text(), "09:00");
        seen.write("End", "11.30");
        seen.entry("Place").set_text("High Street 1");
        seen.press("Done");
        assert_eq!(seen.rows(), ["Dentist | 09:00 – 11:30 | High Street 1"]);
        seen.of_class::<gtk::Button>("row")[0].emit_clicked();
        seen.press("Delete Event");
        assert_eq!((seen.rows().len(), seen.note().as_str()), (0, "Deleted."));
        assert!(seen.texts("event").is_empty());
        // Nothing is kept of an event that nobody finished.
        seen.act("new");
        seen.entry("What is it?").set_text("Never mind");
        seen.act("cancel");
        assert!(seen.rows().is_empty());
    }

    fn undo(seen: &Seen) {
        seen.add("Dentist", 0);
        seen.of_class::<gtk::Button>("row")[0].emit_clicked();
        seen.press("Delete Event");
        seen.press("Undo");
        assert_eq!((seen.rows().len(), seen.note().as_str()), (1, "Taken back."));
        assert!(fs::read_to_string(kept()).unwrap().contains("Dentist"));
        // An event without words is still one that a person can press.
        seen.add("", 0);
        assert!(seen.rows().iter().any(|row| row.starts_with("Event without a title")));
    }

    fn hours(seen: &Seen) {
        seen.act("new");
        seen.write("Beginning", "9");
        assert_eq!(seen.entry("End").text(), "10:00");
        seen.write("End", "1030");
        seen.write("Beginning", "13:10");
        assert_eq!(seen.entry("End").text(), "14:40", "it stays as long as it was");
        seen.press("A quarter of an hour later");
        assert_eq!(
            (
                seen.entry("Beginning").text().as_str(),
                seen.entry("End").text().as_str()
            ),
            ("13:15", "14:45")
        );
        seen.press("A quarter of an hour earlier");
        assert_eq!(seen.entry("Beginning").text(), "13:00");
        seen.write("End", "8");
        assert_eq!(seen.entry("End").text(), "13:00", "nothing ends before it begins");
        // The words stay and the field is marked, until a time is there that can be read.
        seen.write("Beginning", "nonsense");
        assert_eq!(seen.entry("Beginning").text(), "nonsense");
        assert!(seen.entry("Beginning").has_css_class("wrong"));
        assert_eq!(seen.entry("End").text(), "13:00");
        seen.write("Beginning", "23:50");
        seen.write("End", "23:59");
        seen.write("Beginning", "23:55");
        assert_eq!(seen.entry("End").text(), "00:04", "over midnight");
        assert!(!seen.entry("Beginning").has_css_class("wrong"));
        seen.parts::<gtk::Switch>()[0].set_active(true);
        assert!(
            !seen
                .parts::<gtk::Entry>()
                .iter()
                .any(|entry| entry.tooltip_text().is_some_and(|name| name == "Beginning"))
        );
        seen.entry("What is it?").set_text("Trip");
        seen.press("Done");
        assert!(seen.rows()[0].starts_with("Trip | All day"));
    }

    fn one(seen: &Seen) {
        seen.sizes();
        seen.act("on");
        seen.add("Class", 2);
        let all_of_them = seen.days_with("Class");
        assert!(all_of_them > 1);
        seen.of_class::<gtk::Button>("row")[0].emit_clicked();
        // The key asks, as both buttons are possible.
        seen.entry("What is it?").emit_activate();
        assert!(seen.note().starts_with("Choose whether"));
        seen.write("Beginning", "15");
        seen.press("Change Only This One");
        assert_eq!(seen.rows(), ["Class | 15:00 – 16:00"]);
        assert_eq!(seen.days_with("Class"), all_of_them);
        assert_eq!(
            seen.texts("event")
                .iter()
                .filter(|text| text.starts_with("15:00"))
                .count(),
            1
        );
        // The one that changed is an event of its own now.
        seen.of_class::<gtk::Button>("row")[0].emit_clicked();
        seen.press("Delete Event");
        assert_eq!(seen.days_with("Class"), all_of_them - 1);
        assert!(seen.rows().is_empty());
    }

    fn many(seen: &Seen) {
        seen.sizes();
        seen.act("on");
        // In the middle of a month, so that the next day is on the same page. On a 31st it is not.
        seen.of_class::<gtk::Button>("day")[10].emit_clicked();
        seen.add("Run", 1);
        let all_of_them = seen.days_with("Run");
        assert!(all_of_them > 7);
        let next = seen
            .of_class::<gtk::Button>("day")
            .iter()
            .position(|day| day.has_css_class("chosen"))
            .unwrap()
            + 1;
        seen.of_class::<gtk::Button>("day")[next].emit_clicked();
        seen.of_class::<gtk::Button>("row")[0].emit_clicked();
        seen.press("Delete Only This One");
        assert_eq!(seen.days_with("Run"), all_of_them - 1);
        seen.act("undo");
        seen.of_class::<gtk::Button>("row")[0].emit_clicked();
        seen.entry("What is it?").set_text("Swim");
        seen.press("Change All");
        assert_eq!((seen.days_with("Run"), seen.days_with("Swim")), (0, all_of_them));
        seen.of_class::<gtk::Button>("row")[0].emit_clicked();
        seen.press("Delete All");
        assert_eq!(seen.days_with("Swim"), 0);
    }

    fn rhythm(seen: &Seen) {
        seen.sizes();
        seen.act("on");
        seen.add("Pills", 1);
        seen.of_class::<gtk::Button>("row")[0].emit_clicked();
        assert_eq!(seen.repeats(None), (1, 7), "no line for a rhythm of its own");
        seen.parts::<gtk::Switch>()[1].set_active(true);
        let last = seen.day("Last time on");
        assert!(last.is_visible());
        seen.press("Change All");
        let text = fs::read_to_string(kept()).unwrap();
        assert!(text.contains("RRULE:FREQ=DAILY;UNTIL="), "{text}");
        // One rhythm that the list does not have stays as it is.
        let before = seen.days_with("Pills");
        fs::write(kept(), text.replace("FREQ=DAILY", "FREQ=DAILY;INTERVAL=5")).unwrap();
        until("the change is seen", || seen.days_with("Pills") < before);
        seen.of_class::<gtk::Button>("row")[0].emit_clicked();
        assert_eq!(seen.repeats(None), (7, 8));
        seen.press("Change All");
        assert!(fs::read_to_string(kept()).unwrap().contains("INTERVAL=5"));
    }

    fn dates(seen: &Seen) {
        seen.act("new");
        let first = seen.day("First day");
        let shown = first.label().unwrap();
        first.popup();
        let days = || {
            let mut days = all(first.popover().unwrap().upcast_ref());
            days.retain(|part| part.has_css_class("small-day"));
            days.into_iter()
                .map(|day| day.downcast::<gtk::Button>().unwrap())
                .collect::<Vec<_>>()
        };
        until("the month is open", || days().len() == 42 && days()[0].width() > 0);
        for day in days() {
            assert!(
                day.width() >= 34 && day.height() >= 34,
                "{} x {}",
                day.width(),
                day.height()
            );
        }
        let on = all(first.popover().unwrap().upcast_ref())
            .into_iter()
            .filter_map(|part| part.downcast::<gtk::Button>().ok());
        on.filter(|button| button.tooltip_text().is_some_and(|name| name == "Next month"))
            .for_each(|button| button.emit_clicked());
        days()[10].emit_clicked();
        assert_ne!(first.label().unwrap(), shown);
        assert_eq!(first.label(), seen.day("Last day").label(), "the end goes with it");
        seen.entry("What is it?").set_text("Later");
        seen.press("Done");
        assert!(seen.rows()[0].starts_with("Later"), "the page goes to the new event");
    }

    fn week(seen: &Seen) {
        seen.add("Dentist", 0);
        seen.act("new");
        seen.write("Beginning", "9:30");
        seen.entry("What is it?").set_text("Call");
        seen.press("Done");
        seen.act("new");
        seen.parts::<gtk::Switch>()[0].set_active(true);
        seen.entry("What is it?").set_text("Trip");
        seen.press("Done");
        seen.act("week");
        assert_eq!(seen.of_class::<gtk::Button>("head").len(), 7);
        let pieces = || seen.of_class::<gtk::Button>("piece");
        until("the events have their place", || {
            pieces().len() == 3 && pieces().iter().all(|piece| piece.width() > 0)
        });
        let hours = seen
            .parts::<gtk::ScrolledWindow>()
            .into_iter()
            .find(|part| part.vadjustment().upper() > 2_000.0);
        let first_hour = hours.unwrap().vadjustment();
        until("the day begins at seven", || (first_hour.value() - 623.0).abs() < 1.0);
        let place = |name: &str| {
            let pieces = pieces();
            let piece = pieces
                .iter()
                .find(|piece| piece.tooltip_text().is_some_and(|text| text.starts_with(name)))
                .unwrap();
            let parent = piece.parent().unwrap();
            piece.compute_bounds(&parent).unwrap()
        };
        until("they lie between their hours", || {
            place("Dentist").height() > 80.0 && place("Call").height() > 80.0
        });
        let (first, second) = (place("Dentist"), place("Call"));
        assert!(
            (second.y() - first.y() - 44.5).abs() < 2.0,
            "half an hour later: {first:?} {second:?}"
        );
        assert!(
            second.x() >= first.x() + first.width() - 2.0,
            "beside each other: {first:?} {second:?}"
        );
        assert!((first.y() - 9.0 * 89.0).abs() < 3.0, "{first:?}");
        let dentist = pieces()
            .into_iter()
            .find(|piece| piece.tooltip_text().is_some_and(|text| text.starts_with("Dentist")));
        dentist.unwrap().emit_clicked();
        assert_eq!(seen.entry("What is it?").text(), "Dentist");
        seen.act("cancel");
        let title = seen.text("chosen-day");
        seen.act("on");
        assert!(seen.of_class::<gtk::Button>("piece").is_empty());
        seen.act("back");
        assert_eq!(seen.text("chosen-day"), title);
        seen.act("month");
        assert_eq!(seen.of_class::<gtk::Button>("day").len(), 42);
    }

    fn search(seen: &Seen) {
        seen.add("Dentist", 0);
        seen.act("on");
        seen.add("Class", 2);
        seen.act("search");
        let field = seen.parts::<gtk::SearchEntry>().remove(0);
        field.set_text("dent");
        until("it is found", || seen.text("chosen-day") == "Found");
        assert_eq!(seen.rows().len(), 1);
        field.set_text("nothing like this");
        until("nothing is found", || seen.rows().is_empty());
        assert!(seen.texts("quiet").contains(&"No event has these words.".to_owned()));
        field.set_text("DENTIST");
        until("it is found again", || {
            seen.rows().first().is_some_and(|row| row.starts_with("Dentist"))
        });
        seen.of_class::<gtk::Button>("row")[0].emit_clicked();
        assert_eq!(seen.entry("What is it?").text(), "Dentist");
        seen.act("cancel");
        seen.act("cancel");
        assert!(seen.parts::<gtk::SearchEntry>().is_empty(), "Escape closes the search");
    }

    fn file(seen: &Seen) {
        let app = seen.0.application().unwrap();
        let sent = glib::user_data_dir().join("sent.ics");
        let head = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\n";
        let event =
            |day| format!("BEGIN:VEVENT\r\nUID:{day}\r\nSUMMARY:Match\r\nDTSTART;VALUE=DATE:{day}\r\nEND:VEVENT\r\n");
        fs::create_dir_all(sent.parent().unwrap()).unwrap();
        fs::write(
            &sent,
            format!("{head}{}{}END:VCALENDAR\r\n", event(20_270_301), event(20_270_308)),
        )
        .unwrap();
        app.open(&[gio::File::for_path(&sent)], "");
        let asked = || {
            app.windows().iter().find_map(|window| {
                let seen = Seen(window.clone());
                (!seen.of_class::<gtk::Box>("note").is_empty()).then_some(seen)
            })
        };
        until("it asks", || asked().is_some());
        let new = asked().unwrap();
        assert_eq!(new.note(), "This file has 2 events.");
        assert!(!kept().exists(), "nothing is added without a yes");
        new.press("Add Them");
        assert_eq!(
            (new.note().as_str(), new.text("title").as_str()),
            ("Added.", "March 2027")
        );
        assert_eq!(new.rows(), ["Match | All day"]);
        fs::write(&sent, "no calendar").unwrap();
        app.open(&[gio::File::for_path(&sent)], "");
        until("it says so", || {
            app.windows().iter().any(|window| {
                let seen = Seen(window.clone());
                !seen.of_class::<gtk::Box>("note").is_empty() && seen.note() == "There is no event in this file."
            })
        });
        app.windows()
            .iter()
            .filter(|window| **window != seen.0)
            .for_each(gtk::Window::close);
    }

    fn other(seen: &Seen) {
        seen.add("Dentist", 0);
        let text = fs::read_to_string(kept()).unwrap();
        let new = kept().with_extension("other");
        fs::write(&new, text.replace("Dentist", "Doctor")).unwrap();
        fs::rename(new, kept()).unwrap();
        until("the window has the new title", || {
            seen.rows().iter().any(|row| row.starts_with("Doctor"))
        });
    }

    fn damaged(app: &gtk::Application) {
        fs::write(kept(), "no calendar at all").unwrap();
        app.activate();
        let seen = Seen(app.windows().remove(0));
        assert!(seen.note().contains("calendar-damaged.ics"));
        assert_eq!(
            fs::read_to_string(kept().with_file_name("calendar-damaged.ics")).unwrap(),
            "no calendar at all"
        );
        seen.add("Dentist", 0);
        assert_eq!(seen.rows().len(), 1);
        seen.0.close();
        until("the window is closed", || app.windows().is_empty());
    }

    /// Started as the desktop starts it, it lives until it is stopped.
    fn program() {
        let program = env!("CARGO_BIN_EXE_beonux-calendar");
        let answer = Command::new(program).arg("list").output().unwrap();
        assert!(
            String::from_utf8(answer.stdout)
                .unwrap()
                .contains("\"title\":\"Dentist\"")
        );
        let mut program = Command::new(program).spawn().unwrap();
        std::thread::sleep(Duration::from_secs(1));
        assert!(program.try_wait().unwrap().is_none(), "it has ended by itself");
        program.kill().unwrap();
        program.wait().unwrap();
    }
}
