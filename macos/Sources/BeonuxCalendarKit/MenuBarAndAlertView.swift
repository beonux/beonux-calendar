// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

import AppKit
import SwiftUI

/// Curated secondary time zones for the Week/Day time zone ruler.
public struct SecondaryTimeZone: Identifiable, Hashable, Sendable {
  public let id: String
  public let label: String

  public static let presets: [SecondaryTimeZone] = [
    SecondaryTimeZone(id: "", label: "Off"),
    SecondaryTimeZone(id: "UTC", label: "UTC"),
    SecondaryTimeZone(id: "America/New_York", label: "New York"),
    SecondaryTimeZone(id: "America/Los_Angeles", label: "San Francisco"),
    SecondaryTimeZone(id: "Europe/London", label: "London"),
    SecondaryTimeZone(id: "Europe/Paris", label: "Paris"),
    SecondaryTimeZone(id: "Asia/Tokyo", label: "Tokyo"),
    SecondaryTimeZone(id: "Australia/Sydney", label: "Sydney"),
  ]
}

private final class MenuBarEntryBox: ObservableObject {
  @Published var text = ""
}

/// Native macOS Menu Bar companion popover: Up Next, one-click Join, isolated quick entry, and today's agenda.
public struct MenuBarCompanionView: View {
  @Bindable var store: CalendarStore
  @Environment(\.colorScheme) private var colorScheme
  @Environment(\.openWindow) private var openWindow
  @StateObject private var entry = MenuBarEntryBox()

  public init(store: CalendarStore) {
    self.store = store
  }

  private var theme: BeonuxTheme {
    BeonuxTheme.forScheme(colorScheme)
  }

  public var body: some View {
    VStack(alignment: .leading, spacing: BeonuxLayout.step8) {
      headerRow
      quickEntryBar
      if let next = store.nextUpcomingEvent {
        upNextCard(next)
      }
      agendaList
      footerRow
    }
    .padding(BeonuxLayout.step13)
    .frame(width: 340)
    .background(theme.page)
    .foregroundStyle(theme.text)
  }

  private var headerRow: some View {
    HStack(spacing: BeonuxLayout.step8) {
      BeonuxLogoView(color: theme.accent, size: BeonuxLayout.step13)
      Text(Words.longDate(store.today, today: store.today))
        .font(BeonuxTheme.font(size: 14, weight: .semibold))
        .foregroundStyle(theme.text)
      Spacer()
      Button {
        NSApp.activate(ignoringOtherApps: true)
        openWindow(id: "main-calendar")
      } label: {
        Text(Words.say("Open Window"))
          .font(BeonuxTheme.font(size: 11, weight: .medium))
          .foregroundStyle(theme.accent)
      }
      .buttonStyle(.plain)
    }
  }

  private var quickEntryBar: some View {
    HStack(spacing: BeonuxLayout.step5) {
      TextField(
        Words.say("Lunch with Sarah next Friday at 12:30 for 1h"),
        text: $entry.text
      )
      .textFieldStyle(.plain)
      .font(BeonuxTheme.font(size: 12))
      .padding(.horizontal, BeonuxLayout.step8)
      .frame(minHeight: BeonuxLayout.step34)
      .background(theme.raised)
      .clipShape(RoundedRectangle(cornerRadius: BeonuxLayout.step8))
      .overlay(
        RoundedRectangle(cornerRadius: BeonuxLayout.step8)
          .strokeBorder(theme.edge, lineWidth: 1)
      )
      .onSubmit {
        commitLocalEntry()
      }

      Button {
        commitLocalEntry()
      } label: {
        Text(Words.say("Add"))
          .font(BeonuxTheme.font(size: 12, weight: .semibold))
          .foregroundStyle(theme.ink)
          .padding(.horizontal, BeonuxLayout.step8)
          .frame(minHeight: BeonuxLayout.step34)
          .background(theme.accent)
          .clipShape(RoundedRectangle(cornerRadius: BeonuxLayout.step8))
      }
      .buttonStyle(.plain)
      .disabled(entry.text.trimmingCharacters(in: .whitespaces).isEmpty)
    }
  }

  private func commitLocalEntry() {
    let text = entry.text.trimmingCharacters(in: .whitespacesAndNewlines)
    guard !text.isEmpty else { return }
    store.commitQuickEntry(text: text)
    entry.text = ""
  }

  private func upNextCard(_ event: EventOccurrence) -> some View {
    VStack(alignment: .leading, spacing: BeonuxLayout.step5) {
      HStack {
        Text(Words.say("Up Next"))
          .font(BeonuxTheme.font(size: 10, weight: .bold))
          .foregroundStyle(theme.accent)
          .textCase(.uppercase)
        Spacer()
        if let start = event.fromMinute {
          let delta = start - store.nowMinute
          Text(delta <= 0 ? Words.say("Now") : "\(Words.say("In")) \(delta)m")
            .font(BeonuxTheme.font(size: 11, weight: .semibold))
            .foregroundStyle(theme.text)
        }
      }

      Text(Words.displayTitle(event.title))
        .font(BeonuxTheme.font(size: 14, weight: .semibold))
        .foregroundStyle(theme.text)

      Text(Words.occurrenceTime(event))
        .font(BeonuxTheme.font(size: 11))
        .foregroundStyle(theme.quiet)

      if let url = event.meetingUrl, let provider = event.meetingProvider {
        Button {
          store.joinMeeting(urlString: url)
        } label: {
          HStack(spacing: BeonuxLayout.step5) {
            Image(systemName: "video.fill")
            Text("\(Words.say("Join")) \(provider)")
          }
          .font(BeonuxTheme.font(size: 12, weight: .semibold))
          .foregroundStyle(theme.ink)
          .frame(maxWidth: .infinity, minHeight: BeonuxLayout.step34)
          .background(theme.accent)
          .clipShape(RoundedRectangle(cornerRadius: BeonuxLayout.step8))
        }
        .buttonStyle(.plain)
      }
    }
    .padding(BeonuxLayout.step8)
    .background(theme.card)
    .clipShape(RoundedRectangle(cornerRadius: BeonuxLayout.step13))
    .overlay(
      RoundedRectangle(cornerRadius: BeonuxLayout.step13)
        .strokeBorder(theme.accent.opacity(0.6), lineWidth: 1)
    )
  }

  private var agendaList: some View {
    let items = store.todayAgenda
    return VStack(alignment: .leading, spacing: BeonuxLayout.step3) {
      if items.isEmpty {
        Text(Words.say("Nothing on this day."))
          .font(BeonuxTheme.font(size: 12))
          .foregroundStyle(theme.quiet)
          .padding(.vertical, BeonuxLayout.step5)
      } else {
        ScrollView {
          VStack(alignment: .leading, spacing: BeonuxLayout.step3) {
            ForEach(items) { item in
              HStack(spacing: BeonuxLayout.step8) {
                Circle()
                  .fill(theme.eventColor(for: item.colour))
                  .frame(width: BeonuxLayout.step8, height: BeonuxLayout.step8)
                VStack(alignment: .leading, spacing: 1) {
                  Text(Words.displayTitle(item.title))
                    .font(BeonuxTheme.font(size: 12, weight: .medium))
                    .lineLimit(1)
                  Text(Words.occurrenceTime(item))
                    .font(BeonuxTheme.font(size: 10))
                    .foregroundStyle(theme.quiet)
                }
                Spacer()
                if let url = item.meetingUrl {
                  Button {
                    store.joinMeeting(urlString: url)
                  } label: {
                    Image(systemName: "video.fill")
                      .font(.system(size: 11, weight: .semibold))
                      .foregroundStyle(theme.accent)
                      .padding(BeonuxLayout.step5)
                      .background(theme.raised)
                      .clipShape(Circle())
                  }
                  .buttonStyle(.plain)
                  .help(item.meetingProvider ?? Words.say("Join"))
                }
              }
              .padding(.vertical, BeonuxLayout.step3)
              .padding(.horizontal, BeonuxLayout.step5)
              .background(theme.card)
              .clipShape(RoundedRectangle(cornerRadius: BeonuxLayout.step8))
            }
          }
          .padding(.trailing, BeonuxLayout.scrollGutter)
        }
        .frame(maxHeight: 180)
      }
    }
  }

  private var footerRow: some View {
    HStack {
      Button {
        NSApp.activate(ignoringOtherApps: true)
        openWindow(id: "main-calendar")
        store.beginNewEvent()
      } label: {
        Text(Words.say("New Event"))
          .font(BeonuxTheme.font(size: 11, weight: .medium))
          .foregroundStyle(theme.text)
      }
      .buttonStyle(.plain)
      Spacer()
      Button {
        NSApp.terminate(nil)
      } label: {
        Text(Words.say("Quit Calendar"))
          .font(BeonuxTheme.font(size: 11))
          .foregroundStyle(theme.quiet)
      }
      .buttonStyle(.plain)
    }
  }
}

/// Native macOS Settings (`⌘,`) pane for iCloud sync, Apple Reminders, secondary time zone, and saved templates.
public struct CalendarSettingsView: View {
  @Bindable var store: CalendarStore
  @Environment(\.colorScheme) private var colorScheme

  public init(store: CalendarStore) {
    self.store = store
  }

  private var theme: BeonuxTheme {
    BeonuxTheme.forScheme(colorScheme)
  }

  public var body: some View {
    Form {
      Section(Words.say("Apple Accounts")) {
        Toggle(
          Words.say("iCloud Calendars"),
          isOn: Binding(
            get: { store.syncICloudCalendars },
            set: { _ in store.toggleICloudCalendars() }
          )
        )
        if store.syncICloudCalendars && !store.writableSystemCalendars.isEmpty {
          Picker(Words.say("Default Calendar"), selection: $store.defaultCreateCalendarId) {
            Text(Words.say("This Computer")).tag("")
            ForEach(store.writableSystemCalendars) { cal in
              Text("\(cal.title) (\(cal.sourceTitle))").tag(cal.id)
            }
          }
        }
        Toggle(
          Words.say("Apple Reminders"),
          isOn: Binding(
            get: { store.syncAppleReminders },
            set: { _ in store.toggleAppleReminders() }
          )
        )
      }

      Section(Words.say("Alerts & Display")) {
        Toggle(
          Words.say("Meeting Alerts"),
          isOn: Binding(
            get: { store.meetingAlertsEnabled },
            set: { _ in store.toggleMeetingAlerts() }
          )
        )
        Picker(Words.say("Secondary Time Zone"), selection: $store.secondaryTimeZoneId) {
          ForEach(SecondaryTimeZone.presets) { tz in
            Text(tz.id.isEmpty ? Words.say("Off") : tz.label).tag(tz.id)
          }
        }
      }

      Section(Words.say("Templates")) {
        if store.templates.isEmpty {
          Text(Words.say("No saved templates yet."))
            .foregroundStyle(theme.quiet)
        } else {
          ForEach(store.templates) { tpl in
            HStack {
              Text(tpl.name)
              Spacer()
              Button(role: .destructive) {
                store.deleteTemplate(id: tpl.id)
              } label: {
                Image(systemName: "trash")
              }
              .buttonStyle(.borderless)
              .help(Words.say("Delete Event"))
            }
          }
        }
      }
    }
    .formStyle(.grouped)
    .frame(width: 420, height: 320)
  }
}
