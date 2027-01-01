<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# ADR 0004: Nothing moves without a yes

- **Status:** Accepted
- **Date:** 2027-01-01
- **Decided by:** The owner

## Context

A task needs time, and its time is often taken by something else. Programs that move tasks by themselves save work. They also surprise people, who then trust neither the plan nor the calendar.

## Decision

Calendar makes a plan and shows it: what would move, where to, and why. Only a yes changes anything. A plan that got a no does not come back until something is different. Whoever wants it can let their tasks move without a question, and that is off at first.

Only tasks move. An event, something that goes on just now, something that repeats and something with guests stay where they are.

## What follows

- The rules of the plan are in `core` and use neither the network nor an AI. The same calendar gives the same plan.
- Each move remembers the old time, so the last plan can be taken back days later.
- People who want a calendar that decides alone have to switch that on.
