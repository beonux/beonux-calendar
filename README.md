<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<p align="center">
  <img src="https://cloudcdn.pro/beonux-icons/v1/logos/beonux-icons.svg" alt="Beonux b logo" width="128" />
</p>

<h1 align="center">beonux-calendar</h1>

<p align="center">
  A calendar that finds the time for your tasks, and stays on your computer. In preparation.
</p>

<p align="center">
  <a href="https://github.com/beonux/beonux-calendar/actions"><img src="https://img.shields.io/github/actions/workflow/status/beonux/beonux-calendar/ci.yml?style=for-the-badge&amp;logo=github" alt="Build" height="28" /></a>
  <a href="https://github.com/beonux/beonux-calendar/tree/main"><img src="https://img.shields.io/badge/source-v0.0.1-fc8d62?style=for-the-badge&amp;logo=github" alt="Source v0.0.1" height="28" /></a>
  <a href="DEVELOPMENT.md"><img src="https://img.shields.io/badge/docs-guide-4349C8?style=for-the-badge&amp;labelColor=555555&amp;logo=readthedocs" alt="Docs" height="28" /></a>
  <a href="https://scorecard.dev/viewer/?uri=github.com/beonux/beonux-calendar"><img src="https://img.shields.io/ossf-scorecard/github.com/beonux/beonux-calendar?style=for-the-badge&amp;label=OpenSSF%20Scorecard&amp;logo=openssf" alt="OpenSSF Scorecard" height="28" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg?style=for-the-badge" alt="License: GPL-3.0-or-later" height="28" /></a>
  <a href="#requirements"><img src="https://img.shields.io/badge/Rust-1.92-93450a.svg?style=for-the-badge&amp;logo=rust" alt="Rust 1.92 or later" height="28" /></a>
</p>

<p align="center">
  <img src="https://cloudcdn.pro/beonux-calendar/v1/images/demo-0.0.1.webp" alt="Calendar in light beside Calendar in dark." width="100%" />
</p>

---

## Contents

**Getting started**

- [Install](#install)
- [Requirements](#requirements)
- [Quick Start](#quick-start)

**The beonux-calendar ecosystem**

- [The beonux-calendar ecosystem](#the-beonux-calendar-ecosystem)

**Reference**

- [Capabilities at a glance](#capabilities-at-a-glance)
- [Ecosystem comparison](#ecosystem-comparison)
- [Benchmarks](#benchmarks)
- [Features](#features)
- [Configuration](#configuration)
- [Examples](#examples)

**Operational**

- [When not to use beonux-calendar](#when-not-to-use-beonux-calendar)
- [Development](#development)
- [Security](#security)
- [Documentation](#documentation)
- [Stability guarantees](#stability-guarantees)
- [License](#license)

---

## Install

**In preparation.** The app is part of the Beonux image, which has no release yet, and there is no package for other systems. You can build it on Linux:

```sh
git clone https://github.com/beonux/beonux-calendar.git
cd beonux-calendar
make app
sudo make install
```

`sudo make install` puts the app and its entry for the launcher under `/usr`. `sudo make uninstall` takes them away again. [Packaging](docs/packaging.md) is for those who bring it to another distribution.

---

## Requirements

- **Linux:** GTK 4.16 or later (`libgtk-4-dev`), and Rust 1.92 or later to build the GTK window.
- **macOS:** macOS 14 or later, Rust 1.85 or later, and Swift (Xcode Command Line Tools) to build the native SwiftUI app (`make macos-bundle`).
- **Core:** The rules in `core` and the safe engine in `bridge` need Rust 1.85, have no third-party packages, and run on any system.

---

## Quick Start

```sh
beonux-calendar
```

Type `2 hours for the report by Friday` and press Return. Calendar shows a time that is free and says why. Press **Accept**. **Undo** takes the last change back.

---

## The beonux-calendar ecosystem

Start with the [Beonux website](https://beonux.com/) for a tour of the desktop, or read the [USB guide](https://github.com/beonux/beonux-core/blob/main/docs/LIVE-ISO.md) to try it on your computer.

| Component | Purpose | Use case |
| :--- | :--- | :--- |
| [beonux.github.io](https://github.com/beonux/beonux.github.io) | The website, beonux.com. | Discover |
| [beonux-wiki](https://github.com/beonux/beonux-wiki) | The handbook, from the first start to troubleshooting. | Discover |
| [beonux-typography](https://github.com/beonux/beonux-typography) | How Beonux uses type, as a website in English and French. | Discover |
| [beonux-core](https://github.com/beonux/beonux-core) | The system image, its installer and its image tests. | Install |
| [beonux-mac](https://github.com/beonux/beonux-mac) | A Mac app that puts Beonux beside macOS. In preparation. | Install |
| [beonux-iso](https://github.com/beonux/beonux-iso) | The earlier builder of a live USB key. Archived: beonux-core does this now. | Install |
| [beonux-calamares](https://github.com/beonux/beonux-calamares) | The earlier graphical installer. Archived: beonux-core does this now. | Install |
| [beonux-shell](https://github.com/beonux/beonux-shell) | The top bar, dock, launcher, control centre and lock screen. | Desktop |
| [beonux-makiniri](https://github.com/beonux/beonux-makiniri) | The window manager of Beonux, and a Mac app with the same layout. | Desktop |
| [beonux-settings](https://github.com/beonux/beonux-settings) | System Settings, one app for every setting. | Desktop |
| [beonux-ai](https://github.com/beonux/beonux-ai) | The offline assistant, off until you turn it on. | Desktop |
| [beonux-fonts](https://github.com/beonux/beonux-fonts) | Beonux Sans, its terminal cut, and fonts for other languages. | Desktop |
| [beonux-icons](https://github.com/beonux/beonux-icons) | The icons, for light and dark. | Desktop |
| [beonux-wallpapers](https://github.com/beonux/beonux-wallpapers) | The wallpapers, each for light and dark. | Desktop |
| [beonux-plymouth](https://github.com/beonux/beonux-plymouth) | The picture while the computer starts. | Desktop |
| [beonux-common](https://github.com/beonux/beonux-common) | The code that the Beonux apps share. In preparation. | Apps |
| [beonux-preview](https://github.com/beonux/beonux-preview) | Pictures and PDF files. In preparation. | Apps |
| [beonux-video](https://github.com/beonux/beonux-video) | Video Player. In preparation. | Apps |
| [beonux-music](https://github.com/beonux/beonux-music) | Audio Player. In preparation. | Apps |
| [beonux-terminal](https://github.com/beonux/beonux-terminal) | Terminal, for people who type commands. In preparation. | Apps |
| [beonux-calculator](https://github.com/beonux/beonux-calculator) | Calculator, with exact fractions, units and a list of sums. In preparation. | Apps |
| [beonux-app-store](https://github.com/beonux/beonux-app-store) | A small set of apps, each tried on Beonux, installed with one press. In preparation. | Apps |
| [beonux-text-editor](https://github.com/beonux/beonux-text-editor) | Write and change texts and code. In preparation. | Apps |
| [beonux-calendar](https://github.com/beonux/beonux-calendar) | Calendar, kept in one file on the computer. In preparation. | Apps |
| [beonux-clock](https://github.com/beonux/beonux-clock) | Clock: world times, alarms, a stopwatch and timers. In preparation. | Apps |
| [beonux-qr](https://github.com/beonux/beonux-qr) | QR codes, as a Rust library. | System |
| [beonux-passkey](https://github.com/beonux/beonux-passkey) | Passkeys kept on the computer. In preparation. | System |
| [beonux-decisions](https://github.com/beonux/beonux-decisions) | The rules for updates and for going back, with their proofs. | System |
| [beonux-upgrade](https://github.com/beonux/beonux-upgrade) | Updates: look for one, try it, keep it or go back. | Maintenance |
| [beonux-recovery](https://github.com/beonux/beonux-recovery) | Tools that repair a computer that does not start. | Maintenance |
| [beonux-press](https://github.com/beonux/beonux-press) | Pictures, artwork and facts for reviewers. | Project |
| [beonux-inventory](https://github.com/beonux/beonux-inventory) | Search everything that Beonux is made of. | System |
| [beonux-i18n](https://github.com/beonux/beonux-i18n) | The words of every translation, their style rules and one check. | Project |
| [.github](https://github.com/beonux/.github) | The page of the organisation and the rules of the community. | Project |

---

## Capabilities at a glance

| Area | Capability | Status |
| :--- | :--- | :--- |
| Views | Full-bleed day, week, month and twelve-month year, with a labelled top-bar switcher and date jumper | Works in the tests |
| Events | Compact inspector with Event/Task mode, inline colour dot, duration chips, place, and More Options | Works in the tests |
| Colours | Eight, in light and dark. A colour can have a label, which all of its events share | Works in the tests |
| A typed line | `lunch with Ana tuesday 13`, in English or French, by rules and without an AI | Works in the tests |
| Plans | The first free time for a task, with the reason. Nothing moves before you accept | Works in the tests |
| Repeating | Each day, week, second week, month or year, with a last day. One of them can change alone | Works in the tests |
| Search | In titles, places, notes and labels | Works in the tests |
| Calendar files | Files with the ending `.ics` can be added, after you say yes, and saved | Works in the tests |
| Hands | Mouse, touch and keyboard, each control at least 44 by 44 pixels, a day 43 wide in a window below 308 | Works in the tests |
| Narrow windows | Everything below each other, from 377 pixels on | Works in the tests |
| Languages | English and French, and the first day of the week as in your region | Works in the tests |
| A card | It comes ten minutes before an appointment and when a task begins, without a sound | Works in the tests |
| In Beonux | From the launcher and the top bar | Works in the test images |

---

## Ecosystem comparison

Calendar keeps one calendar on one computer. For accounts, reminders with a sound and invitations take [GNOME Calendar](https://apps.gnome.org/Calendar/) or [Thunderbird](https://www.thunderbird.net/). [Coming from another calendar](docs/COMPARISON.md) says how to bring your events, and how to take them away again. Nobody has measured it against another app.

---

## Benchmarks

| Scenario | Result | Limit | Environment |
| :--- | ---: | ---: | :--- |
| A month out of 10,000 events | 0.6 milliseconds | 15 milliseconds | PC with a Ryzen processor, 2 January 2027 |
| A full year out of 10,000 events | 4.1 milliseconds | 120 milliseconds | PC with a Ryzen processor, 2 January 2027 |
| Merge 10,000 events into 10,000 | 1.8 milliseconds | 120 milliseconds | PC with a Ryzen processor, 2 January 2027 |
| Read a file of 10,000 events | 4.7 milliseconds | 350 milliseconds | PC with a Ryzen processor, 2 January 2027 |
| Write it | 8.9 milliseconds | 150 milliseconds | PC with a Ryzen processor, 2 January 2027 |
| Search in it | 0.4 milliseconds | 60 milliseconds | PC with a Ryzen processor, 2 January 2027 |
| Place 1,000 events that overlap | 5 microseconds | 10,000 microseconds | PC with a Ryzen processor, 2 January 2027 |
| A plan for 200 tasks | 2.2 milliseconds | 15 milliseconds | PC with a Ryzen processor, 2 January 2027 |
| Understand a typed line | 1 microsecond | 100 microseconds | PC with a Ryzen processor, 2 January 2027 |

`make bench` fails when a limit is passed. Nobody has measured the memory of the window yet.

---

## Features

### Say what you have to do, and it finds the time

A task has a length and a day on which it is due. Calendar proposes the first free time within your planning hours, and says why. When something takes that time later, it proposes another one. You accept each plan or refuse it, and the last one can be undone days later.

### Your events are one file

They are in `~/.local/share/beonux-calendar/calendar.ics`, which only you can read. It is an ordinary calendar file, so other calendars can open it. There is no account, and nothing leaves the computer.

### A change is kept whole or not at all

Each change is written to a new file, which then takes the place of the old one. A file that cannot be read is kept beside a new one as `calendar-damaged.ics`, and the window says so.

### An event can repeat

When you change one that repeats, you say whether this is for all of them or only for this one. A rhythm from another program that the window has no name for stays as it is.

### Times are those of the clock on the wall

An event at 9:00 stays at 9:00 when you travel. A file from another time zone is turned into your time when you add it.

---

## Configuration

**Planning Hours** in the menu of the b has the days and hours that a plan may use. Everything else has no setting: the app follows the desktop between light and dark, its clock of 12 or 24 hours, and the language and region of the person.

| Keys | What they do |
| :--- | :--- |
| Ctrl and L, or Ctrl and K | Type what you want to do |
| Ctrl and N (or N) | Write a new event |
| Ctrl and T (or T) | Go to today |
| Page Up, Page Down | The day, week, month or year before and after |
| Ctrl and 1, 2, 3 or 4 (or D, W, M, Y) | Day, week, month, year |
| Ctrl and F (or /) | Search |
| Ctrl and Z | Take the last change back |
| Ctrl and S | Keep the event |
| Escape | Leave the event or the search |
| Ctrl and O | Add the events of a calendar file |
| F1 | Open the user guide |
| Ctrl and W | Close the window |
| Ctrl and Q | Close every window |

A time can be typed as `9`, `930`, `9:30`, `21h15` or `9.30 pm`.

---

## Examples

Another program can ask for the events of some days, as JSON:

```sh
beonux-calendar list 2026-12-30 2027-01-05
```

The rules are a library of their own:

```rust
use beonux_calendar_core::{Day, Event, Every, Repeat, When};

let monday = Day::new(2026, 12, 28).unwrap();
let mut class = Event::new("1", "Class", When::days(monday, monday));
class.repeat = Some(Repeat::new(Every::Day));
assert_eq!(class.between(monday, monday.plus(6)).len(), 7);
```

---

## When not to use beonux-calendar

- **On more than one device.** Nothing is sent to a phone or to another computer.
- **To be reminded with a sound.** A card comes without one.
- **To invite other people.** It sends no mail and knows no accounts.
- **For work that cannot wait.** It is in preparation.

---

## Development

[DEVELOPMENT.md](DEVELOPMENT.md) lists each command and what it needs.

`make check` runs the lint and the tests of the rules on any system. `make window` uses the app as a person would, on a screen that nobody sees; it needs Linux, GTK 4.16 or later and xvfb. `make coverage` names each piece of the rules that no test reaches. `make fuzz` sends random files and rhythms; what it found once is tried again with every `make check`. `make lean` checks [proofs](proofs/CalendarProofs) about a model of the columns, the weeks, the months and the polling windows. `make anneal` checks the compiled Rust decisions against their Lean specifications in [proofs/anneal](proofs/anneal).

---

## Security

The app never uses the internet. From outside it takes a calendar file, which somebody else may have written. The [threat model](docs/THREAT_MODEL.md) says what such a file could do, and what stops it.

Report vulnerabilities according to [`SECURITY.md`](SECURITY.md).

---

## Documentation

- [The design](docs/DESIGN.md): what must hold, and what it leaves out
- [Architecture](docs/ARCHITECTURE.md): the two parts and the way of an event
- [Threat model](docs/THREAT_MODEL.md): what it protects against, and what not
- [Dependencies](docs/DEPENDENCIES.md): what comes from elsewhere, and why
- [Check who signed it](docs/VERIFYING.md): commits, tags and files
- [User manual](docs/USER-MANUAL.md), also [in French](docs/USER-MANUAL.fr.md): everything that the app does, and its keys. Also [in the Beonux handbook](https://docs.beonux.com/manuals/calendar/) from release 0.0.1 on
- [Coming from another app](docs/COMPARISON.md): how to change, and what is different
- [Decisions](docs/adr/README.md): what was decided, and why
- [Packaging](docs/packaging.md): for the maintainers of a distribution
- [Development](DEVELOPMENT.md): the commands
- [Contributing](CONTRIBUTING.md) and [support](SUPPORT.md)
- [Changelog](CHANGELOG.md)

---

## Stability guarantees

This is `0.0.1`, before its first release. What the app does may change before `1.0.0`, and the [changelog](CHANGELOG.md) says how.

---

## License

The window is under [GPL 3.0 or later](LICENSE). The rules in `core` are under [MIT](LICENSES/MIT.txt) or [Apache 2.0](LICENSES/Apache-2.0.txt), as you prefer.
