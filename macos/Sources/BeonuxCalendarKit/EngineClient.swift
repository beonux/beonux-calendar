// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

import Foundation

/// One event occurrence rendered in a month cell, day list, or search list.
public struct EventOccurrence: Codable, Hashable, Identifiable, Sendable {
  /// Event identifier.
  public let id: String
  /// Event title.
  public let title: String
  /// Event location.
  public let place: String
  /// Optional RFC 7986 event colour name (`""`, `"blue"`, `"green"`, `"amber"`, `"red"`, `"purple"`).
  public let colour: String
  /// True for whole-day events.
  public let allDay: Bool
  /// Epoch day number of the occurrence start.
  public let occurrenceDay: Int
  /// Year of the occurrence start.
  public let year: Int
  /// Month of the occurrence start.
  public let month: Int
  /// Day of month of the occurrence start.
  public let date: Int
  /// Start minute since midnight, or `nil` for all-day events.
  public let fromMinute: Int?
  /// End minute since midnight, or `nil` for all-day events.
  public let toMinute: Int?
  /// Whether this occurrence starts on the queried day.
  public let startsOnDay: Bool
  /// Whether this occurrence ends on the queried day.
  public let endsOnDay: Bool
  /// Optional detected video-conferencing join URL.
  public let meetingUrl: String?
  /// Optional video-conferencing provider name (`Zoom`, `Google Meet`, `Microsoft Teams`, `Webex`, `FaceTime`, `Jitsi`).
  public let meetingProvider: String?
  /// Optional external calendar name (e.g. iCloud calendar title).
  public let sourceName: String?
  /// True when the backing calendar is read-only (e.g. subscribed Holidays/Birthdays).
  public let isReadOnly: Bool?

  public init(
    id: String,
    title: String,
    place: String,
    colour: String,
    allDay: Bool,
    occurrenceDay: Int,
    year: Int,
    month: Int,
    date: Int,
    fromMinute: Int?,
    toMinute: Int?,
    startsOnDay: Bool,
    endsOnDay: Bool,
    meetingUrl: String? = nil,
    meetingProvider: String? = nil,
    sourceName: String? = nil,
    isReadOnly: Bool? = nil
  ) {
    self.id = id
    self.title = title
    self.place = place
    self.colour = colour
    self.allDay = allDay
    self.occurrenceDay = occurrenceDay
    self.year = year
    self.month = month
    self.date = date
    self.fromMinute = fromMinute
    self.toMinute = toMinute
    self.startsOnDay = startsOnDay
    self.endsOnDay = endsOnDay
    self.meetingUrl = meetingUrl
    self.meetingProvider = meetingProvider
    self.sourceName = sourceName
    self.isReadOnly = isReadOnly
  }

  enum CodingKeys: String, CodingKey {
    case id, title, place, colour, year, month, date
    case allDay = "all_day"
    case occurrenceDay = "occurrence_day"
    case fromMinute = "from_minute"
    case toMinute = "to_minute"
    case startsOnDay = "starts_on_day"
    case endsOnDay = "ends_on_day"
    case meetingUrl = "meeting_url"
    case meetingProvider = "meeting_provider"
    case sourceName = "source_name"
    case isReadOnly = "is_read_only"
  }
}

/// One cell of the 42-day month grid.
public struct DayCell: Codable, Hashable, Identifiable, Sendable {
  /// Epoch day number.
  public let day: Int
  /// Calendar year.
  public let year: Int
  /// Calendar month (`1...12`).
  public let month: Int
  /// Day of month (`1...31`).
  public let date: Int
  /// Weekday (`0` = Monday .. `6` = Sunday).
  public let weekday: Int
  /// Events touching this day.
  public let events: [EventOccurrence]

  public init(day: Int, year: Int, month: Int, date: Int, weekday: Int, events: [EventOccurrence]) {
    self.day = day
    self.year = year
    self.month = month
    self.date = date
    self.weekday = weekday
    self.events = events
  }

  public var id: Int { day }
  public var civilDay: CivilDay { CivilDay(rawValue: day) }
}

/// One timed event positioned into a lane in the week grid.
public struct TimedBlock: Codable, Hashable, Identifiable, Sendable {
  /// Event identifier.
  public let id: String
  /// Event title.
  public let title: String
  /// Event location.
  public let place: String
  /// Optional event colour name.
  public let colour: String
  /// Epoch day number of this occurrence's start.
  public let occurrenceDay: Int
  /// Start minute within this column (`0...1440`).
  public let fromMinute: Int
  /// End minute within this column (`0...1440`).
  public let toMinute: Int
  /// Zero-based lane index.
  public let lane: Int
  /// Total lanes in this overlap group.
  public let lanes: Int
  /// Optional detected video-conferencing join URL.
  public let meetingUrl: String?
  /// Optional video-conferencing provider name.
  public let meetingProvider: String?

  public init(
    id: String,
    title: String,
    place: String,
    colour: String,
    occurrenceDay: Int,
    fromMinute: Int,
    toMinute: Int,
    lane: Int,
    lanes: Int,
    meetingUrl: String? = nil,
    meetingProvider: String? = nil
  ) {
    self.id = id
    self.title = title
    self.place = place
    self.colour = colour
    self.occurrenceDay = occurrenceDay
    self.fromMinute = fromMinute
    self.toMinute = toMinute
    self.lane = lane
    self.lanes = lanes
    self.meetingUrl = meetingUrl
    self.meetingProvider = meetingProvider
  }

  enum CodingKeys: String, CodingKey {
    case id, title, place, colour, lane, lanes
    case occurrenceDay = "occurrence_day"
    case fromMinute = "from_minute"
    case toMinute = "to_minute"
    case meetingUrl = "meeting_url"
    case meetingProvider = "meeting_provider"
  }
}

/// One day column in week view.
public struct WeekColumn: Codable, Hashable, Identifiable, Sendable {
  /// Epoch day number.
  public let day: Int
  /// Calendar year.
  public let year: Int
  /// Calendar month.
  public let month: Int
  /// Day of month.
  public let date: Int
  /// Weekday (`0` = Monday .. `6` = Sunday).
  public let weekday: Int
  /// Whole-day events on this day.
  public let whole: [EventOccurrence]
  /// Timed events with lane assignments.
  public let timed: [TimedBlock]

  public init(
    day: Int,
    year: Int,
    month: Int,
    date: Int,
    weekday: Int,
    whole: [EventOccurrence],
    timed: [TimedBlock]
  ) {
    self.day = day
    self.year = year
    self.month = month
    self.date = date
    self.weekday = weekday
    self.whole = whole
    self.timed = timed
  }

  public var id: Int { day }
  public var civilDay: CivilDay { CivilDay(rawValue: day) }
}

/// Complete UI state returned by the Rust engine for a single snapshot request.
public struct CalendarSnapshot: Codable, Sendable {
  /// Request succeeded.
  public let ok: Bool
  /// Current deterministic revision ETag.
  public let revision: String
  /// Whether undo is currently available.
  public let canUndo: Bool
  /// Whether redo is currently available.
  public let canRedo: Bool
  /// True once if the calendar file was damaged on load and moved aside.
  public let damaged: Bool
  /// 42 month cells.
  public let month: [DayCell]
  /// 3 or 7 week columns (or 1 for day view).
  public let week: [WeekColumn]
  /// Epoch day numbers in the chosen year that have at least one event.
  public let yearBusy: [Int]
  /// Events for the chosen day or search matches.
  public let side: [EventOccurrence]
  /// Events occurring today (for the Menu Bar companion and pre-meeting alerts).
  public let todayEvents: [EventOccurrence]

  enum CodingKeys: String, CodingKey {
    case ok, revision, damaged, month, week, side
    case canUndo = "can_undo"
    case canRedo = "can_redo"
    case yearBusy = "year_busy"
    case todayEvents = "today_events"
  }

  public init(from decoder: Decoder) throws {
    let container = try decoder.container(keyedBy: CodingKeys.self)
    ok = try container.decode(Bool.self, forKey: .ok)
    revision = try container.decode(String.self, forKey: .revision)
    canUndo = try container.decode(Bool.self, forKey: .canUndo)
    canRedo = try container.decode(Bool.self, forKey: .canRedo)
    damaged = try container.decode(Bool.self, forKey: .damaged)
    month = try container.decode([DayCell].self, forKey: .month)
    week = try container.decode([WeekColumn].self, forKey: .week)
    yearBusy = try container.decode([Int].self, forKey: .yearBusy)
    side = try container.decode([EventOccurrence].self, forKey: .side)
    todayEvents = try container.decodeIfPresent([EventOccurrence].self, forKey: .todayEvents) ?? []
  }
}

/// Reusable event template stored atomically by `beonux-calendar-engine`.
public struct EventTemplate: Codable, Hashable, Identifiable, Sendable {
  public let id: String
  public let name: String
  public let title: String
  public let place: String
  public let notes: String
  public let colour: String
  public let allDay: Bool
  public let durationMinutes: Int
  public let repeatChoice: Int

  public init(
    id: String = UUID().uuidString,
    name: String,
    title: String,
    place: String = "",
    notes: String = "",
    colour: String = "",
    allDay: Bool = false,
    durationMinutes: Int = 60,
    repeatChoice: Int = 0
  ) {
    self.id = id
    self.name = name
    self.title = title
    self.place = place
    self.notes = notes
    self.colour = colour
    self.allDay = allDay
    self.durationMinutes = durationMinutes
    self.repeatChoice = repeatChoice
  }

  enum CodingKeys: String, CodingKey {
    case id, name, title, place, notes, colour
    case allDay = "all_day"
    case durationMinutes = "duration_minutes"
    case repeatChoice = "repeat_choice"
  }
}

/// Structured draft parsed from a natural-language quick-entry phrase.
public struct NaturalEventDraft: Codable, Equatable, Sendable {
  public let ok: Bool
  public let title: String
  public let place: String
  public let colour: String
  public let allDay: Bool
  public let fromDay: Int
  public let fromMinute: Int
  public let toDay: Int
  public let toMinute: Int

  enum CodingKeys: String, CodingKey {
    case ok, title, place, colour
    case allDay = "all_day"
    case fromDay = "from_day"
    case fromMinute = "from_minute"
    case toDay = "to_day"
    case toMinute = "to_minute"
  }
}

/// Overlapping event conflict reported by a `dry_run` save preview.
public struct ConflictItem: Codable, Equatable, Sendable {
  /// Conflicting event identifier.
  public let id: String
  /// Conflicting event title.
  public let title: String
}

/// Raw event fields returned for editing.
public struct EditableEvent: Codable, Equatable, Sendable {
  /// Event identifier.
  public var id: String
  /// Original identifier if editing an existing event.
  public var originalId: String?
  /// Day of the occurrence opened in the editor.
  public var occurrenceDay: Int
  /// Title text.
  public var title: String
  /// Place text.
  public var place: String
  /// Notes text.
  public var notes: String
  /// Event colour name (`""` for default accent).
  public var colour: String
  /// Whether the event lasts whole days.
  public var allDay: Bool
  /// Start day number.
  public var fromDay: Int
  /// Start minute since midnight.
  public var fromMinute: Int
  /// End day number.
  public var toDay: Int
  /// End minute since midnight.
  public var toMinute: Int
  /// Recurrence choice index (`0...7`).
  public var repeatChoice: Int
  /// Optional recurrence end day number.
  public var repeatEndDay: Int?
  /// True when the stored event currently repeats.
  public var repeating: Bool
  /// True when the backing calendar is read-only (e.g. subscribed Holidays/Birthdays).
  public var isReadOnly: Bool
  /// Destination calendar identifier when creating a new event (`""` = Local `.ics`, or `EKCalendar` id).
  public var targetCalendarId: String

  enum CodingKeys: String, CodingKey {
    case id, title, place, notes, colour, repeating
    case allDay = "all_day"
    case fromDay = "from_day"
    case fromMinute = "from_minute"
    case toDay = "to_day"
    case toMinute = "to_minute"
    case repeatChoice = "repeat_choice"
    case repeatEndDay = "repeat_end_day"
  }

  public init(from decoder: Decoder) throws {
    let container = try decoder.container(keyedBy: CodingKeys.self)
    id = try container.decode(String.self, forKey: .id)
    originalId = id
    title = try container.decode(String.self, forKey: .title)
    place = try container.decode(String.self, forKey: .place)
    notes = try container.decode(String.self, forKey: .notes)
    colour = try container.decodeIfPresent(String.self, forKey: .colour) ?? ""
    allDay = try container.decode(Bool.self, forKey: .allDay)
    fromDay = try container.decode(Int.self, forKey: .fromDay)
    fromMinute = try container.decode(Int.self, forKey: .fromMinute)
    toDay = try container.decode(Int.self, forKey: .toDay)
    toMinute = try container.decode(Int.self, forKey: .toMinute)
    repeatChoice = try container.decode(Int.self, forKey: .repeatChoice)
    repeatEndDay = try container.decodeIfPresent(Int.self, forKey: .repeatEndDay)
    repeating = try container.decode(Bool.self, forKey: .repeating)
    occurrenceDay = fromDay
    isReadOnly = false
    targetCalendarId = ""
  }

  /// Creates a new unsaved event starting at `(day, minute)` for one hour.
  public init(startingAt day: CivilDay, minute: Int, targetCalendarId: String = "") {
    let clamped = min(max(minute, 0), 1_439)
    let endTotal = day.rawValue * 1_440 + clamped + 60
    let endDay = endTotal >= 0 ? endTotal / 1_440 : (endTotal - 1_439) / 1_440
    let endMinute = endTotal - endDay * 1_440
    self.id = UUID().uuidString
    self.originalId = nil
    self.occurrenceDay = day.rawValue
    self.title = ""
    self.place = ""
    self.notes = ""
    self.colour = ""
    self.allDay = false
    self.fromDay = day.rawValue
    self.fromMinute = clamped
    self.toDay = endDay
    self.toMinute = endMinute
    self.repeatChoice = 0
    self.repeatEndDay = nil
    self.repeating = false
    self.isReadOnly = false
    self.targetCalendarId = targetCalendarId
  }

  /// Creates an editable event from explicit fields (e.g. an EventKit / iCloud event).
  public init(
    id: String,
    originalId: String?,
    occurrenceDay: Int,
    title: String,
    place: String,
    notes: String,
    colour: String,
    allDay: Bool,
    fromDay: Int,
    fromMinute: Int,
    toDay: Int,
    toMinute: Int,
    repeatChoice: Int = 0,
    repeatEndDay: Int? = nil,
    repeating: Bool = false,
    isReadOnly: Bool = false,
    targetCalendarId: String = ""
  ) {
    self.id = id
    self.originalId = originalId
    self.occurrenceDay = occurrenceDay
    self.title = title
    self.place = place
    self.notes = notes
    self.colour = colour
    self.allDay = allDay
    self.fromDay = fromDay
    self.fromMinute = fromMinute
    self.toDay = toDay
    self.toMinute = toMinute
    self.repeatChoice = repeatChoice
    self.repeatEndDay = repeatEndDay
    self.repeating = repeating
    self.isReadOnly = isReadOnly
    self.targetCalendarId = targetCalendarId
  }
}

/// Errors raised while communicating with `beonux-calendar-engine`.
public enum EngineError: Error, LocalizedError, Sendable {
  case executableNotFound
  case processClosed
  case invalidReply
  case engineFailure(String)

  public var errorDescription: String? {
    switch self {
    case .executableNotFound: "Could not locate beonux-calendar-engine."
    case .processClosed: "Calendar engine closed unexpectedly."
    case .invalidReply: "Calendar engine returned unreadable data."
    case .engineFailure(let reason): reason
    }
  }
}

/// Persistent pipe client wrapping `beonux-calendar-engine serve`.
public final class EngineClient: @unchecked Sendable {
  private let lock = NSLock()
  private let process: Process
  private let inputHandle: FileHandle
  private let outputHandle: FileHandle
  private var buffer = Data()
  private let decoder = JSONDecoder()

  /// Launches `beonux-calendar-engine serve` using the resolved binary and optional calendar file override.
  public init(engineURL: URL? = nil, calendarFile: URL? = nil) throws {
    guard let executable = engineURL ?? Self.locateEngine() else {
      throw EngineError.executableNotFound
    }
    let process = Process()
    process.executableURL = executable
    process.arguments = ["serve"]
    var environment = ProcessInfo.processInfo.environment
    if let calendarFile {
      environment["BEONUX_CALENDAR_FILE"] = calendarFile.path
    }
    process.environment = environment

    let stdinPipe = Pipe()
    let stdoutPipe = Pipe()
    process.standardInput = stdinPipe
    process.standardOutput = stdoutPipe
    try process.run()

    self.process = process
    self.inputHandle = stdinPipe.fileHandleForWriting
    self.outputHandle = stdoutPipe.fileHandleForReading
  }

  deinit {
    try? inputHandle.close()
    if process.isRunning {
      process.terminate()
    }
  }

  /// Resolves the `beonux-calendar-engine` binary across bundle, environment, and development paths.
  public static func locateEngine() -> URL? {
    let manager = FileManager.default
    if let override = ProcessInfo.processInfo.environment["BEONUX_CALENDAR_ENGINE"],
      manager.isExecutableFile(atPath: override)
    {
      return URL(fileURLWithPath: override)
    }
    let bundleHelpers = Bundle.main.bundleURL
      .appendingPathComponent("Contents/Helpers/beonux-calendar-engine")
    if manager.isExecutableFile(atPath: bundleHelpers.path) {
      return bundleHelpers
    }
    if let executableFolder = Bundle.main.executableURL?.deletingLastPathComponent() {
      let sibling = executableFolder.appendingPathComponent("beonux-calendar-engine")
      if manager.isExecutableFile(atPath: sibling.path) {
        return sibling
      }
    }
    let cwd = URL(fileURLWithPath: manager.currentDirectoryPath)
    let candidates = [
      cwd.appendingPathComponent("target/release/beonux-calendar-engine"),
      cwd.appendingPathComponent("target/debug/beonux-calendar-engine"),
      cwd.deletingLastPathComponent().appendingPathComponent("target/release/beonux-calendar-engine"),
      cwd.deletingLastPathComponent().appendingPathComponent("target/debug/beonux-calendar-engine"),
    ]
    return candidates.first { manager.isExecutableFile(atPath: $0.path) }
  }

  /// Fetches the calendar snapshot for the active window mode and state.
  public func snapshot(
    chosen: CivilDay,
    today: CivilDay,
    firstWeekday: Int,
    weekDays: Int,
    mode: String = "",
    query: String
  ) throws -> CalendarSnapshot {
    let payload: [String: Any] = [
      "op": "snapshot",
      "chosen": chosen.rawValue,
      "today": today.rawValue,
      "first_weekday": firstWeekday,
      "week_days": weekDays,
      "mode": mode,
      "query": query,
    ]
    return try send(payload, as: CalendarSnapshot.self)
  }

  /// Loads one event by identifier for editing.
  public func fetchEvent(identifier: String, occurrenceDay: Int) throws -> EditableEvent {
    var event = try send(["op": "event", "id": identifier], as: EditableEvent.self)
    event.originalId = event.id
    event.occurrenceDay = occurrenceDay
    let shift = occurrenceDay - event.fromDay
    event.fromDay += shift
    event.toDay += shift
    return event
  }

  /// Saves an event and returns the day to focus.
  public func saveEvent(
    _ event: EditableEvent,
    allOccurrences: Bool,
    nowDay: CivilDay,
    nowMinute: Int
  ) throws -> CivilDay {
    struct Reply: Codable {
      let ok: Bool
      let focusDay: Int?
      let error: String?
      enum CodingKeys: String, CodingKey {
        case ok, error
        case focusDay = "focus_day"
      }
    }
    let saveId = (event.originalId != nil && allOccurrences) ? event.id : UUID().uuidString
    var payload: [String: Any] = [
      "op": "save",
      "id": saveId,
      "occurrence_day": event.occurrenceDay,
      "all": allOccurrences,
      "title": event.title,
      "place": event.place,
      "notes": event.notes,
      "colour": event.colour,
      "all_day": event.allDay,
      "from_day": event.fromDay,
      "from_minute": event.fromMinute,
      "to_day": event.toDay,
      "to_minute": event.toMinute,
      "repeat_choice": event.repeatChoice,
      "now_day": nowDay.rawValue,
      "now_minute": nowMinute,
    ]
    if let original = event.originalId {
      payload["original_id"] = original
    }
    if let endDay = event.repeatEndDay {
      payload["repeat_end_day"] = endDay
    }
    let reply = try send(payload, as: Reply.self)
    guard reply.ok, let focus = reply.focusDay else {
      throw EngineError.engineFailure(reply.error ?? "save failed")
    }
    return CivilDay(rawValue: focus)
  }

  /// Deletes an event (all occurrences or only one).
  public func deleteEvent(
    identifier: String,
    occurrenceDay: Int,
    allOccurrences: Bool,
    nowDay: CivilDay,
    nowMinute: Int
  ) throws {
    struct Reply: Codable { let ok: Bool; let error: String? }
    let reply = try send(
      [
        "op": "delete",
        "id": identifier,
        "occurrence_day": occurrenceDay,
        "all": allOccurrences,
        "now_day": nowDay.rawValue,
        "now_minute": nowMinute,
      ],
      as: Reply.self
    )
    if !reply.ok {
      throw EngineError.engineFailure(reply.error ?? "delete failed")
    }
  }

  /// Undoes the last calendar mutation.
  public func undo(nowDay: CivilDay, nowMinute: Int) throws -> Bool {
    struct Reply: Codable { let ok: Bool; let restored: Bool?; let error: String? }
    let reply = try send(
      ["op": "undo", "now_day": nowDay.rawValue, "now_minute": nowMinute],
      as: Reply.self
    )
    guard reply.ok else {
      throw EngineError.engineFailure(reply.error ?? "undo failed")
    }
    return reply.restored ?? false
  }

  /// Re-applies the last undone mutation.
  public func redo(nowDay: CivilDay, nowMinute: Int) throws -> Bool {
    struct Reply: Codable { let ok: Bool; let restored: Bool?; let error: String? }
    let reply = try send(
      ["op": "redo", "now_day": nowDay.rawValue, "now_minute": nowMinute],
      as: Reply.self
    )
    guard reply.ok else {
      throw EngineError.engineFailure(reply.error ?? "redo failed")
    }
    return reply.restored ?? false
  }

  /// Performs a zero-side-effect `dry_run` save to detect overlapping conflicts.
  public func previewSave(_ event: EditableEvent, allOccurrences: Bool) throws -> [ConflictItem] {
    struct Reply: Codable {
      let ok: Bool
      let conflicts: [ConflictItem]?
      let error: String?
    }
    var payload: [String: Any] = [
      "op": "save",
      "dry_run": true,
      "id": event.id,
      "occurrence_day": event.occurrenceDay,
      "all": allOccurrences,
      "title": event.title,
      "place": event.place,
      "notes": event.notes,
      "colour": event.colour,
      "all_day": event.allDay,
      "from_day": event.fromDay,
      "from_minute": event.fromMinute,
      "to_day": event.toDay,
      "to_minute": event.toMinute,
      "repeat_choice": event.repeatChoice,
    ]
    if let original = event.originalId {
      payload["original_id"] = original
    }
    let reply = try send(payload, as: Reply.self)
    guard reply.ok else {
      throw EngineError.engineFailure(reply.error ?? "preview failed")
    }
    return reply.conflicts ?? []
  }

  /// Acquires or releases the human-editing takeover lock on an event.
  public func setHumanLock(identifier: String?) {
    var payload: [String: Any] = ["op": "lock"]
    if let identifier {
      payload["id"] = identifier
    }
    struct Reply: Codable { let ok: Bool }
    _ = try? send(payload, as: Reply.self)
  }

  /// Persists compact view state (`mode|day`) for restart restoration.
  public func saveViewState(_ state: String) {
    struct Reply: Codable { let ok: Bool }
    _ = try? send(["op": "save_view", "state": state], as: Reply.self)
  }

  /// Loads persisted view state if available.
  public func loadViewState() -> String? {
    struct Reply: Codable { let ok: Bool; let state: String? }
    return (try? send(["op": "load_view"], as: Reply.self))?.state
  }

  /// Queries the App Contract v1 capability manifest.
  public func fetchManifestContract() throws -> String {
    struct Reply: Codable { let ok: Bool; let contract: String? }
    let reply = try send(["op": "manifest"], as: Reply.self)
    guard reply.ok, let contract = reply.contract else {
      throw EngineError.invalidReply
    }
    return contract
  }

  /// Reloads from disk and reports whether the calendar changed.
  public func reload() throws -> Bool {
    struct Reply: Codable { let ok: Bool; let changed: Bool? }
    let reply = try send(["op": "reload"], as: Reply.self)
    return reply.changed ?? false
  }

  /// Inspects an external `.ics` file and returns the number of events found.
  public func inspectCalendarFile(at url: URL) throws -> Int {
    struct Reply: Codable { let ok: Bool; let count: Int?; let error: String? }
    let zones = try resolvedZones(for: url)
    let reply = try send(
      ["op": "inspect_ics", "path": url.path, "zones": zones],
      as: Reply.self
    )
    guard reply.ok, let count = reply.count else {
      throw EngineError.engineFailure(reply.error ?? "not a calendar")
    }
    return count
  }

  /// Imports an external `.ics` file with local macOS timezone conversion.
  public func importCalendarFile(
    at url: URL,
    nowDay: CivilDay,
    nowMinute: Int
  ) throws -> (count: Int, focusDay: CivilDay) {
    struct Reply: Codable {
      let ok: Bool
      let count: Int?
      let focusDay: Int?
      let error: String?
      enum CodingKeys: String, CodingKey {
        case ok, count, error
        case focusDay = "focus_day"
      }
    }
    let zones = try resolvedZones(for: url)
    let reply = try send(
      [
        "op": "import_ics",
        "path": url.path,
        "zones": zones,
        "now_day": nowDay.rawValue,
        "now_minute": nowMinute,
      ],
      as: Reply.self
    )
    guard reply.ok, let count = reply.count, let focus = reply.focusDay else {
      throw EngineError.engineFailure(reply.error ?? "import failed")
    }
    return (count, CivilDay(rawValue: focus))
  }

  /// Exports a copy of the calendar to `url`.
  public func exportCalendarFile(at url: URL, nowDay: CivilDay, nowMinute: Int) throws {
    struct Reply: Codable { let ok: Bool; let error: String? }
    let reply = try send(
      ["op": "export_ics", "path": url.path, "now_day": nowDay.rawValue, "now_minute": nowMinute],
      as: Reply.self
    )
    if !reply.ok {
      throw EngineError.engineFailure(reply.error ?? "export failed")
    }
  }

  /// Parses a natural-language event phrase via the Rust NLP engine.
  public func parseNatural(_ text: String, nowDay: CivilDay, nowMinute: Int) throws -> NaturalEventDraft {
    try send(
      [
        "op": "parse_natural",
        "text": text,
        "now_day": nowDay.rawValue,
        "now_minute": nowMinute,
      ],
      as: NaturalEventDraft.self
    )
  }

  /// Lists all saved event templates.
  public func listTemplates() throws -> [EventTemplate] {
    struct Reply: Codable { let ok: Bool; let templates: [EventTemplate]? }
    let reply = try send(["op": "list_templates"], as: Reply.self)
    return reply.templates ?? []
  }

  /// Saves or updates an event template.
  public func saveTemplate(_ template: EventTemplate) throws -> [EventTemplate] {
    struct Reply: Codable { let ok: Bool; let templates: [EventTemplate]?; let error: String? }
    let reply = try send(
      [
        "op": "save_template",
        "id": template.id,
        "name": template.name,
        "title": template.title,
        "place": template.place,
        "notes": template.notes,
        "colour": template.colour,
        "all_day": template.allDay,
        "duration_minutes": template.durationMinutes,
        "repeat_choice": template.repeatChoice,
      ],
      as: Reply.self
    )
    guard reply.ok else {
      throw EngineError.engineFailure(reply.error ?? "save template failed")
    }
    return reply.templates ?? []
  }

  /// Deletes an event template by identifier.
  public func deleteTemplate(id: String) throws -> [EventTemplate] {
    struct Reply: Codable { let ok: Bool; let templates: [EventTemplate]?; let error: String? }
    let reply = try send(["op": "delete_template", "id": id], as: Reply.self)
    guard reply.ok else {
      throw EngineError.engineFailure(reply.error ?? "delete template failed")
    }
    return reply.templates ?? []
  }

  private func resolvedZones(for url: URL) throws -> String {
    struct Reply: Codable { let ok: Bool; let keys: [String]?; let error: String? }
    let reply = try send(["op": "zones", "path": url.path], as: Reply.self)
    guard reply.ok, let keys = reply.keys else {
      throw EngineError.engineFailure(reply.error ?? "not a calendar")
    }
    return TimeZoneResolver.resolveKeys(keys)
  }

  private func send<T: Decodable>(_ payload: [String: Any], as type: T.Type) throws -> T {
    lock.lock()
    defer { lock.unlock() }
    var encoded = try JSONSerialization.data(withJSONObject: payload, options: [])
    encoded.append(0x0A)
    try inputHandle.write(contentsOf: encoded)
    let line = try readLineLocked()
    return try decoder.decode(type, from: line)
  }

  private func readLineLocked() throws -> Data {
    while true {
      if let newline = buffer.firstIndex(of: 0x0A) {
        let line = buffer.prefix(upTo: newline)
        buffer.removeSubrange(...newline)
        return Data(line)
      }
      let chunk = outputHandle.availableData
      if chunk.isEmpty {
        throw EngineError.processClosed
      }
      buffer.append(chunk)
    }
  }
}
