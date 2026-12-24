use eframe::egui::{self, Color32, Rect, Stroke, Vec2};

use crate::app::document::Document;

use super::PixeshApp;

impl PixeshApp {
    /// Opens an image in a NEW tab. The shared entry point for Ctrl+O, the
    /// file picker and dropping a file onto the window.
    /// Returns the file name if it was opened successfully.
    pub(crate) fn open_path(&mut self, path: &std::path::Path) -> Option<String> {
        let path_str = path.to_string_lossy().into_owned();
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Untitled".into());

        let mut doc = Document::new(&name);
        match doc.load_png(&path_str) {
            Ok(()) => {
                self.docs.push(doc);
                self.active_tab = self.docs.len() - 1;
                self.remember_file_dir(path);
                Some(name)
            }
            Err(e) => {
                // do not create a tab: an empty tab named after the file only confuses
                self.hint(format!("{}: {}", name, e));
                None
            }
        }
    }


    pub(crate) fn any_unsaved(&self) -> bool {
        self.docs.iter().any(|d| d.unsaved)
    }

    /// Dragging files from the file manager into the window.
    /// Each file opens in its own tab, and the last one becomes active.
    /// The highlight during dragging itself is in draw_drop_overlay.
    pub(crate) fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        #[derive(Clone, Default)]
        struct HoverDropState {
            files: Vec<egui::DroppedFile>,
            was_hovering: bool,
        }

        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        let hovered_count = ctx.input(|i| i.raw.hovered_files.len());
        let hovered_files: Vec<egui::DroppedFile> = ctx.input(|i| {
            i.raw
                .hovered_files
                .iter()
                .map(|f| egui::DroppedFile {
                    path: f.path.clone(),
                    mime: f.mime.clone(),
                    ..Default::default()
                })
                .collect()
        });

        // Some backends/platforms may surface file drops as pasted text/URIs.
        let pasted_paths: Vec<std::path::PathBuf> = ctx.input(|i| {
            let mut out = Vec::new();
            for ev in &i.events {
                if let egui::Event::Paste(text) = ev {
                    for line in text.lines() {
                        let line = line.trim();
                        if line.is_empty() || line.starts_with('#') { continue; }
                        if let Some(path) = parse_file_uri(line) {
                            if path.exists() { out.push(path); }
                            continue;
                        }
                        let path = std::path::PathBuf::from(line);
                        if path.is_absolute() && path.exists() {
                            out.push(path);
                        }
                    }
                }
            }
            out
        });

        let mut state = ctx.data_mut(|d| {
            d.get_temp::<HoverDropState>(egui::Id::new("hover_drop_state"))
                .unwrap_or_default()
        });
        if !hovered_files.is_empty() {
            state.files = hovered_files;
            state.was_hovering = true;
        }

        let mut files_to_open: Vec<egui::DroppedFile> = dropped;
        let mut has_real_drop_payload = files_to_open
            .iter()
            .any(|f| f.path.is_some() || f.bytes.is_some() || !f.name.is_empty());

        // Wayland/backend fallback: some environments report hovered files but do
        // not deliver DroppedFile on release. When hover ends, try opening the
        // last hovered payloads (paths/URIs/bytes). Also use hover payload when
        // dropped payload exists but is empty/unusable.
        let hover_ended = state.was_hovering && hovered_count == 0;
        if hover_ended && !state.files.is_empty() && (!has_real_drop_payload || files_to_open.is_empty()) {
            files_to_open = std::mem::take(&mut state.files);
            state.was_hovering = false;
        } else if hover_ended {
            state.was_hovering = false;
            state.files.clear();
        }

        has_real_drop_payload = files_to_open
            .iter()
            .any(|f| f.path.is_some() || f.bytes.is_some() || !f.name.is_empty());

        // Some Wayland/file-manager combos deliver the URI list as a paste event.
        if !has_real_drop_payload && !pasted_paths.is_empty() {
            files_to_open = pasted_paths
                .into_iter()
                .map(|p| egui::DroppedFile { path: Some(p), ..Default::default() })
                .collect();
            has_real_drop_payload = !files_to_open.is_empty();
        } else if files_to_open.is_empty() && !pasted_paths.is_empty() {
            files_to_open = pasted_paths
                .into_iter()
                .map(|p| egui::DroppedFile { path: Some(p), ..Default::default() })
                .collect();
            has_real_drop_payload = !files_to_open.is_empty();
        }

        if has_real_drop_payload && hovered_count == 0 {
            // Keep state clean once we have a real payload to process.
            state.was_hovering = false;
            state.files.clear();
        }

        ctx.data_mut(|d| d.insert_temp(egui::Id::new("hover_drop_state"), state));

        if files_to_open.is_empty() {
            return;
        }
        let mut opened = 0usize;
        let mut failed = 0usize;
        for file in &files_to_open {
            let (o, f) = self.open_dropped_file(file);
            opened += o;
            failed += f;
        }
        if opened > 0 {
            if opened == 1 {
                self.hint("image opened");
            } else {
                self.hint(format!("{} images opened", opened));
            }
        } else if failed > 0 && self.status_hint_until <= self.last_time {
            self.hint("dropped file could not be opened");
        }
    }

    fn open_dropped_file(&mut self, file: &egui::DroppedFile) -> (usize, usize) {
        if let Some(path) = file.path.as_ref() {
            return match self.open_path(path) {
                Some(_) => (1, 0),
                None => (0, 1),
            };
        }

        let name = (!file.name.is_empty()).then_some(file.name.as_str());

        // Some backends provide a URI/path list as bytes or as `name`.
        if let Some(bytes) = file.bytes.as_deref() {
            let (o, f) = self.open_dropped_uri_list(bytes);
            if o > 0 || f > 0 {
                return (o, f);
            }
            // Some platforms put a single URI/path in `name`/bytes without
            // marking it as a list; try text parsing before image decode.
            if let Ok(text) = std::str::from_utf8(bytes) {
                let (o, f) = self.open_dropped_text(text);
                if o > 0 || f > 0 {
                    return (o, f);
                }
            }
            // Try decoding as image bytes (web/portal payloads).
            let display_name = name.unwrap_or("Dropped image");
            let mut doc = Document::new(display_name);
            match doc.load_image_bytes(bytes, Some(display_name)) {
                Ok(()) => {
                    self.docs.push(doc);
                    self.active_tab = self.docs.len() - 1;
                    return (1, 0);
                }
                Err(_) => {
                    // Fall through to name-based parsing below.
                }
            }
        }

        if let Some(name) = name {
            let (o, f) = self.open_dropped_name(name);
            if o > 0 || f > 0 {
                return (o, f);
            }
        }

        // Nothing usable was delivered.
        self.hint("drop received, but file data was unavailable");
        (0, 1)
    }

    fn open_dropped_name(&mut self, name: &str) -> (usize, usize) {
        self.open_dropped_text(name)
    }

    fn open_dropped_uri_list(&mut self, bytes: &[u8]) -> (usize, usize) {
        let Some(text) = std::str::from_utf8(bytes).ok() else { return (0, 0); };
        let looks_like_uris = text.lines().any(|l| {
            let l = l.trim();
            l.starts_with("file://") || l.starts_with('/')
        });
        if !looks_like_uris { return (0, 0); }
        self.open_dropped_text(text)
    }

    fn open_dropped_text(&mut self, text: &str) -> (usize, usize) {
        let mut opened = 0usize;
        let mut failed = 0usize;
        for line in text.lines() {
            let line = line.trim().trim_end_matches('\r');
            if line.is_empty() || line.starts_with('#') { continue; }
            let path = parse_file_uri(line).unwrap_or_else(|| std::path::PathBuf::from(line));
            // Skip obvious non-path text payloads.
            if !path.is_absolute() && !line.starts_with("file://") {
                continue;
            }
            match self.open_path(&path) {
                Some(_) => opened += 1,
                None => failed += 1,
            }
        }
        (opened, failed)
    }

    /// A "release to open" frame over the whole window while a file is above it.
    pub(super) fn draw_drop_overlay(&self, ctx: &egui::Context) {
        let hovered = ctx.input(|i| !i.raw.hovered_files.is_empty());
        if !hovered { return; }
        let screen = ctx.screen_rect();
        let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::new("drop_overlay")));
        p.rect_filled(
            screen,
            0.0,
            Color32::from_black_alpha(140),
        );
        let inset = 8.0;
        let r = Rect::from_min_max(screen.min + Vec2::splat(inset), screen.max - Vec2::splat(inset));
        p.rect_stroke(r, 0.0, Stroke::new(6.0_f32, crate::constants::accent()), egui::StrokeKind::Inside);
        let label = match ctx.input(|i| i.raw.hovered_files.len()) {
            1 => "Open image".to_owned(),
            n => format!("Open {} images", n),
        };
        p.text(
            r.center(),
            egui::Align2::CENTER_CENTER,
            label,
            crate::constants::font_id(crate::constants::FontRole::Display),
            crate::constants::accent(),
        );
    }

    /// Adds a blank document and makes it active. Shared by the toolbar "+"
    /// button and Ctrl+N so both create exactly the same kind of tab.
    pub(crate) fn new_blank_tab(&mut self) {
        let n = self.docs.len();
        self.docs.push(Document::new(&format!("Untitled {}", n)));
        self.active_tab = self.docs.len() - 1;
    }

    pub(crate) fn close_tab(&mut self, idx: usize) {
        if self.docs.len() <= 1 {
            self.docs[0] = Document::new_logo("Untitled");
            self.active_tab = 0;
            return;
        }
        self.docs.remove(idx);
        if self.active_tab >= self.docs.len() {
            self.active_tab = self.docs.len() - 1;
        } else if self.active_tab > idx {
            self.active_tab -= 1;
        }
    }
}

fn parse_file_uri(s: &str) -> Option<std::path::PathBuf> {
    let rest = s.strip_prefix("file://")?;
    let rest = rest.strip_prefix("localhost").unwrap_or(rest);
    let bytes = rest.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let h = &rest[i + 1..i + 3];
            if let Ok(v) = u8::from_str_radix(h, 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    let decoded = String::from_utf8(out).ok()?;
    Some(std::path::PathBuf::from(decoded))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_png(name: &str, w: u32, h: u32) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join("pixesh_open_tests");
        std::fs::create_dir_all(&dir).unwrap();
        let img = image::RgbaImage::from_pixel(w, h, image::Rgba([1, 2, 3, 255]));
        let path = dir.join(name);
        img.save(&path).unwrap();
        path
    }

    #[test]
    fn open_path_adds_a_tab_and_activates_it() {
        let path = tmp_png("first.png", 8, 5);
        let mut app = PixeshApp::new();
        let tabs_before = app.docs.len();

        let opened = app.open_path(&path).expect("файл должен открыться");
        assert_eq!(opened, "first.png");
        assert_eq!(app.docs.len(), tabs_before + 1, "появилась новая вкладка");
        assert_eq!(app.active_tab, app.docs.len() - 1, "новая вкладка активна");

        let doc = &app.docs[app.active_tab];
        assert_eq!((doc.width, doc.height), (8, 5), "размеры взяты из картинки");
        assert_eq!(doc.name, "first.png", "имя вкладки — имя файла");
        assert!(!doc.unsaved, "только что открытый файл не считается изменённым");
    }

    #[test]
    fn open_path_keeps_previous_tabs_untouched() {
        let mut app = PixeshApp::new();
        app.docs[0].name = "Untitled".into();
        app.docs[0].width = 32;
        app.docs[0].height = 32;

        app.open_path(&tmp_png("second.png", 7, 9));
        assert_eq!(app.docs[0].name, "Untitled");
        assert_eq!((app.docs[0].width, app.docs[0].height), (32, 32),
                   "прежний документ не тронут — это отдельная вкладка");
    }

    #[test]
    fn open_path_rejects_non_image_without_adding_a_tab() {
        let dir = std::env::temp_dir().join("pixesh_open_tests");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("readme.txt");
        std::fs::write(&path, b"not an image").unwrap();

        let mut app = PixeshApp::new();
        let tabs_before = app.docs.len();
        assert!(app.open_path(&path).is_none(), "не-картинка не открывается");
        assert_eq!(app.docs.len(), tabs_before, "пустую вкладку не создаём");
        assert!(!app.status_hint.is_empty(), "пользователь должен узнать о проблеме");
    }
}
