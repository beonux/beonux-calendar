// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

import SwiftUI

/// Twelve-month year overview grid matching `BeonuxTheme` (`DUSK` / `PORCELAIN`).
public struct YearView: View {
  @Bindable var store: CalendarStore
  let theme: BeonuxTheme

  public init(store: CalendarStore, theme: BeonuxTheme = .dusk) {
    self.store = store
    self.theme = theme
  }

  public var body: some View {
    let year = store.chosenDay.parts.year
    let busyDays = Set(store.snapshot?.yearBusy ?? [])
    let columnCount = store.isNarrow ? 2 : 4

    ScrollView {
      LazyVGrid(
        columns: Array(repeating: GridItem(.flexible(), spacing: 13), count: columnCount),
        spacing: 13
      ) {
        ForEach(1...12, id: \.self) { monthIndex in
          MiniMonthCard(
            year: year,
            monthIndex: monthIndex,
            chosenDay: store.chosenDay,
            today: store.today,
            busyDays: busyDays,
            theme: theme,
            onOpenMonth: {
              if let target = CivilDay(year: year, month: monthIndex, day: 1) {
                store.chooseDay(target)
                store.selectViewMode(.month)
              }
            },
            onSelectDay: { day in
              store.chooseDay(day)
            },
            onOpenDay: { day in
              store.chooseDay(day)
              store.selectViewMode(.day)
            }
          )
        }
      }
      .padding(BeonuxLayout.step2)
      .padding(.trailing, BeonuxLayout.scrollGutter)
    }
  }
}

private struct MiniMonthCard: View {
  let year: Int
  let monthIndex: Int
  let chosenDay: CivilDay
  let today: CivilDay
  let busyDays: Set<Int>
  let theme: BeonuxTheme
  let onOpenMonth: () -> Void
  let onSelectDay: (CivilDay) -> Void
  let onOpenDay: (CivilDay) -> Void

  var body: some View {
    let firstOfMonth = CivilDay(year: year, month: monthIndex, day: 1) ?? chosenDay
    let firstWeekday = Words.firstWeekday()
    let leading = (firstOfMonth.weekday + 7 - firstWeekday) % 7
    let gridStart = firstOfMonth.addingDays(-leading)
    let days = (0..<42).map { gridStart.addingDays($0) }

    VStack(alignment: .leading, spacing: 5) {
      Button(action: onOpenMonth) {
        Text(Words.say(Words.months[monthIndex - 1]))
          .font(BeonuxTheme.font(size: 13, weight: .semibold))
          .foregroundStyle(theme.text)
          .frame(maxWidth: .infinity, alignment: .leading)
      }
      .buttonStyle(.plain)

      HStack(spacing: 2) {
        ForEach(0..<7, id: \.self) { offset in
          let name = Words.say(Words.weekdays[(firstWeekday + offset) % 7])
          Text(String(name.prefix(1)))
            .font(BeonuxTheme.font(size: 10, weight: .medium))
            .foregroundStyle(theme.quiet)
            .frame(maxWidth: .infinity)
        }
      }

      LazyVGrid(
        columns: Array(repeating: GridItem(.flexible(), spacing: 2), count: 7),
        spacing: 2
      ) {
        ForEach(days, id: \.rawValue) { day in
          let inMonth = day.parts.month == monthIndex
          let isChosen = day == chosenDay && inMonth
          let isToday = day == today && inMonth
          let isBusy = inMonth && busyDays.contains(day.rawValue)

          Text(inMonth ? "\(day.parts.day)" : "")
            .font(BeonuxTheme.font(size: 11, weight: isToday ? .bold : .regular))
            .monospacedDigit()
            .foregroundStyle(isChosen ? theme.ink : (inMonth ? theme.text : Color.clear))
            .underline(isBusy && !isChosen)
            .frame(maxWidth: .infinity, minHeight: 20)
            .background(
              RoundedRectangle(cornerRadius: 5)
                .fill(isChosen ? theme.accent : Color.clear)
            )
            .overlay(
              RoundedRectangle(cornerRadius: 5)
                .strokeBorder(isToday && !isChosen ? theme.accent : Color.clear, lineWidth: 1)
            )
            .contentShape(Rectangle())
            .onTapGesture(count: 2) {
              if inMonth { onOpenDay(day) }
            }
            .onTapGesture(count: 1) {
              if inMonth { onSelectDay(day) }
            }
        }
      }
    }
    .padding(8)
    .background(theme.card)
    .clipShape(RoundedRectangle(cornerRadius: 8))
    .overlay(
      RoundedRectangle(cornerRadius: 8)
        .strokeBorder(theme.rim, lineWidth: 1)
    )
  }
}
