//! Form controls shared by dialogs and panels.

use eframe::egui::{self, Pos2, Rect, Sense, Stroke, Vec2};

use crate::color::lerp_color;

// ── shared form widgets ──────────────────────────────
/// Integer field with the same range/clamping rules everywhere.
pub fn int_field<'a>(
    value: &'a mut i32,
    min: i32,
    max: i32,
    prefix: &'static str,
    suffix: &'static str,
) -> egui::DragValue<'a> {
    egui::DragValue::new(value).range(min..=max).prefix(prefix).suffix(suffix)
}

/// Float field with a speed shared by FPS, effects and tool values.
pub fn float_field<'a>(
    value: &'a mut f32,
    min: f32,
    max: f32,
    speed: f32,
    prefix: &'static str,
    suffix: &'static str,
) -> egui::DragValue<'a> {
    egui::DragValue::new(value)
        .range(min..=max)
        .speed(speed)
        .prefix(prefix)
        .suffix(suffix)
}

/// Single-line text field with the same hint and Enter behaviour everywhere.
pub fn text_field<'a>(
    text: &'a mut String,
    id: Option<egui::Id>,
    desired_width: f32,
    hint: &'static str,
    return_key: Option<egui::Key>,
) -> egui::TextEdit<'a> {
    let mut field = egui::TextEdit::singleline(text)
        .desired_width(desired_width)
        .hint_text(hint);
    if let Some(id) = id {
        field = field.id(id);
    }
    if let Some(key) = return_key {
        field = field.return_key(Some(egui::KeyboardShortcut::new(egui::Modifiers::NONE, key)));
    }
    field
}

/// Slider shared by every numeric setting. `show_value` lets callers either use
/// egui's inline number or paint the value themselves in an aligned accent label.
/// A `step` of `0.0` keeps egui's default step.
pub fn float_slider(
    value: &mut f32,
    lo: f32,
    hi: f32,
    step: f64,
    show_value: bool,
) -> egui::Slider<'_> {
    let mut slider = egui::Slider::new(value, lo..=hi).show_value(show_value);
    if step > 0.0 {
        slider = slider.step_by(step);
    }
    slider
}

// ── separator ────────────────────────────────────────
pub fn separator(ui: &mut egui::Ui) {
    let h = crate::constants::row_h() + 16.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(4.0, h), Sense::hover());
    ui.painter().vline(
        rect.center().x,
        rect.y_range(),
        Stroke::new(4.0_f32, crate::constants::border()),
    );
}

/// Where the label sits relative to the checkbox.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CheckLabelSide {
    Right,
    Left,
}

/// One template for every checkbox: the pixel square from the toolbar's Grid
/// toggle plus its label. `font` is a scale multiplier against base 19 px.
/// Returns true when the row was clicked; the caller toggles its state once.
pub fn check_row(
    ui: &mut egui::Ui,
    id: egui::Id,
    rect: egui::Rect,
    label: &str,
    value: bool,
    font: f32,
    side: CheckLabelSide,
) -> bool {
    let sz = 19.0 * font;
    let cbs = 18.0;
    let cy = rect.center().y;

    let (cb_rect, text_pos) = match side {
        CheckLabelSide::Right => (
            Rect::from_min_size(
                Pos2::new(rect.min.x, cy - cbs * 0.5),
                Vec2::splat(cbs),
            ),
            Pos2::new(rect.min.x + cbs + 8.0, cy),
        ),
        CheckLabelSide::Left => (
            Rect::from_min_size(
                Pos2::new(rect.max.x - cbs - 4.0, cy - cbs * 0.5),
                Vec2::splat(cbs),
            ),
            Pos2::new(rect.min.x + 4.0, cy),
        ),
    };

    // ── square: 1:1 with the toolbar Grid checkbox ──
    let t = ui.ctx().animate_bool(id.with("anim"), value);
    let p = ui.painter();
    p.rect_filled(cb_rect, 0.0, crate::constants::panel());
    p.rect_stroke(
        cb_rect,
        0.0,
        Stroke::new(4.0_f32, crate::constants::border()),
        egui::StrokeKind::Outside,
    );
    if t > 0.0 {
        let inner = cb_rect.shrink(4.0 * (1.0 - t));
        p.rect_filled(
            inner,
            0.0,
            lerp_color(crate::constants::panel(), crate::constants::accent(), t),
        );
    }

    // ── label is part of the same template ──
    if !label.is_empty() {
        p.text(
            text_pos,
            egui::Align2::LEFT_CENTER,
            label,
            egui::FontId::proportional(sz),
            crate::constants::text(),
        );
    }

    ui.interact(rect, id, egui::Sense::click()).clicked()
}
