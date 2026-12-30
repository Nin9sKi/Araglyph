//! Focus-preserving, DPI-aware Arabic candidate popup for the in-process TSF DLL.
//! Uses flicker-free offscreen double-buffering, GDI+ anti-aliased vector shapes,
//! Windows 11 DWM rounded corners & shadow, an always-visible pinned English/Latin
//! row at the bottom (in case Araglyph was left on), and shared `crate::design` tokens.

use std::{
    cell::{Cell, OnceCell, RefCell},
    collections::HashMap,
    rc::{Rc, Weak},
    sync::{
        OnceLock,
        mpsc::{Receiver, TryRecvError},
    },
};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::{Dwm::*, Gdi::*, GdiPlus as gp},
        System::{LibraryLoader::*, Variant::VARIANT},
        UI::{
            Accessibility::{AccessibleObjectFromWindow, IAccessible},
            Controls::WM_MOUSELEAVE,
            HiDpi::*,
            Input::{
                Ime::*,
                KeyboardAndMouse::{GetFocus, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent},
            },
            TextServices::*,
            WindowsAndMessaging::*,
        },
    },
    core::*,
};

thread_local! {
    static MENUS: RefCell<HashMap<usize, Weak<Menu>>> = RefCell::new(HashMap::new());
}

static GDIPLUS_INIT: OnceLock<bool> = OnceLock::new();

fn ensure_gdiplus() -> bool {
    *GDIPLUS_INIT.get_or_init(|| unsafe {
        let mut token = 0usize;
        let input = gp::GdiplusStartupInput {
            GdiplusVersion: 1,
            ..Default::default()
        };
        gp::GdiplusStartup(&mut token, &input, std::ptr::null_mut()) == gp::Ok
    })
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Anchor {
    Exact(RECT),
    Fallback(RECT),
}

impl Anchor {
    fn rect(self) -> RECT {
        match self {
            Self::Exact(r) | Self::Fallback(r) => r,
        }
    }

    fn is_exact(self) -> bool {
        matches!(self, Self::Exact(_))
    }
}

pub struct Popup(Rc<Menu>);

struct Menu {
    hwnd: Cell<HWND>,
    origin: Cell<Anchor>,
    needs_refresh: Cell<bool>,
    refresh_tries: Cell<u8>,
    owner: HWND,
    raw_text: String,
    row: i32,
    footer_h: i32,
    div_h: i32,
    pad: i32,
    width: i32,
    rx: Receiver<Vec<String>>,
    items: OnceCell<Vec<String>>,
    reviewed: OnceCell<Vec<String>>,
    history: RefCell<Option<String>>,
    review: RefCell<Option<crate::live_ai::Review>>,
    ai_state: Cell<u8>,
    frozen: Cell<bool>,
    index: Cell<usize>,
    hover: Cell<Option<usize>>,
    ticks: Cell<u32>,
    choose: Box<dyn Fn(usize)>,
    refresh: Box<dyn Fn() -> Option<RECT>>,
    dark: bool,
    pick_mode: u32,
    horizontal: bool,
    page_size: usize,
    font: i32,
    dpi: i32,
}

impl Popup {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        ctx: &ITfContext,
        ec: u32,
        comp_range: Option<&ITfRange>,
        prev_anchor: Option<RECT>,
        raw_text: &str,
        rx: Receiver<Vec<String>>,
        choose: impl Fn(usize) + 'static,
        refresh: impl Fn() -> Option<RECT> + 'static,
    ) -> Self {
        let owner = editor_window(ctx).unwrap_or_default();
        let pos = if owner.is_invalid() {
            None
        } else {
            position(ctx, ec, comp_range, prev_anchor, owner)
        };
        let dpi = unsafe { GetDpiForWindow(owner) }.max(96) as i32;
        let size = crate::config::number("CandidateSize", 16).clamp(14, 36) as i32;
        let pick_mode = crate::config::number("PickMode", 0);
        let page_size = crate::config::candidate_count() as usize;
        let horizontal = !raw_text.is_empty() && crate::config::enabled("Horizontal");
        let page_size = if horizontal {
            page_size.min(3)
        } else {
            page_size
        };
        let width_logical = if horizontal {
            (114 + (size - 16).max(0) * 4) * page_size as i32
        } else {
            (if pick_mode == 1 { 208 } else { 192 }) + (size - 16).max(0) * 4
        };
        let (anchor, needs_refresh) = pos.unwrap_or((Anchor::Fallback(RECT::default()), false));
        let menu = Rc::new(Menu {
            hwnd: Cell::default(),
            origin: Cell::new(anchor),
            needs_refresh: Cell::new(needs_refresh),
            refresh_tries: Cell::new(0),
            owner,
            raw_text: raw_text.to_owned(),
            row: (size + 11) * dpi / 96,
            footer_h: (26 * dpi / 96).max(24),
            div_h: (7 * dpi / 96).max(5),
            pad: (6 * dpi / 96).max(4),
            width: width_logical * dpi / 96,
            rx,
            items: OnceCell::new(),
            reviewed: OnceCell::new(),
            history: RefCell::default(),
            review: RefCell::default(),
            ai_state: Cell::new(0),
            frozen: Cell::new(false),
            index: Cell::new(0),
            hover: Cell::new(None),
            ticks: Cell::new(0),
            choose: Box::new(choose),
            refresh: Box::new(refresh),
            dark: crate::config::dark(),
            pick_mode,
            horizontal,
            page_size,
            font: size * dpi / 96,
            dpi,
        });
        if pos.is_some()
            && crate::config::number("Candidates", 1) != 0
            && is_active_owner(owner)
        {
            if let Err(error) = create(&menu) {
                crate::config::status("Menu", error.code());
            } else {
                // Only show immediately if we already have an exact anchor;
                // otherwise let the 15ms post-layout timer / OnLayoutChange
                // resolve the exact word coordinates first to prevent jumping.
                if menu.origin.get().is_exact() {
                    menu.poll_initial();
                }
            }
        }
        Self(menu)
    }

    pub fn notice(ctx: &ITfContext, ec: u32, text: &str) -> Self {
        let (tx, rx) = std::sync::mpsc::channel();
        let _ = tx.send(vec![text.to_owned()]);
        let popup = Self::new(ctx, ec, None, None, "", rx, |_| {}, || None);
        let hwnd = popup.0.hwnd.get();
        if !hwnd.is_invalid() {
            unsafe {
                let _ = SetTimer(Some(hwnd), 2, 1250, None);
            }
        }
        popup
    }

    pub fn exact_origin(&self) -> Option<RECT> {
        match self.0.origin.get() {
            Anchor::Exact(r) => Some(r),
            Anchor::Fallback(_) => None,
        }
    }

    pub fn reposition(&self, rect: RECT) {
        self.0.origin.set(Anchor::Exact(rect));
        self.0.needs_refresh.set(false);
        if self.0.items.get().is_some() {
            self.0.show();
        }
    }

    pub fn schedule_review(&self, history: String) {
        let m = &self.0;
        if !m.hwnd.get().is_invalid() && !m.frozen.get() {
            m.history.replace(Some(history));
            unsafe {
                let _ = SetTimer(Some(m.hwnd.get()), 3, 250, None);
            }
        }
    }

    pub fn select(&self, delta: i32) {
        self.0.freeze();
        let m = &self.0;
        let total = m.total_choices() as i32;
        if total > 0 {
            m.index
                .set((m.index.get() as i32 + delta).rem_euclid(total) as usize);
            m.show();
        }
    }

    /// Returns `(chosen_text, is_arabic_candidate)`.
    /// When the user selects the pinned English/Latin row at the bottom (via arrow keys
    /// or mouse click), `is_arabic_candidate` is `false` so learning/undo stay accurate.
    pub fn chosen(&self, explicit: Option<usize>) -> Option<(String, bool)> {
        let menu = &self.0;
        let opts = menu.options();
        let idx = explicit.unwrap_or(menu.index.get());
        if let Some(arabic) = opts.get(idx).filter(|s| !s.is_empty()) {
            let script = arabic
                .chars()
                .any(|ch| matches!(ch, '\u{0600}'..='\u{06ff}'));
            return Some((arabic.clone(), script));
        }
        if idx == opts.len() && menu.has_latin_footer() {
            return Some((menu.raw_text.clone(), false));
        }
        None
    }
}

impl Drop for Popup {
    fn drop(&mut self) {
        self.0.freeze();
        let h = self.0.hwnd.take();
        if !h.is_invalid() {
            MENUS.with(|map| map.borrow_mut().remove(&(h.0 as usize)));
            unsafe {
                let _ = DestroyWindow(h);
            }
        }
    }
}

pub(crate) fn is_active_owner(owner: HWND) -> bool {
    unsafe {
        if owner.is_invalid() || !IsWindowVisible(owner).as_bool() || IsIconic(owner).as_bool() {
            return false;
        }
        let fg = GetForegroundWindow();
        if fg.is_invalid() {
            return false;
        }
        fg == owner
            || GetAncestor(owner, GA_ROOT) == fg
            || GetAncestor(owner, GA_ROOTOWNER) == fg
            || GetAncestor(fg, GA_ROOTOWNER) == owner
    }
}

// Hosted editors can focus a hidden child or a different child from the
// TSF view (including UWP ApplicationFrameWindow, Office dialogs, and
// PowerPoint/Word embedded panes). Resolve the active visible top-level window.
pub(crate) fn editor_window(ctx: &ITfContext) -> Option<HWND> {
    unsafe {
        let foreground = GetForegroundWindow();
        if foreground.is_invalid() || IsIconic(foreground).as_bool() {
            return None;
        }
        let tid = windows::Win32::System::Threading::GetCurrentThreadId();
        let view = ctx
            .GetActiveView()
            .and_then(|v| v.GetWnd())
            .unwrap_or_default();
        let focus = GetFocus();
        if GetWindowThreadProcessId(foreground, None) == tid
            && IsWindowVisible(foreground).as_bool()
            && (!focus.is_invalid() || !view.is_invalid())
        {
            return Some(foreground);
        }
        for hwnd in [view, focus] {
            if hwnd.is_invalid() || GetWindowThreadProcessId(hwnd, None) != tid {
                continue;
            }
            let root = GetAncestor(hwnd, GA_ROOT);
            let root_owner = GetAncestor(hwnd, GA_ROOTOWNER);
            for candidate in [root, root_owner, foreground] {
                if !candidate.is_invalid()
                    && IsWindowVisible(candidate).as_bool()
                    && !IsIconic(candidate).as_bool()
                    && (candidate == foreground
                        || GetAncestor(candidate, GA_ROOTOWNER) == foreground
                        || GetAncestor(foreground, GA_ROOTOWNER) == candidate)
                {
                    return Some(candidate);
                }
            }
        }
        None
    }
}

fn valid_rect(mut r: RECT, bounds: RECT, dpi: i32) -> Option<RECT> {
    if r.left == 0 && r.top == 0 && r.right == 0 && r.bottom == 0 {
        return None;
    }
    let line_h = (20 * dpi / 96).max(16);
    if r.bottom == r.top {
        r.bottom = r.top + line_h;
    }
    let max_h = (512 * dpi / 96).max(320);
    if r.bottom <= r.top || r.bottom - r.top > max_h {
        return None;
    }
    let margin = (32 * dpi / 96).max(24);
    let min_x = bounds.left - margin;
    let max_x = bounds.right + margin;
    let min_y = bounds.top - margin;
    let max_y = bounds.bottom + margin;
    let x_ok = (r.left >= min_x && r.left <= max_x) || (r.right >= min_x && r.right <= max_x);
    let y_ok = r.bottom >= min_y && r.top <= max_y;
    if !x_ok || !y_ok {
        return None;
    }
    if r.right <= r.left {
        r.right = r.left + 1;
    }
    Some(r)
}

// IMM hosts often supply candidate/composition coordinates even when GetTextExt
// reports no layout. Read their client coordinates without altering the IME.
fn ime_rect(hwnd: HWND, bounds: RECT, dpi: i32) -> Option<RECT> {
    unsafe {
        if hwnd.is_invalid()
            || GetWindowThreadProcessId(hwnd, None)
                != windows::Win32::System::Threading::GetCurrentThreadId()
        {
            return None;
        }
        let imc = ImmGetContext(hwnd);
        if imc.is_invalid() {
            return None;
        }
        let mut candidate = CANDIDATEFORM::default();
        let mut composition = COMPOSITIONFORM::default();
        let client_rect = if ImmGetCandidateWindow(imc, 0, &mut candidate).as_bool()
            && candidate.dwStyle & (CFS_CANDIDATEPOS | CFS_EXCLUDE) != 0
        {
            if candidate.dwStyle & CFS_EXCLUDE != 0
                && candidate.rcArea.bottom > candidate.rcArea.top
            {
                Some(candidate.rcArea)
            } else {
                Some(RECT {
                    left: candidate.ptCurrentPos.x,
                    top: candidate.ptCurrentPos.y,
                    right: candidate.ptCurrentPos.x + 1,
                    bottom: candidate.ptCurrentPos.y,
                })
            }
        } else if ImmGetCompositionWindow(imc, &mut composition).as_bool()
            && composition.dwStyle & (CFS_POINT | CFS_FORCE_POSITION | CFS_RECT) != 0
        {
            if composition.dwStyle & CFS_RECT != 0
                && composition.rcArea.bottom > composition.rcArea.top
            {
                Some(composition.rcArea)
            } else {
                Some(RECT {
                    left: composition.ptCurrentPos.x,
                    top: composition.ptCurrentPos.y,
                    right: composition.ptCurrentPos.x + 1,
                    bottom: composition.ptCurrentPos.y,
                })
            }
        } else {
            None
        };
        let _ = ImmReleaseContext(hwnd, imc);
        let rc = client_rect?;
        let mut area = RECT::default();
        GetClientRect(hwnd, &mut area).ok()?;
        if rc.left < 0
            || rc.top < 0
            || rc.left >= area.right
            || rc.top >= area.bottom
            || (rc.left == 0 && rc.top == 0 && rc.bottom <= rc.top)
        {
            return None;
        }
        let mut tl = POINT {
            x: rc.left,
            y: rc.top,
        };
        let mut br = POINT {
            x: rc.right.max(rc.left + 1),
            y: rc.bottom.max(rc.top),
        };
        if !ClientToScreen(hwnd, &mut tl).as_bool() || !ClientToScreen(hwnd, &mut br).as_bool() {
            return None;
        }
        valid_rect(
            RECT {
                left: tl.x,
                top: tl.y,
                right: br.x,
                bottom: br.y,
            },
            bounds,
            dpi,
        )
    }
}

fn gui_caret(bounds: RECT, dpi: i32) -> Option<RECT> {
    unsafe {
        let mut info = GUITHREADINFO {
            cbSize: size_of::<GUITHREADINFO>() as u32,
            ..Default::default()
        };
        if GetGUIThreadInfo(
            windows::Win32::System::Threading::GetCurrentThreadId(),
            &mut info,
        )
        .is_err()
            || info.hwndCaret.is_invalid()
        {
            return None;
        }
        let rc = info.rcCaret;
        if rc.bottom <= rc.top && rc.right <= rc.left {
            return None;
        }
        let mut tl = POINT {
            x: rc.left,
            y: rc.top,
        };
        let mut br = POINT {
            x: rc.right.max(rc.left + 1),
            y: rc.bottom.max(rc.top + (16 * dpi / 96).max(16)),
        };
        if !ClientToScreen(info.hwndCaret, &mut tl).as_bool()
            || !ClientToScreen(info.hwndCaret, &mut br).as_bool()
        {
            return None;
        }
        valid_rect(
            RECT {
                left: tl.x,
                top: tl.y,
                right: br.x,
                bottom: br.y,
            },
            bounds,
            dpi,
        )
    }
}

// Queries MSAA OBJID_CARET (used by Word, PowerPoint, Excel, Firefox, Scintilla, WPF).
// Must only be called outside synchronous TSF DoEditSession to avoid host WndProc re-entrancy.
fn accessible_caret(owner: HWND, view_hwnd: HWND, bounds: RECT, dpi: i32) -> Option<RECT> {
    unsafe {
        let tid = windows::Win32::System::Threading::GetCurrentThreadId();
        let focus = GetFocus();
        let mut tried = [HWND::default(); 3];
        let mut tried_len = 0usize;
        for hwnd in [focus, view_hwnd, owner] {
            if hwnd.is_invalid() || GetWindowThreadProcessId(hwnd, None) != tid {
                continue;
            }
            if tried[..tried_len].contains(&hwnd) {
                continue;
            }
            tried[tried_len] = hwnd;
            tried_len += 1;

            let mut raw: *mut std::ffi::c_void = std::ptr::null_mut();
            if AccessibleObjectFromWindow(
                hwnd,
                OBJID_CARET.0 as u32,
                &IAccessible::IID,
                &mut raw,
            )
            .is_err()
                || raw.is_null()
            {
                continue;
            }
            let acc = IAccessible::from_raw(raw);
            let mut x = 0i32;
            let mut y = 0i32;
            let mut cx = 0i32;
            let mut cy = 0i32;
            let child = VARIANT::from(0i32); // CHILDID_SELF
            let max_caret_w = (64 * dpi / 96).max(48);
            if acc
                .accLocation(&mut x, &mut y, &mut cx, &mut cy, &child)
                .is_ok()
                && (cx > 0 || cy > 0)
                && cx <= max_caret_w
            {
                let line_h = (20 * dpi / 96).max(16);
                let rect = RECT {
                    left: x,
                    top: y,
                    right: x + cx.max(1),
                    bottom: y + cy.max(line_h),
                };
                if let Some(valid) = valid_rect(rect, bounds, dpi) {
                    return Some(valid);
                }
            }
        }
        None
    }
}

pub(crate) fn fallback_live_caret(owner: HWND, view_hwnd: HWND) -> Option<RECT> {
    unsafe {
        if owner.is_invalid() {
            return None;
        }
        let mut bounds = RECT::default();
        GetWindowRect(owner, &mut bounds).ok()?;
        let dpi = GetDpiForWindow(owner).max(96) as i32;
        if let Some(r) = gui_caret(bounds, dpi) {
            return Some(r);
        }
        if let Some(r) = accessible_caret(owner, view_hwnd, bounds, dpi) {
            return Some(r);
        }
        for hwnd in [GetFocus(), view_hwnd, owner] {
            if let Some(r) = ime_rect(hwnd, bounds, dpi) {
                return Some(r);
            }
        }
        None
    }
}

pub(crate) fn text_ext_rect(
    ctx: &ITfContext,
    ec: u32,
    comp_range: Option<&ITfRange>,
    owner: HWND,
) -> Option<RECT> {
    unsafe {
        let mut bounds = RECT::default();
        GetWindowRect(owner, &mut bounds).ok()?;
        let dpi = GetDpiForWindow(owner).max(96) as i32;
        let single_line_max = (160 * dpi / 96).max(120);
        let word_width_max = (400 * dpi / 96).max(320);
        let view = ctx.GetActiveView().ok()?;
        let sel = crate::tsf::selection(ctx, ec).ok();

        let query = |range: &ITfRange, allow_clipped: bool, anchor_right: bool| -> Option<RECT> {
            let mut r = RECT::default();
            let mut clipped = BOOL::default();
            if view.GetTextExt(ec, range, &mut r, &mut clipped).is_err() {
                return None;
            }
            if clipped.as_bool() && !allow_clipped {
                return None;
            }
            let mut valid = valid_rect(r, bounds, dpi)?;
            if anchor_right && valid.right > valid.left {
                valid.left = valid.right;
                valid.right = valid.left + 1;
            }
            Some(valid)
        };

        for allow_clipped in [false, true] {
            // 1. Prefer the full active composition range when single-line and word-sized
            //    so the popup stays anchored right beneath the start of the word without drifting.
            if let Some(comp) = comp_range
                && let Some(r) = query(comp, allow_clipped, false)
                && r.bottom - r.top <= single_line_max
                && r.right - r.left <= word_width_max
            {
                return Some(r);
            }
            // 2. Try collapsed selection caret, then preceding character (for hosts that
            //    return no layout on an empty caret range).
            if let Some(ref sel_range) = sel {
                if let Some(r) = query(sel_range, allow_clipped, false) {
                    return Some(r);
                }
                if let Ok(prev) = sel_range.Clone() {
                    let mut shifted = 0;
                    if prev.ShiftStart(ec, -1, &mut shifted, std::ptr::null()).is_ok()
                        && shifted != 0
                        && let Some(r) = query(&prev, allow_clipped, true)
                    {
                        return Some(r);
                    }
                }
            }
            // 3. Try composition start anchor, then full composition even for tall headings
            //    (e.g. large PowerPoint titles).
            if let Some(comp) = comp_range {
                if let Ok(start) = comp.Clone()
                    && start.Collapse(ec, TF_ANCHOR_START).is_ok()
                    && let Some(r) = query(&start, allow_clipped, false)
                {
                    return Some(r);
                }
                if let Some(r) = query(comp, allow_clipped, false) {
                    return Some(r);
                }
            }
        }
        None
    }
}

fn fallback_anchor(bounds: RECT, view: Option<RECT>) -> Option<RECT> {
    let area = view
        .and_then(|r| {
            let area = RECT {
                left: r.left.max(bounds.left),
                top: r.top.max(bounds.top),
                right: r.right.min(bounds.right),
                bottom: r.bottom.min(bounds.bottom),
            };
            (area.right > area.left && area.bottom > area.top).then_some(area)
        })
        .unwrap_or(bounds);
    if area.right <= area.left || area.bottom <= area.top {
        return None;
    }
    let x = area.left + (area.right - area.left) / 2;
    let y = area.bottom - ((area.bottom - area.top) / 8).clamp(1, 44);
    Some(RECT {
        left: x,
        right: x + 1,
        top: y,
        bottom: y + 1,
    })
}

fn position(
    ctx: &ITfContext,
    ec: u32,
    comp_range: Option<&ITfRange>,
    prev_anchor: Option<RECT>,
    owner: HWND,
) -> Option<(Anchor, bool)> {
    unsafe {
        let mut bounds = RECT::default();
        GetWindowRect(owner, &mut bounds).ok()?;
        let dpi = GetDpiForWindow(owner).max(96) as i32;

        if let Some(r) = text_ext_rect(ctx, ec, comp_range, owner) {
            // Allow one post-layout confirmation if this was the first character or layout was dirty.
            return Some((Anchor::Exact(r), true));
        }
        if let Some(r) = gui_caret(bounds, dpi) {
            return Some((Anchor::Exact(r), true));
        }
        let view_hwnd = ctx
            .GetActiveView()
            .and_then(|v| v.GetWnd())
            .unwrap_or_default();
        for hwnd in [GetFocus(), view_hwnd, owner] {
            if let Some(r) = ime_rect(hwnd, bounds, dpi) {
                return Some((Anchor::Exact(r), true));
            }
        }
        // Keep the previous confirmed exact caret anchor for this active word so
        // transient TS_E_NOLAYOUT right after SetText never makes the menu jump away.
        if let Some(prev) = prev_anchor
            && let Some(r) = valid_rect(prev, bounds, dpi)
        {
            return Some((Anchor::Exact(r), true));
        }
        let view = ctx.GetActiveView().and_then(|v| v.GetScreenExt()).ok();
        let compact_max = (200 * dpi / 96).max(160);
        if let Some(rect) = view
            && rect.bottom > rect.top
            && rect.bottom - rect.top <= compact_max
            && let Some(r) = valid_rect(rect, bounds, dpi)
        {
            let compact = RECT {
                left: r.left,
                right: r.left + 1,
                top: r.top,
                bottom: r.bottom,
            };
            return Some((Anchor::Fallback(compact), true));
        }
        // Never fall back to the mouse cursor (GetCursorPos): it is usually far away
        // from the typed word. Anchor cleanly inside the editor and let OnLayoutChange
        // or the post-layout timer snap to the exact caret rect.
        fallback_anchor(bounds, view).map(|r| (Anchor::Fallback(r), true))
    }
}

fn create(menu: &Rc<Menu>) -> Result<()> {
    unsafe {
        let mut module = HMODULE::default();
        GetModuleHandleExW(
            GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
            PCWSTR(proc as *const () as *const u16),
            &mut module,
        )?;
        let name = w!("Araglyph.Menu.DBCC6B67");
        let wc = WNDCLASSW {
            style: CS_DROPSHADOW,
            lpfnWndProc: Some(proc),
            lpszClassName: name,
            hInstance: module.into(),
            hCursor: LoadCursorW(None, IDC_HAND)?,
            ..Default::default()
        };
        if RegisterClassW(&wc) == 0 && GetLastError() != ERROR_CLASS_ALREADY_EXISTS {
            return Err(Error::from_thread());
        }
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST,
            name,
            w!("Araglyph"),
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(module.into()),
            None,
        )?;
        // Apply Windows 11 native DWM rounded corners, dark mode, and crisp subtle border.
        let p = crate::design::palette(menu.dark);
        let dark_val: i32 = i32::from(p.is_dark);
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&raw const dark_val).cast(),
            size_of::<i32>() as u32,
        );
        let corner: DWM_WINDOW_CORNER_PREFERENCE = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            (&raw const corner).cast(),
            size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32,
        );
        let border_col = p.popup_border.colorref();
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR,
            (&raw const border_col).cast(),
            size_of::<u32>() as u32,
        );

        menu.hwnd.set(hwnd);
        MENUS.with(|map| {
            map.borrow_mut()
                .insert(hwnd.0 as usize, Rc::downgrade(menu))
        });
        if SetTimer(Some(hwnd), 1, 15, None) == 0 {
            return Err(Error::from_thread());
        }
        Ok(())
    }
}

impl Menu {
    fn freeze(&self) {
        self.frozen.set(true);
        self.review.take();
        self.history.take();
        if self.ai_state.get() == 1 {
            self.ai_state.set(0);
            if !self.hwnd.get().is_invalid() {
                unsafe {
                    let _ = InvalidateRect(Some(self.hwnd.get()), None, false);
                }
            }
        }
        if !self.hwnd.get().is_invalid() {
            unsafe {
                let _ = KillTimer(Some(self.hwnd.get()), 3);
            }
        }
    }

    fn review_tick(&self) {
        if self.frozen.get()
            || !crate::config::enabled("AiSuggestions")
            || self.hover.get().is_some()
            || !is_active_owner(self.owner)
        {
            self.freeze();
            return;
        }
        if let Some(history) = self.history.take() {
            let Some(items) = self.items.get() else {
                self.freeze();
                return;
            };
            let Some(request) =
                crate::live_ai::start(self.raw_text.clone(), history, items.clone())
            else {
                self.freeze();
                return;
            };
            self.review.replace(Some(request));
            self.ai_state.set(1);
            if !self.hwnd.get().is_invalid() {
                unsafe {
                    let _ = InvalidateRect(Some(self.hwnd.get()), None, false);
                }
            }
            unsafe {
                let _ = SetTimer(Some(self.hwnd.get()), 3, 60, None);
            }
            return;
        }
        let reply = self
            .review
            .borrow()
            .as_ref()
            .map(|job| job.result.try_recv());
        match reply {
            Some(Err(TryRecvError::Empty)) => return,
            Some(Ok(items)) => {
                let _ = self.reviewed.set(items);
                self.ai_state.set(2);
                self.show();
            }
            _ => {
                self.ai_state.set(0);
                if !self.hwnd.get().is_invalid() {
                    unsafe {
                        let _ = InvalidateRect(Some(self.hwnd.get()), None, false);
                    }
                }
            }
        }
        self.freeze();
    }

    fn options(&self) -> &[String] {
        self.reviewed
            .get()
            .unwrap_or_else(|| self.items.get_or_init(|| crate::worker::finish(&self.rx)))
    }

    fn has_latin_footer(&self) -> bool {
        !self.raw_text.is_empty()
            && !self
                .items
                .get()
                .is_some_and(|items| items.contains(&self.raw_text))
    }

    fn total_choices(&self) -> usize {
        self.options().len() + usize::from(self.has_latin_footer())
    }

    fn poll_initial(&self) {
        if let Ok(items) = self.rx.try_recv() {
            let _ = self.items.set(items);
            self.show();
        }
    }

    fn poll(&self) {
        if self.items.get().is_none() {
            match self.rx.try_recv() {
                Err(TryRecvError::Empty) if self.ticks.get() < 32 => {
                    self.ticks.set(self.ticks.get() + 1);
                }
                Ok(items) => {
                    let _ = self.items.set(items);
                }
                _ => {
                    let _ = self.items.set(vec![]);
                }
            }
        }
        if self.needs_refresh.get() && self.refresh_tries.get() < 12 {
            self.refresh_tries.set(self.refresh_tries.get() + 1);
            if let Some(rect) = (self.refresh)() {
                self.origin.set(Anchor::Exact(rect));
                self.needs_refresh.set(false);
            }
        }
        let items_ready = self.items.get().is_some();
        let anchor_ready = self.origin.get().is_exact() || self.refresh_tries.get() >= 3;
        if items_ready && anchor_ready {
            self.show();
        }
        if items_ready && (!self.needs_refresh.get() || self.refresh_tries.get() >= 12) {
            unsafe {
                let _ = KillTimer(Some(self.hwnd.get()), 1);
            }
        }
    }

    fn visible_arabic_count(&self) -> usize {
        let Some(values) = self.items.get() else {
            return 0;
        };
        let off = self.offset();
        values.len().saturating_sub(off).min(self.page_size.max(1))
    }

    fn total_height(&self) -> i32 {
        let arabic_rows = self.visible_arabic_count() as i32;
        let has_footer = self.has_latin_footer();
        if arabic_rows == 0 && !has_footer {
            return 0;
        }
        let mut h = self.pad * 2 + self.rows(arabic_rows) * self.row;
        if has_footer {
            if arabic_rows > 0 {
                h += self.div_h;
            }
            h += self.footer_h;
        }
        h
    }

    fn show(&self) {
        let h = self.hwnd.get();
        let total_h = self.total_height();
        if h.is_invalid() || total_h <= 0 {
            return;
        }
        unsafe {
            if !is_active_owner(self.owner) {
                return;
            }
            let origin = self.origin.get().rect();
            let mut info = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            if !GetMonitorInfoW(
                MonitorFromRect(&origin, MONITOR_DEFAULTTONEAREST),
                &mut info,
            )
            .as_bool()
            {
                return;
            }
            let (x, y) = fit(origin, info.rcWork, self.width, total_h);
            if let Err(error) = SetWindowPos(
                h,
                Some(HWND_TOPMOST),
                x,
                y,
                self.width,
                total_h,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            ) {
                crate::config::status("Menu", error.code());
                return;
            }
            let _ = InvalidateRect(Some(h), None, false);
        }
    }

    fn offset(&self) -> usize {
        let count = self.items.get().map_or(0, Vec::len);
        if count == 0 {
            return 0;
        }
        let ps = self.page_size.max(1);
        let idx = self.index.get();
        if idx >= count {
            // Keep page 0 of Arabic suggestions visible while the pinned Latin row is highlighted.
            0
        } else {
            (idx / ps) * ps
        }
    }

    fn rows(&self, count: i32) -> i32 {
        if self.horizontal { count.min(1) } else { count }
    }

    fn candidate_rect(&self, item: usize, count: usize) -> RECT {
        let columns = if self.horizontal {
            count.max(1) as i32
        } else {
            1
        };
        let col = item as i32 % columns;
        let top = self.pad + item as i32 / columns * self.row;
        let x = |n| self.pad + (self.width - self.pad * 2) * n / columns;
        let inset = (self.dpi / 96).max(1);
        RECT {
            left: x(col),
            right: x(col + 1),
            top: top + inset,
            bottom: top + self.row - inset,
        }
    }

    fn hit_row(&self, x: i32, y: i32) -> Option<usize> {
        let values = self.items.get()?;
        if self.horizontal {
            let count = self.visible_arabic_count();
            for col in 0..count {
                let cell = self.candidate_rect(col, count);
                if (cell.left..cell.right).contains(&x) && (cell.top..cell.bottom).contains(&y) {
                    return Some(self.offset() + col);
                }
            }
            let footer = self.pad + if count > 0 { self.row + self.div_h } else { 0 };
            return (self.has_latin_footer()
                && (self.pad..self.width - self.pad).contains(&x)
                && (footer..footer + self.footer_h).contains(&y))
            .then_some(values.len());
        }
        hit_index_with_footer(
            y,
            self.pad,
            self.row,
            self.div_h,
            self.footer_h,
            self.offset(),
            self.page_size,
            values.len(),
            self.has_latin_footer(),
        )
    }

    fn paint(&self, h: HWND) {
        unsafe {
            let mut ps = PAINTSTRUCT::default();
            let screen_dc = BeginPaint(h, &mut ps);
            let mut area = RECT::default();
            let _ = GetClientRect(h, &mut area);
            let w = (area.right - area.left).max(1);
            let ht = (area.bottom - area.top).max(1);

            // Double-buffered offscreen bitmap for flicker-free rendering.
            let mem_dc = CreateCompatibleDC(Some(screen_dc));
            let bmp = CreateCompatibleBitmap(screen_dc, w, ht);
            let prev_bmp = SelectObject(mem_dc, bmp.into());

            self.paint_surface(mem_dc, area);

            let _ = BitBlt(screen_dc, 0, 0, w, ht, Some(mem_dc), 0, 0, SRCCOPY);
            SelectObject(mem_dc, prev_bmp);
            let _ = DeleteObject(bmp.into());
            let _ = DeleteDC(mem_dc);
            let _ = EndPaint(h, &ps);
        }
    }

    unsafe fn paint_surface(&self, dc: HDC, area: RECT) {
        let p = crate::design::palette(self.dark);
        let px = |v: i32| (v * self.dpi / 96).max(1);
        let use_gdip = ensure_gdiplus();

        // 1. Background canvas (Windows 11 DWM draws the native rounded border & shadow)
        fill(dc, area, p.popup_bg.colorref());

        let hovered = self.hover.get();
        let active_idx = self.index.get();
        let values = self
            .reviewed
            .get()
            .or_else(|| self.items.get())
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let off = self.offset();
        let ps = self.page_size.max(1);
        let visible_arabic = values.len().saturating_sub(off).min(ps);
        let row_radius = px(7) as f32;
        let badge_radius = px(5) as f32;

        // Divider line above pinned English/Latin footer
        let mut footer_top = self.pad + self.rows(visible_arabic as i32) * self.row;
        if self.has_latin_footer() && visible_arabic > 0 {
            let line_y = footer_top + self.div_h / 2;
            fill(
                dc,
                RECT {
                    left: self.pad + px(6),
                    right: self.width - self.pad - px(6),
                    top: line_y,
                    bottom: line_y + 1,
                },
                p.divider.colorref(),
            );
            footer_top += self.div_h;
        }

        // 2. GDI+ anti-aliased vector shapes pass (flushed cleanly before ClearType text)
        let mut gfx: *mut gp::GpGraphics = std::ptr::null_mut();
        if use_gdip && unsafe { gp::GdipCreateFromHDC(dc, &mut gfx) } == gp::Ok {
            unsafe {
                let _ = gp::GdipSetSmoothingMode(gfx, gp::SmoothingModeAntiAlias);
            }
        } else {
            gfx = std::ptr::null_mut();
        }

        for (row, (idx, _)) in values.iter().enumerate().skip(off).take(ps).enumerate() {
            let row_rect = self.candidate_rect(row, visible_arabic);
            let top = row_rect.top;
            let selected = idx == active_idx;
            let is_hovered = hovered == Some(idx);

            if selected {
                unsafe {
                    draw_smooth_round_rect(
                        dc,
                        gfx,
                        row_rect,
                        p.popup_selected.argb(255),
                        Some(p.accent.argb(if p.is_dark { 85 } else { 95 })),
                        row_radius,
                    );
                    let bar = RECT {
                        left: row_rect.right - px(5),
                        right: row_rect.right - px(2),
                        top: row_rect.top + px(6),
                        bottom: row_rect.bottom - px(6),
                    };
                    draw_smooth_round_rect(
                        dc,
                        gfx,
                        bar,
                        p.brand_cyan.argb(255),
                        None,
                        px(3) as f32,
                    );
                }
            } else if is_hovered {
                unsafe {
                    draw_smooth_round_rect(
                        dc,
                        gfx,
                        row_rect,
                        p.surface_hover.argb(255),
                        None,
                        row_radius,
                    );
                }
            }

            let badge_w = px(24);
            let badge_h = px(18).min(self.row - px(6));
            let badge_top = top + (self.row - badge_h) / 2;
            let badge_rect = RECT {
                left: row_rect.left + px(8),
                right: row_rect.left + px(8) + badge_w,
                top: badge_top,
                bottom: badge_top + badge_h,
            };
            unsafe {
                draw_smooth_round_rect(
                    dc,
                    gfx,
                    badge_rect,
                    if selected {
                        p.popup_index_selected_bg.argb(255)
                    } else {
                        p.popup_index_bg.argb(255)
                    },
                    None,
                    badge_radius,
                );
            }
        }

        if self.has_latin_footer() {
            let latin_idx = values.len();
            let selected = active_idx == latin_idx;
            let is_hovered = hovered == Some(latin_idx);
            let row_rect = RECT {
                left: self.pad,
                right: self.width - self.pad,
                top: footer_top + px(1),
                bottom: footer_top + self.footer_h - px(1),
            };
            if selected {
                unsafe {
                    draw_smooth_round_rect(
                        dc,
                        gfx,
                        row_rect,
                        p.popup_selected.argb(255),
                        Some(p.accent.argb(if p.is_dark { 85 } else { 95 })),
                        row_radius,
                    );
                    let bar = RECT {
                        left: row_rect.left + px(2),
                        right: row_rect.left + px(5),
                        top: row_rect.top + px(5),
                        bottom: row_rect.bottom - px(5),
                    };
                    draw_smooth_round_rect(
                        dc,
                        gfx,
                        bar,
                        p.brand_cyan.argb(255),
                        None,
                        px(3) as f32,
                    );
                }
            } else if is_hovered {
                unsafe {
                    draw_smooth_round_rect(
                        dc,
                        gfx,
                        row_rect,
                        p.surface_hover.argb(255),
                        None,
                        row_radius,
                    );
                }
            }

            let badge_w = px(28);
            let badge_h = px(18).min(self.footer_h - px(6));
            let badge_top = footer_top + (self.footer_h - badge_h) / 2;
            let esc_rect = RECT {
                left: row_rect.left + px(8),
                right: row_rect.left + px(8) + badge_w,
                top: badge_top,
                bottom: badge_top + badge_h,
            };
            unsafe {
                draw_smooth_round_rect(
                    dc,
                    gfx,
                    esc_rect,
                    if selected {
                        p.popup_index_selected_bg.argb(255)
                    } else {
                        p.popup_index_bg.argb(255)
                    },
                    None,
                    badge_radius,
                );
            }

            let ai_st = self.ai_state.get();
            let tag_w = if ai_st != 0 {
                if values.len() > ps { px(84) } else { px(74) }
            } else if values.len() > ps {
                px(68)
            } else {
                px(36)
            };
            let tag_rect = RECT {
                left: row_rect.right - px(8) - tag_w,
                right: row_rect.right - px(8),
                top: badge_top,
                bottom: badge_top + badge_h,
            };
            unsafe {
                draw_smooth_round_rect(
                    dc,
                    gfx,
                    tag_rect,
                    if selected || ai_st != 0 {
                        p.accent_soft.argb(255)
                    } else {
                        p.popup_index_bg.argb(220)
                    },
                    None,
                    badge_radius,
                );
            }
        }

        if !gfx.is_null() {
            unsafe {
                let _ = gp::GdipDeleteGraphics(gfx);
            }
        }

        // 3. ClearType text pass (GDI+ graphics fully flushed)
        let arabic_font = unsafe {
            CreateFontW(
                -self.font,
                0,
                0,
                0,
                500,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                OUT_DEFAULT_PRECIS,
                CLIP_DEFAULT_PRECIS,
                CLEARTYPE_QUALITY,
                0,
                w!("Segoe UI"),
            )
        };
        let latin_font = unsafe {
            CreateFontW(
                -px(13),
                0,
                0,
                0,
                500,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                OUT_DEFAULT_PRECIS,
                CLIP_DEFAULT_PRECIS,
                CLEARTYPE_QUALITY,
                0,
                w!("Segoe UI"),
            )
        };
        let badge_font = unsafe {
            CreateFontW(
                -px(10),
                0,
                0,
                0,
                600,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                OUT_DEFAULT_PRECIS,
                CLIP_DEFAULT_PRECIS,
                CLEARTYPE_QUALITY,
                0,
                w!("Consolas"),
            )
        };

        let _ = unsafe { SetBkMode(dc, TRANSPARENT) };
        let mut arabic_tm = TEXTMETRICW::default();
        unsafe {
            let prev = SelectObject(dc, arabic_font.into());
            let _ = GetTextMetricsW(dc, &mut arabic_tm);
            SelectObject(dc, prev);
        }
        let arabic_h = arabic_tm.tmHeight.max(self.font);

        for (row, (idx, value)) in values.iter().enumerate().skip(off).take(ps).enumerate() {
            let row_rect = self.candidate_rect(row, visible_arabic);
            let top = row_rect.top;
            let selected = idx == active_idx;
            let key_text = if self.raw_text.is_empty() {
                "A".to_owned()
            } else if self.pick_mode == 1 {
                format!("A{}", idx + 1)
            } else {
                format!("F{}", idx + 1)
            };
            let badge_w = px(24);
            let badge_h = px(18).min(self.row - px(6));
            let badge_top = top + (self.row - badge_h) / 2;
            let mut badge_rect = RECT {
                left: row_rect.left + px(8),
                right: row_rect.left + px(8) + badge_w,
                top: badge_top,
                bottom: badge_top + badge_h,
            };
            unsafe {
                let prev_f = SelectObject(dc, badge_font.into());
                let _ = SetTextColor(
                    dc,
                    COLORREF(if selected {
                        p.accent_foreground.colorref()
                    } else {
                        p.text_muted.colorref()
                    }),
                );
                let mut key_u16: Vec<u16> = key_text.encode_utf16().collect();
                DrawTextW(
                    dc,
                    &mut key_u16,
                    &mut badge_rect,
                    DT_SINGLELINE | DT_VCENTER | DT_CENTER | DT_NOPREFIX,
                );

                // RTL Arabic candidate text using clipped ExtTextOutW with owned UTF-16 buffer.
                SelectObject(dc, arabic_font.into());
                let _ = SetTextColor(dc, COLORREF(p.text.colorref()));
                let text_rect = RECT {
                    left: badge_rect.right + px(8),
                    right: row_rect.right - px(12),
                    top: row_rect.top,
                    bottom: row_rect.bottom,
                };
                if !value.chars().any(|c| matches!(c, '\u{0600}'..='\u{06ff}')) {
                    let mut text: Vec<_> = value.encode_utf16().collect();
                    let mut bounds = text_rect;
                    DrawTextW(
                        dc,
                        &mut text,
                        &mut bounds,
                        DT_SINGLELINE | DT_VCENTER | DT_RIGHT | DT_END_ELLIPSIS | DT_NOPREFIX,
                    );
                    SelectObject(dc, prev_f);
                    continue;
                }
                let b = HSTRING::from(value.as_str());
                SetTextAlign(dc, TA_RIGHT | TA_RTLREADING);
                let _ = ExtTextOutW(
                    dc,
                    text_rect.right,
                    text_rect.top + ((text_rect.bottom - text_rect.top) - arabic_h) / 2,
                    ETO_CLIPPED | ETO_RTLREADING,
                    Some(&text_rect),
                    PCWSTR(b.as_ptr()),
                    b.len() as u32,
                    None,
                );
                SetTextAlign(dc, TA_LEFT);
                SelectObject(dc, prev_f);
            }
        }

        if self.has_latin_footer() {
            let latin_idx = values.len();
            let selected = active_idx == latin_idx;
            let is_hovered = hovered == Some(latin_idx);
            let row_rect = RECT {
                left: self.pad,
                right: self.width - self.pad,
                top: footer_top + px(1),
                bottom: footer_top + self.footer_h - px(1),
            };
            let badge_w = px(28);
            let badge_h = px(18).min(self.footer_h - px(6));
            let badge_top = footer_top + (self.footer_h - badge_h) / 2;
            let mut esc_rect = RECT {
                left: row_rect.left + px(8),
                right: row_rect.left + px(8) + badge_w,
                top: badge_top,
                bottom: badge_top + badge_h,
            };
            let ai_st = self.ai_state.get();
            let tag_text = match (ai_st, values.len() > ps) {
                (1, true) => {
                    let page = off / ps + 1;
                    let pages = values.len().div_ceil(ps);
                    format!("AI… · {page}/{pages}")
                }
                (1, false) => "AI… · ENG".to_owned(),
                (2, true) => {
                    let page = off / ps + 1;
                    let pages = values.len().div_ceil(ps);
                    format!("AI · {page}/{pages}")
                }
                (2, false) => "AI · ENG".to_owned(),
                (_, true) => {
                    let page = off / ps + 1;
                    let pages = values.len().div_ceil(ps);
                    format!("ENG · {page}/{pages}")
                }
                (_, false) => "ENG".to_owned(),
            };
            let tag_w = if ai_st != 0 {
                if values.len() > ps { px(84) } else { px(74) }
            } else if values.len() > ps {
                px(68)
            } else {
                px(36)
            };
            let mut tag_rect = RECT {
                left: row_rect.right - px(8) - tag_w,
                right: row_rect.right - px(8),
                top: badge_top,
                bottom: badge_top + badge_h,
            };

            unsafe {
                let prev_f = SelectObject(dc, badge_font.into());
                let _ = SetTextColor(
                    dc,
                    COLORREF(if selected {
                        p.accent_foreground.colorref()
                    } else {
                        p.text_subtle.colorref()
                    }),
                );
                let mut esc_u16: Vec<u16> = "Esc".encode_utf16().collect();
                DrawTextW(
                    dc,
                    &mut esc_u16,
                    &mut esc_rect,
                    DT_SINGLELINE | DT_VCENTER | DT_CENTER | DT_NOPREFIX,
                );

                let _ = SetTextColor(
                    dc,
                    COLORREF(if selected || ai_st != 0 {
                        p.accent.colorref()
                    } else {
                        p.text_subtle.colorref()
                    }),
                );
                let mut tag_u16: Vec<u16> = tag_text.encode_utf16().collect();
                DrawTextW(
                    dc,
                    &mut tag_u16,
                    &mut tag_rect,
                    DT_SINGLELINE | DT_VCENTER | DT_CENTER | DT_NOPREFIX,
                );

                // Exact typed English/Latin word
                SelectObject(dc, latin_font.into());
                let _ = SetTextColor(
                    dc,
                    COLORREF(if selected || is_hovered {
                        p.text.colorref()
                    } else {
                        p.text_muted.colorref()
                    }),
                );
                let mut word_rect = RECT {
                    left: esc_rect.right + px(8),
                    right: tag_rect.left - px(6),
                    top: row_rect.top,
                    bottom: row_rect.bottom,
                };
                let mut raw_u16: Vec<u16> = self.raw_text.encode_utf16().collect();
                DrawTextW(
                    dc,
                    &mut raw_u16,
                    &mut word_rect,
                    DT_SINGLELINE | DT_VCENTER | DT_LEFT | DT_NOPREFIX | DT_END_ELLIPSIS,
                );
                SelectObject(dc, prev_f);
            }
        }

        unsafe {
            let _ = DeleteObject(arabic_font.into());
            let _ = DeleteObject(latin_font.into());
            let _ = DeleteObject(badge_font.into());
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn hit_index_with_footer(
    y: i32,
    pad: i32,
    row: i32,
    div_h: i32,
    footer_h: i32,
    offset: usize,
    page_size: usize,
    arabic_len: usize,
    has_footer: bool,
) -> Option<usize> {
    if y < pad || row <= 0 {
        return None;
    }
    let visible_arabic = arabic_len.saturating_sub(offset).min(page_size.max(1));
    let arabic_end = pad + visible_arabic as i32 * row;
    if y < arabic_end {
        let idx = offset + ((y - pad) / row) as usize;
        return (idx < arabic_len).then_some(idx);
    }
    if has_footer {
        let footer_top = arabic_end + if visible_arabic > 0 { div_h } else { 0 };
        if y >= footer_top && y < footer_top + footer_h {
            return Some(arabic_len);
        }
    }
    None
}

pub fn fill(dc: HDC, rect: RECT, color: u32) {
    unsafe {
        let brush = CreateSolidBrush(COLORREF(color));
        FillRect(dc, &rect, brush);
        let _ = DeleteObject(brush.into());
    }
}

unsafe fn draw_smooth_round_rect(
    dc: HDC,
    gfx: *mut gp::GpGraphics,
    rect: RECT,
    fill_argb: u32,
    stroke_argb: Option<u32>,
    radius: f32,
) {
    let w = (rect.right - rect.left) as f32;
    let h = (rect.bottom - rect.top) as f32;
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    if gfx.is_null() {
        let colorref = ((fill_argb & 0x00ff_0000) >> 16)
            | (fill_argb & 0x0000_ff00)
            | ((fill_argb & 0x0000_00ff) << 16);
        let r = radius.round() as i32;
        unsafe {
            let brush = CreateSolidBrush(COLORREF(colorref));
            let pen = CreatePen(PS_SOLID, 1, COLORREF(colorref));
            let prev_b = SelectObject(dc, brush.into());
            let prev_p = SelectObject(dc, pen.into());
            let _ = RoundRect(
                dc,
                rect.left,
                rect.top,
                rect.right,
                rect.bottom,
                r * 2,
                r * 2,
            );
            SelectObject(dc, prev_b);
            SelectObject(dc, prev_p);
            let _ = DeleteObject(brush.into());
            let _ = DeleteObject(pen.into());
        }
        return;
    }

    let x = rect.left as f32;
    let y = rect.top as f32;
    let d = (radius * 2.0).min(w).min(h).max(1.0);

    unsafe {
        let mut path: *mut gp::GpPath = std::ptr::null_mut();
        if gp::GdipCreatePath(gp::FillModeAlternate, &mut path) != gp::Ok || path.is_null() {
            return;
        }
        let _ = gp::GdipAddPathArc(path, x, y, d, d, 180.0, 90.0);
        let _ = gp::GdipAddPathArc(path, x + w - d, y, d, d, 270.0, 90.0);
        let _ = gp::GdipAddPathArc(path, x + w - d, y + h - d, d, d, 0.0, 90.0);
        let _ = gp::GdipAddPathArc(path, x, y + h - d, d, d, 90.0, 90.0);
        let _ = gp::GdipClosePathFigure(path);

        let mut brush: *mut gp::GpSolidFill = std::ptr::null_mut();
        if gp::GdipCreateSolidFill(fill_argb, &mut brush) == gp::Ok && !brush.is_null() {
            let _ = gp::GdipFillPath(gfx, brush.cast(), path);
            let _ = gp::GdipDeleteBrush(brush.cast());
        }
        if let Some(stroke) = stroke_argb {
            let mut pen: *mut gp::GpPen = std::ptr::null_mut();
            if gp::GdipCreatePen1(stroke, 1.0, gp::UnitPixel, &mut pen) == gp::Ok && !pen.is_null()
            {
                let _ = gp::GdipDrawPath(gfx, pen, path);
                let _ = gp::GdipDeletePen(pen);
            }
        }
        let _ = gp::GdipDeletePath(path);
    }
}

fn fit(a: RECT, work: RECT, width: i32, height: i32) -> (i32, i32) {
    let left = a.left.min(work.right - width).max(work.left);
    let below = a.bottom + 6;
    let y = if below + height <= work.bottom {
        below
    } else {
        a.top - height - 6
    };
    (left, y.min(work.bottom - height).max(work.top))
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let menu = MENUS.with(|map| map.borrow().get(&(hwnd.0 as usize)).and_then(Weak::upgrade));
    if let Some(menu) = menu {
        match msg {
            WM_TIMER if w.0 == 2 => {
                unsafe {
                    let _ = KillTimer(Some(hwnd), 2);
                    let _ = ShowWindow(hwnd, SW_HIDE);
                }
                return LRESULT(0);
            }
            WM_TIMER if w.0 == 3 => {
                menu.review_tick();
                return LRESULT(0);
            }
            WM_TIMER => {
                menu.poll();
                return LRESULT(0);
            }
            WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
            WM_MOUSEMOVE => {
                let y = (l.0 >> 16) as i16 as i32;
                let next = menu.hit_row(l.0 as i16 as i32, y);
                if next.is_some() {
                    menu.freeze();
                }
                if menu.hover.replace(next) != next {
                    let mut tme = TRACKMOUSEEVENT {
                        cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    unsafe {
                        let _ = TrackMouseEvent(&mut tme);
                        let _ = InvalidateRect(Some(hwnd), None, false);
                    }
                }
                return LRESULT(0);
            }
            WM_MOUSELEAVE => {
                if menu.hover.take().is_some() {
                    unsafe {
                        let _ = InvalidateRect(Some(hwnd), None, false);
                    }
                }
                return LRESULT(0);
            }
            WM_LBUTTONDOWN => {
                let y = (l.0 >> 16) as i16 as i32;
                if is_active_owner(menu.owner)
                    && let Some(idx) = menu.hit_row(l.0 as i16 as i32, y)
                {
                    (menu.choose)(idx);
                }
                return LRESULT(0);
            }
            WM_PAINT => {
                menu.paint(hwnd);
                return LRESULT(0);
            }
            _ => {}
        }
    }
    unsafe { DefWindowProcW(hwnd, msg, w, l) }
}

#[test]
fn missing_layout_uses_visible_editor() {
    let window = RECT {
        left: -1400,
        top: 20,
        right: -200,
        bottom: 900,
    };
    let view = RECT {
        left: -1000,
        top: 750,
        right: -300,
        bottom: 850,
    };
    let p = fallback_anchor(window, Some(view)).unwrap();
    assert_eq!(p.left, -650);
    assert!((750..850).contains(&p.top));
    let p = fallback_anchor(window, Some(RECT::default())).unwrap();
    assert_eq!(p.left, -800);
    assert!((20..900).contains(&p.top));
    assert!(fallback_anchor(RECT::default(), None).is_none());
}

#[test]
fn anchor_validation_and_reposition_handle_multimonitor_and_large_text() {
    let left_monitor_window = RECT {
        left: -1920,
        top: 0,
        right: 0,
        bottom: 1032,
    };
    // Rejects all-zero and far off-window rects
    assert_eq!(valid_rect(RECT::default(), left_monitor_window, 96), None);
    assert_eq!(
        valid_rect(
            RECT {
                left: -32000,
                top: -32000,
                right: -31999,
                bottom: -31980,
            },
            left_monitor_window,
            96,
        ),
        None
    );
    // Accepts negative-X monitor caret and normalizes zero-height caret rect
    let zero_h = valid_rect(
        RECT {
            left: -900,
            top: 300,
            right: -900,
            bottom: 300,
        },
        left_monitor_window,
        96,
    )
    .unwrap();
    assert_eq!(zero_h.left, -900);
    assert!(zero_h.bottom > zero_h.top);

    // Accepts large PowerPoint heading text (> 256px at 150% DPI)
    let large_title = valid_rect(
        RECT {
            left: -1200,
            top: 150,
            right: -600,
            bottom: 440,
        },
        left_monitor_window,
        144,
    );
    assert!(large_title.is_some());

    // Verify Popup::reposition promotes Fallback anchor to Exact and clears needs_refresh
    let (tx, rx) = std::sync::mpsc::channel();
    let _ = tx.send(vec!["إزيك".into()]);
    let popup = Popup(Rc::new(Menu {
        hwnd: Cell::default(),
        origin: Cell::new(Anchor::Fallback(RECT {
            left: -960,
            top: 990,
            right: -959,
            bottom: 991,
        })),
        needs_refresh: Cell::new(true),
        refresh_tries: Cell::new(0),
        owner: HWND::default(),
        raw_text: "ezayak".into(),
        row: 32,
        footer_h: 30,
        div_h: 7,
        pad: 6,
        width: 228,
        rx,
        items: OnceCell::new(),
        reviewed: OnceCell::new(),
        history: RefCell::default(),
        review: RefCell::default(),
        ai_state: Cell::new(0),
        frozen: Cell::new(false),
        index: Cell::new(0),
        hover: Cell::new(None),
        ticks: Cell::new(0),
        choose: Box::new(|_| {}),
        refresh: Box::new(|| None),
        dark: true,
        pick_mode: 0,
        horizontal: false,
        page_size: 4,
        font: 16,
        dpi: 96,
    }));
    assert_eq!(popup.exact_origin(), None);
    let word_rect = RECT {
        left: -1400,
        top: 220,
        right: -1340,
        bottom: 244,
    };
    popup.reposition(word_rect);
    assert_eq!(popup.exact_origin(), Some(word_rect));
    assert!(!popup.0.needs_refresh.get());
}

#[test]
fn monitor_edges() {
    let left = RECT {
        left: -1920,
        right: 0,
        top: 0,
        bottom: 1040,
    };
    assert_eq!(
        fit(
            RECT {
                left: -10,
                right: 0,
                top: 990,
                bottom: 1010
            },
            left,
            230,
            210
        ),
        (-230, 774)
    );
}

#[test]
fn hit_testing_matches_second_row_and_pinned_latin_footer() {
    let pad = 6;
    let row = 32;
    let div_h = 7;
    let footer_h = 30;
    let total_h = pad * 2 + row * 4 + div_h + footer_h;
    // Existing mouse test fraction 3/8 hits the second Arabic candidate (index 1)
    assert_eq!(
        hit_index_with_footer(total_h * 3 / 8, pad, row, div_h, footer_h, 0, 4, 5, true),
        Some(1)
    );
    // Clicking inside the pinned bottom footer selects the raw English/Latin word (index == arabic_len)
    let footer_mid_y = total_h - pad - footer_h / 2;
    assert_eq!(
        hit_index_with_footer(footer_mid_y, pad, row, div_h, footer_h, 0, 4, 5, true),
        Some(5)
    );
    // When engine returns 0 Arabic suggestions, footer is still clickable at index 0
    let single_h = pad * 2 + footer_h;
    assert_eq!(
        hit_index_with_footer(single_h / 2, pad, row, div_h, footer_h, 0, 4, 0, true),
        Some(0)
    );
}

#[test]
fn popup_selection_and_latin_footer_fallback_behavior() {
    // Pure in-memory verification of Popup::select / Popup::chosen without needing external COM.
    let make_menu = |items: Vec<String>, raw: &str| {
        let (tx, rx) = std::sync::mpsc::channel();
        let _ = tx.send(items);
        Popup(Rc::new(Menu {
            hwnd: Cell::default(),
            origin: Cell::new(Anchor::Fallback(RECT::default())),
            needs_refresh: Cell::new(false),
            refresh_tries: Cell::new(0),
            owner: HWND::default(),
            raw_text: raw.to_owned(),
            row: 32,
            footer_h: 30,
            div_h: 7,
            pad: 6,
            width: 228,
            rx,
            items: OnceCell::new(),
            reviewed: OnceCell::new(),
            history: RefCell::default(),
            review: RefCell::default(),
            ai_state: Cell::new(0),
            frozen: Cell::new(false),
            index: Cell::new(0),
            hover: Cell::new(None),
            ticks: Cell::new(0),
            choose: Box::new(|_| {}),
            refresh: Box::new(|| None),
            dark: true,
            pick_mode: 0,
            horizontal: false,
            page_size: 4,
            font: 16,
            dpi: 96,
        }))
    };

    let popup = make_menu(
        vec![
            "إزيك".into(),
            "ازيك".into(),
            "إزّيك".into(),
            "إزايك".into(),
            "أزيك".into(),
        ],
        "ezayak",
    );
    let reviewed = make_menu(vec!["العلم".into(), "العالم".into()], "el3alam");
    assert_eq!(reviewed.chosen(None).unwrap().0, "العلم");
    reviewed
        .0
        .reviewed
        .set(vec!["العالم".into(), "العلم".into()])
        .unwrap();
    assert_eq!(reviewed.chosen(None).unwrap().0, "العالم");
    assert_eq!(reviewed.chosen(Some(1)).unwrap().0, "العلم");
    reviewed.select(1);
    assert!(reviewed.0.frozen.get());
    assert_eq!(reviewed.chosen(None).unwrap().0, "العلم");
    let mut mixed = make_menu(vec!["Hello".into(), "👋".into(), "أهلا".into()], "Hello");
    Rc::get_mut(&mut mixed.0).unwrap().horizontal = true;
    assert_eq!(mixed.chosen(None), Some(("Hello".into(), false)));
    assert_eq!(mixed.chosen(Some(1)), Some(("👋".into(), false)));
    assert_eq!(mixed.0.total_choices(), 3);
    assert_eq!(mixed.0.total_height(), 44);
    assert_eq!(mixed.0.hit_row(130, 17), Some(1));
    assert_eq!(mixed.0.hit_row(203, 17), Some(2));
    assert_eq!(mixed.0.hit_row(203, 50), None);
    let mut strip = make_menu(
        vec!["واحد".into(), "اثنين".into(), "ثلاثة".into(), "أربعة".into()],
        "four",
    );
    let strip_menu = Rc::get_mut(&mut strip.0).unwrap();
    strip_menu.horizontal = true;
    strip_menu.page_size = 3;
    strip.select(3);
    assert_eq!(strip.0.hit_row(40, 17), Some(3));
    assert_eq!(strip.0.hit_row(100, 50), Some(4));
    assert_eq!(strip.0.hit_row(40, 42), None);
    // Default top choice is the first Arabic candidate
    assert_eq!(popup.chosen(None), Some(("إزيك".into(), true)));
    // Pressing Up once wraps straight to the pinned raw English/Latin typed word
    popup.select(-1);
    assert_eq!(popup.chosen(None), Some(("ezayak".into(), false)));
    // Pressing Down wraps back to Arabic #1, then #2
    popup.select(1);
    assert_eq!(popup.chosen(None), Some(("إزيك".into(), true)));
    popup.select(1);
    assert_eq!(popup.chosen(None), Some(("ازيك".into(), true)));
    // Explicit pick of footer index returns raw English/Latin with is_arabic = false
    assert_eq!(popup.chosen(Some(5)), Some(("ezayak".into(), false)));

    // Even with zero Arabic suggestions, the pinned English/Latin row is still selectable
    let empty_popup = make_menu(vec![], "GitHub");
    assert_eq!(empty_popup.chosen(None), Some(("GitHub".into(), false)));
}

#[test]
#[ignore = "Renders the live GDI+ candidate popup on the desktop for visual and click verification"]
fn popup_live_desktop_render() {
    use windows::Win32::{System::Com::*, UI::Input::KeyboardAndMouse::SetFocus};
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let _rich = LoadLibraryExW(w!("msftedit.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).unwrap();
        let owner = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            w!("RICHEDIT50W"),
            w!("ezayak"),
            WS_POPUP | WS_VISIBLE | WINDOW_STYLE(ES_MULTILINE as u32),
            120,
            120,
            320,
            60,
            None,
            None,
            None,
            None,
        )
        .unwrap();
        let _ = SetFocus(Some(owner));
        let picked = Rc::new(Cell::new(None::<usize>));
        let picked_cb = picked.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        let _ = tx.send(vec![
            "إزيك".into(),
            "ازيك".into(),
            "إزّيك".into(),
            "إزايك".into(),
            "أزيك".into(),
        ]);
        let dpi = GetDpiForWindow(owner).max(96) as i32;
        let size = crate::config::number("CandidateSize", 16).clamp(14, 36) as i32;
        let menu = Rc::new(Menu {
            hwnd: Cell::default(),
            origin: Cell::new(Anchor::Exact(RECT {
                left: 160,
                top: 150,
                right: 161,
                bottom: 174,
            })),
            needs_refresh: Cell::new(false),
            refresh_tries: Cell::new(0),
            owner,
            raw_text: "ezayak".into(),
            row: (size + 11) * dpi / 96,
            footer_h: (26 * dpi / 96).max(24),
            div_h: (7 * dpi / 96).max(5),
            pad: (6 * dpi / 96).max(4),
            width: 228 * dpi / 96,
            rx,
            items: OnceCell::new(),
            reviewed: OnceCell::new(),
            history: RefCell::default(),
            review: RefCell::default(),
            ai_state: Cell::new(0),
            frozen: Cell::new(false),
            index: Cell::new(0),
            hover: Cell::new(None),
            ticks: Cell::new(0),
            choose: Box::new(move |idx| picked_cb.set(Some(idx))),
            refresh: Box::new(|| None),
            dark: crate::config::dark(),
            pick_mode: 0,
            horizontal: false,
            page_size: 4,
            font: size * dpi / 96,
            dpi,
        });
        create(&menu).unwrap();
        let popup = Popup(menu);
        let mut msg = MSG::default();
        let hold_ms: u64 = std::env::var("ARAGLYPH_HOLD_POPUP_MS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(150);
        let start = std::time::Instant::now();
        while start.elapsed() < std::time::Duration::from_millis(hold_ms) {
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                DispatchMessageW(&msg);
            }
            std::thread::sleep(std::time::Duration::from_millis(15));
        }
        let hwnd = FindWindowW(w!("Araglyph.Menu.DBCC6B67"), w!("Araglyph")).unwrap();
        assert!(IsWindowVisible(hwnd).as_bool());
        assert_eq!(GetFocus(), owner);
        let mut rect = RECT::default();
        GetClientRect(hwnd, &mut rect).unwrap();
        // Click second Arabic candidate (3/8) -> index 1
        SendMessageW(
            hwnd,
            WM_LBUTTONDOWN,
            None,
            Some(LPARAM(((rect.bottom * 3 / 8) as isize) << 16)),
        );
        assert_eq!(picked.get(), Some(1));
        // Click pinned English/Latin footer near bottom -> index 5
        SendMessageW(
            hwnd,
            WM_LBUTTONDOWN,
            None,
            Some(LPARAM(((rect.bottom - 14) as isize) << 16)),
        );
        assert_eq!(picked.get(), Some(5));
        assert_eq!(GetFocus(), owner);
        drop(popup);
        let _ = DestroyWindow(owner);
    }
}
