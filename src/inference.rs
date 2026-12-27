use std::{
    fs::File,
    io::{Read, Write},
    os::windows::{io::FromRawHandle, process::CommandExt},
    path::Path,
    process::{Command, Stdio},
    time::{Duration, Instant},
};
use windows::Win32::System::Com::CoCreateGuid;
type Answer = Result<String, &'static str>;
const FAILED: &str = "The local model could not complete this request.";
pub fn complete(
    dir: &Path,
    prompt: String,
    grammar: Option<String>,
    live: bool,
    cancelled: impl Fn() -> bool,
) -> Answer {
    // Pipe the prompt to the expected child only. No text on disk, in process
    // arguments, in application diagnostics or in a listening HTTP service.
    let (pipe, name) = prompt_pipe().map_err(|_| FAILED)?;
    let mut streams = vec![(pipe, prompt)];
    let mut command = Command::new(dir.join("llama-completion.exe"));
    command
        .current_dir(dir)
        .creation_flags(0x08000000)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .args([
            "--offline",
            "-m",
            "Qwen3-4B-Q4_K_M.gguf",
            "--no-conversation",
            "--no-display-prompt",
            "--no-escape",
            "--color",
            "off",
            "--no-warmup",
            "--temp",
            "0",
            "-c",
            if live { "1024" } else { "4096" },
            "-n",
            if live { "1" } else { "768" },
            "-t",
            "6",
            "-f",
            &name,
        ]);
    if let Some(rule) = grammar {
        let (pipe, name) = prompt_pipe().map_err(|_| FAILED)?;
        command.args(["--grammar-file", &name]);
        streams.push((pipe, rule));
    }
    for (key, _) in std::env::vars_os() {
        if key
            .to_string_lossy()
            .to_ascii_uppercase()
            .starts_with("LLAMA_")
        {
            command.env_remove(key);
        }
    }
    if cancelled() {
        return Err(FAILED);
    }
    if live {
        // Do not inherit model overrides or logging flags from a host editor.
        command.env_clear();
        for key in [
            "SystemRoot",
            "WINDIR",
            "TEMP",
            "TMP",
            "LOCALAPPDATA",
            "USERPROFILE",
        ] {
            if let Some(value) = std::env::var_os(key) {
                command.env(key, value);
            }
        }
    }
    let mut child = command.spawn().map_err(|_| FAILED)?;
    let started = Instant::now();
    let send = (|| {
        for (mut pipe, data) in streams {
            let mut pid = 0;
            loop {
                use std::os::windows::io::AsRawHandle;
                if unsafe { GetNamedPipeClientProcessId(pipe.as_raw_handle(), &mut pid) } != 0
                    && pid != 0
                {
                    break;
                }
                if cancelled()
                    || started.elapsed() > Duration::from_secs(15)
                    || child.try_wait().map_err(|_| FAILED)?.is_some()
                {
                    return Err(FAILED);
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            if pid != child.id() {
                return Err(FAILED);
            }
            pipe.write_all(data.as_bytes()).map_err(|_| FAILED)?;
        }
        Ok::<(), &str>(())
    })();
    if send.is_err() {
        let _ = child.kill();
        let _ = child.wait();
        return Err(FAILED);
    }
    let stdout = child.stdout.take().unwrap();
    let output = std::thread::spawn(move || {
        let mut text = String::new();
        stdout.take(65536).read_to_string(&mut text).map(|_| text)
    });
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => break,
            Ok(None)
                if !cancelled()
                    && started.elapsed() < Duration::from_secs(if live { 15 } else { 180 }) =>
            {
                std::thread::sleep(Duration::from_millis(40))
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = output.join();
                return Err(FAILED);
            }
        }
    }
    let text = output.join().map_err(|_| FAILED)?.map_err(|_| FAILED)?;
    Ok(text
        .trim()
        .strip_suffix("[end of text]")
        .unwrap_or(text.trim())
        .trim()
        .to_owned())
}
type Handle = *mut std::ffi::c_void;
#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateNamedPipeW(
        name: *const u16,
        mode: u32,
        flags: u32,
        instances: u32,
        out: u32,
        input: u32,
        timeout: u32,
        security: Handle,
    ) -> Handle;
    fn GetNamedPipeClientProcessId(pipe: Handle, pid: *mut u32) -> i32;
}
fn prompt_pipe() -> Result<(File, String), ()> {
    let id = unsafe { CoCreateGuid() }.map_err(|_| ())?;
    let name = format!(r"\\.\pipe\Araglyph-{id:?}");
    let wide: Vec<_> = name.encode_utf16().chain(Some(0)).collect();
    // Outbound, first instance, reject remote clients. The prompt fits in one write.
    let handle = unsafe {
        CreateNamedPipeW(
            wide.as_ptr(),
            2 | 0x80000,
            8,
            1,
            16384,
            0,
            5000,
            std::ptr::null_mut(),
        )
    };
    if handle as isize == -1 {
        return Err(());
    }
    Ok((unsafe { File::from_raw_handle(handle) }, name))
}
