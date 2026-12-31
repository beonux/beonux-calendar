<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# ADR 0002: Undo instead of a question

- **Status:** Accepted
- **Date:** 2026-12-30
- **Decided by:** The author of the code. The owner confirms it with the signed release

## Context

Many apps ask "Are you sure?" before they delete. People press Yes without reading, also when it was a mistake.

## Decision

Calendar deletes at once and shows a line with Undo. Ctrl and Z does the same. The only question is about events that repeat: all of them, or only this one.

## What follows

- A mistake costs one press, and an intended change no press more.
- Only the last change can be taken back.
- The events of a file that somebody sent are the exception: they are added only after a yes, because somebody else wrote them.
