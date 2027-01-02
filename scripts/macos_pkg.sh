#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
#
# Build a Mac App Store installer package (.pkg) from dist/Beonux Calendar.app.
#
#   CODESIGN_IDENTITY="3rd Party Mac Developer Application: ..." \
#   INSTALLER_IDENTITY="3rd Party Mac Developer Installer: ..." \
#   bash scripts/macos_pkg.sh
set -euo pipefail

cd "$(dirname "$0")/.."
version=$(python3 -I scripts/check_versions.py --print)
out_dir="${1:-dist}"
bundle="$out_dir/Beonux Calendar.app"
package="$out_dir/Beonux-Calendar-$version.pkg"

bash scripts/macos_bundle.sh "$out_dir"
codesign --verify --deep --strict "$bundle"

product_flags=(--component "$bundle" /Applications)
if [ -n "${INSTALLER_IDENTITY:-}" ]; then
    product_flags+=(--sign "$INSTALLER_IDENTITY")
fi

productbuild "${product_flags[@]}" "$package"
echo "packaged: $package"
