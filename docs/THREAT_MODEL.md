<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Threat model (beonux-calendar)

The app opens no address. Two things come from outside: a calendar file, which somebody else may have written, and what the window manager says about the open windows.

It starts other programs in two cases. After a press on **Open My Windows** it starts the apps that the person has kept with an event. And it asks systemd to start its own card when the next thing begins.

| # | Threat | What stops it | Shown by |
| :--- | :--- | :--- | :--- |
| T1 | A long file fills the memory | More than 32 MiB or 50,000 events are refused | `what_is_no_calendar_is_refused` in [files.rs](../core/tests/files.rs) |
| T2 | A rhythm without an end stops the window | Only the days that are seen are worked out, in a limited number of steps | [fuzz/checks/repeats.rs](../fuzz/checks/repeats.rs), and a limit of time in [pages.rs](../core/benches/pages.rs) |
| T3 | A file crashes the app | No unsafe code, and a fuzzer sends random files | [fuzz/checks/files.rs](../fuzz/checks/files.rs) |
| T4 | A file adds events in silence | The window says how many there are, and waits for a yes | "a calendar file is added after a yes" in [window.rs](../app/tests/window.rs) |
| T5 | Another person of the computer reads the events | The file has the rights 600 | `a_change_is_kept_and_can_be_taken_back` in [store.rs](../app/src/store.rs) |
| T6 | A power cut or a full disk takes the events | A new file takes the place of the old one only when it is whole | `without_room_nothing_changes` in [store.rs](../app/src/store.rs) |
| T7 | A package from outside brings something bad | Versions and commits are pinned, and `cargo deny` checks them | [Cargo.lock](../Cargo.lock), [deny.toml](../deny.toml) |
| T8 | A file of a stranger opens apps | Windows in such a file are left out when its events are added | `a_time_of_another_place_is_shown_as_it_is_here` in [store.rs](../app/src/store.rs) |
| T9 | The title of a window, such as the name of a letter, is kept | Titles are never taken out of the answer of the window manager | `the_title_of_a_window_is_never_kept` in [desks.rs](../core/tests/desks.rs) and [fuzz/checks/answers.rs](../fuzz/checks/answers.rs) |
| T10 | A plan moves something in silence | A plan waits for a yes, and moves only tasks | "a task that lost its time moves after a yes" in [window.rs](../app/tests/window.rs) and [fuzz/checks/lines.rs](../fuzz/checks/lines.rs) |

## What is not stopped

- **Other programs of the same person.** They can read and change the file, as they can every file of that person.
- **An event with a known name.** A file whose event has the same hidden name as one of yours replaces it. Undo brings yours back.
- **Two programs that change the file within the same moment.** Each change starts from the newest file, so this needs the same thousandth of a second. The later one wins.
- **GTK.** A fault in the toolkit is a fault of the window.

## Reports

A file that stops the window or loses an event is worth a report. [SECURITY.md](../SECURITY.md) says how to send one in private.
