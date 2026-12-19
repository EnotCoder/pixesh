//! Small non-blocking file-dialog / file-IO plumbing.
//!
//! Desktop file dialogs and image exports can take noticeable time (portal,
//! network mounts, large images). Running them on the UI thread stalls the
//! event loop, which makes Wayland compositors (Hyprland) mark the window as
//! "Not Responding". The actual work runs in background threads and results are
//! polled from `update()` via `try_recv`.

use std::path::PathBuf;
use std::sync::mpsc;

use eframe::egui;
use raw_window_handle::{DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, WindowHandle};

use crate::app::state::PixeshApp;

/// A copy of the platform window handle that can be moved to a background
/// thread. We only keep the raw handles; the window outlives the short dialog
/// thread in normal use, and rfd only uses them to set a transient parent.
#[derive(Clone, Copy)]
pub struct ParentWindowHandle {
    window: raw_window_handle::RawWindowHandle,
    display: raw_window_handle::RawDisplayHandle,
}

// The raw handles are just integers/IDs; sending them is safe.
unsafe impl Send for ParentWindowHandle {}

impl ParentWindowHandle {
    pub fn from_frame(frame: &eframe::Frame) -> Option<Self> {
        let window = frame.window_handle().ok()?.as_raw();
        let display = frame.display_handle().ok()?.as_raw();
        Some(Self { window, display })
    }
}

impl HasWindowHandle for ParentWindowHandle {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        // Safety: handle was borrowed from the live eframe window for the
        // duration of a short-lived dialog call.
        Ok(unsafe { WindowHandle::borrow_raw(self.window) })
    }
}

impl HasDisplayHandle for ParentWindowHandle {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        Ok(unsafe { DisplayHandle::borrow_raw(self.display) })
    }
}

#[derive(Debug)]
pub enum FileDialogResult {
    Open(PathBuf),
    ExportFolder(PathBuf),
    Cancelled,
}

pub struct OpenedDocument {
    pub doc: crate::app::document::Document,
    pub name: String,
}

#[derive(Debug)]
pub struct SaveResult {
    pub doc_index: usize,
    pub msg: String,
    pub mark_saved: bool,
}

pub struct PendingFileDialog {
    pub rx: mpsc::Receiver<FileDialogResult>,
}

#[cfg(feature = "rfd")]
pub fn spawn_open_dialog(parent: Option<ParentWindowHandle>, start_dir: PathBuf) -> mpsc::Receiver<FileDialogResult> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut dialog = rfd::FileDialog::new()
            .set_directory(&start_dir)
            .add_filter("Images", &["png", "jpg", "jpeg", "gif", "bmp", "webp", "tiff", "tga"]);
        if let Some(parent) = parent.as_ref() {
            dialog = dialog.set_parent(parent);
        }
        let res = dialog.pick_file();
        let _ = tx.send(match res {
            Some(path) => FileDialogResult::Open(path),
            None => FileDialogResult::Cancelled,
        });
    });
    rx
}

#[cfg(feature = "rfd")]
pub fn spawn_pick_folder_dialog(parent: Option<ParentWindowHandle>, start_dir: PathBuf) -> mpsc::Receiver<FileDialogResult> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut dialog = rfd::FileDialog::new().set_directory(&start_dir);
        if let Some(parent) = parent.as_ref() {
            dialog = dialog.set_parent(parent);
        }
        let res = dialog.pick_folder();
        let _ = tx.send(match res {
            Some(path) => FileDialogResult::ExportFolder(path),
            None => FileDialogResult::Cancelled,
        });
    });
    rx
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
        #[cfg(feature = "rfd")]
        {
            if let Some(pending) = self.pending_file_dialog.take() {
                match pending.rx.try_recv() {
                    Ok(crate::app::state::file_dialogs::FileDialogResult::Open(path)) => {
                        self.open_path(&path);
                        ctx.request_repaint();
                    }
                    Ok(crate::app::state::file_dialogs::FileDialogResult::ExportFolder(path)) => {
                        let i = self.active_tab.min(self.docs.len().saturating_sub(1));
                        if let Some(doc) = self.docs.get_mut(i) {
                            doc.export_path = path.to_string_lossy().into();
                        }
                        ctx.request_repaint();
                    }
                    Ok(crate::app::state::file_dialogs::FileDialogResult::Cancelled) => {
                        // no-op
                    }
                    Err(std::sync::mpsc::TryRecvError::Empty) => {
                        self.pending_file_dialog = Some(pending);
                    }
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        // dialog thread ended unexpectedly; allow new dialog
                    }
                }
            }
        }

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

    #[cfg(feature = "rfd")]
    pub(crate) fn request_open_file_dialog(&mut self) {
        if self.pending_file_dialog.is_some() {
            self.hint("file dialog already open");
            return;
        }
        let home = crate::app::config::default_dir();
        let rx = crate::app::state::file_dialogs::spawn_open_dialog(self.window_handle, home.into());
        self.pending_file_dialog = Some(crate::app::state::file_dialogs::PendingFileDialog { rx });
    }

    #[cfg(feature = "rfd")]
    pub(crate) fn request_export_folder_dialog(&mut self) {
        if self.pending_file_dialog.is_some() {
            self.hint("file dialog already open");
            return;
        }
        let home = crate::app::config::default_dir();
        let rx = crate::app::state::file_dialogs::spawn_pick_folder_dialog(self.window_handle, home.into());
        self.pending_file_dialog = Some(crate::app::state::file_dialogs::PendingFileDialog { rx });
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
