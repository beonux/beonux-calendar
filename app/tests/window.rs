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
#[path = "support/card.rs"]
mod card;
#[cfg(target_os = "linux")]
#[path = "support/colours.rs"]
mod colours;
#[cfg(target_os = "linux")]
#[path = "support/plans.rs"]
mod plans;
#[cfg(target_os = "linux")]
#[path = "support/reach.rs"]
mod reach;

#[cfg(target_os = "linux")]
#[path = "support/rounds.rs"]
mod rounds;
#[cfg(target_os = "linux")]
#[path = "support/seen.rs"]
mod seen;
#[cfg(target_os = "linux")]
#[path = "support/states.rs"]
mod states;
#[cfg(target_os = "linux")]
#[path = "support/views.rs"]
mod views;
#[cfg(target_os = "linux")]
#[path = "support/widths.rs"]
mod widths;

#[cfg(target_os = "linux")]
mod linux {
    use std::fs;
    use std::process::Command;
    use std::time::Duration;

    use gtk::prelude::*;
    use gtk::{gio, glib};

    use crate::seen::{Seen, all, kept, until};
    use crate::views::{keys, open_day, saved, squares, stays, touch_swipe, week};
    use crate::widths::{half, look, narrow};
    use crate::{card, colours, plans, reach, rounds, states};

    type Try = fn(&Seen);

    const TRIES: [(&str, Try); 33] = [
        ("a card tells what begins", card::card),
        ("a typed line is understood before it is kept", plans::line),
        ("a task gets a time after a yes", plans::task),
        ("a task that lost its time moves after a yes", plans::moved),
        ("a plan keeps to the hours of the person", plans::hours),
        ("hours that cannot be saved do not count", plans::unsaved_hours),
        ("nothing drifts in twelve rounds", rounds::drift),
        ("a refused plan leaves nothing behind", rounds::refused),
        ("a line that is closed takes nothing with it", rounds::hushed),
        ("an event gets a colour and a label", colours::choose),
        ("colours fit on a small screen", colours::fit),
        ("pages and plans show colours in light and dark", colours::pages),
        ("a finger swipe over hours or year does not open an event", touch_swipe),
        ("today is chosen at the start", start),
        ("every button has room for a finger", room_for_a_finger),
        ("half of a small screen shows everything", half),
        ("a narrow window has everything below each other", narrow),
        ("a new event is written, seen, changed and deleted", life),
        ("a mistake is taken back", undo),
        ("the end moves with the beginning, and is never before it", hours),
        ("one time of an event changes alone", one),
        ("all times of an event change together", many),
        ("another rhythm has a last day", rhythm),
        ("a day is chosen from a month", dates),
        ("a week shows its hours", week),
        ("an event is seen whole when it is saved", saved),
        ("the hours stay when fields close", stays),
        ("an event drawn anew keeps the keys", keys),
        ("the days of a month are nearly square", squares),
        ("a pressed day of a month or a week opens", open_day),
        ("an event is found by its words", search),
        ("a calendar file is added after a yes", file),
        ("a change of the top bar is seen", other),
    ];

    pub fn main() {
        if std::env::var_os("BEONUX_TRY").is_none() {
            std::process::exit(with_a_home_of_its_own());
        }
        let work = glib::MainContext::default();
        let _owner = work.acquire().unwrap();
        let app = beonux_calendar::app();
        app.set_flags(app.flags() | gio::ApplicationFlags::NON_UNIQUE);
        app.register(gio::Cancellable::NONE).unwrap();
        // One word of a name tries only those.
        let word = std::env::var("BEONUX_TRY").unwrap_or_default();
        let word = if word == "widths" { "small screen" } else { &word };
        let tries = TRIES
            .into_iter()
            .filter(|(name, _)| word == "all" || name.contains(word));
        for (name, attempt) in tries {
            let _ = fs::remove_file(kept());
            app.activate();
            let seen = Seen(app.windows().remove(0));
            until("the window has its size", || seen.0.width() > 0);
            attempt(&seen);
            reach::assert_that_each_control_is_reached(&seen.0);
            seen.0.close();
            until("the window is closed", || app.windows().is_empty());
            println!("ok    {name}");
        }
        if word != "all" {
            return;
        }
        reach::assert_that_so_many_were_tried(100);
        states::check(&app);
        println!("ok    first start, power cut, and unreadable files");
        damaged(&app);
        println!("ok    a damaged file is kept, and said");
        program();
        println!("ok    the program starts, and answers the top bar");
    }

    /// Run again, so that no try sees the events of a person.
    fn with_a_home_of_its_own() -> i32 {
        let home = std::env::temp_dir().join(format!("beonux-calendar-window-{}", std::process::id()));
        let path = std::env::var("PATH").unwrap_or_default();
        card::prepare(&home);
        let start = |word: &str, language: Option<&str>| {
            let mut again = Command::new(std::env::current_exe().unwrap());
            again
                .env("BEONUX_TRY", word)
                .env("XDG_DATA_HOME", &home)
                .env("XDG_CONFIG_HOME", home.join("config"))
                .env("XDG_STATE_HOME", home.join("state"))
                // Not the timers of the person who tests.
                .env("PATH", format!("{}:{path}", home.join("bin").display()))
                .env("TZ", "Europe/London");
            if let Some(language) = language {
                again.env("LC_ALL", language);
            }
            again.status()
        };
        // Somebody who works on one try names a word of it.
        let only = std::env::var("BEONUX_ONLY").ok();
        let done = start(only.as_deref().unwrap_or("all"), None);
        // French words are longer. The language is chosen once for each program.
        let french = only
            .is_none()
            .then(|| start("widths", Some("fr_FR.UTF-8")).unwrap().success());
        let _ = fs::remove_dir_all(&home);
        assert_ne!(french, Some(false), "the widths in French");
        done.unwrap().code().unwrap_or(1)
    }

    fn start(seen: &Seen) {
        let now = glib::DateTime::now_local().unwrap();
        let wanted = now.format("%A %-d %B %Y").unwrap();
        assert_eq!(seen.text("title"), wanted.as_str());
        assert_eq!(seen.of_class::<gtk::ToggleButton>("segment").len(), 4);
        seen.assert_that_headings_are_told();
        // Date popover opens the 42-day mini-month on demand.
        let anchor = seen.of_class::<gtk::MenuButton>("date-anchor").remove(0);
        anchor.popup();
        let pop = anchor.popover().unwrap().child().unwrap();
        until("the date popover has 42 days", || {
            all(&pop)
                .into_iter()
                .filter_map(|p| p.downcast::<gtk::Button>().ok())
                .filter(|b| b.has_css_class("day"))
                .count()
                == 42
        });
        anchor.popdown();
        let title = seen.text("title");
        seen.act("on");
        assert_ne!(seen.text("title"), title);
        seen.act("back");
        assert_eq!(seen.text("title"), title);
        seen.act("year");
        assert_eq!(seen.of_class::<gtk::Button>("year-month-head").len(), 12);
        seen.act("on");
        assert!(seen.text("title").ends_with(&(now.year() + 1).to_string()));
        seen.act("today");
        seen.act("month");
        (0..12).for_each(|_| seen.act("on"));
        assert!(seen.text("title").ends_with(&(now.year() + 1).to_string()));
        seen.act("today");
        assert!(wanted.ends_with(&seen.text("title")));
        assert!(!kept().exists(), "looking writes nothing");
    }

    fn room_for_a_finger(seen: &Seen) {
        for page in ["day", "week", "month", "year"] {
            seen.view(page);
            look(seen, page);
        }
        seen.view("new");
        look(seen, "editor");
        assert!(seen.0.width() <= 987 && seen.0.height() <= 610);
    }

    fn life(seen: &Seen) {
        seen.add("Dentist", 0);
        assert_eq!(seen.note(), "Saved.");
        assert!(seen.piece("Dentist").tooltip_text().unwrap().contains("09:00 – 10:00"));
        assert_eq!(seen.in_month(), ["09:00 Dentist"]);
        assert!(fs::read_to_string(kept()).unwrap().contains("SUMMARY:Dentist"));
        seen.open_event("Dentist");
        assert_eq!(seen.entry("Beginning").text(), "09:00");
        seen.write("End", "11.30");
        seen.entry("Place").set_text("High Street 1");
        seen.press("Done");
        assert!(seen.piece("Dentist").tooltip_text().unwrap().contains("09:00 – 11:30"));
        assert!(fs::read_to_string(kept()).unwrap().contains("LOCATION:High Street 1"));
        seen.open_event("Dentist");
        seen.press("Delete Event");
        assert_eq!(seen.note(), "Deleted.");
        assert!(seen.of_class::<gtk::Button>("piece").is_empty() && seen.in_month().is_empty());
        seen.act("new");
        seen.entry("What is it?").set_text("Never mind");
        seen.act("cancel");
        assert!(seen.of_class::<gtk::Button>("piece").is_empty());
    }

    fn undo(seen: &Seen) {
        seen.add("Dentist", 0);
        seen.open_event("Dentist");
        seen.press("Delete Event");
        seen.press("Undo");
        assert_eq!(seen.note(), "Taken back.");
        assert_eq!(seen.of_class::<gtk::Button>("piece").len(), 1);
        assert!(fs::read_to_string(kept()).unwrap().contains("Dentist"));
        seen.add("", 0);
        assert!(seen.piece("Event without a title").is_visible());
    }

    fn hours(seen: &Seen) {
        seen.act("new");
        seen.write("Beginning", "9");
        assert_eq!(seen.entry("End").text(), "10:00");
        seen.press("2 h");
        assert_eq!(seen.entry("End").text(), "11:00", "quick duration chip");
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
        assert!(seen.piece("Trip").tooltip_text().unwrap().contains("All day"));
    }

    fn one(seen: &Seen) {
        seen.act("on");
        seen.add("Class", 2);
        let all_of_them = seen.days_with("Class");
        assert!(all_of_them > 1);
        seen.open_event("Class");
        // The key asks, as both buttons are possible.
        seen.entry("What is it?").emit_activate();
        assert!(seen.note().starts_with("Choose whether"));
        seen.write("Beginning", "15");
        seen.press("Change Only This One");
        assert!(seen.piece("Class").tooltip_text().unwrap().contains("15:00 – 16:00"));
        assert_eq!(seen.days_with("Class"), all_of_them);
        assert_eq!(
            seen.in_month().iter().filter(|text| text.starts_with("15:00")).count(),
            1
        );
        // The one that changed is an event of its own now.
        seen.open_event("Class");
        seen.press("Delete Event");
        assert_eq!(seen.days_with("Class"), all_of_them - 1);
        assert!(seen.of_class::<gtk::Button>("piece").is_empty());
    }

    fn many(seen: &Seen) {
        seen.act("on");
        seen.act("month");
        seen.of_class::<gtk::Button>("day")[10].emit_clicked();
        seen.add("Run", 1);
        let all_of_them = seen.days_with("Run");
        assert!(all_of_them > 7);
        seen.act("on");
        seen.open_event("Run");
        seen.press("Delete Only This One");
        assert_eq!(seen.days_with("Run"), all_of_them - 1);
        seen.act("undo");
        seen.open_event("Run");
        seen.entry("What is it?").set_text("Swim");
        seen.press("Change All");
        assert_eq!((seen.days_with("Run"), seen.days_with("Swim")), (0, all_of_them));
        seen.open_event("Swim");
        seen.press("Delete All");
        assert_eq!(seen.days_with("Swim"), 0);
    }

    fn rhythm(seen: &Seen) {
        seen.act("on");
        seen.add("Pills", 1);
        seen.open_event("Pills");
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
        seen.open_event("Pills");
        assert_eq!(seen.repeats(None), (7, 8));
        seen.press("Change All");
        assert!(fs::read_to_string(kept()).unwrap().contains("INTERVAL=5"));
    }

    fn dates(seen: &Seen) {
        seen.act("new");
        let (first, shown) = (seen.day("First day"), seen.day("First day").label().unwrap());
        first.popup();
        let buttons = || {
            all(first.popover().unwrap().upcast_ref())
                .into_iter()
                .filter_map(|p| p.downcast::<gtk::Button>().ok())
                .collect::<Vec<_>>()
        };
        let days = || {
            seen.assert_that_headings_are_told();
            buttons()
                .into_iter()
                .filter(|p| p.has_css_class("small-day"))
                .collect::<Vec<_>>()
        };
        until("the month is open", || days().len() == 42 && days()[0].width() > 0);
        for day in days() {
            let place = day.compute_bounds(&day.parent().unwrap()).unwrap();
            assert!(place.width() >= 44.0 && place.height() >= 44.0, "{place:?}");
        }
        buttons()
            .into_iter()
            .find(|b| b.tooltip_text().is_some_and(|n| n == "Next month"))
            .unwrap()
            .emit_clicked();
        days()[10].emit_clicked();
        assert_ne!(first.label().unwrap(), shown);
        seen.more();
        assert_eq!(first.label(), seen.day("Last day").label(), "the end goes with it");
        seen.entry("What is it?").set_text("Later");
        seen.press("Done");
        assert!(seen.piece("Later").is_visible(), "the page goes to the new event");
    }

    fn search(seen: &Seen) {
        seen.add("Dentist", 0);
        seen.act("on");
        seen.add("Class", 2);
        seen.act("search");
        let field = seen.parts::<gtk::SearchEntry>().remove(0);
        field.set_text("dent");
        until("it is found", || seen.texts("chosen-day").contains(&"Found".to_owned()));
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
            ("Added.", "Monday 1 March 2027")
        );
        assert!(new.piece("Match").is_visible());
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
            seen.of_class::<gtk::Button>("piece")
                .iter()
                .any(|piece| piece.tooltip_text().is_some_and(|text| text.starts_with("Doctor")))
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
        assert_eq!(seen.of_class::<gtk::Button>("piece").len(), 1);
        seen.0.close();
        until("the window is closed", || app.windows().is_empty());
    }

    /// Started as the desktop starts it, it lives until it is stopped.
    fn program() {
        let program = env!("CARGO_BIN_EXE_beonux-calendar");
        let answer = Command::new(program).arg("list").output().unwrap();
        let answer = String::from_utf8(answer.stdout).unwrap();
        assert!(answer.contains(r#""title":"Dentist""#));
        let mut program = Command::new(program).spawn().unwrap();
        std::thread::sleep(Duration::from_secs(1));
        assert!(program.try_wait().unwrap().is_none(), "it has ended by itself");
        program.kill().unwrap();
        program.wait().unwrap();
    }
}
