# Araglyph Architecture

Araglyph (`v0.4.3`) is a standalone, offline Windows 10/11 Franco Arabic input method and GPU-accelerated desktop companion application written in Rust. It has **zero dependency on Microsoft Maren** or any external transliteration service.

## Component Architecture

| Component | Target | Rendering / Interface | Responsibility |
|---|---|---|---|
| `src/engine.rs` + `src/engine/{attested,assist,reverse}.rs` + `data/{lexicon,bigrams,arabic-frequency}.tsv` | In-process Rust (x86 & x64) | Pure safe Rust, `OnceLock<Arc<EngineData>>` | Standalone Arabizi transliteration: exact dictionary, phonetic & consonant skeleton fuzzy matching, Arabic proclitic/enclitic morphology, prefix-guided dual-track beam search backed by 142,798 Arabic frequency entries, expressive chat stretches & laughter, context-aware bigram reranking, Arabic-to-Franco reverse conversion, plus optional smart English detection, multi-word sentence ranking, typo correction, and emoji suggestions. |
| `araglyph64-043.dll` / `araglyph32-043.dll` | x64 & x86 (`cdylib`) | Native Windows TSF (`ITfTextInputProcessorEx`, `ITfKeyEventSink`, `ITfTextLayoutSink`), GDI+ anti-aliased offscreen double-buffering, Windows 11 DWM rounded corners | Loaded into 32-bit and 64-bit host applications (including Office, Immersive / Windows Search, browsers, and CUAS apps). Handles composition, live layout-tracked near-word popup positioning, strict `Enter`/`Tab`/`Esc`/`Space`/arrow handling with commit-only key-repeat guard (allowing continuous held Backspace), vertical & compact horizontal layouts, per-app pause (`Ctrl + Alt + F10`), Arabic punctuation, password-field refusal, reference-counted `DllCanUnloadNow`, optional cancellable local AI ranking over a local named pipe with `AI…`/`AI` badge, and the focus-preserving candidate popup with pinned English/Latin footer. Zero network imports. |
| `Araglyph.exe` (`--features gui`) | x64 (`bin`) | **GPUI 0.3.0** (`gpui_renderer_d3d11`) + **GPUI Component 1.1.0** + 96 Lucide SVGs + Windows 11 Mica | Desktop settings companion with English & Arabic RTL UI, minimalist **Araglyph** wordmark, automatic System/Light/Dark themes, live multi-word Franco tester (with optional live AI preview), offline Language tools (`Ctrl + 7`), custom vocabulary & personal shortcuts editor, automatic local backup & safe restoration, per-app pause management, shortcut rebinding, structured diagnostics & repair, and on-demand manual GitHub Releases update checker (with optional verified auto-install). |
| `araglyph-helper.exe`, `probe64.exe`, `probe32.exe`, `araglyph-check.exe` | x64 (+ x86 for check/probe) | Native Win32 / TSF COM + optional `llama.dll` | TSF registration, independent switcher integration (`InstallLayoutOrTip`), safe 7arf-to-Araglyph user data migration, Windows Restart Manager lock reporting, windowless registration/display-name verification, and optional single-instance persistent local AI worker (`ai-worker` / `ai-stop`) using the separately installed Language Pack. |
| `installer/araglyph.iss` & `installer/language-pack.iss` | Windows 10/11 x64 | Inno Setup 6 | Self-contained offline base installer (~11 MB) with staged SHA-256 verification, atomic rollback, and restart-free uninstallation, plus a separate optional Language Pack installer (~2.5 GB, local Qwen3-4B CPU model & `llama.cpp` runtime). |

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
