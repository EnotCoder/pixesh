//! Background file-IO plumbing (PNG export jobs).
//!
//! Image exports can take noticeable time (large images, network mounts).
//! Running them on the UI thread stalls the event loop, which makes Wayland
//! compositors (Hyprland) mark the window as "Not Responding". Export work runs
//! in a background thread and the result is polled from `update()` via
//! `try_recv`.

use std::path::PathBuf;
use std::sync::mpsc;

use eframe::egui;

use crate::app::state::PixeshApp;

#[derive(Debug)]
pub struct SaveResult {
    pub doc_index: usize,
    pub msg: String,
    pub mark_saved: bool,
}

struct SaveJob {
    doc_index: usize,
    doc: crate::app::document::Document,
    dir: PathBuf,
    base: String,
    scale: u32,
    bg: crate::constants::ExportBg,
    export_layers: bool,
    export_sheet: bool,
}

fn spawn_save_job(job: SaveJob) -> mpsc::Receiver<SaveResult> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let SaveJob { doc_index, doc, dir, base, scale, bg, export_layers, export_sheet } = job;
        let result = (|| -> Result<(), String> {
            if export_sheet && doc.frames > 1 {
                let path = dir.join(format!("{base}.png"));
                doc.save_png_sheet(&path.to_string_lossy(), scale, bg).map_err(|e| e.to_string())?;
            } else if doc.frames > 1 {
                doc.save_frame_pngs(&dir.to_string_lossy(), &base, scale, bg).map_err(|e| e.to_string())?;
            } else {
                let path = dir.join(format!("{base}.png"));
                doc.save_png(&path.to_string_lossy(), scale, bg).map_err(|e| e.to_string())?;
                if export_layers {
                    doc.save_layer_pngs(&dir.to_string_lossy(), scale, bg).map_err(|e| e.to_string())?;
                }
            }
            Ok(())
        })();
        let msg = match result {
            Ok(()) => SaveResult { doc_index, msg: "saved".into(), mark_saved: true },
            Err(e) => SaveResult { doc_index, msg: format!("save failed: {e}"), mark_saved: false },
        };
        let _ = tx.send(msg);
    });
    rx
}

impl PixeshApp {
    pub(crate) fn poll_background_tasks(&mut self, ctx: &egui::Context) {
        if let Some(rx) = self.pending_save.take() {
            match rx.try_recv() {
                Ok(res) => {
                    if res.mark_saved
                        && let Some(doc) = self.docs.get_mut(res.doc_index)
                    {
                        doc.unsaved = false;
                    }
                    self.hint(res.msg);
                    self.save_in_progress = false;
                    ctx.request_repaint();
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    self.pending_save = Some(rx);
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.save_in_progress = false;
                    self.hint("save task failed");
                    ctx.request_repaint();
                }
            }
        }
    }

    pub(crate) fn request_save_export(&mut self, i: usize, home: std::path::PathBuf) {
        if self.save_in_progress {
            self.hint("save already in progress");
            return;
        }
        let Some(doc) = self.docs.get(i) else { return; };
        let dir = if doc.export_path.is_empty() { home } else { std::path::PathBuf::from(&doc.export_path) };
        let scale = self.export_scale.max(1) as u32;
        let bg = self.export_bg;
        let export_layers = self.export_layers;
        let export_sheet = self.export_sheet;
        let base = if let Some(p) = doc.export_name.rfind('.') {
            doc.export_name[..p].to_string()
        } else {
            doc.export_name.clone()
        };
        let mut doc_clone = doc.clone();
        // Textures are UI handles and not needed for encoding.
        doc_clone.tex = None;
        doc_clone.sel_tex = None;
        let _ = doc;
        let rx = spawn_save_job(SaveJob {
            doc_index: i,
            doc: doc_clone,
            dir,
            base,
            scale,
            bg,
            export_layers,
            export_sheet,
        });
        self.pending_save = Some(rx);
        self.save_in_progress = true;
        self.status_hint = "saving...".into();
        self.status_hint_until = f64::INFINITY;
    }
}
