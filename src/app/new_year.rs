//! Festive New Year decorations for the canvas area: a tree, gifts and a
//! twinkling garland. Independent of the falling-snow overlay, so either can
//! be toggled on its own.

use eframe::egui::{self, Color32, Pos2, Rect, TextureHandle, Vec2};

use crate::ui::load_icon_texture;

const TREE_TEXTURE: &[u8] = include_bytes!("../../tex/snow/new_year_tree.png");
const GIFT_TEXTURE: &[u8] = include_bytes!("../../tex/snow/gifts.png");
/// Twinkling garland, cycled frame by frame.
const GARLAND_TEXTURES: [&[u8]; 4] = [
    include_bytes!("../../tex/snow/garland/garland_1.png"),
    include_bytes!("../../tex/snow/garland/garland_2.png"),
    include_bytes!("../../tex/snow/garland/garland_3.png"),
    include_bytes!("../../tex/snow/garland/garland_4.png"),
];
/// Size of the festive tree in the lower-left corner, in screen pixels.
const TREE_SIZE: f32 = 64.0;
/// Size of the gift pile in the lower-right corner, in screen pixels.
const GIFT_SIZE: f32 = 64.0;
/// Gap between the decorations and the canvas-area edges.
const DECOR_PAD: f32 = 12.0;
/// Side of one garland tile, in screen pixels.
const GARLAND_TILE: f32 = 72.0;
/// The garland art occupies the lower rows of the texture; the strip is
/// shifted up by this fraction of a tile so the wire sits at the top edge.
const GARLAND_TOP_SHIFT: f32 = 6.0 / 16.0;
/// Frames per second of the garland twinkle.
const GARLAND_FPS: f32 = 2.5;

pub(crate) struct NewYear {
    tree_tex: Option<TextureHandle>,
    gift_tex: Option<TextureHandle>,
    garland_tex: [Option<TextureHandle>; 4],
}

impl Default for NewYear {
    fn default() -> Self {
        Self {
            tree_tex: None,
            gift_tex: None,
            garland_tex: std::array::from_fn(|_| None),
        }
    }
}

impl NewYear {
    /// Paints the decorations. Disabling them just skips drawing; the textures
    /// stay cached for the next toggle.
    pub(crate) fn paint(&mut self, ui: &egui::Ui, area: Rect, enabled: bool) {
        if !enabled {
            return;
        }
        if area.width() <= 0.0 || area.height() <= 0.0 || !ui.is_rect_visible(area) {
            return;
        }

        let focused = ui.input(|i| i.viewport().focused.unwrap_or(false));
        // Animate only while focused to avoid unfocused periodic wakeups.
        if focused {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(400));
        }

        let time = ui.input(|i| i.time) as f32;
        let tree_tex_id = self
            .tree_tex
            .get_or_insert_with(|| load_icon_texture(ui, "new_year_tree", TREE_TEXTURE))
            .id();
        let gift_tex_id = self
            .gift_tex
            .get_or_insert_with(|| load_icon_texture(ui, "gifts", GIFT_TEXTURE))
            .id();
        let painter = ui.painter().with_clip_rect(area);
        let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));

        // Twinkling garland strung across the top edge, one tile at a time.
        let frame = ((time * GARLAND_FPS) as usize) % GARLAND_TEXTURES.len();
        let garland_tex_id = self.garland_tex[frame]
            .get_or_insert_with(|| {
                load_icon_texture(
                    ui,
                    &format!("garland_{}", frame + 1),
                    GARLAND_TEXTURES[frame],
                )
            })
            .id();
        let strip_top = area.top() - GARLAND_TILE * GARLAND_TOP_SHIFT;
        let mut x = area.left();
        while x < area.right() {
            let rect = Rect::from_min_size(Pos2::new(x, strip_top), Vec2::splat(GARLAND_TILE));
            painter.image(garland_tex_id, rect, uv, Color32::WHITE);
            x += GARLAND_TILE;
        }

        // Festive tree in the lower-left corner.
        let tree_rect = Rect::from_min_size(
            Pos2::new(area.left() + DECOR_PAD, area.bottom() - TREE_SIZE - DECOR_PAD),
            Vec2::splat(TREE_SIZE),
        );
        painter.image(tree_tex_id, tree_rect, uv, Color32::WHITE);

        // Gift pile in the lower-right corner.
        let gift_rect = Rect::from_min_size(
            Pos2::new(
                area.right() - GIFT_SIZE - DECOR_PAD,
                area.bottom() - GIFT_SIZE - DECOR_PAD,
            ),
            Vec2::splat(GIFT_SIZE),
        );
        painter.image(gift_tex_id, gift_rect, uv, Color32::WHITE);
    }
}
