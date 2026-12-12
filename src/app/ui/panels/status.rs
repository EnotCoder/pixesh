use eframe::egui::{self, Stroke};

use crate::constants::*;
use crate::app::PixeshApp;

/// Compact status-bar label. All items share one small font so the strip stays
/// short no matter which of them are visible.
fn status_label(ui: &mut egui::Ui, text: impl Into<String>, color: egui::Color32) {
    ui.label(
        egui::RichText::new(text)
            .size(font(FontRole::Small))
            .color(color),
    );
}

/// Middle dot between items. Unlike `separator`, it does not force the strip
/// to grow vertically.
fn status_dot(ui: &mut egui::Ui) {
    status_label(ui, "·", dim());
}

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
                    ui.spacing_mut().item_spacing.x = 6.0;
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
                    status_label(ui, format!("Tool: {}", tool_name), text());

                    status_dot(ui);

                    // canvas size
                    status_label(ui, format!("Canvas: {}x{}", doc.width, doc.height), text());

                    status_dot(ui);

                    // frame
                    status_label(
                        ui,
                        format!("Frame: {}/{}", doc.active_frame + 1, doc.frames),
                        text(),
                    );

                    status_dot(ui);

                    // cursor position
                    if let Some((px, py)) = self.cursor_px {
                        status_label(ui, format!("Pos: ({}, {})", px, py), text());
                    } else {
                        status_label(ui, "Pos: --", dim());
                    }

                    status_dot(ui);

                    // zoom
                    let zoom_pct = (doc.zoom * 12.5) as u32;
                    status_label(ui, format!("Zoom: {}%", zoom_pct), text());

                    status_dot(ui);

                    // active layer name
                    if let Some(layer) = doc.layers.get(doc.active_layer) {
                        status_label(ui, format!("Layer: {}", layer.name), text());
                    }

                    // push remaining info to the right
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_space(6.0);

                        // brush size
                        status_label(ui, format!("Brush: {}", self.brush as i32), dim());

                        status_dot(ui);

                        // saved-state indicator, always visible
                        if doc.unsaved {
                            status_label(ui, "Unsaved", accent());
                        } else {
                            status_label(ui, "Saved", dim());
                        }

                        status_dot(ui);

                        // selection: committed rect, or the live drag rectangle
                        let sel = doc.sel.or_else(|| match (doc.sel_start, doc.sel_end) {
                            (Some(a), Some(b)) => {
                                let mw = (doc.width as i32 - 1).max(0);
                                let mh = (doc.height as i32 - 1).max(0);
                                Some((
                                    a.0.min(b.0).clamp(0, mw),
                                    a.1.min(b.1).clamp(0, mh),
                                    a.0.max(b.0).clamp(0, mw),
                                    a.1.max(b.1).clamp(0, mh),
                                ))
                            }
                            _ => None,
                        });
                        match sel {
                            Some((x0, y0, x1, y1)) => status_label(
                                ui,
                                format!(
                                    "Sel: {}x{} @ ({}, {})",
                                    x1 - x0 + 1,
                                    y1 - y0 + 1,
                                    x0,
                                    y0
                                ),
                                text(),
                            ),
                            None => status_label(ui, "Sel: none", dim()),
                        }

                        // Ephemeral status hint: displays feedback such as
                        // "nothing selected" so shortcuts like Ctrl+C/Ctrl+V are not silent
                        if !self.status_hint.is_empty() {
                            status_dot(ui);
                            status_label(ui, self.status_hint.as_str(), accent());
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
