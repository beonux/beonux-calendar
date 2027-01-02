<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Design of beonux-calendar

A person says what they have to do and by when. Calendar finds the time and says why.

## What must hold

1. No event is lost or changed in silence.
2. Everything about an event happens in one window: it is read, written and changed beside the page, and no dialog covers it.
3. A mistake is taken back with one press. So nothing asks "are you sure".
4. An event that repeats is changed for all of its days or for one, and the person says which.
5. Everything works by mouse, by touch and by keyboard. Each control is at least 44 by 44 pixels. One
   exception: in a window below 308 wide, where seven days of 44 have no room, a day is 43 wide and higher than 44. The page with
   three days reaches the same days with larger buttons.
6. Nothing is sent to the internet.
7. Nothing moves without a yes. A plan says what would move, where to and why.
8. An event has a time that other people count on. Only a task moves.

## The window

It is 987 by 610 points at first, the golden ratio, and every distance is a golden step. The top bar shows the full chosen date beside the `b` logo (opening a mini-month on click), the `+` button right beside it, a labelled `Day | Week | Month | Year` switcher (collapsing to a menu in narrow windows), navigation, and search.

Every view has the whole window so the grid stays calm and distraction-free. A day and a week show their hours with hairline rules, and begin at seven at first; on a page with today, now and the next hour are in sight too. Events at the same time stand beside each other. Clicking a free half hour begins a 1-hour event, and dragging spans any duration in quarter-hour steps.

A month shows six weeks of square-proportioned days, and a year shows all twelve months with subtle colour marks. Pressing a month opens it, and pressing a day opens it.

The side inspector appears only when writing an event, searching, or setting planning hours. A new event starts with four calm essentials — `Event | Task`, title with an inline colour dot popover, compact date/time with quick duration chips, and place — while repeat rules and notes stay tucked behind **More options**. Typing natural language in the title or in the centered command pill at the foot shows what was understood before anything is kept.

The end of an event moves with its beginning, so its length stays. A time can be typed as people write it, moved by a quarter of an hour, or set with a quick duration chip.

## Colours and labels

An event has one of eight colours. A colour is a label: a person may give it a name, and all events of that colour share it. So there is no page to manage labels, and an event has one label and not several.

- Each colour has one value for the light look and one for the dark. Words on its ground have a contrast of at least 7 to 1, and its strip at least 3 to 1. A test in [colour.rs](../app/src/colour.rs) measures both.
- Nobody has to tell colours apart. Each stands beside its name when it is chosen, the chosen one has a tick, and the label stands on the event where it has room.
- An event stays indigo until somebody chooses. A plan that moves a task keeps its colour.

## The plan

A plan belongs to a moment. It is made anew when the calendar changes, and again at the moment in which a person says yes. So nobody accepts a plan that no longer fits.

It takes the first free time within the planning hours, for what is due earliest first. What can stay stays. A task whose time is over, and that is not done, gets another one. When not everything fits, Calendar looks through other orders, and through every order of up to six tasks. With more tasks it stops after a fixed number of tries, and **Why?** says so. What still has no room stays where it is, and nothing is put over it. Taking a plan back gives the calendar from before, and a task that came with the plan goes away. The rules are in [plan.rs](../core/src/plan.rs), and the same calendar always gives the same plan.

A plan that got a no does not come again by itself until its question is a different one.

## The card

Ten minutes before an appointment, and when a task begins, a small window says so. It makes no sound: what must not be missed belongs into Clock. A program that waits all day would take memory for one moment, so systemd starts the card.

## What it leaves out in 0.0.1

- An AI, and a way in for other programs that plan.

- Accounts, other devices and invitations: this calendar belongs to one computer.
- An alert for an event that is no task, and any sound.
- The windows that a task needs. To bring them back, Calendar would have to ask the window manager, and apps of Beonux talk to the desktop only through portals.
- Tasks in several parts, and time for the way between two places.
