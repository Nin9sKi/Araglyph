//! Verify the installed COM server, registration, display name, TSF lifecycle and dictionary.
//! No keyboard switching, text controls, foreground windows or user input.

#![windows_subsystem = "windows"]

use araglyph::maintenance::{PROFILE_NAME, dll, missing, run_helper, step};
use araglyph::tsf::{LANG, PROFILE, SERVICE, verify_tip_headless};
use windows::{
    Win32::{
        Foundation::*,
        System::{Com::*, LibraryLoader::*},
        UI::TextServices::*,
    },
    core::*,
};

const REQUIRED_CATEGORIES: &[GUID] = &[
    GUID_TFCAT_TIP_KEYBOARD,
    GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT,
    GUID_TFCAT_TIPCAP_SYSTRAYSUPPORT,
];

fn main() {
    run_helper(run);
}

unsafe fn verify_categories() -> Result<()> {
    let categories: ITfCategoryMgr =
        unsafe { CoCreateInstance(&CLSID_TF_CategoryMgr, None, CLSCTX_INPROC_SERVER)? };
    // A single-element list makes the result an exact membership check.
    for required in REQUIRED_CATEGORIES {
        let mut actual = GUID::zeroed();
        step(&format!("FindClosestCategory({required:?})"), unsafe {
            categories.FindClosestCategory(&SERVICE, &mut actual, &[required])
        })?;
        if actual != *required {
            return Err(Error::new(
                HRESULT(0x8004a709u32 as i32),
                format!("Missing TSF category {required:?}"),
            ));
        }
    }
    Ok(())
}

fn run() -> Result<()> {
    unsafe {
        if !step("HKLM InprocServer32 and ThreadingModel", missing())?.is_empty() {
            return Err(Error::new(REGDB_E_CLASSNOTREG, "Missing COM registry view"));
        }
        let expected = dll(usize::BITS)?;
        let tip: ITfTextInputProcessorEx = step(
            "CoCreateInstance(Araglyph)",
            CoCreateInstance(&SERVICE, None, CLSCTX_INPROC_SERVER),
        )?;
        let module = step(
            "GetModuleHandleW(registered DLL)",
            GetModuleHandleW(&HSTRING::from(expected.as_os_str())),
        )?;
        let entry = GetProcAddress(module, s!("AraglyphCheckEngine")).ok_or_else(|| {
            Error::new(
                HRESULT::from_win32(127),
                "AraglyphCheckEngine export missing",
            )
        })?;
        let check: unsafe extern "C" fn() -> HRESULT = std::mem::transmute(entry);
        step("Installed DLL engine check", check().ok())?;

        let profiles: ITfInputProcessorProfileMgr = step(
            "CoCreateInstance(InputProcessorProfiles)",
            CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER),
        )?;
        let mut registered = TF_INPUTPROCESSORPROFILE::default();
        step(
            "GetProfile",
            profiles.GetProfile(
                TF_PROFILETYPE_INPUTPROCESSOR,
                LANG,
                &SERVICE,
                &PROFILE,
                Default::default(),
                &mut registered,
            ),
        )
        .map_err(|err| {
            // Retain the original HRESULT in the log. Only this specific
            // lookup can be retried with a fresh TSF manager during setup.
            if err.code() == E_FAIL {
                Error::new(
                    HRESULT(0x8004a716u32 as i32),
                    "GetProfile returned 0x80004005",
                )
            } else {
                err
            }
        })?;
        if registered.clsid != SERVICE
            || registered.guidProfile != PROFILE
            || registered.langid != LANG
        {
            return Err(Error::new(
                HRESULT(0x8004a701u32 as i32),
                "Registered TSF profile differs from Araglyph",
            ));
        }
        step("TSF categories", verify_categories())?;
        {
            let state: ITfInputProcessorProfiles = profiles.cast()?;
            let desc = step(
                "GetLanguageProfileDescription",
                state.GetLanguageProfileDescription(&SERVICE, LANG, &PROFILE),
            )?
            .to_string();
            if desc != PROFILE_NAME {
                return Err(Error::new(
                    HRESULT(0x8004a717u32 as i32),
                    format!("Displayed profile name '{desc}' does not match '{PROFILE_NAME}'"),
                ));
            }
            if !step(
                "IsEnabledLanguageProfile",
                state.IsEnabledLanguageProfile(&SERVICE, LANG, &PROFILE),
            )?
            .as_bool()
            {
                return Err(Error::new(
                    HRESULT(0x8004a715u32 as i32),
                    "Araglyph is disabled for this user",
                ));
            }
        }

        step("TSF activation", verify_tip_headless(&tip))
    }
}
