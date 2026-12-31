use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let ico_path = out_dir.join("bilipaw.ico");
    let ico_bytes = generate_bilipaw_ico();
    std::fs::write(&ico_path, &ico_bytes).expect("failed to write generated bilipaw.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    // Write Windows resource script referencing generated multi-res bilipaw.ico
    let rc_path = out_dir.join("bilipaw.rc");
    std::fs::write(&rc_path, "1 ICON \"bilipaw.ico\"\r\n").expect("failed to write bilipaw.rc");
    let res_path = out_dir.join("bilipaw.res");

    if let Some(rc_exe) = find_rc_exe() {
        let status = Command::new(&rc_exe)
            .current_dir(&out_dir)
            .arg("/nologo")
            .arg("/fo")
            .arg(&res_path)
            .arg(&rc_path)
            .status();
        if matches!(status, Ok(s) if s.success()) && res_path.exists() {
            println!("cargo:rustc-link-arg-bin=pili_app={}", res_path.display());
        }
    }
}

fn find_rc_exe() -> Option<PathBuf> {
    if Command::new("rc.exe").arg("/?").output().is_ok() {
        return Some(PathBuf::from("rc.exe"));
    }
    let kits_root = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    let entries = std::fs::read_dir(kits_root).ok()?;
    let mut versions: Vec<PathBuf> = entries
        .filter_map(|e| e.ok())
        .map(|e| e.path().join("x64").join("rc.exe"))
        .filter(|p| p.is_file())
        .collect();
    versions.sort();
    versions.pop()
}

/// Generates a crisp multi-resolution (16, 24, 32, 48, 64, 128, 256px) 32-bit BGRA Windows `.ico`
/// featuring the HyperOS 2 squircle BiliPaw emblem — 100% pure Rust, zero external tools or binary blobs!
fn generate_bilipaw_ico() -> Vec<u8> {
    let sizes: &[u32] = &[16, 24, 32, 48, 64, 128, 256];
    let mut frames: Vec<(u32, Vec<u8>)> = Vec::with_capacity(sizes.len());
    for &s in sizes {
        frames.push((s, render_dib_frame(s)));
    }

    let count = frames.len() as u16;
    let mut out = Vec::new();
    // ICONDIR header (6 bytes)
    out.extend_from_slice(&0u16.to_le_bytes()); // reserved
    out.extend_from_slice(&1u16.to_le_bytes()); // type = 1 (ICON)
    out.extend_from_slice(&count.to_le_bytes());

    let mut offset = 6u32 + 16u32 * (frames.len() as u32);
    for (s, data) in &frames {
        let dim = if *s >= 256 { 0u8 } else { *s as u8 };
        out.push(dim); // width
        out.push(dim); // height
        out.push(0); // color count
        out.push(0); // reserved
        out.extend_from_slice(&1u16.to_le_bytes()); // planes
        out.extend_from_slice(&32u16.to_le_bytes()); // bpp
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset += data.len() as u32;
    }
    for (_, data) in frames {
        out.extend_from_slice(&data);
    }
    out
}

/// Renders one bottom-up 32-bit BGRA DIB + 1-bit AND mask for Windows ICO resource compatibility.
fn render_dib_frame(size: u32) -> Vec<u8> {
    let w = size as usize;
    let h = size as usize;
    let xor_len = w * h * 4;
    let mask_stride = ((w + 31) / 32) * 4;
    let and_len = mask_stride * h;

    let mut dib = Vec::with_capacity(40 + xor_len + and_len);
    // BITMAPINFOHEADER (40 bytes)
    dib.extend_from_slice(&40u32.to_le_bytes()); // biSize
    dib.extend_from_slice(&(size as i32).to_le_bytes()); // biWidth
    dib.extend_from_slice(&((size * 2) as i32).to_le_bytes()); // biHeight (XOR + AND)
    dib.extend_from_slice(&1u16.to_le_bytes()); // biPlanes
    dib.extend_from_slice(&32u16.to_le_bytes()); // biBitCount
    dib.extend_from_slice(&0u32.to_le_bytes()); // biCompression = BI_RGB
    dib.extend_from_slice(&((xor_len + and_len) as u32).to_le_bytes()); // biSizeImage
    dib.extend_from_slice(&0i32.to_le_bytes()); // biXPelsPerMeter
    dib.extend_from_slice(&0i32.to_le_bytes()); // biYPelsPerMeter
    dib.extend_from_slice(&0u32.to_le_bytes()); // biClrUsed
    dib.extend_from_slice(&0u32.to_le_bytes()); // biClrImportant

    let ss: usize = if size <= 64 { 2 } else { 1 };
    let n_samples = (ss * ss) as f32;
    let pw = 2.0 / ((size as f32) * (ss as f32));

    let mut and_mask = vec![0u8; and_len];

    // DIB pixel rows are stored bottom-to-top (y = h-1 down to 0)
    for row_idx in 0..h {
        let y = h - 1 - row_idx;
        for x in 0..w {
            let mut ar = 0.0f32;
            let mut ag = 0.0f32;
            let mut ab = 0.0f32;
            let mut aa = 0.0f32;
            for sy in 0..ss {
                for sx in 0..ss {
                    let u = ((x as f32 + (sx as f32 + 0.5) / ss as f32) / size as f32) * 2.0 - 1.0;
                    let v = ((y as f32 + (sy as f32 + 0.5) / ss as f32) / size as f32) * 2.0 - 1.0;
                    let d_bg = sd_rounded_box(u, v, 0.90, 0.90, 0.44);
                    let bg_cov = (0.5 - d_bg / (pw * 1.15)).clamp(0.0, 1.0);
                    if bg_cov <= 0.0 {
                        continue;
                    }
                    let t_grad = ((u * 0.45 + v * 0.55 + 0.95) / 1.9).clamp(0.0, 1.0);
                    let (mut r, mut g, mut b) = if t_grad < 0.65 {
                        let k = t_grad / 0.65;
                        (
                            0x35 as f32 + (0x27 as f32 - 0x35 as f32) * k,
                            0xA8 as f32 + (0x7A as f32 - 0xA8 as f32) * k,
                            0xFF as f32 + (0xF7 as f32 - 0xFF as f32) * k,
                        )
                    } else {
                        let k = (t_grad - 0.65) / 0.35;
                        (
                            0x27 as f32 + (0x58 as f32 - 0x27 as f32) * k,
                            0x7A as f32 + (0x62 as f32 - 0x7A as f32) * k,
                            0xF7 as f32 + (0xF2 as f32 - 0xF7 as f32) * k,
                        )
                    };
                    // Top specular glass highlight rim
                    let rim = (1.0 - (d_bg + 0.03).abs() / 0.045).clamp(0.0, 1.0)
                        * ((-v + 0.4) * 0.32).max(0.0);
                    r = (r + 255.0 * rim * 0.55).min(255.0);
                    g = (g + 255.0 * rim * 0.55).min(255.0);
                    b = (b + 255.0 * rim * 0.55).min(255.0);

                    // Crisp white BiliPaw cat paw + inner blue play triangle
                    let d_pad = sd_ellipse(u, v, 0.0, 0.22, 0.39, 0.32, 0.0)
                        .min(sd_ellipse(u, v, -0.15, 0.30, 0.23, 0.21, 0.0))
                        .min(sd_ellipse(u, v, 0.15, 0.30, 0.23, 0.21, 0.0));
                    let d_paw = d_pad
                        .min(sd_ellipse(u, v, -0.43, -0.14, 0.135, 0.175, -0.32))
                        .min(sd_ellipse(u, v, -0.16, -0.34, 0.14, 0.19, -0.10))
                        .min(sd_ellipse(u, v, 0.16, -0.34, 0.14, 0.19, 0.10))
                        .min(sd_ellipse(u, v, 0.43, -0.14, 0.135, 0.175, 0.32));

                    let d_sh = sd_ellipse(u, v - 0.05, 0.0, 0.22, 0.39, 0.32, 0.0)
                        .min(sd_ellipse(u, v - 0.05, -0.43, -0.14, 0.135, 0.175, -0.32))
                        .min(sd_ellipse(u, v - 0.05, -0.16, -0.34, 0.14, 0.19, -0.10))
                        .min(sd_ellipse(u, v - 0.05, 0.16, -0.34, 0.14, 0.19, 0.10))
                        .min(sd_ellipse(u, v - 0.05, 0.43, -0.14, 0.135, 0.175, 0.32));
                    let sh_a = (0.5 - d_sh / 0.12).clamp(0.0, 1.0) * 0.22;
                    r *= 1.0 - sh_a;
                    g *= 1.0 - sh_a;
                    b *= 1.0 - sh_a;

                    let paw_cov = (0.5 - d_paw / (pw * 1.15)).clamp(0.0, 1.0);
                    let d_play = sd_triangle(u, v, -0.10, 0.06, -0.10, 0.38, 0.17, 0.22) - 0.025;
                    let play_cov = (0.5 - d_play / (pw * 1.15)).clamp(0.0, 1.0);

                    let fg_r = 255.0 * (1.0 - play_cov) + (0x24 as f32) * play_cov;
                    let fg_g = 255.0 * (1.0 - play_cov) + (0x76 as f32) * play_cov;
                    let fg_b = 255.0 * (1.0 - play_cov) + (0xF5 as f32) * play_cov;

                    r = r * (1.0 - paw_cov) + fg_r * paw_cov;
                    g = g * (1.0 - paw_cov) + fg_g * paw_cov;
                    b = b * (1.0 - paw_cov) + fg_b * paw_cov;

                    ar += r * bg_cov;
                    ag += g * bg_cov;
                    ab += b * bg_cov;
                    aa += bg_cov;
                }
            }
            if aa > 0.0 {
                let cr = (ar / aa).round().clamp(0.0, 255.0) as u8;
                let cg = (ag / aa).round().clamp(0.0, 255.0) as u8;
                let cb = (ab / aa).round().clamp(0.0, 255.0) as u8;
                let ca = ((aa / n_samples) * 255.0).round().clamp(0.0, 255.0) as u8;
                // DIB is BGRA order
                dib.push(cb);
                dib.push(cg);
                dib.push(cr);
                dib.push(ca);
                if ca < 16 {
                    and_mask[row_idx * mask_stride + (x / 8)] |= 0x80 >> (x % 8);
                }
            } else {
                dib.extend_from_slice(&[0, 0, 0, 0]);
                and_mask[row_idx * mask_stride + (x / 8)] |= 0x80 >> (x % 8);
            }
        }
    }

    dib.extend_from_slice(&and_mask);
    dib
}

fn sd_rounded_box(px: f32, py: f32, bx: f32, by: f32, r: f32) -> f32 {
    let qx = px.abs() - bx + r;
    let qy = py.abs() - by + r;
    qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r
}

fn sd_ellipse(px: f32, py: f32, cx: f32, cy: f32, rx: f32, ry: f32, rot: f32) -> f32 {
    let dx = px - cx;
    let dy = py - cy;
    let c = rot.cos();
    let s = rot.sin();
    let u = (dx * c + dy * s) / rx;
    let v = (-dx * s + dy * c) / ry;
    let k0 = u.hypot(v);
    if k0 < 1e-6 {
        return -rx.min(ry);
    }
    let k1 = (u / rx).hypot(v / ry);
    k0 * (k0 - 1.0) / k1
}

fn sd_triangle(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32, cx: f32, cy: f32) -> f32 {
    let edge = |x1: f32, y1: f32, x2: f32, y2: f32| -> (f32, f32) {
        let ex = x2 - x1;
        let ey = y2 - y1;
        let wx = px - x1;
        let wy = py - y1;
        let t = ((wx * ex + wy * ey) / (ex * ex + ey * ey)).clamp(0.0, 1.0);
        let dx = wx - ex * t;
        let dy = wy - ey * t;
        (dx * dx + dy * dy, ex * wy - ey * wx)
    };
    let (d1, s1) = edge(ax, ay, bx, by);
    let (d2, s2) = edge(bx, by, cx, cy);
    let (d3, s3) = edge(cx, cy, ax, ay);
    let d = d1.min(d2).min(d3).sqrt();
    let inside = (s1 >= 0.0 && s2 >= 0.0 && s3 >= 0.0) || (s1 <= 0.0 && s2 <= 0.0 && s3 <= 0.0);
    if inside {
        -d
    } else {
        d
    }
}
