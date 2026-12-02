//! Colour, palette and tone effects.

use super::*;

// ── Color ─────────────────────────────────────────────

// Invert.gdshaderinc
pub(super) fn fx_invert(
    src: &[Color32],
    w: usize,
    h: usize,
    p: &EffectParams,
    sel: Option<(i32, i32, i32, i32)>,
) -> Vec<Color32> {
    let (r, g, b, a) = (p.flag("Red"), p.flag("Green"), p.flag("Blue"), p.flag("Alpha"));
    let mut out = src.to_vec();
    for y in 0..h {
        for x in 0..w {
            if !in_sel(sel, x as i32, y as i32) { continue; }
            let mut c = rgba(src[y * w + x]);
            if r { c[0] = 1.0 - c[0]; }
            if g { c[1] = 1.0 - c[1]; }
            if b { c[2] = 1.0 - c[2]; }
            if a { c[3] = 1.0 - c[3]; }
            out[y * w + x] = pack(c);
        }
    }
    out
}

// Desaturate.gdshaderinc — luminance is computed in linear space.
pub(super) fn fx_desaturate(
    src: &[Color32],
    w: usize,
    h: usize,
    p: &EffectParams,
    sel: Option<(i32, i32, i32, i32)>,
) -> Vec<Color32> {
    let (dr, dg, db, da) = (p.flag("Red"), p.flag("Green"), p.flag("Blue"), p.flag("Alpha"));
    let mut out = src.to_vec();
    for y in 0..h {
        for x in 0..w {
            if !in_sel(sel, x as i32, y as i32) { continue; }
            let c = rgba(src[y * w + x]);
            let lin = [
                srgb_to_linear(c[0]),
                srgb_to_linear(c[1]),
                srgb_to_linear(c[2]),
            ];
            let lum = 0.21264935 * lin[0] + 0.71516913 * lin[1] + 0.07218152 * lin[2];
            let des = [
                if dr { lum } else { lin[0] },
                if dg { lum } else { lin[1] },
                if db { lum } else { lin[2] },
            ];
            let mut o = [
                linear_to_srgb(q(des[0])),
                linear_to_srgb(q(des[1])),
                linear_to_srgb(q(des[2])),
                c[3],
            ];
            if da { o[3] = q(linear_to_srgb(q(lum))); }
            out[y * w + x] = pack(o);
        }
    }
    out
}

// HSV.gdshaderinc — shifts in degrees / percent, as in the original.
pub(super) fn fx_hsv(
    src: &[Color32],
    w: usize,
    h: usize,
    p: &EffectParams,
    sel: Option<(i32, i32, i32, i32)>,
) -> Vec<Color32> {
    let hue = p.i("Hue");
    let sat = p.i("Saturation");
    let val = p.i("Value");
    let wrap = p.flag("Wrap Overflowing");
    let mut out = src.to_vec();
    for y in 0..h {
        for x in 0..w {
            if !in_sel(sel, x as i32, y as i32) { continue; }
            let c = rgba(src[y * w + x]);
            if c[3] <= 0.0 { continue; }
            let (h0, s0, v0) = rgb_to_hsv(b255(c[0]), b255(c[1]), b255(c[2]));
            let mut h8 = ((h0.round() as i32) % 360 + 360) % 360;
            let mut s8 = (s0 * 100.0 / 255.0).round() as i32;
            let mut v8 = (v0 * 100.0 / 255.0).round() as i32;
            if c[0] != c[1] || c[1] != c[2] {
                h8 = shift_scale(h8, hue, 360, wrap);
            }
            s8 = shift_scale(s8, sat, 100, wrap);
            v8 = shift_scale(v8, val, 100, wrap);
            let (r, g, b) = hsv_to_rgb(h8 as f32, s8 as f32 * 255.0 / 100.0, v8 as f32 * 255.0 / 100.0);
            out[y * w + x] = Color32::from_rgba_unmultiplied(r, g, b, b255(c[3]));
        }
    }
    out
}

// BrightnessContrast.gdshaderinc — saturation/contrast/brightness matrices.
pub(super) fn fx_brightness_contrast(
    src: &[Color32],
    w: usize,
    h: usize,
    p: &EffectParams,
    sel: Option<(i32, i32, i32, i32)>,
) -> Vec<Color32> {
    let bright = p.f("Brightness") / 100.0;
    let contrast = p.f("Contrast") / 100.0;
    let sat = p.f("Saturation") / 100.0;
    let rs = p.f("Red Shift") / 100.0;
    let gs = p.f("Green Shift") / 100.0;
    let bs = p.f("Blue Shift") / 100.0;
    let wrap = p.flag("Wrap Overflowing");
    let oms = 1.0 - sat;
    let lum = [0.3086f32, 0.6094, 0.0820];
    let t = (1.0 - contrast) * 0.5;

    let mut out = src.to_vec();
    for y in 0..h {
        for x in 0..w {
            if !in_sel(sel, x as i32, y as i32) { continue; }
            let orig = rgba(src[y * w + x]);
            let mut c = orig;
            for (k, sh) in [rs, gs, bs].iter().enumerate() {
                if *sh != 0.0 {
                    c[k] = if wrap { (c[k] + sh).rem_euclid(1.0) } else { q(c[k] + sh) };
                }
            }
            // saturation matrix (equal channel contribution: 1.0)
            let mut s = [0.0f32; 3];
            for (k, out_ch) in s.iter_mut().enumerate() {
                let mut acc = 0.0;
                for j in 0..3 {
                    acc += (lum[j] * oms + if j == k { sat } else { 0.0 }) * c[j];
                }
                *out_ch = acc;
            }
            // contrast, then brightness
            for v in s.iter_mut() {
                *v = q(*v * contrast + t + bright);
            }
            out[y * w + x] = pack([s[0], s[1], s[2], orig[3]]);
        }
    }
    out
}

// ColorCurves.gdshaderinc — per channel: gamma + black/white point.
fn curve(x: f32, gamma: f32, black: f32, white: f32) -> f32 {
    if (white - black).abs() < 1e-6 { return q(x); }
    let t = q((x - black) / (white - black));
    q(t.powf(gamma) * (white - black) + black)
}

pub(super) fn fx_color_curves(
    src: &[Color32],
    w: usize,
    h: usize,
    p: &EffectParams,
    sel: Option<(i32, i32, i32, i32)>,
) -> Vec<Color32> {
    let rg = p.f("Red Gamma");
    let rb = p.f("Red Black");
    let rw = p.f("Red White");
    let gg = p.f("Green Gamma");
    let gb = p.f("Green Black");
    let gw = p.f("Green White");
    let bg = p.f("Blue Gamma");
    let bb = p.f("Blue Black");
    let bw = p.f("Blue White");
    let mut out = src.to_vec();
    for y in 0..h {
        for x in 0..w {
            if !in_sel(sel, x as i32, y as i32) { continue; }
            let c = rgba(src[y * w + x]);
            out[y * w + x] = pack([
                curve(c[0], rg, rb, rw),
                curve(c[1], gg, gb, gw),
                curve(c[2], bg, bb, bw),
                c[3],
            ]);
        }
    }
    out
}

// Palettize.gdshaderinc — nearest palette colour (Euclidean distance).
// The palette itself is built from the image with the median-cut algorithm.
pub(super) fn fx_palettize(
    src: &[Color32],
    w: usize,
    h: usize,
    p: &EffectParams,
    sel: Option<(i32, i32, i32, i32)>,
) -> Vec<Color32> {
    let want = p.i("Colors").clamp(2, 256) as usize;
    let mut counts: HashMap<[u8; 4], u32> = HashMap::new();
    for px in src {
        *counts.entry(px.to_srgba_unmultiplied()).or_insert(0) += 1;
    }
    let mut uniq: Vec<([u8; 4], u32)> = counts.into_iter().collect();
    uniq.sort_unstable_by_key(|(_, n)| std::cmp::Reverse(*n));
    let colors: Vec<[u8; 4]> = uniq.iter().map(|(c, _)| *c).collect();
    let weights: Vec<u32> = uniq.iter().map(|(_, n)| *n).collect();
    let palette = median_cut(&colors, &weights, want);
    if palette.is_empty() { return src.to_vec(); }

    // remember the mapping: pixel art has few unique colours
    let mut cache: HashMap<[u8; 4], Color32> = HashMap::new();
    let mut out = src.to_vec();
    for y in 0..h {
        for x in 0..w {
            if !in_sel(sel, x as i32, y as i32) { continue; }
            let i = y * w + x;
            let key = src[i].to_srgba_unmultiplied();
            if key[3] <= 2 { continue; } // leave transparent pixels alone (alpha <= 0.01 in the shader)
            let mapped = *cache.entry(key).or_insert_with(|| {
                let mut best = palette[0];
                let mut bd = i32::MAX;
                for c in palette.iter() {
                    let dr = c[0] as i32 - key[0] as i32;
                    let dg = c[1] as i32 - key[1] as i32;
                    let db = c[2] as i32 - key[2] as i32;
                    let da = c[3] as i32 - key[3] as i32;
                    let d = dr * dr + dg * dg + db * db + da * da;
                    if d < bd { bd = d; best = *c; }
                }
                Color32::from_rgba_unmultiplied(best[0], best[1], best[2], best[3])
            });
            out[i] = mapped;
        }
    }
    out
}

/// Median cut: split the colour space into `want` boxes along the longest
/// channel, and use the weighted average as each box's colour.
fn median_cut(colors: &[[u8; 4]], weights: &[u32], want: usize) -> Vec<[u8; 4]> {
    if colors.is_empty() { return Vec::new(); }
    let mut boxes: Vec<Vec<usize>> = vec![(0..colors.len()).collect()];
    while boxes.len() < want {
        let mut best = usize::MAX;
        let mut best_ch = 0usize;
        let mut best_range = 0i32;
        for (bi, b) in boxes.iter().enumerate() {
            if b.len() < 2 { continue; }
            for (ch, range) in (0..3).map(|ch| {
                let mn = b.iter().map(|&i| colors[i][ch]).min().unwrap();
                let mx = b.iter().map(|&i| colors[i][ch]).max().unwrap();
                (ch, mx as i32 - mn as i32)
            }) {
                if range > best_range { best_range = range; best = bi; best_ch = ch; }
            }
        }
        if best == usize::MAX || best_range == 0 { break; }
        let mut items = std::mem::take(&mut boxes[best]);
        items.sort_unstable_by_key(|&i| colors[i][best_ch]);
        let total: u32 = items.iter().map(|&i| weights[i]).sum();
        let half = total / 2;
        let mut acc = 0u32;
        let mut cut = 1usize;
        for (k, &i) in items.iter().enumerate() {
            acc += weights[i];
            cut = k + 1;
            if acc >= half { break; }
        }
        if cut == 0 || cut >= items.len() { boxes[best] = items; break; }
        let right = items.split_off(cut);
        boxes[best] = items;
        boxes.push(right);
    }
    boxes
        .iter()
        .map(|b| {
            let mut acc = [0u64; 4];
            let mut wsum = 0u64;
            for &i in b {
                let wt = weights[i] as u64;
                for (k, a) in acc.iter_mut().enumerate() {
                    *a += colors[i][k] as u64 * wt;
                }
                wsum += wt;
            }
            // weighted average for the box colour
            let avg = |a: u64| a.checked_div(wsum).unwrap_or(0) as u8;
            [avg(acc[0]), avg(acc[1]), avg(acc[2]), avg(acc[3])]
        })
        .collect()
}

// Posterize.gdshaderinc — with checkerboard dithering.
pub(super) fn fx_posterize(
    src: &[Color32],
    w: usize,
    h: usize,
    p: &EffectParams,
    sel: Option<(i32, i32, i32, i32)>,
) -> Vec<Color32> {
    let levels = p.f("Colors").max(1.0);
    let dith = p.f("Dither");
    let mut out = src.to_vec();
    for y in 0..h {
        for x in 0..w {
            if !in_sel(sel, x as i32, y as i32) { continue; }
            let c = rgba(src[y * w + x]);
            let checker = ((x + y) % 2) as f32;
            let mut o = [0.0f32; 4];
            for k in 0..3 {
                let up = (q(c[k]) * levels + dith).round() / levels;
                let dn = (q(c[k]) * levels - dith).round() / levels;
                o[k] = up * checker + dn * (1.0 - checker);
            }
            o[3] = c[3];
            out[y * w + x] = pack(o);
        }
    }
    out
}

// GradientMap.gdshaderinc — luminance → colour from three anchor points.
pub(super) fn fx_gradient_map(
    src: &[Color32],
    w: usize,
    h: usize,
    p: &EffectParams,
    sel: Option<(i32, i32, i32, i32)>,
) -> Vec<Color32> {
    let shadow = rgba(p.color("Shadow"));
    let mid = rgba(p.color("Mid"));
    let high = rgba(p.color("Highlight"));
    let mut out = src.to_vec();
    for y in 0..h {
        for x in 0..w {
            if !in_sel(sel, x as i32, y as i32) { continue; }
            let c = rgba(src[y * w + x]);
            let v = 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
            let g = if v < 0.5 {
                let t = v * 2.0;
                [lerp(shadow[0], mid[0], t), lerp(shadow[1], mid[1], t), lerp(shadow[2], mid[2], t),
                 lerp(shadow[3], mid[3], t)]
            } else {
                let t = (v - 0.5) * 2.0;
                [lerp(mid[0], high[0], t), lerp(mid[1], high[1], t), lerp(mid[2], high[2], t),
                 lerp(mid[3], high[3], t)]
            };
            out[y * w + x] = pack([g[0], g[1], g[2], c[3] * g[3]]);
        }
    }
    out
}
