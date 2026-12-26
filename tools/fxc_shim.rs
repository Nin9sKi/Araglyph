//! Minimal HLSL compiler shim backed by Windows' built-in d3dcompiler_47.dll.
//! Allows `gpui_renderer_d3d11`'s build script to compile Direct3D 11 shaders
//! (`GPUI_FXC_PATH`) on Windows 11 without requiring a full Visual Studio or
//! Windows SDK installation.

use std::{
    env,
    ffi::{CString, c_void},
    fs,
    os::windows::ffi::OsStrExt,
    path::PathBuf,
    process, ptr,
};

#[repr(C)]
struct ID3DBlobVtbl {
    query_interface: usize,
    add_ref: unsafe extern "system" fn(*mut ID3DBlob) -> u32,
    release: unsafe extern "system" fn(*mut ID3DBlob) -> u32,
    get_buffer_pointer: unsafe extern "system" fn(*mut ID3DBlob) -> *const u8,
    get_buffer_size: unsafe extern "system" fn(*mut ID3DBlob) -> usize,
}

#[repr(C)]
struct ID3DBlob {
    vtbl: *const ID3DBlobVtbl,
}

type D3DCompileFromFileFn = unsafe extern "system" fn(
    p_file_name: *const u16,
    p_defines: *const c_void,
    p_include: *const c_void,
    p_entrypoint: *const i8,
    p_target: *const i8,
    flags1: u32,
    flags2: u32,
    pp_code: *mut *mut ID3DBlob,
    pp_error_msgs: *mut *mut ID3DBlob,
) -> i32;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const i8) -> *const c_void;
}

const D3DCOMPILE_DEBUG: u32 = 1 << 0;
const D3DCOMPILE_SKIP_OPTIMIZATION: u32 = 1 << 2;
const D3DCOMPILE_OPTIMIZATION_LEVEL3: u32 = 1 << 15;
const D3D_COMPILE_STANDARD_FILE_INCLUDE: *const c_void = 1usize as *const c_void;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut target = None;
    let mut entry = None;
    let mut output = None;
    let mut input = None;
    let mut flags: u32 = 0;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "/nologo" => {}
            "/T" => {
                i += 1;
                target = args.get(i).cloned();
            }
            "/E" => {
                i += 1;
                entry = args.get(i).cloned();
            }
            "/Fo" => {
                i += 1;
                output = args.get(i).map(PathBuf::from);
            }
            "/O3" => flags |= D3DCOMPILE_OPTIMIZATION_LEVEL3,
            "/Od" => flags |= D3DCOMPILE_SKIP_OPTIMIZATION,
            "/Zi" => flags |= D3DCOMPILE_DEBUG,
            other if !other.starts_with('/') => input = Some(PathBuf::from(other)),
            _ => {}
        }
        i += 1;
    }

    let (Some(target), Some(entry), Some(output), Some(input)) = (target, entry, output, input)
    else {
        eprintln!("Usage: fxc_shim /T <profile> /E <entry> /Fo <out> <input>");
        process::exit(2);
    };

    // SAFETY: Loads the system d3dcompiler_47.dll and invokes D3DCompileFromFile
    // with valid null-terminated UTF-16/ANSI strings, then releases any returned COM blobs.
    unsafe {
        let dll_name: Vec<u16> = "d3dcompiler_47.dll\0".encode_utf16().collect();
        let lib = LoadLibraryW(dll_name.as_ptr());
        if lib.is_null() {
            eprintln!("Failed to load d3dcompiler_47.dll");
            process::exit(3);
        }
        let proc_name = CString::new("D3DCompileFromFile").unwrap();
        let raw = GetProcAddress(lib, proc_name.as_ptr());
        if raw.is_null() {
            eprintln!("Failed to locate D3DCompileFromFile");
            process::exit(4);
        }
        let compile: D3DCompileFromFileFn = std::mem::transmute(raw);

        let file_w: Vec<u16> = input.as_os_str().encode_wide().chain(Some(0)).collect();
        let entry_c = CString::new(entry).unwrap();
        let target_c = CString::new(target).unwrap();

        let mut code: *mut ID3DBlob = ptr::null_mut();
        let mut errors: *mut ID3DBlob = ptr::null_mut();
        let hr = compile(
            file_w.as_ptr(),
            ptr::null(),
            D3D_COMPILE_STANDARD_FILE_INCLUDE,
            entry_c.as_ptr(),
            target_c.as_ptr(),
            flags,
            0,
            &mut code,
            &mut errors,
        );

        if !errors.is_null() {
            let ptr = ((*(*errors).vtbl).get_buffer_pointer)(errors);
            let len = ((*(*errors).vtbl).get_buffer_size)(errors);
            let msg = std::slice::from_raw_parts(ptr, len);
            eprintln!("{}", String::from_utf8_lossy(msg));
            ((*(*errors).vtbl).release)(errors);
        }

        if hr < 0 || code.is_null() {
            eprintln!("D3DCompileFromFile failed with HRESULT 0x{:08X}", hr as u32);
            process::exit(1);
        }

        let ptr = ((*(*code).vtbl).get_buffer_pointer)(code);
        let len = ((*(*code).vtbl).get_buffer_size)(code);
        let bytes = std::slice::from_raw_parts(ptr, len);
        if let Err(e) = fs::write(&output, bytes) {
            eprintln!("Failed to write {}: {e}", output.display());
            ((*(*code).vtbl).release)(code);
            process::exit(1);
        }
        ((*(*code).vtbl).release)(code);
    }
}
