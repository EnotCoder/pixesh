use eframe::egui;
use crate::app::PixeshApp;

mod fit;
mod clear;
mod color;
mod resize;
mod effects;
mod export;
mod help;
mod panels;
mod settings;
mod scale;
mod text;
mod welcome;

impl PixeshApp {
    pub(crate) fn ui_dialogs(&mut self, ctx: &egui::Context) {
        self.ui_welcome_dialog(ctx);
        self.ui_clear_confirm_dialog(ctx);
        self.ui_resize_dialog(ctx);
        self.ui_effects_panel(ctx);
        self.ui_export_dialog(ctx);
        self.ui_panels_dialog(ctx);
        self.ui_settings_dialog(ctx);
        self.ui_help_dialog(ctx);
        self.ui_scale_dialog(ctx);
        self.ui_text_dialog(ctx);
        self.ui_color_input_dialog(ctx);
    }
}
