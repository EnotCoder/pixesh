use eframe::egui::{self, Vec2};
use crate::app::PixeshApp;
use crate::constants::*;
use crate::ui::*;

use super::fit::fitted_dialog;

impl PixeshApp {
    pub(crate) fn ui_resize_dialog(&mut self, ctx: &egui::Context) {
        if !self.show_resize { return; }
        let i = self.active_tab;

        let (area, mut offset) = self.dialog_area("resize_dialog");
        area.show(ctx, |ui| {
                let size = Vec2::splat(250.0);
                fitted_dialog(ui, "resize_scroll", size, &mut offset, |ui, rect| {
                let mut child_ui = ui.new_child(
                    egui::UiBuilder::new()
                        .layout(egui::Layout::top_down(egui::Align::Center))
                        .max_rect(rect)
                );
                child_ui.style_mut().text_styles.insert(
                    egui::TextStyle::Body,
                    egui::FontId::proportional(28.0),
                );
                child_ui.style_mut().text_styles.insert(
                    egui::TextStyle::Button,
                    egui::FontId::proportional(28.0),
                );

                child_ui.add_space(8.0);
                child_ui.vertical_centered(|ui| {
                    ui.label(egui::RichText::new("Resize Canvas").size(32.0).color(crate::constants::text()));
                });

                child_ui.add_space(20.0);
                let prev_w = self.resize_w as i32;
                let prev_h = self.resize_h as i32;
                child_ui.vertical_centered(|ui| {
                    let mut w = self.resize_w as i32;
                    ui.add(
                        egui::DragValue::new(&mut w)
                            .range(1..=crate::constants::max_side())
                            .prefix("W: "),
                    );
                    self.resize_w = w as f32;
                });
                child_ui.add_space(12.0);
                child_ui.vertical_centered(|ui| {
                    let mut h = self.resize_h as i32;
                    ui.add(
                        egui::DragValue::new(&mut h)
                            .range(1..=crate::constants::max_side())
                            .prefix("H: "),
                    );
                    self.resize_h = h as f32;
                });
                child_ui.add_space(10.0);
                // Keep aspect ratio linked to original canvas dimensions to avoid cumulative drift
                let (ow, oh) = (self.docs[i].width as i32, self.docs[i].height as i32);
                let now_w = self.resize_w as i32;
                let now_h = self.resize_h as i32;
                if self.resize_lock_ratio {
                    if now_w != prev_w {
                        let (w, h) = linked_side(ow, oh, now_w, now_h, true);
                        self.resize_w = w as f32;
                        self.resize_h = h as f32;
                    } else if now_h != prev_h {
                        let (w, h) = linked_side(ow, oh, now_w, now_h, false);
                        self.resize_w = w as f32;
                        self.resize_h = h as f32;
                    }
                }
                child_ui.vertical_centered(|ui| {
                    let mut lock = self.resize_lock_ratio;
                    let font = 1.2;
                    let (row, _) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width().min(170.0), 19.0 * font + 12.0),
                        egui::Sense::hover(),
                    );
                    if check_row(
                        ui,
                        egui::Id::new("resize_lock"),
                        row,
                        "Lock ratio",
                        lock,
                        font,
                        CheckLabelSide::Right,
                    ) {
                        lock = !lock;
                        self.resize_lock_ratio = lock;
                        // Enabling lock immediately realigns the pair with the original aspect ratio
                        if lock {
                            let (w, h) = linked_side(
                                self.docs[i].width as i32,
                                self.docs[i].height as i32,
                                self.resize_w as i32,
                                self.resize_h as i32,
                                true,
                            );
                            self.resize_w = w as f32;
                            self.resize_h = h as f32;
                        }
                    }
                });

                let enter = ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter));
                if enter {
                    if self.resize_w as usize != self.docs[i].width
                        || self.resize_h as usize != self.docs[i].height
                    {
                        self.docs[i].resize_canvas(self.resize_w as usize, self.resize_h as usize);
                        self.docs[i].needs_zoom_fit = true;
                    }
                    self.show_resize = false;
                }

                child_ui.add_space(child_ui.available_height() - 44.0);
                let spacing = child_ui.style().spacing.item_spacing.x;
                let half_w = (child_ui.available_width() - spacing) / 2.0;
                child_ui.horizontal(|ui| {
                    if btn_min_w(ui, "Apply", half_w) {
                        if self.resize_w as usize != self.docs[i].width
                            || self.resize_h as usize != self.docs[i].height
                        {
                            self.docs[i].resize_canvas(self.resize_w as usize, self.resize_h as usize);
                            self.docs[i].needs_zoom_fit = true;
                        }
                        self.show_resize = false;
                    }
                    if btn_min_w(ui, "Cancel", half_w) {
                        self.show_resize = false;
                    }
                });
                });
        });
        self.end_dialog_area("resize_dialog", offset);
    }
}
