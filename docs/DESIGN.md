<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Design of beonux-calendar

A person sees what is on their days, and writes something down in the time that it takes to say it.

## What must hold

1. No event is lost or changed in silence.
2. Everything about an event happens in one window: it is read, written and changed beside the page, and no dialog covers it.
3. A mistake is taken back with one press. So nothing asks "are you sure".
4. An event that repeats is changed for all of its days or for one, and the person says which.
5. Everything works by mouse, by touch and by keyboard. Each control is at least 44 by 44 pixels. One
   exception: in a window below 308 wide, where seven days of 44 have no room, a day is 43 wide and higher than 44. The page with
   three days reaches the same days with larger buttons.
6. Nothing is sent to the internet.

## The window

It is 987 by 610 points at first, the golden ratio, and every distance is a golden step. The chosen day is the largest part, with its hours. Beside it stands a small month, whose days are squares of 46 points, and below that what is on the day, with its place. The same column turns into the fields of an event.

A week and a month have the whole window, so a day of the month is nearly a square too. It has room for as many events as fit, and says how many more there are. A press on a day opens it. The column comes back while an event is written or a search is open.

A day and a week show their hours, and begin at seven at first. Events at the same time stand beside each other. A press on a free half hour begins an event there.

Where the hours and the small month do not fit beside each other, the day is a list under the month, a week shows three days, and the fields of an event take the whole window.

The end of an event moves with its beginning, so its length stays. A time can be typed as people write it, or moved by a quarter of an hour.

## What it leaves out in 0.0.1

- Accounts, other devices and invitations: this calendar belongs to one computer.
- Alerts. They need a program that runs all day.
- A view of a year, and colours for events.
