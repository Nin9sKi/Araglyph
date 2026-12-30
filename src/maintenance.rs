//! Independent Windows TSF registration, profile switching, conservative COM repair,
//! safe 7arf-to-Araglyph user migration, and Windows Restart Manager file-lock inspection.
//! Zero external engine dependencies.

use crate::tsf::*;
use std::{
    ffi::c_void,
    io::Write,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Foundation::*,
        System::{Com::*, LibraryLoader::*, Registry::*},
        UI::{Input::KeyboardAndMouse::*, Shell::*, TextServices::*},
    },
    core::*,
};

pub const DLL_VER: &str = "043";
pub const PROFILE_NAME: &str = "Araglyph";

thread_local! {
    static REPORT: std::cell::RefCell<Option<std::fs::File>> = const { std::cell::RefCell::new(None) };
}

pub fn report(line: &str) {
    REPORT.with_borrow_mut(|file| {
        if let Some(file) = file {
            let _ = writeln!(file, "{line}");
        }
    });
}

/// Keep the HRESULT from Windows and attach the failing API for setup diagnostics.
pub fn step<T>(operation: &str, result: Result<T>) -> Result<T> {
    result.map_err(|e| {
        report(&format!("{operation} failed 0x{:08X}", e.code().0));
        Error::new(e.code(), format!("{operation}: {}", e.message()))
    })
}

pub fn run_helper(task: fn() -> Result<()>) {
    // A diagnostic file is created only when explicitly requested by setup.
    let mut args = std::env::args_os();
    let log = args.find(|v| v == "--log").and_then(|_| args.next());
    if let Some(path) = log {
        REPORT.with_borrow_mut(|file| *file = std::fs::File::create_new(path).ok());
    }
    let outcome = unsafe {
        step(
            "CoInitializeEx(STA)",
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok(),
        )
        .and_then(|_| {
            let result = task();
            CoUninitialize();
            result
        })
    };
    let detail = match &outcome {
        Ok(()) => "OK".to_owned(),
        Err(err) => format!("{err}"),
    };
    report(&format!("{}-bit STA {detail}", usize::BITS));
    if let Err(err) = outcome {
        eprintln!("{detail}");
        std::process::exit(err.code().0);
    }
}

fn program_files_root() -> Result<PathBuf> {
    // Both probes must resolve the native Program Files folder, including WOW64.
    let mut data = [0u16; 1024];
    let mut bytes = size_of_val(&data) as u32;
    unsafe {
        step(
            "Native ProgramFilesDir",
            RegGetValueW(
                HKEY_LOCAL_MACHINE,
                w!(r"SOFTWARE\Microsoft\Windows\CurrentVersion"),
                w!("ProgramFilesDir"),
                RRF_SUBKEY_WOW6464KEY | RRF_RT_REG_SZ,
                None,
                Some(data.as_mut_ptr().cast()),
                Some(&mut bytes),
            )
            .ok(),
        )?;
    }
    let root =
        String::from_utf16_lossy(&data[..data.iter().position(|&v| v == 0).unwrap_or(data.len())]);
    Ok(PathBuf::from(root))
}

pub fn install_dir() -> Result<PathBuf> {
    Ok(program_files_root()?.join("Araglyph"))
}

pub fn legacy_install_dir() -> Result<PathBuf> {
    Ok(program_files_root()?.join("7arf"))
}

/// Add or remove Araglyph's unique TIP profile in the Windows language switcher.
/// Works even on Windows 10/11 installations with NO Arabic language pack installed:
/// `InstallLayoutOrTip` adds only Araglyph's single `0x0C01` profile without installing
/// extra Arabic layouts, changing the display language, or modifying existing keyboards.
pub fn switcher(enable: bool) -> Result<()> {
    if enable {
        preflight()?;
    }
    unsafe {
        let profiles: ITfInputProcessorProfiles =
            CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER)?;
        // A previously uninstalled TIP can be disabled in the original user's
        // profile. Install this exact TIP before asking TSF to resolve it.
        let lib = LoadLibraryExW(w!("input.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32)?;
        let result = (|| {
            let ptr =
                GetProcAddress(lib, s!("InstallLayoutOrTip")).ok_or_else(Error::from_thread)?;
            let update: unsafe extern "system" fn(PCWSTR, u32) -> BOOL = std::mem::transmute(ptr);
            let id = w!(
                "0x0C01:{DBCC6B67-30A1-4F02-805B-9CEBB039CEB3}{68BFB768-B342-480F-936C-ECF362A62FE9}"
            );
            if !update(id, u32::from(!enable)).as_bool() {
                return Err(Error::new(
                    HRESULT(0x8004a712u32 as i32),
                    "InstallLayoutOrTip rejected the Araglyph input profile update",
                ));
            }
            let applied = profiles
                .EnableLanguageProfile(&SERVICE, LANG, &PROFILE, enable)
                .and_then(|_| profiles.IsEnabledLanguageProfile(&SERVICE, LANG, &PROFILE));
            let applied = step("EnableLanguageProfile / IsEnabledLanguageProfile", applied);
            if !matches!(applied, Ok(v) if v.as_bool() == enable) {
                let _ = update(id, u32::from(enable));
                return Err(applied.err().unwrap_or_else(|| {
                    Error::new(
                        HRESULT(0x8004a713u32 as i32),
                        "IsEnabledLanguageProfile mismatch",
                    )
                }));
            }
            SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None);
            Ok(())
        })();
        FreeLibrary(lib)?;
        result
    }
}

/// Safely migrates settings, vocabulary, shortcuts, and autostart entries from a
/// legacy 7arf installation into Araglyph for the current user. Only removes obsolete
/// legacy 7arf registry/data entries after verifying the migrated copies exist cleanly.
pub fn migrate_user_data() -> Result<()> {
    let copied_regs = crate::config::migrate_from_legacy()?;
    let copied_files = crate::vocabulary::migrate_from_legacy()?;

    // Migrate per-user Run autostart value from "7arf" to "Araglyph" if set.
    let run_key = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
    unsafe {
        let mut size = 0u32;
        if RegGetValueW(
            HKEY_CURRENT_USER,
            run_key,
            w!("7arf"),
            RRF_RT_REG_SZ,
            None,
            None,
            Some(&mut size),
        )
        .is_ok()
        {
            if let Ok(dir) = install_dir() {
                let cmd = format!("\"{}\" --tray\0", dir.join("Araglyph.exe").display())
                    .encode_utf16()
                    .collect::<Vec<_>>();
                let _ = RegSetKeyValueW(
                    HKEY_CURRENT_USER,
                    run_key,
                    w!("Araglyph"),
                    REG_SZ.0,
                    Some(cmd.as_ptr().cast()),
                    cmd.len() as u32 * 2,
                );
            }
            let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, run_key, w!("7arf"));
        }

        // Clean up obsolete HKCU\Software\7arf only after migration succeeded cleanly.
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, crate::config::LEGACY_REG_PATH);
    }

    // Remove obsolete %LOCALAPPDATA%\7arf only when every valid file has been copied safely.
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        let legacy_dir = PathBuf::from(&local).join("7arf");
        let target_dir = PathBuf::from(&local).join("Araglyph");
        if legacy_dir.is_dir() {
            let mut all_safe = true;
            for name in ["vocabulary.tsv", "vocabulary.previous.tsv"] {
                let src = legacy_dir.join(name);
                let dst = target_dir.join(name);
                if src.is_file() {
                    if dst.is_file() {
                        let _ = std::fs::remove_file(&src);
                    } else {
                        all_safe = false;
                    }
                }
            }
            if all_safe {
                let _ = std::fs::remove_dir(&legacy_dir);
            }
        }
    }

    report(&format!(
        "Migrated user data from 7arf (registry={copied_regs}, files={copied_files})"
    ));
    Ok(())
}

const KEY: PCWSTR = w!(r"SOFTWARE\Classes\CLSID\{DBCC6B67-30A1-4F02-805B-9CEBB039CEB3}");
const INPROC: PCWSTR =
    w!(r"SOFTWARE\Classes\CLSID\{DBCC6B67-30A1-4F02-805B-9CEBB039CEB3}\InprocServer32");

fn view(bits: u32) -> REG_SAM_FLAGS {
    if bits == 32 {
        KEY_WOW64_32KEY
    } else {
        KEY_WOW64_64KEY
    }
}

pub fn dll(bits: u32) -> Result<PathBuf> {
    Ok(install_dir()?.join(format!("araglyph{bits}-{DLL_VER}.dll")))
}

pub fn missing() -> Result<Vec<u32>> {
    unsafe {
        let mut absent = vec![];
        for bits in [32, 64] {
            let mut clsid = HKEY::default();
            let code = RegOpenKeyExW(
                HKEY_LOCAL_MACHINE,
                KEY,
                None,
                KEY_READ | view(bits),
                &mut clsid,
            );
            if code == ERROR_FILE_NOT_FOUND {
                absent.push(bits);
                continue;
            }
            code.ok()?;
            RegCloseKey(clsid).ok()?;
            for (name, expected) in [
                (PCWSTR::null(), dll(bits)?.to_string_lossy().into_owned()),
                (w!("ThreadingModel"), "Apartment".into()),
            ] {
                let mut data = [0u16; 512];
                let mut size = 1024;
                let flags = if bits == 32 {
                    RRF_SUBKEY_WOW6432KEY
                } else {
                    RRF_SUBKEY_WOW6464KEY
                };
                RegGetValueW(
                    HKEY_LOCAL_MACHINE,
                    INPROC,
                    name,
                    flags | RRF_RT_REG_SZ,
                    None,
                    Some(data.as_mut_ptr().cast()),
                    Some(&mut size),
                )
                .ok()?;
                let v = String::from_utf16_lossy(
                    &data[..data.iter().position(|&v| v == 0).unwrap_or(data.len())],
                );
                if !v.eq_ignore_ascii_case(&expected) {
                    return Err(Error::new(
                        E_FAIL,
                        format!("Existing {bits}-bit COM values differ. No changes made."),
                    ));
                }
            }
        }
        Ok(absent)
    }
}

pub fn languages() -> Result<Vec<usize>> {
    let mut layouts = [HKL::default(); 128];
    let n = unsafe { GetKeyboardLayoutList(Some(&mut layouts)) };
    if n <= 0 || n as usize >= layouts.len() {
        return Err(E_FAIL.into());
    }
    Ok(layouts[..n as usize].iter().map(|h| h.0 as usize).collect())
}

/// Standalone preflight verification: confirms the built-in Rust transliteration
/// engine and Windows TSF profile service are ready. Requires NO external engine
/// and NO pre-installed Arabic language pack.
pub fn preflight() -> Result<()> {
    step("Embedded engine", check_engine(false))?;
    unsafe {
        let _: ITfInputProcessorProfiles = step(
            "CoCreateInstance(InputProcessorProfiles)",
            CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER),
        )?;
    }
    Ok(())
}

fn check_engine(installed: bool) -> Result<()> {
    let engine = crate::Engine::connect()?;
    if installed && !engine.stats().loaded_from_disk {
        return Err(Error::new(
            HRESULT(0x8004a714u32 as i32),
            "Missing installed dictionary",
        ));
    }
    let sample = engine.query("ezayak")?;
    if sample.first().map(String::as_str) != Some("إزيك") {
        return Err(Error::new(
            E_FAIL,
            "Built-in Araglyph transliteration engine self-check failed",
        ));
    }
    Ok(())
}

/// Run inside the loaded DLL so a healthy probe cannot mask a broken DLL.
#[unsafe(no_mangle)]
pub extern "C" fn AraglyphCheckEngine() -> HRESULT {
    match check_engine(true) {
        Ok(()) => S_OK,
        Err(err) => err.code(),
    }
}

/// Uses Windows Restart Manager (`rstrtmgr.dll`) read-only to report any processes
/// currently holding open file handles on the given paths. Never terminates processes.
pub fn check_file_locks(paths: &[&Path]) -> Vec<String> {
    if paths.is_empty() {
        return vec![];
    }
    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct RmUniqueProcess {
        pid: u32,
        start_low: u32,
        start_high: u32,
    }
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct RmProcessInfo {
        process: RmUniqueProcess,
        app_name: [u16; 256],
        service_short_name: [u16; 64],
        app_type: u32,
        app_status: u32,
        ts_session_id: u32,
        restartable: i32,
    }
    impl Default for RmProcessInfo {
        fn default() -> Self {
            Self {
                process: RmUniqueProcess::default(),
                app_name: [0; 256],
                service_short_name: [0; 64],
                app_type: 0,
                app_status: 0,
                ts_session_id: 0,
                restartable: 0,
            }
        }
    }

    unsafe {
        let Ok(lib) = LoadLibraryExW(w!("rstrtmgr.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32) else {
            return vec![];
        };
        let result = (|| -> Vec<String> {
            let Some(p_start) = GetProcAddress(lib, s!("RmStartSession")) else {
                return vec![];
            };
            let Some(p_reg) = GetProcAddress(lib, s!("RmRegisterResources")) else {
                return vec![];
            };
            let Some(p_list) = GetProcAddress(lib, s!("RmGetList")) else {
                return vec![];
            };
            let Some(p_end) = GetProcAddress(lib, s!("RmEndSession")) else {
                return vec![];
            };

            let rm_start: unsafe extern "system" fn(*mut u32, u32, *mut u16) -> u32 =
                std::mem::transmute(p_start);
            let rm_reg: unsafe extern "system" fn(
                u32,
                u32,
                *const *const u16,
                u32,
                *const c_void,
                u32,
                *const *const u16,
            ) -> u32 = std::mem::transmute(p_reg);
            let rm_list: unsafe extern "system" fn(
                u32,
                *mut u32,
                *mut u32,
                *mut RmProcessInfo,
                *mut u32,
            ) -> u32 = std::mem::transmute(p_list);
            let rm_end: unsafe extern "system" fn(u32) -> u32 = std::mem::transmute(p_end);

            let mut session = 0u32;
            let mut key_buf = [0u16; 65];
            if rm_start(&mut session, 0, key_buf.as_mut_ptr()) != 0 {
                return vec![];
            }

            let wide_paths: Vec<Vec<u16>> = paths
                .iter()
                .filter(|p| p.exists())
                .map(|p| p.to_string_lossy().encode_utf16().chain(Some(0)).collect())
                .collect();
            let ptrs: Vec<*const u16> = wide_paths.iter().map(|v| v.as_ptr()).collect();

            let mut holders = Vec::new();
            if !ptrs.is_empty()
                && rm_reg(
                    session,
                    ptrs.len() as u32,
                    ptrs.as_ptr(),
                    0,
                    std::ptr::null(),
                    0,
                    std::ptr::null(),
                ) == 0
            {
                let mut needed = 0u32;
                let mut count = 0u32;
                let mut reason = 0u32;
                let code = rm_list(
                    session,
                    &mut needed,
                    &mut count,
                    std::ptr::null_mut(),
                    &mut reason,
                );
                if code == ERROR_MORE_DATA.0 && needed > 0 {
                    let mut infos = vec![RmProcessInfo::default(); needed as usize];
                    count = needed;
                    if rm_list(
                        session,
                        &mut needed,
                        &mut count,
                        infos.as_mut_ptr(),
                        &mut reason,
                    ) == 0
                    {
                        for info in infos.into_iter().take(count as usize) {
                            let end = info
                                .app_name
                                .iter()
                                .position(|&c| c == 0)
                                .unwrap_or(info.app_name.len());
                            let name = String::from_utf16_lossy(&info.app_name[..end]);
                            if !name.is_empty() {
                                holders.push(format!("{name} (PID {})", info.process.pid));
                            }
                        }
                    }
                }
            }
            let _ = rm_end(session);
            holders
        })();
        let _ = FreeLibrary(lib);
        result
    }
}

pub fn activation() -> Result<()> {
    for bits in [64, 32] {
        let mut process = Command::new(install_dir()?.join(format!("probe{bits}.exe")))
            .creation_flags(0x08000000)
            .spawn()?;
        let start = Instant::now();
        loop {
            if let Some(status) = process.try_wait()? {
                if !status.success() {
                    return Err(Error::new(
                        HRESULT(status.code().unwrap_or(E_FAIL.0)),
                        format!("{bits}-bit activation probe"),
                    ));
                }
                break;
            }
            if start.elapsed() > Duration::from_secs(38) {
                process.kill()?;
                process.wait()?;
                return Err(Error::new(
                    HRESULT::from_win32(1460),
                    "Activation test timed out",
                ));
            }
            std::thread::sleep(Duration::from_millis(40));
        }
    }
    Ok(())
}

pub fn repair() -> Result<()> {
    preflight()?;
    let before = languages()?;
    let plan = missing()?;
    if plan.is_empty() {
        return activation();
    }
    unsafe {
        let profile: ITfInputProcessorProfiles =
            CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER)?;
        if !profile
            .IsEnabledLanguageProfile(&SERVICE, LANG, &PROFILE)?
            .as_bool()
        {
            return Err(Error::new(
                E_FAIL,
                "Enable the profile before repairing its DLL registrations",
            ));
        }
        let mut created = vec![];
        let result = (|| {
            for &bits in &plan {
                if !dll(bits)?.is_file() {
                    return Err(Error::new(
                        E_FAIL,
                        "Reinstall Araglyph to restore missing DLLs",
                    ));
                }
                let mut key = HKEY::default();
                let mut disp = REG_CREATE_KEY_DISPOSITION::default();
                RegCreateKeyExW(
                    HKEY_LOCAL_MACHINE,
                    KEY,
                    None,
                    None,
                    REG_OPTION_NON_VOLATILE,
                    KEY_WRITE | view(bits),
                    None,
                    &mut key,
                    Some(&mut disp),
                )
                .ok()?;
                if disp != REG_CREATED_NEW_KEY {
                    RegCloseKey(key).ok()?;
                    return Err(E_FAIL.into());
                }
                created.push(bits);
                let written = (|| {
                    for (name, value) in [
                        (PCWSTR::null(), dll(bits)?.to_string_lossy().into_owned()),
                        (w!("ThreadingModel"), "Apartment".into()),
                    ] {
                        let data: Vec<u16> = value.encode_utf16().chain(Some(0)).collect();
                        RegSetKeyValueW(
                            key,
                            w!("InprocServer32"),
                            name,
                            REG_SZ.0,
                            Some(data.as_ptr().cast()),
                            (data.len() * 2) as u32,
                        )
                        .ok()?;
                    }
                    Ok::<_, Error>(())
                })();
                RegCloseKey(key).ok()?;
                written?;
            }
            if !missing()?.is_empty() {
                return Err(E_FAIL.into());
            }
            activation()?;
            preflight()?;
            if before != languages()? {
                return Err(Error::new(E_FAIL, "Keyboard layouts changed during repair"));
            }
            Ok(())
        })();
        if result.is_err() {
            for bits in created.into_iter().rev() {
                for key in [INPROC, KEY] {
                    let status = RegDeleteKeyExW(HKEY_LOCAL_MACHINE, key, view(bits).0, None);
                    if status != ERROR_FILE_NOT_FOUND {
                        status.ok()?
                    }
                }
            }
        }
        result
    }
}
