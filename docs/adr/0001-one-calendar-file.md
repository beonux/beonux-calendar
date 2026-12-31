<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# ADR 0001: One ordinary calendar file and no database

- **Status:** Accepted
- **Date:** 2026-12-30
- **Decided by:** The author of the code. The owner confirms it with the signed release

## Context

Events must outlive the app. A person should be able to copy them, look at them, and take them elsewhere.

A database is faster with very many events. But another program cannot read it, and it brings a package of its own.

## Decision

All events are in one file in the form that calendars exchange (iCalendar, `.ics`). Each change writes a new file and puts it in the place of the old one at once.

## What follows

- A backup is a copy of one file.
- A power cut leaves the old file or the new one, never half of one.
- The whole file is written for each change, so it has limits: 32 MB and 50,000 events.
- What Calendar does not understand in a rule is kept as it is and written back.
