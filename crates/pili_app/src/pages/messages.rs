use gpui::prelude::FluentBuilder;
use gpui::*;

use crate::components::icons::{miuix_icon, MiuixIcon};
use crate::components::miuix::{miuix_card, miuix_chip};
use crate::state::PiliApp;

/// M5-C Message Center & Private DM Inbox Page (Replies / @Mentions / Likes / DM sessions).
pub fn render_messages_page(app: &PiliApp, cx: &mut Context<PiliApp>) -> impl IntoElement {
    let t = &app.theme;
    let tabs: [(&'static str, &'static str); 4] = [
        ("reply", "回复我的"),
        ("at", "@ 我的"),
        ("like", "收到的赞"),
        ("dm", "私信会话"),
    ];

    div()
        .id("messages-scroll")
        .flex_1()
        .min_w_0()
        .h_full()
        .overflow_y_scroll()
        .px(px(18.0))
        .pb(px(28.0))
        .pt(px(8.0))
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(
            miuix_card(t)
                .px(px(18.0))
                .py(px(14.0))
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(3.0))
                        .child(
                            div()
                                .text_size(px(16.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(t.text_primary)
                                .child("消息中心"),
                        )
                        .child(
                            div()
                                .text_size(px(12.0))
                                .text_color(t.text_muted)
                                .child(if app.user.is_login {
                                    format!(
                                        "未读总计 {} 条（回复 {} · @ {} · 赞 {} · 系统 {}）",
                                        app.unread_msg_count,
                                        app.msg_unread.reply,
                                        app.msg_unread.at,
                                        app.msg_unread.like,
                                        app.msg_unread.sys_msg
                                    )
                                } else {
                                    "请先扫码登录后查看实时消息与私信会话".to_string()
                                }),
                        ),
                )
                .child(
                    div()
                        .id("msg-refresh-btn")
                        .h(px(34.0))
                        .px(px(14.0))
                        .rounded(px(11.0))
                        .bg(t.nav_active_bg)
                        .hover(|s| s.opacity(0.88))
                        .active(|s| s.opacity(0.78))
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .text_size(px(12.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.nav_active_fg)
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            if this.user.is_login {
                                this.refresh_msg_unread(cx);
                                this.load_messages(this.messages_tab, cx);
                            } else {
                                this.open_login_modal(cx);
                            }
                        }))
                        .child(miuix_icon(
                            if !app.user.is_login {
                                MiuixIcon::QrCode
                            } else {
                                MiuixIcon::Refresh
                            },
                            13.5,
                            t.nav_active_fg,
                        ))
                        .child(if !app.user.is_login {
                            "去扫码登录"
                        } else if app.messages_loading {
                            "加载中..."
                        } else {
                            "刷新消息"
                        }),
                ),
        )
        // Standardized Miuix Category Filter Chips (`h=30px, rounded=10px`)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .children(tabs.into_iter().map(|(key, label)| {
                    let active = app.messages_tab == key;
                    miuix_chip(
                        SharedString::from(format!("msg-tab-{key}")),
                        None,
                        label,
                        active,
                        false,
                        t,
                        cx.listener(move |this, _, _, cx| {
                            this.set_messages_tab(key, cx);
                        }),
                    )
                })),
        )
        .when_some(app.messages_error.clone(), |d, err| {
            d.child(
                miuix_card(t)
                    .px(px(16.0))
                    .py(px(12.0))
                    .text_size(px(12.5))
                    .text_color(rgb(0xFB7185))
                    .child(err),
            )
        })
        // Message List
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .when(app.messages_items.is_empty() && app.messages_error.is_none(), |d| {
                    d.child(
                        miuix_card(t)
                            .p(px(28.0))
                            .text_size(px(13.0))
                            .text_color(t.text_muted)
                            .child(if app.messages_loading {
                                "正在拉取消息..."
                            } else {
                                "暂无此类消息记录"
                            }),
                    )
                })
                .children(app.messages_items.iter().enumerate().map(|(i, item)| {
                    let bvid = item.bvid.clone();
                    miuix_card(t)
                        .id(SharedString::from(format!("msg-row-{i}")))
                        .p(px(14.0))
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .when(bvid.is_some(), |d| {
                            d.cursor_pointer().hover(|s| s.bg(t.bg_card_hover))
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(bv) = bvid.clone() {
                                this.open_bili_video_fast(bv, 0, cx);
                            }
                        }))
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
                                                .text_size(px(13.0))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(t.text_primary)
                                                .child(item.sender.clone()),
                                        )
                                        .when(!item.title.is_empty(), |d| {
                                            d.child(
                                                div()
                                                    .px(px(7.0))
                                                    .py(px(1.5))
                                                    .rounded(px(6.0))
                                                    .bg(t.bg_elevated)
                                                    .text_size(px(10.5))
                                                    .text_color(t.text_muted)
                                                    .child(item.title.clone()),
                                            )
                                        }),
                                )
                                .child(
                                    div()
                                        .font_family(t.font_mono)
                                        .text_size(px(11.0))
                                        .text_color(t.text_muted)
                                        .child(item.time_text.clone()),
                                ),
                        )
                        .child(
                            div()
                                .text_size(px(12.5))
                                .line_height(px(18.0))
                                .text_color(t.text_secondary)
                                .child(item.preview.clone()),
                        )
                })),
        )
}
