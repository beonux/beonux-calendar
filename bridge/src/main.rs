// SPDX-License-Identifier: MIT OR Apache-2.0
//! Standalone engine binary for Beonux Calendar (CLI `list`, `manifest`, and persistent JSON `serve`).

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::io;
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use beonux_calendar_bridge::{Store, list_events, manifest_json, serve};
use beonux_calendar_core::Day;

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match arguments.first().map(String::as_str) {
        Some("manifest") => {
            println!("{}", manifest_json());
            ExitCode::SUCCESS
        }
        Some("list") => {
            let store = Store::at(Store::default_path());
            println!("{}", list_events(&store, &arguments[1..], utc_today()));
            ExitCode::SUCCESS
        }
        Some("serve") | None => {
            let mut store = Store::at(Store::default_path());
            let stdin = io::stdin();
            let stdout = io::stdout();
            match serve(&mut store, stdin.lock(), stdout.lock()) {
                Ok(()) => ExitCode::SUCCESS,
                Err(_) => ExitCode::FAILURE,
            }
        }
        Some(_) => ExitCode::FAILURE,
    }
}

fn utc_today() -> Day {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs() as i64);
    Day::from_number(seconds.div_euclid(86_400))
}
