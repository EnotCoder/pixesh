//! Geometric transform effects.

use super::*;

// ── Transform ─────────────────────────────────────────

// OffsetPixels.gdshaderinc
pub(super) fn fx_offset_scale(
    src: &[Color32],
    w: usize,
    h: usize,
    p: &EffectParams,
    sel: Option<(i32, i32, i32, i32)>,
) -> Vec<Color32> {
    let ox = p.i("Offset X") as f32;
    let oy = p.i("Offset Y") as f32;
    let scale = (p.f("Scale") / 100.0).max(0.01);
    let wrap = p.flag("Wrap Around");
    let mut out = src.to_vec();
    for y in 0..h {
        for x in 0..w {
            if !in_sel(sel, x as i32, y as i32) { continue; }
            // shift uv by the offset, then scale from the centre
            let u = (x as f32 + 0.5 - ox) / w as f32;
            let v = (y as f32 + 0.5 - oy) / h as f32;
            let mut zu = (u - 0.5) / scale + 0.5;
            let mut zv = (v - 0.5) / scale + 0.5;
            if wrap {
                zu = zu.rem_euclid(1.0);
                zv = zv.rem_euclid(1.0);
            }
            if !(0.0..=1.0).contains(&zu) || !(0.0..=1.0).contains(&zv) {
                out[y * w + x] = Color32::TRANSPARENT;
                continue;
            }
            let sx = ((zu * w as f32) as i32).clamp(0, w as i32 - 1);
            let sy = ((zv * h as f32) as i32).clamp(0, h as i32 - 1);
            out[y * w + x] = src[sy as usize * w + sx as usize];
        }
    }
    out
}

/// FlipImageDialog.gd
pub(super) fn fx_mirror(
    src: &[Color32],
    w: usize,
    h: usize,
    p: &EffectParams,
    sel: Option<(i32, i32, i32, i32)>,
) -> Vec<Color32> {
    let hz = p.flag("Horizontal");
    let vt = p.flag("Vertical");
    let mut out = src.to_vec();
    for y in 0..h {
        for x in 0..w {
            if !in_sel(sel, x as i32, y as i32) { continue; }
            let sx = if hz { w as i32 - 1 - x as i32 } else { x as i32 };
            let sy = if vt { h as i32 - 1 - y as i32 } else { y as i32 };
            out[y * w + x] = src[sy as usize * w + sx as usize];
        }
    }
    out
}

/// Rotation/NearestNeighbour.gdshader — rotation around the canvas centre.
pub(super) fn fx_rotate(
    src: &[Color32],
    w: usize,
    h: usize,
    p: &EffectParams,
    sel: Option<(i32, i32, i32, i32)>,
) -> Vec<Color32> {
    let angle = p.f("Angle");
    if angle == 0.0 { return src.to_vec(); }
    let rad = angle.to_radians();
    let (sin, cos) = (rad.sin(), rad.cos());
    let cx = (w as f32 - 1.0) * 0.5;
    let cy = (h as f32 - 1.0) * 0.5;
    let mut out = vec![Color32::TRANSPARENT; w * h];
    for y in 0..h {
        for x in 0..w {
            if !in_sel(sel, x as i32, y as i32) { continue; }
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            // inverse rotation: destination -> source
            let sx = (cos * dx + sin * dy + cx).round() as i32;
            let sy = (-sin * dx + cos * dy + cy).round() as i32;
            if sx >= 0 && sy >= 0 && sx < w as i32 && sy < h as i32 {
                out[y * w + x] = src[sy as usize * w + sx as usize];
            }
        }
    }
    out
}

/// FlatToIsometric.gdshaderinc
pub(super) fn fx_flat_to_isometric(
    src: &[Color32],
    w: usize,
    h: usize,
    p: &EffectParams,
    sel: Option<(i32, i32, i32, i32)>,
) -> Vec<Color32> {
    let origin = p.i("Origin") as f32;
    let step = p.i("Step");
    let deadzone = p.i("Deadzone") as f32;
    if step == 0 { return src.to_vec(); }
    let ratio = w as f32 / h as f32;
    let ox = origin / w as f32;
    let dz = deadzone / w as f32;
    let step = step as f32;
    let mut out = src.to_vec();
    for y in 0..h {
        for x in 0..w {
            if !in_sel(sel, x as i32, y as i32) { continue; }
            let u = (x as f32 + 0.5) / w as f32;
            let dist = (u - ox).abs();
            let shifted = (dist - dz).max(0.0);
            let v = (y as f32 + 0.5) / h as f32 + shifted / step * ratio;
            if !(0.0..=1.0).contains(&v) {
                out[y * w + x] = Color32::TRANSPARENT;
                continue;
            }
            let sx = ((u * w as f32) as usize).min(w - 1);
            let sy = ((v * h as f32) as usize).min(h - 1);
            out[y * w + x] = src[sy * w + sx];
        }
    }
    out
}

