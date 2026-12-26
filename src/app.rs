use sevenarf::{config::*, tsf::*, vocabulary as vocab};
use std::path::{Path, PathBuf};
use windows::{
    Win32::{
        Foundation::*,
        System::{Com::*, DataExchange::*, Memory::*, Registry::*},
        UI::{
            Controls::Dialogs::*, Input::KeyboardAndMouse::*, TextServices::*,
            WindowsAndMessaging::*,
        },
    },
    core::*,
};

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
    sevenarf::maintenance::switcher(!enabled()?)
}

pub fn set_enabled(enable: bool) -> Result<()> {
    if enabled()? == enable {
        return Ok(());
    }
    sevenarf::maintenance::switcher(enable)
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
            return Err(Error::new(E_FAIL, "Enable 7arf first"));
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
                "7ARF".into()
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
            return Err(Error::new(E_FAIL, "7arf is disabled"));
        }
        let mgr = profiles()?.cast::<ITfInputProcessorProfileMgr>()?;
        let mut layouts = [HKL::default(); 128];
        let n = GetKeyboardLayoutList(Some(&mut layouts)).max(0) as usize;
        if label() == "7ARF" {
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
            w!("7arf"),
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
            RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, w!("7arf")).ok()
        } else {
            let cmd = format!("\"{}\" --tray\0", std::env::current_exe()?.display())
                .encode_utf16()
                .collect::<Vec<_>>();
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                RUN,
                w!("7arf"),
                REG_SZ.0,
                Some(cmd.as_ptr().cast()),
                cmd.len() as u32 * 2,
            )
            .ok()
        }
    }
}

/// Optional Windows 11 Mica backdrop preference stored separately from `config::OPTIONS`
/// so portable `.7arf` backup files remain 100% compatible with previous versions.
pub fn backdrop_mica() -> bool {
    number("MicaBackdrop", 1) != 0
}

pub fn set_backdrop_mica(enable: bool) -> Result<()> {
    let v = u32::from(enable);
    unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            w!(r"Software\7arf"),
            w!("MicaBackdrop"),
            REG_DWORD.0,
            Some((&raw const v).cast()),
            4,
        )
        .ok()
    }
}

pub fn inspect_diagnostics() -> DiagnosticsReport {
    let mut items = Vec::new();
    let mut text = String::from("7arf 0.2.0 (GPUI · Standalone Rust Engine)\r\n");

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
            text += &format!("{short_arch} COM  Win32={}   PE={machine:X?}   {file}\r\n", code.0);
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
        tsf_registered = reg.is_ok();
        tsf_enabled = matches!(en, Ok(true));
        text += &format!("ar-EG TSF  {reg:?}   Enabled  {en:?}\r\n");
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
            detail: format!("LANGID 0x0C01 · Active keyboard: {active_label}"),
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

    let engine_check = sevenarf::Engine::connect().and_then(|e| {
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
                w!("7arf vocabulary (*.tsv)\0*.tsv\0")
            } else {
                w!("7arf backup (*.7arf)\0*.7arf\0")
            },
            lpstrDefExt: if words { w!("tsv") } else { w!("7arf") },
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

#[allow(dead_code)]
pub fn transfer(hwnd: HWND, save: bool, words: bool) -> Result<()> {
    let Some(path) = pick_file(hwnd, save, words)? else {
        return Ok(());
    };
    if save {
        save_file(&path, words)
    } else {
        unsafe {
            if MessageBoxW(
                Some(hwnd),
                w!("Replace your current data with this file?"),
                w!("7arf"),
                MB_YESNO | MB_DEFBUTTON2,
            ) != IDYES
            {
                return Ok(());
            }
        }
        load_file(&path, words)
    }
}

pub fn cycle(key: &str, step: u32) -> Result<()> {
    let &(_, default, min, max) = OPTIONS.iter().find(|o| o.0 == key).ok_or(E_INVALIDARG)?;
    let next = number(key, default).saturating_add(step);
    set(key, if next > max { min } else { next })
}

pub fn repair_plan() -> Result<Vec<u32>> {
    sevenarf::maintenance::preflight()?;
    registered()?;
    sevenarf::maintenance::missing()
}

pub fn execute_repair(h: HWND, plan: &[u32]) -> Result<String> {
    use sevenarf::maintenance::*;
    use windows::Win32::{System::Threading::*, UI::Shell::*};
    let before = languages()?;
    if plan.is_empty() {
        activation()?;
    } else {
        unsafe {
            let helper = HSTRING::from(install_dir()?.join("profile-trial.exe").as_os_str());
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

#[allow(dead_code)]
pub fn review(h: HWND) -> Result<()> {
    let plan = repair_plan()?;
    let question = if plan.is_empty() {
        "Both COM registrations are present. Test 32-bit and 64-bit activation without making changes?".to_owned()
    } else {
        format!(
            "Restore missing 7arf COM entries for {plan:?} bit applications and test activation? Windows will request administrator permission."
        )
    };
    unsafe {
        if MessageBoxW(
            Some(h),
            &HSTRING::from(question),
            w!("Repair 7arf"),
            MB_YESNO | MB_DEFBUTTON2,
        ) != IDYES
        {
            return Ok(());
        }
    }
    let msg = execute_repair(h, &plan)?;
    unsafe {
        MessageBoxW(Some(h), &HSTRING::from(msg), w!("7arf"), MB_OK);
    }
    Ok(())
}
