//! Effects ported from the open-source Pixelorama project
//! (<https://github.com/Orama-Interactive/Pixelorama>).
//!
//! In the original the effects are GLSL shaders
//! (`src/Shaders/Effects/*.gdshaderinc`), and the list and categories come
//! from the Effects menu
//! (`src/UI/TopMenuContainer/TopMenuContainer.gd::_setup_effects_menu`).
//! Here the same effects are rewritten as ordinary CPU code over `Vec<Color32>`.
//!
//! The package structure mirrors the original:
//!   * `Cat`      — menu categories (Transform / Color / Procedural / Blur);
//!   * `EffectDef` — effect description: name, category and parameter list;
//!   * `EffectParams` — parameter values (numbers / flags / colours).
//!
//! Parameter values are stored "flat" (by name) so the effect list can be
//! extended with new rows in `EFFECTS` without touching the logic.

use std::collections::HashMap;

use eframe::egui::Color32;

use crate::color::{hsv_to_rgb, rgb_to_hsv};

// ── categories (as in the original Effects menu) ──────

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cat {
    Transform,
    Color,
    Procedural,
    Blur,
}

impl Cat {
    pub fn name(self) -> &'static str {
        match self {
            Cat::Transform => "Transform",
            Cat::Color => "Color",
            Cat::Procedural => "Procedural",
            Cat::Blur => "Blur",
        }
    }
}

pub const CATS: [Cat; 4] = [Cat::Transform, Cat::Color, Cat::Procedural, Cat::Blur];

// ── parameter types ───────────────────────────────────

#[derive(Clone, Copy)]
pub enum PT {
    /// slider with a step of 1
    I(i32, i32),
    /// slider with a fractional step
    F(f32, f32),
    /// checkbox
    B,
    /// colour picker
    C,
    /// segmented choice between several options
    E(&'static [&'static str]),
}

pub struct ParamDef {
    pub name: &'static str,
    pub ty: PT,
}

const fn i_(name: &'static str, min: i32, max: i32) -> ParamDef {
    ParamDef { name, ty: PT::I(min, max) }
}
const fn f_(name: &'static str, min: f32, max: f32) -> ParamDef {
    ParamDef { name, ty: PT::F(min, max) }
}
const fn b_(name: &'static str) -> ParamDef {
    ParamDef { name, ty: PT::B }
}
const fn c_(name: &'static str) -> ParamDef {
    ParamDef { name, ty: PT::C }
}
const fn e_(name: &'static str, labels: &'static [&'static str]) -> ParamDef {
    ParamDef { name, ty: PT::E(labels) }
}

// ── the effects themselves ─────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EffectKind {
    // Transform
    OffsetScale,
    Mirror,
    Rotate,
    FlatToIsometric,
    // Color
    Invert,
    Desaturate,
    Hsv,
    BrightnessContrast,
    ColorCurves,
    Palettize,
    Posterize,
    GradientMap,
    // Procedural
    Outline,
    DropShadow,
    Gradient,
    // Blur
    Pixelize,
    GaussianBlur,
}

pub struct EffectDef {
    pub kind: EffectKind,
    pub name: &'static str,
    pub cat: Cat,
    pub params: &'static [ParamDef],
}

/// The order of `EffectKind` variants must match the order of `EFFECTS`
/// (enforced by the test at the bottom of the file).
pub static EFFECTS: &[EffectDef] = &[
    // ── Transform ────────────────────────────────────
    EffectDef {
        kind: EffectKind::OffsetScale,
        name: "Offset & Scale",
        cat: Cat::Transform,
        params: &[
            i_("Offset X", -64, 64),
            i_("Offset Y", -64, 64),
            f_("Scale", 1.0, 400.0),
            b_("Wrap Around"),
        ],
    },
    EffectDef {
        kind: EffectKind::Mirror,
        name: "Mirror Image",
        cat: Cat::Transform,
        params: &[b_("Horizontal"), b_("Vertical")],
    },
    EffectDef {
        kind: EffectKind::Rotate,
        name: "Rotate Image",
        cat: Cat::Transform,
        params: &[f_("Angle", -180.0, 180.0)],
    },
    EffectDef {
        kind: EffectKind::FlatToIsometric,
        name: "Flat to Isometric",
        cat: Cat::Transform,
        params: &[i_("Origin", 0, 64), i_("Step", 0, 16), i_("Deadzone", 0, 16)],
    },
    // ── Color ────────────────────────────────────────
    EffectDef {
        kind: EffectKind::Invert,
        name: "Invert Colors",
        cat: Cat::Color,
        params: &[b_("Red"), b_("Green"), b_("Blue"), b_("Alpha")],
    },
    EffectDef {
        kind: EffectKind::Desaturate,
        name: "Desaturation",
        cat: Cat::Color,
        params: &[b_("Red"), b_("Green"), b_("Blue"), b_("Alpha")],
    },
    EffectDef {
        kind: EffectKind::Hsv,
        name: "Adjust Hue/Sat/Value",
        cat: Cat::Color,
        params: &[
            i_("Hue", -180, 180),
            i_("Saturation", -100, 100),
            i_("Value", -100, 100),
            b_("Wrap Overflowing"),
        ],
    },
    EffectDef {
        kind: EffectKind::BrightnessContrast,
        name: "Adjust Brightness/Contrast",
        cat: Cat::Color,
        params: &[
            i_("Brightness", -100, 100),
            i_("Contrast", 0, 300),
            i_("Saturation", 0, 300),
            i_("Red Shift", -100, 100),
            i_("Green Shift", -100, 100),
            i_("Blue Shift", -100, 100),
            b_("Wrap Overflowing"),
        ],
    },
    EffectDef {
        kind: EffectKind::ColorCurves,
        name: "Color Curves",
        cat: Cat::Color,
        params: &[
            f_("Red Gamma", 0.1, 4.0),
            f_("Red Black", 0.0, 1.0),
            f_("Red White", 0.0, 1.0),
            f_("Green Gamma", 0.1, 4.0),
            f_("Green Black", 0.0, 1.0),
            f_("Green White", 0.0, 1.0),
            f_("Blue Gamma", 0.1, 4.0),
            f_("Blue Black", 0.0, 1.0),
            f_("Blue White", 0.0, 1.0),
        ],
    },
    EffectDef {
        kind: EffectKind::Palettize,
        name: "Palettize",
        cat: Cat::Color,
        params: &[i_("Colors", 2, 64)],
    },
    EffectDef {
        kind: EffectKind::Posterize,
        name: "Posterize",
        cat: Cat::Color,
        params: &[f_("Colors", 1.0, 32.0), f_("Dither", 0.0, 0.5)],
    },
    EffectDef {
        kind: EffectKind::GradientMap,
        name: "Gradient Map",
        cat: Cat::Color,
        params: &[
            c_("Shadow"),
            c_("Mid"),
            c_("Highlight"),
        ],
    },
    // ── Procedural ───────────────────────────────────
    EffectDef {
        kind: EffectKind::Outline,
        name: "Outline",
        cat: Cat::Procedural,
        params: &[
            c_("Color"),
            i_("Width", 0, 10),
            e_("Brush", &["Diamond", "Circle", "Square"]),
            b_("Inside"),
            b_("Border Only"),
        ],
    },
    EffectDef {
        kind: EffectKind::DropShadow,
        name: "Drop Shadow",
        cat: Cat::Procedural,
        params: &[i_("Offset X", -32, 32), i_("Offset Y", -32, 32), c_("Color")],
    },
    EffectDef {
        kind: EffectKind::Gradient,
        name: "Gradient",
        cat: Cat::Procedural,
        params: &[
            c_("From"),
            c_("To"),
            e_("Shape", &["Linear", "Radial"]),
            e_("Repeat", &["None", "Repeat", "Mirrored"]),
            f_("Angle", 0.0, 360.0),
            f_("Size", 0.05, 2.0),
            f_("Position", -0.5, 0.5),
            b_("Dithering"),
        ],
    },
    // ── Blur ─────────────────────────────────────────
    EffectDef {
        kind: EffectKind::Pixelize,
        name: "Pixelize",
        cat: Cat::Blur,
        params: &[i_("Size X", 1, 64), i_("Size Y", 1, 64)],
    },
    EffectDef {
        kind: EffectKind::GaussianBlur,
        name: "Gaussian Blur",
        cat: Cat::Blur,
        params: &[
            e_("Type", &["Spiral", "Monk's", "NoDev Single", "NoDev Multi"]),
            i_("Amount", 0, 32),
            f_("Radius", 0.0, 32.0),
        ],
    },
];

pub fn def(kind: EffectKind) -> &'static EffectDef {
    debug_assert_eq!(EFFECTS[kind as usize].kind, kind);
    &EFFECTS[kind as usize]
}

/// Parameter values for an effect. Stored by name rather than by index so
/// adding a parameter to `EFFECTS` does not break existing code.
pub struct EffectParams {
    pub kind: EffectKind,
    /// numbers (sliders) — integers and floats are stored together
    pub num: Vec<f64>,
    /// checkboxes and segmented-choice values (index into `E`)
    pub flag: Vec<f64>,
    /// colours
    pub col: Vec<Color32>,
}

impl EffectParams {
    /// Default parameters for an effect (values are the midpoints of the
    /// ranges, as in the Pixelorama dialogs).
    pub fn new(kind: EffectKind) -> Self {
        let d = def(kind);
        let mut num = Vec::new();
        let mut flag = Vec::new();
        let mut col = Vec::new();
        for p in d.params {
            match p.ty {
                PT::I(..) | PT::F(..) => num.push(default_num(p)),
                PT::B => flag.push(if default_bool(p.name) { 1.0 } else { 0.0 }),
                PT::C => col.push(default_color(p.name)),
                PT::E(_) => flag.push(0.0),
            }
        }
        Self { kind, num, flag, col }
    }

    pub fn def(&self) -> &'static EffectDef {
        def(self.kind)
    }

    /// Whether the current effect has a parameter with this name.
    /// Needed by the UI: the parameter list may still be from the previous
    /// effect, and then it cannot be addressed by name.
    pub fn has(&self, name: &str) -> bool {
        self.def().params.iter().any(|p| p.name == name)
    }

    fn num_ix(&self, name: &str) -> usize {
        let mut n = 0usize;
        for p in self.def().params {
            match p.ty {
                PT::I(_, _) | PT::F(_, _) => {
                    if p.name == name {
                        return n;
                    }
                    n += 1;
                }
                _ => {}
            }
        }
        panic!("unknown numeric effect param: {name}");
    }

    fn flag_ix(&self, name: &str) -> usize {
        let mut n = 0usize;
        for p in self.def().params {
            match p.ty {
                PT::B | PT::E(_) => {
                    if p.name == name {
                        return n;
                    }
                    n += 1;
                }
                _ => {}
            }
        }
        panic!("unknown flag effect param: {name}");
    }

    fn col_ix(&self, name: &str) -> usize {
        let mut n = 0usize;
        for p in self.def().params {
            if matches!(p.ty, PT::C) {
                if p.name == name {
                    return n;
                }
                n += 1;
            }
        }
        panic!("unknown color effect param: {name}");
    }

    // ── value access ──
    pub fn f(&self, name: &str) -> f32 {
        self.num[self.num_ix(name)] as f32
    }
    /// Reference to a numeric parameter — for UI sliders.
    pub fn num_mut(&mut self, name: &str) -> &mut f64 {
        let i = self.num_ix(name);
        &mut self.num[i]
    }
    /// Integer slider value (rounded).
    pub fn i(&self, name: &str) -> i32 {
        self.num[self.num_ix(name)].round() as i32
    }
    pub fn flag(&self, name: &str) -> bool {
        self.flag[self.flag_ix(name)] > 0.5
    }
    pub fn set_flag(&mut self, name: &str, v: bool) {
        let i = self.flag_ix(name);
        self.flag[i] = if v { 1.0 } else { 0.0 };
    }
    /// Index of the selected option for `PT::E`.
    pub fn choice(&self, name: &str) -> usize {
        self.flag[self.flag_ix(name)].round().max(0.0) as usize
    }
    pub fn set_choice(&mut self, name: &str, v: usize) {
        let i = self.flag_ix(name);
        self.flag[i] = v as f64;
    }
    pub fn color(&self, name: &str) -> Color32 {
        self.col[self.col_ix(name)]
    }
    pub fn set_color(&mut self, name: &str, c: Color32) {
        let i = self.col_ix(name);
        self.col[i] = c;
    }

    /// State signature — used as the preview cache key and as the egui
    /// animation ID so the preview is not recomputed without changes.
    pub fn signature(&self) -> String {
        let d = self.def();
        let mut s = String::with_capacity(64);
        s.push_str(d.name);
        for p in d.params {
            s.push('|');
            s.push_str(p.name);
            s.push('=');
            match p.ty {
                PT::I(..) | PT::F(..) => s.push_str(&format!("{:.3}", self.num[self.num_ix(p.name)])),
                PT::B | PT::E(_) => s.push_str(&format!("{}", self.flag[self.flag_ix(p.name)])),
                PT::C => s.push_str(&format!("{:?}", self.col[self.col_ix(p.name)])),
            }
        }
        s
    }
}

/// Default values — as in the Pixelorama dialogs.
fn default_num(pd: &ParamDef) -> f64 {
    let name = pd.name;
    // The same names occur in different effects, so some defaults differ by
    // the parameter range.
    let (lo, hi) = match pd.ty {
        PT::I(lo, hi) => (lo, hi),
        PT::F(lo, hi) => (lo as i32, hi as i32),
        _ => (0, 0),
    };
    match name {
        // Transform
        "Scale" => 100.0,
        "Step" => 2.0,
        "Origin" => 32.0,
        // Color
        "Contrast" => 100.0,
        "Saturation" if lo < 0 => 0.0,   // shift in HSV
        "Saturation" => 100.0,           // multiplier in Brightness/Contrast
        "Black" => 0.0,
        "White" => 1.0,
        "Gamma" => 1.0,
        "Colors" => match pd.ty {
            PT::I(..) => 16.0, // Palettize
            _ => 2.0,          // Posterize
        },
        "Dither" => 0.0,
        // Procedural
        "Width" => 1.0,
        // the shadow is offset by 5,5 by default (as in DropShadow.gdshaderinc),
        // while Offset & Scale has a zero offset by default
        "Offset X" | "Offset Y" => match (lo, hi) {
            (-32, 32) => 5.0,
            _ => 0.0,
        },
        "Angle" => 0.0,
        "Size" => 1.0,
        "Position" => 0.0,
        // Blur
        "Size X" | "Size Y" => 2.0,
        "Amount" => 8.0,
        "Radius" => 1.0,
        // Hue/Value — neutral shift
        "Hue" | "Value" => 0.0,
        _ => 0.0,
    }
}

fn default_bool(name: &str) -> bool {
    // channel checkboxes and horizontal mirroring are on, everything else is off
    matches!(name, "Red" | "Green" | "Blue" | "Horizontal")
}

fn default_color(name: &str) -> Color32 {
    match name {
        // shadow and outline are black by default
        "Color" => Color32::from_rgb(0, 0, 0),
        "Shadow" => Color32::from_rgb(0, 0, 0),
        "Mid" => Color32::from_rgb(128, 128, 128),
        "Highlight" => Color32::from_rgb(255, 255, 255),
        "From" => Color32::from_rgb(0, 0, 0),
        "To" => Color32::from_rgb(255, 255, 255),
        _ => Color32::WHITE,
    }
}

// ── colour conversions ────────────────────────────────

/// sRGB channel → linear (for correct luminance, as in Desaturate.gdshaderinc).
#[inline]
fn srgb_to_linear(x: f32) -> f32 {
    if x < 0.04045 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) }
}

#[inline]
fn linear_to_srgb(x: f32) -> f32 {
    if x > 0.0031308 { 1.055 * x.powf(1.0 / 2.4) - 0.055 } else { x * 12.92 }
}

#[inline]
fn q(v: f32) -> f32 { v.clamp(0.0, 1.0) }

#[inline]
fn b255(v: f32) -> u8 { (q(v) * 255.0 + 0.5) as u8 }

/// `Color32` → non-linear RGBA in the 0..1 range.
#[inline]
fn rgba(c: Color32) -> [f32; 4] {
    let s = c.to_srgba_unmultiplied();
    [s[0] as f32 / 255.0, s[1] as f32 / 255.0, s[2] as f32 / 255.0, s[3] as f32 / 255.0]
}

#[inline]
fn pack(c: [f32; 4]) -> Color32 {
    Color32::from_rgba_unmultiplied(b255(c[0]), b255(c[1]), b255(c[2]), b255(c[3]))
}

#[inline]
fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }

/// Is the pixel inside the selection? `None` means no selection, i.e. the whole layer.
#[inline]
fn in_sel(sel: Option<(i32, i32, i32, i32)>, x: i32, y: i32) -> bool {
    match sel {
        Some((x0, y0, x1, y1)) => x >= x0 && x <= x1 && y >= y0 && y <= y1,
        None => true,
    }
}

/// Shifts a value along the 0..max scale: clamped, or wrapped across the edge
/// (the `Wrap Overflowing` flag in the original shaders).
#[inline]
fn shift_scale(v: i32, d: i32, max: i32, wrap: bool) -> i32 {
    if d == 0 { return v; }
    let s = v + d;
    if wrap { s.rem_euclid(max.max(1)) } else { s.clamp(0, max) }
}

// ── main entry point ──────────────────────────────────

/// Applies an effect to layer pixels. `pixels.len()` must be `w * h`.
pub fn apply(
    pixels: &mut Vec<Color32>,
    w: usize,
    h: usize,
    p: &EffectParams,
    sel: Option<(i32, i32, i32, i32)>,
) {
    if w == 0 || h == 0 || pixels.len() != w * h {
        return;
    }
    let src = std::mem::take(pixels);
    let out = run(p.kind, &src, w, h, p, sel);
    *pixels = out;
}

fn run(
    kind: EffectKind,
    src: &[Color32],
    w: usize,
    h: usize,
    p: &EffectParams,
    sel: Option<(i32, i32, i32, i32)>,
) -> Vec<Color32> {
    match kind {
        EffectKind::Invert => fx_invert(src, w, h, p, sel),
        EffectKind::Desaturate => fx_desaturate(src, w, h, p, sel),
        EffectKind::Hsv => fx_hsv(src, w, h, p, sel),
        EffectKind::BrightnessContrast => fx_brightness_contrast(src, w, h, p, sel),
        EffectKind::ColorCurves => fx_color_curves(src, w, h, p, sel),
        EffectKind::Palettize => fx_palettize(src, w, h, p, sel),
        EffectKind::Posterize => fx_posterize(src, w, h, p, sel),
        EffectKind::GradientMap => fx_gradient_map(src, w, h, p, sel),
        EffectKind::Outline => fx_outline(src, w, h, p, sel),
        EffectKind::DropShadow => fx_drop_shadow(src, w, h, p, sel),
        EffectKind::Gradient => fx_gradient(src, w, h, p, sel),
        EffectKind::Pixelize => fx_pixelize(src, w, h, p, sel),
        EffectKind::GaussianBlur => fx_gaussian_blur(src, w, h, p, sel),
        EffectKind::OffsetScale => fx_offset_scale(src, w, h, p, sel),
        EffectKind::Mirror => fx_mirror(src, w, h, p, sel),
        EffectKind::Rotate => fx_rotate(src, w, h, p, sel),
        EffectKind::FlatToIsometric => fx_flat_to_isometric(src, w, h, p, sel),
    }
}
mod blur;
mod color;
mod procedural;
mod transform;

use self::{blur::*, color::*, procedural::*, transform::*};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effect_kinds_match_table_order() {
        for (i, d) in EFFECTS.iter().enumerate() {
            assert_eq!(d.kind as usize, i, "EFFECTS[{i}] = {:?} out of order", d.kind);
        }
        assert_eq!(EFFECTS.len(), 17, "все 17 эффектов меню Effects Pixelorama");
    }

    #[test]
    fn every_effect_has_reachable_params() {
        for (i, d) in EFFECTS.iter().enumerate() {
            let p = EffectParams::new(d.kind);
            for pd in d.params {
                match pd.ty {
                    PT::I(..) | PT::F(..) => { let _ = p.f(pd.name); }
                    PT::B => { let _ = p.flag(pd.name); }
                    PT::C => { let _ = p.color(pd.name); }
                    PT::E(_) => { let _ = p.choice(pd.name); }
                }
            }
            let _ = p.signature();
            let _ = i;
        }
    }

    #[test]
    fn all_effects_run_on_a_small_image() {
        let (w, h) = (8usize, 8usize);
        let mut px: Vec<Color32> = (0..w * h)
            .map(|i| Color32::from_rgba_unmultiplied((i * 7 % 256) as u8, 40, 200, 255))
            .collect();
        for d in EFFECTS {
            let p = EffectParams::new(d.kind);
            let mut copy = px.clone();
            apply(&mut copy, w, h, &p, Some((1, 1, 6, 6)));
            assert_eq!(copy.len(), w * h, "{:?} изменил размер буфера", d.name);
            px = copy;
        }
    }

    #[test]
    fn invert_honors_per_channel_flags() {
        let w = 4;
        let h = 4;
        let mut px = vec![Color32::from_rgba_unmultiplied(10, 20, 30, 255); w * h];
        let mut p = EffectParams::new(EffectKind::Invert);
        apply(&mut px, w, h, &p, None);
        assert_eq!(px[0].to_srgba_unmultiplied(), [245, 235, 225, 255]);
        // disable R — it should stay 245 (no inversion happened)
        p.set_flag("Red", false);
        apply(&mut px, w, h, &p, None);
        assert_eq!(
            px[0].to_srgba_unmultiplied(),
            [245, 20, 30, 255],
            "Red=false не должен инвертировать R"
        );
    }

    #[test]
    fn selection_is_respected() {
        let w = 4;
        let h = 4;
        let mut px = vec![Color32::from_rgba_unmultiplied(0, 0, 0, 255); w * h];
        let p = EffectParams::new(EffectKind::Invert);
        apply(&mut px, w, h, &p, Some((0, 0, 1, 1)));
        assert_eq!(px[0].r(), 255, "внутри выделения эффект применился");
        assert_eq!(px[3].r(), 0, "вне выделения эффект не применился");
    }
}
