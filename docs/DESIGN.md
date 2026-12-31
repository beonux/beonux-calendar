<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Design of beonux-calendar

A person sees what is on their days, and writes something down in the time that it takes to say it.

## What must hold

1. No event is lost or changed in silence.
2. Everything about an event happens in one window: it is read, written and changed beside the month, and no dialog covers it.
3. A mistake is taken back with one press. So nothing asks "are you sure".
4. An event that repeats is changed for all of its days or for one, and the person says which.
5. Everything works by mouse, by touch and by keyboard. Each control is at least 44 by 44 pixels. One
   exception: in a window below 308 wide, where seven days of 44 have no room, a day is 43 wide and higher than 44. The page with
   three days reaches the same days with larger buttons.
6. Nothing is sent to the internet.

## The window

It is 987 by 610 points at first, the golden ratio, and every distance is a golden step. The month is the largest part. A day has room for as many events as fit, and says how many more there are. The chosen day stands beside it with all of its events, and the same place turns into the fields of an event.

The week shows its hours, and begins at seven at first. Events at the same time stand beside each other. A press on a free half hour begins an event there.

Where the month and the day do not fit beside each other, the day goes under the month, a week shows three days, and the fields of an event take the whole window.

The end of an event moves with its beginning, so its length stays. A time can be typed as people write it, or moved by a quarter of an hour.

## What it leaves out in 0.0.1

- Accounts, other devices and invitations: this calendar belongs to one computer.
- Alerts. They need a program that runs all day.
- A view of a year, and colours for events.
- A small month beside the large one.
