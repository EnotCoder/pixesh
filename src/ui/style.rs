//! Global egui style derived from the Lua-configured theme.

use eframe::egui;

/// Apply the dark pixel-art style. Called at startup and after a Lua reload so
/// egui's own widgets follow the same theme as the custom-painted ones.
pub(crate) fn apply_style(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.visuals = egui::Visuals {
        dark_mode: true,
        override_text_color: Some(crate::constants::text()),
        window_fill: crate::constants::panel(),
        panel_fill: crate::constants::panel(),
        faint_bg_color: crate::constants::panel_light(),
        extreme_bg_color: crate::constants::bg(),
        ..Default::default()
    };
    style.spacing.item_spacing = egui::Vec2::new(10.0, 6.0);
    style.spacing.button_padding = egui::Vec2::new(10.0, 6.0);
    // Pixel-art style: zero corner radius everywhere
    style.visuals.widgets.noninteractive.corner_radius = egui::CornerRadius::ZERO;
    style.visuals.widgets.inactive.corner_radius = egui::CornerRadius::ZERO;
    style.visuals.widgets.hovered.corner_radius = egui::CornerRadius::ZERO;
    style.visuals.widgets.active.corner_radius = egui::CornerRadius::ZERO;
    style.visuals.widgets.open.corner_radius = egui::CornerRadius::ZERO;
    style.visuals.window_corner_radius = egui::CornerRadius::ZERO;
    style.visuals.menu_corner_radius = egui::CornerRadius::ZERO;
    style.visuals.handle_shape = egui::style::HandleShape::Rect { aspect_ratio: 1.0 };
    style.text_styles.insert(
        egui::TextStyle::Body,
        egui::FontId::proportional(crate::constants::font_sz()),
    );
    ctx.set_style(style);
}
