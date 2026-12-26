<h1 align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/branding/araglyph-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="assets/branding/araglyph-light.svg">
    <img src="assets/branding/araglyph-light.svg" alt="Araglyph" width="360">
  </picture>
</h1>
<p align="center"><strong>One language. Two scripts.</strong></p>
<p align="center"><strong>Type Franco. Write Arabic.</strong></p>
<p align="center">Native Franco Arabic transliteration for Windows.</p>

<p align="center">
  <a href="https://github.com/Nin9sKi/Araglyph/releases/latest/download/Araglyph-Setup.exe"><img src="assets/branding/download-windows.svg" alt="Download Araglyph for Windows" width="384"></a>
</p>
<p align="center"><small>Windows 10 and 11 · x64 · 100% Offline · Free for personal use<br><a href="https://github.com/Nin9sKi/Araglyph/releases/latest/download/Araglyph-Setup.exe">Download latest Araglyph-Setup.exe</a> · <a href="SHA256SUMS">Verify SHA-256 Checksum</a> · <a href="#installation">Installation steps</a></small></p>

<p align="center">
  <img alt="Version 0.3.0" src="https://img.shields.io/badge/version-0.3.0-00D8F0">
  <img alt="Windows 10 and 11" src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4">
  <img alt="Written in Rust" src="https://img.shields.io/badge/Rust-native-orange">
  <img alt="Offline" src="https://img.shields.io/badge/engine-offline-2EA44F">
  <a href="LICENSE"><img alt="Non-commercial license" src="https://img.shields.io/badge/license-Araglyph--NC%201.0-00D8F0"></a>
</p>
<p align="center">
  <a href="https://github.com/Nin9sKi/Araglyph/releases/latest/download/Araglyph-Setup.exe">Download Installer</a> ·
  <a href="USER_GUIDE.md">User Guide</a> ·
  <a href="https://github.com/Nin9sKi/Araglyph/issues">Report an Issue</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>

<p align="center">If Araglyph makes your life a little easier and you'd like to support my work, a donation would mean a lot to me. No pressure, just a little love for the project! 💙</p>
<p align="center">
  <a href="https://paypal.me/nines9s?locale.x=en_US&amp;country.x=EG"><img alt="Support Araglyph via PayPal" src="https://img.shields.io/badge/Support%20via-PayPal-003087?style=for-the-badge&amp;logo=paypal&amp;logoColor=white"></a>
</p>

<p align="center">
  <img alt="Discord: ninestens" src="https://img.shields.io/badge/Discord-ninestens-5865F2?style=for-the-badge&amp;logo=discord&amp;logoColor=white">
</p>

---

## What is Araglyph?

**Araglyph** (Arabic + glyph), formerly known as 7arf, is a Windows input method that converts Franco-Arabic, also known as Arabizi, into Arabic script as you type.

Franco is a familiar way of writing Arabic using Latin letters and numbers, particularly in Egypt. Instead of changing how you type or memorizing an Arabic keyboard layout, Araglyph lets you write naturally and select the Arabic words you intended.

Unlike a website or a standalone text converter, Araglyph integrates directly into the Windows input system through the native Text Services Framework (TSF). Switch to Araglyph, type Franco, and insert Arabic directly into supported applications.

Use Araglyph as an **offline Arabic keyboard** for Egyptian Franco and Arabizi. Type `7` for ح or `3` for ع on your usual keyboard. Arabic transliteration keeps the words you speak, including Egyptian Arabic expressions.

<p dir="rtl" lang="ar">مع <strong>Araglyph (أراغليف)</strong> تقدر تكتب فرانكو مصري بحروف إنجليزية وأرقام، وتختار الكلمة بالعربي من الاقتراحات. جرّب كتابة <bdi>ezayak</bdi> وهتظهر «إزيك». تحويل الفرانكو إلى عربي بيشتغل على ويندوز من غير إنترنت أو كيبورد عربي.</p>

## Why Araglyph exists

Microsoft Maren once offered a convenient way to type Arabic using Latin characters. After its discontinuation, the experience it provided became increasingly difficult to find on modern Windows systems.

Araglyph was created to bring that convenience back through an independent, modern implementation built in Rust. It is not an official Microsoft product, a Maren patch, or a wrapper around its engine. The independent native Rust engine includes a bundled Arabic lexicon (`data/lexicon.tsv`) and context-aware bigram model (`data/bigrams.tsv`). It does not depend on Microsoft Maren.

For people who miss the discontinued input method, Araglyph is an independently developed **Microsoft Maren alternative** for Windows 10 and 11. The project has no affiliation with or endorsement from Microsoft, Google or Yamli.

The goal is to make Arabic typing feel natural for people who already think and type in Franco.

## See it in action

| Type in Franco | Arabic output |
| --- | --- |
| `ezayak` | إزيك |
| `saba7 el5eir` | صباح الخير |
| `kol sana wenta tayeb` | كل سنة وأنت طيب |
| `welketab` | والكتاب |

These examples illustrate the intended conversion. Suggestions can vary with context, spelling and personal vocabulary.

## Getting started

### Requirements

- Windows 10 or Windows 11, x64, for the desktop application and installer.
- No Microsoft Maren installation or external transliteration service required.
- No internet connection required for normal typing.

### Installation

You only need the `.exe` installer file — no GitHub account, source download, or compilation is needed.

1. Click **[Download Araglyph for Windows](https://github.com/Nin9sKi/Araglyph/releases/latest/download/Araglyph-Setup.exe)** to download **Araglyph-Setup.exe**.
2. Open **Araglyph-Setup.exe** from your Downloads folder, follow the installation instructions, and select **Finish**.
   - **Upgrading from 7arf?** Run **Araglyph-Setup.exe** directly. Setup preserves your preferences, custom vocabulary, shortcuts, and learned choices, updates your input profile to **Araglyph** without duplicates, and cleans up obsolete 7arf files safely without restarting Windows.
3. Press **Alt + Shift** to switch to Arabic. If Windows selects the standard Arabic keyboard instead of Araglyph, press **Windows + Space** and select **Araglyph** from the available input methods.
4. Start typing Franco. Try `ezayak` followed by **Space** to write إزيك.

> **Tip** · If **Alt + Shift** is disabled or you don’t see Arabic, press **Windows + Space** to select **Araglyph** directly.

**Direct installer link** · [Araglyph-Setup.exe](https://github.com/Nin9sKi/Araglyph/releases/latest/download/Araglyph-Setup.exe) · Verify the SHA-256 checksum in [SHA256SUMS](SHA256SUMS) before opening.

Unsigned installers may trigger Windows SmartScreen. Only use trusted files and verify published checksums before running.

> **Development status** · Version **0.3.0** (Araglyph) is built and locally verified on Windows 11 x64: 26/26 automated tests per architecture (including isolated RichEdit tests for all eight v0.3.0 features and Left/Right Alt `Ctrl+Alt+Z` / NBSP Undo handling), installed 32-bit and 64-bit COM/TSF profile and RichEdit checks, live migration from 7arf v0.3.0, forced rollback recovery, same-version upgrade, repair, clean uninstall, reinstall, and Windows Defender scan (0 threats) all passed. Earlier live Windows 11 testing also confirmed typing in Discord, suggestions in WhatsApp, and Undo. Clean-machine Windows 10 VM testing, separate administrator accounts, physical multi-monitor transitions, and interactive checks across additional desktop apps remain open. See [TEST_STATUS.md](TEST_STATUS.md) for the recorded test scope.

## License

Araglyph is **free, source-available, non-commercial software** distributed under the [Araglyph Non-Commercial License v1.0 (Araglyph-NC 1.0)](LICENSE).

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

- Windows Text Services Framework integration with 32-bit and 64-bit input service DLLs, including modern Windows Search support. No keyboard hooks or clipboard hacks.
- Independent Windows input profile (`Araglyph`), designed to work without downloading additional Arabic language packs.
- Keyboard and mouse candidate selection without taking focus from the active application.
- Composition-aware Enter, Tab and Escape handling designed to prevent unintended form submissions.
- URL protection, password-field protection and normal shortcut passthrough.
- Floating language indicator and system tray controls.

### Modern desktop application

- GPU-accelerated GPUI interface written in Rust, with a frameless title bar and native Snap Layouts.
- Minimalist **Araglyph** wordmark with an oversized cyan **A** (`#00D8F0`) and smaller theme-aware lowercase **raglyph** lettering, paired with a matching cyan-and-obsidian Arabic-Latin **A** glyph application icon.
- System, Light and Dark themes, with Windows 11 Mica support.
- Live Franco typing tester (with multi-word context preview) and candidate menu previews.
- Custom vocabulary and personal shortcut editor with Quick Add.
- Configurable keyboard shortcuts and floating indicator.
- Diagnostics, repair tools, and on-demand manual update check.

### Installation and maintenance

- Self-contained offline installer (`Araglyph-Setup.exe`) with bundled linguistic resources.
- Safe, recoverable migration from 7arf and in-place upgrades that preserve preferences, vocabulary, and shortcuts.
- Windows Restart Manager integration for detecting locked files.
- Optional removal of personal data during uninstall.
- Designed to avoid forced Windows restarts and show zero console or test windows during setup.

### New in v0.3.0

Open **Araglyph → Typing → Optional Typing Features** to enable any of the eight new offline features (all start off by default so existing typing behavior is preserved):

- **Smart English detection** for mixed-language typing, preserving common English words while keeping everyday Franco words in Arabic.
- **Sentence-aware candidate ranking** using up to three preceding Arabic words across standard and chat editors.
- **Automatic Franco typo correction** for single-letter mistakes without overriding valid dictionary or compound Arabic words.
- **Per-application preferences** with **Ctrl + Alt + F10** pause/resume and a saved-app list in Settings.
- **Personal shortcuts** (`/brb = راجع حالاً`) for custom abbreviations and sentence expansions.
- **Optional emoji suggestions** alongside Arabic words (`mabrook` → 🎉, `7ob` → ❤️, `shokran` → 🙏).
- **Automatic local backup** and safe restoration of both personalized vocabulary and preferences.
- **Compact horizontal candidate layout** alongside the classic vertical layout, supporting Left/Right and Up/Down arrows.
- **Manual GitHub Releases update checker** in Diagnostics; normal typing stays 100% offline.

See the [optional typing features](USER_GUIDE.md#optional-typing-features) and [test status](TEST_STATUS.md) for release-specific details.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| `Alt + Shift` | Cycle through input languages if this shortcut is enabled in Windows |
| `Windows + Space` | Select **Araglyph** directly, including when a standard Arabic layout is active |
| `Space`, `Enter`, `Tab` | Commit the selected suggestion during composition |
| `↑` / `↓` *(and `←` / `→` in horizontal mode)* | Navigate suggestions |
| `F1`–`F9` | Select a numbered candidate |
| `Alt + 1`–`9` | Select a candidate when enabled |
| `Esc` | Keep the original Latin word during composition |
| `Ctrl + Alt + F10` | Pause or resume Araglyph for the current app (when per-app preferences are enabled) |
| `Ctrl + Alt + B` | English bypass for one word |
| `Ctrl + Z` | Restore the last conversion immediately, while the caret is still at its end |
| `Ctrl + Alt + U` | Undo the most recent conversion (configurable shortcut) |
| `Ctrl + Alt + S` | Open settings |
| `Ctrl + Alt + I` | Toggle floating indicator |
| `Ctrl + Alt + E` | Toggle Araglyph |
| `Ctrl + Alt + K` | Switch between English and Araglyph |

When an app cannot report the caret location, look for suggestions near the pointer or the bottom of the active editor. After an update, fully quit and reopen any chat apps that were already running.

Shortcuts can be customized in the desktop application. See the [User Guide](USER_GUIDE.md) for more details.

## Privacy by design

Araglyph is designed to process text locally. Its transliteration engine does not depend on cloud APIs, online accounts or remote inference. The project documents no telemetry or keystroke logging, and personalization is disabled by default.

Personal vocabulary and settings remain on the device. Password fields are excluded from composition. Optional learning and custom vocabulary can be managed from the settings application.

See the [security report](reports/security.md) for technical details.

## Feedback and contributions

Franco has no single standardized spelling system. Feedback from native Arabic speakers is particularly valuable for improving vocabulary, regional expressions and transliteration accuracy.

Use [GitHub Issues](https://github.com/Nin9sKi/Araglyph/issues) to report incorrect suggestions, installation problems, compatibility issues or feature requests. Include your Windows version, Araglyph version and a reproducible example where possible. Avoid including private typed text or personal vocabulary in diagnostic reports.

Non-commercial community contributions are welcome under the project's license terms.

## Documentation

- [User Guide](USER_GUIDE.md)
- [Architecture](reports/architecture.md)
- [Compatibility](reports/compatibility.md)
- [Performance](reports/performance.md)
- [Security](reports/security.md)
- [Verification and Test Status](TEST_STATUS.md)
- [Changelog](CHANGELOG.md)
- [Third-party licenses](THIRD_PARTY_LICENSES.md)
- [License](LICENSE)

## Under the hood

Araglyph combines a native Rust transliteration engine with Windows TSF and a GPUI desktop companion. Candidate generation uses dictionary lookup, phonetic matching, morphological composition and weighted beam search, followed by contextual reranking.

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

The [performance report](reports/performance.md) records the verified offline v0.3.0 measurements on the 160-query corpus against the expanded dictionary (1,837 entries, 5,844 spellings, 335 context pairs):

| Metric (v0.3.0 expanded engine) | x64 | x86 |
| --- | ---: | ---: |
| Engine initialization | 10.56 ms | 13.04 ms |
| Median query latency | 12 µs | 20 µs |
| 95th percentile latency | 66 µs | 157 µs |
| Maximum query latency | 171 µs | 850 µs |
| Empty results | 0 | 0 |

Earlier v0.2.0 baseline measurements (1,553 entries, 5,119 variants, 335 context pairs) recorded 8.19 ms / 10 µs median on x64 and 9.14 ms / 15 µs median on x86. These are engine-only measurements from the documented test environment, not guarantees of end-to-end latency or accuracy on every machine.

## Build from source

The documented build environment uses Windows x64, Rust 1.101.0, LLVM-MinGW UCRT and [Inno Setup 6](https://jrsoftware.org/isinfo.php). The build scripts use GNU LLVM targets and the included shader compiler shim rather than requiring Visual Studio or the Windows SDK.

Clone the repository:

```powershell
git clone https://github.com/Nin9sKi/Araglyph.git
cd Araglyph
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

The build script generates `dist\Araglyph-Setup.exe` and an identical versioned copy `dist\Araglyph-Setup-0.3.0.exe`, alongside the binaries, linguistic data, and `dist\SHA256SUMS`. Save earlier builds elsewhere before rebuilding.

## Project structure

```text
Araglyph/
├── assets/          Application logo, branding wordmarks, and interface icons
├── data/            Arabic lexicon and context bigrams
├── installer/       Inno Setup installer definition
├── release/         Distributable Windows installer (Araglyph-Setup.exe)
├── reports/         Architecture, compatibility, performance, and security reports
├── scripts/         Build and environment scripts
├── src/
│   ├── engine.rs    Transliteration and candidate ranking
│   ├── engine/      Optional offline ranking rules (English, sentence, typos, emoji)
│   ├── tsf.rs       Native Windows input service
│   ├── popup.rs     Vertical and horizontal candidate selection interface
│   ├── worker.rs    Background engine work
│   ├── vocabulary.rs Personal vocabulary, shortcuts, and local/portable backups
│   ├── maintenance.rs Registration, migration, and maintenance
│   ├── bin/         Desktop app and helper tools
│   └── ui/          GPUI desktop interface
├── tests/           Transliteration test corpus
├── tools/           Build utilities
├── Cargo.toml
├── SHA256SUMS
└── LICENSE
```

---

<p align="center"><img src="assets/branding/araglyph-icon.svg" width="32" alt="Araglyph"></p>
<p align="center"><strong>Made for the way we already type.</strong><br>One language. Two scripts. Type Franco. Write Arabic.</p>
<p align="center">Created by <a href="https://github.com/Nin9sKi">Nin9sKi</a></p>

<p align="center">If Araglyph makes your life a little easier and you'd like to support my work, a donation would mean a lot to me. No pressure, just a little love for the project! 💙</p>
<p align="center">
  <a href="https://paypal.me/nines9s?locale.x=en_US&amp;country.x=EG"><img alt="Support Araglyph via PayPal" src="https://img.shields.io/badge/Support%20via-PayPal-003087?style=for-the-badge&amp;logo=paypal&amp;logoColor=white"></a>
</p>

<p align="center">
  <img alt="Discord: ninestens" src="https://img.shields.io/badge/Discord-ninestens-5865F2?style=for-the-badge&amp;logo=discord&amp;logoColor=white">
</p>

## Search Keywords

**English**

Franco Arabic, Franco Egyptian, Egyptian Franco, Franco keyboard, Arabizi, Arabish, Arabic chat alphabet, Arabic transliteration, English to Arabic typing, Latin to Arabic converter, Franco to Arabic converter, Arabic phonetic keyboard, Arabic input method, Arabic IME, Arabic typing software, Microsoft Maren, Microsoft Maren alternative, Microsoft Maren replacement, Maren for Windows 11, Maren for Windows 10, Yamli alternative, Google Arabic Input Tools alternative, offline Arabic keyboard, Egyptian Arabic keyboard, Windows Arabic transliteration, Arabic keyboard for PC, Arabic typing without Arabic keyboard, Rust Arabic input method, free Arabic typing software, Araglyph, 7arf, Harf.

**Arabic · العربية**

<p dir="rtl" lang="ar">فرانكو، فرانكو عربي، فرانكو مصري، تحويل الفرانكو إلى عربي، تحويل الفرانكو للعربي، كتابة العربي بالإنجليزي، كتابة العربي بحروف إنجليزية، تحويل الحروف الإنجليزية إلى العربية، برنامج تحويل الفرانكو، كيبورد فرانكو، كيبورد عربي، لوحة مفاتيح عربية، الكتابة بالعربي، برنامج كتابة عربي، مايكروسوفت مارن، بديل مايكروسوفت مارن، بديل مارن، مارن ويندوز 11، تحويل العربيزي إلى عربي، كتابة عربي بدون كيبورد عربي، برنامج أراغليف، Araglyph، برنامج حرف، حرف.</p>
