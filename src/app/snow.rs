//! Falling-snow overlay for the canvas area.
//!
//! The flakes are white pixel-art squares with a frost pattern, embedded in
//! the binary like the toolbar icons. Their positions are normalized, so the
//! snowfall keeps the same density when the window is resized. Besides the
//! snow, the overlay decorates the canvas edges with a festive tree, a pile of
//! gifts and an animated garland strung along the top.

use eframe::egui::{self, Color32, Pos2, Rect, TextureHandle, Vec2};

use crate::ui::load_icon_texture;

const FLAKE_TEXTURE: &[u8] = include_bytes!("../../tex/snow/snowflake.png");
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

/// One particle. `x` and `y` are fractions of the canvas area: `y < 0` means
/// the flake is still above the top edge.
#[derive(Clone, Copy)]
struct Flake {
    x: f32,
    y: f32,
    /// Screen heights per second.
    speed: f32,
    /// Horizontal sway amplitude in pixels.
    sway: f32,
    sway_speed: f32,
    phase: f32,
    size: f32,
    alpha: u8,
}

pub(crate) struct Snowfall {
    flakes: Vec<Flake>,
    tex: Option<TextureHandle>,
    tree_tex: Option<TextureHandle>,
    gift_tex: Option<TextureHandle>,
    garland_tex: [Option<TextureHandle>; 4],
    rng: u32,
}

impl Default for Snowfall {
    fn default() -> Self {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u32)
            .unwrap_or(0x9e37_79b9);
        Self {
            flakes: Vec::new(),
            tex: None,
            tree_tex: None,
            gift_tex: None,
            garland_tex: std::array::from_fn(|_| None),
            rng: seed.max(1),
        }
    }
}

impl Snowfall {
    /// Advances and paints the snowfall. When disabled, the particles are
    /// dropped so re-enabling starts from a fresh, evenly filled screen.
    pub(crate) fn paint(&mut self, ui: &egui::Ui, area: Rect, enabled: bool) {
        if !enabled {
            self.flakes.clear();
            return;
        }
        if area.width() <= 0.0 || area.height() <= 0.0 {
            return;
        }

        // The overlay is animated independently of mouse movement.
        ui.ctx().request_repaint();

        let target = ((area.width() * area.height()) / 9000.0) as usize;
        let target = target.clamp(35, 220);
        while self.flakes.len() < target {
            let flake = self.new_flake(true);
            self.flakes.push(flake);
        }
        self.flakes.truncate(target);

        let dt = ui.input(|i| i.unstable_dt).clamp(0.0, 0.1);
        for flake in &mut self.flakes {
            flake.y += flake.speed * dt;
        }
        for i in 0..self.flakes.len() {
            if self.flakes[i].y > 1.08 {
                self.flakes[i] = self.new_flake(false);
            }
        }

        let time = ui.input(|i| i.time) as f32;
        let tex_id = self
            .tex
            .get_or_insert_with(|| load_icon_texture(ui, "snowflake", FLAKE_TEXTURE))
            .id();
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

        for flake in &self.flakes {
            let x = area.left() + flake.x * area.width()
                + (time * flake.sway_speed + flake.phase).sin() * flake.sway;
            let y = area.top() + flake.y * area.height();
            let rect = Rect::from_center_size(Pos2::new(x, y), Vec2::splat(flake.size));
            if rect.intersects(area) {
                painter.image(
                    tex_id,
                    rect,
                    uv,
                    Color32::from_white_alpha(flake.alpha),
                );
            }
        }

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

        // Festive tree in the lower-left corner while the snowfall is on.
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

    fn new_flake(&mut self, anywhere: bool) -> Flake {
        Flake {
            x: self.rand(),
            // New flakes enter from above the canvas instead of popping into view.
            y: if anywhere { self.rand() } else { -0.12 * self.rand() - 0.02 },
            speed: self.range(0.035, 0.09),
            sway: self.range(2.0, 12.0),
            sway_speed: self.range(0.3, 1.2),
            phase: self.range(0.0, std::f32::consts::TAU),
            size: self.range(7.0, 18.0),
            alpha: self.range(150.0, 245.0) as u8,
        }
    }

    fn rand(&mut self) -> f32 {
        // xorshift32 — enough for snow and keeps the crate dependency-free.
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        (x >> 8) as f32 / 16_777_216.0
    }

    fn range(&mut self, min: f32, max: f32) -> f32 {
        min + (max - min) * self.rand()
    }
}
