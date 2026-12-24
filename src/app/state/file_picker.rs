//! In-app file/folder picker state and filesystem navigation.
//!
//! The picker is drawn by `ui::dialogs::file_picker`; this module owns the
//! browsing state (current directory, entries, history) and the persisted
//! "last directory" memory. Opening images and choosing an export folder keep
//! separate locations, so exporting does not move the next Open dialog.

use std::fs;
use std::path::{Path, PathBuf};

use crate::app::PixeshApp;
use crate::app::config;

pub(crate) const IMAGE_EXTENSIONS: &[&str] = &[
    "png", "jpg", "jpeg", "gif", "bmp", "webp", "tiff", "tif", "tga",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PickerMode {
    OpenImage,
    PickFolder,
}

impl PickerMode {
    pub(crate) fn title(self) -> &'static str {
        match self {
            Self::OpenImage => "Open Image",
            Self::PickFolder => "Choose Export Folder",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PickerEntry {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub size: u64,
}

pub(crate) struct FilePicker {
    pub mode: PickerMode,
    pub dir: PathBuf,
    /// Editable contents of the path bar; kept separate from `dir` so a
    /// half-typed path or an invalid path can be corrected in place.
    pub path_buf: String,
    pub entries: Vec<PickerEntry>,
    pub selected: Option<PathBuf>,
    pub file_name: String,
    pub error: Option<String>,
    pub history: Vec<PathBuf>,
    pub history_pos: usize,
    pub show_hidden: bool,
}

/// Strips Windows' canonical `\\?\` prefix so paths stay readable.
fn tidy_path(path: PathBuf) -> PathBuf {
    let s = path.to_string_lossy().into_owned();
    if let Some(rest) = s.strip_prefix(r"\\?\UNC\") {
        return PathBuf::from(format!(r"\\{rest}"));
    }
    if let Some(rest) = s.strip_prefix(r"\\?\") {
        return PathBuf::from(rest);
    }
    path
}

fn canonical_dir(path: &Path) -> Option<PathBuf> {
    let p = fs::canonicalize(path).ok()?;
    p.is_dir().then(|| tidy_path(p))
}

pub(crate) fn is_image_file(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|ext| IMAGE_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()))
}

fn expand_tilde(input: &str) -> PathBuf {
    let input = input.trim();
    if input == "~" {
        return config::default_dir();
    }
    if let Some(rest) = input
        .strip_prefix("~/")
        .or_else(|| input.strip_prefix("~\\"))
    {
        return config::default_dir().join(rest);
    }
    PathBuf::from(input)
}

impl FilePicker {
    pub(crate) fn new(mode: PickerMode, start: &Path) -> Self {
        let dir = canonical_dir(start)
            .or_else(|| canonical_dir(&config::default_dir()))
            .or_else(|| std::env::current_dir().ok().and_then(|p| canonical_dir(&p)))
            .unwrap_or_else(|| PathBuf::from("."));
        let mut picker = Self {
            mode,
            path_buf: dir.to_string_lossy().into_owned(),
            history: vec![dir.clone()],
            dir,
            entries: Vec::new(),
            selected: None,
            file_name: String::new(),
            error: None,
            history_pos: 0,
            show_hidden: false,
        };
        picker.refresh();
        picker
    }

    pub(crate) fn refresh(&mut self) {
        self.error = None;
        self.entries.clear();
        let read_dir = match fs::read_dir(&self.dir) {
            Ok(rd) => rd,
            Err(e) => {
                self.error = Some(format!("cannot read folder: {e}"));
                return;
            }
        };
        for item in read_dir.flatten() {
            let name = item.file_name().to_string_lossy().into_owned();
            if !self.show_hidden && name.starts_with('.') {
                continue;
            }
            let path = tidy_path(item.path());
            let Ok(metadata) = fs::metadata(&path) else { continue };
            let is_dir = metadata.is_dir();
            if !is_dir && (self.mode == PickerMode::PickFolder || !is_image_file(&path)) {
                continue;
            }
            self.entries.push(PickerEntry {
                name,
                path,
                is_dir,
                size: if is_dir { 0 } else { metadata.len() },
            });
        }
        self.entries.sort_by(|a, b| {
            b.is_dir
                .cmp(&a.is_dir)
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
        // Keep the selection only while its entry is still visible.
        if let Some(sel) = &self.selected
            && !self.entries.iter().any(|e| &e.path == sel)
        {
            self.selected = None;
            if self.mode == PickerMode::OpenImage {
                self.file_name.clear();
            }
        }
    }

    fn load_dir(&mut self, dir: PathBuf) {
        self.dir = dir;
        self.path_buf = self.dir.to_string_lossy().into_owned();
        self.selected = None;
        self.file_name.clear();
        self.refresh();
    }

    /// Navigates to `raw` (absolute, current-dir-relative, or `~/…`) and
    /// records the move in back/forward history and the path bar.
    pub(crate) fn navigate_to(&mut self, raw: &Path) -> bool {
        let candidate = if raw.is_absolute() {
            raw.to_path_buf()
        } else {
            self.dir.join(raw)
        };
        let Some(dir) = canonical_dir(&candidate) else {
            self.error = Some(format!("not a folder: {}", candidate.display()));
            return false;
        };
        if dir == self.dir {
            self.error = None;
            self.path_buf = dir.to_string_lossy().into_owned();
            return true;
        }
        self.history.truncate(self.history_pos + 1);
        self.history.push(dir.clone());
        self.history_pos = self.history.len() - 1;
        self.load_dir(dir);
        true
    }

    pub(crate) fn navigate_from_input(&mut self) -> bool {
        let raw = self.path_buf.trim().to_string();
        if raw.is_empty() {
            self.error = Some("enter a folder path".into());
            return false;
        }
        self.navigate_to(&expand_tilde(&raw))
    }

    pub(crate) fn can_go_back(&self) -> bool {
        self.history_pos > 0
    }

    pub(crate) fn can_go_forward(&self) -> bool {
        self.history_pos + 1 < self.history.len()
    }

    pub(crate) fn go_back(&mut self) {
        if self.history_pos > 0 {
            self.history_pos -= 1;
            let dir = self.history[self.history_pos].clone();
            self.load_dir(dir);
        }
    }

    pub(crate) fn go_forward(&mut self) {
        if self.history_pos + 1 < self.history.len() {
            self.history_pos += 1;
            let dir = self.history[self.history_pos].clone();
            self.load_dir(dir);
        }
    }

    pub(crate) fn go_up(&mut self) -> bool {
        let Some(parent) = self.dir.parent().map(Path::to_path_buf) else {
            return false;
        };
        if parent == self.dir {
            return false;
        }
        self.navigate_to(&parent)
    }

    pub(crate) fn select_entry(&mut self, idx: usize) {
        let Some(entry) = self.entries.get(idx) else { return };
        self.selected = Some(entry.path.clone());
        if entry.is_dir {
            self.file_name.clear();
        } else {
            self.file_name = entry.name.clone();
        }
        self.error = None;
    }

    /// Handles a double-click. Returns true when a file should be submitted
    /// as the picker's result; entering a folder returns false.
    pub(crate) fn activate_entry(&mut self, idx: usize) -> bool {
        let Some(entry) = self.entries.get(idx).cloned() else {
            return false;
        };
        if entry.is_dir {
            self.navigate_to(&entry.path);
            false
        } else if self.mode == PickerMode::OpenImage {
            self.selected = Some(entry.path);
            self.file_name = entry.name;
            self.error = None;
            true
        } else {
            false
        }
    }

    /// The path chosen by the Open / Select Folder action. Returns `None`
    /// (and sets `error`) until the input names an existing valid target.
    pub(crate) fn resolve_action(&mut self) -> Option<PathBuf> {
        match self.mode {
            PickerMode::OpenImage => self.resolve_open_file(),
            PickerMode::PickFolder => Some(self.resolve_folder()),
        }
    }

    fn resolve_open_file(&mut self) -> Option<PathBuf> {
        let typed = self.file_name.trim().to_string();
        if !typed.is_empty() {
            let raw = expand_tilde(&typed);
            let candidate = if raw.is_absolute() { raw } else { self.dir.join(raw) };
            if candidate.is_dir() {
                self.navigate_to(&candidate);
                return None;
            }
            if candidate.is_file() {
                if !is_image_file(&candidate) {
                    self.error = Some("not an image file".into());
                    return None;
                }
                self.error = None;
                return Some(tidy_path(fs::canonicalize(&candidate).unwrap_or(candidate)));
            }
            self.error = Some(format!("file not found: {typed}"));
            return None;
        }
        if let Some(sel) = self.selected.clone() {
            if sel.is_dir() {
                self.navigate_to(&sel);
                return None;
            }
            if sel.is_file() {
                if !is_image_file(&sel) {
                    self.error = Some("not an image file".into());
                    return None;
                }
                self.error = None;
                return Some(tidy_path(fs::canonicalize(&sel).unwrap_or(sel)));
            }
        }
        self.error = Some("select a file".into());
        None
    }

    fn resolve_folder(&self) -> PathBuf {
        self.selected
            .as_ref()
            .filter(|p| p.is_dir())
            .cloned()
            .unwrap_or_else(|| self.dir.clone())
    }
}

fn push_place(out: &mut Vec<(&'static str, PathBuf)>, label: &'static str, path: PathBuf) {
    if let Some(dir) = canonical_dir(&path)
        && !out.iter().any(|(_, existing)| existing == &dir)
    {
        out.push((label, dir));
    }
}

/// Shortcuts shown in the picker sidebar. Missing standard folders are skipped.
pub(crate) fn places() -> Vec<(&'static str, PathBuf)> {
    let home = config::default_dir();
    let mut out = Vec::new();
    push_place(&mut out, "Home", home.clone());
    for (label, sub) in [
        ("Desktop", "Desktop"),
        ("Documents", "Documents"),
        ("Downloads", "Downloads"),
        ("Pictures", "Pictures"),
    ] {
        push_place(&mut out, label, home.join(sub));
    }
    if let Some(root) = home.ancestors().last() {
        push_place(&mut out, "Root", root.to_path_buf());
    }
    out
}

impl PixeshApp {
    pub(crate) fn open_image_picker(&mut self) {
        let start = PathBuf::from(&self.last_open_dir);
        let start = if start.is_dir() { start } else { config::default_dir() };
        self.file_picker = Some(FilePicker::new(PickerMode::OpenImage, &start));
    }

    pub(crate) fn open_export_folder_picker(&mut self) {
        let i = self.active_tab.min(self.docs.len().saturating_sub(1));
        let doc_dir = self.docs.get(i).and_then(|d| {
            (!d.export_path.is_empty()).then(|| PathBuf::from(&d.export_path))
        });
        let start = doc_dir
            .filter(|p| p.is_dir())
            .or_else(|| Some(PathBuf::from(&self.last_export_dir)).filter(|p| p.is_dir()))
            .unwrap_or_else(config::default_dir);
        self.file_picker = Some(FilePicker::new(PickerMode::PickFolder, &start));
    }

    /// Syncs the picker's current directory into the remembered location.
    pub(crate) fn remember_picker_dir(&mut self, picker: &FilePicker) {
        let dir = picker.dir.to_string_lossy().into_owned();
        match picker.mode {
            PickerMode::OpenImage => self.last_open_dir = dir,
            PickerMode::PickFolder => self.last_export_dir = dir,
        }
    }

    /// Remembers the directory of a file opened outside the picker too
    /// (Ctrl+O after drag-and-drop or a command-line file).
    pub(crate) fn remember_file_dir(&mut self, path: &Path) {
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty())
            && let Some(dir) = canonical_dir(parent)
        {
            self.last_open_dir = dir.to_string_lossy().into_owned();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "pixesh_file_picker_{name}_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn lists_folders_first_and_filters_non_images_and_hidden() {
        let root = temp_dir("listing");
        fs::create_dir_all(root.join("z_folder")).unwrap();
        fs::create_dir_all(root.join("a_folder")).unwrap();
        fs::write(root.join("photo.PNG"), b"x").unwrap();
        fs::write(root.join("art.jpg"), b"x").unwrap();
        fs::write(root.join(".hidden.png"), b"x").unwrap();
        fs::write(root.join("notes.txt"), b"x").unwrap();

        let mut picker = FilePicker::new(PickerMode::OpenImage, &root);
        let names: Vec<&str> = picker.entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, vec!["a_folder", "z_folder", "art.jpg", "photo.PNG"]);

        picker.show_hidden = true;
        picker.refresh();
        assert!(picker.entries.iter().any(|e| e.name == ".hidden.png"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn folder_mode_lists_only_folders() {
        let root = temp_dir("folders_only");
        fs::create_dir_all(root.join("sub")).unwrap();
        fs::write(root.join("pic.png"), b"x").unwrap();

        let picker = FilePicker::new(PickerMode::PickFolder, &root);
        let names: Vec<&str> = picker.entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, vec!["sub"]);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn navigation_has_back_forward_and_up_history() {
        let root = temp_dir("history");
        let a = root.join("a");
        let b = a.join("b");
        fs::create_dir_all(&b).unwrap();

        let mut picker = FilePicker::new(PickerMode::OpenImage, &root);
        assert!(picker.navigate_to(&a));
        assert!(picker.navigate_to(&b));
        assert_eq!(picker.dir, canonical_dir(&b).unwrap());

        picker.go_back();
        assert_eq!(picker.dir, canonical_dir(&a).unwrap());
        picker.go_back();
        assert_eq!(picker.dir, canonical_dir(&root).unwrap());
        assert!(!picker.can_go_back());
        assert!(picker.can_go_forward());

        picker.go_forward();
        assert_eq!(picker.dir, canonical_dir(&a).unwrap());
        assert!(picker.go_up());
        assert_eq!(picker.dir, canonical_dir(&root).unwrap());
        assert!(!picker.can_go_forward(), "new navigation clears redo history");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn invalid_path_sets_error_without_losing_current_directory() {
        let root = temp_dir("invalid_path");
        let mut picker = FilePicker::new(PickerMode::OpenImage, &root);
        let before = picker.dir.clone();
        picker.path_buf = root.join("does-not-exist").to_string_lossy().into_owned();

        assert!(!picker.navigate_from_input());
        assert_eq!(picker.dir, before);
        assert!(picker.error.is_some());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn open_action_accepts_selected_and_typed_files_and_navigates_folders() {
        let root = temp_dir("resolve_open");
        let sub = root.join("sub");
        fs::create_dir_all(&sub).unwrap();
        fs::write(sub.join("pic.png"), b"x").unwrap();
        fs::write(root.join("readme.txt"), b"x").unwrap();

        let mut picker = FilePicker::new(PickerMode::OpenImage, &root);
        // Selecting a folder and pressing Open enters it instead of closing.
        let sub_idx = picker.entries.iter().position(|e| e.name == "sub").unwrap();
        picker.select_entry(sub_idx);
        assert!(picker.resolve_action().is_none());
        assert_eq!(picker.dir, canonical_dir(&sub).unwrap());

        // Selecting an image resolves to its full path.
        let img_idx = picker.entries.iter().position(|e| e.name == "pic.png").unwrap();
        picker.select_entry(img_idx);
        assert_eq!(
            picker.resolve_action(),
            Some(canonical_dir(&sub).unwrap().join("pic.png"))
        );

        // Typed non-image is rejected with an error.
        picker.file_name = "../readme.txt".into();
        assert!(picker.resolve_action().is_none());
        assert!(picker.error.is_some());

        // A typed folder navigates as well.
        picker.file_name = "..".into();
        assert!(picker.resolve_action().is_none());
        assert_eq!(picker.dir, canonical_dir(&root).unwrap());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn folder_action_prefers_the_selected_folder_or_uses_the_current_one() {
        let root = temp_dir("resolve_folder");
        let sub = root.join("sub");
        fs::create_dir_all(&sub).unwrap();

        let mut picker = FilePicker::new(PickerMode::PickFolder, &root);
        assert_eq!(picker.resolve_action(), Some(canonical_dir(&root).unwrap()));
        let idx = picker.entries.iter().position(|e| e.name == "sub").unwrap();
        picker.select_entry(idx);
        assert_eq!(picker.resolve_action(), Some(canonical_dir(&sub).unwrap()));
        let _ = fs::remove_dir_all(&root);
    }
}
