use eframe::egui;
use crate::app::PixeshApp;

mod fit;

mod clear;
mod color;
mod resize;
mod effects;
mod export;
mod file_picker;
mod help;
mod panels;
mod settings;
mod scale;
mod text;
mod welcome;

impl PixeshApp {
    /// Build a foreground, centre-anchored dialog Area at its saved drag
    /// offset. The returned offset must be passed back to `end_dialog_area`
    /// after `show` so dragging survives from frame to frame.
    pub(crate) fn dialog_area(&self, id: &'static str) -> (egui::Area, egui::Vec2) {
        let offset = self.dialog_offset(id);
        let area = egui::Area::new(id.into())
            .anchor(egui::Align2::CENTER_CENTER, offset)
            .order(egui::Order::Foreground);
        (area, offset)
    }

    pub(crate) fn end_dialog_area(&mut self, id: &'static str, offset: egui::Vec2) {
        self.set_dialog_offset(id, offset);
    }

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
        self.ui_file_picker_dialog(ctx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Event, Modifiers, PointerButton, Pos2, RawInput, Vec2};

    fn input(screen: egui::Rect, events: Vec<Event>) -> RawInput {
        RawInput {
            screen_rect: Some(screen),
            events,
            ..Default::default()
        }
    }

    /// A dialog is centred until its top strip is dragged; the drag delta is
    /// then kept as the Area offset for later frames.
    #[test]
    fn dragging_top_strip_moves_dialog() {
        let mut app = PixeshApp::new();
        app.show_settings = true;
        let ctx = egui::Context::default();
        let screen = egui::Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, 800.0));
        // The first frame establishes the Area's size and the next one centres
        // it, so ask egui where the frame actually landed before aiming at its
        // top strip.
        for _ in 0..2 {
            let _ = ctx.run(input(screen, Vec::new()), |ctx| app.ui_settings_dialog(ctx));
        }
        let frame = ctx
            .memory(|m| m.area_rect(egui::Id::new("settings_dialog")))
            .expect("settings Area should be visible after one frame");
        let start = Pos2::new(frame.center().x, frame.min.y + 15.0);
        let press = Event::PointerButton {
            pos: start,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        };

        let _ = ctx.run(input(screen, vec![Event::PointerMoved(start)]), |ctx| {
            app.ui_settings_dialog(ctx)
        });
        let _ = ctx.run(input(screen, vec![press]), |ctx| app.ui_settings_dialog(ctx));
        let _ = ctx.run(
            input(screen, vec![Event::PointerMoved(Pos2::new(520.0, 205.0))]),
            |ctx| app.ui_settings_dialog(ctx),
        );

        assert_eq!(app.dialog_offset("settings_dialog"), Vec2::new(20.0, 10.0));

        // A second long drag is clamped so the frame stays on screen.
        let release = Event::PointerButton {
            pos: Pos2::new(520.0, 205.0),
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        };
        let _ = ctx.run(input(screen, vec![release]), |ctx| app.ui_settings_dialog(ctx));
        let frame = ctx
            .memory(|m| m.area_rect(egui::Id::new("settings_dialog")))
            .expect("settings Area should still be visible");
        let start = Pos2::new(frame.center().x, frame.min.y + 15.0);
        let press = Event::PointerButton {
            pos: start,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        };
        let _ = ctx.run(input(screen, vec![Event::PointerMoved(start)]), |ctx| {
            app.ui_settings_dialog(ctx)
        });
        let _ = ctx.run(input(screen, vec![press]), |ctx| app.ui_settings_dialog(ctx));
        let _ = ctx.run(
            input(screen, vec![Event::PointerMoved(Pos2::new(900.0, 700.0))]),
            |ctx| app.ui_settings_dialog(ctx),
        );

        // (screen - frame) / 2 - 8px margin for a 300x440 frame.
        assert_eq!(app.dialog_offset("settings_dialog"), Vec2::new(342.0, 172.0));
    }
}
