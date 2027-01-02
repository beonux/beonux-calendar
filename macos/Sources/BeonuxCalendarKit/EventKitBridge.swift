// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

import EventKit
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
    do {
      return try await store.requestFullAccessToEvents()
    } catch {
      return false
    }
  }

  /// Requests full macOS EventKit Reminders access.
  public func requestRemindersAccess() async -> Bool {
    if hasRemindersAccess { return true }
    do {
      return try await store.requestFullAccessToReminders()
    } catch {
      return false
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

  /// Fetches system EventKit events touching `day` and maps them into `EventOccurrence`.
  public func events(on day: CivilDay) -> [EventOccurrence] {
    guard hasCalendarAccess else { return [] }
    let parts = day.parts
    let cal = Calendar.current
    guard let start = cal.date(from: DateComponents(year: parts.year, month: parts.month, day: parts.day)),
      let end = cal.date(byAdding: .day, value: 1, to: start)
    else {
      return []
    }
    let predicate = store.predicateForEvents(withStart: start, end: end, calendars: nil)
    return store.events(matching: predicate).map { ev in
      let fromComps = cal.dateComponents([.year, .month, .day, .hour, .minute], from: ev.startDate)
      let toComps = cal.dateComponents([.hour, .minute], from: ev.endDate)
      let fromMin = ev.isAllDay ? nil : ((fromComps.hour ?? 0) * 60 + (fromComps.minute ?? 0))
      let toMin = ev.isAllDay ? nil : ((toComps.hour ?? 0) * 60 + (toComps.minute ?? 0))
      let link = Self.detectMeetingLink(
        in: [ev.url?.absoluteString ?? "", ev.location ?? "", ev.notes ?? ""].joined(separator: " ")
      )
      return EventOccurrence(
        id: "ek:\(ev.eventIdentifier ?? UUID().uuidString)",
        title: ev.title ?? "",
        place: ev.location ?? ev.calendar.title,
        colour: "blue",
        allDay: ev.isAllDay,
        occurrenceDay: day.rawValue,
        year: fromComps.year ?? parts.year,
        month: fromComps.month ?? parts.month,
        date: fromComps.day ?? parts.day,
        fromMinute: fromMin,
        toMinute: toMin,
        startsOnDay: true,
        endsOnDay: true,
        meetingUrl: link?.url,
        meetingProvider: link?.provider,
        sourceName: ev.calendar.title
      )
    }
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
