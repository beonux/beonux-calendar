// SPDX-License-Identifier: MIT OR Apache-2.0
//! Atomic file storage with revision ETags, persistent Undo/Redo journal, and crash-safe drafts.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use beonux_calendar_core::{Calendar, Clock, Day, Fault, Moment, read, write};

use crate::json::quote;

/// Maximum persistent undo/redo snapshots retained in the journal.
const MAX_JOURNAL: usize = 50;

/// One recorded entry in the replayable audit log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuditEntry {
    /// Monotonic operation identifier.
    pub id: u64,
    /// Actor who performed the change (`"human"` or `"agent:<name>"`).
    pub actor: String,
    /// Short verb (`"save"`, `"delete"`, `"import"`, `"undo"`, `"redo"`).
    pub action: String,
    /// Wall-clock day number of the operation.
    pub day: i64,
    /// Wall-clock minute of the operation.
    pub minute: u16,
}

/// The calendar on disk, with deterministic revision ETags and persistent multi-step Undo/Redo.
#[derive(Debug)]
pub struct Store {
    file: PathBuf,
    calendar: Calendar,
    revision: String,
    undo_stack: Vec<Calendar>,
    redo_stack: Vec<Calendar>,
    audit: Vec<AuditEntry>,
    next_audit_id: u64,
    locked_event: Option<String>,
    damaged: bool,
}

impl Store {
    /// The default calendar file for this person on this operating system.
    #[must_use]
    pub fn default_path() -> PathBuf {
        let sandboxed = std::env::var_os("APP_SANDBOX_CONTAINER_ID").is_some_and(|value| !value.is_empty());
        if let Some(explicit) = std::env::var_os("BEONUX_CALENDAR_FILE") {
            if !explicit.is_empty() {
                return PathBuf::from(explicit);
            }
        }
        if !sandboxed {
            if let Some(xdg) = std::env::var_os("XDG_DATA_HOME") {
                if !xdg.is_empty() {
                    return PathBuf::from(xdg).join("beonux-calendar/calendar.ics");
                }
            }
        }
        let home = std::env::var_os("HOME").map_or_else(|| PathBuf::from("."), PathBuf::from);
        if cfg!(target_os = "macos") {
            home.join("Library/Application Support/beonux-calendar/calendar.ics")
        } else {
            home.join(".local/share/beonux-calendar/calendar.ics")
        }
    }

    /// Open the calendar at this path. A missing file starts an empty calendar.
    #[must_use]
    pub fn at(file: PathBuf) -> Self {
        let mut store = Self {
            file,
            calendar: Calendar::default(),
            revision: compute_revision(b""),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            audit: Vec::new(),
            next_audit_id: 1,
            locked_event: None,
            damaged: false,
        };
        let _ = store.reload();
        store.load_journal();
        store
    }

    /// The path of the calendar file.
    #[must_use]
    pub fn file(&self) -> &Path {
        &self.file
    }

    /// Current deterministic revision ETag (`rev:<16-hex>`).
    #[must_use]
    pub fn revision(&self) -> &str {
        &self.revision
    }

    /// Read the file again. Returns `true` if the events changed.
    pub fn reload(&mut self) -> bool {
        let Ok((loaded, rev)) = self.fetch() else {
            return false;
        };
        let changed = self.calendar != loaded || self.revision != rev;
        self.calendar = loaded;
        self.revision = rev;
        changed
    }

    /// Read the calendar currently held in memory.
    #[must_use]
    pub fn calendar(&self) -> &Calendar {
        &self.calendar
    }

    /// Whether the file was damaged on load. Reported once.
    pub fn take_damaged(&mut self) -> bool {
        std::mem::take(&mut self.damaged)
    }

    /// Whether an undo step is available.
    #[must_use]
    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    /// Whether a redo step is available.
    #[must_use]
    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    /// Replayable audit log entries, oldest first.
    #[must_use]
    pub fn audit_log(&self) -> &[AuditEntry] {
        &self.audit
    }

    /// Acquire a soft human-editing lock on an event identifier.
    pub fn lock_event(&mut self, id: Option<String>) {
        self.locked_event = id.filter(|value| !value.is_empty());
    }

    /// True if `id` is currently locked by an active human editor and `actor` is an agent.
    #[must_use]
    pub fn is_human_locked(&self, id: &str, actor: &str) -> bool {
        actor.starts_with("agent:") && self.locked_event.as_deref() == Some(id)
    }

    /// Check whether `if_match` matches the current on-disk revision.
    #[must_use]
    pub fn matches_revision(&mut self, if_match: Option<&str>) -> bool {
        let Some(expected) = if_match.filter(|value| !value.is_empty()) else {
            return true;
        };
        let _ = self.reload();
        self.revision == expected
    }

    /// Apply a change, write atomically, record persistent undo journal and audit log.
    ///
    /// # Errors
    ///
    /// Returns an error if the existing file cannot be read or the new file cannot be written.
    pub fn change(&mut self, now: Moment, work: impl FnOnce(&mut Calendar)) -> io::Result<()> {
        self.change_as("human", "change", now, work)
    }

    /// Apply a change with explicit actor and action label for the audit ledger.
    ///
    /// # Errors
    ///
    /// Returns an error if the existing file cannot be read or the new file cannot be written.
    pub fn change_as(
        &mut self,
        actor: &str,
        action: &str,
        now: Moment,
        work: impl FnOnce(&mut Calendar),
    ) -> io::Result<()> {
        let (current, _) = self.fetch()?;
        let mut updated = current.clone();
        work(&mut updated);
        let serialized = write(&updated, now);
        write_atomic(&self.file, &serialized)?;
        self.push_undo(current);
        self.redo_stack.clear();
        self.calendar = updated;
        self.revision = compute_revision(serialized.as_bytes());
        self.record_audit(actor, action, now);
        let _ = self.persist_journal(now);
        Ok(())
    }

    /// Restore the calendar to its state before the last change.
    ///
    /// # Errors
    ///
    /// Returns an error if the file cannot be written.
    pub fn undo(&mut self, now: Moment) -> io::Result<bool> {
        let Some(previous) = self.undo_stack.pop() else {
            return Ok(false);
        };
        let serialized = write(&previous, now);
        if let Err(error) = write_atomic(&self.file, &serialized) {
            self.undo_stack.push(previous);
            return Err(error);
        }
        let replaced = std::mem::replace(&mut self.calendar, previous);
        self.redo_stack.push(replaced);
        self.revision = compute_revision(serialized.as_bytes());
        self.record_audit("human", "undo", now);
        let _ = self.persist_journal(now);
        Ok(true)
    }

    /// Re-apply the most recently undone change.
    ///
    /// # Errors
    ///
    /// Returns an error if the file cannot be written.
    pub fn redo(&mut self, now: Moment) -> io::Result<bool> {
        let Some(restored) = self.redo_stack.pop() else {
            return Ok(false);
        };
        let serialized = write(&restored, now);
        if let Err(error) = write_atomic(&self.file, &serialized) {
            self.redo_stack.push(restored);
            return Err(error);
        }
        let replaced = std::mem::replace(&mut self.calendar, restored);
        self.push_undo(replaced);
        self.revision = compute_revision(serialized.as_bytes());
        self.record_audit("human", "redo", now);
        let _ = self.persist_journal(now);
        Ok(true)
    }

    /// Write a copy of the calendar to another path.
    ///
    /// # Errors
    ///
    /// Returns an error if the target path cannot be written.
    pub fn export_copy(&self, target: &Path, now: Moment) -> io::Result<()> {
        write_atomic(target, &write(&self.calendar, now))
    }

    /// Persist a sibling JSON state file (`0600` atomic) for crash-safe drafts or view state.
    ///
    /// # Errors
    ///
    /// Returns an error if writing fails.
    pub fn write_sibling(&self, filename: &str, text: &str) -> io::Result<()> {
        let target = self.file.with_file_name(filename);
        write_atomic(&target, text)
    }

    /// Read a sibling state file if present.
    #[must_use]
    pub fn read_sibling(&self, filename: &str) -> Option<String> {
        fs::read_to_string(self.file.with_file_name(filename)).ok()
    }

    /// Remove a sibling state file if present.
    pub fn remove_sibling(&self, filename: &str) {
        let _ = fs::remove_file(self.file.with_file_name(filename));
    }

    fn push_undo(&mut self, snapshot: Calendar) {
        self.undo_stack.push(snapshot);
        if self.undo_stack.len() > MAX_JOURNAL {
            self.undo_stack.remove(0);
        }
    }

    fn record_audit(&mut self, actor: &str, action: &str, now: Moment) {
        let entry = AuditEntry {
            id: self.next_audit_id,
            actor: actor.to_owned(),
            action: action.to_owned(),
            day: now.day.number(),
            minute: now.minute,
        };
        self.next_audit_id += 1;
        self.audit.push(entry);
        if self.audit.len() > MAX_JOURNAL {
            self.audit.remove(0);
        }
    }

    fn journal_path(&self) -> PathBuf {
        self.file.with_file_name("calendar-journal.ics")
    }

    fn persist_journal(&self, now: Moment) -> io::Result<()> {
        // Store undo snapshots separated by a unique marker so Undo survives restarts.
        let mut content = String::new();
        for calendar in &self.undo_stack {
            content.push_str("X-BEONUX-SNAPSHOT\n");
            content.push_str(&write(calendar, now));
        }
        write_atomic(&self.journal_path(), &content)
    }

    fn load_journal(&mut self) {
        let Ok(text) = fs::read_to_string(self.journal_path()) else {
            return;
        };
        let keep_wall = |_: beonux_calendar_core::Zone<'_>, moment: Moment| Some(moment);
        for chunk in text.split("X-BEONUX-SNAPSHOT\n").skip(1) {
            if let Ok(calendar) = read(chunk, &keep_wall) {
                self.push_undo(calendar);
            }
        }
    }

    fn fetch(&mut self) -> io::Result<(Calendar, String)> {
        let bytes = match fs::read(&self.file) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok((Calendar::default(), compute_revision(b"")));
            }
            outcome => outcome?,
        };
        let rev = compute_revision(&bytes);
        let keep_wall = |_: beonux_calendar_core::Zone<'_>, moment: Moment| Some(moment);
        let calendar = read(&String::from_utf8_lossy(&bytes), &keep_wall).unwrap_or_else(|_| {
            let aside = self.file.with_file_name("calendar-damaged.ics");
            self.damaged = fs::rename(&self.file, aside).is_ok();
            Calendar::default()
        });
        Ok((calendar, rev))
    }
}

/// Encode the audit ledger as a JSON array.
#[must_use]
pub fn encode_audit(entries: &[AuditEntry]) -> String {
    let items: Vec<String> = entries
        .iter()
        .map(|entry| {
            format!(
                "{{\"id\":{},\"actor\":{},\"action\":{},\"day\":{},\"minute\":{}}}",
                entry.id,
                quote(&entry.actor),
                quote(&entry.action),
                entry.day,
                entry.minute
            )
        })
        .collect();
    format!("[{}]", items.join(","))
}

/// Deterministic 64-bit FNV-1a content revision ETag (`rev:<16-hex>`).
#[must_use]
pub fn compute_revision(bytes: &[u8]) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("rev:{hash:016x}")
}

/// Parse an external `.ics` payload using the supplied timezone clock.
///
/// # Errors
///
/// Returns a [`Fault`] when the bytes are not a valid calendar file.
pub fn read_external(bytes: &[u8], clock: Clock<'_>) -> Result<Calendar, Fault> {
    read(&String::from_utf8_lossy(bytes), clock)
}

/// Write text to a sibling file with `0600` permissions, flush, and rename into place.
///
/// # Errors
///
/// Returns an I/O error if any step fails.
pub fn write_atomic(target: &Path, text: &str) -> io::Result<()> {
    let folder = target.parent().ok_or(io::ErrorKind::InvalidInput)?;
    fs::create_dir_all(folder)?;
    let staged = target.with_extension("new");
    let mut handle = open_private(&staged)?;
    handle.write_all(text.as_bytes())?;
    handle.sync_all()?;
    fs::rename(&staged, target)?;
    File::open(folder)?.sync_all().or(Ok(()))
}

#[cfg(unix)]
fn open_private(path: &Path) -> io::Result<File> {
    use std::os::unix::fs::OpenOptionsExt;
    OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(path)
}

#[cfg(not(unix))]
fn open_private(path: &Path) -> io::Result<File> {
    OpenOptions::new().write(true).create(true).truncate(true).open(path)
}

/// Return a stable default moment for tests and callers without a wall clock.
#[must_use]
pub fn fallback_moment() -> Moment {
    let day = Day::new(2026, 12, 30).expect("valid fixed day");
    Moment::new(day, 540).expect("valid minute")
}
