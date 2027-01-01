// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every input that the fuzzer kept, and every one that once found a fault, without a fuzzer.

#![warn(missing_docs)]
#![forbid(unsafe_code)]

#[path = "../../fuzz/checks/answers.rs"]
mod answers;
#[path = "../../fuzz/checks/files.rs"]
mod files;
#[path = "../../fuzz/checks/lines.rs"]
mod lines;
#[path = "../../fuzz/checks/repeats.rs"]
mod repeats;

fn replay(name: &str, check: fn(&[u8])) {
    let folder = format!("{}/../fuzz/corpus/{name}", env!("CARGO_MANIFEST_DIR"));
    let mut count = 0;
    for file in std::fs::read_dir(&folder).expect(&folder) {
        check(&std::fs::read(file.unwrap().path()).unwrap());
        count += 1;
    }
    assert!(count > 9, "{folder} holds only {count} inputs");
}

#[test]
fn a_file_of_a_stranger_is_read_or_refused() {
    replay("files", files::check);
}

#[test]
fn a_page_has_the_days_that_a_person_counts() {
    replay("repeats", repeats::check);
}

#[test]
fn a_plan_for_any_line_covers_nothing() {
    replay("lines", lines::check);
}

#[test]
fn a_title_is_kept_from_no_answer() {
    replay("answers", answers::check);
}
