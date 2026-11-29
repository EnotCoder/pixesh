use eframe::egui::{self, Stroke, Vec2};
use crate::app::PixeshApp;
use crate::constants::*;
use crate::ui::{check_row, hint_text, WindowButton, CheckLabelSide};

use super::fit::fitted_dialog;

/// Dialog rows in the same order as `PixeshApp::panels_dialog_sel`.
const ROWS: [(PanelId, &str, &str); 4] = [
    (PanelId::Toolbar, "Toolbar", "top"),
    (PanelId::Layers, "Layers", "right"),
    (PanelId::Status, "Status Bar", "status"),
    (PanelId::Timeline, "Timeline", "timeline"),
];

impl PixeshApp {
    pub(crate) fn ui_panels_dialog(&mut self, ctx: &egui::Context) {
        if !self.show_panels { return; }
        let (area, mut offset) = self.dialog_area("panels_dialog");
        area.show(ctx, |ui| {
                let size = Vec2::new(250.0, 320.0);
                let action = fitted_dialog(
                    ui,
                    "panels_scroll",
                    size,
                    &mut offset,
                    &[WindowButton::plain("OK")],
                    |content| {
                        let hint_rect = content.reserve_bottom(22.0);
                        let ui = &mut *content.ui;
                        let rect = content.rect;
                let inner = rect.shrink2(Vec2::splat(6.0));
                let mut child_ui = ui.new_child(
                    egui::UiBuilder::new()
                        .layout(egui::Layout::top_down(egui::Align::Center))
                        .max_rect(inner)
                );
                child_ui.style_mut().text_styles.insert(
                    egui::TextStyle::Body,
                    crate::constants::font_id(crate::constants::FontRole::Title),
                );
                child_ui.style_mut().text_styles.insert(
                    egui::TextStyle::Button,
                    crate::constants::font_id(crate::constants::FontRole::Title),
                );
                child_ui.add_space(6.0);
                child_ui.vertical_centered(|ui| {
                    ui.label(egui::RichText::new("Panels").size(crate::constants::font(crate::constants::FontRole::Display)).color(crate::constants::text()));
                });
                child_ui.add_space(20.0);
                child_ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
                    let sz = 30.0;
                    let row_h = sz + 12.0;
                    let ctx = ui.ctx();

                    // Arrows move the selection, Enter toggles the selected
                    // panel, Escape closes the dialog (same as the OK button).
                    let mut sel = self.panels_dialog_sel.min(ROWS.len() - 1);
                    if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown))
                        || ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight))
                    {
                        sel = (sel + 1) % ROWS.len();
                    }
                    if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp))
                        || ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowLeft))
                    {
                        sel = (sel + ROWS.len() - 1) % ROWS.len();
                    }
                    let toggle = ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter));
                    let close = ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));

                    for (idx, (panel, label, id_salt)) in ROWS.iter().copied().enumerate() {
                        let selected = idx == sel;
                        let (row_rect, _) = ui.allocate_exact_size(Vec2::new(160.0, row_h), egui::Sense::click());
                        let p = ui.painter();
                        if selected {
                            p.rect_filled(row_rect, 0.0, crate::constants::hover());
                            p.rect_stroke(
                                row_rect,
                                0.0,
                                Stroke::new(2.0_f32, crate::constants::accent()),
                                egui::StrokeKind::Inside,
                            );
                        }
                        if check_row(
                            ui,
                            egui::Id::new(("panels_cb", id_salt)),
                            row_rect,
                            label,
                            self.panel_visible(panel),
                            sz / 19.0,
                            CheckLabelSide::Left,
                        ) {
                            sel = idx;
                            self.toggle_panel(panel);
                        }

                        if idx + 1 < ROWS.len() {
                            let line = ui.allocate_exact_size(Vec2::new(160.0, 1.0), egui::Sense::hover()).0;
                            ui.painter().hline(line.x_range(), line.center().y, egui::Stroke::new(2.0_f32, crate::constants::border()));
                        }
                    }

                    if toggle {
                        self.toggle_panel(ROWS[sel].0);
                    }
                    if close {
                        self.show_panels = false;
                    }
                    self.panels_dialog_sel = sel;
                });

                // The OK button lives in the shared bottom bar; the hint gets its
                // own reserved strip just above it.
                hint_text(
                    ui,
                    hint_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "↑ ↓ select · Enter toggle · Esc close",
                );
                },
                );
                if action == Some(0) {
                    self.show_panels = false;
                }
        });
        self.end_dialog_area("panels_dialog", offset);
    }
}
