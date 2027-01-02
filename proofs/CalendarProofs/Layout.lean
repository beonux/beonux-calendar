-- SPDX-License-Identifier: GPL-3.0-or-later

/-! # Golden ratio spacing, safe margins, and non-bleeding layout proofs

A formal model of the Beonux Calendar layout constants shared across Linux (`app/src/style.css`,
`beonux-common/look/src/style.css`) and macOS (`macos/Sources/BeonuxCalendarKit/BeonuxLayout.swift`).
Every spacing and sizing token is a Fibonacci step, every scrollable container reserves a safe
trailing gutter so controls never bleed into the vertical scrollbar, and every layout mode tiles
the window without overlap or clipping. -/

namespace Calendar.Layout

/-- Fibonacci sequence defining the Beonux golden spacing scale. -/
def fib : Nat → Nat
  | 0 => 0
  | 1 => 1
  | n + 2 => fib (n + 1) + fib n

/-- Canonical Beonux golden-ratio layout constants (in points / CSS pixels). -/
def step1 : Nat := 1
def step2 : Nat := 2
def step3 : Nat := 3
def step5 : Nat := 5
def step8 : Nat := 8
def step13 : Nat := 13
def step21 : Nat := 21
def step34 : Nat := 34
def step55 : Nat := 55
def step89 : Nat := 89
def sideWidth : Nat := 233
def minWidth : Nat := 377
def narrowLimit : Nat := 610
def defaultWidth : Nat := 987
def defaultHeight : Nat := 610

/-- Outer window body margin and inter-pane gap. -/
def outerMargin : Nat := step13
def paneGap : Nat := step13

/-- Safe trailing gutter inside vertical ScrollViews (strictly clears 15pt macOS scrollbars). -/
def scrollGutter : Nat := step21

/-- macOS classic vertical scrollbar maximum width. -/
def maxScrollbarWidth : Nat := 15

/-- macOS hidden-titlebar top safe inset (clears 28pt traffic-light buttons). -/
def macTopSafe : Nat := step34
def macTrafficLightHeight : Nat := 28

/-- Minimum accessible touch/click target (`34pt` visible + `5pt` outer hit border on each side). -/
def visibleControl : Nat := step34
def hitMargin : Nat := step5
def minTouchTarget : Nat := 44

/-- Every canonical layout constant is an exact Fibonacci number. -/
theorem golden_constants_are_fibonacci :
    fib 2 = step1 ∧
    fib 3 = step2 ∧
    fib 4 = step3 ∧
    fib 5 = step5 ∧
    fib 6 = step8 ∧
    fib 7 = step13 ∧
    fib 8 = step21 ∧
    fib 9 = step34 ∧
    fib 10 = step55 ∧
    fib 11 = step89 ∧
    fib 13 = sideWidth ∧
    fib 14 = minWidth ∧
    fib 15 = narrowLimit ∧
    fib 16 = defaultWidth := by
  decide

/-- Golden additive identities across window breakpoints and golden steps. -/
theorem window_partition_identities :
    minWidth + narrowLimit = defaultWidth ∧
    sideWidth + minWidth = narrowLimit ∧
    step13 + step21 = step34 ∧
    step21 + step34 = step55 ∧
    step34 + step55 = step89 := by
  decide

/-- No-bleed scrollbar theorem: inside any scroll viewport of width `viewport ≥ sideWidth`,
reserving `scrollGutter = 21` leaves every child strictly left of the scrollbar `[viewport - bar, viewport)`
for any scrollbar width `bar ≤ 15`, with at least `6pt` of clean breathing space and positive content width. -/
theorem scroll_content_clears_scrollbar (viewport bar : Nat)
    (hView : sideWidth ≤ viewport) (hBar : bar ≤ maxScrollbarWidth) :
    let contentWidth := viewport - scrollGutter
    contentWidth > 0 ∧
    contentWidth + 6 ≤ viewport - bar ∧
    contentWidth ≤ viewport - bar := by
  dsimp [sideWidth, scrollGutter, step21, maxScrollbarWidth] at *
  omega

/-- Wide layout tiling theorem: for any wide window `W ≥ 610`, the primary calendar pane and
the `233pt` side panel tile `[0, W)` with exact `13pt` outer margins and `13pt` gap, zero overlap,
and positive width for both panes. -/
theorem wide_layout_tiles_without_overlap (width : Nat) (hWide : narrowLimit ≤ width) :
    let primaryWidth := width - 2 * outerMargin - paneGap - sideWidth
    primaryWidth ≥ 338 ∧
    outerMargin + primaryWidth + paneGap + sideWidth + outerMargin = width := by
  dsimp [narrowLimit, outerMargin, paneGap, step13, sideWidth] at *
  omega

/-- Narrow layout safe-margin theorem: for any narrow window `W ≥ 377`, an editor or stacked
pane inside `13pt` horizontal margins has width `≥ 351` and never overflows `[0, W)`. -/
theorem narrow_pane_fits_with_safe_margins (width : Nat) (hMin : minWidth ≤ width) :
    let innerWidth := width - 2 * outerMargin
    innerWidth ≥ 351 ∧
    outerMargin + innerWidth + outerMargin = width := by
  dsimp [minWidth, outerMargin, step13] at *
  omega

/-- macOS traffic-light clearance theorem: top bar controls starting at `y = 34` never overlap
the macOS traffic-light buttons occupying `[0, 28)`. -/
theorem macos_topbar_clears_traffic_lights :
    macTrafficLightHeight < macTopSafe ∧ macTopSafe - macTrafficLightHeight = 6 := by
  decide

/-- Touch/click target theorem: a `34pt` visible control with `5pt` hit margin on each side
meets the `44pt` minimum target size. -/
theorem control_meets_minimum_touch_target :
    visibleControl + 2 * hitMargin = minTouchTarget := by
  decide

/-- Week column lane-bounds theorem: for any day column width `W ≥ 44`, lane count `lanes ≥ 1`,
and zero-based lane index `lane < lanes`, a block of width `W / lanes` stays strictly inside `[0, W]`. -/
theorem week_lane_block_fits_inside_column (width lane lanes : Nat)
    (_hLanes : 0 < lanes) (hLane : lane < lanes) :
    let blockWidth := width / lanes
    lane * blockWidth + blockWidth ≤ width := by
  dsimp
  have hSucc : lane + 1 ≤ lanes := Nat.succ_le_of_lt hLane
  have hMul : (lane + 1) * (width / lanes) ≤ lanes * (width / lanes) :=
    Nat.mul_le_mul_right (width / lanes) hSucc
  have hDiv : lanes * (width / lanes) ≤ width := Nat.mul_div_le width lanes
  have hRewrite : lane * (width / lanes) + width / lanes = (lane + 1) * (width / lanes) := by
    rw [Nat.add_mul, Nat.one_mul]
  rw [hRewrite]
  exact Nat.le_trans hMul hDiv

/-- Month cell row-height theorem: when a cell height `h ≥ 34 + 8 + 21 = 63`, at least one
event line of height `21` fits below the `34pt` day header and `8pt` padding. -/
theorem month_cell_fits_event_line (rowHeight : Nat)
    (hTall : step34 + step8 + step21 ≤ rowHeight) :
    (rowHeight - step34 - step8) / step21 ≥ 1 := by
  dsimp [step34, step8, step21] at *
  omega

end Calendar.Layout
