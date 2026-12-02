//! Shared button templates: text, texture and custom-content buttons.

use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};

use crate::color::lerp_color;

/// Shared frame for both ordinary button templates: interaction, hover/press
/// animation, drop shadow and background. The caller draws its own content and
/// then finishes the border.
fn button_frame(
    ui: &mut egui::Ui,
    id: egui::Id,
    rect: Rect,
    active: bool,
    accent_style: bool,
    tip: Option<&str>,
) -> (Rect, egui::Response) {
    let resp = ui.interact(rect, id, Sense::click());
    let resp = match tip {
        Some(tip) => resp.on_hover_text(tip),
        None => resp,
    };

    let t_hover = ui.ctx().animate_bool(resp.id.with("hover"), resp.hovered());
    let t_active = ui.ctx().animate_bool(resp.id.with("active"), active);

    let base = if accent_style {
        crate::constants::panel_light()
    } else {
        crate::constants::panel()
    };
    let mut bg = lerp_color(base, crate::constants::hover(), t_hover);
    bg = lerp_color(bg, crate::constants::accent(), t_active);

    let down = resp.is_pointer_button_down_on();
    let offset = if down { 2.0 } else { 0.0 };
    let draw_rect = rect.translate(Vec2::new(0.0, offset));

    let p = ui.painter();
    if !down {
        p.rect_filled(rect.translate(Vec2::new(0.0, 2.0)), 0.0, crate::constants::border());
    }
    p.rect_filled(draw_rect, 0.0, bg);

    (draw_rect, resp)
}

/// Border drawn last so it covers the content edges.
fn button_border(ui: &egui::Ui, rect: Rect, accent_style: bool) {
    let border = if accent_style {
        crate::constants::accent()
    } else {
        crate::constants::border()
    };
    ui.painter().rect_stroke(
        rect,
        0.0,
        Stroke::new(4.0_f32, border),
        egui::StrokeKind::Inside,
    );
}

/// Template 1: an ordinary button with a text label.
#[allow(clippy::too_many_arguments)]
pub fn text_button(
    ui: &mut egui::Ui,
    id: egui::Id,
    rect: Rect,
    label: &str,
    font: f32,
    active: bool,
    accent_style: bool,
    tip: Option<&str>,
) -> bool {
    button_with_content(ui, id, rect, active, accent_style, tip, |ui, draw_rect| {
        ui.painter().text(
            draw_rect.center(),
            egui::Align2::CENTER_CENTER,
            label,
            egui::FontId::proportional(font),
            crate::constants::text(),
        );
    })
}

/// Auto-sized version of the text template.
#[allow(clippy::too_many_arguments)]
pub fn text_button_auto(
    ui: &mut egui::Ui,
    min_w: f32,
    height: f32,
    label: &str,
    font: f32,
    active: bool,
    accent_style: bool,
    tip: Option<&str>,
) -> bool {
    let label_w = label.len() as f32
        * crate::constants::char_w()
        * (font / crate::constants::font_sz())
        + 28.0;
    let (id, rect) = ui.allocate_space(Vec2::new(label_w.max(min_w), height));
    text_button(ui, id, rect, label, font, active, accent_style, tip)
}

/// Template 2: an ordinary button where a texture replaces the text.
pub fn texture_button(
    ui: &mut egui::Ui,
    id: egui::Id,
    rect: Rect,
    tex_id: egui::TextureId,
    active: bool,
    tip: Option<&str>,
) -> bool {
    button_with_content(ui, id, rect, active, false, tip, |ui, draw_rect| {
        ui.painter().image(
            tex_id,
            draw_rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
    })
}

/// Auto-sized version of the texture template (square by default).
pub fn texture_button_auto(
    ui: &mut egui::Ui,
    size: f32,
    tex_id: egui::TextureId,
    active: bool,
    tip: Option<&str>,
) -> bool {
    let (id, rect) = ui.allocate_space(Vec2::splat(size));
    texture_button(ui, id, rect, tex_id, active, tip)
}

// Thin aliases for existing callsites. All drawing lives in the two templates.
pub fn btn_min_w(ui: &mut egui::Ui, label: &str, min_w: f32) -> bool {
    let font_id = ui.style().text_styles.get(&egui::TextStyle::Button)
        .cloned()
        .unwrap_or(egui::FontId::proportional(crate::constants::font_sz()));
    let font = font_id.size;
    text_button_auto(ui, min_w, font + 16.0, label, font, false, false, None)
}

pub fn toggle_btn(ui: &mut egui::Ui, label: &str, active: bool) -> bool {
    let font_id = ui.style().text_styles.get(&egui::TextStyle::Button)
        .cloned()
        .unwrap_or(egui::FontId::proportional(crate::constants::font_sz()));
    text_button_auto(
        ui,
        80.0,
        crate::constants::row_h() + 16.0,
        label,
        font_id.size,
        active,
        false,
        None,
    )
}

pub fn icon_btn_tip(ui: &mut egui::Ui, tex_id: egui::TextureId, active: bool, tip: &str) -> bool {
    texture_button_auto(ui, crate::constants::row_h() + 16.0, tex_id, active, Some(tip))
}

/// Button template with custom content (icons, sparkles, colour swatches…).
/// The frame, hover/press animation, shadow and border stay identical to the
/// text and texture buttons; only the painted content differs.
pub fn button_with_content(
    ui: &mut egui::Ui,
    id: egui::Id,
    rect: Rect,
    active: bool,
    accent_style: bool,
    tip: Option<&str>,
    content: impl FnOnce(&egui::Ui, Rect),
) -> bool {
    let (draw_rect, resp) = button_frame(ui, id, rect, active, accent_style, tip);
    content(ui, draw_rect);
    button_border(ui, draw_rect, accent_style);
    resp.clicked()
}

/// Clickable colour tile: same press/shadow behaviour as a button, with a
/// colour fill and a hover-brightened 2px outline instead of a text label.
pub fn swatch_button(
    ui: &mut egui::Ui,
    id: egui::Id,
    rect: Rect,
    color: Color32,
    tip: Option<&str>,
) -> bool {
    let (draw_rect, resp) = button_frame(ui, id, rect, false, false, tip);
    let p = ui.painter();
    p.rect_filled(draw_rect, 0.0, color);
    let hover = ui.ctx().animate_bool(resp.id.with("hover"), resp.hovered());
    let border = lerp_color(crate::constants::border(), Color32::WHITE, hover);
    p.rect_stroke(draw_rect, 0.0, Stroke::new(2.0_f32, border), egui::StrokeKind::Outside);
    resp.clicked()
}
