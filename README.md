<p align="center">
  <a href="https://office.elygpui.com">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset=".github/assets/hero-en-dark.webp">
      <source media="(prefers-color-scheme: light)" srcset=".github/assets/hero-en-light.webp">
      <img src=".github/assets/hero-en-light.webp" width="100%" alt="Ely Office — Seven desktop apps. They work offline.">
    </picture>
  </a>
</p>

<p align="center">
  <strong>English</strong> · <a href="README.zh-CN.md">简体中文</a>
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-3d7fe5.svg" alt="MIT Licence" /></a>
  <a href="https://github.com/ELY-Open-Source/ElyOffice/actions/workflows/pr.yml"><img src="https://github.com/ELY-Open-Source/ElyOffice/actions/workflows/pr.yml/badge.svg" alt="CI" /></a>
  <a href="https://github.com/ELY-Open-Source/ElyOffice/releases/latest"><img src="https://img.shields.io/github/v/release/ELY-Open-Source/ElyOffice?label=release&color=3d7fe5" alt="Latest Release" /></a>
  <a href="https://office.elygpui.com"><img src="https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Foffice.elygpui.com%2Frelease.json&query=%24.downloads&label=downloads&color=3d7fe5" alt="Total Downloads" /></a>
</p>

<p align="center">
  <strong><a href="https://office.elygpui.com">Download</a></strong> &nbsp;·&nbsp; <a href="https://github.com/ELY-Open-Source/ElyOffice/releases/latest">Releases</a> &nbsp;·&nbsp; <a href="docs/help.md">Help</a> &nbsp;·&nbsp; <a href="CONTRIBUTING.md">Contributing</a>
</p>

Ely Office is an **offline-first desktop office suite written in Rust and GPUI**.

- **Your files stay in your folders.** No account, no cloud service, and no forced sync.
- **Native speed, low overhead.** Document engines run in isolated worker processes so the interface stays responsive while editing, saving or scrolling.
- **One installer, seven apps.** Documents, spreadsheets, slides, PDF, mail, Git and Markdown ship together for macOS, Windows and Linux.

## At a glance

| App | What it does | Engine |
| --- | --- | --- |
| **ElyDoc** | Letters, reports, books. Opens and saves DOCX and ODT files. | LibreOfficeKit |
| **ElyTable** | Formulas, filters, pivot tables, charts. Opens and saves XLSX, ODS and CSV files. | LibreOfficeKit |
| **ElyShow** | Slides, animation, presenter view, countdown and scoreboard. Opens PPTX and ODP files. | LibreOfficeKit, native system media |
| **ElyPDF** | Read, annotate, sign, fill forms, and search text in scans with OCR. | MuPDF, Tesseract |
| **ElyMail** | Gmail, Outlook, iCloud, IMAP and POP3 in one inbox. Reads and searches offline. | Own IMAP/POP3, mail-send, SQLite FTS5 |
| **ElyTree** | Stage lines, commit, inspect blame and read the commit graph. Git without a terminal. | Git CLI |
| **ElyMark** | Markdown as you read it. Math formulas, Mermaid diagrams and PDF export in place. | pulldown-cmark, RaTeX, mermaid-rs-renderer, MuPDF |
| **ElyAgent** | Planned for the second release (currently on hold). | Kigi CLI |

<details>
<summary>Mail sign-in, languages and appearance</summary>

- **ElyMail sign-in:** Microsoft uses OAuth; Gmail and iCloud use an app password; QQ Mail, 163 and 126 use an authorization code. Network traffic follows the system proxy.
- **Languages:** English and Simplified Chinese are proofread sources; Spanish, French, German, Japanese, Korean and Vietnamese ship as Preview translations.
- **Appearance:** Six built-in themes (default `Ely`, follows Omarchy when selected) with a `#252525` dark surface. Document, sheet, slide and PDF pages keep file colours while surrounding chrome follows light or dark mode.

</details>

## See it in action

Click any preview below to watch the video—no installation needed.

<p align="center">
  <a href="https://office.elygpui.com/film/ely-office.mp4"><img src="https://office.elygpui.com/film/poster.jpg" width="100%" alt="Watch the Ely Office overview video"></a>
</p>

<table>
<tr>
<td align="center" width="25%"><a href="https://office.elygpui.com/clips/doc.mp4"><img src="https://office.elygpui.com/clips/doc.jpg" width="100%" alt="Watch the ElyDoc demo video"></a><br><b>ElyDoc</b></td>
<td align="center" width="25%"><a href="https://office.elygpui.com/clips/table.mp4"><img src="https://office.elygpui.com/clips/table.jpg" width="100%" alt="Watch the ElyTable demo video"></a><br><b>ElyTable</b></td>
<td align="center" width="25%"><a href="https://office.elygpui.com/clips/show.mp4"><img src="https://office.elygpui.com/clips/show.jpg" width="100%" alt="Watch the ElyShow demo video"></a><br><b>ElyShow</b></td>
<td align="center" width="25%"><a href="https://office.elygpui.com/clips/pdf.mp4"><img src="https://office.elygpui.com/clips/pdf.jpg" width="100%" alt="Watch the ElyPDF demo video"></a><br><b>ElyPDF</b></td>
</tr>
<tr>
<td align="center" width="25%"><a href="https://office.elygpui.com/clips/mail.mp4"><img src="https://office.elygpui.com/clips/mail.jpg" width="100%" alt="Watch the ElyMail demo video"></a><br><b>ElyMail</b></td>
<td align="center" width="25%"><a href="https://office.elygpui.com/clips/tree.mp4"><img src="https://office.elygpui.com/clips/tree.jpg" width="100%" alt="Watch the ElyTree demo video"></a><br><b>ElyTree</b></td>
<td align="center" width="25%"><a href="https://office.elygpui.com/clips/mark.mp4"><img src="https://office.elygpui.com/clips/mark.jpg" width="100%" alt="Watch the ElyMark demo video"></a><br><b>ElyMark</b></td>
</tr>
</table>

## Local files. Native speed.

- **Works with the network off.** Every app launches offline without sign-in. Document recovery points and local search stay on disk in your data folder.
- **Isolated document engines.** LibreOfficeKit and MuPDF run in dedicated per-user worker processes over local sockets or named pipes, keeping crashes and heavy rendering off the UI thread.
- **Command line editing.** Edit open documents in place with `ely-doc`, `ely-table`, `ely-show` and `ely-mark` — each edit is a single undo step and leaves your cursor and selection untouched. See [docs/help.md](docs/help.md).
- **Experimental R macros.** ElyTable can run local `Rscript` macros on a selected range, including values, header formatting and column widths. See [docs/r-macros.md](docs/r-macros.md).

## Download

**macOS (Apple silicon & Intel) · Windows x64 · Linux x86_64 & arm64**

[office.elygpui.com](https://office.elygpui.com) · [GitHub Releases](https://github.com/ELY-Open-Source/ElyOffice/releases/latest)

One installer per platform includes all seven apps (macOS `.pkg`, Windows setup, Linux AppImage, plus `ely-office` deb, rpm, Arch and Nix packages for Debian 11 / Ubuntu 20.04 or newer). macOS builds are signed and notarized. Linux arm64 packages start with 0.1.23 (Nix stays x86_64). There is no arm64 release for Windows.

<h3 align="center">Star history</h3>

<p align="center">
  <a href="https://github.com/ELY-Open-Source/ElyOffice/stargazers">
    <picture>
      <source media="(prefers-color-scheme: dark) and (max-width: 600px)" srcset="https://raw.githubusercontent.com/ELY-Open-Source/ElyOffice/readme-star-history/stars-dark-mobile.svg">
      <source media="(max-width: 600px)" srcset="https://raw.githubusercontent.com/ELY-Open-Source/ElyOffice/readme-star-history/stars-light-mobile.svg">
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/ELY-Open-Source/ElyOffice/readme-star-history/stars-dark.svg">
      <source media="(prefers-color-scheme: light)" srcset="https://raw.githubusercontent.com/ELY-Open-Source/ElyOffice/readme-star-history/stars-light.svg">
      <img src=".github/assets/star-history/stars-light.svg" width="100%" alt="Ely Office GitHub star history">
    </picture>
  </a>
</p>
<p align="center"><sub>Public aggregate counts, updated every six hours.</sub></p>

---

## For developers

### Repository layout

| Path | Contents |
| --- | --- |
| `apps/` | The eight desktop application binaries |
| `crates/` | Shared UI, platform, IPC, file handling, LOK, PDF, mail, startup and login crates |
| `patches/` | Upstream patch series shipped with source (LibreOffice, MuPDF, GPUI) |
| `packaging/` | macOS, Windows and Linux packaging scripts, `apps.tsv` and `types.tsv` |
| `site/` | Website (`office.elygpui.com`) and release download worker |
| `scripts/` | Build, check, dependency and release scripts ([scripts/README.md](scripts/README.md)) |
| `tests/` | Script tests, engine checks, benchmarks and shared fixtures ([tests/scripts/README.md](tests/scripts/README.md)) |
| `docs/` | Help, compatibility, QA, decisions, release records and benchmarks |

### Build

Install Rust with [rustup](https://rustup.rs) (`rust-toolchain.toml` pins the version), then install system dependencies. Every system also needs Git, Python 3, curl, Node.js 22.18 or newer (for unflagged TypeScript site tests) and pnpm (`check.sh` and `site/` use both).

Linux packages (one line per family, then pnpm; engines build via `packaging/linux/container.sh`, using Docker except on AlmaLinux 8 hosts where it runs directly):

```sh
sudo apt install build-essential pkg-config git curl python3 docker.io libdbus-1-dev libfontconfig-dev libxcb1-dev libxkbcommon-x11-dev
curl -fsSL https://deb.nodesource.com/setup_22.x | sudo -E bash - && sudo apt install nodejs
sudo dnf install gcc make pkgconf-pkg-config git curl python3 nodejs npm moby-engine dbus-devel fontconfig-devel libxcb-devel libxkbcommon-x11-devel
sudo pacman -S --needed base-devel git curl python nodejs npm docker dbus fontconfig libxcb libxkbcommon-x11
sudo npm install -g pnpm
```

`scripts/doctor.sh` checks every prerequisite for the current platform:

```sh
scripts/doctor.sh                 # toolchain versions
scripts/fetch-references.sh       # upstream sources at pinned commits
scripts/build-openssl.sh          # Linux and Intel macOS: static OpenSSL for MuPDF
scripts/build-mupdf.sh            # patched MuPDF 1.28.5
scripts/build-git.sh && scripts/fetch-git-lfs.sh
scripts/fetch-tessdata.sh
scripts/build-libreoffice.sh      # patched LibreOffice 26.2.6.3 (21 minutes on 16 cores)
export PKG_CONFIG_PATH=$PWD/engines/openssl/lib/pkgconfig   # Linux and Intel macOS
cargo build -p ely-lok --bins -p ely-pdf-worker
cargo run -p ely-doc              # or ely-table, ely-show, ely-pdf, ely-mail, ely-tree, ely-mark
```

<details>
<summary>Platform build notes (macOS, Windows, Linux container and Microsoft OAuth)</summary>

- **macOS:** Install Xcode (gpui compiles Metal shaders at runtime, so the separate Metal toolchain is not needed), then run `brew install cmake ninja pkg-config openssl make gnu-sed bison flex gettext autoconf automake node pnpm bash` with Homebrew on `PATH` (scripts require bash 5). Apple silicon links MuPDF against Homebrew’s OpenSSL via `pkg-config`; Intel uses `scripts/build-openssl.sh` and builds an x86_64 bash 5 into `~/ely-share/bash-x86_64` via `scripts/build-bash.sh`.
- **Windows:** Visual Studio 2022 with the C++ workload (MSVC, Windows SDK, CMake, Ninja) and `clang-cl` (from “C++ Clang tools” or LLVM in `C:\Program Files\LLVM`); gpui compiles shaders with `fxc.exe`. Run scripts from Git for Windows bash. MuPDF links static OpenSSL from vcpkg in `engines/vcpkg`: `git clone --depth 1 --branch 2026.07.29 https://github.com/microsoft/vcpkg.git engines/vcpkg`, then `engines/vcpkg/bootstrap-vcpkg.bat -disableMetrics` and `engines/vcpkg/vcpkg install openssl:x64-windows-static`. `scripts/build-git.sh` fetches MinGit on Windows. LibreOffice builds under Cygwin in `C:\cygwin64` (`ELY_CYGWIN` elsewhere) per its [Windows build guide](https://wiki.documentfoundation.org/Development/BuildingOnWindows), and MuPDF builds with MSBuild.
- **Linux container:** Run engine build scripts via `packaging/linux/container.sh` (for example `packaging/linux/container.sh scripts/build-mupdf.sh`) to keep binaries on glibc 2.28. On AlmaLinux 8 hosts it runs directly without Docker; on other systems it uses an AlmaLinux 8 Docker image and Cargo runs on the host.
- **ElyMail Microsoft sign-in:** Needs a client ID at build time via `ELY_MICROSOFT_CLIENT_ID=<id>` in `cred.txt` (gitignored) or as an environment variable. Local builds still compile without it; `scripts/ci.sh` refuses to build a release without it.

</details>

<details>
<summary>Tests and release process</summary>

- **Tests:** Run `cargo test --workspace`, script checks in [tests/scripts/README.md](tests/scripts/README.md), benchmarks (`tests/perf/bench.py`, `tests/perf/folder-search.rs`), first-open records (`tests/perf/firsts.py`), idle engine checks (`tests/perf/idle.py`) and load tests (`tests/perf/load.py`, `tests/perf/pdfs.py`, on Linux via `tests/perf/linux.sh`). See [docs/qa.md](docs/qa.md), [docs/test-map.md](docs/test-map.md) and [docs/compatibility.md](docs/compatibility.md#已知限制).
- **Release:** Pushing a `v*` tag triggers `.github/workflows/release.yml` to build, sign and upload macOS (arm64, and Intel under Rosetta) on the maintainer's Mac. Windows x64 and Linux x86_64 and arm64 (in AlmaLinux 8) build and test on the maintainer's other machines without signing keys; manually triggering `.github/workflows/publish.yml` verifies file hashes, signs update manifests and uploads them on the Mac. Each target runs `scripts/ci.sh` with [huacnlee/cargo](https://huacnlee.github.io/cargo/). Packaging requires the release gates (`scripts/release-gate.py`, `tests/perf/baseline.py` and `scripts/release-tests.sh`) to pass; `pr.yml` must have passed on that commit, checked before building on macOS and before uploading on Windows and Linux.

</details>

### Documents

| Document | Purpose |
| --- | --- |
| [PRD.md](PRD.md) | Product requirements |
| [AGENTS.md](AGENTS.md) | Stack, rules and commands; single source of truth |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Opening a pull request |
| [docs/help.md](docs/help.md) | User help: files, panels, recovery, CLI, mail and Git |
| [docs/compatibility.md](docs/compatibility.md) | Format compatibility and known limitations |
| [docs/r-macros.md](docs/r-macros.md) | Experimental R macros in ElyTable |
| [docs/qa.md](docs/qa.md) | QA report covering QA-01 to QA-28 |
| [docs/test-map.md](docs/test-map.md) | PRD items mapped to tasks and tests |
| [docs/accessibility.md](docs/accessibility.md) | Accessibility and language review |
| [docs/decisions.md](docs/decisions.md) | Decision log by date |
| [docs/gaps.md](docs/gaps.md) | Component library gaps built in-repo |
| [docs/acceptance.md](docs/acceptance.md) | Audit acceptance record |
| [docs/perf/](docs/perf/) | Benchmark records |
| [docs/licenses.md](docs/licenses.md) | Licences and upstream sources |
| [patches/UPSTREAM.md](patches/UPSTREAM.md) | Upstreamable patches |
| [scripts/README.md](scripts/README.md) | Build, check, package and release scripts |
| [tests/scripts/README.md](tests/scripts/README.md) | Test scripts and prerequisites |
| [tests/fixtures/README.md](tests/fixtures/README.md) | Shared test fixtures |
| [tasks/TASKS.md](tasks/TASKS.md) | Task progress |

## Licence

MIT ([LICENSE](LICENSE)). Third-party components keep their own licences; see [docs/licenses.md](docs/licenses.md).
