use std::f32::consts::{FRAC_PI_2, PI, TAU};

use gpui::*;

/// Monochrome HyperOS 2 / Miuix Geometric Vector Icon System (24x24 normalized grid).
/// Eliminates 100% of Windows 3D color emojis (`Segoe UI Emoji`) and mismatched Unicode glyphs,
/// obeying live `Hsla` theme colors and crisp HiDPI stroke weights.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MiuixIcon {
    // Navigation & Window Chrome
    Home,
    Dynamic,
    History,
    Headphones,
    Download,
    CloudUpload,
    CloudDownload,
    Message,
    Sidebar,
    DockSwap,
    ChevronLeft,
    ChevronRight,
    ChevronUp,
    ChevronDown,
    ArrowLeft,
    WinMin,
    WinMax,
    Close,
    // Top Bar, Search & System
    Search,
    Folder,
    Settings,
    QrCode,
    Sun,
    Moon,
    ThemeHalf,
    Refresh,
    Check,
    // Player & Media Controls
    Play,
    PlaySmall,
    Pause,
    SkipNext,
    SkipPrev,
    VolumeHigh,
    VolumeMute,
    DanmakuOn,
    DanmakuOff,
    Ocr,
    Pip,
    Theater,
    Fullscreen,
    ExitFullscreen,
    // Social, Inspector & Settings
    ThumbUp,
    Coin,
    Star,
    Heart,
    Share,
    Comment,
    Clock,
    Copy,
    User,
    Block,
    Bolt,
    Shield,
    Sparkle,
    Edit,
    Palette,
    Trash,
    Flame,
    Info,
}

/// Renders a crisp GPU-vector monochrome Miuix icon of `size_px` in exact `color`.
pub fn miuix_icon(icon: MiuixIcon, size_px: f32, color: impl Into<Hsla>) -> Div {
    let col: Hsla = color.into();
    div()
        .w(px(size_px))
        .h(px(size_px))
        .flex_shrink_0()
        .child(
            canvas(
                |_, _, _| {},
                move |bounds, _, window, _| {
                    paint_miuix_icon(icon, bounds, col, window);
                },
            )
            .size_full(),
        )
}

struct Grid {
    x0: f32,
    y0: f32,
    scale: f32,
    sw: f32,
    col: Hsla,
}

impl Grid {
    fn new(bounds: Bounds<Pixels>, col: Hsla) -> Self {
        let w: f32 = bounds.size.width.into();
        let h: f32 = bounds.size.height.into();
        let side = w.min(h).max(8.0);
        let x0 = f32::from(bounds.origin.x) + (w - side) * 0.5;
        let y0 = f32::from(bounds.origin.y) + (h - side) * 0.5;
        let scale = side / 24.0;
        let sw = (1.85 * scale).clamp(1.25, 2.4);
        Self {
            x0,
            y0,
            scale,
            sw,
            col,
        }
    }

    #[inline]
    fn pt(&self, gx: f32, gy: f32) -> Point<Pixels> {
        point(px(self.x0 + gx * self.scale), px(self.y0 + gy * self.scale))
    }

    fn stroke_poly(&self, window: &mut Window, pts: &[(f32, f32)], closed: bool) {
        if pts.len() < 2 {
            return;
        }
        let mut b = PathBuilder::stroke(px(self.sw));
        b.move_to(self.pt(pts[0].0, pts[0].1));
        for &(x, y) in &pts[1..] {
            b.line_to(self.pt(x, y));
        }
        if closed {
            b.close();
        }
        if let Ok(p) = b.build() {
            window.paint_path(p, self.col);
        }
    }

    fn stroke_thin(&self, window: &mut Window, pts: &[(f32, f32)], factor: f32, closed: bool) {
        if pts.len() < 2 {
            return;
        }
        let mut b = PathBuilder::stroke(px((self.sw * factor).max(1.1)));
        b.move_to(self.pt(pts[0].0, pts[0].1));
        for &(x, y) in &pts[1..] {
            b.line_to(self.pt(x, y));
        }
        if closed {
            b.close();
        }
        if let Ok(p) = b.build() {
            window.paint_path(p, self.col);
        }
    }

    fn fill_poly(&self, window: &mut Window, pts: &[(f32, f32)]) {
        if pts.len() < 3 {
            return;
        }
        let mut b = PathBuilder::fill();
        b.move_to(self.pt(pts[0].0, pts[0].1));
        for &(x, y) in &pts[1..] {
            b.line_to(self.pt(x, y));
        }
        b.close();
        if let Ok(p) = b.build() {
            window.paint_path(p, self.col);
        }
    }

    fn stroke_arc(
        &self,
        window: &mut Window,
        cx: f32,
        cy: f32,
        r: f32,
        start_rad: f32,
        end_rad: f32,
        steps: usize,
    ) {
        let n = steps.max(6);
        let mut pts = Vec::with_capacity(n + 1);
        for i in 0..=n {
            let t = start_rad + (end_rad - start_rad) * (i as f32 / n as f32);
            pts.push((cx + r * t.cos(), cy + r * t.sin()));
        }
        self.stroke_poly(window, &pts, false);
    }

    fn stroke_circle(&self, window: &mut Window, cx: f32, cy: f32, r: f32) {
        let n = 20usize;
        let mut pts = Vec::with_capacity(n);
        for i in 0..n {
            let t = TAU * (i as f32 / n as f32);
            pts.push((cx + r * t.cos(), cy + r * t.sin()));
        }
        self.stroke_poly(window, &pts, true);
    }

    fn fill_circle(&self, window: &mut Window, cx: f32, cy: f32, r: f32) {
        let d = (r * 2.0 * self.scale).max(1.5);
        let rect = Bounds::new(
            point(
                px(self.x0 + (cx - r) * self.scale),
                px(self.y0 + (cy - r) * self.scale),
            ),
            size(px(d), px(d)),
        );
        window.paint_quad(quad(
            rect,
            Corners::all(px(d * 0.5)),
            self.col,
            Edges::default(),
            Hsla::transparent_black(),
            BorderStyle::default(),
        ));
    }

    fn stroke_rrect(&self, window: &mut Window, x: f32, y: f32, w: f32, h: f32, r: f32) {
        let rect = Bounds::new(
            point(px(self.x0 + x * self.scale), px(self.y0 + y * self.scale)),
            size(px(w * self.scale), px(h * self.scale)),
        );
        window.paint_quad(quad(
            rect,
            Corners::all(px(r * self.scale)),
            Hsla::transparent_black(),
            Edges::all(px(self.sw)),
            self.col,
            BorderStyle::default(),
        ));
    }

    fn fill_rrect(&self, window: &mut Window, x: f32, y: f32, w: f32, h: f32, r: f32) {
        let rect = Bounds::new(
            point(px(self.x0 + x * self.scale), px(self.y0 + y * self.scale)),
            size(px(w * self.scale), px(h * self.scale)),
        );
        window.paint_quad(quad(
            rect,
            Corners::all(px(r * self.scale)),
            self.col,
            Edges::default(),
            Hsla::transparent_black(),
            BorderStyle::default(),
        ));
    }
}

fn paint_miuix_icon(icon: MiuixIcon, bounds: Bounds<Pixels>, col: Hsla, w: &mut Window) {
    let g = Grid::new(bounds, col);
    match icon {
        MiuixIcon::Home => {
            g.stroke_poly(
                w,
                &[(3.5, 10.8), (12.0, 3.8), (20.5, 10.8)],
                false,
            );
            g.stroke_poly(
                w,
                &[(5.6, 9.6), (5.6, 19.8), (18.4, 19.8), (18.4, 9.6)],
                false,
            );
            g.stroke_poly(w, &[(10.0, 19.8), (10.0, 14.5), (14.0, 14.5), (14.0, 19.8)], false);
        }
        MiuixIcon::Dynamic => {
            // HyperOS 4-point rounded star / compass diamond
            let mut pts = Vec::with_capacity(16);
            let anchors = [
                (12.0, 3.0),
                (14.5, 9.5),
                (21.0, 12.0),
                (14.5, 14.5),
                (12.0, 21.0),
                (9.5, 14.5),
                (3.0, 12.0),
                (9.5, 9.5),
            ];
            pts.extend_from_slice(&anchors);
            g.stroke_poly(w, &pts, true);
            g.fill_circle(w, 12.0, 12.0, 1.4);
        }
        MiuixIcon::History => {
            g.stroke_arc(w, 12.0, 12.0, 8.2, -0.75 * PI, 1.08 * PI, 18);
            g.stroke_poly(w, &[(4.0, 5.2), (4.0, 9.6), (8.4, 9.6)], false);
            g.stroke_poly(w, &[(12.0, 7.5), (12.0, 12.2), (15.4, 14.2)], false);
        }
        MiuixIcon::Headphones => {
            g.stroke_arc(w, 12.0, 12.5, 7.8, PI, TAU, 16);
            g.stroke_rrect(w, 3.6, 12.5, 3.8, 6.2, 1.8);
            g.stroke_rrect(w, 16.6, 12.5, 3.8, 6.2, 1.8);
        }
        MiuixIcon::Download => {
            g.stroke_poly(w, &[(12.0, 4.0), (12.0, 15.0)], false);
            g.stroke_poly(w, &[(7.8, 11.2), (12.0, 15.4), (16.2, 11.2)], false);
            g.stroke_poly(w, &[(4.5, 16.8), (4.5, 19.6), (19.5, 19.6), (19.5, 16.8)], false);
        }
        MiuixIcon::CloudUpload => {
            g.stroke_arc(w, 12.0, 11.0, 4.6, PI, TAU, 12);
            g.stroke_poly(w, &[(5.0, 15.5), (7.4, 11.5)], false);
            g.stroke_poly(w, &[(19.0, 15.5), (16.6, 11.5)], false);
            g.stroke_poly(w, &[(12.0, 19.8), (12.0, 12.2)], false);
            g.stroke_poly(w, &[(9.0, 15.0), (12.0, 12.0), (15.0, 15.0)], false);
        }
        MiuixIcon::CloudDownload => {
            g.stroke_arc(w, 12.0, 10.5, 4.6, PI, TAU, 12);
            g.stroke_poly(w, &[(5.0, 15.0), (7.4, 11.0)], false);
            g.stroke_poly(w, &[(19.0, 15.0), (16.6, 11.0)], false);
            g.stroke_poly(w, &[(12.0, 12.0), (12.0, 19.6)], false);
            g.stroke_poly(w, &[(9.0, 16.8), (12.0, 19.8), (15.0, 16.8)], false);
        }
        MiuixIcon::Message => {
            g.stroke_rrect(w, 3.4, 5.2, 17.2, 13.6, 3.0);
            g.stroke_poly(w, &[(4.6, 7.2), (12.0, 12.6), (19.4, 7.2)], false);
        }
        MiuixIcon::Sidebar => {
            g.stroke_rrect(w, 3.4, 4.4, 17.2, 15.2, 3.2);
            g.stroke_poly(w, &[(9.4, 4.8), (9.4, 19.2)], false);
        }
        MiuixIcon::DockSwap => {
            g.stroke_poly(w, &[(4.5, 8.5), (19.5, 8.5)], false);
            g.stroke_poly(w, &[(15.8, 5.4), (19.5, 8.5), (15.8, 11.6)], false);
            g.stroke_poly(w, &[(19.5, 15.5), (4.5, 15.5)], false);
            g.stroke_poly(w, &[(8.2, 12.4), (4.5, 15.5), (8.2, 18.6)], false);
        }
        MiuixIcon::ChevronLeft => {
            g.stroke_poly(w, &[(14.8, 6.2), (9.0, 12.0), (14.8, 17.8)], false);
        }
        MiuixIcon::ChevronRight => {
            g.stroke_poly(w, &[(9.2, 6.2), (15.0, 12.0), (9.2, 17.8)], false);
        }
        MiuixIcon::ChevronUp => {
            g.stroke_poly(w, &[(6.2, 14.8), (12.0, 9.0), (17.8, 14.8)], false);
        }
        MiuixIcon::ChevronDown => {
            g.stroke_poly(w, &[(6.2, 9.2), (12.0, 15.0), (17.8, 9.2)], false);
        }
        MiuixIcon::ArrowLeft => {
            g.stroke_poly(w, &[(19.0, 12.0), (5.2, 12.0)], false);
            g.stroke_poly(w, &[(10.6, 6.6), (5.0, 12.0), (10.6, 17.4)], false);
        }
        MiuixIcon::WinMin => {
            g.stroke_poly(w, &[(6.0, 12.0), (18.0, 12.0)], false);
        }
        MiuixIcon::WinMax => {
            g.stroke_rrect(w, 6.2, 6.2, 11.6, 11.6, 2.0);
        }
        MiuixIcon::Close => {
            g.stroke_poly(w, &[(6.6, 6.6), (17.4, 17.4)], false);
            g.stroke_poly(w, &[(17.4, 6.6), (6.6, 17.4)], false);
        }
        MiuixIcon::Search => {
            g.stroke_circle(w, 10.8, 10.8, 6.3);
            g.stroke_poly(w, &[(15.5, 15.5), (20.0, 20.0)], false);
        }
        MiuixIcon::Folder => {
            g.stroke_poly(
                w,
                &[
                    (3.6, 7.2),
                    (3.6, 18.6),
                    (20.4, 18.6),
                    (20.4, 9.0),
                    (12.2, 9.0),
                    (10.0, 6.2),
                    (3.6, 6.2),
                ],
                true,
            );
        }
        MiuixIcon::Settings => {
            g.stroke_circle(w, 12.0, 12.0, 3.2);
            let n = 12usize;
            let mut gear = Vec::with_capacity(n * 2);
            for i in 0..(n * 2) {
                let r = if i % 2 == 0 { 8.8 } else { 7.0 };
                let a = TAU * (i as f32 / (n * 2) as f32);
                gear.push((12.0 + r * a.cos(), 12.0 + r * a.sin()));
            }
            g.stroke_thin(w, &gear, 0.85, true);
        }
        MiuixIcon::QrCode => {
            g.stroke_rrect(w, 3.8, 3.8, 6.8, 6.8, 1.6);
            g.stroke_rrect(w, 13.4, 3.8, 6.8, 6.8, 1.6);
            g.stroke_rrect(w, 3.8, 13.4, 6.8, 6.8, 1.6);
            g.fill_rrect(w, 13.6, 13.6, 3.0, 3.0, 0.8);
            g.fill_rrect(w, 17.2, 17.2, 3.0, 3.0, 0.8);
            g.fill_rrect(w, 17.2, 13.6, 3.0, 2.2, 0.6);
        }
        MiuixIcon::Sun => {
            g.stroke_circle(w, 12.0, 12.0, 4.2);
            for i in 0..8 {
                let a = (i as f32) * (PI / 4.0);
                g.stroke_poly(
                    w,
                    &[
                        (12.0 + 6.6 * a.cos(), 12.0 + 6.6 * a.sin()),
                        (12.0 + 9.0 * a.cos(), 12.0 + 9.0 * a.sin()),
                    ],
                    false,
                );
            }
        }
        MiuixIcon::Moon => {
            g.stroke_arc(w, 12.5, 12.0, 7.6, 0.32 * PI, 1.48 * PI, 16);
            g.stroke_arc(w, 15.6, 9.4, 6.2, 0.56 * PI, 1.32 * PI, 14);
        }
        MiuixIcon::ThemeHalf => {
            g.stroke_circle(w, 12.0, 12.0, 8.2);
            let mut semi = Vec::with_capacity(14);
            for i in 0..=12 {
                let a = -FRAC_PI_2 + PI * (i as f32 / 12.0);
                semi.push((12.0 + 8.0 * a.cos(), 12.0 + 8.0 * a.sin()));
            }
            g.fill_poly(w, &semi);
        }
        MiuixIcon::Refresh => {
            g.stroke_arc(w, 12.0, 12.0, 7.6, -0.35 * PI, 1.35 * PI, 18);
            g.stroke_poly(w, &[(15.8, 4.6), (19.4, 5.4), (18.4, 9.0)], false);
        }
        MiuixIcon::Check => {
            g.stroke_poly(w, &[(5.2, 12.4), (10.0, 17.2), (19.0, 7.4)], false);
        }
        MiuixIcon::Play => {
            g.fill_poly(w, &[(7.2, 4.8), (19.2, 12.0), (7.2, 19.2)]);
        }
        MiuixIcon::PlaySmall => {
            g.stroke_poly(w, &[(7.5, 5.5), (18.2, 12.0), (7.5, 18.5)], true);
        }
        MiuixIcon::Pause => {
            g.fill_rrect(w, 6.4, 5.0, 3.8, 14.0, 1.4);
            g.fill_rrect(w, 13.8, 5.0, 3.8, 14.0, 1.4);
        }
        MiuixIcon::SkipNext => {
            g.fill_poly(w, &[(5.2, 5.6), (15.4, 12.0), (5.2, 18.4)]);
            g.fill_rrect(w, 16.6, 5.6, 2.4, 12.8, 1.1);
        }
        MiuixIcon::SkipPrev => {
            g.fill_rrect(w, 5.0, 5.6, 2.4, 12.8, 1.1);
            g.fill_poly(w, &[(18.8, 5.6), (8.6, 12.0), (18.8, 18.4)]);
        }
        MiuixIcon::VolumeHigh => {
            g.stroke_poly(
                w,
                &[
                    (4.2, 9.4),
                    (7.8, 9.4),
                    (12.4, 5.4),
                    (12.4, 18.6),
                    (7.8, 14.6),
                    (4.2, 14.6),
                ],
                true,
            );
            g.stroke_arc(w, 13.0, 12.0, 3.6, -0.35 * PI, 0.35 * PI, 10);
            g.stroke_arc(w, 13.0, 12.0, 6.8, -0.38 * PI, 0.38 * PI, 12);
        }
        MiuixIcon::VolumeMute => {
            g.stroke_poly(
                w,
                &[
                    (4.2, 9.4),
                    (7.8, 9.4),
                    (12.4, 5.4),
                    (12.4, 18.6),
                    (7.8, 14.6),
                    (4.2, 14.6),
                ],
                true,
            );
            g.stroke_poly(w, &[(15.6, 9.4), (20.2, 14.6)], false);
            g.stroke_poly(w, &[(20.2, 9.4), (15.6, 14.6)], false);
        }
        MiuixIcon::DanmakuOn => {
            g.stroke_rrect(w, 3.2, 4.8, 17.6, 14.4, 3.2);
            g.stroke_poly(w, &[(7.0, 9.4), (13.2, 9.4)], false);
            g.stroke_poly(w, &[(15.4, 9.4), (17.2, 9.4)], false);
            g.stroke_poly(w, &[(8.8, 14.2), (16.8, 14.2)], false);
        }
        MiuixIcon::DanmakuOff => {
            g.stroke_rrect(w, 3.2, 4.8, 17.6, 14.4, 3.2);
            g.stroke_poly(w, &[(7.0, 9.4), (12.0, 9.4)], false);
            g.stroke_poly(w, &[(4.6, 4.4), (19.4, 19.6)], false);
        }
        MiuixIcon::Ocr => {
            // HyperOS TextExtraction / Viewfinder + T symbol
            g.stroke_poly(w, &[(4.0, 8.2), (4.0, 4.4), (8.0, 4.4)], false);
            g.stroke_poly(w, &[(16.0, 4.4), (20.0, 4.4), (20.0, 8.2)], false);
            g.stroke_poly(w, &[(4.0, 15.8), (4.0, 19.6), (8.0, 19.6)], false);
            g.stroke_poly(w, &[(16.0, 19.6), (20.0, 19.6), (20.0, 15.8)], false);
            g.stroke_poly(w, &[(8.4, 8.8), (15.6, 8.8)], false);
            g.stroke_poly(w, &[(12.0, 8.8), (12.0, 15.8)], false);
        }
        MiuixIcon::Pip => {
            g.stroke_rrect(w, 3.2, 4.8, 17.6, 14.4, 2.8);
            g.fill_rrect(w, 11.4, 11.2, 7.6, 5.8, 1.4);
        }
        MiuixIcon::Theater => {
            g.stroke_rrect(w, 2.8, 5.4, 18.4, 13.2, 2.8);
            g.stroke_poly(w, &[(15.4, 5.8), (15.4, 18.2)], false);
        }
        MiuixIcon::Fullscreen => {
            g.stroke_poly(w, &[(4.2, 9.2), (4.2, 4.2), (9.2, 4.2)], false);
            g.stroke_poly(w, &[(14.8, 4.2), (19.8, 4.2), (19.8, 9.2)], false);
            g.stroke_poly(w, &[(4.2, 14.8), (4.2, 19.8), (9.2, 19.8)], false);
            g.stroke_poly(w, &[(14.8, 19.8), (19.8, 19.8), (19.8, 14.8)], false);
        }
        MiuixIcon::ExitFullscreen => {
            g.stroke_poly(w, &[(4.2, 8.8), (8.8, 8.8), (8.8, 4.2)], false);
            g.stroke_poly(w, &[(15.2, 4.2), (15.2, 8.8), (19.8, 8.8)], false);
            g.stroke_poly(w, &[(4.2, 15.2), (8.8, 15.2), (8.8, 19.8)], false);
            g.stroke_poly(w, &[(15.2, 19.8), (15.2, 15.2), (19.8, 15.2)], false);
        }
        MiuixIcon::ThumbUp => {
            g.stroke_poly(
                w,
                &[
                    (4.2, 11.0),
                    (7.8, 11.0),
                    (7.8, 19.4),
                    (4.2, 19.4),
                ],
                true,
            );
            g.stroke_poly(
                w,
                &[
                    (7.8, 11.0),
                    (11.6, 4.6),
                    (13.8, 5.2),
                    (13.0, 9.8),
                    (19.2, 9.8),
                    (17.8, 19.4),
                    (7.8, 19.4),
                ],
                false,
            );
        }
        MiuixIcon::Coin => {
            g.stroke_circle(w, 12.0, 12.0, 8.2);
            g.stroke_poly(w, &[(8.8, 8.6), (15.2, 8.6)], false);
            g.stroke_poly(w, &[(8.4, 12.2), (15.6, 12.2)], false);
            g.stroke_poly(w, &[(12.0, 8.6), (12.0, 16.4)], false);
        }
        MiuixIcon::Star => {
            let mut pts = Vec::with_capacity(10);
            for i in 0..10 {
                let r = if i % 2 == 0 { 8.8 } else { 4.0 };
                let a = -FRAC_PI_2 + (i as f32) * (PI / 5.0);
                pts.push((12.0 + r * a.cos(), 12.2 + r * a.sin()));
            }
            g.stroke_poly(w, &pts, true);
        }
        MiuixIcon::Heart => {
            g.stroke_poly(
                w,
                &[
                    (12.0, 19.4),
                    (5.0, 13.0),
                    (4.2, 8.8),
                    (6.8, 5.6),
                    (10.2, 6.0),
                    (12.0, 8.4),
                    (13.8, 6.0),
                    (17.2, 5.6),
                    (19.8, 8.8),
                    (19.0, 13.0),
                ],
                true,
            );
        }
        MiuixIcon::Share => {
            g.stroke_poly(w, &[(14.2, 5.2), (20.0, 10.6), (14.2, 16.0)], false);
            g.stroke_poly(w, &[(19.4, 10.6), (10.5, 10.6), (6.0, 13.5), (4.4, 18.8)], false);
        }
        MiuixIcon::Comment => {
            g.stroke_poly(
                w,
                &[
                    (4.0, 5.4),
                    (20.0, 5.4),
                    (20.0, 16.2),
                    (10.4, 16.2),
                    (6.0, 19.6),
                    (6.0, 16.2),
                    (4.0, 16.2),
                ],
                true,
            );
            g.stroke_poly(w, &[(8.0, 9.6), (16.0, 9.6)], false);
            g.stroke_poly(w, &[(8.0, 12.8), (13.4, 12.8)], false);
        }
        MiuixIcon::Clock => {
            g.stroke_circle(w, 12.0, 12.0, 8.2);
            g.stroke_poly(w, &[(12.0, 7.2), (12.0, 12.2), (15.4, 14.2)], false);
        }
        MiuixIcon::Copy => {
            g.stroke_rrect(w, 8.4, 7.8, 11.2, 12.4, 2.2);
            g.stroke_poly(w, &[(6.0, 15.6), (4.6, 15.6), (4.6, 4.4), (15.2, 4.4), (15.2, 5.8)], false);
        }
        MiuixIcon::User => {
            g.stroke_circle(w, 12.0, 8.2, 3.6);
            g.stroke_arc(w, 12.0, 20.0, 6.8, PI * 1.1, PI * 1.9, 14);
        }
        MiuixIcon::Block => {
            g.stroke_circle(w, 12.0, 12.0, 8.2);
            g.stroke_poly(w, &[(6.3, 6.3), (17.7, 17.7)], false);
        }
        MiuixIcon::Bolt => {
            g.stroke_poly(
                w,
                &[(13.2, 3.2), (5.6, 13.4), (11.8, 13.4), (10.8, 20.8), (18.4, 10.6), (12.2, 10.6)],
                true,
            );
        }
        MiuixIcon::Shield => {
            g.stroke_poly(
                w,
                &[
                    (12.0, 3.4),
                    (19.2, 6.2),
                    (19.2, 12.2),
                    (16.8, 17.2),
                    (12.0, 20.6),
                    (7.2, 17.2),
                    (4.8, 12.2),
                    (4.8, 6.2),
                ],
                true,
            );
        }
        MiuixIcon::Sparkle => {
            g.fill_poly(
                w,
                &[
                    (12.0, 3.0),
                    (14.0, 10.0),
                    (21.0, 12.0),
                    (14.0, 14.0),
                    (12.0, 21.0),
                    (10.0, 14.0),
                    (3.0, 12.0),
                    (10.0, 10.0),
                ],
            );
        }
        MiuixIcon::Edit => {
            g.stroke_poly(
                w,
                &[(15.8, 4.4), (19.6, 8.2), (9.0, 18.8), (4.6, 19.4), (5.2, 15.0)],
                true,
            );
        }
        MiuixIcon::Palette => {
            g.stroke_circle(w, 12.0, 12.0, 8.4);
            g.fill_circle(w, 9.0, 9.5, 1.3);
            g.fill_circle(w, 13.2, 8.2, 1.3);
            g.fill_circle(w, 15.8, 11.6, 1.3);
            g.fill_circle(w, 9.6, 14.8, 1.5);
        }
        MiuixIcon::Trash => {
            g.stroke_poly(w, &[(4.8, 7.0), (19.2, 7.0)], false);
            g.stroke_poly(w, &[(9.2, 7.0), (9.8, 4.4), (14.2, 4.4), (14.8, 7.0)], false);
            g.stroke_poly(w, &[(6.8, 7.0), (7.6, 19.6), (16.4, 19.6), (17.2, 7.0)], false);
            g.stroke_poly(w, &[(10.4, 10.6), (10.4, 16.4)], false);
            g.stroke_poly(w, &[(13.6, 10.6), (13.6, 16.4)], false);
        }
        MiuixIcon::Flame => {
            g.stroke_poly(w, &[(6.2, 17.6), (6.2, 11.6)], false);
            g.stroke_poly(w, &[(10.0, 17.6), (10.0, 7.2)], false);
            g.stroke_poly(w, &[(14.0, 17.6), (14.0, 9.6)], false);
            g.stroke_poly(w, &[(17.8, 17.6), (17.8, 5.8)], false);
        }
        MiuixIcon::Info => {
            g.stroke_circle(w, 12.0, 12.0, 8.2);
            g.fill_circle(w, 12.0, 8.0, 1.1);
            g.stroke_poly(w, &[(12.0, 11.2), (12.0, 16.4)], false);
        }
    }
}
