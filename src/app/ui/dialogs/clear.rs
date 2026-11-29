use eframe::egui::{self, Vec2};

use crate::app::PixeshApp;
use crate::ui::{window, WindowButton};

impl PixeshApp {
    /// Mirrors the quit confirmation (`state/update.rs`): same 260 × 260 frame,
    /// same fade/scale animation and the same two-button bottom action bar.
    pub(crate) fn ui_clear_confirm_dialog(&mut self, ctx: &egui::Context) {
        if !self.show_clear_confirm { return; }
        let (area, mut offset) = self.dialog_area("clear_confirm_dialog");
        area.show(ctx, |ui| {
                let size = Vec2::splat(260.0);

                let t = ui.ctx().animate_bool(
                    ui.make_persistent_id("clear_confirm_anim"),
                    self.show_clear_confirm,
                );
                let size = size * (0.8 + 0.2 * t);

                let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
                let action = window(
                    ui,
                    egui::Id::new(("clear_confirm_dialog", "dialog_drag")),
                    rect,
                    t,
                    &mut offset,
                    &[WindowButton::plain("Yes"), WindowButton::plain("No")],
                    |content| {
                        let ui = &mut *content.ui;
                        let rect = content.rect;
                        let mut child = ui.new_child(
                            egui::UiBuilder::new()
                                .layout(egui::Layout::top_down(egui::Align::Center))
                                .max_rect(rect),
                        );
                        child.style_mut().text_styles.insert(
                            egui::TextStyle::Body,
                            crate::constants::font_id(crate::constants::FontRole::Subtitle),
                        );
                        child.add_space(24.0);
                        child.label(egui::RichText::new("Clear all layers?").size(crate::constants::font(crate::constants::FontRole::Medium)).color(crate::constants::text()));
                        child.add_space(12.0);
                        child.label(
                            egui::RichText::new("This can be undone with Ctrl+Z.")
                                .size(crate::constants::font(crate::constants::FontRole::Body))
                                .color(crate::constants::dim()),
                        );
                    },
                );

                match action {
                    Some(0) => {
                        let tab = self.active_tab;
                        self.docs[tab].clear_all_layers();
                        self.show_clear_confirm = false;
                    }
                    Some(1) => self.show_clear_confirm = false,
                    _ => {}
                }
        });
        self.end_dialog_area("clear_confirm_dialog", offset);
    }
}
