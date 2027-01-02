# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: GPL-3.0-or-later
# Cargo strips the programs, so there is nothing for a package of symbols.
%global debug_package %{nil}

Name:           beonux-calendar
Version:        0.0.1
Release:        1%{?dist}
Summary:        A calendar in one file on this computer
License:        GPL-3.0-or-later AND (MIT OR Apache-2.0)
URL:            https://github.com/beonux/beonux-calendar
Source0:        %{url}/releases/download/v%{version}/%{name}-%{version}.tar.gz
Source1:        %{url}/releases/download/v%{version}/%{name}-%{version}-crates.tar.gz
ExclusiveArch:  x86_64 aarch64

BuildRequires:  cargo >= 1.92
BuildRequires:  gcc
BuildRequires:  make
BuildRequires:  python3
BuildRequires:  pkgconfig(gtk4) >= 4.16

%description
Calendar shows a month or a week, and keeps the events in one ordinary
calendar file. A command gives the events of some days to other programs as
JSON.

%prep
%setup -q
# The crates come after the source, because both bring a .cargo/config.toml.
tar -C .. -xf %{SOURCE1}

%build
export CARGO_NET_OFFLINE=true RUSTFLAGS="--remap-path-prefix=$PWD=/usr/src/%{name}"
make app PREFIX=%{_prefix}

%check
export CARGO_NET_OFFLINE=true RUSTFLAGS="--remap-path-prefix=$PWD=/usr/src/%{name}"
cargo test --frozen

%install
export CARGO_NET_OFFLINE=true RUSTFLAGS="--remap-path-prefix=$PWD=/usr/src/%{name}"
make install PREFIX=%{_prefix} DESTDIR=%{buildroot}
# Most crates ask that their licence goes along with the program.
python3 -I scripts/crate_licences.py > %{buildroot}%{_datadir}/licenses/%{name}/crates.txt

%post
%systemd_user_post beonux-calendar.service

%preun
%systemd_user_preun beonux-calendar.service

%files
%license %{_datadir}/licenses/%{name}
%{_bindir}/beonux-calendar
%{_userunitdir}/beonux-calendar.service
%{_datadir}/applications/org.beonux.Calendar.desktop
%{_datadir}/bash-completion/completions/beonux-calendar
%dir %{_docdir}/%{name}
%{_docdir}/%{name}/USER-MANUAL.md
%{_docdir}/%{name}/USER-MANUAL.fr.md
%{_datadir}/fish/vendor_completions.d/beonux-calendar.fish
%{_mandir}/man1/beonux-calendar.1*
%{_mandir}/fr/man1/beonux-calendar.1*
%{_datadir}/zsh/site-functions/_beonux-calendar

%changelog
* Thu Dec 31 2026 Sebastien Rousseau <sebastienrousseau@users.noreply.github.com> - 0.0.1-1
- First package. It is not released yet.
