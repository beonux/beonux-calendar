<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Development (beonux-calendar)

| Command | What it does | Needs |
| :--- | :--- | :--- |
| `make check` | Names, format, lint, tests of the rules, and what the fuzzer kept | Rust, Python |
| `make window` | Uses the app as a person would, on a screen that nobody sees | Linux, GTK 4.16 or later, xvfb |
| `make macos` | Builds the native macOS SwiftUI app and Rust core engine | macOS 14+, Rust, Swift (Xcode CLT) |
| `make macos-test` | Runs the macOS Swift tests against the Rust core engine | macOS 14+, Rust, Swift (Xcode CLT) |
| `make macos-bundle` | Assembles `dist/Beonux Calendar.app` with `.ics` file association | macOS 14+, Rust, Swift (Xcode CLT) |
| `make bench` | Fails when a limit of time is passed | Rust |
| `make coverage` | Names each region of `core` that no test reaches | the llvm-tools of Rust |
| `make lean` | Checks the proofs | the Lean toolchain in `proofs/lean-toolchain` |
| `make fuzz` | Sends random files and rhythms | cargo-fuzz, nightly Rust |
| `make install DESTDIR=...` | Builds the app and puts it into a system tree | as `make window` |

[Architecture](docs/ARCHITECTURE.md) says how the parts fit together, the [threat model](docs/THREAT_MODEL.md) what they protect against, [the design](docs/DESIGN.md) why the app is as it is, and [AGENTS.md](AGENTS.md) has the rules of the repository.
