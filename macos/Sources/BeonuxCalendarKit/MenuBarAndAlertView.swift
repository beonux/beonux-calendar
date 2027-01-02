// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

import AppKit
import SwiftUI

/// Calendar Set filter presets (Work, Personal, iCloud, or All).
public enum CalendarSetPreset: String, CaseIterable, Identifiable, Sendable {
  case all
  case work
  case personal
  case icloud

  public var id: String { rawValue }

  /// Visible label key passed to `Words.say`.
  public var titleKey: String {
    switch self {
    case .all: "All Calendars"
    case .work: "Work"
    case .personal: "Personal"
    case .icloud: "iCloud"
    }
  }

  /// Returns true when an occurrence belongs to this Calendar Set.
  public func includes(_ occurrence: EventOccurrence) -> Bool {
    switch self {
    case .all:
      return true
    case .work:
      return occurrence.colour == "blue" || occurrence.colour == "purple" || occurrence.colour == "amber"
    case .personal:
      return occurrence.colour.isEmpty || occurrence.colour == "green" || occurrence.colour == "red"
    case .icloud:
      return occurrence.sourceName != nil
    }
  }
}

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

/// Native macOS Menu Bar companion popover: Up Next, one-click Join, NLP quick entry, and today's agenda.
public struct MenuBarCompanionView: View {
  @Bindable var store: CalendarStore
  @Environment(\.colorScheme) private var colorScheme
  @Environment(\.openWindow) private var openWindow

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
    VStack(alignment: .leading, spacing: BeonuxLayout.step3) {
      HStack(spacing: BeonuxLayout.step5) {
        TextField(
          Words.say("Quick add: Lunch Friday at 12:30 for 1h"),
          text: $store.quickEntryText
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
        .onChange(of: store.quickEntryText) { _, newValue in
          store.updateQuickEntryPreview(newValue)
        }
        .onSubmit {
          store.commitQuickEntry()
        }

        Button {
          store.commitQuickEntry()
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
        .disabled(store.quickEntryText.trimmingCharacters(in: .whitespaces).isEmpty)
      }

      if let preview = store.quickEntryPreview, !preview.title.isEmpty {
        let dayText = Words.longDate(CivilDay(rawValue: preview.fromDay), today: store.today)
        let timeText = preview.allDay
          ? Words.say("All day")
          : "\(Words.clock(preview.fromMinute)) – \(Words.clock(preview.toMinute))"
        Text("\(preview.title) · \(dayText) · \(timeText)")
          .font(BeonuxTheme.font(size: 11))
          .foregroundStyle(theme.accent)
          .lineLimit(1)
      }
    }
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

/// Persistent floating pre-meeting takeover alert shown 1–2 minutes before a meeting starts.
public struct MeetingAlertOverlayView: View {
  let event: EventOccurrence
  let theme: BeonuxTheme
  let onJoin: (String) -> Void
  let onSnooze: () -> Void
  let onDismiss: () -> Void

  public var body: some View {
    ZStack {
      Color.black.opacity(0.55).ignoresSafeArea()
      VStack(alignment: .leading, spacing: BeonuxLayout.step13) {
        HStack {
          Label(Words.say("Starting soon"), systemImage: "bell.badge.fill")
            .font(BeonuxTheme.font(size: 12, weight: .bold))
            .foregroundStyle(theme.accent)
          Spacer()
          BeonuxRoundButton(
            systemImage: "xmark",
            title: Words.say("Dismiss"),
            theme: theme,
            perform: onDismiss
          )
        }

        Text(Words.displayTitle(event.title))
          .font(BeonuxTheme.font(size: 21, weight: .bold))
          .foregroundStyle(theme.text)

        Text(Words.occurrenceTime(event))
          .font(BeonuxTheme.font(size: 13))
          .foregroundStyle(theme.quiet)

        if !event.place.isEmpty {
          Text(event.place)
            .font(BeonuxTheme.font(size: 12))
            .foregroundStyle(theme.quiet)
            .lineLimit(2)
        }

        HStack(spacing: BeonuxLayout.step8) {
          Button(action: onSnooze) {
            Text(Words.say("Snooze 1 min"))
              .font(BeonuxTheme.font(size: 13, weight: .medium))
              .foregroundStyle(theme.text)
              .frame(maxWidth: .infinity, minHeight: BeonuxLayout.step34)
          }
          .buttonStyle(
            BeonuxSurfaceButtonStyle(
              background: theme.raised,
              border: theme.edge,
              hoverBorder: theme.accent,
              activeBorder: theme.accent,
              cornerRadius: BeonuxLayout.step13
            )
          )

          if let url = event.meetingUrl, let provider = event.meetingProvider {
            Button {
              onJoin(url)
              onDismiss()
            } label: {
              HStack(spacing: BeonuxLayout.step5) {
                Image(systemName: "video.fill")
                Text("\(Words.say("Join")) \(provider)")
              }
              .font(BeonuxTheme.font(size: 13, weight: .semibold))
              .foregroundStyle(theme.ink)
              .frame(maxWidth: .infinity, minHeight: BeonuxLayout.step34)
            }
            .buttonStyle(
              BeonuxSurfaceButtonStyle(
                background: theme.accent,
                hoverBorder: theme.ink,
                activeBorder: theme.ink,
                cornerRadius: BeonuxLayout.step13
              )
            )
          } else {
            Button(action: onDismiss) {
              Text(Words.say("Got it"))
                .font(BeonuxTheme.font(size: 13, weight: .semibold))
                .foregroundStyle(theme.ink)
                .frame(maxWidth: .infinity, minHeight: BeonuxLayout.step34)
            }
            .buttonStyle(
              BeonuxSurfaceButtonStyle(
                background: theme.accent,
                hoverBorder: theme.ink,
                activeBorder: theme.ink,
                cornerRadius: BeonuxLayout.step13
              )
            )
          }
        }
      }
      .padding(BeonuxLayout.step21)
      .frame(maxWidth: 420)
      .background(theme.card)
      .clipShape(RoundedRectangle(cornerRadius: BeonuxLayout.step13))
      .overlay(
        RoundedRectangle(cornerRadius: BeonuxLayout.step13)
          .strokeBorder(theme.accent, lineWidth: 2)
      )
      .shadow(color: .black.opacity(0.35), radius: 21, y: 8)
    }
  }
}
