//! Main GPUI application view for Araglyph Settings.
//! Implements the frameless Windows 11 Mica shell, collapsible/compact sidebar,
//! all six settings pages, live previews, asynchronous engine & diagnostics workers,
//! manual GitHub Releases update checker, keyboard navigation (`Ctrl+1..6`, `Ctrl+R`,
//! `Ctrl+S`, `Esc`), and native dialogs/toasts.

use crate::{
    app::{self, DiagnosticsReport, RELEASES_URL, UpdateResult},
    ui::{
        assets::AppIcon,
        components::*,
        shell::{ShellBridge, ShellEvent},
        theme::{
            ThemePreference, apply_windows_chrome, hsla, hsla_alpha, sync_gpui_theme, window_hwnd,
        },
    },
};
use crate::{
    language::{self, Task},
    ui::locale::tr,
};
use araglyph::{
    config::{
        arabic_punctuation, candidate_count, clear_paused_apps, list_paused_apps, number,
        remove_app_pause, set, set_arabic_punctuation, set_candidate_count,
    },
    design::{self, Palette, metrics},
    vocabulary as vocab,
};
use gpui::{
    App, AppContext, Context, Entity, FocusHandle, Focusable, FontWeight, InteractiveElement,
    IntoElement, KeyDownEvent, ParentElement, Render, StatefulInteractiveElement, Styled,
    Subscription, Window, WindowAppearance, div, prelude::FluentBuilder as _, px,
};
use gpui_component::{
    Disableable, Icon, Sizable, TitleBar, WindowExt,
    button::{Button, ButtonVariant, ButtonVariants},
    h_flex,
    input::{Input, InputEvent, InputState, Textarea, TextareaState},
    notification::Notification,
    scroll::ScrollableElement,
    slider::{Slider, SliderEvent, SliderState},
    switch::Switch,
    v_flex,
};
use std::{
    collections::VecDeque,
    future::Future,
    path::PathBuf,
    pin::Pin,
    sync::{Arc, Mutex, mpsc},
    task::{Context as TaskContext, Poll, Waker},
};

struct BridgeInner<T> {
    queue: VecDeque<T>,
    closed: bool,
    waker: Option<Waker>,
}

struct BridgeTx<T>(Arc<Mutex<BridgeInner<T>>>);
struct BridgeRx<T>(Arc<Mutex<BridgeInner<T>>>);

impl<T> BridgeTx<T> {
    fn send(&self, value: T) -> Result<(), ()> {
        let mut guard = self.0.lock().map_err(|_| ())?;
        if guard.closed {
            return Err(());
        }
        guard.queue.push_back(value);
        if let Some(w) = guard.waker.take() {
            w.wake();
        }
        Ok(())
    }
}

impl<T> Drop for BridgeTx<T> {
    fn drop(&mut self) {
        if let Ok(mut guard) = self.0.lock() {
            guard.closed = true;
            if let Some(w) = guard.waker.take() {
                w.wake();
            }
        }
    }
}

impl<T> BridgeRx<T> {
    fn recv(&self) -> BridgeRecv<'_, T> {
        BridgeRecv(&self.0)
    }
}

struct BridgeRecv<'a, T>(&'a Arc<Mutex<BridgeInner<T>>>);

impl<T> Future for BridgeRecv<'_, T> {
    type Output = Result<T, ()>;

    fn poll(self: Pin<&mut Self>, cx: &mut TaskContext<'_>) -> Poll<Self::Output> {
        let Ok(mut guard) = self.0.lock() else {
            return Poll::Ready(Err(()));
        };
        if let Some(item) = guard.queue.pop_front() {
            Poll::Ready(Ok(item))
        } else if guard.closed {
            Poll::Ready(Err(()))
        } else {
            guard.waker = Some(cx.waker().clone());
            Poll::Pending
        }
    }
}

fn smol_bridge_channel<T>() -> (BridgeTx<T>, BridgeRx<T>) {
    let inner = Arc::new(Mutex::new(BridgeInner {
        queue: VecDeque::new(),
        closed: false,
        waker: None,
    }));
    (BridgeTx(inner.clone()), BridgeRx(inner))
}
use windows::Win32::{
    Foundation::HWND,
    UI::WindowsAndMessaging::{SW_HIDE, SW_RESTORE, SetForegroundWindow, ShowWindow},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    General = 0,
    Typing = 1,
    Vocabulary = 2,
    Shortcuts = 3,
    Indicator = 4,
    Diagnostics = 5,
    Tools = 6,
}

impl Page {
    pub const ALL: [Page; 7] = [
        Page::General,
        Page::Typing,
        Page::Vocabulary,
        Page::Shortcuts,
        Page::Indicator,
        Page::Diagnostics,
        Page::Tools,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Page::General => "General",
            Page::Typing => "Typing",
            Page::Vocabulary => "Vocabulary",
            Page::Shortcuts => "Shortcuts",
            Page::Indicator => "Indicator",
            Page::Diagnostics => "Diagnostics",
            Page::Tools => "Language tools",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Page::General => {
                "Profile activation, system integration, appearance, and portable backups."
            }
            Page::Typing => {
                "Arabic candidate suggestions, smart URL protection, and learning behavior."
            }
            Page::Vocabulary => {
                "Custom Franco-to-Arabic dictionary entries (one Franco = Arabic pair per line)."
            }
            Page::Shortcuts => {
                "Global app shortcuts and in-composition keys. Windows handles Alt + Shift natively."
            }
            Page::Indicator => {
                "Always-accessible floating language badge. Drag to move, click to switch."
            }
            Page::Diagnostics => {
                "Standalone Rust engine status, Windows TSF & COM health, and repair."
            }
            Page::Tools => {
                "Convert Arabic to Franco, translate, edit or complete a sentence offline."
            }
        }
    }

    pub fn icon(self) -> AppIcon {
        match self {
            Page::General => AppIcon::Settings,
            Page::Typing => AppIcon::Keyboard,
            Page::Vocabulary => AppIcon::BookOpen,
            Page::Shortcuts => AppIcon::Command,
            Page::Indicator => AppIcon::Layers,
            Page::Diagnostics => AppIcon::Activity,
            Page::Tools => AppIcon::Languages,
        }
    }
}

pub const SHORTCUT_ROWS: [(&str, &str, &str, u32, bool); 6] = [
    (
        "SwitchKey",
        "Switch English and Araglyph",
        "Toggle active foreground keyboard between English and Araglyph",
        75,
        true,
    ),
    (
        "ToggleKey",
        "Enable or disable Araglyph",
        "Add or remove Araglyph from the Arabic (Egypt) input switcher",
        69,
        true,
    ),
    (
        "IndicatorKey",
        "Show or hide floating indicator",
        "Toggle visibility of the floating language badge",
        73,
        true,
    ),
    (
        "SettingsKey",
        "Open Araglyph settings",
        "Bring the Araglyph window to the foreground from anywhere",
        83,
        true,
    ),
    (
        "BypassKey",
        "English bypass for one word",
        "Keep the current word in Latin letters until Space or Enter",
        66,
        false,
    ),
    (
        "UndoKey",
        "Undo last conversion",
        "Restore the original Franco text at the current caret",
        85,
        false,
    ),
];

#[derive(Clone, Debug)]
enum EngineHealth {
    Checking,
    Ready { sample_count: usize },
    Error(String),
}

pub struct AraglyphApp {
    page: Page,
    focus_handle: FocusHandle,
    shell: Arc<Mutex<ShellBridge>>,
    mica_enabled: bool,
    is_dark: bool,
    system_appearance: WindowAppearance,

    // Live system & engine status
    engine_health: EngineHealth,
    active_label: String,
    tsf_enabled: Option<bool>,
    tsf_preferred: bool,
    autostart_on: bool,
    diag_report: Option<DiagnosticsReport>,
    diag_loading: bool,
    repair_running: bool,
    update_checking: bool,
    tool_input: Entity<TextareaState>,
    tool_busy: bool,
    tool_error: bool,
    tool_result: String,
    update_result: Option<UpdateResult>,
    paused_apps: Vec<String>,

    // Interactive Quick Franco Tester (General page)
    test_input: Entity<InputState>,
    test_results: Vec<String>,
    test_ai_ranked: bool,
    test_busy: bool,
    test_seq: u64,

    // Sliders (Typing & Indicator pages)
    font_slider: Entity<SliderState>,
    size_slider: Entity<SliderState>,
    opacity_slider: Entity<SliderState>,

    // Vocabulary editor & Quick-Add (Vocabulary page)
    vocab_editor: Entity<TextareaState>,
    vocab_franco_input: Entity<InputState>,
    vocab_arabic_input: Entity<InputState>,
    vocab_dirty: bool,
    custom_word_count: usize,
    shortcut_count: usize,
    learned_word_count: usize,

    // Interactive shortcut key-capture state
    capturing_shortcut: Option<&'static str>,

    _subscriptions: Vec<Subscription>,
}

impl Focusable for AraglyphApp {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl AraglyphApp {
    pub fn new(
        shell: Arc<Mutex<ShellBridge>>,
        shell_rx: mpsc::Receiver<ShellEvent>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus_handle = cx.focus_handle();
        let system_appearance = window.appearance();
        let mica_enabled = app::backdrop_mica();
        let is_dark = ThemePreference::current().resolve_dark(system_appearance);

        sync_gpui_theme(is_dark, mica_enabled, cx);
        apply_windows_chrome(window, is_dark, mica_enabled);

        let font_px = number("CandidateSize", 16).clamp(14, 36) as f32;
        let badge_size = number("Size", 100).clamp(75, 175) as f32;
        let badge_opacity = number("Opacity", 92).clamp(40, 100) as f32;

        let font_slider = cx.new(|_| {
            SliderState::new()
                .min(14.0)
                .max(36.0)
                .step(2.0)
                .default_value(font_px)
        });
        let size_slider = cx.new(|_| {
            SliderState::new()
                .min(75.0)
                .max(175.0)
                .step(5.0)
                .default_value(badge_size)
        });
        let opacity_slider = cx.new(|_| {
            SliderState::new()
                .min(40.0)
                .max(100.0)
                .step(5.0)
                .default_value(badge_opacity)
        });

        let test_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(tr("Try typing Franco (e.g. ezayak, 7abibi, shokran)..."))
        });
        let tool_input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .rows(5)
                .placeholder(tr("Type or paste a sentence here…"))
        });

        let (initial_vocab_text, custom_word_count, shortcut_count, learned_word_count) =
            Self::read_vocab_summary();
        let vocab_editor = cx.new(|cx| {
            TextareaState::new(window, cx)
                .rows(12)
                .placeholder("One entry per line, for example:\n7abibi = حبيبي\nshokran = شكرا")
                .default_value(initial_vocab_text)
        });
        let vocab_franco_input =
            cx.new(|cx| InputState::new(window, cx).placeholder(tr("Franco or /shortcut")));
        let vocab_arabic_input =
            cx.new(|cx| InputState::new(window, cx).placeholder(tr("Word or phrase")));

        let mut subscriptions = Vec::new();

        // Live Windows 11 system theme observer (Automatic Dark/Light detection)
        let theme_entity = cx.entity().downgrade();
        subscriptions.push(window.observe_window_appearance(move |window, cx| {
            if let Some(view) = theme_entity.upgrade() {
                view.update(cx, |this, cx| {
                    this.system_appearance = window.appearance();
                    if ThemePreference::current() == ThemePreference::System {
                        this.apply_theme(window, cx);
                    }
                });
            }
        }));

        // Close-to-tray interception
        let shell_close = shell.clone();
        window.on_window_should_close(cx, move |window, cx| {
            let close_to_tray =
                number("Tray", 0) != 0 && shell_close.lock().ok().is_some_and(|s| s.has_tray());
            if close_to_tray {
                if let Some(hwnd) = window_hwnd(window) {
                    unsafe {
                        let _ = ShowWindow(hwnd, SW_HIDE);
                    }
                }
                false
            } else {
                if let Ok(mut guard) = shell_close.lock() {
                    guard.shutdown();
                }
                cx.quit();
                true
            }
        });

        // Slider subscriptions
        subscriptions.push(
            cx.subscribe(&font_slider, |_this, _, ev: &SliderEvent, cx| {
                let SliderEvent::Change(val) = ev else {
                    return;
                };
                let px_val = (val.start().round() as u32).clamp(14, 36);
                if number("CandidateSize", 16) != px_val {
                    let _ = set("CandidateSize", px_val);
                    cx.notify();
                }
            }),
        );
        subscriptions.push(cx.subscribe(&size_slider, |this, _, ev: &SliderEvent, cx| {
            let SliderEvent::Change(val) = ev else {
                return;
            };
            let pct = (val.start().round() as u32).clamp(75, 175);
            if number("Size", 100) != pct {
                let _ = set("Size", pct);
                this.sync_badge();
                cx.notify();
            }
        }));
        subscriptions.push(
            cx.subscribe(&opacity_slider, |this, _, ev: &SliderEvent, cx| {
                let SliderEvent::Change(val) = ev else {
                    return;
                };
                let pct = (val.start().round() as u32).clamp(40, 100);
                if number("Opacity", 92) != pct {
                    let _ = set("Opacity", pct);
                    this.sync_badge();
                    cx.notify();
                }
            }),
        );

        // Vocabulary dirty flag tracking
        subscriptions.push(cx.subscribe(&vocab_editor, |this, _, ev: &InputEvent, cx| {
            if matches!(ev, InputEvent::Change) && !this.vocab_dirty {
                this.vocab_dirty = true;
                cx.notify();
            }
        }));

        // Live Franco quick-tester subscription (supports single words and multi-word sentence context)
        subscriptions.push(
            cx.subscribe(&test_input, |this, state, ev: &InputEvent, cx| {
                if matches!(ev, InputEvent::Change) {
                    let raw = state.read(cx).value().to_string();
                    this.query_test_phrase(raw, cx);
                }
            }),
        );

        let mut this = Self {
            page: Page::General,
            focus_handle,
            shell,
            mica_enabled,
            is_dark,
            system_appearance,
            engine_health: EngineHealth::Checking,
            active_label: app::label(),
            tsf_enabled: app::enabled().ok(),
            tsf_preferred: app::is_preferred_arabic(),
            autostart_on: app::autostart(),
            diag_report: None,
            diag_loading: false,
            repair_running: false,
            update_checking: false,
            tool_input,
            tool_busy: false,
            tool_error: false,
            tool_result: String::new(),
            update_result: None,
            paused_apps: list_paused_apps(),
            test_input,
            test_results: Vec::new(),
            test_ai_ranked: false,
            test_busy: false,
            test_seq: 0,
            font_slider,
            size_slider,
            opacity_slider,
            vocab_editor,
            vocab_franco_input,
            vocab_arabic_input,
            vocab_dirty: false,
            custom_word_count,
            shortcut_count,
            learned_word_count,
            capturing_shortcut: None,
            _subscriptions: subscriptions,
        };

        this.check_engine_async(cx);
        this.refresh_diagnostics_async(cx);
        this.start_shell_event_pump(shell_rx, window, cx);
        if number("AiSuggestions", 0) == 1
            && language::installed()
            && !std::env::args().any(|a| a == "--smoke")
        {
            std::thread::spawn(araglyph::ai_worker::ensure_started);
        }
        this.focus_handle.focus(window, cx);
        this
    }

    pub fn set_page(&mut self, page: Page, cx: &mut Context<Self>) {
        if self.page != page {
            self.page = page;
            self.capturing_shortcut = None;
            if page == Page::Typing {
                self.paused_apps = list_paused_apps();
            }
            if page == Page::Diagnostics && self.diag_report.is_none() {
                self.refresh_diagnostics_async(cx);
            }
            cx.notify();
        }
    }

    fn read_vocab_summary() -> (String, usize, usize, usize) {
        match vocab::read() {
            Ok(words) => {
                let mut custom = 0usize;
                let mut shortcuts = 0usize;
                let mut learned = 0usize;
                let mut text = String::new();
                for ((kind, key), val) in &words {
                    if *kind == 'D' {
                        custom += 1;
                        text.push_str(&format!("{key} = {val}\n"));
                    } else if *kind == 'S' {
                        shortcuts += 1;
                        text.push_str(&format!("/{key} = {val}\n"));
                    } else if *kind == 'L' {
                        learned += 1;
                    }
                }
                (text, custom, shortcuts, learned)
            }
            Err(_) => (String::new(), 0, 0, 0),
        }
    }

    fn reload_vocab_into_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (text, custom, shortcuts, learned) = Self::read_vocab_summary();
        self.custom_word_count = custom;
        self.shortcut_count = shortcuts;
        self.learned_word_count = learned;
        self.vocab_dirty = false;
        self.vocab_editor.update(cx, |state, cx| {
            state.set_value(text, window, cx);
        });
    }

    fn sync_sliders_from_config(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let font_px = number("CandidateSize", 16).clamp(14, 36) as f32;
        let badge_size = number("Size", 100).clamp(75, 175) as f32;
        let badge_opacity = number("Opacity", 92).clamp(40, 100) as f32;
        self.font_slider
            .update(cx, |s, cx| s.set_value(font_px, window, cx));
        self.size_slider
            .update(cx, |s, cx| s.set_value(badge_size, window, cx));
        self.opacity_slider
            .update(cx, |s, cx| s.set_value(badge_opacity, window, cx));
    }

    fn sync_badge(&self) {
        if let Ok(guard) = self.shell.lock() {
            guard.sync_badge();
        }
    }

    fn sync_hotkeys(&self) {
        if let Ok(guard) = self.shell.lock() {
            guard.sync_hotkeys();
        }
    }

    fn refresh_live_flags(&mut self) {
        self.active_label = app::label();
        self.tsf_enabled = app::enabled().ok();
        self.tsf_preferred = app::is_preferred_arabic();
        self.autostart_on = app::autostart();
        self.paused_apps = list_paused_apps();
    }

    fn apply_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let pref = ThemePreference::current();
        self.is_dark = pref.resolve_dark(self.system_appearance);
        sync_gpui_theme(self.is_dark, self.mica_enabled, cx);
        apply_windows_chrome(window, self.is_dark, self.mica_enabled);
        self.sync_badge();
        cx.notify();
    }

    fn start_shell_event_pump(
        &self,
        rx: mpsc::Receiver<ShellEvent>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let handle = window.window_handle();
        let entity = cx.entity().downgrade();
        // Blocking recv on a dedicated std thread bridged into GPUI only when an
        // OS shell event actually occurs — 0 wakeups/sec and ~0% idle CPU.
        let (async_tx, async_rx) = smol_bridge_channel();
        std::thread::Builder::new()
            .name("Araglyph Event Bridge".into())
            .spawn(move || {
                while let Ok(ev) = rx.recv() {
                    let is_quit = matches!(ev, ShellEvent::QuitApp);
                    if async_tx.send(ev).is_err() || is_quit {
                        break;
                    }
                }
            })
            .ok();

        cx.spawn(async move |_, cx| {
            while let Ok(ev) = async_rx.recv().await {
                let mut should_break = false;
                let _ = handle.update(cx, |_, window, cx| {
                    let Some(view) = entity.upgrade() else {
                        should_break = true;
                        return;
                    };
                    match ev {
                        ShellEvent::ShowWindow => {
                            if let Some(hwnd) = window_hwnd(window) {
                                unsafe {
                                    let _ = ShowWindow(hwnd, SW_RESTORE);
                                    let _ = SetForegroundWindow(hwnd);
                                }
                            }
                            window.activate_window();
                        }
                        ShellEvent::QuitApp => {
                            should_break = true;
                            window.remove_window();
                            cx.quit();
                        }
                        ShellEvent::HotkeyWarning(msg) => {
                            window.push_notification(
                                Notification::warning(msg).title(tr("Shortcut Unavailable")),
                                cx,
                            );
                        }
                        ShellEvent::ActionError(msg) => {
                            window
                                .push_notification(Notification::error(msg).title("Araglyph"), cx);
                        }
                        ShellEvent::StateChanged => {
                            view.update(cx, |this, cx| {
                                this.refresh_live_flags();
                                cx.notify();
                            });
                        }
                        ShellEvent::LabelChanged(lbl) => {
                            view.update(cx, |this, cx| {
                                if this.active_label != lbl {
                                    this.active_label = lbl;
                                    cx.notify();
                                }
                            });
                        }
                    }
                });
                if should_break {
                    break;
                }
            }
        })
        .detach();
    }

    fn check_engine_async(&mut self, cx: &mut Context<Self>) {
        self.engine_health = EngineHealth::Checking;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { araglyph::Engine::connect().and_then(|e| e.query("ezayak")) })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.engine_health = match res {
                    Ok(v) if !v.is_empty() => EngineHealth::Ready {
                        sample_count: v.len(),
                    },
                    Ok(_) => EngineHealth::Error("Engine returned no candidates".into()),
                    Err(e) => {
                        EngineHealth::Error(format!("Engine error 0x{:08X}", e.code().0 as u32))
                    }
                };
                cx.notify();
            });
        })
        .detach();
    }

    fn check_updates_async(&mut self, cx: &mut Context<Self>) {
        if self.update_checking {
            return;
        }
        let install = number("InstallOnCheck", 0) == 1 && !self.vocab_dirty;
        self.update_checking = true;
        self.update_result = None;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { app::check_github_release(install) })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.update_checking = false;
                this.update_result = Some(res);
                cx.notify();
            });
        })
        .detach();
    }

    fn refresh_diagnostics_async(&mut self, cx: &mut Context<Self>) {
        self.diag_loading = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let report = cx
                .background_executor()
                .spawn(async move { app::inspect_diagnostics() })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.active_label = report.active_label.clone();
                this.tsf_enabled = if report.tsf_registered {
                    Some(report.tsf_enabled)
                } else {
                    None
                };
                this.tsf_preferred = app::is_preferred_arabic();
                this.autostart_on = app::autostart();
                this.diag_report = Some(report);
                this.diag_loading = false;
                cx.notify();
            });
        })
        .detach();
    }

    fn query_test_phrase(&mut self, raw: String, cx: &mut Context<Self>) {
        self.test_seq = self.test_seq.wrapping_add(1);
        let seq = self.test_seq;
        let words: Vec<String> = raw.split_whitespace().map(str::to_owned).collect();
        let Some(token) = words.last().cloned() else {
            self.test_results.clear();
            self.test_ai_ranked = false;
            self.test_busy = false;
            cx.notify();
            return;
        };
        if token.is_empty() || !token.is_ascii() || token.len() > 64 {
            self.test_results.clear();
            self.test_ai_ranked = false;
            self.test_busy = false;
            cx.notify();
            return;
        }
        let preceding = words[..words.len().saturating_sub(1)].to_vec();
        self.test_ai_ranked = false;
        self.test_busy = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let token_for_ai = token.clone();
            let (res, hist_str) = cx
                .background_executor()
                .spawn(async move {
                    let Ok(engine) = araglyph::Engine::connect() else {
                        return (Vec::new(), String::new());
                    };
                    let mut history_words: Vec<String> = Vec::new();
                    for prev_tok in preceding {
                        if prev_tok.is_ascii() && prev_tok.len() <= 64 {
                            let hist = if history_words.is_empty() {
                                None
                            } else {
                                Some(history_words.join(" "))
                            };
                            if let Ok(list) = engine.suggest(&prev_tok, hist.as_deref(), 1)
                                && let Some(top) = list.first()
                            {
                                history_words.extend(top.split_whitespace().map(str::to_owned));
                                if history_words.len() > 3 {
                                    let drop_n = history_words.len() - 3;
                                    history_words.drain(..drop_n);
                                }
                            }
                        }
                    }
                    let hist = history_words.join(" ");
                    let list = engine
                        .suggest(&token, (!hist.is_empty()).then_some(hist.as_str()), 6)
                        .unwrap_or_default()
                        .into_iter()
                        .take(6)
                        .collect();
                    (list, hist)
                })
                .await;
            let list_for_ai = res.clone();
            let _ = this.update(cx, |this, cx| {
                if this.test_seq != seq {
                    return;
                }
                this.test_busy = false;
                this.test_results = res;
                cx.notify();
            });
            if number("AiSuggestions", 0) == 1
                && language::installed()
                && token_for_ai.len() >= 3
                && list_for_ai.len() >= 2
            {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(250))
                    .await;
                let still_current = this
                    .update(cx, |this, _| this.test_seq == seq)
                    .unwrap_or(false);
                if !still_current {
                    return;
                }
                let ranked = cx
                    .background_executor()
                    .spawn(async move {
                        araglyph::live_ai::rank_preview(&token_for_ai, &hist_str, list_for_ai)
                    })
                    .await;
                if let Some(updated) = ranked {
                    let _ = this.update(cx, |this, cx| {
                        if this.test_seq != seq {
                            return;
                        }
                        this.test_results = updated;
                        this.test_ai_ranked = true;
                        cx.notify();
                    });
                }
            }
        })
        .detach();
    }

    fn save_vocabulary(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let content = self.vocab_editor.read(cx).value().to_string();
        let mut lines = String::new();
        for (idx, line) in content
            .lines()
            .enumerate()
            .filter(|(_, l)| !l.trim().is_empty())
        {
            let Some((key, value)) = line.split_once('=') else {
                window.push_notification(
                    Notification::error(format!(
                        "Line {} must use the format: Franco = Arabic",
                        idx + 1
                    ))
                    .title(tr("Vocabulary Format Error")),
                    cx,
                );
                return;
            };
            lines.push_str(&vocab::editor_entry(key.trim(), value.trim()));
        }

        let result = (|| {
            let parsed = vocab::parse_words(&lines)?;
            let mut words = vocab::read()?;
            words.retain(|(k, _), _| *k == 'L');
            words.extend(parsed);
            vocab::write(&words)
        })();

        match result {
            Ok(()) => {
                self.reload_vocab_into_editor(window, cx);
                window.push_notification(
                    Notification::success(format!(
                        "Saved {} custom words and {} personal shortcuts.",
                        self.custom_word_count, self.shortcut_count
                    ))
                    .title(tr("Vocabulary Saved")),
                    cx,
                );
            }
            Err(e) => {
                window.push_notification(
                    Notification::error(e.message()).title(tr("Could Not Save Vocabulary")),
                    cx,
                );
            }
        }
        cx.notify();
    }

    fn quick_add_vocabulary(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let franco = self.vocab_franco_input.read(cx).value().trim().to_owned();
        let arabic = self.vocab_arabic_input.read(cx).value().trim().to_owned();
        if franco.is_empty() || arabic.is_empty() {
            window.push_notification(
                Notification::warning(tr("Enter both a Franco word and its Arabic text."))
                    .title(tr("Incomplete Entry")),
                cx,
            );
            return;
        }
        let candidate_line = vocab::editor_entry(&franco, &arabic);
        if let Err(e) = vocab::parse_words(&candidate_line) {
            window.push_notification(
                Notification::error(e.message()).title(tr("Invalid Entry")),
                cx,
            );
            return;
        }
        let mut current = self.vocab_editor.read(cx).value().to_string();
        if !current.is_empty() && !current.ends_with('\n') {
            current.push('\n');
        }
        current.push_str(&format!("{franco} = {arabic}\n"));
        self.vocab_editor
            .update(cx, |state, cx| state.set_value(current, window, cx));
        self.vocab_franco_input
            .update(cx, |state, cx| state.set_value("", window, cx));
        self.vocab_arabic_input
            .update(cx, |state, cx| state.set_value("", window, cx));
        self.save_vocabulary(window, cx);
    }

    fn assign_shortcut_letter(
        &mut self,
        key_name: &'static str,
        letter_vk: u32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !(65..=90).contains(&letter_vk) {
            return;
        }
        // Reject duplicate shortcut across all 6 keys
        for &(other, _, _, def, _) in &SHORTCUT_ROWS {
            if other != key_name && number(other, def) == letter_vk {
                window.push_notification(
                    Notification::warning(format!(
                        "Ctrl + Alt + {} is already assigned to another Araglyph shortcut.",
                        letter_vk as u8 as char
                    ))
                    .title(tr("Duplicate Shortcut")),
                    cx,
                );
                return;
            }
        }
        if let Err(e) = set(key_name, letter_vk) {
            window.push_notification(
                Notification::error(e.message()).title(tr("Shortcut Error")),
                cx,
            );
            return;
        }
        self.capturing_shortcut = None;
        self.sync_hotkeys();
        window.push_notification(
            Notification::success(format!(
                "Shortcut updated to Ctrl + Alt + {}.",
                letter_vk as u8 as char
            ))
            .title(tr("Shortcut Saved")),
            cx,
        );
        cx.notify();
    }

    fn cycle_shortcut_letter(
        &mut self,
        key_name: &'static str,
        default_vk: u32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let old = number(key_name, default_vk);
        let next = (1..26)
            .map(|i| 65 + (old.saturating_sub(65) + i) % 26)
            .find(|cand| {
                !SHORTCUT_ROWS
                    .iter()
                    .any(|&(other, _, _, def, _)| number(other, def) == *cand)
            });
        if let Some(vk) = next {
            self.assign_shortcut_letter(key_name, vk, window, cx);
        }
    }

    fn trigger_export(&mut self, words: bool, window: &mut Window, cx: &mut Context<Self>) {
        let hwnd = window_hwnd(window).unwrap_or(HWND::default());
        match app::pick_file(hwnd, true, words) {
            Ok(Some(path)) => match app::save_file(&path, words) {
                Ok(()) => {
                    let kind = if words {
                        tr("Vocabulary exported")
                    } else {
                        tr("Backup saved")
                    };
                    window.push_notification(
                        Notification::success(format!(
                            "{kind} to {}.",
                            path.file_name()
                                .map(|n| n.to_string_lossy().to_string())
                                .unwrap_or_else(|| path.display().to_string())
                        ))
                        .title(kind),
                        cx,
                    );
                }
                Err(e) => {
                    window.push_notification(
                        Notification::error(e.message()).title(tr("Export Failed")),
                        cx,
                    );
                }
            },
            Ok(None) => {}
            Err(e) => {
                window.push_notification(
                    Notification::error(e.message()).title(tr("File Dialog Error")),
                    cx,
                );
            }
        }
    }

    fn trigger_import(&mut self, words: bool, window: &mut Window, cx: &mut Context<Self>) {
        let hwnd = window_hwnd(window).unwrap_or(HWND::default());
        let path: PathBuf = match app::pick_file(hwnd, false, words) {
            Ok(Some(p)) => p,
            Ok(None) => return,
            Err(e) => {
                window.push_notification(
                    Notification::error(e.message()).title(tr("File Dialog Error")),
                    cx,
                );
                return;
            }
        };

        let entity = cx.entity().downgrade();
        let file_label = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| path.display().to_string());
        let desc = if words {
            if crate::ui::locale::arabic() {
                format!("استبدال المفردات الشخصية والاختيارات المحفوظة بمحتويات «{file_label}»؟")
            } else {
                format!("Replace your current custom and learned vocabulary with \"{file_label}\"?")
            }
        } else {
            if crate::ui::locale::arabic() {
                format!("استبدال التفضيلات والمفردات بالنسخة «{file_label}»؟")
            } else {
                format!("Replace core preferences and vocabulary from backup \"{file_label}\"?")
            }
        };

        window.open_alert_dialog(cx, move |dialog, _, _| {
            let path_ok = path.clone();
            let ent_ok = entity.clone();
            dialog
                .title(if words {
                    tr("Import Vocabulary")
                } else {
                    tr("Restore Backup")
                })
                .description(desc.clone())
                .ok_text(if words { tr("Import") } else { tr("Restore") })
                .ok_variant(ButtonVariant::Primary)
                .show_cancel(true)
                .cancel_text(tr("Cancel"))
                .on_ok(move |_, window, cx| {
                    match app::load_file(&path_ok, words) {
                        Ok(()) => {
                            if let Some(view) = ent_ok.upgrade() {
                                view.update(cx, |this, cx| {
                                    this.apply_theme(window, cx);
                                    this.sync_sliders_from_config(window, cx);
                                    this.reload_vocab_into_editor(window, cx);
                                    this.sync_hotkeys();
                                    this.sync_badge();
                                    this.refresh_live_flags();
                                    cx.notify();
                                });
                            }
                            window.push_notification(
                                Notification::success(if words {
                                    tr("Vocabulary imported successfully.")
                                } else {
                                    tr("Preferences and vocabulary restored.")
                                })
                                .title(tr("Restore Complete")),
                                cx,
                            );
                        }
                        Err(e) => {
                            window.push_notification(
                                Notification::error(e.message()).title(tr("Import Failed")),
                                cx,
                            );
                        }
                    }
                    true
                })
        });
    }

    fn confirm_restore_previous(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let entity = cx.entity().downgrade();
        window.open_alert_dialog(cx, move |dialog, _, _| {
            let ent = entity.clone();
            dialog
                .title(tr("Restore local backup?"))
                .description(tr("This safely restores your previous local snapshot of words, shortcuts, learned choices, and preferences. Export your current setup first if you want to keep both."))
                .ok_text(tr("Restore"))
                .show_cancel(true)
                .cancel_text(tr("Cancel"))
                .on_ok(move |_, window, cx| {
                    match vocab::restore_previous() {
                        Ok(()) => {
                            if let Some(view) = ent.upgrade() {
                                view.update(cx, |this, cx| {
                                    this.apply_theme(window, cx);
                                    this.sync_sliders_from_config(window, cx);
                                    this.reload_vocab_into_editor(window, cx);
                                    this.sync_hotkeys();
                                    this.sync_badge();
                                    this.refresh_live_flags();
                                    cx.notify();
                                });
                            }
                            window.push_notification(
                                Notification::success(tr("Previous local backup restored.")).title(tr("Restore Complete")),
                                cx,
                            );
                        }
                        Err(_) => {
                            window.push_notification(
                                Notification::error(tr("No valid local backup could be read or restored.")).title(tr("Restore Failed")),
                                cx,
                            );
                        }
                    }
                    true
                })
        });
    }

    fn confirm_clear_learned(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let entity = cx.entity().downgrade();
        window.open_alert_dialog(cx, move |dialog, _, _| {
            let ent = entity.clone();
            dialog
                .title(tr("Clear Learned Choices"))
                .description(
                    tr("Clear learned choices from your active vocabulary? Custom entries stay intact. A local backup may retain older choices."),
                )
                .ok_text(tr("Clear Learned"))
                .ok_variant(ButtonVariant::Danger)
                .show_cancel(true)
                .cancel_text(tr("Cancel"))
                .on_ok(move |_, window, cx| {
                    let res = vocab::read().and_then(|mut words| {
                        words.retain(|(kind, _), _| *kind != 'L');
                        vocab::write(&words)
                    });
                    match res {
                        Ok(()) => {
                            if let Some(view) = ent.upgrade() {
                                view.update(cx, |this, cx| {
                                    this.reload_vocab_into_editor(window, cx);
                                    cx.notify();
                                });
                            }
                            window.push_notification(
                                Notification::success(tr("Learned selections cleared.")).title(tr("Reset Complete")),
                                cx,
                            );
                        }
                        Err(e) => {
                            window.push_notification(
                                Notification::error(e.message()).title(tr("Could Not Reset")),
                                cx,
                            );
                        }
                    }
                    true
                })
        });
    }

    fn trigger_repair(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.repair_running {
            return;
        }
        let plan = match app::repair_plan() {
            Ok(plan) => plan,
            Err(e) => {
                window.push_notification(
                    Notification::error(e.message()).title(tr("Repair Preflight Failed")),
                    cx,
                );
                return;
            }
        };

        let question = if plan.is_empty() {
            tr("Both 32-bit and 64-bit COM registrations are intact. Verify activation and the installed engine for both architectures without making system changes?").to_owned()
        } else {
            format!(
                "Restore missing Araglyph COM registration for {plan:?}-bit applications and verify activation? Windows will request administrator permission."
            )
        };

        let entity = cx.entity().downgrade();
        let raw_hwnd = window_hwnd(window).map_or(0usize, |h| h.0 as usize);
        let plan_arc = Arc::new(plan);

        window.open_alert_dialog(cx, move |dialog, _, _| {
            let ent = entity.clone();
            let plan_run = plan_arc.clone();
            dialog
                .title(tr("Repair & Verify Araglyph"))
                .description(question.clone())
                .ok_text(if plan_run.is_empty() {
                    tr("Run Probes")
                } else {
                    tr("Repair Now")
                })
                .ok_variant(ButtonVariant::Primary)
                .show_cancel(true)
                .cancel_text(tr("Cancel"))
                .on_ok(move |_, window, cx| {
                    let Some(view) = ent.upgrade() else {
                        return true;
                    };
                    let handle = window.window_handle();
                    let plan_bg = plan_run.clone();
                    view.update(cx, |this, cx| {
                        this.repair_running = true;
                        cx.notify();
                        cx.spawn(async move |this_weak, cx| {
                            let res = cx
                                .background_executor()
                                .spawn(async move {
                                    app::execute_repair(HWND(raw_hwnd as *mut _), &plan_bg)
                                })
                                .await;
                            let _ = handle.update(cx, |_, window, cx| {
                                if let Some(v) = this_weak.upgrade() {
                                    v.update(cx, |this, cx| {
                                        this.repair_running = false;
                                        this.refresh_diagnostics_async(cx);
                                        cx.notify();
                                    });
                                }
                                match res {
                                    Ok(msg) => {
                                        window.push_notification(
                                            Notification::success(msg)
                                                .title(tr("Verification Passed")),
                                            cx,
                                        );
                                    }
                                    Err(e) => {
                                        window.push_notification(
                                            Notification::error(e.message())
                                                .title(tr("Repair Failed")),
                                            cx,
                                        );
                                    }
                                }
                            });
                        })
                        .detach();
                    });
                    true
                })
        });
    }

    fn handle_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Live shortcut letter capture mode on Shortcuts page
        if let Some(target_key) = self.capturing_shortcut {
            if event.keystroke.key == "escape" {
                self.capturing_shortcut = None;
                cx.notify();
                window.prevent_default();
                return;
            }
            if event.keystroke.key.len() == 1 {
                let b = event.keystroke.key.as_bytes()[0].to_ascii_uppercase();
                if (b'A'..=b'Z').contains(&b) {
                    self.assign_shortcut_letter(target_key, b as u32, window, cx);
                    window.prevent_default();
                    return;
                }
            }
            return;
        }

        // App-level keyboard shortcuts (Ctrl+1..6, Ctrl+R, Ctrl+S)
        let m = &event.keystroke.modifiers;
        if m.control && !m.alt && !m.shift && !m.platform {
            match event.keystroke.key.as_str() {
                "1" => self.set_page(Page::General, cx),
                "2" => self.set_page(Page::Typing, cx),
                "3" => self.set_page(Page::Vocabulary, cx),
                "4" => self.set_page(Page::Shortcuts, cx),
                "5" => self.set_page(Page::Indicator, cx),
                "7" => self.set_page(Page::Tools, cx),
                "6" => self.set_page(Page::Diagnostics, cx),
                "r" => {
                    self.check_engine_async(cx);
                    self.refresh_diagnostics_async(cx);
                }
                "s" if self.page == Page::Vocabulary => {
                    self.save_vocabulary(window, cx);
                }
                _ => return,
            }
            window.prevent_default();
        }
    }

    fn render_title_bar(&self, p: Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let is_araglyph = self.active_label == "ARAG";
        let theme_icon = match ThemePreference::current() {
            ThemePreference::System => AppIcon::Monitor,
            ThemePreference::Light => AppIcon::Sun,
            ThemePreference::Dark => AppIcon::Moon,
        };
        let theme_tip = match ThemePreference::current() {
            ThemePreference::System => "Theme: System (click to cycle)",
            ThemePreference::Light => "Theme: Light (click to cycle)",
            ThemePreference::Dark => "Theme: Dark (click to cycle)",
        };

        TitleBar::new()
            .h(px(metrics::TITLE_BAR_HEIGHT))
            .bg(hsla_alpha(
                p.title_bar,
                if self.mica_enabled { 0.65 } else { 1.0 },
            ))
            .border_b_1()
            .border_color(hsla_alpha(p.border, 0.7))
            .child(
                h_flex()
                    .w_full()
                    .h_full()
                    .items_center()
                    .justify_between()
                    .pr(px(12.))
                    .child(
                        h_flex()
                            .items_center()
                            .gap(px(8.))
                            .child(brand_wordmark(24., p))
                            .child(
                                div()
                                    .text_size(px(11.5))
                                    .text_color(hsla(p.text_subtle))
                                    .child("·  One language. Two scripts."),
                            ),
                    )
                    .child(
                        h_flex()
                            .items_center()
                            .gap(px(6.))
                            .child(
                                div()
                                    .id("title-lang-switch")
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        if let Err(e) = app::switch() {
                                            window.push_notification(
                                                Notification::error(e.message())
                                                    .title(tr("Language Switch")),
                                                cx,
                                            );
                                        } else {
                                            this.refresh_live_flags();
                                            cx.notify();
                                        }
                                    }))
                                    .child(status_pill(
                                        self.active_label.clone(),
                                        if is_araglyph {
                                            Tone::Accent
                                        } else {
                                            Tone::Neutral
                                        },
                                        None,
                                        p,
                                    )),
                            )
                            .child(
                                Button::new("title-theme-cycle")
                                    .ghost()
                                    .xsmall()
                                    .icon(theme_icon)
                                    .tooltip(theme_tip)
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        let _ = app::cycle("Theme", 1);
                                        this.apply_theme(window, cx);
                                    })),
                            ),
                    ),
            )
    }

    fn render_sidebar(&self, p: Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let sidebar_alpha = if self.mica_enabled {
            if p.is_dark {
                metrics::MICA_SIDEBAR_ALPHA_DARK
            } else {
                metrics::MICA_SIDEBAR_ALPHA_LIGHT
            }
        } else {
            1.0
        };

        let (health_label, health_tone) = match &self.engine_health {
            EngineHealth::Checking => ("Checking engine...", Tone::Neutral),
            EngineHealth::Ready { .. } => ("Offline Engine Ready", Tone::Success),
            EngineHealth::Error(_) => ("Engine Unavailable", Tone::Danger),
        };

        let mut nav_list = v_flex().w_full().gap(px(3.));
        for (idx, page) in Page::ALL.into_iter().enumerate() {
            let active = self.page == page;
            let fg = if active {
                hsla(p.text)
            } else {
                hsla(p.text_muted)
            };
            let icon_fg = if active {
                hsla(p.accent)
            } else {
                hsla(p.text_muted)
            };

            let mut item = h_flex()
                .id(("nav-item", idx))
                .w_full()
                .h(px(36.))
                .px(px(10.))
                .rounded(px(8.))
                .items_center()
                .justify_between()
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.set_page(page, cx);
                }));

            if active {
                item = item
                    .bg(hsla(p.accent_soft))
                    .border_1()
                    .border_color(hsla_alpha(p.accent, 0.25));
            } else {
                item = item
                    .border_1()
                    .border_color(gpui::transparent_black())
                    .hover(move |s| s.bg(hsla_alpha(p.surface_hover, 0.72)));
            }

            nav_list = nav_list.child(
                item.child(
                    h_flex()
                        .items_center()
                        .gap(px(10.))
                        .child(div().w(px(3.)).h(px(16.)).rounded_full().bg(if active {
                            hsla(p.brand_cyan)
                        } else {
                            gpui::transparent_black()
                        }))
                        .child(Icon::new(page.icon()).size(px(15.5)).text_color(icon_fg))
                        .child(
                            div()
                                .text_size(px(13.))
                                .font_weight(if active {
                                    FontWeight::SEMIBOLD
                                } else {
                                    FontWeight::MEDIUM
                                })
                                .text_color(fg)
                                .child(tr(page.title())),
                        ),
                )
                .when(page == Page::Vocabulary && self.vocab_dirty, |el| {
                    el.child(div().size(px(6.)).rounded_full().bg(hsla(p.warning)))
                }),
            );
        }

        v_flex()
            .w(px(metrics::SIDEBAR_WIDTH))
            .flex_shrink_0()
            .h_full()
            .bg(hsla_alpha(p.sidebar, sidebar_alpha))
            .border_r_1()
            .border_color(hsla(p.border))
            .px(px(12.))
            .py(px(14.))
            .justify_between()
            .child(
                v_flex()
                    .gap(px(16.))
                    .child(
                        v_flex()
                            .px(px(8.))
                            .gap(px(4.))
                            .child(brand_wordmark(38., p))
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(hsla(p.text_muted))
                                    .child(tr("One language. Two scripts.")),
                            ),
                    )
                    .child(nav_list),
            )
            .child(
                v_flex()
                    .gap(px(8.))
                    .pt(px(12.))
                    .border_t_1()
                    .border_color(hsla(p.divider))
                    .child(status_pill(health_label, health_tone, None, p))
                    .child(
                        h_flex()
                            .px(px(4.))
                            .items_center()
                            .justify_between()
                            .text_size(px(11.))
                            .text_color(hsla(p.text_subtle))
                            .child(concat!("v", env!("CARGO_PKG_VERSION"), " · GPUI"))
                            .child("Ctrl+1–7"),
                    ),
            )
    }

    fn render_general_page(&self, p: Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let tsf_on = self.tsf_enabled.unwrap_or(false);
        let tsf_available = self.tsf_enabled.is_some();
        let tray_on = number("Tray", 0) != 0;
        let theme_pref = ThemePreference::current();

        let (banner_title, banner_desc, banner_tone) = match &self.engine_health {
            EngineHealth::Checking => (
                tr("Initializing built-in Rust engine..."),
                tr("Loading standalone offline Arabic lexicon and context model."),
                Tone::Neutral,
            ),
            EngineHealth::Ready { sample_count } => (
                tr("Standalone offline engine ready"),
                if *sample_count > 0 {
                    tr(
                        "Built-in Rust Arabizi engine active · 100% offline · zero external dependencies.",
                    )
                } else {
                    tr("Built-in engine active.")
                },
                Tone::Success,
            ),
            EngineHealth::Error(msg) => (
                tr("Engine check needs attention"),
                msg.as_str(),
                Tone::Danger,
            ),
        };

        let mut test_pills = h_flex().flex_wrap().gap(px(6.)).pt(px(8.));
        if self.test_results.is_empty() {
            test_pills = test_pills.child(
                div()
                    .text_size(px(11.5))
                    .text_color(hsla(p.text_subtle))
                    .child(if self.test_busy {
                        tr("Looking up candidates...")
                    } else {
                        tr("Type a Franco word above to preview offline Arabic candidates immediately.")
                    }),
            );
        } else {
            for (idx, cand) in self.test_results.iter().enumerate() {
                test_pills = test_pills.child(
                    h_flex()
                        .px(px(10.))
                        .py(px(4.))
                        .rounded(px(7.))
                        .bg(if idx == 0 {
                            hsla(p.accent_soft)
                        } else {
                            hsla(p.input_bg)
                        })
                        .border_1()
                        .border_color(if idx == 0 {
                            hsla_alpha(p.accent, 0.4)
                        } else {
                            hsla(p.border)
                        })
                        .items_center()
                        .gap(px(6.))
                        .child(
                            div()
                                .text_size(px(10.5))
                                .font_family(metrics::FONT_MONO)
                                .text_color(hsla(p.text_subtle))
                                .child(format!("{}", idx + 1)),
                        )
                        .child(
                            div()
                                .text_size(px(15.))
                                .font_weight(if idx == 0 {
                                    FontWeight::SEMIBOLD
                                } else {
                                    FontWeight::NORMAL
                                })
                                .text_color(if idx == 0 {
                                    hsla(p.accent)
                                } else {
                                    hsla(p.text)
                                })
                                .child(cand.clone()),
                        ),
                );
            }
            if self.test_ai_ranked {
                test_pills = test_pills.child(status_pill("AI", Tone::Accent, Some(AppIcon::Sparkles), p));
            }
        }

        v_flex()
            .w_full()
            .gap(px(16.))
            .child(card_group(p).child(setting_row(
                "interface-language", AppIcon::Languages, tr("Interface language"),
                if crate::ui::locale::arabic() {"العربية"} else {"English"},
                Button::new("change-interface-language").primary().small()
                    .label(if crate::ui::locale::arabic() {"English"} else {"العربية"})
                    .on_click(cx.listener(|_,_,window,cx|{
                        let ar = !crate::ui::locale::arabic();
                        match araglyph::config::set_desktop("ArabicUI",ar) {
                            Ok(())=>crate::ui::locale::set_arabic(ar),
                            Err(e)=>{window.push_notification(Notification::error(e.message()),cx);}
                        }
                        cx.notify();
                    })),p)))
            // Compact status & live tester card
            .child(
                card_group(p)
                    .child(
                        h_flex()
                            .w_full()
                            .px(px(14.))
                            .py(px(12.))
                            .items_center()
                            .justify_between()
                            .gap(px(12.))
                            .child(
                                v_flex()
                                    .gap(px(2.))
                                    .child(
                                        h_flex()
                                            .items_center()
                                            .gap(px(8.))
                                            .child(status_pill(banner_title, banner_tone, None, p))
                                            .when(!tsf_available, |el| {
                                                el.child(status_pill(
                                                    tr("Profile Unavailable"),
                                                    Tone::Warning,
                                                    Some(AppIcon::TriangleAlert),
                                                    p,
                                                ))
                                            }),
                                    )
                                    .child(
                                        div()
                                            .pt(px(2.))
                                            .text_size(px(12.))
                                            .text_color(hsla(p.text_muted))
                                            .child(banner_desc.to_owned()),
                                    ),
                            )
                            .child(
                                Button::new("recheck-engine")
                                    .small()
                                    .ghost()
                                    .icon(AppIcon::RefreshCw)
                                    .tooltip(tr("Re-verify local engine"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.check_engine_async(cx);
                                        this.refresh_live_flags();
                                    })),
                            ),
                    )
                    .child(row_divider(p))
                    .child(
                        v_flex()
                            .px(px(14.))
                            .py(px(11.))
                            .child(
                                h_flex()
                                    .items_center()
                                    .gap(px(8.))
                                    .child(
                                        Icon::new(AppIcon::Sparkles)
                                            .size(px(14.))
                                            .text_color(hsla(p.accent)),
                                    )
                                    .child(div().flex_1().child(Input::new(&self.test_input).small().cleanable(true))),
                            )
                            .child(test_pills),
                    ),
            )
            // Windows Input & System section
            .child(
                v_flex()
                    .child(section_label("WINDOWS INPUT & SYSTEM", p))
                    .child(
                        card_group(p)
                            .child(setting_row(
                                "row-tsf-enabled",
                                AppIcon::Languages,
                                tr("Araglyph in Arabic (Egypt)"),
                                if tsf_available {
                                    tr("Register Araglyph in the Windows language switcher under Arabic (Egypt)")
                                } else {
                                    tr("Profile not registered yet — install Araglyph or check Diagnostics")
                                },
                                Switch::new("sw-tsf-enabled")
                                    .checked(tsf_on)
                                    .disabled(!tsf_available)
                                    .on_change(cx.listener(|this, checked: &bool, window, cx| {
                                        match app::set_enabled(*checked) {
                                            Ok(()) => {
                                                this.refresh_live_flags();
                                                window.push_notification(
                                                    Notification::success(if *checked {
                                                        tr("Araglyph enabled under Arabic (Egypt).")
                                                    } else {
                                                        tr("Araglyph disabled in switcher. Arabic 101 remains intact.")
                                                    }),
                                                    cx,
                                                );
                                            }
                                            Err(e) => {
                                                window.push_notification(
                                                    Notification::error(e.message())
                                                        .title(tr("Profile Update Failed")),
                                                    cx,
                                                );
                                            }
                                        }
                                        cx.notify();
                                    })),
                                p,
                            ))
                            .child(row_divider(p))
                            .child(setting_row(
                                "row-prefer-arabic",
                                AppIcon::Star,
                                tr("Preferred Arabic profile"),
                                if self.tsf_preferred {
                                    tr("Araglyph is currently the default keyboard when switching to Arabic (Egypt)")
                                } else {
                                    tr("Make Araglyph the default profile for Arabic (Egypt) while keeping Arabic 101")
                                },
                                h_flex()
                                    .items_center()
                                    .gap(px(8.))
                                    .when(self.tsf_preferred, |el| {
                                        el.child(status_pill("Preferred", Tone::Success, Some(AppIcon::Check), p))
                                    })
                                    .child(
                                        Button::new("btn-prefer")
                                            .small()
                                            .primary()
                                            .label(tr("Use Araglyph"))
                                            .disabled(!tsf_on)
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                match app::prefer() {
                                                    Ok(()) => {
                                                        this.refresh_live_flags();
                                                        window.push_notification(
                                                            Notification::success(
                                                                tr("Araglyph is now your preferred Arabic (Egypt) keyboard."),
                                                            ),
                                                            cx,
                                                        );
                                                    }
                                                    Err(e) => {
                                                        window.push_notification(
                                                            Notification::error(e.message())
                                                                .title(tr("Could Not Set Preference")),
                                                            cx,
                                                        );
                                                    }
                                                }
                                                cx.notify();
                                            })),
                                    ),
                                p,
                            ))
                            .child(row_divider(p))
                            .child(setting_row(
                                "row-autostart",
                                AppIcon::Power,
                                tr("Start with Windows"),
                                tr("Launch silently in the system tray when you sign in"),
                                Switch::new("sw-autostart")
                                    .checked(self.autostart_on)
                                    .on_change(cx.listener(|this, checked: &bool, window, cx| {
                                        if let Err(e) = app::set_autostart(*checked) {
                                            window.push_notification(
                                                Notification::error(e.message()).title(tr("Startup Setting Failed")),
                                                cx,
                                            );
                                        }
                                        this.refresh_live_flags();
                                        cx.notify();
                                    })),
                                p,
                            ))
                            .child(row_divider(p))
                            .child(setting_row(
                                "row-tray",
                                AppIcon::PanelBottom,
                                tr("Close to system tray"),
                                tr("Keep global shortcuts and the floating indicator running when closing this window"),
                                Switch::new("sw-tray")
                                    .checked(tray_on)
                                    .on_change(cx.listener(|_, checked: &bool, window, cx| {
                                        if let Err(e) = set("Tray", u32::from(*checked)) {
                                            window.push_notification(
                                                Notification::error(e.message()),
                                                cx,
                                            );
                                        }
                                        cx.notify();
                                    })),
                                p,
                            )),
                    ),
            )
            // Appearance section
            .child(
                v_flex()
                    .child(section_label("APPEARANCE & MATERIAL", p))
                    .child(
                        card_group(p)
                            .child(setting_row(
                                "row-theme",
                                AppIcon::Palette,
                                tr("Theme"),
                                tr("Follow Windows 11 automatically or choose Light / Dark"),
                                segmented_shell(p)
                                    .child(segment_item(
                                        "seg-theme-sys",
                                        tr("System"),
                                        Some(AppIcon::Monitor),
                                        theme_pref == ThemePreference::System,
                                        p,
                                        cx.listener(|this, _, window, cx| {
                                            let _ = set("Theme", 0);
                                            this.apply_theme(window, cx);
                                        }),
                                    ))
                                    .child(segment_item(
                                        "seg-theme-light",
                                        tr("Light"),
                                        Some(AppIcon::Sun),
                                        theme_pref == ThemePreference::Light,
                                        p,
                                        cx.listener(|this, _, window, cx| {
                                            let _ = set("Theme", 1);
                                            this.apply_theme(window, cx);
                                        }),
                                    ))
                                    .child(segment_item(
                                        "seg-theme-dark",
                                        tr("Dark"),
                                        Some(AppIcon::Moon),
                                        theme_pref == ThemePreference::Dark,
                                        p,
                                        cx.listener(|this, _, window, cx| {
                                            let _ = set("Theme", 2);
                                            this.apply_theme(window, cx);
                                        }),
                                    )),
                                p,
                            ))
                            .child(row_divider(p))
                            .child(setting_row(
                                "row-mica",
                                AppIcon::Sparkles,
                                tr("Windows 11 Mica backdrop"),
                                tr("Subtle translucent desktop material behind the sidebar and window"),
                                Switch::new("sw-mica")
                                    .checked(self.mica_enabled)
                                    .on_change(cx.listener(|this, checked: &bool, window, cx| {
                                        this.mica_enabled = *checked;
                                        let _ = app::set_backdrop_mica(*checked);
                                        this.apply_theme(window, cx);
                                    })),
                                p,
                            )),
                    ),
            )
            // Portable Backup section
            .child(
                v_flex()
                    .child(section_label("PORTABLE BACKUP", p))
                    .child(
                        card_group(p)
                            .child(setting_row(
                                "row-backup-save",
                                AppIcon::Download,
                                tr("Export portable backup"),
                                tr("Save preferences, feature toggles, shortcuts and vocabulary to an .araglyph file"),
                                Button::new("btn-backup-save")
                                    .small()
                                    .icon(AppIcon::Save)
                                    .label(tr("Save..."))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.trigger_export(false, window, cx);
                                    })),
                                p,
                            ))
                            .child(row_divider(p))
                            .child(setting_row(
                                "row-backup-restore",
                                AppIcon::Upload,
                                tr("Restore preferences and words"),
                                tr("Atomically restore from an .araglyph or legacy .7arf backup file with full validation"),
                                Button::new("btn-backup-restore")
                                    .small()
                                    .icon(AppIcon::FolderOpen)
                                    .label(tr("Open..."))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.trigger_import(false, window, cx);
                                    })),
                                p,
                            )),
                    ),
            )
            // About & License section
            .child(
                v_flex()
                    .child(section_label("ABOUT & LICENSE", p))
                    .child(
                        card_group(p)
                            .child(
                                h_flex()
                                    .w_full()
                                    .px(px(14.))
                                    .py(px(12.))
                                    .items_center()
                                    .justify_between()
                                    .gap(px(12.))
                                    .child(
                                        v_flex()
                                            .gap(px(3.))
                                            .child(
                                                h_flex()
                                                    .items_center()
                                                    .gap(px(8.))
                                                    .child(brand_wordmark(26., p))
                                                    .child(kbd_cap(concat!("v",env!("CARGO_PKG_VERSION")), true, p)),
                                            )
                                            .child(
                                                div()
                                                    .text_size(px(12.))
                                                    .text_color(hsla(p.text_muted))
                                                    .child(tr("Native Franco Arabic transliteration for Windows. One language. Two scripts.")),
                                            ),
                                    )
                                    .child(status_pill(
                                        "Araglyph-NC 1.0",
                                        Tone::Neutral,
                                        Some(AppIcon::Shield),
                                        p,
                                    )),
                            )
                            .child(row_divider(p))
                            .child(
                                v_flex()
                                    .w_full()
                                    .px(px(14.))
                                    .py(px(10.))
                                    .gap(px(3.))
                                    .child(
                                        div()
                                            .text_size(px(12.))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(hsla(p.text))
                                            .child("Copyright (c) 2026 I.Y. (Nin9sKi). All rights reserved."),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(11.5))
                                            .text_color(hsla(p.text_muted))
                                            .child("Licensed under the Araglyph Non-Commercial License v1.0 · https://github.com/Nin9sKi/Araglyph"),
                                    )
                                    .child(
                                        div()
                                            .pt(px(2.))
                                            .text_size(px(11.))
                                            .text_color(hsla(p.text_subtle))
                                            .child("Third-party components retain their own licenses: GPUI & GPUI Component (Apache-2.0) · Lucide Icons (ISC) · windows-rs (MIT / Apache-2.0)."),
                                    ),
                            ),
                    ),
            )
    }

    fn render_typing_page(&self, p: Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let candidates_on = number("Candidates", 1) != 0;
        let font_px = number("CandidateSize", 16).clamp(14, 36);
        let cand_count = candidate_count();
        let ar_punct = arabic_punctuation();
        let pick_mode = number("PickMode", 0);
        let smart_on = number("Smart", 0) != 0;
        let personal_on = number("Personal", 0) != 0;
        let learn_on = number("Learn", 0) != 0;

        let mut assistance = card_group(p);
        for (idx, &(key, title, description)) in araglyph::config::FEATURES.iter().enumerate() {
            if idx > 0 {
                assistance = assistance.child(row_divider(p));
            }
            assistance = assistance.child(setting_row(
                ("typing-feature", idx),
                match key {
                    "AutoBackup" => AppIcon::Save,
                    "Phrases" => AppIcon::BookOpen,
                    "PerApp" => AppIcon::Keyboard,
                    "Horizontal" => AppIcon::Layers,
                    "EnglishWords" => AppIcon::Languages,
                    _ => AppIcon::Sparkles,
                },
                title,
                description,
                Switch::new(("typing-toggle", idx))
                    .checked(araglyph::config::enabled(key))
                    .on_change(cx.listener(move |this, checked: &bool, window, cx| {
                        if let Err(err) = set(key, u32::from(*checked)) {
                            window.push_notification(
                                Notification::error(err.message())
                                    .title(tr("Could not save option")),
                                cx,
                            );
                        } else if key == "PerApp" {
                            this.paused_apps = list_paused_apps();
                        }
                        cx.notify();
                    })),
                p,
            ));
        }
        if !self.paused_apps.is_empty() {
            let mut pills = h_flex().flex_wrap().gap(px(6.));
            for (idx, exe) in self.paused_apps.iter().enumerate() {
                let exe_name = exe.clone();
                pills = pills.child(
                    Button::new(("resume-app", idx))
                        .xsmall()
                        .label(format!("{exe}  ×"))
                        .tooltip(tr("Click to resume Araglyph in this app"))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            if let Err(err) = remove_app_pause(&exe_name) {
                                window.push_notification(Notification::error(err.message()), cx);
                            } else {
                                this.paused_apps = list_paused_apps();
                                window.push_notification(
                                    Notification::info(format!("Resumed Araglyph for {exe_name}.")),
                                    cx,
                                );
                            }
                            cx.notify();
                        })),
                );
            }
            assistance = assistance.child(row_divider(p)).child(
                v_flex()
                    .w_full()
                    .px(px(14.))
                    .py(px(10.))
                    .gap(px(8.))
                    .child(
                        h_flex()
                            .w_full()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(hsla(p.text_muted))
                                    .child(tr("Saved per-app pauses (click an app to resume)")),
                            )
                            .child(
                                Button::new("btn-clear-paused-apps")
                                    .xsmall()
                                    .ghost()
                                    .label(tr("Resume all"))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        let _ = clear_paused_apps();
                                        this.paused_apps = list_paused_apps();
                                        window.push_notification(
                                            Notification::info(tr(
                                                "Cleared all saved per-app pauses.",
                                            )),
                                            cx,
                                        );
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(pills),
            );
        }
        let mut count_picker = segmented_shell(p);
        for n in [3u32, 4, 5, 6, 8, 9] {
            count_picker = count_picker.child(segment_item(
                ("seg-count", n as usize),
                format!("{n}"),
                None,
                cand_count == n,
                p,
                cx.listener(move |_, _, _, cx| {
                    let _ = set_candidate_count(n);
                    cx.notify();
                }),
            ));
        }

        v_flex()
            .w_full()
            .gap(px(16.))
            .child(candidate_popup_preview(
                font_px,
                pick_mode,
                cand_count,
                candidates_on,
                p,
            ))
            .child(
                v_flex()
                    .child(section_label("CANDIDATE POPUP", p))
                    .child(
                        card_group(p)
                            .child(setting_row(
                                "row-candidates",
                                AppIcon::SlidersHorizontal,
                                tr("Candidate suggestions"),
                                tr("Show a focus-preserving Arabic suggestion menu while typing Franco"),
                                Switch::new("sw-candidates")
                                    .checked(candidates_on)
                                    .on_change(cx.listener(|_, checked: &bool, _, cx| {
                                        let _ = set("Candidates", u32::from(*checked));
                                        cx.notify();
                                    })),
                                p,
                            ))
                            .child(row_divider(p))
                            .child(setting_row(
                                "row-cand-count",
                                AppIcon::Layers,
                                tr("Suggestion count"),
                                tr("Total choices available before the original spelling"),
                                count_picker,
                                p,
                            ))
                            .child(row_divider(p))
                            .child(setting_row(
                                "row-arabic-size",
                                AppIcon::Type,
                                tr("Arabic font size"),
                                tr("Size of Arabic candidate text in the popup menu (14 – 36 px)"),
                                h_flex()
                                    .items_center()
                                    .gap(px(10.))
                                    .child(div().w(px(136.)).child(Slider::new(&self.font_slider)))
                                    .child(kbd_cap(format!("{font_px} px"), true, p)),
                                p,
                            ))
                            .child(row_divider(p))
                            .child(setting_row(
                                "row-pick-mode",
                                AppIcon::Keyboard,
                                tr("Candidate shortcuts"),
                                tr("Keys used to pick a numbered candidate directly from the popup"),
                                segmented_shell(p)
                                    .child(segment_item(
                                        "seg-pick-fn",
                                        "F1 – F9",
                                        None,
                                        pick_mode == 0,
                                        p,
                                        cx.listener(|_, _, _, cx| {
                                            let _ = set("PickMode", 0);
                                            cx.notify();
                                        }),
                                    ))
                                    .child(segment_item(
                                        "seg-pick-alt",
                                        "Alt + 1 – 9",
                                        None,
                                        pick_mode == 1,
                                        p,
                                        cx.listener(|_, _, _, cx| {
                                            let _ = set("PickMode", 1);
                                            cx.notify();
                                        }),
                                    )),
                                p,
                            )),
                    ),
            )
            .child(v_flex().child(section_label("OPTIONAL TYPING FEATURES", p))
                .child(self.desktop_setting("AiSuggestions","AI suggestions",
                    if language::installed() {"Review word choices locally after a pause. Keep typing to cancel."} else {"Requires the optional Language Pack. Regular suggestions still work."},p,cx))
                .child(div().h(px(8.))).child(assistance))
            .child(
                v_flex()
                    .child(section_label("SMART PROTECTION & PERSONALIZATION", p))
                    .child(
                        card_group(p)
                            .child(setting_row(
                                "row-arabic-punct",
                                AppIcon::Sparkles,
                                tr("Arabic punctuation"),
                                tr("Convert ?, , and ; to Arabic ؟ ، ؛ while typing Arabic (keeps English punctuation for Latin words)"),
                                Switch::new("sw-arabic-punct")
                                    .checked(ar_punct)
                                    .on_change(cx.listener(|_, checked: &bool, _, cx| {
                                        let _ = set_arabic_punctuation(*checked);
                                        cx.notify();
                                    })),
                                p,
                            ))
                            .child(row_divider(p))
                            .child(setting_row(
                                "row-smart",
                                AppIcon::ShieldCheck,
                                tr("Protect addresses and paths"),
                                tr("Keep URLs (http:, www.), email addresses (@), and file paths (\\) in Latin"),
                                Switch::new("sw-smart")
                                    .checked(smart_on)
                                    .on_change(cx.listener(|_, checked: &bool, _, cx| {
                                        let _ = set("Smart", u32::from(*checked));
                                        cx.notify();
                                    })),
                                p,
                            ))
                            .child(row_divider(p))
                            .child(setting_row(
                                "row-personal",
                                AppIcon::BookOpen,
                                tr("Personal vocabulary"),
                                tr("Prioritize your custom dictionary and learned choices above default candidates"),
                                Switch::new("sw-personal")
                                    .checked(personal_on)
                                    .on_change(cx.listener(|_, checked: &bool, _, cx| {
                                        let _ = set("Personal", u32::from(*checked));
                                        cx.notify();
                                    })),
                                p,
                            ))
                            .child(row_divider(p))
                            .child(setting_row(
                                "row-learn",
                                AppIcon::Sparkles,
                                tr("Learn explicit selections"),
                                tr("Remember candidates you pick via shortcut or click (off by default, local only)"),
                                Switch::new("sw-learn")
                                    .checked(learn_on)
                                    .on_change(cx.listener(|_, checked: &bool, _, cx| {
                                        let _ = set("Learn", u32::from(*checked));
                                        cx.notify();
                                    })),
                                p,
                            ))
                            .child(row_divider(p))
                            .child(setting_row(
                                "row-clear-learned",
                                AppIcon::Trash,
                                tr("Clear learned choices"),
                                format!(
                                    "{} learned {} stored locally · custom entries are preserved",
                                    self.learned_word_count,
                                    if self.learned_word_count == 1 { "choice" } else { "choices" }
                                ),
                                Button::new("btn-clear-learned")
                                    .small()
                                    .danger()
                                    .outline()
                                    .label(tr("Reset..."))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.confirm_clear_learned(window, cx);
                                    })),
                                p,
                            )),
                    ),
            )
    }

    fn render_vocabulary_page(&self, p: Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let backup_ready = vocab::has_local_backup();
        let backup_desc = vocab::local_backup_summary().unwrap_or_else(|| {
            tr("Enable Automatic local backup on the Typing page to keep a recovery copy before changes.").into()
        });
        v_flex()
            .w_full()
            .gap(px(14.))
            // Action toolbar
            .child(
                h_flex()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(px(8.))
                    .child(
                        h_flex()
                            .items_center()
                            .gap(px(6.))
                            .child(status_pill(
                                if crate::ui::locale::arabic(){format!("{} كلمة", self.custom_word_count)}else{format!("{} words", self.custom_word_count)},
                                Tone::Accent,
                                Some(AppIcon::BookOpen),
                                p,
                            ))
                            .child(status_pill(
                                if crate::ui::locale::arabic(){format!("{} اختصار", self.shortcut_count)}else{format!("{} shortcuts", self.shortcut_count)},
                                Tone::Neutral,
                                None,
                                p,
                            ))
                            .child(status_pill(
                                if crate::ui::locale::arabic(){format!("{} اختيار محفوظ", self.learned_word_count)}else{format!("{} learned", self.learned_word_count)},
                                Tone::Neutral,
                                None,
                                p,
                            ))
                            .when(self.vocab_dirty, |el| {
                                el.child(status_pill(tr("Unsaved"), Tone::Warning, None, p))
                            }),
                    )
                    .child(
                        h_flex()
                            .items_center()
                            .gap(px(6.))
                            .child(
                                Button::new("btn-vocab-reset-learned")
                                    .small()
                                    .danger()
                                    .outline()
                                    .icon(AppIcon::Trash)
                                    .label(tr("Reset Learned"))
                                    .disabled(self.learned_word_count == 0)
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.confirm_clear_learned(window, cx);
                                    })),
                            )
                            .child(
                                Button::new("btn-vocab-import")
                                    .small()
                                    .icon(AppIcon::Upload)
                                    .label(tr("Import"))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.trigger_import(true, window, cx);
                                    })),
                            )
                            .child(
                                Button::new("btn-vocab-export")
                                    .small()
                                    .icon(AppIcon::Download)
                                    .label(tr("Export"))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.trigger_export(true, window, cx);
                                    })),
                            )
                            .child(
                                Button::new("btn-vocab-save")
                                    .small()
                                    .primary()
                                    .icon(AppIcon::Save)
                                    .label(tr("Save Changes"))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.save_vocabulary(window, cx);
                                    })),
                            ),
                    ),
            )
            .child(card_group(p).child(setting_row(
                "restore-previous",
                AppIcon::Save,
                tr("Automatic local backup"),
                backup_desc,
                Button::new("restore-local")
                    .small()
                    .label(tr("Restore previous"))
                    .disabled(self.vocab_dirty || !backup_ready)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.confirm_restore_previous(window, cx);
                    })),
                p,
            )))
            // Quick-add bar
            .child(
                card_group(p).child(
                    h_flex()
                        .w_full()
                        .px(px(12.))
                        .py(px(10.))
                        .items_center()
                        .gap(px(8.))
                        .child(div().flex_1().child(Input::new(&self.vocab_franco_input).small()))
                        .child(
                            div()
                                .text_size(px(13.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(hsla(p.text_subtle))
                                .child("="),
                        )
                        .child(div().flex_1().child(Input::new(&self.vocab_arabic_input).small()))
                        .child(
                            Button::new("btn-vocab-add")
                                .small()
                                .icon(AppIcon::Plus)
                                .label(tr("Add"))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.quick_add_vocabulary(window, cx);
                                })),
                        ),
                ),
            )
            // Full multiline dictionary editor
            .child(
                v_flex()
                    .w_full()
                    .child(section_label("VOCABULARY AND SHORTCUTS   ·   7abibi = حبيبي   ·   /brb = راجع حالاً", p))
                    .child(
                        div()
                            .w_full()
                            .h(px(280.))
                            .rounded(px(metrics::RADIUS_MD))
                            .bg(hsla(p.input_bg))
                            .border_1()
                            .border_color(hsla(p.border))
                            .p(px(4.))
                            .child(
                                Textarea::new(&self.vocab_editor)
                                    .appearance(false)
                                    .h_full(),
                            ),
                    )
                    .child(
                        div()
                            .pt(px(6.))
                            .text_size(px(11.5))
                            .text_color(hsla(p.text_subtle))
                            .child(tr("Stored privately in %LOCALAPPDATA%\\Araglyph\\vocabulary.tsv · Press Ctrl + S to save.")),
                    ),
            )
    }

    fn render_shortcuts_page(&self, p: Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let render_group = |global_only: bool, cx: &mut Context<Self>| {
            let mut card = card_group(p);
            let rows: Vec<_> = SHORTCUT_ROWS
                .iter()
                .copied()
                .filter(|row| row.4 == global_only)
                .collect();

            for (idx, (key, title, desc, def, _)) in rows.into_iter().enumerate() {
                if idx > 0 {
                    card = card.child(row_divider(p));
                }
                let letter = (number(key, def).clamp(65, 90) as u8 as char).to_string();
                let is_capturing = self.capturing_shortcut == Some(key);

                let control = h_flex()
                    .items_center()
                    .gap(px(6.))
                    .child(kbd_cap("Ctrl", false, p))
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(hsla(p.text_subtle))
                            .child("+"),
                    )
                    .child(kbd_cap("Alt", false, p))
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(hsla(p.text_subtle))
                            .child("+"),
                    )
                    .child(kbd_cap(
                        if is_capturing {
                            tr("Press A–Z").to_owned()
                        } else {
                            letter
                        },
                        true,
                        p,
                    ))
                    .child(
                        Button::new(("btn-cap", idx + usize::from(global_only) * 10))
                            .xsmall()
                            .with_variant(if is_capturing {
                                ButtonVariant::Primary
                            } else {
                                ButtonVariant::Secondary
                            })
                            .label(if is_capturing {
                                tr("Cancel")
                            } else {
                                tr("Rebind")
                            })
                            .on_click(cx.listener(move |this, _, window, cx| {
                                if this.capturing_shortcut == Some(key) {
                                    this.capturing_shortcut = None;
                                } else {
                                    this.capturing_shortcut = Some(key);
                                    this.focus_handle.focus(window, cx);
                                }
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new(("btn-cyc", idx + usize::from(global_only) * 10))
                            .xsmall()
                            .ghost()
                            .icon(AppIcon::RotateCw)
                            .tooltip(tr("Cycle to next unused letter"))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.cycle_shortcut_letter(key, def, window, cx);
                            })),
                    );

                card = card.child(setting_row(
                    ("row-shortcut", idx + usize::from(global_only) * 10),
                    AppIcon::Command,
                    title,
                    desc,
                    control,
                    p,
                ));
            }
            card
        };

        v_flex()
            .w_full()
            .gap(px(16.))
            .child(
                v_flex()
                    .child(section_label("GLOBAL APP SHORTCUTS (WHILE ARAGLYPH RUNS)", p))
                    .child(render_group(true, cx)),
            )
            .child(
                v_flex()
                    .child(section_label("IN-COMPOSITION TYPING SHORTCUTS", p))
                    .child(render_group(false, cx)),
            )
            .child(
                h_flex()
                    .px(px(12.))
                    .py(px(10.))
                    .rounded(px(8.))
                    .bg(hsla_alpha(p.input_bg, 0.7))
                    .border_1()
                    .border_color(hsla(p.border))
                    .items_center()
                    .gap(px(8.))
                    .child(Icon::new(AppIcon::Info).size(px(14.)).text_color(hsla(p.info)))
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(hsla(p.text_muted))
                            .child(tr("Click Rebind and press any letter A–Z (or Esc to cancel). Press Ctrl + Alt + F10 in any app to pause/resume per-app typing. Windows handles Alt + Shift and Win + Space natively.")),
                    ),
            )
    }

    fn render_indicator_page(&self, p: Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let ind_on = number("Indicator", 0) != 0;
        let top_on = number("Top", 1) != 0;
        let hide_on = number("Hide", 0) != 0;
        let size_pct = number("Size", 100).clamp(75, 175);
        let opacity_pct = number("Opacity", 92).clamp(40, 100);

        v_flex()
            .w_full()
            .gap(px(16.))
            .child(indicator_badge_preview(
                &self.active_label,
                size_pct,
                opacity_pct,
                ind_on,
                p,
            ))
            .child(
                v_flex()
                    .child(section_label("BEHAVIOR", p))
                    .child(
                        card_group(p)
                            .child(setting_row(
                                "row-ind-on",
                                AppIcon::Eye,
                                tr("Show floating indicator"),
                                tr("Display a focus-preserving language pill showing ENG / ARAG / ARA"),
                                Switch::new("sw-ind-on")
                                    .checked(ind_on)
                                    .on_change(cx.listener(|this, checked: &bool, _, cx| {
                                        let _ = set("Indicator", u32::from(*checked));
                                        this.sync_badge();
                                        cx.notify();
                                    })),
                                p,
                            ))
                            .child(row_divider(p))
                            .child(setting_row(
                                "row-ind-top",
                                AppIcon::Pin,
                                tr("Always on top"),
                                tr("Keep the floating pill visible above other desktop windows"),
                                Switch::new("sw-ind-top")
                                    .checked(top_on)
                                    .on_change(cx.listener(|this, checked: &bool, _, cx| {
                                        let _ = set("Top", u32::from(*checked));
                                        this.sync_badge();
                                        cx.notify();
                                    })),
                                p,
                            ))
                            .child(row_divider(p))
                            .child(setting_row(
                                "row-ind-hide",
                                AppIcon::EyeOff,
                                tr("Hide during inactivity"),
                                tr("Automatically fade out after 8 seconds with no keyboard or mouse input"),
                                Switch::new("sw-ind-hide")
                                    .checked(hide_on)
                                    .on_change(cx.listener(|this, checked: &bool, _, cx| {
                                        let _ = set("Hide", u32::from(*checked));
                                        this.sync_badge();
                                        cx.notify();
                                    })),
                                p,
                            )),
                    ),
            )
            .child(
                v_flex()
                    .child(section_label("SIZE, OPACITY & POSITION", p))
                    .child(
                        card_group(p)
                            .child(setting_row(
                                "row-ind-size",
                                AppIcon::Maximize,
                                tr("Scale"),
                                tr("Adjust floating badge size from 75% to 175%"),
                                h_flex()
                                    .items_center()
                                    .gap(px(10.))
                                    .child(div().w(px(140.)).child(Slider::new(&self.size_slider)))
                                    .child(kbd_cap(format!("{size_pct}%"), true, p)),
                                p,
                            ))
                            .child(row_divider(p))
                            .child(setting_row(
                                "row-ind-opacity",
                                AppIcon::Layers,
                                tr("Opacity"),
                                tr("Adjust badge translucency from 40% to 100%"),
                                h_flex()
                                    .items_center()
                                    .gap(px(10.))
                                    .child(div().w(px(140.)).child(Slider::new(&self.opacity_slider)))
                                    .child(kbd_cap(format!("{opacity_pct}%"), true, p)),
                                p,
                            ))
                            .child(row_divider(p))
                            .child(setting_row(
                                "row-ind-pos",
                                AppIcon::RotateCw,
                                tr("Reset position"),
                                format!(
                                    "Current coordinates: ({}, {}) · restores default (80, 80)",
                                    number("PosX", 80),
                                    number("PosY", 80)
                                ),
                                Button::new("btn-ind-reset")
                                    .small()
                                    .label(tr("Reset"))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        let _ = set("PosX", 80);
                                        let _ = set("PosY", 80);
                                        this.sync_badge();
                                        window.push_notification(
                                            Notification::info(tr("Indicator position reset to (80, 80).")),
                                            cx,
                                        );
                                        cx.notify();
                                    })),
                                p,
                            )),
                    ),
            )
    }

    fn desktop_setting(
        &self,
        key: &'static str,
        title: &'static str,
        desc: &'static str,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        card_group(p).child(setting_row(
            key,
            AppIcon::Settings,
            title,
            desc,
            Switch::new(match key {
                "AiSuggestions" => "ai-suggestions",
                "TashkeelTool" => "show-tashkeel",
                _ => "auto-install",
            })
            .checked(number(key, 0) == 1)
            .on_change(cx.listener(move |_, checked: &bool, window, cx| {
                if let Err(error) = araglyph::config::set_desktop(key, *checked) {
                    window.push_notification(Notification::error(error.message()), cx);
                } else if key == "AiSuggestions" {
                    let on = *checked;
                    std::thread::spawn(move || {
                        if on {
                            araglyph::ai_worker::ensure_started();
                        } else {
                            araglyph::ai_worker::stop_worker();
                        }
                    });
                }
                cx.notify();
            })),
            p,
        ))
    }
    fn run_tool(&mut self, task: Task, cx: &mut Context<Self>) {
        if self.tool_busy {
            return;
        }
        let text = self.tool_input.read(cx).value().to_string();
        self.tool_busy = true;
        self.tool_result.clear();
        self.tool_error = false;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let text_snapshot = text.clone();
            let answer = cx
                .background_executor()
                .spawn(async move { language::run(task, &text) })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.tool_busy = false;
                if this.tool_input.read(cx).value().to_string() == text_snapshot {
                    this.tool_error = answer.is_err();
                    this.tool_result = answer.unwrap_or_else(|msg| tr(msg).to_owned());
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn render_tools_page(&self, p: Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let ready = language::installed();
        let mut controls = h_flex().flex_wrap().gap(px(8.));
        for (index, task) in Task::ALL.into_iter().enumerate() {
            if task == Task::Tashkeel && number("TashkeelTool", 0) != 1 {
                continue;
            }
            controls = controls.child(
                Button::new(("language-action", index))
                    .small()
                    .label(tr(task.label()))
                    .disabled(self.tool_busy || (task != Task::Reverse && !ready))
                    .on_click(cx.listener(move |this, _, _, cx| this.run_tool(task, cx))),
            );
        }
        v_flex().w_full().gap(px(14.))
            .child(status_pill(if ready {tr("Offline AI ready")} else {tr("Arabic to Franco is ready")},Tone::Success,None,p))
            .when(!ready,|el|el.child(div().text_size(px(13.)).child(tr("For translation, grammar and writing, install the separate Araglyph Language Pack (2.5 GB)."))))
            .child(div().h(px(138.)).w_full().child(Textarea::new(&self.tool_input).h_full()))
            .child(controls)
            .child(h_flex().justify_between().items_center()
                .child(section_label(if self.tool_busy {tr("Working offline…")} else {tr("Result")},p))
                .child(Button::new("copy-language-result").small().label(tr("Copy result"))
                    .disabled(self.tool_error || self.tool_result.is_empty())
                    .on_click(cx.listener(|this,_,window,cx|{
                        if let Some(hwnd)=window_hwnd(window) {
                            if let Err(e)=app::copy(hwnd,&this.tool_result) {
                                window.push_notification(Notification::error(e.message()),cx);
                            }
                        }
                    }))))
            .child(card_group(p).child(div().min_h(px(100.)).p(px(14.)).text_size(px(16.))
                .text_color(hsla(if self.tool_error {p.warning}else{p.text})).child(self.tool_result.clone())))
            .child(div().text_size(px(12.)).text_color(hsla(p.text_muted))
                .child(tr("Only text entered here is processed. Review AI suggestions before using them.")))
            .child(self.desktop_setting("TashkeelTool","Show Tashkeel option","Adds a button for vowel marks here only. Normal typing stays unchanged.",p,cx))
    }

    fn render_diagnostics_page(&self, p: Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let health_line = match &self.engine_health {
            EngineHealth::Checking => "Checking engine...".to_owned(),
            EngineHealth::Ready { .. } => "Engine ready    ·    Offline".to_owned(),
            EngineHealth::Error(e) => e.clone(),
        };
        let raw_text = match &self.diag_report {
            Some(r) => format!("{health_line}\n{}", r.raw.replace("\r\n", "\n")),
            None => format!("{health_line}\nGathering Windows TSF and COM diagnostics..."),
        };
        let raw_for_copy = raw_text.clone();

        let mut health_card = card_group(p);
        if let Some(report) = &self.diag_report {
            for (idx, item) in report.items.iter().enumerate() {
                if idx > 0 {
                    health_card = health_card.child(row_divider(p));
                }
                let tone = if item.ok {
                    Tone::Success
                } else {
                    Tone::Warning
                };
                let icon = if item.ok {
                    AppIcon::CircleCheck
                } else {
                    AppIcon::TriangleAlert
                };
                health_card = health_card.child(setting_row(
                    ("diag-row", idx),
                    if idx == 0 {
                        AppIcon::ShieldCheck
                    } else if idx == 3 {
                        AppIcon::Languages
                    } else {
                        AppIcon::Cpu
                    },
                    item.label.clone(),
                    item.detail.clone(),
                    status_pill(item.status.clone(), tone, Some(icon), p),
                    p,
                ));
            }
        } else {
            health_card = health_card.child(
                h_flex()
                    .px(px(14.))
                    .py(px(16.))
                    .items_center()
                    .gap(px(8.))
                    .text_size(px(13.))
                    .text_color(hsla(p.text_muted))
                    .child(tr(
                        "Inspecting engine integrity, COM registrations, and TSF profiles...",
                    )),
            );
        }

        let (update_desc, update_pill, release_open_url) = if self.update_checking {
            (
                tr("Checking GitHub Releases manually...").to_owned(),
                Some((tr("Checking..."), Tone::Accent)),
                RELEASES_URL.to_owned(),
            )
        } else {
            match &self.update_result {
                None => (
                    tr("Manually check GitHub Releases for a newer version. Typing stays 100% offline with zero background requests.").to_owned(),
                    None,
                    RELEASES_URL.to_owned(),
                ),
                Some(UpdateResult::UpToDate { latest }) => (
                    format!("You are running the latest published release ({latest})."),
                    Some((tr("Up to date"), Tone::Success)),
                    RELEASES_URL.to_owned(),
                ),
                Some(UpdateResult::Available { latest, url }) => (
                    format!("Version {latest} is available on GitHub Releases. Click Open Releases to download manually."),
                    Some((tr("Update available"), Tone::Accent)),
                    url.clone(),
                ),
                Some(UpdateResult::InstallerStarted) => (
                    tr("Verified installer started.").into(),
                    None,
                    RELEASES_URL.to_owned(),
                ),
                Some(UpdateResult::NotPublished) => (
                    format!(
                        "No GitHub release is published yet for this repository (installed: v{}).",
                        env!("CARGO_PKG_VERSION")
                    ),
                    Some((tr("No release yet"), Tone::Neutral)),
                    RELEASES_URL.to_owned(),
                ),
                Some(UpdateResult::Error(msg)) => (
                    format!("{msg} Typing remains completely offline."),
                    Some((tr("Check failed"), Tone::Warning)),
                    RELEASES_URL.to_owned(),
                ),
            }
        };

        v_flex()
            .w_full()
            .gap(px(14.))
            .child(card_group(p).child(setting_row(
                "check-updates",
                AppIcon::Download,
                concat!("Installed version v", env!("CARGO_PKG_VERSION")),
                update_desc,
                h_flex()
                    .items_center()
                    .gap(px(8.))
                    .when_some(update_pill, |el, (label, tone)| {
                        el.child(status_pill(label, tone, None, p))
                    })
                    .child(
                        Button::new("btn-check-updates")
                            .small()
                            .primary()
                            .label(tr("Check for updates"))
                            .loading(self.update_checking)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.check_updates_async(cx);
                            })),
                    )
                    .child(
                        Button::new("open-release")
                            .small()
                            .ghost()
                            .label(tr("Open Releases"))
                            .on_click(cx.listener(move |_, _, _, cx| {
                                cx.open_url(&release_open_url);
                            })),
                    ),
                p,
            )))
            .child(self.desktop_setting("InstallOnCheck","Install updates automatically","When you check for updates, install verified immutable releases after Windows approval. Save vocabulary changes first.",p,cx))
            // Actions bar
            .child(
                h_flex()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(px(8.))
                    .child(status_pill(
                        if self.repair_running {
                            tr("Running Verification...")
                        } else if self.diag_loading {
                            tr("Refreshing...")
                        } else {
                            tr("Read-Only Local Checks")
                        },
                        if self.repair_running {
                            Tone::Accent
                        } else {
                            Tone::Neutral
                        },
                        Some(AppIcon::Shield),
                        p,
                    ))
                    .child(
                        h_flex()
                            .items_center()
                            .gap(px(6.))
                            .child(
                                Button::new("btn-diag-copy")
                                    .small()
                                    .icon(AppIcon::Copy)
                                    .label(tr("Copy Report"))
                                    .on_click(cx.listener(move |_, _, window, cx| {
                                        let hwnd = window_hwnd(window).unwrap_or(HWND::default());
                                        match app::copy(hwnd, &raw_for_copy.replace('\n', "\r\n")) {
                                            Ok(()) => window.push_notification(
                                                Notification::success("Diagnostics copied to clipboard."),
                                                cx,
                                            ),
                                            Err(e) => window.push_notification(
                                                Notification::error(e.message()).title(tr("Copy Failed")),
                                                cx,
                                            ),
                                        }
                                    })),
                            )
                            .child(
                                Button::new("btn-diag-refresh")
                                    .small()
                                    .icon(AppIcon::RefreshCw)
                                    .label(tr("Refresh"))
                                    .loading(self.diag_loading)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.check_engine_async(cx);
                                        this.refresh_diagnostics_async(cx);
                                    })),
                            )
                            .child(
                                Button::new("btn-diag-repair")
                                    .small()
                                    .primary()
                                    .icon(AppIcon::Wrench)
                                    .label(tr("Repair Araglyph"))
                                    .loading(self.repair_running)
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.trigger_repair(window, cx);
                                    })),
                            ),
                    ),
            )
            // Structured status summary
            .child(
                v_flex()
                    .child(section_label("COMPONENT HEALTH", p))
                    .child(health_card),
            )
            // Raw technical diagnostics log
            .child(
                v_flex()
                    .child(section_label("DETAILED REPORT", p))
                    .child(
                        div()
                            .w_full()
                            .p(px(12.))
                            .rounded(px(metrics::RADIUS_MD))
                            .bg(hsla(p.input_bg))
                            .border_1()
                            .border_color(hsla(p.border))
                            .font_family(metrics::FONT_MONO)
                            .text_size(px(11.5))
                            .text_color(hsla(p.text_muted))
                            .child(raw_text),
                    ),
            )
    }
}

impl Render for AraglyphApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = design::palette(self.is_dark);
        let canvas_alpha = if self.mica_enabled {
            if p.is_dark {
                metrics::MICA_CANVAS_ALPHA_DARK
            } else {
                metrics::MICA_CANVAS_ALPHA_LIGHT
            }
        } else {
            1.0
        };

        let page_content: gpui::AnyElement = match self.page {
            Page::General => self.render_general_page(p, cx).into_any_element(),
            Page::Typing => self.render_typing_page(p, cx).into_any_element(),
            Page::Vocabulary => self.render_vocabulary_page(p, cx).into_any_element(),
            Page::Shortcuts => self.render_shortcuts_page(p, cx).into_any_element(),
            Page::Indicator => self.render_indicator_page(p, cx).into_any_element(),
            Page::Diagnostics => self.render_diagnostics_page(p, cx).into_any_element(),
            Page::Tools => self.render_tools_page(p, cx).into_any_element(),
        };

        v_flex()
            .size_full()
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::handle_key_down))
            .font_family(metrics::FONT_UI)
            .text_color(hsla(p.text))
            .bg(hsla_alpha(p.canvas, canvas_alpha))
            .child(self.render_title_bar(p, cx))
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .when(crate::ui::locale::arabic(), |row| row.flex_row_reverse())
                    .child(self.render_sidebar(p, cx))
                    .child(
                        div()
                            .id("main-scroll-pane")
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .overflow_y_scrollbar()
                            .child(
                                v_flex()
                                    .w_full()
                                    .max_w(px(760.))
                                    .px(px(26.))
                                    .py(px(20.))
                                    .gap(px(16.))
                                    .child(
                                        v_flex()
                                            .gap(px(3.))
                                            .child(
                                                div()
                                                    .text_size(px(metrics::FONT_SIZE_TITLE))
                                                    .font_weight(FontWeight::BOLD)
                                                    .text_color(hsla(p.text))
                                                    .when(crate::ui::locale::arabic(), |t| {
                                                        t.text_right()
                                                    })
                                                    .child(tr(self.page.title())),
                                            )
                                            .child(
                                                div()
                                                    .text_size(px(12.5))
                                                    .text_color(hsla(p.text_muted))
                                                    .when(crate::ui::locale::arabic(), |t| {
                                                        t.text_right()
                                                    })
                                                    .child(tr(self.page.subtitle())),
                                            ),
                                    )
                                    .child(page_content),
                            ),
                    ),
            )
    }
}
