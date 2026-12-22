use std::collections::HashSet;
use std::sync::Arc;

use eframe::egui::{Color32, Pos2};

use super::Document;
use crate::color::blend_over;
use crate::constants::{BrushShape, PaintMode};

pub(crate) fn checker_cell(zoom: f32) -> i32 {
    ((crate::constants::checker_px() / zoom.max(0.1)).round() as i32).max(1)
}

/// Stamp one brush pixel. Full transparency means "eraser" (the eraser tool
/// and right-click pass `Color32::TRANSPARENT`). Other colours either blend
/// over the existing pixel (normal) or replace it completely ("full fill").
/// `touched` deduplicates dabs inside one stroke so a translucent brush does
/// not build up on itself.
#[inline]
fn stamp(
    pixels: &mut [Color32],
    i: usize,
    color: Color32,
    touched: &mut HashSet<usize>,
    mode: PaintMode,
) {
    if color.a() == 0 {
        pixels[i] = Color32::TRANSPARENT;
        return;
    }
    if !touched.insert(i) {
        return;
    }
    pixels[i] = match mode {
        PaintMode::Blend => blend_over(color, pixels[i]),
        PaintMode::Overwrite => color,
    };
}

fn brush_mask(dx: i32, dy: i32, b: i32, shape: BrushShape) -> bool {
    match shape {
        BrushShape::Square => true,
        BrushShape::Round => {
            let r = b as f32 / 2.0;
            let ox = dx as f32 + 0.5 - r;
            let oy = dy as f32 + 0.5 - r;
            ox * ox + oy * oy <= r * r
        }
    }
}

impl Document {
    pub(crate) fn pixels_mut(&mut self, layer_idx: usize) -> &mut Vec<Color32> {
        Arc::make_mut(&mut self.layers[layer_idx].cels[self.active_frame])
    }

    /// Flattens visible layers with normal source-over alpha compositing.
    /// Layers are walked bottom-to-top so each one blends over everything
    /// below it; a translucent pixel no longer hides the layer underneath.
    pub(crate) fn composite(&self) -> Vec<Color32> {
        let mut out = vec![Color32::TRANSPARENT; self.width * self.height];
        for layer in &self.layers {
            if !layer.visible { continue; }
            for (i, &p) in layer.cels[self.active_frame].iter().enumerate() {
                out[i] = blend_over(p, out[i]);
            }
        }
        out
    }

    pub(crate) fn composite_display(&mut self) -> &Vec<Color32> {
        let ck_a = Color32::from_gray(200);
        let ck_b = Color32::from_gray(180);
        let cell = checker_cell(self.zoom) as usize;
        let n = self.width * self.height;
        self.display_buf.clear();
        self.display_buf.reserve(n);
        for y in 0..self.height {
            for x in 0..self.width {
                let idx = y * self.width + x;
                let mut c = Color32::TRANSPARENT;
                for layer in &self.layers {
                    if !layer.visible { continue; }
                    c = blend_over(layer.cels[self.active_frame][idx], c);
                }
                let cb = if ((x / cell) + (y / cell)).is_multiple_of(2) { ck_a } else { ck_b };
                self.display_buf.push(blend_over(c, cb));
            }
        }
        &self.display_buf
    }

    /// Erases every layer's active-frame cel as one undoable action.
    pub(crate) fn clear_all_layers(&mut self) {
        self.push_undo();
        let blank = Arc::new(vec![Color32::TRANSPARENT; self.width * self.height]);
        for layer in &mut self.layers {
            layer.cels[self.active_frame] = blank.clone();
        }
        self.canvas_dirty = true;
    }

    pub(crate) fn paint_pixel(
        &mut self,
        px: i32,
        py: i32,
        color: Color32,
        brush: f32,
        shape: BrushShape,
        mode: PaintMode,
    ) {
        let idx = self.active_layer;
        if idx >= self.layers.len() { return; }
        let w = self.width as i32;
        let h = self.height as i32;
        let b = brush.round() as i32;
        let half = (b - 1) / 2;
        let sel = self.sel;
        let mut touched = std::mem::take(&mut self.stroke_touched);
        let pixels = self.pixels_mut(idx);
        for dy in 0..b {
            for dx in 0..b {
                if !brush_mask(dx, dy, b, shape) { continue; }
                let x = px + dx - half;
                let y = py + dy - half;
                let in_sel = match sel {
                    Some((x0, y0, x1, y1)) => x >= x0 && x <= x1 && y >= y0 && y <= y1,
                    None => true,
                };
                if x >= 0 && x < w && y >= 0 && y < h && in_sel {
                    stamp(pixels, (y * w + x) as usize, color, &mut touched, mode);
                }
            }
        }
        self.stroke_touched = touched;
        self.canvas_dirty = true;
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn paint_line(
        &mut self,
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
        color: Color32,
        brush: f32,
        shape: BrushShape,
        mode: PaintMode,
    ) {
        let idx = self.active_layer;
        if idx >= self.layers.len() { return; }
        let w = self.width as i32;
        let h = self.height as i32;
        let b = brush.round() as i32;
        let half = (b - 1) / 2;
        let sel = self.sel;
        let mut touched = std::mem::take(&mut self.stroke_touched);
        let pixels = self.pixels_mut(idx);
        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        let mut cx = x0;
        let mut cy = y0;
        loop {
            for dy2 in 0..b {
                for dx2 in 0..b {
                    if !brush_mask(dx2, dy2, b, shape) { continue; }
                    let x = cx + dx2 - half;
                    let y = cy + dy2 - half;
                    let in_sel = match sel {
                        Some((x0s, y0s, x1s, y1s)) => x >= x0s && x <= x1s && y >= y0s && y <= y1s,
                        None => true,
                    };
                    if x >= 0 && x < w && y >= 0 && y < h && in_sel {
                        stamp(pixels, (y * w + x) as usize, color, &mut touched, mode);
                    }
                }
            }
            if cx == x1 && cy == y1 { break; }
            let e2 = 2 * err;
            if e2 >= dy { err += dy; cx += sx; }
            if e2 <= dx { err += dx; cy += sy; }
        }
        self.stroke_touched = touched;
        self.canvas_dirty = true;
    }

    pub(crate) fn flood_fill(&mut self, px: i32, py: i32, new: Color32, mode: PaintMode) {
        let idx = self.active_layer;
        if idx >= self.layers.len() { return; }
        let w = self.width as i32;
        let h = self.height as i32;
        if px < 0 || px >= w || py < 0 || py >= h { return; }
        let sel = self.sel;
        let in_sel = match sel {
            Some((x0, y0, x1, y1)) => px >= x0 && px <= x1 && py >= y0 && py <= y1,
            None => true,
        };
        if !in_sel { return; }
        let target = self.layers[idx].cels[self.active_frame][(py * w + px) as usize];
        if target == new { return; }
        let pixels = self.pixels_mut(idx);
        let mut stack = vec![(px, py)];
        while let Some((cx, cy)) = stack.pop() {
            let i = cy * w + cx;
            let in_s = match sel {
                Some((x0, y0, x1, y1)) => cx >= x0 && cx <= x1 && cy >= y0 && cy <= y1,
                None => true,
            };
            if !in_s { continue; }
            if pixels[i as usize] != target { continue; }
            // A translucent fill composites over existing pixels (Blend) or
            // replaces them as-is (Overwrite). If the result equals the target,
            // do not revisit this pixel through its neighbours (that would loop).
            let filled = if new.a() == 0 {
                Color32::TRANSPARENT
            } else {
                match mode {
                    PaintMode::Blend => blend_over(new, target),
                    PaintMode::Overwrite => new,
                }
            };
            if filled == target { continue; }
            pixels[i as usize] = filled;
            if cx > 0     { stack.push((cx - 1, cy)); }
            if cx + 1 < w { stack.push((cx + 1, cy)); }
            if cy > 0     { stack.push((cx, cy - 1)); }
            if cy + 1 < h { stack.push((cx, cy + 1)); }
        }
        self.canvas_dirty = true;
    }

    pub(crate) fn mirror_horizontal(&mut self) {
        let idx = self.active_layer;
        if idx >= self.layers.len() { return; }
        let w = self.width;
        let h = self.height;
        let pixels = self.pixels_mut(idx);
        for y in 0..h {
            for x in 0..w / 2 {
                let a = y * w + x;
                let b = y * w + (w - 1 - x);
                pixels.swap(a, b);
            }
        }
        self.canvas_dirty = true;
    }

    pub(crate) fn mirror_vertical(&mut self) {
        let idx = self.active_layer;
        if idx >= self.layers.len() { return; }
        let w = self.width;
        let h = self.height;
        let pixels = self.pixels_mut(idx);
        for y in 0..h / 2 {
            for x in 0..w {
                let a = y * w + x;
                let b = (h - 1 - y) * w + x;
                pixels.swap(a, b);
            }
        }
        self.canvas_dirty = true;
    }

    pub(crate) fn screen_to_pixel(&self, pos: Pos2, origin: Pos2) -> (i32, i32) {
        let r = pos - origin;
        ((r.x / self.zoom).floor() as i32, (r.y / self.zoom).floor() as i32)
    }
}
