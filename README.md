# 7arf
**Type Franco. Write Arabic.**

A completely standalone, independent, free, source-available, non-commercial Windows 10 & Windows 11 Franco-Arabic Text Services Framework (TSF) input method and GPU-accelerated desktop app written in Rust with **GPUI**, **GPUI Component**, **Lucide icons**, and **windows-rs**.

**100% self-contained & offline:** 7arf includes its own native Rust Arabizi transliteration engine, built-in Arabic lexicon (`data/lexicon.tsv`), and context-aware bigram model (`data/bigrams.tsv`). It has **zero dependency on Microsoft Maren**, requires no pre-installed Windows Arabic language pack, and requires no internet connection.

Copyright (c) 2026 **I.Y. (Nin9sKi)** ([https://github.com/Nin9sKi](https://github.com/Nin9sKi)). All rights reserved.  
Licensed under the **[7arf Non-Commercial License v1.0 (7arf-NC 1.0)](LICENSE)** *(free, source-available, non-commercial software — not an OSI-approved open-source license; commercial use requires prior written authorization)*.

## Key Features
- **Standalone Native Rust Engine (`src/engine.rs`):** Sub-millisecond offline transliteration covering Egyptian Arabic, Modern Standard Arabic, and Levantine/Gulf colloquial vocabulary, common Arabizi spelling variations, morphological prefix/suffix composition, weighted phonetic beam search for unseen words, and context-aware next-word ranking.
- **Native Windows 10 & 11 TSF Input Method (32-bit & 64-bit):** Independent CLSID & profile GUID with modern Immersive/Windows Search support (`GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT`), zero keyboard hooks or clipboard hacks, clean `Enter`/`Tab`/`Esc`/`Space`/arrow key event consumption (never accidentally submits browser search forms), and automatic minimal profile registration even on English-only Windows installations.
- **Smooth Anti-Aliased Candidate Menu (`src/popup.rs`):** Flicker-free double-buffered GDI+ & Windows 11 DWM rounded popup, adjustable suggestion count (3–9), `F1–F9` or `Alt + 1–9` shortcuts, Arabic punctuation support (`؟ ، ؛`), and an **always-visible pinned English/Latin word row at the bottom** (`Esc · word · ENG`) in case you forgot 7arf was on.
- **GPU-Accelerated GPUI Desktop App (`7arf.exe`):** Unified **7arf** cyan wordmark, Windows 11 Mica translucency, custom frameless title bar with native Snap Layouts, automatic System / Light / Dark themes, live Arabic popup & floating badge previews, inline live Franco tester, custom vocabulary editor with Quick Add and learned-choice reset, shortcut rebinding, and structured diagnostics & repair.
- **Clean Upgrade & Restart-Free Uninstall:** Installs directly over older versions preserving preferences and vocabulary, cleanly unloads DLLs via reference-counted `DllCanUnloadNow`, switches off 7arf before unregistering, inspects locks via Windows Restart Manager, and removes cleanly without forcing a Windows restart.
- **Private & Offline:** Zero telemetry, zero network requests, zero typed-text logging, and automatic password-field protection.

## Building from Source (App + Windows Installer)
Requires Windows 10/11 x64, Rust `1.101.0` (`stable-x86_64-pc-windows-gnu` with `i686-pc-windows-gnullvm` and `x86_64-pc-windows-gnullvm` targets), LLVM-MinGW UCRT, and [Inno Setup 6](https://jrsoftware.org/isinfo.php). Visual Studio and the Windows SDK are **not** required (`tools/fxc_shim.rs` compiles Direct3D 11 shaders via Windows' built-in `d3dcompiler_47.dll`).

```powershell
# 1. Install the Rust toolchain targets (first time only)
rustup toolchain install stable-x86_64-pc-windows-gnu --profile minimal --target i686-pc-windows-gnullvm,x86_64-pc-windows-gnullvm

# 2. Fetch crates and build binaries, tests, and the installer (dist\7arf-Setup-0.2.0.exe)
.\scripts\build.ps1 -Fetch
```

For subsequent offline builds:
```powershell
.\scripts\build.ps1
```

To also run interactive Windows RichEdit TSF tests (Enter/Tab/Esc/Space/arrow/popup/context/punctuation):
```powershell
.\scripts\build.ps1 -Interactive
```

## Project Layout
- `src/engine.rs` — Standalone Rust Arabizi transliteration engine (exact, phonetic skeleton, consonant skeleton, morphological segmentation, beam search, context bigrams)
- `data/lexicon.tsv`, `data/bigrams.tsv` — Built-in Arabic lexicon & context-pair transitions (7arf-NC 1.0)
- `src/tsf.rs`, `src/popup.rs`, `src/worker.rs` — Native 32-bit/64-bit Windows TSF service & smooth GDI+/DWM candidate menu
- `src/ui/` — GPUI 0.3.0 + GPUI Component 1.1.0 desktop application, Lucide icons, theme & tray/floating badge shell
- `src/maintenance.rs`, `src/bin/profile-trial.rs`, `src/bin/registered-probe.rs` — Independent TSF registration, session deactivation, Restart Manager lock inspection, and live probes
- `installer/7arf.iss` — Complete standalone Inno Setup installer & restart-free uninstaller

## License & Copyright
**7arf** is Copyright (c) 2026 **I.Y. (Nin9sKi)** ([https://github.com/Nin9sKi](https://github.com/Nin9sKi)). All rights reserved.

7arf is **free, source-available, non-commercial software** governed by the **[7arf Non-Commercial License v1.0 (7arf-NC 1.0)](LICENSE)**:
- **Permitted:** Free personal and non-commercial use, reading/studying/modifying source code, community contributions, and free non-commercial redistribution/derivatives with intact copyright and license terms.
- **Prohibited without prior written authorization:** Commercial or business use, selling, monetization (ads, subscriptions, sponsorships, paid features), commercial product integration, rebranded commercial resale, or removing notices/restrictions.

## Third-Party Open-Source Attribution
7arf links against independent third-party open-source projects, each remaining governed by its own permissive license (see [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md) and `Cargo.lock`):
- **GPUI** (`gpui`, `gpui_platform` — Apache-2.0)
- **GPUI Component** (`gpui-component`, `gpui-kit-assets` — Apache-2.0)
- **Lucide Icons** (ISC License — curated subset in `assets/icons/`)
- **windows-rs** (`windows`, `windows-core` — MIT / Apache-2.0)

## Documentation
- [User Guide](USER_GUIDE.md)
- [Architecture](reports/architecture.md)
- [Verification & Test Status](TEST_STATUS.md)
- [Changelog](CHANGELOG.md)
- [AI Development Handover](AI_HANDOVER.md)
- [License (7arf-NC 1.0)](LICENSE)
- [Third-Party Licenses](THIRD_PARTY_LICENSES.md)
