use gpui::prelude::FluentBuilder;
use gpui::*;

use crate::components::icons::{miuix_icon, MiuixIcon};
use crate::state::{PiliApp, Route};

/// Ultra-minimal 38px BiliPai-inspired Windows frameless titlebar:
/// Left: Brand badge + name (+ subtle back arrow when nested)
/// Center: Full-width draggable whitespace
/// Right: Minimize / Maximize / Close (supports close-to-tray!)
pub fn render_titlebar(app: &PiliApp, cx: &mut Context<PiliApp>) -> impl IntoElement {
    let t = &app.theme;
    let can_back = !app.nav_history.is_empty();
    let show_back_inline = can_back
        && matches!(
            app.route,
            Route::Player | Route::UpSpace | Route::Settings | Route::Messages
        );

    div()
        .w_full()
        .h(px(38.0))
        .px(px(14.0))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        // Left cluster: minimal brand logo + title + optional back arrow
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(
                    div()
                        .id("brand-home")
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .px(px(4.0))
                        .py(px(3.0))
                        .rounded(px(8.0))
                        .cursor_pointer()
                        .hover(|s| s.bg(t.bg_card_hover.opacity(0.6)))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.navigate(Route::Home, cx);
                        }))
                        .child(
                            div()
                                .w(px(22.0))
                                .h(px(22.0))
                                .rounded(px(6.5))
                                .bg(linear_gradient(
                                    135.0,
                                    linear_color_stop(rgb(0x35A8FF), 0.0),
                                    linear_color_stop(t.accent_blue, 0.72),
                                ))
                                .border_1()
                                .border_color(rgba(0xFFFFFF2E))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(
                                    canvas(
                                        |_, _, _| {},
                                        |bounds, _, window, _| {
                                            paint_bilipaw_brand_mark(bounds, window);
                                        },
                                    )
                                    .size_full(),
                                ),
                        )
                        .child(
                            div()
                                .text_size(px(13.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(t.text_primary)
                                .child("BiliPaw"),
                        ),
                )
                .when(show_back_inline, |d| {
                    d.child(
                        div()
                            .id("nav-back")
                            .w(px(26.0))
                            .h(px(26.0))
                            .rounded(px(8.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .hover(|s| s.bg(t.bg_card_hover))
                            .active(|s| s.bg(t.bg_elevated))
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| this.go_back(cx)))
                            .child(miuix_icon(MiuixIcon::ChevronLeft, 14.0, t.text_secondary)),
                    )
                    .when(!app.nav_forward.is_empty(), |d2| {
                        d2.child(
                            div()
                                .id("nav-fwd")
                                .w(px(26.0))
                                .h(px(26.0))
                                .rounded(px(8.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .hover(|s| s.bg(t.bg_card_hover))
                                .active(|s| s.bg(t.bg_elevated))
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| this.go_forward(cx)))
                                .child(miuix_icon(MiuixIcon::ChevronRight, 14.0, t.text_secondary)),
                        )
                    })
                }),
        )
        // Center full-width native draggable region
        .child(
            div()
                .flex_1()
                .h_full()
                .window_control_area(WindowControlArea::Drag),
        )
        // Right cluster: crisp vector Windows caption buttons
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(2.0))
                .child(
                    div()
                        .id("win-min")
                        .w(px(34.0))
                        .h(px(28.0))
                        .rounded(px(8.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .hover(|s| s.bg(t.bg_card_hover))
                        .active(|s| s.bg(t.bg_elevated))
                        .window_control_area(WindowControlArea::Min)
                        .cursor_pointer()
                        .on_click(|_, window, _| window.minimize_window())
                        .child(miuix_icon(MiuixIcon::WinMin, 13.0, t.text_secondary)),
                )
                .child(
                    div()
                        .id("win-max")
                        .w(px(34.0))
                        .h(px(28.0))
                        .rounded(px(8.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .hover(|s| s.bg(t.bg_card_hover))
                        .active(|s| s.bg(t.bg_elevated))
                        .window_control_area(WindowControlArea::Max)
                        .cursor_pointer()
                        .on_click(|_, window, _| window.zoom_window())
                        .child(miuix_icon(MiuixIcon::WinMax, 13.0, t.text_secondary)),
                )
                .child(
                    div()
                        .id("win-close")
                        .w(px(34.0))
                        .h(px(28.0))
                        .rounded(px(8.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .hover(|s| s.bg(rgb(0xE94634)))
                        .active(|s| s.bg(rgb(0xC93626)))
                        .window_control_area(WindowControlArea::Close)
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, window, _| {
                            if this.close_to_tray {
                                crate::win_native::hide_main_window();
                            } else {
                                crate::win_native::shutdown_tray();
                                window.remove_window();
                            }
                        }))
                        .child(miuix_icon(MiuixIcon::Close, 13.5, t.text_secondary)),
                ),
        )
}

/// Crisp vector BiliPaw paw emblem rendered inside the 22x22px titlebar brand squircle.
fn paint_bilipaw_brand_mark(bounds: Bounds<Pixels>, window: &mut Window) {
    let w: f32 = bounds.size.width.into();
    let h: f32 = bounds.size.height.into();
    let x0: f32 = bounds.origin.x.into();
    let y0: f32 = bounds.origin.y.into();
    let white: Hsla = rgb(0xFFFFFF).into();

    let mut dot = |cx: f32, cy: f32, rx: f32, ry: f32| {
        window.paint_quad(PaintQuad {
            bounds: Bounds {
                origin: point(px(x0 + cx * w - rx * w), px(y0 + cy * h - ry * h)),
                size: size(px(rx * 2.0 * w), px(ry * 2.0 * h)),
            },
            corner_radii: Corners::all(px(rx.max(ry) * w)),
            background: white.into(),
            border_widths: Edges::default(),
            border_color: Hsla::transparent_black(),
            border_style: BorderStyle::Solid,
        });
    };
    // 4 cute paw toe beans
    dot(0.27, 0.42, 0.085, 0.105);
    dot(0.42, 0.30, 0.088, 0.112);
    dot(0.58, 0.30, 0.088, 0.112);
    dot(0.73, 0.42, 0.085, 0.105);
    // Main central paw pad
    dot(0.50, 0.64, 0.23, 0.18);
}
