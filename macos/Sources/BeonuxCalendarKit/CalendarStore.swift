// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

import AppKit
import Foundation
import Observation
import UniformTypeIdentifiers

/// Action button attached to the bottom status banner.
public struct BannerAction: Equatable, Sendable {
  /// Visible button label.
  public let label: String
  /// Action kind executed when pressed.
  public let kind: Kind

  /// Supported banner actions.
  public enum Kind: Equatable, Sendable {
    case undo
    case acceptImport
    case openCalendarSettings
    case openRemindersSettings
    case openNotificationSettings
  }
}

/// Active calendar granularity view mode.
public enum CalendarViewMode: String, CaseIterable, Equatable, Sendable {
  case day
  case week
  case month
  case year

  /// English label key passed to `Words.say`.
  public var titleKey: String {
    switch self {
    case .day: "Day"
    case .week: "Week"
    case .month: "Month"
    case .year: "Year"
    }
  }
}

/// Main window state and command coordinator backed by `beonux-calendar-engine`.
@MainActor
@Observable
public final class CalendarStore {
  /// Currently selected day.
  public var chosenDay: CivilDay
  /// Today's local date.
  public var today: CivilDay
  /// Current local minute since midnight (`0...1439`).
  public var nowMinute: Int
  /// Active view mode (`day`, `week`, `month`, `year`).
  public var viewMode: CalendarViewMode = .month
  /// Current window width in points (drives multi-tier responsive layout).
  public var windowWidth: CGFloat = BeonuxLayout.defaultWidth
  /// Current window height in points (drives proportional vertical stacking).
  public var windowHeight: CGFloat = BeonuxLayout.defaultHeight
  /// True when window width is below the side-by-side split breakpoint (`680pt`).
  public var isNarrow = false
  /// True when the search field is shown.
  public var isSearching = false
  /// Current search query text (debounced so typing never blocks the UI).
  public var searchQuery = "" {
    didSet { scheduleDebouncedSearch() }
  }
  /// Latest snapshot from the Rust core engine.
  public var snapshot: CalendarSnapshot?
  /// Event currently open in the inline editor, if any.
  public var editingEvent: EditableEvent?
  /// Duration in minutes preserved when moving the start time in the editor.
  public var editingDurationMinutes: Int = 60
  /// Editable start time text in the inline editor.
  public var fromTimeText = ""
  /// Editable end time text in the inline editor.
  public var toTimeText = ""
  /// True when the start time field currently holds unparseable text.
  public var fromTimeInvalid = false
  /// True when the end time field currently holds unparseable text.
  public var toTimeInvalid = false
  /// True once week view has performed its initial scroll to 07:00.
  public var hasScrolledWeekToSeven = false
  /// True when the Beonux `b` app menu popover is presented.
  public var showAppMenu = false
  /// Status banner text at the bottom of the window.
  public var bannerText: String?
  /// Optional action button beside `bannerText`.
  public var bannerAction: BannerAction?
  /// External `.ics` file waiting for user confirmation before import.
  public var pendingImportURL: URL?
  /// Secondary time zone identifier shown beside the Week/Day hour gutter (`""` = Off).
  public var secondaryTimeZoneId = "" {
    didSet { persistPreferences() }
  }
  /// Natural-language quick-entry bar visibility.
  public var showQuickEntry = false
  /// Live natural-language quick-entry text in the main window.
  public var quickEntryText = ""
  /// Live parsed draft from the Rust NLP engine.
  public var quickEntryPreview: NaturalEventDraft?
  /// Reusable saved event templates.
  public var templates: [EventTemplate] = []
  /// Opt-in iCloud / macOS EventKit calendar sync enabled.
  public var syncICloudCalendars = false {
    didSet { persistPreferences() }
  }
  /// Opt-in Apple Reminders sync enabled.
  public var syncAppleReminders = false {
    didSet { persistPreferences() }
  }
  /// Opt-in macOS Notification Center pre-meeting alerts (2 minutes before timed events).
  public var meetingAlertsEnabled = false {
    didSet { persistPreferences() }
  }
  /// Default destination calendar for new events (`""` = This Computer / Local `.ics`, or `EKCalendar` id).
  public var defaultCreateCalendarId = "" {
    didSet { persistPreferences() }
  }
  /// Writable iCloud / macOS calendars available when `syncICloudCalendars` is enabled.
  public var writableSystemCalendars: [SystemCalendarInfo] = []
  /// EventKit events keyed by epoch day number for the visible grid range.
  public var systemEventsByDay: [Int: [EventOccurrence]] = [:]
  /// EventKit events loaded for today (for the Menu Bar companion).
  public var systemTodayEvents: [EventOccurrence] = []
  /// Incomplete Apple Reminders for the chosen day (when `syncAppleReminders` is on).
  public var reminders: [ReminderItem] = []

  private var engine: EngineClient?
  private let eventKit = EventKitBridge()
  private let notifications = NotificationBridge()
  private var watcher: FileWatcher?
  private var clockTask: Task<Void, Never>?
  private var searchDebounceTask: Task<Void, Never>?
  private var quickEntryTask: Task<Void, Never>?
  private let persistsUserDefaults: Bool

  /// Default calendar file location on macOS (App Sandbox container-aware).
  ///
  /// When running inside the macOS App Sandbox (`APP_SANDBOX_CONTAINER_ID` is set),
  /// inherited shell variables such as `XDG_DATA_HOME` often point outside the container
  /// and cannot be written, so the app always uses its sandboxed Application Support folder.
  public static func defaultCalendarURL(
    environment: [String: String] = ProcessInfo.processInfo.environment,
    applicationSupportDirectory: URL? = nil
  ) -> URL {
    let sandboxed = !(environment["APP_SANDBOX_CONTAINER_ID"] ?? "").isEmpty
    if !sandboxed {
      if let explicit = environment["BEONUX_CALENDAR_FILE"], !explicit.isEmpty {
        return URL(fileURLWithPath: explicit)
      }
      if let xdg = environment["XDG_DATA_HOME"], !xdg.isEmpty {
        return URL(fileURLWithPath: xdg).appendingPathComponent("beonux-calendar/calendar.ics")
      }
    }
    let support = applicationSupportDirectory
      ?? FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask).first
      ?? FileManager.default.homeDirectoryForCurrentUser.appendingPathComponent("Library/Application Support")
    return support.appendingPathComponent("beonux-calendar/calendar.ics")
  }

  /// Creates the store, connects to the engine, and starts the live clock and file watcher.
  public init(engineURL: URL? = nil, calendarFile: URL? = nil) {
    let local = CivilDay.localNow()
    self.today = local.day
    self.chosenDay = local.day
    self.nowMinute = local.minute
    self.persistsUserDefaults = (calendarFile == nil)

    if self.persistsUserDefaults {
      let defaults = UserDefaults.standard
      self.secondaryTimeZoneId = defaults.string(forKey: "beonux.calendar.secondaryTimeZoneId") ?? ""
      self.defaultCreateCalendarId = defaults.string(forKey: "beonux.calendar.defaultCreateCalendarId") ?? ""
      self.meetingAlertsEnabled = defaults.bool(forKey: "beonux.calendar.meetingAlertsEnabled")
      if defaults.bool(forKey: "beonux.calendar.syncICloudCalendars"), eventKit.hasCalendarAccess {
        self.syncICloudCalendars = true
      }
      if defaults.bool(forKey: "beonux.calendar.syncAppleReminders"), eventKit.hasRemindersAccess {
        self.syncAppleReminders = true
      }
    }

    let targetFile = calendarFile ?? Self.defaultCalendarURL()
    do {
      self.engine = try EngineClient(engineURL: engineURL, calendarFile: targetFile)
    } catch {
      self.bannerText = error.localizedDescription
    }

    self.watcher = FileWatcher(directory: targetFile.deletingLastPathComponent()) { [weak self] in
      Task { @MainActor in
        self?.reloadExternalChanges()
      }
    }

    if let saved = self.engine?.loadViewState() {
      let pieces = saved.split(separator: "|")
      if pieces.count == 2,
        let mode = CalendarViewMode(rawValue: String(pieces[0])),
        let dayNumber = Int(pieces[1])
      {
        self.viewMode = mode
        self.chosenDay = CivilDay(rawValue: dayNumber)
      }
    }

    self.eventKit.onExternalChange = { [weak self] in
      self?.refreshSystemSources()
    }
    self.templates = (try? self.engine?.listTemplates()) ?? []

    refresh()
    startMinuteClock()
  }

  /// Number of columns displayed in the timeline view (`1` for day, `3` for narrow/compact week, `7` for wide week).
  public var visibleWeekDays: Int {
    switch viewMode {
    case .day: return 1
    case .week, .month, .year:
      let side = isNarrow ? 0 : BeonuxLayout.sidePanelWidth(for: windowWidth) + BeonuxLayout.paneGap
      let gridWidth = windowWidth - 2 * BeonuxLayout.outerMargin - side
      let extraAxis: CGFloat = secondaryTimeZoneId.isEmpty ? 0 : 55
      return (gridWidth - extraAxis) < 520 ? 3 : 7
    }
  }

  /// Heading shown in the top bar for the active view mode.
  public var headerTitle: String {
    switch viewMode {
    case .day: Words.longDate(chosenDay, today: today)
    case .week, .month: Words.monthTitle(chosenDay)
    case .year: "\(chosenDay.parts.year)"
    }
  }

  /// True when an undoable change exists.
  public var canUndo: Bool {
    snapshot?.canUndo ?? false
  }

  /// True when a redoable change exists.
  public var canRedo: Bool {
    snapshot?.canRedo ?? false
  }

  /// Side-panel events merged with opt-in iCloud events for the chosen day.
  public var visibleSideEvents: [EventOccurrence] {
    let local = snapshot?.side ?? []
    let searching = isSearching && !searchQuery.trimmingCharacters(in: .whitespaces).isEmpty
    let iCloudForDay = syncICloudCalendars ? (systemEventsByDay[chosenDay.rawValue] ?? []) : []
    let combined = searching ? local : (local + iCloudForDay)
    return combined.sorted { lhs, rhs in
      if lhs.allDay != rhs.allDay { return lhs.allDay }
      return (lhs.fromMinute ?? -1) < (rhs.fromMinute ?? -1)
    }
  }

  /// 42 month cells with opt-in iCloud events merged seamlessly into every cell.
  public var visibleMonthCells: [DayCell] {
    let base = snapshot?.month ?? []
    guard syncICloudCalendars, !systemEventsByDay.isEmpty else { return base }
    return base.map { cell in
      guard let extra = systemEventsByDay[cell.day], !extra.isEmpty else { return cell }
      let merged = (cell.events + extra).sorted { lhs, rhs in
        if lhs.allDay != rhs.allDay { return lhs.allDay }
        return (lhs.fromMinute ?? -1) < (rhs.fromMinute ?? -1)
      }
      return DayCell(
        day: cell.day,
        year: cell.year,
        month: cell.month,
        date: cell.date,
        weekday: cell.weekday,
        events: merged
      )
    }
  }

  /// Visible Day/Week columns with opt-in iCloud events merged into whole-day and timed lanes.
  public var visibleWeekColumns: [WeekColumn] {
    let base = snapshot?.week ?? []
    guard syncICloudCalendars, !systemEventsByDay.isEmpty else { return base }
    return base.map { col in
      guard let extra = systemEventsByDay[col.day], !extra.isEmpty else { return col }
      var whole = col.whole
      var timed = col.timed
      for ev in extra {
        if ev.allDay || !ev.startsOnDay || !ev.endsOnDay {
          whole.append(ev)
        } else {
          let from = ev.fromMinute ?? 0
          let to = max(ev.toMinute ?? (from + 30), from + 30)
          timed.append(
            TimedBlock(
              id: ev.id,
              title: ev.title,
              place: ev.place,
              colour: ev.colour,
              occurrenceDay: ev.occurrenceDay,
              fromMinute: from,
              toMinute: min(to, 1_440),
              lane: 0,
              lanes: 1,
              meetingUrl: ev.meetingUrl,
              meetingProvider: ev.meetingProvider
            )
          )
        }
      }
      let laidOut = Self.assignLanes(timed)
      return WeekColumn(
        day: col.day,
        year: col.year,
        month: col.month,
        date: col.date,
        weekday: col.weekday,
        whole: whole,
        timed: laidOut
      )
    }
  }

  /// Busy day numbers in the selected year (local + opt-in iCloud).
  public var visibleYearBusy: Set<Int> {
    var busy = Set(snapshot?.yearBusy ?? [])
    if syncICloudCalendars {
      for (day, list) in systemEventsByDay where !list.isEmpty {
        busy.insert(day)
      }
    }
    return busy
  }

  /// Today's full agenda (local + opt-in iCloud) used by the Menu Bar companion and pre-meeting alerts.
  public var todayAgenda: [EventOccurrence] {
    let local = snapshot?.todayEvents ?? []
    let combined = local + (syncICloudCalendars ? systemTodayEvents : [])
    return combined.sorted { lhs, rhs in
      if lhs.allDay != rhs.allDay { return lhs.allDay }
      return (lhs.fromMinute ?? -1) < (rhs.fromMinute ?? -1)
    }
  }

  /// Next timed event starting soon today (within remaining day or started within the last 5 minutes).
  public var nextUpcomingEvent: EventOccurrence? {
    todayAgenda.first { ev in
      guard !ev.allDay, let start = ev.fromMinute else { return false }
      return start >= nowMinute - 5
    }
  }

  /// Short status text shown next to the Menu Bar icon.
  public var menuBarLabel: String {
    guard let next = nextUpcomingEvent, let start = next.fromMinute else {
      return ""
    }
    let delta = start - nowMinute
    if delta <= 60 && delta >= -5 {
      let shortTitle = Words.displayTitle(next.title)
      let clipped = shortTitle.count > 18 ? "\(shortTitle.prefix(17))…" : shortTitle
      return "\(Words.clock(start)) \(clipped)"
    }
    return ""
  }

  /// Refreshes the snapshot from `beonux-calendar-engine`.
  public func refresh() {
    guard let engine else { return }
    let activeQuery = isSearching ? searchQuery : ""
    do {
      let loaded = try engine.snapshot(
        chosen: chosenDay,
        today: today,
        firstWeekday: Words.firstWeekday(),
        weekDays: visibleWeekDays,
        mode: viewMode.rawValue,
        query: activeQuery
      )
      snapshot = loaded
      if loaded.damaged {
        showBanner(
          Words.say("Your calendar file could not be read. It is kept as calendar-damaged.ics, and a new one begins."),
          action: nil
        )
      }
      refreshSystemSources()
      rescheduleMeetingAlerts()
    } catch {
      showBanner(
        Words.say("Your change could not be saved. Your other events are safe. Try again."),
        action: nil
      )
    }
  }

  /// Updates responsive layout dimensions across 1/4, 1/3, 1/2, and 1/1 window ratios.
  public func updateSize(_ size: CGSize) {
    let previousWeekDays = visibleWeekDays
    windowWidth = size.width
    windowHeight = size.height
    isNarrow = size.width < BeonuxLayout.splitPaneLimit
    if visibleWeekDays != previousWeekDays {
      refresh()
    }
  }

  /// Updates responsive layout width state.
  public func updateWidth(_ width: CGFloat) {
    updateSize(CGSize(width: width, height: windowHeight))
  }

  /// Selects a day and closes any open editor.
  public func chooseDay(_ day: CivilDay) {
    chosenDay = day
    editingEvent = nil
    engine?.setHumanLock(identifier: nil)
    persistViewState()
    refresh()
  }

  /// Navigates to today.
  public func goToToday() {
    let local = CivilDay.localNow()
    today = local.day
    nowMinute = local.minute
    chooseDay(local.day)
  }

  /// Moves forward or backward by `pages` in the active view mode.
  public func turnPage(_ pages: Int) {
    switch viewMode {
    case .day:
      chooseDay(chosenDay.addingDays(pages))
    case .week:
      chooseDay(chosenDay.addingDays(pages * visibleWeekDays))
    case .month:
      chooseDay(chosenDay.addingMonthsClamped(pages))
    case .year:
      chooseDay(chosenDay.addingMonthsClamped(pages * 12))
    }
  }

  /// Switches between Day, Week, Month, and Year views.
  public func selectViewMode(_ mode: CalendarViewMode) {
    viewMode = mode
    persistViewState()
    refresh()
  }

  /// Routes `beonux-calendar://<route>` and `beonux://calendar/<route>` deep links.
  public func openDeepLink(_ url: URL) {
    let scheme = url.scheme?.lowercased() ?? ""
    guard scheme == "beonux-calendar" || scheme == "beonux" else { return }
    var route = url.host()?.lowercased() ?? ""
    var segments = Array(url.pathComponents.dropFirst())
    if scheme == "beonux" {
      guard route == "calendar" else { return }
      route = segments.first?.lowercased() ?? ""
      segments = Array(segments.dropFirst())
    }
    let segment = segments.first ?? ""
    switch route {
    case "day":
      if let day = parseIsoDay(segment) { chosenDay = day }
      selectViewMode(.day)
    case "week":
      if let day = parseIsoDay(segment) { chosenDay = day }
      selectViewMode(.week)
    case "month":
      if let day = parseIsoDay(segment) ?? parseIsoYearMonth(segment) { chosenDay = day }
      selectViewMode(.month)
    case "year":
      if let year = Int(segment), let day = CivilDay(year: year, month: 1, day: 1) {
        chosenDay = day
      }
      selectViewMode(.year)
    case "event":
      if !segment.isEmpty {
        openEvent(identifier: segment, occurrenceDay: chosenDay.rawValue)
      }
    case "new":
      beginNewEvent()
    default:
      break
    }
  }

  /// Toggles the inline search bar.
  public func toggleSearch() {
    isSearching.toggle()
    searchQuery = ""
    editingEvent = nil
    refresh()
  }

  /// Begins writing a new event on `day` at a sensible upcoming hour (or at `minute` if supplied).
  public func beginNewEvent(on day: CivilDay? = nil, minute: Int? = nil) {
    let targetDay = day ?? chosenDay
    let startMinute = minute ?? sensibleHourMinute()
    chosenDay = targetDay
    let targetCal = syncICloudCalendars && writableSystemCalendars.contains(where: { $0.id == defaultCreateCalendarId })
      ? defaultCreateCalendarId
      : ""
    editingEvent = EditableEvent(startingAt: targetDay, minute: startMinute, targetCalendarId: targetCal)
    editingDurationMinutes = 60
    refresh()
  }

  /// Opens an existing event occurrence (local or iCloud/EventKit) in the inline editor.
  public func openEvent(identifier: String, occurrenceDay: Int) {
    chosenDay = CivilDay(rawValue: occurrenceDay)
    if identifier.hasPrefix("ek:") {
      if let loaded = eventKit.fetchEditableEvent(identifier: identifier, occurrenceDay: occurrenceDay) {
        editingEvent = loaded
        let span = (loaded.toDay * 1_440 + loaded.toMinute) - (loaded.fromDay * 1_440 + loaded.fromMinute)
        editingDurationMinutes = max(span, 0)
        refresh()
      } else {
        showBanner(Words.say("This iCloud event could not be opened."), action: nil)
      }
      return
    }
    guard let engine else { return }
    do {
      let loaded = try engine.fetchEvent(identifier: identifier, occurrenceDay: occurrenceDay)
      editingEvent = loaded
      engine.setHumanLock(identifier: loaded.id)
      let span = (loaded.toDay * 1_440 + loaded.toMinute) - (loaded.fromDay * 1_440 + loaded.fromMinute)
      editingDurationMinutes = max(span, 0)
      refresh()
    } catch {
      showBanner(error.localizedDescription, action: nil)
    }
  }

  /// Saves the open editor (for all occurrences or only the opened one).
  public func saveOpenEvent(allOccurrences: Bool) {
    guard var draft = editingEvent else { return }
    if !draft.allDay {
      if let typedFrom = Words.parseMinute(fromTimeText) {
        draft.fromMinute = typedFrom
      }
      if let typedTo = Words.parseMinute(toTimeText) {
        draft.toMinute = typedTo
      }
      let startTotal = draft.fromDay * 1_440 + draft.fromMinute
      let endTotal = draft.toDay * 1_440 + draft.toMinute
      if endTotal < startTotal {
        draft.toDay = draft.fromDay
        draft.toMinute = draft.fromMinute
      }
    }
    if draft.originalId?.hasPrefix("ek:") == true {
      if let focus = eventKit.saveEditableEvent(draft, allOccurrences: allOccurrences) {
        editingEvent = nil
        chosenDay = focus
        persistViewState()
        refresh()
        showBanner(Words.say("Saved."), action: nil)
      } else {
        showBanner(
          Words.say("Your change could not be saved. Your other events are safe. Try again."),
          action: nil
        )
      }
      return
    }
    if draft.originalId == nil, !draft.targetCalendarId.isEmpty {
      if let focus = eventKit.createEvent(from: draft, calendarId: draft.targetCalendarId) {
        editingEvent = nil
        chosenDay = focus
        persistViewState()
        refresh()
        showBanner(Words.say("Saved."), action: nil)
      } else {
        showBanner(
          Words.say("Your change could not be saved. Your other events are safe. Try again."),
          action: nil
        )
      }
      return
    }
    guard let engine else {
      showBanner(
        Words.say("Your change could not be saved. Your other events are safe. Try again."),
        action: nil
      )
      return
    }
    let local = CivilDay.localNow()
    do {
      let focus = try engine.saveEvent(
        draft,
        allOccurrences: allOccurrences,
        nowDay: local.day,
        nowMinute: local.minute
      )
      editingEvent = nil
      engine.setHumanLock(identifier: nil)
      chosenDay = focus
      persistViewState()
      refresh()
      showBanner(Words.say("Saved."), action: BannerAction(label: Words.say("Undo"), kind: .undo))
    } catch {
      showBanner(
        Words.say("Your change could not be saved. Your other events are safe. Try again."),
        action: nil
      )
    }
  }

  /// Handles keyboard Return / Cmd+S inside the editor.
  public func submitEditor() {
    guard let draft = editingEvent else { return }
    if draft.originalId != nil && draft.repeating {
      showBanner(
        Words.say("Choose whether this is for all of them, or only for this one."),
        action: nil
      )
    } else {
      saveOpenEvent(allOccurrences: true)
    }
  }

  /// Deletes the open event (all occurrences or only the opened one).
  public func deleteOpenEvent(allOccurrences: Bool) {
    guard let draft = editingEvent, let originalId = draft.originalId else { return }
    if originalId.hasPrefix("ek:") {
      if eventKit.deleteEvent(identifier: originalId, occurrenceDay: draft.occurrenceDay, allOccurrences: allOccurrences) {
        editingEvent = nil
        chosenDay = CivilDay(rawValue: draft.occurrenceDay)
        refresh()
        showBanner(Words.say("Deleted."), action: nil)
      } else {
        showBanner(
          Words.say("Your change could not be saved. Your other events are safe. Try again."),
          action: nil
        )
      }
      return
    }
    guard let engine else { return }
    let local = CivilDay.localNow()
    do {
      try engine.deleteEvent(
        identifier: originalId,
        occurrenceDay: draft.occurrenceDay,
        allOccurrences: allOccurrences,
        nowDay: local.day,
        nowMinute: local.minute
      )
      editingEvent = nil
      chosenDay = CivilDay(rawValue: draft.occurrenceDay)
      refresh()
      showBanner(Words.say("Deleted."), action: BannerAction(label: Words.say("Undo"), kind: .undo))
    } catch {
      showBanner(
        Words.say("Your change could not be saved. Your other events are safe. Try again."),
        action: nil
      )
    }
  }

  /// Takes back the last change.
  public func performUndo() {
    guard let engine, canUndo else { return }
    let local = CivilDay.localNow()
    do {
      if try engine.undo(nowDay: local.day, nowMinute: local.minute) {
        editingEvent = nil
        refresh()
        showBanner(Words.say("Taken back."), action: nil)
      }
    } catch {
      showBanner(
        Words.say("Your change could not be saved. Your other events are safe. Try again."),
        action: nil
      )
    }
  }

  /// Re-applies the last undone change.
  public func performRedo() {
    guard let engine, canRedo else { return }
    let local = CivilDay.localNow()
    do {
      if try engine.redo(nowDay: local.day, nowMinute: local.minute) {
        editingEvent = nil
        engine.setHumanLock(identifier: nil)
        refresh()
        showBanner(Words.say("Restored."), action: nil)
      }
    } catch {
      showBanner(
        Words.say("Your change could not be saved. Your other events are safe. Try again."),
        action: nil
      )
    }
  }

  /// Runs a zero-side-effect `dry_run` preview on the open draft to detect overlapping conflicts.
  public func previewOpenEventConflicts() -> [ConflictItem] {
    guard let engine, let draft = editingEvent else { return [] }
    return (try? engine.previewSave(draft, allOccurrences: true)) ?? []
  }

  /// Updates the live natural-language quick-entry preview asynchronously off the main actor.
  public func updateQuickEntryPreview(_ text: String) {
    quickEntryTask?.cancel()
    let trimmed = text.trimmingCharacters(in: .whitespacesAndNewlines)
    guard !trimmed.isEmpty, let engine else {
      quickEntryPreview = nil
      return
    }
    let day = chosenDay
    let minute = nowMinute
    quickEntryTask = Task { [weak self] in
      let parsed = await Task.detached(priority: .userInitiated) {
        try? engine.parseNatural(trimmed, nowDay: day, nowMinute: minute)
      }.value
      guard !Task.isCancelled else { return }
      self?.quickEntryPreview = parsed
    }
  }

  /// Parses `text` (or `quickEntryText`) and saves the resulting event immediately.
  public func commitQuickEntry(text overrideText: String? = nil) {
    let sourceText = overrideText ?? quickEntryText
    let trimmed = sourceText.trimmingCharacters(in: .whitespacesAndNewlines)
    guard !trimmed.isEmpty, let engine else { return }
    let parsed = (try? engine.parseNatural(trimmed, nowDay: chosenDay, nowMinute: nowMinute))
    guard let parsed else { return }
    var draft = EditableEvent(
      startingAt: CivilDay(rawValue: parsed.fromDay),
      minute: parsed.fromMinute
    )
    draft.title = parsed.title.isEmpty ? trimmed : parsed.title
    draft.place = parsed.place
    draft.colour = parsed.colour
    draft.allDay = parsed.allDay
    draft.toDay = parsed.toDay
    draft.toMinute = parsed.toMinute
    if syncICloudCalendars,
      !defaultCreateCalendarId.isEmpty,
      writableSystemCalendars.contains(where: { $0.id == defaultCreateCalendarId }),
      let focus = eventKit.createEvent(from: draft, calendarId: defaultCreateCalendarId)
    {
      if overrideText == nil {
        quickEntryText = ""
        quickEntryPreview = nil
        showQuickEntry = false
      }
      chosenDay = focus
      refresh()
      showBanner(Words.say("Saved."), action: nil)
      return
    }
    let local = CivilDay.localNow()
    do {
      let focus = try engine.saveEvent(
        draft,
        allOccurrences: true,
        nowDay: local.day,
        nowMinute: local.minute
      )
      if overrideText == nil {
        quickEntryText = ""
        quickEntryPreview = nil
        showQuickEntry = false
      }
      chosenDay = focus
      refresh()
      showBanner(Words.say("Saved."), action: BannerAction(label: Words.say("Undo"), kind: .undo))
    } catch {
      showBanner(
        Words.say("Your change could not be saved. Your other events are safe. Try again."),
        action: nil
      )
    }
  }

  /// Duplicates the currently open event as a new unsaved draft (Cmd+D).
  public func duplicateOpenEvent() {
    guard var draft = editingEvent else { return }
    draft.id = UUID().uuidString
    draft.originalId = nil
    draft.repeating = false
    editingEvent = draft
    showBanner(Words.say("Duplicated. Press Done to save the copy."), action: nil)
  }

  /// Saves the currently open editor draft as a reusable template.
  public func saveOpenEventAsTemplate() {
    guard let engine, let draft = editingEvent else { return }
    let name = draft.title.trimmingCharacters(in: .whitespaces).isEmpty
      ? Words.say("New Event")
      : draft.title.trimmingCharacters(in: .whitespaces)
    let span = max(
      (draft.toDay * 1_440 + draft.toMinute) - (draft.fromDay * 1_440 + draft.fromMinute),
      15
    )
    let tpl = EventTemplate(
      name: name,
      title: draft.title,
      place: draft.place,
      notes: draft.notes,
      colour: draft.colour,
      allDay: draft.allDay,
      durationMinutes: min(span, 1_440),
      repeatChoice: draft.repeatChoice
    )
    if let updated = try? engine.saveTemplate(tpl) {
      templates = updated
      showBanner(Words.say("Template saved."), action: nil)
    }
  }

  /// Starts a new event pre-filled from a saved template on `chosenDay`.
  public func beginEventFromTemplate(_ template: EventTemplate) {
    let startMinute = sensibleHourMinute()
    var draft = EditableEvent(startingAt: chosenDay, minute: startMinute)
    draft.title = template.title
    draft.place = template.place
    draft.notes = template.notes
    draft.colour = template.colour
    draft.allDay = template.allDay
    draft.repeatChoice = template.repeatChoice
    let endTotal = chosenDay.rawValue * 1_440 + startMinute + template.durationMinutes
    let endDay = endTotal >= 0 ? endTotal / 1_440 : (endTotal - 1_439) / 1_440
    draft.toDay = endDay
    draft.toMinute = endTotal - endDay * 1_440
    editingEvent = draft
    editingDurationMinutes = template.durationMinutes
    refresh()
  }

  /// Deletes a saved template by identifier.
  public func deleteTemplate(id: String) {
    guard let engine else { return }
    if let updated = try? engine.deleteTemplate(id: id) {
      templates = updated
    }
  }

  /// Opt-in toggle for reading native macOS / iCloud EventKit calendars.
  public func toggleICloudCalendars() {
    if syncICloudCalendars {
      syncICloudCalendars = false
      systemEventsByDay = [:]
      systemTodayEvents = []
      writableSystemCalendars = []
      return
    }
    Task { @MainActor in
      let granted = await eventKit.requestCalendarAccess()
      if granted {
        syncICloudCalendars = true
        refreshSystemSources()
        rescheduleMeetingAlerts()
        showBanner(Words.say("iCloud calendars connected."), action: nil)
      } else {
        showBanner(
          Words.say("Allow Calendar access in System Settings to show iCloud calendars."),
          action: BannerAction(label: Words.say("Open Settings"), kind: .openCalendarSettings)
        )
      }
    }
  }

  /// Opt-in toggle for macOS Notification Center pre-meeting alerts (2 minutes before timed events).
  public func toggleMeetingAlerts() {
    if meetingAlertsEnabled {
      meetingAlertsEnabled = false
      notifications.clearScheduledAlerts()
      return
    }
    Task { @MainActor in
      let granted = await notifications.requestAuthorization()
      if granted {
        meetingAlertsEnabled = true
        rescheduleMeetingAlerts()
        showBanner(Words.say("Meeting alerts enabled."), action: nil)
      } else {
        showBanner(
          Words.say("Allow Notifications in System Settings for meeting alerts."),
          action: BannerAction(label: Words.say("Open Settings"), kind: .openNotificationSettings)
        )
      }
    }
  }

  /// Opt-in toggle for reading and completing Apple Reminders.
  public func toggleAppleReminders() {
    if syncAppleReminders {
      syncAppleReminders = false
      reminders = []
      return
    }
    Task { @MainActor in
      let granted = await eventKit.requestRemindersAccess()
      if granted {
        syncAppleReminders = true
        refreshSystemSources()
        showBanner(Words.say("Apple Reminders connected."), action: nil)
      } else {
        showBanner(
          Words.say("Allow Reminders access in System Settings to show Apple Reminders."),
          action: BannerAction(label: Words.say("Open Settings"), kind: .openRemindersSettings)
        )
      }
    }
  }

  /// Marks an Apple Reminder complete and refreshes the list.
  public func completeReminder(_ item: ReminderItem) {
    if eventKit.completeReminder(identifier: item.id) {
      reminders.removeAll { $0.id == item.id }
      showBanner(Words.say("Reminder completed."), action: nil)
    }
  }

  /// Opens a verified video-conferencing join URL in the user's browser or app.
  public func joinMeeting(urlString: String) {
    guard let url = URL(string: urlString),
      let scheme = url.scheme?.lowercased(),
      scheme == "https" || scheme == "http"
    else {
      return
    }
    NSWorkspace.shared.open(url)
  }

  private func scheduleDebouncedSearch() {
    searchDebounceTask?.cancel()
    if !isSearching {
      refresh()
      return
    }
    searchDebounceTask = Task { [weak self] in
      try? await Task.sleep(for: .milliseconds(120))
      guard !Task.isCancelled else { return }
      self?.refresh()
    }
  }

  private func persistPreferences() {
    guard persistsUserDefaults else { return }
    let defaults = UserDefaults.standard
    defaults.set(syncICloudCalendars, forKey: "beonux.calendar.syncICloudCalendars")
    defaults.set(syncAppleReminders, forKey: "beonux.calendar.syncAppleReminders")
    defaults.set(secondaryTimeZoneId, forKey: "beonux.calendar.secondaryTimeZoneId")
    defaults.set(defaultCreateCalendarId, forKey: "beonux.calendar.defaultCreateCalendarId")
    defaults.set(meetingAlertsEnabled, forKey: "beonux.calendar.meetingAlertsEnabled")
  }

  private func rescheduleMeetingAlerts() {
    if meetingAlertsEnabled {
      notifications.scheduleAlerts(for: todayAgenda, today: today, nowMinute: nowMinute)
    } else {
      notifications.clearScheduledAlerts()
    }
  }

  private func refreshSystemSources() {
    if syncICloudCalendars {
      writableSystemCalendars = eventKit.writableCalendars()
      let range = visibleSystemRange()
      systemEventsByDay = eventKit.events(from: range.first, through: range.last)
      systemTodayEvents = systemEventsByDay[today.rawValue] ?? eventKit.events(on: today)
    }
    if syncAppleReminders {
      let targetDay = chosenDay
      Task { @MainActor in
        self.reminders = await self.eventKit.reminders(on: targetDay)
      }
    }
  }

  private func visibleSystemRange() -> (first: CivilDay, last: CivilDay) {
    switch viewMode {
    case .month:
      if let first = snapshot?.month.first?.civilDay, let last = snapshot?.month.last?.civilDay {
        return (first, last)
      }
      return (chosenDay.addingDays(-21), chosenDay.addingDays(21))
    case .day, .week:
      if let first = snapshot?.week.first?.civilDay, let last = snapshot?.week.last?.civilDay {
        return (first, last)
      }
      return (chosenDay.addingDays(-7), chosenDay.addingDays(7))
    case .year:
      let year = chosenDay.parts.year
      let jan = CivilDay(year: year, month: 1, day: 1) ?? chosenDay
      let dec = CivilDay(year: year, month: 12, day: 31) ?? chosenDay
      return (jan, dec)
    }
  }

  private static func assignLanes(_ blocks: [TimedBlock]) -> [TimedBlock] {
    let sorted = blocks.sorted { lhs, rhs in
      if lhs.fromMinute != rhs.fromMinute { return lhs.fromMinute < rhs.fromMinute }
      return lhs.toMinute > rhs.toMinute
    }
    var laneEnds: [Int] = []
    var assigned: [(TimedBlock, Int)] = []
    for block in sorted {
      if let free = laneEnds.firstIndex(where: { $0 <= block.fromMinute }) {
        laneEnds[free] = block.toMinute
        assigned.append((block, free))
      } else {
        laneEnds.append(block.toMinute)
        assigned.append((block, laneEnds.count - 1))
      }
    }
    let totalLanes = max(laneEnds.count, 1)
    return assigned.map { block, lane in
      TimedBlock(
        id: block.id,
        title: block.title,
        place: block.place,
        colour: block.colour,
        occurrenceDay: block.occurrenceDay,
        fromMinute: block.fromMinute,
        toMinute: block.toMinute,
        lane: lane,
        lanes: totalLanes,
        meetingUrl: block.meetingUrl,
        meetingProvider: block.meetingProvider
      )
    }
  }

  /// Escape closes what lies on top: the editor, the search field, or the status banner.
  public func cancelTopLayer() {
    pendingImportURL = nil
    if editingEvent != nil {
      editingEvent = nil
      engine?.setHumanLock(identifier: nil)
    } else if isSearching {
      toggleSearch()
    }
    dismissBanner()
  }

  /// Dismisses the bottom status banner.
  public func dismissBanner() {
    bannerText = nil
    bannerAction = nil
  }

  /// Executes the active banner action button.
  public func runBannerAction() {
    guard let action = bannerAction else { return }
    switch action.kind {
    case .undo:
      performUndo()
    case .acceptImport:
      acceptPendingImport()
    case .openCalendarSettings:
      if let url = URL(string: "x-apple.systempreferences:com.apple.preference.security?Privacy_Calendars") {
        NSWorkspace.shared.open(url)
      }
    case .openRemindersSettings:
      if let url = URL(string: "x-apple.systempreferences:com.apple.preference.security?Privacy_Reminders") {
        NSWorkspace.shared.open(url)
      }
    case .openNotificationSettings:
      if let url = URL(string: "x-apple.systempreferences:com.apple.Notifications-Settings.extension") {
        NSWorkspace.shared.open(url)
      }
    }
  }

  /// Offers an `.ics` file for import after user confirmation.
  public func offerCalendarFile(_ url: URL) {
    guard let engine else { return }
    do {
      let count = try engine.inspectCalendarFile(at: url)
      if count > 0 {
        pendingImportURL = url
        showBanner(
          Words.fileEventCount(count),
          action: BannerAction(label: Words.say("Add Them"), kind: .acceptImport)
        )
      } else {
        showBanner(Words.say("There is no event in this file."), action: nil)
      }
    } catch {
      showBanner(Words.say("There is no event in this file."), action: nil)
    }
  }

  /// Opens a native macOS open panel to pick an `.ics` file.
  public func promptOpenCalendarFile() {
    let panel = NSOpenPanel()
    panel.allowedContentTypes = [UTType(filenameExtension: "ics") ?? .calendarEvent]
    panel.allowsMultipleSelection = false
    panel.canChooseDirectories = false
    if panel.runModal() == .OK, let url = panel.url {
      offerCalendarFile(url)
    }
  }

  /// Opens a native macOS save panel to export a copy of `calendar.ics`.
  public func promptExportCalendarCopy() {
    guard let engine else { return }
    let panel = NSSavePanel()
    panel.allowedContentTypes = [UTType(filenameExtension: "ics") ?? .calendarEvent]
    panel.nameFieldStringValue = "calendar.ics"
    if panel.runModal() == .OK, let url = panel.url {
      let local = CivilDay.localNow()
      do {
        try engine.exportCalendarFile(at: url, nowDay: local.day, nowMinute: local.minute)
        showBanner(Words.say("The copy is saved."), action: nil)
      } catch {
        showBanner(
          Words.say("Your change could not be saved. Your other events are safe. Try again."),
          action: nil
        )
      }
    }
  }

  private func acceptPendingImport() {
    guard let engine, let url = pendingImportURL else { return }
    pendingImportURL = nil
    let local = CivilDay.localNow()
    do {
      let outcome = try engine.importCalendarFile(
        at: url,
        nowDay: local.day,
        nowMinute: local.minute
      )
      chosenDay = outcome.focusDay
      editingEvent = nil
      refresh()
      showBanner(Words.say("Added."), action: BannerAction(label: Words.say("Undo"), kind: .undo))
    } catch {
      showBanner(
        Words.say("Your change could not be saved. Your other events are safe. Try again."),
        action: nil
      )
    }
  }

  private func reloadExternalChanges() {
    guard let engine else { return }
    if (try? engine.reload()) == true {
      refresh()
    }
  }

  private func persistViewState() {
    engine?.saveViewState("\(viewMode.rawValue)|\(chosenDay.rawValue)")
  }

  private func parseIsoDay(_ text: String) -> CivilDay? {
    let parts = text.split(separator: "-").compactMap { Int($0) }
    guard parts.count == 3 else { return nil }
    return CivilDay(year: parts[0], month: parts[1], day: parts[2])
  }

  private func parseIsoYearMonth(_ text: String) -> CivilDay? {
    let parts = text.split(separator: "-").compactMap { Int($0) }
    guard parts.count == 2 else { return nil }
    return CivilDay(year: parts[0], month: parts[1], day: 1)
  }

  private func sensibleHourMinute() -> Int {
    let nextHour = nowMinute / 60 + 1
    let hour = nextHour < 23 ? nextHour : 9
    return hour * 60
  }

  private func showBanner(_ text: String, action: BannerAction?) {
    bannerText = text
    bannerAction = action
  }

  private func startMinuteClock() {
    clockTask?.cancel()
    clockTask = Task { [weak self] in
      while !Task.isCancelled {
        try? await Task.sleep(for: .seconds(60))
        guard !Task.isCancelled else { return }
        await MainActor.run {
          guard let self else { return }
          let local = CivilDay.localNow()
          self.today = local.day
          self.nowMinute = local.minute
          self.refresh()
        }
      }
    }
  }
}
