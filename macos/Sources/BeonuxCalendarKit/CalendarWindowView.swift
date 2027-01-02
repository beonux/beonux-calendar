// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

import AppKit
import SwiftUI
import UniformTypeIdentifiers

/// Main single-window layout (987×610 golden ratio, responsive below 610pt),
/// matching `beonux-calculator` and `beonux-common/look`.
public struct CalendarWindowView: View {
  @Bindable var store: CalendarStore
  @Environment(\.colorScheme) private var colorScheme

  public init(store: CalendarStore) {
    self.store = store
  }

  private var theme: BeonuxTheme {
    BeonuxTheme.forScheme(colorScheme)
  }

  public var body: some View {
    GeometryReader { proxy in
      VStack(spacing: 0) {
        topBar
        if store.showQuickEntry {
          quickEntryBar
        }
        contentArea
        if let banner = store.bannerText {
          statusBanner(text: banner)
        }
      }
      .overlay {
        if let alertEvent = store.activeMeetingAlert {
          MeetingAlertOverlayView(
            event: alertEvent,
            theme: theme,
            onJoin: { url in store.joinMeeting(urlString: url) },
            onSnooze: { store.snoozeActiveMeetingAlert() },
            onDismiss: { store.dismissActiveMeetingAlert() }
          )
        }
      }
      .onAppear { store.updateWidth(proxy.size.width) }
      .onChange(of: proxy.size.width) { _, newWidth in
        store.updateWidth(newWidth)
      }
    }
    .background(theme.page.ignoresSafeArea())
    .background(BeonuxWindowChrome(backgroundColor: theme.pageNSColor))
    .foregroundStyle(theme.text)
    .frame(
      minWidth: BeonuxLayout.minWidth,
      idealWidth: BeonuxLayout.defaultWidth,
      minHeight: BeonuxLayout.minHeight,
      idealHeight: BeonuxLayout.defaultHeight
    )
    .onDrop(of: [.fileURL], isTargeted: nil) { providers in
      acceptDroppedFiles(providers)
    }
    .onKeyPress(.escape) {
      store.cancelTopLayer()
      return .handled
    }
  }

  private var topBar: some View {
    let layout = store.isNarrow
      ? AnyLayout(VStackLayout(alignment: .leading, spacing: 5))
      : AnyLayout(HStackLayout(spacing: 5))
    return layout {
      HStack(spacing: 8) {
        Button {
          store.showAppMenu.toggle()
        } label: {
          BeonuxLogoView(color: theme.text, size: 21)
            .frame(width: 44, height: 44)
            .contentShape(RoundedRectangle(cornerRadius: 13))
        }
        .buttonStyle(.plain)
        .help(Words.say("App menu"))
        .accessibilityLabel(Words.say("App menu"))
        .popover(isPresented: $store.showAppMenu, arrowEdge: .bottom) {
          appMenuPopover
        }

        Text(store.headerTitle)
          .font(BeonuxTheme.font(size: 21, weight: .bold))
          .foregroundStyle(theme.text)
          .lineLimit(1)

        Spacer(minLength: 8)
      }

      HStack(spacing: 5) {
        BeonuxRoundButton(
          systemImage: "chevron.left",
          title: Words.say("Back"),
          theme: theme
        ) {
          store.turnPage(-1)
        }

        Button {
          store.goToToday()
        } label: {
          Text(Words.say("Today"))
            .font(BeonuxTheme.font(size: 13, weight: .medium))
            .foregroundStyle(theme.text)
            .padding(.horizontal, 13)
            .frame(minHeight: 34)
        }
        .buttonStyle(
          BeonuxSurfaceButtonStyle(
            background: theme.raised,
            hoverBackground: theme.raised,
            border: theme.edge,
            hoverBorder: theme.edge,
            activeBorder: theme.accent,
            cornerRadius: 13
          )
        )

        BeonuxRoundButton(
          systemImage: "chevron.right",
          title: Words.say("Forward"),
          theme: theme
        ) {
          store.turnPage(1)
        }

        viewModeSwitcher

        BeonuxRoundToggle(
          systemImage: "sparkles",
          title: Words.say("Quick Entry"),
          isActive: store.showQuickEntry,
          theme: theme
        ) {
          store.showQuickEntry.toggle()
        }

        BeonuxRoundToggle(
          systemImage: "magnifyingglass",
          title: Words.say("Search"),
          isActive: store.isSearching,
          theme: theme
        ) {
          store.toggleSearch()
        }
      }
    }
    .padding(.horizontal, BeonuxLayout.outerMargin)
    .padding(.top, BeonuxLayout.macTopSafe)
    .padding(.bottom, BeonuxLayout.step5)
  }

  private var quickEntryBar: some View {
    VStack(alignment: .leading, spacing: BeonuxLayout.step3) {
      HStack(spacing: BeonuxLayout.step8) {
        Image(systemName: "sparkles")
          .foregroundStyle(theme.accent)
        TextField(
          Words.say("Quick add: Lunch with Sarah next Friday at 12:30 for 1h @Bistro #green"),
          text: $store.quickEntryText
        )
        .textFieldStyle(.plain)
        .font(BeonuxTheme.font(size: 13))
        .foregroundStyle(theme.text)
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
            .padding(.horizontal, BeonuxLayout.step13)
            .frame(minHeight: BeonuxLayout.visibleControl)
        }
        .buttonStyle(
          BeonuxSurfaceButtonStyle(
            background: theme.accent,
            hoverBorder: theme.ink,
            activeBorder: theme.ink,
            cornerRadius: BeonuxLayout.step8
          )
        )
        .disabled(store.quickEntryText.trimmingCharacters(in: .whitespaces).isEmpty)
      }
      .padding(.horizontal, BeonuxLayout.step13)
      .padding(.vertical, BeonuxLayout.step5)
      .background(theme.card)
      .clipShape(RoundedRectangle(cornerRadius: BeonuxLayout.step13))
      .overlay(
        RoundedRectangle(cornerRadius: BeonuxLayout.step13)
          .strokeBorder(theme.accent.opacity(0.6), lineWidth: 1)
      )

      if let preview = store.quickEntryPreview, !preview.title.isEmpty {
        let dayText = Words.longDate(CivilDay(rawValue: preview.fromDay), today: store.today)
        let timeText = preview.allDay
          ? Words.say("All day")
          : "\(Words.clock(preview.fromMinute)) – \(Words.clock(preview.toMinute))"
        let placeText = preview.place.isEmpty ? "" : " · \(preview.place)"
        Text("\(preview.title) · \(dayText) · \(timeText)\(placeText)")
          .font(BeonuxTheme.font(size: 11, weight: .medium))
          .foregroundStyle(theme.accent)
          .padding(.horizontal, BeonuxLayout.step8)
      }
    }
    .padding(.horizontal, BeonuxLayout.outerMargin)
    .padding(.bottom, BeonuxLayout.step8)
  }

  private var viewModeSwitcher: some View {
    HStack(spacing: 2) {
      ForEach(CalendarViewMode.allCases, id: \.self) { mode in
        let isSelected = store.viewMode == mode
        Button {
          store.selectViewMode(mode)
        } label: {
          Text(Words.say(mode.titleKey))
            .font(BeonuxTheme.font(size: 13, weight: isSelected ? .semibold : .medium))
            .foregroundStyle(isSelected ? theme.ink : theme.text)
            .padding(.horizontal, BeonuxLayout.step8)
            .frame(minHeight: BeonuxLayout.visibleControl)
        }
        .buttonStyle(
          BeonuxSurfaceButtonStyle(
            background: isSelected ? theme.accent : .clear,
            hoverBackground: isSelected ? theme.accent : theme.raised,
            border: .clear,
            hoverBorder: isSelected ? theme.ink : theme.edge,
            activeBorder: theme.accent,
            cornerRadius: BeonuxLayout.step8
          )
        )
        .accessibilityAddTraits(isSelected ? .isSelected : [])
        .accessibilityIdentifier("cal:mode:\(mode.rawValue)")
      }
    }
    .padding(3)
    .background(theme.card)
    .clipShape(RoundedRectangle(cornerRadius: 13))
    .overlay(
      RoundedRectangle(cornerRadius: 13)
        .strokeBorder(theme.rim, lineWidth: 1)
    )
  }

  private var appMenuPopover: some View {
    VStack(alignment: .leading, spacing: 2) {
      BeonuxMenuRow(
        systemImage: "plus",
        title: Words.say("New Event"),
        shortcut: "⌘ N",
        theme: theme
      ) {
        store.showAppMenu = false
        store.beginNewEvent()
      }
      BeonuxMenuRow(
        systemImage: "arrow.uturn.backward",
        title: Words.say("Undo"),
        shortcut: "⌘ Z",
        theme: theme,
        isDisabled: !store.canUndo
      ) {
        store.showAppMenu = false
        store.performUndo()
      }
      BeonuxMenuRow(
        systemImage: "arrow.uturn.forward",
        title: Words.say("Redo"),
        shortcut: "⇧ ⌘ Z",
        theme: theme,
        isDisabled: !store.canRedo
      ) {
        store.showAppMenu = false
        store.performRedo()
      }

      menuDivider

      BeonuxMenuRow(
        systemImage: "folder",
        title: Words.say("Open a Calendar File"),
        shortcut: "⌘ O",
        theme: theme
      ) {
        store.showAppMenu = false
        store.promptOpenCalendarFile()
      }
      BeonuxMenuRow(
        systemImage: "square.and.arrow.up",
        title: Words.say("Save a Copy"),
        shortcut: "⇧ ⌘ E",
        theme: theme
      ) {
        store.showAppMenu = false
        store.promptExportCalendarCopy()
      }

      menuDivider

      BeonuxMenuRow(
        systemImage: "rectangle.portrait",
        title: Words.say("Day"),
        shortcut: "⌘ 1",
        theme: theme,
        isChecked: store.viewMode == .day
      ) {
        store.showAppMenu = false
        store.selectViewMode(.day)
      }
      BeonuxMenuRow(
        systemImage: "rectangle.split.2x1",
        title: Words.say("Week"),
        shortcut: "⌘ 2",
        theme: theme,
        isChecked: store.viewMode == .week
      ) {
        store.showAppMenu = false
        store.selectViewMode(.week)
      }
      BeonuxMenuRow(
        systemImage: "square.grid.2x2",
        title: Words.say("Month"),
        shortcut: "⌘ 3",
        theme: theme,
        isChecked: store.viewMode == .month
      ) {
        store.showAppMenu = false
        store.selectViewMode(.month)
      }
      BeonuxMenuRow(
        systemImage: "calendar",
        title: Words.say("Year"),
        shortcut: "⌘ 4",
        theme: theme,
        isChecked: store.viewMode == .year
      ) {
        store.showAppMenu = false
        store.selectViewMode(.year)
      }
      BeonuxMenuRow(
        systemImage: "magnifyingglass",
        title: Words.say("Search"),
        shortcut: "⌘ F",
        theme: theme,
        isChecked: store.isSearching
      ) {
        store.showAppMenu = false
        store.toggleSearch()
      }

      menuDivider

      ForEach(CalendarSetPreset.allCases) { preset in
        BeonuxMenuRow(
          systemImage: "line.3.horizontal.decrease.circle",
          title: Words.say(preset.titleKey),
          shortcut: "",
          theme: theme,
          isChecked: store.activeCalendarSet == preset
        ) {
          store.activeCalendarSet = preset
        }
      }

      menuDivider

      BeonuxMenuRow(
        systemImage: "icloud",
        title: Words.say("iCloud Calendars"),
        shortcut: "",
        theme: theme,
        isChecked: store.syncICloudCalendars
      ) {
        store.showAppMenu = false
        store.toggleICloudCalendars()
      }
      BeonuxMenuRow(
        systemImage: "checklist",
        title: Words.say("Apple Reminders"),
        shortcut: "",
        theme: theme,
        isChecked: store.syncAppleReminders
      ) {
        store.showAppMenu = false
        store.toggleAppleReminders()
      }
      BeonuxMenuRow(
        systemImage: "bell.badge",
        title: Words.say("Meeting Alerts"),
        shortcut: "",
        theme: theme,
        isChecked: store.meetingAlertsEnabled
      ) {
        store.meetingAlertsEnabled.toggle()
      }
      Menu {
        ForEach(SecondaryTimeZone.presets) { tz in
          Button {
            store.secondaryTimeZoneId = tz.id
          } label: {
            if store.secondaryTimeZoneId == tz.id {
              Label(tz.label, systemImage: "checkmark")
            } else {
              Text(tz.label)
            }
          }
        }
      } label: {
        HStack(spacing: BeonuxLayout.step8) {
          Image(systemName: "globe")
            .frame(width: 16)
          Text(Words.say("Secondary Time Zone"))
            .font(BeonuxTheme.font(size: 13))
          Spacer()
          Text(
            SecondaryTimeZone.presets.first { $0.id == store.secondaryTimeZoneId }?.label ?? "Off"
          )
          .font(BeonuxTheme.font(size: 11))
          .foregroundStyle(theme.quiet)
        }
        .padding(.horizontal, BeonuxLayout.step8)
        .frame(minHeight: BeonuxLayout.visibleControl)
      }
      .menuStyle(.borderlessButton)

      menuDivider

      BeonuxMenuRow(
        systemImage: "info.circle",
        title: Words.say("About Calendar"),
        shortcut: "",
        theme: theme
      ) {
        store.showAppMenu = false
        NSApp.orderFrontStandardAboutPanel(nil)
      }
      BeonuxMenuRow(
        systemImage: "power",
        title: Words.say("Quit Calendar"),
        shortcut: "⌘ Q",
        theme: theme
      ) {
        store.showAppMenu = false
        NSApp.terminate(nil)
      }
    }
    .padding(BeonuxLayout.step5)
    .frame(minWidth: BeonuxLayout.sideWidth)
    .fixedSize(horizontal: true, vertical: true)
    .background(theme.card)
    .clipShape(RoundedRectangle(cornerRadius: 13))
    .overlay(
      RoundedRectangle(cornerRadius: 13)
        .strokeBorder(theme.edge, lineWidth: 1)
    )
  }

  private var menuDivider: some View {
    Rectangle()
      .fill(theme.rim)
      .frame(height: 1)
      .padding(.horizontal, 8)
      .padding(.vertical, 3)
  }

  @ViewBuilder
  private var contentArea: some View {
    let hideGrid = store.isNarrow && store.editingEvent != nil
    if store.isNarrow {
      VStack(spacing: BeonuxLayout.paneGap) {
        if !hideGrid {
          primaryCalendarView
            .frame(maxHeight: .infinity)
        }
        SidePanelView(store: store, theme: theme)
          .frame(maxWidth: .infinity, maxHeight: hideGrid ? .infinity : BeonuxLayout.sideWidth)
      }
      .padding(.horizontal, BeonuxLayout.outerMargin)
      .padding(.bottom, BeonuxLayout.outerMargin)
    } else {
      HStack(spacing: BeonuxLayout.paneGap) {
        primaryCalendarView
          .frame(maxWidth: .infinity, maxHeight: .infinity)
        SidePanelView(store: store, theme: theme)
          .frame(width: BeonuxLayout.sideWidth)
      }
      .padding(.horizontal, BeonuxLayout.outerMargin)
      .padding(.bottom, BeonuxLayout.outerMargin)
    }
  }

  @ViewBuilder
  private var primaryCalendarView: some View {
    switch store.viewMode {
    case .day, .week:
      WeekView(store: store, theme: theme)
    case .month:
      MonthView(store: store, theme: theme)
    case .year:
      YearView(store: store, theme: theme)
    }
  }

  private func statusBanner(text: String) -> some View {
    HStack(spacing: 8) {
      Text(text)
        .font(BeonuxTheme.font(size: 13))
        .foregroundStyle(theme.text)
        .frame(maxWidth: .infinity, alignment: .leading)
      if let action = store.bannerAction {
        Button {
          store.runBannerAction()
        } label: {
          Text(action.label)
            .font(BeonuxTheme.font(size: 13, weight: .semibold))
            .foregroundStyle(theme.accent)
            .padding(.horizontal, 13)
            .frame(minHeight: 34)
        }
        .buttonStyle(
          BeonuxSurfaceButtonStyle(
            background: theme.raised,
            border: theme.rim,
            hoverBorder: theme.edge,
            activeBorder: theme.accent
          )
        )
      }
      BeonuxRoundButton(
        systemImage: "xmark",
        title: Words.say("Close this line"),
        theme: theme
      ) {
        store.dismissBanner()
      }
    }
    .padding(.horizontal, 13)
    .padding(.vertical, 5)
    .background(theme.card)
    .overlay(alignment: .top) {
      Rectangle()
        .fill(theme.rim)
        .frame(height: 1)
    }
  }

  private func acceptDroppedFiles(_ providers: [NSItemProvider]) -> Bool {
    guard let first = providers.first else { return false }
    first.loadItem(forTypeIdentifier: UTType.fileURL.identifier, options: nil) { item, _ in
      guard let raw = item as? Data,
        let url = URL(dataRepresentation: raw, relativeTo: nil),
        url.pathExtension.lowercased() == "ics"
      else {
        return
      }
      Task { @MainActor in
        store.offerCalendarFile(url)
      }
    }
    return true
  }
}
