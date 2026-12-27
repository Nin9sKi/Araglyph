//! Reusable minimalist UI building blocks for Araglyph's GPUI interface.
//! Keeps visual spacing, typography, states, and previews consistent across
//! every page without bloated cards or visual clutter.

use crate::ui::locale::{arabic, local};
use crate::ui::{
    assets::AppIcon,
    theme::{hsla, hsla_alpha},
};
use araglyph::design::{Palette, Rgb, metrics};
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, FontWeight, InteractiveElement, IntoElement,
    ParentElement, SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_component::{Icon, h_flex, v_flex};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Neutral,
    Accent,
    Success,
    Warning,
    Danger,
}

/// Quiet uppercase section label with crisp tracking.
pub fn section_label(title: impl Into<SharedString>, p: Palette) -> Div {
    div()
        .text_size(px(metrics::FONT_SIZE_SECTION))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(hsla(p.text_subtle))
        .pl(px(4.))
        .pb(px(6.))
        .child(local(title.into()))
}

/// Grouped surface panel with rounded corners and subtle 1px hairline border.
pub fn card_group(p: Palette) -> Div {
    v_flex()
        .w_full()
        .rounded(px(metrics::RADIUS_MD))
        .bg(hsla_alpha(p.surface, if p.is_dark { 0.88 } else { 0.94 }))
        .border_1()
        .border_color(hsla(p.border))
        .overflow_hidden()
}

/// 1px hairline divider between rows inside a `card_group`.
pub fn row_divider(p: Palette) -> Div {
    div().w_full().h(px(1.)).bg(hsla(p.divider))
}

/// Compact, balanced setting row with Lucide icon badge, label, description,
/// and right-aligned control.
pub fn setting_row(
    id: impl Into<ElementId>,
    icon: AppIcon,
    title: impl Into<SharedString>,
    description: impl Into<SharedString>,
    control: impl IntoElement,
    p: Palette,
) -> impl IntoElement {
    h_flex()
        .id(id)
        .w_full()
        .min_h(px(52.))
        .when(arabic(), |row| row.flex_row_reverse())
        .px(px(14.))
        .py(px(10.))
        .items_center()
        .justify_between()
        .gap(px(12.))
        .hover(move |s| s.bg(hsla_alpha(p.surface_hover, 0.72)))
        .child(
            h_flex()
                .flex_1()
                .min_w_0()
                .items_center()
                .gap(px(11.))
                .when(arabic(), |row| row.flex_row_reverse())
                .child(
                    div()
                        .size(px(30.))
                        .flex_shrink_0()
                        .rounded(px(7.))
                        .bg(hsla(p.input_bg))
                        .border_1()
                        .border_color(hsla(p.divider))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(Icon::new(icon).size(px(15.)).text_color(hsla(p.text_muted))),
                )
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap(px(1.5))
                        .child(
                            div()
                                .text_size(px(metrics::FONT_SIZE_BODY))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(hsla(p.text))
                                .when(arabic(), |t| t.text_right())
                                .child(local(title.into())),
                        )
                        .child(
                            div()
                                .text_size(px(metrics::FONT_SIZE_CAPTION))
                                .text_color(hsla(p.text_muted))
                                .when(arabic(), |t| t.text_right())
                                .child(local(description.into())),
                        ),
                ),
        )
        .child(
            h_flex()
                .flex_shrink_0()
                .items_center()
                .gap(px(8.))
                .child(control),
        )
}

/// Semantic pill badge with optional leading status dot or icon.
pub fn status_pill(
    label: impl Into<SharedString>,
    tone: Tone,
    icon: Option<AppIcon>,
    p: Palette,
) -> Div {
    let (bg, fg, border_col) = match tone {
        Tone::Neutral => (hsla(p.input_bg), hsla(p.text_muted), hsla(p.border)),
        Tone::Accent => (
            hsla(p.accent_soft),
            hsla(p.accent),
            hsla_alpha(p.accent, 0.35),
        ),
        Tone::Success => (
            hsla(p.success_soft),
            hsla(p.success),
            hsla_alpha(p.success, 0.35),
        ),
        Tone::Warning => (
            hsla(p.warning_soft),
            hsla(p.warning),
            hsla_alpha(p.warning, 0.35),
        ),
        Tone::Danger => (
            hsla(p.danger_soft),
            hsla(p.danger),
            hsla_alpha(p.danger, 0.35),
        ),
    };

    let mut pill = h_flex()
        .px(px(9.))
        .py(px(3.5))
        .rounded_full()
        .bg(bg)
        .border_1()
        .border_color(border_col)
        .items_center()
        .gap(px(5.5))
        .text_size(px(metrics::FONT_SIZE_MICRO))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(fg);

    if let Some(ic) = icon {
        pill = pill.child(Icon::new(ic).size(px(12.)).text_color(fg));
    } else {
        pill = pill.child(div().size(px(6.)).rounded_full().bg(fg));
    }
    pill.child(local(label.into()))
}

/// Crisp keyboard shortcut keycap pill.
pub fn kbd_cap(text: impl Into<SharedString>, accent: bool, p: Palette) -> Div {
    div()
        .px(px(7.))
        .py(px(2.5))
        .rounded(px(5.))
        .bg(if accent {
            hsla(p.accent_soft)
        } else {
            hsla(p.input_bg)
        })
        .border_1()
        .border_color(if accent {
            hsla_alpha(p.accent, 0.45)
        } else {
            hsla(p.border)
        })
        .text_size(px(11.5))
        .font_family(metrics::FONT_MONO)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(if accent { hsla(p.accent) } else { hsla(p.text) })
        .child(text.into())
}

/// Segmented pill button item for multi-choice preferences (e.g. System / Light / Dark).
pub fn segment_item(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon: Option<AppIcon>,
    selected: bool,
    p: Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let fg = if selected {
        hsla(p.accent)
    } else {
        hsla(p.text_muted)
    };
    let mut el = h_flex()
        .id(id)
        .px(px(10.))
        .py(px(5.))
        .rounded(px(6.))
        .items_center()
        .gap(px(5.))
        .cursor_pointer()
        .text_size(px(12.))
        .font_weight(if selected {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::MEDIUM
        })
        .text_color(fg)
        .on_click(on_click);

    if selected {
        el = el
            .bg(hsla(p.surface))
            .border_1()
            .border_color(hsla_alpha(p.accent, 0.35));
    } else {
        el = el
            .border_1()
            .border_color(gpui::transparent_black())
            .hover(move |s| {
                s.bg(hsla_alpha(p.surface_hover, 0.8))
                    .text_color(hsla(p.text))
            });
    }
    if let Some(ic) = icon {
        el = el.child(Icon::new(ic).size(px(13.)).text_color(fg));
    }
    el.child(local(label.into())).into_any_element()
}

/// Container around `segment_item` controls.
pub fn segmented_shell(p: Palette) -> Div {
    h_flex()
        .p(px(2.5))
        .rounded(px(8.))
        .bg(hsla(p.input_bg))
        .border_1()
        .border_color(hsla(p.border))
        .items_center()
        .gap(px(2.))
}

/// Authoritative minimalist **Araglyph** wordmark matching `assets/branding/araglyph-{dark,light}.svg`:
/// - Oversized uppercase **A** in flat cyan (`#00D8F0`) across both dark and light modes.
/// - Significantly smaller lowercase **raglyph** (~41% ratio, matching 42/104 in the official SVGs).
/// - Pure white (`#FFFFFF`) in dark mode and dark charcoal (`#202020`) in light mode.
/// - Crisp baseline alignment, balanced spacing, and zero gradients, shadows, or decorative effects.
pub fn brand_wordmark(cap_px: f32, p: Palette) -> Div {
    let cyan = Rgb(0x00D8F0);
    let tail_color = if p.is_dark {
        Rgb(0xFFFFFF)
    } else {
        Rgb(0x202020)
    };
    let small_px = (cap_px * 0.42).max(11.0);
    // Align Segoe UI baselines cleanly (descender space on the smaller lowercase letters sits
    // slightly below the uppercase 'A' cap baseline when using flex-end).
    let tail_offset_y = (small_px * 0.14).round();
    h_flex()
        .items_end()
        .gap(px(0.))
        .child(
            div()
                .font_family(metrics::FONT_UI)
                .text_size(px(cap_px))
                .line_height(px(cap_px * 0.92))
                .font_weight(FontWeight::MEDIUM)
                .text_color(hsla(cyan))
                .child("A"),
        )
        .child(
            div()
                .ml(px(-(cap_px * 0.03)))
                .mb(px(-tail_offset_y))
                .font_family(metrics::FONT_UI)
                .text_size(px(small_px))
                .line_height(px(small_px * 1.15))
                .font_weight(FontWeight::MEDIUM)
                .text_color(hsla(tail_color))
                .child("raglyph"),
        )
}

/// Live preview of the in-process Arabic candidate popup reflecting current font size,
/// suggestion count, shortcut key mode (`F1–F9` vs `Alt+1–9`), and active theme.
pub fn candidate_popup_preview(
    font_px: u32,
    pick_mode: u32,
    count: u32,
    enabled: bool,
    p: Palette,
) -> Div {
    let all_samples = [
        ("إزيك", true),
        ("ازيك", false),
        ("إزّيك", false),
        ("إزايك", false),
        ("أزيك", false),
    ];
    let horizontal = araglyph::config::enabled("Horizontal");
    let show_n = if horizontal {
        3
    } else {
        (count as usize).clamp(3, 5)
    };
    let samples = &all_samples[..show_n];
    let key_label = |i: usize| {
        if pick_mode == 1 {
            format!("Alt+{}", i + 1)
        } else {
            format!("F{}", i + 1)
        }
    };

    let mut list = v_flex()
        .w(px(if horizontal { 364. } else { 236. }))
        .p(px(5.))
        .rounded(px(10.))
        .bg(hsla(p.popup_bg))
        .border_1()
        .border_color(hsla(p.popup_border))
        .gap(px(2.));

    if !enabled {
        list = list.opacity(0.45);
    }

    let mut rows = if horizontal { h_flex() } else { v_flex() }
        .w_full()
        .gap(px(2.));
    for (i, &(arabic, selected)) in samples.iter().enumerate() {
        let row_bg = if selected {
            hsla(p.popup_selected)
        } else {
            gpui::transparent_black()
        };
        let badge_bg = if selected {
            hsla(p.popup_index_selected_bg)
        } else {
            hsla(p.popup_index_bg)
        };
        let badge_fg = if selected {
            hsla(p.accent_foreground)
        } else {
            hsla(p.text_muted)
        };
        rows = rows.child(
            h_flex()
                .when(horizontal, |row| row.flex_1())
                .when(!horizontal, |row| row.w_full())
                .px(px(8.))
                .py(px(5.))
                .rounded(px(7.))
                .bg(row_bg)
                .items_center()
                .justify_between()
                .child(
                    div()
                        .px(px(5.5))
                        .py(px(1.5))
                        .rounded(px(4.5))
                        .bg(badge_bg)
                        .text_size(px(10.5))
                        .font_family(metrics::FONT_MONO)
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(badge_fg)
                        .child(key_label(i)),
                )
                .child(
                    h_flex()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            div()
                                .text_size(px(font_px.clamp(14, 36) as f32))
                                .font_weight(if selected {
                                    FontWeight::SEMIBOLD
                                } else {
                                    FontWeight::NORMAL
                                })
                                .text_color(hsla(p.text))
                                .child(arabic),
                        )
                        .child(
                            div()
                                .w(px(3.))
                                .h(px((font_px.clamp(14, 36) as f32 * 0.85).max(14.)))
                                .rounded_full()
                                .bg(if selected {
                                    hsla(p.brand_cyan)
                                } else {
                                    gpui::transparent_black()
                                }),
                        ),
                ),
        );
    }

    list = list.child(rows);
    // Pinned raw English/Latin word row at bottom of candidate menu
    list = list
        .child(div().w_full().h(px(1.)).my(px(2.)).bg(hsla(p.divider)))
        .child(
            h_flex()
                .w_full()
                .px(px(8.))
                .py(px(4.5))
                .rounded(px(7.))
                .items_center()
                .justify_between()
                .gap(px(8.))
                .child(
                    h_flex()
                        .items_center()
                        .gap(px(7.))
                        .child(
                            div()
                                .px(px(5.))
                                .py(px(1.5))
                                .rounded(px(4.5))
                                .bg(hsla(p.popup_index_bg))
                                .text_size(px(10.))
                                .font_family(metrics::FONT_MONO)
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(hsla(p.text_subtle))
                                .child("Esc"),
                        )
                        .child(
                            div()
                                .text_size(px(12.5))
                                .text_color(hsla(p.text_muted))
                                .child("ezayak"),
                        ),
                )
                .child(
                    div()
                        .px(px(5.5))
                        .py(px(1.5))
                        .rounded(px(4.5))
                        .bg(hsla(p.popup_index_bg))
                        .text_size(px(9.5))
                        .font_family(metrics::FONT_MONO)
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(hsla(p.text_subtle))
                        .child("ENG"),
                ),
        );

    h_flex()
        .w_full()
        .p(px(16.))
        .rounded(px(metrics::RADIUS_MD))
        .bg(hsla_alpha(p.input_bg, 0.72))
        .border_1()
        .border_color(hsla(p.border))
        .items_center()
        .justify_between()
        .gap(px(16.))
        .child(
            v_flex()
                .flex_1()
                .items_start()
                .gap(px(6.))
                .child(status_pill(
                    if enabled {
                        "Live Candidate Preview"
                    } else {
                        "Suggestions Hidden"
                    },
                    if enabled { Tone::Accent } else { Tone::Neutral },
                    Some(AppIcon::Sparkles),
                    p,
                ))
                .child(
                    h_flex()
                        .items_center()
                        .gap(px(6.))
                        .pt(px(4.))
                        .child(
                            div()
                                .px(px(10.))
                                .py(px(5.))
                                .rounded(px(6.))
                                .bg(hsla(p.surface))
                                .border_1()
                                .border_color(hsla(p.border))
                                .font_family(metrics::FONT_MONO)
                                .text_size(px(13.))
                                .text_color(hsla(p.text))
                                .child("ezayak"),
                        )
                        .child(
                            Icon::new(AppIcon::ArrowRight)
                                .size(px(14.))
                                .text_color(hsla(p.text_subtle)),
                        )
                        .child(
                            div()
                                .text_size(px(16.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(hsla(p.accent))
                                .child("إزيك"),
                        ),
                )
                .child(
                    div()
                        .text_size(px(11.5))
                        .text_color(hsla(p.text_muted))
                        .child(if horizontal {
                            "Enter or Space commits · ←→ or ↑↓ navigate · Esc keeps Franco"
                        } else {
                            "Enter or Space commits cleanly · ↑↓ navigate · Esc keeps Franco"
                        }),
                ),
        )
        .child(list)
}

/// Live preview of the floating language indicator pill reflecting scale and opacity.
pub fn indicator_badge_preview(
    active_label: &str,
    scale_pct: u32,
    opacity_pct: u32,
    enabled: bool,
    p: Palette,
) -> Div {
    let scale = (scale_pct.clamp(75, 175) as f32) / 100.0;
    let alpha = (opacity_pct.clamp(40, 100) as f32) / 100.0;
    let pill_w = (88.0 * scale).round();
    let pill_h = (36.0 * scale).round();
    let font_sz = (14.5 * scale).round();

    let mut pill = h_flex()
        .w(px(pill_w))
        .h(px(pill_h))
        .px(px(11. * scale))
        .rounded(px(10. * scale))
        .bg(hsla_alpha(p.popup_bg, alpha))
        .border_1()
        .border_color(hsla_alpha(p.popup_border, alpha))
        .items_center()
        .justify_between()
        .gap(px(6. * scale))
        .child(
            div()
                .w(px(3.5 * scale))
                .h(px(16. * scale))
                .rounded_full()
                .bg(hsla_alpha(p.brand_cyan, alpha)),
        )
        .child(
            div()
                .flex_1()
                .text_center()
                .text_size(px(font_sz))
                .font_weight(FontWeight::BOLD)
                .text_color(hsla_alpha(p.text, alpha))
                .child(active_label.to_owned()),
        );

    if !enabled {
        pill = pill.opacity(0.45);
    }

    h_flex()
        .w_full()
        .min_h(px(96.))
        .px(px(18.))
        .py(px(14.))
        .rounded(px(metrics::RADIUS_MD))
        .bg(hsla_alpha(p.input_bg, 0.72))
        .border_1()
        .border_color(hsla(p.border))
        .items_center()
        .justify_between()
        .gap(px(16.))
        .child(
            v_flex()
                .items_start()
                .gap(px(4.))
                .child(status_pill(
                    if enabled { "Floating Indicator Active" } else { "Indicator Hidden" },
                    if enabled { Tone::Accent } else { Tone::Neutral },
                    Some(AppIcon::Layers),
                    p,
                ))
                .child(
                    div()
                        .pt(px(4.))
                        .text_size(px(12.))
                        .text_color(hsla(p.text_muted))
                        .child("Drag anywhere on screen. Click once to switch English and Araglyph without losing focus."),
                ),
        )
        .child(
            div()
                .min_w(px(172.))
                .flex()
                .items_center()
                .justify_center()
                .child(pill),
        )
}
