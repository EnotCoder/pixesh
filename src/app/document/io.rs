use std::sync::Arc;

use eframe::egui::Color32;

use super::{Document, Layer};
use crate::constants::ExportBg;

/// Errors produced while reading or writing image files.
///
/// The variants keep the failing operation visible to the user instead of
/// collapsing every failure into an opaque string.
#[derive(Debug)]
pub(crate) enum IoError {
    /// The image could not be decoded.
    Open(image::ImageError),
    /// The image could not be encoded or written.
    Save(image::ImageError),
    /// The decoded image has no pixels.
    EmptyImage,
}

impl std::fmt::Display for IoError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IoError::Open(e) => write!(f, "failed to open: {e}"),
            IoError::Save(e) => write!(f, "failed to save: {e}"),
            IoError::EmptyImage => f.write_str("image has zero size"),
        }
    }
}

impl std::error::Error for IoError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            IoError::Open(e) | IoError::Save(e) => Some(e),
            IoError::EmptyImage => None,
        }
    }
}

impl Document {
    pub(crate) fn add_layer(&mut self) {
        self.push_undo();
        self.layers.push(Layer {
            name: format!("Layer {}", self.layers.len()),
            cels: (0..self.frames)
                .map(|_| Arc::new(vec![Color32::TRANSPARENT; self.width * self.height]))
                .collect(),
            visible: true,
        });
        self.active_layer = self.layers.len() - 1;
        self.canvas_dirty = true;
    }

    pub(crate) fn remove_layer(&mut self, idx: usize) {
        if self.layers.len() <= 1 { return; }
        self.push_undo();
        self.layers.remove(idx);
        if self.active_layer >= self.layers.len() {
            self.active_layer = self.layers.len() - 1;
        }
        self.canvas_dirty = true;
    }

    pub(crate) fn save_png(&self, path: &str, scale: u32, bg: ExportBg) -> Result<(), IoError> {
        let flat = self.composite();
        write_png(&flat, self.width, self.height, path, scale, bg)
    }

    pub(crate) fn save_layer_pngs(&self, dir: &str, scale: u32, bg: ExportBg) -> Result<(), IoError> {
        for layer in &self.layers {
            let safe: String = layer.name.chars().map(|c| match c {
                '/' | '\\' | ':' => '-',
                c => c,
            }).collect();
            let path = format!("{}/{}.png", dir, safe);
            write_png(&layer.cels[self.active_frame], self.width, self.height, &path, scale, bg)?;
        }
        Ok(())
    }

    pub(crate) fn save_png_sheet(&self, path: &str, scale: u32, bg: ExportBg) -> Result<(), IoError> {
        let ow = self.width;
        let oh = self.height;
        let s = scale.max(1) as usize;
        let n = self.frames;
        let w = ow * s * n;
        let h = oh * s;
        let ck_a = [200u8, 200, 200];
        let ck_b = [180u8, 180, 180];
        let mut img = image::RgbaImage::new(w as u32, h as u32);
        for fr in 0..n {
            let flat = self.composite_at(fr);
            let ox = fr * ow * s;
            for gy in 0..h {
                let fy = gy / s;
                for gx in 0..ow * s {
                    let fx = gx / s;
                    let c = flat[fy * ow + fx];
                    let cb = if (fx + fy).is_multiple_of(2) { ck_a } else { ck_b };
                    let px = export_pixel(c, bg, cb);
                    img.put_pixel((ox + gx) as u32, gy as u32, image::Rgba(px));
                }
            }
        }
        img.save(path).map_err(IoError::Save)
    }

    pub(crate) fn save_frame_pngs(&self, dir: &str, base: &str, scale: u32, bg: ExportBg) -> Result<(), IoError> {
        for fr in 0..self.frames {
            let name = format!("{}_{:03}.png", base, fr + 1);
            let path = format!("{}/{}", dir, name);
            let flat = self.composite_at(fr);
            write_png(&flat, self.width, self.height, &path, scale, bg)?;
        }
        Ok(())
    }

    /// Loads an image into this document. Tab name is inferred from file path.
    /// Decoding errors are returned instead of swallowed to surface failures.
    pub(crate) fn load_png(&mut self, path: &str) -> Result<(), IoError> {
        let img = image::open(path).map_err(IoError::Open)?.to_rgba8();
        let p = std::path::Path::new(path);
        let name = p.file_name().map(|n| n.to_string_lossy().into_owned());
        let parent = p.parent().map(|d| d.to_string_lossy().into_owned());
        self.load_rgba_image(img, name.as_deref(), parent.as_deref())
    }

    /// Loads an image from in-memory bytes (used for drag-and-drop payloads that
    /// don't include a filesystem path, common on Wayland).
    pub(crate) fn load_image_bytes(&mut self, bytes: &[u8], name: Option<&str>) -> Result<(), IoError> {
        let img = image::load_from_memory(bytes).map_err(IoError::Open)?.to_rgba8();
        self.load_rgba_image(img, name, None)
    }

    fn load_rgba_image(
        &mut self,
        img: image::RgbaImage,
        name: Option<&str>,
        export_path: Option<&str>,
    ) -> Result<(), IoError> {
        let (w, h) = img.dimensions();
        if w == 0 || h == 0 {
            return Err(IoError::EmptyImage);
        }
        self.push_undo();
        self.frames = 1;
        self.active_frame = 0;
        for layer in &mut self.layers {
            layer.cels = vec![Arc::new(vec![Color32::TRANSPARENT; (w * h) as usize])];
        }
        self.width = w as usize;
        self.height = h as usize;
        let layer = &mut self.layers[0];
        let pixels = Arc::make_mut(&mut layer.cels[self.active_frame]);
        for y in 0..h as usize {
            for x in 0..w as usize {
                let p = img.get_pixel(x as u32, y as u32);
                pixels[y * self.width + x] = Color32::from_rgba_unmultiplied(p[0], p[1], p[2], p[3]);
            }
        }
        self.active_layer = 0;
        self.tex = None;
        self.canvas_dirty = true;
        self.needs_zoom_fit = true;
        // Freshly opened from disk — no unsaved modifications despite push_undo() above
        self.unsaved = false;

        if let Some(parent) = export_path {
            self.export_path = parent.to_owned();
        }
        if let Some(name) = name {
            self.export_name = name.to_owned();
            self.name = name.to_owned();
        }
        Ok(())
    }

    pub(crate) fn resize_canvas(&mut self, new_w: usize, new_h: usize) {
        self.push_undo();
        let ow = self.width;
        let oh = self.height;
        let fr = self.frames;
        for layer in &mut self.layers {
            let new_cels: Vec<Arc<Vec<Color32>>> = (0..fr).map(|f| {
                let mut np = vec![Color32::TRANSPARENT; new_w * new_h];
                let old = &layer.cels[f];
                for y in 0..oh.min(new_h) {
                    for x in 0..ow.min(new_w) {
                        np[y * new_w + x] = old[y * ow + x];
                    }
                }
                Arc::new(np)
            }).collect();
            layer.cels = new_cels;
        }
        self.width = new_w;
        self.height = new_h;
        self.tex = None;
        self.canvas_dirty = true;
    }

    pub(crate) fn crop_to_selection(&mut self) {
        if let Some((x0, y0, x1, y1)) = self.sel {
            let sx = x0.min(x1).max(0) as usize;
            let sy = y0.min(y1).max(0) as usize;
            let ex = (x0.max(x1) as usize).min(self.width - 1);
            let ey = (y0.max(y1) as usize).min(self.height - 1);
            let new_w = ex - sx + 1;
            let new_h = ey - sy + 1;
            if new_w == 0 || new_h == 0 { return; }
            self.push_undo();
            let ow = self.width;
            let fr = self.frames;
            for layer in &mut self.layers {
                let new_cels: Vec<Arc<Vec<Color32>>> = (0..fr).map(|f| {
                    let mut np = vec![Color32::TRANSPARENT; new_w * new_h];
                    let old = &layer.cels[f];
                    for y in 0..new_h {
                        for x in 0..new_w {
                            np[y * new_w + x] = old[(sy + y) * ow + (sx + x)];
                        }
                    }
                    Arc::new(np)
                }).collect();
                layer.cels = new_cels;
            }
            self.width = new_w;
            self.height = new_h;
            self.sel = None;
            self.sel_start = None;
            self.sel_end = None;
            self.tex = None;
            self.canvas_dirty = true;
        }
    }

    pub(crate) fn flatten_layers(&mut self) {
        self.push_undo();
        let mut cels = Vec::with_capacity(self.frames);
        for f in 0..self.frames {
            cels.push(Arc::new(self.composite_at(f)));
        }
        self.layers.clear();
        self.layers.push(Layer {
            name: "Flattened".into(),
            cels,
            visible: true,
        });
        self.active_layer = 0;
        self.canvas_dirty = true;
    }

    pub(crate) fn duplicate_layer(&mut self, idx: usize) {
        self.push_undo();
        let dup = Layer {
            name: format!("{} copy", self.layers[idx].name),
            cels: self.layers[idx].cels.clone(),
            visible: true,
        };
        let insert_pos = (idx + 1).min(self.layers.len());
        self.layers.insert(insert_pos, dup);
        self.active_layer = insert_pos;
        self.canvas_dirty = true;
    }

    pub(crate) fn reorder_layer(&mut self, from: usize, to_visual_slot: usize) -> Vec<usize> {
        let n = self.layers.len();
        if from >= n || n <= 1 {
            return (0..n).collect();
        }

        let mut visual: Vec<usize> = (0..n).rev().collect();
        let from_pos = visual.iter().position(|&x| x == from).unwrap();
        let mut slot = to_visual_slot.min(n);
        if slot > from_pos {
            slot -= 1;
        }
        if slot == from_pos {
            return (0..n).collect();
        }

        self.push_undo();
        visual.remove(from_pos);
        visual.insert(slot, from);

        let new_stack: Vec<usize> = visual.iter().copied().rev().collect();
        let mut slots: Vec<Option<Layer>> =
            std::mem::take(&mut self.layers).into_iter().map(Some).collect();
        self.layers = new_stack
            .iter()
            .map(|&old| slots[old].take().unwrap())
            .collect();

        let mut map = vec![0usize; n];
        for (new_i, &old_i) in new_stack.iter().enumerate() {
            map[old_i] = new_i;
        }
        self.active_layer = map[self.active_layer];
        self.canvas_dirty = true;
        map
    }

    pub(crate) fn scale_image(&mut self, new_w: usize, new_h: usize) {
        if new_w == 0 || new_h == 0 { return; }
        self.push_undo();
        let ow = self.width;
        let oh = self.height;
        let fr = self.frames;
        for layer in &mut self.layers {
            let new_cels: Vec<Arc<Vec<Color32>>> = (0..fr).map(|f| {
                let mut np = vec![Color32::TRANSPARENT; new_w * new_h];
                let old = &layer.cels[f];
                for dy in 0..new_h {
                    for dx in 0..new_w {
                        let sx = (dx as f64 * ow as f64 / new_w as f64) as usize;
                        let sy = (dy as f64 * oh as f64 / new_h as f64) as usize;
                        let sx = sx.min(ow - 1);
                        let sy = sy.min(oh - 1);
                        np[dy * new_w + dx] = old[sy * ow + sx];
                    }
                }
                Arc::new(np)
            }).collect();
            layer.cels = new_cels;
        }
        self.width = new_w;
        self.height = new_h;
        self.tex = None;
        self.canvas_dirty = true;
    }
}

fn write_png(buf: &[Color32], ow: usize, oh: usize, path: &str, scale: u32, bg: ExportBg) -> Result<(), IoError> {
    let w = ow * scale.max(1) as usize;
    let h = oh * scale.max(1) as usize;
    let s = scale.max(1) as usize;
    let ck_a = [200, 200, 200];
    let ck_b = [180, 180, 180];
    let mut img = image::RgbaImage::new(w as u32, h as u32);
    for y in 0..h {
        for x in 0..w {
            let c = buf[(y / s) * ow + (x / s)];
            let cb = if (x / s + y / s).is_multiple_of(2) { ck_a } else { ck_b };
            let px = export_pixel(c, bg, cb);
            img.put_pixel(x as u32, y as u32, image::Rgba(px));
        }
    }
    img.save(path).map_err(IoError::Save)
}

/// Converts a composited pixel to the PNG background the user selected.
/// `Color32::r()` et al. are premultiplied, so export must ask egui for the
/// straight channels first — otherwise a half-transparent pixel is darkened a
/// second time when it is blended over white/black/checker.
fn export_pixel(c: Color32, bg: ExportBg, checker: [u8; 3]) -> [u8; 4] {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    match bg {
        ExportBg::Transparent => [r, g, b, a],
        ExportBg::White => blended(r, g, b, a, 255, 255, 255),
        ExportBg::Black => blended(r, g, b, a, 0, 0, 0),
        ExportBg::Checker => blended(r, g, b, a, checker[0], checker[1], checker[2]),
    }
}

fn blended(r: u8, g: u8, b: u8, a: u8, br: u8, bg: u8, bb: u8) -> [u8; 4] {
    let a = a as u32;
    if a == 0 { return [br, bg, bb, 255]; }
    let ia = 255 - a;
    let mix = |c: u32, bc: u32| ((c * a + bc * ia + 127) / 255) as u8;
    [mix(r as u32, br as u32), mix(g as u32, bg as u32), mix(b as u32, bb as u32), 255]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn tmp_dir() -> PathBuf {
        let d = std::env::temp_dir().join("pixesh_io_tests");
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// Writes a slice of pixels into a PNG and returns the file path.
    fn write_png(name: &str, w: u32, h: u32, px: &[(u32, u32, [u8; 4])]) -> PathBuf {
        let mut img = image::RgbaImage::from_pixel(w, h, image::Rgba([0, 0, 0, 0]));
        for &(x, y, c) in px {
            img.put_pixel(x, y, image::Rgba(c));
        }
        let path = tmp_dir().join(name);
        img.save(&path).unwrap();
        path
    }

    #[test]
    fn export_keeps_straight_rgba_for_transparent_png() {
        let c = Color32::from_rgba_unmultiplied(0, 0, 255, 128);
        assert_eq!(
            export_pixel(c, ExportBg::Transparent, [200, 200, 200]),
            [0, 0, 255, 128],
            "PNG хранит неумноженные на альфу каналы"
        );
        assert_eq!(
            export_pixel(c, ExportBg::White, [200, 200, 200]),
            [127, 127, 255, 255],
            "полупрозрачный цвет смешивается с фоном без двойного умножения"
        );
    }

    #[test]
    fn load_png_reads_size_and_pixels() {
        let path = write_png("load_ok.png", 4, 3, &[(1, 2, [255, 0, 0, 255])]);
        let mut d = Document::new("t");
        d.load_png(path.to_str().unwrap()).expect("must open successfully");

        assert_eq!((d.width, d.height), (4, 3));
        let px = &d.layers[0].cels[0];
        assert_eq!(px.len(), 12);
        assert_eq!(px[2 * 4 + 1].to_srgba_unmultiplied(), [255, 0, 0, 255]);
    }

    #[test]
    fn load_png_marks_document_as_saved() {
        let path = write_png("load_saved.png", 2, 2, &[]);
        let mut d = Document::new("t");
        // push_undo sets unsaved = true internally; fresh file from disk must be marked saved
        assert!(d.load_png(path.to_str().unwrap()).is_ok());
        assert!(!d.unsaved, "file freshly opened from disk");
    }

    #[test]
    fn load_png_reports_bad_file() {
        let path = tmp_dir().join("not_an_image.txt");
        std::fs::write(&path, b"definitely not a png").unwrap();
        let mut d = Document::new("t");
        let err = d.load_png(path.to_str().unwrap()).unwrap_err();
        assert!(!err.to_string().is_empty(), "error message must not be empty");
    }

    #[test]
    fn load_png_reports_missing_file() {
        let mut d = Document::new("t");
        assert!(d.load_png("/nope/definitely/missing.png").is_err());
    }

    #[test]
    fn failed_load_leaves_document_untouched() {
        let mut d = Document::new_sized("t", 16, 16);
        let before = d.layers[0].cels[0].clone();
        assert!(d.load_png("/nope/missing.png").is_err());
        assert_eq!((d.width, d.height), (16, 16));
        assert_eq!(d.layers[0].cels[0], before, "failed load must not modify canvas");
    }
}
