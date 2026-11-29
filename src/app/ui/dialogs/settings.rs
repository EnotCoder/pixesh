use eframe::egui::{self, Pos2, Rect, Vec2};
use crate::app::PixeshApp;
use crate::ui::{check_row, text_button, CheckLabelSide};

use super::fit::fitted_dialog;

/// One settings row: label on the left, shared checkbox template on the right.
/// Returns true when the row was clicked.
fn toggle_row(ui: &mut egui::Ui, id: &str, label: &str, value: bool) -> bool {
    let sz = 24.0;
    let row_h = sz + 12.0;
    let (row_rect, _) = ui.allocate_exact_size(Vec2::new(200.0, row_h), egui::Sense::click());
    check_row(
        ui,
        egui::Id::new(id),
        row_rect,
        label,
        value,
        sz / 19.0,
        CheckLabelSide::Left,
    )
}

impl PixeshApp {
    pub(crate) fn ui_settings_dialog(&mut self, ctx: &egui::Context) {
        if !self.show_settings { return; }
        let (area, mut offset) = self.dialog_area("settings_dialog");
        area.show(ctx, |ui| {
                let size = Vec2::new(300.0, 440.0);
                fitted_dialog(ui, "settings_scroll", size, &mut offset, |ui, rect| {
                let inner = rect.shrink2(Vec2::splat(6.0));
                let mut child_ui = ui.new_child(
                    egui::UiBuilder::new()
                        .layout(egui::Layout::top_down(egui::Align::Center))
                        .max_rect(inner)
                );
                child_ui.style_mut().text_styles.insert(
                    egui::TextStyle::Body,
                    egui::FontId::proportional(28.0),
                );
                child_ui.style_mut().text_styles.insert(
                    egui::TextStyle::Button,
                    egui::FontId::proportional(28.0),
                );

                child_ui.add_space(6.0);
                child_ui.vertical_centered(|ui| {
                    ui.label(egui::RichText::new("Settings").size(32.0).color(crate::constants::text()));
                });
                child_ui.add_space(16.0);

                // ── Arrow Speed ──
                child_ui.vertical_centered(|ui| {
                    ui.label(egui::RichText::new("Arrow Speed").size(24.0).color(crate::constants::text()));
                });
                child_ui.add_space(4.0);
                child_ui.horizontal(|ui| {
                    ui.add_space(ui.available_width() - 200.0 - crate::constants::panel_pad());
                    ui.add_sized(
                        Vec2::new(200.0, 32.0),
                        egui::Slider::new(&mut self.arrow_speed, 1.0..=100.0)
                            .show_value(true)
                            .step_by(5.0),
                    );
                });
                child_ui.add_space(12.0);

                // ── Zoom Speed ──
                child_ui.vertical_centered(|ui| {
                    ui.label(egui::RichText::new("Zoom Speed").size(24.0).color(crate::constants::text()));
                });
                child_ui.add_space(4.0);
                child_ui.horizontal(|ui| {
                    ui.add_space(ui.available_width() - 200.0 - crate::constants::panel_pad());
                    ui.add_sized(
                        Vec2::new(200.0, 32.0),
                        egui::Slider::new(&mut self.zoom_speed, 0.005..=5.0)
                            .show_value(true),
                    );
                });

                // ── Show Welcome ──
                child_ui.add_space(4.0);
                child_ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
                    if toggle_row(ui, "welcome", "Show Welcome", self.welcome_show_again) {
                        self.welcome_show_again = !self.welcome_show_again;
                        if self.welcome_show_again {
                            self.show_welcome = true;
                        }
                    }
                });

                // ── Snow ──
                child_ui.add_space(4.0);
                child_ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
                    if toggle_row(ui, "snow", "falling snow", self.show_snow) {
                        self.show_snow = !self.show_snow;
                    }
                });

                // ── Enter / Escape ──
                let enter = ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter));
                let escape = ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
                if enter || escape {
                    self.show_settings = false;
                }

                // ── OK button ──
                child_ui.add_space(child_ui.available_height() - 44.0);
                let w = rect.width();
                let btn_y = rect.max.y - 40.0;
                let btn_rect = Rect::from_min_size(
                    Pos2::new(rect.min.x, btn_y),
                    Vec2::new(w, 40.0),
                );
                if text_button(
                    &mut child_ui,
                    egui::Id::new("btn_settings_ok"),
                    btn_rect,
                    "OK",
                    crate::constants::font_sz(),
                    false,
                    false,
                    None,
                ) {
                    self.show_settings = false;
                }
                });
        });
        self.end_dialog_area("settings_dialog", offset);
    }
}
