<p align="center">
  <img src="assets/7arf.svg" alt="7arf logo" width="112" height="112">
</p>

<h1 align="center">7arf | حرف</h1>
<p align="center"><strong>Type Franco. Write Arabic.</strong></p>
<p align="center">A native, offline Franco-Arabic input method for Windows.</p>
<p align="center">
  <img alt="Version 0.2.0" src="https://img.shields.io/badge/version-0.2.0-00B8D9">
  <img alt="Windows 10 and 11" src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4">
  <img alt="Written in Rust" src="https://img.shields.io/badge/Rust-native-orange">
  <img alt="Offline" src="https://img.shields.io/badge/engine-offline-2EA44F">
  <a href="LICENSE"><img alt="Non-commercial license" src="https://img.shields.io/badge/license-7arf--NC%201.0-00B8D9"></a>
</p>
<p align="center">
  <a href="https://github.com/Nin9sKi/7arf/releases">Releases</a> ·
  <a href="USER_GUIDE.md">User Guide</a> ·
  <a href="https://github.com/Nin9sKi/7arf/issues">Report an Issue</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>

<p align="center">If 7arf makes your life a little easier and you'd like to support my work, a donation would mean a lot to me. No pressure, just a little love for the project! 💙</p>
<p align="center">
  <a href="https://paypal.me/nines9s?locale.x=en_US&amp;country.x=EG"><img alt="Support 7arf via PayPal" src="https://img.shields.io/badge/Support%20via-PayPal-003087?style=for-the-badge&amp;logo=paypal&amp;logoColor=white"></a>
</p>

<p align="center">
  <img alt="Discord: ninestens" src="https://img.shields.io/badge/Discord-ninestens-5865F2?style=for-the-badge&amp;logo=discord&amp;logoColor=white">
</p>

---

## What is 7arf?

**7arf** (حرف, Arabic for *letter*) is a Windows input method that converts Franco-Arabic, also known as Arabizi, into Arabic script as you type.

Franco is a familiar way of writing Arabic using Latin letters and numbers, particularly in Egypt. Instead of changing how you type or memorizing an Arabic keyboard layout, 7arf lets you write naturally and select the Arabic words you intended.

Unlike a website or a standalone text converter, 7arf integrates directly into the Windows input system through the native Text Services Framework (TSF). Switch to 7arf, type Franco, and insert Arabic directly into supported applications.

## Why 7arf exists

Microsoft Maren once offered a convenient way to type Arabic using Latin characters. After its discontinuation, the experience it provided became increasingly difficult to find on modern Windows systems.

7arf was created to bring that convenience back through an independent, modern implementation built in Rust. It is not an official Microsoft product, a Maren patch, or a wrapper around its engine. Version 0.2.0 includes its own transliteration engine and linguistic resources.

The goal is simple: make Arabic typing feel natural for people who already think and type in Franco.

## See it in action

| Type in Franco | Arabic output |
| --- | --- |
| `ezayak` | إزيك |
| `saba7 el5eir` | صباح الخير |
| `welketab` | والكتاب |

These examples illustrate the intended conversion. Suggestions can vary with context, spelling and personal vocabulary.

## Getting started

### Requirements

- Windows 10 or Windows 11, x64, for the desktop application and installer.
- No Microsoft Maren installation or external transliteration service required.
- No internet connection required for normal typing.

### Installation

1. Visit the [Releases page](https://github.com/Nin9sKi/7arf/releases) and check whether a tested installer is available.
2. Download and run the installer if one is published. Otherwise, see the source build instructions below.
3. Select **7arf** from the Windows input switcher (`Win + Space`).
4. Open a supported text field, type a Franco word and choose an Arabic suggestion.

Unsigned installers may trigger Windows SmartScreen. Only use trusted release files and verify published checksums where available.

> **Development status:** Version 0.2.0 is the current source version in this repository. Clean-machine installation, registered-profile activation, upgrades, uninstall and broad third-party application compatibility require further live validation. See [TEST_STATUS.md](TEST_STATUS.md) for the recorded test scope. A source release does not imply that a production-ready installer is available.

## License

7arf is **free, source-available, non-commercial software** distributed under the [7arf Non-Commercial License v1.0 (7arf-NC 1.0)](LICENSE).

Personal use, source inspection, non-commercial modification and qualifying non-commercial redistribution are permitted subject to the license. Commercial use, business use, resale, monetization and commercial integration require prior written authorization from the copyright holder.

This is not an OSI-approved open-source license. Previously granted license rights are not retroactively revoked. Independent third-party components retain their respective licenses; see [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).

**Copyright © 2026 I.Y. (Nin9sKi). All rights reserved.**

## Features

### Intelligent transliteration

- Built-in Egyptian Arabic, Modern Standard Arabic and colloquial Arabic vocabulary.
- Support for common Franco spelling variations and numeric letter substitutions.
- Phonetic and consonant matching, Arabic prefix and suffix composition, and weighted beam search for unfamiliar words.
- Context-aware ranking and next-word suggestions.
- Adjustable candidate count from 3 to 9.
- Optional Arabic punctuation conversion (`?` → `؟`, `,` → `،`, `;` → `؛`).
- A permanently visible English/Latin candidate to keep the original typed word.
- Optional personalization, custom vocabulary, vocabulary backup and learned-choice reset.

### Native Windows integration

- Windows Text Services Framework integration with 32-bit and 64-bit input service DLLs.
- Independent Windows input profile, designed to work without downloading additional Arabic language packs.
- Keyboard and mouse candidate selection without taking focus from the active application.
- Composition-aware Enter, Tab and Escape handling designed to prevent unintended form submissions.
- URL protection, password-field protection and normal shortcut passthrough.
- Floating language indicator and system tray controls.

### Modern desktop application

- GPU-accelerated GPUI interface written in Rust.
- System, Light and Dark themes, with Windows 11 Mica support.
- Live Franco typing tester and candidate menu previews.
- Custom vocabulary editor with Quick Add.
- Configurable keyboard shortcuts and floating indicator.
- Diagnostics and repair tools for the engine and Windows input registration.

### Installation and maintenance

- Self-contained installer with bundled linguistic resources.
- Designed for in-place upgrades that preserve preferences and vocabulary.
- Windows Restart Manager integration for detecting locked files.
- Optional removal of personal data during uninstall.
- Designed to avoid forced Windows restarts.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| `Win + Space` | Switch Windows input methods |
| `Space`, `Enter`, `Tab` | Commit the selected suggestion during composition |
| `↑` / `↓` | Navigate suggestions |
| `F1`–`F9` | Select a numbered candidate |
| `Alt + 1`–`9` | Select a candidate when enabled |
| `Esc` | Keep the original Latin word during composition |
| `Ctrl + Alt + B` | English bypass for one word |
| `Ctrl + Alt + U` | Undo the most recent conversion |
| `Ctrl + Alt + S` | Open settings |
| `Ctrl + Alt + I` | Toggle floating indicator |
| `Ctrl + Alt + E` | Toggle 7arf |
| `Ctrl + Alt + K` | Switch between English and 7arf |

Shortcuts can be customized in the desktop application. See the [User Guide](USER_GUIDE.md) for more details.

## Privacy by design

7arf is designed to process text locally. Its transliteration engine does not depend on cloud APIs, online accounts or remote inference. The project documents no telemetry or keystroke logging, and personalization is disabled by default.

Personal vocabulary and settings remain on the device. Password fields are excluded from composition. Optional learning and custom vocabulary can be managed from the settings application.

See the [security report](reports/security.md) for technical details.

## Feedback and contributions

Franco has no single standardized spelling system. Feedback from native Arabic speakers is particularly valuable for improving vocabulary, regional expressions and transliteration accuracy.

Use [GitHub Issues](https://github.com/Nin9sKi/7arf/issues) to report incorrect suggestions, installation problems, compatibility issues or feature requests. Include your Windows version, 7arf version and a reproducible example where possible. Avoid including private typed text or personal vocabulary in diagnostic reports.

Non-commercial community contributions are welcome under the project's license terms.

## Documentation

- [User Guide](USER_GUIDE.md)
- [Architecture](reports/architecture.md)
- [Compatibility](reports/compatibility.md)
- [Performance](reports/performance.md)
- [Security](reports/security.md)
- [Verification and Test Status](TEST_STATUS.md)
- [Changelog](CHANGELOG.md)

## Under the hood

7arf combines a native Rust transliteration engine with Windows TSF and a GPUI desktop companion. Candidate generation uses dictionary lookup, phonetic matching, morphological composition and weighted beam search, followed by contextual reranking.

```mermaid
flowchart LR
    A[Franco input] --> B[Windows TSF]
    B --> C[Rust engine]
    D[Lexicon and bigrams] --> C
    C --> E[Ranked suggestions]
    E --> F[Arabic text]
```

### Technology stack

- **Rust 2024 edition** — core engine and native application logic.
- **windows-rs** — Windows APIs and TSF integration.
- **GPUI / GPUI Component** — GPU-accelerated desktop interface.
- **GDI+ / DWM** — native candidate popup rendering.
- **Lucide** — interface icons.
- **Inno Setup 6** — Windows installer.

### Recorded engine benchmarks

The repository's [test report](TEST_STATUS.md) records the following offline benchmark results for version 0.2.0 using a 160-query corpus:

| Metric | x64 | x86 |
| --- | ---: | ---: |
| Engine initialization | 8.19 ms | 9.14 ms |
| Median query latency | 10 µs | 15 µs |
| 95th percentile latency | 44 µs | 63 µs |
| Maximum query latency | 110 µs | 137 µs |
| Empty results | 0 | 0 |

The reported engine data includes 1,553 entries, 5,119 variants and 335 context pairs. These are engine-only measurements from the documented test environment, not guarantees of end-to-end latency or accuracy on every machine.

## Build from source

The documented build environment uses Windows x64, Rust 1.101.0, LLVM-MinGW UCRT and [Inno Setup 6](https://jrsoftware.org/isinfo.php). The build scripts use GNU LLVM targets and the included shader compiler shim rather than requiring Visual Studio or the Windows SDK.

Clone the repository:

```powershell
git clone https://github.com/Nin9sKi/7arf.git
cd 7arf
```

Install the required Rust toolchain and targets:

```powershell
rustup toolchain install stable-x86_64-pc-windows-gnu --profile minimal --target i686-pc-windows-gnullvm,x86_64-pc-windows-gnullvm
```

Configure LLVM-MinGW and Inno Setup as expected by [scripts/env.ps1](scripts/env.ps1) and [scripts/build.ps1](scripts/build.ps1), then build:

```powershell
.\scripts\build.ps1 -Fetch
```

For subsequent builds with cached dependencies:

```powershell
.\scripts\build.ps1
```

To include the native Windows RichEdit TSF integration tests:

```powershell
.\scripts\build.ps1 -Interactive
```

The build script generates `dist\7arf-Setup-0.2.0.exe`, binaries, linguistic data and `SHA256SUMS`. It recreates the `dist` directory, so keep any previous release artifacts elsewhere before rebuilding.

## Project structure

```text
7arf/
├── assets/          Application logo and interface icons
├── data/            Arabic lexicon and context bigrams
├── installer/       Inno Setup installer definition
├── reports/         Architecture, compatibility and security reports
├── scripts/         Build and environment scripts
├── src/
│   ├── engine.rs    Transliteration and candidate ranking
│   ├── tsf.rs       Native Windows input service
│   ├── popup.rs     Candidate selection interface
│   ├── worker.rs    Background engine work
│   ├── vocabulary.rs Personal vocabulary management
│   ├── maintenance.rs Registration and maintenance
│   ├── bin/         Desktop app and diagnostic tools
│   └── ui/          GPUI desktop interface
├── tests/           Transliteration test corpus
├── tools/           Build utilities
├── Cargo.toml
└── LICENSE
```

---

<p align="center"><img src="assets/7arf.svg" width="32" alt="7arf"></p>
<p align="center"><strong>Made for the way we already type.</strong><br>Type Franco. Write Arabic.</p>
<p align="center">Created by <a href="https://github.com/Nin9sKi">Nin9sKi</a></p>

<p align="center">If 7arf makes your life a little easier and you'd like to support my work, a donation would mean a lot to me. No pressure, just a little love for the project! 💙</p>
<p align="center">
  <a href="https://paypal.me/nines9s?locale.x=en_US&amp;country.x=EG"><img alt="Support 7arf via PayPal" src="https://img.shields.io/badge/Support%20via-PayPal-003087?style=for-the-badge&amp;logo=paypal&amp;logoColor=white"></a>
</p>

<p align="center">
  <img alt="Discord: ninestens" src="https://img.shields.io/badge/Discord-ninestens-5865F2?style=for-the-badge&amp;logo=discord&amp;logoColor=white">
</p>
