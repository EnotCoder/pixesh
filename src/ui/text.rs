//! Shared text, label and tab templates.

use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};

use crate::color::lerp_color;

use super::buttons::texture_button;

// ── shared text/label templates ──────────────────────
/// Base text template: one place maps a semantic font role and colour to egui.
pub fn text_at(
    ui: &egui::Ui,
    pos: Pos2,
    align: egui::Align2,
    text: &str,
    role: crate::constants::FontRole,
    color: Color32,
) {
    ui.painter().text(pos, align, text, crate::constants::font_id(role), color);
}

/// Dim fine print: keyboard hints, "Enter / Esc" and similar notes.
pub fn hint_text(ui: &egui::Ui, pos: Pos2, align: egui::Align2, text: &str) {
    text_at(ui, pos, align, text, crate::constants::FontRole::Micro, crate::constants::dim());
}

/// Title laid out inline in a horizontal control strip.
pub fn inline_title(ui: &mut egui::Ui, title: &str, role: crate::constants::FontRole) -> Rect {
    let w = title.len() as f32 * crate::constants::char_w()
        * (crate::constants::font(role) / crate::constants::font_sz())
        + crate::constants::panel_pad();
    let (rect, _) = ui.allocate_exact_size(
        Vec2::new(w, crate::constants::row_h() + 16.0),
        Sense::hover(),
    );
    text_at(
        ui,
        rect.left_center() + Vec2::new(crate::constants::panel_pad(), 0.0),
        egui::Align2::LEFT_CENTER,
        title,
        role,
        crate::constants::text(),
    );
    rect
}

/// Title of a side panel (Layers, Timeline…).
pub fn panel_title(ui: &mut egui::Ui, title: &str) -> Rect {
    let rect = inline_title(ui, title, crate::constants::FontRole::Heading);
    ui.add_space(4.0);
    rect
}

/// Small uppercase section heading with an accent pixel and a trailing rule.
pub fn section_label(ui: &egui::Ui, rect: Rect, y: f32, text: &str) {
    let role = crate::constants::FontRole::Hint;
    let font = crate::constants::font_id(role);
    let gal = ui.fonts(|f| f.layout_no_wrap(text.into(), font.clone(), crate::constants::dim()));
    let x = rect.min.x + crate::constants::panel_pad();
    let p = ui.painter();
    p.rect_filled(
        Rect::from_center_size(Pos2::new(x + 3.0, y), Vec2::splat(6.0)),
        0.0,
        crate::constants::accent(),
    );
    text_at(ui, Pos2::new(x + 14.0, y), egui::Align2::LEFT_CENTER, text, role, crate::constants::dim());
    p.hline(
        (x + 14.0 + gal.size().x + 10.0)..=(rect.max.x - 20.0),
        y,
        Stroke::new(1.0_f32, crate::constants::border()),
    );
}

/// Heading inside a scrolling list (used by the shortcut reference).
pub fn list_section(ui: &mut egui::Ui, title: &str) {
    ui.add_space(9.0);
    let (rect, _) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), crate::constants::font(crate::constants::FontRole::Title)),
        Sense::hover(),
    );
    text_at(
        ui,
        rect.left_center() + Vec2::new(4.0, 0.0),
        egui::Align2::LEFT_CENTER,
        title,
        crate::constants::FontRole::Hint,
        crate::constants::dim(),
    );
}

/// One shortcut row: keys on the left, explanation at `description_x`.
pub fn shortcut_row(ui: &mut egui::Ui, keys: &str, text: &str, description_x: f32) {
    let h = crate::constants::row_h() + 6.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::hover());
    text_at(
        ui,
        rect.left_center() + Vec2::new(4.0, 0.0),
        egui::Align2::LEFT_CENTER,
        keys,
        crate::constants::FontRole::Body,
        crate::constants::accent(),
    );
    text_at(
        ui,
        rect.left_center() + Vec2::new(description_x, 0.0),
        egui::Align2::LEFT_CENTER,
        text,
        crate::constants::FontRole::Body,
        crate::constants::text(),
    );
}

/// Dialog tab: active background, label and a texture close button in one row.
/// Returns `(tab_clicked, close_clicked)`.
pub fn tab_button(
    ui: &mut egui::Ui,
    id: egui::Id,
    rect: Rect,
    label: &str,
    active: bool,
    close_tex: egui::TextureId,
    close_tip: Option<&str>,
) -> (bool, bool) {
    let resp = ui.interact(rect, id, Sense::click());
    let t_active = ui.ctx().animate_bool(id.with("tab_anim"), active);
    let p = ui.painter();
    p.rect_filled(
        rect,
        0.0,
        lerp_color(crate::constants::panel(), crate::constants::hover(), t_active),
    );
    p.rect_stroke(
        rect,
        0.0,
        Stroke::new(2.0_f32, crate::constants::border()),
        egui::StrokeKind::Inside,
    );
    text_at(
        ui,
        Pos2::new(rect.min.x + 8.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        crate::constants::FontRole::Tab,
        crate::constants::text(),
    );

    let close_w = rect.height();
    let close_rect = Rect::from_min_size(
        Pos2::new(rect.max.x - close_w, rect.min.y),
        Vec2::new(close_w, close_w),
    );
    let close_clicked = texture_button(ui, id.with("close"), close_rect, close_tex, false, close_tip);
    (resp.clicked(), close_clicked)
}
