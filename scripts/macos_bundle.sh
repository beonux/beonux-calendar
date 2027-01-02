#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
#
# Build and assemble dist/Beonux Calendar.app on macOS.
set -euo pipefail

cd "$(dirname "$0")/.."
version=$(python3 -I scripts/check_versions.py --print)
out_dir="${1:-dist}"
bundle="$out_dir/Beonux Calendar.app"

cargo_target="${CARGO_TARGET_DIR:-target}"
swift_flags=()
if [ -n "${SWIFT_SCRATCH_PATH:-}" ]; then
    swift_flags+=(--scratch-path "$SWIFT_SCRATCH_PATH")
fi
if [ "${SWIFT_DISABLE_SANDBOX:-0}" = "1" ]; then
    swift_flags+=(--disable-sandbox)
fi

cargo build --release --locked -p beonux-calendar-bridge
swift build -c release --package-path macos ${swift_flags[@]+"${swift_flags[@]}"}

swift_bin=$(swift build -c release --package-path macos ${swift_flags[@]+"${swift_flags[@]}"} --show-bin-path)
rm -rf "$bundle"
mkdir -p "$bundle/Contents/MacOS" "$bundle/Contents/Helpers" "$bundle/Contents/Resources"

install -m0755 "$swift_bin/BeonuxCalendar" "$bundle/Contents/MacOS/BeonuxCalendar"
install -m0755 "$cargo_target/release/beonux-calendar-engine" "$bundle/Contents/Helpers/beonux-calendar-engine"
install -m0644 macos/Info.plist "$bundle/Contents/Info.plist"
install -m0644 macos/PrivacyInfo.xcprivacy "$bundle/Contents/Resources/PrivacyInfo.xcprivacy"
install -m0644 app/languages/fr.txt "$bundle/Contents/Resources/fr.txt"
install -m0644 LICENSES/MIT.txt "$bundle/Contents/Resources/LICENSE-MIT.txt"
install -m0644 LICENSES/Apache-2.0.txt "$bundle/Contents/Resources/LICENSE-APACHE.txt"

icon_cache_flags=()
if [ -n "${CLANG_MODULE_CACHE_PATH:-}" ]; then
    icon_cache_flags+=(-module-cache-path "$CLANG_MODULE_CACHE_PATH")
fi
swift ${icon_cache_flags[@]+"${icon_cache_flags[@]}"} scripts/macos_icon.swift "$bundle/Contents/Resources/AppIcon.icns"

if command -v codesign > /dev/null 2>&1; then
    identity="${CODESIGN_IDENTITY:--}"
    sign_flags=(--force --sign "$identity")
    if [ "$identity" != "-" ]; then
        sign_flags+=(--options runtime --timestamp)
    fi
    codesign "${sign_flags[@]}" --entitlements macos/BeonuxCalendarEngine.entitlements \
        "$bundle/Contents/Helpers/beonux-calendar-engine"
    codesign "${sign_flags[@]}" --entitlements macos/BeonuxCalendar.entitlements "$bundle"
fi

echo "bundled: $bundle ($version)"
