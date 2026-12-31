//! M5-D Anime4K GLSL shader preset locator & GPU `libass` danmaku `.ass` generator.

use std::path::{Path, PathBuf};

use crate::danmaku::{DanmakuPrefs, ScheduledDanmaku};
use crate::theme::storage_dir;

/// Locates bundled `assets/anime4k/` directory across portable dist, cargo run, and cwd.
pub fn locate_anime4k_dir() -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("anime4k"));
            candidates.push(dir.join("assets").join("anime4k"));
            if let Some(parent2) = dir.parent().and_then(|p| p.parent()) {
                candidates.push(parent2.join("assets").join("anime4k"));
            }
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("assets").join("anime4k"));
    }
    candidates.push(storage_dir().join("anime4k"));
    candidates.into_iter().find(|p| p.is_dir())
}

pub fn anime4k_preset_label(preset: &str) -> &'static str {
    match preset {
        "mode_a_fast" => "Mode A 快速（S）",
        "mode_a_hq" => "Mode A 均衡（M）",
        "restore_m" => "动画降噪修复（M）",
        _ => "关闭超分",
    }
}

/// Resolves semicolon-separated GLSL shader paths for `libmpv`'s `glsl-shaders` option on Windows.
pub fn resolve_glsl_shaders(preset: &str) -> String {
    if preset == "off" || preset.is_empty() {
        return String::new();
    }
    let Some(dir) = locate_anime4k_dir() else {
        return String::new();
    };
    let names: &[&str] = match preset {
        "mode_a_fast" => &[
            "Anime4K_Clamp_Highlights.glsl",
            "Anime4K_Restore_CNN_S.glsl",
            "Anime4K_Upscale_CNN_x2_S.glsl",
            "Anime4K_AutoDownscalePre_x2.glsl",
        ],
        "mode_a_hq" => &[
            "Anime4K_Clamp_Highlights.glsl",
            "Anime4K_Restore_CNN_M.glsl",
            "Anime4K_Upscale_CNN_x2_M.glsl",
            "Anime4K_AutoDownscalePre_x2.glsl",
            "Anime4K_AutoDownscalePre_x4.glsl",
        ],
        "restore_m" => &[
            "Anime4K_Clamp_Highlights.glsl",
            "Anime4K_Restore_CNN_M.glsl",
        ],
        _ => &[],
    };
    names
        .iter()
        .map(|n| dir.join(n))
        .filter(|p| p.exists())
        .map(|p| p.to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join(";")
}

/// Generates an ultra-crisp 4K HiDPI (`PlayResX: 3840, PlayResY: 2160`) GPU `.ass` danmaku file
/// directly from collision-free, Pakku-merged & user-filtered `ScheduledDanmaku` (1:1 parity with PiliPlus/BiliPai).
pub fn write_danmaku_ass(
    scheduled: &[ScheduledDanmaku],
    prefs: &DanmakuPrefs,
) -> Result<PathBuf, String> {
    let alpha = ((1.0 - prefs.opacity.clamp(0.15, 1.0)) * 255.0).round() as u8;
    let outline_alpha = (alpha as u16 + 32).min(245) as u8;
    let font_scale = prefs.font_scale.clamp(0.65, 1.6);
    // Crisp 4K PlayRes: 52pt @ 2160p == 26px @ 1080p, sharp thin outline with zero fuzzy drop-shadow blur!
    let font_size = (52.0 * font_scale).round() as u32;
    let outline = (prefs.stroke_width.clamp(0.0, 2.5) * 2.1).clamp(0.0, 5.2);
    let bold_flag = if prefs.bold { 1 } else { 0 };
    let row_pitch = ((font_size as f32) * 1.48).round() as i32;

    let mut out = format!(
        "[Script Info]\nScriptType: v4.00+\nPlayResX: 3840\nPlayResY: 2160\nScaledBorderAndShadow: yes\nWrapStyle: 2\n\n\
         [V4+ Styles]\nFormat: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding\n\
         Style: Default,Microsoft YaHei UI,{font_size},&H{alpha:02X}FFFFFF,&H00FFFFFF,&H{outline_alpha:02X}000000,&H00000000,{bold_flag},0,0,0,100,100,0,0,1,{outline:.2},0,2,20,20,20,1\n\n\
         [Events]\nFormat: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\n"
    );

    for dm in scheduled.iter().take(4000) {
        let start = dm.time_sec.max(0.0);
        let dur = dm.duration_sec.clamp(2.5, 15.0);
        let end = start + dur;
        let text = dm
            .text
            .replace('\\', "\\\\")
            .replace('{', "(")
            .replace('}', ")")
            .replace('\n', " ");
        if text.trim().is_empty() {
            continue;
        }
        let col = if dm.color_rgb == 0 { 0xFFFFFF } else { dm.color_rgb };
        let r = (col >> 16) & 0xFF;
        let g = (col >> 8) & 0xFF;
        let b = col & 0xFF;
        let col_tag = format!("\\c&H{b:02X}{g:02X}{r:02X}&");
        let lane = dm.lane as i32;

        match dm.mode {
            5 => {
                // Top pinned (exact collision-free lane from scheduler)
                let y = 78 + lane * row_pitch;
                out.push_str(&format!(
                    "Dialogue: 2,{},{},Default,,0,0,0,,{{\\an8\\pos(1920,{y}){col_tag}}}{text}\n",
                    fmt_ass_time(start),
                    fmt_ass_time(end),
                ));
            }
            4 => {
                // Bottom pinned (above subtitle safe zone)
                let y = (2030 - lane * row_pitch).max(960);
                out.push_str(&format!(
                    "Dialogue: 2,{},{},Default,,0,0,0,,{{\\an2\\pos(1920,{y}){col_tag}}}{text}\n",
                    fmt_ass_time(start),
                    fmt_ass_time(end),
                ));
            }
            _ => {
                // Crisp scrolling right -> left on collision-free lane honoring prefs.area & prefs.speed!
                let y = 92 + lane * row_pitch;
                let approx_w = ((dm.est_width_px * 3.4).round() as i32).max(280);
                out.push_str(&format!(
                    "Dialogue: 1,{},{},Default,,0,0,0,,{{\\an5\\move({},{y},{},{y}){col_tag}}}{text}\n",
                    fmt_ass_time(start),
                    fmt_ass_time(end),
                    3840 + approx_w / 2,
                    -(approx_w / 2),
                ));
            }
        }
    }

    let path: PathBuf = storage_dir().join("gpu_danmaku_live.ass");
    std::fs::write(&path, out).map_err(|e| format!("写入 GPU ASS 弹幕失败：{e}"))?;
    Ok(path)
}

fn fmt_ass_time(sec: f64) -> String {
    let cs = (sec.max(0.0) * 100.0).round() as u64;
    let h = cs / 360_000;
    let m = (cs % 360_000) / 6_000;
    let s = (cs % 6_000) / 100;
    let rem = cs % 100;
    format!("{h}:{m:02}:{s:02}.{rem:02}")
}

/// Checks if Anime4K GLSL directory contains shader files.
pub fn count_installed_shaders() -> usize {
    locate_anime4k_dir()
        .and_then(|d| std::fs::read_dir(d).ok())
        .map(|it| {
            it.filter_map(|e| e.ok())
                .filter(|e| {
                    e.path()
                        .extension()
                        .and_then(|x| x.to_str())
                        .map(|x| x.eq_ignore_ascii_case("glsl"))
                        .unwrap_or(false)
                })
                .count()
        })
        .unwrap_or(0)
}

/// Ensures unused helper warning never triggers.
#[allow(dead_code)]
fn _path_exists(p: &Path) -> bool {
    p.exists()
}
