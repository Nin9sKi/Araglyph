//! Register and manage only Araglyph's unique Windows TSF identifiers and categories.
//! Supports Windows 10 and Windows 11 including modern Immersive / Windows Search contexts,
//! and safe recoverable migration from legacy 7arf installations.
//! Built with the Windows GUI subsystem so no console window ever flashes during setup,
//! repair, or uninstallation.

#![windows_subsystem = "windows"]

use araglyph::maintenance::{DLL_VER, PROFILE_NAME, step};
use araglyph::tsf::{LANG, PROFILE, SERVICE};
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
    araglyph::maintenance::run_helper(profile);
}

fn profile() -> Result<()> {
    let mode = std::env::args().nth(1);
    match mode.as_deref() {
        Some("ai-worker") => return araglyph::ai_worker::serve(),
        Some("ai-stop") => {
            araglyph::ai_worker::stop_worker();
            return Ok(());
        }
        Some("preflight") => return araglyph::maintenance::preflight(),
        Some("enable") => return araglyph::maintenance::switcher(true),
        Some("disable") => return araglyph::maintenance::switcher(false),
        Some("migrate-user") => return araglyph::maintenance::migrate_user_data(),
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
            let holders = araglyph::maintenance::check_file_locks(&refs);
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
    if directory != araglyph::maintenance::install_dir()? || !cfg!(target_pointer_width = "64") {
        return Err(E_ACCESSDENIED.into());
    }

    unsafe {
        let mgr: ITfInputProcessorProfileMgr =
            CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER)?;
        let categories: ITfCategoryMgr =
            CoCreateInstance(&CLSID_TF_CategoryMgr, None, CLSCTX_INPROC_SERVER)?;
        let old: ITfInputProcessorProfiles = mgr.cast()?;
        match mode.as_deref() {
            Some("repair") => araglyph::maintenance::repair(),
            Some("restore-legacy") => {
                // Used exclusively by installer rollback if upgrading from 7arf fails mid-way.
                let dll_path = std::env::args()
                    .nth(2)
                    .ok_or_else(|| Error::new(E_INVALIDARG, "Missing legacy DLL path"))?;
                let name: Vec<u16> = "7arf".encode_utf16().collect();
                let path: Vec<u16> = dll_path.encode_utf16().collect();
                let _ = mgr.UnregisterProfile(&SERVICE, LANG, &PROFILE, 0);
                step(
                    "RegisterProfile(restore legacy 7arf)",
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
                for cat in CATEGORIES {
                    let _ = categories.RegisterCategory(&SERVICE, cat, &SERVICE);
                }
                Ok(())
            }
            Some("register") => {
                let is_upgrade = std::env::args().nth(2).as_deref() == Some("--upgrade");
                let name: Vec<u16> = PROFILE_NAME.encode_utf16().collect();
                let path: Vec<u16> = directory
                    .join(format!("araglyph64-{DLL_VER}.dll"))
                    .to_string_lossy()
                    .encode_utf16()
                    .collect();

                let register_profile = || -> Result<()> {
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
                    )
                };

                register_profile()?;

                // Confirm that Windows displays "Araglyph" (e.g. after upgrading from legacy "7arf").
                let desc = old
                    .GetLanguageProfileDescription(&SERVICE, LANG, &PROFILE)
                    .ok()
                    .map(|b| b.to_string());
                if desc.as_deref() != Some(PROFILE_NAME) {
                    let _ = mgr.UnregisterProfile(&SERVICE, LANG, &PROFILE, 0);
                    register_profile()?;
                }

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
                    let confirmed = step(
                        "GetLanguageProfileDescription",
                        old.GetLanguageProfileDescription(&SERVICE, LANG, &PROFILE),
                    )?
                    .to_string();
                    if confirmed != PROFILE_NAME {
                        return Err(Error::new(
                            HRESULT(0x8004a717u32 as i32),
                            format!("Expected profile name '{PROFILE_NAME}', got '{confirmed}'"),
                        ));
                    }
                    Ok(())
                })();
                if result.is_err() && !is_upgrade {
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
