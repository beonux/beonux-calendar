//! The windows of an event: read without their titles, kept, and put back.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use beonux_calendar_core::desk::{Spot, desk, found, is_done, place, screen, windows};
use beonux_calendar_core::json::Json;
use beonux_calendar_core::{Calendar, Day, Event, Every, Moment, Repeat, Task, When};

const ME: &str = "org.beonux.Calendar";

fn window(id: u64, app: &str, desktop: &str, place: &str, width: u64) -> String {
    format!(
        r#"{{"id":{id},"title":"A letter to Ana \u2026","app_id":"{app}","pid":7,"workspace_id":{desktop},"is_floating":{},
        "layout":{{"pos_in_scrolling_layout":{place},"tile_size":[{width}.0,700.5],"window_size":[{width},700]}}}}"#,
        place == "null"
    )
}

fn answer() -> String {
    let all = [
        window(4, "org.beonux.Terminal", "2", "[3,1]", 303),
        window(5, ME, "2", "[2,1]", 620),
        window(6, "org.gnome.TextEditor", "2", "[1,1]", 777),
        window(7, "org.beonux.Clock", "2", "null", 300),
        window(8, "org.beonux.Terminal", "3", "[1,1]", 620),
        window(9, "org.beonux.Video", "null", "null", 620),
        r#"{"id":10,"title":null,"app_id":null}"#.to_owned(),
    ];
    format!(r#"{{"Ok":{{"Windows":[{}]}}}}"#, all.join(" , "))
}

fn spot(app: &str, width: u16) -> Spot {
    Spot { app: app.into(), width }
}

#[test]
fn the_title_of_a_window_is_never_kept() {
    let open = windows(&answer());
    assert_eq!(open.len(), 6);
    assert!(!format!("{open:?}").contains("Ana"));
    assert!(!format!("{:?}", desk(&open, ME, 1_280)).contains("Ana"));
}

#[test]
fn a_desk_has_the_windows_beside_the_calendar_from_left_to_right() {
    let open = windows(&answer());
    let wanted = [spot("org.gnome.TextEditor", 618), spot("org.beonux.Terminal", 250)];
    assert_eq!(desk(&open, ME, 1_280), wanted);
    // On a wider screen the same window has another share.
    assert_eq!(desk(&open, ME, 2_560)[0].width, 303);
    assert!(desk(&open, "org.beonux.Notes", 1_280).is_empty());
    assert!(
        desk(&open[3..], "org.beonux.Video", 1_280).is_empty(),
        "it waits in the dock"
    );
}

#[test]
fn what_is_open_is_used_and_the_rest_is_started() {
    let open = windows(&answer());
    let terminal = || spot("org.beonux.Terminal", 250);
    let (here, missing) = found(
        &[terminal(), spot("org.beonux.Music", 618), terminal(), terminal()],
        &open,
    );
    assert_eq!(here, [(4, 250), (8, 250)]);
    assert_eq!(missing, ["org.beonux.Music", "org.beonux.Terminal"]);
    assert_eq!(
        place(&[(4, 618), (8, 250)]),
        r#"{"Action":{"PlaceWindows":{"windows":[{"id":4,"width":61.8},{"id":8,"width":25.0}]}}}"#
    );
    assert!(Json::read(&place(&here)).is_some());
}

#[test]
fn only_what_has_to_be_done_or_has_windows_calls() {
    let day = Day::new(2027, 1, 6).unwrap();
    let at = |plus, hour: u16| Moment::new(day.plus(plus), hour * 60).unwrap();
    let event = |id: &str, hour| Event::new(id, id, When::times(at(0, hour), at(0, hour + 1)));
    let (mut report, mut letter, mut class) = (event("report", 13), event("letter", 14), event("class", 15));
    report.task = Some(Task::default());
    letter.task = Some(Task {
        is_done: true,
        ..Task::default()
    });
    letter.desk = vec![spot("org.beonux.Terminal", 250)];
    class.desk = letter.desk.clone();
    class.repeat = Some(Repeat::new(Every::Day));
    let mut trip = Event::new("trip", "trip", When::days(day, day));
    trip.desk = class.desk.clone();
    let calendar = Calendar {
        events: vec![report, letter, class, trip, event("lunch", 12)],
    };
    let calls = |after, until| {
        let calls = calendar.calls(after, until).into_iter();
        calls
            .map(|(from, _, event)| (from, event.id.as_str()))
            .collect::<Vec<_>>()
    };
    let all = [(at(0, 13), "report"), (at(0, 15), "class"), (at(1, 15), "class")];
    assert_eq!(calls(at(0, 0), at(1, 15)), all);
    assert_eq!(
        calls(at(0, 13), at(0, 15)),
        all[1..2],
        "what has begun does not call again"
    );
}

#[test]
fn an_answer_that_is_none_is_no_desk() {
    for nothing in [
        "",
        "{}",
        r#"{"Ok":"Handled"}"#,
        r#"{"Ok":{"Windows":7}}"#,
        r#"{"Err":"no such window"}"#,
    ] {
        assert!(windows(nothing).is_empty());
        assert_eq!(screen(nothing), None);
    }
    assert!(is_done(r#"{"Ok":"Handled"}"#) && !is_done(r#"{"Err":"no such window"}"#) && !is_done("?"));
    let output =
        |width: &str| format!(r#"{{"Ok":{{"FocusedOutput":{{"name":"DP-1","logical":{{"width":{width}}}}}}}}}"#);
    assert_eq!(screen(&output("2560")), Some(2_560));
    assert_eq!(screen(&output("0")), None);
}

#[test]
fn json_is_read_as_it_is_written() {
    let read = |text: &str| Json::read(text);
    let text = |text: &str| Some(Json::Text(text.into()));
    assert_eq!(
        read(r#" "a\n\t\r\b\f\"\\\/\u00e9\ud83c\udf82" "#),
        text("a\n\t\r\u{8}\u{c}\"\\/é🎂")
    );
    assert_eq!(read("[]"), Some(Json::List(Vec::new())));
    assert_eq!(read("{ }"), Some(Json::Object(Vec::new())));
    assert_eq!(read("[null,true,false]").unwrap().list()[1], Json::Word("true"));
    assert_eq!(read("-2.5e1").unwrap().number(), Some(-25.0));
    assert_eq!(read("-1").unwrap().id(), None);
    assert_eq!(read("1.5").unwrap().id(), None);
    assert!(read("7").unwrap().text().is_none() && read("\"7\"").unwrap().number().is_none());
    assert!(read("7").unwrap().get("a").is_none() && read("{\"a\":1}").unwrap().get("b").is_none());
    for wrong in [
        "",
        " ",
        "nul",
        "1 2",
        "[1",
        "[1;2]",
        "[1,]",
        "{\"a\"}",
        "{\"a\":}",
        "{a:1}",
        "{1:1}",
        "\"a",
        "\"\\",
        "\"\\u12",
        "\"\\u12g4\"",
        "\"\\ud83c\"",
        "\"\\ud83cx\"",
        "\"\\ud83c\\n\"",
        "\"\\ud83c\\u0041\"",
        "\"\\ud83c\\u12\"",
        "\"\\udf82\"",
        "1e999",
        "-",
        "+",
        "é",
    ] {
        assert_eq!(read(wrong), None, "{wrong}");
    }
    let deep = |count: usize| format!("{}{}", "[".repeat(count), "]".repeat(count));
    assert!(read(&deep(32)).is_some());
    assert!(read(&deep(33)).is_none() && read(&"{\"a\":".repeat(33)).is_none());
}
