# 7arf Architecture

7arf (`v0.2.0`) is a completely standalone, independent Windows 10/11 Franco-Arabic input method and GPU-accelerated desktop companion application written in Rust. It has **zero dependency on Microsoft Maren** or any external transliteration service.

## Component Architecture

| Component | Target | Rendering / Interface | Responsibility |
|---|---|---|---|
| `src/engine.rs` + `data/lexicon.tsv` + `data/bigrams.tsv` | In-process Rust (x86 & x64) | Pure safe Rust, `OnceLock<Arc<EngineData>>` | Standalone Arabizi transliteration: exact dictionary, phonetic & consonant skeleton fuzzy variation matching, Arabic proclitic/enclitic morphology, position-aware phonetic beam-search transducer for OOV words, and context-aware bigram reranking. |
| `sevenarf64-020.dll` / `sevenarf32-020.dll` | x64 & x86 (`cdylib`) | Native Windows TSF (`ITfTextInputProcessorEx`, `ITfKeyEventSink`), GDI+ anti-aliased offscreen double-buffering, Windows 11 DWM rounded corners | Loaded into 32-bit and 64-bit host applications (including Immersive / Windows Search). Handles composition, strict `Enter`/`Tab`/`Esc`/`Space`/arrow key consumption with key-repeat guard, Arabic punctuation, password-field refusal, reference-counted `DllCanUnloadNow`, and the focus-preserving candidate popup with pinned English/Latin footer. |
| `7arf.exe` (`--features gui`) | x64 (`bin`) | **GPUI 0.3.0** (`gpui_renderer_d3d11`) + **GPUI Component 1.1.0** + 96 Lucide SVGs + Windows 11 Mica | Desktop settings companion with unified **7arf** cyan wordmark, automatic System/Light/Dark themes, live Franco tester, live popup & floating badge previews, custom vocabulary editor & learned-choice reset, shortcut rebinding, and structured diagnostics & repair. Dedicated `7arf Shell` STA thread owns system tray, global hotkeys, single-instance IPC, and the focus-preserving floating `ENG`/`7ARF`/`ARA` indicator pill. |
| `profile-trial.exe`, `probe64.exe`, `probe32.exe`, `7arf-check.exe` | x64 (+ x86 for check/probe) | Native Win32 / TSF COM | TSF registration (`GUID_TFCAT_TIP_KEYBOARD`, `GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT`, `GUID_TFCAT_TIPCAP_SYSTRAYSUPPORT`), independent switcher integration (`InstallLayoutOrTip`), Windows Restart Manager lock reporting and windowless registration checks for both architectures. |
| `installer/7arf.iss` | Windows 10/11 x64 | Inno Setup 6 (LZMA2) | Self-contained offline installer bundling binaries and `data/` linguistic resources, staged verification, rollback and in-place updates. |

## Installation and input

Setup registers the COM servers in both Windows registry views. It adds the 7arf input profile for the original user and verifies its identity, enabled state and required categories. Windows may take time to expose a newly added profile. Only a transient profile lookup failure triggers a bounded retry in a new process.

Each probe loads the registered DLL, checks the installed engine, creates a private TSF document context and tests the service’s activation and key sink subscription. Setup never opens an editor or asks Windows to change the active keyboard. RichEdit typing checks run separately.

## Identifiers & Isolation
- **COM CLSID:** `{DBCC6B67-30A1-4F02-805B-9CEBB039CEB3}`
- **TSF Profile GUID:** `{68BFB768-B342-480F-936C-ECF362A62FE9}`
- **TSF Language ID:** `0x0C01` (Arabic — Egypt)
- **User Data & Settings:** `HKCU\Software\7arf` and `%LOCALAPPDATA%\7arf\vocabulary.tsv` (100% local, zero telemetry, zero network traffic, zero keystroke logging).
