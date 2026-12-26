//! Register and manage only 7arf's unique Windows TSF identifiers and categories.
//! Supports Windows 10 and Windows 11 including modern Immersive / Windows Search contexts.
//! Built with the Windows GUI subsystem so no console window ever flashes during setup,
//! repair, or uninstallation.

#![windows_subsystem = "windows"]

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

fn main() -> std::process::ExitCode {
    let result = unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED)
            .ok()
            .and_then(|_| {
                let result = profile();
                CoUninitialize();
                result
            })
    };
    if let Err(e) = result {
        eprintln!("7arf TSF helper failed: {e}");
        std::process::exit(e.code().0)
    }
    std::process::ExitCode::SUCCESS
}

fn profile() -> Result<()> {
    let mode = std::env::args().nth(1);
    match mode.as_deref() {
        Some("preflight") => return sevenarf::maintenance::preflight(),
        Some("deactivate") => return sevenarf::maintenance::deactivate_session(),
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
    if (directory != std::path::Path::new(r"C:\Program Files\7arf-TSF-Trial")
        && directory != std::path::Path::new(r"C:\Program Files\7arf"))
        || !cfg!(target_pointer_width = "64")
    {
        return Err(E_ACCESSDENIED.into());
    }

    unsafe {
        let mgr: ITfInputProcessorProfileMgr =
            CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER)?;
        let categories: ITfCategoryMgr =
            CoCreateInstance(&CLSID_TF_CategoryMgr, None, CLSCTX_INPROC_SERVER)?;
        let old: ITfInputProcessorProfiles = mgr.cast()?;
        match mode.as_deref() {
            Some("repair") if directory == std::path::Path::new(sevenarf::maintenance::DIR) => {
                sevenarf::maintenance::repair()
            }
            Some("register") => {
                let name: Vec<u16> = "7arf".encode_utf16().collect();
                let path: Vec<u16> = directory
                    .join(format!("sevenarf64-{}.dll", sevenarf::maintenance::DLL_VER))
                    .to_string_lossy()
                    .encode_utf16()
                    .collect();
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
                )?;
                let result = (|| {
                    for cat in CATEGORIES {
                        categories.RegisterCategory(&SERVICE, cat, &SERVICE)?;
                    }
                    let mut actual = TF_INPUTPROCESSORPROFILE::default();
                    mgr.GetProfile(
                        TF_PROFILETYPE_INPUTPROCESSOR,
                        LANG,
                        &SERVICE,
                        &PROFILE,
                        Default::default(),
                        &mut actual,
                    )?;
                    if actual.clsid != SERVICE
                        || actual.guidProfile != PROFILE
                        || actual.langid != LANG
                    {
                        return Err(E_FAIL.into());
                    }
                    Ok(())
                })();
                if result.is_err() {
                    for cat in CATEGORIES {
                        let _ = categories.UnregisterCategory(&SERVICE, cat, &SERVICE);
                    }
                    let _ = mgr.UnregisterProfile(&SERVICE, LANG, &PROFILE, 0);
                    let _ = old.Unregister(&SERVICE);
                }
                result
            }
            Some("unregister") => {
                let _ = sevenarf::maintenance::deactivate_session();
                for cat in CATEGORIES {
                    let _ = categories.UnregisterCategory(&SERVICE, cat, &SERVICE);
                }
                let prof = mgr.UnregisterProfile(&SERVICE, LANG, &PROFILE, 0);
                let svc = old.Unregister(&SERVICE);
                prof.or(svc)
            }
            _ => Err(E_INVALIDARG.into()),
        }
    }
}
