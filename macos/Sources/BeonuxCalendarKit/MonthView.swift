// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

import SwiftUI

/// Six-week month grid matching `app/src/style.css` and `BeonuxTheme`.
public struct MonthView: View {
  @Bindable var store: CalendarStore
  let theme: BeonuxTheme

  public init(store: CalendarStore, theme: BeonuxTheme = .dusk) {
    self.store = store
    self.theme = theme
  }

  public var body: some View {
    VStack(spacing: 5) {
      weekdayHeader
      GeometryReader { proxy in
        let cells = store.visibleMonthCells
        let rowHeight = max((proxy.size.height - 5 * BeonuxLayout.step3) / 6, 28)
        let maxLines = max(Int((rowHeight - BeonuxLayout.step34 - BeonuxLayout.step8) / BeonuxLayout.step21), 0)
        LazyVGrid(
          columns: Array(repeating: GridItem(.flexible(), spacing: BeonuxLayout.step3), count: 7),
          spacing: BeonuxLayout.step3
        ) {
          ForEach(cells) { cell in
            MonthCellView(
              cell: cell,
              theme: theme,
              isChosen: cell.civilDay == store.chosenDay,
              isToday: cell.civilDay == store.today,
              isOtherMonth: cell.month != store.chosenDay.parts.month,
              maxLines: maxLines,
              rowHeight: rowHeight,
              today: store.today,
              onSelect: { store.chooseDay(cell.civilDay) }
            )
          }
        }
      }
      .clipped()
    }
  }

  private var weekdayHeader: some View {
    let first = Words.firstWeekday()
    return HStack(spacing: 3) {
      ForEach(0..<7, id: \.self) { offset in
        let fullName = Words.say(Words.weekdays[(first + offset) % 7])
        Text(String(fullName.prefix(3)))
          .font(BeonuxTheme.font(size: 12, weight: .medium))
          .foregroundStyle(theme.quiet)
          .frame(maxWidth: .infinity)
          .help(fullName)
      }
    }
    .padding(.bottom, 2)
  }
}

private final class CellHoverBox: ObservableObject {
  @Published var isHovered = false
}

private struct MonthCellView: View {
  let cell: DayCell
  let theme: BeonuxTheme
  let isChosen: Bool
  let isToday: Bool
  let isOtherMonth: Bool
  let maxLines: Int
  let rowHeight: CGFloat
  let today: CivilDay
  let onSelect: () -> Void
  @StateObject private var hover = CellHoverBox()

  var body: some View {
    VStack(alignment: .leading, spacing: 2) {
      dayNumberBadge
      eventLines
      Spacer(minLength: 0)
    }
    .padding(5)
    .frame(maxWidth: .infinity, minHeight: rowHeight, maxHeight: rowHeight, alignment: .topLeading)
    .background(
      RoundedRectangle(cornerRadius: 8)
        .fill(isOtherMonth ? Color.clear : theme.card)
    )
    .overlay(
      RoundedRectangle(cornerRadius: 8)
        .strokeBorder(
          isChosen ? theme.accent : (hover.isHovered ? theme.edge : theme.rim),
          lineWidth: isChosen ? 2 : 1
        )
    )
    .contentShape(Rectangle())
    .onHover { hover.isHovered = $0 }
    .onTapGesture {
      onSelect()
    }
    .accessibilityElement(children: .ignore)
    .accessibilityLabel(
      "\(Words.longDate(cell.civilDay, today: today)), \(Words.eventCount(cell.events.count))"
    )
    .accessibilityAddTraits(.isButton)
    .accessibilityIdentifier("cal:day:\(cell.day)")
  }

  private var dayNumberBadge: some View {
    Text("\(cell.date)")
      .font(BeonuxTheme.font(size: 13, weight: isToday ? .bold : (isOtherMonth ? .regular : .semibold)))
      .monospacedDigit()
      .foregroundStyle(badgeForeground)
      .underline(maxLines == 0 && !cell.events.isEmpty)
      .frame(minWidth: 21, minHeight: 21)
      .padding(.horizontal, 3)
      .background(
        RoundedRectangle(cornerRadius: 13)
          .fill(isChosen ? theme.accent : Color.clear)
      )
      .overlay(
        RoundedRectangle(cornerRadius: 13)
          .strokeBorder(isToday && !isChosen ? theme.accent : Color.clear, lineWidth: 1.5)
      )
  }

  @ViewBuilder
  private var eventLines: some View {
    let showDots = (maxLines == 0 || (maxLines == 1 && cell.events.count > 1)) && !cell.events.isEmpty
    if showDots {
      HStack(spacing: BeonuxLayout.step3) {
        ForEach(cell.events.prefix(4)) { occurrence in
          Circle()
            .fill(theme.eventColor(for: occurrence.colour))
            .frame(width: 5, height: 5)
        }
      }
      .padding(.top, BeonuxLayout.step2)
    } else {
      let visibleCount = cell.events.count > maxLines ? max(maxLines - 1, 0) : cell.events.count
      ForEach(cell.events.prefix(visibleCount)) { occurrence in
        let title = Words.displayTitle(occurrence.title)
        let label: String = {
          if !occurrence.allDay, occurrence.startsOnDay, let start = occurrence.fromMinute {
            return "\(Words.clock(start)) \(title)"
          }
          return title
        }()
        Text(label)
          .font(BeonuxTheme.font(size: 11, weight: occurrence.allDay ? .semibold : .regular))
          .foregroundStyle(theme.text)
          .lineLimit(1)
          .truncationMode(.tail)
          .padding(.leading, 5)
          .padding(.trailing, 3)
          .padding(.vertical, 1)
          .frame(maxWidth: .infinity, alignment: .leading)
          .background(
            RoundedRectangle(cornerRadius: 3)
              .fill(occurrence.allDay ? theme.raised : Color.clear)
          )
          .overlay {
            if occurrence.allDay {
              RoundedRectangle(cornerRadius: 3)
                .strokeBorder(theme.eventColor(for: occurrence.colour), lineWidth: 1)
            }
          }
          .overlay(alignment: .leading) {
            if !occurrence.allDay {
              Rectangle()
                .fill(theme.eventColor(for: occurrence.colour))
                .frame(width: 2)
            }
          }
      }
      if cell.events.count > visibleCount && maxLines > 0 {
        Text(Words.moreCount(cell.events.count - visibleCount))
          .font(BeonuxTheme.font(size: 11))
          .foregroundStyle(theme.quiet)
          .lineLimit(1)
      }
    }
  }

  private var badgeForeground: Color {
    if isChosen { return theme.ink }
    return isOtherMonth ? theme.quiet : theme.text
  }
}
