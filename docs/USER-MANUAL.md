<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# beonux-calendar: user manual

Calendar shows what is on your days, and finds the time for what you have to do. Everything stays on this computer. It makes no sound: the alarms of [Clock](https://github.com/beonux/beonux-clock) ring.

## Look around

Calendar opens with today: its hours at the left, and a small month at the right. A line under a number says that something is on that day. Press a day to see it. In a narrow window the day stands below the month, as a list.

Ctrl and 1 shows a day, Ctrl and 2 a week, and Ctrl and 3 a month. The week and the month have the whole window. Press a day in them to open it. Page Up and Page Down go back and forward, and Ctrl and T comes back to today.

A day begins at seven in the morning. Today shows the hour it is now. Scroll up for the hours before.

## Type what you want to do

The line at the foot takes whole sentences. Ctrl and L goes there.

- `lunch with Ana tuesday 13` is an event, because it has a time.
- `2 hours for the report by Friday` is a task. It has a length, and a plan finds the time. `by Friday` includes Friday, and `before Friday` ends on Thursday.

Above the line you read what was understood. Return keeps it. In French you can type `déjeuner avec Ana mardi 13h`.

## Let a plan find the time

A plan takes the first free time in your planning hours. It says where the task fits, and **Why?** shows the reason and up to three other times.

When something lies on the time of a task, the plan names it. When there is no free time, **Why?** shows how long the task takes, when it is due and your planning hours.

Press **Accept**, or **Not Now**. Nothing has changed until you accept.

A plan comes by itself too:

- Something else has taken the time of a task.
- The time of a task ends after it is due.
- The time of a task is over, and it is not done.

When nothing fits, Calendar says so, and the task stays where it is.

Only tasks move. An event stays where it is, and so does what goes on just now.

**Planning Hours** in the menu of the b has the days and hours that a plan may use. At first these are Monday to Friday, 9 to 18. There you can also let your tasks move without being asked.

**Undo Last Plan** in the same menu works even days later. A task that came with the plan goes away then, unless you have changed it since.

## The card

A card comes when a task begins. It makes no sound. **Snooze 15 min** moves the task by a quarter of an hour. Escape closes the card.

After a sleep, and after you sign in, the card comes for what still goes on.

## Write an event

Press the **+** beside the line, or Ctrl and N. You can also press a free half hour in a day or a week. In the small month, press a day twice. Write what it is, and press Done.

- **A time** can be typed: `9`, `930`, `9:30`, `21h15` or `9.30 pm`. The two buttons beside it move it by a quarter of an hour.
- **The end** moves with the beginning, so the event stays as long as it was.
- **All day** is for whole days, such as a trip.
- **Repeat** is for each day, week, second week or year. Each month goes by the date or by the weekday. It can have a last day.
- **Flexible (may be moved)** makes it a task. Then it can have a due date, and **Mark as done** ends it.

## Colours and labels

Each event has one of eight colours. A new one is indigo. Choose another below the title.

A colour can have a label, such as `Work`. Type it below the colours. Every event with this colour then has this label, also those from before. Empty the field to take the label away.

A plan that moves a task keeps its colour.

## Change or delete one

Press the event. For one that repeats you choose: all of them, or only this one.

Nothing asks whether you are sure. **Undo**, or Ctrl and Z, takes the last change back.

## Search

Ctrl and F looks in titles, places, notes and labels. What comes next stands first.

## Calendar files

Open a file that ends in `.ics`, such as an invitation in an email. Calendar says how many events it has, and adds them only when you press Add Them.

Ctrl and S saves a copy of all your events as such a file. Other calendars can read it, and some of them show its colours. They do not show your labels.

## Keys

| Key | What it does |
| :--- | :--- |
| Ctrl+L | Type what you want to do |
| Ctrl+N | New event |
| Ctrl+T | Today |
| Page Up, Page Down | Back, forward |
| Ctrl+1, Ctrl+2, Ctrl+3 | Day, week, month |
| Ctrl+F | Search |
| Ctrl+Z | Take the last change back |
| Ctrl+O | Open a calendar file |
| Ctrl+S | Save a copy |
| Escape | Leave the fields or the search |
| Ctrl+W, Ctrl+Q | Close the window |

## Where your events are

In `~/.local/share/beonux-calendar/calendar.ics`. Only you can read it. Copy this file to keep your events, and put it back at the same place to have them again. An open window sees the change by itself.

Your planning hours are in `~/.config/beonux-calendar/rules`.

If the file is damaged, Calendar keeps it as `calendar-damaged.ics` beside a new one, and says so.

A file may have 32 MB and 50,000 events. An event that repeats is shown at most 1,000 times.

## In a terminal

`beonux-calendar list 2026-12-30 2027-01-02` writes the events of these days as one line of JSON, and opens no window. Without the second day it is one day, and without both it is today.

`beonux-calendar due` shows the card for what begins now. `beonux-calendar plan` asks systemd to do this when the next thing begins. The window and a service at sign-in do both for you.
