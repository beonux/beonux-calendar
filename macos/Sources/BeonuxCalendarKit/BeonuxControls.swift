// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

import SwiftUI

/// Local popover and hover controller that avoids `@State` macro plugins under Command Line Tools.
private final class ControlBox: ObservableObject {
  @Published var isOpen = false
  @Published var isHovered = false
  @Published var pageDay = CivilDay(rawValue: 0)
}

/// Beonux `menubutton.choice` + `popover.lines` matching `beonux-common/look/src/choice.rs`.
public struct BeonuxChoiceField: View {
  public let label: String
  public let options: [String]
  public let selectedIndex: Int
  public let theme: BeonuxTheme
  public let onSelect: (Int) -> Void
  @StateObject private var box = ControlBox()

  public init(
    label: String,
    options: [String],
    selectedIndex: Int,
    theme: BeonuxTheme,
    onSelect: @escaping (Int) -> Void
  ) {
    self.label = label
    self.options = options
    self.selectedIndex = selectedIndex
    self.theme = theme
    self.onSelect = onSelect
  }

  public var body: some View {
    let safeIndex = options.indices.contains(selectedIndex) ? selectedIndex : 0
    let title = options.isEmpty ? "" : options[safeIndex]

    Button {
      box.isOpen.toggle()
    } label: {
      HStack(spacing: 8) {
        Text(title)
          .font(BeonuxTheme.font(size: 13, weight: .medium))
          .foregroundStyle(theme.text)
          .lineLimit(1)
          .truncationMode(.tail)
        Spacer(minLength: 4)
        Image(systemName: "chevron.down")
          .font(.system(size: 11, weight: .semibold))
          .foregroundStyle(theme.text)
      }
      .padding(.leading, BeonuxLayout.step13)
      .padding(.trailing, BeonuxLayout.step8)
      .frame(maxWidth: .infinity, minHeight: BeonuxLayout.visibleControl)
      .background(box.isOpen ? theme.card : theme.raised)
      .clipShape(RoundedRectangle(cornerRadius: 13))
      .overlay(
        RoundedRectangle(cornerRadius: 13)
          .strokeBorder(
            box.isOpen ? theme.accent : theme.edge,
            lineWidth: (box.isOpen || box.isHovered) ? 2 : 1
          )
      )
      .padding(.vertical, 5)
      .contentShape(Rectangle())
    }
    .buttonStyle(.plain)
    .onHover { box.isHovered = $0 }
    .accessibilityLabel("\(label), \(title)")
    .popover(isPresented: $box.isOpen, arrowEdge: .bottom) {
      VStack(alignment: .leading, spacing: 2) {
        ForEach(Array(options.enumerated()), id: \.offset) { offset, option in
          ChoiceOptionRow(
            title: option,
            isSelected: offset == safeIndex,
            theme: theme
          ) {
            box.isOpen = false
            onSelect(offset)
          }
        }
      }
      .padding(5)
      .frame(minWidth: 233)
      .background(theme.card)
      .clipShape(RoundedRectangle(cornerRadius: 13))
      .overlay(
        RoundedRectangle(cornerRadius: 13)
          .strokeBorder(theme.edge, lineWidth: 1)
      )
    }
  }
}

private struct ChoiceOptionRow: View {
  let title: String
  let isSelected: Bool
  let theme: BeonuxTheme
  let perform: () -> Void
  @StateObject private var box = ControlBox()

  var body: some View {
    Button(action: perform) {
      Text(title)
        .font(BeonuxTheme.font(size: 13, weight: isSelected ? .semibold : .regular))
        .foregroundStyle(isSelected ? theme.ink : theme.text)
        .frame(maxWidth: .infinity, minHeight: 34, alignment: .leading)
        .padding(.horizontal, 13)
        .background(isSelected ? theme.accent : (box.isHovered ? theme.raised : Color.clear))
        .clipShape(RoundedRectangle(cornerRadius: 8))
        .contentShape(RoundedRectangle(cornerRadius: 8))
    }
    .buttonStyle(.plain)
    .onHover { box.isHovered = $0 }
  }
}

/// Beonux `DayField` matching `app/src/when.rs`: a `choice` button opening a 42-day mini-month popover.
public struct BeonuxDayField: View {
  public let name: String
  public let day: CivilDay
  public let today: CivilDay
  public let theme: BeonuxTheme
  public let onSelect: (CivilDay) -> Void
  @StateObject private var box = ControlBox()

  public init(
    name: String,
    day: CivilDay,
    today: CivilDay,
    theme: BeonuxTheme,
    onSelect: @escaping (CivilDay) -> Void
  ) {
    self.name = name
    self.day = day
    self.today = today
    self.theme = theme
    self.onSelect = onSelect
  }

  public var body: some View {
    let label = "\(Words.shortDate(day)) \(day.parts.year)"

    Button {
      box.pageDay = day
      box.isOpen.toggle()
    } label: {
      HStack(spacing: 8) {
        Text(label)
          .font(BeonuxTheme.font(size: 13, weight: .medium))
          .foregroundStyle(theme.text)
          .lineLimit(1)
        Spacer(minLength: 4)
        Image(systemName: "chevron.down")
          .font(.system(size: 11, weight: .semibold))
          .foregroundStyle(theme.text)
      }
      .padding(.leading, BeonuxLayout.step13)
      .padding(.trailing, BeonuxLayout.step8)
      .frame(maxWidth: .infinity, minHeight: BeonuxLayout.visibleControl)
      .background(box.isOpen ? theme.card : theme.raised)
      .clipShape(RoundedRectangle(cornerRadius: 13))
      .overlay(
        RoundedRectangle(cornerRadius: 13)
          .strokeBorder(
            box.isOpen ? theme.accent : theme.edge,
            lineWidth: (box.isOpen || box.isHovered) ? 2 : 1
          )
      )
      .padding(.vertical, 5)
      .contentShape(Rectangle())
    }
    .buttonStyle(.plain)
    .onHover { box.isHovered = $0 }
    .help(name)
    .accessibilityLabel("\(name), \(Words.longDate(day, today: today))")
    .popover(isPresented: $box.isOpen, arrowEdge: .bottom) {
      miniMonthPopover
    }
  }

  private var miniMonthPopover: some View {
    let page = box.pageDay
    let firstWeekday = Words.firstWeekday()
    let monthStart = page.monthStart
    let leading = (monthStart.weekday + 7 - firstWeekday) % 7
    let gridStart = monthStart.addingDays(-leading)
    let days = (0..<42).map { gridStart.addingDays($0) }

    return VStack(spacing: 5) {
      HStack(spacing: 5) {
        BeonuxRoundButton(
          systemImage: "chevron.left",
          title: Words.say("Month before"),
          theme: theme
        ) {
          box.pageDay = box.pageDay.monthStart.addingMonthsClamped(-1)
        }
        Text(Words.monthTitle(page))
          .font(BeonuxTheme.font(size: 13, weight: .semibold))
          .foregroundStyle(theme.text)
          .frame(maxWidth: .infinity)
        BeonuxRoundButton(
          systemImage: "chevron.right",
          title: Words.say("Next month"),
          theme: theme
        ) {
          box.pageDay = box.pageDay.monthStart.addingMonthsClamped(1)
        }
      }

      LazyVGrid(
        columns: Array(repeating: GridItem(.fixed(34), spacing: 2), count: 7),
        spacing: 2
      ) {
        ForEach(days, id: \.rawValue) { cellDay in
          SmallDayButton(
            cellDay: cellDay,
            isOtherMonth: cellDay.monthStart != monthStart,
            isToday: cellDay == today,
            isChosen: cellDay == day,
            today: today,
            theme: theme
          ) {
            box.isOpen = false
            onSelect(cellDay)
          }
        }
      }
    }
    .padding(8)
    .background(theme.card)
    .clipShape(RoundedRectangle(cornerRadius: 13))
    .overlay(
      RoundedRectangle(cornerRadius: 13)
        .strokeBorder(theme.edge, lineWidth: 1)
    )
  }
}

private struct SmallDayButton: View {
  let cellDay: CivilDay
  let isOtherMonth: Bool
  let isToday: Bool
  let isChosen: Bool
  let today: CivilDay
  let theme: BeonuxTheme
  let perform: () -> Void
  @StateObject private var box = ControlBox()

  var body: some View {
    Button(action: perform) {
      Text("\(cellDay.parts.day)")
        .font(BeonuxTheme.font(size: 13, weight: isToday ? .bold : .regular))
        .monospacedDigit()
        .foregroundStyle(isChosen ? theme.ink : (isOtherMonth ? theme.quiet : theme.text))
        .frame(width: 34, height: 34)
        .background(isChosen ? theme.accent : (box.isHovered ? theme.raised : Color.clear))
        .clipShape(RoundedRectangle(cornerRadius: 8))
        .overlay(
          RoundedRectangle(cornerRadius: 8)
            .strokeBorder(isToday && !isChosen ? theme.accent : Color.clear, lineWidth: 1)
        )
    }
    .buttonStyle(.plain)
    .onHover { box.isHovered = $0 }
    .accessibilityLabel(Words.longDate(cellDay, today: today))
  }
}

/// Beonux switch row matching `beonux-common/look/src/row.rs` and `style.css` (`42×26` pill).
public struct BeonuxSwitchRow: View {
  public let title: String
  public let isOn: Bool
  public let theme: BeonuxTheme
  public let onToggle: (Bool) -> Void
  @StateObject private var box = ControlBox()

  public init(
    title: String,
    isOn: Bool,
    theme: BeonuxTheme,
    onToggle: @escaping (Bool) -> Void
  ) {
    self.title = title
    self.isOn = isOn
    self.theme = theme
    self.onToggle = onToggle
  }

  public var body: some View {
    HStack(spacing: 8) {
      Text(title)
        .font(BeonuxTheme.font(size: 13))
        .foregroundStyle(theme.text)
        .frame(maxWidth: .infinity, alignment: .leading)

      Button {
        onToggle(!isOn)
      } label: {
        ZStack(alignment: isOn ? .trailing : .leading) {
          Capsule()
            .fill(isOn ? theme.accent : theme.raised)
            .overlay(
              Capsule()
                .strokeBorder(
                  isOn ? Color.clear : theme.edge,
                  lineWidth: box.isHovered ? 2 : 1
                )
            )
            .frame(width: 42, height: 26)
          Circle()
            .fill(isOn ? theme.ink : theme.edge)
            .frame(width: 16, height: 16)
            .padding(5)
        }
        .frame(width: 44, height: 44)
        .contentShape(Rectangle())
      }
      .buttonStyle(.plain)
      .onHover { box.isHovered = $0 }
      .accessibilityLabel(title)
      .accessibilityValue(isOn ? "On" : "Off")
    }
    .frame(minHeight: 34)
  }
}
