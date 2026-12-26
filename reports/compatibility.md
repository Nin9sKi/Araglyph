# Windows compatibility

7arf targets 64-bit Windows 10 and 11 with both 32-bit and 64-bit text services. The installer includes the language data and has no Microsoft Maren dependency.

| Environment | Coverage |
| --- | --- |
| Windows 11 x64 | Local installation, both COM servers and Windows input profile checks |
| Windows RichEdit | Automated edit sessions with the registered 32-bit and 64-bit services |
| Discord and WhatsApp | Typing in Discord, suggestions in WhatsApp and Undo were confirmed working in a live Windows 11 test. Other app versions and fields may behave differently. |
| Notepad, Windows Search, browsers and Office | Live application testing remains open. Text stores and caret reporting vary by application. |
| Windows 10 and clean Windows installations without an Arabic layout | Designed to work without a separate Arabic keyboard. Clean-machine tests remain open. |
| Multiple displays | Automated monitor layout tests. Physical display transitions remain open. |

See [test status](../TEST_STATUS.md) and the [user guide](../USER_GUIDE.md).
