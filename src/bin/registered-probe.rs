//! Headless verification of 7arf's registered COM TSF DLL, Windows TSF profile &
//! category registration, standalone Arabizi transliteration, and Enter/Space key
//! handling. Creates ZERO visible windows, never steals focus, and works offline
//! on Windows 10/11 without Maren or a pre-installed Arabic language pack.

#![windows_subsystem = "windows"]

use sevenarf::tsf::{LANG, PROFILE, SERVICE, verify_tip_headless};
use windows::{
    Win32::{Foundation::*, System::Com::*, UI::TextServices::*},
    core::*,
};

const REQUIRED_CATEGORIES: &[GUID] = &[
    GUID_TFCAT_TIP_KEYBOARD,
    GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT,
    GUID_TFCAT_TIPCAP_SYSTRAYSUPPORT,
];

fn main() {
    let result = unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED)
            .ok()
            .and_then(|_| {
                let hr = run();
                CoUninitialize();
                hr
            })
    };
    if let Err(e) = result {
        eprintln!("{}-bit registered TSF probe: {e}", usize::BITS);
        std::process::exit(e.code().0)
    }
}

unsafe fn verify_categories() -> Result<()> {
    let categories: ITfCategoryMgr =
        unsafe { CoCreateInstance(&CLSID_TF_CategoryMgr, None, CLSCTX_INPROC_SERVER)? };
    let enum_cats = unsafe { categories.EnumCategoriesInItem(&SERVICE)? };
    let mut found = Vec::new();
    let mut buf = [GUID::zeroed(); 16];
    loop {
        let mut fetched = 0u32;
        let hr = unsafe { enum_cats.Next(&mut buf, Some(&mut fetched)) };
        for g in &buf[..fetched as usize] {
            found.push(*g);
        }
        if hr != S_OK || fetched == 0 {
            break;
        }
    }
    for required in REQUIRED_CATEGORIES {
        if !found.contains(required) {
            return Err(Error::new(
                HRESULT(0x8004a709u32 as i32),
                "Required 7arf TSF category is missing",
            ));
        }
    }
    Ok(())
}

fn run() -> Result<()> {
    unsafe {
        // 1. Instantiate the registered 32-bit or 64-bit TSF DLL through Windows COM.
        let tip: ITfTextInputProcessorEx =
            CoCreateInstance(&SERVICE, None, CLSCTX_INPROC_SERVER)?;

        // 2. Verify Windows TSF profile and category registration.
        let profiles: ITfInputProcessorProfileMgr =
            CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER)?;
        let mut registered = TF_INPUTPROCESSORPROFILE::default();
        profiles.GetProfile(
            TF_PROFILETYPE_INPUTPROCESSOR,
            LANG,
            &SERVICE,
            &PROFILE,
            Default::default(),
            &mut registered,
        )?;
        if registered.clsid != SERVICE
            || registered.guidProfile != PROFILE
            || registered.langid != LANG
        {
            return Err(Error::new(
                HRESULT(0x8004a701u32 as i32),
                "Registered TSF profile differs from 7arf",
            ));
        }
        verify_categories()?;

        // 3. Exercise real ActivateEx + hidden RichEdit TSF typing + Enter/Space handling.
        verify_tip_headless(&tip)
    }
}
