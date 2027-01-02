<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Architecture (beonux-calendar)

The rules know no window and no clock, and the window counts no days.

```mermaid
%%{init: {"flowchart": {"nodeSpacing": 48, "rankSpacing": 76}}}%%
flowchart TB
    PERSON["<b>Person</b><br/>Keyboard, mouse, finger"]:::ingress
    WINDOW["<b>Window</b><br/>app/, drawn with GTK"]:::control
    RULES["<b>Rules</b><br/>core/, days and rhythms"]:::security
    FILE["<b>Calendar file</b><br/>one .ics on the disk"]:::store
    BAR["<b>Top bar</b><br/>asks for some days"]:::ingress
    CARD["<b>Card</b><br/>started by systemd"]:::control
    PERSON -->|"an event"| WINDOW
    WINDOW -->|"what changes"| RULES
    RULES -->|"what is on each day"| WINDOW
    WINDOW -->|"a whole new file"| FILE
    FILE -->|"JSON of some days"| BAR
    FILE -->|"what begins now"| CARD
    classDef ingress fill:#E8F0FE,stroke:#1D4ED8,stroke-width:2px,color:#0F172A
    classDef control fill:#FEF3E2,stroke:#9A4A00,stroke-width:2px,color:#0F172A
    classDef security fill:#E7F6EC,stroke:#166534,stroke-width:2px,color:#0F172A
    classDef store fill:#F3E8FF,stroke:#6B21A8,stroke-width:2px,color:#0F172A
```

Figure 1. The way of an event. The window gives it to the rules, keeps the whole calendar, and shows what the rules say is on each day.

**Legend:** blue asks, amber is the window, green are the rules, which are tested without a window, purple is the disk. An arrow shows what goes where.

**Terms & units:** GTK: the toolkit that draws the window. JSON: a way to write data as text. .ics: the ending of calendar files (RFC 5545).

## The data

- **Day** ([day.rs](../core/src/day.rs)): the number of days since 1 January 1970. A **Moment** is a day and one of its 1,440 minutes, as the clock on the wall shows them.
- **Event** ([event.rs](../core/src/event.rs)): a title, a place, notes, a colour, when it is, how it comes back, and the days that are left out. Lines of a file that the app does not know stay with their event. An event can be a **Task**.
- **Repeat** ([repeat.rs](../core/src/repeat.rs)): a rhythm, its step, and its end.
- **Calendar** ([calendar.rs](../core/src/calendar.rs)): all events, in memory while the window is open, and the label of each colour. The file keeps a colour as `COLOR` (RFC 7986), which other calendars know, and a label as a line of our own, `X-BEONUX-LABEL`. A colour with a name that Calendar does not know stays in the file.
- **Plan** ([plan.rs](../core/src/plan.rs)): what would move, where to and why. It changes nothing until it is accepted ([accept.rs](../core/src/accept.rs)). What is free and what is taken is in [free.rs](../core/src/free.rs).
- **Wish** ([understand.rs](../core/src/understand.rs)): what a typed line says, by rules and without an AI.

## The way of a change

1. [edit.rs](../app/src/edit.rs) makes an event out of the fields.
2. [store.rs](../app/src/store.rs) reads the file again, changes a copy of the calendar and writes it to a new file with the rights 600. That file then takes the place of the old one. Only after this the window has the new calendar, and the old one waits for Undo.
3. When another program changes the file, the window reads it again.

## What checks it

| Check | What it covers | Where |
| :--- | :--- | :--- |
| Tests of the rules | Every day of 9,999 years, 4,000 full weeks with a plan, rhythms, files of other programs | [core/tests](../core/tests) |
| Tests of the window | What a person does, in a wide and in a narrow window | [app/tests](../app/tests) |
| Lean | The first free time of a plan covers nothing and lies within the hours, events that overlap never share a column, a week holds its days, a 42-day month page covers its month, weekday rotations invert, and polling windows partition without duplicates | [proofs](../proofs/CalendarProofs) |
| Anneal | Compiled Rust MIR matches the Lean specifications for task due windows (`due::is_due`) and span overlap (`overlap::overlaps`) | [proofs/anneal](../proofs/anneal) |
| Fuzzing | Random files, which are written and read again, random rhythms, compared with counting day by day, and typed lines | [fuzz](../fuzz) |
| Benchmarks | A limit of time for each step | [core/benches](../core/benches) |
| cargo-deny | Licences and advisories of the packages | [deny.toml](../deny.toml) |

A Lean proof is about the rule as written in Lean, by hand from the code. Tests show that the Rust code does the same.
