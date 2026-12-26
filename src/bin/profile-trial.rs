//! Register and manage only 7arf's unique Windows TSF identifiers and categories.
//! Supports Windows 10 and Windows 11 including modern Immersive / Windows Search contexts.
//! Built with the Windows GUI subsystem so no console window ever flashes during setup,
//! repair, or uninstallation.

#![windows_subsystem = "windows"]

use sevenarf::maintenance::step;
use sevenarf::tsf::{LANG, PROFILE, SERVICE};
use std::path::PathBuf;
use windows::{
    Win32::{Foundation::*, System::Com::*, UI::TextServices::*},
    core::*,
};

const CATEGORIES: &[GUID] = &[
    GUID_TFCAT_TIP_KEYBOARD,
    GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT,
    GUID_TFCAT_TIPCAP_SYSTRAYSUPPORT,
];

fn main() {
    sevenarf::maintenance::run_helper(profile);
}

fn profile() -> Result<()> {
    let mode = std::env::args().nth(1);
    match mode.as_deref() {
        Some("preflight") => return sevenarf::maintenance::preflight(),
        Some("enable") => return sevenarf::maintenance::switcher(true),
        Some("disable") => return sevenarf::maintenance::switcher(false),
        Some("check-locks") => {
            let mut out_path: Option<PathBuf> = None;
            let mut paths: Vec<PathBuf> = Vec::new();
            let mut args = std::env::args_os().skip(2);
            while let Some(arg) = args.next() {
                if arg == "--out" {
                    out_path = args.next().map(PathBuf::from);
                } else {
                    paths.push(PathBuf::from(arg));
                }
            }
            let refs: Vec<&std::path::Path> = paths.iter().map(PathBuf::as_path).collect();
            let holders = sevenarf::maintenance::check_file_locks(&refs);
            let joined = holders.join("\r\n");
            if let Some(dest) = out_path {
                let _ = std::fs::write(dest, &joined);
            } else {
                for h in &holders {
                    println!("{h}");
                }
            }
            if !holders.is_empty() {
                std::process::exit(2);
            }
            return Ok(());
        }
        _ => {}
    }

    let exe = std::env::current_exe()?;
    let directory = exe.parent().ok_or(E_FAIL)?;
    if directory != sevenarf::maintenance::install_dir()? || !cfg!(target_pointer_width = "64") {
        return Err(E_ACCESSDENIED.into());
    }

    unsafe {
        let mgr: ITfInputProcessorProfileMgr =
            CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER)?;
        let categories: ITfCategoryMgr =
            CoCreateInstance(&CLSID_TF_CategoryMgr, None, CLSCTX_INPROC_SERVER)?;
        let old: ITfInputProcessorProfiles = mgr.cast()?;
        match mode.as_deref() {
            Some("repair") => sevenarf::maintenance::repair(),
            Some("register") => {
                let name: Vec<u16> = "7arf".encode_utf16().collect();
                let path: Vec<u16> = directory
                    .join(format!("sevenarf64-{}.dll", sevenarf::maintenance::DLL_VER))
                    .to_string_lossy()
                    .encode_utf16()
                    .collect();
                step(
                    "RegisterProfile",
                    mgr.RegisterProfile(
                        &SERVICE,
                        LANG,
                        &PROFILE,
                        &name,
                        &path,
                        0,
                        Default::default(),
                        0,
                        true,
                        0,
                    ),
                )?;
                let result = (|| {
                    for cat in CATEGORIES {
                        step(
                            &format!("RegisterCategory({cat:?})"),
                            categories.RegisterCategory(&SERVICE, cat, &SERVICE),
                        )?;
                    }
                    let mut actual = TF_INPUTPROCESSORPROFILE::default();
                    step(
                        "GetProfile after registration",
                        mgr.GetProfile(
                            TF_PROFILETYPE_INPUTPROCESSOR,
                            LANG,
                            &SERVICE,
                            &PROFILE,
                            Default::default(),
                            &mut actual,
                        ),
                    )?;
                    if actual.clsid != SERVICE
                        || actual.guidProfile != PROFILE
                        || actual.langid != LANG
                    {
                        return Err(Error::new(
                            HRESULT(0x8004a701u32 as i32),
                            "Registered profile identity mismatch",
                        ));
                    }
                    Ok(())
                })();
                if result.is_err() && std::env::args().nth(2).as_deref() != Some("--upgrade") {
                    for cat in CATEGORIES {
                        let _ = categories.UnregisterCategory(&SERVICE, cat, &SERVICE);
                    }
                    let _ = mgr.UnregisterProfile(&SERVICE, LANG, &PROFILE, 0);
                    let _ = old.Unregister(&SERVICE);
                }
                result
            }
            Some("unregister") => {
                for cat in CATEGORIES {
                    let _ = categories.UnregisterCategory(&SERVICE, cat, &SERVICE);
                }
                let prof = mgr.UnregisterProfile(&SERVICE, LANG, &PROFILE, 0);
                let svc = old.Unregister(&SERVICE);
                step("UnregisterProfile / Unregister", prof.or(svc))
            }
            _ => Err(E_INVALIDARG.into()),
        }
    }
}
