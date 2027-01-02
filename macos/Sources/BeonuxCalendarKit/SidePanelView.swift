// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

import SwiftUI

/// Side panel showing either the chosen day's events (or search results) or the inline event editor,
/// styled with `BeonuxTheme` and `app/src/style.css`.
public struct SidePanelView: View {
  @Bindable var store: CalendarStore
  let theme: BeonuxTheme

  public init(store: CalendarStore, theme: BeonuxTheme = .dusk) {
    self.store = store
    self.theme = theme
  }

  public var body: some View {
    VStack(alignment: .leading, spacing: 8) {
      if store.isSearching {
        TextField(Words.say("Search"), text: $store.searchQuery)
          .textFieldStyle(.plain)
          .font(BeonuxTheme.font(size: 13))
          .padding(.horizontal, 13)
          .frame(minHeight: 34)
          .background(theme.raised)
          .clipShape(RoundedRectangle(cornerRadius: 13))
          .overlay(RoundedRectangle(cornerRadius: 13).strokeBorder(theme.edge, lineWidth: 1))
          .onSubmit { store.refresh() }
      }

      if store.editingEvent != nil {
        EventEditorView(store: store, theme: theme)
      } else {
        DayListView(store: store, theme: theme)
      }
    }
    .frame(minWidth: 233)
  }
}

private struct DayListView: View {
  @Bindable var store: CalendarStore
  let theme: BeonuxTheme

  var body: some View {
    let searching = store.isSearching && !store.searchQuery.trimmingCharacters(in: .whitespaces).isEmpty
    let items = store.visibleSideEvents

    VStack(alignment: .leading, spacing: 8) {
      Text(searching ? Words.say("Found") : Words.longDate(store.chosenDay, today: store.today))
        .font(BeonuxTheme.font(size: 18, weight: .semibold))
        .foregroundStyle(theme.text)
        .lineLimit(1)
        .frame(maxWidth: .infinity, minHeight: 34, alignment: .leading)

      ScrollView {
        LazyVStack(alignment: .leading, spacing: BeonuxLayout.step5) {
          if items.isEmpty && store.reminders.isEmpty {
            Text(searching ? Words.say("No event has these words.") : Words.say("Nothing on this day."))
              .font(BeonuxTheme.font(size: 13))
              .foregroundStyle(theme.quiet)
              .padding(.top, BeonuxLayout.step5)
          } else {
            ForEach(items) { occurrence in
              VStack(alignment: .leading, spacing: BeonuxLayout.step3) {
                Button {
                  store.openEvent(identifier: occurrence.id, occurrenceDay: occurrence.occurrenceDay)
                } label: {
                  VStack(alignment: .leading, spacing: BeonuxLayout.step2) {
                    HStack(spacing: BeonuxLayout.step5) {
                      Text(Words.displayTitle(occurrence.title))
                        .font(BeonuxTheme.font(size: 13, weight: .medium))
                        .foregroundStyle(theme.text)
                      if let source = occurrence.sourceName {
                        Text(source)
                          .font(BeonuxTheme.font(size: 10))
                          .foregroundStyle(theme.accent)
                          .lineLimit(1)
                      }
                    }
                    Text(
                      searching
                        ? Words.longDate(CivilDay(rawValue: occurrence.occurrenceDay), today: store.today)
                        : Words.occurrenceTime(occurrence)
                    )
                    .font(BeonuxTheme.font(size: 11))
                    .foregroundStyle(theme.quiet)
                    if !occurrence.place.isEmpty {
                      Text(occurrence.place)
                        .font(BeonuxTheme.font(size: 11))
                        .foregroundStyle(theme.quiet)
                        .lineLimit(1)
                    }
                  }
                  .padding(.vertical, BeonuxLayout.step8)
                  .padding(.leading, BeonuxLayout.step13)
                  .padding(.trailing, BeonuxLayout.step8)
                  .frame(maxWidth: .infinity, minHeight: BeonuxLayout.minTarget, alignment: .leading)
                  .overlay(alignment: .leading) {
                    RoundedRectangle(cornerRadius: BeonuxLayout.step2)
                      .fill(theme.eventColor(for: occurrence.colour))
                      .frame(width: BeonuxLayout.step3)
                      .padding(.vertical, BeonuxLayout.step5)
                  }
                }
                .buttonStyle(
                  BeonuxSurfaceButtonStyle(
                    background: theme.card,
                    hoverBackground: theme.raised,
                    border: theme.rim,
                    hoverBorder: theme.edge,
                    activeBorder: theme.accent
                  )
                )

                if let url = occurrence.meetingUrl, let provider = occurrence.meetingProvider {
                  Button {
                    store.joinMeeting(urlString: url)
                  } label: {
                    HStack(spacing: BeonuxLayout.step5) {
                      Image(systemName: "video.fill")
                      Text("\(Words.say("Join")) \(provider)")
                    }
                    .font(BeonuxTheme.font(size: 11, weight: .semibold))
                    .foregroundStyle(theme.ink)
                    .frame(maxWidth: .infinity, minHeight: BeonuxLayout.step21 + BeonuxLayout.step8)
                  }
                  .buttonStyle(
                    BeonuxSurfaceButtonStyle(
                      background: theme.accent,
                      hoverBorder: theme.ink,
                      activeBorder: theme.ink,
                      cornerRadius: BeonuxLayout.step8
                    )
                  )
                }
              }
            }
          }

          if !store.reminders.isEmpty {
            Text(Words.say("Reminders"))
              .font(BeonuxTheme.font(size: 11, weight: .semibold))
              .foregroundStyle(theme.quiet)
              .padding(.top, BeonuxLayout.step8)
            ForEach(store.reminders) { reminder in
              Button {
                store.completeReminder(reminder)
              } label: {
                HStack(spacing: BeonuxLayout.step8) {
                  Image(systemName: "circle")
                    .foregroundStyle(theme.accent)
                  VStack(alignment: .leading, spacing: 1) {
                    Text(reminder.title)
                      .font(BeonuxTheme.font(size: 12, weight: .medium))
                      .foregroundStyle(theme.text)
                    Text(reminder.listName)
                      .font(BeonuxTheme.font(size: 10))
                      .foregroundStyle(theme.quiet)
                  }
                  Spacer()
                }
                .padding(.vertical, BeonuxLayout.step5)
                .padding(.horizontal, BeonuxLayout.step8)
                .frame(maxWidth: .infinity, minHeight: BeonuxLayout.visibleControl, alignment: .leading)
              }
              .buttonStyle(
                BeonuxSurfaceButtonStyle(
                  background: theme.card,
                  hoverBackground: theme.raised,
                  border: theme.rim,
                  hoverBorder: theme.edge,
                  activeBorder: theme.accent
                )
              )
            }
          }
        }
        .padding(.trailing, BeonuxLayout.scrollGutter)
      }

      if !store.templates.isEmpty {
        Menu {
          ForEach(store.templates) { tpl in
            Button(tpl.name) {
              store.beginEventFromTemplate(tpl)
            }
          }
        } label: {
          HStack(spacing: BeonuxLayout.step5) {
            Image(systemName: "doc.on.doc")
            Text(Words.say("From Template"))
          }
          .font(BeonuxTheme.font(size: 12, weight: .medium))
          .foregroundStyle(theme.text)
          .frame(maxWidth: .infinity, minHeight: BeonuxLayout.visibleControl)
          .background(theme.raised)
          .clipShape(RoundedRectangle(cornerRadius: BeonuxLayout.step13))
          .overlay(RoundedRectangle(cornerRadius: BeonuxLayout.step13).strokeBorder(theme.edge, lineWidth: 1))
        }
        .menuStyle(.borderlessButton)
      }

      Button {
        store.beginNewEvent()
      } label: {
        Text(Words.say("New Event"))
          .font(BeonuxTheme.font(size: 13, weight: .semibold))
          .foregroundStyle(theme.ink)
          .frame(maxWidth: .infinity, minHeight: 34)
      }
      .buttonStyle(
        BeonuxSurfaceButtonStyle(
          background: theme.accent,
          hoverBorder: theme.ink,
          activeBorder: theme.ink,
          cornerRadius: 13
        )
      )
      .padding(.vertical, 5)
    }
  }
}

private struct EventEditorView: View {
  @Bindable var store: CalendarStore
  let theme: BeonuxTheme

  var body: some View {
    if let draft = store.editingEvent {
      VStack(alignment: .leading, spacing: 8) {
        ScrollView {
          VStack(alignment: .leading, spacing: 8) {
            if draft.originalId?.hasPrefix("ek:") == true {
              HStack(spacing: BeonuxLayout.step5) {
                Image(systemName: draft.isReadOnly ? "lock.icloud" : "icloud")
                Text(Words.say(draft.isReadOnly ? "Read-only iCloud Calendar" : "iCloud Event"))
              }
              .font(BeonuxTheme.font(size: 11, weight: .semibold))
              .foregroundStyle(theme.accent)
            }
            beonuxField(placeholder: Words.say("What is it?"), text: titleBinding) {
              store.submitEditor()
            }

            if draft.originalId == nil && store.syncICloudCalendars && !store.writableSystemCalendars.isEmpty {
              fieldLabel(Words.say("Calendar"))
              let options = [Words.say("This Computer")] + store.writableSystemCalendars.map { "\($0.title) (\($0.sourceTitle))" }
              let currentIndex: Int = {
                guard !draft.targetCalendarId.isEmpty,
                  let idx = store.writableSystemCalendars.firstIndex(where: { $0.id == draft.targetCalendarId })
                else { return 0 }
                return idx + 1
              }()
              BeonuxChoiceField(
                label: Words.say("Calendar"),
                options: options,
                selectedIndex: currentIndex,
                theme: theme
              ) { chosen in
                if chosen == 0 {
                  store.editingEvent?.targetCalendarId = ""
                } else if chosen - 1 < store.writableSystemCalendars.count {
                  store.editingEvent?.targetCalendarId = store.writableSystemCalendars[chosen - 1].id
                }
              }
            }

            BeonuxSwitchRow(
              title: Words.say("All day"),
              isOn: draft.allDay,
              theme: theme
            ) { enabled in
              store.editingEvent?.allDay = enabled
            }

            Group {
              fieldLabel(Words.say("From"))
              BeonuxDayField(
                name: Words.say("First day"),
                day: CivilDay(rawValue: draft.fromDay),
                today: store.today,
                theme: theme
              ) { chosen in
                moveStart(day: chosen.rawValue, minute: draft.fromMinute)
              }
              if !draft.allDay {
                timeStepperRow(
                  text: $store.fromTimeText,
                  invalid: $store.fromTimeInvalid,
                  placeholder: Words.say("Beginning"),
                  onStep: { stepFromMinute(byQuarters: $0) },
                  onCommit: { commitFromTime() }
                )
              }
            }

            Group {
              fieldLabel(Words.say("Until"))
              BeonuxDayField(
                name: Words.say("Last day"),
                day: CivilDay(rawValue: draft.toDay),
                today: store.today,
                theme: theme
              ) { chosen in
                moveEnd(day: chosen.rawValue, minute: draft.toMinute)
              }
              if !draft.allDay {
                timeStepperRow(
                  text: $store.toTimeText,
                  invalid: $store.toTimeInvalid,
                  placeholder: Words.say("End"),
                  onStep: { stepToMinute(byQuarters: $0) },
                  onCommit: { commitToTime() }
                )
              }
            }

            Group {
              fieldLabel(Words.say("Repeat"))
              let limit = draft.repeatChoice == 7 ? 8 : 7
              let repeatOptions = Words.repeats.prefix(limit).map { Words.say($0) }
              BeonuxChoiceField(
                label: Words.say("Repeat"),
                options: repeatOptions,
                selectedIndex: draft.repeatChoice,
                theme: theme
              ) { chosen in
                store.editingEvent?.repeatChoice = chosen
              }

              if draft.repeatChoice != 0 && draft.repeatChoice != 7 {
                BeonuxSwitchRow(
                  title: Words.say("Ends on a date"),
                  isOn: draft.repeatEndDay != nil,
                  theme: theme
                ) { enabled in
                  if enabled {
                    let base = CivilDay(rawValue: draft.fromDay)
                    store.editingEvent?.repeatEndDay = base.addingMonthsClamped(12).rawValue
                  } else {
                    store.editingEvent?.repeatEndDay = nil
                  }
                }
                if let endDay = draft.repeatEndDay {
                  BeonuxDayField(
                    name: Words.say("Last time on"),
                    day: CivilDay(rawValue: endDay),
                    today: store.today,
                    theme: theme
                  ) { chosen in
                    store.editingEvent?.repeatEndDay = chosen.rawValue
                  }
                }
              }
            }

            beonuxField(placeholder: Words.say("Place"), text: placeBinding)

            fieldLabel(Words.say("Colour"))
            colourSelectorRow(selected: draft.colour)

            fieldLabel(Words.say("Notes"))
            TextEditor(text: notesBinding)
              .font(BeonuxTheme.font(size: 13))
              .scrollContentBackground(.hidden)
              .foregroundStyle(theme.text)
              .frame(minHeight: 55)
              .padding(8)
              .background(theme.raised)
              .clipShape(RoundedRectangle(cornerRadius: 8))
              .overlay(
                RoundedRectangle(cornerRadius: 8)
                  .strokeBorder(theme.edge, lineWidth: 1)
              )

            if let link = EventKitBridge.detectMeetingLink(in: "\(draft.place) \(draft.notes)") {
              primaryButton(title: "\(Words.say("Join")) \(link.provider)") {
                store.joinMeeting(urlString: link.url)
              }
            }

            if !draft.isReadOnly {
              HStack(spacing: BeonuxLayout.step5) {
                secondaryButton(title: Words.say("Save Template")) {
                  store.saveOpenEventAsTemplate()
                }
                if draft.originalId != nil {
                  secondaryButton(title: Words.say("Duplicate")) {
                    store.duplicateOpenEvent()
                  }
                }
              }
            }

            if draft.originalId != nil && !draft.isReadOnly {
              dangerButton(title: Words.say(draft.repeating ? "Delete All" : "Delete Event")) {
                store.deleteOpenEvent(allOccurrences: true)
              }
            }
          }
          .padding(.trailing, BeonuxLayout.scrollGutter)
        }

        actionButtons(for: draft)
      }
      .onAppear { syncTimeFields() }
      .onChange(of: store.editingEvent?.id) { _, _ in syncTimeFields() }
      .onChange(of: store.editingEvent?.fromMinute) { _, _ in syncTimeFields() }
      .onChange(of: store.editingEvent?.toMinute) { _, _ in syncTimeFields() }
    }
  }

  private func fieldLabel(_ title: String) -> some View {
    Text(title)
      .font(BeonuxTheme.font(size: 12))
      .foregroundStyle(theme.quiet)
  }

  private func colourSelectorRow(selected: String) -> some View {
    HStack(spacing: BeonuxLayout.step3) {
      ForEach(BeonuxTheme.eventColourChoices, id: \.key) { choice in
        let isSelected = selected.lowercased() == choice.key
        Button {
          store.editingEvent?.colour = choice.key
        } label: {
          Circle()
            .fill(theme.eventColor(for: choice.key))
            .frame(width: BeonuxLayout.step21, height: BeonuxLayout.step21)
            .overlay(
              Circle()
                .strokeBorder(isSelected ? theme.text : theme.edge, lineWidth: isSelected ? 3 : 1)
            )
            .frame(width: BeonuxLayout.visibleControl, height: BeonuxLayout.visibleControl)
            .contentShape(Circle())
        }
        .buttonStyle(.plain)
        .help(Words.say(choice.label))
        .accessibilityLabel("\(Words.say("Colour")), \(Words.say(choice.label))")
        .accessibilityAddTraits(isSelected ? .isSelected : [])
        .accessibilityIdentifier("cal:colour:\(choice.key.isEmpty ? "default" : choice.key)")
      }
    }
  }

  private func beonuxField(
    placeholder: String,
    text: Binding<String>,
    onSubmit: (() -> Void)? = nil
  ) -> some View {
    TextField(placeholder, text: text)
      .textFieldStyle(.plain)
      .font(BeonuxTheme.font(size: 13))
      .foregroundStyle(theme.text)
      .padding(.horizontal, 13)
      .frame(minHeight: 34)
      .background(theme.raised)
      .clipShape(RoundedRectangle(cornerRadius: 13))
      .overlay(RoundedRectangle(cornerRadius: 13).strokeBorder(theme.edge, lineWidth: 1))
      .padding(.vertical, 5)
      .onSubmit { onSubmit?() }
  }

  private func primaryButton(title: String, action: @escaping () -> Void) -> some View {
    Button(action: action) {
      Text(title)
        .font(BeonuxTheme.font(size: 13, weight: .semibold))
        .foregroundStyle(theme.ink)
        .frame(maxWidth: .infinity, minHeight: 34)
    }
    .buttonStyle(
      BeonuxSurfaceButtonStyle(
        background: theme.accent,
        hoverBorder: theme.ink,
        activeBorder: theme.ink,
        cornerRadius: 13
      )
    )
    .padding(.vertical, 5)
  }

  private func secondaryButton(title: String, action: @escaping () -> Void) -> some View {
    Button(action: action) {
      Text(title)
        .font(BeonuxTheme.font(size: 13, weight: .medium))
        .foregroundStyle(theme.text)
        .frame(maxWidth: .infinity, minHeight: 34)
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
    .padding(.vertical, 5)
  }

  private func dangerButton(title: String, action: @escaping () -> Void) -> some View {
    Button(action: action) {
      Text(title)
        .font(BeonuxTheme.font(size: 13, weight: .medium))
        .foregroundStyle(theme.danger)
        .frame(maxWidth: .infinity, minHeight: 34)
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
    .padding(.vertical, 5)
  }

  @ViewBuilder
  private func actionButtons(for draft: EditableEvent) -> some View {
    if draft.isReadOnly {
      secondaryButton(title: Words.say("Done")) {
        store.cancelTopLayer()
      }
    } else if draft.originalId != nil && draft.repeating {
      VStack(spacing: 5) {
        dangerButton(title: Words.say("Delete Only This One")) {
          store.deleteOpenEvent(allOccurrences: false)
        }
        secondaryButton(title: Words.say("Cancel")) {
          store.cancelTopLayer()
        }
        secondaryButton(title: Words.say("Change Only This One")) {
          store.saveOpenEvent(allOccurrences: false)
        }
        primaryButton(title: Words.say("Change All")) {
          store.saveOpenEvent(allOccurrences: true)
        }
      }
    } else {
      HStack(spacing: 8) {
        secondaryButton(title: Words.say("Cancel")) {
          store.cancelTopLayer()
        }
        primaryButton(title: Words.say("Done")) {
          store.saveOpenEvent(allOccurrences: true)
        }
      }
    }
  }

  private func timeStepperRow(
    text: Binding<String>,
    invalid: Binding<Bool>,
    placeholder: String,
    onStep: @escaping (Int) -> Void,
    onCommit: @escaping () -> Void
  ) -> some View {
    HStack(spacing: 5) {
      BeonuxRoundButton(
        systemImage: "minus",
        title: Words.say("A quarter of an hour earlier"),
        theme: theme
      ) {
        onStep(-1)
      }

      TextField(placeholder, text: text)
        .textFieldStyle(.plain)
        .font(BeonuxTheme.font(size: 13))
        .monospacedDigit()
        .foregroundStyle(theme.text)
        .multilineTextAlignment(.center)
        .frame(minHeight: 34)
        .background(theme.raised)
        .clipShape(RoundedRectangle(cornerRadius: 13))
        .overlay(
          RoundedRectangle(cornerRadius: 13)
            .strokeBorder(invalid.wrappedValue ? theme.danger : theme.edge, lineWidth: invalid.wrappedValue ? 3 : 1)
        )
        .onSubmit { onCommit() }

      BeonuxRoundButton(
        systemImage: "plus",
        title: Words.say("A quarter of an hour later"),
        theme: theme
      ) {
        onStep(1)
      }
    }
  }

  private var titleBinding: Binding<String> {
    Binding(
      get: { store.editingEvent?.title ?? "" },
      set: { store.editingEvent?.title = $0 }
    )
  }

  private var placeBinding: Binding<String> {
    Binding(
      get: { store.editingEvent?.place ?? "" },
      set: { store.editingEvent?.place = $0 }
    )
  }

  private var notesBinding: Binding<String> {
    Binding(
      get: { store.editingEvent?.notes ?? "" },
      set: { store.editingEvent?.notes = $0 }
    )
  }

  private func syncTimeFields() {
    guard let draft = store.editingEvent else { return }
    store.fromTimeText = Words.clock(draft.fromMinute)
    store.toTimeText = Words.clock(draft.toMinute)
    store.fromTimeInvalid = false
    store.toTimeInvalid = false
  }

  private func moveStart(day: Int, minute: Int) {
    guard var draft = store.editingEvent else { return }
    draft.fromDay = day
    draft.fromMinute = minute
    let endTotal = day * 1_440 + minute + store.editingDurationMinutes
    let endDay = endTotal >= 0 ? endTotal / 1_440 : (endTotal - 1_439) / 1_440
    draft.toDay = endDay
    draft.toMinute = endTotal - endDay * 1_440
    store.editingEvent = draft
    syncTimeFields()
  }

  private func moveEnd(day: Int, minute: Int) {
    guard var draft = store.editingEvent else { return }
    let startTotal = draft.fromDay * 1_440 + draft.fromMinute
    let requestedTotal = day * 1_440 + minute
    let clampedDuration = max(requestedTotal - startTotal, 0)
    store.editingDurationMinutes = clampedDuration
    let endTotal = startTotal + clampedDuration
    let endDay = endTotal >= 0 ? endTotal / 1_440 : (endTotal - 1_439) / 1_440
    draft.toDay = endDay
    draft.toMinute = endTotal - endDay * 1_440
    store.editingEvent = draft
    syncTimeFields()
  }

  private func stepFromMinute(byQuarters quarters: Int) {
    guard let draft = store.editingEvent else { return }
    let current = Words.parseMinute(store.fromTimeText) ?? draft.fromMinute
    let quarter = quarters > 0 ? current / 15 + 1 : (current + 14) / 15 - 1
    let wrapped = ((quarter % 96) + 96) % 96
    moveStart(day: draft.fromDay, minute: wrapped * 15)
  }

  private func stepToMinute(byQuarters quarters: Int) {
    guard let draft = store.editingEvent else { return }
    let current = Words.parseMinute(store.toTimeText) ?? draft.toMinute
    let quarter = quarters > 0 ? current / 15 + 1 : (current + 14) / 15 - 1
    let wrapped = ((quarter % 96) + 96) % 96
    moveEnd(day: draft.toDay, minute: wrapped * 15)
  }

  private func commitFromTime() {
    guard let draft = store.editingEvent else { return }
    if let parsed = Words.parseMinute(store.fromTimeText) {
      store.fromTimeInvalid = false
      moveStart(day: draft.fromDay, minute: parsed)
    } else {
      store.fromTimeInvalid = true
    }
  }

  private func commitToTime() {
    guard let draft = store.editingEvent else { return }
    if let parsed = Words.parseMinute(store.toTimeText) {
      store.toTimeInvalid = false
      moveEnd(day: draft.toDay, minute: parsed)
    } else {
      store.toTimeInvalid = true
    }
  }
}
