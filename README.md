<p align="center">
  <img src="assets/7arf.svg" alt="7arf logo" width="112" height="112">
</p>

<h1 align="center">7arf | حرف</h1>
<p align="center"><strong>Type Franco. Write Arabic.</strong></p>
<p align="center">A native, offline Franco-Arabic input method for Windows.</p>

<p align="center">
  <a href="https://github.com/Nin9sKi/7arf/releases/latest"><img src="assets/download-windows.svg" alt="Download 7arf for Windows" width="384"></a>
</p>
<p align="center"><small>Windows 10 and 11 · x64 · Free for personal use<br>Installer publication pending. <a href="#installation">Check availability and installation steps</a></small></p>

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

Use 7arf as an **offline Arabic keyboard** for Egyptian Franco and Arabizi. Type `7` for ح or `3` for ع on your usual keyboard. Arabic transliteration keeps the words you speak, including Egyptian Arabic expressions.

<p dir="rtl" lang="ar">مع <strong>حرف (7arf)</strong> تقدر تكتب فرانكو مصري بحروف إنجليزية وأرقام، وتختار الكلمة بالعربي من الاقتراحات. جرّب كتابة <bdi>ezayak</bdi> وهتظهر «إزيك». تحويل الفرانكو إلى عربي بيشتغل على ويندوز من غير إنترنت أو كيبورد عربي.</p>

## Why 7arf exists

Microsoft Maren once offered a convenient way to type Arabic using Latin characters. After its discontinuation, the experience it provided became increasingly difficult to find on modern Windows systems.

7arf was created to bring that convenience back through an independent, modern implementation built in Rust. It is not an official Microsoft product, a Maren patch, or a wrapper around its engine. Version 0.2.0 includes its own transliteration engine and linguistic resources.

For people who miss the discontinued input method, 7arf is an independently developed **Microsoft Maren alternative** for Windows 10 and 11. The project has no affiliation with or endorsement from Microsoft, Google or Yamli.

The goal is to make Arabic typing feel natural for people who already think and type in Franco.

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

**The Windows installer has not been published yet.** When it is available, you’ll only need the `.exe` file. You can ignore the source code archives.

1. Click **[Download 7arf for Windows](https://github.com/Nin9sKi/7arf/releases/latest)**.
2. Under **Assets**, download **7arf-Setup.exe** and open it from your Downloads folder.
3. Follow the installation instructions and select **Finish**.
4. Press **Alt + Shift** until you reach **Arabic**. If Windows selects a standard layout such as **Arabic (101)**, hold **Win** and tap **Space** until **7arf** is highlighted, then release **Win**.
5. Start typing Franco. Try `ezayak` followed by **Space** to write إزيك.

> **Tip** · If **Alt + Shift** is disabled or you don’t see Arabic, use **Win + Space** to select **7arf** directly.

**Direct installer link (pending publication)** · [7arf-Setup.exe](https://github.com/Nin9sKi/7arf/releases/latest/download/7arf-Setup.exe) will work once the file is added to the [latest release](https://github.com/Nin9sKi/7arf/releases). No GitHub account, source download or compilation is needed.

Unsigned installers may trigger Windows SmartScreen. Only use trusted release files and verify published checksums where available.

> **Development status** · Version 0.2.0 is the current source version. Windows 11 installation, registered-profile checks, a same-version upgrade and uninstall passed locally. A live Windows 11 test also confirmed the fixes for typing in Discord, suggestions in WhatsApp and Undo. Clean-machine installation and other applications still need validation. See [TEST_STATUS.md](TEST_STATUS.md) for the recorded test scope. A source release does not imply that a production-ready installer is available.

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
| `Alt + Shift` | Cycle through input languages if this shortcut is enabled in Windows |
| `Win + Space` | Select 7arf directly, including when a standard Arabic layout is active |
| `Space`, `Enter`, `Tab` | Commit the selected suggestion during composition |
| `↑` / `↓` | Navigate suggestions |
| `F1`–`F9` | Select a numbered candidate |
| `Alt + 1`–`9` | Select a candidate when enabled |
| `Esc` | Keep the original Latin word during composition |
| `Ctrl + Alt + B` | English bypass for one word |
| `Ctrl + Z` | Restore the last conversion immediately, while the caret is still at its end |
| `Ctrl + Alt + U` | Undo the most recent conversion (configurable shortcut) |
| `Ctrl + Alt + S` | Open settings |
| `Ctrl + Alt + I` | Toggle floating indicator |
| `Ctrl + Alt + E` | Toggle 7arf |
| `Ctrl + Alt + K` | Switch between English and 7arf |

When an app cannot report the caret location, look for suggestions near the pointer or the bottom of the active editor. After an update, fully quit and reopen any chat apps that were already running.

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

The [performance report](reports/performance.md) records these earlier offline results for version 0.2.0 using a 160-query corpus. It also covers the expanded dictionary.

| Metric | x64 | x86 |
| --- | ---: | ---: |
| Engine initialization | 8.19 ms | 9.14 ms |
| Median query latency | 10 µs | 15 µs |
| 95th percentile latency | 44 µs | 63 µs |
| Maximum query latency | 110 µs | 137 µs |
| Empty results | 0 | 0 |

These earlier benchmarks used 1,553 entries, 5,119 variants and 335 context pairs. The expanded dictionary contains 1,837 entries and 5,844 spellings. These are engine-only measurements from the documented test environment, not guarantees of end-to-end latency or accuracy on every machine.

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

The build script generates `dist\7arf-Setup.exe` and an identical versioned copy, `dist\7arf-Setup-0.2.0.exe`, alongside the binaries, linguistic data and `SHA256SUMS`. Save earlier builds elsewhere before rebuilding.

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

## Search Keywords

**English**

Franco Arabic, Franco Egyptian, Egyptian Franco, Franco keyboard, Arabizi, Arabish, Arabic chat alphabet, Arabic transliteration, English to Arabic typing, Latin to Arabic converter, Franco to Arabic converter, Arabic phonetic keyboard, Arabic input method, Arabic IME, Arabic typing software, Microsoft Maren, Microsoft Maren alternative, Microsoft Maren replacement, Maren for Windows 11, Maren for Windows 10, Yamli alternative, Google Arabic Input Tools alternative, offline Arabic keyboard, Egyptian Arabic keyboard, Windows Arabic transliteration, Arabic keyboard for PC, Arabic typing without Arabic keyboard, Rust Arabic input method, free Arabic typing software, 7arf, Harf.

**Arabic · العربية**

<p dir="rtl" lang="ar">فرانكو، فرانكو عربي، فرانكو مصري، تحويل الفرانكو إلى عربي، تحويل الفرانكو للعربي، كتابة العربي بالإنجليزي، كتابة العربي بحروف إنجليزية، تحويل الحروف الإنجليزية إلى العربية، برنامج تحويل الفرانكو، كيبورد فرانكو، كيبورد عربي، لوحة مفاتيح عربية، الكتابة بالعربي، برنامج كتابة عربي، مايكروسوفت مارن، بديل مايكروسوفت مارن، بديل مارن، مارن ويندوز 11، تحويل العربيزي إلى عربي، كتابة عربي بدون كيبورد عربي، برنامج حرف، حرف.</p>
