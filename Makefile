.PHONY: licences app install uninstall macos macos-test macos-bundle macos-pkg macos-install macos-uninstall check window test bench fuzz coverage lean anneal complexity dependencies quick verify-install

DESTDIR ?=
PREFIX ?= /usr

app:
	@cargo build --release --locked -p beonux-calendar

install: app
	@install -Dm0755 target/release/beonux-calendar "$(DESTDIR)$(PREFIX)/bin/beonux-calendar"
	@install -Dm0644 share/org.beonux.Calendar.desktop "$(DESTDIR)$(PREFIX)/share/applications/org.beonux.Calendar.desktop"
	@install -Dm0644 -t "$(DESTDIR)$(PREFIX)/lib/systemd/user" share/beonux-calendar.service
	@sed -i 's|^ExecStart=/usr/bin/|ExecStart=$(PREFIX)/bin/|' "$(DESTDIR)$(PREFIX)/lib/systemd/user/beonux-calendar.service"
	@install -Dm0644 man/beonux-calendar.1 "$(DESTDIR)$(PREFIX)/share/man/man1/beonux-calendar.1"
	@install -Dm0644 -t "$(DESTDIR)$(PREFIX)/share/man/fr/man1" man/fr/beonux-calendar.1
	@install -Dm0644 docs/USER-MANUAL.md "$(DESTDIR)$(PREFIX)/share/doc/beonux-calendar/USER-MANUAL.md"
	@install -Dm0644 docs/USER-MANUAL.fr.md "$(DESTDIR)$(PREFIX)/share/doc/beonux-calendar/USER-MANUAL.fr.md"
	@install -Dm0644 -t "$(DESTDIR)$(PREFIX)/share/licenses/beonux-calendar" LICENSES/GPL-3.0-or-later.txt LICENSES/MIT.txt LICENSES/Apache-2.0.txt
	@install -Dm0644 completions/beonux-calendar.bash "$(DESTDIR)$(PREFIX)/share/bash-completion/completions/beonux-calendar"
	@install -Dm0644 completions/beonux-calendar.fish "$(DESTDIR)$(PREFIX)/share/fish/vendor_completions.d/beonux-calendar.fish"
	@install -Dm0644 completions/_beonux-calendar "$(DESTDIR)$(PREFIX)/share/zsh/site-functions/_beonux-calendar"

uninstall:
	@rm -f "$(DESTDIR)$(PREFIX)/bin/beonux-calendar" \
		"$(DESTDIR)$(PREFIX)/share/applications/org.beonux.Calendar.desktop" \
		"$(DESTDIR)$(PREFIX)/lib/systemd/user/beonux-calendar.service" \
		"$(DESTDIR)$(PREFIX)/share/man/man1/beonux-calendar.1" \
		"$(DESTDIR)$(PREFIX)/share/man/fr/man1/beonux-calendar.1" \
		"$(DESTDIR)$(PREFIX)/share/doc/beonux-calendar/USER-MANUAL.md" \
		"$(DESTDIR)$(PREFIX)/share/doc/beonux-calendar/USER-MANUAL.fr.md" \
		"$(DESTDIR)$(PREFIX)/share/bash-completion/completions/beonux-calendar" \
		"$(DESTDIR)$(PREFIX)/share/fish/vendor_completions.d/beonux-calendar.fish" \
		"$(DESTDIR)$(PREFIX)/share/zsh/site-functions/_beonux-calendar"
	@rm -f "$(DESTDIR)$(PREFIX)/share/licenses/beonux-calendar/GPL-3.0-or-later.txt" \
		"$(DESTDIR)$(PREFIX)/share/licenses/beonux-calendar/MIT.txt" \
		"$(DESTDIR)$(PREFIX)/share/licenses/beonux-calendar/Apache-2.0.txt"
	@# A folder goes only when it is empty: what somebody else put there stays.
	@rmdir "$(DESTDIR)$(PREFIX)/share/licenses/beonux-calendar" 2>/dev/null || true
	@rmdir "$(DESTDIR)$(PREFIX)/share/doc/beonux-calendar" 2>/dev/null || true

# Native macOS app backed by the safe Rust core engine.
macos: macos-bundle

macos-test:
	@cargo build --locked -p beonux-calendar-bridge
	@BEONUX_CALENDAR_ENGINE="$(CURDIR)/target/debug/beonux-calendar-engine" \
		swift test --package-path macos

macos-bundle:
	@bash scripts/macos_bundle.sh

macos-pkg:
	@bash scripts/macos_pkg.sh

macos-install: macos
	@install -d "$(DESTDIR)/Applications"
	@rm -rf "$(DESTDIR)/Applications/Beonux Calendar.app"
	@cp -R "dist/Beonux Calendar.app" "$(DESTDIR)/Applications/Beonux Calendar.app"

macos-uninstall:
	@rm -rf "$(DESTDIR)/Applications/Beonux Calendar.app"

# What is installed, the manual page against the help of the program, and that nothing is left behind.
verify-install:
	@rm -rf target/stage
	@$(MAKE) --no-print-directory install DESTDIR="$(CURDIR)/target/stage" PREFIX=/usr
	@python3 -I scripts/check_install.py target/stage
	@python3 -I scripts/check_manual.py man/beonux-calendar.1 target/stage/usr/bin/beonux-calendar --help-all
	@python3 -I scripts/check_manual.py man/fr/beonux-calendar.1 target/stage/usr/bin/beonux-calendar --help-all
	@python3 -I scripts/check_completions.py target/stage/usr/bin/beonux-calendar
	@home=$$(mktemp -d); trap 'rm -rf "$$home"' EXIT; \
		out=$$(HOME="$$home" XDG_DATA_HOME="$$home/data" XDG_CONFIG_HOME="$$home/config" XDG_STATE_HOME="$$home/state" XDG_CACHE_HOME="$$home/cache" LC_ALL=C.UTF-8 target/stage/usr/bin/beonux-calendar list); \
		test "$$out" = "[]" && \
		HOME="$$home" XDG_DATA_HOME="$$home/data" XDG_CONFIG_HOME="$$home/config" XDG_STATE_HOME="$$home/state" XDG_CACHE_HOME="$$home/cache" LC_ALL=C.UTF-8 target/stage/usr/bin/beonux-calendar plan && \
		test -z "$$(find "$$home" -mindepth 1)"
	@touch target/stage/usr/share/licenses/beonux-calendar/of-somebody-else
	@$(MAKE) --no-print-directory uninstall DESTDIR="$(CURDIR)/target/stage" PREFIX=/usr
	@rm target/stage/usr/share/licenses/beonux-calendar/of-somebody-else # it stayed, or this fails
	@$(MAKE) --no-print-directory uninstall DESTDIR="$(CURDIR)/target/stage" PREFIX=/usr
	@python3 -I scripts/check_install.py target/stage --gone
	@test ! -e target/stage/usr/share/licenses/beonux-calendar

# What takes a second, before each commit.
quick:
	@cargo fmt --all --check
	@python3 scripts/check_names.py
	@python3 -I scripts/check_links.py
	@python3 -I scripts/check_form.py
	@python3 -I scripts/check_versions.py
	@python3 -I scripts/dependency_check.py

check: dependencies
	@python3 scripts/check_names.py
	@python3 -I scripts/check_links.py
	@python3 -I scripts/check_versions.py
	@python3 scripts/check_unsafe.py
	@python3 -B -m unittest discover -q -s tests
	@cargo fmt --all --check
	@cargo fmt --manifest-path fuzz/Cargo.toml -- --check
	@cargo clippy --locked --all-targets -- -D warnings
	@cargo clippy --manifest-path fuzz/Cargo.toml --locked -- -D warnings
	@cargo test --locked

# The window. Needs Linux, GTK 4.16 or later and xvfb, for a screen that nobody sees.
window:
	@cargo clippy --locked -p beonux-calendar --all-targets -- -D warnings
	@GDK_BACKEND=x11 GSK_RENDERER=cairo GSETTINGS_BACKEND=memory GTK_A11Y=none LC_ALL=C.UTF-8 \
		xvfb-run -a cargo test --locked -p beonux-calendar

test: check

# Each benchmark has a limit and fails above it.
bench:
	@cargo bench --locked --bench pages

# Fails when a region of the code never runs in a test. Needs the llvm-tools of Rust (rustup component add llvm-tools).
coverage:
	@python3 scripts/coverage_rust.py beonux-calendar-core

# Random files and rhythms. Needs cargo-fuzz and nightly Rust. `make check` replays what was found.
fuzz:
	@for target in files repeats lines; do \
		cargo +nightly fuzz run -a $$target -- -max_total_time=20 -max_len=1500 -timeout=5 || exit 1; \
	done

lean:
	@! grep -rnwE "sorry|admit|axiom|native_decide" proofs --include="*.lean" --exclude-dir=.lake
	@PATH="$$HOME/.elan/bin:$$PATH" bash -c "cd proofs && lake build"

# What is proved about the compiled Rust, checked by Anneal.
anneal:
	@cargo anneal verify --request proofs/anneal/due.json
	@cargo anneal verify --request proofs/anneal/overlap.json

# It needs rust-code-analysis-cli 0.0.25.
complexity:
	@python3 -I scripts/complexity_check.py

# Each package from elsewhere has a reason in docs/DEPENDENCIES.md, and the lock files name no more than before.
dependencies:
	@python3 -I scripts/dependency_check.py

# Every file names its licence. It needs reuse 6.3.0.
licences:
	@reuse lint --quiet
