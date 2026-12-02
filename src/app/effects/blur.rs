//! Blur and pixelize effects.

use super::*;

// ── Blur ──────────────────────────────────────────────

// Pixelize.gdshaderinc — sample from a "large pixel".
pub(super) fn fx_pixelize(
    src: &[Color32],
    w: usize,
    h: usize,
    p: &EffectParams,
    sel: Option<(i32, i32, i32, i32)>,
) -> Vec<Color32> {
    let bx = (p.i("Size X").max(1)) as f32;
    let by = (p.i("Size Y").max(1)) as f32;
    let mut out = src.to_vec();
    for y in 0..h {
        for x in 0..w {
            if !in_sel(sel, x as i32, y as i32) { continue; }
            let sx = (((x as f32 + 0.5) / bx).round() as i32 * bx as i32).clamp(0, w as i32 - 1);
            let sy = (((y as f32 + 0.5) / by).round() as i32 * by as i32).clamp(0, h as i32 - 1);
            out[y * w + x] = src[sy as usize * w + sx as usize];
        }
    }
    out
}

/// Sample with clamping at the edges (the texture in the shader is repeat_disable/clamp).
#[inline]
fn at(src: &[Color32], w: i32, h: i32, x: i32, y: i32) -> [f32; 4] {
    rgba(src[y.clamp(0, h - 1) as usize * w as usize + x.clamp(0, w - 1) as usize])
}

/// Weighted colour accumulation: rgb is averaged weighted by alpha, while
/// alpha is a plain weighted average (as in the author's shaders).
struct Acc { r: f64, g: f64, b: f64, a: f64, w: f64 }

impl Acc {
    fn new() -> Self { Self { r: 0.0, g: 0.0, b: 0.0, a: 0.0, w: 0.0 } }
    #[inline]
    fn add(&mut self, c: [f32; 4], w: f64) {
        self.r += c[0] as f64 * c[3] as f64 * w;
        self.g += c[1] as f64 * c[3] as f64 * w;
        self.b += c[2] as f64 * c[3] as f64 * w;
        self.a += c[3] as f64 * w;
        self.w += w;
    }
    #[inline]
    fn finish(&self) -> [f32; 4] {
        let rgb = if self.a > 0.0 {
            [(self.r / self.a) as f32, (self.g / self.a) as f32, (self.b / self.a) as f32]
        } else {
            [0.0, 0.0, 0.0]
        };
        let alpha = if self.w > 0.0 { (self.a / self.w) as f32 } else { 0.0 };
        [rgb[0], rgb[1], rgb[2], q(alpha)]
    }
}

// GaussianBlur.gdshaderinc — all four variants from the original.
pub(super) fn fx_gaussian_blur(
    src: &[Color32],
    w: usize,
    h: usize,
    p: &EffectParams,
    sel: Option<(i32, i32, i32, i32)>,
) -> Vec<Color32> {
    let kind = p.choice("Type");
    let amount = p.i("Amount").clamp(0, 32);
    let radius = p.f("Radius").max(0.0);
    let wi = w as i32;
    let hi = h as i32;
    let mut buf: Vec<Color32> = src.to_vec();

    // intermediate pass for the "multi-pass" variants
    let pass = |input: &[Color32], dx: bool, iterations: i32, sigma_scale: f32| -> Vec<Color32> {
        let mut out = input.to_vec();
        for y in 0..hi {
            for x in 0..wi {
                if !in_sel(sel, x, y) { continue; }
                let mut acc = Acc::new();
                for k in -iterations..=iterations {
                    let kf = k as f32;
                    let weight = (-(kf * kf) / (2.0 * sigma_scale.max(0.5) * sigma_scale.max(0.5))).exp();
                    let (sx, sy) = if dx { (x + k, y) } else { (x, y + k) };
                    acc.add(at(input, wi, hi, sx, sy), weight as f64);
                }
                out[y as usize * w + x as usize] = pack(acc.finish());
            }
        }
        out
    };

    match kind {
        // Xor's Gaussian Blur — spiral sampling
        0 => {
            const ITER: i32 = 16;
            const QUALITY: i32 = 4;
            for y in 0..hi {
                for x in 0..wi {
                    if !in_sel(sel, x, y) { continue; }
                    let mut acc = Acc::new();
                    acc.add(at(src, wi, hi, x, y), 1.0);
                    for d in 0..ITER {
                        let theta = std::f32::consts::TAU * d as f32 / ITER as f32;
                        let (cs, sn) = (theta.cos(), theta.sin());
                        for step in 1..=QUALITY {
                            let i_f = step as f32 / QUALITY as f32;
                            let rad = amount as f32 * i_f;
                            let weight = (-(i_f * i_f) * 0.5).exp();
                            let sx = (x as f32 + cs * rad).round() as i32;
                            let sy = (y as f32 + sn * rad).round() as i32;
                            acc.add(at(src, wi, hi, sx, sy), weight as f64);
                        }
                    }
                    buf[y as usize * w + x as usize] = pack(acc.finish());
                }
            }
        }
        // Monk's Multi-Pass Blur — separable, with decay over iterations
        1 => {
            let iter = amount.max(1);
            let horiz = pass(src, true, iter, (iter as f32 * 0.8).sqrt().max(1.0));
            buf = pass(&horiz, false, iter, (iter as f32 * 0.8).sqrt().max(1.0));
        }
        // NoDev's Single-Pass Blur — linear sampling in both directions
        2 => {
            let n = amount;
            let sigma = (amount as f32 * 0.7).max(1.0);
            for y in 0..hi {
                for x in 0..wi {
                    if !in_sel(sel, x, y) { continue; }
                    let mut acc = Acc::new();
                    for k in -n..=n {
                        let d = k as f32 / std::f32::consts::PI;
                        let a = (d.cos() * radius * k as f32).round() as i32;
                        let b = (d.sin() * radius * k as f32).round() as i32;
                        let weight = (-((k * k) as f32) / (2.0 * sigma * sigma)).exp();
                        acc.add(at(src, wi, hi, x + a, y + b), weight as f64);
                    }
                    buf[y as usize * w + x as usize] = pack(acc.finish());
                }
            }
        }
        // NoDev's Multi-Pass Blur
        _ => {
            let n = amount;
            let sigma = (amount as f32 * 0.7).max(1.0);
            let horiz = pass(src, true, n, sigma);
            buf = pass(&horiz, false, n, sigma);
        }
    }
    buf
}
