use eframe::egui::{self, Stroke};

use crate::constants::*;
use crate::ui::separator;
use crate::app::PixeshApp;

impl PixeshApp {
    pub(crate) fn ui_status(&mut self, ctx: &egui::Context) {
        let edge = self.status_edge;
        let id = PanelId::Status.ui_id(edge);
        let mut body = |ui: &mut egui::Ui| self.status_body(ui);
        let frame = egui::Frame::new().fill(crate::constants::panel());
        // Status bar is a horizontal strip, restricted to Top or Bottom
        if edge == Edge::Top {
            egui::TopBottomPanel::top(id)
                .frame(frame)
                .show_separator_line(false)
                .show(ctx, &mut body);
        } else {
            egui::TopBottomPanel::bottom(id)
                .frame(frame)
                .show_separator_line(false)
                .show(ctx, &mut body);
        }
    }

    fn status_body(&mut self, ui: &mut egui::Ui) {
                self.grab_handle(ui, PanelId::Status);
                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    ui.add_space(6.0);

                    let i = self.active_tab;
                    let doc = &self.docs[i];

                    // tool name
                    let tool_name = match self.tool {
                        Tool::Brush => "Brush",
                        Tool::Eraser => "Eraser",
                        Tool::Fill => "Fill",
                        Tool::Eyedropper => "Dropper",
                        Tool::Select => "Select",
                        Tool::Move => "Move",
                        Tool::Text => "Text",
                        Tool::Transform => "Transform",
                        Tool::Effects => "Effects",
                    };
                    ui.label(
                        egui::RichText::new(format!("Tool: {}", tool_name))
                            .size(crate::constants::font(crate::constants::FontRole::Body))
                            .color(crate::constants::text()),
                    );

                    separator(ui);

                    // canvas size
                    ui.label(
                        egui::RichText::new(format!("Canvas: {}x{}", doc.width, doc.height))
                            .size(crate::constants::font(crate::constants::FontRole::Body))
                            .color(crate::constants::text()),
                    );

                    separator(ui);

                    // frame
                    ui.label(
                        egui::RichText::new(format!("Frame: {}/{}", doc.active_frame + 1, doc.frames))
                            .size(crate::constants::font(crate::constants::FontRole::Body))
                            .color(crate::constants::text()),
                    );

                    separator(ui);

                    // cursor position
                    if let Some((px, py)) = self.cursor_px {
                        ui.label(
                            egui::RichText::new(format!("Pos: ({}, {})", px, py))
                                .size(crate::constants::font(crate::constants::FontRole::Body))
                                .color(crate::constants::text()),
                        );
                    } else {
                        ui.label(
                            egui::RichText::new("Pos: --")
                                .size(crate::constants::font(crate::constants::FontRole::Body))
                                .color(crate::constants::dim()),
                        );
                    }

                    separator(ui);

                    // zoom
                    let zoom_pct = (doc.zoom * 12.5) as u32;
                    ui.label(
                        egui::RichText::new(format!("Zoom: {}%", zoom_pct))
                            .size(crate::constants::font(crate::constants::FontRole::Body))
                            .color(crate::constants::text()),
                    );

                    separator(ui);

                    // active layer name
                    if let Some(layer) = doc.layers.get(doc.active_layer) {
                        ui.label(
                            egui::RichText::new(format!("Layer: {}", layer.name))
                                .size(crate::constants::font(crate::constants::FontRole::Body))
                                .color(crate::constants::text()),
                        );
                    }

                    // push remaining info to the right
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_space(6.0);

                        // brush size
                        ui.label(
                            egui::RichText::new(format!("Brush: {}", self.brush as i32))
                                .size(crate::constants::font(crate::constants::FontRole::Body))
                                .color(crate::constants::dim()),
                        );

                        separator(ui);

                        // unsaved indicator
                        if doc.unsaved {
                            ui.label(
                                egui::RichText::new("Unsaved")
                                    .size(crate::constants::font(crate::constants::FontRole::Body))
                                    .color(crate::constants::accent()),
                            );
                        }

                        // Ephemeral status hint: displays feedback such as
                        // "nothing selected" so shortcuts like Ctrl+C/Ctrl+V are not silent
                        if !self.status_hint.is_empty() {
                            separator(ui);
                            ui.label(
                                egui::RichText::new(&self.status_hint)
                                    .size(crate::constants::font(crate::constants::FontRole::Body))
                                    .color(crate::constants::accent()),
                            );
                        }
                    });
                });
                ui.add_space(2.0);

                let panel_left = ui.max_rect().left();
                let panel_right = ui.max_rect().right();
                let panel_top = ui.max_rect().top();
                ui.painter().hline(panel_left..=panel_right, panel_top, Stroke::new(8.0_f32, crate::constants::border()));
    }
}
