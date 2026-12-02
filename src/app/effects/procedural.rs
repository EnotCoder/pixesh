//! Procedural effects: outline, shadow and gradient.

use super::*;

// ── Procedural ────────────────────────────────────────

// OutlineInline.gdshaderinc
pub(super) fn fx_outline(
    src: &[Color32],
    w: usize,
    h: usize,
    p: &EffectParams,
    sel: Option<(i32, i32, i32, i32)>,
) -> Vec<Color32> {
    let color = rgba(p.color("Color"));
    let width = p.f("Width").max(0.0);
    let brush = p.choice("Brush");
    let inside = p.flag("Inside");
    let border_only = p.flag("Border Only");
    let wi = width.ceil() as i32;
    let mut out = src.to_vec();

    for y in 0..h {
        for x in 0..w {
            if !in_sel(sel, x as i32, y as i32) { continue; }
            let i = y * w + x;
            let orig = rgba(src[i]);
            let mut contrary = false;
            'scan: for dy in -wi..=wi {
                // brush profile: diamond / circle / square
                let off = match brush {
                    0 => width - (dy as f32).abs(),
                    1 => ((width + 0.5) * (width + 0.5) - (dy * dy) as f32).sqrt().floor(),
                    _ => width,
                };
                let oi = off.ceil() as i32;
                for dx in -oi..=oi {
                    let nx = x as i32 + dx;
                    let ny = y as i32 + dy;
                    let oob = nx < 0 || ny < 0 || nx >= w as i32 || ny >= h as i32;
                    let na = if oob {
                        0.0
                    } else {
                        rgba(src[ny as usize * w + nx as usize])[3]
                    };
                    // the "opposite" neighbour: empty outside / filled inside
                    let hit = if inside { !oob && na > 0.0 } else { oob || na <= 0.0 };
                    if hit { contrary = true; break 'scan; }
                }
            }

            let mut o = orig;
            if ((orig[3] > 0.0) == inside) && contrary {
                o = if inside {
                    [lerp(orig[0], color[0], color[3]),
                     lerp(orig[1], color[1], color[3]),
                     lerp(orig[2], color[2], color[3]),
                     orig[3]]
                } else {
                    color
                };
                o[3] = if color[3] <= 0.0 { 0.0 } else { q(orig[3] + (1.0 - orig[3]) * color[3]) };
            } else if border_only {
                o[3] = 0.0;
            }
            out[i] = pack(o);
        }
    }
    out
}

// DropShadow.gdshaderinc — shadow from alpha shifted by the offset.
pub(super) fn fx_drop_shadow(
    src: &[Color32],
    w: usize,
    h: usize,
    p: &EffectParams,
    sel: Option<(i32, i32, i32, i32)>,
) -> Vec<Color32> {
    let ox = p.i("Offset X");
    let oy = p.i("Offset Y");
    let sc = rgba(p.color("Color"));
    let mut out = src.to_vec();
    for y in 0..h {
        for x in 0..w {
            if !in_sel(sel, x as i32, y as i32) { continue; }
            let orig = rgba(src[y * w + x]);
            // the shadow is not drawn on top of the sprite itself
            if orig[3] > 0.0 || ox == 0 && oy == 0 {
                out[y * w + x] = pack(orig);
                continue;
            }
            let sx = x as i32 - ox;
            let sy = y as i32 - oy;
            if sx < 0 || sy < 0 || sx >= w as i32 || sy >= h as i32 {
                out[y * w + x] = pack(orig);
                continue;
            }
            // the shadow is clipped by the selection at its own position
            let mut s = if in_sel(sel, sx, sy) {
                rgba(src[sy as usize * w + sx as usize])[3] * sc[3]
            } else {
                0.0
            };
            s = q(s);
            out[y * w + x] = pack([
                lerp(orig[0], sc[0], s),
                lerp(orig[1], sc[1], s),
                lerp(orig[2], sc[2], s),
                lerp(orig[3], 1.0, s),
            ]);
        }
    }
    out
}

// Gradient.gdshaderinc — simplified to two anchor colours + 4x4 dithering.
const BAYER4: [[f32; 4]; 4] = [
    [0.0, 8.0, 2.0, 10.0],
    [12.0, 4.0, 14.0, 6.0],
    [3.0, 11.0, 1.0, 9.0],
    [15.0, 7.0, 13.0, 5.0],
];

fn mirror_fract(v: f32) -> f32 {
    let f = v.fract();
    if v < 0.0 { 1.0 - f } else { f }
}

pub(super) fn fx_gradient(
    src: &[Color32],
    w: usize,
    h: usize,
    p: &EffectParams,
    sel: Option<(i32, i32, i32, i32)>,
) -> Vec<Color32> {
    let from = rgba(p.color("From"));
    let to = rgba(p.color("To"));
    let shape = p.choice("Shape");
    let repeat = p.choice("Repeat");
    let angle = p.f("Angle");
    let size = p.f("Size").max(0.01);
    let position = p.f("Position");
    let dither = p.flag("Dithering");

    let rad = angle.to_radians();
    let (cs, sn) = (rad.cos(), rad.sin());
    let norm = cs.abs() + sn.abs();
    let pos = position / size;

    let mut out = src.to_vec();
    for y in 0..h {
        for x in 0..w {
            if !in_sel(sel, x as i32, y as i32) { continue; }
            let orig = rgba(src[y * w + x]);
            let u = (x as f32 + 0.5) / w as f32;
            let v = (y as f32 + 0.5) / h as f32;

            let mut m = if shape == 0 {
                // linear gradient around the centre, with rotation
                let ox = u - 0.5;
                let oy = v - 0.5;
                let mut t = ox * cs - oy * sn;
                t /= norm;
                t /= size;
                t - (pos - 0.5)
            } else {
                // radial gradient from the centre
                let ox = u * 2.0 - 1.0;
                let oy = v * 2.0 - 1.0;
                (ox * ox + oy * oy).sqrt()
            };
            match repeat {
                1 => m = m.fract(),
                2 => m = mirror_fract(m),
                _ => {}
            }
            let in_range = (0.0..=1.0).contains(&m);
            let mut t = q(m);
            if dither {
                let threshold = (BAYER4[y % 4][x % 4] + 0.5) / 16.0;
                t = if t <= threshold { 0.0 } else { 1.0 };
            }
            let mut g = [
                lerp(from[0], to[0], t),
                lerp(from[1], to[1], t),
                lerp(from[2], to[2], t),
                lerp(from[3], to[3], t),
            ];
            if !in_range { g[3] = 0.0; }
            // draw the gradient on top using its alpha
            out[y * w + x] = pack([
                lerp(orig[0], g[0], g[3]),
                lerp(orig[1], g[1], g[3]),
                lerp(orig[2], g[2], g[3]),
                orig[3],
            ]);
        }
    }
    out
}
