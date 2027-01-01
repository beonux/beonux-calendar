// SPDX-License-Identifier: GPL-3.0-or-later
//! What the person allows a plan: the hours and the days of their work, and whether something may move without a question.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use beonux_calendar_core::Hours;
use gtk::glib;

use crate::store::write_whole;

/// The rules, as their file has them. Without one nothing moves before a yes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rules {
    /// When something may be planned.
    pub hours: Hours,
    /// Tasks move at once, and the window says so afterwards.
    pub is_free: bool,
}

/// The file of this person.
pub fn file() -> PathBuf {
    glib::user_config_dir().join("beonux-calendar/rules")
}

impl Rules {
    /// What this file says. A line that nobody understands changes nothing.
    pub fn read(file: &Path) -> Self {
        let mut rules = Self::default();
        let text = fs::read_to_string(file).unwrap_or_default();
        for (name, value) in text.lines().filter_map(|line| line.split_once('=')) {
            rules.take(name.trim(), value.trim());
        }
        let hours = &mut rules.hours;
        if hours.from >= hours.to {
            (hours.from, hours.to) = (Hours::default().from, Hours::default().to);
        }
        rules
    }

    fn take(&mut self, name: &str, value: &str) {
        let minute = |old: u16| value.parse().ok().filter(|minute| *minute <= 1_440).unwrap_or(old);
        match name {
            "from" => self.hours.from = minute(self.hours.from),
            "to" => self.hours.to = minute(self.hours.to),
            "days" => self.hours.days = value.parse().ok().filter(|days| *days < 128).unwrap_or(self.hours.days),
            "moves" => self.is_free = value == "tasks",
            _ => {}
        }
    }

    /// Keep them in this file.
    ///
    /// # Errors
    ///
    /// When it cannot be written.
    pub fn keep(self, file: &Path) -> io::Result<()> {
        let Hours { from, to, days } = self.hours;
        let moves = if self.is_free { "tasks" } else { "nothing" };
        write_whole(
            file,
            format!("from={from}\nto={to}\ndays={days}\nmoves={moves}\n").as_bytes(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn sample() -> Rules {
        Rules {
            hours: Hours {
                from: 480,
                to: 1_020,
                days: 0b011_1111,
            },
            is_free: true,
        }
    }

    #[test]
    fn rules_are_kept_and_strange_ones_change_nothing() {
        let folder = std::env::temp_dir().join(format!("beonux-calendar-rules-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let file = folder.join("deep/rules");
        assert_eq!(Rules::read(&file), Rules::default());
        assert!(!Rules::default().is_free, "nothing moves before a yes");
        let rules = sample();
        rules.keep(&file).unwrap();
        assert_eq!(Rules::read(&file), rules);
        fs::write(&file, "from=9999\nto=x\ndays=200\nmoves=all\nhello\nmore=1\n").unwrap();
        assert_eq!(Rules::read(&file), Rules::default());
        fs::write(&file, "from=700\nto=600\n").unwrap();
        assert_eq!(Rules::read(&file), Rules::default());
        fs::remove_dir_all(folder).unwrap();
        assert!(rules.keep(Path::new("/proc/beonux/rules")).is_err());
    }

    #[test]
    fn power_cut_and_unreadable_rules_leave_the_file_whole() {
        let folder = std::env::temp_dir().join(format!("beonux-calendar-rules-cut-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let file = folder.join("rules");
        let new = file.with_extension("new");
        let rules = sample();
        rules.keep(&file).unwrap();
        assert_eq!(fs::metadata(&file).unwrap().permissions().mode() & 0o777, 0o600);
        // A power cut leaves a half-written temp file beside the real one.
        fs::write(&new, "from=1").unwrap();
        assert_eq!(Rules::read(&file), rules);
        // A blocked temp write leaves the kept file intact.
        fs::remove_file(&new).unwrap();
        fs::create_dir(&new).unwrap();
        assert!(Rules::default().keep(&file).is_err());
        assert_eq!(Rules::read(&file), rules);
        fs::remove_dir(&new).unwrap();
        // A failed rename cleans up the temp file.
        let dir_target = folder.join("blocked");
        fs::create_dir_all(&dir_target).unwrap();
        assert!(rules.keep(&dir_target).is_err());
        assert!(!dir_target.with_extension("new").exists());
        // A file that cannot be read falls back to safe defaults and is never written over.
        fs::set_permissions(&file, fs::Permissions::from_mode(0o000)).unwrap();
        if fs::read(&file).is_err() {
            assert_eq!(Rules::read(&file), Rules::default());
            assert!(Rules::default().keep(&file).is_err());
        }
        fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).unwrap();
        assert_eq!(Rules::read(&file), rules);
        fs::remove_dir_all(folder).unwrap();
    }
}
