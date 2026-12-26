//! Centralized design system tokens shared across the GPUI desktop application,
//! floating language indicator, and native in-process TSF candidate popup.
//!
//! All colors are stored as `0xRRGGBB` sRGB hex values so every surface (GPUI,
//! Direct3D/Mica, DWM, and Win32 GDI) resolves from a single source of truth.

/// RGB color token in `0xRRGGBB` format with conversion helpers for GPUI and Win32.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgb(pub u32);

impl Rgb {
    #[inline]
    pub const fn r(self) -> u8 {
        ((self.0 >> 16) & 0xff) as u8
    }

    #[inline]
    pub const fn g(self) -> u8 {
        ((self.0 >> 8) & 0xff) as u8
    }

    #[inline]
    pub const fn b(self) -> u8 {
        (self.0 & 0xff) as u8
    }

    /// Convert to Win32 `COLORREF` (`0x00BBGGRR`).
    #[inline]
    pub const fn colorref(self) -> u32 {
        (self.r() as u32) | ((self.g() as u32) << 8) | ((self.b() as u32) << 16)
    }

    /// Convert to `0xRRGGBBAA` with an explicit alpha byte.
    #[inline]
    pub const fn with_alpha(self, alpha: u8) -> u32 {
        (self.0 << 8) | (alpha as u32)
    }

    /// Convert to GDI+ `ARGB` (`0xAARRGGBB`) with an explicit alpha byte.
    #[inline]
    pub const fn argb(self, alpha: u8) -> u32 {
        ((alpha as u32) << 24) | (self.0 & 0x00ff_ffff)
    }
}

/// Complete semantic color palette for a theme mode (Dark or Light).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    pub is_dark: bool,
    /// Primary application canvas behind cards (translucent when Mica is active).
    pub canvas: Rgb,
    /// Sidebar / navigation rail background.
    pub sidebar: Rgb,
    /// Custom title bar surface.
    pub title_bar: Rgb,
    /// Elevated card / grouped settings panel surface.
    pub surface: Rgb,
    /// Hover state for cards and interactive rows.
    pub surface_hover: Rgb,
    /// Pressed / selected surface fill.
    pub surface_active: Rgb,
    /// Text input / code box fill.
    pub input_bg: Rgb,
    /// Primary 1px hairline border.
    pub border: Rgb,
    /// Subtle divider between rows inside a grouped card.
    pub divider: Rgb,
    /// Primary readable foreground ink.
    pub text: Rgb,
    /// Secondary descriptive text.
    pub text_muted: Rgb,
    /// Quiet captions, keycap hints, and version metadata.
    pub text_subtle: Rgb,
    /// Signature Araglyph cyan brand accent (`#00D8F0`).
    pub accent: Rgb,
    /// Brand accent hover state.
    pub accent_hover: Rgb,
    /// Brand accent pressed state.
    pub accent_active: Rgb,
    /// High-contrast foreground rendered on top of solid `accent`.
    pub accent_foreground: Rgb,
    /// Soft tinted fill behind selected sidebar item, active candidate row, or accent badge.
    pub accent_soft: Rgb,
    /// Signature brand mark cyan (`#00D8F0`).
    pub brand_cyan: Rgb,
    /// Semantic status colors.
    pub success: Rgb,
    pub success_soft: Rgb,
    pub warning: Rgb,
    pub warning_soft: Rgb,
    pub danger: Rgb,
    pub danger_soft: Rgb,
    pub info: Rgb,
    /// Popup / badge elevated background and selected row fill.
    pub popup_bg: Rgb,
    pub popup_border: Rgb,
    pub popup_selected: Rgb,
    pub popup_index_bg: Rgb,
    pub popup_index_selected_bg: Rgb,
}

/// Refined graphite dark palette for Windows 11 Mica Dark with Araglyph Cyan `#00D8F0`.
pub const DARK: Palette = Palette {
    is_dark: true,
    canvas: Rgb(0x111317),
    sidebar: Rgb(0x15181E),
    title_bar: Rgb(0x14171C),
    surface: Rgb(0x1A1E26),
    surface_hover: Rgb(0x212630),
    surface_active: Rgb(0x272D39),
    input_bg: Rgb(0x14171D),
    border: Rgb(0x2A313E),
    divider: Rgb(0x232934),
    text: Rgb(0xF2F5F9),
    text_muted: Rgb(0x95A0B2),
    text_subtle: Rgb(0x697386),
    accent: Rgb(0x00D8F0),
    accent_hover: Rgb(0x33E3F7),
    accent_active: Rgb(0x00B5CC),
    accent_foreground: Rgb(0x06141A),
    accent_soft: Rgb(0x142B35),
    brand_cyan: Rgb(0x00D8F0),
    success: Rgb(0x34D399),
    success_soft: Rgb(0x122A22),
    warning: Rgb(0xFBBF24),
    warning_soft: Rgb(0x2D2412),
    danger: Rgb(0xF87171),
    danger_soft: Rgb(0x2F161A),
    info: Rgb(0x38BDF8),
    popup_bg: Rgb(0x191D24),
    popup_border: Rgb(0x2F3746),
    popup_selected: Rgb(0x1A313D),
    popup_index_bg: Rgb(0x232934),
    popup_index_selected_bg: Rgb(0x00D8F0),
};

/// Crisp alabaster light palette for Windows 11 Mica Light with accessible cyan contrast.
pub const LIGHT: Palette = Palette {
    is_dark: false,
    canvas: Rgb(0xF6F8FB),
    sidebar: Rgb(0xEEF2F6),
    title_bar: Rgb(0xF2F5F9),
    surface: Rgb(0xFFFFFF),
    surface_hover: Rgb(0xF3F6FA),
    surface_active: Rgb(0xE8EEF5),
    input_bg: Rgb(0xFFFFFF),
    border: Rgb(0xDDE3EC),
    divider: Rgb(0xEAEFF5),
    text: Rgb(0x131922),
    text_muted: Rgb(0x566274),
    text_subtle: Rgb(0x7E8A9C),
    accent: Rgb(0x0082A3),
    accent_hover: Rgb(0x006F8C),
    accent_active: Rgb(0x005C75),
    accent_foreground: Rgb(0xFFFFFF),
    accent_soft: Rgb(0xE2F6FA),
    brand_cyan: Rgb(0x00B8D4),
    success: Rgb(0x15803D),
    success_soft: Rgb(0xE7F8EE),
    warning: Rgb(0xB45309),
    warning_soft: Rgb(0xFEF4E0),
    danger: Rgb(0xDC2626),
    danger_soft: Rgb(0xFDECEC),
    info: Rgb(0x0284C7),
    popup_bg: Rgb(0xFCFDFF),
    popup_border: Rgb(0xD3DCE8),
    popup_selected: Rgb(0xE2F5FA),
    popup_index_bg: Rgb(0xEDF1F7),
    popup_index_selected_bg: Rgb(0x0082A3),
};

/// Resolve the active palette for dark or light mode.
#[inline]
pub const fn palette(dark: bool) -> Palette {
    if dark { DARK } else { LIGHT }
}

/// Shared layout, typography, radius, and motion constants.
pub mod metrics {
    pub const WINDOW_DEFAULT_WIDTH: f32 = 900.0;
    pub const WINDOW_DEFAULT_HEIGHT: f32 = 620.0;
    pub const WINDOW_MIN_WIDTH: f32 = 720.0;
    pub const WINDOW_MIN_HEIGHT: f32 = 480.0;
    pub const SIDEBAR_WIDTH: f32 = 218.0;
    pub const TITLE_BAR_HEIGHT: f32 = 38.0;

    pub const RADIUS_SM: f32 = 6.0;
    pub const RADIUS_MD: f32 = 10.0;
    pub const RADIUS_LG: f32 = 12.0;

    pub const SPACE_XS: f32 = 4.0;
    pub const SPACE_SM: f32 = 8.0;
    pub const SPACE_MD: f32 = 12.0;
    pub const SPACE_LG: f32 = 16.0;
    pub const SPACE_XL: f32 = 24.0;

    pub const FONT_UI: &str = "Segoe UI";
    pub const FONT_MONO: &str = "Cascadia Mono";

    pub const FONT_SIZE_TITLE: f32 = 20.0;
    pub const FONT_SIZE_SECTION: f32 = 11.0;
    pub const FONT_SIZE_BODY: f32 = 13.5;
    pub const FONT_SIZE_CAPTION: f32 = 12.0;
    pub const FONT_SIZE_MICRO: f32 = 11.0;

    pub const ANIM_FAST_MS: u64 = 120;
    pub const ANIM_NORMAL_MS: u64 = 180;
    pub const ANIM_TOAST_MS: u64 = 240;

    /// Alpha applied to canvas/sidebar fills when Windows 11 Mica backdrop is active.
    pub const MICA_CANVAS_ALPHA_DARK: f32 = 0.86;
    pub const MICA_SIDEBAR_ALPHA_DARK: f32 = 0.72;
    pub const MICA_CANVAS_ALPHA_LIGHT: f32 = 0.88;
    pub const MICA_SIDEBAR_ALPHA_LIGHT: f32 = 0.74;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rgb_to_colorref_swaps_red_and_blue() {
        assert_eq!(Rgb(0x00D8F0).colorref(), 0x00F0D800);
        assert_eq!(Rgb(0x112233).colorref(), 0x00332211);
        assert_eq!(Rgb(0x112233).with_alpha(0xCC), 0x112233CC);
        assert_eq!(Rgb(0x00D8F0).argb(0x80), 0x8000D8F0);
    }

    #[test]
    fn palettes_preserve_dark_light_invariants() {
        assert!(palette(true).is_dark);
        assert!(!palette(false).is_dark);
        assert_eq!(DARK.brand_cyan, Rgb(0x00D8F0));
        assert_ne!(DARK.canvas, LIGHT.canvas);
        assert_ne!(DARK.text, LIGHT.text);
    }
}
