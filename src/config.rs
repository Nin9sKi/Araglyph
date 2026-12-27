use windows::{Win32::Foundation::*, Win32::System::Registry::*, core::*};

pub const REG_PATH: PCWSTR = w!(r"Software\Araglyph");
pub const DIAG_PATH: PCWSTR = w!(r"Software\Araglyph\Diagnostics");
pub const LEGACY_REG_PATH: PCWSTR = w!(r"Software\7arf");

#[cfg(test)]
mod test_store {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};

    static OVERRIDE: OnceLock<Mutex<Option<HashMap<String, u32>>>> = OnceLock::new();

    fn lock() -> std::sync::MutexGuard<'static, Option<HashMap<String, u32>>> {
        OVERRIDE
            .get_or_init(|| Mutex::new(None))
            .lock()
            .unwrap_or_else(|e| e.into_inner())
    }

    pub struct Guard;

    impl Drop for Guard {
        fn drop(&mut self) {
            *lock() = None;
        }
    }

    pub fn enable() -> Guard {
        *lock() = Some(HashMap::new());
        Guard
    }

    pub fn get(name: &str) -> Option<Option<u32>> {
        let guard = lock();
        guard
            .as_ref()
            .map(|map| map.get(&name.to_ascii_lowercase()).copied())
    }

    pub fn set(name: &str, v: u32) -> bool {
        let mut guard = lock();
        if let Some(map) = guard.as_mut() {
            map.insert(name.to_ascii_lowercase(), v);
            true
        } else {
            false
        }
    }

    pub fn remove(name: &str) -> bool {
        let mut guard = lock();
        if let Some(map) = guard.as_mut() {
            map.remove(&name.to_ascii_lowercase());
            true
        } else {
            false
        }
    }

    pub fn paused_apps() -> Option<Vec<String>> {
        let guard = lock();
        guard.as_ref().map(|map| {
            let mut apps: Vec<String> = map
                .iter()
                .filter_map(|(k, &v)| {
                    (v != 0)
                        .then(|| k.strip_prefix("paused."))
                        .flatten()
                        .map(str::to_owned)
                })
                .collect();
            apps.sort();
            apps
        })
    }
}

#[cfg(test)]
pub fn isolate_for_test() -> test_store::Guard {
    test_store::enable()
}

// One most recent HRESULT per component. No document data or event history.
pub fn status(component: &str, code: HRESULT) {
    #[cfg(test)]
    if test_store::get(component).is_some() {
        return;
    }
    let name = HSTRING::from(component);
    let raw = code.0 as u32;
    if last(component) != raw {
        unsafe {
            let _ = RegSetKeyValueW(
                HKEY_CURRENT_USER,
                DIAG_PATH,
                &name,
                REG_DWORD.0,
                Some((&raw const raw).cast()),
                4,
            );
        }
    }
}

pub fn last(component: &str) -> u32 {
    value(DIAG_PATH, component, u32::MAX)
}

pub const OPTIONS: &[(&str, u32, u32, u32)] = &[
    ("Theme", 0, 0, 2),
    ("CandidateSize", 16, 14, 36),
    ("Candidates", 1, 0, 1),
    ("Personal", 0, 0, 1),
    ("Learn", 0, 0, 1),
    ("Smart", 0, 0, 1),
    ("Tray", 0, 0, 1),
    ("Indicator", 0, 0, 1),
    ("Opacity", 92, 40, 100),
    ("Size", 100, 75, 175),
    ("Top", 1, 0, 1),
    ("Hide", 0, 0, 1),
    ("PosX", 80, 0, u32::MAX),
    ("PosY", 80, 0, u32::MAX),
    ("BypassKey", 66, 65, 90),
    ("UndoKey", 85, 65, 90),
    ("ToggleKey", 69, 65, 90),
    ("IndicatorKey", 73, 65, 90),
    ("SettingsKey", 83, 65, 90),
    ("SwitchKey", 75, 65, 90),
    ("PickMode", 0, 0, 1),
];

// Kept separate from the ordered v1 export schema for backward compatibility.
pub const FEATURES: &[(&str, &str, &str)] = &[
    (
        "EnglishWords",
        "Smart English detection",
        "Keep common English words like meeting and download naturally. Arabic stays available below.",
    ),
    (
        "Sentence",
        "Sentence-aware suggestions",
        "Improve candidate ranking using up to three preceding Arabic words in the active field.",
    ),
    (
        "Typos",
        "Automatic typo correction",
        "Recognize common Franco typing mistakes while keeping valid dictionary words untouched.",
    ),
    (
        "Emoji",
        "Emoji suggestions",
        "Offer contextually relevant emoji choices alongside Arabic words like mabrook and 7ob.",
    ),
    (
        "Horizontal",
        "Compact horizontal menu",
        "Show up to three suggestions side by side. Use Left/Right or Up/Down to move between choices.",
    ),
    (
        "PerApp",
        "Per-app preferences",
        "With Araglyph active, press Ctrl + Alt + F10 to pause or resume it for the current application.",
    ),
    (
        "Phrases",
        "Personal shortcuts",
        "In Vocabulary, save /brb = راجع حالاً then type brb followed by Space to expand it.",
    ),
    (
        "AutoBackup",
        "Automatic local backup",
        "Keep an automatic local recovery copy of preferences and vocabulary before changes.",
    ),
];

pub fn enabled(name: &str) -> bool {
    number(name, 0) == 1
}

fn executable_key() -> Option<&'static str> {
    static NAME: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    NAME.get_or_init(|| {
        let exe = std::env::current_exe().ok()?;
        let file = exe.file_name()?.to_str()?.to_ascii_lowercase();
        Some(format!("Paused.{file}"))
    })
    .as_deref()
}

pub fn app_paused() -> bool {
    executable_key().is_some_and(enabled)
}

pub fn toggle_app_pause() -> Result<()> {
    let name = executable_key().ok_or(E_FAIL)?;
    if app_paused() {
        remove_value(name)
    } else {
        store(name, 1)
    }
}

pub fn remove_app_pause(exe_name: &str) -> Result<()> {
    let clean = exe_name.trim().to_ascii_lowercase();
    if clean.is_empty() {
        return Ok(());
    }
    let key = format!("Paused.{clean}");
    let _ = remove_value(&key);
    // Also check case-preserving legacy value names if migrated.
    for existing in list_paused_raw() {
        if existing
            .strip_prefix("Paused.")
            .is_some_and(|n| n.eq_ignore_ascii_case(&clean))
        {
            let _ = remove_value(&existing);
        }
    }
    Ok(())
}

pub fn clear_paused_apps() -> Result<()> {
    for existing in list_paused_raw() {
        let _ = remove_value(&existing);
    }
    Ok(())
}

pub fn list_paused_apps() -> Vec<String> {
    #[cfg(test)]
    if let Some(list) = test_store::paused_apps() {
        return list;
    }
    let mut names: Vec<String> = list_paused_raw()
        .into_iter()
        .filter_map(|k| k.strip_prefix("Paused.").map(|s| s.to_ascii_lowercase()))
        .collect();
    names.sort();
    names.dedup();
    names
}

fn list_paused_raw() -> Vec<String> {
    let mut out = Vec::new();
    unsafe {
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, REG_PATH, None, KEY_READ, &mut hkey).is_err() {
            return out;
        }
        let mut index = 0u32;
        loop {
            let mut name_buf = [0u16; 256];
            let mut name_len = name_buf.len() as u32;
            let mut kind = 0u32;
            let mut data = 0u32;
            let mut data_len = 4u32;
            let res = RegEnumValueW(
                hkey,
                index,
                Some(PWSTR(name_buf.as_mut_ptr())),
                &mut name_len,
                None,
                Some(&mut kind),
                Some((&raw mut data).cast()),
                Some(&mut data_len),
            );
            if res == ERROR_NO_MORE_ITEMS {
                break;
            }
            index += 1;
            if res.is_err() || kind != REG_DWORD.0 || data == 0 {
                continue;
            }
            let name = String::from_utf16_lossy(&name_buf[..name_len as usize]);
            if name.len() > 7 && name[..7].eq_ignore_ascii_case("Paused.") {
                out.push(name);
            }
        }
        let _ = RegCloseKey(hkey);
    }
    out
}

// Device-specific choices stay outside portable vocabulary/backup files.
pub fn set_desktop(name: &str, on: bool) -> Result<()> {
    if !matches!(
        name,
        "ArabicUI" | "InstallOnCheck" | "TashkeelTool" | "AiSuggestions"
    ) {
        return Err(E_INVALIDARG.into());
    }
    store(name, u32::from(on))
}

pub fn set(name: &str, v: u32) -> Result<()> {
    if !(v <= 1 && FEATURES.iter().any(|row| row.0 == name))
        && !OPTIONS
            .iter()
            .any(|&(key, _, lo, hi)| key == name && (lo..=hi).contains(&v))
    {
        return Err(E_INVALIDARG.into());
    }
    let backup_before = name != "AutoBackup" && enabled("AutoBackup");
    if backup_before {
        let _ = crate::vocabulary::maybe_auto_backup();
    }
    store(name, v)?;
    if name == "AutoBackup" && v == 1 {
        let _ = crate::vocabulary::maybe_auto_backup();
    }
    Ok(())
}

/// Set a setting value without triggering an automatic backup (used during atomic restore).
pub(crate) fn set_raw(name: &str, v: u32) -> Result<()> {
    if !(v <= 1 && FEATURES.iter().any(|row| row.0 == name))
        && !OPTIONS
            .iter()
            .any(|&(key, _, lo, hi)| key == name && (lo..=hi).contains(&v))
    {
        return Err(E_INVALIDARG.into());
    }
    store(name, v)
}

fn store(name: &str, v: u32) -> Result<()> {
    #[cfg(test)]
    if test_store::set(name, v) {
        return Ok(());
    }
    unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            REG_PATH,
            &HSTRING::from(name),
            REG_DWORD.0,
            Some((&raw const v).cast()),
            4,
        )
        .ok()
    }
}

fn remove_value(name: &str) -> Result<()> {
    #[cfg(test)]
    if test_store::remove(name) {
        return Ok(());
    }
    unsafe {
        let res = RegDeleteKeyValueW(HKEY_CURRENT_USER, REG_PATH, &HSTRING::from(name));
        if res == ERROR_FILE_NOT_FOUND {
            return Ok(());
        }
        res.ok()
    }
}

fn value_opt(path: PCWSTR, name: &str) -> Option<u32> {
    unsafe {
        let mut v = 0u32;
        let mut size = 4;
        if RegGetValueW(
            HKEY_CURRENT_USER,
            path,
            &HSTRING::from(name),
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut v).cast()),
            Some(&mut size),
        )
        .is_ok()
        {
            Some(v)
        } else {
            None
        }
    }
}

fn value(path: PCWSTR, name: &str, default: u32) -> u32 {
    value_opt(path, name).unwrap_or(default)
}

pub fn number(name: &str, default: u32) -> u32 {
    #[cfg(test)]
    if let Some(found) = test_store::get(name) {
        return found.unwrap_or(default);
    }
    value_opt(REG_PATH, name)
        .or_else(|| value_opt(LEGACY_REG_PATH, name))
        .unwrap_or(default)
}

/// Number of Arabic suggestions shown in the candidate menu (3..=9, default 5).
/// Stored outside `OPTIONS` so existing `.7arf` backup files stay compatible.
pub fn candidate_count() -> u32 {
    number("CandidateCount", 5).clamp(3, 9)
}

pub fn set_candidate_count(count: u32) -> Result<()> {
    let v = count.clamp(3, 9);
    if enabled("AutoBackup") {
        let _ = crate::vocabulary::maybe_auto_backup();
    }
    store("CandidateCount", v)
}

pub(crate) fn set_candidate_count_raw(count: u32) -> Result<()> {
    store("CandidateCount", count.clamp(3, 9))
}

/// Whether `?`, `,`, and `;` convert to Arabic `؟`, `،`, `؛` when typing Arabic (default true).
pub fn arabic_punctuation() -> bool {
    number("ArabicPunctuation", 1) != 0
}

pub fn set_arabic_punctuation(on: bool) -> Result<()> {
    if enabled("AutoBackup") {
        let _ = crate::vocabulary::maybe_auto_backup();
    }
    store("ArabicPunctuation", u32::from(on))
}

pub(crate) fn set_arabic_punctuation_raw(on: bool) -> Result<()> {
    store("ArabicPunctuation", u32::from(on))
}

/// Optional Windows 11 Mica backdrop preference.
pub fn mica_backdrop() -> bool {
    number("MicaBackdrop", 1) != 0
}

pub fn set_mica_backdrop(on: bool) -> Result<()> {
    if enabled("AutoBackup") {
        let _ = crate::vocabulary::maybe_auto_backup();
    }
    store("MicaBackdrop", u32::from(on))
}

pub(crate) fn set_mica_backdrop_raw(on: bool) -> Result<()> {
    store("MicaBackdrop", u32::from(on))
}

pub fn dark() -> bool {
    match number("Theme", 0) {
        1 => false,
        2 => true,
        _ => {
            value(
                w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"),
                "AppsUseLightTheme",
                1,
            ) == 0
        }
    }
}

/// Safely migrates user settings from legacy `HKCU\Software\7arf` to `HKCU\Software\Araglyph`.
/// Never overwrites values that already exist under `HKCU\Software\Araglyph`.
/// Returns `Ok(migrated_count)`.
pub fn migrate_from_legacy() -> Result<usize> {
    let mut migrated = 0usize;
    unsafe {
        let mut src = HKEY::default();
        let open = RegOpenKeyExW(HKEY_CURRENT_USER, LEGACY_REG_PATH, None, KEY_READ, &mut src);
        if open == ERROR_FILE_NOT_FOUND {
            return Ok(0);
        }
        open.ok()?;

        let mut index = 0u32;
        loop {
            let mut name_buf = [0u16; 256];
            let mut name_len = name_buf.len() as u32;
            let mut kind = 0u32;
            let mut data = 0u32;
            let mut data_len = 4u32;
            let res = RegEnumValueW(
                src,
                index,
                Some(PWSTR(name_buf.as_mut_ptr())),
                &mut name_len,
                None,
                Some(&mut kind),
                Some((&raw mut data).cast()),
                Some(&mut data_len),
            );
            if res == ERROR_NO_MORE_ITEMS {
                break;
            }
            index += 1;
            if res.is_err() || kind != REG_DWORD.0 {
                continue;
            }
            let name = String::from_utf16_lossy(&name_buf[..name_len as usize]);
            if value_opt(REG_PATH, &name).is_none() {
                store(&name, data)?;
                migrated += 1;
            }
        }
        let _ = RegCloseKey(src);
    }
    Ok(migrated)
}
