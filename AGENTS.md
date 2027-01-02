# Instructions for beonux-calendar

A calendar in one window. Follow `sebastienrousseau/standards` and the rules of beonux-core.

- Work on `feat/v0.0.1`, never on `main`. Run `make check`, and `make window` when `app/` changes.
- A release is called `beonux-calendar 0.0.1 (Prodigy)`. The name of the series is the one in the `AGENTS.md` of beonux-core. Tags and branches have the number only.
- `core` has no package and no window, and builds with Rust 1.85. `gtk4` is approved by name for the window (D139 in beonux-core); `glib` is the crate below it. Nothing else is approved.
- No event is lost: a change is written whole or not at all, a file that cannot be read is kept, and what the app does not understand in a file stays in it.
- Nothing is sent anywhere. "This computer only" is the owner's decision for 0.0.1.
- The window tests use a home of their own and never see the events of a person.
