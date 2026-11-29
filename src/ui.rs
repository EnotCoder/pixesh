use eframe::egui::{self, Color32, ColorImage, Pos2, Rect, Sense, Stroke, Vec2};

use crate::color::lerp_color;

/// Apply the dark pixel-art style. Called at startup and after a Lua reload so
/// egui's own widgets follow the same theme as the custom-painted ones.
pub(crate) fn apply_style(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.visuals = egui::Visuals {
        dark_mode: true,
        override_text_color: Some(crate::constants::text()),
        window_fill: crate::constants::panel(),
        panel_fill: crate::constants::panel(),
        faint_bg_color: crate::constants::panel_light(),
        extreme_bg_color: crate::constants::bg(),
        ..Default::default()
    };
    style.spacing.item_spacing = egui::Vec2::new(10.0, 6.0);
    style.spacing.button_padding = egui::Vec2::new(10.0, 6.0);
    // Pixel-art style: zero corner radius everywhere
    style.visuals.widgets.noninteractive.corner_radius = egui::CornerRadius::ZERO;
    style.visuals.widgets.inactive.corner_radius = egui::CornerRadius::ZERO;
    style.visuals.widgets.hovered.corner_radius = egui::CornerRadius::ZERO;
    style.visuals.widgets.active.corner_radius = egui::CornerRadius::ZERO;
    style.visuals.widgets.open.corner_radius = egui::CornerRadius::ZERO;
    style.visuals.window_corner_radius = egui::CornerRadius::ZERO;
    style.visuals.menu_corner_radius = egui::CornerRadius::ZERO;
    style.visuals.handle_shape = egui::style::HandleShape::Rect { aspect_ratio: 1.0 };
    style.text_styles.insert(
        egui::TextStyle::Body,
        egui::FontId::proportional(crate::constants::font_sz()),
    );
    ctx.set_style(style);
}

pub(crate) fn load_icon_texture(ui: &egui::Ui, name: &str, bytes: &[u8]) -> egui::TextureHandle {
    let img = match image::load_from_memory(bytes) {
        Ok(img) => img.into_rgba8(),
        Err(_) => return {
            let fallback = ColorImage::from_rgba_unmultiplied([1, 1], &[255, 0, 255, 255]);
            ui.ctx().load_texture(name, fallback, egui::TextureOptions::NEAREST)
        },
    };
    let w = img.width() as usize;
    let h = img.height() as usize;
    let raw = img.into_raw();
    let ci = ColorImage::from_rgba_unmultiplied([w, h], &raw);
    ui.ctx().load_texture(name, ci, egui::TextureOptions::NEAREST)
}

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
    let (draw_rect, resp) = button_frame(ui, id, rect, active, accent_style, tip);
    ui.painter().text(
        draw_rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::proportional(font),
        crate::constants::text(),
    );
    button_border(ui, draw_rect, accent_style);
    resp.clicked()
}

/// Auto-sized version of the text template.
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
    let (draw_rect, resp) = button_frame(ui, id, rect, active, false, tip);
    ui.painter().image(
        tex_id,
        draw_rect,
        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
        Color32::WHITE,
    );
    button_border(ui, draw_rect, false);
    resp.clicked()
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

// ── dialog window template ───────────────────────────
/// Height of the top strip that can be grabbed to move any dialog window.
const WINDOW_DRAG_H: f32 = 34.0;

/// One button in the bottom action bar of a dialog window.
pub struct WindowButton<'a> {
    pub label: &'a str,
    /// Welcome-style primary button: lighter base, accent border.
    pub accent: bool,
}

impl<'a> WindowButton<'a> {
    /// Ordinary bottom button ("Cancel", "No", …).
    pub fn plain(label: &'a str) -> Self {
        Self { label, accent: false }
    }

    /// Primary bottom button ("OK", "Yes", …).
    pub fn accent(label: &'a str) -> Self {
        Self { label, accent: true }
    }
}

fn window_action_font() -> f32 {
    crate::constants::font_sz() * 1.4
}

fn window_action_h() -> f32 {
    window_action_font() + 16.0
}

/// The one template for every in-app window/dialog: pixel panel, 4px border,
/// body content, a bottom action bar and a draggable top strip.
///
/// `actions` are laid out across the bottom: one button fills the whole row,
/// two or more split it into equal fields. `body` receives the rect **above**
/// that bar. Returns the index of the clicked action, if any. `anim` fades the
/// frame in (`1.0` = fully visible); `offset` is the Area offset from centre.
pub fn window(
    ui: &mut egui::Ui,
    id: egui::Id,
    rect: Rect,
    anim: f32,
    offset: &mut Vec2,
    actions: &[WindowButton<'_>],
    body: impl FnOnce(&mut egui::Ui, Rect),
) -> Option<usize> {
    let action_h = if actions.is_empty() { 0.0 } else { window_action_h() };
    let body_rect = Rect::from_min_max(
        rect.min,
        Pos2::new(rect.max.x, (rect.max.y - action_h).max(rect.min.y)),
    );

    let p = ui.painter();
    p.rect_filled(rect, 0.0, crate::constants::panel().gamma_multiply(anim));
    p.rect_stroke(
        rect,
        0.0,
        Stroke::new(4.0_f32, crate::constants::border().gamma_multiply(anim)),
        egui::StrokeKind::Outside,
    );

    body(ui, body_rect);

    let mut clicked = None;
    if !actions.is_empty() {
        let bar = Rect::from_min_max(
            Pos2::new(rect.min.x, rect.max.y - action_h),
            rect.max,
        );
        let field_w = bar.width() / actions.len() as f32;
        for (i, action) in actions.iter().enumerate() {
            let field = Rect::from_min_size(
                Pos2::new(bar.min.x + i as f32 * field_w, bar.min.y),
                Vec2::new(field_w, action_h),
            );
            if text_button(
                ui,
                id.with(("action", i)),
                field,
                action.label,
                window_action_font(),
                false,
                action.accent,
                None,
            ) {
                clicked = Some(i);
            }
        }
    }

    // Registered after the body so the strip stays above widgets that also
    // sense dragging (notably ScrollArea).
    let limit = ((ui.ctx().screen_rect().size() - rect.size()) * 0.5 - Vec2::splat(8.0))
        .max(Vec2::ZERO);
    offset.x = offset.x.clamp(-limit.x, limit.x);
    offset.y = offset.y.clamp(-limit.y, limit.y);

    let strip = Rect::from_min_size(
        rect.min,
        Vec2::new(rect.width(), WINDOW_DRAG_H.min(rect.height())),
    );
    let resp = ui.interact(strip, id, Sense::drag());
    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Move);
        let hover = crate::constants::hover();
        let tint = Color32::from_rgba_unmultiplied(hover.r(), hover.g(), hover.b(), 70);
        ui.painter().rect_filled(strip, 0.0, tint);
    }
    if resp.dragged() {
        *offset += resp.drag_delta();
        offset.x = offset.x.clamp(-limit.x, limit.x);
        offset.y = offset.y.clamp(-limit.y, limit.y);
    }

    clicked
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

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Event, Modifiers, PointerButton, RawInput};

    fn input(screen: Rect, events: Vec<Event>) -> RawInput {
        RawInput {
            screen_rect: Some(screen),
            events,
            ..Default::default()
        }
    }

    #[test]
    fn text_button_reports_exactly_one_click() {
        let ctx = egui::Context::default();
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(800.0, 600.0));
        let area_id = egui::Id::new("text_button_test");
        let button_id = egui::Id::new("test_button");
        let local = Rect::from_min_size(Pos2::ZERO, Vec2::new(120.0, 40.0));
        let mut clicks = 0;

        let draw = |ui: &mut egui::Ui, clicks: &mut usize| {
            if text_button(ui, button_id, local, "OK", 20.0, false, false, None) {
                *clicks += 1;
            }
        };

        let _ = ctx.run(input(screen, Vec::new()), |ctx| {
            egui::Area::new(area_id)
                .fixed_pos(Pos2::ZERO)
                .show(ctx, |ui| draw(ui, &mut clicks));
        });
        let area = ctx
            .memory(|m| m.area_rect(area_id))
            .expect("button Area should be visible");
        let pos = area.min + Vec2::new(60.0, 20.0);

        let press = Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        };
        let release = Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        };
        for events in [vec![Event::PointerMoved(pos)], vec![press], vec![release]] {
            let _ = ctx.run(input(screen, events), |ctx| {
                egui::Area::new(area_id)
                    .fixed_pos(Pos2::ZERO)
                    .show(ctx, |ui| draw(ui, &mut clicks));
            });
        }

        assert_eq!(clicks, 1);
    }

    /// Clicks once at `point` inside a window action bar and returns both the
    /// clicked index and the body rect the template handed to its content.
    fn click_window_action(actions: &[WindowButton<'_>], point: Pos2) -> (Option<usize>, Rect) {
        let ctx = egui::Context::default();
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(800.0, 600.0));
        let area_id = egui::Id::new("window_action_test");
        let frame = Rect::from_min_size(Pos2::ZERO, Vec2::new(300.0, 200.0));
        let mut offset = Vec2::ZERO;
        let mut body = Rect::NOTHING;
        let mut clicked = None;

        let mut draw = |ui: &mut egui::Ui, clicked: &mut Option<usize>, body: &mut Rect| {
            *clicked = window(
                ui,
                egui::Id::new("window_actions"),
                frame,
                1.0,
                &mut offset,
                actions,
                |_, rect| *body = rect,
            );
        };
        let mut render = |ctx: &egui::Context, events: Vec<Event>, draw: &mut dyn FnMut(&mut egui::Ui, &mut Option<usize>, &mut Rect)| {
            let _ = ctx.run(input(screen, events), |ctx| {
                egui::Area::new(area_id)
                    .fixed_pos(Pos2::ZERO)
                    .show(ctx, |ui| draw(ui, &mut clicked, &mut body));
            });
        };

        render(&ctx, Vec::new(), &mut draw);
        render(&ctx, vec![Event::PointerMoved(point)], &mut draw);
        render(&ctx, vec![Event::PointerButton {
            pos: point,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        }], &mut draw);
        render(&ctx, vec![Event::PointerButton {
            pos: point,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }], &mut draw);

        (clicked, body)
    }

    #[test]
    fn window_action_bar_fills_or_splits_the_bottom_row() {
        let y = 200.0 - window_action_h() * 0.5;
        let (one, body) = click_window_action(
            &[WindowButton::plain("OK")],
            Pos2::new(225.0, y),
        );
        assert_eq!(one, Some(0), "a single button must fill the whole row");
        assert_eq!(body.max.y, 200.0 - window_action_h());

        let (left, _) = click_window_action(
            &[WindowButton::plain("Yes"), WindowButton::plain("No")],
            Pos2::new(75.0, y),
        );
        assert_eq!(left, Some(0));
        let (right, _) = click_window_action(
            &[WindowButton::plain("Yes"), WindowButton::plain("No")],
            Pos2::new(225.0, y),
        );
        assert_eq!(right, Some(1), "two buttons must split the row in half");
    }
}
