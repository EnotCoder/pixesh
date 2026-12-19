use eframe::egui::{self, Vec2};

use crate::ui::{apply_style, window, WindowButton};

use crate::constants::*;

use super::PixeshApp;

// ── eframe::App ──────────────────────────────────────
impl eframe::App for PixeshApp {
    /// eframe calls this once per auto_save_interval and on exit. eframe 0.31
    /// has no restore method, so reading lives in load_prefs.
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        #[cfg(feature = "persistence")]
        {
            let prefs = self.prefs();
            // Skip redundant writes: serializing + writing app.ron can block the
            // UI thread long enough for the desktop to flag "Not Responding".
            if self.last_saved_prefs.as_ref() == Some(&prefs) {
                return;
            }
            eframe::set_value(storage, crate::app::config::PREFS_KEY, &prefs);
            self.last_saved_prefs = Some(prefs);
        }
        #[cfg(not(feature = "persistence"))]
        let _ = storage;
    }

    /// Auto-save is a safety net for crashes. Keep it very infrequent:
    /// on some Wayland/desktop setups the periodic save can block the UI thread
    /// long enough to trigger "Application Not Responding".
    fn auto_save_interval(&self) -> std::time::Duration {
        std::time::Duration::from_secs(30 * 60)
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.last_time = ctx.input(|i| i.time);
        #[cfg(feature = "rfd")]
        {
            if self.window_handle.is_none() {
                self.window_handle = crate::app::state::file_dialogs::ParentWindowHandle::from_frame(_frame);
            }
        }
        self.poll_background_tasks(ctx);
        self.handle_input(ctx);
        // Ctrl+Shift+R (or any other reload) may have changed the theme.
        let version = crate::app::lua_config::version();
        if self.config_version != version {
            self.config_version = version;
            apply_style(ctx);
        }
        self.update_playback(ctx);
        self.handle_dropped_files(ctx);

        // ── Desktop-style layout for everyone ──
        // panel order is computed from the layout: top and bottom strips
        // first, then side panels, then the canvas
        for p in self.draw_order() {
            match p {
                PanelId::Toolbar => self.ui_toolbar(ctx),
                PanelId::Layers => self.ui_layers(ctx),
                PanelId::Status => self.ui_status(ctx),
                PanelId::Timeline => self.ui_timeline(ctx),
            }
        }
        self.ui_canvas(ctx);

        self.ui_dialogs(ctx);
        self.draw_drop_overlay(ctx);
        self.ui_panel_drag(ctx);

        // Keep the event loop alive when unfocused/idle so Wayland/Hyprland
        // pings get answered and the window is not marked "Not Responding".
        // Animations request faster repaints themselves.
        ctx.request_repaint_after(std::time::Duration::from_millis(500));

        if ctx.input(|i| i.viewport().close_requested()) && self.any_unsaved() && !self.show_quit_dialog && !self.close_handled {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.show_quit_dialog = true;
        }
        if !ctx.input(|i| i.viewport().close_requested()) {
            self.close_handled = false;
        }
        if self.show_quit_dialog {
            let (area, mut offset) = self.dialog_area("quit_dialog");
            area.show(ctx, |ui| {
                    let size = Vec2::splat(260.0);

                    let t = ui.ctx().animate_bool(ui.make_persistent_id("quit_anim"), self.show_quit_dialog);
                    let size = size * (0.8 + 0.2 * t);

                    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
                    let action = window(
                        ui,
                        egui::Id::new(("quit_dialog", "dialog_drag")),
                        rect,
                        t,
                        &mut offset,
                        &[WindowButton::plain("Quit"), WindowButton::plain("Cancel")],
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
                            child.label(egui::RichText::new("Unsaved changes!").size(crate::constants::font(crate::constants::FontRole::Medium)).color(crate::constants::text()));
                            child.add_space(12.0);
                            child.label(egui::RichText::new("Quit anyway?").size(crate::constants::font(crate::constants::FontRole::Label)).color(crate::constants::text()));
                        },
                    );
                    match action {
                        Some(0) => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                        Some(1) => {
                            self.show_quit_dialog = false;
                            self.close_handled = true;
                        }
                        _ => {}
                    }
                });
            self.end_dialog_area("quit_dialog", offset);
        }
    }
}
