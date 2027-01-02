// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

import AppKit
import BeonuxCalendarKit
import Foundation
import SwiftUI

/// Handles Finder `.ics` file-open events delivered before or after window launch.
@MainActor
final class CalendarAppDelegate: NSObject, NSApplicationDelegate {
  weak var store: CalendarStore?
  private var queuedFiles: [URL] = []

  // Name asked for by NSApplicationDelegate.
  func application(_ application: NSApplication, open urls: [URL]) {
    if let store {
      for url in urls {
        let scheme = url.scheme?.lowercased()
        if scheme == "beonux-calendar" || scheme == "beonux" {
          store.openDeepLink(url)
        } else {
          store.offerCalendarFile(url)
        }
      }
    } else {
      queuedFiles.append(contentsOf: urls)
    }
  }

  func attachStore(_ store: CalendarStore) {
    self.store = store
    let pending = queuedFiles
    queuedFiles.removeAll()
    for url in pending {
      let scheme = url.scheme?.lowercased()
      if scheme == "beonux-calendar" || scheme == "beonux" {
        store.openDeepLink(url)
      } else {
        store.offerCalendarFile(url)
      }
    }
  }
}

/// Native macOS entry point for Beonux Calendar, matching `beonux-calculator`.
@main
struct BeonuxCalendarApp: App {
  @NSApplicationDelegateAdaptor(CalendarAppDelegate.self) private var delegate
  private let store = CalendarStore()

  init() {
    let arguments = Array(CommandLine.arguments.dropFirst())
    if let first = arguments.first, first == "list" || first == "manifest",
      let engine = EngineClient.locateEngine()
    {
      let runner = Process()
      runner.executableURL = engine
      runner.arguments = arguments
      do {
        try runner.run()
        runner.waitUntilExit()
        Foundation.exit(runner.terminationStatus)
      } catch {
        Foundation.exit(EXIT_FAILURE)
      }
    }
  }

  var body: some Scene {
    WindowGroup(Words.say("Calendar"), id: "main-calendar") {
      CalendarWindowView(store: store)
        .onAppear { delegate.attachStore(store) }
        .onOpenURL { url in
          let scheme = url.scheme?.lowercased()
          if scheme == "beonux-calendar" || scheme == "beonux" {
            store.openDeepLink(url)
          } else {
            store.offerCalendarFile(url)
          }
        }
    }
    .windowStyle(.hiddenTitleBar)
    .defaultSize(width: 987, height: 610)
    .commands {
      CommandGroup(replacing: .newItem) {
        Button(Words.say("New Event")) {
          store.beginNewEvent()
        }
        .keyboardShortcut("n", modifiers: .command)

        Button(Words.say("Quick Entry")) {
          store.showQuickEntry.toggle()
        }
        .keyboardShortcut("k", modifiers: .command)

        Button(Words.say("Duplicate Event")) {
          store.duplicateOpenEvent()
        }
        .keyboardShortcut("d", modifiers: .command)
        .disabled(store.editingEvent == nil)

        Button(Words.say("Open a Calendar File")) {
          store.promptOpenCalendarFile()
        }
        .keyboardShortcut("o", modifiers: .command)

        Button(Words.say("Save a Copy")) {
          store.promptExportCalendarCopy()
        }
        .keyboardShortcut("e", modifiers: [.command, .shift])
      }

      CommandGroup(replacing: .undoRedo) {
        Button(Words.say("Undo")) {
          store.performUndo()
        }
        .keyboardShortcut("z", modifiers: .command)
        .disabled(!store.canUndo)

        Button(Words.say("Redo")) {
          store.performRedo()
        }
        .keyboardShortcut("z", modifiers: [.command, .shift])
        .disabled(!store.canRedo)
      }

      CommandGroup(after: .saveItem) {
        Button(Words.say("Done")) {
          store.submitEditor()
        }
        .keyboardShortcut("s", modifiers: .command)
        .disabled(store.editingEvent == nil)
      }

      CommandMenu(Words.say("Calendar")) {
        Button(Words.say("Today")) {
          store.goToToday()
        }
        .keyboardShortcut("t", modifiers: .command)

        Button(Words.say("Back")) {
          store.turnPage(-1)
        }
        .keyboardShortcut(.pageUp, modifiers: [])

        Button(Words.say("Forward")) {
          store.turnPage(1)
        }
        .keyboardShortcut(.pageDown, modifiers: [])

        Divider()

        Button(Words.say("Day")) {
          store.selectViewMode(.day)
        }
        .keyboardShortcut("1", modifiers: .command)

        Button(Words.say("Week")) {
          store.selectViewMode(.week)
        }
        .keyboardShortcut("2", modifiers: .command)

        Button(Words.say("Month")) {
          store.selectViewMode(.month)
        }
        .keyboardShortcut("3", modifiers: .command)

        Button(Words.say("Year")) {
          store.selectViewMode(.year)
        }
        .keyboardShortcut("4", modifiers: .command)

        Divider()

        Button(Words.say("Search")) {
          store.toggleSearch()
        }
        .keyboardShortcut("f", modifiers: .command)
      }
    }

    MenuBarExtra {
      MenuBarCompanionView(store: store)
    } label: {
      HStack(spacing: 4) {
        Image(systemName: "calendar")
        if !store.menuBarLabel.isEmpty {
          Text(store.menuBarLabel)
        }
      }
    }
    .menuBarExtraStyle(.window)

    Settings {
      CalendarSettingsView(store: store)
    }
  }
}
