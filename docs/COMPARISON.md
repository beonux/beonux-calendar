<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# beonux-calendar · coming from another calendar

Calendar reads and writes ordinary calendar files (`.ics`). So the way in is the same from everywhere: save such a file there, and open it here.

## What does not come along

- **Reminders.** Calendar makes no sound. A silent card comes ten minutes before an appointment and when a task begins.
- **The connection.** What you change later in the old calendar does not appear here.
- **Invitations.** An event comes with its title, time, place and notes. Nobody is told that you added it.
- **A rhythm that has no name here**, such as each third Tuesday and Friday. It stays in the file, and the window shows it once.

If you need one of these, keep the other calendar.

## Bring your events

1. Save them in the old calendar as an `.ics` file. The table says where.
2. In Calendar press Ctrl and O and choose the file. It says how many events there are, and adds them only when you press **Add Them**.
3. Look at a week that you know. Ctrl and Z takes all of it back at once.

| Coming from | Where to save the file |
| :--- | :--- |
| Google Calendar | On a computer: Settings, **Import & export**, **Export**. It is a ZIP: take the files out and add them one after another. [Google's page](https://support.google.com/calendar/answer/37111) |
| Calendar on a Mac | Choose a calendar in the list, then File, Export, **Export**. The Calendar Archive is another kind of file, which cannot be read here. [Apple's page](https://support.apple.com/guide/calendar/icl1023/mac) |
| Evolution | Save the calendar in the iCalendar form from its menu in the list |
| GNOME Calendar | It saves no whole calendar in every version. Evolution shows the same calendars and can. [The forum of GNOME](https://discourse.gnome.org/t/how-to-export-calendar-in-fedora-40-gnome-46/31028) |
| Another one | Look for Export and for the words iCalendar or `.ics` |

## Go back, or somewhere else

Ctrl and S saves all your events as one `.ics` file. Google Calendar, a Mac and Evolution can read such files. Your own file, `~/.local/share/beonux-calendar/calendar.ics`, has the same form.

## Other calendars

| Project | Choose it for |
| :--- | :--- |
| beonux-calendar | One calendar that stays on one computer, without an account, and that plans your tasks |
| [GNOME Calendar](https://apps.gnome.org/Calendar/) | Calendars from your online accounts, in a small app |
| [Evolution](https://gitlab.gnome.org/GNOME/evolution) | Mail, contacts and calendars together, also for work |
| [Thunderbird](https://www.thunderbird.net/) | The same, on several systems |

Nothing here was measured against this app. The other apps were not tried for this page, except where it says so.
