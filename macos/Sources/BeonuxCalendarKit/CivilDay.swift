// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

import Foundation

/// A proleptic Gregorian wall-clock day counted from 1970-01-01,
/// matching `beonux_calendar_core::Day` and `SwiftCore.UTCDay`.
public struct CivilDay: RawRepresentable, Comparable, Hashable, Codable, Sendable {
  /// First representable day: 0001-01-01.
  public static let minimumRawValue = -719_162
  /// Last representable day: 9999-12-31.
  public static let maximumRawValue = 2_932_896

  /// Whole days since 1970-01-01.
  public let rawValue: Int

  /// Creates a day from a raw epoch day number, clamped to valid calendar bounds.
  public init(rawValue: Int) {
    self.rawValue = min(max(rawValue, Self.minimumRawValue), Self.maximumRawValue)
  }

  /// Creates a day from a Gregorian `(year, month, day)` triple.
  public init?(year: Int, month: Int, day: Int) {
    guard (1...9999).contains(year), (1...12).contains(month),
      day >= 1, day <= Self.daysInMonth(month, year: year)
    else {
      return nil
    }
    let adjustedYear = year - (month <= 2 ? 1 : 0)
    let era = (adjustedYear >= 0 ? adjustedYear : adjustedYear - 399) / 400
    let yearOfEra = adjustedYear - era * 400
    let shiftedMonth = month + (month > 2 ? -3 : 9)
    let dayOfYear = (153 * shiftedMonth + 2) / 5 + day - 1
    let dayOfEra = yearOfEra * 365 + yearOfEra / 4 - yearOfEra / 100 + dayOfYear
    self.rawValue = era * 146_097 + dayOfEra - 719_468
  }

  /// Exact `(year, month, day)` triple for this day.
  public var parts: (year: Int, month: Int, day: Int) {
    let shifted = rawValue + 719_468
    let era = (shifted >= 0 ? shifted : shifted - 146_096) / 146_097
    let dayOfEra = shifted - era * 146_097
    let yearOfEra =
      (dayOfEra - dayOfEra / 1_460 + dayOfEra / 36_524 - dayOfEra / 146_096) / 365
    let year = yearOfEra + era * 400
    let dayOfYear = dayOfEra - (365 * yearOfEra + yearOfEra / 4 - yearOfEra / 100)
    let shiftedMonth = (5 * dayOfYear + 2) / 153
    let day = dayOfYear - (153 * shiftedMonth + 2) / 5 + 1
    let month = shiftedMonth < 10 ? shiftedMonth + 3 : shiftedMonth - 9
    return (year: year + (month <= 2 ? 1 : 0), month: month, day: day)
  }

  /// Weekday index where `0` is Monday and `6` is Sunday.
  public var weekday: Int {
    let remainder = (rawValue + 3) % 7
    return remainder >= 0 ? remainder : remainder + 7
  }

  /// Returns a day shifted by `days`.
  public func addingDays(_ days: Int) -> CivilDay {
    CivilDay(rawValue: rawValue + days)
  }

  /// First day of this day's month.
  public var monthStart: CivilDay {
    addingDays(1 - parts.day)
  }

  /// Shifts by `months`, clamping to the last day of shorter target months.
  public func addingMonthsClamped(_ months: Int) -> CivilDay {
    let current = parts
    let totalMonths = current.year * 12 + (current.month - 1) + months
    let targetYear = totalMonths >= 0 ? totalMonths / 12 : (totalMonths - 11) / 12
    let targetMonth = totalMonths - targetYear * 12 + 1
    guard (1...9999).contains(targetYear) else { return self }
    let maxDay = Self.daysInMonth(targetMonth, year: targetYear)
    return CivilDay(year: targetYear, month: targetMonth, day: min(current.day, maxDay)) ?? self
  }

  /// Converts this civil day to a local `Date` at noon for SwiftUI `DatePicker` binding.
  public func localNoonDate(calendar: Foundation.Calendar = .current) -> Date {
    let current = parts
    let components = DateComponents(
      year: current.year,
      month: current.month,
      day: current.day,
      hour: 12,
      minute: 0
    )
    return calendar.date(from: components) ?? Date()
  }

  /// Creates a `CivilDay` from a local `Date`.
  public static func fromLocalDate(
    _ date: Date,
    calendar: Foundation.Calendar = .current
  ) -> CivilDay {
    let components = calendar.dateComponents([.year, .month, .day], from: date)
    return CivilDay(
      year: components.year ?? 2026,
      month: components.month ?? 1,
      day: components.day ?? 1
    ) ?? CivilDay(rawValue: 0)
  }

  /// Current local wall-clock day and minute since midnight.
  public static func localNow(
    date: Date = Date(),
    calendar: Foundation.Calendar = .current
  ) -> (day: CivilDay, minute: Int) {
    let components = calendar.dateComponents([.year, .month, .day, .hour, .minute], from: date)
    let day = CivilDay(
      year: components.year ?? 2026,
      month: components.month ?? 1,
      day: components.day ?? 1
    ) ?? CivilDay(rawValue: 0)
    let minute = (components.hour ?? 0) * 60 + (components.minute ?? 0)
    return (day, min(max(minute, 0), 1_439))
  }

  /// Whether `year` is a Gregorian leap year.
  public static func isLeapYear(_ year: Int) -> Bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
  }

  /// Number of days in `month` (`1...12`) of `year`.
  public static func daysInMonth(_ month: Int, year: Int) -> Int {
    switch month {
    case 1, 3, 5, 7, 8, 10, 12: 31
    case 4, 6, 9, 11: 30
    case 2: isLeapYear(year) ? 29 : 28
    default: 0
    }
  }

  public static func < (lhs: CivilDay, rhs: CivilDay) -> Bool {
    lhs.rawValue < rhs.rawValue
  }
}

/// Resolves IANA/UTC zone keys requested by the engine into local wall-clock moments.
public enum TimeZoneResolver {
  /// Converts engine zone keys (`"ZoneName|dayNumber|minute"`) into a newline-delimited mapping.
  public static func resolveKeys(
    _ keys: [String],
    localZone: TimeZone = .current
  ) -> String {
    var lines: [String] = []
    var gregorian = Foundation.Calendar(identifier: .gregorian)
    for key in keys {
      let pieces = key.split(separator: "|", omittingEmptySubsequences: false)
      guard pieces.count == 3,
        let dayNumber = Int(pieces[1]),
        let minute = Int(pieces[2])
      else {
        continue
      }
      let zoneName = String(pieces[0])
      guard let sourceZone = zoneName == "UTC" ? TimeZone(secondsFromGMT: 0) : TimeZone(identifier: zoneName) else {
        continue
      }
      let civil = CivilDay(rawValue: dayNumber).parts
      gregorian.timeZone = sourceZone
      let components = DateComponents(
        timeZone: sourceZone,
        year: civil.year,
        month: civil.month,
        day: civil.day,
        hour: minute / 60,
        minute: minute % 60
      )
      guard let instant = gregorian.date(from: components) else { continue }
      gregorian.timeZone = localZone
      let local = gregorian.dateComponents([.year, .month, .day, .hour, .minute], from: instant)
      guard let localDay = CivilDay(
        year: local.year ?? civil.year,
        month: local.month ?? civil.month,
        day: local.day ?? civil.day
      ) else {
        continue
      }
      let localMinute = (local.hour ?? 0) * 60 + (local.minute ?? 0)
      lines.append("\(key)=\(localDay.rawValue):\(localMinute)")
    }
    return lines.joined(separator: "\n")
  }
}
