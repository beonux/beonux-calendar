// SPDX-License-Identifier: MIT OR Apache-2.0
//! A file of a stranger is read or refused, and what was read is the same after it was written.

use beonux_calendar_core::{Calendar, Day, Moment, read, write};

/// Pieces of calendar files. Random bytes seldom spell one, so each byte picks a piece too.
const PIECES: [&str; 50] = [
    "\nBEGIN:VEVENT\n",
    "\nEND:VEVENT\n",
    "\nBEGIN:VALARM\n",
    "\nEND:VALARM\n",
    "\nUID:",
    "\nSUMMARY:",
    "\nDESCRIPTION:",
    "\nCOLOR:blue",
    "\nX-BEONUX-LABEL;COLOR=blue:Work",
    "\nDTSTART:",
    "\nDTSTART;VALUE=DATE:",
    "\nDTSTART;TZID=Europe/Paris:",
    "\nDTEND:",
    "\nDTEND;VALUE=DATE:",
    "\nDURATION:",
    "\nRRULE:FREQ=DAILY",
    "\nRRULE:FREQ=WEEKLY",
    "\nRRULE:FREQ=MONTHLY",
    "\nRRULE:FREQ=YEARLY",
    ";BYDAY=",
    ";COUNT=",
    ";UNTIL=",
    ";INTERVAL=",
    "\nEXDATE:",
    "\nRECURRENCE-ID:",
    "20260714",
    "20240229",
    "99991231",
    "00010101",
    "T0800",
    "T235959",
    "Z",
    "2TU",
    "-1TU",
    "MO,WE",
    ",",
    "1",
    "7",
    "30",
    "PT1H",
    "P2D",
    "a",
    "\\n",
    "\\",
    ";",
    ":",
    "\"",
    "\n ",
    "é",
    "\nX-A:b",
];

fn same(text: &str) {
    let clock = |_: beonux_calendar_core::Zone<'_>, moment: Moment| Some(moment.plus(60));
    let Ok(calendar) = read(text, &clock) else { return };
    let now = Moment::new(Day::from_number(20_000), 0).expect("midnight");
    let written = write(&calendar, now);
    let again = read(&written, &clock).expect("our own file");
    assert_eq!(again, calendar, "{written}");
    let (first, last) = (Day::from_number(20_600), Day::from_number(20_641));
    for shown in calendar.between(first, last) {
        let (from, to) = shown.when.touches();
        assert!(
            from <= to && from <= last && to >= first,
            "{shown:?} is not on this page"
        );
    }
    assert_eq!(Calendar::default().between(first, last).len(), 0);
}

/// The check itself. It panics when something is wrong.
pub fn check(bytes: &[u8]) {
    if let Ok(text) = std::str::from_utf8(bytes) {
        same(text);
        same(&format!("BEGIN:VCALENDAR\n{text}"));
    }
    let pieces: String = bytes
        .iter()
        .map(|byte| PIECES[usize::from(*byte) % PIECES.len()])
        .collect();
    same(&format!(
        "BEGIN:VCALENDAR\nBEGIN:VEVENT\nDTSTART:20260714T0800\n{pieces}"
    ));
}
