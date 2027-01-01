//! A colour is a label: each event has one of eight, and each colour one name.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use beonux_calendar_core::{Calendar, Colour, Day, Event, Moment, When, read, write};

fn day() -> Day {
    Day::new(2027, 1, 5).unwrap()
}

fn event(title: &str, colour: Colour) -> Event {
    let mut event = Event::new(title, title, When::days(day(), day()));
    event.colour = colour;
    event
}

fn file(calendar: &Calendar) -> String {
    write(calendar, Moment::new(day(), 0).unwrap())
}

fn again(text: &str) -> Calendar {
    read(text, &|_, moment| Some(moment)).unwrap()
}

/// A calendar with one event of each colour.
fn eight() -> Calendar {
    let events = Colour::ALL.map(|colour| event(colour.name(), colour));
    Calendar {
        events: events.into(),
        ..Calendar::default()
    }
}

#[test]
fn colours_and_labels_are_read_again() {
    let mut calendar = eight();
    calendar.call(Colour::Blue, " Work; home, \\ or school ");
    calendar.call(Colour::Pink, "Été 🎂");
    assert_eq!(calendar.label(Colour::Blue), "Work; home, \\ or school");
    let text = file(&calendar);
    assert_eq!(again(&text), calendar);
    assert!(text.contains("\r\nCOLOR:teal\r\n"), "other calendars know this line");
    assert!(
        !text.contains("COLOR:indigo"),
        "nobody has chosen it, and the file stays as it was"
    );
    assert_eq!(text.matches("X-BEONUX-LABEL").count(), 2, "only what has a name");
}

#[test]
fn a_label_belongs_to_every_event_of_its_colour() {
    let mut calendar = eight();
    calendar.put(event("letter", Colour::Blue));
    calendar.call(Colour::Blue, "Work");
    let labels = |calendar: &Calendar| {
        let shown = calendar.between(day(), day()).into_iter();
        let named = shown.filter(|shown| !shown.label.is_empty());
        named
            .map(|shown| format!("{} {}", shown.event.title, shown.label))
            .collect::<Vec<_>>()
    };
    assert_eq!(labels(&calendar), ["blue Work", "letter Work"]);
    let found = |calendar: &Calendar, word: &str| calendar.search(word).count();
    assert_eq!((found(&calendar, "wor"), found(&calendar, "home")), (2, 0));
    calendar.call(Colour::Blue, "Home");
    assert_eq!((found(&calendar, "wor"), found(&calendar, "home")), (0, 2));
    calendar.call(Colour::Blue, "  ");
    assert!(labels(&calendar).is_empty());
}

#[test]
fn a_colour_of_another_calendar_stays_in_its_file() {
    let begin = "BEGIN:VCALENDAR\nX-BEONUX-LABEL;COLOR=plum:Fruit\nX-BEONUX-LABEL:None\nBEGIN:VEVENT\nUID:a\n\
                 DTSTART:20270105\nX-BEONUX-LABEL;COLOR=red:Inside\n";
    let end = "END:VEVENT\nEND:VCALENDAR\n";
    let mut calendar = again(&format!("{begin}COLOR:turquoise\n{end}"));
    assert_eq!(
        calendar.labels,
        Calendar::default().labels,
        "none of these names a colour"
    );
    assert_eq!(calendar.events[0].colour, Colour::Indigo);
    assert!(file(&calendar).contains("COLOR:turquoise"));
    calendar.events[0].colour = Colour::Green;
    let text = file(&calendar);
    assert!(
        text.contains("COLOR:green") && text.contains("COLOR:turquoise"),
        "{text}"
    );
    let known = again(&format!("{begin}color: Yellow\n{end}"));
    assert_eq!(known.events[0].colour, Colour::Yellow);
    assert_eq!(Colour::named("turquoise"), None);
    // Two COLOR lines keep the last one, and a part such as an alarm keeps its own.
    let two = again(&format!(
        "{begin}COLOR:blue\nCOLOR:plum\nBEGIN:VALARM\nCOLOR:gold\nEND:VALARM\n{end}"
    ));
    assert_eq!(two.events[0].colour, Colour::Indigo);
    assert_eq!(again(&file(&two)), two);
    let known_last = again(&format!(
        "{begin}COLOR:plum\nCOLOR:blue\nBEGIN:VALARM\nCOLOR:gold\nEND:VALARM\n{end}"
    ));
    assert_eq!(known_last.events[0].colour, Colour::Blue);
    assert_eq!(again(&file(&known_last)), known_last);
}

#[test]
fn a_file_of_somebody_else_changes_no_label() {
    let mut mine = eight();
    mine.call(Colour::Blue, "Work");
    let mut other = Calendar::default();
    other.put(event("choir", Colour::Red));
    other.call(Colour::Blue, "Sea");
    other.call(Colour::Red, "Music");
    mine.take(other);
    assert_eq!(mine.events.len(), 9);
    assert_eq!(mine.label(Colour::Blue), "Work");
    assert_eq!(mine.label(Colour::Red), "Music", "it had no name here");
}

#[test]
fn a_move_keeps_the_colour() {
    let mut task = event("report", Colour::Orange);
    task.move_all(day(), When::days(day().plus(1), day().plus(1)));
    assert_eq!(task.colour, Colour::Orange);
}
