<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# ADR 0003: GPL for the window, a freer licence for the rules

- **Status:** Accepted
- **Date:** 2026-12-30
- **Decided by:** Sebastien Rousseau

## Context

The app has two parts. `core` reads and writes calendar files and knows how events repeat. The window shows them.

Other programs can use the rules, whatever their licence is. A whole calendar app is something else: whoever changes it and gives it on should give the changes on too.

## Decision

1. The window is under GPL 3.0 or later.
2. `core` is under MIT or Apache 2.0, as one prefers.
3. Every file names its own licence, and CI checks it.

## What follows

- A program under any licence can read calendar files with `core`.
- The window can take code under the GPL. `core` cannot, and a review has to watch for it.
