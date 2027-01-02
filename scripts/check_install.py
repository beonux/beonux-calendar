# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Check an installation: the files that belong there and no others. `--gone` checks that none is left."""

import sys
from pathlib import Path

WANTED = {
    "usr/bin/beonux-calendar",
    "usr/lib/systemd/user/beonux-calendar.service",
    "usr/share/applications/org.beonux.Calendar.desktop",
    "usr/share/bash-completion/completions/beonux-calendar",
    "usr/share/doc/beonux-calendar/USER-MANUAL.md",
    "usr/share/doc/beonux-calendar/USER-MANUAL.fr.md",
    "usr/share/fish/vendor_completions.d/beonux-calendar.fish",
    "usr/share/licenses/beonux-calendar/Apache-2.0.txt",
    "usr/share/licenses/beonux-calendar/GPL-3.0-or-later.txt",
    "usr/share/licenses/beonux-calendar/MIT.txt",
    "usr/share/man/man1/beonux-calendar.1",
    "usr/share/man/fr/man1/beonux-calendar.1",
    "usr/share/zsh/site-functions/_beonux-calendar",
}

stage = Path(sys.argv[1])
wanted = set() if "--gone" in sys.argv else WANTED
found = {str(path.relative_to(stage)) for path in stage.rglob("*") if path.is_file()}
if found != wanted:
    raise SystemExit(f"installation: missing {sorted(wanted - found)}, not expected {sorted(found - wanted)}")
print(f"installation: {len(found)} files, as there should be")
