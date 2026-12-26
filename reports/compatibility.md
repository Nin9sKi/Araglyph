# Windows 10 & 11 Compatibility Matrix — 7arf 0.2.0

Host verified on Windows 11 x64 build 26300 with Microsoft Maren completely absent.

| Area | Status | Evidence & Limits |
|---|---|---|
| Standalone operation (no Maren) | **Verified** | All 14/14 unit tests (x86 & x64), `7arf-check.exe` (160 queries), `profile-trial.exe preflight`, `private_document` (x86 & x64), and GPUI `7arf.exe` passed with Maren uninstalled. |
| Native x86 & x64 TSF RichEdit (`RICHEDIT50W`) | **Verified** | Passed live edit-session and `ITfKeyEventSink` tests on both 64-bit and 32-bit architectures. |
| Enter / Tab / Esc key consumption | **Verified (TSF sink)** | Verified `OnTestKeyDown`, `OnKeyDown`, key-repeat (`lParam` bit 30), `OnTestKeyUp`, and `OnKeyUp` all consume `Enter`, `Tab`, and `Esc` during composition and pass through (`FALSE`) outside composition. |
| Candidate popup & pinned English row | **Verified** | Verified live Dark/Light GDI+ + DWM rounded popup, focus preservation, row-2 mouse click, `Up` → pinned English row, and adjustable count (3–9). |
| Context-aware suggestions & Arabic punctuation | **Verified** | Verified `saba7 el5eir?` → `صباح الخير؟`, bigram boosting, and Latin punctuation preservation. |
| Shortcut passthrough & password refusal | **Verified (RichEdit)** | Verified `Ctrl+A/C/V/X/Z` passthrough and masked password refusal in native `RICHEDIT50W`. |
| Windows Restart Manager lock check | **Verified (API)** | `profile-trial.exe check-locks` executed cleanly via `rstrtmgr.dll` (exit 0 on unlocked DLL). |
| Clean Windows 10/11 without Arabic language pack | **Implemented, VM test pending** | Preflight no longer requires Arabic HKL; `InstallLayoutOrTip` adds only 7arf's minimal `0x0C01` profile and registers `GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT`. Not yet tested on a clean English-only VM. |
| Chrome, Firefox, Zen, Edge, Discord, Office, Notepad, Windows Search | **Interactive test pending** | Real third-party desktop app sessions require interactive user testing after running `7arf-Setup-0.2.0.exe`. |
| In-place upgrade (`0.1.x → 0.2.0`), repair, restart-free uninstall & reinstall | **Implemented, UAC test pending** | Deferred to user UAC approval so host `Program Files` is not silently altered during automated build verification. |
| Physical multi-monitor drag & sleep/resume | **Pending** | Monitor edge clamping is unit-tested; physical multi-monitor hardware and power transitions were not tested. |
