# Araglyph 0.4.3 local preview

## Fixes & Verification

On Windows 11 x64, release-mode builds and serialized tests (`--test-threads=1`) passed on both architectures with **zero warnings**:

- **Near-word candidate popup placement (`src/popup.rs`, `src/tsf.rs`):** Added `ITfTextLayoutSink::OnLayoutChange` tracking, post-layout read-only `GetTextExt` refresh, active composition-range anchoring, MSAA `OBJID_CARET` fallback outside `DoEditSession`, `(0, 0)` Win32 caret support, large-heading/multi-monitor rect validation, and removed the mouse-cursor (`GetCursorPos`) fallback. Verified via `popup::anchor_validation_and_reposition_handle_multimonitor_and_large_text` alongside existing multi-monitor, hit-testing, and layout tests.
- **Microsoft Word, PowerPoint & universal app compatibility (`src/tsf.rs`, `src/popup.rs`):** Allowed verified writable, non-disabled TSF/CUAS contexts that omit optional `GUID_PROP_INPUTSCOPE` (`E_NOTIMPL`/`E_FAIL`) to type with disk learning disabled (`Field::NoLearning`), handled integer `InputScope` variants, added `ITfInsertAtSelection` fallback and BiDi-safe composition checks, resolved owned/UWP windows cleanly, and kept all password/PIN/private/read-only/disabled/secure-mode protections intact (`tsf::protected_input_scopes_are_blocked` + RichEdit password/compartment tests).
- **Automated unit & suggestion tests:** x64 lib **32/32**, x86 lib **32/32**, x64 suggestions **8/8**, x86 suggestions **8/8**, x64 GUI bin **3/3**, `Araglyph.exe --smoke` exited `0`.
- **Offline engine benchmark (`araglyph-check.exe`, 1,979 entries, 6,342 variants, 378 pairs, 160 queries, 1,110 candidates, 0 empty):** x64 `12.17 ms` init / `p50=46 µs` / `p95=203 µs` / `max=871 µs`; x86 `11.71 ms` init / `p50=58 µs` / `p95=237 µs` / `max=495 µs`.
- **PE & subsystem audit:** Both x64 & x86 `araglyph.dll` have **zero network imports** (standard Windows DLLs only, including local `oleacc.dll` for caret location).
- **Taskbar icon persistence (`src/bin/araglyph-helper.rs`, `src/maintenance.rs`):** Registered `IconFile` against permanent `Araglyph.exe`, re-registered profile on icon-path migration, and notified Windows Shell (`SHChangeNotify`) in both admin and user contexts.
- **Installer package:** `Araglyph-Setup.exe` (`11,094,867` bytes, SHA-256 `047025e8cca1ded9efaf8c15aab576fc4188e8c7a61b57641e5feeb4adb842bc`, DLLs `araglyph64-043.dll` / `araglyph32-043.dll`). Compatible with the existing optional Language Pack without reinstalling it.

## Open Checks (Not Yet Performed for 0.4.3)

- Live Windows upgrade of v0.4.3 over prior installations, interactive typing verification inside Microsoft Word, PowerPoint, browsers, and chat apps after installing `Araglyph-Setup.exe`, Windows 10 clean-VM checks, and Windows Defender scanning of the unsigned 0.4.3 installer remain to be verified upon user installation.

# Araglyph 0.4.2 local preview

## Fixes & Verification

On Windows 11 x64, release-mode builds and serialized tests (`--test-threads=1` with a project-local temp directory) passed on both architectures with **zero warnings**:

- **Held Backspace fix (`src/tsf.rs`):** Post-commit key-repeat swallowing is now restricted to commit/cancel/shortcut keys (`Tab`, `Enter`, `Esc`, `F1–F10`) and clears stale key-up tracking outside composition. Verified via automated headless RichEdit TSF test (`isolated_optional_features_richedit`) holding Backspace (`is_repeat = true`) through an open Franco word and confirming subsequent repeats pass straight through to delete committed Arabic text.
- **Arabic transliteration engine upgrade (`src/engine.rs`, `src/engine/attested.rs`):** Added O(log N) binary-search prefix checking against the sorted 142,798-word Arabic frequency table (`has_prefix` / `has_prefix_or_clitic`), dual-track prefix-guided beam search, stem-start vowel/`2` handling after `al`/`el`/`wel`/`bel`/`fel`/`lel`/`kel`, and trailing `-aa` → `-اء` support.
  - **x64 & x86 suggestion tests (`tests/suggestions.rs`):** **8/8 passed** on both x64 and x86, including 41 new `al+vowel`/long Arabic word cases (`alestina3y` / `elestina3y` / `alestena3y` / `al2estina3y` → `الاصطناعي`, `welestina3y` → `والاصطناعي`, `belestina3y` → `بالاصطناعي`, `alzakaa` → `الذكاء`, `alektesad` / `eleqtesad` → `الاقتصاد`, `alentekhabat` → `الانتخابات`, `alestethmar` → `الاستثمار`, `alettifaq` → `الاتفاق`, `elmo7adara` → `المحاضرة`, `elmowasafat` → `المواصفات`, `elmostawa` → `المستوى`, `alekhtiyar` → `الاختيار`, `ale7teyagat` → `الاحتياجات`, `al2awkat` → `الأوقات`, `al2adawat` → `الأدوات`, `al2asdeqa2` → `الأصدقاء`, `aleslam` → `الإسلام`, `alensan` → `الإنسان`, `el2e3lam` → `الإعلام`, etc.).
  - Preserved all existing checks: `yastaaaaaaaaaaaaaa` → `ياسطىيييييي`, `hahahahaha` → `ههههههههههههههه`, `almamlokah` → `المملوكة`, `wokala2` → `الوكلاء`, `alsha5syah` → `الشخصيه`, Egyptian **265/269**, Formal **100/100**, Additional **100/100**, Mixed **100/100**.
  - Offline engine benchmark (`araglyph-check.exe`, 1,979 entries, 6,342 variants, 378 pairs, 160 queries, 1,110 candidates, 0 empty): x64 `13.42 ms` init / `p50=47 µs` / `p95=246 µs` / `max=663 µs`; x86 `13.16 ms` init / `p50=77 µs` / `p95=452 µs`.
- **Fast warm local AI worker (`src/ai_worker.rs`, `src/live_ai.rs`, `src/popup.rs`, `src/tsf.rs`, `src/ui/app_view.rs`):**
  - Reuses the existing installed Language Pack (`llama.dll` + `ggml.dll` + `Qwen3-4B-Q4_K_M.gguf`) inside a single-instance local named-pipe worker (`araglyph-helper.exe ai-worker`, zero network/HTTP, auto-unloads after 5 min idle or immediately on toggle-off / `ai-stop`).
  - Uses exact conditional log-probability scoring with KV prefix caching: `ai_worker::warm_worker_speed_and_accuracy` passed **6/6** cases (`كأس el3alam` → `العالم` 560 ms, `أدرس في elgama3a` → `الجامعة` 409 ms, `محاضرة في elgama3a` → `الجامعة` 378 ms, `مش لاقي el7al` → `الحل` 384 ms, `طلب el3alam` → `العلم` 315 ms, `محمد 3ala` → `علي` 311 ms; one-time model load 2.84 s).
  - Fixed `protect_first` so ambiguous words (`el3alam`, `elgama3a`, `el7al`, `3alam`) stay open for contextual AI ranking while preserving pinned/unambiguous/expressive words; enabled live AI in browsers & chat apps (`field != Field::Protected`, password/private fields still excluded); kept emoji rows intact; added subtle `AI…` / `AI` indicator in popup footer; wired AI warm-up/stop and live AI preview into Settings.
- **Automated unit & model tests:** x64 lib **30/30**, x86 lib **30/30**, x64 GUI bin **3/3**, `live_ai::real_ranking` passed (12.31 s), `language::offline_model` passed (43.56 s), `Araglyph.exe --smoke` (EN + AR, 7 pages each) exited `0` (5.08 s).
- **PE & subsystem audit:** Both x64 & x86 `araglyph.dll` have **zero network imports**; `Araglyph.exe`, `araglyph-helper.exe`, and x64/x86 `araglyph-probe.exe` all use the Windows GUI subsystem.
- **Preview installer package:** `target/packages/Araglyph-Setup-0.4.2.exe` (`11,042,142` bytes, SHA-256 `061fb3573955f6e9d7e538ccaf1221f19daa086c1ed0205952ec637a290913b6`, DLLs `araglyph64-042.dll` / `araglyph32-042.dll`). Compatible with the existing Language Pack (no Language Pack reinstall required). `dist/` (v0.3.0) and `Araglyph-github/` were left untouched.

## Open Checks (Not Yet Performed for 0.4.2)

- Live Windows upgrade of `Araglyph-Setup-0.4.2.exe` over installed `0.4.1`, installed COM/TSF verification against `042` DLLs, interactive typing checks in third-party desktop apps (Notepad, Chrome/Edge, Discord, WhatsApp) with live `ai-worker`, and Windows Defender scan of `Araglyph-Setup-0.4.2.exe` remain to be tested upon user installation.

# Araglyph 0.4.1 local preview

## Keyboard & Engine

On Windows 11 x64, release-mode builds and serialized tests (`--test-threads=1` with a project-local temp directory) passed on both architectures with zero warnings:

- **x64 & x86 library tests:** **30/30 passed** on x64 and **30/30 passed** on x86 (4 ignored: `live_ai::real_ranking`, `popup_live_desktop_render`, `installed_richedit`, `private_document`), including `live_ai::safe_first_choices`, `popup_selection_and_latin_footer_fallback_behavior`, `isolated_optional_features_richedit`, and `undo_utf16_matches_nbsp_and_exact_text`.
- **x64 & x86 suggestion tests (`tests/suggestions.rs`):** **7/7 passed** on both x64 and x86:
  - Expressive chat cases: `yastaaaaaaaaaaaaaa` → `ياسطىيييييي` (with `ياسطى` included), `hahahahaha` → `ههههههههههههههه`, `HaHaHaHaHa!` → `ههههههههههههههه!`, `hhhhhhhh` → `هههههههه`.
  - Original ranking checks across menu sizes 1, 3, 5, 9, and 15: `almamlokah` → `المملوكة`, `wokala2` → `الوكلاء` (includes `وكلاء`, excludes malformed `وكلء`), `alsha5syah` → `الشخصيه` (with `الشخصية` second).
  - Full distinct menus verified at limits 3, 5, and 9 (`almamlokah`, `wokala2`, `alsha5syah`, `ma7soba`, `almamlakah`, `ezayak`).
  - Normalized first-choice regression sets: Egyptian **265/269**, Formal **100/100**, Additional **100/100**, Mixed **100/100** (unchanged from 0.4.0).
- **Offline engine check (`araglyph-check.exe`, 1,979 entries, 6,342 variants, 378 context pairs, 160 queries, 1,111 candidates, 0 empty):**
  - x64: `13.28 ms` startup, `p50=32 µs`, `p95=100 µs`, `max=229 µs`.
  - x86: `18.17 ms` startup, `p50=51 µs`, `p95=141 µs`, `max=369 µs`.
- **PE & subsystem audit (`llvm-objdump -p`):** Both `araglyph.dll` binaries (x64 & x86) import standard Windows DLLs only (zero network imports) and use the Windows GUI subsystem. `Araglyph.exe`, `araglyph-helper.exe`, and x64/x86 `araglyph-probe.exe` all use the Windows GUI subsystem.

## Local AI, Desktop App & Packaging

- **Desktop app unit tests (`Araglyph.exe`):** **3/3 passed** (update eligibility gates, release version parsing, Tashkeel rewrite rejection).
- **Local Qwen3-4B tests (`target/language-pack`, 100% offline):**
  - `live_ai::real_ranking`: **passed** (13.42 s) — selected `العالم` for `كأس el3alam`, respected pinned first choice, and respected cancellation.
  - `language::offline_model`: **passed** (52.90 s) — verified English translation, Arabic translation, Arabic grammar correction, opt-in Tashkeel, sentence completion, and generation.
- **English & Arabic UI smoke test (`Araglyph.exe --smoke`):** exited `0` (5.45 s), cycling through all 7 pages in both English and Arabic. Fixed Arabic-mode registry key bugs in `src/ui/app_view.rs` where Theme, Indicator, and Opacity controls had accidentally passed translated strings as setting keys.
- **Preview installer package:** `target/packages/Araglyph-Setup-0.4.1.exe` (`11,020,723` bytes, SHA-256 `1c475f9f74a8303f968e9b9b7acc9311a39016d0f689d6269d64db1e7433eeef`). Compatible with the existing 0.4.0 Language Pack in `target/packages/LanguagePack`. `dist/` (v0.3.0) and `Araglyph-github/` were left untouched.

## Open Checks (Not Yet Performed for 0.4.1)

- No live Windows installation, upgrade over 0.3.0/0.4.0, COM/TSF probe against installed `041` DLLs, or Defender scan of `Araglyph-Setup-0.4.1.exe` was run.
- Live AI candidate review after the 400 ms pause was verified via unit tests (`live_ai::real_ranking`, `live_ai::safe_first_choices`, `popup_selection_and_latin_footer_fallback_behavior`) rather than live interactive typing inside external desktop apps (Notepad, browsers, Discord, WhatsApp) with the Language Pack installed in `Program Files`.
- Interactive physical-keyboard spot checks for Undo, Arabic Settings switching, and expressive chat typing in third-party apps remain to be tested after installing 0.4.1.

# Araglyph 0.4.0 local preview

## Keyboard

On Windows, the release-mode x86 and x64 runs each passed 29 library tests and 6 ranking tests. The three interactive or installed-service tests were excluded on each architecture. The test environment used a project-local temporary directory and serialized tests. Both DLL import lists were checked for network dependencies. The engine reported 1,978 entries, 6,342 spelling variants and 378 context pairs. The additional independent Arabic frequency table has 142,798 rows.

Both architectures returned المملوكة for `almamlokah`, الوكلاء for `wokala2`, and الشخصيه for `alsha5syah`. Tests compare exact strings at limits 1, 3, 5, 9 and 15. A separate test checks first-choice dictionary membership for all supported exact keys. That check measures adherence to the dictionary, not intended meaning.

## First-choice samples

These hand-written examples are for regression testing. The comparison ignores diacritics and spaces and folds common alef, yeh and feminine-ending variants. The middle column records the first evaluation of each sample during development. Later samples were evaluated after the preceding improvements. We used the misses for additional tuning, including those in `holdout.tsv`. None of these files is now an independent accuracy benchmark.

| Sample | 0.3.0 | First evaluation in development | Final regression run |
| --- | ---: | ---: | ---: |
| Egyptian chat | 243/269 | 262/269 | 265/269 |
| Formal Arabic | 61/100 | 87/100 | 100/100 |
| Additional words | 58/100 | 81/100 | 100/100 |
| Mixed sample | 69/100 | 92/100 | 100/100 |

The remaining four differences include alternative spellings, the presence of the definite article and the ambiguous `elgama3a`. The preceding word رايح changes the latter from الجماعة to الجامعة. Custom vocabulary and optional typing features can change the final ordering.

## Desktop and deployment

The GPUI smoke test cycled through seven pages in both languages. The optional model was exercised with short synthetic inputs in both translation directions, Arabic correction, vocalization, completion and text generation. Output quality varies. The network updater's release eligibility checks ran with synthetic metadata. No live upgrade, Windows installation, registry migration or external chat app verification was performed for 0.4.0. Do not infer those results from the previous build below.

# Araglyph 0.3.0 Verification Status

| Check (Windows 11 x64) | Result |
| --- | --- |
| Automated unit & isolated TSF tests (x64 & x86) | **26/26 passed** on x64 and **26/26 passed** on x86 (0 warnings), plus **1/1** desktop app test (GitHub release version parsing/comparison). |
| Isolated end-to-end TSF tests for all 8 v0.3.0 features & Undo | Passed on both x64 and x86 via headless RichEdit TSF (`isolated_optional_features_richedit` & `undo_utf16_matches_nbsp_and_exact_text`): smart English detection (including Franco `we` preservation), sentence-aware suggestions (`kol sana wenta tayeb` → `كل سنة وأنت طيب`), automatic typo correction (`ezyaak` → `إزيك`, preserving `welketab`), personal shortcuts (`brb` → `راجع حالاً`), emoji suggestions (`mabrook` → `🎉`), compact horizontal navigation (`→` + Enter), per-app pause/resume (`Ctrl+Alt+F10`), automatic local backup/restore of preferences and vocabulary, and `Ctrl+Alt+Z` (`UndoKey=90`) restoration with both Left Alt and Right Alt plus NBSP (`0x00A0`) space matching. |
| Installed 32-bit and 64-bit services (`probe64.exe`, `probe32.exe`) | Passed on both architectures: COM creation, `AraglyphCheckEngine` DLL export, installed disk dictionaries, profile identity, displayed Windows profile name (`Araglyph`), all three required TSF categories, enabled user state, and headless key-sink lifecycle. |
| Installed RichEdit COM tests (`installed_richedit`, x64 & x86) | Passed on both architectures loading the real installed `araglyph64-030.dll` and `araglyph32-030.dll`: Enter/Space commits, `Ctrl+Z` and configured Undo restoration, Arabic punctuation, `Ctrl+A/C/V/X/Z` passthrough, disabled contexts, and masked password protection. |
| Desktop companion (`Araglyph.exe`) | `--smoke` rendered all 6 GPUI settings pages and exited `0` (2.41 s). Steady-state 3-second tray idle measured **0.00 ms CPU**, **73.7 MB** working set / **74.3 MB** private memory, and clean `--exit`. |
| Migration, rollback, upgrade, repair & uninstall | Verified on Windows 11 x64: forced rollback during 7arf v0.3.0 → Araglyph v0.3.0 restored 7arf cleanly (`exit 7`); full migration upgraded in place with `exit 0`, preserved all 9 user registry settings, renamed Windows TSF profile to `Araglyph` without duplicates, and removed `C:\Program Files\7arf` and legacy Start Menu/registry entries; same-version upgrade, `repair`, clean uninstall, and clean reinstall all passed with `exit 0`, `Need to restart Windows? No`, zero unrelated keyboard changes, and `8/8` installed payload SHA-256 hash matches. |
| Offline engine benchmark (160 queries, 1,837 entries, 5,844 variants, 335 bigrams) | 969 candidates, 0 empty results. x64: 8.83 ms startup, 11 µs median, 48 µs p95, 106 µs max. x86: 12.29 ms startup, 16 µs median, 82 µs p95, 156 µs max. |
| PE import & subsystem audit | Both TSF DLLs import standard Windows DLLs only (zero Maren, VC90, or network DLLs). `Araglyph.exe`, `araglyph-helper.exe`, `probe64.exe`, and `probe32.exe` all use the Windows GUI subsystem (zero console windows during setup). |
| Windows Defender scan | `MpCmdRun.exe` scanned `dist/` (including `Araglyph-Setup.exe` and all binaries): **0 threats found** (`exit 0`). Installer is unsigned. |

## Scope & Open Live Checks
- Automated and installed RichEdit tests exercise the real COM/TSF services directly through `ITfKeyEventSink` without injecting physical desktop keystrokes into third-party windows.
- Live physical typing across third-party desktop apps (Notepad, Chrome/Edge/Firefox, Discord, WhatsApp, Office, Windows Search), Windows 10 clean-VM installation without an Arabic language pack, separate administrator accounts, and physical multi-monitor hot-plug transitions should be verified interactively on target machines.
