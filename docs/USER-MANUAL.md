<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Calendar: user manual

Calendar shows what is on your days, and finds the time for what you have to do. Everything stays on this computer. It makes no sound: the alarms of [Clock](https://github.com/beonux/beonux-clock) ring.

## Look around

Calendar opens with today as a full-bleed day grid. The top bar shows the full chosen date beside the `b` logo. Press the date to open a mini-month and jump to any day. Press **+** beside the date to create an event.

Switch between **Day**, **Week**, **Month** and **Year** from the top bar. You can also press Ctrl and 1, 2, 3 or 4. When not typing, press D, W, M or Y.

In Year view, press a month to open it. Press any day in Week, Month or Year view to open that day. Page Up and Page Down move back and forward. Ctrl and T (or T) returns to today.

A day begins at seven in the morning. Today shows the hour it is now. Scroll up for earlier hours.

## Type what you want to do

The line at the foot takes whole sentences. Ctrl and L goes there.

- `lunch with Ana tuesday 13` is an event, because it has a time.
- `2 hours for the report by Friday` is a task. It has a length, and a plan finds the time. `by Friday` includes Friday, and `before Friday` ends on Thursday.

Above the line you read what was understood. Return keeps it. In French you can type `déjeuner avec Ana mardi 13h`.

## Let a plan find the time

A plan takes the first free time in your planning hours. It says where the task fits and why, and shows up to three other times.

When something lies on the time of a task, the plan names it. Without free time, it shows the length, the deadline and your planning hours.

Press **Accept**, or **Not Now**. Nothing has changed until you accept.

A plan comes by itself too:

- Something else has taken the time of a task.
- The time of a task ends after it is due.
- The time of a task is over, and it is not done.

When nothing fits, Calendar says so, and the task stays where it is.

Only tasks move. An event stays where it is, and so does what goes on just now.

**Planning Hours** in the menu of the b has the days and hours that a plan may use. At first these are Monday to Friday, 9 to 18. There you can also let your tasks move without being asked.

**Undo** in the same menu takes back your last change. After that, it takes back the last plan, even days later. A task that came with the plan goes away then, unless you have changed it since.

## The card

A card comes ten minutes before an appointment, and when a task begins. It makes no sound. **Snooze 15 min** moves the task by a quarter of an hour. Escape closes the card. Something that lasts whole days has no card.

After a sleep, and after you sign in, the card comes for what still goes on.

## Write an event

Press **+** beside the date, or Ctrl and N (or N). Click or tap a free half hour in a day or week. With a mouse, drag across hours to pick a length. Write a title, such as `Lunch tomorrow 13:00`, and press Done or Return.

- **Event | Task** switches between a fixed event and a flexible task.
- **Colour dot** beside the title opens the eight colours and their shared label.
- **A time** can be typed: `9`, `930`, `9:30`, `21h15` or `9.30 pm`. The buttons step by fifteen minutes, and the chips (`30 min`, `1 h`, `2 h`) set the length.
- **The end** moves with the beginning, so the event stays as long as it was.
- **All day** is for whole days, such as a trip.
- **More options** opens **Repeat** (daily, weekly, monthly or yearly, with an optional end date) and **Notes**.

## Colours and labels

Each event has one of eight colours. A new one is indigo. Press the colour dot beside the title to choose another.

A colour can have a label, such as `Work`. Type it inside the colour popover. Every event with this colour then has this label, also those from before. Empty the field to take the label away.

A plan that moves a task keeps its colour.

## Change or delete one

Press the event. For one that repeats you choose: all of them, or only this one.

Nothing asks whether you are sure. **Undo**, or Ctrl and Z, takes the last change back.

## Search

Ctrl and F looks in titles, places, notes and labels. What comes next stands first.

## Calendar files

Open a file that ends in `.ics`, such as an invitation in an email. Calendar says how many events it has, and adds them only when you press Add Them.

**Save a Copy** in the menu of the b writes all your events into such a file. Other calendars can read it, and some of them show its colours. They do not show your labels.

## Keys

| Key | What it does |
| :--- | :--- |
| Ctrl+L or Ctrl+K | Type what you want to do |
| Ctrl+N | New event |
| Ctrl+T | Today |
| Page Up, Page Down | Back, forward |
| Ctrl+1, Ctrl+2, Ctrl+3, Ctrl+4 | Day, week, month, year (or D, W, M, Y) |
| Ctrl+F or / | Search |
| Ctrl+Z | Take the last change back |
| Ctrl+O | Open a calendar file |
| Ctrl+S | Keep the event that is open |
| Escape | Leave the fields or the search |
| F1 | This guide |
| F10 | Menu |
| Ctrl+W | Close the window |
| Ctrl+Q | Close every window |

## Where your events are

In `~/.local/share/beonux-calendar/calendar.ics`. Only you can read it. Copy this file to keep your events, and put it back at the same place to have them again. An open window sees the change by itself.

Your planning hours are in `~/.config/beonux-calendar/rules`.

If the file is damaged, Calendar keeps it as `calendar-damaged.ics` beside a new one, and says so.

A file may have 32 MB and 50,000 events. An event that repeats is shown at most 1,000 times.

## In a terminal

`beonux-calendar list 2026-12-30 2027-01-02` writes the events of these days as one line of JSON, and opens no window. Without the second day it is one day, and without both it is today.

`beonux-calendar due` shows the card for what begins now. `beonux-calendar plan` asks systemd to do this when the next thing begins. The window and a service at sign-in do both for you.
