# Verification & Test Status — 7arf 0.2.0

Tested on **Windows 11 x64 build 26300** (125% DPI) with **Microsoft Maren completely uninstalled** from the host machine (`C:\Program Files\Maren for Windows 11\Engine` absent; Maren COM CLSID absent) — directly verifying standalone operation without Maren.

## 1. Automated Unit & Engine Tests (Passed)
- **x64 release (`x86_64-pc-windows-gnullvm`)**: **14 passed, 0 failed** (0.03s, 0 compiler warnings).
- **x86 release (`i686-pc-windows-gnullvm`)**: **14 passed, 0 failed** (0.04s, 0 compiler warnings).
- Coverage:
  - Standalone engine bounds validation (`engine::tests::bounds`).
  - Egyptian, MSA, Arabizi variation, hyphen-prefix, and Arabic punctuation accuracy across 26 verified test pairs (`engine::tests::egyptian_msa_and_variation_accuracy`).
  - Context-aware bigram boosting (`صباح الخير`, `عامل إيه`, `السلام عليكم`) (`engine::tests::context_aware_bigram_boosts_expected_next_word`).
  - Morphological prefix/stem joining (`welketab → والكتاب`) and OOV beam-search transliteration (`engine::tests::morphological_and_oov_transliteration_always_returns_arabic`).
  - Popup monitor edge clamping, row + pinned English/Latin footer hit-testing, wrap-around selection, and zero-Arabic fallback (`popup::monitor_edges`, `popup::hit_testing_matches_second_row_and_pinned_latin_footer`, `popup::popup_selection_and_latin_footer_fallback_behavior`).
  - Design palette invariants & `COLORREF` / `ARGB` conversions, Franco key decoding, URL boundary detection, `.7arf` backup schema validation, and non-blocking worker timeout.

## 2. Standalone Engine Benchmark (`7arf-check.exe`, 160-query corpus, offline)
- **x64**: Initialized in **8.19 ms** (`1,553` entries, `5,119` variants, `335` context pairs). 160 queries, 1,008 candidates, 0 empty — **`p50 = 10 µs`, `p95 = 44 µs`, `max = 110 µs`**.
- **x86**: Initialized in **9.14 ms**. 160 queries, 1,008 candidates, 0 empty — **`p50 = 15 µs`, `p95 = 63 µs`, `max = 137 µs`**.

## 3. Interactive Windows TSF Integration Tests (`tsf::private_document`, offline, no Maren)
Passed on **both x64 (1.66s) and x86 (1.68s)** using a real native Windows `RICHEDIT50W` control and `ITfThreadMgr` / `ITfKeyEventSink`:
- **Standalone Arabizi typing & Space commit:** `ezayak ` → `"إزيك "`, undo → `"ezayak "`, one-word English bypass (`Literal('X')`).
- **Enter key consumption (bug fix verified):** While composing `ezayak`, `OnTestKeyDown(VK_RETURN)`, `OnKeyDown(VK_RETURN)`, held key-repeat (`lParam` bit 30), `OnTestKeyUp(VK_RETURN)`, and `OnKeyUp(VK_RETURN)` ALL returned `TRUE` and committed `"إزيك"` with zero leaked Enter. A fresh `OnTestKeyDown(VK_RETURN)` after composition ended returned `FALSE` (passes normally to host app).
- **Tab key consumption:** `OnTestKeyDown(VK_TAB)`, `OnKeyDown(VK_TAB)`, `OnTestKeyUp(VK_TAB)`, `OnKeyUp(VK_TAB)` ALL returned `TRUE`, committed `"إزيك"`, and passed through normally (`FALSE`) once composition ended.
- **Escape key consumption:** Cancelled composition keeping `"ezayak"`, consumed key-down & key-up, and passed through normally (`FALSE`) outside composition.
- **Shortcut passthrough:** `Ctrl+A/C/V/X/Z` closed composition cleanly and returned `FALSE` so host shortcuts work untouched.
- **Popup focus & selection:** Keyboard `Down` + `Enter` and synthetic mouse click on row 2 both committed `"ازيك"` while preserving `GetFocus() == hwnd`.
- **Pinned English/Latin footer:** `Up` from top candidate + `Space` committed raw `"ezayak "`.
- **Context-aware phrase + Arabic punctuation:** `saba7 ` + `el5eir?` committed `"صباح الخير؟"`.
- **Protected input:** Masked password control refused composition completely.

## 4. GPUI Desktop App, Preflight, Restart Manager & Security Verification
- **`profile-trial.exe preflight`**: Exit `0` (verified with Maren uninstalled).
- **`profile-trial.exe check-locks`**: Exit `0` on unlocked `sevenarf64-020.dll` (verified Windows Restart Manager `rstrtmgr.dll` session lifecycle).
- **GPUI `7arf.exe --smoke`**: Exit `0` in `2,029 ms` (all 6 pages rendered via Direct3D 11 + Mica).
- **GPUI live visual inspection (125% DPI, `1127×776`)**: Verified Dark & Light `General`, `Typing`, `Vocabulary`, `Shortcuts`, `Indicator`, and `Diagnostics`:
  - Confirmed unified **`7arf`** cyan wordmark (no duplicated `7`) in both title bar and sidebar.
  - Confirmed green **`Standalone offline engine ready`** status with Maren uninstalled.
  - Confirmed new **Suggestion count (`3–9`)** picker, **Arabic punctuation** toggle, **Reset Learned** button, and **Standalone Rust Engine** diagnostics card.
  - Confirmed clean `--exit` (`code = 0`) on Dark & Light sessions; 3s idle sample: `46.88 ms` CPU, `86.3 MB` private bytes, `71.3 MB` working set.
- **PE Import Table Audit (`llvm-objdump -p`)**: Verified `sevenarf64-020.dll`, `sevenarf32-020.dll`, `7arf.exe`, and `profile-trial.exe` import ONLY standard Windows system DLLs — zero Maren DLLs, zero VC90 runtimes, zero networking libraries.
- **Distribution & Windows Defender**: Built `dist/7arf-Setup-0.2.0.exe` (SHA-256 `bcc902a5613dc2d05870a07a6e05f3802e75d18f6eabf169f0ee4dc1452aa5bd`), verified `12/12` entries in `dist/SHA256SUMS` (`ok=12 fail=0`), verified executable `CompanyName = I.Y. (Nin9sKi)` and `LegalCopyright = Copyright (c) 2026 I.Y. (Nin9sKi). All rights reserved.` across all binaries and the installer, and ran Windows Defender custom scan on `dist/` (`found no threats`, exit `0`).

## 5. Tests Not Executed in This Environment (Known Unverified Scope)
- **Clean Windows 10 / Windows 11 VM without Arabic language pack:** No isolated clean VM was available on this host; independent profile installation (`InstallLayoutOrTip` without pre-installed Arabic HKL) was implemented and statically/API-verified, and should be validated in a clean English-only VM before public wide release.
- **Interactive UAC execution of `7arf-Setup-0.2.0.exe` (upgrade over `0.1.2`, repair, uninstall, reinstall):** Deferred to user UAC approval to avoid silently mutating the user's host `Program Files` and keyboard registrations without consent.
- **Live typing in third-party GUI apps:** Chrome, Firefox, Zen Browser, Edge, Discord, Microsoft Office, Notepad, and Windows Search live keyboard sessions were NOT automated (only native Windows `RICHEDIT50W` TSF edit sessions & key-event sinks were automated).
- **Physical multi-monitor drag and sleep/resume transitions:** Monitor edge math is unit-tested; physical multi-monitor hardware and power transitions were not run.
