<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# ADR 0005: Calendar does not ask for the open windows

- **Status:** Accepted
- **Date:** 2027-01-01
- **Decided by:** The owner

## Context

An event could bring back the windows that somebody needs for it. Apps of Beonux talk to the desktop only through portals and the controls for media. No portal tells which windows are open, or puts them beside each other. So Calendar would have to ask the window manager on its own line.

## Decision

No app of Beonux gets an exception from this rule, and Calendar does not either. In 0.0.1 an event keeps no windows.

## What follows

- The card says that a task begins, and opens nothing.
- Calendar works in the same way on every desktop.
- Should a portal for windows exist one day, the question can be asked again.
