// SPDX-License-Identifier: GPL-3.0-or-later
//! The file with the person's events. It is an ordinary calendar file that only they can read, and it is written whole
//! or not at all.

use std::cell::{Cell, RefCell};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

use beonux_calendar_core::{Calendar, Day, Fault, Moment, Zone, read, write};
use gtk::glib;

use crate::words::now;

/// Where the events are, and what is in them now.
#[derive(Debug)]
pub struct Store {
    file: PathBuf,
    calendar: RefCell<Calendar>,
    /// What was there before the last change.
    before: RefCell<Option<Calendar>>,
    /// The file could not be read, and lies beside the new one.
    damaged: Cell<bool>,
}

impl Store {
    /// The events of this person.
    pub fn of_person() -> Self {
        Self::at(glib::user_data_dir().join("beonux-calendar/calendar.ics"))
    }

    /// The events in this file. Without one there are none yet.
    pub fn at(file: PathBuf) -> Self {
        let store = Self {
            file,
            calendar: RefCell::default(),
            before: RefCell::default(),
            damaged: Cell::new(false),
        };
        store.look();
        store
    }

    /// The file itself.
    pub fn file(&self) -> &Path {
        &self.file
    }

    /// Read the file again. The answer says whether something is different now. While it cannot be read, what was seen
    /// last stays.
    pub fn look(&self) -> bool {
        let Ok(new) = self.fetch() else {
            return false;
        };
        let changed = *self.calendar.borrow() != new;
        self.calendar.replace(new);
        changed
    }

    /// What is in the file now. Only a file that is not there is an empty calendar: one that is there and cannot be
    /// read has events, and nobody may write over it.
    fn fetch(&self) -> io::Result<Calendar> {
        let bytes = match fs::read(&self.file) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Calendar::default()),
            bytes => bytes?,
        };
        Ok(read(&String::from_utf8_lossy(&bytes), &here).unwrap_or_else(|_| {
            self.damaged.set(true);
            Calendar::default()
        }))
    }

    /// Whether the file was damaged when it was read. It says so once, and puts the file aside. Who only looks at the
    /// events, such as the top bar, leaves it where it is.
    pub fn was_damaged(&self) -> bool {
        let aside = self.file.with_file_name("calendar-damaged.ics");
        self.damaged.take() && fs::rename(&self.file, aside).is_ok()
    }

    /// Whether the file is there and its events are not known.
    pub fn is_closed(&self) -> bool {
        self.fetch().is_err() || self.damaged.get()
    }

    /// Look at the events.
    pub fn with<T>(&self, look: impl FnOnce(&Calendar) -> T) -> T {
        look(&self.calendar.borrow())
    }

    /// Change the events and keep them.
    ///
    /// # Errors
    ///
    /// When the file is there and cannot be read, or when it cannot be written. Then nothing has changed.
    pub fn change(&self, work: impl FnOnce(&mut Calendar)) -> io::Result<()> {
        // Another program may have written since, and its change stays.
        self.calendar.replace(self.fetch()?);
        // Nothing is written over a file that nobody could read.
        self.was_damaged();
        let mut new = self.calendar.borrow().clone();
        work(&mut new);
        self.keep(&new)?;
        self.before.replace(Some(self.calendar.replace(new)));
        Ok(())
    }

    /// Whether there is a change that can be taken back.
    pub fn can_undo(&self) -> bool {
        self.before.borrow().is_some()
    }

    /// Take the last change back.
    ///
    /// # Errors
    ///
    /// When the file cannot be written.
    pub fn undo(&self) -> io::Result<()> {
        if let Some(before) = self.before.take() {
            self.keep(&before)?;
            self.calendar.replace(before);
        }
        Ok(())
    }

    /// Write a whole new file, and put it in the place of the old one at once.
    fn keep(&self, calendar: &Calendar) -> io::Result<()> {
        let folder = self.file.parent().ok_or(io::ErrorKind::InvalidInput)?;
        fs::create_dir_all(folder)?;
        let new = self.file.with_extension("new");
        let mut file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(&new)?;
        file.write_all(write(calendar, now()).as_bytes())?;
        file.sync_all()?;
        fs::rename(&new, &self.file)?;
        // So that the name survives a power cut too. Not every file system can do this.
        File::open(folder)?.sync_all().or(Ok(()))
    }
}

/// The events in a file of another calendar.
///
/// # Errors
///
/// When it is no calendar file.
pub fn others(bytes: &[u8]) -> Result<Calendar, Fault> {
    let mut calendar = read(&String::from_utf8_lossy(bytes), &here)?;
    // Which apps open is up to this person, and to nobody who sends a file.
    calendar.events.iter_mut().for_each(|event| event.desk.clear());
    Ok(calendar)
}

/// A moment of another zone, as the clock on the wall here shows it.
fn here(zone: Zone<'_>, moment: Moment) -> Option<Moment> {
    let zone = match zone {
        Zone::World => glib::TimeZone::utc(),
        Zone::Place(name) => glib::TimeZone::from_identifier(Some(name))?,
    };
    let date = moment.day.date();
    let (hour, minute) = (i32::from(moment.minute / 60), i32::from(moment.minute % 60));
    let there = glib::DateTime::new(&zone, date.year, date.month as i32, date.day as i32, hour, minute, 0.0).ok()?;
    let here = there.to_local().ok()?;
    let day = Day::new(here.year(), here.month() as u32, here.day_of_month() as u32)?;
    Moment::new(day, (here.hour() * 60 + here.minute()) as u16)
}

#[cfg(test)]
mod tests {
    use super::*;
    use beonux_calendar_core::{Event, When};
    use std::os::unix::fs::PermissionsExt;

    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("beonux-calendar-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        folder
    }

    fn event(id: &str) -> Event {
        let day = Day::new(2026, 12, 30).unwrap();
        Event::new(id, id, When::days(day, day))
    }

    #[test]
    fn a_file_that_cannot_be_read_is_never_written_over() {
        let folder = folder("closed");
        let file = folder.join("calendar.ics");
        Store::at(file.clone())
            .change(|calendar| calendar.put(event("a")))
            .unwrap();
        let can_read = |mode| fs::set_permissions(&file, fs::Permissions::from_mode(mode)).unwrap();
        let store = Store::at(file.clone());
        can_read(0o000);
        // Such as a file that somebody else has put back from a copy. Root can read it all the same.
        if fs::read(&file).is_err() {
            assert!(
                !store.look() && store.with(|calendar| calendar.events.len()) == 1,
                "it still shows them"
            );
            store.change(|calendar| calendar.put(event("b"))).unwrap_err();
            Store::at(file.clone())
                .change(|calendar| calendar.put(event("c")))
                .unwrap_err();
        }
        can_read(0o600);
        assert_eq!(Store::at(file).with(|calendar| calendar.events[0].title.clone()), "a");
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_change_is_kept_and_can_be_taken_back() {
        let folder = folder("change");
        let file = folder.join("calendar.ics");
        let store = Store::at(file.clone());
        assert!(!store.can_undo() && store.undo().is_ok());
        store.change(|calendar| calendar.put(event("a"))).unwrap();
        store.change(|calendar| calendar.put(event("b"))).unwrap();
        assert_eq!(store.file(), file);
        assert_eq!(fs::metadata(&file).unwrap().permissions().mode() & 0o777, 0o600);
        let other = Store::at(file);
        assert_eq!(other.with(|calendar| calendar.events.len()), 2);
        store.undo().unwrap();
        assert!(!store.can_undo() && !store.look());
        assert!(other.look(), "another window sees it");
        assert_eq!(other.with(|calendar| calendar.events.len()), 1);
        other.change(|calendar| calendar.put(event("c"))).unwrap();
        store.change(|calendar| calendar.put(event("d"))).unwrap();
        assert_eq!(store.with(|calendar| calendar.events.len()), 3, "both changes are kept");
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_damaged_file_is_kept_beside_the_new_one() {
        let folder = folder("damaged");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("calendar.ics"), "not a calendar").unwrap();
        let bar = Store::at(folder.join("calendar.ics"));
        assert!(
            bar.is_closed() && !folder.join("calendar-damaged.ics").exists(),
            "who looks moves nothing"
        );
        let store = Store::at(folder.join("calendar.ics"));
        assert!(store.was_damaged() && !store.was_damaged(), "it is said once");
        store.change(|calendar| calendar.put(event("a"))).unwrap();
        assert_eq!(
            fs::read_to_string(folder.join("calendar-damaged.ics")).unwrap(),
            "not a calendar"
        );
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn without_room_nothing_changes() {
        let store = Store::at(PathBuf::from("/proc/beonux/calendar.ics"));
        assert!(store.change(|calendar| calendar.put(event("a"))).is_err());
        assert_eq!(store.with(|calendar| calendar.events.len()), 0);
        assert!(!store.can_undo());
    }

    #[test]
    fn a_time_of_another_place_is_shown_as_it_is_here() {
        let noon = Moment::new(Day::new(2026, 7, 1).unwrap(), 720).unwrap();
        assert!(here(Zone::World, noon).is_some());
        assert_eq!(here(Zone::Place("Mars/Base"), noon), None);
        let (paris, tokyo) = (
            here(Zone::Place("Europe/Paris"), noon),
            here(Zone::Place("Asia/Tokyo"), noon),
        );
        assert_eq!(paris.unwrap().minutes() - tokyo.unwrap().minutes(), 7 * 60);
        let event = b"BEGIN:VCALENDAR\nBEGIN:VEVENT\nDTSTART:20270101\nX-BEONUX-WINDOW;WIDTH=250:a\nEND:VEVENT\n";
        assert!(
            others(event).unwrap().events[0].desk.is_empty(),
            "a stranger opens no app"
        );
        assert!(others(b"BEGIN:VCALENDAR").is_ok() && others(b"\xff").is_err());
    }
}
