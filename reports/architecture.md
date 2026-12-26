# Araglyph Architecture

Araglyph (`v0.3.0`) is a standalone, offline Windows 10/11 Franco Arabic input method and GPU-accelerated desktop companion application written in Rust. It has **zero dependency on Microsoft Maren** or any external transliteration service.

## Component Architecture

| Component | Target | Rendering / Interface | Responsibility |
|---|---|---|---|
| `src/engine.rs` + `src/engine/assist.rs` + `data/lexicon.tsv` + `data/bigrams.tsv` | In-process Rust (x86 & x64) | Pure safe Rust, `OnceLock<Arc<EngineData>>` | Standalone Arabizi transliteration: exact dictionary, phonetic & consonant skeleton fuzzy variation matching, Arabic proclitic/enclitic morphology, position-aware phonetic beam-search transducer for OOV words, context-aware bigram reranking, plus optional smart English detection, multi-word sentence ranking, typo correction, and emoji suggestions. |
| `araglyph64-030.dll` / `araglyph32-030.dll` | x64 & x86 (`cdylib`) | Native Windows TSF (`ITfTextInputProcessorEx`, `ITfKeyEventSink`), GDI+ anti-aliased offscreen double-buffering, Windows 11 DWM rounded corners | Loaded into 32-bit and 64-bit host applications (including Immersive / Windows Search). Handles composition, strict `Enter`/`Tab`/`Esc`/`Space`/arrow key consumption with key-repeat guard, vertical & compact horizontal candidate layouts, per-app pause (`Ctrl + Alt + F10`), Arabic punctuation, password-field refusal, reference-counted `DllCanUnloadNow`, and the focus-preserving candidate popup with pinned English/Latin footer. Zero network imports. |
| `Araglyph.exe` (`--features gui`) | x64 (`bin`) | **GPUI 0.3.0** (`gpui_renderer_d3d11`) + **GPUI Component 1.1.0** + 96 Lucide SVGs + Windows 11 Mica | Desktop settings companion with the minimalist **Araglyph** wordmark (oversized cyan `#00D8F0` uppercase **A** + smaller theme-aware lowercase **raglyph**), custom cyan-on-obsidian Arabic-Latin **A** glyph icon, automatic System/Light/Dark themes, live multi-word Franco tester, live vertical/horizontal popup & floating badge previews, custom vocabulary & personal shortcuts editor, automatic local backup & safe restoration, per-app pause management, shortcut rebinding, structured diagnostics & repair, and an on-demand manual GitHub Releases update checker. Dedicated `Araglyph Shell` STA thread owns system tray, global hotkeys, single-instance IPC, and the focus-preserving floating `ENG`/`ARAG`/`ARA` indicator pill. |
| `araglyph-helper.exe`, `probe64.exe`, `probe32.exe`, `araglyph-check.exe` | x64 (+ x86 for check/probe) | Native Win32 / TSF COM | TSF registration (`GUID_TFCAT_TIP_KEYBOARD`, `GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT`, `GUID_TFCAT_TIPCAP_SYSTRAYSUPPORT`), independent switcher integration (`InstallLayoutOrTip`), safe 7arf-to-Araglyph user data migration, Windows Restart Manager lock reporting, and windowless registration/display-name verification for both architectures. |
| `installer/araglyph.iss` | Windows 10/11 x64 | Inno Setup 6 (LZMA2) | Self-contained offline installer bundling binaries and `data/` linguistic resources, staged SHA-256 verification, safe recoverable migration from 7arf, atomic rollback, and restart-free uninstallation. |

## Optional Ranking & Preferences

The background typing worker and the desktop settings live tester share `Engine::suggest`. The optional rules in `src/engine/assist.rs` handle smart English preservation, multi-word Arabic phrase continuations, conservative single-edit typo correction, and contextual emoji suggestions. Exact personal shortcuts (`S`) take priority over custom words (`D`) and learned choices (`L`). The input service keeps up to three recent Arabic words in volatile memory inside the focused non-protected context for sentence-aware suggestions, while keeping disk learning strictly disabled in unverified (`Field::NoLearning`) fields and refusing all protected/password fields.

## Installation & Migration

Setup registers the COM servers in both 64-bit and 32-bit Windows registry views, updates or registers the TSF profile under the display name **Araglyph**, enables it for the original user, and verifies both architectures in hidden STA processes (checking the DLL export, installed dictionary, display name, TSF categories, enabled state, and headless key-sink lifecycle). When upgrading from legacy **7arf**, existing settings, vocabulary, shortcuts, and autostart preferences are migrated cleanly only after installation succeeds, and legacy `C:\Program Files\7arf` files and shortcuts are removed safely without forcing a restart. If setup fails at any step before completion, staged files and registry/profile entries roll back cleanly.

## Identifiers & Isolation
- **COM CLSID:** `{DBCC6B67-30A1-4F02-805B-9CEBB039CEB3}` (preserved across 7arf → Araglyph so upgrades update in place without duplicate input profiles)
- **TSF Profile GUID:** `{68BFB768-B342-480F-936C-ECF362A62FE9}`
- **TSF Language ID:** `0x0C01` (Arabic — Egypt)
- **TSF Profile Display Name:** `Araglyph`
- **User Data & Settings:** `HKCU\Software\Araglyph` and `%LOCALAPPDATA%\Araglyph\` (`vocabulary.tsv`, `vocabulary.previous.tsv`, `auto-backup.araglyph`) — 100% local, zero telemetry, zero keystroke logging.
