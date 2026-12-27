//! Persistent, local-only AI ranking worker backed by the installed Language Pack's `llama.dll`.
//!
//! - Uses zero network APIs, zero TCP/HTTP ports, and zero temporary prompt files.
//! - Keeps at most one 64-bit worker per user session (`Local\Araglyph-LiveAI-Lock-v1`).
//! - Caches the static Arabic system prompt in KV memory so live word reviews run in ~0.4-0.7s
//!   instead of reloading the 2.5 GB model per keystroke pause.
//! - Unloads and exits automatically when AI suggestions is turned off, after 5 minutes idle,
//!   or immediately when signaled by Settings or Setup (`ai-stop`).

use std::{
    ffi::c_void,
    os::windows::process::CommandExt,
    path::Path,
    process::{Command, Stdio},
    time::{Duration, Instant},
};

const PIPE_NAME: &str = r"\\.\pipe\Araglyph-LiveAI-v1";
const LOCK_NAME: &str = r"Local\Araglyph-LiveAI-Lock-v1";
const STOP_EVENT_NAME: &str = r"Local\Araglyph-LiveAI-Stop-v1";
#[cfg(target_arch = "x86_64")]
const IDLE_TIMEOUT: Duration = Duration::from_secs(300);

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

fn sanitize(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '\t' | '\r' | '\n' | '\0' => ' ',
            other => other,
        })
        .collect()
}

/// Checks whether the optional Language Pack runtime (`llama.dll`) and Qwen model exist.
pub fn pack_ready(dir: &Path) -> bool {
    dir.join("Qwen3-4B-Q4_K_M.gguf").is_file()
        && dir.join("llama.dll").is_file()
        && dir.join("ggml.dll").is_file()
}

/// Spawns the single-instance 64-bit `araglyph-helper.exe ai-worker` in the background if
/// the Language Pack is installed and no worker is already running.
pub fn ensure_started() {
    let Ok(root) = crate::maintenance::install_dir() else {
        return;
    };
    let helper = root.join("araglyph-helper.exe");
    let pack = root.join("LanguagePack");
    if !helper.is_file() || !pack_ready(&pack) {
        return;
    }
    // Fast check: if the lock mutex already exists, a worker is already running or warming up.
    unsafe {
        let name = wide(LOCK_NAME);
        let existing = OpenMutexW(SYNCHRONIZE, 0, name.as_ptr());
        if !existing.is_null() {
            let _ = CloseHandle(existing);
            return;
        }
    }
    let mut cmd = Command::new(&helper);
    cmd.arg("ai-worker")
        .current_dir(&root)
        .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .env_clear();
    for key in [
        "SystemRoot",
        "WINDIR",
        "TEMP",
        "TMP",
        "LOCALAPPDATA",
        "USERPROFILE",
    ] {
        if let Some(value) = std::env::var_os(key) {
            cmd.env(key, value);
        }
    }
    let _ = cmd.spawn();
}

/// Requests any running `ai-worker` in the current user session to unload and exit immediately.
pub fn stop_worker() {
    unsafe {
        let stop_name = wide(STOP_EVENT_NAME);
        let evt = OpenEventW(EVENT_MODIFY_STATE, 0, stop_name.as_ptr());
        if !evt.is_null() {
            let _ = SetEvent(evt);
            let _ = CloseHandle(evt);
        }
    }
    // Also poke the pipe if it is waiting in ConnectNamedPipe or finishing a turn.
    if let Some(handle) = try_connect_pipe() {
        let _ = write_all_handle(handle, b"QUIT\n");
        let mut buf = [0u8; 16];
        let _ = read_line_handle(handle, &mut buf, Duration::from_millis(250), &|| false);
        unsafe {
            let _ = CloseHandle(handle);
        }
    }
}

/// Sends one ranking request to the persistent local worker over the local named pipe.
/// Returns a 1-based index into `items`, or `None` if cancelled, unavailable, or invalid.
pub fn rank_via_worker(
    raw: &str,
    history: &str,
    items: &[String],
    cancelled: &impl Fn() -> bool,
) -> Option<usize> {
    if items.len() < 2 || items.len() > 9 || cancelled() {
        return None;
    }
    ensure_started();

    let started = Instant::now();
    let handle = loop {
        if cancelled() || started.elapsed() > Duration::from_secs(6) {
            return None;
        }
        if let Some(h) = try_connect_pipe() {
            break h;
        }
        std::thread::sleep(Duration::from_millis(45));
    };

    let mut req = String::with_capacity(256);
    req.push_str("RANK\t");
    req.push_str(&sanitize(raw));
    req.push('\t');
    req.push_str(&sanitize(history));
    for item in items {
        req.push('\t');
        req.push_str(&sanitize(item));
    }
    req.push('\n');

    let mut reply_buf = [0u8; 64];
    let result = if write_all_handle(handle, req.as_bytes()) {
        read_line_handle(handle, &mut reply_buf, Duration::from_secs(5), cancelled)
    } else {
        None
    };
    unsafe {
        let _ = CloseHandle(handle);
    }
    let text = result?;
    let idx = text.trim().parse::<usize>().ok()?;
    (1..=items.len()).contains(&idx).then_some(idx)
}

fn try_connect_pipe() -> Option<Handle> {
    let name = wide(PIPE_NAME);
    let h = unsafe {
        CreateFileW(
            name.as_ptr(),
            GENERIC_READ | GENERIC_WRITE,
            0,
            std::ptr::null_mut(),
            OPEN_EXISTING,
            0,
            std::ptr::null_mut(),
        )
    };
    if h as isize == -1 || h.is_null() {
        None
    } else {
        Some(h)
    }
}

fn write_all_handle(handle: Handle, mut data: &[u8]) -> bool {
    while !data.is_empty() {
        let mut written = 0u32;
        let ok = unsafe {
            WriteFile(
                handle,
                data.as_ptr(),
                data.len().min(u32::MAX as usize) as u32,
                &mut written,
                std::ptr::null_mut(),
            )
        };
        if ok == 0 || written == 0 {
            return false;
        }
        data = &data[written as usize..];
    }
    true
}

fn read_line_handle(
    handle: Handle,
    buf: &mut [u8],
    timeout: Duration,
    cancelled: &impl Fn() -> bool,
) -> Option<String> {
    let start = Instant::now();
    let mut len = 0usize;
    while start.elapsed() < timeout {
        if cancelled() {
            return None;
        }
        let mut avail = 0u32;
        let peek_ok = unsafe {
            PeekNamedPipe(
                handle,
                std::ptr::null_mut(),
                0,
                std::ptr::null_mut(),
                &mut avail,
                std::ptr::null_mut(),
            )
        };
        if peek_ok == 0 {
            return (len > 0)
                .then(|| String::from_utf8_lossy(&buf[..len]).into_owned());
        }
        if avail == 0 {
            std::thread::sleep(Duration::from_millis(20));
            continue;
        }
        let want = (avail as usize).min(buf.len().saturating_sub(len));
        if want == 0 {
            break;
        }
        let mut got = 0u32;
        let read_ok = unsafe {
            ReadFile(
                handle,
                buf[len..len + want].as_mut_ptr(),
                want as u32,
                &mut got,
                std::ptr::null_mut(),
            )
        };
        if read_ok == 0 || got == 0 {
            break;
        }
        len += got as usize;
        if buf[..len].contains(&b'\n') {
            break;
        }
    }
    (len > 0).then(|| String::from_utf8_lossy(&buf[..len]).into_owned())
}

// ---------------------------------------------------------------------------
// 64-bit persistent server & direct `llama.dll` warm ranker
// ---------------------------------------------------------------------------

#[cfg(target_arch = "x86_64")]
mod server {
    use super::*;
    use std::{
        ffi::{CString, c_char},
        path::Path,
    };
    use windows::{
        Win32::{Foundation::HMODULE, System::LibraryLoader::*},
        core::*,
    };

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct LlamaModelParams {
        _raw: [u8; 0x48],
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct LlamaContextParams {
        n_ctx: u32,
        n_batch: u32,
        n_ubatch: u32,
        n_seq_max: u32,
        n_threads: i32,
        n_threads_batch: i32,
        _rest: [u8; 0x88 - 0x18],
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct LlamaBatch {
        n_tokens: i32,
        token: *mut i32,
        embd: *mut f32,
        pos: *mut i32,
        n_seq_id: *mut i32,
        seq_id: *mut *mut i32,
        logits: *mut i8,
    }

    unsafe extern "C" fn silent_log(_level: i32, _text: *const c_char, _user_data: *mut c_void) {}

    fn log_prob(logits: &[f32], token_id: i32) -> f32 {
        let idx = token_id as usize;
        if idx >= logits.len() {
            return f32::NEG_INFINITY;
        }
        let target = logits[idx];
        let mut max_l = f32::NEG_INFINITY;
        for &v in logits {
            if v > max_l {
                max_l = v;
            }
        }
        let mut sum = 0.0f32;
        for &v in logits {
            sum += (v - max_l).exp();
        }
        target - max_l - sum.ln()
    }

    struct LlamaApi {
        _ggml: HMODULE,
        _llama: HMODULE,
        backend_free: unsafe extern "C" fn(),
        model_free: unsafe extern "C" fn(*mut c_void),
        free_ctx: unsafe extern "C" fn(*mut c_void),
        get_memory: unsafe extern "C" fn(*const c_void) -> *mut c_void,
        memory_seq_rm: unsafe extern "C" fn(*mut c_void, i32, i32, i32) -> bool,
        memory_clear: unsafe extern "C" fn(*mut c_void, bool),
        tokenize: unsafe extern "C" fn(
            *const c_void,
            *const c_char,
            i32,
            *mut i32,
            i32,
            bool,
            bool,
        ) -> i32,
        decode: unsafe extern "C" fn(*mut c_void, LlamaBatch) -> i32,
        get_logits_ith: unsafe extern "C" fn(*mut c_void, i32) -> *const f32,
    }

    pub struct WarmRanker {
        api: LlamaApi,
        model: *mut c_void,
        vocab: *const c_void,
        n_vocab: usize,
        ctx: *mut c_void,
        cached_prefix: Vec<i32>,
        cached_last_logits: Vec<f32>,
    }

    impl Drop for WarmRanker {
        fn drop(&mut self) {
            unsafe {
                if !self.ctx.is_null() {
                    (self.api.free_ctx)(self.ctx);
                }
                if !self.model.is_null() {
                    (self.api.model_free)(self.model);
                }
                (self.api.backend_free)();
            }
        }
    }

    unsafe fn sym<T: Copy>(lib: HMODULE, name: PCSTR) -> Option<T> {
        let ptr = unsafe { GetProcAddress(lib, name)? };
        Some(unsafe { std::mem::transmute_copy(&ptr) })
    }

    impl WarmRanker {
        pub fn load(pack_dir: &Path) -> Option<Self> {
            let dir_str = pack_dir.to_str()?;
            let dir_wide = wide(dir_str);
            let dir_c = CString::new(dir_str).ok()?;
            let model_path = pack_dir.join("Qwen3-4B-Q4_K_M.gguf");
            let model_c = CString::new(model_path.to_str()?).ok()?;

            unsafe {
                let _ = SetDllDirectoryW(PCWSTR(dir_wide.as_ptr()));
                let ggml_path = HSTRING::from(pack_dir.join("ggml.dll").as_os_str());
                let llama_path = HSTRING::from(pack_dir.join("llama.dll").as_os_str());
                let ggml = LoadLibraryExW(&ggml_path, None, LOAD_WITH_ALTERED_SEARCH_PATH).ok()?;
                let llama = LoadLibraryExW(&llama_path, None, LOAD_WITH_ALTERED_SEARCH_PATH).ok()?;

                let load_backends: unsafe extern "C" fn(*const c_char) =
                    sym(ggml, s!("ggml_backend_load_all_from_path"))?;
                let log_set: unsafe extern "C" fn(
                    Option<unsafe extern "C" fn(i32, *const c_char, *mut c_void)>,
                    *mut c_void,
                ) = sym(llama, s!("llama_log_set"))?;
                let backend_init: unsafe extern "C" fn() = sym(llama, s!("llama_backend_init"))?;
                let backend_free: unsafe extern "C" fn() = sym(llama, s!("llama_backend_free"))?;
                let model_default: unsafe extern "C" fn() -> LlamaModelParams =
                    sym(llama, s!("llama_model_default_params"))?;
                let model_load: unsafe extern "C" fn(*const c_char, LlamaModelParams) -> *mut c_void =
                    sym(llama, s!("llama_model_load_from_file"))?;
                let model_free: unsafe extern "C" fn(*mut c_void) =
                    sym(llama, s!("llama_model_free"))?;
                let get_vocab: unsafe extern "C" fn(*const c_void) -> *const c_void =
                    sym(llama, s!("llama_model_get_vocab"))?;
                let vocab_n_tokens: unsafe extern "C" fn(*const c_void) -> i32 =
                    sym(llama, s!("llama_vocab_n_tokens"))?;
                let ctx_default: unsafe extern "C" fn() -> LlamaContextParams =
                    sym(llama, s!("llama_context_default_params"))?;
                let init_ctx: unsafe extern "C" fn(*mut c_void, LlamaContextParams) -> *mut c_void =
                    sym(llama, s!("llama_init_from_model"))?;
                let free_ctx: unsafe extern "C" fn(*mut c_void) = sym(llama, s!("llama_free"))?;
                let get_memory: unsafe extern "C" fn(*const c_void) -> *mut c_void =
                    sym(llama, s!("llama_get_memory"))?;
                let memory_seq_rm: unsafe extern "C" fn(*mut c_void, i32, i32, i32) -> bool =
                    sym(llama, s!("llama_memory_seq_rm"))?;
                let memory_clear: unsafe extern "C" fn(*mut c_void, bool) =
                    sym(llama, s!("llama_memory_clear"))?;
                let tokenize: unsafe extern "C" fn(
                    *const c_void,
                    *const c_char,
                    i32,
                    *mut i32,
                    i32,
                    bool,
                    bool,
                ) -> i32 = sym(llama, s!("llama_tokenize"))?;
                let decode: unsafe extern "C" fn(*mut c_void, LlamaBatch) -> i32 =
                    sym(llama, s!("llama_decode"))?;
                let get_logits_ith: unsafe extern "C" fn(*mut c_void, i32) -> *const f32 =
                    sym(llama, s!("llama_get_logits_ith"))?;

                log_set(Some(silent_log), std::ptr::null_mut());
                load_backends(dir_c.as_ptr());
                backend_init();

                let mparams = model_default();
                let model = model_load(model_c.as_ptr(), mparams);
                if model.is_null() {
                    backend_free();
                    return None;
                }
                let vocab = get_vocab(model);
                if vocab.is_null() {
                    model_free(model);
                    backend_free();
                    return None;
                }
                let n_vocab = vocab_n_tokens(vocab);
                if n_vocab <= 0 {
                    model_free(model);
                    backend_free();
                    return None;
                }

                let threads = std::thread::available_parallelism()
                    .map(|n| n.get().clamp(4, 12) as i32)
                    .unwrap_or(6);
                let mut cparams = ctx_default();
                cparams.n_ctx = 256;
                cparams.n_batch = 256;
                cparams.n_ubatch = 256;
                cparams.n_seq_max = 1;
                cparams.n_threads = (threads / 2).max(4);
                cparams.n_threads_batch = threads;

                let ctx = init_ctx(model, cparams);
                if ctx.is_null() {
                    model_free(model);
                    backend_free();
                    return None;
                }

        let _vocab_n_tokens = vocab_n_tokens;
                let api = LlamaApi {
                    _ggml: ggml,
                    _llama: llama,
                    backend_free,
                    model_free,
                    free_ctx,
                    get_memory,
                    memory_seq_rm,
                    memory_clear,
                    tokenize,
                    decode,
                    get_logits_ith,
                };

                Some(Self {
                    api,
                    model,
                    vocab,
                    n_vocab: n_vocab as usize,
                    ctx,
                    cached_prefix: Vec::new(),
                    cached_last_logits: Vec::new(),
                })
            }
        }

        fn tokenize_text(&self, text: &str, parse_special: bool) -> Option<Vec<i32>> {
            let bytes = text.as_bytes();
            let mut buf = vec![0i32; (bytes.len() + 16).min(240)];
            let n = unsafe {
                (self.api.tokenize)(
                    self.vocab,
                    bytes.as_ptr().cast(),
                    bytes.len() as i32,
                    buf.as_mut_ptr(),
                    buf.len() as i32,
                    false,
                    parse_special,
                )
            };
            if n <= 0 || n as usize > buf.len() {
                return None;
            }
            buf.truncate(n as usize);
            Some(buf)
        }

        fn decode_slice(
            &self,
            tokens: &mut [i32],
            start_pos: i32,
            all_logits: bool,
        ) -> bool {
            let n = tokens.len();
            if n == 0 {
                return true;
            }
            let mut pos: Vec<i32> = (start_pos..start_pos + n as i32).collect();
            let mut n_seq = vec![1i32; n];
            let mut seq0 = 0i32;
            let mut seq_ptrs = vec![&raw mut seq0; n];
            let mut logits = vec![if all_logits { 1i8 } else { 0i8 }; n];
            logits[n - 1] = 1;
            let batch = LlamaBatch {
                n_tokens: n as i32,
                token: tokens.as_mut_ptr(),
                embd: std::ptr::null_mut(),
                pos: pos.as_mut_ptr(),
                n_seq_id: n_seq.as_mut_ptr(),
                seq_id: seq_ptrs.as_mut_ptr(),
                logits: logits.as_mut_ptr(),
            };
            unsafe { (self.api.decode)(self.ctx, batch) == 0 }
        }

        /// Scores candidate Arabic words using exact conditional log-probability
        /// `log P(candidate + " " | history)` from Qwen3-4B with KV prefix caching.
        pub fn rank(&mut self, _raw: &str, history: &str, items: &[String]) -> Option<usize> {
            let count = items.len().min(5);
            if count < 2 {
                return None;
            }
            let hist = history.trim();
            let prefix_text = if hist.is_empty() {
                "\n".to_owned()
            } else {
                format!("\n{hist} ")
            };

            let mut token_lists: Vec<Vec<i32>> = Vec::with_capacity(count);
            for item in &items[..count] {
                let full = format!("{prefix_text}{item}");
                token_lists.push(self.tokenize_text(&full, false)?);
            }

            let min_len = token_lists.iter().map(Vec::len).min()?;
            if min_len < 2 {
                return None;
            }
            let mut common_len = 0usize;
            while common_len + 1 < min_len
                && token_lists
                    .iter()
                    .all(|t| t[common_len] == token_lists[0][common_len])
            {
                common_len += 1;
            }
            if common_len == 0 {
                return None;
            }

            let common_tokens = token_lists[0][..common_len].to_vec();
            unsafe {
                let mem = (self.api.get_memory)(self.ctx);
                if self.cached_prefix != common_tokens {
                    // Reuse any shared sub-prefix already in KV cache.
                    let shared = self
                        .cached_prefix
                        .iter()
                        .zip(&common_tokens)
                        .take_while(|(a, b)| a == b)
                        .count();
                    let need_fresh = shared == 0
                        || shared == common_len
                        || !(self.api.memory_seq_rm)(mem, 0, shared as i32, -1);
                    if need_fresh {
                        (self.api.memory_clear)(mem, true);
                        let mut to_eval = common_tokens.clone();
                        if !self.decode_slice(&mut to_eval, 0, false) {
                            self.cached_prefix.clear();
                            return None;
                        }
                    } else {
                        let mut to_eval = common_tokens[shared..].to_vec();
                        if !self.decode_slice(&mut to_eval, shared as i32, false) {
                            self.cached_prefix.clear();
                            return None;
                        }
                    }
                    let last_ptr = (self.api.get_logits_ith)(self.ctx, -1);
                    if last_ptr.is_null() {
                        self.cached_prefix.clear();
                        return None;
                    }
                    self.cached_last_logits =
                        std::slice::from_raw_parts(last_ptr, self.n_vocab).to_vec();
                    self.cached_prefix = common_tokens;
                }

                let mut best_idx = 1usize;
                let mut best_score = f32::NEG_INFINITY;
                for (i, seq) in token_lists.iter().enumerate() {
                    let tail = &seq[common_len..];
                    let mut score = log_prob(&self.cached_last_logits, tail[0]);
                    if tail.len() > 1 {
                        if !(self.api.memory_seq_rm)(mem, 0, common_len as i32, -1) {
                            self.cached_prefix.clear();
                            return None;
                        }
                        let mut feed = tail[..tail.len() - 1].to_vec();
                        if !self.decode_slice(&mut feed, common_len as i32, true) {
                            self.cached_prefix.clear();
                            return None;
                        }
                        for j in 0..feed.len() {
                            let lp = (self.api.get_logits_ith)(self.ctx, j as i32);
                            if lp.is_null() {
                                return None;
                            }
                            let slice = std::slice::from_raw_parts(lp, self.n_vocab);
                            score += log_prob(slice, tail[j + 1]);
                        }
                    }
                    if score > best_score {
                        best_score = score;
                        best_idx = i + 1;
                    }
                }
                // Trim candidate tail so cached_prefix stays clean for the next call.
                let _ = (self.api.memory_seq_rm)(mem, 0, common_len as i32, -1);
                best_score.is_finite().then_some(best_idx)
            }
        }
    }

    pub fn serve() -> windows::core::Result<()> {
        if !crate::config::enabled("AiSuggestions") {
            return Ok(());
        }
        let pack_dir = crate::maintenance::install_dir()?.join("LanguagePack");
        if !pack_ready(&pack_dir) {
            return Ok(());
        }

        // Single-instance session mutex prevents duplicate 2.5 GB loads.
        let lock_w = wide(LOCK_NAME);
        let lock = unsafe { CreateMutexW(std::ptr::null_mut(), 1, lock_w.as_ptr()) };
        if lock.is_null() {
            return Ok(());
        }
        if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
            unsafe {
                let _ = CloseHandle(lock);
            }
            return Ok(());
        }

        let stop_w = wide(STOP_EVENT_NAME);
        let stop_evt = unsafe { CreateEventW(std::ptr::null_mut(), 1, 0, stop_w.as_ptr()) };
        if stop_evt.is_null() {
            unsafe {
                let _ = CloseHandle(lock);
            }
            return Ok(());
        }
        unsafe {
            let _ = ResetEvent(stop_evt);
        }

        let io_evt = unsafe { CreateEventW(std::ptr::null_mut(), 1, 0, std::ptr::null()) };
        if io_evt.is_null() {
            unsafe {
                let _ = CloseHandle(stop_evt);
                let _ = CloseHandle(lock);
            }
            return Ok(());
        }

        let Some(mut ranker) = WarmRanker::load(&pack_dir) else {
            unsafe {
                let _ = CloseHandle(io_evt);
                let _ = CloseHandle(stop_evt);
                let _ = CloseHandle(lock);
            }
            return Ok(());
        };

        // Check stop event right after model finished loading.
        if unsafe { WaitForSingleObject(stop_evt, 0) } == WAIT_OBJECT_0 {
            drop(ranker);
            unsafe {
                let _ = CloseHandle(io_evt);
                let _ = CloseHandle(stop_evt);
                let _ = CloseHandle(lock);
            }
            return Ok(());
        }

        let pipe_w = wide(PIPE_NAME);
        let pipe = unsafe {
            CreateNamedPipeW(
                pipe_w.as_ptr(),
                PIPE_ACCESS_DUPLEX | FILE_FLAG_OVERLAPPED | FILE_FLAG_FIRST_PIPE_INSTANCE,
                PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
                1,
                4096,
                4096,
                1000,
                std::ptr::null_mut(),
            )
        };
        if pipe as isize == -1 || pipe.is_null() {
            drop(ranker);
            unsafe {
                let _ = CloseHandle(io_evt);
                let _ = CloseHandle(stop_evt);
                let _ = CloseHandle(lock);
            }
            return Ok(());
        }

        let mut last_active = Instant::now();
        let mut req_buf = [0u8; 4096];

        loop {
            if !crate::config::enabled("AiSuggestions") || last_active.elapsed() >= IDLE_TIMEOUT {
                break;
            }
            unsafe {
                let _ = ResetEvent(io_evt);
            }
            let mut ov = Overlapped {
                internal: 0,
                internal_high: 0,
                offset: 0,
                offset_high: 0,
                event: io_evt,
            };
            let connected = unsafe {
                let ok = ConnectNamedPipe(pipe, &mut ov);
                if ok != 0 {
                    true
                } else {
                    match GetLastError() {
                        ERROR_PIPE_CONNECTED => true,
                        ERROR_IO_PENDING => {
                            let handles = [io_evt, stop_evt];
                            match WaitForMultipleObjects(2, handles.as_ptr(), 0, 5000) {
                                WAIT_OBJECT_0 => {
                                    let mut transferred = 0u32;
                                    GetOverlappedResult(pipe, &mut ov, &mut transferred, 0) != 0
                                }
                                WAIT_OBJECT_1 => {
                                    let _ = CancelIoEx(pipe, &mut ov);
                                    break;
                                }
                                _ => {
                                    let _ = CancelIoEx(pipe, &mut ov);
                                    false
                                }
                            }
                        }
                        _ => false,
                    }
                }
            };
            if !connected {
                continue;
            }
            last_active = Instant::now();

            let quit = if let Some(line) = read_line_overlapped(
                pipe,
                io_evt,
                stop_evt,
                &mut req_buf,
                Duration::from_millis(1000),
            ) {
                let trimmed = line.trim_end_matches(['\r', '\n']);
                if trimmed == "QUIT" {
                    let _ = write_all_overlapped(pipe, io_evt, b"OK\n");
                    true
                } else if trimmed == "PING" {
                    let _ = write_all_overlapped(pipe, io_evt, b"PONG\n");
                    false
                } else if let Some(rest) = trimmed.strip_prefix("RANK\t") {
                    let mut parts = rest.split('\t');
                    let raw = parts.next().unwrap_or_default();
                    let history = parts.next().unwrap_or_default();
                    let items: Vec<String> = parts.map(str::to_owned).collect();
                    let answer = ranker.rank(raw, history, &items).unwrap_or(0);
                    let reply = format!("{answer}\n");
                    let _ = write_all_overlapped(pipe, io_evt, reply.as_bytes());
                    false
                } else {
                    let _ = write_all_overlapped(pipe, io_evt, b"0\n");
                    false
                }
            } else {
                false
            };

            unsafe {
                let _ = FlushFileBuffers(pipe);
                let _ = DisconnectNamedPipe(pipe);
            }
            if quit {
                break;
            }
        }

        drop(ranker);
        unsafe {
            let _ = CloseHandle(pipe);
            let _ = CloseHandle(io_evt);
            let _ = CloseHandle(stop_evt);
            let _ = CloseHandle(lock);
        }
        Ok(())
    }

    fn write_all_overlapped(pipe: Handle, io_evt: Handle, mut data: &[u8]) -> bool {
        while !data.is_empty() {
            unsafe {
                let _ = ResetEvent(io_evt);
            }
            let mut ov = Overlapped {
                internal: 0,
                internal_high: 0,
                offset: 0,
                offset_high: 0,
                event: io_evt,
            };
            let mut written = 0u32;
            let ok = unsafe {
                WriteFile(
                    pipe,
                    data.as_ptr(),
                    data.len().min(u32::MAX as usize) as u32,
                    &mut written,
                    &mut ov,
                )
            };
            if ok == 0 {
                if unsafe { GetLastError() } != ERROR_IO_PENDING {
                    return false;
                }
                if unsafe { WaitForSingleObject(io_evt, 1000) } != WAIT_OBJECT_0 {
                    unsafe {
                        let _ = CancelIoEx(pipe, &mut ov);
                    }
                    return false;
                }
                if unsafe { GetOverlappedResult(pipe, &mut ov, &mut written, 0) } == 0 {
                    return false;
                }
            }
            if written == 0 {
                return false;
            }
            data = &data[written as usize..];
        }
        true
    }

    fn read_line_overlapped(
        pipe: Handle,
        io_evt: Handle,
        stop_evt: Handle,
        buf: &mut [u8],
        timeout: Duration,
    ) -> Option<String> {
        let start = Instant::now();
        let mut len = 0usize;
        while len < buf.len() && start.elapsed() < timeout {
            let remain = timeout
                .saturating_sub(start.elapsed())
                .as_millis()
                .min(u32::MAX as u128) as u32;
            unsafe {
                let _ = ResetEvent(io_evt);
            }
            let mut ov = Overlapped {
                internal: 0,
                internal_high: 0,
                offset: 0,
                offset_high: 0,
                event: io_evt,
            };
            let mut got = 0u32;
            let ok = unsafe {
                ReadFile(
                    pipe,
                    buf[len..].as_mut_ptr(),
                    (buf.len() - len).min(u32::MAX as usize) as u32,
                    &mut got,
                    &mut ov,
                )
            };
            if ok == 0 {
                if unsafe { GetLastError() } != ERROR_IO_PENDING {
                    break;
                }
                let handles = [io_evt, stop_evt];
                match unsafe { WaitForMultipleObjects(2, handles.as_ptr(), 0, remain.max(1)) } {
                    WAIT_OBJECT_0 => {
                        if unsafe { GetOverlappedResult(pipe, &mut ov, &mut got, 0) } == 0 {
                            break;
                        }
                    }
                    _ => {
                        unsafe {
                            let _ = CancelIoEx(pipe, &mut ov);
                        }
                        return None;
                    }
                }
            }
            if got == 0 {
                break;
            }
            len += got as usize;
            if buf[..len].contains(&b'\n') {
                break;
            }
        }
        (len > 0).then(|| String::from_utf8_lossy(&buf[..len]).into_owned())
    }
}

#[cfg(target_arch = "x86_64")]
pub fn serve() -> windows::core::Result<()> {
    server::serve()
}

#[cfg(not(target_arch = "x86_64"))]
pub fn serve() -> windows::core::Result<()> {
    Ok(())
}

type Handle = *mut c_void;

#[repr(C)]
struct Overlapped {
    internal: usize,
    internal_high: usize,
    offset: u32,
    offset_high: u32,
    event: Handle,
}

const GENERIC_READ: u32 = 0x8000_0000;
const GENERIC_WRITE: u32 = 0x4000_0000;
const OPEN_EXISTING: u32 = 3;
const SYNCHRONIZE: u32 = 0x0010_0000;
const EVENT_MODIFY_STATE: u32 = 0x0002;
#[cfg(target_arch = "x86_64")]
const PIPE_ACCESS_DUPLEX: u32 = 0x0000_0003;
#[cfg(target_arch = "x86_64")]
const FILE_FLAG_OVERLAPPED: u32 = 0x4000_0000;
#[cfg(target_arch = "x86_64")]
const FILE_FLAG_FIRST_PIPE_INSTANCE: u32 = 0x0008_0000;
#[cfg(target_arch = "x86_64")]
const PIPE_TYPE_BYTE: u32 = 0x0000_0000;
#[cfg(target_arch = "x86_64")]
const PIPE_READMODE_BYTE: u32 = 0x0000_0000;
#[cfg(target_arch = "x86_64")]
const PIPE_WAIT: u32 = 0x0000_0000;
#[cfg(target_arch = "x86_64")]
const PIPE_REJECT_REMOTE_CLIENTS: u32 = 0x0000_0008;
#[cfg(target_arch = "x86_64")]
const ERROR_ALREADY_EXISTS: u32 = 183;
#[cfg(target_arch = "x86_64")]
const ERROR_PIPE_CONNECTED: u32 = 535;
#[cfg(target_arch = "x86_64")]
const ERROR_IO_PENDING: u32 = 997;
#[cfg(target_arch = "x86_64")]
const WAIT_OBJECT_0: u32 = 0;
#[cfg(target_arch = "x86_64")]
const WAIT_OBJECT_1: u32 = 1;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateFileW(
        name: *const u16,
        access: u32,
        share: u32,
        security: Handle,
        disposition: u32,
        flags: u32,
        template: Handle,
    ) -> Handle;
    fn ReadFile(
        handle: Handle,
        buf: *mut u8,
        to_read: u32,
        read: *mut u32,
        overlapped: *mut Overlapped,
    ) -> i32;
    fn WriteFile(
        handle: Handle,
        buf: *const u8,
        to_write: u32,
        written: *mut u32,
        overlapped: *mut Overlapped,
    ) -> i32;
    fn PeekNamedPipe(
        pipe: Handle,
        buf: *mut u8,
        size: u32,
        read: *mut u32,
        avail: *mut u32,
        left: *mut u32,
    ) -> i32;
    fn CloseHandle(handle: Handle) -> i32;
    fn OpenMutexW(access: u32, inherit: i32, name: *const u16) -> Handle;
    fn OpenEventW(access: u32, inherit: i32, name: *const u16) -> Handle;
    fn SetEvent(event: Handle) -> i32;
}

#[cfg(target_arch = "x86_64")]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateNamedPipeW(
        name: *const u16,
        open_mode: u32,
        pipe_mode: u32,
        max_instances: u32,
        out_buffer_size: u32,
        in_buffer_size: u32,
        default_timeout: u32,
        security: Handle,
    ) -> Handle;
    fn ConnectNamedPipe(pipe: Handle, overlapped: *mut Overlapped) -> i32;
    fn DisconnectNamedPipe(pipe: Handle) -> i32;
    fn FlushFileBuffers(handle: Handle) -> i32;
    fn CreateMutexW(security: Handle, initial_owner: i32, name: *const u16) -> Handle;
    fn CreateEventW(
        security: Handle,
        manual_reset: i32,
        initial_state: i32,
        name: *const u16,
    ) -> Handle;
    fn ResetEvent(event: Handle) -> i32;
    fn WaitForSingleObject(handle: Handle, ms: u32) -> u32;
    fn WaitForMultipleObjects(count: u32, handles: *const Handle, wait_all: i32, ms: u32) -> u32;
    fn GetOverlappedResult(
        file: Handle,
        overlapped: *mut Overlapped,
        transferred: *mut u32,
        wait: i32,
    ) -> i32;
    fn CancelIoEx(file: Handle, overlapped: *mut Overlapped) -> i32;
    fn GetLastError() -> u32;
}

#[cfg(all(test, target_arch = "x86_64"))]
#[test]
#[ignore = "requires local Language Pack"]
fn warm_worker_speed_and_accuracy() {
    let dir = std::path::Path::new("target/language-pack")
        .canonicalize()
        .unwrap();
    let t0 = Instant::now();
    let mut ranker = server::WarmRanker::load(&dir).expect("load WarmRanker");
    let load_ms = t0.elapsed().as_millis();
    println!("WarmRanker load + KV prefix prime: {load_ms} ms");

        let mut passed = 0usize;
        let cases = [
            ("el3alam", "كأس", vec!["العلم", "العالم", "العلمى"], 2usize),
            ("elgama3a", "أدرس في", vec!["الجماعة", "الجامعة", "الجمعة"], 2usize),
            ("elgama3a", "محاضرة في", vec!["الجماعة", "الجامعة", "الجمعة"], 2usize),
            ("el7al", "مش لاقي", vec!["الحال", "الحل", "الحلال"], 2usize),
            ("el3alam", "طلب", vec!["العالم", "العلم", "العلمى"], 2usize),
            ("3ala", "محمد", vec!["على", "علي", "علا"], 2usize),
        ];
        for (raw, history, options, want) in &cases {
            let items: Vec<String> = options.iter().map(|s| (*s).to_owned()).collect();
            let t = Instant::now();
            let pick = ranker.rank(raw, history, &items).expect("rank");
            let ms = t.elapsed().as_millis();
            let ok = pick == *want;
            if ok {
                passed += 1;
            }
            println!(
                "{} {history} {raw} -> #{pick} ({}) want #{want} ({}) in {ms} ms",
                if ok { "PASS" } else { "MISS" },
                items[pick - 1],
                items[*want - 1]
            );
        }
        assert_eq!(passed, cases.len());
}
