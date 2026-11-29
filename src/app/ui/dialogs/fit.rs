//! Fitting fixed-size dialogs into small windows.

use eframe::egui::{self, Rect, Sense, Stroke, Vec2};


/// Margin kept free around a dialog, split between both sides.
const DIALOG_MARGIN: f32 = 16.0;

/// Height of the strip at the top of every dialog that can be grabbed to
/// move the window. It sits under the title text painted by each dialog.
const DRAG_STRIP_H: f32 = 34.0;

/// Makes the top of a dialog draggable. `offset` is the Area's offset from the
/// screen centre and is clamped so the frame cannot leave the window.
pub(crate) fn dialog_drag(ui: &mut egui::Ui, frame: Rect, id_salt: &str, offset: &mut Vec2) {
    let limit = ((ui.ctx().screen_rect().size() - frame.size()) * 0.5
        - Vec2::splat(8.0)).max(Vec2::ZERO);
    offset.x = offset.x.clamp(-limit.x, limit.x);
    offset.y = offset.y.clamp(-limit.y, limit.y);

    let strip = Rect::from_min_size(
        frame.min,
        Vec2::new(frame.width(), DRAG_STRIP_H.min(frame.height())),
    );
    let resp = ui.interact(strip, egui::Id::new((id_salt, "dialog_drag")), Sense::drag());
    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Move);
        let hover = crate::constants::hover();
        let tint = egui::Color32::from_rgba_unmultiplied(hover.r(), hover.g(), hover.b(), 70);
        ui.painter().rect_filled(strip, 0.0, tint);
    }
    if resp.dragged() {
        *offset += resp.drag_delta();
        offset.x = offset.x.clamp(-limit.x, limit.x);
        offset.y = offset.y.clamp(-limit.y, limit.y);
    }
}

/// Largest frame a dialog of `designed` size can use inside the window.
fn fitted_size(ctx: &egui::Context, designed: Vec2) -> Vec2 {
    let screen = ctx.screen_rect().size();
    let avail = (screen - Vec2::splat(DIALOG_MARGIN)).max(Vec2::splat(64.0));
    Vec2::new(designed.x.min(avail.x), designed.y.min(avail.y))
}

/// Draws a dialog that keeps its designed content size but fits into the
/// window. The background and border are drawn on the fitted frame; `body`
/// receives the (possibly larger) content rect and runs inside a scroll area
/// when the window is too small to show everything at once.
///
/// `body` must draw all dialog content relative to the given rect and use the
/// provided `ui` for painting/interaction, so it stays clipped and scrollable.
pub(crate) fn fitted_dialog(
    ui: &mut egui::Ui,
    id_salt: &str,
    designed: Vec2,
    offset: &mut Vec2,
    body: impl FnOnce(&mut egui::Ui, Rect),
) {
    let viewport = fitted_size(ui.ctx(), designed);
    let (frame, _) = ui.allocate_exact_size(viewport, Sense::hover());

    let p = ui.painter();
    p.rect_filled(frame, 0.0, crate::constants::panel());
    p.rect_stroke(
        frame,
        0.0,
        Stroke::new(4.0_f32, crate::constants::border()),
        egui::StrokeKind::Outside,
    );
    let need_x = viewport.x + 0.5 < designed.x;
    let need_y = viewport.y + 0.5 < designed.y;

    // When everything fits, the content is exactly the frame.
    if !need_x && !need_y {
        body(ui, frame);
        // Register the drag strip after the body so it sits above any widgets
        // (notably the ScrollArea) that also sense dragging.
        dialog_drag(ui, frame, id_salt, offset);
        return;
    }

    // Content keeps its designed size; when it does not fit, the area below
    // clips it and lets the user scroll to the rest instead of cutting it off.
    let draw = move |ui: &mut egui::Ui| {
        let (content, _) = ui.allocate_exact_size(designed, Sense::hover());
        body(ui, content);
    };

    let mut area = ui.new_child(egui::UiBuilder::new().max_rect(frame));
    if need_x && need_y {
        egui::ScrollArea::both()
            .id_salt(id_salt)
            .auto_shrink([false, false])
            .show(&mut area, draw);
    } else if need_y {
        egui::ScrollArea::vertical()
            .id_salt(id_salt)
            .auto_shrink([false, false])
            .show(&mut area, draw);
    } else {
        egui::ScrollArea::horizontal()
            .id_salt(id_salt)
            .auto_shrink([false, false])
            .show(&mut area, draw);
    }
    dialog_drag(ui, frame, id_salt, offset);
}
