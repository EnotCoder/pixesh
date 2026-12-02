//! The one dialog window template: frame, draggable header and action bar.

use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};

use super::buttons::text_button;

// ── dialog content layout ────────────────────────────
/// Body of a dialog, already trimmed above the shared bottom action bar.
/// Callers can shrink it further with `reserve_bottom` instead of computing
/// `available_height() - …` by hand.
pub struct DialogContent<'a> {
    pub ui: &'a mut egui::Ui,
    pub rect: Rect,
}

impl<'a> DialogContent<'a> {
    pub fn new(ui: &'a mut egui::Ui, rect: Rect) -> Self {
        Self { ui, rect }
    }

    /// Reserves `h` pixels at the bottom and returns that strip.
    pub fn reserve_bottom(&mut self, h: f32) -> Rect {
        let top = (self.rect.max.y - h).max(self.rect.min.y);
        let reserved = Rect::from_min_max(Pos2::new(self.rect.min.x, top), self.rect.max);
        self.rect.max.y = top;
        reserved
    }

    /// Shorthand for reserving space without using the returned rect.
    pub fn add_space_to_bottom(&mut self, h: f32) {
        let _ = self.reserve_bottom(h);
    }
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

pub(crate) fn window_action_font() -> f32 {
    crate::constants::font(crate::constants::FontRole::Action)
}

pub(crate) fn window_action_h() -> f32 {
    window_action_font() + 16.0
}

/// The one template for every in-app window/dialog: pixel panel, 4px border,
/// body content, a bottom action bar and a draggable top strip.
///
/// `actions` are laid out across the bottom: one button fills the whole row,
/// two or more split it into equal fields. `body` receives a `DialogContent`
/// with the ui and the rect **above** that bar, so every dialog uses the same
/// layout helper. Returns the index of the clicked action, if any. `anim` fades
/// the frame in (`1.0` = fully visible); `offset` is the Area offset from centre.
pub fn window(
    ui: &mut egui::Ui,
    id: egui::Id,
    rect: Rect,
    anim: f32,
    offset: &mut Vec2,
    actions: &[WindowButton<'_>],
    body: impl FnOnce(&mut DialogContent<'_>),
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

    body(&mut DialogContent::new(ui, body_rect));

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
