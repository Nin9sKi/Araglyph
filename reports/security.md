# Privacy and Security

Araglyph runs its transliteration engine, candidate ranking, personal shortcuts, typo correction, and optional learning 100% locally. Typing never requires an internet connection and the 32-bit and 64-bit TSF input DLLs (`araglyph32-042.dll`, `araglyph64-042.dll`) make zero network calls and contain zero network DLL imports.

## Input Protection
The input service refuses secure-mode contexts (`TF_TMF_SECUREMODE`) and checks for read-only controls, disabled TSF compartments, password styles/masks (`ES_PASSWORD`, `EM_GETPASSWORDCHAR`), and private/password input scopes (`IS_PASSWORD`, `IS_PRIVATE`, `IS_NUMERIC_PASSWORD`, `IS_NUMERIC_PIN`, `IS_ALPHANUMERIC_PIN`). In hosted editors that omit `GUID_PROP_INPUTSCOPE`, Araglyph requires an active focused editor with enabled TSF compartments and keeps disk learning strictly disabled (`Field::NoLearning`).

## Local User Data
- **Settings & per-app pauses:** Stored under `HKCU\Software\Araglyph`. Per-app pauses record only the lowercase executable filename (e.g., `Paused.notepad.exe`) and can be cleared anytime from Settings.
- **Vocabulary & local backups:** Stored under `%LOCALAPPDATA%\Araglyph\` (`vocabulary.tsv`, `vocabulary.previous.tsv`, and `auto-backup.araglyph`). Keep exported `.araglyph` / `.tsv` backups private. Disabling automatic local backup stops future snapshots without deleting the last recovery copy; choosing to remove personal data during uninstall deletes all Araglyph user data and backups.
- **Sentence context:** Holds at most three recent Arabic words in volatile RAM for the active focused field only. Cleared immediately on punctuation, cursor navigation, focus loss, or protected fields — never logged or written to disk.

## Manual Update Checker
Clicking **Diagnostics → Check for updates** in `Araglyph.exe` uses Windows WinHTTP to query the latest GitHub release for Nin9sKi/Araglyph. Checks never run at startup or in the background. In 0.4.0 the optional install-on-check switch allows a second HTTPS request for the installer by numeric release asset ID. The app requires an immutable newer stable release and verifies the asset size and SHA-256 digest before requesting Windows elevation. Trust rests on the GitHub repository and HTTPS. No independent publisher signature is verified. This switch is off by default and excluded from imported backups.

The optional Language Pack runs locally for explicit Language tools actions and, from 0.4.2, for fast opt-in live AI suggestions via a single-instance local background helper (`araglyph-helper.exe ai-worker`) communicating over a local-only Windows named pipe (`PIPE_REJECT_REMOTE_CLIENTS`, no HTTP or TCP ports, no temporary prompt files). The live path works in standard, browser, and chat editors while remaining strictly excluded from password, PIN, read-only, disabled, and private fields (`Field::Protected`). It passes only the current word, up to three recent words, and Arabic menu candidates; the model can only reorder existing candidates and never injects arbitrary text. The helper unloads the model and exits automatically after 5 minutes idle or immediately when disabled. The keyboard DLLs do not load model weights or connect to a network. The AI setting is device-local and excluded from imported backups.

## Installer Verification
Verify published SHA-256 checksums (`SHA256SUMS`) before running `Araglyph-Setup.exe`. Unsigned builds may display a Windows SmartScreen warning until signed with an Authenticode certificate. Setup validates staged file SHA-256 hashes against the extracted package, verifies both COM views, the registered profile display name (`Araglyph`), and the installed engine, and rolls back cleanly on failure.

## Licensing
Araglyph is governed by the [Araglyph Non-Commercial License v1.0](../LICENSE). Independent third-party open-source components retain their own licenses as documented in [THIRD_PARTY_LICENSES.md](../THIRD_PARTY_LICENSES.md).
