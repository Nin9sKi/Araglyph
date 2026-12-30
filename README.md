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
<p align="center"><small>Windows 10 and 11 · x64 · 100% Offline · Free for personal use<br><a href="https://github.com/Nin9sKi/Araglyph/releases/latest/download/Araglyph-Setup.exe">Download latest Araglyph-Setup.exe (v0.4.3)</a> · <a href="https://github.com/Nin9sKi/Araglyph/releases/latest">Optional Language Pack (AI)</a> · <a href="SHA256SUMS">Verify SHA-256 Checksum</a> · <a href="#installation">Installation steps</a></small></p>

<p align="center">
  <img alt="Version 0.4.3" src="https://img.shields.io/badge/version-0.4.3-00D8F0">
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

<p dir="rtl" lang="ar">مع <strong>Araglyph (أراغليف)</strong> تقدر تكتب فرانكو مصري بحروف إنجليزية وأرقام، وتختار الكلمة بالعربي من الاقتراحات. جرّب كتابة <bdi>ezayak</bdi> وهتظهر «إزيك». تحويل الفرانكو إلى عربي بيشتغل على ويندوز من غير إنترنت أو كيبورد عربي، مع إمكانية تثبيت حزمة اللغة والذكاء الاصطناعي المحلية بشكل اختياري لاقتراحات أدق وأدوات ترجمة وتصحيح.</p>

## Why Araglyph exists

Microsoft Maren once offered a convenient way to type Arabic using Latin characters. After its discontinuation, the experience it provided became increasingly difficult to find on modern Windows systems.

Araglyph was created to bring that convenience back through an independent, modern implementation built in Rust. It is not an official Microsoft product, a Maren patch, or a wrapper around its engine. The independent native Rust engine includes a bundled Arabic lexicon (`data/lexicon.tsv`), context-aware bigram model (`data/bigrams.tsv`), and a 142,798-word Arabic frequency table (`data/arabic-frequency.tsv`). It does not depend on Microsoft Maren.

For people who miss the discontinued input method, Araglyph is an independently developed **Microsoft Maren alternative** for Windows 10 and 11. The project has no affiliation with or endorsement from Microsoft, Google or Yamli.

The goal is to make Arabic typing feel natural for people who already think and type in Franco.

## See it in action

| Type in Franco | Arabic output |
| --- | --- |
| `ezayak` | إزيك |
| `saba7 el5eir` | صباح الخير |
| `kol sana wenta tayeb` | كل سنة وأنت طيب |
| `alzakaa alestina3y` | الذكاء الاصطناعي |
| `yastaaaaaaaaaaaaaa` | ياسطىيييييي |
| `hahahahaha` | ههههههههههههههه |

These examples illustrate the intended conversion. Suggestions can vary with context, spelling and personal vocabulary.

## Getting started

### Requirements

- Windows 10 or Windows 11, x64, for the desktop application and installer.
- No Microsoft Maren installation or external transliteration service required.
- No internet connection required for normal typing or local AI features.
- **Optional Language Pack (AI):** ~2.5 GB of free disk space + working RAM while active (completely optional — base Araglyph is ~11 MB and works without it).

### Installation

You only need the `.exe` installer file — no GitHub account, source download, or compilation is needed.

1. Click **[Download Araglyph for Windows](https://github.com/Nin9sKi/Araglyph/releases/latest/download/Araglyph-Setup.exe)** to download **Araglyph-Setup.exe**.
2. Open **Araglyph-Setup.exe** from your Downloads folder, follow the installation instructions, and select **Finish**.
   - **Upgrading from an older Araglyph or 7arf?** Run **Araglyph-Setup.exe** directly. Setup preserves your preferences, custom vocabulary, shortcuts, and learned choices, updates your input profile cleanly without duplicates, and completes without restarting Windows. Close and reopen any apps that were already open so they load the updated keyboard.
3. Press **Alt + Shift** to switch to Arabic. If Windows selects the standard Arabic keyboard instead of Araglyph, press **Windows + Space** and select **Araglyph** from the available input methods.
4. Start typing Franco. Try `ezayak` followed by **Space** to write إزيك.

### Optional: Local AI & Language Pack

Downloading the **Araglyph Language Pack** is **100% optional**. Base Araglyph (`Araglyph-Setup.exe`, ~11 MB) already includes the full offline transliteration engine, 142,798-word Arabic dictionary, Arabic-to-Franco conversion, and all regular typing features.

If you want **offline AI-powered suggestions** while typing and **offline AI Language tools**, you can install the separate Language Pack (~2.5 GB, powered locally by Qwen3-4B on CPU — zero cloud calls):

1. From [GitHub Releases](https://github.com/Nin9sKi/Araglyph/releases/latest), download `Araglyph-Language-Pack.exe`, `Araglyph-Language-Pack-1.bin`, and `Araglyph-Language-Pack-2.bin` into the **same folder**.
2. Run **Araglyph-Language-Pack.exe** (can be uninstalled separately anytime in Windows Settings).
3. Reopen **Araglyph Settings**:
   - Turn on **Typing → AI suggestions** (off by default) for fast (~0.3–0.6 s once warm) context-aware candidate ranking with a subtle **AI… / AI** badge in the suggestion menu.
   - Open **Language tools** (`Ctrl + 7`) for offline Arabic ↔ English translation, Arabic grammar correction, sentence completion, **Ask AI**, and an opt-in **Add Tashkeel** button.

> **Tip** · If **Alt + Shift** is disabled or you don’t see Arabic, press **Windows + Space** to select **Araglyph** directly.

**Direct installer link** · [Araglyph-Setup.exe](https://github.com/Nin9sKi/Araglyph/releases/latest/download/Araglyph-Setup.exe) · Verify the SHA-256 checksum in [SHA256SUMS](SHA256SUMS) before opening.

Unsigned installers may trigger Windows SmartScreen. Only use trusted files and verify published checksums before running.

> **Verification status** · Version **0.4.3** is built and verified on Windows 11 x64 with zero compiler warnings: 32/32 library tests and 8/8 suggestion tests per architecture (including multi-monitor/large-heading anchor validation, layout-reposition promotion, protected input-scope checks, held-Backspace TSF testing, 41 definite-article/long Arabic word tests, expressive Egyptian chat cases, and all 8 optional typing features), 3/3 desktop app unit tests, English + Arabic UI smoke test (`--smoke`), and PE audits confirming zero network imports in both TSF DLLs (`araglyph64-043.dll`, `araglyph32-043.dll`). Live upgrade testing of v0.4.3 over prior installations, interactive third-party app typing checks across Office/browsers/chat apps, Windows 10 clean-VM checks, and Windows Defender scanning of the unsigned 0.4.3 installer remain open checks. See [TEST_STATUS.md](TEST_STATUS.md) for full details.

## License

Araglyph is **free, source-available, non-commercial software** distributed under the [Araglyph Non-Commercial License v1.0 (Araglyph-NC 1.0)](LICENSE).

Personal use, source inspection, non-commercial modification and qualifying non-commercial redistribution are permitted subject to the license. Commercial use, business use, resale, monetization and commercial integration require prior written authorization from the copyright holder.

This is not an OSI-approved open-source license. Previously granted license rights are not retroactively revoked. Independent third-party components — including the shared Arabic frequency list (CC BY-SA 4.0) and optional Language Pack components (Qwen3-4B Apache-2.0, llama.cpp MIT, LLVM OpenMP) — retain their respective licenses; see [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).

**Copyright © 2026 I.Y. (Nin9sKi). All rights reserved.**

## Features

### What's new in v0.4.3

- **Suggestions stay right next to the word:** Reworked popup positioning with live TSF layout tracking (`ITfTextLayoutSink::OnLayoutChange`), post-layout coordinate refreshes, MSAA caret (`OBJID_CARET`) fallback, large-heading and multi-monitor support, and removal of the mouse-pointer fallback so the suggestion menu stays anchored right beside the word you are typing.
- **Works in Microsoft Word, PowerPoint, and virtually every Windows app:** Fixed input-scope handling for native TSF and CUAS applications that do not advertise optional `GUID_PROP_INPUTSCOPE` metadata (including Word, PowerPoint, Excel, Outlook, OneNote, Notepad++, Qt/Telegram, WPF, Java, LibreOffice, and Electron/custom editors), while preserving full password, PIN, private, read-only, and secure-mode protection.
- **Smoother multi-box & Office editing:** Added graceful fallbacks for partial TSF hosts, clean composition resets when switching between text boxes (such as PowerPoint slides and notes), and support for owned dialogs and UWP/Office panes.
- **Persistent taskbar language icon across upgrades:** Registered the Windows input profile icon against permanent `Araglyph.exe` and refreshed the shell icon cache on upgrade so the Araglyph icon stays visible in the Windows taskbar instead of reverting to `ع`.

### What's new in v0.4.2

- **Smarter, deeper Arabic transliteration engine:** Expanded built-in dictionary (**1,979 entries**, **6,342 variants**, **378 context pairs**) paired with a **142,798-word Arabic frequency table** and prefix-guided dictionary beam search. Fixes definite-article + vowel spellings and long Arabic words such as `alestina3y` → `الاصطناعي`, `alektesad` → `الاقتصاد`, `elmo7adara` → `المحاضرة`, `elmowasafat` → `المواصفات`, `elmostawa` → `المستوى`, `alzakaa` → `الذكاء`, and `welestina3y` → `والاصطناعي`.
- **Expressive Egyptian chat typing & richer menus:** Restored full multi-choice suggestion menus while preserving strong #1 rankings, plus expressive word stretches (`yastaaaaaaaaaaaaaa` → `ياسطىيييييي` alongside `ياسطى`) and Arabic laughter (`hahahahaha` → `ههههههههههههههه`, `hhhhhhhh` → `هههههههه`).
- **Optional offline AI suggestions while typing:** With the optional **Araglyph Language Pack** installed and **Typing → AI suggestions** enabled (off by default), a warm local background helper scores ambiguous words in sentence context (`كأس el3alam` → `العالم`, `طلب el3alam` → `العلم`, `أدرس في elgama3a` → `الجامعة`, `مش لاقي el7al` → `الحل`) in ~0.3–0.6 seconds with a subtle **AI… / AI** popup badge. Works across browsers and chat apps, never blocks typing, never touches password/private fields, and automatically unloads when disabled or idle for 5 minutes.
- **Offline Language tools (`Ctrl + 7`):** Built-in **Arabic to Franco** works with zero extra downloads. With the optional Language Pack installed, also adds offline **Translate to English**, **Translate to Arabic**, **Correct Arabic**, **Finish sentence**, **Ask AI**, and an opt-in **Add Tashkeel** control (hidden by default; never alters normal typing).
- **Arabic Settings interface:** Switch Settings between **English** and **العربية** anytime from the top row of **General**, with full RTL layout and working Arabic-mode Theme, Floating Indicator, and Opacity controls.
- **Smooth held-Backspace deletion:** Holding Backspace through the end of an active Franco word now smoothly continues deleting previously committed Arabic words behind the cursor without stopping.
- **Optional verified auto-install on manual update check:** Off by default under **Diagnostics**; verifies an immutable GitHub Release, file size, and SHA-256 digest before asking Windows for administrator approval.

### Intelligent transliteration

- Built-in Egyptian Arabic, Modern Standard Arabic and colloquial Arabic vocabulary backed by a 142,798-word Arabic word-frequency index.
- Support for common Franco spelling variations, numeric letter substitutions (`2`, `3`, `5`, `6`, `7`, `8`, `9`), stretched chat words, and laughter.
- Prefix-guided dictionary beam search, phonetic/consonant matching, Arabic prefix and suffix composition, and context-aware bigram reranking.
- Adjustable candidate count from 3 to 9, with optional compact horizontal layout.
- Optional Arabic punctuation conversion (`?` → `؟`, `,` → `،`, `;` → `؛`).
- A permanently visible English/Latin candidate (`Esc · word · ENG`) to keep the original typed word.
- Optional personalization, custom vocabulary, personal shortcuts, local & portable backups, and learned-choice reset.

### Native Windows integration

- Windows Text Services Framework integration with 32-bit and 64-bit input service DLLs, including modern Windows Search support. No keyboard hooks or clipboard hacks.
- Independent Windows input profile (`Araglyph`), designed to work without downloading additional Windows Arabic language packs.
- Keyboard and mouse candidate selection without taking focus from the active application.
- Composition-aware Enter, Tab, Escape, and continuous Backspace handling designed to prevent unintended form submissions.
- URL protection, password-field protection, universal Undo (`Ctrl + Z` and configurable `Ctrl + Alt + U`), and normal shortcut passthrough.
- Floating language indicator and system tray controls.

### Modern desktop application

- GPU-accelerated GPUI interface written in Rust, with a frameless title bar, native Snap Layouts, and instant English / Arabic UI switching.
- Minimalist **Araglyph** wordmark with an oversized cyan **A** (`#00D8F0`) and smaller theme-aware lowercase **raglyph** lettering, paired with a matching cyan-and-obsidian Arabic-Latin **A** glyph application icon.
- System, Light and Dark themes, with Windows 11 Mica support.
- Live Franco typing tester (with multi-word context and optional live AI preview) and candidate menu previews.
- Custom vocabulary and personal shortcut editor with Quick Add and local/portable backup restore.
- Configurable keyboard shortcuts, floating indicator, offline Language tools (`Ctrl + 7`), diagnostics, repair tools, and on-demand manual update check.

### Eight built-in optional typing features (all offline, off by default)

Open **Araglyph → Typing → Optional Typing Features** to enable any of these alongside optional **AI suggestions**:

- **Smart English detection** for mixed-language typing, preserving common English words while keeping everyday Franco words in Arabic.
- **Sentence-aware candidate ranking** using up to three preceding Arabic words across standard and chat editors.
- **Automatic Franco typo correction** for single-letter mistakes without overriding valid dictionary or compound Arabic words.
- **Per-application preferences** with **Ctrl + Alt + F10** pause/resume and a saved-app list in Settings.
- **Personal shortcuts** (`/brb = راجع حالاً`) for custom abbreviations and sentence expansions.
- **Optional emoji suggestions** alongside Arabic words (`mabrook` → 🎉, `7ob` → ❤️, `shokran` → 🙏).
- **Automatic local backup** and safe restoration of both personalized vocabulary and preferences.
- **Compact horizontal candidate layout** alongside the classic vertical layout, supporting Left/Right and Up/Down arrows.

See the [User Guide](USER_GUIDE.md) and [Test Status](TEST_STATUS.md) for full details.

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
| `Ctrl + 1`–`7` | Switch pages inside Araglyph Settings (`Ctrl + 7` opens Language tools) |

When an app cannot report the caret location, look for suggestions near the pointer or the bottom of the active editor. After an update, fully quit and reopen any chat apps that were already running.

Shortcuts can be customized in the desktop application. See the [User Guide](USER_GUIDE.md) for more details.

## Privacy by design

Araglyph is designed to process text locally. Both the core transliteration engine and the optional Language Pack run 100% on your PC — no cloud APIs, no accounts, no telemetry, and no keystroke logging. Both 32-bit and 64-bit TSF keyboard DLLs contain zero network imports.

When optional **AI suggestions** is enabled, communication with the local Qwen worker happens strictly over a local-only Windows named pipe (no open network ports, no temporary files on disk). Password, PIN, and private fields are always excluded, and personalization is disabled by default.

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

Araglyph combines a native Rust transliteration engine with Windows TSF, a GPUI desktop companion, and an optional local `llama.cpp` / Qwen3-4B AI helper. Candidate generation uses dictionary lookup, phonetic matching, morphological composition, and prefix-guided beam search backed by a 142,798-word Arabic frequency index, followed by contextual bigram reranking (and optional warm local AI scoring on pause).

```mermaid
flowchart LR
    A[Franco input] --> B[Windows TSF]
    B --> C[Rust engine]
    D[Lexicon, bigrams & 142k frequency table] --> C
    C --> E[Instant ranked suggestions]
    E -. optional pause + local pipe .-> G[Optional local Qwen3-4B worker]
    G -. refined order .-> E
    E --> F[Arabic text]
```

### Technology stack

- **Rust 2024 edition** — core engine, native TSF service, local AI IPC, and desktop application.
- **windows-rs** — Windows APIs and TSF integration.
- **GPUI / GPUI Component** — GPU-accelerated desktop interface (English & Arabic RTL).
- **GDI+ / DWM** — native candidate popup rendering.
- **Lucide** — interface icons.
- **Inno Setup 6** — Windows installers (base app + optional Language Pack).
- **llama.cpp + Qwen3-4B Q4_K_M** *(optional Language Pack)* — offline local AI ranking and Language tools.

### Recorded engine benchmarks

The [performance report](reports/performance.md) records the verified offline v0.4.3 measurements on the 160-query corpus against the expanded dictionary (1,979 entries, 6,342 variants, 378 context pairs + 142,798-word Arabic frequency table):

| Metric (v0.4.3 offline engine) | x64 | x86 |
| --- | ---: | ---: |
| Engine initialization | 12.17 ms | 11.71 ms |
| Median query latency (p50) | 46 µs | 58 µs |
| 95th percentile latency (p95) | 203 µs | 237 µs |
| Empty results | 0 | 0 |

When the optional Language Pack is installed and **AI suggestions** is enabled, the warm local Qwen3-4B worker loads once (~2.8 s on a 12-thread CPU) and scores contextual candidate menus in **0.31–0.56 s** per paused word without ever blocking keystrokes. Measurements vary by hardware and system load.

## Build from source

The documented build environment uses Windows x64, Rust, LLVM-MinGW UCRT and [Inno Setup 6](https://jrsoftware.org/isinfo.php). The build scripts use GNU LLVM targets and the included shader compiler shim rather than requiring Visual Studio or the Windows SDK.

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

The build script generates `dist\Araglyph-Setup.exe` and an identical versioned copy `dist\Araglyph-Setup-0.4.3.exe`, alongside the binaries, linguistic data, and `dist\SHA256SUMS`.

To build the **optional Language Pack** installer separately from pinned, checksum-verified inputs (`Araglyph-Language-Pack.exe` + both `.bin` files):

```powershell
.\scripts\language-pack.ps1 -Fetch
```

Subsequent builds with cached files can omit `-Fetch`. Distribute the `.exe` and both numbered `.bin` files together.

## Project structure

```text
Araglyph/
├── assets/          Application logo, branding wordmarks, and interface icons
├── data/            Arabic lexicon, context bigrams, and 142k Arabic word-frequency table
├── installer/       Inno Setup installers (base app + optional Language Pack)
├── release/         Distributable Windows installer (Araglyph-Setup.exe)
├── reports/         Architecture, compatibility, performance, and security reports
├── scripts/         Build, environment, and optional Language Pack build scripts
├── src/
│   ├── engine.rs    Transliteration, prefix-guided beam search, and candidate ranking
│   ├── engine/      Arabic frequency scoring, Arabic-to-Franco reverse engine, and optional rules
│   ├── tsf.rs       Native Windows TSF input service
│   ├── popup.rs     Vertical and horizontal candidate selection interface (with AI badge)
│   ├── worker.rs    Background offline engine worker
│   ├── ai_worker.rs Persistent local named-pipe Qwen3-4B worker (`llama.dll`)
│   ├── live_ai.rs   Cancellable live AI candidate review
│   ├── inference.rs Local `llama-completion.exe` runner for Language tools
│   ├── language.rs  Desktop Language tools (translation, grammar, completion, opt-in Tashkeel)
│   ├── vocabulary.rs Personal vocabulary, shortcuts, and local/portable backups
│   ├── maintenance.rs Registration, migration, and maintenance
│   ├── bin/         Desktop app and helper tools
│   └── ui/          GPUI desktop interface (English & Arabic RTL)
├── tests/           Transliteration test corpus and regression suites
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

Franco Arabic, Franco Egyptian, Egyptian Franco, Franco keyboard, Arabizi, Arabish, Arabic chat alphabet, Arabic transliteration, English to Arabic typing, Latin to Arabic converter, Franco to Arabic converter, Arabic to Franco converter, Arabic phonetic keyboard, Arabic input method, Arabic IME, Arabic typing software, Microsoft Maren, Microsoft Maren alternative, Microsoft Maren replacement, Maren for Windows 11, Maren for Windows 10, Yamli alternative, Google Arabic Input Tools alternative, offline Arabic keyboard, offline Arabic AI keyboard, Egyptian Arabic keyboard, Windows Arabic transliteration, Arabic keyboard for PC, Arabic typing without Arabic keyboard, Rust Arabic input method, free Arabic typing software, Araglyph, 7arf, Harf.

**Arabic · العربية**

<p dir="rtl" lang="ar">فرانكو، فرانكو عربي، فرانكو مصري، تحويل الفرانكو إلى عربي، تحويل الفرانكو للعربي، تحويل العربي إلى فرانكو، كتابة العربي بالإنجليزي، كتابة العربي بحروف إنجليزية، تحويل الحروف الإنجليزية إلى العربية، برنامج تحويل الفرانكو، كيبورد فرانكو، كيبورد عربي، لوحة مفاتيح عربية، الكتابة بالعربي، برنامج كتابة عربي، مايكروسوفت مارن، بديل مايكروسوفت مارن، بديل مارن، مارن ويندوز 11، تحويل العربيزي إلى عربي، كتابة عربي بدون كيبورد عربي، ذكاء اصطناعي عربي أوفلاين، برنامج أراغليف، Araglyph، برنامج حرف، حرف.</p>
