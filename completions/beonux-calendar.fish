# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: GPL-3.0-or-later
complete -c beonux-calendar -n __fish_use_subcommand -a list -d 'Write the events of these days as JSON'
complete -c beonux-calendar -n __fish_use_subcommand -a due -d 'Show a card for what begins now'
complete -c beonux-calendar -n __fish_use_subcommand -a plan -d 'Ask systemd to start that card when the next thing begins'
complete -c beonux-calendar -l help -s h -d 'Show the options'
complete -c beonux-calendar -l help-all -d 'Show all options'
complete -c beonux-calendar -l help-gapplication -d 'Show the options that GTK adds'
