# Privacy and Security

Araglyph runs its transliteration engine, candidate ranking, personal shortcuts, typo correction, and optional learning 100% locally. Typing never requires an internet connection and the 32-bit and 64-bit TSF input DLLs (`araglyph32-030.dll`, `araglyph64-030.dll`) make zero network calls and contain zero network DLL imports.

## Input Protection
The input service refuses secure-mode contexts (`TF_TMF_SECUREMODE`) and checks for read-only controls, disabled TSF compartments, password styles/masks (`ES_PASSWORD`, `EM_GETPASSWORDCHAR`), and private/password input scopes (`IS_PASSWORD`, `IS_PRIVATE`, `IS_NUMERIC_PASSWORD`, `IS_NUMERIC_PIN`, `IS_ALPHANUMERIC_PIN`). In hosted editors that omit `GUID_PROP_INPUTSCOPE`, Araglyph requires an active focused editor with enabled TSF compartments and keeps disk learning strictly disabled (`Field::NoLearning`).

## Local User Data
- **Settings & per-app pauses:** Stored under `HKCU\Software\Araglyph`. Per-app pauses record only the lowercase executable filename (e.g., `Paused.notepad.exe`) and can be cleared anytime from Settings.
- **Vocabulary & local backups:** Stored under `%LOCALAPPDATA%\Araglyph\` (`vocabulary.tsv`, `vocabulary.previous.tsv`, and `auto-backup.araglyph`). Keep exported `.araglyph` / `.tsv` backups private. Disabling automatic local backup stops future snapshots without deleting the last recovery copy; choosing to remove personal data during uninstall deletes all Araglyph user data and backups.
- **Sentence context:** Holds at most three recent Arabic words in volatile RAM for the active focused field only. Cleared immediately on punctuation, cursor navigation, focus loss, or protected fields — never logged or written to disk.

## Manual Update Checker
Clicking **Diagnostics → Check for updates** inside `Araglyph.exe` sends a single on-demand HTTPS `GET` request to `https://api.github.com/repos/Nin9sKi/Araglyph/releases/latest` using Windows' built-in `winhttp.dll` to compare version tags. It never runs automatically at startup or in the background, sends no user identifiers or telemetry, and never downloads or executes files automatically.

## Installer Verification
Verify published SHA-256 checksums (`SHA256SUMS`) before running `Araglyph-Setup.exe`. Unsigned builds may display a Windows SmartScreen warning until signed with an Authenticode certificate. Setup validates staged file SHA-256 hashes against the extracted package, verifies both COM views, the registered profile display name (`Araglyph`), and the installed engine, and rolls back cleanly on failure.

## Licensing
Araglyph is governed by the [Araglyph Non-Commercial License v1.0](../LICENSE). Independent third-party open-source components retain their own licenses as documented in [THIRD_PARTY_LICENSES.md](../THIRD_PARTY_LICENSES.md).
