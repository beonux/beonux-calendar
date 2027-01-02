// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

import AppKit
import Foundation
import UserNotifications

/// Native macOS `UNUserNotificationCenter` bridge for background-capable pre-meeting alerts.
///
/// Safe under `swift test` and CLI invocations: no-ops cleanly when running outside a `.app` bundle.
@MainActor
public final class NotificationBridge: NSObject, UNUserNotificationCenterDelegate {
  private let identifierPrefix = "beonux-meeting-"

  /// True when running inside a macOS `.app` bundle where `UNUserNotificationCenter` is supported.
  public static var isAvailable: Bool {
    Bundle.main.bundleURL.pathExtension == "app" && Bundle.main.bundleIdentifier != nil
  }

  public override init() {
    super.init()
    if Self.isAvailable {
      UNUserNotificationCenter.current().delegate = self
    }
  }

  /// Requests macOS notification permission (alert + sound).
  public func requestAuthorization() async -> Bool {
    guard Self.isAvailable else { return false }
    do {
      return try await UNUserNotificationCenter.current().requestAuthorization(options: [.alert, .sound])
    } catch {
      return false
    }
  }

  /// Schedules local pre-meeting notifications (2 minutes prior) for today's upcoming timed events.
  public func scheduleAlerts(for events: [EventOccurrence], today: CivilDay, nowMinute: Int) {
    guard Self.isAvailable else { return }
    UNUserNotificationCenter.current().getPendingNotificationRequests { [identifierPrefix] existing in
      let notificationCenter = UNUserNotificationCenter.current()
      let stale = existing
        .map(\.identifier)
        .filter { $0.hasPrefix(identifierPrefix) }
      if !stale.isEmpty {
        notificationCenter.removePendingNotificationRequests(withIdentifiers: stale)
      }
      for event in events {
        guard !event.allDay, let startMinute = event.fromMinute else { continue }
        let leadMinutes = startMinute - nowMinute - 2
        guard leadMinutes > 0 else { continue }

        let content = UNMutableNotificationContent()
        content.title = Words.displayTitle(event.title)
        if let provider = event.meetingProvider {
          content.subtitle = "\(Words.say("Starts in 2 min")) · \(provider)"
        } else {
          content.subtitle = Words.say("Starts in 2 min")
        }
        content.body = event.place.isEmpty ? Words.occurrenceTime(event) : "\(Words.occurrenceTime(event)) · \(event.place)"
        content.sound = .default
        if let meetingUrl = event.meetingUrl {
          content.userInfo = ["meeting_url": meetingUrl]
        }

        let trigger = UNTimeIntervalNotificationTrigger(
          timeInterval: TimeInterval(leadMinutes * 60),
          repeats: false
        )
        let request = UNNotificationRequest(
          identifier: "\(identifierPrefix)\(today.rawValue)-\(event.id)-\(startMinute)",
          content: content,
          trigger: trigger
        )
        notificationCenter.add(request)
      }
    }
  }

  /// Removes all pending Beonux pre-meeting notifications.
  public func clearScheduledAlerts() {
    guard Self.isAvailable else { return }
    UNUserNotificationCenter.current().getPendingNotificationRequests { [identifierPrefix] existing in
      let ids = existing.map(\.identifier).filter { $0.hasPrefix(identifierPrefix) }
      if !ids.isEmpty {
        UNUserNotificationCenter.current().removePendingNotificationRequests(withIdentifiers: ids)
      }
    }
  }

  public nonisolated func userNotificationCenter(
    _ center: UNUserNotificationCenter,
    willPresent notification: UNNotification
  ) async -> UNNotificationPresentationOptions {
    [.banner, .sound]
  }

  public nonisolated func userNotificationCenter(
    _ center: UNUserNotificationCenter,
    didReceive response: UNNotificationResponse
  ) async {
    let urlString = response.notification.request.content.userInfo["meeting_url"] as? String
    await MainActor.run {
      if let urlString,
        let url = URL(string: urlString),
        let scheme = url.scheme?.lowercased(),
        scheme == "https" || scheme == "http"
      {
        NSWorkspace.shared.open(url)
      } else {
        NSApp.activate(ignoringOtherApps: true)
      }
    }
  }
}
