// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

@preconcurrency import EventKit
import Foundation

/// One Apple Reminder item surfaced alongside calendar events.
public struct ReminderItem: Identifiable, Hashable, Sendable {
  /// Stable EventKit calendar item identifier.
  public let id: String
  /// Reminder title.
  public let title: String
  /// Optional due day number.
  public let dueDay: Int?
  /// Optional due minute since midnight.
  public let dueMinute: Int?
  /// Whether the reminder is completed.
  public let isCompleted: Bool
  /// Source Reminders list name (e.g. "Reminders", "Work").
  public let listName: String
}

/// Summary of an EventKit calendar account/list (iCloud, Google, Exchange, CalDAV).
public struct SystemCalendarInfo: Identifiable, Hashable, Sendable {
  public let id: String
  public let title: String
  public let sourceTitle: String
}

/// Opt-in native Apple `EventKit` bridge for iCloud/Google/Exchange calendars and Apple Reminders.
///
/// Privacy-first: never requests macOS permissions until the user explicitly enables
/// iCloud Calendars or Apple Reminders.
@MainActor
public final class EventKitBridge {
  private let store = EKEventStore()
  nonisolated(unsafe) private var changeObserver: NSObjectProtocol?

  /// Callback fired when iCloud or Reminders change externally.
  public var onExternalChange: (() -> Void)?

  public init() {
    changeObserver = NotificationCenter.default.addObserver(
      forName: .EKEventStoreChanged,
      object: store,
      queue: .main
    ) { [weak self] _ in
      Task { @MainActor in
        self?.onExternalChange?()
      }
    }
  }

  deinit {
    if let observer = changeObserver {
      NotificationCenter.default.removeObserver(observer)
    }
  }

  /// True when the app already holds full calendar read/write access.
  public var hasCalendarAccess: Bool {
    EKEventStore.authorizationStatus(for: .event) == .fullAccess
  }

  /// True when the app already holds full Reminders read/write access.
  public var hasRemindersAccess: Bool {
    EKEventStore.authorizationStatus(for: .reminder) == .fullAccess
  }

  /// Requests full macOS EventKit calendar access (`EKAuthorizationStatus.fullAccess`).
  public func requestCalendarAccess() async -> Bool {
    if hasCalendarAccess { return true }
    let eventStore = self.store
    return await withCheckedContinuation { continuation in
      eventStore.requestFullAccessToEvents { granted, _ in
        continuation.resume(returning: granted)
      }
    }
  }

  /// Requests full macOS EventKit Reminders access.
  public func requestRemindersAccess() async -> Bool {
    if hasRemindersAccess { return true }
    let eventStore = self.store
    return await withCheckedContinuation { continuation in
      eventStore.requestFullAccessToReminders { granted, _ in
        continuation.resume(returning: granted)
      }
    }
  }

  /// Lists available system calendars (iCloud, Exchange, Google, CalDAV).
  public func systemCalendars() -> [SystemCalendarInfo] {
    guard hasCalendarAccess else { return [] }
    return store.calendars(for: .event).map { cal in
      SystemCalendarInfo(
        id: cal.calendarIdentifier,
        title: cal.title,
        sourceTitle: cal.source?.title ?? "System"
      )
    }
  }

  /// Lists writable system calendars where new events can be created.
  public func writableCalendars() -> [SystemCalendarInfo] {
    guard hasCalendarAccess else { return [] }
    return store.calendars(for: .event)
      .filter(\.allowsContentModifications)
      .map { cal in
        SystemCalendarInfo(
          id: cal.calendarIdentifier,
          title: cal.title,
          sourceTitle: cal.source?.title ?? "System"
        )
      }
  }

  /// Creates a new EventKit event in the specified writable calendar and commits it.
  public func createEvent(from draft: EditableEvent, calendarId: String) -> CivilDay? {
    guard hasCalendarAccess,
      let target = store.calendar(withIdentifier: calendarId),
      target.allowsContentModifications
    else {
      return nil
    }
    let cal = Calendar.current
    let fromParts = CivilDay(rawValue: draft.fromDay).parts
    let toParts = CivilDay(rawValue: draft.toDay).parts
    var startComps = DateComponents(year: fromParts.year, month: fromParts.month, day: fromParts.day)
    var endComps = DateComponents(year: toParts.year, month: toParts.month, day: toParts.day)
    if !draft.allDay {
      startComps.hour = draft.fromMinute / 60
      startComps.minute = draft.fromMinute % 60
      endComps.hour = draft.toMinute / 60
      endComps.minute = draft.toMinute % 60
    }
    guard let start = cal.date(from: startComps),
      let end = cal.date(from: endComps)
    else {
      return nil
    }
    let ev = EKEvent(eventStore: store)
    ev.calendar = target
    ev.title = draft.title.trimmingCharacters(in: .whitespaces).isEmpty
      ? Words.say("Event without a title")
      : draft.title
    ev.location = draft.place.isEmpty ? nil : draft.place
    ev.notes = draft.notes.isEmpty ? nil : draft.notes
    ev.isAllDay = draft.allDay
    ev.startDate = start
    ev.endDate = max(end, start)
    do {
      try store.save(ev, span: .thisEvent, commit: true)
      return CivilDay(rawValue: draft.fromDay)
    } catch {
      return nil
    }
  }

  /// Fetches system EventKit events touching `day` and maps them into `EventOccurrence`.
  public func events(on day: CivilDay) -> [EventOccurrence] {
    events(from: day, through: day)[day.rawValue] ?? []
  }

  /// Fetches system EventKit events across `[firstDay, lastDay]` grouped by epoch day number.
  ///
  /// Used to populate Month, Week, Day, and Year grids in one fast EventKit query.
  public func events(from firstDay: CivilDay, through lastDay: CivilDay) -> [Int: [EventOccurrence]] {
    guard hasCalendarAccess, lastDay.rawValue >= firstDay.rawValue else { return [:] }
    let cal = Calendar.current
    let startParts = firstDay.parts
    let endParts = lastDay.parts
    guard let start = cal.date(from: DateComponents(year: startParts.year, month: startParts.month, day: startParts.day)),
      let endDayStart = cal.date(from: DateComponents(year: endParts.year, month: endParts.month, day: endParts.day)),
      let end = cal.date(byAdding: .day, value: 1, to: endDayStart)
    else {
      return [:]
    }
    let predicate = store.predicateForEvents(withStart: start, end: end, calendars: nil)
    var byDay: [Int: [EventOccurrence]] = [:]
    for ev in store.events(matching: predicate) {
      let startComps = cal.dateComponents([.year, .month, .day, .hour, .minute], from: ev.startDate)
      let endComps = cal.dateComponents([.year, .month, .day, .hour, .minute], from: ev.endDate)
      guard let evStartDay = CivilDay(
        year: startComps.year ?? startParts.year,
        month: startComps.month ?? startParts.month,
        day: startComps.day ?? startParts.day
      ) else { continue }
      let rawEndDay = CivilDay(
        year: endComps.year ?? evStartDay.parts.year,
        month: endComps.month ?? evStartDay.parts.month,
        day: endComps.day ?? evStartDay.parts.day
      ) ?? evStartDay
      // All-day events in EventKit can end at 23:59:59 of the same day; timed events ending at 00:00 belong to the previous day.
      let evEndDay: CivilDay = (!ev.isAllDay && (endComps.hour ?? 0) == 0 && (endComps.minute ?? 0) == 0 && rawEndDay.rawValue > evStartDay.rawValue)
        ? rawEndDay.addingDays(-1)
        : rawEndDay

      let clampedFirst = max(evStartDay.rawValue, firstDay.rawValue)
      let clampedLast = min(evEndDay.rawValue, lastDay.rawValue)
      guard clampedFirst <= clampedLast else { continue }

      let fromMin = ev.isAllDay ? nil : ((startComps.hour ?? 0) * 60 + (startComps.minute ?? 0))
      let toMin = ev.isAllDay ? nil : ((endComps.hour ?? 0) * 60 + (endComps.minute ?? 0))
      let link = Self.detectMeetingLink(
        in: [ev.url?.absoluteString ?? "", ev.location ?? "", ev.notes ?? ""].joined(separator: " ")
      )
      let mappedColour = Self.beonuxColour(for: ev.calendar.cgColor)
      let readOnly = !ev.calendar.allowsContentModifications
      let ekId = "ek:\(ev.eventIdentifier ?? UUID().uuidString)"

      for rawDay in clampedFirst...clampedLast {
        let current = CivilDay(rawValue: rawDay)
        let parts = current.parts
        let occurrence = EventOccurrence(
          id: ekId,
          title: ev.title ?? "",
          place: ev.location ?? ev.calendar.title,
          colour: mappedColour,
          allDay: ev.isAllDay,
          occurrenceDay: evStartDay.rawValue,
          year: parts.year,
          month: parts.month,
          date: parts.day,
          fromMinute: fromMin,
          toMinute: toMin,
          startsOnDay: rawDay == evStartDay.rawValue,
          endsOnDay: rawDay == evEndDay.rawValue,
          meetingUrl: link?.url,
          meetingProvider: link?.provider,
          sourceName: ev.calendar.title,
          isReadOnly: readOnly
        )
        byDay[rawDay, default: []].append(occurrence)
      }
    }
    return byDay
  }

  /// Maps a native macOS `EKCalendar` CGColor to the nearest Beonux semantic event colour.
  public static func beonuxColour(for cgColor: CGColor?) -> String {
    guard let color = cgColor?.converted(
      to: CGColorSpaceCreateDeviceRGB(),
      intent: .defaultIntent,
      options: nil
    ), let c = color.components, c.count >= 3 else {
      return "blue"
    }
    let r = c[0], g = c[1], b = c[2]
    if r > 0.65 && g < 0.42 && b < 0.45 { return "red" }
    if r > 0.65 && g > 0.42 && b < 0.35 { return "amber" }
    if g > r && g > b { return "green" }
    if r > 0.45 && b > 0.55 && g < 0.50 { return "purple" }
    return "blue"
  }

  /// Fetches incomplete Apple Reminders due on `day` (or undated reminders when `includeUndated` is true).
  public func reminders(on day: CivilDay, includeUndated: Bool = true) async -> [ReminderItem] {
    guard hasRemindersAccess else { return [] }
    let predicate = store.predicateForIncompleteReminders(
      withDueDateStarting: nil,
      ending: nil,
      calendars: nil
    )
    let targetRawDay = day.rawValue
    return await withCheckedContinuation { continuation in
      store.fetchReminders(matching: predicate) { items in
        let mapped: [ReminderItem] = (items ?? []).compactMap { reminder in
          var dueDay: Int?
          var dueMinute: Int?
          if let comps = reminder.dueDateComponents,
            let y = comps.year, let m = comps.month, let d = comps.day,
            let civil = CivilDay(year: y, month: m, day: d)
          {
            dueDay = civil.rawValue
            if let h = comps.hour {
              dueMinute = h * 60 + (comps.minute ?? 0)
            }
          }
          if let due = dueDay {
            guard due == targetRawDay else { return nil }
          } else if !includeUndated {
            return nil
          }
          return ReminderItem(
            id: reminder.calendarItemIdentifier,
            title: reminder.title ?? "",
            dueDay: dueDay,
            dueMinute: dueMinute,
            isCompleted: reminder.isCompleted,
            listName: reminder.calendar?.title ?? "Reminders"
          )
        }
        continuation.resume(returning: mapped)
      }
    }
  }

  /// Marks an Apple Reminder completed in EventKit.
  public func completeReminder(identifier: String) -> Bool {
    guard hasRemindersAccess,
      let item = store.calendarItem(withIdentifier: identifier) as? EKReminder
    else {
      return false
    }
    item.isCompleted = true
    item.completionDate = Date()
    do {
      try store.save(item, commit: true)
      return true
    } catch {
      return false
    }
  }

  /// Loads an EventKit (iCloud / system) event occurrence into an `EditableEvent` for the inline editor.
  public func fetchEditableEvent(identifier: String, occurrenceDay: Int) -> EditableEvent? {
    guard hasCalendarAccess, let ev = locateEvent(identifier: identifier, occurrenceDay: occurrenceDay) else {
      return nil
    }
    let cal = Calendar.current
    let startComps = cal.dateComponents([.year, .month, .day, .hour, .minute], from: ev.startDate)
    let endComps = cal.dateComponents([.year, .month, .day, .hour, .minute], from: ev.endDate)
    let fromCivil = CivilDay(
      year: startComps.year ?? 2026,
      month: startComps.month ?? 1,
      day: startComps.day ?? 1
    ) ?? CivilDay(rawValue: occurrenceDay)
    let toCivil = CivilDay(
      year: endComps.year ?? fromCivil.parts.year,
      month: endComps.month ?? fromCivil.parts.month,
      day: endComps.day ?? fromCivil.parts.day
    ) ?? fromCivil
    let fromMinute = ev.isAllDay ? 540 : ((startComps.hour ?? 9) * 60 + (startComps.minute ?? 0))
    let toMinute = ev.isAllDay ? 600 : ((endComps.hour ?? 10) * 60 + (endComps.minute ?? 0))
    return EditableEvent(
      id: identifier,
      originalId: identifier,
      occurrenceDay: occurrenceDay,
      title: ev.title ?? "",
      place: ev.location ?? "",
      notes: ev.notes ?? "",
      colour: Self.beonuxColour(for: ev.calendar.cgColor),
      allDay: ev.isAllDay,
      fromDay: fromCivil.rawValue,
      fromMinute: fromMinute,
      toDay: toCivil.rawValue,
      toMinute: toMinute,
      repeatChoice: ev.hasRecurrenceRules ? 7 : 0,
      repeatEndDay: nil,
      repeating: ev.hasRecurrenceRules,
      isReadOnly: !ev.calendar.allowsContentModifications
    )
  }

  /// Saves edits made in the inline editor back to EventKit (iCloud / system calendar).
  public func saveEditableEvent(_ draft: EditableEvent, allOccurrences: Bool) -> CivilDay? {
    guard hasCalendarAccess,
      let originalId = draft.originalId,
      let ev = locateEvent(identifier: originalId, occurrenceDay: draft.occurrenceDay)
    else {
      return nil
    }
    let cal = Calendar.current
    let fromParts = CivilDay(rawValue: draft.fromDay).parts
    let toParts = CivilDay(rawValue: draft.toDay).parts
    var startComps = DateComponents(year: fromParts.year, month: fromParts.month, day: fromParts.day)
    var endComps = DateComponents(year: toParts.year, month: toParts.month, day: toParts.day)
    if !draft.allDay {
      startComps.hour = draft.fromMinute / 60
      startComps.minute = draft.fromMinute % 60
      endComps.hour = draft.toMinute / 60
      endComps.minute = draft.toMinute % 60
    }
    guard let newStart = cal.date(from: startComps),
      let newEnd = cal.date(from: endComps)
    else {
      return nil
    }
    ev.title = draft.title
    ev.location = draft.place.isEmpty ? nil : draft.place
    ev.notes = draft.notes.isEmpty ? nil : draft.notes
    ev.isAllDay = draft.allDay
    ev.startDate = newStart
    ev.endDate = max(newEnd, newStart)
    let span: EKSpan = (ev.hasRecurrenceRules && allOccurrences) ? .futureEvents : .thisEvent
    do {
      try store.save(ev, span: span, commit: true)
      return CivilDay(rawValue: draft.fromDay)
    } catch {
      return nil
    }
  }

  /// Deletes an EventKit (iCloud / system) event.
  public func deleteEvent(identifier: String, occurrenceDay: Int, allOccurrences: Bool) -> Bool {
    guard hasCalendarAccess, let ev = locateEvent(identifier: identifier, occurrenceDay: occurrenceDay) else {
      return false
    }
    let span: EKSpan = (ev.hasRecurrenceRules && allOccurrences) ? .futureEvents : .thisEvent
    do {
      try store.remove(ev, span: span, commit: true)
      return true
    } catch {
      return false
    }
  }

  private func locateEvent(identifier: String, occurrenceDay: Int) -> EKEvent? {
    let rawId = identifier.hasPrefix("ek:") ? String(identifier.dropFirst(3)) : identifier
    let parts = CivilDay(rawValue: occurrenceDay).parts
    let cal = Calendar.current
    if let start = cal.date(from: DateComponents(year: parts.year, month: parts.month, day: parts.day)),
      let end = cal.date(byAdding: .day, value: 1, to: start)
    {
      let predicate = store.predicateForEvents(withStart: start, end: end, calendars: nil)
      if let match = store.events(matching: predicate).first(where: { $0.eventIdentifier == rawId }) {
        return match
      }
    }
    return store.event(withIdentifier: rawId)
  }

  /// Extracts a video-conferencing URL (Zoom, Google Meet, Teams, Webex, FaceTime, Jitsi) from text.
  public static func detectMeetingLink(in text: String) -> (provider: String, url: String)? {
    let trimSet = CharacterSet(charactersIn: "()[]<>,;.\"'")
    for raw in text.split(whereSeparator: \.isWhitespace) {
      let token = String(raw).trimmingCharacters(in: trimSet)
      let lower = token.lowercased()
      guard lower.hasPrefix("https://") || lower.hasPrefix("http://"),
        let host = URL(string: token)?.host?.lowercased()
      else {
        continue
      }
      if host == "zoom.us" || host.hasSuffix(".zoom.us") { return ("Zoom", token) }
      if host == "meet.google.com" { return ("Google Meet", token) }
      if host == "teams.microsoft.com" || host == "teams.live.com" { return ("Microsoft Teams", token) }
      if host == "webex.com" || host.hasSuffix(".webex.com") { return ("Webex", token) }
      if host == "facetime.apple.com" { return ("FaceTime", token) }
      if host == "meet.jit.si" { return ("Jitsi", token) }
    }
    return nil
  }
}
