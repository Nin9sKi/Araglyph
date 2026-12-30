#![allow(non_snake_case)]
use crate::{popup::Popup, worker::Worker};
use std::{
    cell::{Cell, RefCell},
    ffi::c_void,
    mem::ManuallyDrop,
    rc::Rc,
    sync::atomic::{AtomicUsize, Ordering},
};
use windows::{
    Win32::{
        Foundation::*,
        System::{Com::*, Variant::*},
        UI::{Input::KeyboardAndMouse::*, TextServices::*},
    },
    core::*,
};

pub const SERVICE: GUID = GUID::from_u128(0xdbcc6b67_30a1_4f02_805b_9cebb039ceb3);
pub const PROFILE: GUID = GUID::from_u128(0x68bfb768_b342_480f_936c_ecf362a62fe9);
pub const LANG: u16 = 0x0c01;
const UNDO_ALT_KEY: GUID = GUID::from_u128(0x7c8a1f32_4b10_4e9d_92f1_0300a1a00001);
const UNDO_CTRLZ_KEY: GUID = GUID::from_u128(0x7c8a1f32_4b10_4e9d_92f1_0300a1a00002);

/// Tracks active COM objects and server locks so `DllCanUnloadNow` returns `S_OK`
/// as soon as Araglyph is deactivated, allowing clean DLL unloading without restarting Windows.
static DLL_REFS: AtomicUsize = AtomicUsize::new(0);
pub(crate) struct InferenceGuard;
impl InferenceGuard {
    pub fn acquire() -> Self {
        DLL_REFS.fetch_add(1, Ordering::AcqRel);
        Self
    }
}
impl Drop for InferenceGuard {
    fn drop(&mut self) {
        DLL_REFS.fetch_sub(1, Ordering::AcqRel);
    }
}

#[implement(IClassFactory)]
struct Factory;
impl IClassFactory_Impl for Factory_Impl {
    fn CreateInstance(
        &self,
        outer: Ref<IUnknown>,
        iid: *const GUID,
        result: *mut *mut c_void,
    ) -> Result<()> {
        if iid.is_null() || result.is_null() {
            return Err(E_POINTER.into());
        }
        unsafe { *result = std::ptr::null_mut() }
        if !outer.is_null() {
            return Err(CLASS_E_NOAGGREGATION.into());
        }
        let tip: ITfTextInputProcessorEx = Service::new_tracked().into();
        unsafe { tip.query(iid, result).ok() }
    }
    fn LockServer(&self, lock: BOOL) -> Result<()> {
        if lock.as_bool() {
            DLL_REFS.fetch_add(1, Ordering::AcqRel);
        } else {
            let _ = DLL_REFS.try_update(Ordering::AcqRel, Ordering::Acquire, |n| {
                Some(n.saturating_sub(1))
            });
        }
        Ok(())
    }
}

/// # Safety
/// The caller must supply valid COM class/interface pointers and writable output.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllGetClassObject(
    clsid: *const GUID,
    iid: *const GUID,
    result: *mut *mut c_void,
) -> HRESULT {
    if clsid.is_null() || iid.is_null() || result.is_null() {
        return E_POINTER;
    }
    unsafe {
        *result = std::ptr::null_mut();
        if *clsid != SERVICE {
            return CLASS_E_CLASSNOTAVAILABLE;
        }
        let factory: IClassFactory = Factory.into();
        factory.query(iid, result)
    }
}

/// Returns `S_OK` when no Araglyph COM service instances or server locks remain active,
/// letting Windows COM unload the in-process DLL cleanly without a reboot.
#[unsafe(no_mangle)]
pub extern "system" fn DllCanUnloadNow() -> HRESULT {
    if DLL_REFS.load(Ordering::Acquire) == 0 {
        S_OK
    } else {
        S_FALSE
    }
}

struct Word {
    ctx: ITfContext,
    composition: ITfComposition,
    text: String,
    pending: Popup,
}
struct Conversion {
    context: ITfContext,
    window: Option<HWND>,
    end: Option<ITfRange>,
    written: String,
    original: String,
}

enum RestoreOutcome {
    Restored(ITfRange),
    NeedFallback,
    NotMatched(i32),
}

fn is_bidi_mark(unit: u16) -> bool {
    matches!(unit, 0x200E | 0x200F)
}

fn utf16_matches_written(expected: &str, actual: &[u16]) -> bool {
    let mut iter = expected.encode_utf16();
    for &unit in actual {
        let Some(want) = iter.next() else {
            return false;
        };
        if unit != want && !(want == 0x0020 && unit == 0x00A0) {
            return false;
        }
    }
    iter.next().is_none()
}

fn find_bidi_suffix_start(expected: &str, actual: &[u16]) -> Option<usize> {
    let want: Vec<u16> = expected.encode_utf16().collect();
    if want.is_empty() {
        return None;
    }
    // Strip trailing BiDi direction marks if the host inserted any after Arabic text.
    let mut end = actual.len();
    while end > 0 && is_bidi_mark(actual[end - 1]) {
        end -= 1;
    }
    let mut wi = want.len();
    let mut ai = end;
    while wi > 0 {
        if ai == 0 {
            return None;
        }
        ai -= 1;
        let u = actual[ai];
        if is_bidi_mark(u) {
            continue;
        }
        let w = want[wi - 1];
        if u != w && !(w == 0x0020 && u == 0x00A0) {
            return None;
        }
        wi -= 1;
    }
    Some(ai)
}

#[implement(ITfCompositionSink)]
struct NoopCompositionSink;
impl ITfCompositionSink_Impl for NoopCompositionSink_Impl {
    fn OnCompositionTerminated(&self, _: u32, _: Ref<ITfComposition>) -> Result<()> {
        Ok(())
    }
}

fn replace_range_text(
    ctx: &ITfContext,
    ec: u32,
    probe: &ITfRange,
    replacement: &str,
) -> Result<ITfRange> {
    let encoded: Vec<u16> = replacement.encode_utf16().collect();
    unsafe {
        if probe.SetText(ec, 0, &encoded).is_ok() {
            return Ok(probe.clone());
        }
        // Strict TSF hosts (e.g. Gecko/Chromium text stores) can require an explicit
        // composition wrapper around SetText.
        let sink: ITfCompositionSink = NoopCompositionSink.into();
        let comp = ctx
            .cast::<ITfContextComposition>()?
            .StartComposition(ec, probe, &sink)?;
        let range = comp.GetRange()?;
        let res = range.SetText(ec, 0, &encoded);
        let end_res = comp.EndComposition(ec);
        res?;
        end_res?;
        Ok(range)
    }
}

#[cfg(not(test))]
fn spawn_fallback_undo(target_hwnd: HWND, backspaces: usize, original: String) {
    use std::time::{Duration, Instant};
    use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

    let raw_hwnd = target_hwnd.0 as usize;
    let _ = std::thread::Builder::new()
        .name("Araglyph Undo Fallback".into())
        .spawn(move || unsafe {
            let hwnd = HWND(raw_hwnd as *mut c_void);
            let modifiers = [
                VK_CONTROL,
                VK_LCONTROL,
                VK_RCONTROL,
                VK_MENU,
                VK_LMENU,
                VK_RMENU,
                VK_SHIFT,
                VK_LSHIFT,
                VK_RSHIFT,
                VK_LWIN,
                VK_RWIN,
            ];
            let deadline = Instant::now() + Duration::from_millis(1200);
            while modifiers.iter().any(|&k| GetAsyncKeyState(k.0 as i32) < 0) {
                if Instant::now() >= deadline || GetForegroundWindow() != hwnd {
                    return;
                }
                std::thread::sleep(Duration::from_millis(8));
            }
            if GetForegroundWindow() != hwnd {
                return;
            }
            let utf16: Vec<u16> = original.encode_utf16().collect();
            let mut inputs = Vec::with_capacity((backspaces + utf16.len()) * 2);
            for _ in 0..backspaces {
                inputs.push(INPUT {
                    r#type: INPUT_KEYBOARD,
                    Anonymous: INPUT_0 {
                        ki: KEYBDINPUT {
                            wVk: VK_BACK,
                            ..Default::default()
                        },
                    },
                });
                inputs.push(INPUT {
                    r#type: INPUT_KEYBOARD,
                    Anonymous: INPUT_0 {
                        ki: KEYBDINPUT {
                            wVk: VK_BACK,
                            dwFlags: KEYEVENTF_KEYUP,
                            ..Default::default()
                        },
                    },
                });
            }
            for unit in utf16 {
                inputs.push(INPUT {
                    r#type: INPUT_KEYBOARD,
                    Anonymous: INPUT_0 {
                        ki: KEYBDINPUT {
                            wScan: unit,
                            dwFlags: KEYEVENTF_UNICODE,
                            ..Default::default()
                        },
                    },
                });
                inputs.push(INPUT {
                    r#type: INPUT_KEYBOARD,
                    Anonymous: INPUT_0 {
                        ki: KEYBDINPUT {
                            wScan: unit,
                            dwFlags: KEYEVENTF_UNICODE | KEYEVENTF_KEYUP,
                            ..Default::default()
                        },
                    },
                });
            }
            if !inputs.is_empty() {
                let _ = SendInput(&inputs, size_of::<INPUT>() as i32);
            }
        });
}

#[cfg(test)]
fn spawn_fallback_undo(_target_hwnd: HWND, _backspaces: usize, _original: String) {}

impl Conversion {
    fn replace_matching(
        ctx: &ITfContext,
        ec: u32,
        selection: &ITfRange,
        expected: &str,
        replacement: &str,
        transitory: bool,
    ) -> Result<RestoreOutcome> {
        unsafe {
            let units = expected.encode_utf16().count();
            if units == 0 {
                return Ok(RestoreOutcome::NotMatched(0x33));
            }
            let probe = selection.Clone()?;
            let mut moved = 0;
            probe.ShiftStart(ec, -(units as i32), &mut moved, std::ptr::null())?;
            if moved == 0 || (transitory && (-moved) < units as i32) {
                return Ok(RestoreOutcome::NeedFallback);
            }
            if moved == -(units as i32) {
                let mut text = vec![0u16; units];
                let mut n = 0;
                probe.GetText(ec, 0, &mut text, &mut n)?;
                if n as usize == units && utf16_matches_written(expected, &text) {
                    let replaced = replace_range_text(ctx, ec, &probe, replacement)?;
                    return Ok(RestoreOutcome::Restored(replaced));
                }
            }
            // Retry with a slightly wider window in case the host inserted BiDi marks (LRM/RLM).
            let wide = (units + 3).min(64);
            let wide_probe = selection.Clone()?;
            let mut wide_moved = 0;
            wide_probe.ShiftStart(ec, -(wide as i32), &mut wide_moved, std::ptr::null())?;
            let avail = (-wide_moved).max(0) as usize;
            if avail >= units {
                let mut buf = vec![0u16; avail];
                let mut n = 0;
                wide_probe.GetText(ec, 0, &mut buf, &mut n)?;
                let slice = &buf[..n as usize];
                if let Some(skip) = find_bidi_suffix_start(expected, slice) {
                    if skip > 0 {
                        let mut fwd = 0;
                        wide_probe.ShiftStart(ec, skip as i32, &mut fwd, std::ptr::null())?;
                        if fwd != skip as i32 {
                            return Ok(RestoreOutcome::NotMatched(0x33));
                        }
                    }
                    let replaced = replace_range_text(ctx, ec, &wide_probe, replacement)?;
                    return Ok(RestoreOutcome::Restored(replaced));
                }
            }
            Ok(RestoreOutcome::NotMatched(0x33))
        }
    }

    fn restore(
        &self,
        ctx: &ITfContext,
        ec: u32,
        selection: &ITfRange,
        explicit: bool,
    ) -> Result<RestoreOutcome> {
        unsafe {
            let same_context = ctx == &self.context
                || (self.window.is_some() && crate::popup::editor_window(ctx) == self.window);
            if !same_context || !selection.IsEmpty(ec)?.as_bool() {
                return Ok(RestoreOutcome::NotMatched(0x31));
            }
            let transitory = ctx
                .GetStatus()
                .is_ok_and(|s| s.dwStaticFlags & TS_SS_TRANSITORY != 0);
            // For plain Ctrl+Z in non-transitory editors, keep the end-anchor check
            // so moving the caret elsewhere falls through to the app's own Ctrl+Z.
            // For the explicit undo shortcut (Ctrl+Alt+<UndoKey>) or transitory hosts
            // (Chromium/Electron/WebView2/Win11 Notepad where EndComposition can
            // detach/shift composition ranges), rely on exact UTF-16 matching before
            // the caret, accepting NBSP (0x00A0) normalized from trailing space.
            if !explicit && !transitory {
                if let Some(end) = &self.end {
                    if matches!(
                        selection.IsEqualEnd(ec, end, TF_ANCHOR_END),
                        Ok(eq) if !eq.as_bool()
                    ) {
                        return Ok(RestoreOutcome::NotMatched(0x32));
                    }
                }
            }
            match Self::replace_matching(
                ctx,
                ec,
                selection,
                &self.written,
                &self.original,
                transitory,
            )? {
                RestoreOutcome::Restored(r) => return Ok(RestoreOutcome::Restored(r)),
                RestoreOutcome::NeedFallback => return Ok(RestoreOutcome::NeedFallback),
                RestoreOutcome::NotMatched(_) => {}
            }
            if self.written.ends_with(' ') && self.original.ends_with(' ') {
                let trimmed_written = self.written.trim_end_matches(' ');
                let trimmed_original = self.original.trim_end_matches(' ');
                match Self::replace_matching(
                    ctx,
                    ec,
                    selection,
                    trimmed_written,
                    trimmed_original,
                    transitory,
                )? {
                    RestoreOutcome::Restored(r) => return Ok(RestoreOutcome::Restored(r)),
                    RestoreOutcome::NeedFallback => return Ok(RestoreOutcome::NeedFallback),
                    RestoreOutcome::NotMatched(_) => {}
                }
            }
            Ok(RestoreOutcome::NotMatched(0x33))
        }
    }
}

#[derive(Default)]
struct State {
    undo: RefCell<Option<Conversion>>,
    preserved_undo: RefCell<Option<(u32, bool, bool)>>,
    keystroke_mgr: RefCell<Option<ITfKeystrokeMgr>>,
    layout_sink: RefCell<Option<(ITfContext, u32)>>,
    locating: Cell<bool>,
    prev_arabic: RefCell<Option<(ITfContext, String)>>,
    pause_notice: RefCell<Option<Popup>>,
    bypass: Cell<bool>,
    english: RefCell<Option<(ITfContext, Popup)>>,
    client: Cell<u32>,
    word: RefCell<Option<Word>>,
    busy: Cell<bool>,
    worker: RefCell<Option<Worker>>,
}

#[implement(ITfTextLayoutSink)]
struct LayoutSink(std::rc::Weak<State>);

impl ITfTextLayoutSink_Impl for LayoutSink_Impl {
    fn OnLayoutChange(
        &self,
        pic: Ref<ITfContext>,
        lcode: TfLayoutCode,
        _pview: Ref<ITfContextView>,
    ) -> Result<()> {
        if lcode != TF_LC_CHANGE && lcode != TF_LC_CREATE {
            return Ok(());
        }
        let Some(state) = self.0.upgrade() else {
            return Ok(());
        };
        let Some(ctx) = pic.as_ref() else {
            return Ok(());
        };
        state.request_reposition(ctx, TF_ES_READ | TF_ES_ASYNCDONTCARE);
        Ok(())
    }
}

#[implement(ITfEditSession)]
struct Locate {
    state: Rc<State>,
    ctx: ITfContext,
    found: Rc<Cell<Option<RECT>>>,
}

impl ITfEditSession_Impl for Locate_Impl {
    fn DoEditSession(&self, ec: u32) -> Result<()> {
        let word = self.state.word.borrow();
        let Some(w) = word.as_ref().filter(|w| w.ctx == self.ctx) else {
            return Ok(());
        };
        let Some(owner) = crate::popup::editor_window(&self.ctx) else {
            return Ok(());
        };
        let comp_range = unsafe { w.composition.GetRange().ok() };
        if let Some(rect) =
            crate::popup::text_ext_rect(&self.ctx, ec, comp_range.as_ref(), owner)
        {
            self.found.set(Some(rect));
            w.pending.reposition(rect);
        }
        Ok(())
    }
}

const UNDO_DESC: &[u16] = &[b'U' as u16, b'n' as u16, b'd' as u16, b'o' as u16];

impl State {
    fn unpreserve_undo(&self) {
        let Some((undo_vk, has_alt, has_ctrlz)) = self.preserved_undo.take() else {
            return;
        };
        let Some(mgr) = self.keystroke_mgr.borrow().clone() else {
            return;
        };
        unsafe {
            if has_alt {
                let pk_alt = TF_PRESERVEDKEY {
                    uVKey: undo_vk,
                    uModifiers: TF_MOD_CONTROL | TF_MOD_ALT,
                };
                let _ = mgr.UnpreserveKey(&UNDO_ALT_KEY, &pk_alt);
            }
            if has_ctrlz {
                let pk_z = TF_PRESERVEDKEY {
                    uVKey: VK_Z.0 as u32,
                    uModifiers: TF_MOD_CONTROL,
                };
                let _ = mgr.UnpreserveKey(&UNDO_CTRLZ_KEY, &pk_z);
            }
        }
    }

    fn set_undo(&self, conversion: Conversion) {
        self.unpreserve_undo();
        self.undo.replace(Some(conversion));
        crate::config::status("Undo", HRESULT(0x01));
        let tid = self.client.get();
        let Some(mgr) = self.keystroke_mgr.borrow().clone() else {
            return;
        };
        if tid == 0 {
            return;
        }
        let undo_vk = crate::config::number("UndoKey", 85);
        unsafe {
            let pk_alt = TF_PRESERVEDKEY {
                uVKey: undo_vk,
                uModifiers: TF_MOD_CONTROL | TF_MOD_ALT,
            };
            let alt_ok = mgr
                .PreserveKey(tid, &UNDO_ALT_KEY, &pk_alt, UNDO_DESC)
                .is_ok();
            let pk_z = TF_PRESERVEDKEY {
                uVKey: VK_Z.0 as u32,
                uModifiers: TF_MOD_CONTROL,
            };
            let z_ok = mgr
                .PreserveKey(tid, &UNDO_CTRLZ_KEY, &pk_z, UNDO_DESC)
                .is_ok();
            if alt_ok || z_ok {
                self.preserved_undo.replace(Some((undo_vk, alt_ok, z_ok)));
            }
        }
    }

    fn take_undo(&self) -> Option<Conversion> {
        let conv = self.undo.take();
        self.unpreserve_undo();
        conv
    }

    fn clear_undo(&self) {
        self.undo.take();
        self.unpreserve_undo();
    }

    fn advise_layout(self: &Rc<Self>, ctx: &ITfContext) {
        if self
            .layout_sink
            .borrow()
            .as_ref()
            .is_some_and(|(existing, _)| existing == ctx)
        {
            return;
        }
        self.unadvise_layout();
        unsafe {
            let Ok(source) = ctx.cast::<ITfSource>() else {
                return;
            };
            let sink: ITfTextLayoutSink = LayoutSink(Rc::downgrade(self)).into();
            if let Ok(cookie) = source.AdviseSink(&ITfTextLayoutSink::IID, &sink) {
                self.layout_sink.replace(Some((ctx.clone(), cookie)));
            }
        }
    }

    fn unadvise_layout(&self) {
        if let Some((ctx, cookie)) = self.layout_sink.take() {
            unsafe {
                if let Ok(source) = ctx.cast::<ITfSource>() {
                    let _ = source.UnadviseSink(cookie);
                }
            }
        }
    }

    fn request_reposition(
        self: &Rc<Self>,
        ctx: &ITfContext,
        flags: TF_CONTEXT_EDIT_CONTEXT_FLAGS,
    ) -> Option<RECT> {
        let tid = self.client.get();
        if tid == 0 || self.busy.get() || self.locating.replace(true) {
            return None;
        }
        let matches = self
            .word
            .borrow()
            .as_ref()
            .is_some_and(|w| w.ctx == *ctx);
        let found = Rc::new(Cell::new(None));
        if matches {
            let session: ITfEditSession = Locate {
                state: self.clone(),
                ctx: ctx.clone(),
                found: found.clone(),
            }
            .into();
            let _ = unsafe { ctx.RequestEditSession(tid, &session, flags) };
        }
        self.locating.set(false);
        found.get()
    }
}
#[implement(ITfTextInputProcessorEx, ITfKeyEventSink)]
#[derive(Default)]
struct Service {
    eaten: RefCell<std::collections::BTreeSet<usize>>,
    state: Rc<State>,
    manager: RefCell<Option<ITfKeystrokeMgr>>,
    tid: Cell<u32>,
    tracked: bool,
}

impl Service {
    fn new_tracked() -> Self {
        DLL_REFS.fetch_add(1, Ordering::AcqRel);
        Self {
            eaten: Default::default(),
            state: Default::default(),
            manager: Default::default(),
            tid: Default::default(),
            tracked: true,
        }
    }
}

impl Drop for Service {
    fn drop(&mut self) {
        if self.tracked {
            let _ = DLL_REFS.try_update(Ordering::AcqRel, Ordering::Acquire, |n| {
                Some(n.saturating_sub(1))
            });
        }
    }
}

impl ITfTextInputProcessor_Impl for Service_Impl {
    fn Activate(&self, manager: Ref<ITfThreadMgr>, id: u32) -> Result<()> {
        self.ActivateEx(manager, id, 0)
    }
    fn Deactivate(&self) -> Result<()> {
        self.end_word();
        self.state.unadvise_layout();
        self.state.clear_undo();
        self.state.keystroke_mgr.take();
        self.state.worker.take();
        let mgr = self.manager.take();
        if let Some(m) = mgr {
            unsafe { m.UnadviseKeyEventSink(self.tid.replace(0))? }
        }
        Ok(())
    }
}
impl ITfTextInputProcessorEx_Impl for Service_Impl {
    fn ActivateEx(&self, manager: Ref<ITfThreadMgr>, id: u32, flags: u32) -> Result<()> {
        if flags & TF_TMF_SECUREMODE != 0 {
            return Err(E_ACCESSDENIED.into());
        }
        if self.tid.get() != 0 || id == 0 {
            return Err(E_INVALIDARG.into());
        }
        let mgr: ITfKeystrokeMgr = manager.ok()?.cast()?;
        let sink: ITfKeyEventSink = self.to_interface();
        let worker = Worker::start()?;
        unsafe {
            mgr.AdviseKeyEventSink(id, &sink, true)
                .map_err(|e| Error::new(e.code(), "AdviseKeyEventSink"))?
        }
        self.state.keystroke_mgr.replace(Some(mgr.clone()));
        self.manager.replace(Some(mgr));
        self.tid.set(id);
        self.state.client.set(id);
        self.state.worker.replace(Some(worker));
        crate::config::status("Activation", S_OK);
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Key {
    ToggleApp,
    Boundary(char),
    Literal(char),
    Undo(bool),
    English,
    Resume,
    Type(char),
    Back,
    Cancel,
    Commit,
    Pick(usize),
    Navigate(i32),
    Leave,
}
fn decode(vk: usize, shift: bool, caps: bool, active: bool) -> Option<Key> {
    match vk {
        65..=90 => Some(Key::Type(if shift ^ caps {
            vk as u8 as char
        } else {
            (vk as u8 + 32) as char
        })),
        48..=57 if !shift => Some(Key::Type(vk as u8 as char)),
        96..=105 => Some(Key::Type((vk as u8 - 48) as char)),
        222 if !shift && active => Some(Key::Type('\'')),
        189 if !shift && active => Some(Key::Type('-')),
        8 if active => Some(Key::Back),
        27 if active => Some(Key::Cancel),
        32 if active => Some(Key::Boundary(' ')),
        13 | 9 if active => Some(Key::Commit),
        186..=192 | 219..=222 if active => english_char(vk, shift, caps).map(Key::Boundary),
        38 if active => Some(Key::Navigate(-1)),
        40 if active => Some(Key::Navigate(1)),
        112..=120 if active => Some(Key::Pick(vk - 112)),
        33..=40 | 46 if active => Some(Key::Leave),
        _ => None,
    }
}
impl Service_Impl {
    // Some hosted controls leave the event context empty. Resolve only the
    // current TSF document, never a saved context from the previous field.
    fn focused_context(&self) -> Option<ITfContext> {
        let manager = self.manager.borrow().clone()?;
        let thread: ITfThreadMgr = manager.cast().ok()?;
        unsafe { thread.GetFocus().ok()?.GetTop().ok() }
    }

    fn key(&self, vk: usize) -> Option<Key> {
        if self.tid.get() == 0 || self.state.busy.get() {
            return None;
        }
        let down = |key: VIRTUAL_KEY| unsafe {
            GetKeyState(key.0 as i32) < 0 || (key != VK_SHIFT && GetAsyncKeyState(key.0 as i32) < 0)
        };
        if crate::config::enabled("PerApp") {
            if vk == VK_F10.0 as usize
                && down(VK_CONTROL)
                && down(VK_MENU)
                && !down(VK_RMENU)
                && !down(VK_SHIFT)
                && !down(VK_LWIN)
                && !down(VK_RWIN)
            {
                return Some(Key::ToggleApp);
            }
            if crate::config::app_paused() {
                return None;
            }
        }
        let ctrl = down(VK_CONTROL) || down(VK_LCONTROL) || down(VK_RCONTROL);
        let alt = down(VK_MENU) || down(VK_LMENU) || down(VK_RMENU);
        if ctrl && !down(VK_SHIFT) && !down(VK_LWIN) && !down(VK_RWIN) {
            if self.state.undo.borrow().is_some() {
                if alt && vk == crate::config::number("UndoKey", 85) as usize {
                    return Some(Key::Undo(true));
                }
                if !alt && vk == VK_Z.0 as usize {
                    return Some(Key::Undo(false));
                }
            }
            if alt && !down(VK_RMENU) && vk == crate::config::number("BypassKey", 66) as usize {
                return Some(Key::English);
            }
        }
        if self.state.bypass.get() && matches!(vk, 9 | 13 | 27 | 32 | 33..=40) {
            return Some(Key::Resume);
        }
        let active = self.state.word.borrow().is_some();
        if active
            && crate::config::number("PickMode", 0) == 1
            && down(VK_MENU)
            && (49..=57).contains(&vk)
        {
            return Some(Key::Pick(vk - 49));
        }
        if [VK_CONTROL, VK_MENU, VK_LWIN, VK_RWIN]
            .into_iter()
            .any(down)
        {
            return None;
        }
        if self.state.bypass.get() {
            return english_char(vk, down(VK_SHIFT), unsafe {
                GetKeyState(VK_CAPITAL.0 as i32) & 1 != 0
            })
            .map(Key::Literal);
        }
        if active && crate::config::number("Smart", 0) != 0 {
            let word = self.state.word.borrow();
            if word
                .as_ref()
                .is_some_and(|w| address_boundary(&w.text, vk, down(VK_SHIFT)))
            {
                return Some(Key::English);
            }
        }
        if (112..=120).contains(&vk) && crate::config::number("PickMode", 0) != 0 {
            return None;
        }
        if active && crate::config::enabled("Horizontal") {
            match vk {
                37 => return Some(Key::Navigate(-1)),
                39 => return Some(Key::Navigate(1)),
                _ => {}
            }
        }
        let shift = down(VK_SHIFT);
        let caps = unsafe { GetKeyState(VK_CAPITAL.0 as i32) & 1 != 0 };
        if !active && crate::config::arabic_punctuation() {
            if let Some(ch) = english_char(vk, shift, caps) {
                let mapped = crate::engine::map_arabic_punct_char(ch);
                if mapped != ch {
                    return Some(Key::Literal(mapped));
                }
            }
        }
        decode(vk, shift, caps, active)
    }
    fn edit(&self, ctx: &ITfContext, key: Key) -> Result<bool> {
        if self.state.busy.replace(true) {
            return Ok(false);
        }
        let eaten = Rc::new(Cell::new(false));
        let session: ITfEditSession = Edit {
            state: self.state.clone(),
            key,
            ctx: ctx.clone(),
            eaten: eaten.clone(),
        }
        .into();
        let hr = unsafe {
            ctx.RequestEditSession(self.tid.get(), &session, TF_ES_READWRITE | TF_ES_SYNC)
        };
        self.state.busy.set(false);
        if eaten.get() {
            return Ok(true);
        }
        hr?.ok()?;
        Ok(false)
    }
    fn end_word(&self) {
        self.state.unadvise_layout();
        self.state.clear_undo();
        self.state.prev_arabic.take();
        self.state.pause_notice.take();
        self.state.bypass.set(false);
        self.state.english.take();
        let ctx = self.state.word.borrow().as_ref().map(|w| w.ctx.clone());
        if let Some(ctx) = ctx {
            let _ = self.edit(&ctx, Key::Leave);
        }
        self.state.word.take();
    }
}
fn swallow_post_commit_repeat(vk: usize) -> bool {
    // Only swallow held repeats for commit/cancel/pick/toggle keys so holding
    // Enter/Tab/Esc after a commit never submits a form or moves focus.
    // Never swallow Backspace (8), Space (32), or typing keys.
    matches!(vk, 9 | 13 | 27 | 112..=121)
}

impl ITfKeyEventSink_Impl for Service_Impl {
    fn OnSetFocus(&self, focus: BOOL) -> Result<()> {
        if !focus.as_bool() {
            self.eaten.borrow_mut().clear();
            self.end_word()
        }
        Ok(())
    }
    fn OnTestKeyDown(&self, ctx: Ref<ITfContext>, w: WPARAM, l: LPARAM) -> Result<BOOL> {
        let focused = ctx.is_null().then(|| self.focused_context()).flatten();
        let Some(context) = ctx.as_ref().or(focused.as_ref()) else {
            return Ok(false.into());
        };
        if self
            .state
            .word
            .borrow()
            .as_ref()
            .is_some_and(|w| w.ctx != *context)
        {
            self.end_word();
        }
        // Consume auto-repeat events for keys (like Enter/Tab/Esc) that just committed
        // or cancelled a composition, preventing leaked submissions while the key is held.
        // Never swallow held Backspace repeats so holding Backspace continues deleting
        // committed Arabic words smoothly after an active word finishes deleting.
        let is_repeat = (l.0 & (1 << 30)) != 0;
        if self.state.word.borrow().is_none() {
            if is_repeat
                && swallow_post_commit_repeat(w.0)
                && self.eaten.borrow().contains(&w.0)
            {
                return Ok(true.into());
            }
            self.eaten.borrow_mut().remove(&w.0);
        }
        self.state.pause_notice.take();
        let key = self.key(w.0);
        // Preserve the undo record across modifier/IME-wrapper presses only. A subsequent
        // edit, navigation or host shortcut belongs to the host's undo history.
        if !matches!(key, Some(Key::Undo(_)))
            && !matches!(w.0, 16..=18 | 20 | 160..=165 | 229 | 231)
        {
            self.state.clear_undo();
        }
        if key.is_none() && !matches!(w.0, 16..=18 | 20 | 160..=165 | 229 | 231) {
            self.state.prev_arabic.take();
        }
        if key == Some(Key::Resume) {
            self.end_word();
            return Ok(false.into());
        }
        // Cursor navigation (Left/Right/Home/End/Delete) and modifier shortcuts (Ctrl+A/C/V/X/Z)
        // finish any open composition cleanly and pass straight through to the application.
        // Enter (Key::Commit) and Tab (Key::Commit) are intentionally NOT in this branch:
        // they return TRUE here so OnKeyDown commits the candidate and blocks host submission.
        if key == Some(Key::Leave)
            || (key.is_none()
                && self.state.word.borrow().is_some()
                && matches!(w.0, 17 | 18 | 91 | 92 | 65..=90))
        {
            if !self.state.busy.get() {
                if let Err(e) = self.edit(context, Key::Leave) {
                    crate::config::status("Edit", e.code());
                }
            }
            return Ok(false.into());
        }
        Ok(key.is_some().into())
    }
    fn OnKeyDown(&self, context: Ref<ITfContext>, w: WPARAM, l: LPARAM) -> Result<BOOL> {
        let is_repeat = (l.0 & (1 << 30)) != 0;
        if self.state.word.borrow().is_none() {
            if is_repeat
                && swallow_post_commit_repeat(w.0)
                && self.eaten.borrow().contains(&w.0)
            {
                return Ok(true.into());
            }
            self.eaten.borrow_mut().remove(&w.0);
        }
        let Some(key) = self.key(w.0) else {
            return Ok(false.into());
        };
        let focused = context.is_null().then(|| self.focused_context()).flatten();
        let Some(ctx) = context.as_ref().or(focused.as_ref()) else {
            return Ok(false.into());
        };
        if key == Key::ToggleApp {
            if !is_repeat {
                self.end_word();
                match self.edit(ctx, Key::ToggleApp) {
                    Ok(true) => {}
                    Ok(false) => return Ok(false.into()),
                    Err(err) => {
                        crate::config::status("AppPause", err.code());
                        return Ok(false.into());
                    }
                }
                self.eaten.borrow_mut().insert(w.0);
            }
            return Ok(true.into());
        }
        if key == Key::Resume {
            self.end_word();
            return Ok(false.into());
        }
        if self
            .state
            .english
            .borrow()
            .as_ref()
            .is_some_and(|(source, _)| source != ctx)
        {
            self.end_word();
            return Ok(false.into());
        }
        if key == Key::English {
            let start = !self.state.bypass.get();
            self.end_word();
            if start {
                if !self.edit(ctx, Key::English).unwrap_or(false) {
                    return Ok(false.into());
                }
                if w.0 != crate::config::number("BypassKey", 66) as usize
                    && let Some(ch) =
                        english_char(w.0, unsafe { GetKeyState(VK_SHIFT.0 as i32) < 0 }, false)
                {
                    return Ok(self.edit(ctx, Key::Literal(ch)).unwrap_or(false).into());
                }
            }
            return Ok(true.into());
        }
        let changed = self
            .state
            .word
            .borrow()
            .as_ref()
            .is_some_and(|word| word.ctx != *ctx);
        if changed {
            self.end_word()
        }
        match self.edit(ctx, key) {
            Ok(consumed) => {
                if consumed && w.0 < 256 {
                    self.eaten.borrow_mut().insert(w.0);
                }
                Ok(consumed.into())
            }
            Err(error) => {
                crate::config::status("Edit", error.code());
                Ok(false.into())
            }
        }
    }
    fn OnTestKeyUp(&self, _: Ref<ITfContext>, w: WPARAM, _: LPARAM) -> Result<BOOL> {
        Ok(self.eaten.borrow().contains(&w.0).into())
    }
    fn OnKeyUp(&self, _: Ref<ITfContext>, w: WPARAM, _: LPARAM) -> Result<BOOL> {
        Ok(self.eaten.borrow_mut().remove(&w.0).into())
    }
    fn OnPreservedKey(&self, ctx: Ref<ITfContext>, rguid: *const GUID) -> Result<BOOL> {
        if rguid.is_null() || self.tid.get() == 0 || self.state.busy.get() {
            return Ok(false.into());
        }
        let guid = unsafe { *rguid };
        let explicit = if guid == UNDO_ALT_KEY {
            true
        } else if guid == UNDO_CTRLZ_KEY {
            false
        } else {
            return Ok(false.into());
        };
        if self.state.undo.borrow().is_none() {
            self.state.unpreserve_undo();
            return Ok(false.into());
        }
        let focused = ctx.is_null().then(|| self.focused_context()).flatten();
        let Some(context) = ctx.as_ref().or(focused.as_ref()) else {
            self.state.clear_undo();
            return Ok(false.into());
        };
        match self.edit(context, Key::Undo(explicit)) {
            Ok(consumed) => {
                self.state.unpreserve_undo();
                Ok(consumed.into())
            }
            Err(error) => {
                self.state.clear_undo();
                crate::config::status("Edit", error.code());
                Ok(false.into())
            }
        }
    }
}
fn english_char(vk: usize, shift: bool, caps: bool) -> Option<char> {
    if (48..=57).contains(&vk) && shift {
        return Some(b")!@#$%^&*("[vk - 48] as char);
    }
    if let Some(Key::Type(c)) = decode(vk, shift, caps, false) {
        return Some(c);
    }
    let pair = match vk {
        186 => ";:",
        187 => "=+",
        188 => ",<",
        189 => "-_",
        190 => ".>",
        191 => "/?",
        192 => "\x60~",
        219 => "[{",
        220 => "\\|",
        221 => "]}",
        222 => "'\"",
        _ => return None,
    };
    pair.chars().nth(shift as usize)
}
fn address_boundary(text: &str, vk: usize, shift: bool) -> bool {
    (vk == 50 && shift)
        || vk == 220
        || (vk == 190 && text.eq_ignore_ascii_case("www"))
        || (vk == 186
            && shift
            && (text.len() == 1
                || ["http", "https", "ftp"]
                    .iter()
                    .any(|v| text.eq_ignore_ascii_case(v))))
}
#[test]
fn precise_url_boundaries() {
    assert!(address_boundary("https", 186, true));
    assert!(address_boundary("name", 50, true));
    assert!(!address_boundary("2oly", 190, false));
    assert!(!address_boundary("ana", 50, false));
}

#[implement(ITfCompositionSink)]
struct Termination(std::rc::Weak<State>);
impl ITfCompositionSink_Impl for Termination_Impl {
    fn OnCompositionTerminated(&self, _: u32, comp: Ref<ITfComposition>) -> Result<()> {
        if let Some(state) = self.0.upgrade() {
            let matches = state
                .word
                .borrow()
                .as_ref()
                .is_some_and(|w| Some(&w.composition) == comp.as_ref());
            if matches {
                state.word.take();
                state.prev_arabic.take();
                state.unadvise_layout();
            }
        }
        Ok(())
    }
}

pub(crate) fn selection(ctx: &ITfContext, ec: u32) -> Result<ITfRange> {
    let mut s = [TF_SELECTION::default()];
    let mut fetched = 0;
    unsafe {
        let hr = ctx.GetSelection(ec, TF_DEFAULT_SELECTION, &mut s, &mut fetched);
        let range = ManuallyDrop::take(&mut s[0].range);
        hr?;
        range.filter(|_| fetched == 1).ok_or_else(|| E_FAIL.into())
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Field {
    Protected,
    Normal,
    NoLearning,
}

fn keyboard_disabled(ctx: &ITfContext) -> Result<bool> {
    unsafe {
        let mgr: ITfCompartmentMgr = ctx.cast()?;
        for key in [
            GUID_COMPARTMENT_KEYBOARD_DISABLED,
            GUID_COMPARTMENT_EMPTYCONTEXT,
        ] {
            let value = mgr.GetCompartment(&key)?.GetValue()?;
            if value.Anonymous.Anonymous.vt != VT_EMPTY && i32::try_from(&value)? != 0 {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

fn is_protected_input_scope(scope: InputScope) -> bool {
    matches!(
        scope,
        IS_PASSWORD
            | IS_PRIVATE
            | IS_NUMERIC_PASSWORD
            | IS_NUMERIC_PIN
            | IS_ALPHANUMERIC_PIN
            | IS_ALPHANUMERIC_PIN_SET
    )
}

fn field(ctx: &ITfContext, ec: u32, range: &ITfRange) -> Result<Field> {
    unsafe {
        let status = ctx.GetStatus()?;
        let disabled = keyboard_disabled(ctx);
        if status.dwDynamicFlags & (TS_SD_READONLY | TS_SD_LOADING) != 0
            || matches!(disabled, Ok(true))
        {
            return Ok(Field::Protected);
        }
        use windows::Win32::UI::WindowsAndMessaging::*;
        let tid = windows::Win32::System::Threading::GetCurrentThreadId();
        let focused = GetFocus();
        let view_hwnd = ctx
            .GetActiveView()
            .and_then(|v| v.GetWnd())
            .ok()
            .filter(|&w| !w.is_invalid() && GetWindowThreadProcessId(w, None) == tid)
            .unwrap_or_default();
        let hwnd = if !focused.is_invalid() && GetWindowThreadProcessId(focused, None) == tid {
            focused
        } else if !view_hwnd.is_invalid() {
            view_hwnd
        } else {
            let fg = GetForegroundWindow();
            if !fg.is_invalid() && GetWindowThreadProcessId(fg, None) == tid {
                fg
            } else {
                HWND::default()
            }
        };
        let mut name = [0u16; 128];
        let n = if hwnd.is_invalid() {
            0
        } else {
            GetClassNameW(hwnd, &mut name)
        };
        let class = String::from_utf16_lossy(&name[..n as usize]).to_ascii_lowercase();
        let native_edit = matches!(
            class.as_str(),
            "edit"
                | "richedit"
                | "richedit20a"
                | "richedit20w"
                | "riched20w"
                | "richedit50w"
                | "richedit60w"
                | "richeditd2dpt"
                | "richeditd2d"
        );
        if native_edit {
            // EM_GETPASSWORDCHAR is safe here only on our own thread's focused edit.
            if GetWindowLongW(hwnd, GWL_STYLE) & ES_PASSWORD != 0
                || SendMessageW(hwnd, 0x00d2, None, None).0 != 0
            {
                return Ok(Field::Protected);
            }
        }
        let value = match ctx
            .GetAppProperty(&GUID_PROP_INPUTSCOPE)
            .and_then(|p| p.GetValue(ec, range))
        {
            Ok(value) => value,
            Err(e)
                if matches!(
                    e.code(),
                    E_FAIL | E_NOTIMPL | E_NOINTERFACE | DISP_E_MEMBERNOTFOUND | TF_E_NOPROVIDER
                ) =>
            {
                // Many native TSF and CUAS applications (including Microsoft Word, PowerPoint,
                // Excel, Outlook, OneNote, Scintilla/Notepad++, Qt, WPF, Java, and Electron)
                // do not expose the optional GUID_PROP_INPUTSCOPE property. Once read-only,
                // disabled TSF compartments, and Win32 password checks pass on a live
                // current-thread editor, allow typing while keeping disk learning disabled.
                if matches!(disabled, Ok(false))
                    && (!hwnd.is_invalid() || crate::popup::editor_window(ctx).is_some())
                {
                    return Ok(Field::NoLearning);
                }
                return Err(e);
            }
            Err(e) => return Err(e),
        };
        let vt = value.Anonymous.Anonymous.vt;
        if vt == VT_EMPTY {
            return Ok(Field::Normal);
        }
        if vt == VT_I4 || vt == VT_UI4 {
            let raw = i32::try_from(&value).unwrap_or(0);
            return Ok(if is_protected_input_scope(InputScope(raw)) {
                Field::Protected
            } else {
                Field::Normal
            });
        }
        let scope: ITfInputScope = IUnknown::try_from(&value)?.cast()?;
        let mut ptr = std::ptr::null_mut();
        let mut count = 0;
        scope.GetInputScopes(&mut ptr, &mut count)?;
        let block = count > 256
            || (ptr.is_null() && count != 0)
            || (count != 0
                && std::slice::from_raw_parts(ptr, count as usize)
                    .iter()
                    .copied()
                    .any(is_protected_input_scope));
        CoTaskMemFree(Some(ptr.cast()));
        Ok(if block {
            Field::Protected
        } else {
            Field::Normal
        })
    }
}

fn caret(ctx: &ITfContext, ec: u32, range: ITfRange) -> Result<()> {
    unsafe {
        range.Collapse(ec, TF_ANCHOR_END)?;
        let mut s = TF_SELECTION {
            range: ManuallyDrop::new(Some(range)),
            style: TF_SELECTIONSTYLE {
                ase: TF_AE_NONE,
                fInterimChar: false.into(),
            },
        };
        let hr = ctx.SetSelection(ec, std::slice::from_ref(&s));
        ManuallyDrop::drop(&mut s.range);
        hr
    }
}
fn recent_words(history: &str, chosen: &str) -> String {
    let mut words: Vec<_> = history
        .split_whitespace()
        .chain(chosen.split_whitespace())
        .rev()
        .take(3)
        .collect();
    words.reverse();
    words.join(" ")
}

#[test]
fn sentence_memory_is_bounded() {
    assert_eq!(recent_words("أهلا كل سنة", "وأنت طيب"), "سنة وأنت طيب");
}

#[implement(ITfEditSession)]
struct Edit {
    state: Rc<State>,
    ctx: ITfContext,
    key: Key,
    eaten: Rc<Cell<bool>>,
}
impl Edit_Impl {
    fn popup(
        &self,
        ec: u32,
        comp_range: Option<&ITfRange>,
        prev_anchor: Option<RECT>,
        text: &str,
        field: Field,
    ) -> Result<Popup> {
        self.state.advise_layout(&self.ctx);
        let prev = self
            .state
            .prev_arabic
            .borrow()
            .as_ref()
            .filter(|(c, _)| c == &self.ctx)
            .map(|(_, word)| word.clone());
        let limit = crate::config::candidate_count() as usize;
        let reply = self.state.worker.borrow().as_ref().ok_or(E_FAIL)?.request(
            text,
            prev.as_deref(),
            limit,
        );
        let handle = Rc::downgrade(&self.state);
        let context = self.ctx.clone();
        let refresh_handle = Rc::downgrade(&self.state);
        let refresh_ctx = self.ctx.clone();
        let popup = Popup::new(
            &self.ctx,
            ec,
            comp_range,
            prev_anchor,
            text,
            reply,
            move |idx| {
                if let Some(state) = handle.upgrade() {
                    if state.busy.replace(true) {
                        return;
                    }
                    let session: ITfEditSession = Edit {
                        state: state.clone(),
                        ctx: context.clone(),
                        key: Key::Pick(idx),
                        eaten: Rc::new(Cell::default()),
                    }
                    .into();
                    let sync_res = unsafe {
                        context.RequestEditSession(
                            state.client.get(),
                            &session,
                            TF_ES_SYNC | TF_ES_READWRITE,
                        )
                    };
                    state.busy.set(false);
                    let need_async = matches!(
                        sync_res,
                        Ok(hr) if hr == TS_E_SYNCHRONOUS
                    ) || matches!(
                        sync_res,
                        Err(ref e) if e.code() == TS_E_SYNCHRONOUS
                    );
                    if need_async {
                        let _ = unsafe {
                            context.RequestEditSession(
                                state.client.get(),
                                &session,
                                TF_ES_ASYNC | TF_ES_READWRITE,
                            )
                        };
                    }
                }
            },
            move || {
                let state = refresh_handle.upgrade()?;
                if let Some(rect) =
                    state.request_reposition(&refresh_ctx, TF_ES_READ | TF_ES_SYNC)
                {
                    return Some(rect);
                }
                let owner = crate::popup::editor_window(&refresh_ctx)?;
                let view_hwnd = unsafe {
                    refresh_ctx
                        .GetActiveView()
                        .and_then(|v| v.GetWnd())
                        .unwrap_or_default()
                };
                crate::popup::fallback_live_caret(owner, view_hwnd)
            },
        );
        if field != Field::Protected && text.len() >= 3 && crate::config::enabled("AiSuggestions") {
            popup.schedule_review(prev.unwrap_or_default());
        }
        Ok(popup)
    }
}
impl ITfEditSession_Impl for Edit_Impl {
    fn DoEditSession(&self, ec: u32) -> Result<()> {
        let ctx = &self.ctx;
        let mut current = self.state.word.take();
        if current.as_ref().is_some_and(|word| &word.ctx != ctx) {
            // The edit cookie is valid only in the document that granted it.
            current = None;
            self.state.prev_arabic.take();
            self.state.clear_undo();
        }
        if self.key == Key::Leave {
            self.state.prev_arabic.take();
            self.state.unadvise_layout();
            if let Some(word) = current {
                unsafe { word.composition.EndComposition(ec)? }
            }
            return Ok(());
        }
        let sel = selection(ctx, ec).map_err(|e| Error::new(e.code(), "selection"))?;
        let field = field(ctx, ec, &sel).unwrap_or_else(|e| {
            crate::config::status("Scope", e.code());
            Field::Protected
        });
        if field == Field::Protected {
            self.state.prev_arabic.take();
            self.state.clear_undo();
            if let Some(w) = current {
                unsafe { w.composition.EndComposition(ec)? }
            }
            return Ok(());
        }
        unsafe {
            if self.key == Key::ToggleApp {
                crate::config::toggle_app_pause()?;
                self.eaten.set(true);
                let message = if crate::config::app_paused() {
                    "Araglyph paused"
                } else {
                    "Araglyph active"
                };
                self.state
                    .pause_notice
                    .replace(Some(Popup::notice(ctx, ec, message)));
                return Ok(());
            }
            if self.key == Key::English {
                let (tx, rx) = std::sync::mpsc::channel();
                let _ = tx.send(vec!["ENG   ·   One word".to_string()]);
                self.state.english.replace(Some((
                    ctx.clone(),
                    Popup::new(ctx, ec, None, None, "", rx, |_| {}, || None),
                )));
                self.state.bypass.set(true);
                self.eaten.set(true);
                return Ok(());
            }
            if let Key::Literal(c) = self.key {
                if !c.is_whitespace() {
                    self.state.prev_arabic.take();
                }
                let mut utf16 = [0u16; 2];
                let encoded = c.encode_utf16(&mut utf16);
                let r = match ctx.cast::<ITfInsertAtSelection>().and_then(|ins| {
                    ins.InsertTextAtSelection(ec, INSERT_TEXT_AT_SELECTION_FLAGS(0), encoded)
                }) {
                    Ok(r) => r,
                    Err(_) => replace_range_text(ctx, ec, &sel, &c.to_string())?,
                };
                self.eaten.set(true);
                return caret(ctx, ec, r);
            }
            if let Key::Undo(explicit) = self.key
                && current.is_none()
            {
                let conversion = self.state.take_undo();
                if let Some(last) = conversion {
                    match last.restore(ctx, ec, &sel, explicit)? {
                        RestoreOutcome::Restored(restored) => {
                            crate::config::status(
                                "Undo",
                                HRESULT(if explicit { 0x20 } else { 0x21 }),
                            );
                            self.eaten.set(true);
                            self.state.prev_arabic.take();
                            caret(ctx, ec, restored)?;
                        }
                        RestoreOutcome::NeedFallback => {
                            let backspaces = last.written.chars().count();
                            let same_fg = last.window.is_some_and(|w| {
                                windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow() == w
                            });
                            if same_fg && (1..=256).contains(&backspaces) {
                                crate::config::status(
                                    "Undo",
                                    HRESULT(if explicit { 0x22 } else { 0x23 }),
                                );
                                self.eaten.set(true);
                                self.state.prev_arabic.take();
                                spawn_fallback_undo(
                                    last.window.unwrap(),
                                    backspaces,
                                    last.original,
                                );
                            } else {
                                crate::config::status("Undo", HRESULT(0x34));
                            }
                        }
                        RestoreOutcome::NotMatched(code) => {
                            crate::config::status("Undo", HRESULT(code));
                        }
                    }
                }
                return Ok(());
            }
            self.state.clear_undo();
            if let Some(w) = &current {
                let still_valid = (|| -> Result<bool> {
                    let range = w.composition.GetRange()?;
                    let mut old = [0u16; crate::LIMIT + 1];
                    let mut len = 0;
                    range.GetText(ec, 0, &mut old, &mut len)?;
                    if !sel.IsEqualStart(ec, &range, TF_ANCHOR_END)?.as_bool()
                        || !sel.IsEqualEnd(ec, &range, TF_ANCHOR_END)?.as_bool()
                    {
                        return Ok(false);
                    }
                    let actual = old
                        .iter()
                        .take(len as usize)
                        .copied()
                        .filter(|&u| !is_bidi_mark(u));
                    Ok(w.text.encode_utf16().eq(actual))
                })()
                .unwrap_or(false);
                if !still_valid {
                    let _ = w.composition.EndComposition(ec);
                    current = None;
                }
            }
            if let Some(mut w) = current {
                match self.key {
                    Key::Cancel => {
                        self.state.prev_arabic.take();
                        self.state.unadvise_layout();
                        self.eaten.set(true);
                        return w.composition.EndComposition(ec);
                    }
                    Key::Navigate(delta) => {
                        w.pending.select(delta);
                        self.state.word.replace(Some(w));
                        self.eaten.set(true);
                        return Ok(());
                    }
                    Key::Commit | Key::Pick(_) | Key::Boundary(_) => {
                        let selected = if let Key::Pick(index) = self.key {
                            Some(index)
                        } else {
                            None
                        };
                        let suffix = if let Key::Boundary(c) = self.key {
                            Some(c)
                        } else {
                            None
                        };
                        if let Some((top, is_arabic)) = w
                            .pending
                            .chosen(selected)
                            .or_else(|| suffix.map(|_| (w.text.clone(), false)))
                        {
                            let Word {
                                ctx: _,
                                composition,
                                text: raw_text,
                                pending,
                            } = w;
                            drop(pending);
                            let range = composition.GetRange()?;
                            let mut written = top.clone();
                            if let Some(c) = suffix {
                                let out_ch = if is_arabic && crate::config::arabic_punctuation() {
                                    crate::engine::map_arabic_punct_char(c)
                                } else {
                                    c
                                };
                                written.push(out_ch);
                            }
                            range.SetText(ec, 0, &written.encode_utf16().collect::<Vec<_>>())?;
                            // Consume Enter, Tab, Pick, and Boundary completely so host apps
                            // (e.g. Chrome Search, Discord) never receive a duplicate Enter/Tab.
                            self.eaten.set(true);
                            let fallback_end = range.Clone().ok();
                            caret(ctx, ec, range)?;
                            if is_arabic
                                && !top.contains(char::is_whitespace)
                                && field == Field::Normal
                                && selected.is_some()
                                && crate::config::number("Personal", 0) != 0
                                && crate::config::number("Learn", 0) != 0
                            {
                                if let Some(worker) = self.state.worker.borrow().as_ref() {
                                    worker.learn(&raw_text, &top);
                                }
                            }
                            let history = self.state.prev_arabic.take();
                            if is_arabic && suffix.is_none_or(|c| c == ' ') {
                                let next = if crate::config::enabled("Sentence") {
                                    let old = history
                                        .as_ref()
                                        .filter(|(c, _)| c == ctx)
                                        .map(|(_, s)| s.as_str())
                                        .unwrap_or_default();
                                    recent_words(old, &top)
                                } else {
                                    top.clone()
                                };
                                self.state.prev_arabic.replace(Some((ctx.clone(), next)));
                            }
                            composition.EndComposition(ec)?;
                            self.state.unadvise_layout();
                            if top != raw_text {
                                let mut original = raw_text;
                                if let Some(c) = suffix {
                                    original.push(c);
                                }
                                let end = selection(ctx, ec).ok().or(fallback_end);
                                let window = crate::popup::editor_window(ctx);
                                self.state.set_undo(Conversion {
                                    context: ctx.clone(),
                                    window,
                                    end,
                                    written,
                                    original,
                                });
                            }
                            return Ok(());
                        }

                        return w.composition.EndComposition(ec);
                    }
                    Key::Back => {
                        w.text.pop();
                    }
                    Key::Type(c) if w.text.len() < crate::LIMIT => w.text.push(c),
                    _ => return w.composition.EndComposition(ec),
                }
                let range = w.composition.GetRange()?;
                range.SetText(ec, 0, &w.text.encode_utf16().collect::<Vec<_>>())?;
                self.eaten.set(true);
                if w.text.is_empty() {
                    self.state.unadvise_layout();
                    return w.composition.EndComposition(ec);
                }
                let prev_anchor = w.pending.exact_origin();
                let comp_range = w.composition.GetRange().ok();
                caret(ctx, ec, range)?;
                w.pending = self.popup(ec, comp_range.as_ref(), prev_anchor, &w.text, field)?;
                self.state.word.replace(Some(w));
            } else if let Key::Type(ch) = self.key {
                let range = ctx
                    .cast::<ITfInsertAtSelection>()
                    .and_then(|insert| insert.InsertTextAtSelection(ec, TF_IAS_QUERYONLY, &[]))
                    .or_else(|_| sel.Clone())?;
                let sink: ITfCompositionSink = Termination(Rc::downgrade(&self.state)).into();
                let composition = ctx
                    .cast::<ITfContextComposition>()?
                    .StartComposition(ec, &range, &sink)?;
                let range = composition.GetRange()?;
                if let Err(error) = range.SetText(ec, 0, &[ch as u16]) {
                    composition.EndComposition(ec)?;
                    return Err(error);
                }
                self.eaten.set(true);
                let comp_range = composition.GetRange().ok();
                caret(ctx, ec, range)?;
                let text = ch.to_string();
                let pending = self.popup(ec, comp_range.as_ref(), None, &text, field)?;
                self.state.word.replace(Some(Word {
                    ctx: ctx.clone(),
                    composition,
                    text,
                    pending,
                }));
            }
            Ok(())
        }
    }
}
#[test]
fn franco_and_boundaries() {
    assert_eq!(decode(0x33, false, false, false), Some(Key::Type('3')));
    assert_eq!(decode(0x41, true, false, false), Some(Key::Type('A')));
    assert_eq!(decode(0x20, false, false, true), Some(Key::Boundary(' ')));
    assert_eq!(decode(0x20, false, false, false), None);
    assert_eq!(decode(0x12, false, false, true), None);
}

#[test]
fn protected_input_scopes_are_blocked() {
    assert!(is_protected_input_scope(IS_PASSWORD));
    assert!(is_protected_input_scope(IS_PRIVATE));
    assert!(is_protected_input_scope(IS_NUMERIC_PASSWORD));
    assert!(is_protected_input_scope(IS_NUMERIC_PIN));
    assert!(is_protected_input_scope(IS_ALPHANUMERIC_PIN));
    assert!(is_protected_input_scope(IS_ALPHANUMERIC_PIN_SET));
    assert!(!is_protected_input_scope(IS_DEFAULT));
    assert!(!is_protected_input_scope(IS_SEARCH));
}

#[test]
fn undo_utf16_matches_nbsp_and_exact_text() {
    let ascii: Vec<u16> = "إزيك ".encode_utf16().collect();
    let nbsp: Vec<u16> = "إزيك\u{00A0}".encode_utf16().collect();
    let other: Vec<u16> = "ازيك ".encode_utf16().collect();
    let bidi: Vec<u16> = "abc\u{200F}إزيك\u{00A0}\u{200F}".encode_utf16().collect();
    assert!(utf16_matches_written("إزيك ", &ascii));
    assert!(utf16_matches_written("إزيك ", &nbsp));
    assert!(!utf16_matches_written("إزيك ", &other));
    assert!(!utf16_matches_written("إزيك ", &ascii[..ascii.len() - 1]));
    assert_eq!(find_bidi_suffix_start("إزيك ", &bidi), Some(4));
}

#[test]
#[ignore = "Requires interactive Windows TSF desktop session (100% offline, zero external engine)"]
fn private_document() {
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok().unwrap();
        let mgr: ITfThreadMgr =
            CoCreateInstance(&CLSID_TF_ThreadMgr, None, CLSCTX_INPROC_SERVER).unwrap();
        mgr.Activate().unwrap();

        use windows::Win32::{System::LibraryLoader::*, UI::WindowsAndMessaging::*};
        let _rich = LoadLibraryExW(w!("msftedit.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).unwrap();
        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            w!("RICHEDIT50W"),
            w!(""),
            WS_POPUP | WS_VISIBLE | WINDOW_STYLE(ES_MULTILINE as u32),
            70,
            70,
            400,
            100,
            None,
            None,
            None,
            None,
        )
        .unwrap();
        let style = SendMessageW(
            hwnd,
            WM_USER + 204,
            Some(WPARAM(0x10000)),
            Some(LPARAM(0x10000)),
        );
        assert_ne!(style.0 & 0x10000, 0);
        let _ = SetFocus(Some(hwnd));
        assert_eq!(GetFocus(), hwnd);
        let mut msg = MSG::default();
        while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
            DispatchMessageW(&msg);
        }
        let doc = mgr.GetFocus().unwrap();
        let ctx = doc.GetTop().unwrap();
        let service = ComObject::new(Service::default());
        service.tid.set(
            mgr.cast::<ITfClientId>()
                .unwrap()
                .GetClientId(&SERVICE)
                .unwrap(),
        );
        service.state.worker.replace(Some(Worker::start().unwrap()));
        service.state.client.set(service.tid.get());
        std::thread::sleep(std::time::Duration::from_millis(80));
        for c in "ezayak".chars() {
            assert!(service.edit(&ctx, Key::Type(c)).unwrap());
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert!(service.edit(&ctx, Key::Boundary(' ')).unwrap());

        let mut text = [0; 128];
        let length = GetWindowTextW(hwnd, &mut text);
        assert_eq!(String::from_utf16_lossy(&text[..length as usize]), "إزيك ");
        assert!(service.edit(&ctx, Key::Undo(true)).unwrap());
        let length = GetWindowTextW(hwnd, &mut text);
        assert_eq!(
            String::from_utf16_lossy(&text[..length as usize]),
            "ezayak "
        );
        assert!(service.edit(&ctx, Key::English).unwrap());
        assert!(service.edit(&ctx, Key::Literal('X')).unwrap());
        let length = GetWindowTextW(hwnd, &mut text);
        assert_eq!(
            String::from_utf16_lossy(&text[..length as usize]),
            "ezayak X"
        );
        service.end_word();

        let sink: ITfKeyEventSink = service.to_interface();

        // 1. Verify Enter key consumption (prevents Chrome/Search submission on candidate commit!)
        SetWindowTextW(hwnd, w!("")).unwrap();
        for c in "ezayak".chars() {
            assert!(service.edit(&ctx, Key::Type(c)).unwrap());
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        // Enter during active composition MUST be eaten on TestKeyDown, KeyDown, KeyRepeat, TestKeyUp, KeyUp
        assert!(
            sink.OnTestKeyDown(&ctx, WPARAM(13), LPARAM(1))
                .unwrap()
                .as_bool()
        );
        assert!(
            sink.OnKeyDown(&ctx, WPARAM(13), LPARAM(1))
                .unwrap()
                .as_bool()
        );
        // Held Enter key-repeat (bit 30 set) MUST still be eaten until KeyUp
        let repeat_lparam = LPARAM((1isize << 30) | 1);
        assert!(
            sink.OnTestKeyDown(&ctx, WPARAM(13), repeat_lparam)
                .unwrap()
                .as_bool()
        );
        assert!(
            sink.OnKeyDown(&ctx, WPARAM(13), repeat_lparam)
                .unwrap()
                .as_bool()
        );
        assert!(
            sink.OnTestKeyUp(&ctx, WPARAM(13), LPARAM(1))
                .unwrap()
                .as_bool()
        );
        assert!(sink.OnKeyUp(&ctx, WPARAM(13), LPARAM(1)).unwrap().as_bool());
        let length = GetWindowTextW(hwnd, &mut text);
        assert_eq!(String::from_utf16_lossy(&text[..length as usize]), "إزيك");
        // Fresh Enter AFTER composition ended MUST pass through to the app normally!
        assert!(
            !sink
                .OnTestKeyDown(&ctx, WPARAM(13), LPARAM(1))
                .unwrap()
                .as_bool()
        );

        // 2. Verify Tab commits candidate and consumes Tab (no focus jump!)
        SetWindowTextW(hwnd, w!("")).unwrap();
        for c in "ezayak".chars() {
            assert!(service.edit(&ctx, Key::Type(c)).unwrap());
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert!(
            sink.OnTestKeyDown(&ctx, WPARAM(9), LPARAM(1))
                .unwrap()
                .as_bool()
        );
        assert!(
            sink.OnKeyDown(&ctx, WPARAM(9), LPARAM(1))
                .unwrap()
                .as_bool()
        );
        assert!(
            sink.OnTestKeyUp(&ctx, WPARAM(9), LPARAM(1))
                .unwrap()
                .as_bool()
        );
        assert!(sink.OnKeyUp(&ctx, WPARAM(9), LPARAM(1)).unwrap().as_bool());
        let length = GetWindowTextW(hwnd, &mut text);
        assert_eq!(String::from_utf16_lossy(&text[..length as usize]), "إزيك");
        assert!(
            !sink
                .OnTestKeyDown(&ctx, WPARAM(9), LPARAM(1))
                .unwrap()
                .as_bool()
        );

        // 3. Verify Escape cancels composition keeping raw Latin and consumes Esc
        SetWindowTextW(hwnd, w!("")).unwrap();
        for c in "ezayak".chars() {
            assert!(service.edit(&ctx, Key::Type(c)).unwrap());
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert!(
            sink.OnTestKeyDown(&ctx, WPARAM(27), LPARAM(1))
                .unwrap()
                .as_bool()
        );
        assert!(
            sink.OnKeyDown(&ctx, WPARAM(27), LPARAM(1))
                .unwrap()
                .as_bool()
        );
        assert!(
            sink.OnTestKeyUp(&ctx, WPARAM(27), LPARAM(1))
                .unwrap()
                .as_bool()
        );
        assert!(sink.OnKeyUp(&ctx, WPARAM(27), LPARAM(1)).unwrap().as_bool());
        let length = GetWindowTextW(hwnd, &mut text);
        assert_eq!(String::from_utf16_lossy(&text[..length as usize]), "ezayak");
        assert!(
            !sink
                .OnTestKeyDown(&ctx, WPARAM(27), LPARAM(1))
                .unwrap()
                .as_bool()
        );

        // 4. Verify Ctrl+A/C/V/X/Z shortcuts pass through untouched
        let mut original = [0u8; 256];
        GetKeyboardState(&mut original).unwrap();
        let mut control = original;
        control[VK_CONTROL.0 as usize] = 0x80;
        assert!(service.edit(&ctx, Key::Type('a')).unwrap());
        SetKeyboardState(&control).unwrap();
        let accepted =
            [65, 67, 86, 88, 90].map(|key| sink.OnTestKeyDown(&ctx, WPARAM(key), LPARAM(1)));
        SetKeyboardState(&original).unwrap();
        for result in accepted {
            assert!(!result.unwrap().as_bool());
        }
        assert!(service.state.word.borrow().is_none());
        drop(sink);

        // 5. Verify keyboard Down + Enter and mouse click on second candidate preserve focus
        for mouse in [false, true] {
            SetWindowTextW(hwnd, w!("")).unwrap();
            for c in "ezayak".chars() {
                assert!(service.edit(&ctx, Key::Type(c)).unwrap());
                std::thread::sleep(std::time::Duration::from_millis(25));
                while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                    DispatchMessageW(&msg);
                }
            }
            let menu = FindWindowW(w!("Araglyph.Menu.DBCC6B67"), w!("Araglyph")).unwrap();
            assert!(IsWindowVisible(menu).as_bool());
            assert_eq!(GetFocus(), hwnd);
            if mouse {
                let dpi = windows::Win32::UI::HiDpi::GetDpiForWindow(hwnd).max(96) as i32;
                let size = crate::config::number("CandidateSize", 16).clamp(14, 36) as i32;
                let pad = (6 * dpi / 96).max(4);
                let row = (size + 16) * dpi / 96;
                let second_row_y = pad + row + row / 2;
                SendMessageW(
                    menu,
                    WM_LBUTTONDOWN,
                    None,
                    Some(LPARAM((second_row_y as isize) << 16)),
                );
            } else {
                assert!(service.edit(&ctx, Key::Navigate(1)).unwrap());
                assert!(service.edit(&ctx, Key::Commit).unwrap());
            }
            assert_eq!(GetFocus(), hwnd);
            let length = GetWindowTextW(hwnd, &mut text);
            assert_eq!(String::from_utf16_lossy(&text[..length as usize]), "ازيك");
        }

        // 6. Verify Up from top candidate selects pinned raw English/Latin word + Space commits Latin
        SetWindowTextW(hwnd, w!("")).unwrap();
        for c in "ezayak".chars() {
            assert!(service.edit(&ctx, Key::Type(c)).unwrap());
            std::thread::sleep(std::time::Duration::from_millis(25));
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                DispatchMessageW(&msg);
            }
        }
        assert!(service.edit(&ctx, Key::Navigate(-1)).unwrap());
        assert!(service.edit(&ctx, Key::Boundary(' ')).unwrap());
        let length = GetWindowTextW(hwnd, &mut text);
        assert_eq!(
            String::from_utf16_lossy(&text[..length as usize]),
            "ezayak "
        );

        // 7. Verify context-aware phrase ("saba7 el5eir" -> "صباح الخير ") & Arabic punctuation
        SetWindowTextW(hwnd, w!("")).unwrap();
        for c in "saba7".chars() {
            assert!(service.edit(&ctx, Key::Type(c)).unwrap());
        }
        assert!(service.edit(&ctx, Key::Boundary(' ')).unwrap());
        for c in "el5eir".chars() {
            assert!(service.edit(&ctx, Key::Type(c)).unwrap());
        }
        assert!(service.edit(&ctx, Key::Boundary('?')).unwrap());
        let length = GetWindowTextW(hwnd, &mut text);
        let expected_punct = if crate::config::arabic_punctuation() {
            "صباح الخير؟"
        } else {
            "صباح الخير?"
        };
        assert_eq!(
            String::from_utf16_lossy(&text[..length as usize]),
            expected_punct
        );

        SendMessageW(hwnd, 0x00cc, Some(WPARAM(42)), None);
        assert_ne!(SendMessageW(hwnd, 0x00d2, None, None).0, 0);
        assert!(!service.edit(&ctx, Key::Type('x')).unwrap());
        DestroyWindow(hwnd).unwrap();
        mgr.Deactivate().unwrap();
        drop((service, ctx, doc, mgr));
        CoUninitialize();
    }
}

#[implement(ITfThreadMgr, ITfKeystrokeMgr)]
struct HeadlessHost {
    advised_tid: Cell<u32>,
    advised_foreground: Cell<bool>,
    sink: RefCell<Option<ITfKeyEventSink>>,
}

impl ITfThreadMgr_Impl for HeadlessHost_Impl {
    fn Activate(&self) -> Result<u32> {
        Err(E_NOTIMPL.into())
    }
    fn Deactivate(&self) -> Result<()> {
        Err(E_NOTIMPL.into())
    }
    fn CreateDocumentMgr(&self) -> Result<ITfDocumentMgr> {
        Err(E_NOTIMPL.into())
    }
    fn EnumDocumentMgrs(&self) -> Result<IEnumTfDocumentMgrs> {
        Err(E_NOTIMPL.into())
    }
    fn GetFocus(&self) -> Result<ITfDocumentMgr> {
        Err(E_NOTIMPL.into())
    }
    fn SetFocus(&self, _: Ref<ITfDocumentMgr>) -> Result<()> {
        Err(E_NOTIMPL.into())
    }
    fn AssociateFocus(&self, _: HWND, _: Ref<ITfDocumentMgr>) -> Result<ITfDocumentMgr> {
        Err(E_NOTIMPL.into())
    }
    fn IsThreadFocus(&self) -> Result<BOOL> {
        Ok(true.into())
    }
    fn GetFunctionProvider(&self, _: *const GUID) -> Result<ITfFunctionProvider> {
        Err(E_NOTIMPL.into())
    }
    fn EnumFunctionProviders(&self) -> Result<IEnumTfFunctionProviders> {
        Err(E_NOTIMPL.into())
    }
    fn GetGlobalCompartment(&self) -> Result<ITfCompartmentMgr> {
        Err(E_NOTIMPL.into())
    }
}

impl ITfKeystrokeMgr_Impl for HeadlessHost_Impl {
    fn AdviseKeyEventSink(
        &self,
        tid: u32,
        psink: Ref<ITfKeyEventSink>,
        fforeground: BOOL,
    ) -> Result<()> {
        if tid == 0 {
            return Err(E_INVALIDARG.into());
        }
        let sink = psink.ok()?.clone();
        self.advised_tid.set(tid);
        self.advised_foreground.set(fforeground.as_bool());
        self.sink.replace(Some(sink));
        Ok(())
    }
    fn UnadviseKeyEventSink(&self, tid: u32) -> Result<()> {
        if self.advised_tid.get() != tid {
            return Err(E_INVALIDARG.into());
        }
        self.advised_tid.set(0);
        self.sink.take();
        Ok(())
    }
    fn GetForeground(&self) -> Result<GUID> {
        Ok(SERVICE)
    }
    fn TestKeyDown(&self, _: WPARAM, _: LPARAM) -> Result<BOOL> {
        Err(E_NOTIMPL.into())
    }
    fn TestKeyUp(&self, _: WPARAM, _: LPARAM) -> Result<BOOL> {
        Err(E_NOTIMPL.into())
    }
    fn KeyDown(&self, _: WPARAM, _: LPARAM) -> Result<BOOL> {
        Err(E_NOTIMPL.into())
    }
    fn KeyUp(&self, _: WPARAM, _: LPARAM) -> Result<BOOL> {
        Err(E_NOTIMPL.into())
    }
    fn GetPreservedKey(&self, _: Ref<ITfContext>, _: *const TF_PRESERVEDKEY) -> Result<GUID> {
        Err(E_NOTIMPL.into())
    }
    fn IsPreservedKey(&self, _: *const GUID, _: *const TF_PRESERVEDKEY) -> Result<BOOL> {
        Ok(false.into())
    }
    fn PreserveKey(
        &self,
        _: u32,
        _: *const GUID,
        _: *const TF_PRESERVEDKEY,
        _: &PCWSTR,
        _: u32,
    ) -> Result<()> {
        Err(E_NOTIMPL.into())
    }
    fn UnpreserveKey(&self, _: *const GUID, _: *const TF_PRESERVEDKEY) -> Result<()> {
        Err(E_NOTIMPL.into())
    }
    fn SetPreservedKeyDescription(&self, _: *const GUID, _: &PCWSTR, _: u32) -> Result<()> {
        Err(E_NOTIMPL.into())
    }
    fn GetPreservedKeyDescription(&self, _: *const GUID) -> Result<BSTR> {
        Err(E_NOTIMPL.into())
    }
    fn SimulatePreservedKey(&self, _: Ref<ITfContext>, _: *const GUID) -> Result<BOOL> {
        Ok(false.into())
    }
}

/// The installer has no focused document. Check the real TSF document stack and
/// the registered TIP's sink lifecycle without requesting desktop activation.
pub fn verify_tip_headless(tip: &ITfTextInputProcessorEx) -> Result<()> {
    use crate::maintenance::step;
    unsafe {
        let mgr: ITfThreadMgr = step(
            "CoCreateInstance(ThreadMgr)",
            CoCreateInstance(&CLSID_TF_ThreadMgr, None, CLSCTX_INPROC_SERVER),
        )?;
        let thread_id = step("ThreadMgr.Activate", mgr.Activate())?;
        let result = (|| -> Result<()> {
            let client: ITfClientId = step("QueryInterface(ITfClientId)", mgr.cast())?;
            let id = step("GetClientId(Araglyph)", client.GetClientId(&SERVICE))?;
            let doc = step("CreateDocumentMgr", mgr.CreateDocumentMgr())?;
            let mut context = None;
            let mut cookie = 0;
            step(
                "CreateContext",
                doc.CreateContext(thread_id, 0, None, &mut context, &mut cookie),
            )?;
            let ctx = context.ok_or_else(|| Error::new(E_POINTER, "Missing TSF context"))?;
            step("DocumentMgr.Push", doc.Push(&ctx))?;
            let top = step("DocumentMgr.GetTop", doc.GetTop());
            let popped = step("DocumentMgr.Pop", doc.Pop(TF_POPF_ALL));
            if top? != ctx {
                return Err(Error::new(
                    HRESULT(0x8004a710u32 as i32),
                    "TSF context mismatch",
                ));
            }
            popped?;

            // Only Windows may attach a foreground sink to the desktop. Use a
            // private keystroke manager to inspect the TIP's subscription.
            let host = ComObject::new(HeadlessHost {
                advised_tid: Cell::new(0),
                advised_foreground: Cell::new(false),
                sink: RefCell::new(None),
            });
            let host_mgr: ITfThreadMgr = host.to_interface();
            step("TIP.ActivateEx", tip.ActivateEx(&host_mgr, id, 0))?;
            let subscribed = host.advised_tid.get() == id
                && host.advised_foreground.get()
                && host.sink.borrow().is_some();
            step("TIP.Deactivate", tip.Deactivate())?;
            if !subscribed || host.advised_tid.get() != 0 || host.sink.borrow().is_some() {
                return Err(Error::new(
                    HRESULT(0x8004a711u32 as i32),
                    "Key sink lifecycle mismatch",
                ));
            }
            Ok(())
        })();
        let stopped = step("ThreadMgr.Deactivate", mgr.Deactivate());
        result.and(stopped)
    }
}

#[test]
fn windowless_activation() {
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok().unwrap();
        let tip: ITfTextInputProcessorEx = Service::new_tracked().into();
        verify_tip_headless(&tip).unwrap();
        drop(tip);
        CoUninitialize();
    }
}

// RichEdit needs its own document and edit sessions. Never link this path into setup.
#[cfg(test)]
fn verify_richedit(tip: &ITfTextInputProcessorEx) -> Result<()> {
    use std::time::{Duration, Instant};
    use windows::Win32::{System::LibraryLoader::*, UI::WindowsAndMessaging::*};

    let pump = |ms: u64| {
        let start = Instant::now();
        unsafe {
            while start.elapsed() < Duration::from_millis(ms) {
                let mut msg = MSG::default();
                while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                    DispatchMessageW(&msg);
                }
                std::thread::sleep(Duration::from_millis(2));
            }
        }
    };

    unsafe {
        let mgr: ITfThreadMgr = CoCreateInstance(&CLSID_TF_ThreadMgr, None, CLSCTX_INPROC_SERVER)?;
        let thread_tid = mgr.Activate()?;
        let service_tid = mgr.cast::<ITfClientId>()?.GetClientId(&SERVICE)?;

        let host = ComObject::new(HeadlessHost {
            advised_tid: Cell::new(0),
            advised_foreground: Cell::new(false),
            sink: RefCell::new(None),
        });
        let host_mgr: ITfThreadMgr = host.to_interface();
        tip.ActivateEx(&host_mgr, service_tid, 0)?;

        let sink = host
            .sink
            .borrow()
            .clone()
            .ok_or_else(|| Error::new(E_FAIL, "TIP did not advise an ITfKeyEventSink"))?;
        if !host.advised_foreground.get() {
            let _ = tip.Deactivate();
            let _ = mgr.Deactivate();
            return Err(Error::new(E_FAIL, "TIP did not advise foreground key sink"));
        }

        LoadLibraryExW(w!("msftedit.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32)?;
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            w!("RICHEDIT50W"),
            w!(""),
            WS_POPUP | WINDOW_STYLE(ES_MULTILINE as u32),
            -32000,
            -32000,
            400,
            100,
            None,
            None,
            None,
            None,
        )?;

        // RichEdit uses this thread's keyboard state. Never inherit the
        // caller's Caps Lock or held shortcuts in the test fixture.
        let mut initial = [0u8; 256];
        GetKeyboardState(&mut initial)?;
        let result = (|| -> Result<()> {
            SetKeyboardState(&[0; 256])?;
            if IsWindowVisible(hwnd).as_bool() {
                return Err(Error::new(
                    E_FAIL,
                    "Headless RichEdit window became visible",
                ));
            }
            let style = SendMessageW(
                hwnd,
                WM_USER + 204,
                Some(WPARAM(0x10000)),
                Some(LPARAM(0x10000)),
            );
            if style.0 & 0x10000 == 0 {
                return Err(Error::new(E_FAIL, "RichEdit did not enable TSF"));
            }

            // Ask RichEdit directly via WM_SETFOCUS to attach its ITfDocumentMgr
            // to this thread's ITfThreadMgr without showing any window or stealing OS focus.
            let _ = SendMessageW(hwnd, WM_SETFOCUS, None, None);
            pump(20);
            let doc = mgr.GetFocus()?;
            let ctx = doc.GetTop()?;

            // Allow the in-process worker thread to initialize the standalone engine.
            pump(60);

            let prepare = |keys: &[u8; 256]| -> Result<()> {
                // The installed DLL also checks physical modifiers. Wait
                // for release before sending a test event to its private sink.
                let start = Instant::now();
                while [VK_CONTROL, VK_MENU, VK_LWIN, VK_RWIN]
                    .iter()
                    .any(|key| GetAsyncKeyState(key.0 as i32) < 0)
                {
                    if start.elapsed() >= Duration::from_secs(2) {
                        return Err(Error::new(
                            E_UNEXPECTED,
                            "Desktop modifier active during isolated input test",
                        ));
                    }
                    std::thread::sleep(Duration::from_millis(10));
                }
                SetKeyboardState(keys)
            };
            // 1. Verify Enter commits "إزيك" AND consumes Enter completely.
            for &c in b"EZAYAK" {
                prepare(&[0; 256])?;
                let w = WPARAM(c as usize);
                if !sink.OnTestKeyDown(&ctx, w, LPARAM(1))?.as_bool() {
                    return Err(Error::new(
                        HRESULT(0x8004a702u32 as i32),
                        "Key sink rejected input character",
                    ));
                }
                if !sink.OnKeyDown(&ctx, w, LPARAM(1))?.as_bool() {
                    return Err(Error::new(
                        HRESULT(0x8004a703u32 as i32),
                        "Key sink did not consume input character",
                    ));
                }
                let _ = sink.OnTestKeyUp(&ctx, w, LPARAM(1));
                let _ = sink.OnKeyUp(&ctx, w, LPARAM(1));
                pump(10);
            }
            prepare(&[0; 256])?;
            if !sink.OnTestKeyDown(&ctx, WPARAM(13), LPARAM(1))?.as_bool()
                || !sink.OnKeyDown(&ctx, WPARAM(13), LPARAM(1))?.as_bool()
                || !sink.OnTestKeyUp(&ctx, WPARAM(13), LPARAM(1))?.as_bool()
                || !sink.OnKeyUp(&ctx, WPARAM(13), LPARAM(1))?.as_bool()
            {
                return Err(Error::new(
                    HRESULT(0x8004a706u32 as i32),
                    "Enter key was not consumed during candidate commit",
                ));
            }

            let mut text = [0u16; 64];
            let n = GetWindowTextW(hwnd, &mut text);
            if String::from_utf16_lossy(&text[..n as usize]) != "إزيك" {
                return Err(Error::new(
                    HRESULT(0x8004a704u32 as i32),
                    "Unexpected RichEdit Enter commit result",
                ));
            }

            // Exercise the real key sink using modifier state on this thread only.
            let undo = |alt: bool, expected: &str| -> Result<()> {
                let mut saved = [0u8; 256];
                GetKeyboardState(&mut saved)?;
                let mut keys = saved;
                keys[VK_CONTROL.0 as usize] = 0x80;
                keys[VK_MENU.0 as usize] = if alt { 0x80 } else { 0 };
                let key = WPARAM(if alt {
                    crate::config::number("UndoKey", 85) as usize
                } else {
                    90
                });
                prepare(&keys)?;
                let routed = (|| -> Result<()> {
                    let _ = sink.OnTestKeyDown(&ctx, WPARAM(17), LPARAM(1))?;
                    if alt {
                        let _ = sink.OnTestKeyDown(&ctx, WPARAM(18), LPARAM(1))?;
                    }
                    let chord = if alt { "configured undo" } else { "Ctrl+Z" };
                    let check = |ok: bool, stage: &str| -> Result<()> {
                        if !ok {
                            let modifiers = GetKeyState(VK_CONTROL.0 as i32) < 0
                                && (GetKeyState(VK_MENU.0 as i32) < 0) == alt;
                            return Err(Error::new(
                                E_UNEXPECTED,
                                format!(
                                    "{chord} failed at {stage}, test modifiers intact={modifiers}"
                                ),
                            ));
                        }
                        Ok(())
                    };
                    check(
                        sink.OnTestKeyDown(&ctx, key, LPARAM(1))?.as_bool(),
                        "OnTestKeyDown",
                    )?;
                    check(sink.OnKeyDown(&ctx, key, LPARAM(1))?.as_bool(), "OnKeyDown")?;
                    check(sink.OnKeyUp(&ctx, key, LPARAM(1))?.as_bool(), "OnKeyUp")?;
                    check(
                        !sink.OnTestKeyDown(&ctx, key, LPARAM(1))?.as_bool(),
                        "host passthrough",
                    )
                })();
                SetKeyboardState(&saved)?;
                let mut buf = [0u16; 64];
                let length = GetWindowTextW(hwnd, &mut buf);
                routed?;
                if !expected
                    .encode_utf16()
                    .eq(buf[..length as usize].iter().copied())
                {
                    return Err(Error::new(
                        E_UNEXPECTED,
                        "Undo routing or exact restoration failed",
                    ));
                }
                Ok(())
            };
            undo(true, "ezayak")?;
            if sink.OnTestKeyDown(&ctx, WPARAM(13), LPARAM(1))?.as_bool() {
                return Err(Error::new(
                    HRESULT(0x8004a707u32 as i32),
                    "Normal Enter outside composition was unexpectedly consumed",
                ));
            }

            // 2. Verify Space boundary commit -> "إزيك "
            SetWindowTextW(hwnd, w!(""))?;
            for &c in b"EZAYAK " {
                prepare(&[0; 256])?;
                let w = WPARAM(c as usize);
                if !sink.OnTestKeyDown(&ctx, w, LPARAM(1))?.as_bool()
                    || !sink.OnKeyDown(&ctx, w, LPARAM(1))?.as_bool()
                {
                    return Err(Error::new(
                        HRESULT(0x8004a703u32 as i32),
                        "Unexpected key routing on space test",
                    ));
                }
                let _ = sink.OnTestKeyUp(&ctx, w, LPARAM(1));
                let _ = sink.OnKeyUp(&ctx, w, LPARAM(1));
                pump(10);
            }
            let n = GetWindowTextW(hwnd, &mut text);
            if String::from_utf16_lossy(&text[..n as usize]) != "إزيك " {
                return Err(Error::new(
                    HRESULT(0x8004a704u32 as i32),
                    "Unexpected RichEdit Space result",
                ));
            }
            undo(false, "ezayak ")?;
            if sink.OnTestKeyDown(&ctx, WPARAM(32), LPARAM(1))?.as_bool() {
                return Err(Error::new(
                    E_UNEXPECTED,
                    "Space consumed outside composition",
                ));
            }
            SetWindowTextW(hwnd, w!(""))?;
            for &c in b"EZAYAK" {
                prepare(&[0; 256])?;
                let key = WPARAM(c as usize);
                if !sink.OnKeyDown(&ctx, key, LPARAM(1))?.as_bool() {
                    return Err(Error::new(E_UNEXPECTED, "Punctuation composition failed"));
                }
                let _ = sink.OnKeyUp(&ctx, key, LPARAM(1))?;
            }
            prepare(&[0; 256])?;
            let comma = WPARAM(188);
            if !sink.OnKeyDown(&ctx, comma, LPARAM(1))?.as_bool() {
                return Err(Error::new(E_UNEXPECTED, "Comma commit failed"));
            }
            let _ = sink.OnKeyUp(&ctx, comma, LPARAM(1))?;
            undo(false, "ezayak,")?;

            // Exercise Ctrl shortcuts while composing on this test thread only.
            prepare(&[0; 256])?;
            if !sink.OnKeyDown(&ctx, WPARAM(65), LPARAM(1))?.as_bool() {
                return Err(Error::new(E_UNEXPECTED, "Cannot begin shortcut check"));
            }
            if !sink.OnKeyUp(&ctx, WPARAM(65), LPARAM(1))?.as_bool() {
                return Err(Error::new(E_UNEXPECTED, "Character key-up leaked"));
            }
            let mut original = [0u8; 256];
            GetKeyboardState(&mut original)?;
            let mut control = original;
            control[VK_CONTROL.0 as usize] = 0x80;
            prepare(&control)?;
            let results =
                [65, 67, 86, 88, 90].map(|key| sink.OnTestKeyDown(&ctx, WPARAM(key), LPARAM(1)));
            SetKeyboardState(&original)?;
            for result in results {
                if result?.as_bool() {
                    return Err(Error::new(E_UNEXPECTED, "Host shortcut consumed"));
                }
            }

            let compartments: ITfCompartmentMgr = ctx.cast()?;
            for key in [
                GUID_COMPARTMENT_KEYBOARD_DISABLED,
                GUID_COMPARTMENT_EMPTYCONTEXT,
            ] {
                let compartment = compartments.GetCompartment(&key)?;
                compartment.SetValue(thread_tid, &VARIANT::from(1i32))?;
                let blocked = sink.OnKeyDown(&ctx, WPARAM(88), LPARAM(1));
                compartment.SetValue(thread_tid, &VARIANT::from(0i32))?;
                if blocked?.as_bool() {
                    return Err(Error::new(
                        E_UNEXPECTED,
                        "Disabled text context accepted input",
                    ));
                }
            }
            SendMessageW(hwnd, 0x00cc, Some(WPARAM(42)), None);
            if SendMessageW(hwnd, 0x00d2, None, None).0 == 0
                || sink.OnKeyDown(&ctx, WPARAM(88), LPARAM(1))?.as_bool()
            {
                return Err(Error::new(E_UNEXPECTED, "Masked edit protection failed"));
            }
            Ok(())
        })();

        let restored = SetKeyboardState(&initial);
        let deact = tip.Deactivate();
        let _ = DestroyWindow(hwnd);
        let _ = mgr.Deactivate();
        result?;
        restored?;
        deact?;
        if host.advised_tid.get() != 0 {
            return Err(Error::new(E_FAIL, "TIP did not unadvise key event sink"));
        }
        Ok(())
    }
}

#[test]
#[ignore = "Requires an installed Araglyph COM service"]
fn installed_richedit() {
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok().unwrap();
        let tip: ITfTextInputProcessorEx =
            CoCreateInstance(&SERVICE, None, CLSCTX_INPROC_SERVER).unwrap();
        verify_richedit(&tip).unwrap();
        drop(tip);
        CoUninitialize();
    }
}

#[test]
fn headless_hidden_richedit_probe() {
    use windows::Win32::UI::WindowsAndMessaging::FindWindowW;
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok().unwrap();
        let tip: ITfTextInputProcessorEx = Service::new_tracked().into();
        verify_richedit(&tip).unwrap();
        assert!(FindWindowW(w!("Araglyph.Menu.DBCC6B67"), w!("Araglyph")).is_err());
        drop(tip);
        CoUninitialize();
    }
}

#[test]
fn isolated_optional_features_richedit() {
    use std::time::{Duration, Instant};
    use windows::Win32::{System::LibraryLoader::*, UI::WindowsAndMessaging::*};

    let _cfg_guard = crate::config::isolate_for_test();
    let prev_local = std::env::var_os("LOCALAPPDATA");
    let temp_root = std::env::temp_dir().join(format!(
        "araglyph-opt-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&temp_root).unwrap();
    unsafe {
        std::env::set_var("LOCALAPPDATA", &temp_root);
    }

    let outcome = (|| -> Result<()> {
        for &(name, _, _) in crate::config::FEATURES {
            crate::config::set(name, 1)?;
        }
        crate::vocabulary::write(&crate::vocabulary::parse_words(
            "D\t7abibi\tحبيبي\nS\tbrb\tراجع حالاً\n",
        )?)?;
        assert!(crate::vocabulary::has_local_backup());

        // 1. Modify a preference, then verify automatic local backup restores it safely.
        crate::config::set("CandidateSize", 24)?;
        assert_eq!(crate::config::number("CandidateSize", 16), 24);
        crate::vocabulary::restore_previous()?;
        assert_eq!(crate::config::number("CandidateSize", 16), 16);

        // 2. Modify vocabulary, then verify automatic local backup restores the removed custom word.
        crate::vocabulary::write(&crate::vocabulary::parse_words("S\tbrb\tراجع حالاً\n")?)?;
        assert!(!crate::vocabulary::read()?.contains_key(&('D', "7abibi".to_owned())));
        crate::vocabulary::restore_previous()?;
        assert_eq!(crate::config::number("CandidateSize", 16), 16);
        assert!(crate::vocabulary::read()?.contains_key(&('D', "7abibi".to_owned())));

        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
            let mgr: ITfThreadMgr =
                CoCreateInstance(&CLSID_TF_ThreadMgr, None, CLSCTX_INPROC_SERVER)?;
            let _thread_tid = mgr.Activate()?;
            let service_tid = mgr.cast::<ITfClientId>()?.GetClientId(&SERVICE)?;
            let tip: ITfTextInputProcessorEx = Service::new_tracked().into();
            let host = ComObject::new(HeadlessHost {
                advised_tid: Cell::new(0),
                advised_foreground: Cell::new(false),
                sink: RefCell::new(None),
            });
            let host_mgr: ITfThreadMgr = host.to_interface();
            tip.ActivateEx(&host_mgr, service_tid, 0)?;
            let sink = host.sink.borrow().clone().ok_or(E_FAIL)?;

            LoadLibraryExW(w!("msftedit.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32)?;
            let hwnd = CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                w!("RICHEDIT50W"),
                w!(""),
                WS_POPUP | WINDOW_STYLE(ES_MULTILINE as u32),
                -32000,
                -32000,
                400,
                100,
                None,
                None,
                None,
                None,
            )?;

            let pump = |ms: u64| {
                let start = Instant::now();
                while start.elapsed() < Duration::from_millis(ms) {
                    let mut msg = MSG::default();
                    while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                        DispatchMessageW(&msg);
                    }
                    std::thread::sleep(Duration::from_millis(2));
                }
            };

            let mut initial = [0u8; 256];
            GetKeyboardState(&mut initial)?;
            let run = (|| -> Result<()> {
                SetKeyboardState(&[0; 256])?;
                let _ = SendMessageW(
                    hwnd,
                    WM_USER + 204,
                    Some(WPARAM(0x10000)),
                    Some(LPARAM(0x10000)),
                );
                let _ = SendMessageW(hwnd, WM_SETFOCUS, None, None);
                pump(20);
                let doc = mgr.GetFocus()?;
                let ctx = doc.GetTop()?;
                pump(60);

                let press = |code: usize, ctrl_alt: bool, shift: bool| -> Result<()> {
                    let mut keys = [0u8; 256];
                    if ctrl_alt {
                        keys[VK_CONTROL.0 as usize] = 0x80;
                        keys[VK_MENU.0 as usize] = 0x80;
                    }
                    if shift {
                        keys[VK_SHIFT.0 as usize] = 0x80;
                    }
                    SetKeyboardState(&keys)?;
                    let w = WPARAM(code);
                    assert!(
                        sink.OnTestKeyDown(&ctx, w, LPARAM(1))?.as_bool(),
                        "OnTestKeyDown failed for vk={code}"
                    );
                    assert!(
                        sink.OnKeyDown(&ctx, w, LPARAM(1))?.as_bool(),
                        "OnKeyDown failed for vk={code}"
                    );
                    assert!(
                        sink.OnKeyUp(&ctx, w, LPARAM(1))?.as_bool(),
                        "OnKeyUp failed for vk={code}"
                    );
                    pump(12);
                    Ok(())
                };

                let mut text = [0u16; 128];
                let cases: &[(&[usize], &str)] = &[
                    // Smart English detection preserves English while keeping Franco "we" -> "و"
                    (
                        &[
                            b'M' as usize,
                            b'E' as usize,
                            b'E' as usize,
                            b'T' as usize,
                            b'I' as usize,
                            b'N' as usize,
                            b'G' as usize,
                            32,
                        ],
                        "meeting ",
                    ),
                    (&[b'W' as usize, b'E' as usize, 32], "و "),
                    // Automatic typo correction without corrupting valid morphological word
                    (
                        &[
                            b'E' as usize,
                            b'Z' as usize,
                            b'Y' as usize,
                            b'A' as usize,
                            b'A' as usize,
                            b'K' as usize,
                            32,
                        ],
                        "إزيك ",
                    ),
                    (
                        &[
                            b'W' as usize,
                            b'E' as usize,
                            b'L' as usize,
                            b'K' as usize,
                            b'E' as usize,
                            b'T' as usize,
                            b'A' as usize,
                            b'B' as usize,
                            32,
                        ],
                        "والكتاب ",
                    ),
                    // Personal shortcut expansion
                    (
                        &[b'B' as usize, b'R' as usize, b'B' as usize, 32],
                        "راجع حالاً ",
                    ),
                    // Sentence-aware multi-word ranking (even in Field::NoLearning RichEdit!)
                    (
                        &[
                            b'K' as usize,
                            b'O' as usize,
                            b'L' as usize,
                            32,
                            b'S' as usize,
                            b'A' as usize,
                            b'N' as usize,
                            b'A' as usize,
                            32,
                            b'W' as usize,
                            b'E' as usize,
                            b'N' as usize,
                            b'T' as usize,
                            b'A' as usize,
                            32,
                            b'T' as usize,
                            b'A' as usize,
                            b'Y' as usize,
                            b'E' as usize,
                            b'B' as usize,
                            32,
                        ],
                        "كل سنة وأنت طيب ",
                    ),
                    // Emoji suggestion via Horizontal Right-arrow (VK 39) + Enter (VK 13)
                    (
                        &[
                            b'M' as usize,
                            b'A' as usize,
                            b'B' as usize,
                            b'R' as usize,
                            b'O' as usize,
                            b'O' as usize,
                            b'K' as usize,
                            39,
                            13,
                        ],
                        "🎉",
                    ),
                ];
                for &(seq, expected) in cases {
                    SetWindowTextW(hwnd, w!(""))?;
                    for &vk in seq {
                        press(vk, false, false)?;
                    }
                    let n = GetWindowTextW(hwnd, &mut text);
                    assert_eq!(String::from_utf16_lossy(&text[..n as usize]), expected);
                }

                // Verify Ctrl+Alt+Z (UndoKey = 90) works with BOTH Left Alt and Right Alt,
                // as well as plain Ctrl+Z and NBSP normalization.
                crate::config::set("UndoKey", 90)?;
                for &(use_right_alt, suffix_vk, expected_arabic, expected_franco) in &[
                    (false, 32usize, "إزيك ", "ezayak "),
                    (true, 32usize, "إزيك ", "ezayak "),
                    (false, 13usize, "إزيك", "ezayak"),
                    (true, 13usize, "إزيك", "ezayak"),
                ] {
                    SetWindowTextW(hwnd, w!(""))?;
                    for &vk in &[
                        b'E' as usize,
                        b'Z' as usize,
                        b'A' as usize,
                        b'Y' as usize,
                        b'A' as usize,
                        b'K' as usize,
                        suffix_vk,
                    ] {
                        press(vk, false, false)?;
                    }
                    let n = GetWindowTextW(hwnd, &mut text);
                    assert_eq!(
                        String::from_utf16_lossy(&text[..n as usize]),
                        expected_arabic
                    );

                    // Simulate pressing Ctrl, then Alt (Left or Right), then Z
                    let mut keys = [0u8; 256];
                    keys[VK_CONTROL.0 as usize] = 0x80;
                    keys[VK_LCONTROL.0 as usize] = 0x80;
                    SetKeyboardState(&keys)?;
                    let _ = sink.OnTestKeyDown(&ctx, WPARAM(VK_CONTROL.0 as usize), LPARAM(1))?;
                    keys[VK_MENU.0 as usize] = 0x80;
                    if use_right_alt {
                        keys[VK_RMENU.0 as usize] = 0x80;
                    } else {
                        keys[VK_LMENU.0 as usize] = 0x80;
                    }
                    SetKeyboardState(&keys)?;
                    let _ = sink.OnTestKeyDown(&ctx, WPARAM(VK_MENU.0 as usize), LPARAM(1))?;
                    assert!(
                        sink.OnTestKeyDown(&ctx, WPARAM(VK_Z.0 as usize), LPARAM(1))?
                            .as_bool(),
                        "Ctrl+Alt+Z OnTestKeyDown failed (right_alt={use_right_alt})"
                    );
                    assert!(
                        sink.OnKeyDown(&ctx, WPARAM(VK_Z.0 as usize), LPARAM(1))?
                            .as_bool(),
                        "Ctrl+Alt+Z OnKeyDown failed (right_alt={use_right_alt})"
                    );
                    assert!(
                        sink.OnKeyUp(&ctx, WPARAM(VK_Z.0 as usize), LPARAM(1))?
                            .as_bool(),
                        "Ctrl+Alt+Z OnKeyUp failed (right_alt={use_right_alt})"
                    );
                    SetKeyboardState(&[0; 256])?;
                    pump(12);
                    let n = GetWindowTextW(hwnd, &mut text);
                    assert_eq!(
                        String::from_utf16_lossy(&text[..n as usize]),
                        expected_franco
                    );
                }

                // Verify OnPreservedKey directly restores both UNDO_ALT_KEY (Ctrl+Alt+Z)
                // and UNDO_CTRLZ_KEY (Ctrl+Z), as delivered by Windows TSF in WinUI 3 / browsers.
                for &guid in &[UNDO_ALT_KEY, UNDO_CTRLZ_KEY] {
                    SetWindowTextW(hwnd, w!(""))?;
                    for &vk in &[
                        b'E' as usize,
                        b'Z' as usize,
                        b'A' as usize,
                        b'Y' as usize,
                        b'A' as usize,
                        b'K' as usize,
                        32usize,
                    ] {
                        press(vk, false, false)?;
                    }
                    assert!(
                        sink.OnPreservedKey(&ctx, &guid)?.as_bool(),
                        "OnPreservedKey failed for undo"
                    );
                    let n = GetWindowTextW(hwnd, &mut text);
                    assert_eq!(String::from_utf16_lossy(&text[..n as usize]), "ezayak ");
                    // Second invocation after undo was consumed must pass through (false).
                    assert!(!sink.OnPreservedKey(&ctx, &guid)?.as_bool());
                }

                // Verify holding Backspace (auto-repeat bit 30 set) deletes through an open
                // Franco composition and immediately passes subsequent repeats through so all
                // preceding Arabic text can be deleted smoothly without lifting the key.
                SetWindowTextW(hwnd, w!(""))?;
                for &vk in &[
                    b'E' as usize,
                    b'Z' as usize,
                    b'A' as usize,
                    b'Y' as usize,
                    b'A' as usize,
                    b'K' as usize,
                    32usize,
                ] {
                    press(vk, false, false)?;
                }
                // Start a second open composition ("ab") after committed Arabic "إزيك "
                for &vk in &[b'A' as usize, b'B' as usize] {
                    press(vk, false, false)?;
                }
                let repeat_lparam = LPARAM((1isize << 30) | 1);
                // First Backspace deletes 'b' inside open composition (eaten)
                assert!(sink.OnTestKeyDown(&ctx, WPARAM(8), LPARAM(1))?.as_bool());
                assert!(sink.OnKeyDown(&ctx, WPARAM(8), LPARAM(1))?.as_bool());
                // Held repeat deletes 'a', closing the empty composition (eaten)
                assert!(sink.OnTestKeyDown(&ctx, WPARAM(8), repeat_lparam)?.as_bool());
                assert!(sink.OnKeyDown(&ctx, WPARAM(8), repeat_lparam)?.as_bool());
                // Subsequent held Backspace repeats MUST pass through (false) to delete Arabic text!
                assert!(
                    !sink.OnTestKeyDown(&ctx, WPARAM(8), repeat_lparam)?.as_bool(),
                    "Held Backspace repeat was swallowed after composition emptied"
                );
                assert!(
                    !sink.OnKeyDown(&ctx, WPARAM(8), repeat_lparam)?.as_bool(),
                    "Held Backspace OnKeyDown was swallowed after composition emptied"
                );
                // KeyUp after pass-through repeats MUST also pass through cleanly
                assert!(!sink.OnTestKeyUp(&ctx, WPARAM(8), LPARAM(1))?.as_bool());
                assert!(!sink.OnKeyUp(&ctx, WPARAM(8), LPARAM(1))?.as_bool());

                // Per-app pause/resume via Ctrl+Alt+F10 (VK 121)
                press(121, true, false)?;
                SetKeyboardState(&[0; 256])?;
                assert!(crate::config::app_paused());
                assert!(!sink.OnTestKeyDown(&ctx, WPARAM(65), LPARAM(1))?.as_bool());
                press(121, true, false)?;
                SetKeyboardState(&[0; 256])?;
                assert!(!crate::config::app_paused());
                assert!(sink.OnTestKeyDown(&ctx, WPARAM(65), LPARAM(1))?.as_bool());
                Ok(())
            })();

            let _ = SetKeyboardState(&initial);
            let _ = tip.Deactivate();
            let _ = DestroyWindow(hwnd);
            let _ = mgr.Deactivate();
            drop((sink, host, tip, mgr));
            CoUninitialize();
            run
        }
    })();

    unsafe {
        if let Some(prev) = prev_local {
            std::env::set_var("LOCALAPPDATA", prev);
        } else {
            std::env::remove_var("LOCALAPPDATA");
        }
    }
    let _ = std::fs::remove_dir_all(&temp_root);
    outcome.unwrap();
}
