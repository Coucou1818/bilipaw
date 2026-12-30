use gpui::prelude::FluentBuilder;
use gpui::*;

use crate::components::icons::{miuix_icon, MiuixIcon};
use crate::components::miuix::miuix_card;
use crate::state::{format_time, PiliApp, Route};

/// Dedicated M5-B 「听视频」Audio-Only Podcast Mode Page.
/// Runs `libmpv` with `vid=no` to free video decode / VRAM while keeping full audio EQ,
/// ±15s skip, playback queue, speed, sleep timer, and 24-band live level bars.
pub fn render_listen_page(app: &PiliApp, cx: &mut Context<PiliApp>) -> impl IntoElement {
    let t = &app.theme;
    let (pos, dur) = app.effective_pos_dur();
    let ratio = if dur > 0.1 {
        (pos / dur).clamp(0.0, 1.0) as f32
    } else {
        0.0
    };
    let playing = app.effective_playing();
    let title = app
        .video_detail
        .as_ref()
        .map(|d| d.title.clone())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            if !app.mpv_snap.media_title.is_empty() {
                app.mpv_snap.media_title.clone()
            } else {
                "选择下方队列或推荐视频开始听音频".to_string()
            }
        });
    let up_name = app
        .video_detail
        .as_ref()
        .map(|d| d.up_name.clone())
        .unwrap_or_else(|| "纯音频播客引擎 · vid=no".to_string());
    let cover_opt = app
        .video_detail
        .as_ref()
        .and_then(|d| app.cover_cache.get(&d.cover_url).cloned());
    let listen_bounds = app.listen_bar_bounds.clone();
    let speeds = [0.75, 1.0, 1.25, 1.5, 2.0];
    let timers: [(u32, &'static str); 4] = [
        (0, "关闭"),
        (15, "15分钟"),
        (30, "30分钟"),
        (60, "60分钟"),
    ];

    div()
        .flex_1()
        .min_w_0()
        .h_full()
        .overflow_hidden()
        .px(px(18.0))
        .pb(px(18.0))
        .pt(px(8.0))
        .flex()
        .gap(px(16.0))
        // Left: Podcast turntable deck + controls + EQ visualizer
        .child(
            miuix_card(t)
                .flex_1()
                .min_w_0()
                .h_full()
                .p(px(24.0))
                .flex()
                .flex_col()
                .justify_between()
                .gap(px(18.0))
                // Top mode badge + switch back to video
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(10.0))
                                .child(
                                    div()
                                        .h(px(28.0))
                                        .px(px(10.0))
                                        .rounded(px(9.0))
                                        .bg(t.nav_active_bg)
                                        .flex()
                                        .items_center()
                                        .gap(px(6.0))
                                        .text_size(px(11.5))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(t.nav_active_fg)
                                        .child(miuix_icon(
                                            MiuixIcon::Headphones,
                                            13.0,
                                            t.nav_active_fg,
                                        ))
                                        .child("纯音频省电模式 · vid=no"),
                                )
                                .when_some(app.listen_sleep_remaining_secs, |d, rem| {
                                    d.child(
                                        div()
                                            .h(px(28.0))
                                            .px(px(9.0))
                                            .rounded(px(9.0))
                                            .bg(t.accent_pink.opacity(0.18))
                                            .flex()
                                            .items_center()
                                            .gap(px(5.0))
                                            .font_family(t.font_mono)
                                            .text_size(px(11.0))
                                            .text_color(t.accent_pink)
                                            .child(miuix_icon(MiuixIcon::Moon, 12.0, t.accent_pink))
                                            .child(format!("定时 {}", format_time(rem as f64))),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .id("listen-back-video")
                                .h(px(32.0))
                                .px(px(13.0))
                                .rounded(px(10.0))
                                .bg(t.bg_elevated)
                                .hover(|s| s.bg(t.bg_card_hover))
                                .active(|s| s.opacity(0.84))
                                .flex()
                                .items_center()
                                .gap(px(6.0))
                                .text_size(px(12.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(t.text_primary)
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    let resume_pos = this.mpv_snap.position_sec;
                                    this.mpv.set_audio_only(false);
                                    if let Some(bv) = this.current_bvid.clone() {
                                        let cid = this
                                            .episodes
                                            .get(this.current_episode)
                                            .map(|e| e.cid)
                                            .or_else(|| this.video_detail.as_ref().map(|d| d.cid))
                                            .unwrap_or(0);
                                        this.open_bili_video_at(bv, cid, resume_pos, cx);
                                    } else if this.mpv_snap.has_media {
                                        this.navigate(Route::Player, cx);
                                    } else {
                                        this.show_toast("已恢复视频解码模式", cx);
                                    }
                                }))
                                .child(miuix_icon(MiuixIcon::Theater, 14.0, t.text_primary))
                                .child("切回视频播放"),
                        ),
                )
                // Center: Cover disc + title + 24-band live audio level visualizer
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(16.0))
                        .child(
                            div()
                                .w(px(210.0))
                                .h(px(210.0))
                                .rounded(px(22.0))
                                .overflow_hidden()
                                .bg(t.bg_elevated)
                                .border_1()
                                .border_color(t.border_subtle)
                                .shadow_xl()
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(match cover_opt {
                                    Some(h) => img(h)
                                        .w_full()
                                        .h_full()
                                        .rounded(px(20.0))
                                        .object_fit(ObjectFit::Cover)
                                        .into_any_element(),
                                    None => miuix_icon(MiuixIcon::Headphones, 56.0, t.accent_blue)
                                        .into_any_element(),
                                }),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .items_center()
                                .gap(px(4.0))
                                .max_w(px(560.0))
                                .child(
                                    div()
                                        .text_size(px(19.0))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(t.text_primary)
                                        .child(title),
                                )
                                .child(
                                    div()
                                        .text_size(px(13.0))
                                        .text_color(t.text_secondary)
                                        .child(up_name),
                                ),
                        )
                        // 24-band live EQ level bars
                        .child(
                            div()
                                .h(px(46.0))
                                .flex()
                                .items_end()
                                .justify_center()
                                .gap(px(5.0))
                                .children(app.mpv_snap.level_bars.iter().map(|&v| {
                                    let h = (6.0 + v.clamp(0.0, 1.0) * 38.0).min(44.0);
                                    div()
                                        .w(px(6.0))
                                        .h(px(h))
                                        .rounded(px(3.0))
                                        .bg(linear_gradient(
                                            180.0,
                                            linear_color_stop(t.accent_cyan, 0.0),
                                            linear_color_stop(t.accent_blue, 1.0),
                                        ))
                                })),
                        ),
                )
                // Bottom: Progress scrubber + transport buttons + speed/volume/sleep timer
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(14.0))
                        // Scrubber bar
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(6.0))
                                .child(
                                    div()
                                        .id("listen-progress")
                                        .relative()
                                        .w_full()
                                        .h(px(16.0))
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
                                                            *listen_bounds.lock() = (bx, bw);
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
                                                let (bar_x, bar_w) =
                                                    *this.listen_bar_bounds.lock();
                                                let x: f32 = ev.position.x.into();
                                                let r = ((x - bar_x) / bar_w.max(1.0))
                                                    .clamp(0.0, 1.0);
                                                this.seek_ratio(r as f64, cx);
                                            }),
                                        )
                                        .on_mouse_move(cx.listener(
                                            |this, ev: &MouseMoveEvent, _, cx| {
                                                if ev.pressed_button == Some(MouseButton::Left) {
                                                    let (bar_x, bar_w) =
                                                        *this.listen_bar_bounds.lock();
                                                    let x: f32 = ev.position.x.into();
                                                    let r = ((x - bar_x) / bar_w.max(1.0))
                                                        .clamp(0.0, 1.0);
                                                    this.seek_ratio(r as f64, cx);
                                                }
                                            },
                                        ))
                                        .child(
                                            div()
                                                .w_full()
                                                .h(px(7.0))
                                                .rounded_full()
                                                .bg(t.bg_elevated)
                                                .overflow_hidden()
                                                .child(
                                                    div()
                                                        .h_full()
                                                        .w(relative(ratio))
                                                        .rounded_full()
                                                        .bg(t.accent_blue),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .absolute()
                                                .left(relative(ratio.clamp(0.005, 0.992)))
                                                .ml(px(-6.0))
                                                .w(px(12.0))
                                                .h(px(12.0))
                                                .rounded_full()
                                                .bg(rgb(0xFFFFFF))
                                                .border_2()
                                                .border_color(t.accent_blue)
                                                .shadow_sm(),
                                        ),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .font_family(t.font_mono)
                                        .text_size(px(11.5))
                                        .text_color(t.text_muted)
                                        .child(format_time(pos))
                                        .child(format_time(dur)),
                                ),
                        )
                        // Primary Transport Row
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_center()
                                .gap(px(14.0))
                                .child(listen_round_btn(
                                    "listen-prev",
                                    MiuixIcon::SkipPrev,
                                    t,
                                    cx.listener(|this, _, _, cx| {
                                        this.listen_play_prev(cx);
                                    }),
                                ))
                                .child(listen_pill_btn(
                                    "listen-back15",
                                    "-15s",
                                    t,
                                    cx.listener(|this, _, _, cx| {
                                        this.seek_relative(-15.0, cx);
                                    }),
                                ))
                                .child(
                                    div()
                                        .id("listen-play-pause")
                                        .w(px(58.0))
                                        .h(px(58.0))
                                        .rounded_full()
                                        .bg(t.accent_blue)
                                        .hover(|s| s.opacity(0.92))
                                        .active(|s| s.opacity(0.82))
                                        .shadow_md()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .cursor_pointer()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.toggle_play_pause(cx);
                                        }))
                                        .child(miuix_icon(
                                            if playing {
                                                MiuixIcon::Pause
                                            } else {
                                                MiuixIcon::Play
                                            },
                                            24.0,
                                            rgb(0xFFFFFF),
                                        )),
                                )
                                .child(listen_pill_btn(
                                    "listen-fwd15",
                                    "+15s",
                                    t,
                                    cx.listener(|this, _, _, cx| {
                                        this.seek_relative(15.0, cx);
                                    }),
                                ))
                                .child(listen_round_btn(
                                    "listen-next",
                                    MiuixIcon::SkipNext,
                                    t,
                                    cx.listener(|this, _, _, cx| {
                                        this.listen_play_next(cx);
                                    }),
                                )),
                        )
                        // Speed + Volume + Sleep Timer bar
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap(px(10.0))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(5.0))
                                        .children(speeds.into_iter().map(|spd| {
                                            let active = (app.mpv_snap.speed - spd).abs() < 0.05;
                                            div()
                                                .id(SharedString::from(format!("lspd-{spd}")))
                                                .h(px(26.0))
                                                .px(px(9.0))
                                                .rounded(px(8.0))
                                                .bg(if active {
                                                    t.nav_active_bg
                                                } else {
                                                    t.bg_elevated
                                                })
                                                .font_family(t.font_mono)
                                                .text_size(px(11.0))
                                                .text_color(if active {
                                                    t.nav_active_fg
                                                } else {
                                                    t.text_secondary
                                                })
                                                .flex()
                                                .items_center()
                                                .cursor_pointer()
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.mpv.set_speed(spd);
                                                    this.mpv_snap.speed = spd;
                                                    cx.notify();
                                                }))
                                                .child(format!("{spd:.2}x"))
                                        })),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(5.0))
                                        .child(
                                            div()
                                                .text_size(px(11.0))
                                                .text_color(t.text_muted)
                                                .child("定时："),
                                        )
                                        .children(timers.into_iter().map(|(m, label)| {
                                            let active = (m == 0
                                                && app.listen_sleep_remaining_secs.is_none())
                                                || (m > 0
                                                    && app.listen_sleep_total_mins == m
                                                    && app.listen_sleep_remaining_secs.is_some());
                                            div()
                                                .id(SharedString::from(format!("ltimer-{m}")))
                                                .h(px(26.0))
                                                .px(px(8.0))
                                                .rounded(px(8.0))
                                                .bg(if active {
                                                    t.nav_active_bg
                                                } else {
                                                    t.bg_elevated
                                                })
                                                .text_size(px(11.0))
                                                .text_color(if active {
                                                    t.nav_active_fg
                                                } else {
                                                    t.text_secondary
                                                })
                                                .flex()
                                                .items_center()
                                                .cursor_pointer()
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.listen_set_sleep_timer(m, cx);
                                                }))
                                                .child(label)
                                        })),
                                ),
                        ),
                ),
        )
        // Right: Play Queue panel (auto-seeded from current recommendations / watch later)
        .child(
            miuix_card(t)
                .w(px(330.0))
                .flex_shrink_0()
                .h_full()
                .p(px(14.0))
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(14.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(t.text_primary)
                                .child(format!("播客队列（{}）", app.listen_queue.len())),
                        )
                        .child(
                            div()
                                .id("listen-seed-feed")
                                .px(px(9.0))
                                .py(px(4.0))
                                .rounded(px(8.0))
                                .bg(t.bg_elevated)
                                .hover(|s| s.bg(t.bg_card_hover))
                                .text_size(px(11.0))
                                .text_color(t.text_secondary)
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.seed_listen_queue_from_feed(cx);
                                }))
                                .child("+ 导入推荐"),
                        ),
                )
                .child(div().w_full().h(px(1.0)).bg(t.border_subtle))
                .child(
                    div()
                        .id("listen-queue-scroll")
                        .flex_1()
                        .w_full()
                        .overflow_y_scroll()
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .when(app.listen_queue.is_empty(), |d| {
                            d.child(
                                div()
                                    .p(px(18.0))
                                    .text_size(px(12.5))
                                    .text_color(t.text_muted)
                                    .child("队列为空，点击上方「+ 导入推荐」或在首页卡片右键加入听视频。"),
                            )
                        })
                        .children(app.listen_queue.iter().enumerate().map(|(i, card)| {
                            let active = app.listen_queue_idx == i;
                            let title = card.title.clone();
                            let up = card.up_name.clone();
                            let dur_t = card.duration_text.clone();
                            div()
                                .id(SharedString::from(format!("lqueue-{i}")))
                                .p(px(10.0))
                                .rounded(px(12.0))
                                .bg(if active {
                                    t.nav_active_bg
                                } else {
                                    t.bg_elevated.opacity(0.6)
                                })
                                .hover(|s| s.bg(t.bg_card_hover))
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap(px(8.0))
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.play_listen_queue_idx(i, cx);
                                }))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .flex()
                                        .flex_col()
                                        .gap(px(3.0))
                                        .child(
                                            div()
                                                .max_h(px(34.0))
                                                .overflow_hidden()
                                                .text_size(px(12.0))
                                                .font_weight(if active {
                                                    FontWeight::SEMIBOLD
                                                } else {
                                                    FontWeight::NORMAL
                                                })
                                                .text_color(if active {
                                                    t.nav_active_fg
                                                } else {
                                                    t.text_primary
                                                })
                                                .child(title),
                                        )
                                        .child(
                                            div()
                                                .font_family(t.font_mono)
                                                .text_size(px(10.5))
                                                .text_color(t.text_muted)
                                                .child(format!("{up} · {dur_t}")),
                                        ),
                                )
                                .child(
                                    div()
                                        .id(SharedString::from(format!("lqueue-rm-{i}")))
                                        .w(px(22.0))
                                        .h(px(22.0))
                                        .rounded_full()
                                        .hover(|s| s.bg(t.bg_surface))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .text_size(px(12.0))
                                        .text_color(t.text_muted)
                                        .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                            cx.stop_propagation()
                                        })
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            cx.stop_propagation();
                                            this.remove_listen_queue(i, cx);
                                        }))
                                        .child(miuix_icon(MiuixIcon::Close, 12.0, t.text_muted)),
                                )
                        })),
                ),
        )
}

fn listen_round_btn(
    id: &'static str,
    icon: MiuixIcon,
    t: &crate::theme::MiuixTheme,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .w(px(42.0))
        .h(px(42.0))
        .rounded_full()
        .bg(t.bg_elevated)
        .hover(|s| s.bg(t.bg_card_hover))
        .active(|s| s.opacity(0.82))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .on_click(on_click)
        .child(miuix_icon(icon, 17.5, t.text_primary))
}

fn listen_pill_btn(
    id: &'static str,
    label: &'static str,
    t: &crate::theme::MiuixTheme,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .h(px(36.0))
        .px(px(12.0))
        .rounded_full()
        .bg(t.bg_elevated)
        .hover(|s| s.bg(t.bg_card_hover))
        .flex()
        .items_center()
        .justify_center()
        .font_family(t.font_mono)
        .text_size(px(12.0))
        .text_color(t.text_secondary)
        .cursor_pointer()
        .on_click(on_click)
        .child(label)
}
