//! Bridges Araglyph's centralized design system (`araglyph::design`) with
//! GPUI / GPUI Component theming and native Windows 11 DWM window chrome.

use araglyph::{
    config,
    design::{self, Palette, Rgb, metrics},
};
use gpui::{App, Hsla, Rgba, Window, WindowAppearance, WindowBackgroundAppearance, px, rgb, rgba};
use gpui_component::{Theme, ThemeMode};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, WPARAM},
        Graphics::Dwm::{
            DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE, DWM_WINDOW_CORNER_PREFERENCE,
            DWMWCP_ROUND, DwmSetWindowAttribute,
        },
        System::LibraryLoader::GetModuleHandleW,
        UI::WindowsAndMessaging::{ICON_BIG, ICON_SMALL, LoadIconW, SendMessageW, WM_SETICON},
    },
    core::PCWSTR,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemePreference {
    System = 0,
    Light = 1,
    Dark = 2,
}

impl ThemePreference {
    pub fn current() -> Self {
        match config::number("Theme", 0) {
            1 => Self::Light,
            2 => Self::Dark,
            _ => Self::System,
        }
    }

    pub fn resolve_dark(self, system_appearance: WindowAppearance) -> bool {
        match self {
            Self::Light => false,
            Self::Dark => true,
            Self::System => matches!(
                system_appearance,
                WindowAppearance::Dark | WindowAppearance::VibrantDark
            ),
        }
    }
}

#[inline]
pub fn hsla(c: Rgb) -> Hsla {
    rgb(c.0).into()
}

#[inline]
pub fn hsla_alpha(c: Rgb, alpha: f32) -> Hsla {
    let a = (alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
    rgba(c.with_alpha(a)).into()
}

/// Extract the native Win32 `HWND` from a GPUI `Window`.
pub fn window_hwnd(window: &Window) -> Option<HWND> {
    let handle = HasWindowHandle::window_handle(window).ok()?;
    match handle.as_raw() {
        RawWindowHandle::Win32(h) => Some(HWND(h.hwnd.get() as *mut _)),
        _ => None,
    }
}

/// Apply Windows 11 native DWM dark mode, rounded corners, taskbar icon, and
/// Mica translucency backdrop to the GPUI window.
pub fn apply_windows_chrome(window: &mut Window, dark: bool, mica: bool) {
    window.set_background_appearance(if mica {
        WindowBackgroundAppearance::MicaBackdrop
    } else {
        WindowBackgroundAppearance::Opaque
    });

    if let Some(hwnd) = window_hwnd(window) {
        // SAFETY: `hwnd` is the live Win32 window handle owned by GPUI on the UI thread.
        // Calling DwmSetWindowAttribute and WM_SETICON with stack values is safe; failures
        // on older builds or unsupported DWM states are non-fatal and ignored gracefully.
        unsafe {
            let dark_val: i32 = i32::from(dark);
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
            if let Ok(module) = GetModuleHandleW(None)
                && let Ok(icon) = LoadIconW(Some(module.into()), PCWSTR(1 as _))
            {
                let _ = SendMessageW(hwnd, WM_SETICON, Some(WPARAM(ICON_BIG as usize)), Some(LPARAM(icon.0 as isize)));
                let _ = SendMessageW(hwnd, WM_SETICON, Some(WPARAM(ICON_SMALL as usize)), Some(LPARAM(icon.0 as isize)));
            }
        }
    }
}

/// Synchronize `gpui-component`'s global `Theme` with `araglyph::design::palette(dark)`.
pub fn sync_gpui_theme(dark: bool, mica: bool, cx: &mut App) {
    let p: Palette = design::palette(dark);
    let mode = if dark { ThemeMode::Dark } else { ThemeMode::Light };

    Theme::change(mode, None, cx);

    let canvas_alpha = if mica {
        if dark {
            metrics::MICA_CANVAS_ALPHA_DARK
        } else {
            metrics::MICA_CANVAS_ALPHA_LIGHT
        }
    } else {
        1.0
    };
    let sidebar_alpha = if mica {
        if dark {
            metrics::MICA_SIDEBAR_ALPHA_DARK
        } else {
            metrics::MICA_SIDEBAR_ALPHA_LIGHT
        }
    } else {
        1.0
    };

    Theme::update(cx, |theme| {
        theme.font_family = metrics::FONT_UI.into();
        theme.mono_font_family = metrics::FONT_MONO.into();
        theme.font_size = px(metrics::FONT_SIZE_BODY);
        theme.radius = px(metrics::RADIUS_MD);
        theme.radius_lg = px(metrics::RADIUS_LG);

        let c = &mut theme.colors;
        c.background = hsla_alpha(p.canvas, canvas_alpha);
        c.foreground = hsla(p.text);
        c.muted = hsla(p.surface);
        c.muted_foreground = hsla(p.text_muted);

        c.sidebar = hsla_alpha(p.sidebar, sidebar_alpha);
        c.sidebar_foreground = hsla(p.text);
        c.sidebar_border = hsla(p.border);
        c.sidebar_accent = hsla(p.accent_soft);
        c.sidebar_accent_foreground = hsla(p.accent);
        c.sidebar_primary = hsla(p.accent);
        c.sidebar_primary_foreground = hsla(p.accent_foreground);

        c.title_bar = hsla_alpha(p.title_bar, sidebar_alpha);
        c.title_bar_border = hsla_alpha(p.border, 0.7);

        c.border = hsla(p.border);
        c.input = hsla(p.border);
        c.ring = hsla(p.accent);
        c.caret = hsla(p.accent);
        c.selection = hsla_alpha(p.accent, 0.24);

        c.primary = hsla(p.accent);
        c.primary_hover = hsla(p.accent_hover);
        c.primary_active = hsla(p.accent_active);
        c.primary_foreground = hsla(p.accent_foreground);

        c.secondary = hsla(p.surface);
        c.secondary_hover = hsla(p.surface_hover);
        c.secondary_active = hsla(p.surface_active);
        c.secondary_foreground = hsla(p.text);

        c.accent = hsla(p.surface_hover);
        c.accent_foreground = hsla(p.text);

        c.popover = hsla(p.popup_bg);
        c.popover_foreground = hsla(p.text);
        c.group_box = hsla(p.surface);
        c.group_box_foreground = hsla(p.text);

        c.button = hsla(p.surface);
        c.button_hover = hsla(p.surface_hover);
        c.button_active = hsla(p.surface_active);
        c.button_foreground = hsla(p.text);
        c.button_primary = hsla(p.accent);
        c.button_primary_hover = hsla(p.accent_hover);
        c.button_primary_active = hsla(p.accent_active);
        c.button_primary_foreground = hsla(p.accent_foreground);

        c.switch = hsla(p.border);
        c.switch_thumb = if dark {
            Hsla::from(Rgba {
                r: 0.96,
                g: 0.97,
                b: 0.99,
                a: 1.0,
            })
        } else {
            Hsla::from(Rgba {
                r: 1.0,
                g: 1.0,
                b: 1.0,
                a: 1.0,
            })
        };

        c.slider_bar = hsla(p.accent);
        c.slider_thumb = Hsla::from(Rgba {
            r: 0.97,
            g: 0.98,
            b: 1.0,
            a: 1.0,
        });
        c.progress_bar = hsla(p.accent);

        c.success = hsla(p.success);
        c.warning = hsla(p.warning);
        c.danger = hsla(p.danger);
        c.info = hsla(p.info);
        c.link = hsla(p.accent);
        c.link_hover = hsla(p.accent_hover);
        c.link_active = hsla(p.accent_active);

        c.list = hsla(p.surface);
        c.list_hover = hsla(p.surface_hover);
        c.list_active = hsla(p.accent_soft);
        c.list_active_border = hsla(p.accent);

        c.tab_bar = hsla(p.surface);
        c.tab_bar_segmented = hsla(p.input_bg);
        c.tab_active = hsla(p.surface_hover);
        c.tab_active_foreground = hsla(p.text);
        c.tab_foreground = hsla(p.text_muted);

        c.window_border = hsla(p.border);
    });
}
