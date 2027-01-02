// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

import Foundation

/// Localized text, native macOS clock formatting, and human time-of-day parsing.
public enum Words {
  /// Month names, January first.
  public static let months = [
    "January", "February", "March", "April", "May", "June",
    "July", "August", "September", "October", "November", "December",
  ]

  /// Weekday names, Monday first.
  public static let weekdays = [
    "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday",
  ]

  /// Recurrence labels matching `app/src/edit.rs` and `app/languages/fr.txt`.
  public static let repeats = [
    "Never",
    "Every day",
    "Every week",
    "Every two weeks",
    "Every month on this date",
    "Every month on this weekday",
    "Every year",
    "As it is now",
  ]

  /// French translations synchronized with `app/languages/fr.txt`.
  public static let frenchTable: [String: String] = [
    "Calendar": "Calendrier",
    "January": "janvier",
    "February": "février",
    "March": "mars",
    "April": "avril",
    "May": "mai",
    "June": "juin",
    "July": "juillet",
    "August": "août",
    "September": "septembre",
    "October": "octobre",
    "November": "novembre",
    "December": "décembre",
    "Monday": "lundi",
    "Tuesday": "mardi",
    "Wednesday": "mercredi",
    "Thursday": "jeudi",
    "Friday": "vendredi",
    "Saturday": "samedi",
    "Sunday": "dimanche",
    "All day": "Toute la journée",
    "Event without a title": "Événement sans titre",
    "Open this event": "Ouvrir cet événement",
    "New Event": "Nouvel événement",
    "Nothing on this day.": "Rien ce jour-là.",
    "Found": "Résultats",
    "No event has these words.": "Aucun événement ne contient ces mots.",
    "Month before": "Mois précédent",
    "Next month": "Mois suivant",
    "A quarter of an hour earlier": "Un quart d’heure plus tôt",
    "A quarter of an hour later": "Un quart d’heure plus tard",
    "Never": "Jamais",
    "Every day": "Tous les jours",
    "Every week": "Toutes les semaines",
    "Every two weeks": "Toutes les deux semaines",
    "Every month on this date": "Tous les mois à cette date",
    "Every month on this weekday": "Tous les mois ce jour de la semaine",
    "Every year": "Tous les ans",
    "As it is now": "Sans changement",
    "What is it?": "De quoi s’agit-il\u{00A0}?",
    "First day": "Premier jour",
    "Beginning": "Début",
    "Last day": "Dernier jour",
    "End": "Fin",
    "Last time on": "Dernière fois le",
    "Place": "Lieu",
    "Delete Event": "Supprimer l’événement",
    "Delete All": "Tous les supprimer",
    "From": "Du",
    "Until": "Au",
    "Repeat": "Répéter",
    "Ends on a date": "Avec une date de fin",
    "Notes": "Notes",
    "Cancel": "Annuler",
    "Done": "Terminé",
    "Change All": "Tous les modifier",
    "Change Only This One": "Modifier seulement celui-ci",
    "Delete Only This One": "Supprimer seulement celui-ci",
    "Search": "Rechercher",
    "Your calendar file could not be read. It is kept as calendar-damaged.ics, and a new one begins.":
      "Votre fichier de calendrier est illisible. Il est conservé sous le nom calendar-damaged.ics, et un nouveau fichier est créé.",
    "Saved.": "Enregistré.",
    "Deleted.": "Supprimé.",
    "Undo": "Revenir en arrière",
    "Redo": "Rétablir",
    "Your change could not be saved. Your other events are safe. Try again.":
      "Votre modification n’a pas pu être enregistrée. Vos autres événements sont intacts. Réessayez.",
    "Taken back.": "C’est annulé.",
    "Restored.": "Rétabli.",
    "Add Them": "Les ajouter",
    "There is no event in this file.": "Il n’y a aucun événement dans ce fichier.",
    "Added.": "Ajouté.",
    "The copy is saved.": "La copie est enregistrée.",
    "Choose whether this is for all of them, or only for this one.":
      "Choisissez\u{00A0}: pour tous, ou seulement pour celui-ci.",
    "Calendar files": "Fichiers de calendrier",
    "Close this line": "Fermer cette ligne",
    "Back": "Précédent",
    "Today": "Aujourd’hui",
    "Forward": "Suivant",
    "Day": "Jour",
    "Month": "Mois",
    "Week": "Semaine",
    "Year": "Année",
    "Open a Calendar File": "Ouvrir un fichier de calendrier",
    "Save a Copy": "Enregistrer une copie",
    "App menu": "Menu de l’app",
    "Colour": "Couleur",
    "Default": "Par défaut",
    "Blue": "Bleu",
    "Green": "Vert",
    "Amber": "Ambre",
    "Red": "Rouge",
    "Purple": "Violet",
    "About Calendar": "À propos de Calendrier",
    "Quit Calendar": "Quitter Calendrier",
    "Quick Entry": "Saisie rapide",
    "Duplicate Event": "Dupliquer l’événement",
    "Duplicate": "Dupliquer",
    "Add": "Ajouter",
    "Up Next": "À venir",
    "Now": "Maintenant",
    "In": "Dans",
    "Join": "Rejoindre",
    "Open Window": "Ouvrir la fenêtre",
    "Lunch with Sarah next Friday at 12:30 for 1h": "Déjeuner avec Sarah vendredi prochain à 12h30 pour 1h",
    "Settings…": "Réglages…",
    "Open Settings": "Ouvrir les réglages",
    "Apple Accounts": "Comptes Apple",
    "iCloud Calendars": "Calendriers iCloud",
    "Apple Reminders": "Rappels Apple",
    "Reminders": "Rappels",
    "Display": "Affichage",
    "Secondary Time Zone": "Second fuseau horaire",
    "Off": "Désactivé",
    "Templates": "Modèles",
    "From Template": "Depuis un modèle",
    "Save Template": "Enregistrer le modèle",
    "Template saved.": "Modèle enregistré.",
    "No saved templates yet.": "Aucun modèle enregistré.",
    "iCloud Event": "Événement iCloud",
    "Read-only iCloud Calendar": "Calendrier iCloud en lecture seule",
    "iCloud calendars connected.": "Calendriers iCloud connectés.",
    "Apple Reminders connected.": "Rappels Apple connectés.",
    "Reminder completed.": "Rappel terminé.",
    "Duplicated. Press Done to save the copy.": "Dupliqué. Appuyez sur Terminé pour enregistrer la copie.",
    "Allow Calendar access in System Settings to show iCloud calendars.":
      "Autorisez l’accès au Calendrier dans Réglages Système pour afficher vos calendriers iCloud.",
    "Allow Reminders access in System Settings to show Apple Reminders.":
      "Autorisez l’accès aux Rappels dans Réglages Système pour afficher vos Rappels Apple.",
    "This iCloud event could not be opened.": "Cet événement iCloud n’a pas pu être ouvert.",
    "This Computer": "Cet ordinateur",
    "Default Calendar": "Calendrier par défaut",
    "Alerts & Display": "Alertes et affichage",
    "Meeting Alerts": "Alertes de réunion",
    "Meeting alerts enabled.": "Alertes de réunion activées.",
    "Starts in 2 min": "Commence dans 2 min",
    "Allow Notifications in System Settings for meeting alerts.":
      "Autorisez les notifications dans Réglages Système pour les alertes de réunion.",
  ]

  /// Loaded French translations from `Contents/Resources/fr.txt` merged with macOS menu labels.
  private static let loadedFrench: [String: String] = {
    var table = frenchTable
    if let url = Bundle.main.url(forResource: "fr", withExtension: "txt"),
      let text = try? String(contentsOf: url, encoding: .utf8)
    {
      for rawLine in text.components(separatedBy: .newlines) {
        let line = rawLine.trimmingCharacters(in: .whitespaces)
        guard !line.isEmpty, !line.hasPrefix("#"),
          let divider = line.range(of: " = ")
        else {
          continue
        }
        let key = String(line[..<divider.lowerBound])
        let value = String(line[divider.upperBound...])
        table[key] = value
      }
    }
    return table
  }()

  /// True when the active macOS language prefers French.
  public static func prefersFrench(locale: Locale = .current) -> Bool {
    if let first = Locale.preferredLanguages.first, first.lowercased().hasPrefix("fr") {
      return true
    }
    return locale.identifier.lowercased().hasPrefix("fr")
  }

  /// Translates a UI string into the person's language.
  public static func say(_ text: String, french: Bool = prefersFrench()) -> String {
    guard french else { return text }
    return loadedFrench[text] ?? text
  }

  /// Formats `"This file has N events."` in the person's language.
  public static func fileEventCount(_ count: Int, french: Bool = prefersFrench()) -> String {
    french ? "Événements dans ce fichier\u{00A0}: \(count)." : "This file has \(count) events."
  }

  /// Formats `"N more"` in the person's language.
  public static func moreCount(_ count: Int, french: Bool = prefersFrench()) -> String {
    french ? "\(count) de plus" : "\(count) more"
  }

  /// Formats `"N events"` for accessibility labels.
  public static func eventCount(_ count: Int, french: Bool = prefersFrench()) -> String {
    french ? "\(count) événements" : "\(count) events"
  }

  /// First weekday of the user's macOS calendar (`0` = Monday .. `6` = Sunday).
  public static func firstWeekday(calendar: Foundation.Calendar = .current) -> Int {
    // Foundation uses 1 = Sunday, 2 = Monday .. 7 = Saturday.
    (calendar.firstWeekday + 5) % 7
  }

  /// Detects whether macOS is configured for 12-hour clock display.
  public static func usesTwelveHourClock(locale: Locale = .current) -> Bool {
    let template = DateFormatter.dateFormat(fromTemplate: "j", options: 0, locale: locale) ?? ""
    return template.contains("a")
  }

  /// Formats `"December 2026"`.
  public static func monthTitle(_ day: CivilDay, french: Bool = prefersFrench()) -> String {
    let current = day.parts
    let name = say(months[current.month - 1], french: french)
    return "\(name) \(current.year)"
  }

  /// Formats `"Wednesday"`.
  public static func weekdayName(_ day: CivilDay, french: Bool = prefersFrench()) -> String {
    say(weekdays[day.weekday], french: french)
  }

  /// Formats `"30 December"` or `"December 30"` for US English.
  public static func shortDate(
    _ day: CivilDay,
    french: Bool = prefersFrench(),
    locale: Locale = .current
  ) -> String {
    let current = day.parts
    let monthName = say(months[current.month - 1], french: french)
    if french {
      let suffix = current.day == 1 ? "er" : ""
      return "\(current.day)\(suffix) \(monthName)"
    }
    if locale.identifier.hasPrefix("en_US") {
      return "\(monthName) \(current.day)"
    }
    return "\(current.day) \(monthName)"
  }

  /// Formats `"Wednesday 30 December"`, including the year when different from `today`.
  public static func longDate(
    _ day: CivilDay,
    today: CivilDay,
    french: Bool = prefersFrench(),
    locale: Locale = .current
  ) -> String {
    let yearSuffix = day.parts.year == today.parts.year ? "" : " \(day.parts.year)"
    return "\(weekdayName(day, french: french)) \(shortDate(day, french: french, locale: locale))\(yearSuffix)"
  }

  /// Formats a minute of day (`0..<1440`) as `09:05` or `9:05 am`.
  public static func clock(_ minute: Int, twelveHour: Bool = usesTwelveHourClock()) -> String {
    let clamped = min(max(minute, 0), 1_439)
    let hour = clamped / 60
    let mins = clamped % 60
    if twelveHour {
      let suffix = hour < 12 ? "am" : "pm"
      let displayHour = (hour + 11) % 12 + 1
      return String(format: "%d:%02d %@", displayHour, mins, suffix)
    }
    return String(format: "%02d:%02d", hour, mins)
  }

  /// Formats an occurrence's time span on a given day.
  public static func occurrenceTime(
    _ occurrence: EventOccurrence,
    twelveHour: Bool = usesTwelveHourClock(),
    french: Bool = prefersFrench()
  ) -> String {
    guard !occurrence.allDay, let from = occurrence.fromMinute, let to = occurrence.toMinute else {
      return say("All day", french: french)
    }
    switch (occurrence.startsOnDay, occurrence.endsOnDay) {
    case (true, true) where from == to:
      return clock(from, twelveHour: twelveHour)
    case (true, true):
      return "\(clock(from, twelveHour: twelveHour)) – \(clock(to, twelveHour: twelveHour))"
    case (true, false):
      let formatted = clock(from, twelveHour: twelveHour)
      return french ? "À partir de \(formatted)" : "From \(formatted)"
    case (false, true):
      let formatted = clock(to, twelveHour: twelveHour)
      return french ? "Jusqu’à \(formatted)" : "Until \(formatted)"
    case (false, false):
      return say("All day", french: french)
    }
  }

  /// Display title for an event, falling back when blank.
  public static func displayTitle(_ raw: String, french: Bool = prefersFrench()) -> String {
    let trimmed = raw.trimmingCharacters(in: .whitespacesAndNewlines)
    guard !trimmed.isEmpty else { return say("Event without a title", french: french) }
    return trimmed.components(separatedBy: .newlines).first ?? trimmed
  }

  /// Parses human time input (`9`, `930`, `9:30`, `21h15`, `9.30 pm`) into minutes since midnight.
  public static func parseMinute(_ typed: String) -> Int? {
    let lower = typed.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
    let digits = String(lower.filter(\.isASCII).filter(\.isNumber))
    let suffix = String(
      lower.drop(while: { symbol in
        (symbol.isASCII && symbol.isNumber) || ":.h ".contains(symbol)
      })
    )
    let half: Int?
    switch suffix {
    case "": half = nil
    case "am", "a", "a.m.": half = 0
    case "pm", "p", "p.m.": half = 12
    default: return nil
    }
    let hour: Int
    let minute: Int
    switch digits.count {
    case 1, 2:
      guard let parsedHour = Int(digits) else { return nil }
      hour = parsedHour
      minute = 0
    case 3, 4:
      let splitIndex = digits.index(digits.endIndex, offsetBy: -2)
      guard let parsedHour = Int(digits[..<splitIndex]),
        let parsedMinute = Int(digits[splitIndex...])
      else {
        return nil
      }
      hour = parsedHour
      minute = parsedMinute
    default:
      return nil
    }
    let adjustedHour: Int
    if let offset = half {
      guard (1...12).contains(hour) else { return nil }
      adjustedHour = hour % 12 + offset
    } else {
      adjustedHour = hour
    }
    guard adjustedHour < 24, minute < 60 else { return nil }
    return adjustedHour * 60 + minute
  }
}
