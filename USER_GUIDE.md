# 7arf
Type Franco. Write Arabic.

**7arf** is a completely standalone, offline Franco-Arabic input method for Windows 10 and Windows 11. Everything needed is included inside the installer — no Microsoft Maren, no extra downloads, no internet connection, and no pre-installed Windows Arabic language pack required.

## Installing & Upgrading
- Run `7arf-Setup-0.2.0.exe` directly — **you do not need to uninstall an older version first**, and **you do not need to restart Windows**. Setup automatically closes any open 7arf window, upgrades cleanly, and preserves all your preferences and custom vocabulary.
- 7arf automatically registers its own native Windows input profile without modifying your Windows display language or removing existing keyboards.
- Switch to **7arf** using the Windows taskbar language switcher, `Win + Space`, `Alt + Shift`, or 7arf's floating badge / `Ctrl + Alt + K`.

## Typing Franco & Keeping English Words
- Type a word like **ezayak** and press **Space**, **Enter**, or **Tab** to insert the top Arabic suggestion.
  - Pressing **Enter** or **Tab** while choosing a suggestion commits the Arabic word cleanly without submitting search bars or forms in Chrome, Edge, Firefox, Discord, Office, or Windows Search. Press **Enter** a second time (when no suggestion menu is open) to submit normally.
- Use **Up** and **Down** arrows to move through suggestions, or press **F1–F9** (or **Alt + 1–9** when enabled in Typing) or click a choice.
- **Forgot 7arf was on?** Your exact typed English/Latin word is always pinned at the bottom of the suggestion drop-down menu (`Esc · your word · ENG`). Press **Up** once (then Space or Enter), click the bottom **ENG** row, or press **Esc** to keep the English word you typed.
- **Arabic punctuation:** `?`, `,`, and `;` automatically become `؟`, `،`, and `؛` while typing Arabic (and stay English when you pick your English word or type URLs). You can toggle this on or off on the **Typing** page.
- **Suggestion count:** Choose how many Arabic suggestions appear (`3` to `9`) on the **Typing** page.

## Controls & Settings
- `Ctrl + Alt + B` switches English bypass for one word. Press again to cancel.
- `Ctrl + Alt + U` restores the most recent Arabic conversion back to its original Franco text.
- While 7arf runs: `Ctrl + Alt + S` opens settings, `Ctrl + Alt + I` toggles the floating indicator, `Ctrl + Alt + E` toggles 7arf, and `Ctrl + Alt + K` switches between English and 7arf. Use **Shortcuts** to rebind or cycle letters.
- Inside the settings window: `Ctrl + 1` through `Ctrl + 6` switches pages, `Ctrl + R` refreshes diagnostics, and `Ctrl + S` saves vocabulary changes.
- Personalization and address recognition start off. Enter one `Franco = Arabic` pair per line in **Vocabulary** (or use Quick Add), then save. Use **Reset Learned** to clear learned choices while keeping custom words.
- Appearance supports **System** (automatic Windows 11 dark/light detection), **Light**, **Dark**, and Windows 11 **Mica** translucency.
- Close to tray is optional. Drag the floating indicator anywhere on screen, or click it to switch English and 7arf without stealing focus.

## Troubleshooting & Uninstalling
- **Diagnostics** checks the built-in standalone Rust engine, installed DLLs, and active TSF profile. **Repair 7arf** verifies 32-bit and 64-bit activation and can restore missing 7arf registrations with administrator approval without changing your other languages.
- Uninstall through **Windows Settings → Apps → Installed apps → 7arf**. 7arf switches off its input profile, unregisters cleanly, asks whether you want to remove personal settings/vocabulary, and finishes **without restarting Windows**.
- Note: Unsigned installers may display a Windows SmartScreen prompt until signed with an Authenticode certificate.

## Copyright & License
Copyright (c) 2026 I.Y. (Nin9sKi) — https://github.com/Nin9sKi. All rights reserved.  
7arf is free, source-available, non-commercial software licensed under the **7arf Non-Commercial License v1.0 (7arf-NC 1.0)** (see `LICENSE`). Third-party open-source components retain their own licenses (see `THIRD_PARTY_LICENSES.md`).
