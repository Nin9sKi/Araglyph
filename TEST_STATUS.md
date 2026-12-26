# 7arf 0.2.0 verification

| Windows 11 x64 checks | Result |
| --- | --- |
| Automated release tests | 18 passed on each architecture. Three additional tests are opt-in. |
| Installed 32-bit and 64-bit services | COM creation, profile identity, registration categories, enabled state, TSF context lifecycle, key sink subscription and engine checks passed. |
| Native RichEdit | Separate automated tests loaded the installed services and verified Enter, Space, Ctrl+Z, the configured Undo shortcut, punctuation restoration, standard shortcuts, disabled contexts and password masking. |
| Discord and WhatsApp | A live Windows 11 test confirmed the chat typing, suggestion menu and Undo fixes after the update. |
| Installation | Silent installation, same-version upgrade, repair check and uninstallation passed. A forced setup failure restored all eight staged files. |
| Linguistic data | 1,837 entries, 5,844 spellings and 335 context pairs. The [160-query benchmark](reports/performance.md) returned no empty results. |

## Scope

Setup uses a private keystroke manager to verify the service’s subscription without taking focus. The RichEdit tests call the key sink directly. Neither test demonstrates physical keyboard input in another application.

Live checks in Notepad, browsers, Office and Windows Search remain open. The two visible desktop tests were excluded from this run. Windows 10, a fresh system without an Arabic layout, older-version upgrades, separate administrator accounts and physical monitor transitions also need validation.

See [compatibility](reports/compatibility.md) for more detail.
