use windows::{Win32::System::Registry::*, core::*};
// One most recent HRESULT per component. No document data or event history.
pub fn status(component: &str, code: HRESULT) {
    let name = HSTRING::from(component);
    let raw = code.0 as u32;
    if last(component) != raw {
        unsafe {
            let _ = RegSetKeyValueW(
                HKEY_CURRENT_USER,
                w!(r"Software\7arf\Diagnostics"),
                &name,
                REG_DWORD.0,
                Some((&raw const raw).cast()),
                4,
            );
        }
    }
}
pub fn last(component: &str) -> u32 {
    value(w!(r"Software\7arf\Diagnostics"), component, u32::MAX)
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
pub fn set(name: &str, v: u32) -> Result<()> {
    use windows::Win32::Foundation::E_INVALIDARG;
    if !OPTIONS
        .iter()
        .any(|&(key, _, lo, hi)| key == name && (lo..=hi).contains(&v))
    {
        return Err(E_INVALIDARG.into());
    }
    unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            w!(r"Software\7arf"),
            &HSTRING::from(name),
            REG_DWORD.0,
            Some((&raw const v).cast()),
            4,
        )
        .ok()
    }
}
fn value(path: PCWSTR, name: &str, default: u32) -> u32 {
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
            v
        } else {
            default
        }
    }
}
pub fn number(name: &str, default: u32) -> u32 {
    value(w!(r"Software\7arf"), name, default)
}

/// Number of Arabic suggestions shown in the candidate menu (3..=9, default 5).
/// Stored outside `OPTIONS` so existing `.7arf` backup files stay compatible.
pub fn candidate_count() -> u32 {
    number("CandidateCount", 5).clamp(3, 9)
}

pub fn set_candidate_count(count: u32) -> Result<()> {
    let v = count.clamp(3, 9);
    unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            w!(r"Software\7arf"),
            w!("CandidateCount"),
            REG_DWORD.0,
            Some((&raw const v).cast()),
            4,
        )
        .ok()
    }
}

/// Whether `?`, `,`, and `;` convert to Arabic `؟`, `،`, `؛` when typing Arabic (default true).
pub fn arabic_punctuation() -> bool {
    number("ArabicPunctuation", 1) != 0
}

pub fn set_arabic_punctuation(enabled: bool) -> Result<()> {
    let v = u32::from(enabled);
    unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            w!(r"Software\7arf"),
            w!("ArabicPunctuation"),
            REG_DWORD.0,
            Some((&raw const v).cast()),
            4,
        )
        .ok()
    }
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
