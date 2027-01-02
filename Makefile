.PHONY: app install uninstall macos macos-test macos-bundle macos-pkg macos-install macos-uninstall check window test bench fuzz coverage lean complexity

DESTDIR ?=
PREFIX ?= /usr

app:
	@cargo build --release --locked -p beonux-calendar

install: app
	@install -d "$(DESTDIR)$(PREFIX)/bin" "$(DESTDIR)$(PREFIX)/share/applications"
	@install -m0755 target/release/beonux-calendar "$(DESTDIR)$(PREFIX)/bin/beonux-calendar"
	@install -m0644 share/org.beonux.Calendar.desktop "$(DESTDIR)$(PREFIX)/share/applications/org.beonux.Calendar.desktop"

uninstall:
	@rm -f "$(DESTDIR)$(PREFIX)/bin/beonux-calendar" \
		"$(DESTDIR)$(PREFIX)/share/applications/org.beonux.Calendar.desktop"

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

check:
	@python3 scripts/check_names.py
	@python3 -I scripts/check_links.py
	@python3 -I scripts/check_versions.py
	@python3 scripts/check_unsafe.py
	@python3 -m unittest discover -q -s tests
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
	@for target in files repeats; do \
		cargo +nightly fuzz run -a $$target -- -max_total_time=20 -max_len=1500 -timeout=5 || exit 1; \
	done

lean:
	@! grep -rnwE "sorry|admit|axiom|native_decide" proofs --include="*.lean" --exclude-dir=.lake
	@PATH="$$HOME/.elan/bin:$$PATH" bash -c "cd proofs && lake build"

# It needs rust-code-analysis-cli 0.0.25.
complexity:
	@python3 -I scripts/complexity_check.py
