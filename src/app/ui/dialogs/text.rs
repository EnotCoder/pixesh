use eframe::egui::{self, Vec2};
use crate::app::PixeshApp;
use crate::ui::*;
use crate::app::document::text::draw_text;

use super::fit::fitted_dialog;

impl PixeshApp {
    pub(crate) fn ui_text_dialog(&mut self, ctx: &egui::Context) {
        if !self.show_text { return; }
        let i = self.active_tab;

        let (area, mut offset) = self.dialog_area("text_dialog");
        area.show(ctx, |ui| {
                let size = Vec2::new(340.0, 240.0);
                let action = fitted_dialog(
                    ui,
                    "text_scroll",
                    size,
                    &mut offset,
                    &[WindowButton::plain("Draw"), WindowButton::plain("Cancel")],
                    |content| {
                        let ui = &mut *content.ui;
                        let rect = content.rect;
                        let mut child_ui = ui.new_child(
                            egui::UiBuilder::new()
                                .layout(egui::Layout::top_down(egui::Align::Center))
                                .max_rect(rect)
                        );
                        child_ui.style_mut().text_styles.insert(
                            egui::TextStyle::Body,
                            crate::constants::font_id(crate::constants::FontRole::Title),
                        );

                        child_ui.add_space(8.0);
                        child_ui.vertical_centered(|ui| {
                            ui.label(egui::RichText::new("Add Text").size(crate::constants::font(crate::constants::FontRole::Display)).color(crate::constants::text()));
                        });

                        child_ui.add_space(16.0);

                        // text input
                        let avail = child_ui.available_width() - 24.0;
                        child_ui.horizontal(|ui| {
                            ui.add_space(12.0);
                            ui.add_sized(
                                Vec2::new(avail, 40.0),
                                text_field(&mut self.text_buffer, None, avail, "Enter text...", None),
                            );
                        });

                        child_ui.add_space(12.0);

                        // scale selector
                        child_ui.horizontal(|ui| {
                            ui.add_space(12.0);
                            ui.label("Scale:");
                            let mut scale_val = self.text_scale as i32;
                            ui.add(int_field(&mut scale_val, 1, 8, "", ""));
                            self.text_scale = scale_val.max(1).min(8);
                        });

                        // Preview sits just above the shared bottom action bar, so
                        // typing cannot shift the buttons down.
                        if !self.text_buffer.is_empty() {
                            if let Some((cx, cy)) = self.text_cursor {
                                let preview = format!("@({},{})", cx, cy);
                                let row_h = child_ui.text_style_height(&egui::TextStyle::Body);
                                let preview_rect = egui::Rect::from_min_size(
                                    egui::pos2(rect.min.x + 12.0, rect.max.y - row_h),
                                    Vec2::new(rect.width() - 24.0, row_h),
                                );
                                let mut preview_ui = child_ui.new_child(
                                    egui::UiBuilder::new()
                                        .layout(egui::Layout::left_to_right(egui::Align::Center))
                                        .max_rect(preview_rect),
                                );
                                preview_ui.label(egui::RichText::new(preview).color(egui::Color32::GRAY));
                            }
                        }
                    },
                );

                match action {
                    Some(0) => {
                        if !self.text_buffer.is_empty() {
                            if let Some((cx, cy)) = self.text_cursor {
                                draw_text(
                                    &mut self.docs[i],
                                    cx, cy,
                                    &self.text_buffer,
                                    self.color,
                                    self.text_scale,
                                );
                            }
                        }
                        self.show_text = false;
                        self.text_buffer.clear();
                        self.text_cursor = None;
                    }
                    Some(1) => {
                        self.show_text = false;
                        self.text_buffer.clear();
                        self.text_cursor = None;
                    }
                    _ => {}
                }
        });
        self.end_dialog_area("text_dialog", offset);
    }
}
