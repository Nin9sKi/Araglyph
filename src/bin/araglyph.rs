//! Araglyph Desktop Settings Application — GPU-accelerated with GPUI & GPUI Component.
//!
//! Native Franco Arabic transliteration for Windows. One language. Two scripts.
//! Preserves all CLI flags (`--exit`, `--tray`, `--smoke`), single-instance behavior,
//! Windows 11 system tray, global shortcuts, floating language indicator, and
//! 100% compatibility with `.araglyph` and legacy `.7arf` backups.

#![windows_subsystem = "windows"]

#[path = "../app.rs"]
mod app;
#[path = "../language.rs"]
mod language;
#[path = "../ui/mod.rs"]
mod ui;

use araglyph::design::metrics;
use gpui::{AppContext, Bounds, WindowBackgroundAppearance, WindowBounds, WindowOptions, px, size};
use gpui_component::{Root, TitleBar};
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};
use ui::{
    app_view::{AraglyphApp, Page},
    assets::AraglyphAssets,
    shell::{ShellBridge, handle_existing_instance},
};
use windows::Win32::{
    System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize},
    UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext},
};

fn main() {
    // SAFETY: Enable Per-Monitor V2 DPI awareness and initialize COM STA on the main thread
    // for Windows TSF profile queries and native file dialogs.
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }

    let args: Vec<String> = std::env::args().skip(1).collect();
    let mode = args.first().map(String::as_str).unwrap_or("");
    let smoke = mode == "--smoke";
    ui::locale::set_arabic(araglyph::config::number("ArabicUI", 0) == 1);
    let start_tray = mode == "--tray";

    if mode == "--exit" {
        araglyph::ai_worker::stop_worker();
    }
    if !smoke && handle_existing_instance(mode) {
        unsafe { CoUninitialize() };
        return;
    }

    let (shell, shell_rx) = ShellBridge::start(smoke);
    let show_initial = !start_tray || !shell.has_tray();
    let shell_arc = Arc::new(Mutex::new(shell));
    let shell_for_window = shell_arc.clone();

    let mica = app::backdrop_mica();
    let application = gpui_platform::application().with_assets(AraglyphAssets);

    application.run(move |cx| {
        gpui_component::init(cx);

        let bounds = Bounds::centered(
            None,
            size(
                px(metrics::WINDOW_DEFAULT_WIDTH),
                px(metrics::WINDOW_DEFAULT_HEIGHT),
            ),
            cx,
        );

        let window_task = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(
                    px(metrics::WINDOW_MIN_WIDTH),
                    px(metrics::WINDOW_MIN_HEIGHT),
                )),
                titlebar: Some(TitleBar::title_bar_options()),
                window_background: if mica {
                    WindowBackgroundAppearance::MicaBackdrop
                } else {
                    WindowBackgroundAppearance::Opaque
                },
                show: show_initial,
                focus: show_initial,
                is_resizable: true,
                is_minimizable: true,
                ..Default::default()
            },
            move |window, cx| {
                let app_view =
                    cx.new(|cx| AraglyphApp::new(shell_for_window, shell_rx, window, cx));
                cx.new(|cx| Root::new(app_view, window, cx))
            },
        );

        cx.spawn(async move |cx| {
            let Ok(handle) = window_task.await else {
                let _ = cx.update(|cx| cx.quit());
                return;
            };
            if smoke {
                // Exercise each settings page in both languages without changing preferences.
                for arabic in [false, true] {
                    ui::locale::set_arabic(arabic);
                    for page in Page::ALL {
                        let _ = handle.update(cx, |root, _window, cx| {
                            if let Ok(view) = root.view().clone().downcast::<AraglyphApp>() {
                                view.update(cx, |this, cx| this.set_page(page, cx));
                            }
                        });
                        cx.background_executor()
                            .timer(Duration::from_millis(90))
                            .await;
                    }
                }
                let _ = handle.update(cx, |_, window, cx| {
                    window.remove_window();
                    cx.quit();
                });
            }
        })
        .detach();
    });

    if let Ok(mut guard) = shell_arc.lock() {
        guard.shutdown();
    }
    unsafe { CoUninitialize() };
}
