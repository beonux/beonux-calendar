// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

import SwiftUI

/// Seven-day (or three-day when narrow) scrollable hour grid starting at 07:00,
/// styled with `BeonuxTheme` and `app/src/style.css`.
public struct WeekView: View {
  @Bindable var store: CalendarStore
  let theme: BeonuxTheme

  private let hourHeight: CGFloat = 89
  private let axisWidth: CGFloat = 55

  public init(store: CalendarStore, theme: BeonuxTheme = .dusk) {
    self.store = store
    self.theme = theme
  }

  private var secondaryZone: TimeZone? {
    guard !store.secondaryTimeZoneId.isEmpty else { return nil }
    return TimeZone(identifier: store.secondaryTimeZoneId)
  }

  public var body: some View {
    let columns = store.snapshot?.week ?? []
    VStack(spacing: 5) {
      headerRow(columns: columns)
      ScrollViewReader { proxy in
        ScrollView(.vertical) {
          HStack(alignment: .top, spacing: 5) {
            if let tz = secondaryZone {
              secondaryHourAxis(for: tz)
            }
            hourAxis
            ForEach(columns) { column in
              WeekColumnGridView(
                column: column,
                theme: theme,
                isToday: column.civilDay == store.today,
                nowMinute: store.nowMinute,
                hourHeight: hourHeight,
                onOpenEvent: { id, occurrenceDay in
                  store.openEvent(identifier: id, occurrenceDay: occurrenceDay)
                },
                onAddAtMinute: { minute in
                  store.beginNewEvent(on: column.civilDay, minute: minute)
                }
              )
            }
          }
          .padding(.bottom, BeonuxLayout.step13)
          .padding(.trailing, BeonuxLayout.scrollGutter)
        }
        .onAppear {
          if !store.hasScrolledWeekToSeven {
            store.hasScrolledWeekToSeven = true
            proxy.scrollTo(7, anchor: .top)
          }
        }
      }
    }
  }

  private func headerRow(columns: [WeekColumn]) -> some View {
    HStack(alignment: .top, spacing: 5) {
      if let tz = secondaryZone {
        Text(tz.abbreviation() ?? "TZ")
          .font(BeonuxTheme.font(size: 10, weight: .semibold))
          .foregroundStyle(theme.accent)
          .frame(width: axisWidth, height: 44, alignment: .trailing)
          .padding(.trailing, 5)
      }
      Color.clear.frame(width: axisWidth, height: 1)
      ForEach(columns) { column in
        VStack(spacing: 3) {
          Button {
            store.chooseDay(column.civilDay)
          } label: {
            HStack(spacing: 5) {
              Text(String(Words.weekdayName(column.civilDay).prefix(3)))
                .font(BeonuxTheme.font(size: 12))
                .foregroundStyle(theme.quiet)
              Text("\(column.date)")
                .font(BeonuxTheme.font(size: 13, weight: column.civilDay == store.today ? .bold : .semibold))
                .monospacedDigit()
                .foregroundStyle(column.civilDay == store.chosenDay ? theme.ink : theme.text)
                .frame(minWidth: 21, minHeight: 21)
                .padding(.horizontal, 3)
                .background(
                  RoundedRectangle(cornerRadius: 13)
                    .fill(column.civilDay == store.chosenDay ? theme.accent : Color.clear)
                )
                .overlay(
                  RoundedRectangle(cornerRadius: 13)
                    .strokeBorder(
                      column.civilDay == store.today && column.civilDay != store.chosenDay
                        ? theme.accent : Color.clear,
                      lineWidth: 1.5
                    )
                )
            }
            .frame(maxWidth: .infinity, minHeight: 44)
          }
          .buttonStyle(
            BeonuxSurfaceButtonStyle(
              background: .clear,
              hoverBackground: theme.raised,
              hoverBorder: .clear,
              activeBorder: theme.accent
            )
          )
          .accessibilityLabel(Words.longDate(column.civilDay, today: store.today))

          ForEach(column.whole) { occurrence in
            Button {
              store.openEvent(identifier: occurrence.id, occurrenceDay: occurrence.occurrenceDay)
            } label: {
              Text(Words.displayTitle(occurrence.title))
                .font(BeonuxTheme.font(size: 11, weight: .semibold))
                .foregroundStyle(theme.text)
                .lineLimit(1)
                .padding(.horizontal, 5)
                .padding(.vertical, 3)
                .frame(maxWidth: .infinity, alignment: .leading)
            }
            .buttonStyle(
              BeonuxSurfaceButtonStyle(
                background: theme.raised,
                border: theme.eventColor(for: occurrence.colour),
                hoverBorder: theme.eventColor(for: occurrence.colour),
                activeBorder: theme.eventColor(for: occurrence.colour),
                cornerRadius: 5
              )
            )
          }
        }
        .frame(maxWidth: .infinity)
      }
    }
  }

  private func secondaryHourAxis(for zone: TimeZone) -> some View {
    let deltaSeconds = zone.secondsFromGMT() - TimeZone.current.secondsFromGMT()
    let deltaMinutes = deltaSeconds / 60
    return VStack(spacing: 0) {
      ForEach(0..<24, id: \.self) { hour in
        let shifted = ((hour * 60 + deltaMinutes) % 1_440 + 1_440) % 1_440
        Text(Words.clock(shifted))
          .font(BeonuxTheme.font(size: 11))
          .monospacedDigit()
          .foregroundStyle(theme.accent.opacity(0.85))
          .frame(width: axisWidth, height: hourHeight, alignment: .topTrailing)
          .padding(.trailing, 5)
      }
    }
  }

  private var hourAxis: some View {
    VStack(spacing: 0) {
      ForEach(0..<24, id: \.self) { hour in
        Text(Words.clock(hour * 60))
          .font(BeonuxTheme.font(size: 11))
          .monospacedDigit()
          .foregroundStyle(theme.quiet)
          .frame(width: axisWidth, height: hourHeight, alignment: .topTrailing)
          .padding(.trailing, 5)
          .id(hour)
      }
    }
  }
}

private struct WeekColumnGridView: View {
  let column: WeekColumn
  let theme: BeonuxTheme
  let isToday: Bool
  let nowMinute: Int
  let hourHeight: CGFloat
  let onOpenEvent: (String, Int) -> Void
  let onAddAtMinute: (Int) -> Void

  var body: some View {
    GeometryReader { proxy in
      let totalHeight = hourHeight * 24
      ZStack(alignment: .topLeading) {
        VStack(spacing: 0) {
          ForEach(0..<24, id: \.self) { hour in
            VStack(spacing: 0) {
              Rectangle().fill(theme.rim).frame(height: 1)
              Color.clear
                .contentShape(Rectangle())
                .onTapGesture { onAddAtMinute(hour * 60) }
              Color.clear
                .contentShape(Rectangle())
                .onTapGesture { onAddAtMinute(hour * 60 + 30) }
            }
            .frame(height: hourHeight)
          }
        }
        .overlay(alignment: .leading) {
          Rectangle()
            .fill(theme.rim)
            .frame(width: 1)
        }

        ForEach(column.timed) { block in
          let laneCount = max(block.lanes, 1)
          let laneWidth = max((proxy.size.width - 4) / CGFloat(laneCount), 21)
          let offsetX = CGFloat(block.lane) * laneWidth + 2
          let offsetY = CGFloat(block.fromMinute) * hourHeight / 60.0
          let blockHeight = max(CGFloat(block.toMinute - block.fromMinute) * hourHeight / 60.0, 34)
          Button {
            onOpenEvent(block.id, block.occurrenceDay)
          } label: {
            VStack(alignment: .leading, spacing: 2) {
              HStack(spacing: 3) {
                Text(Words.displayTitle(block.title))
                  .font(BeonuxTheme.font(size: 11, weight: .semibold))
                  .foregroundStyle(theme.text)
                  .lineLimit(1)
                if block.meetingUrl != nil {
                  Image(systemName: "video.fill")
                    .font(.system(size: 9))
                    .foregroundStyle(theme.accent)
                }
              }
              Text("\(Words.clock(block.fromMinute)) – \(Words.clock(block.toMinute))")
                .font(BeonuxTheme.font(size: 10))
                .foregroundStyle(theme.quiet)
                .lineLimit(1)
            }
            .padding(BeonuxLayout.step3)
            .frame(width: max(laneWidth - BeonuxLayout.step2, BeonuxLayout.step21), height: blockHeight, alignment: .topLeading)
          }
          .buttonStyle(
            BeonuxSurfaceButtonStyle(
              background: theme.raised,
              hoverBackground: theme.card,
              border: theme.eventColor(for: block.colour),
              hoverBorder: theme.eventColor(for: block.colour),
              activeBorder: theme.eventColor(for: block.colour),
              cornerRadius: 8
            )
          )
          .offset(x: offsetX, y: offsetY)
        }

        if isToday {
          Rectangle()
            .fill(theme.accent)
            .frame(height: 2)
            .offset(y: CGFloat(nowMinute) * hourHeight / 60.0)
            .allowsHitTesting(false)
        }
      }
      .frame(height: totalHeight)
    }
    .frame(maxWidth: .infinity, minHeight: hourHeight * 24)
  }
}
