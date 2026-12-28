//! In-app file/folder picker window.
//!
//! Replaces the old platform file dialog with an egui window that can keep
//! back/forward history, show common places and remember the last directory
//! across launches (stored in `Prefs`).

use eframe::egui::{self, Pos2, Rect, Sense, Stroke, Vec2};

use crate::app::PixeshApp;
use crate::app::state::file_picker::{places, FilePicker, PickerMode};
use crate::color::lerp_color;
use crate::constants::{self, FontRole};
use crate::ui::{text_button, text_field, WindowButton};

use super::fit::fitted_dialog;

impl PixeshApp {
    pub(crate) fn ui_file_picker_dialog(&mut self, ctx: &egui::Context) {
        if self.file_picker.is_none() {
            return;
        }
        let Some(mut picker) = self.file_picker.take() else {
            return;
        };
        let mut submit = false;
        let mut cancelled = false;
        let (area, mut offset) = self.dialog_area("file_picker_dialog");
        area.show(ctx, |ui| {
            let size = Vec2::new(760.0, 540.0);
            let action_label = match picker.mode {
                PickerMode::OpenImage => "Open",
                PickerMode::PickFolder => "Select Folder",
            };
            let actions = [
                WindowButton { label: action_label, accent: true },
                WindowButton::plain("Cancel"),
            ];
            let action = fitted_dialog(
                ui,
                "file_picker_scroll",
                size,
                &mut offset,
                &actions,
                |content| {
                    draw_file_picker(content.ui, content.rect, &mut picker, &mut submit);
                },
            );
            match action {
                Some(0) => submit = true,
                Some(1) => cancelled = true,
                _ => {}
            }
        });
        self.end_dialog_area("file_picker_dialog", offset);

        if cancelled {
            self.remember_picker_dir(&picker);
            return;
        }

        if submit
            && let Some(path) = picker.resolve_action()
        {
            self.remember_picker_dir(&picker);
            match picker.mode {
                PickerMode::OpenImage => {
                    self.open_path(&path);
                    self.show_welcome = false;
                }
                PickerMode::PickFolder => {
                    let dir = path.to_string_lossy().into_owned();
                    self.last_export_dir = dir.clone();
                    let i = self.active_tab.min(self.docs.len().saturating_sub(1));
                    if let Some(doc) = self.docs.get_mut(i) {
                        doc.export_path = dir;
                    }
                }
            }
            return;
        }

        // Navigation, an invalid input or a plain frame: keep the picker open
        // and sync the remembered folder immediately (Esc closes from input
        // handling before this UI runs).
        self.remember_picker_dir(&picker);
        self.file_picker = Some(picker);
    }
}

fn truncate_chars(text: &str, max_chars: usize) -> String {
    let count = text.chars().count();
    if count <= max_chars {
        return text.to_owned();
    }
    if max_chars <= 3 {
        return text.chars().take(max_chars).collect();
    }
    let mut out: String = text.chars().take(max_chars - 3).collect();
    out.push_str("...");
    out
}

fn format_size(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    }
}

fn fit_chars(max_w: f32, role: FontRole) -> usize {
    let w = constants::char_w() * (constants::font(role) / constants::font_sz());
    (max_w / w).floor().max(1.0) as usize
}

fn draw_file_picker(ui: &mut egui::Ui, rect: Rect, picker: &mut FilePicker, submit: &mut bool) {
    let pad = 14.0;
    let left = rect.min.x + pad;
    let right = rect.max.x - pad;

    ui.painter().text(
        Pos2::new(rect.center().x, rect.min.y + 20.0),
        egui::Align2::CENTER_CENTER,
        picker.mode.title(),
        constants::font_id(FontRole::Heading),
        constants::text(),
    );

    // ── navigation + path bar ──
    let row_h = 34.0;
    let path_y = rect.min.y + 46.0;
    let gap = 6.0;
    let mut x = left;

    let back_rect = Rect::from_min_size(Pos2::new(x, path_y), Vec2::new(row_h, row_h));
    if text_button(
        ui,
        egui::Id::new("file_picker_back"),
        back_rect,
        "<",
        constants::font(FontRole::Body),
        false,
        false,
        Some("Back"),
    ) && picker.can_go_back()
    {
        picker.go_back();
    }
    x += row_h + gap;

    let fwd_rect = Rect::from_min_size(Pos2::new(x, path_y), Vec2::new(row_h, row_h));
    if text_button(
        ui,
        egui::Id::new("file_picker_forward"),
        fwd_rect,
        ">",
        constants::font(FontRole::Body),
        false,
        false,
        Some("Forward"),
    ) && picker.can_go_forward()
    {
        picker.go_forward();
    }
    x += row_h + gap;

    let up_w = 48.0;
    let up_rect = Rect::from_min_size(Pos2::new(x, path_y), Vec2::new(up_w, row_h));
    if text_button(
        ui,
        egui::Id::new("file_picker_up"),
        up_rect,
        "Up",
        constants::font(FontRole::Small),
        false,
        false,
        Some("Parent folder"),
    ) {
        picker.go_up();
    }
    x += up_w + gap + 2.0;

    let hidden_w = 84.0;
    let hidden_rect =
        Rect::from_min_size(Pos2::new(right - hidden_w, path_y), Vec2::new(hidden_w, row_h));
    if text_button(
        ui,
        egui::Id::new("file_picker_hidden"),
        hidden_rect,
        "Hidden",
        constants::font(FontRole::Small),
        picker.show_hidden,
        false,
        Some("Show hidden files and folders"),
    ) {
        picker.show_hidden = !picker.show_hidden;
        picker.refresh();
    }

    let path_w = (hidden_rect.min.x - gap - x).max(80.0);
    let path_rect = Rect::from_min_size(Pos2::new(x, path_y), Vec2::new(path_w, row_h));
    let path_resp = ui.put(
        path_rect,
        text_field(
            &mut picker.path_buf,
            Some(egui::Id::new("file_picker_path")),
            path_w - 12.0,
            "Path",
            None,
        ),
    );
    if path_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
        picker.navigate_from_input();
        ui.ctx().input_mut(|i| {
            i.consume_key(egui::Modifiers::NONE, egui::Key::Enter);
        });
    } else if path_resp.lost_focus() {
        picker.path_buf = picker.dir.to_string_lossy().into_owned();
        picker.error = None;
    }

    // ── places sidebar + entry list ──
    let content_top = rect.min.y + 92.0;
    let footer_h = match picker.mode {
        PickerMode::OpenImage => 68.0,
        PickerMode::PickFolder => 40.0,
    };
    let content_bottom = (rect.max.y - pad - footer_h).max(content_top + 60.0);
    let sidebar_w = 156.0;
    let sidebar_rect = Rect::from_min_max(
        Pos2::new(left, content_top),
        Pos2::new(left + sidebar_w, content_bottom),
    );
    let list_rect = Rect::from_min_max(
        Pos2::new(sidebar_rect.max.x + 10.0, content_top),
        Pos2::new(right, content_bottom),
    );

    let place_h = constants::row_h() + 16.0;
    let place_gap = 15.0;
    for (i, (label, path)) in places().iter().enumerate() {
        let y = content_top + i as f32 * (place_h + place_gap);
        if y + place_h > content_bottom {
            break;
        }
        let btn_rect =
            Rect::from_min_size(Pos2::new(sidebar_rect.min.x, y), Vec2::new(sidebar_rect.width(), place_h));
        let active = picker.dir == *path;
        if text_button(
            ui,
            egui::Id::new(("file_picker_place", i)),
            btn_rect,
            label,
            constants::font(FontRole::Medium),
            active,
            false,
            None,
        ) {
            picker.navigate_to(path);
        }
    }

    let p = ui.painter();
    p.rect_filled(list_rect, 0.0, constants::bg());
    p.rect_stroke(
        list_rect,
        0.0,
        Stroke::new(2.0_f32, constants::border()),
        egui::StrokeKind::Inside,
    );

    let list_inner = list_rect.shrink(4.0);
    let mut list_ui = ui.new_child(egui::UiBuilder::new().max_rect(list_inner));
    let mut clicked_idx = None;
    let mut double_idx = None;
    {
        let dir_key = picker.dir.to_string_lossy().into_owned();
        egui::ScrollArea::vertical()
            .id_salt(("file_picker_list", dir_key))
            .auto_shrink([false, false])
            .show(&mut list_ui, |ui| {
                if picker.entries.is_empty() {
                    let (empty_rect, _) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), 32.0),
                        Sense::hover(),
                    );
                    let msg = match picker.mode {
                        PickerMode::OpenImage => "No images in this folder",
                        PickerMode::PickFolder => "No subfolders here",
                    };
                    ui.painter().text(
                        empty_rect.left_center() + Vec2::new(8.0, 0.0),
                        egui::Align2::LEFT_CENTER,
                        msg,
                        constants::font_id(FontRole::Small),
                        constants::dim(),
                    );
                    return;
                }
                let entry_h = constants::row_h() + 8.0;
                let body_role = FontRole::Body;
                let size_role = FontRole::Hint;
                for (idx, entry) in picker.entries.iter().enumerate() {
                    let (row_rect, _) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), entry_h),
                        Sense::hover(),
                    );
                    let resp = ui.interact(
                        row_rect,
                        egui::Id::new(("file_picker_entry", &entry.name)),
                        Sense::click(),
                    );
                    let selected = picker.selected.as_deref() == Some(entry.path.as_path());
                    let bg = if selected {
                        lerp_color(constants::bg(), constants::accent(), 0.35)
                    } else if resp.hovered() {
                        constants::hover()
                    } else {
                        constants::bg()
                    };
                    ui.painter().rect_filled(row_rect, 0.0, bg);

                    let name = if entry.is_dir {
                        format!("{}/", entry.name)
                    } else {
                        entry.name.clone()
                    };
                    let name_color = if selected {
                        constants::text()
                    } else if entry.is_dir {
                        constants::accent()
                    } else {
                        constants::text()
                    };
                    let size_text = if entry.is_dir {
                        String::new()
                    } else {
                        format_size(entry.size)
                    };
                    let size_w = if size_text.is_empty() {
                        0.0
                    } else {
                        size_text.chars().count() as f32
                            * constants::char_w()
                            * (constants::font(size_role) / constants::font_sz())
                    };
                    let avail_w = (row_rect.width() - 16.0 - size_w - 12.0).max(40.0);
                    let shown = truncate_chars(&name, fit_chars(avail_w, body_role));
                    let painter = ui.painter();
                    painter.text(
                        Pos2::new(row_rect.min.x + 8.0, row_rect.center().y),
                        egui::Align2::LEFT_CENTER,
                        &shown,
                        constants::font_id(body_role),
                        name_color,
                    );
                    if !size_text.is_empty() {
                        painter.text(
                            Pos2::new(row_rect.max.x - 8.0, row_rect.center().y),
                            egui::Align2::RIGHT_CENTER,
                            &size_text,
                            constants::font_id(size_role),
                            constants::dim(),
                        );
                    }

                    if resp.double_clicked() {
                        double_idx = Some(idx);
                    } else if resp.clicked() {
                        clicked_idx = Some(idx);
                    }
                }
            });
    }
    if let Some(idx) = double_idx {
        if picker.activate_entry(idx) {
            *submit = true;
        }
    } else if let Some(idx) = clicked_idx {
        picker.select_entry(idx);
    }

    // ── footer: file name / selected folder + error or hint ──
    match picker.mode {
        PickerMode::OpenImage => {
            let p = ui.painter();
            p.text(
                Pos2::new(left, content_bottom + 22.0),
                egui::Align2::LEFT_CENTER,
                "File:",
                constants::font_id(FontRole::Body),
                constants::text(),
            );
            let field_x = left + 54.0;
            let field_w = (right - field_x).max(80.0);
            let field_rect =
                Rect::from_min_size(Pos2::new(field_x, content_bottom + 5.0), Vec2::new(field_w, 34.0));
            ui.put(
                field_rect,
                text_field(
                    &mut picker.file_name,
                    Some(egui::Id::new("file_picker_name")),
                    field_w - 12.0,
                    "file name",
                    None,
                ),
            );

            let (msg, color) = match &picker.error {
                Some(err) => (err.clone(), constants::accent()),
                None => (
                    "Double-click a file or type a name and press Enter".to_string(),
                    constants::dim(),
                ),
            };
            let row_w = (right - left).max(80.0);
            let msg = truncate_chars(&msg, fit_chars(row_w, FontRole::Hint));
            ui.painter().text(
                Pos2::new(left, content_bottom + 52.0),
                egui::Align2::LEFT_CENTER,
                msg,
                constants::font_id(FontRole::Hint),
                color,
            );
        }
        PickerMode::PickFolder => {
            let (msg, color) = match &picker.error {
                Some(err) => (err.clone(), constants::accent()),
                None => match &picker.selected {
                    Some(sel) => {
                        let name = sel
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_else(|| sel.to_string_lossy().into_owned());
                        (format!("Selected: {name}"), constants::text())
                    }
                    None => (
                        "Current folder will be selected.".to_string(),
                        constants::dim(),
                    ),
                },
            };
            let row_w = (right - left).max(80.0);
            let msg = truncate_chars(&msg, fit_chars(row_w, FontRole::Hint));
            ui.painter().text(
                Pos2::new(left, content_bottom + 20.0),
                egui::Align2::LEFT_CENTER,
                msg,
                constants::font_id(FontRole::Hint),
                color,
            );
        }
    }

    // Enter submits from the list / file field unless the path bar already
    // consumed it to navigate.
    let enter = ui
        .ctx()
        .input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter));
    if enter {
        *submit = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::state::file_picker::{FilePicker, PickerMode};
    use eframe::egui::{Event, Key, Modifiers, RawInput};

    fn temp_dir(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "pixesh_file_picker_ui_{name}_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn picker_renders_and_enter_opens_a_typed_image() {
        let dir = temp_dir("enter_open");
        let img = image::RgbaImage::from_pixel(2, 2, image::Rgba([255, 0, 0, 255]));
        img.save(dir.join("pic.png")).unwrap();

        let mut app = PixeshApp::new();
        app.show_welcome = false;
        let mut picker = FilePicker::new(PickerMode::OpenImage, &dir);
        picker.file_name = "pic.png".into();
        app.file_picker = Some(picker);

        let ctx = egui::Context::default();
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, 800.0));
        let raw = RawInput {
            screen_rect: Some(screen),
            events: vec![Event::Key {
                key: Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
            ..Default::default()
        };
        let _ = ctx.run(raw, |ctx| app.ui_file_picker_dialog(ctx));

        assert!(app.file_picker.is_none(), "Enter должен подтвердить выбор файла");
        assert_eq!(app.docs.len(), 2, "картинка открылась новой вкладкой");
        let opened = app.docs.last().unwrap();
        assert_eq!(opened.name, "pic.png");
        assert_eq!((opened.width, opened.height), (2, 2));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn picker_dialog_renders_without_panicking() {
        let dir = temp_dir("render");
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        let mut app = PixeshApp::new();
        app.show_welcome = false;
        app.file_picker = Some(FilePicker::new(PickerMode::PickFolder, &dir));

        let ctx = egui::Context::default();
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, 800.0));
        for _ in 0..2 {
            let raw = RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            };
            let _ = ctx.run(raw, |ctx| app.ui_file_picker_dialog(ctx));
        }
        assert!(app.file_picker.is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
