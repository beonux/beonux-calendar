# Changelog

## [0.0.1] - Unreleased

### Highlights

* **It finds the time**: say how long a task takes and when it is due. Calendar proposes a time and says why, and nothing moves before you accept.
* **One file, yours**: all events are in one `.ics` file on your computer. Copy it, and you have a backup.
* **Reads other calendars**: open an `.ics` file that somebody sent, look at it, and add it only when you say so.

### Changes

- While a plan is asked, a press on the old place of a task opens that task. It opened an empty form.
- A card comes ten minutes before an appointment too. Only a task had one. It looks like the card of Clock.
- "Undo" also takes back the last plan, days later. A second entry in the menu is gone. What another program wrote stays.
- A plan shows its reason at once, without the button "Why?".
- What lasts several days is one bar in a week. The beginning and the end of an event have their names beside them.
- Today is filled and the chosen day has a ring. A day alone says its weekday, and a month shows more events.
- The user guide and the manual pages are there in French too. F1 opens the guide in the language of the person.
- In the dark look every event has a line in its colour around it, so that it stands out from the page.
- The top bar shows the full chosen date beside the b logo, with **+** right beside it. Press the date to open a mini-month and jump to any day.
- A labelled **Day | Week | Month | Year** switcher replaces the three view icons, collapsing to a menu in narrow windows. **Year** shows all twelve months with subtle colour marks.
- Creating an event starts with four calm essentials: **Event | Task**, title (with live natural-language parsing) and an inline colour dot popover, compact date and time with quick duration chips, and place. **Repeat** and **Notes** sit behind **More options**.
- Every view uses the full window with hairline gridlines and a centered command pill at the foot. Dragging with a mouse across hours spans any length; swiping with a finger scrolls cleanly without opening the form.
- The menu behind the b ends like that of every Beonux app: the user guide, which F1 opens too, "About Calendar" with the version, the licence and the website, and "Quit Calendar".
- Compiled Rust decisions for task call windows (`due::is_due`) and span overlap (`overlap::overlaps`) are verified with Anneal alongside expanded Lean 4 proofs and benchmarks.
- A line at the foot understands `lunch with Ana tuesday 13` or `2 hours for the report by Friday`, in English and French.
- An event can be a task. A plan gives it the first free time in your planning hours, and another one when its time is taken, is too late,
  or is over before the task is done. Only tasks move, and the last plan can be undone.
- An event can have one of eight colours, each with a value for light and one for dark. A colour can have a label, such as "Work", and every
  event of that colour has it. The search finds labels. Both are kept in the calendar file.
- A card comes when a task begins. systemd starts it, so no program waits.
- A plan never puts one task over another that has a good time, and looks through other orders before it says that there is no time. When it did not try every order, it says so. A plan that is undone gives back the calendar from before.
- A plan names the event that lies on the time of a task. Without a free time, it shows the length, the deadline and the planning hours.
- The hours fade out where the page goes on, and a line parts them from a plan. In a small window the reasons of a plan scroll, and the line at the foot stays in sight.
- The cross beside "Saved." closes only that line. Before, it also refused a plan and closed the fields of an event.
- A plan for a task of an odd length, such as 50 minutes, begins at a quarter of an hour.
- Planning hours that cannot be saved do not count, and the fields show the old ones again. Their two fields are called "Starts at" and
  "Ends at", as a screen reader reads them.
- The hours stay where they are when the fields of an event close. They moved up a little each time. An event that you reached with the keys
  keeps them when the page is drawn anew, which happens once a minute.
- Who only looks at the days, such as the top bar, leaves a damaged file where it is. The window says so now in each case.

- An event that was just saved is seen whole. The line that says so covered a part of it at a late hour.
- Calendar opens with a day: its hours at the left, and a small month with square days at the right. Ctrl and 1, 2 and 3 show a day,
  a week and a month. A week and a month have the whole window, and a press on a day in them opens it.
- The window comes also when you open the app at the moment in which it ends. Nothing came then.
- A release needs the day of its version in this file, and its tag a commit of the main branch.
- Letters follow the text size that a person chose for the desktop. Nothing is cut with the largest ones in a window of 302 points, in
  English and French: the month takes two lines there, and the two pages a row of their own.
- The window comes after a second where the portal of the desktop does not answer. It did not come at all there.
- Every page fits at a quarter of a small screen too, in English and French. Sunday and the search were cut off there. The search
  stands beside the month, and the days take the space at the edges: a day is 43 wide there and higher than 44.
- In a window that fills half of a small screen, the button for a new event and the search are no longer cut off.
- Quiet text by night and the accent by day are a shade clearer, so words reach 7 to 1 under the pointer too.
- `make uninstall` takes away each file by its name, and a folder only when it is empty.
- The date above the events and the month of a small calendar are headings for a screen reader.
- A release has its list of parts as CycloneDX too, beside SPDX. Tests hold the text of a release, both lists and the form of the pages.
- [COMPARISON.md](docs/COMPARISON.md) has the steps for people who come from another calendar, with their events.
- An event that comes back each second week on one weekday is shown at all its times, also when it comes from a calendar whose
  week begins on Sunday. It was shown once.
- A release is described in the layout of the organisation: highlights, changes, checksums. Each package is built, installed,
  used and taken away on Debian, Ubuntu, Fedora and Arch Linux before a release.
- `KEYS.asc` has the owner's keys, and `docs/VERIFYING.md` says how to check a commit, a tag and a file with them.
- bash, fish and zsh offer the options on Tab.
- A [user manual](docs/USER-MANUAL.md), a manual page, the [decisions](docs/adr/README.md), and recipes for Arch, Debian and Ubuntu.
- `docs/DEPENDENCIES.md` gives the reason for each package from elsewhere, and `make dependencies` fails when one has none. A security
  report gets an answer within 14 days.
- `make uninstall`, and a [page](docs/packaging.md) for those who package the app for a distribution.
- When a change cannot be saved, Calendar says that the other events are safe. It named a full disk, which was only one cause.
- A calendar that is there and cannot be read is never written over, and a repeat that a person chooses takes the place of a
  rule from another program.
- Buttons, fields, choices and switches are the ones that all apps of Beonux share, as `docs/CONTROLS.md` of beonux-common says.
- Nothing asks whether you are sure: a deleted event comes back with one press.
- A calendar for one person on one computer: a month or a week, the chosen day beside it, events that repeat, a search, and
  calendar files of other programs. In light and dark, in English and French, and in a window as narrow as a phone.
