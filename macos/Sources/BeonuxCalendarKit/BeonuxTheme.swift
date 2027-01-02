// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

import AppKit
import SwiftUI

/// Exact WCAG AAA Beonux colour palettes from `beonux-common/look/src/colours.rs`,
/// matching `beonux-calculator/macos/Sources/BeonuxTheme.swift`.
public struct BeonuxTheme: Equatable, Sendable {
  public let page: Color
  public let card: Color
  public let raised: Color
  public let text: Color
  public let quiet: Color
  public let accent: Color
  public let ink: Color
  public let danger: Color
  public let edge: Color
  public let rim: Color
  public let quietNSColor: NSColor
  public let accentNSColor: NSColor
  public let pageNSColor: NSColor

  /// Dark theme (`DUSK`).
  public static let dusk = BeonuxTheme(
    page: colorFromHex(0x0D0D18),
    card: colorFromHex(0x16172A),
    raised: colorFromHex(0x1D1E33),
    text: colorFromHex(0xF1F0F8),
    quiet: colorFromHex(0xB4B4CE),
    accent: colorFromHex(0xACB2FF),
    ink: colorFromHex(0x0D0D18),
    danger: colorFromHex(0xFFA9A3),
    edge: colorFromHex(0x7E80A8),
    rim: Color(red: 168.0 / 255.0, green: 172.0 / 255.0, blue: 230.0 / 255.0, opacity: 0.18),
    quietNSColor: nsColorFromHex(0xB4B4CE),
    accentNSColor: nsColorFromHex(0xACB2FF),
    pageNSColor: nsColorFromHex(0x0D0D18)
  )

  /// Light theme (`PORCELAIN`).
  public static let porcelain = BeonuxTheme(
    page: colorFromHex(0xF2ECE3),
    card: colorFromHex(0xFBF8F3),
    raised: colorFromHex(0xFFFFFF),
    text: colorFromHex(0x2A2320),
    quiet: colorFromHex(0x4A403A),
    accent: colorFromHex(0x3E429A),
    ink: colorFromHex(0xFFFFFF),
    danger: colorFromHex(0x8C1D18),
    edge: colorFromHex(0x85776B),
    rim: Color(red: 74.0 / 255.0, green: 58.0 / 255.0, blue: 46.0 / 255.0, opacity: 0.18),
    quietNSColor: nsColorFromHex(0x4A403A),
    accentNSColor: nsColorFromHex(0x3E429A),
    pageNSColor: nsColorFromHex(0xF2ECE3)
  )

  /// Returns the matching Beonux palette for the active macOS color scheme.
  public static func forScheme(_ colorScheme: ColorScheme) -> BeonuxTheme {
    colorScheme == .dark ? .dusk : .porcelain
  }

  /// Canonical six event colours shared across Linux GTK4 and macOS SwiftUI.
  public static let eventColourChoices: [(key: String, label: String)] = [
    ("", "Default"),
    ("blue", "Blue"),
    ("green", "Green"),
    ("amber", "Amber"),
    ("red", "Red"),
    ("purple", "Purple"),
  ]

  /// Returns the WCAG-tuned swatch colour for an event colour key (empty = theme accent).
  public func eventColor(for key: String) -> Color {
    let dark = self == .dusk
    switch key.lowercased() {
    case "blue": return dark ? colorFromHex(0x7CC4FF) : colorFromHex(0x1D5FA7)
    case "green": return dark ? colorFromHex(0x7CE3A6) : colorFromHex(0x1D6F42)
    case "amber": return dark ? colorFromHex(0xF6C86E) : colorFromHex(0x9A5B00)
    case "red": return dark ? colorFromHex(0xFFA9A3) : colorFromHex(0xA62626)
    case "purple": return dark ? colorFromHex(0xD5A6FF) : colorFromHex(0x6B2FA0)
    default: return accent
    }
  }

  /// Uses `Beonux Sans` when installed on macOS, falling back to the system font.
  public static let hasBeonuxFont: Bool = NSFont(name: "Beonux Sans", size: 13) != nil

  /// Beonux typography helper matching `beonux-calculator`.
  public static func font(size: CGFloat, weight: Font.Weight = .regular) -> Font {
    if hasBeonuxFont {
      return Font.custom("Beonux Sans", size: size).weight(weight)
    }
    return Font.system(size: size, weight: weight)
  }
}

private func colorFromHex(_ hex: UInt32) -> Color {
  let red = Double((hex >> 16) & 0xFF) / 255.0
  let green = Double((hex >> 8) & 0xFF) / 255.0
  let blue = Double(hex & 0xFF) / 255.0
  return Color(red: red, green: green, blue: blue)
}

private func nsColorFromHex(_ hex: UInt32) -> NSColor {
  let red = CGFloat((hex >> 16) & 0xFF) / 255.0
  let green = CGFloat((hex >> 8) & 0xFF) / 255.0
  let blue = CGFloat(hex & 0xFF) / 255.0
  return NSColor(srgbRed: red, green: green, blue: blue, alpha: 1.0)
}

/// The Beonux `b` symbol on a 16×16 grid, matching `beonux-common/look/src/logo.path`.
public struct BeonuxLogoView: View {
  public let color: Color
  public let size: CGFloat

  public init(color: Color, size: CGFloat) {
    self.color = color
    self.size = size
  }

  public var body: some View {
    ZStack {
      BeonuxLogoStem()
        .fill(color)
      BeonuxLogoBowl()
        .fill(color, style: FillStyle(eoFill: true))
    }
    .frame(width: size, height: size)
  }
}

private struct BeonuxLogoStem: Shape {
  func path(in rect: CGRect) -> Path {
    let scaleX = rect.width / 16.0
    let scaleY = rect.height / 16.0
    var path = Path()
    path.addRoundedRect(
      in: CGRect(
        x: rect.minX + 2.504 * scaleX,
        y: rect.minY + 0.48 * scaleY,
        width: 2.225 * scaleX,
        height: 10.655 * scaleY
      ),
      cornerSize: CGSize(width: 1.112 * scaleX, height: 1.112 * scaleY)
    )
    return path
  }
}

private struct BeonuxLogoBowl: Shape {
  func path(in rect: CGRect) -> Path {
    let scaleX = rect.width / 16.0
    let scaleY = rect.height / 16.0
    var path = Path()
    path.addRoundedRect(
      in: CGRect(
        x: rect.minX + 2.504 * scaleX,
        y: rect.minY + 4.526 * scaleY,
        width: 10.992 * scaleX,
        height: 10.993 * scaleY
      ),
      cornerSize: CGSize(width: 4.1 * scaleX, height: 4.1 * scaleY),
      style: .continuous
    )
    path.addRoundedRect(
      in: CGRect(
        x: rect.minX + 4.729 * scaleX,
        y: rect.minY + 6.752 * scaleY,
        width: 6.542 * scaleX,
        height: 6.541 * scaleY
      ),
      cornerSize: CGSize(width: 2.15 * scaleX, height: 2.15 * scaleY),
      style: .continuous
    )
    return path
  }
}

/// Tracks pointer hover without requiring SwiftUI `@State` macro plugins under Command Line Tools.
private final class HoverTracker: ObservableObject {
  @Published var isHovered = false
}

/// Beonux rounded button style matching `beonux-calculator` and `app/src/style.css`.
public struct BeonuxSurfaceButtonStyle: ButtonStyle {
  public let background: Color
  public let hoverBackground: Color
  public let border: Color
  public let hoverBorder: Color
  public let activeBorder: Color
  public let cornerRadius: CGFloat

  public init(
    background: Color,
    hoverBackground: Color? = nil,
    border: Color = .clear,
    hoverBorder: Color,
    activeBorder: Color,
    cornerRadius: CGFloat = 8
  ) {
    self.background = background
    self.hoverBackground = hoverBackground ?? background
    self.border = border
    self.hoverBorder = hoverBorder
    self.activeBorder = activeBorder
    self.cornerRadius = cornerRadius
  }

  public func makeBody(configuration: Configuration) -> some View {
    SurfaceButtonBody(
      label: configuration.label,
      isPressed: configuration.isPressed,
      background: background,
      hoverBackground: hoverBackground,
      border: border,
      hoverBorder: hoverBorder,
      activeBorder: activeBorder,
      cornerRadius: cornerRadius
    )
  }
}

private struct SurfaceButtonBody<Label: View>: View {
  let label: Label
  let isPressed: Bool
  let background: Color
  let hoverBackground: Color
  let border: Color
  let hoverBorder: Color
  let activeBorder: Color
  let cornerRadius: CGFloat
  @StateObject private var hover = HoverTracker()

  var body: some View {
    label
      .background(hover.isHovered ? hoverBackground : background)
      .clipShape(RoundedRectangle(cornerRadius: cornerRadius))
      .overlay(
        RoundedRectangle(cornerRadius: cornerRadius)
          .strokeBorder(
            isPressed ? activeBorder : (hover.isHovered ? hoverBorder : border),
            lineWidth: isPressed ? 2 : 1
          )
      )
      .contentShape(RoundedRectangle(cornerRadius: cornerRadius))
      .onHover { hover.isHovered = $0 }
  }
}

/// Beonux round icon action button (34pt visible circle inside a 44pt hit target).
public struct BeonuxRoundButton: View {
  public let systemImage: String
  public let title: String
  public let theme: BeonuxTheme
  public let perform: () -> Void
  @StateObject private var hover = HoverTracker()

  public init(
    systemImage: String,
    title: String,
    theme: BeonuxTheme,
    perform: @escaping () -> Void
  ) {
    self.systemImage = systemImage
    self.title = title
    self.theme = theme
    self.perform = perform
  }

  public var body: some View {
    Button(action: perform) {
      Image(systemName: systemImage)
        .font(.system(size: 15, weight: .medium))
        .foregroundStyle(theme.text)
        .frame(width: 34, height: 34)
        .background(hover.isHovered ? theme.raised : Color.clear)
        .clipShape(Circle())
        .frame(width: 44, height: 44)
        .contentShape(Circle())
    }
    .buttonStyle(.plain)
    .onHover { hover.isHovered = $0 }
    .help(title)
    .accessibilityLabel(title)
  }
}

/// Beonux round icon toggle button (34pt visible circle inside a 44pt hit target).
public struct BeonuxRoundToggle: View {
  public let systemImage: String
  public let title: String
  public let isActive: Bool
  public let theme: BeonuxTheme
  public let perform: () -> Void
  @StateObject private var hover = HoverTracker()

  public init(
    systemImage: String,
    title: String,
    isActive: Bool,
    theme: BeonuxTheme,
    perform: @escaping () -> Void
  ) {
    self.systemImage = systemImage
    self.title = title
    self.isActive = isActive
    self.theme = theme
    self.perform = perform
  }

  public var body: some View {
    Button(action: perform) {
      Image(systemName: systemImage)
        .font(.system(size: 15, weight: .medium))
        .foregroundStyle(isActive ? theme.ink : theme.text)
        .frame(width: 34, height: 34)
        .background(background)
        .clipShape(Circle())
        .frame(width: 44, height: 44)
        .contentShape(Circle())
    }
    .buttonStyle(.plain)
    .onHover { hover.isHovered = $0 }
    .help(title)
    .accessibilityLabel(title)
    .accessibilityAddTraits(isActive ? .isSelected : [])
  }

  private var background: Color {
    if isActive { return theme.accent }
    if hover.isHovered { return theme.raised }
    return .clear
  }
}

/// One row of the Beonux `b` popover menu, matching `beonux-calculator` and `beonux-common/look/src/menu.rs`.
public struct BeonuxMenuRow: View {
  public let systemImage: String
  public let title: String
  public let shortcut: String
  public let theme: BeonuxTheme
  public let isDisabled: Bool
  public let isChecked: Bool
  public let perform: () -> Void
  @StateObject private var hover = HoverTracker()

  public init(
    systemImage: String,
    title: String,
    shortcut: String,
    theme: BeonuxTheme,
    isDisabled: Bool = false,
    isChecked: Bool = false,
    perform: @escaping () -> Void
  ) {
    self.systemImage = systemImage
    self.title = title
    self.shortcut = shortcut
    self.theme = theme
    self.isDisabled = isDisabled
    self.isChecked = isChecked
    self.perform = perform
  }

  public var body: some View {
    Button(action: perform) {
      HStack(spacing: 13) {
        Image(systemName: isChecked ? "checkmark" : systemImage)
          .font(.system(size: 14, weight: isChecked ? .semibold : .medium))
          .foregroundStyle(isChecked ? theme.accent : (isDisabled ? theme.quiet : theme.text))
          .frame(width: 18)
        Text(title)
          .font(BeonuxTheme.font(size: 13))
        Spacer(minLength: 13)
        if !shortcut.isEmpty {
          Text(shortcut)
            .font(BeonuxTheme.font(size: 11))
            .foregroundStyle(theme.quiet)
        }
      }
      .foregroundStyle(isDisabled ? theme.quiet : theme.text)
      .padding(.horizontal, 13)
      .frame(minHeight: 34)
      .background(hover.isHovered && !isDisabled ? theme.raised : Color.clear)
      .clipShape(RoundedRectangle(cornerRadius: 8))
      .contentShape(RoundedRectangle(cornerRadius: 8))
    }
    .buttonStyle(.plain)
    .disabled(isDisabled)
    .onHover { hover.isHovered = $0 }
  }
}

/// Configures native macOS window chrome to match `beonux-calculator` (transparent hidden titlebar + drag background).
public struct BeonuxWindowChrome: NSViewRepresentable {
  public let backgroundColor: NSColor

  public init(backgroundColor: NSColor) {
    self.backgroundColor = backgroundColor
  }

  public func makeNSView(context: Context) -> NSView {
    NSView(frame: .zero)
  }

  public func updateNSView(_ view: NSView, context: Context) {
    DispatchQueue.main.async {
      guard let window = view.window else { return }
      window.titlebarAppearsTransparent = true
      window.titleVisibility = .hidden
      window.isMovableByWindowBackground = true
      window.backgroundColor = backgroundColor
    }
  }
}
