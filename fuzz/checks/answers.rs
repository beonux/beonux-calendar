// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whatever a window manager answers, the windows that are kept hold no title, and what is asked of it is JSON.

use beonux_calendar_core::desk::{MOST, desk, found, is_done, place, screen, windows};
use beonux_calendar_core::json::Json;

/// Pieces of such an answer. Random bytes seldom spell one, so each byte picks a piece too.
const PIECES: [&str; 32] = [
    "{",
    "}",
    "[",
    "]",
    ",",
    ":",
    "\"",
    "\\",
    "\\u00e9",
    "\\ud83c\\udf82",
    "null",
    "true",
    "-1",
    "1e9",
    "1280",
    "2.5",
    "{\"Ok\":{\"Windows\":[",
    "{\"Ok\":{\"FocusedOutput\":{\"logical\":{\"width\":1280}}}}",
    "]}}",
    "\"id\":1",
    "\"id\":2",
    "\"app_id\":\"a\"",
    "\"app_id\":\"me\"",
    "\"title\":\"SECRET\"",
    "\"workspace_id\":1",
    "\"layout\":{\"pos_in_scrolling_layout\":[1,1],\"window_size\":[776,600]}",
    "{\"id\":3,\"title\":\"SECRET\",\"app_id\":\"b\",\"workspace_id\":1,\"layout\":{\"pos_in_scrolling_layout\":[2,1],\"window_size\":[304,600]}}",
    "{\"id\":4,\"title\":\"SECRET\",\"app_id\":\"me\",\"workspace_id\":1,\"layout\":{}}",
    " ",
    "\n",
    "é",
    "a",
];

/// Check whatever these bytes ask for.
pub fn check(bytes: &[u8]) {
    let pieces: String = bytes
        .iter()
        .take(200)
        .map(|byte| PIECES[usize::from(byte % 32)])
        .collect();
    for answer in [pieces.as_str(), &String::from_utf8_lossy(bytes)] {
        let _ = is_done(answer);
        let open = windows(answer);
        let spots = desk(&open, "me", screen(answer).unwrap_or(1_280));
        assert!(spots.len() <= MOST && spots.iter().all(|spot| (50..=1_000).contains(&spot.width)));
        // A title can stand where the name of the app belongs only when the window manager says so itself.
        let is_named = answer.contains("\"app_id\":\"SECRET\"");
        assert!(
            is_named || !format!("{open:?}{spots:?}").contains("SECRET") || !answer.contains("\"title\":\"SECRET\"")
        );
        let (here, missing) = found(&spots, &open);
        assert!(
            missing.is_empty() && here.len() == spots.len(),
            "what was open just now is found"
        );
        assert!(Json::read(&place(&here)).is_some());
    }
}
