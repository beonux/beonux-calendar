// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

import CoreGraphics

/// Canonical Fibonacci / golden-ratio layout constants formally verified in
/// `proofs/CalendarProofs/Layout.lean`.
public enum BeonuxLayout {
  public static let step1: CGFloat = 1
  public static let step2: CGFloat = 2
  public static let step3: CGFloat = 3
  public static let step5: CGFloat = 5
  public static let step8: CGFloat = 8
  public static let step13: CGFloat = 13
  public static let step21: CGFloat = 21
  public static let step34: CGFloat = 34
  public static let step55: CGFloat = 55
  public static let step89: CGFloat = 89

  /// Side panel width (`F_13`).
  public static let sideWidth: CGFloat = 233
  /// Minimum window width and height (`F_14`).
  public static let minWidth: CGFloat = 377
  public static let minHeight: CGFloat = 377
  /// Responsive narrow breakpoint (`F_15`).
  public static let narrowLimit: CGFloat = 610
  /// Default golden-ratio window dimensions (`F_16 × F_15`).
  public static let defaultWidth: CGFloat = 987
  public static let defaultHeight: CGFloat = 610

  /// Outer body margin and inter-pane gap (`F_7`).
  public static let outerMargin: CGFloat = step13
  public static let paneGap: CGFloat = step13

  /// Trailing safe gutter inside vertical ScrollViews (`F_8 = 21pt`),
  /// proven in Lean (`scroll_content_clears_scrollbar`) to clear macOS 15pt scrollbars with >= 6pt breathing room.
  public static let scrollGutter: CGFloat = step21

  /// Top bar safe inset (`F_9 = 34pt`), proven in Lean (`macos_topbar_clears_traffic_lights`)
  /// to clear the 28pt macOS traffic-light bar.
  public static let macTopSafe: CGFloat = step34

  /// Minimum accessible touch/click target (`34 + 2*5 = 44pt`).
  public static let visibleControl: CGFloat = step34
  public static let hitMargin: CGFloat = step5
  public static let minTarget: CGFloat = 44
}
