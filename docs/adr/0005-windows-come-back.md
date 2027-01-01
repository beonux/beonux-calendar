<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# ADR 0005: Calendar asks the window manager for the windows of an event

- **Status:** Accepted
- **Date:** 2027-01-01
- **Decided by:** The owner chose that windows come back. The way is the author's, and the owner confirms it with the signed release

## Context

An event can bring back the windows that somebody needs for it. Apps of Beonux talk to the desktop only through portals and the controls for media. No portal tells which windows are open, or puts them beside each other.

## Decision

Calendar is the one exception. It talks to the window manager of Beonux on its own line, `NIRI_SOCKET`, for three things: which windows are open, how wide the screen is, and to put some of them on an empty desktop.

- It asks only after a press on **Keep These Windows** or **Open My Windows**.
- The answer also holds the title of each window, which can be the name of a letter or of a person. Calendar never takes it out of the answer, and a test holds that.
- It keeps the names of the apps, their order and their widths, and no file, page or address.

## What follows

- On another desktop the fields for windows are not there. Everything else works.
- An app opens as it opens from the launcher. Whether it shows the same document is up to that app.
- Should a portal for this come, Calendar moves to it.
