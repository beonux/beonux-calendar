# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: GPL-3.0-or-later
_beonux_calendar() {
    COMPREPLY=()
    local word=${COMP_WORDS[COMP_CWORD]}
    mapfile -t COMPREPLY < <(compgen -W 'list due plan -h --help --help-all --help-gapplication' -- "$word")
}
complete -o default -F _beonux_calendar beonux-calendar
