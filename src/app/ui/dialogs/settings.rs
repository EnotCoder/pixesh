use eframe::egui::{self, Vec2};
use crate::app::PixeshApp;
use crate::ui::{check_row, float_slider, CheckLabelSide, WindowButton};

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
                let action = fitted_dialog(
                    ui,
                    "settings_scroll",
                    size,
                    &mut offset,
                    &[WindowButton::plain("OK")],
                    |content| {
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
                    ui.label(egui::RichText::new("Settings").size(crate::constants::font(crate::constants::FontRole::Display)).color(crate::constants::text()));
                });
                child_ui.add_space(16.0);

                // ── Arrow Speed ──
                child_ui.vertical_centered(|ui| {
                    ui.label(egui::RichText::new("Arrow Speed").size(crate::constants::font(crate::constants::FontRole::Subtitle)).color(crate::constants::text()));
                });
                child_ui.add_space(4.0);
                child_ui.horizontal(|ui| {
                    ui.add_space(ui.available_width() - 200.0 - crate::constants::panel_pad());
                    ui.add_sized(
                        Vec2::new(200.0, 32.0),
                        float_slider(&mut self.arrow_speed, 1.0, 100.0, 5.0, true),
                    );
                });
                child_ui.add_space(12.0);

                // ── Zoom Speed ──
                child_ui.vertical_centered(|ui| {
                    ui.label(egui::RichText::new("Zoom Speed").size(crate::constants::font(crate::constants::FontRole::Subtitle)).color(crate::constants::text()));
                });
                child_ui.add_space(4.0);
                child_ui.horizontal(|ui| {
                    ui.add_space(ui.available_width() - 200.0 - crate::constants::panel_pad());
                    ui.add_sized(
                        Vec2::new(200.0, 32.0),
                        float_slider(&mut self.zoom_speed, 0.005, 5.0, 0.0, true),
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

                // ── New Year ──
                child_ui.add_space(4.0);
                child_ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
                    if toggle_row(ui, "new_year", "New Year", self.show_new_year) {
                        self.show_new_year = !self.show_new_year;
                    }
                });

                // ── Enter / Escape ──
                let enter = ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter));
                let escape = ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
                if enter || escape {
                    self.show_settings = false;
                }

                },
                );
                if action == Some(0) {
                    self.show_settings = false;
                }
        });
        self.end_dialog_area("settings_dialog", offset);
    }
}
