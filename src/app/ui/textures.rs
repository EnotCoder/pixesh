//! Lazily loaded icon and colour-picker textures.
//!
//! Keeping every texture in one cache removes the long list of
//! `Option<TextureHandle>` fields from `PixeshApp` and gives one place for
//! asset paths and texture options.

use std::collections::HashMap;

use eframe::egui;

/// Every embedded image that is drawn through the cached button templates.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) enum Icon {
    Logo,
    Brush,
    Eraser,
    Fill,
    Drop,
    Select,
    Move,
    Clear,
    MirrorH,
    MirrorV,
    RoundBrush,
    SquareBrush,
    TabClose,
    TabPlus,
    PlusLayer,
    MinusLayer,
    CloneLayer,
    SetAll,
}

impl Icon {
    /// Texture name (used as an egui id) and the embedded PNG bytes.
    fn asset(self) -> (&'static str, &'static [u8]) {
        match self {
            Icon::Logo => ("logo", include_bytes!("../../../img/logo.png")),
            Icon::Brush => ("brush_icon", include_bytes!("../../../tex/tools/brush.png")),
            Icon::Eraser => ("eraser_icon", include_bytes!("../../../tex/tools/eraser.png")),
            Icon::Fill => ("fill_icon", include_bytes!("../../../tex/tools/fill.png")),
            Icon::Drop => ("drop_icon", include_bytes!("../../../tex/tools/drop.png")),
            Icon::Select => ("select_icon", include_bytes!("../../../tex/tools/select.png")),
            Icon::Move => ("move_icon", include_bytes!("../../../tex/tools/move.png")),
            Icon::Clear => ("clear_icon", include_bytes!("../../../tex/tools/clear.png")),
            Icon::MirrorH => ("mirror_h", include_bytes!("../../../tex/transform/mirror_h.png")),
            Icon::MirrorV => ("mirror_v", include_bytes!("../../../tex/transform/mirror_v.png")),
            Icon::RoundBrush => (
                "round_brush_icon",
                include_bytes!("../../../tex/tools/round_brush.png"),
            ),
            Icon::SquareBrush => (
                "square_brush_icon",
                include_bytes!("../../../tex/tools/square_brush.png"),
            ),
            Icon::TabClose => ("tab_close", include_bytes!("../../../tex/tools/clear.png")),
            Icon::TabPlus => ("tab_plus", include_bytes!("../../../tex/layers/plus_layer.png")),
            Icon::PlusLayer => (
                "plus_layer",
                include_bytes!("../../../tex/layers/plus_layer.png"),
            ),
            Icon::MinusLayer => (
                "minus_layer",
                include_bytes!("../../../tex/layers/minus_layer.png"),
            ),
            Icon::CloneLayer => (
                "clone_layer",
                include_bytes!("../../../tex/layers/clone_layer.png"),
            ),
            Icon::SetAll => ("set_all", include_bytes!("../../../tex/layers/set_all.png")),
        }
    }
}

/// Texture handles that live for the whole session.
pub(crate) struct TextureCache {
    icons: HashMap<Icon, egui::TextureHandle>,
    /// Saturation/value field for the HSV picker.
    pub(crate) sv: Option<egui::TextureHandle>,
    /// Hue the SV field was generated for; `-1.0` means "not generated yet".
    pub(crate) sv_h: f32,
    /// Hue strip for the HSV picker.
    pub(crate) hue: Option<egui::TextureHandle>,
}

impl Default for TextureCache {
    fn default() -> Self {
        Self {
            icons: HashMap::new(),
            sv: None,
            sv_h: -1.0,
            hue: None,
        }
    }
}

impl TextureCache {
    /// Returns the icon texture, loading it on first use.
    pub(crate) fn icon(&mut self, ui: &egui::Ui, icon: Icon) -> &egui::TextureHandle {
        self.icons.entry(icon).or_insert_with(|| {
            let (name, bytes) = icon.asset();
            crate::ui::load_icon_texture(ui, name, bytes)
        })
    }
}
