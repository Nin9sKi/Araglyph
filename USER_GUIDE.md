# Araglyph User Guide
**One language. Two scripts.** — Native Franco Arabic transliteration for Windows.

**Araglyph** (formerly 7arf) is a standalone, completely offline Franco-Arabic input method for Windows 10 and Windows 11. Everything needed is included inside the installer — no external engine, no extra downloads, no internet connection required for typing, and no pre-installed Windows Arabic language pack required.

---

## Installing, Upgrading & Migrating from 7arf
- Run `Araglyph-Setup.exe` directly — **you do not need to uninstall an older version or 7arf first**, and **you do not need to restart Windows**.
- When upgrading from **7arf**, Setup automatically closes any running settings window, updates the Windows input profile to **Araglyph** without creating duplicates, migrates your preferences, custom vocabulary, shortcuts, and learned choices, and removes obsolete 7arf installation files once installation succeeds. If setup is interrupted or fails, your previous installation is safely restored.
- Araglyph registers only its own native Windows input profile under Arabic (Egypt) without changing your Windows display language or removing existing keyboards.

## Switching to Araglyph
> Press **Alt + Shift** to switch to Arabic. If Windows selects the standard Arabic keyboard instead of Araglyph, press **Windows + Space** and select **Araglyph** from the available input methods.

You can also switch between English and Araglyph using the taskbar language indicator, Araglyph's optional floating badge, or **Ctrl + Alt + K** while Araglyph Settings is running.

## Typing Franco & Keeping English Words
- Type a word like **ezayak** and press **Space**, **Enter**, or **Tab** to insert the top Arabic suggestion (`إزيك`).
  - Pressing **Enter** or **Tab** while choosing a suggestion commits the Arabic word cleanly without submitting search bars or chat forms in browsers, Discord, WhatsApp, Office, or Windows Search. Press **Enter** again when no suggestion menu is open to submit normally.
- Use **Up** and **Down** arrows to move through suggestions, press **F1–F9** (or **Alt + 1–9** when enabled on the Typing page), or click any choice.
- **Forgot Araglyph was on?** Unless your exact spelling is already among the suggestions, your original Latin word is pinned at the bottom of the suggestion menu (`Esc · word · ENG`). Press **Up** once then **Space/Enter**, click the bottom **ENG** row, or press **Esc** to keep the English word you typed.
- **Arabic punctuation:** `?`, `,`, and `;` automatically become `؟`, `،`, and `؛` while typing Arabic, and stay ASCII when you pick an English word or type URLs. You can toggle this on the **Typing** page.
- **Suggestion count:** Choose how many suggestions appear (`3` to `9`) on the **Typing** page.
- In chat apps where Windows cannot report an exact caret position, Araglyph places the suggestion menu using the app's IME position or near the active editor. After updating Araglyph, fully quit and reopen any app that was already open.

## Optional Typing Features

Open **Araglyph → Typing → Optional Typing Features**. All eight features start off so default typing behavior stays predictable until you choose the options you want:

| Feature | How it works |
| --- | --- |
| **Smart English detection** | Preserves common English words naturally in mixed Franco conversations (for example `meeting`, `download`, `project`) while keeping everyday Franco words like `we` (`و`) and `had` (`حد`) in Arabic. Arabic suggestions remain available below. |
| **Sentence-aware suggestions** | Uses up to three preceding Arabic words in the active field to improve candidate ranking for familiar phrases such as `kol sana wenta tayeb` (`كل سنة وأنت طيب`) and `inshallah kheir`. Punctuation, focus changes, and cursor navigation clear the context. |
| **Per-app preferences** | While Araglyph is active, press **Ctrl + Alt + F10** in any text field to pause or resume Araglyph for that specific app. Saved paused apps appear on the **Typing** page where you can resume them individually or all at once. |
| **Automatic typo correction** | Recognizes common single-letter Franco typing mistakes (such as `ezyaak` → `إزيك`) for unfamiliar spellings of 5–24 letters without overriding exact dictionary words or valid morphological forms. |
| **Personal shortcuts** | In **Vocabulary**, save entries starting with a slash, such as `/brb = راجع حالاً`. Type `brb` (without the slash) and press **Space** or **Enter** to expand it. Works independently of personal vocabulary. |
| **Emoji suggestions** | Offers contextually relevant emoji choices as the second suggestion for words like `mabrook` (`🎉`), `7ob` (`❤️`), `shokran` (`🙏`), and `ahwa` (`☕`). Press **Down** / **F2** or click the emoji to insert it. |
| **Automatic local backup** | Automatically keeps a validated local recovery copy of your preferences, custom words, personal shortcuts, and learned choices before changes. Use **Vocabulary → Restore previous** to recover safely after confirmation. |
| **Compact horizontal menu** | Displays up to three suggestions side by side with page indicators. Use **Left / Right** or **Up / Down** arrows to move across choices and pages. |

## Live suggestions in 0.4.2

The regular menu fills available slots with dictionary results, related Arabic words and lower-confidence phonetic alternatives, and supports definite-article Arabic spellings such as `alestina3y` → `الاصطناعي`, `alektesad` → `الاقتصاد`, and `elmo7adara` → `المحاضرة`. Short inputs may have fewer distinct choices than the limit. Stretched spellings such as `yastaaaaaaaaaaaaaa` include an expressive form, the plain word and a longer stretch. Repeated `ha`, `he`, `hi` or `h` can produce Arabic laughter.

**Typing → AI suggestions** is off by default. With the optional Language Pack installed, turning it on starts a single local background worker (no internet, no open network ports) that keeps Qwen warm in memory and automatically unloads after 5 minutes of inactivity or as soon as you turn the switch off. Ordinary suggestions still appear immediately. After a short pause (~250 ms) on a word of at least three characters, the popup footer shows **AI…** while the local model scores the visible Arabic candidates in context (~0.3–0.6 seconds once warm), then updates to **AI**. Continue typing normally — typing, moving through suggestions, or hovering over a choice cancels the pending review.

The model receives only the current Franco word, the Arabic candidates, and up to three recent Arabic words. Password, PIN, and private fields are always excluded. Personal overrides and explicitly pinned words take priority, while ambiguous words (`el3alam`, `elgama3a`, `el7al`) stay open for contextual AI ranking. Menus with emoji keep the emoji in place while ranking the Arabic choices. The desktop language tools remain separate.

## Better suggestions in 0.4.0
Install the keyboard update to get the new ranking and Arabic word-frequency table. No vocabulary import is needed. Importing a vocabulary file replaces your current personal words, shortcuts and learned choices. Use **Vocabulary → Add** for individual preferences, then turn on **Typing → Personal vocabulary**. Examples include `almamlokah = المملوكة` and `alsha5syah = الشخصيه`. Araglyph suggests both الوكلاء and وكلاء for `wokala2`.

The engine can show fewer choices than the configured limit when it has a reliable match. A common spelling may have several readings. Context can help, and your personal vocabulary has priority. Enable **Learn explicit selections** along with **Personal vocabulary** to remember choices you make locally.

## Settings in Arabic
At the top of **General**, click **العربية** to switch to Arabic or **English** to switch back. Some technical reports, errors from Windows and licensing text remain in English. Reopen Settings to refresh input placeholders.

لتغيير لغة الإعدادات، استخدم الزر أعلى صفحة «عام». لتفعيل مراجعة الاقتراحات بالنموذج المحلي، افتح «الكتابة» ثم «اقتراحات الذكاء الاصطناعي». التشكيل اختياري ولا يغيّر الكتابة العادية.

## Language tools
Open **Language tools** with **Ctrl + 7**. Type or paste text, choose an action, review the result and use **Copy result** to copy it. The tools only use the text you enter on this page. They do not alter text in other applications.

- **Arabic to Franco** works with the base app. Known words use dictionary spellings. Unfamiliar words use a letter-by-letter approximation, so missing vowels may need editing.
- The **optional Language Pack** adds offline Arabic ↔ English sentence translation, Arabic grammar correction, sentence completion and **Ask AI**. Keep the pack installer and both numbered .bin files together, then run `Araglyph-Language-Pack.exe` and reopen Settings. The pack uses about 2.5 GB of disk space plus working memory during use. It can be removed separately in Windows Settings.
- **Show Tashkeel option** starts off. Enabling it reveals **Add Tashkeel** on this page only. Select the button to add vowel marks to up to 300 characters. The app rejects results that change underlying letters. Normal typing never calls the model.
- Use short passages up to 2,048 UTF-8 bytes per request. Model output can be incomplete or incorrect. Check meaning, grammar and vowel marks before using the result.

## Checking for Updates
Open **Diagnostics → Check for updates**. Checks only run when requested. The optional **Install updates automatically** switch, off by default, lets that check download and launch a newer stable installer from an immutable GitHub release after verifying the file size and SHA-256 digest. Windows still asks for administrator approval. Save your vocabulary first. When automatic installation is unavailable, choose **Open Releases**. No typing data is sent. The separate Language Pack is not updated by this control.

## Controls & Shortcuts
- **Ctrl + Alt + B** — English bypass for one word (press again to cancel).
- **Ctrl + Z** — Immediately undo the last conversion while the caret is at the end of the converted word, restoring the original Franco text and punctuation. You can also use **Ctrl + Alt + U** (configurable in Shortcuts).
- **Ctrl + Alt + F10** — Pause or resume Araglyph for the current app (when Per-app preferences is enabled).
- While Araglyph runs: **Ctrl + Alt + S** opens settings, **Ctrl + Alt + I** toggles the floating indicator, **Ctrl + Alt + E** toggles Araglyph in the switcher, and **Ctrl + Alt + K** switches between English and Araglyph.
- Inside Araglyph Settings, **Ctrl + 1** through **Ctrl + 7** switch pages, **Ctrl + R** refreshes diagnostics, and **Ctrl + S** saves vocabulary changes.
- Portable backups (`.araglyph`) save all preferences, feature toggles, shortcuts, and vocabulary. Legacy `.7arf` backups can also be restored directly.

## Troubleshooting & Uninstalling
- **Diagnostics** checks the built-in Rust engine, 32-bit and 64-bit TSF DLL registrations, and the active **Araglyph** input profile. **Repair Araglyph** verifies activation for both architectures and can restore missing COM registrations with administrator permission without changing unrelated keyboards.
- Uninstall through **Windows Settings → Apps → Installed apps → Araglyph**. The uninstaller unregisters only the Araglyph input profile, asks whether you want to remove personal settings and vocabulary, and completes **without requiring a Windows restart**.
- Unsigned installers may show a Windows SmartScreen prompt until signed with a code-signing certificate. Always verify SHA-256 checksums before running downloaded installers.

## Copyright & License
Copyright (c) 2026 I.Y. (Nin9sKi) — https://github.com/Nin9sKi/Araglyph. All rights reserved.

Araglyph is free, source-available, non-commercial software licensed under the **Araglyph Non-Commercial License v1.0 (Araglyph-NC 1.0)** (see `LICENSE`). Third-party open-source components retain their own licenses (see `THIRD_PARTY_LICENSES.md`).
