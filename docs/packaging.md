<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# For those who package Calendar

This page is for the maintainers of a distribution. Calendar has no release yet, and nobody packages it but [beonux-core](https://github.com/beonux/beonux-core/blob/main/packages/beonux-calendar/PKGBUILD), whose recipe you may copy.

## Licence

The app is under `GPL-3.0-or-later`, the scripts under the licence that each of them names. `reuse lint` passes. The programs contain Rust crates of others: the list of parts beside each release (`beonux-calendar-VERSION.spdx.json`) names each one with its licence and checksum. `deny.toml` says which licences may come in.

## What It Needs

- On Linux, to build: Rust 1.92 or later, `make`, GTK 4.16 or later (`libgtk-4-dev`, `gtk4`). To run: GTK 4.
- On macOS, to build: macOS 14 or later, Rust 1.85 or later, and Swift (Xcode Command Line Tools). The native app in `macos/` uses only Apple system frameworks and the safe Rust core engine (`beonux-calendar-engine`), with no GTK or third-party dependencies. Run `make macos-bundle` to build `dist/Beonux Calendar.app`.

The Linux window needs Rust 1.92 because of its GTK crates. A newer Rust is asked for only with a new version, and the changelog says so.

## Build without a Network

A release has two archives: the source, and `-crates` with every crate it needs. Unpack both in the same folder: the second one puts `vendor/` and `.cargo/config.toml` into the source.

```sh
tar xf beonux-calendar-VERSION.tar.gz
tar xf beonux-calendar-VERSION-crates.tar.gz
cd beonux-calendar-VERSION
make install DESTDIR="$PWD/package" PREFIX=/usr
```

`Cargo.lock` is in the source, and every build uses `--locked`. One crate, [beonux-common](https://github.com/beonux/beonux-common), comes from Git at a fixed commit until the family is on crates.io; the archive holds it as well. To make the same archives from Git: `scripts/release.sh beonux-calendar source`.

## What It Installs

| File | What It Is |
| :--- | :--- |
| `PREFIX/bin/beonux-calendar` | the program |
| `PREFIX/share/applications/org.beonux.Calendar.desktop` | the entry for the launcher |

`make uninstall` takes the same `DESTDIR` and `PREFIX`, and removes exactly these. The events are in `beonux-calendar/calendar.ics` in the person's data folder, normally `~/.local/share`. Removing the package leaves that file. The app needs no network, no service and no right of its own.

## Tests

`make check` runs the lint and the tests, `make window` uses the app on a screen that nobody sees (it needs `xvfb`). [DEVELOPMENT.md](../DEVELOPMENT.md) lists the rest.

## Check What You Got

`SHA256SUMS` lies beside each release. The files are attested by GitHub, so this says which commit and which workflow made them:

```sh
gh attestation verify beonux-calendar-VERSION.tar.gz --repo beonux/beonux-calendar
```

## Problems

Please report a fault of the package itself to your distribution, and one of the app to [the issues](https://github.com/beonux/beonux-calendar/issues). [SECURITY.md](../SECURITY.md) says how to report a vulnerability, and how soon you get an answer.
