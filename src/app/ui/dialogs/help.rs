//! Ctrl+Shift+H: an in-app reference of every configured keyboard shortcut.

use std::collections::HashMap;

use eframe::egui::{self, Pos2, Rect, Stroke, Vec2};
use crate::app::PixeshApp;
use crate::app::lua_config::{self, Action};

use super::fit::fitted_dialog;

const BODY_FONT: f32 = 20.0;
const ROW_FONT: f32 = 19.0;
const ROW_H: f32 = 28.0;
const DESCRIPTION_X: f32 = 230.0;

/// Section titles, keyed by the first action of each section in `ALL`.
const SECTIONS: &[(Action, &str)] = &[
    (Action::Undo, "Edit & layers"),
    (Action::Export, "Canvas & tabs"),
    (Action::ToolBrush, "Tools"),
    (Action::HsvValueUp, "Colour"),
    (Action::FramePrev, "Frames & animation"),
    (Action::Delete, "Selection & clipboard"),
    (Action::ReloadConfig, "Configuration"),
];

/// Input that is fixed in the widgets and cannot be rebound in `config.lua`.
const FIXED: &[(&str, &str)] = &[
    ("Mouse wheel", "Zoom the canvas"),
    ("Shift + wheel", "Change brush size"),
    ("Arrow keys", "Pan the canvas (Shift = 4x speed)"),
    ("Middle drag", "Pan the canvas"),
    ("Alt (hold)", "Temporary eyedropper"),
    ("Right click / drag", "Erase with the current brush"),
    ("Arrows in Panels", "Select a row; Enter toggles, Esc closes"),
    ("Enter / Esc", "Confirm / close a dialog (where supported)"),
];

fn description(action: Action) -> &'static str {
    match action {
        Action::Undo => "Undo the last edit",
        Action::Redo => "Redo the undone edit",
        Action::BrushUp => "Increase brush size",
        Action::BrushDown => "Decrease brush size",
        Action::AddLayer => "Add a layer above the active one",
        Action::RemoveLayer => "Remove the active layer",
        Action::Export => "Export PNG",
        Action::Resize => "Resize the canvas",
        Action::Panels => "Show / hide the Panels dialog",
        Action::Settings => "Show / hide Settings (Ctrl+H)",
        Action::Help => "Show / hide this shortcut reference",
        Action::Scale => "Scale the canvas",
        Action::Effects => "Toggle the effects panel",
        Action::NewTab => "New blank tab",
        Action::ColorInput => "Live RGB / hex colour entry",
        Action::OpenFile => "Open an image in a new tab",
        Action::NextTab => "Switch to the next tab",
        Action::ToolBrush => "Brush tool",
        Action::ToolEraser => "Eraser tool",
        Action::ToolFill => "Fill tool",
        Action::ToolSelect => "Select tool",
        Action::ToolMove => "Move tool",
        Action::ToolText => "Text tool",
        Action::ToggleGrid => "Toggle the pixel grid",
        Action::HsvValueUp => "Increase brightness",
        Action::HsvValueDown => "Decrease brightness",
        Action::HsvSatDown => "Decrease saturation",
        Action::HsvSatUp => "Increase saturation",
        Action::HsvHueDown => "Shift hue back",
        Action::HsvHueUp => "Shift hue forward",
        Action::AlphaDown => "Decrease opacity",
        Action::AlphaUp => "Increase opacity",
        Action::Palette1 => "Preset colour 1 (red)",
        Action::Palette2 => "Preset colour 2 (green)",
        Action::Palette3 => "Preset colour 3 (blue)",
        Action::Palette4 => "Preset colour 4 (yellow)",
        Action::Palette5 => "Preset colour 5 (cyan)",
        Action::Palette6 => "Preset colour 6 (magenta)",
        Action::Palette7 => "Preset colour 7 (white)",
        Action::Palette8 => "Preset colour 8 (gray)",
        Action::Palette9 => "Preset colour 9 (black)",
        Action::FramePrev => "Previous frame",
        Action::FrameNext => "Next frame",
        Action::TogglePlay => "Play / pause animation",
        Action::Delete => "Delete the selected pixels",
        Action::CommitOrCrop => "Commit paste, otherwise crop to selection",
        Action::Escape => "Cancel / close the active dialog",
        Action::Deselect => "Clear the selection",
        Action::CloseTab => "Close the active tab",
        Action::SelectAll => "Select the whole canvas",
        Action::Flatten => "Flatten layers",
        Action::Copy => "Copy selection (also while typing)",
        Action::CopyClipboard => "Copy selection",
        Action::Paste => "Paste as a floating selection",
        Action::PasteClipboard => "Paste as a floating selection",
        Action::Transform => "Toggle transform mode (needs a selection)",
        Action::ClearAll => "Clear all layers (with confirmation)",
        Action::ReloadConfig => "Reload config.lua",
    }
}

fn section(ui: &mut egui::Ui, title: &str) {
    ui.add_space(9.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), egui::Sense::hover());
    ui.painter().text(
        rect.left_center() + Vec2::new(4.0, 0.0),
        egui::Align2::LEFT_CENTER,
        title,
        egui::FontId::proportional(ROW_FONT),
        crate::constants::dim(),
    );
}

/// One shortcut per row: the combination on the left, its meaning on the right.
fn shortcut_row(ui: &mut egui::Ui, keys: &str, text: &str) {
    let (rect, _) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), ROW_H),
        egui::Sense::hover(),
    );
    let p = ui.painter();
    p.text(
        rect.left_center() + Vec2::new(4.0, 0.0),
        egui::Align2::LEFT_CENTER,
        keys,
        egui::FontId::proportional(ROW_FONT),
        crate::constants::accent(),
    );
    p.text(
        rect.left_center() + Vec2::new(DESCRIPTION_X, 0.0),
        egui::Align2::LEFT_CENTER,
        text,
        egui::FontId::proportional(ROW_FONT),
        crate::constants::text(),
    );
}

impl PixeshApp {
    pub(crate) fn ui_help_dialog(&mut self, ctx: &egui::Context) {
        if !self.show_help { return; }

        // Read the live config so rebinds and user overrides are shown as-is.
        let mut combos: HashMap<Action, Vec<String>> = HashMap::new();
        for (action, combo) in lua_config::bindings() {
            combos.entry(action).or_default().push(combo.label());
        }

        egui::Area::new("help_dialog".into())
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                let designed = Vec2::new(760.0, 620.0);
                fitted_dialog(ui, "help_scroll", designed, |ui, rect| {
                    let inner = rect.shrink2(Vec2::splat(10.0));
                    let mut child = ui.new_child(
                        egui::UiBuilder::new()
                            .layout(egui::Layout::top_down(egui::Align::LEFT))
                            .max_rect(inner),
                    );
                    child.style_mut().text_styles.insert(
                        egui::TextStyle::Body,
                        egui::FontId::proportional(BODY_FONT),
                    );

                    child.add_space(6.0);
                    child.label(
                        egui::RichText::new("Keyboard shortcuts")
                            .size(32.0)
                            .color(crate::constants::text()),
                    );
                    child.label(
                        egui::RichText::new("From config.lua · Enter / Esc to close")
                            .size(17.0)
                            .color(crate::constants::dim()),
                    );
                    child.add_space(10.0);
                    child.separator();

                    let scroll_h = (child.available_height() - 56.0).max(60.0);
                    egui::ScrollArea::vertical()
                        .id_salt("help_shortcuts")
                        .max_height(scroll_h)
                        .auto_shrink([false, false])
                        .show(&mut child, |ui| {
                            for &action in lua_config::ALL {
                                if let Some((_, title)) = SECTIONS.iter().find(|(a, _)| *a == action) {
                                    section(ui, title);
                                }
                                if let Some(labels) = combos.get(&action) {
                                    for (i, keys) in labels.iter().enumerate() {
                                        shortcut_row(ui, keys, if i == 0 { description(action) } else { "" });
                                    }
                                }
                            }

                            section(ui, "Mouse & dialogs (fixed)");
                            for (keys, text) in FIXED {
                                shortcut_row(ui, keys, text);
                            }
                            ui.add_space(6.0);
                        });

                    // Close with Enter/Esc, like the Settings and Panels dialogs.
                    let close = ctx.input_mut(|i| {
                        i.consume_key(egui::Modifiers::NONE, egui::Key::Enter)
                            || i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)
                    });
                    if close { self.show_help = false; }

                    let btn_rect = Rect::from_min_size(
                        Pos2::new(rect.min.x + 10.0, rect.max.y - 50.0),
                        Vec2::new(rect.width() - 20.0, 36.0),
                    );
                    let btn = ui.interact(btn_rect, egui::Id::new("btn_help_ok"), egui::Sense::click());
                    let bg = if btn.clicked() { crate::constants::accent() }
                        else if btn.hovered() { crate::constants::hover() }
                        else { crate::constants::panel() };
                    let p = child.painter();
                    p.rect_filled(btn_rect, 0.0, bg);
                    p.rect_stroke(
                        btn_rect,
                        0.0,
                        Stroke::new(4.0_f32, crate::constants::border()),
                        egui::StrokeKind::Outside,
                    );
                    p.text(
                        btn_rect.center(),
                        egui::Align2::CENTER_CENTER,
                        "OK",
                        egui::FontId::proportional(BODY_FONT),
                        crate::constants::text(),
                    );
                    if btn.clicked() { self.show_help = false; }
                });
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::RawInput;

    /// The dialog paints its rows directly, so rendering one frame catches
    /// layout/painter mistakes that the input tests cannot see.
    #[test]
    fn help_dialog_renders_a_frame() {
        let mut app = PixeshApp::new();
        app.show_help = true;
        let ctx = egui::Context::default();
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, 800.0))),
            ..Default::default()
        };
        let _ = ctx.run(input.clone(), |_| {});
        let _ = ctx.run(input, |ctx| app.ui_help_dialog(ctx));
        assert!(app.show_help);
    }
}
