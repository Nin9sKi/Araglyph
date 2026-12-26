# Changelog

## 0.3.0 — Araglyph Rebrand & Eight Optional Typing Features

### Rebrand & Safe Migration
- **Renamed from 7arf to Araglyph** (*One language. Two scripts.* — Native Franco Arabic transliteration for Windows).
- Minimalist **Araglyph** typography wordmark featuring an oversized uppercase cyan **A** (`#00D8F0`) paired with smaller lowercase theme-aware **raglyph** lettering, and a custom cyan-on-obsidian Arabic-Latin **A** glyph application icon across the app, taskbar, system tray, installer, and shortcuts.
- Updated executable (`Araglyph.exe`), installer (`Araglyph-Setup.exe`), 32-bit & 64-bit TSF services (`araglyph32-030.dll`, `araglyph64-030.dll`), and Windows input profile display name (`Araglyph`).
- **Safe, recoverable migration from 7arf:** Upgrading over an existing 7arf installation preserves user preferences, custom vocabulary, shortcuts, and learned choices, updates the existing Windows input profile in place without creating duplicates, removes obsolete 7arf installation files and entries after verification succeeds, and rolls back cleanly if installation fails.
- Portable `.araglyph` backup format (`Araglyph v2`) now preserves all feature toggles and preferences while maintaining full backward compatibility with legacy `.7arf` backups.

### Eight Optional Typing Features (All Configurable, Offline, Off by Default)
1. **Smart English detection:** Preserves common English words and technical terms naturally in mixed Franco Arabic conversations while protecting everyday Franco words (`we`, `had`, etc.) and keeping Arabic suggestions available.
2. **Sentence-aware suggestions:** Improves candidate ranking using up to three preceding Arabic words across both standard and hosted/chat editors (RichEdit, browsers, Discord, WhatsApp).
3. **Per-app preferences:** Pause or resume Araglyph per application with **Ctrl + Alt + F10**, and view or resume saved paused apps directly in Settings.
4. **Automatic typo correction:** Recognizes single-edit Franco typing mistakes for unfamiliar spellings (5–24 chars) without overriding exact dictionary hits or valid morphological words.
5. **Personal shortcuts:** Define custom abbreviations and sentence expansions (`/brb = راجع حالاً`, up to 200 characters) in Vocabulary and expand them with Space or Enter.
6. **Emoji suggestions:** Offers contextually relevant emoji candidates as the second option for common Arabic/Franco expressions.
7. **Automatic local backup:** Automatically saves a validated local recovery snapshot of both preferences and personalized vocabulary before changes, with safe atomic restoration from Vocabulary.
8. **Compact horizontal suggestions:** Optional side-by-side 3-choice horizontal candidate bar alongside the classic vertical list, supporting both Left/Right and Up/Down arrow navigation.

- **Improved Undo (`Ctrl + Z` & custom `Ctrl + Alt + <key>`):** Supports both Left and Right Alt for the configured undo shortcut, preserves undo across modifier/IME keys, captures post-composition anchors cleanly, and handles non-breaking space (`NBSP`) normalization in modern chat and browser editors.

### Manual Update Checker
- Added an on-demand **Check for updates** control in **Diagnostics** that manually checks GitHub Releases over HTTPS only when clicked (never automatically, never in the TSF DLLs, and never downloading or installing updates automatically).

---

## 0.2.0 — Standalone Engine, Chat Compatibility & Clean Uninstaller (as 7arf)
- **Undo** support for immediate Ctrl+Z and the configured undo shortcut with exact UTF-16 span verification.
- **Chat editor compatibility:** Uses focused TSF documents and Windows IME coordinates when standard caret rects are missing, with fallback menu placement and guarded learning.
- **100% Standalone Native Rust Transliteration Engine:** Built-in Egyptian, Modern Standard, and Colloquial Arabic lexicon (1,837 entries, 5,844 spellings) and 335 context-aware bigrams with phonetic/consonant matching, morphological composition, and weighted beam search — zero external engine dependencies.
- **Strict Enter / Tab / Escape Key Handling:** Consumes key-down, key-repeat, and key-up during active composition so committing a suggestion never accidentally submits forms.
- **Independent Windows 10 & 11 TSF Profile:** Registers Immersive/Windows Search categories, works without a pre-installed Arabic language pack, and uninstalls cleanly without forcing a restart.
- **Windowless Installer Verification:** Registers both COM views, enables the original user's profile, and verifies both architectures in hidden STA processes with bounded retry for transient profile lookup delays.

## 0.1.2
- Added pinned English/Latin fallback row (`Esc · word · ENG`) at the bottom of the candidate menu.
- Upgraded candidate popup with flicker-free double-buffered GDI+ rendering and Windows 11 DWM rounded corners.

## 0.1.1
- Migrated desktop settings app to GPU-accelerated GPUI 0.3.0 + GPUI Component 1.1.0 with Lucide icons, Mica translucency, automatic System/Light/Dark themes, live previews, and inline Franco tester.

## 0.1.0
- Initial native x86/x64 TSF input processor, candidate popup, vocabulary backup, URL protection, and Inno Setup installer.
