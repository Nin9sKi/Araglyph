# Changes

## 0.2.0 — Standalone Engine, Keyboard Fix, Branding & Clean Uninstaller
- **Undo** now supports immediate Ctrl+Z and the configured undo shortcut. It checks the caret, field and converted text before restoring the original spelling and punctuation.
- **Chat editors** can use the focused TSF document and Windows IME coordinates when standard caret information is missing. Suggestions have a fallback position inside the active editor. The compatibility path disables learning when Windows cannot report the input scope.
- Setup now checks the original user's profile after enabling 7arf and retries a transient Windows profile lookup failure. All installation checks run without typing, activating a keyboard or displaying a test window.
- Reduced the default suggestion window size and improved fallback placement when an application cannot provide a caret position.
- Expanded the dictionary to 1,837 entries and 5,844 spellings. Preserved conversational Arabic alongside formal alternatives and corrected an unwanted prefix split for `lessa`.
- **100% Standalone Native Rust Transliteration Engine (`src/engine.rs`, `data/lexicon.tsv`, `data/bigrams.tsv`):** Completely eliminated all Microsoft Maren dependencies, COM calls, registry lookups, SHA-256 verification, and legacy Maren scripts. 7arf now ships with its own built-in Egyptian, Modern Standard, and Colloquial Arabic lexicon, phonetic/consonant fuzzy variation matcher, Arabic prefix/suffix morphological composer, weighted beam-search transducer for unseen words, and context-aware bigram reranking — running entirely offline in microseconds.
- **Fixed Enter / Tab / Escape Key Propagation (`src/tsf.rs`):** Pressing `Enter` or `Tab` while selecting a candidate now consumes the key-down, key-repeat, and key-up events inside Windows TSF to prevent duplicate key events and unwanted form submissions. Outside active composition, `Enter`, `Tab`, and `Esc` pass through normally.
- **Unified `7arf` Branding:** Fixed duplicated `7 7arf` header branding across the GPUI title bar and sidebar so the stylized cyan `7` serves directly as the first character of the **7arf** wordmark, while keeping the standalone cyan `7` as the Windows application icon.
- **Independent Windows 10 & 11 Arabic Profile Support:** Removed the pre-installed Arabic language pack requirement. Registers `GUID_TFCAT_TIP_KEYBOARD`, `GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT`, and `GUID_TFCAT_TIPCAP_SYSTRAYSUPPORT` (enabling Windows Search and modern apps) and automatically adds only 7arf's minimal input profile without downloading language packs or modifying unrelated keyboards.
- **New Engine & Typing Features:** Added adjustable suggestion count (`3–9`), Arabic punctuation support (`? → ؟`, `, → ،`, `; → ؛`, preserving ASCII for Latin words and URLs), context-aware next-word suggestions, and a quick `Reset Learned` control on both Typing and Vocabulary pages.
- **Clean Restart-Free Uninstallation & Seamless Upgrades (`installer/7arf.iss`, `src/maintenance.rs`):** Added reference-counted `DllCanUnloadNow`, profile removal without forcing a keyboard switch, Windows Restart Manager (`rstrtmgr.dll`) lock inspection, optional full user-data removal on uninstall, cleanup of obsolete `0.1.x` files, and zero forced restarts.
- **License & Copyright Update:** Adopted the custom **7arf Non-Commercial License v1.0 (7arf-NC 1.0)** (`Copyright (c) 2026 I.Y. (Nin9sKi). All rights reserved.`) for 7arf's own code and linguistic data (without retroactively revoking rights granted under previously distributed versions), added an **About & License** section to the GPUI app, and added `THIRD_PARTY_LICENSES.md` preserving all third-party permissive attributions.

## 0.1.2
- Added an always-visible pinned English/Latin option at the bottom of the suggestion drop-down menu (`Esc · word · ENG`).
- Upgraded the suggestion popup (`src/popup.rs`) with flicker-free double-buffered rendering, GDI+ anti-aliased rounded pills and shortcut badges, and Windows 11 DWM rounded corners & drop shadow.
- Switched project license to MIT (`LICENSE`) and removed legacy third-party notice files.

## 0.1.1
- Migrated `7arf.exe` desktop settings app to GPU-accelerated GPUI 0.3.0 + GPUI Component 1.1.0 with Lucide icons, Windows 11 Mica translucency, custom title bar with native Snap Layouts, automatic System/Light/Dark themes, live previews, inline Franco tester, quick-add vocabulary, and shortcut rebinding.
- Added centralized design system (`src/design.rs`) and `tools/fxc_shim.rs` backed by Windows' `d3dcompiler_47.dll`.

## 0.1.0
- Initial native x86/x64 TSF input processor, candidate popup, vocabulary backup, smart URL protection, and Inno Setup installer.
