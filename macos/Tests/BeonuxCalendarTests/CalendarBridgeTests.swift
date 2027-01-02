// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

import Foundation
import Testing
@testable import BeonuxCalendarKit

@Suite("BeonuxCalendar macOS Kit")
struct CalendarBridgeTests {
  @Test func civilDayRoundTripsEpochAndLeapYears() {
    let epoch = CivilDay(year: 1970, month: 1, day: 1)
    #expect(epoch?.rawValue == 0)
    #expect(epoch?.weekday == 3)

    let leap = CivilDay(year: 2024, month: 2, day: 29)
    #expect(leap != nil)
    #expect(leap?.parts.year == 2024)
    #expect(leap?.parts.month == 2)
    #expect(leap?.parts.day == 29)
    #expect(CivilDay(year: 2025, month: 2, day: 29) == nil)

    let jan31 = CivilDay(year: 2026, month: 1, day: 31)!
    let febEnd = jan31.addingMonthsClamped(1)
    #expect(febEnd == CivilDay(year: 2026, month: 2, day: 28))
  }

  @Test func humanTimesParseAndFormatEveryMinuteOfDay() {
    for minute in 0..<1_440 {
      #expect(Words.parseMinute(Words.clock(minute, twelveHour: false)) == minute)
      #expect(Words.parseMinute(Words.clock(minute, twelveHour: true)) == minute)
    }
    #expect(Words.parseMinute("9") == 540)
    #expect(Words.parseMinute("930") == 570)
    #expect(Words.parseMinute("21h15") == 1_275)
    #expect(Words.parseMinute("9.30 pm") == 1_290)
    #expect(Words.parseMinute("12 am") == 0)
    #expect(Words.parseMinute("12pm") == 720)
    #expect(Words.parseMinute("nonsense") == nil)
    #expect(Words.parseMinute("24:00") == nil)
    #expect(Words.parseMinute("13 pm") == nil)
  }

  @Test func frenchTranslationsCoverAllCoreCalendarLabels() {
    let requiredKeys = [
      "Calendar", "New Event", "Undo", "Open a Calendar File", "Save a Copy",
      "Day", "Month", "Week", "Year", "Today", "Back", "Forward", "Search", "All day",
      "Repeat", "Never", "Every day", "Every week", "Every two weeks",
      "Every month on this date", "Every month on this weekday", "Every year",
      "Done", "Cancel", "Delete Event", "Delete All", "Change All",
      "Change Only This One", "Delete Only This One", "About Calendar", "Quit Calendar",
    ]
    for key in requiredKeys {
      let translated = Words.say(key, french: true)
      #expect(!translated.isEmpty)
      #expect(Words.frenchTable[key] != nil, "Missing French translation for \(key)")
    }
    #expect(Words.fileEventCount(3, french: false) == "This file has 3 events.")
    #expect(Words.fileEventCount(3, french: true).contains("3"))
    #expect(Words.moreCount(2, french: true) == "2 de plus")
  }

  @Test func timeZoneResolverConvertsUtcToParis() {
    let summerDay = CivilDay(year: 2026, month: 7, day: 1)!
    let key = "UTC|\(summerDay.rawValue)|720"
    let paris = TimeZone(identifier: "Europe/Paris")!
    let resolved = TimeZoneResolver.resolveKeys([key], localZone: paris)
    #expect(resolved == "\(key)=\(summerDay.rawValue):840")
  }

  @Test func beonuxThemesMatchDuskAndPorcelainPalettes() {
    #expect(BeonuxTheme.forScheme(.dark) == .dusk)
    #expect(BeonuxTheme.forScheme(.light) == .porcelain)
    #expect(BeonuxTheme.dusk != BeonuxTheme.porcelain)
  }

  @Test func engineClientSavesSearchesUndoesAndImportsInIsolatedHome() throws {
    let folder = FileManager.default.temporaryDirectory
      .appendingPathComponent("beonux-macos-test-\(UUID().uuidString)")
    try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
    defer { try? FileManager.default.removeItem(at: folder) }

    let calendarFile = folder.appendingPathComponent("calendar.ics")
    let client = try EngineClient(calendarFile: calendarFile)
    let today = CivilDay(year: 2026, month: 12, day: 30)!

    var draft = EditableEvent(startingAt: today, minute: 540)
    draft.title = "Dentist"
    draft.place = "High Street"
    draft.colour = "green"

    let focus = try client.saveEvent(draft, allOccurrences: true, nowDay: today, nowMinute: 500)
    #expect(focus == today)

    let snapshot = try client.snapshot(
      chosen: today,
      today: today,
      firstWeekday: 0,
      weekDays: 7,
      query: "dent"
    )
    #expect(snapshot.canUndo == true)
    #expect(snapshot.month.count == 42)
    #expect(snapshot.week.count == 7)
    #expect(snapshot.side.count == 1)
    #expect(snapshot.side[0].title == "Dentist")
    #expect(snapshot.side[0].colour == "green")

    let undone = try client.undo(nowDay: today, nowMinute: 505)
    #expect(undone == true)

    let afterUndo = try client.snapshot(
      chosen: today,
      today: today,
      firstWeekday: 0,
      weekDays: 3,
      query: ""
    )
    #expect(afterUndo.week.count == 3)
    #expect(afterUndo.side.isEmpty)

    let sampleICS = folder.appendingPathComponent("sample.ics")
    try """
    BEGIN:VCALENDAR\r
    VERSION:2.0\r
    BEGIN:VEVENT\r
    UID:mac-import-1\r
    SUMMARY:Concert\r
    DTSTART;VALUE=DATE:20270105\r
    END:VEVENT\r
    END:VCALENDAR\r
    """.write(to: sampleICS, atomically: true, encoding: .utf8)

    let count = try client.inspectCalendarFile(at: sampleICS)
    #expect(count == 1)

    let imported = try client.importCalendarFile(at: sampleICS, nowDay: today, nowMinute: 510)
    #expect(imported.count == 1)
    #expect(imported.focusDay == CivilDay(year: 2027, month: 1, day: 5))

    let exported = folder.appendingPathComponent("copy.ics")
    try client.exportCalendarFile(at: exported, nowDay: today, nowMinute: 515)
    let exportedText = try String(contentsOf: exported, encoding: .utf8)
    #expect(exportedText.contains("SUMMARY:Concert"))
  }

  @Test @MainActor func calendarStoreHandlesResponsiveLayoutRepeatingEventsAndUndo() throws {
    let folder = FileManager.default.temporaryDirectory
      .appendingPathComponent("beonux-store-test-\(UUID().uuidString)")
    try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
    defer { try? FileManager.default.removeItem(at: folder) }

    let calendarFile = folder.appendingPathComponent("calendar.ics")
    let store = CalendarStore(calendarFile: calendarFile)
    let startDay = CivilDay(year: 2026, month: 12, day: 15)!
    store.chooseDay(startDay)

    // Switch across all four views: Day (1 col), Week (3 narrow / 7 wide), Month, Year.
    store.selectViewMode(.day)
    #expect(store.visibleWeekDays == 1)
    #expect(store.snapshot?.week.count == 1)
    store.turnPage(1)
    #expect(store.chosenDay == startDay.addingDays(1))
    store.chooseDay(startDay)

    store.selectViewMode(.week)
    store.updateWidth(500)
    #expect(store.isNarrow == true)
    #expect(store.visibleWeekDays == 3)
    #expect(store.snapshot?.week.count == 3)

    store.updateWidth(987)
    #expect(store.isNarrow == false)
    #expect(store.visibleWeekDays == 7)
    #expect(store.snapshot?.week.count == 7)

    store.selectViewMode(.year)
    #expect(store.headerTitle == "2026")
    store.turnPage(1)
    #expect(store.headerTitle == "2027")
    store.chooseDay(startDay)
    store.selectViewMode(.month)

    // Create a daily repeating event using typed times without pressing Return.
    store.beginNewEvent(on: startDay, minute: 540)
    store.editingEvent?.title = "Morning Run"
    store.editingEvent?.repeatChoice = 1
    store.fromTimeText = "7:30"
    store.toTimeText = "8:15"
    store.saveOpenEvent(allOccurrences: true)

    #expect(store.editingEvent == nil)
    #expect(store.canUndo == true)
    #expect(store.snapshot?.side.count == 1)
    #expect(store.snapshot?.side[0].fromMinute == 450)
    #expect(store.snapshot?.side[0].toMinute == 495)

    // Opening the next day's occurrence and pressing submit asks whether for one or all.
    let nextDay = startDay.addingDays(1)
    store.chooseDay(nextDay)
    let occurrence = try #require(store.snapshot?.side.first)
    store.openEvent(identifier: occurrence.id, occurrenceDay: occurrence.occurrenceDay)
    store.submitEditor()
    #expect(store.editingEvent != nil)
    #expect(store.bannerText == Words.say("Choose whether this is for all of them, or only for this one."))

    // Delete only this one occurrence, leaving the previous day intact.
    store.deleteOpenEvent(allOccurrences: false)
    #expect(store.snapshot?.side.isEmpty == true)
    store.chooseDay(startDay)
    #expect(store.snapshot?.side.count == 1)

    // Undo restores the skipped occurrence.
    store.performUndo()
    store.chooseDay(nextDay)
    #expect(store.snapshot?.side.count == 1)

    // Escape closes search and banner cleanly.
    store.toggleSearch()
    #expect(store.isSearching == true)
    store.cancelTopLayer()
    #expect(store.isSearching == false)
    #expect(store.bannerText == nil)
  }

  @Test func engineCliListOutputsExpectedJson() throws {
    let folder = FileManager.default.temporaryDirectory
      .appendingPathComponent("beonux-cli-test-\(UUID().uuidString)")
    try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
    defer { try? FileManager.default.removeItem(at: folder) }

    let calendarFile = folder.appendingPathComponent("calendar.ics")
    let client = try EngineClient(calendarFile: calendarFile)
    let day = CivilDay(year: 2026, month: 12, day: 30)!
    var draft = EditableEvent(startingAt: day, minute: 600)
    draft.title = "Standup"
    _ = try client.saveEvent(draft, allOccurrences: true, nowDay: day, nowMinute: 500)

    let engine = try #require(EngineClient.locateEngine())
    let process = Process()
    process.executableURL = engine
    process.arguments = ["list", "2026-12-30", "2026-12-30"]
    var env = ProcessInfo.processInfo.environment
    env["BEONUX_CALENDAR_FILE"] = calendarFile.path
    process.environment = env
    let pipe = Pipe()
    process.standardOutput = pipe
    try process.run()
    process.waitUntilExit()

    #expect(process.terminationStatus == 0)
    let output = String(data: pipe.fileHandleForReading.readDataToEndOfFile(), encoding: .utf8) ?? ""
    #expect(output.contains("\"title\":\"Standup\""))
    #expect(output.contains("\"from\":\"2026-12-30T10:00\""))
  }

  @Test @MainActor func appContractSupportsDeepLinksRedoConflictPreviewAndViewRestore() throws {
    let folder = FileManager.default.temporaryDirectory
      .appendingPathComponent("beonux-contract-test-\(UUID().uuidString)")
    try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
    defer { try? FileManager.default.removeItem(at: folder) }

    let calendarFile = folder.appendingPathComponent("calendar.ics")
    let client = try EngineClient(calendarFile: calendarFile)
    #expect(try client.fetchManifestContract() == "v1")

    let store = CalendarStore(calendarFile: calendarFile)
    let targetDay = CivilDay(year: 2027, month: 3, day: 15)!

    // Deep-link URI routes to Day, Month, and Year views cleanly.
    store.openDeepLink(URL(string: "beonux-calendar://day/2027-03-15")!)
    #expect(store.viewMode == .day)
    #expect(store.chosenDay == targetDay)

    store.openDeepLink(URL(string: "beonux-calendar://year/2028")!)
    #expect(store.viewMode == .year)
    #expect(store.headerTitle == "2028")

    // Reopening the store restores persisted view state across restarts.
    let restoredStore = CalendarStore(calendarFile: calendarFile)
    #expect(restoredStore.viewMode == .year)
    #expect(restoredStore.headerTitle == "2028")

    // Dry-run conflict preview detects overlapping meetings without saving, and Redo works after Undo.
    store.chooseDay(targetDay)
    store.beginNewEvent(on: targetDay, minute: 600)
    store.editingEvent?.title = "Design Review"
    store.saveOpenEvent(allOccurrences: true)

    store.beginNewEvent(on: targetDay, minute: 630)
    store.editingEvent?.title = "Conflict Check"
    let conflicts = store.previewOpenEventConflicts()
    #expect(conflicts.count == 1)
    #expect(conflicts[0].title == "Design Review")
    store.cancelTopLayer()

    store.performUndo()
    #expect(store.snapshot?.side.isEmpty == true)
    #expect(store.canRedo == true)

    store.performRedo()
    #expect(store.snapshot?.side.count == 1)
    #expect(store.snapshot?.side[0].title == "Design Review")
  }

  @Test @MainActor func sandboxedDefaultCalendarURLIgnoresInheritedXdgDataHome() {
    let containerSupport = URL(fileURLWithPath: "/tmp/beonux-sandbox-container/Library/Application Support")
    let sandboxEnv = [
      "APP_SANDBOX_CONTAINER_ID": "org.beonux.Calendar",
      "XDG_DATA_HOME": "/Users/example/.local/share",
      "BEONUX_CALENDAR_FILE": "/Users/example/outside.ics",
    ]
    let sandboxedURL = CalendarStore.defaultCalendarURL(
      environment: sandboxEnv,
      applicationSupportDirectory: containerSupport
    )
    #expect(sandboxedURL.path == "/tmp/beonux-sandbox-container/Library/Application Support/beonux-calendar/calendar.ics")

    let unsandboxedURL = CalendarStore.defaultCalendarURL(
      environment: ["XDG_DATA_HOME": "/tmp/custom-xdg"],
      applicationSupportDirectory: containerSupport
    )
    #expect(unsandboxedURL.path == "/tmp/custom-xdg/beonux-calendar/calendar.ics")
  }

  @Test @MainActor func nlpQuickEntryVideoLinksTemplatesDuplicateAndGridMergeWork() async throws {
    let folder = FileManager.default.temporaryDirectory
      .appendingPathComponent("beonux-power-test-\(UUID().uuidString)")
    try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
    defer { try? FileManager.default.removeItem(at: folder) }

    let calendarFile = folder.appendingPathComponent("calendar.ics")
    let store = CalendarStore(calendarFile: calendarFile)
    let saturday = CivilDay(year: 2027, month: 1, day: 2)!
    store.chooseDay(saturday)

    // Natural language quick entry
    store.quickEntryText = "Team Sync today at 14:00 for 45m @https://meet.google.com/abc-defg-hij #blue"
    store.commitQuickEntry()

    let saved = try #require(store.visibleSideEvents.first)
    #expect(saved.title == "Team Sync")
    #expect(saved.meetingProvider == "Google Meet")
    #expect(saved.meetingUrl == "https://meet.google.com/abc-defg-hij")

    // System iCloud events merge cleanly into Month, Week, Day, and Year grids
    store.syncICloudCalendars = true
    let icloudEvent = EventOccurrence(
      id: "ek:test-icloud-1",
      title: "iCloud Standup",
      place: "iCloud",
      colour: "green",
      allDay: false,
      occurrenceDay: saturday.rawValue,
      year: 2027,
      month: 1,
      date: 2,
      fromMinute: 540,
      toMinute: 600,
      startsOnDay: true,
      endsOnDay: true,
      sourceName: "Work",
      isReadOnly: false
    )
    store.systemEventsByDay = [saturday.rawValue: [icloudEvent]]
    let monthCell = try #require(store.visibleMonthCells.first { $0.day == saturday.rawValue })
    #expect(monthCell.events.contains { $0.id == "ek:test-icloud-1" })
    #expect(store.visibleYearBusy.contains(saturday.rawValue))

    // Save as template + duplicate + delete template
    store.openEvent(identifier: saved.id, occurrenceDay: saved.occurrenceDay)
    store.saveOpenEventAsTemplate()
    #expect(store.templates.count == 1)
    let tplId = store.templates[0].id
    store.deleteTemplate(id: tplId)
    #expect(store.templates.isEmpty)

    store.duplicateOpenEvent()
    #expect(store.editingEvent?.originalId == nil)
    store.saveOpenEvent(allOccurrences: true)
    #expect(store.visibleSideEvents.count == 2)

    // Video-call detector covers Zoom, Teams, FaceTime
    #expect(EventKitBridge.detectMeetingLink(in: "https://zoom.us/j/998877")?.provider == "Zoom")
    #expect(EventKitBridge.detectMeetingLink(in: "https://teams.microsoft.com/l/meetup-join/xyz")?.provider == "Microsoft Teams")
    #expect(EventKitBridge.detectMeetingLink(in: "https://facetime.apple.com/join#v=1")?.provider == "FaceTime")
  }

  @Test func goldenLayoutConstantsMatchLeanProofInvariants() {
    // Mirrors proofs/CalendarProofs/Layout.lean theorems 1-to-1.
    #expect(BeonuxLayout.minWidth + BeonuxLayout.narrowLimit == BeonuxLayout.defaultWidth)
    #expect(BeonuxLayout.sideWidth + BeonuxLayout.minWidth == BeonuxLayout.narrowLimit)
    #expect(BeonuxLayout.step13 + BeonuxLayout.step21 == BeonuxLayout.step34)
    #expect(BeonuxLayout.step21 + BeonuxLayout.step34 == BeonuxLayout.step55)
    #expect(BeonuxLayout.step34 + BeonuxLayout.step55 == BeonuxLayout.step89)
    #expect(BeonuxLayout.visibleControl + 2 * BeonuxLayout.hitMargin == BeonuxLayout.minTarget)
    #expect(BeonuxLayout.macTopSafe >= 28 + 6)
    #expect(BeonuxLayout.scrollGutter >= 15 + 6)
    #expect(BeonuxLayout.sideWidth - BeonuxLayout.scrollGutter > 0)
  }
}
