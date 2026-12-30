use gpui::prelude::FluentBuilder;
use gpui::*;
use pili_mpv::AudioNormMode;

use crate::components::icons::{miuix_icon, MiuixIcon};
use crate::state::PiliApp;

/// Floating Miuix Audio Workbench Popover (`Slider.kt` continuous click+drag 0..400% + `@pilinara_norm`).
/// Anchored directly above the bottom player control bar.
pub fn render_audio_popover(app: &PiliApp, cx: &mut Context<PiliApp>) -> impl IntoElement {
    let t = &app.theme;
    let vol_pct = app.mpv_snap.volume_pct;
    let fill_ratio = (vol_pct / 400.0).clamp(0.0, 1.0) as f32;
    let mode = &app.mpv_snap.norm_mode;
    let is_boosted = vol_pct > 100.0;
    let slider_bounds = app.vol_slider_bounds.clone();

    let norm_modes = [
        (AudioNormMode::DynaudnormBoost, "动态响度增强"),
        (AudioNormMode::Dynaudnorm, "预设 dynaudnorm"),
        (AudioNormMode::Loudnorm, "预设 loudnorm"),
        (AudioNormMode::Disable, "禁用均衡"),
    ];

    let quick_vols: [f64; 5] = [50.0, 100.0, 150.0, 200.0, 300.0];

    div()
        .id("audio-workbench-popover")
        .w(px(336.0))
        .p(px(18.0))
        .rounded(px(22.0))
        .bg(if t.is_dark {
            rgba(0x1E2024F6)
        } else {
            rgba(0xFFFFFFF8)
        })
        .border_1()
        .border_color(t.border_glass)
        .shadow_xl()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_scroll_wheel(cx.listener(|this, ev: &ScrollWheelEvent, _, cx| {
            cx.stop_propagation();
            let dy: f32 = ev.delta.pixel_delta(px(20.0)).y.into();
            let step = if dy > 0.0 { 5.0 } else { -5.0 };
            this.set_volume_pct(this.mpv_snap.volume_pct + step, cx);
        }))
        // Header row: status dot + title + mute chip + close button
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            div()
                                .w(px(8.0))
                                .h(px(8.0))
                                .rounded_full()
                                .bg(t.accent_blue),
                        )
                        .child(
                            div()
                                .text_size(px(13.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(t.text_primary)
                                .child("音频引擎 · 实时生效"),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child({
                            let mute_fg = if app.mpv_snap.muted {
                                t.accent_pink
                            } else {
                                t.text_secondary
                            };
                            div()
                                .id("audio-popover-mute")
                                .h(px(26.0))
                                .px(px(9.0))
                                .rounded(px(8.0))
                                .bg(if app.mpv_snap.muted {
                                    t.accent_pink.opacity(0.20)
                                } else {
                                    t.bg_elevated
                                })
                                .hover(|s| s.bg(t.bg_card_hover))
                                .active(|s| s.opacity(0.84))
                                .flex()
                                .items_center()
                                .gap(px(5.0))
                                .text_size(px(11.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(mute_fg)
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.toggle_mute(cx);
                                }))
                                .child(miuix_icon(
                                    if app.mpv_snap.muted {
                                        MiuixIcon::VolumeMute
                                    } else {
                                        MiuixIcon::VolumeHigh
                                    },
                                    13.0,
                                    mute_fg,
                                ))
                                .child(if app.mpv_snap.muted { "已静音" } else { "静音" })
                        })
                        .child(
                            div()
                                .id("audio-popover-close")
                                .w(px(26.0))
                                .h(px(26.0))
                                .rounded(px(8.0))
                                .hover(|s| s.bg(t.bg_card_hover))
                                .active(|s| s.bg(t.bg_elevated))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.show_audio_popover = false;
                                    this.anims.audio_popover.set_target(0.0);
                                    cx.notify();
                                }))
                                .child(miuix_icon(MiuixIcon::Close, 13.0, t.text_secondary)),
                        ),
                ),
        )
        .child(div().w_full().h(px(1.0)).bg(t.border_subtle))
        // Section 1: Continuous Scrubbable Volume Gain Slider (0% ~ 400%)
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(9.0))
                .child(
                    div()
                        .flex()
                        .items_end()
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(12.5))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(t.text_secondary)
                                .child("音量增益 · 防削波软限幅"),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .items_end()
                                .child(
                                    div()
                                        .font_family(t.font_mono)
                                        .text_size(px(17.0))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(t.text_primary)
                                        .child(format!("{:.0}%", vol_pct)),
                                )
                                .child(
                                    div()
                                        .font_family(t.font_mono)
                                        .text_size(px(10.0))
                                        .text_color(t.text_muted)
                                        .child("0% ~ 400%"),
                                ),
                        ),
                )
                // Authentic Miuix Capsule Slider (`Slider.kt`) supporting exact click AND drag scrubbing!
                .child(
                    div()
                        .id("audio-vol-slider")
                        .relative()
                        .w(px(300.0))
                        .h(px(26.0))
                        .flex()
                        .items_center()
                        .cursor_pointer()
                        .child(
                            div().absolute().inset_0().child(
                                canvas(
                                    |_, _, _| {},
                                    move |bounds, _, _, _| {
                                        let bx: f32 = bounds.origin.x.into();
                                        let bw: f32 = bounds.size.width.into();
                                        if bw > 10.0 {
                                            *slider_bounds.lock() = (bx, bw);
                                        }
                                    },
                                )
                                .size_full(),
                            ),
                        )
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, ev: &MouseDownEvent, _, cx| {
                                cx.stop_propagation();
                                let (bx, bw) = *this.vol_slider_bounds.lock();
                                let x: f32 = ev.position.x.into();
                                let ratio = if bw > 10.0 {
                                    ((x - bx) / bw).clamp(0.0, 1.0)
                                } else {
                                    0.25
                                };
                                let pct = ((ratio as f64) * 400.0).round();
                                this.set_volume_pct(pct, cx);
                            }),
                        )
                        .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _, cx| {
                            if ev.pressed_button == Some(MouseButton::Left) {
                                let (bx, bw) = *this.vol_slider_bounds.lock();
                                if bw > 10.0 {
                                    let x: f32 = ev.position.x.into();
                                    let ratio = ((x - bx) / bw).clamp(0.0, 1.0);
                                    let pct = ((ratio as f64) * 400.0).round();
                                    this.set_volume_pct(pct, cx);
                                }
                            }
                        }))
                        // Capsule track + active gradient fill
                        .child(
                            div()
                                .w(px(300.0))
                                .h(px(12.0))
                                .rounded(px(6.0))
                                .bg(t.bg_elevated)
                                .overflow_hidden()
                                .child(
                                    div()
                                        .w(px(300.0 * fill_ratio))
                                        .h_full()
                                        .rounded(px(6.0))
                                        .bg(linear_gradient(
                                            90.0,
                                            linear_color_stop(t.accent_cyan, 0.0),
                                            linear_color_stop(t.accent_blue, 1.0),
                                        )),
                                ),
                        )
                        // 100% reference tick mark (75px = 25% of 300px)
                        .child(
                            div()
                                .absolute()
                                .left(px(75.0))
                                .w(px(2.0))
                                .h(px(6.0))
                                .rounded_full()
                                .bg(rgba(0xFFFFFF66)),
                        )
                        // Tactile Miuix circular thumb
                        .child(
                            div()
                                .absolute()
                                .left(px((300.0 * fill_ratio - 9.0).clamp(0.0, 282.0)))
                                .w(px(18.0))
                                .h(px(18.0))
                                .rounded_full()
                                .bg(rgb(0xFFFFFF))
                                .border_2()
                                .border_color(t.accent_blue)
                                .shadow_md(),
                        ),
                )
                // Fine-grain quick step chips (-10% / presets / +10%)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(4.0))
                        .child(
                            div()
                                .id("vol-minus")
                                .h(px(26.0))
                                .px(px(7.5))
                                .rounded(px(8.0))
                                .bg(t.bg_elevated)
                                .hover(|s| s.bg(t.bg_card_hover))
                                .active(|s| s.opacity(0.82))
                                .flex()
                                .items_center()
                                .font_family(t.font_mono)
                                .text_size(px(11.0))
                                .text_color(t.text_secondary)
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.set_volume_pct(this.mpv_snap.volume_pct - 10.0, cx);
                                }))
                                .child("-10"),
                        )
                        .children(quick_vols.into_iter().map(|v| {
                            let selected = (vol_pct - v).abs() < 5.0;
                            div()
                                .id(SharedString::from(format!("vol-preset-{}", v as u32)))
                                .h(px(26.0))
                                .px(px(7.5))
                                .rounded(px(8.0))
                                .bg(if selected {
                                    t.nav_active_bg
                                } else {
                                    t.bg_elevated
                                })
                                .border_1()
                                .border_color(if selected {
                                    t.accent_blue.opacity(0.45)
                                } else {
                                    Hsla::transparent_black()
                                })
                                .hover(|s| s.bg(t.bg_card_hover))
                                .active(|s| s.opacity(0.82))
                                .flex()
                                .items_center()
                                .font_family(t.font_mono)
                                .text_size(px(10.5))
                                .font_weight(if selected {
                                    FontWeight::SEMIBOLD
                                } else {
                                    FontWeight::NORMAL
                                })
                                .text_color(if selected {
                                    t.nav_active_fg
                                } else {
                                    t.text_secondary
                                })
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.set_volume_pct(v, cx);
                                }))
                                .child(format!("{}%", v as u32))
                        }))
                        .child(
                            div()
                                .id("vol-plus")
                                .h(px(26.0))
                                .px(px(7.5))
                                .rounded(px(8.0))
                                .bg(t.bg_elevated)
                                .hover(|s| s.bg(t.bg_card_hover))
                                .active(|s| s.opacity(0.82))
                                .flex()
                                .items_center()
                                .font_family(t.font_mono)
                                .text_size(px(11.0))
                                .text_color(t.text_secondary)
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.set_volume_pct(this.mpv_snap.volume_pct + 10.0, cx);
                                }))
                                .child("+10"),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .text_size(px(11.0))
                        .text_color(if is_boosted {
                            t.accent_cyan
                        } else {
                            t.text_muted
                        })
                        .child(miuix_icon(
                            MiuixIcon::Shield,
                            12.5,
                            if is_boosted {
                                t.accent_cyan
                            } else {
                                t.text_muted
                            },
                        ))
                        .child(if is_boosted {
                            "alimiter 软限幅保护中（零削波失真）"
                        } else {
                            "原生音量直通（超过 100% 自动启用 alimiter 软限幅）"
                        }),
                ),
        )
        // Section 2: 2x2 Audio Normalization Mode Grid
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    div()
                        .text_size(px(12.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t.text_secondary)
                        .child("音量均衡模式（@pilinara_norm 前置链）"),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(8.0))
                        .children(norm_modes.into_iter().map(|(m, label)| {
                            let active = *mode == m;
                            let bg = if active {
                                t.accent_blue
                            } else {
                                t.bg_elevated
                            };
                            let border = if active {
                                t.accent_blue
                            } else {
                                t.border_subtle
                            };
                            let fg: Hsla = if active {
                                rgb(0xFFFFFF).into()
                            } else {
                                t.text_primary
                            };
                            let hover_bg = if active {
                                t.accent_blue
                            } else {
                                t.bg_card_hover
                            };
                            div()
                                .id(SharedString::from(format!("norm-chip-{label}")))
                                .w(px(146.0))
                                .h(px(38.0))
                                .px(px(12.0))
                                .rounded(px(12.0))
                                .bg(bg)
                                .border_1()
                                .border_color(border)
                                .hover(move |s| s.bg(hover_bg))
                                .active(|s| s.opacity(0.86))
                                .flex()
                                .items_center()
                                .justify_between()
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.set_audio_norm(m.clone(), cx);
                                }))
                                .child(
                                    div()
                                        .text_size(px(12.5))
                                        .font_weight(if active {
                                            FontWeight::SEMIBOLD
                                        } else {
                                            FontWeight::NORMAL
                                        })
                                        .text_color(fg)
                                        .child(label),
                                )
                                .when(active, |d| {
                                    d.child(miuix_icon(MiuixIcon::Check, 13.5, rgb(0xFFFFFF)))
                                })
                        })),
                ),
        )
        // Bottom: Live L/R 24-bar cyan-blue level visualizer
        .child(
            div()
                .pt(px(4.0))
                .flex()
                .items_end()
                .gap(px(6.0))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .justify_between()
                        .h(px(28.0))
                        .font_family(t.font_mono)
                        .text_size(px(9.5))
                        .text_color(t.text_muted)
                        .child("L")
                        .child("R"),
                )
                .child(
                    div()
                        .flex_1()
                        .h(px(30.0))
                        .flex()
                        .items_end()
                        .justify_between()
                        .gap(px(3.0))
                        .children(app.mpv_snap.level_bars.iter().enumerate().map(|(i, &lvl)| {
                            let bar_h = (lvl * 28.0).clamp(3.0, 28.0);
                            let active_color = if i % 2 == 0 {
                                t.accent_cyan
                            } else {
                                t.accent_blue
                            };
                            div()
                                .flex_1()
                                .h(px(bar_h))
                                .rounded(px(2.0))
                                .bg(linear_gradient(
                                    0.0,
                                    linear_color_stop(t.accent_blue, 0.0),
                                    linear_color_stop(active_color, 1.0),
                                ))
                        })),
                ),
        )
}
