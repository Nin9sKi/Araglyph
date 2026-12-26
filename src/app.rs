use araglyph::{config::*, tsf::*, vocabulary as vocab};
use std::{
    ffi::c_void,
    path::{Path, PathBuf},
};
use windows::{
    Win32::{
        Foundation::*,
        System::{Com::*, DataExchange::*, LibraryLoader::*, Memory::*, Registry::*},
        UI::{
            Controls::Dialogs::*, Input::KeyboardAndMouse::*, TextServices::*,
            WindowsAndMessaging::*,
        },
    },
    core::*,
};

pub const RELEASES_URL: &str = "https://github.com/Nin9sKi/Araglyph/releases";

#[derive(Clone, Debug)]
pub struct HealthItem {
    pub label: String,
    pub status: String,
    pub ok: bool,
    pub detail: String,
}

#[derive(Clone, Debug)]
pub struct DiagnosticsReport {
    pub items: Vec<HealthItem>,
    pub raw: String,
    pub tsf_registered: bool,
    pub tsf_enabled: bool,
    pub active_label: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateResult {
    UpToDate { latest: String },
    Available { latest: String, url: String },
    NotPublished,
    Error(String),
}

pub fn profiles() -> Result<ITfInputProcessorProfiles> {
    unsafe { CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER) }
}

pub fn registered() -> Result<()> {
    unsafe {
        let mut p = TF_INPUTPROCESSORPROFILE::default();
        profiles()?
            .cast::<ITfInputProcessorProfileMgr>()?
            .GetProfile(
                TF_PROFILETYPE_INPUTPROCESSOR,
                LANG,
                &SERVICE,
                &PROFILE,
                HKL::default(),
                &mut p,
            )?;
        if p.langid != LANG || p.clsid != SERVICE || p.guidProfile != PROFILE {
            return Err(REGDB_E_CLASSNOTREG.into());
        }
        Ok(())
    }
}

pub fn enabled() -> Result<bool> {
    registered()?;
    unsafe {
        Ok(profiles()?
            .IsEnabledLanguageProfile(&SERVICE, LANG, &PROFILE)?
            .as_bool())
    }
}

pub fn toggle() -> Result<()> {
    araglyph::maintenance::switcher(!enabled()?)
}

pub fn set_enabled(enable: bool) -> Result<()> {
    if enabled()? == enable {
        return Ok(());
    }
    araglyph::maintenance::switcher(enable)
}

pub fn is_preferred_arabic() -> bool {
    unsafe {
        let Ok(mgr) = profiles() else {
            return false;
        };
        let (mut class, mut id) = (GUID::zeroed(), GUID::zeroed());
        mgr.GetDefaultLanguageProfile(LANG, &GUID_TFCAT_TIP_KEYBOARD, &mut class, &mut id)
            .is_ok()
            && class == SERVICE
            && id == PROFILE
    }
}

pub fn prefer() -> Result<()> {
    unsafe {
        if !enabled()? {
            return Err(Error::new(E_FAIL, "Enable Araglyph first"));
        }
        let mgr = profiles()?;
        mgr.SetDefaultLanguageProfile(LANG, &SERVICE, &PROFILE)?;
        let (mut class, mut id) = (GUID::zeroed(), GUID::zeroed());
        mgr.GetDefaultLanguageProfile(LANG, &GUID_TFCAT_TIP_KEYBOARD, &mut class, &mut id)?;
        if class != SERVICE || id != PROFILE {
            return Err(Error::new(
                E_FAIL,
                "Windows did not confirm the Arabic preference",
            ));
        }
        Ok(())
    }
}

fn active() -> Result<TF_INPUTPROCESSORPROFILE> {
    let mut active = TF_INPUTPROCESSORPROFILE::default();
    unsafe {
        profiles()?
            .cast::<ITfInputProcessorProfileMgr>()?
            .GetActiveProfile(&GUID_TFCAT_TIP_KEYBOARD, &mut active)?
    }
    Ok(active)
}

pub fn label() -> String {
    let layout =
        unsafe { GetKeyboardLayout(GetWindowThreadProcessId(GetForegroundWindow(), None)) };
    let lang = layout.0 as usize as u16;
    match lang {
        0x409 => "ENG".into(),
        0x40c => "FRA".into(),
        LANG => match active() {
            Ok(a) if a.langid == LANG && a.clsid == SERVICE && a.guidProfile == PROFILE => {
                "ARAG".into()
            }
            Ok(a) if a.langid == LANG && a.dwProfileType == TF_PROFILETYPE_KEYBOARDLAYOUT => {
                "ARA".into()
            }
            _ => "ar-EG".into(),
        },
        _ => format!("{lang:04X}"),
    }
}

pub fn switch() -> Result<()> {
    unsafe {
        if !enabled()? {
            return Err(Error::new(E_FAIL, "Araglyph is disabled"));
        }
        let mgr = profiles()?.cast::<ITfInputProcessorProfileMgr>()?;
        let mut layouts = [HKL::default(); 128];
        let n = GetKeyboardLayoutList(Some(&mut layouts)).max(0) as usize;
        if label() == "ARAG" {
            // Switch back to English (US) if present, or any non-Arabic layout.
            let target = layouts[..n]
                .iter()
                .copied()
                .find(|v| v.0 as usize as u16 == 0x0409)
                .or_else(|| {
                    layouts[..n]
                        .iter()
                        .copied()
                        .find(|v| v.0 as usize as u16 != LANG)
                })
                .ok_or(E_FAIL)?;
            let target_lang = target.0 as usize as u16;
            let _ = mgr.ActivateProfile(
                TF_PROFILETYPE_KEYBOARDLAYOUT,
                target_lang,
                &GUID::zeroed(),
                &GUID::zeroed(),
                target,
                TF_IPPMF_FORSESSION | TF_IPPMF_DONTCARECURRENTINPUTLANGUAGE,
            );
            PostMessageW(
                Some(GetForegroundWindow()),
                WM_INPUTLANGCHANGEREQUEST,
                WPARAM(0),
                LPARAM(target.0 as isize),
            )
        } else {
            mgr.ActivateProfile(
                TF_PROFILETYPE_INPUTPROCESSOR,
                LANG,
                &SERVICE,
                &PROFILE,
                HKL::default(),
                TF_IPPMF_FORSESSION | TF_IPPMF_DONTCARECURRENTINPUTLANGUAGE,
            )?;
            if let Some(hkl) = layouts[..n]
                .iter()
                .find(|v| v.0 as usize as u16 == LANG)
            {
                let _ = PostMessageW(
                    Some(GetForegroundWindow()),
                    WM_INPUTLANGCHANGEREQUEST,
                    WPARAM(0),
                    LPARAM(hkl.0 as isize),
                );
            }
            Ok(())
        }
    }
}

const RUN: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");

pub fn autostart() -> bool {
    let mut size = 0;
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            RUN,
            w!("Araglyph"),
            RRF_RT_REG_SZ,
            None,
            None,
            Some(&mut size),
        )
        .is_ok()
    }
}

pub fn set_autostart(enable: bool) -> Result<()> {
    if autostart() == enable {
        return Ok(());
    }
    startup()
}

pub fn startup() -> Result<()> {
    unsafe {
        if autostart() {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, w!("Araglyph")).ok()
        } else {
            let cmd = format!("\"{}\" --tray\0", std::env::current_exe()?.display())
                .encode_utf16()
                .collect::<Vec<_>>();
            let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, w!("7arf"));
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                RUN,
                w!("Araglyph"),
                REG_SZ.0,
                Some(cmd.as_ptr().cast()),
                cmd.len() as u32 * 2,
            )
            .ok()
        }
    }
}

pub fn backdrop_mica() -> bool {
    mica_backdrop()
}

pub fn set_backdrop_mica(enable: bool) -> Result<()> {
    set_mica_backdrop(enable)
}

/// On-demand manual GitHub Releases update checker (only triggered by user click in Diagnostics).
/// Loads Windows' built-in `winhttp.dll` dynamically from System32 — zero external dependencies,
/// zero background network calls, and never linked into the offline TSF typing DLLs.
pub fn check_github_release() -> UpdateResult {
    let current = env!("CARGO_PKG_VERSION");
    match fetch_latest_release_json() {
        Ok((200, body)) => {
            let Some(tag) = extract_json_string(&body, "tag_name") else {
                return UpdateResult::Error("Unexpected response from GitHub Releases.".into());
            };
            let url = extract_json_string(&body, "html_url")
                .filter(|u| u.starts_with("https://github.com/Nin9sKi/Araglyph/releases"))
                .unwrap_or_else(|| RELEASES_URL.to_owned());
            if is_newer_version(&tag, current) {
                UpdateResult::Available { latest: tag, url }
            } else {
                UpdateResult::UpToDate { latest: tag }
            }
        }
        Ok((404, _)) => UpdateResult::NotPublished,
        Ok((code, _)) => UpdateResult::Error(format!("GitHub returned HTTP {code}.")),
        Err(msg) => UpdateResult::Error(msg),
    }
}

fn fetch_latest_release_json() -> std::result::Result<(u32, String), String> {
    type HInternet = *mut c_void;
    const WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY: u32 = 4;
    const WINHTTP_FLAG_SECURE: u32 = 0x0080_0000;
    const WINHTTP_QUERY_STATUS_CODE: u32 = 19;
    const WINHTTP_QUERY_FLAG_NUMBER: u32 = 0x2000_0000;

    unsafe {
        let lib = LoadLibraryExW(w!("winhttp.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32)
            .map_err(|_| "Windows HTTP service is unavailable.".to_owned())?;

        let result = (|| -> std::result::Result<(u32, String), String> {
            let open: unsafe extern "system" fn(PCWSTR, u32, PCWSTR, PCWSTR, u32) -> HInternet =
                std::mem::transmute(
                    GetProcAddress(lib, s!("WinHttpOpen"))
                        .ok_or_else(|| "Missing WinHttpOpen".to_owned())?,
                );
            let set_timeouts: unsafe extern "system" fn(HInternet, i32, i32, i32, i32) -> BOOL =
                std::mem::transmute(
                    GetProcAddress(lib, s!("WinHttpSetTimeouts"))
                        .ok_or_else(|| "Missing WinHttpSetTimeouts".to_owned())?,
                );
            let connect: unsafe extern "system" fn(HInternet, PCWSTR, u16, u32) -> HInternet =
                std::mem::transmute(
                    GetProcAddress(lib, s!("WinHttpConnect"))
                        .ok_or_else(|| "Missing WinHttpConnect".to_owned())?,
                );
            let open_req: unsafe extern "system" fn(
                HInternet,
                PCWSTR,
                PCWSTR,
                PCWSTR,
                PCWSTR,
                *const PCWSTR,
                u32,
            ) -> HInternet = std::mem::transmute(
                GetProcAddress(lib, s!("WinHttpOpenRequest"))
                    .ok_or_else(|| "Missing WinHttpOpenRequest".to_owned())?,
            );
            let send_req: unsafe extern "system" fn(
                HInternet,
                PCWSTR,
                u32,
                *const c_void,
                u32,
                u32,
                usize,
            ) -> BOOL = std::mem::transmute(
                GetProcAddress(lib, s!("WinHttpSendRequest"))
                    .ok_or_else(|| "Missing WinHttpSendRequest".to_owned())?,
            );
            let recv_resp: unsafe extern "system" fn(HInternet, *mut c_void) -> BOOL =
                std::mem::transmute(
                    GetProcAddress(lib, s!("WinHttpReceiveResponse"))
                        .ok_or_else(|| "Missing WinHttpReceiveResponse".to_owned())?,
                );
            let query_hdrs: unsafe extern "system" fn(
                HInternet,
                u32,
                PCWSTR,
                *mut c_void,
                *mut u32,
                *mut u32,
            ) -> BOOL = std::mem::transmute(
                GetProcAddress(lib, s!("WinHttpQueryHeaders"))
                    .ok_or_else(|| "Missing WinHttpQueryHeaders".to_owned())?,
            );
            let read_data: unsafe extern "system" fn(HInternet, *mut u8, u32, *mut u32) -> BOOL =
                std::mem::transmute(
                    GetProcAddress(lib, s!("WinHttpReadData"))
                        .ok_or_else(|| "Missing WinHttpReadData".to_owned())?,
                );
            let close_handle: unsafe extern "system" fn(HInternet) -> BOOL = std::mem::transmute(
                GetProcAddress(lib, s!("WinHttpCloseHandle"))
                    .ok_or_else(|| "Missing WinHttpCloseHandle".to_owned())?,
            );

            let agent = HSTRING::from(concat!("Araglyph/", env!("CARGO_PKG_VERSION")));
            let session = open(
                PCWSTR(agent.as_ptr()),
                WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
                PCWSTR::null(),
                PCWSTR::null(),
                0,
            );
            if session.is_null() {
                return Err("Could not initialize Windows HTTP session.".into());
            }
            let _ = set_timeouts(session, 5000, 5000, 5000, 5000);

            let conn = connect(session, w!("api.github.com"), 443, 0);
            if conn.is_null() {
                let _ = close_handle(session);
                return Err("Could not reach GitHub (you may be offline).".into());
            }

            let req = open_req(
                conn,
                w!("GET"),
                w!("/repos/Nin9sKi/Araglyph/releases/latest"),
                PCWSTR::null(),
                PCWSTR::null(),
                std::ptr::null(),
                WINHTTP_FLAG_SECURE,
            );
            if req.is_null() {
                let _ = close_handle(conn);
                let _ = close_handle(session);
                return Err("Could not create update request.".into());
            }

            let headers = w!("Accept: application/vnd.github+json\r\n");
            let ok = send_req(req, headers, u32::MAX, std::ptr::null(), 0, 0, 0).as_bool()
                && recv_resp(req, std::ptr::null_mut()).as_bool();
            if !ok {
                let _ = close_handle(req);
                let _ = close_handle(conn);
                let _ = close_handle(session);
                return Err("Could not reach GitHub (offline or blocked).".into());
            }

            let mut status_code = 0u32;
            let mut status_size = size_of::<u32>() as u32;
            let _ = query_hdrs(
                req,
                WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                PCWSTR::null(),
                (&raw mut status_code).cast(),
                &mut status_size,
                std::ptr::null_mut(),
            );

            let mut body = Vec::new();
            let mut chunk = [0u8; 4096];
            while body.len() < 65_536 {
                let mut got = 0u32;
                if !read_data(req, chunk.as_mut_ptr(), chunk.len() as u32, &mut got).as_bool()
                    || got == 0
                {
                    break;
                }
                body.extend_from_slice(&chunk[..got as usize]);
            }

            let _ = close_handle(req);
            let _ = close_handle(conn);
            let _ = close_handle(session);

            Ok((status_code, String::from_utf8_lossy(&body).into_owned()))
        })();

        let _ = FreeLibrary(lib);
        result
    }
}

fn extract_json_string(json: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let start = json.find(&needle)? + needle.len();
    let rest = json[start..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next()? {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                other => out.push(other),
            },
            other => out.push(other),
        }
    }
    None
}

fn parse_semver(tag: &str) -> Option<(u32, u32, u32)> {
    let clean = tag.trim().trim_start_matches(['v', 'V']);
    let core = clean.split('-').next().unwrap_or(clean);
    let mut parts = core.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next().unwrap_or("0").parse().ok()?;
    let patch = parts.next().unwrap_or("0").parse().ok()?;
    Some((major, minor, patch))
}

fn is_newer_version(latest: &str, current: &str) -> bool {
    matches!(
        (parse_semver(latest), parse_semver(current)),
        (Some(l), Some(c)) if l > c
    )
}

pub fn inspect_diagnostics() -> DiagnosticsReport {
    let mut items = Vec::new();
    let mut text = format!(
        "Araglyph {} (GPUI · Standalone Rust Engine)\r\n",
        env!("CARGO_PKG_VERSION")
    );

    for component in ["Activation", "Edit", "Scope", "Engine"] {
        let code = last(component);
        if code != u32::MAX {
            text += &format!("{component}  0x{code:08X}\r\n");
        }
    }

    let tsf_registered;
    let tsf_enabled;
    let active_label = label();

    unsafe {
        let mut v = [HKL::default(); 128];
        let n = GetKeyboardLayoutList(Some(&mut v)).max(0) as usize;
        let layouts_str = v[..n]
            .iter()
            .map(|v| format!("{:08X}", v.0 as usize as u32))
            .collect::<Vec<_>>()
            .join("  ");
        text += &format!("Loaded layouts  {layouts_str}\r\n");

        for (label_arch, view, expected_pe) in [
            ("64-bit TSF DLL", RRF_SUBKEY_WOW6464KEY, 0x8664u16),
            ("32-bit TSF DLL", RRF_SUBKEY_WOW6432KEY, 0x014cu16),
        ] {
            let mut buf = [0u16; 512];
            let mut size = 1024;
            let key = w!(r"CLSID\{DBCC6B67-30A1-4F02-805B-9CEBB039CEB3}\InprocServer32");
            let code = RegGetValueW(
                HKEY_CLASSES_ROOT,
                key,
                None,
                view | RRF_RT_REG_SZ,
                None,
                Some(buf.as_mut_ptr().cast()),
                Some(&mut size),
            );
            let file = String::from_utf16_lossy(
                &buf[..buf.iter().position(|c| *c == 0).unwrap_or(buf.len())],
            );
            let machine = std::fs::read(&file).ok().and_then(|b| {
                let pe = u32::from_le_bytes(b.get(60..64)?.try_into().ok()?) as usize;
                Some(u16::from_le_bytes(b.get(pe + 4..pe + 6)?.try_into().ok()?))
            });
            let ok = code.0 == 0 && machine == Some(expected_pe);
            let short_arch = if expected_pe == 0x8664 { "x64" } else { "x86" };
            text += &format!(
                "{short_arch} COM  Win32={}   PE={machine:X?}   {file}\r\n",
                code.0
            );
            items.push(HealthItem {
                label: label_arch.to_owned(),
                status: if ok {
                    "Registered".into()
                } else if code.0 != 0 {
                    "Missing COM".into()
                } else {
                    "File Missing".into()
                },
                ok,
                detail: if file.is_empty() {
                    "Not registered in Windows COM".into()
                } else {
                    file
                },
            });
        }

        let reg = registered();
        let en = enabled();
        let desc = profiles()
            .and_then(|p| p.GetLanguageProfileDescription(&SERVICE, LANG, &PROFILE))
            .ok()
            .map(|b| b.to_string())
            .unwrap_or_default();
        tsf_registered = reg.is_ok();
        tsf_enabled = matches!(en, Ok(true));
        text += &format!("ar-EG TSF  {reg:?}   Enabled  {en:?}   Name  {desc}\r\n");
        items.push(HealthItem {
            label: "Arabic (Egypt) TSF Profile".into(),
            status: if tsf_enabled {
                "Enabled".into()
            } else if tsf_registered {
                "Disabled".into()
            } else {
                "Not Registered".into()
            },
            ok: tsf_registered,
            detail: format!(
                "Profile: {} · LANGID 0x0C01 · Active keyboard: {active_label}",
                if desc.is_empty() { "Araglyph" } else { &desc }
            ),
        });

        match active() {
            Ok(a) => {
                text += &format!(
                    "Active {:04X}  {:?}  {:?}\r\n",
                    a.langid, a.clsid, a.guidProfile
                )
            }
            Err(e) => text += &format!("Active profile error {e}\r\n"),
        }
    }

    let engine_check = araglyph::Engine::connect().and_then(|e| {
        let stats = e.stats();
        let sample = e.query("ezayak")?;
        Ok((stats, sample))
    });
    let engine_ok = matches!(&engine_check, Ok((_, v)) if !v.is_empty());
    text += &format!(
        "Standalone Rust engine  {}\r\n",
        match &engine_check {
            Ok((s, v)) => format!(
                "OK ({} stems, {} variants, {} context pairs, disk={}, smoke={})",
                s.lexicon_entries,
                s.variant_keys,
                s.bigram_pairs,
                s.loaded_from_disk,
                v.first().map(String::as_str).unwrap_or("")
            ),
            Err(e) => format!("Error {e}"),
        }
    );
    items.insert(
        0,
        HealthItem {
            label: "Standalone Rust Engine".into(),
            status: if engine_ok {
                "Offline & Ready".into()
            } else {
                "Check Failed".into()
            },
            ok: engine_ok,
            detail: match &engine_check {
                Ok((s, _)) => format!(
                    "{} Arabic stems · {} spelling variants · {} context pairs · zero external dependencies",
                    s.lexicon_entries, s.variant_keys, s.bigram_pairs
                ),
                Err(e) => e.to_string(),
            },
        },
    );

    DiagnosticsReport {
        items,
        raw: text,
        tsf_registered,
        tsf_enabled,
        active_label,
    }
}

#[allow(dead_code)]
pub fn diagnostics() -> String {
    inspect_diagnostics().raw
}

pub fn copy(hwnd: HWND, text: &str) -> Result<()> {
    let data = (text.to_owned() + "\0").encode_utf16().collect::<Vec<_>>();
    unsafe {
        OpenClipboard(if hwnd.is_invalid() { None } else { Some(hwnd) })?;
        let result = (|| {
            EmptyClipboard()?;
            let m = GlobalAlloc(GMEM_MOVEABLE, data.len() * 2)?;
            let p = GlobalLock(m);
            if p.is_null() {
                let _ = GlobalFree(Some(m));
                return Err(E_OUTOFMEMORY.into());
            }
            std::ptr::copy_nonoverlapping(data.as_ptr(), p.cast(), data.len());
            let _ = GlobalUnlock(m);
            if let Err(e) = SetClipboardData(13, Some(HANDLE(m.0))) {
                let _ = GlobalFree(Some(m));
                return Err(e);
            }
            Ok(())
        })();
        CloseClipboard()?;
        result
    }
}

pub fn pick_file(hwnd: HWND, save: bool, words: bool) -> Result<Option<PathBuf>> {
    let mut buf = [0u16; 1024];
    unsafe {
        let mut dlg = OPENFILENAMEW {
            lStructSize: size_of::<OPENFILENAMEW>() as u32,
            hwndOwner: hwnd,
            lpstrFile: PWSTR(buf.as_mut_ptr()),
            nMaxFile: 1024,
            lpstrFilter: if words {
                w!("Araglyph vocabulary (*.tsv)\0*.tsv\0")
            } else if save {
                w!("Araglyph backup (*.araglyph)\0*.araglyph\0")
            } else {
                w!("Araglyph / 7arf backup (*.araglyph;*.7arf)\0*.araglyph;*.7arf\0")
            },
            lpstrDefExt: if words { w!("tsv") } else { w!("araglyph") },
            Flags: OFN_NOCHANGEDIR
                | OFN_PATHMUSTEXIST
                | if save {
                    OFN_OVERWRITEPROMPT
                } else {
                    OFN_FILEMUSTEXIST
                },
            ..Default::default()
        };
        let ok = if save {
            GetSaveFileNameW(&mut dlg)
        } else {
            GetOpenFileNameW(&mut dlg)
        };
        if !ok.as_bool() {
            let err = CommDlgExtendedError();
            if err.0 != 0 {
                return Err(Error::new(E_FAIL, format!("File dialog error {}", err.0)));
            }
            return Ok(None);
        }
        Ok(Some(PathBuf::from(PWSTR(buf.as_mut_ptr()).to_string()?)))
    }
}

pub fn save_file(path: &Path, words: bool) -> Result<()> {
    let data = if words {
        vocab::format_words(&vocab::read()?)
    } else {
        vocab::backup()?
    };
    vocab::replace(path, &data)
}

pub fn load_file(path: &Path, words: bool) -> Result<()> {
    let data = vocab::limited(path)?;
    if words {
        vocab::write(&vocab::parse_words(&data)?)
    } else {
        vocab::restore(&data)
    }
}

pub fn cycle(key: &str, step: u32) -> Result<()> {
    let &(_, default, min, max) = OPTIONS.iter().find(|o| o.0 == key).ok_or(E_INVALIDARG)?;
    let next = number(key, default).saturating_add(step);
    set(key, if next > max { min } else { next })
}

pub fn repair_plan() -> Result<Vec<u32>> {
    araglyph::maintenance::preflight()?;
    registered()?;
    araglyph::maintenance::missing()
}

pub fn execute_repair(h: HWND, plan: &[u32]) -> Result<String> {
    use araglyph::maintenance::*;
    use windows::Win32::{System::Threading::*, UI::Shell::*};
    let before = languages()?;
    if plan.is_empty() {
        activation()?;
    } else {
        unsafe {
            let helper = HSTRING::from(install_dir()?.join("araglyph-helper.exe").as_os_str());
            let mut info = SHELLEXECUTEINFOW {
                cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
                hwnd: h,
                lpFile: PCWSTR(helper.as_ptr()),
                lpVerb: w!("runas"),
                lpParameters: w!("repair"),
                fMask: SEE_MASK_NOCLOSEPROCESS,
                nShow: SW_HIDE.0,
                ..Default::default()
            };
            ShellExecuteExW(&mut info)?;
            let process = info.hProcess;
            let waited = WaitForSingleObject(process, 85000);
            let mut code = 0;
            let status = GetExitCodeProcess(process, &mut code);
            CloseHandle(process)?;
            status?;
            if waited != WAIT_OBJECT_0 {
                return Err(Error::new(
                    E_FAIL,
                    "Timed out waiting for repair. Check status before retrying.",
                ));
            }
            if code != 0 {
                return Err(Error::new(HRESULT(code as i32), "Repair failed"));
            }
            activation()?;
        }
    }
    preflight()?;
    if before != languages()? || !missing()?.is_empty() {
        return Err(Error::new(E_FAIL, "Final comparison failed"));
    }
    Ok("Both 32-bit and 64-bit activation tests passed. Keyboard layouts are unchanged.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_github_release_json_and_compares_versions() {
        let sample = r#"{"tag_name": "v0.4.0", "html_url": "https://github.com/Nin9sKi/Araglyph/releases/tag/v0.4.0"}"#;
        assert_eq!(extract_json_string(sample, "tag_name").as_deref(), Some("v0.4.0"));
        assert_eq!(
            extract_json_string(sample, "html_url").as_deref(),
            Some("https://github.com/Nin9sKi/Araglyph/releases/tag/v0.4.0")
        );
        assert!(is_newer_version("v0.3.1", "0.3.0"));
        assert!(is_newer_version("0.4.0", "0.3.0"));
        assert!(!is_newer_version("v0.3.0", "0.3.0"));
        assert!(!is_newer_version("v0.2.9", "0.3.0"));
    }
}
