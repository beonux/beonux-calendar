<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# ADR 0006: systemd starts the card, and no program waits

- **Status:** Accepted
- **Date:** 2027-01-01
- **Decided by:** The author of the code. The owner confirms it with the signed release

## Context

A card says that something begins, also while the window is closed. A program that waits for this takes memory all day.

## Decision

As in Clock, systemd gets one timer for the next beginning, and starts `beonux-calendar due` then. The window plans it anew after each change, and `beonux-calendar.service` after each sign-in. Only tasks and events with windows have a card, so a calendar without them has no timer.

## What follows

- After a sleep or a sign-in the card comes for what still goes on. What is over is not told any more.
- Without systemd no card comes, and the calendar works all the same.
- The card makes no sound. What must not be missed belongs into Clock.
