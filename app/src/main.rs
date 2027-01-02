// SPDX-License-Identifier: GPL-3.0-or-later
//! Beonux Calendar.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use gtk::glib;

fn main() -> glib::ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    match words.first().map(String::as_str).filter(|_| words.len() == 1) {
        Some("due") => return beonux_look::portal::run(beonux_calendar::due),
        Some("plan") => return beonux_calendar::plan(),
        _ => {}
    }
    match beonux_calendar::told(&words) {
        // The top bar asks for some days. No window opens.
        Some(Ok(answer)) => {
            print!("{answer}");
            glib::ExitCode::SUCCESS
        }
        Some(Err(why)) => {
            eprintln!("{why}");
            glib::ExitCode::FAILURE
        }
        None => beonux_look::portal::run(beonux_calendar::app),
    }
}
