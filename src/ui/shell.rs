//! Dedicated native Windows 11 shell bridge thread for Araglyph.
//!
//! Owns the OS-level services that must remain active even while the GPUI window
//! is minimized to the system tray or when another application has focus:
//! - Single-instance IPC (`Araglyph.Settings.DBCC6B67`, also handles legacy `7arf` `--exit`)
//! - System tray icon & native context menu (`Shell_NotifyIconW`)
//! - Global hotkeys (`RegisterHotKey`)
//! - Focus-preserving floating language indicator pill (`Araglyph.Language.DBCC6B67`)
//!   styled directly from `araglyph::design` with Windows 11 DWM rounded corners.

#![allow(unsafe_op_in_unsafe_fn)]

use crate::app;
use araglyph::{config::*, design};
use std::{
    cell::{Cell, RefCell},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
        mpsc,
    },
    thread::{self, JoinHandle},
};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::{Dwm::*, Gdi::*},
        System::{Com::*, LibraryLoader::*, Threading::*},
        UI::{Controls::WM_MOUSELEAVE, HiDpi::*, Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
    },
    core::*,
};

const MAIN_CLASS: PCWSTR = w!("Araglyph.Settings.DBCC6B67");
const LEGACY_MAIN_CLASS: PCWSTR = w!("7arf.Settings.DBCC6B67");
const FLOAT_CLASS: PCWSTR = w!("Araglyph.Language.DBCC6B67");
const MSG_TRAY: u32 = WM_APP + 7;
const MSG_SHOW_WINDOW: u32 = WM_APP + 10;
const MSG_SYNC_HOTKEYS: u32 = WM_APP + 11;
const MSG_SYNC_BADGE: u32 = WM_APP + 12;

pub const GLOBAL_KEYS: [(&str, u32); 4] = [
    ("SwitchKey", 75),
    ("ToggleKey", 69),
    ("IndicatorKey", 73),
    ("SettingsKey", 83),
];

#[derive(Clone, Debug)]
pub enum ShellEvent {
    ShowWindow,
    QuitApp,
    HotkeyWarning(String),
    ActionError(String),
    StateChanged,
    LabelChanged(String),
}

/// Check for an already running instance before starting GPUI.
/// Returns `true` if this process handled the request (`--exit` or refocus) and should exit now.
pub fn handle_existing_instance(mode: &str) -> bool {
    // SAFETY: FindWindowW + PostMessageW against our unique window class names.
    unsafe {
        if mode == "--exit" {
            for class in [MAIN_CLASS, LEGACY_MAIN_CLASS] {
                if let Ok(hwnd) = FindWindowW(class, None) {
                    let mut pid = 0u32;
                    let _ = GetWindowThreadProcessId(hwnd, Some(&mut pid));
                    let proc_handle = if pid != 0 {
                        OpenProcess(PROCESS_SYNCHRONIZE, false, pid).ok()
                    } else {
                        None
                    };
                    let _ = PostMessageW(Some(hwnd), WM_COMMAND, WPARAM(999), LPARAM(0));
                    if let Some(h) = proc_handle {
                        let _ = WaitForSingleObject(h, 3000);
                        let _ = CloseHandle(h);
                    }
                }
            }
            return true;
        }
        if let Ok(hwnd) = FindWindowW(MAIN_CLASS, None) {
            let _ = PostMessageW(Some(hwnd), MSG_SHOW_WINDOW, WPARAM(0), LPARAM(0));
            return true;
        }
        false
    }
}

pub struct ShellBridge {
    helper_hwnd: Arc<AtomicUsize>,
    tray_ready: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl ShellBridge {
    pub fn start(smoke: bool) -> (Self, mpsc::Receiver<ShellEvent>) {
        let (tx, rx) = mpsc::channel();
        let helper_hwnd = Arc::new(AtomicUsize::new(0));
        let tray_ready = Arc::new(AtomicBool::new(false));

        if smoke {
            return (
                Self {
                    helper_hwnd,
                    tray_ready,
                    thread: None,
                },
                rx,
            );
        }

        let (ready_tx, ready_rx) = mpsc::sync_channel::<bool>(1);
        let hwnd_slot = helper_hwnd.clone();
        let tray_slot = tray_ready.clone();

        let thread = thread::Builder::new()
            .name("Araglyph Shell".into())
            .spawn(move || {
                // SAFETY: Dedicated STA thread owning our hidden message window and floating badge.
                unsafe {
                    if CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_err() {
                        let _ = ready_tx.send(false);
                        return;
                    }
                    let _ = run_shell_loop(tx, hwnd_slot, tray_slot, ready_tx);
                    CoUninitialize();
                }
            })
            .ok();

        let _ = ready_rx.recv_timeout(std::time::Duration::from_secs(2));

        (
            Self {
                helper_hwnd,
                tray_ready,
                thread,
            },
            rx,
        )
    }

    pub fn has_tray(&self) -> bool {
        self.tray_ready.load(Ordering::Relaxed)
    }

    pub fn sync_hotkeys(&self) {
        let raw = self.helper_hwnd.load(Ordering::Relaxed);
        if raw != 0 {
            unsafe {
                let _ = PostMessageW(Some(HWND(raw as _)), MSG_SYNC_HOTKEYS, WPARAM(0), LPARAM(0));
            }
        }
    }

    pub fn sync_badge(&self) {
        let raw = self.helper_hwnd.load(Ordering::Relaxed);
        if raw != 0 {
            unsafe {
                let _ = PostMessageW(Some(HWND(raw as _)), MSG_SYNC_BADGE, WPARAM(0), LPARAM(0));
            }
        }
    }

    pub fn shutdown(&mut self) {
        let raw = self.helper_hwnd.swap(0, Ordering::SeqCst);
        if raw != 0 {
            unsafe {
                let _ = PostMessageW(Some(HWND(raw as _)), WM_CLOSE, WPARAM(0), LPARAM(0));
            }
        }
        if let Some(handle) = self.thread.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for ShellBridge {
    fn drop(&mut self) {
        self.shutdown();
    }
}

thread_local! {
    static EVENTS: RefCell<Option<mpsc::Sender<ShellEvent>>> = const { RefCell::new(None) };
    static FLOATING: Cell<HWND> = Cell::default();
    static LABEL: RefCell<String> = RefCell::new("ENG".into());
    static DRAG: Cell<Option<(POINT, RECT)>> = const { Cell::new(None) };
    static HOVERED: Cell<bool> = const { Cell::new(false) };
}

fn emit(ev: ShellEvent) {
    EVENTS.with(|slot| {
        if let Some(tx) = slot.borrow().as_ref() {
            let _ = tx.send(ev);
        }
    });
}

unsafe fn load_app_icon() -> Result<HICON> {
    LoadIconW(Some(GetModuleHandleW(None)?.into()), PCWSTR(1 as _))
}

unsafe fn run_shell_loop(
    tx: mpsc::Sender<ShellEvent>,
    hwnd_slot: Arc<AtomicUsize>,
    tray_slot: Arc<AtomicBool>,
    ready_tx: mpsc::SyncSender<bool>,
) -> Result<()> {
    let _ = SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    EVENTS.with(|slot| *slot.borrow_mut() = Some(tx));

    let inst = GetModuleHandleW(None)?;
    for (name, proc_fn) in [
        (
            MAIN_CLASS,
            helper_proc as unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT,
        ),
        (FLOAT_CLASS, badge_proc),
    ] {
        let class = WNDCLASSW {
            lpszClassName: name,
            hInstance: inst.into(),
            hCursor: LoadCursorW(None, if name == FLOAT_CLASS { IDC_HAND } else { IDC_ARROW })?,
            hIcon: load_app_icon().unwrap_or_default(),
            lpfnWndProc: Some(proc_fn),
            ..Default::default()
        };
        if RegisterClassW(&class) == 0 && GetLastError() != ERROR_CLASS_ALREADY_EXISTS {
            let _ = ready_tx.send(false);
            return Err(Error::from_thread());
        }
    }

    let helper = CreateWindowExW(
        WINDOW_EX_STYLE::default(),
        MAIN_CLASS,
        w!("Araglyph"),
        WS_OVERLAPPED,
        0,
        0,
        0,
        0,
        None,
        None,
        Some(inst.into()),
        None,
    )?;

    let badge = CreateWindowExW(
        WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_LAYERED,
        FLOAT_CLASS,
        w!("Araglyph"),
        WS_POPUP,
        0,
        0,
        88,
        36,
        None,
        None,
        Some(inst.into()),
        None,
    )?;

    FLOATING.set(badge);
    let tray_ok = update_tray(helper, NIM_ADD);
    tray_slot.store(tray_ok, Ordering::Relaxed);
    hwnd_slot.store(helper.0 as usize, Ordering::SeqCst);

    if let Err(e) = register_hotkeys(helper) {
        emit(ShellEvent::HotkeyWarning(e.message()));
    }
    let _ = configure_badge();
    let _ = SetTimer(Some(helper), 2, 1000, None);
    let _ = ready_tx.send(true);

    let mut msg = MSG::default();
    loop {
        let state = GetMessageW(&mut msg, None, 0, 0).0;
        if state <= 0 {
            break;
        }
        let _ = TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }

    EVENTS.with(|slot| *slot.borrow_mut() = None);
    Ok(())
}

unsafe fn update_tray(h: HWND, op: NOTIFY_ICON_MESSAGE) -> bool {
    let mut n = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: h,
        uID: 1,
        uCallbackMessage: MSG_TRAY,
        uFlags: NIF_ICON | NIF_TIP | NIF_MESSAGE,
        hIcon: load_app_icon().unwrap_or_default(),
        ..Default::default()
    };
    let tip = "Araglyph — One language. Two scripts.";
    for (dst, src) in n.szTip.iter_mut().zip(tip.encode_utf16()) {
        *dst = src;
    }
    Shell_NotifyIconW(op, &n).as_bool()
}

unsafe fn register_hotkeys(h: HWND) -> Result<()> {
    for i in 0..4 {
        let _ = UnregisterHotKey(Some(h), i);
    }
    for (i, &(k, v)) in GLOBAL_KEYS.iter().enumerate() {
        let vk = number(k, v);
        RegisterHotKey(
            Some(h),
            i as i32,
            MOD_CONTROL | MOD_ALT | MOD_NOREPEAT,
            vk,
        )
        .map_err(|e| {
            Error::new(
                e.code(),
                format!(
                    "Ctrl + Alt + {} is already used by another app. Pick a different shortcut.",
                    vk as u8 as char
                ),
            )
        })?;
    }
    Ok(())
}

unsafe fn apply_badge_dwm(b: HWND, is_dark: bool, border_colorref: u32) {
    let dark_val: i32 = i32::from(is_dark);
    let _ = DwmSetWindowAttribute(
        b,
        DWMWA_USE_IMMERSIVE_DARK_MODE,
        (&raw const dark_val).cast(),
        size_of::<i32>() as u32,
    );
    let corner: DWM_WINDOW_CORNER_PREFERENCE = DWMWCP_ROUND;
    let _ = DwmSetWindowAttribute(
        b,
        DWMWA_WINDOW_CORNER_PREFERENCE,
        (&raw const corner).cast(),
        size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32,
    );
    let _ = DwmSetWindowAttribute(
        b,
        DWMWA_BORDER_COLOR,
        (&raw const border_colorref).cast(),
        size_of::<u32>() as u32,
    );
}

unsafe fn configure_badge() -> Result<()> {
    let b = FLOATING.get();
    if b.is_invalid() {
        return Ok(());
    }
    if number("Indicator", 0) == 0 {
        let _ = KillTimer(Some(b), 1);
        let _ = ShowWindow(b, SW_HIDE);
        return Ok(());
    }
    let dpi = GetDpiForWindow(b).max(96) as i32;
    let scale = number("Size", 100).clamp(75, 175) as i32 * dpi / 96;
    let w = (88 * scale / 100).max(66);
    let h = (36 * scale / 100).max(28);
    let x = number("PosX", 80) as i32;
    let y = number("PosY", 80) as i32;

    let mut monitor = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    GetMonitorInfoW(
        MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST),
        &mut monitor,
    )
    .ok()?;
    let r = monitor.rcWork;

    let p = design::palette(dark());
    apply_badge_dwm(b, p.is_dark, p.popup_border.colorref());

    SetLayeredWindowAttributes(
        b,
        COLORREF(0),
        (number("Opacity", 92).clamp(40, 100) * 255 / 100) as u8,
        LWA_ALPHA,
    )?;
    SetWindowPos(
        b,
        Some(if number("Top", 1) != 0 {
            HWND_TOPMOST
        } else {
            HWND_NOTOPMOST
        }),
        x.min(r.right - w).max(r.left),
        y.min(r.bottom - h).max(r.top),
        w,
        h,
        SWP_NOACTIVATE | SWP_SHOWWINDOW,
    )?;
    LABEL.with(|v| *v.borrow_mut() = app::label());
    let _ = InvalidateRect(Some(b), None, false);
    SetTimer(Some(b), 1, 500, None);
    Ok(())
}

unsafe fn paint_badge(h: HWND) {
    let mut ps = PAINTSTRUCT::default();
    let screen_dc = BeginPaint(h, &mut ps);
    let mut r = RECT::default();
    let _ = GetClientRect(h, &mut r);
    let w = (r.right - r.left).max(1);
    let ht = (r.bottom - r.top).max(1);

    let dc = CreateCompatibleDC(Some(screen_dc));
    let bmp = CreateCompatibleBitmap(screen_dc, w, ht);
    let prev_bmp = SelectObject(dc, bmp.into());

    let p = design::palette(dark());
    let hovered = HOVERED.get();
    let dpi = GetDpiForWindow(h).max(96) as i32;
    let scale = number("Size", 100).clamp(75, 175) as i32;
    let px = |v: i32| (v * dpi / 96).max(1);

    let bg = if hovered {
        p.surface_hover.colorref()
    } else {
        p.popup_bg.colorref()
    };
    let bg_brush = CreateSolidBrush(COLORREF(bg));
    FillRect(dc, &r, bg_brush);
    let _ = DeleteObject(bg_brush.into());

    // Subtle 1px inner frame
    let border_brush = CreateSolidBrush(COLORREF(p.popup_border.colorref()));
    FrameRect(dc, &r, border_brush);
    let _ = DeleteObject(border_brush.into());

    // Left vertical cyan accent pill
    let bar_w = (px(4) * scale / 100).max(3);
    let bar_pad_x = (px(9) * scale / 100).max(6);
    let bar_pad_y = (px(9) * scale / 100).max(6);
    let bar_brush = CreateSolidBrush(COLORREF(p.brand_cyan.colorref()));
    let bar_pen = CreatePen(PS_SOLID, 1, COLORREF(p.brand_cyan.colorref()));
    let prev_b = SelectObject(dc, bar_brush.into());
    let prev_p = SelectObject(dc, bar_pen.into());
    let _ = RoundRect(
        dc,
        bar_pad_x,
        bar_pad_y,
        bar_pad_x + bar_w,
        (r.bottom - bar_pad_y).max(bar_pad_y + 4),
        bar_w,
        bar_w,
    );
    SelectObject(dc, prev_b);
    SelectObject(dc, prev_p);
    let _ = DeleteObject(bar_brush.into());
    let _ = DeleteObject(bar_pen.into());

    // Crisp language text
    let label_str = LABEL.with(|v| v.borrow().clone());
    let font_h = (px(15) * scale / 100).max(11);
    let font = CreateFontW(
        -font_h,
        0,
        0,
        0,
        700,
        0,
        0,
        0,
        DEFAULT_CHARSET,
        OUT_DEFAULT_PRECIS,
        CLIP_DEFAULT_PRECIS,
        CLEARTYPE_QUALITY,
        0,
        w!("Segoe UI"),
    );
    let prev_f = SelectObject(dc, font.into());
    SetBkMode(dc, TRANSPARENT);
    SetTextColor(
        dc,
        COLORREF(if label_str == "ARAG" {
            p.accent.colorref()
        } else {
            p.text.colorref()
        }),
    );
    let mut text_rect = RECT {
        left: bar_pad_x + bar_w + (px(4) * scale / 100),
        right: r.right - (px(6) * scale / 100),
        top: r.top,
        bottom: r.bottom,
    };
    let mut utf16: Vec<u16> = label_str.encode_utf16().collect();
    DrawTextW(
        dc,
        &mut utf16,
        &mut text_rect,
        DT_SINGLELINE | DT_VCENTER | DT_CENTER | DT_NOPREFIX,
    );
    SelectObject(dc, prev_f);
    let _ = DeleteObject(font.into());

    let _ = BitBlt(screen_dc, 0, 0, w, ht, Some(dc), 0, 0, SRCCOPY);
    SelectObject(dc, prev_bmp);
    let _ = DeleteObject(bmp.into());
    let _ = DeleteDC(dc);
    let _ = EndPaint(h, &ps);
}

unsafe extern "system" fn badge_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_PAINT => paint_badge(h),
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_TIMER => {
            let value = app::label();
            let changed = LABEL.with(|v| {
                let mut cur = v.borrow_mut();
                if *cur != value {
                    *cur = value.clone();
                    true
                } else {
                    false
                }
            });
            if changed {
                let _ = InvalidateRect(Some(h), None, false);
                emit(ShellEvent::LabelChanged(value));
            }
            if number("Hide", 0) != 0 {
                let mut info = LASTINPUTINFO {
                    cbSize: size_of::<LASTINPUTINFO>() as u32,
                    ..Default::default()
                };
                if GetLastInputInfo(&mut info).as_bool() {
                    let idle = GetMessageTime() as u32;
                    let _ = ShowWindow(
                        h,
                        if idle.wrapping_sub(info.dwTime) > 8000 {
                            SW_HIDE
                        } else {
                            SW_SHOWNOACTIVATE
                        },
                    );
                }
            }
        }
        WM_LBUTTONDOWN => {
            let mut p = POINT::default();
            let mut r = RECT::default();
            if GetCursorPos(&mut p).is_ok() && GetWindowRect(h, &mut r).is_ok() {
                DRAG.set(Some((p, r)));
                SetCapture(h);
            }
        }
        WM_MOUSEMOVE | WM_LBUTTONUP => {
            if !HOVERED.replace(true) {
                let mut tme = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: h,
                    dwHoverTime: 0,
                };
                let _ = TrackMouseEvent(&mut tme);
                let _ = InvalidateRect(Some(h), None, false);
            }
            if let Some((origin, rect)) = DRAG.get() {
                let mut p = POINT::default();
                let _ = GetCursorPos(&mut p);
                let x = rect.left + p.x - origin.x;
                let y = rect.top + p.y - origin.y;
                let _ = SetWindowPos(
                    h,
                    None,
                    x,
                    y,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                );
                if m == WM_LBUTTONUP {
                    DRAG.set(None);
                    let _ = ReleaseCapture();
                    if (x - rect.left).abs() + (y - rect.top).abs() < 4 {
                        if let Err(e) = app::switch() {
                            emit(ShellEvent::ActionError(e.message()));
                        } else {
                            emit(ShellEvent::StateChanged);
                        }
                    } else {
                        let _ = set("PosX", x.max(0) as u32);
                        let _ = set("PosY", y.max(0) as u32);
                    }
                }
            }
        }
        WM_MOUSELEAVE => {
            if HOVERED.replace(false) {
                let _ = InvalidateRect(Some(h), None, false);
            }
        }
        WM_CAPTURECHANGED => DRAG.set(None),
        _ => return DefWindowProcW(h, m, w, l),
    }
    LRESULT(0)
}

unsafe extern "system" fn helper_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        MSG_SHOW_WINDOW => emit(ShellEvent::ShowWindow),
        MSG_SYNC_HOTKEYS => {
            if let Err(e) = register_hotkeys(h) {
                emit(ShellEvent::HotkeyWarning(e.message()));
            }
        }
        MSG_SYNC_BADGE => {
            let _ = configure_badge();
        }
        WM_TIMER if w.0 == 2 => {
            let value = app::label();
            let changed = LABEL.with(|v| {
                let mut cur = v.borrow_mut();
                if *cur != value {
                    *cur = value.clone();
                    true
                } else {
                    false
                }
            });
            if changed {
                emit(ShellEvent::LabelChanged(value));
            }
        }
        WM_COMMAND if (w.0 & 0xffff) == 999 => {
            emit(ShellEvent::QuitApp);
            let _ = DestroyWindow(h);
        }
        WM_HOTKEY => {
            let result = match w.0 {
                0 => app::switch(),
                1 => app::toggle(),
                2 => app::cycle("Indicator", 1).and_then(|_| configure_badge()),
                _ => {
                    emit(ShellEvent::ShowWindow);
                    Ok(())
                }
            };
            match result {
                Ok(()) => emit(ShellEvent::StateChanged),
                Err(e) => emit(ShellEvent::ActionError(e.message())),
            }
        }
        MSG_TRAY => {
            let event = l.0 as u32;
            if event == WM_LBUTTONUP {
                emit(ShellEvent::ShowWindow);
            } else if event == WM_RBUTTONUP
                && let Ok(menu) = CreatePopupMenu()
            {
                let enabled_label = match app::enabled() {
                    Ok(true) => w!("Disable Araglyph"),
                    Ok(false) => w!("Enable Araglyph"),
                    Err(_) => w!("Toggle Araglyph"),
                };
                let ind_label = if number("Indicator", 0) != 0 {
                    w!("Hide floating indicator")
                } else {
                    w!("Show floating indicator")
                };
                let _ = AppendMenuW(menu, MF_STRING, 100, w!("Open Araglyph Settings"));
                let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
                let _ = AppendMenuW(menu, MF_STRING, 1100, enabled_label);
                let _ = AppendMenuW(menu, MF_STRING, 1101, w!("Switch English / Araglyph"));
                let _ = AppendMenuW(menu, MF_STRING, 1102, ind_label);
                let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
                let _ = AppendMenuW(menu, MF_STRING, 999, w!("Exit Araglyph"));
                let mut pt = POINT::default();
                let _ = GetCursorPos(&mut pt);
                let _ = SetForegroundWindow(h);
                let cmd = TrackPopupMenu(
                    menu,
                    TPM_RETURNCMD | TPM_RIGHTBUTTON,
                    pt.x,
                    pt.y,
                    None,
                    h,
                    None,
                )
                .0;
                let _ = DestroyMenu(menu);
                match cmd {
                    100 => emit(ShellEvent::ShowWindow),
                    1100 => match app::toggle() {
                        Ok(()) => emit(ShellEvent::StateChanged),
                        Err(e) => emit(ShellEvent::ActionError(e.message())),
                    },
                    1101 => match app::switch() {
                        Ok(()) => emit(ShellEvent::StateChanged),
                        Err(e) => emit(ShellEvent::ActionError(e.message())),
                    },
                    1102 => match app::cycle("Indicator", 1).and_then(|_| configure_badge()) {
                        Ok(()) => emit(ShellEvent::StateChanged),
                        Err(e) => emit(ShellEvent::ActionError(e.message())),
                    },
                    999 => {
                        emit(ShellEvent::QuitApp);
                        let _ = DestroyWindow(h);
                    }
                    _ => {}
                }
            }
        }
        WM_CLOSE => {
            let _ = DestroyWindow(h);
        }
        WM_DESTROY => {
            let _ = KillTimer(Some(h), 2);
            for i in 0..4 {
                let _ = UnregisterHotKey(Some(h), i);
            }
            let _ = update_tray(h, NIM_DELETE);
            let badge = FLOATING.take();
            if !badge.is_invalid() {
                let _ = DestroyWindow(badge);
            }
            PostQuitMessage(0);
        }
        _ => return DefWindowProcW(h, m, w, l),
    }
    LRESULT(0)
}
