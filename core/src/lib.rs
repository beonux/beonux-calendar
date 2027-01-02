//! Days, events that repeat, and calendar files.
//!
//! The times of a calendar are those of the clock on the wall: an event at 9:00 stays at 9:00, wherever the person
//! travels. A file of another calendar names its time zones, and whoever reads it turns them into that time.
//!
//! ```
//! use beonux_calendar_core::{Day, Event, Every, Repeat, When};
//!
//! let monday = Day::new(2026, 12, 28).unwrap();
//! let mut class = Event::new("1", "Class", When::days(monday, monday));
//! class.repeat = Some(Repeat::new(Every::Day));
//! assert_eq!(class.between(monday, monday.plus(6)).len(), 7);
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod accept;
mod calendar;
mod colour;
mod day;
mod due;
mod event;
mod free;
mod lanes;
mod lines;
mod overlap;
mod plan;
mod read;
mod region;
mod repeat;
mod understand;
mod write;

pub use calendar::{Calendar, Notice, Shown};
pub use colour::Colour;
pub use day::{Date, Day, Moment};
pub use event::{AHEAD, Event, Task, Was, When};
pub use free::first_free;
pub use lanes::{Lane, lanes};
pub use lines::Fault;
pub use plan::{Hours, Move, Plan, Why, places, plan};
pub use read::{Clock, EVENTS, LARGEST, Zone, read};
pub use region::first_weekday;
pub use repeat::{End, Every, Repeat};
pub use understand::{Tongue, Wish, understand};
pub use write::write;
