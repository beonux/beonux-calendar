//! Days, events that repeat, and calendar files.
//!
//! The times of a calendar are those of the clock on the wall: an event at 9:00 stays at 9:00, wherever the person
//! travels. A file of another calendar names its time zones, and whoever reads it turns them into that time.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod calendar;
mod day;
mod event;
mod lanes;
mod lines;
mod read;
mod region;
mod repeat;
mod write;

pub use calendar::{Calendar, Shown};
pub use day::{Date, Day, Moment};
pub use event::{Event, When};
pub use lanes::{Lane, lanes};
pub use lines::Fault;
pub use read::{Clock, Zone, read};
pub use region::first_weekday;
pub use repeat::{End, Every, Repeat};
pub use write::write;
