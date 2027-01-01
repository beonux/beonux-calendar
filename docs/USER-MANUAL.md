<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# beonux-calendar: user manual

Calendar shows what is on your days, and finds the time for what you have to do. Everything stays on this computer. It makes no sound: the alarms of [Clock](https://github.com/beonux/beonux-clock) ring.

## Look around

Calendar opens with today: its hours at the left, and a small month at the right. A line under a number says that something is on that day. Press a day to see it. In a narrow window the day stands below the month, as a list.

Ctrl and 1 shows a day, Ctrl and 2 a week, and Ctrl and 3 a month. The week and the month have the whole window. Press a day in them to open it. Page Up and Page Down go back and forward, and Ctrl and T comes back to today.

A day begins at seven in the morning. Today shows the hour it is now. Scroll up for the hours before.

## Type what you want to do

The line at the top takes whole sentences. Ctrl and L goes there.

- `lunch with Ana tuesday 13` is an event, because it has a time.
- `2 hours for the report by Friday` is a task. It has a length, and a plan finds the time.

Below the line you read what was understood. Return keeps it. In French you can type `déjeuner avec Ana mardi 13h`.

## Let a plan find the time

A plan takes the first free time in your planning hours. It says where the task fits, and **Why?** shows the reason. Press **Accept**, or **Not Now**. Nothing has changed until you accept.

A plan comes by itself too:

- Something else has taken the time of a task.
- The time of a task ends after it is due.
- The time of a task is over, and it is not done.

Only tasks move. An event stays where it is, and so does what goes on just now.

**Planning Hours** in the menu of the b has the days and hours that a plan may use. At first these are Monday to Friday, 9 to 18. There you can also let your tasks move without being asked. **Take the Last Plan Back** in the same menu undoes a plan, even days later.

## Get your windows back

Open the apps that you need for a task, such as Terminal and Files. They stand beside Calendar on the same desktop. Press the task, and then **Keep These Windows**.

When the task begins, a card comes. **Open My Windows** puts these apps on an empty desktop, in their order and with their widths. An app that is closed is started. You can also press Open My Windows in the fields at any time.

Calendar keeps the names of the apps and no titles. An app opens as it does from the launcher, so it may not show the same document.

## The card

A card comes when a task begins, and when an event with windows begins. It makes no sound. **15 Minutes Later** moves a task by a quarter of an hour. Escape closes the card.

After a sleep, and after you sign in, the card comes for what still goes on.

## Write an event

Press the **+** beside the line, or Ctrl and N. You can also press a free half hour in a day or a week. In the small month, press a day twice. Write what it is, and press Done.

- **A time** can be typed: `9`, `930`, `9:30`, `21h15` or `9.30 pm`. The two buttons beside it move it by a quarter of an hour.
- **The end** moves with the beginning, so the event stays as long as it was.
- **All day** is for whole days, such as a trip.
- **Repeat** is for each day, week, second week or year. Each month goes by the date or by the weekday. It can have a last day.
- **A plan may move it** makes it a task. Then it can have a day by which it has to be done, and **I have done it** ends it.

## Change or delete one

Press the event. For one that repeats you choose: all of them, or only this one.

Nothing asks whether you are sure. **Undo**, or Ctrl and Z, takes the last change back.

## Search

Ctrl and F looks in titles, places and notes. What comes next stands first.

## Calendar files

Open a file that ends in `.ics`, such as an invitation in a mail. Calendar says how many events it has, and adds them only when you press Add Them.

Ctrl and S saves a copy of all your events as such a file. Other calendars can read it.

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
