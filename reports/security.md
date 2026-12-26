# Privacy and distribution

7arf runs its transliteration engine locally. Typing requires no network service. Vocabulary and optional learned choices stay on the device. Keep exported backups private.

The input service declines secure mode and checks for read-only controls, password masks and private input scopes. Host applications differ in how they report protected input. See [compatibility](compatibility.md) for test coverage.

## Installer verification

Use an installer from the [7arf releases page](https://github.com/Nin9sKi/7arf/releases). If checksums accompany a release, compare the SHA-256 value for the exact file before opening it. Unsigned builds may trigger a SmartScreen warning.

Setup checks the staged binaries and linguistic data against the extracted package. It verifies both COM registry views, the installed engine and the Windows input profile. Setup diagnostics record operations and error codes. They may include local file paths. Remove personal information before sharing any log excerpt.

## Licensing

The [7arf Non-Commercial License](../LICENSE) governs 7arf. Third-party components retain their own terms as listed in the [notices](../THIRD_PARTY_LICENSES.md).
