use gpui::prelude::FluentBuilder;
use gpui::*;

use crate::components::icons::{miuix_icon, MiuixIcon};
use crate::state::{LibraryTab, PiliApp, Route};
use crate::theme::NavLayout;

/// Adaptive HyperOS 2 Miuix Navigation Rail & Bottom Dock (`GlassNavigationRail` + `GlassMotion.navIndicator`).
/// Features dual-edge elastic capsule indicator glide, collapsible width, and monochrome vector symbols.
pub fn render_nav_rail(app: &PiliApp, cx: &mut Context<PiliApp>) -> impl IntoElement {
    match app.nav_layout {
        NavLayout::Bottom => render_bottom_dock(app, cx).into_any_element(),
        NavLayout::Left | NavLayout::Right => render_side_rail(app, cx).into_any_element(),
    }
}

fn nav_entries() -> [(Route, MiuixIcon, &'static str); 6] {
    [
        (Route::Home, MiuixIcon::Home, "推荐"),
        (Route::Dynamic, MiuixIcon::Dynamic, "动态"),
        (Route::Library, MiuixIcon::History, "历史"),
        (Route::Listen, MiuixIcon::Headphones, "听视频"),
        (Route::Download, MiuixIcon::Download, "离线"),
        (Route::Messages, MiuixIcon::Message, "消息"),
    ]
}

fn is_route_active(current: Route, item: Route) -> bool {
    match item {
        Route::Home => matches!(
            current,
            Route::Home
                | Route::Popular
                | Route::Bangumi
                | Route::Live
                | Route::Player
                | Route::Weekly
        ),
        other => current == other,
    }
}

fn render_side_rail(app: &PiliApp, cx: &mut Context<PiliApp>) -> impl IntoElement {
    let t = &app.theme;
    let current = app.route;
    let anim_w = app.anims.nav_rail_width.value.clamp(64.0, 180.0);
    let collapsed = anim_w < 112.0;
    let is_right = app.nav_layout == NavLayout::Right;

    // HyperOS 2 `GlassMotion.navIndicator()` + `navIndicatorTrail()` dual-edge elastic capsule!
    let has_rail_sel = current.rail_index().is_some();
    let lead = app.anims.nav_pill_idx.value.clamp(-0.25, 5.25);
    let trail = app.anims.nav_pill_trail.value.clamp(-0.25, 5.25);
    let row_pitch = 46.0f32; // 42px item height + 4px gap
    let pill_top = lead.min(trail) * row_pitch;
    let pill_h = (42.0 + (lead - trail).abs() * row_pitch).clamp(42.0, 140.0);

    div()
        .w(px(anim_w))
        .flex_shrink_0()
        .h_full()
        .overflow_hidden()
        .when(!is_right, |d| d.ml(px(12.0)))
        .when(is_right, |d| d.mr(px(12.0)))
        .mb(px(12.0))
        .py(px(12.0))
        .px(px(if collapsed { 8.0 } else { 10.0 }))
        .rounded(px(18.0))
        .bg(t.bg_surface)
        .border_1()
        .border_color(t.border_subtle)
        .flex()
        .flex_col()
        .justify_between()
        // Top: collapse toggle + primary navigation items with elastic sliding indicator
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(
                    div()
                        .w_full()
                        .flex()
                        .items_center()
                        .when(collapsed, |d| d.justify_center())
                        .when(!collapsed, |d| d.justify_between().px(px(6.0)))
                        .child(
                            div()
                                .id("rail-collapse-btn")
                                .w(px(34.0))
                                .h(px(32.0))
                                .rounded(px(10.0))
                                .hover(|s| s.bg(t.bg_card_hover))
                                .active(|s| s.bg(t.bg_elevated))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.toggle_nav_collapsed(cx);
                                }))
                                .child(miuix_icon(MiuixIcon::Sidebar, 15.5, t.text_secondary)),
                        )
                        .when(!collapsed, |d| {
                            d.child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(t.text_muted)
                                    .child(if crate::theme::is_portable_mode() {
                                        "便携版"
                                    } else {
                                        "导航"
                                    }),
                            )
                        }),
                )
                .child(
                    div()
                        .relative()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        // Animated HyperOS elastic sliding capsule indicator
                        .when(has_rail_sel, |d| {
                            d.child(
                                div()
                                    .absolute()
                                    .left_0()
                                    .right_0()
                                    .top(px(pill_top))
                                    .h(px(pill_h))
                                    .rounded(px(13.0))
                                    .bg(t.nav_active_bg),
                            )
                        })
                        .children(nav_entries().into_iter().map(|(route, icon, label)| {
                            let active = is_route_active(current, route);
                            let fg = if active {
                                t.nav_active_fg
                            } else {
                                t.text_secondary
                            };
                            let unread = if route == Route::Messages {
                                app.unread_msg_count
                            } else {
                                0
                            };

                            div()
                                .id(SharedString::from(format!("rail-{label}")))
                                .relative()
                                .w_full()
                                .h(px(42.0))
                                .px(px(if collapsed { 0.0 } else { 14.0 }))
                                .rounded(px(13.0))
                                .hover(move |s| {
                                    if active {
                                        s
                                    } else {
                                        s.bg(t.bg_card_hover.opacity(0.65))
                                    }
                                })
                                .active(|s| s.opacity(0.82))
                                .flex()
                                .items_center()
                                .when(collapsed, |d| d.justify_center())
                                .when(!collapsed, |d| d.gap(px(12.0)))
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if route == Route::Library {
                                        this.library_tab = LibraryTab::History;
                                    }
                                    this.navigate(route, cx);
                                }))
                                .child(
                                    div()
                                        .w(px(20.0))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .child(miuix_icon(icon, 17.0, fg)),
                                )
                                .when(!collapsed, |d| {
                                    d.child(
                                        div()
                                            .flex_1()
                                            .text_size(px(13.5))
                                            .font_weight(if active {
                                                FontWeight::SEMIBOLD
                                            } else {
                                                FontWeight::NORMAL
                                            })
                                            .text_color(fg)
                                            .child(label),
                                    )
                                })
                                .when(unread > 0, |d| {
                                    d.child(
                                        div()
                                            .px(px(6.0))
                                            .py(px(1.0))
                                            .rounded_full()
                                            .bg(t.accent_pink)
                                            .font_family(t.font_mono)
                                            .text_size(px(10.0))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(0xFFFFFF))
                                            .child(if unread > 99 {
                                                "99+".into()
                                            } else {
                                                format!("{unread}")
                                            }),
                                    )
                                })
                        })),
                ),
        )
        // Bottom: theme switch + dock layout cycle
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    div()
                        .id("rail-theme-quick")
                        .w_full()
                        .h(px(36.0))
                        .px(px(if collapsed { 0.0 } else { 14.0 }))
                        .rounded(px(11.0))
                        .hover(|s| s.bg(t.bg_card_hover.opacity(0.75)))
                        .active(|s| s.bg(t.bg_elevated))
                        .flex()
                        .items_center()
                        .when(collapsed, |d| d.justify_center())
                        .when(!collapsed, |d| d.gap(px(11.0)))
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.toggle_theme(cx);
                        }))
                        .child(miuix_icon(
                            if t.is_dark {
                                MiuixIcon::Moon
                            } else {
                                MiuixIcon::Sun
                            },
                            15.5,
                            t.text_secondary,
                        ))
                        .when(!collapsed, |d| {
                            d.child(
                                div()
                                    .text_size(px(12.5))
                                    .text_color(t.text_secondary)
                                    .child(if t.is_dark { "深色外观" } else { "浅色外观" }),
                            )
                        }),
                )
                .child(
                    div()
                        .id("rail-dock-cycle")
                        .w_full()
                        .h(px(36.0))
                        .px(px(if collapsed { 0.0 } else { 14.0 }))
                        .rounded(px(11.0))
                        .hover(|s| s.bg(t.bg_card_hover.opacity(0.75)))
                        .active(|s| s.bg(t.bg_elevated))
                        .flex()
                        .items_center()
                        .when(collapsed, |d| d.justify_center())
                        .when(!collapsed, |d| d.gap(px(11.0)))
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            let next = this.nav_layout.next();
                            this.set_nav_layout(next, cx);
                        }))
                        .child(miuix_icon(MiuixIcon::DockSwap, 15.0, t.text_secondary))
                        .when(!collapsed, |d| {
                            d.child(
                                div()
                                    .text_size(px(12.0))
                                    .text_color(t.text_muted)
                                    .child(format!("停靠：{}", app.nav_layout.short_label())),
                            )
                        }),
                ),
        )
}

fn render_bottom_dock(app: &PiliApp, cx: &mut Context<PiliApp>) -> impl IntoElement {
    let t = &app.theme;
    let current = app.route;
    let has_rail_sel = current.rail_index().is_some();
    let lead = app.anims.nav_pill_idx.value.clamp(-0.25, 5.25);
    let trail = app.anims.nav_pill_trail.value.clamp(-0.25, 5.25);
    let item_w = 88.0f32;
    let item_gap = 4.0f32;
    let pitch = item_w + item_gap;
    let pill_left = lead.min(trail) * pitch;
    let pill_w = (item_w + (lead - trail).abs() * pitch).clamp(item_w, item_w * 2.8);

    div()
        .w_full()
        .pb(px(12.0))
        .flex()
        .justify_center()
        .child(
            div()
                .h(px(52.0))
                .px(px(8.0))
                .rounded(px(26.0))
                .bg(t.bg_surface)
                .border_1()
                .border_color(t.border_subtle)
                .shadow_lg()
                .flex()
                .items_center()
                .gap(px(4.0))
                .child(
                    div()
                        .relative()
                        .flex()
                        .items_center()
                        .gap(px(item_gap))
                        .when(has_rail_sel, |d| {
                            d.child(
                                div()
                                    .absolute()
                                    .top_0()
                                    .bottom_0()
                                    .left(px(pill_left))
                                    .w(px(pill_w))
                                    .rounded(px(18.0))
                                    .bg(t.nav_active_bg),
                            )
                        })
                        .children(nav_entries().into_iter().map(|(route, icon, label)| {
                            let active = is_route_active(current, route);
                            let fg = if active {
                                t.nav_active_fg
                            } else {
                                t.text_secondary
                            };
                            let unread = if route == Route::Messages {
                                app.unread_msg_count
                            } else {
                                0
                            };
                            div()
                                .id(SharedString::from(format!("dock-{label}")))
                                .relative()
                                .w(px(item_w))
                                .h(px(38.0))
                                .rounded(px(18.0))
                                .hover(move |s| {
                                    if active {
                                        s
                                    } else {
                                        s.bg(t.bg_card_hover.opacity(0.65))
                                    }
                                })
                                .active(|s| s.opacity(0.82))
                                .flex()
                                .items_center()
                                .justify_center()
                                .gap(px(6.0))
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if route == Route::Library {
                                        this.library_tab = LibraryTab::History;
                                    }
                                    this.navigate(route, cx);
                                }))
                                .child(miuix_icon(icon, 15.0, fg))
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
                                .when(unread > 0, |d| {
                                    d.child(
                                        div()
                                            .px(px(5.0))
                                            .py(px(1.0))
                                            .rounded_full()
                                            .bg(t.accent_pink)
                                            .font_family(t.font_mono)
                                            .text_size(px(9.5))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(0xFFFFFF))
                                            .child(if unread > 99 {
                                                "99+".into()
                                            } else {
                                                format!("{unread}")
                                            }),
                                    )
                                })
                        })),
                )
                .child(div().w(px(1.0)).h(px(22.0)).mx(px(4.0)).bg(t.border_subtle))
                .child(
                    div()
                        .id("dock-cycle-btn")
                        .w(px(36.0))
                        .h(px(36.0))
                        .rounded(px(18.0))
                        .hover(|s| s.bg(t.bg_card_hover))
                        .active(|s| s.bg(t.bg_elevated))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            let next = this.nav_layout.next();
                            this.set_nav_layout(next, cx);
                        }))
                        .child(miuix_icon(MiuixIcon::DockSwap, 14.5, t.text_secondary)),
                ),
        )
}
