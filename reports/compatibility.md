# Windows Compatibility

Araglyph targets 64-bit Windows 10 (1809 / build 17763+) and Windows 11 with both 32-bit and 64-bit native TSF text services (`araglyph32-043.dll` and `araglyph64-043.dll`). The base installer bundles all dictionaries, frequency data, and context data locally with zero dependency on Microsoft Maren or pre-installed Arabic language packs. The optional Language Pack adds a 64-bit local CPU AI helper usable from both 32-bit and 64-bit apps.

| Environment | Coverage |
| --- | --- |
| Windows 11 x64 | Local clean install, 7arf → Araglyph migration, forced rollback recovery, same-version upgrade, repair diagnostics, uninstall, reinstall, both COM views, and Windows input profile verification (`Araglyph`). |
| Windows RichEdit (32-bit & 64-bit) | Automated TSF edit sessions with the installed 32-bit and 64-bit services covering composition, Enter/Tab/Esc/Space consumption, Undo (`Ctrl+Z` and configured Undo shortcut), punctuation restoration, shortcut passthrough, disabled/masked password protection, and all eight optional typing features. |
| Discord and WhatsApp | Live chat input, candidate menu placement, and Undo fixes verified on Windows 11 prior to the v0.3.0 rebrand; v0.3.0 preserves the exact compatibility paths and enables sentence-aware suggestions in hosted chat editors (`Field::NoLearning`). |
| Notepad, browsers, Microsoft Office (Word, PowerPoint, Excel, Outlook, OneNote), Windows Search, Notepad++/Qt/WPF/Electron | TSF Immersive/Systray categories, `GUID_PROP_INPUTSCOPE` fallback for non-password writable contexts, `ITfTextLayoutSink` + post-layout caret anchoring, and key-repeat guards are verified in automated tests; physical keyboard typing across every third-party desktop app should be re-confirmed interactively as new app versions ship. |
| Windows 10 & clean English-only systems | Designed to register only Araglyph's minimal `0x0C01` profile without requiring a Windows Arabic language pack or adding extra layouts; clean-VM validation on Windows 10 remains open. |
| Multiple displays | Automated multi-monitor edge clamping and DPI scaling tests pass; physical monitor hot-plug transitions remain open. |

See [TEST_STATUS.md](../TEST_STATUS.md) and the [User Guide](../USER_GUIDE.md).
