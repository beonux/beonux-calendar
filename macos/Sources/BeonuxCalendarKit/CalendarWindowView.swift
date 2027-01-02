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
  @Environment(\.openSettings) private var openSettings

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
      .onAppear { store.updateSize(proxy.size) }
      .onChange(of: proxy.size) { _, newSize in
        store.updateSize(newSize)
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
    .onKeyPress(.leftArrow) {
      guard store.editingEvent == nil, !store.isSearching, !store.showQuickEntry else { return .ignored }
      store.turnPage(-1)
      return .handled
    }
    .onKeyPress(.rightArrow) {
      guard store.editingEvent == nil, !store.isSearching, !store.showQuickEntry else { return .ignored }
      store.turnPage(1)
      return .handled
    }
  }

  private var topBar: some View {
    let twoRow = store.windowWidth < BeonuxLayout.twoRowTopBarLimit
    let compactSwitcher = store.windowWidth < BeonuxLayout.compactSwitcherLimit
    let titleSize: CGFloat = store.windowWidth < 520 ? 17 : 21

    return VStack(alignment: .leading, spacing: BeonuxLayout.step5) {
      if twoRow {
        HStack(spacing: BeonuxLayout.step8) {
          appMenuButton
          Text(store.headerTitle)
            .font(BeonuxTheme.font(size: titleSize, weight: .bold))
            .foregroundStyle(theme.text)
            .lineLimit(1)
            .minimumScaleFactor(0.8)
          Spacer(minLength: BeonuxLayout.step5)
          quickEntryButton
          searchButton
        }

        HStack(spacing: BeonuxLayout.step5) {
          navigationControls
          Spacer(minLength: BeonuxLayout.step5)
          viewModeSwitcher(compact: compactSwitcher)
        }
      } else {
        HStack(spacing: BeonuxLayout.step8) {
          appMenuButton
          Text(store.headerTitle)
            .font(BeonuxTheme.font(size: titleSize, weight: .bold))
            .foregroundStyle(theme.text)
            .lineLimit(1)
            .minimumScaleFactor(0.85)
          Spacer(minLength: BeonuxLayout.step8)
          navigationControls
          viewModeSwitcher(compact: false)
          quickEntryButton
          searchButton
        }
      }
    }
    .padding(.horizontal, BeonuxLayout.outerMargin)
    .padding(.top, BeonuxLayout.macTopSafe)
    .padding(.bottom, BeonuxLayout.step5)
  }

  private var appMenuButton: some View {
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
  }

  private var navigationControls: some View {
    HStack(spacing: BeonuxLayout.step5) {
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
          .padding(.horizontal, store.windowWidth < 460 ? BeonuxLayout.step8 : BeonuxLayout.step13)
          .frame(minHeight: BeonuxLayout.visibleControl)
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
    }
  }

  private var quickEntryButton: some View {
    BeonuxRoundToggle(
      systemImage: "sparkles",
      title: Words.say("Quick Entry"),
      isActive: store.showQuickEntry,
      theme: theme
    ) {
      store.showQuickEntry.toggle()
    }
  }

  private var searchButton: some View {
    BeonuxRoundToggle(
      systemImage: "magnifyingglass",
      title: Words.say("Search"),
      isActive: store.isSearching,
      theme: theme
    ) {
      store.toggleSearch()
    }
  }

  private var quickEntryBar: some View {
    VStack(alignment: .leading, spacing: BeonuxLayout.step3) {
      HStack(spacing: BeonuxLayout.step8) {
        Image(systemName: "sparkles")
          .foregroundStyle(theme.accent)
        TextField(
          Words.say("Lunch with Sarah next Friday at 12:30 for 1h"),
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

  private func viewModeSwitcher(compact: Bool) -> some View {
    HStack(spacing: 2) {
      ForEach(CalendarViewMode.allCases, id: \.self) { mode in
        let isSelected = store.viewMode == mode
        let fullTitle = Words.say(mode.titleKey)
        let labelText = compact ? String(fullTitle.prefix(1)) : fullTitle
        Button {
          store.selectViewMode(mode)
        } label: {
          Text(labelText)
            .font(BeonuxTheme.font(size: 13, weight: isSelected ? .semibold : .medium))
            .foregroundStyle(isSelected ? theme.ink : theme.text)
            .padding(.horizontal, compact ? BeonuxLayout.step8 : BeonuxLayout.step8)
            .frame(minWidth: compact ? BeonuxLayout.step34 : nil, minHeight: BeonuxLayout.visibleControl)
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
        .help(fullTitle)
        .accessibilityLabel(fullTitle)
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
        systemImage: "sparkles",
        title: Words.say("Quick Entry"),
        shortcut: "⌘ K",
        theme: theme
      ) {
        store.showAppMenu = false
        store.showQuickEntry = true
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
        systemImage: "gearshape",
        title: Words.say("Settings…"),
        shortcut: "⌘ ,",
        theme: theme
      ) {
        store.showAppMenu = false
        openSettings()
      }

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
      GeometryReader { contentProxy in
        let sideHeight = BeonuxLayout.stackedSideHeight(for: contentProxy.size.height)
        VStack(spacing: BeonuxLayout.paneGap) {
          if !hideGrid {
            primaryCalendarView
              .frame(maxWidth: .infinity, maxHeight: .infinity)
          }
          SidePanelView(store: store, theme: theme)
            .frame(
              maxWidth: .infinity,
              minHeight: hideGrid ? nil : min(sideHeight, contentProxy.size.height * 0.45),
              maxHeight: hideGrid ? .infinity : sideHeight
            )
        }
      }
      .padding(.horizontal, BeonuxLayout.outerMargin)
      .padding(.bottom, BeonuxLayout.outerMargin)
    } else {
      let sideWidth = BeonuxLayout.sidePanelWidth(for: store.windowWidth)
      HStack(spacing: BeonuxLayout.paneGap) {
        primaryCalendarView
          .frame(maxWidth: .infinity, maxHeight: .infinity)
        SidePanelView(store: store, theme: theme)
          .frame(width: sideWidth)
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
