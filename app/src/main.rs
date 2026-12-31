// SPDX-License-Identifier: GPL-3.0-or-later
//! Beonux Calendar.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use gtk::glib;

fn main() -> glib::ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    match beonux_calendar::told(&words) {
        // The top bar asks for some days. No window opens.
        Some(answer) => {
            println!("{answer}");
            glib::ExitCode::SUCCESS
        }
        None => beonux_look::portal::run(&beonux_calendar::app()),
    }
}
