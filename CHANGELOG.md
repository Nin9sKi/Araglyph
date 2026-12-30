# Changelog

## 0.4.3 — Near-Word Suggestions & Universal App Compatibility (Word, PowerPoint & More)

### Suggestion Menu Placement
- **Near-word anchoring & layout tracking:** Reworked candidate popup positioning to track active word coordinates via `ITfTextLayoutSink::OnLayoutChange` and post-layout read-only TSF refreshes, keeping suggestions directly next to the typed word instead of drifting or jumping away when an app hasn't finished laying out newly typed text yet.
- **No more mouse-pointer jumps:** Removed the mouse-cursor (`GetCursorPos`) fallback, preserved confirmed word coordinates across keystrokes of the same word, fixed `(0, 0)` Win32 caret rejection, accepted clipped single-line and large-font (e.g. PowerPoint heading) rects, and added safe post-layout MSAA caret (`OBJID_CARET`) fallback.

### Universal App & Microsoft Office Support
- **Microsoft Word, PowerPoint, and universal desktop app support:** Fixed input-scope handling (`GUID_PROP_INPUTSCOPE` returning `E_NOTIMPL` / `E_FAIL`) that previously prevented Araglyph from typing in Microsoft Word, PowerPoint, Excel, Outlook, OneNote, Notepad++/Scintilla, Qt/Telegram, WPF, Java, LibreOffice, and other native or CUAS apps — while keeping disk learning disabled in unverified fields (`Field::NoLearning`) and keeping all password, PIN, private, read-only, disabled, and secure-mode protections intact.
- **Broader host resilience:** Added `ITfInsertAtSelection` fallback to selection ranges for partial TSF hosts, BiDi-safe active composition checks, async fallback when clicking candidates in momentarily locked hosts, immediate composition cleanup when switching between text boxes (such as PowerPoint slides and notes), and owned/UWP window resolution for dialogs and embedded panes.
- **Persistent Windows taskbar icon across upgrades:** Pointed the registered Windows TSF profile icon permanently to `Araglyph.exe` (instead of versioned DLLs moved aside on upgrade) and refreshed the profile and Windows Shell icon cache during upgrades so the Araglyph icon stays visible in the taskbar language indicator instead of falling back to `ع`.
- Updated 32-bit and 64-bit TSF services (`araglyph32-043.dll`, `araglyph64-043.dll`); fully compatible with the existing optional Language Pack without reinstalling it.

## 0.4.2 — Smarter Arabic Engine, Optional Offline AI Suggestions, Arabic UI & Language Tools

### Transliteration Engine & Egyptian Chat
- **Prefix-guided Arabic dictionary search:** Reworked ranking for unfamiliar and long words using an embedded 142,798-word Arabic frequency table (`data/arabic-frequency.tsv`) alongside the expanded built-in dictionary (1,979 entries, 6,342 spelling variants, 378 context pairs).
- **Definite-article + vowel & compound-prefix accuracy:** Fixed words starting with `al`/`el`/`wel`/`bel`/`fel`/`lel` followed by a vowel or `2`, plus trailing `-aa` → `-اء` forms (e.g. `alestina3y` → `الاصطناعي`, `welestina3y` → `والاصطناعي`, `alektesad` → `الاقتصاد`, `elmo7adara` → `المحاضرة`, `elmowasafat` → `المواصفات`, `elmostawa` → `المستوى`, `alzakaa` → `الذكاء`, `almamlokah` → `المملوكة`, `wokala2` → `الوكلاء`, `alsha5syah` → `الشخصيه`).
- **Expressive Egyptian chat typing & richer menus:** Restored full multi-choice suggestion menus without losing top-choice accuracy, and added expressive word stretches (`yastaaaaaaaaaaaaaa` → `ياسطىيييييي` alongside `ياسطى`) and Arabic laughter (`hahahahaha` → `ههههههههههههههه`, `hhhhhhhh` → `هههههههه`).

### Optional Offline AI & Language Pack
- **Separately installable Language Pack (completely optional, ~2.5 GB):** Powered locally by Qwen3-4B (Q4_K_M) via `llama.cpp` on CPU. Base Araglyph (~11 MB) works 100% offline without downloading it.
- **Fast opt-in AI suggestions while typing:** Turn on **Typing → AI suggestions** (off by default) to use a warm local background helper over a local-only Windows named pipe (no internet, no open network ports, auto-unloads after 5 minutes idle or when disabled). Scores ambiguous words in sentence context (`كأس el3alam` → `العالم`, `طلب el3alam` → `العلم`, `أدرس في elgama3a` → `الجامعة`, `مش لاقي el7al` → `الحل`) in ~0.3–0.6 seconds once loaded, works in browsers and chat apps (strictly excluded from password/private fields), preserves emoji slots, shows a subtle **AI… / AI** badge in the candidate popup, and previews AI ranking in Settings.
- **Language tools (`Ctrl + 7`):** Built-in **Arabic to Franco** works with zero extra downloads. With the optional Language Pack installed, also unlocks offline **Translate to English**, **Translate to Arabic**, **Correct Arabic**, **Finish sentence**, **Ask AI**, and an opt-in **Add Tashkeel** button (hidden by default; normal typing is unchanged).

### Desktop App, Typing Reliability & Updates
- **Arabic Settings interface:** Added a one-click **العربية / English** switch on the first row of **General** with RTL layout, and fixed Theme, Floating Indicator, and Opacity controls when Settings is displayed in Arabic.
- **Fixed held-Backspace deletion:** Holding Backspace through the end of an active Franco word now smoothly continues deleting previously committed Arabic words behind the cursor instead of stopping.
- **Optional verified auto-install on manual update check:** Off by default under **Diagnostics**; verifies an immutable GitHub Release, file size, and SHA-256 digest before requesting Windows administrator approval.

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
