use std::f32::consts::TAU;

use gpui::prelude::FluentBuilder;
use gpui::*;

use crate::anim::lerp_hsla;
use crate::components::icons::{miuix_icon, MiuixIcon};
use crate::theme::MiuixTheme;

/// Official HyperOS 2 / Miuix Control Height & Radius Tiers
/// (`ButtonDefaults.MinHeight = 40.dp`, `AppChromeSizeTokens.MiuixNativeCompactControlHeightDp = 36/34`,
/// `resolveCompactCapsuleChromeSpec(MIUIX): chipHeight = 30..32, cornerRadius = 10`).
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MiuixSize {
    Sm, // 28px height, 9px radius
    Md, // 34px height, 11px radius
    Lg, // 40px height, 14px radius
}

/// Official Miuix Semantic Button Surface Tones (`ButtonDefaults` + `Colors.kt`).
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MiuixTone {
    Primary,   // primary (#3482FF / #277AF7) + white content
    Secondary, // secondaryVariant (#F0F0F0 / #434343) + onSecondaryVariant
    Tonal,     // tertiaryContainer (accent soft tint) + primary accent content
    Surface,   // surfaceContainer (card surface) + hairline outline
    Danger,    // Miuix error soft tint + error foreground
}

/// Authentic HyperOS Miuix rounded pill toggle switch with Folme spring thumb travel (`49x28px`)
/// and continuous track color crossfade (`compose-miuix-ui/miuix Switch.kt`: `ThumbStart=4dp, ThumbTravel=21dp`).
pub fn miuix_switch_animated(
    id: impl Into<ElementId>,
    progress: f32,
    theme: &MiuixTheme,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let track_bg = lerp_hsla(theme.switch_off, theme.accent_blue, progress.clamp(0.0, 1.0));
    // Keep spring overshoot slightly visible inside track for authentic HyperOS tactile bounce!
    let thumb_left = (4.0 + progress * 21.0).clamp(2.5, 26.5);

    div()
        .id(id)
        .relative()
        .w(px(49.0))
        .h(px(28.0))
        .flex_shrink_0()
        .rounded(px(14.0))
        .bg(track_bg)
        .active(|s| s.opacity(0.90))
        .cursor_pointer()
        .on_click(on_toggle)
        .child(
            div()
                .absolute()
                .top(px(4.0))
                .left(px(thumb_left))
                .w(px(20.0))
                .h(px(20.0))
                .rounded_full()
                .bg(rgb(0xFFFFFF))
                .shadow_sm(),
        )
}

/// Authentic HyperOS Miuix Card container (`CardDefaults.CornerRadius = 16.dp`, pure solid `surfaceContainer`).
pub fn miuix_card(theme: &MiuixTheme) -> Div {
    div()
        .bg(theme.bg_card)
        .rounded(px(16.0))
        .border_1()
        .border_color(theme.border_subtle)
}

/// Standardized Miuix Action Button with optional leading vector `MiuixIcon` and tactile press feedback.
pub fn miuix_button(
    id: impl Into<ElementId>,
    icon: Option<MiuixIcon>,
    label: impl Into<SharedString>,
    size: MiuixSize,
    tone: MiuixTone,
    theme: &MiuixTheme,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let (h, rad, pad_x, text_px, icon_px) = match size {
        MiuixSize::Sm => (28.0, 9.0, 10.0, 11.5, 13.0),
        MiuixSize::Md => (34.0, 11.0, 14.0, 12.5, 14.5),
        MiuixSize::Lg => (40.0, 14.0, 18.0, 13.0, 15.5),
    };

    let (bg, hover_bg, active_bg, fg, border) = match tone {
        MiuixTone::Primary => (
            theme.accent_blue,
            lerp_hsla(theme.accent_blue, rgb(0xFFFFFF).into(), 0.10),
            lerp_hsla(theme.accent_blue, rgb(0x000000).into(), 0.14),
            rgb(0xFFFFFF).into(),
            Hsla::transparent_black(),
        ),
        MiuixTone::Secondary => (
            theme.bg_elevated,
            theme.bg_card_hover,
            lerp_hsla(theme.bg_card_hover, rgb(0x000000).into(), 0.08),
            theme.text_primary,
            Hsla::transparent_black(),
        ),
        MiuixTone::Tonal => (
            theme.nav_active_bg,
            lerp_hsla(theme.nav_active_bg, theme.accent_blue, 0.16),
            lerp_hsla(theme.nav_active_bg, theme.accent_blue, 0.26),
            theme.nav_active_fg,
            theme.accent_blue.opacity(0.28),
        ),
        MiuixTone::Surface => (
            theme.bg_card,
            theme.bg_card_hover,
            theme.bg_elevated,
            theme.text_primary,
            theme.border_subtle,
        ),
        MiuixTone::Danger => (
            rgba(0xE946341E).into(),
            rgba(0xE9463430).into(),
            rgba(0xE9463442).into(),
            rgb(0xF05243).into(),
            rgba(0xE9463445).into(),
        ),
    };

    div()
        .id(id)
        .h(px(h))
        .px(px(pad_x))
        .rounded(px(rad))
        .bg(bg)
        .when(border.a > 0.01, |d| d.border_1().border_color(border))
        .hover(move |s| s.bg(hover_bg))
        .active(move |s| s.bg(active_bg))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .text_size(px(text_px))
        .font_weight(if matches!(tone, MiuixTone::Primary | MiuixTone::Tonal | MiuixTone::Danger) {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::MEDIUM
        })
        .text_color(fg)
        .cursor_pointer()
        .on_click(on_click)
        .when_some(icon, |d, ic| d.child(miuix_icon(ic, icon_px, fg)))
        .child(label.into())
}

/// Standardized Miuix Filter / Selection Chip (`h=30px`, `rounded=10px`, matching BiliPai `CompactCapsuleChromeSpec`).
/// Eliminates inconsistent tab/chip styling across Home, Dynamic, Library, Listen, Download, Messages & Settings.
pub fn miuix_chip(
    id: impl Into<ElementId>,
    icon: Option<MiuixIcon>,
    label: impl Into<SharedString>,
    active: bool,
    on_card: bool,
    theme: &MiuixTheme,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let base_idle = if on_card { theme.bg_elevated } else { theme.bg_card };
    let bg = if active { theme.nav_active_bg } else { base_idle };
    let hover_bg = if active {
        theme.nav_active_bg
    } else {
        theme.bg_card_hover
    };
    let active_bg = lerp_hsla(hover_bg, theme.accent_blue, 0.14);
    let fg = if active {
        theme.nav_active_fg
    } else {
        theme.text_secondary
    };
    let border = if active {
        theme.accent_blue.opacity(0.32)
    } else if on_card {
        Hsla::transparent_black()
    } else {
        theme.border_subtle
    };

    div()
        .id(id)
        .h(px(30.0))
        .px(px(12.0))
        .rounded(px(10.0))
        .bg(bg)
        .when(border.a > 0.01, |d| d.border_1().border_color(border))
        .hover(move |s| s.bg(hover_bg))
        .active(move |s| s.bg(active_bg))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(5.0))
        .text_size(px(12.0))
        .font_weight(if active {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::NORMAL
        })
        .text_color(fg)
        .cursor_pointer()
        .on_click(on_click)
        .when_some(icon, |d, ic| d.child(miuix_icon(ic, 13.0, fg)))
        .child(label.into())
}

/// Compact pill badge (used for video cover durations, resolution badges, live tags).
pub fn glass_pill(text: impl Into<SharedString>, theme: &MiuixTheme, mono: bool) -> Div {
    let mut d = div()
        .px(px(7.0))
        .py(px(2.5))
        .rounded(px(6.5))
        .bg(rgba(0x0E1014C2))
        .text_size(px(10.5))
        .text_color(rgb(0xF5F5F7))
        .child(text.into());
    if mono {
        d = d.font_family(theme.font_mono);
    }
    d
}

/// Horizontal Miuix segmented tab button (`TabRowWithContour` style, rendered over a Folme spring sliding pill).
pub fn segment_tab(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    active: bool,
    theme: &MiuixTheme,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let fg = if active {
        rgb(0xFFFFFF).into()
    } else {
        theme.text_secondary
    };

    div()
        .id(id)
        .flex_1()
        .h(px(30.0))
        .rounded(px(9.5))
        .hover(move |s| {
            if active {
                s
            } else {
                s.bg(theme.bg_card_hover.opacity(0.55))
            }
        })
        .active(|s| s.opacity(0.85))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(12.0))
        .font_weight(if active {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::MEDIUM
        })
        .text_color(fg)
        .cursor_pointer()
        .on_click(on_click)
        .child(label.into())
}

/// Official HyperOS 2 Miuix `InfiniteProgressIndicator` (ported directly from
/// `compose-miuix-ui/miuix ProgressIndicator.kt` + `PullToRefresh.kt`):
/// Crisp circular outer ring + orbiting solid dot rotating smoothly at 800ms/rev (`240Hz` VSync native!).
pub fn miuix_infinite_spinner(
    size_px: f32,
    color: impl Into<Hsla>,
    phase_rad: f32,
) -> Div {
    let col: Hsla = color.into();
    div()
        .w(px(size_px))
        .h(px(size_px))
        .flex_shrink_0()
        .child(
            canvas(
                |_, _, _| {},
                move |bounds, _, window, _| {
                    let w: f32 = bounds.size.width.into();
                    let h: f32 = bounds.size.height.into();
                    let side = w.min(h).max(10.0);
                    let cx = f32::from(bounds.origin.x) + w * 0.5;
                    let cy = f32::from(bounds.origin.y) + h * 0.5;
                    let stroke = (side / 10.5).clamp(1.6, 3.0);
                    let radius = (side - stroke) * 0.5;

                    // Crisp outer ring drawn as smooth 36-segment vector loop
                    let mut ring = PathBuilder::stroke(px(stroke));
                    let segs = 36usize;
                    for i in 0..=segs {
                        let a = (i as f32 / segs as f32) * TAU;
                        let p = point(px(cx + radius * a.cos()), px(cy + radius * a.sin()));
                        if i == 0 {
                            ring.move_to(p);
                        } else {
                            ring.line_to(p);
                        }
                    }
                    if let Ok(path) = ring.build() {
                        window.paint_path(path, col);
                    }

                    // Official Miuix orbiting inner dot (`orbitRadius = radius - 2 * dotRadius`)
                    let dot_r = (stroke * 0.98).clamp(1.7, 3.2);
                    let orbit_r = (radius - 2.05 * dot_r).max(1.5);
                    let dx = cx + orbit_r * phase_rad.cos();
                    let dy = cy + orbit_r * phase_rad.sin();
                    window.paint_quad(PaintQuad {
                        bounds: Bounds {
                            origin: point(px(dx - dot_r), px(dy - dot_r)),
                            size: size(px(dot_r * 2.0), px(dot_r * 2.0)),
                        },
                        corner_radii: Corners::all(px(dot_r)),
                        background: col.into(),
                        border_widths: Edges::default(),
                        border_color: Hsla::transparent_black(),
                        border_style: BorderStyle::Solid,
                    });
                },
            )
            .size_full(),
        )
}

/// Official HyperOS 2 Miuix expandable Pull-to-Refresh / Sync Header with Folme spring height & orbiting circle.
pub fn miuix_refresh_banner(
    expand: f32,
    is_loading: bool,
    label: impl Into<SharedString>,
    phase_rad: f32,
    theme: &MiuixTheme,
) -> Div {
    let p = expand.clamp(0.0, 1.0);
    let h = (p * 42.0).max(0.0);
    div()
        .w_full()
        .h(px(h))
        .overflow_hidden()
        .opacity(p)
        .flex()
        .items_center()
        .justify_center()
        .child(
            div()
                .h(px(34.0))
                .px(px(14.0))
                .rounded(px(17.0))
                .bg(theme.bg_surface)
                .border_1()
                .border_color(theme.border_subtle)
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(if is_loading {
                    miuix_infinite_spinner(18.0, theme.accent_blue, phase_rad).into_any_element()
                } else {
                    miuix_icon(MiuixIcon::Check, 15.0, theme.accent_green).into_any_element()
                })
                .child(
                    div()
                        .text_size(px(12.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme.text_secondary)
                        .child(label.into()),
                ),
        )
}

/// Standardized Infinite-Scroll Footer showing Miuix orbiting circle while loading more or clickable fallback.
pub fn miuix_load_more_footer(
    id: &'static str,
    loading_more: bool,
    has_more: bool,
    idle_label: &'static str,
    phase_rad: f32,
    theme: &MiuixTheme,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    div()
        .w_full()
        .pt(px(8.0))
        .pb(px(12.0))
        .flex()
        .justify_center()
        .child(if loading_more {
            div()
                .h(px(36.0))
                .px(px(18.0))
                .rounded(px(18.0))
                .bg(theme.bg_surface)
                .border_1()
                .border_color(theme.border_subtle)
                .flex()
                .items_center()
                .gap(px(9.0))
                .child(miuix_infinite_spinner(18.0, theme.accent_blue, phase_rad))
                .child(
                    div()
                        .text_size(px(12.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme.text_secondary)
                        .child("正在加载更多内容..."),
                )
                .into_any_element()
        } else if has_more {
            div()
                .id(id)
                .h(px(36.0))
                .px(px(20.0))
                .rounded(px(12.0))
                .bg(theme.bg_card)
                .border_1()
                .border_color(theme.border_subtle)
                .hover(|s| s.bg(theme.bg_card_hover).border_color(theme.accent_blue))
                .active(|s| s.opacity(0.84))
                .flex()
                .items_center()
                .gap(px(7.0))
                .text_size(px(12.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme.text_secondary)
                .cursor_pointer()
                .on_click(on_click)
                .child(miuix_icon(MiuixIcon::ChevronDown, 13.5, theme.accent_blue))
                .child(idle_label)
                .into_any_element()
        } else {
            div()
                .h(px(28.0))
                .flex()
                .items_center()
                .text_size(px(11.5))
                .text_color(theme.text_muted)
                .child("— 已经到底啦 —")
                .into_any_element()
        })
}
