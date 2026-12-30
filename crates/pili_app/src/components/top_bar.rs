use gpui::prelude::FluentBuilder;
use gpui::*;

use crate::components::icons::{miuix_icon, MiuixIcon};
use crate::state::{PiliApp, Route};

/// HyperOS 2 Miuix Top Chrome Header + Elastic Segmented Tab Row (`GlassFloatingToolbar` + `GlassTabRow`).
/// Every control inside the 50px bar shares an exact 34px inner height and crisp monochrome vector icons.
pub fn render_content_top_bar(app: &PiliApp, cx: &mut Context<PiliApp>) -> impl IntoElement {
    let t = &app.theme;
    let is_login = app.user.is_login;
    let avatar_img = app.user_avatar.clone();
    let initial: SharedString = if is_login {
        app.user
            .uname
            .chars()
            .next()
            .map(|c| c.to_string())
            .unwrap_or_else(|| "U".into())
            .into()
    } else {
        "登".into()
    };

    let show_segmented_tabs = matches!(
        app.route,
        Route::Home | Route::Popular | Route::Bangumi | Route::Live | Route::Weekly
    );

    let tabs: [(Route, &'static str); 5] = [
        (Route::Home, "推荐"),
        (Route::Popular, "热门"),
        (Route::Weekly, "每周必看"),
        (Route::Bangumi, "番剧"),
        (Route::Live, "直播"),
    ];

    // HyperOS 2 dual-edge elastic capsule glide across the 5 browse tabs!
    let lead = app.anims.top_tab_idx.value.clamp(-0.2, 4.2);
    let trail = app.anims.top_tab_trail.value.clamp(-0.2, 4.2);
    let tab_w = 82.0f32;
    let tab_gap = 4.0f32;
    let tab_pitch = tab_w + tab_gap;
    let pill_left = 4.0 + lead.min(trail) * tab_pitch;
    let pill_w = (tab_w + (lead - trail).abs() * tab_pitch).clamp(tab_w, tab_w * 2.5);

    div()
        .w_full()
        .px(px(16.0))
        .pt(px(12.0))
        .pb(px(4.0))
        .flex()
        .flex_col()
        .gap(px(10.0))
        // Row 1: Unified 50px Miuix Header Capsule (all children exact 34px height, 8px inset)
        .child(
            div()
                .w_full()
                .h(px(50.0))
                .px(px(8.0))
                .rounded(px(18.0))
                .bg(t.bg_surface)
                .border_1()
                .border_color(t.border_subtle)
                .flex()
                .items_center()
                .gap(px(8.0))
                // Avatar (34x34)
                .child(
                    div()
                        .id("topbar-avatar")
                        .relative()
                        .w(px(34.0))
                        .h(px(34.0))
                        .flex_shrink_0()
                        .rounded_full()
                        .overflow_hidden()
                        .bg(if is_login {
                            t.accent_blue_soft
                        } else {
                            t.bg_elevated
                        })
                        .border_1()
                        .border_color(if is_login {
                            t.accent_blue
                        } else {
                            t.border_subtle
                        })
                        .active(|s| s.opacity(0.84))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.open_login_modal(cx);
                        }))
                        .child(match avatar_img {
                            Some(av) => img(av)
                                .w_full()
                                .h_full()
                                .rounded_full()
                                .object_fit(ObjectFit::Cover)
                                .into_any_element(),
                            None => div()
                                .text_size(px(12.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(if is_login {
                                    t.accent_blue
                                } else {
                                    t.text_secondary
                                })
                                .child(initial)
                                .into_any_element(),
                        }),
                )
                // Search Bar (34px height, 11px Miuix compact corner radius — no bloated sausage!)
                .child(
                    div()
                        .id("global-search-bar")
                        .flex_1()
                        .h(px(34.0))
                        .px(px(13.0))
                        .rounded(px(11.0))
                        .bg(t.bg_card)
                        .border_1()
                        .border_color(t.border_subtle)
                        .hover(|s| s.border_color(t.accent_blue.opacity(0.60)))
                        .active(|s| s.bg(t.bg_elevated))
                        .flex()
                        .items_center()
                        .justify_between()
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_command_palette(window, cx);
                        }))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .child(miuix_icon(MiuixIcon::Search, 14.5, t.text_muted))
                                .child(
                                    div()
                                        .text_size(px(12.5))
                                        .text_color(if app.search_query.is_empty() {
                                            t.text_muted
                                        } else {
                                            t.text_primary
                                        })
                                        .child(if app.search_query.is_empty() {
                                            "搜索视频、UP 主或粘贴 BV 号直达...".to_string()
                                        } else {
                                            app.search_query.clone()
                                        }),
                                ),
                        )
                        .child(
                            div()
                                .px(px(7.0))
                                .py(px(1.5))
                                .rounded(px(6.0))
                                .bg(t.bg_elevated)
                                .font_family(t.font_mono)
                                .text_size(px(10.0))
                                .text_color(t.text_muted)
                                .child("Ctrl+K"),
                        ),
                )
                // Open Local Video button (34x34, 11px Miuix squircle radius)
                .child(
                    div()
                        .id("topbar-open-local")
                        .w(px(34.0))
                        .h(px(34.0))
                        .flex_shrink_0()
                        .rounded(px(11.0))
                        .bg(t.bg_card)
                        .border_1()
                        .border_color(t.border_subtle)
                        .hover(|s| s.bg(t.bg_card_hover).border_color(t.border_glass))
                        .active(|s| s.bg(t.bg_elevated))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.open_local_file_dialog(cx);
                        }))
                        .child(miuix_icon(MiuixIcon::Folder, 15.5, t.text_secondary)),
                )
                // Settings button (34x34, 11px Miuix squircle radius)
                .child(
                    div()
                        .id("topbar-settings")
                        .w(px(34.0))
                        .h(px(34.0))
                        .flex_shrink_0()
                        .rounded(px(11.0))
                        .bg(if app.route == Route::Settings {
                            t.nav_active_bg
                        } else {
                            t.bg_card
                        })
                        .border_1()
                        .border_color(if app.route == Route::Settings {
                            t.accent_blue
                        } else {
                            t.border_subtle
                        })
                        .hover(|s| s.bg(t.bg_card_hover).border_color(t.border_glass))
                        .active(|s| s.bg(t.bg_elevated))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.navigate(Route::Settings, cx);
                        }))
                        .child(miuix_icon(
                            MiuixIcon::Settings,
                            16.0,
                            if app.route == Route::Settings {
                                t.nav_active_fg
                            } else {
                                t.text_secondary
                            },
                        )),
                ),
        )
        // Row 2: Centered Miuix TabRowWithContour (`height=38px, contourPadding=4px, radius=13/9.5px`)
        .when(show_segmented_tabs, |d| {
            d.child(
                div().w_full().flex().justify_center().child(
                    div()
                        .relative()
                        .h(px(38.0))
                        .p(px(4.0))
                        .rounded(px(13.5))
                        .bg(t.bg_surface)
                        .border_1()
                        .border_color(t.border_subtle)
                        .flex()
                        .items_center()
                        .gap(px(tab_gap))
                        // Animated HyperOS elastic indicator pill
                        .child(
                            div()
                                .absolute()
                                .top(px(4.0))
                                .bottom(px(4.0))
                                .left(px(pill_left))
                                .w(px(pill_w))
                                .rounded(px(9.5))
                                .bg(t.nav_active_bg),
                        )
                        .children(tabs.into_iter().map(|(route, label)| {
                            let active = app.route == route;
                            div()
                                .id(SharedString::from(format!("seg-tab-{label}")))
                                .relative()
                                .w(px(tab_w))
                                .h(px(30.0))
                                .rounded(px(9.5))
                                .hover(move |s| {
                                    if active {
                                        s
                                    } else {
                                        s.bg(t.bg_card_hover.opacity(0.55))
                                    }
                                })
                                .active(|s| s.opacity(0.84))
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_size(px(12.5))
                                .font_weight(if active {
                                    FontWeight::SEMIBOLD
                                } else {
                                    FontWeight::NORMAL
                                })
                                .text_color(if active {
                                    t.nav_active_fg
                                } else {
                                    t.text_secondary
                                })
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.navigate(route, cx);
                                }))
                                .child(label)
                        })),
                ),
            )
        })
}
