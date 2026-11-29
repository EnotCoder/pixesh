//! Effects panel: Pixelorama effects list + parameters + live preview.

use eframe::egui::{self, Color32, ColorImage, Pos2, Rect, Sense, Stroke, Vec2};

use crate::app::effects::{self, EffectParams, PT};
use crate::app::{Document, PixeshApp};
use crate::color::lerp_color;
use crate::constants::*;
use crate::ui::{check_row, CheckLabelSide};

use super::fit::fitted_dialog;

/// Maximum preview image dimension in canvas pixels.
const PREVIEW_MAX: usize = 64;

impl PixeshApp {
    pub(crate) fn ui_effects_panel(&mut self, ctx: &egui::Context) {
        if !self.show_effects {
            return;
        }
        let tab = self.active_tab;
        let esc = ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
        if esc {
            self.show_effects = false;
            self.tool = Tool::Brush;
        }

        let size = Vec2::new(520.0, 620.0);
        let font = 1.0;
        let sz = 21.0 * font;

        let (area, mut offset) = self.dialog_area("effects_panel");
        area.show(ctx, |ui| {
                fitted_dialog(ui, "effects_scroll", size, &mut offset, |ui, rect| {
                let pad = 10.0;
                let body = rect.shrink2(Vec2::splat(pad));
                let mut ui2 = ui.new_child(
                    egui::UiBuilder::new()
                        .layout(egui::Layout::top_down(egui::Align::Min))
                        .max_rect(body),
                );
                ui2.spacing_mut().item_spacing = Vec2::new(4.0, 5.0);

                // ── Title ──
                ui2.horizontal(|ui| {
                    ui.label(egui::RichText::new("Effects").size(28.0 * font).color(crate::constants::text()));
                    ui.label(
                        egui::RichText::new("ported from Pixelorama")
                            .size(15.0 * font)
                            .color(crate::constants::dim()),
                    );
                });
                ui2.add_space(2.0);

                // ── Categories ──
                // Active category is evaluated inside the closure so immediate clicks
                // update the category and render the corresponding list in the same frame
                ui2.horizontal_wrapped(|ui| {
                    let active = self.effect.def().cat;
                    for cat in effects::CATS {
                        if seg_btn(ui, cat.name(), cat == active, font) {
                            let first = effects::EFFECTS
                                .iter()
                                .find(|d| d.cat == cat)
                                .map(|d| d.kind)
                                .unwrap();
                            self.effect = EffectParams::new(first);
                        }
                    }
                });
                ui2.add_space(2.0);

                // ── Effects list + parameters ──
                // Both sections share one scroll area to prevent nested scroll wheel capture
                let cur_cat = self.effect.def().cat;
                let names: Vec<(effects::EffectKind, &'static str)> = effects::EFFECTS
                    .iter()
                    .filter(|d| d.cat == cur_cat)
                    .map(|d| (d.kind, d.name))
                    .collect();
                let cur_kind = self.effect.kind;
                let scroll_h = 300.0;

                egui::ScrollArea::vertical()
                    .max_height(scroll_h)
                    .auto_shrink([true, false])
                    .show(&mut ui2, |ui| {
                        // Current category effect list
                        ui.horizontal_wrapped(|ui| {
                            for (kind, name) in names {
                                if seg_btn(ui, name, kind == cur_kind, font) {
                                    self.effect = EffectParams::new(kind);
                                }
                            }
                        });

                        ui.add_space(4.0);
                        line(ui, rect.width() - pad * 2.0);
                        ui.add_space(4.0);

                        // Reload parameter definitions: clicked effect might have changed this frame
                        let param_defs = self.effect.def().params;
                        if param_defs.is_empty() {
                            ui.label(egui::RichText::new("no parameters").size(sz).color(crate::constants::dim()));
                        }
                        for pd in param_defs {
                            self.param_row(ui, pd, font);
                        }
                    });

                ui2.add_space(4.0);
                line(&mut ui2, rect.width() - pad * 2.0);

                // ── Preview + application scope ──
                const BUTTONS_H: f32 = 52.0;
                const PREVIEW_SCALE: f32 = 1.0 / 1.3;
                const PREVIEW_DX: f32 = 4.0;
                const PREVIEW_DY: f32 = 8.0;
                let spare = ui2.available_height() - BUTTONS_H - 8.0;
                let prev_sz = ((spare - PREVIEW_DY) * font * PREVIEW_SCALE).clamp(0.0, 240.0);
                ui2.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(prev_sz), Sense::hover());
                    let r = r.translate(Vec2::new(PREVIEW_DX, PREVIEW_DY));
                    // Checkerboard background
                    let cell = 8.0;
                    let p = ui.painter();
                    let cols = (r.width() / cell).ceil() as i32;
                    let rows = (r.height() / cell).ceil() as i32;
                    for cy in 0..rows {
                        for cx in 0..cols {
                            let c = if (cx + cy) % 2 == 0 { Color32::from_gray(200) } else { Color32::from_gray(180) };
                            p.rect_filled(
                                Rect::from_min_size(
                                    r.min + Vec2::new(cx as f32 * cell, cy as f32 * cell),
                                    Vec2::splat(cell),
                                ),
                                0.0,
                                c,
                            );
                        }
                    }
                    if let Some(tex) = &self.effect_prev_tex {
                        p.image(
                            tex.id(),
                            r,
                            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    }
                    p.rect_stroke(r, 0.0, Stroke::new(4.0_f32, crate::constants::border()), egui::StrokeKind::Outside);

                    ui.vertical(|ui| {
                        let info = format!(
                            "{} x {}   L{}  F{}",
                            self.docs[tab].width,
                            self.docs[tab].height,
                            self.docs[tab].active_layer,
                            self.docs[tab].active_frame,
                        );
                        ui.horizontal(|ui| {
                            ui.add_space(24.0);
                            ui.label(egui::RichText::new(info).size(17.0 * font).color(crate::constants::dim()));
                        });
                        if self.docs[tab].sel.is_some() {
                            ui.horizontal(|ui| {
                                ui.add_space(24.0);
                                ui.label(
                                    egui::RichText::new("selection only")
                                        .size(17.0 * font)
                                        .color(crate::constants::accent()),
                                );
                            });
                        }
                        ui.add_space(4.0);
                        // add_space in top_down adds height, so horizontal offset uses horizontal layout
                        ui.horizontal(|ui| {
                            ui.add_space(24.0);
                            let (row, _) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width().min(170.0), 19.0 * font + 12.0),
                                Sense::hover(),
                            );
                            if check_row(
                                ui,
                                egui::Id::new("eff_all_layers"),
                                row,
                                "All layers",
                                self.effect_all_layers,
                                font,
                                CheckLabelSide::Right,
                            ) {
                                self.effect_all_layers = !self.effect_all_layers;
                            }
                        });

                        ui.horizontal(|ui| {
                            ui.add_space(24.0);
                            let (row, _) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width().min(170.0), 19.0 * font + 12.0),
                                Sense::hover(),
                            );
                            if check_row(
                                ui,
                                egui::Id::new("eff_all_frames"),
                                row,
                                "All frames",
                                self.effect_all_frames,
                                font,
                                CheckLabelSide::Right,
                            ) {
                                self.effect_all_frames = !self.effect_all_frames;
                            }
                        });
                    });
                });

                // ── Action buttons ──
                // Pin buttons to the bottom
                let btn_font = 22.0 * font;
                let btn_h = btn_font + 16.0;
                const BTN_MARGIN: f32 = 8.0;
                ui2.add_space((ui2.available_height() - btn_h - BTN_MARGIN).max(0.0));
                let bw = (rect.width() - pad * 2.0 - 8.0) / 3.0;
                ui2.horizontal(|ui| {
                    // Set font size locally to keep button text clean
                    ui.style_mut().text_styles.insert(
                        egui::TextStyle::Button,
                        egui::FontId::proportional(btn_font),
                    );
                    if crate::ui::btn_min_w(ui, "Reset", bw) {
                        self.effect = EffectParams::new(self.effect.kind);
                    }
                    if crate::ui::btn_min_w(ui, "Apply", bw) {
                        self.apply_effect_to(tab);
                    }
                    if crate::ui::btn_min_w(ui, "Close", bw) {
                        self.show_effects = false;
                        self.tool = Tool::Brush;
                    }
                });
                });
        });
        self.end_dialog_area("effects_panel", offset);

        // Compute preview after rendering when parameters are up-to-date
        self.update_effect_preview(ctx, tab);
    }

    /// Parameter control row: slider / checkbox / segments / color.
    fn param_row(&mut self, ui: &mut egui::Ui, pd: &effects::ParamDef, font: f32) {
        // If parameter does not exist for the current effect, skip
        if !self.effect.has(pd.name) { return; }
        let sz = 21.0 * font;
        let h = 28.0 * font;
        let label_w = 120.0 * font;
        let slider_w = 165.0 * font;
        match pd.ty {
            PT::B => {
                let v = self.effect.flag(pd.name);
                let (row, _) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width().min(170.0), 19.0 * font + 12.0),
                    Sense::hover(),
                );
                if check_row(
                    ui,
                    egui::Id::new((pd.name, "checkbox")),
                    row,
                    pd.name,
                    v,
                    font,
                    CheckLabelSide::Right,
                ) {
                    self.effect.set_flag(pd.name, !v);
                }
            }
            PT::C => {
                // Row 1: label + color swatch
                ui.horizontal(|ui| {
                    ui.add_sized(
                        Vec2::new(label_w, h),
                        egui::Label::new(egui::RichText::new(pd.name).size(sz).color(crate::constants::text())),
                    );
                    let cur = self.effect.color(pd.name);
                    // Click swatch to adopt current app brush color
                    let (sw, resp) = ui.allocate_exact_size(Vec2::new(56.0, h), Sense::click());
                    let t_hov = ui.ctx().animate_bool(resp.id.with("hov"), resp.hovered());
                    let p = ui.painter();
                    if !resp.is_pointer_button_down_on() {
                        p.rect_filled(sw.translate(Vec2::new(0.0, 2.0)), 0.0, crate::constants::border());
                    }
                    p.rect_filled(sw, 0.0, cur);
                    p.rect_stroke(
                        sw,
                        0.0,
                        Stroke::new(2.0_f32, lerp_color(crate::constants::border(), Color32::WHITE, t_hov)),
                        egui::StrokeKind::Outside,
                    );
                    if resp.clicked() {
                        self.effect.set_color(pd.name, self.color);
                    }
                    resp.on_hover_text("Use the current brush color");
                });
                // Row 2: channel values
                ui.horizontal(|ui| {
                    ui.add_space(label_w);
                    let cur = self.effect.color(pd.name);
                    let mut rgba_now = [cur.r(), cur.g(), cur.b(), cur.a()];
                    for (i, ch) in ["R", "G", "B", "A"].iter().enumerate() {
                        ui.add_sized(
                            Vec2::new(20.0, h),
                            egui::Label::new(egui::RichText::new(*ch).size(sz).color(crate::constants::dim())),
                        );
                        let mut v = rgba_now[i] as f32;
                        if ui
                            .add_sized(
                                Vec2::new(slider_w * 0.42, h),
                                egui::DragValue::new(&mut v).range(0..=255).speed(1.0),
                            )
                            .changed()
                        {
                            rgba_now[i] = v.round().clamp(0.0, 255.0) as u8;
                            self.effect
                                .set_color(pd.name, Color32::from_rgba_unmultiplied(
                                    rgba_now[0], rgba_now[1], rgba_now[2], rgba_now[3],
                                ));
                        }
                    }
                });
            }
            PT::E(labels) => {
                ui.horizontal(|ui| {
                    ui.add_sized(
                        Vec2::new(label_w, h),
                        egui::Label::new(egui::RichText::new(pd.name).size(sz).color(crate::constants::text())),
                    );
                    let cur = self.effect.choice(pd.name).min(labels.len().saturating_sub(1));
                    ui.horizontal_wrapped(|ui| {
                        for (i, lab) in labels.iter().enumerate() {
                            if seg_btn(ui, lab, i == cur, font) {
                                self.effect.set_choice(pd.name, i);
                            }
                        }
                    });
                });
            }
            PT::I(lo, hi) => {
                ui.horizontal(|ui| {
                    ui.add_sized(
                        Vec2::new(label_w, h),
                        egui::Label::new(egui::RichText::new(pd.name).size(sz).color(crate::constants::text())),
                    );
                    let mut v = *self.effect.num_mut(pd.name) as f32;
                    let resp = ui.add_sized(
                        Vec2::new(slider_w, h),
                        egui::Slider::new(&mut v, lo as f32..=hi as f32)
                            .show_value(false)
                            .step_by(1.0),
                    );
                    if resp.changed() {
                        *self.effect.num_mut(pd.name) = v.round() as f64;
                    }
                    ui.add_sized(
                        Vec2::new(58.0 * font, h),
                        egui::Label::new(
                            egui::RichText::new(format!("{}", v.round() as i32))
                                .size(sz)
                                .color(crate::constants::accent()),
                        ),
                    );
                });
            }
            PT::F(lo, hi) => {
                let mut v = *self.effect.num_mut(pd.name) as f32;
                ui.horizontal(|ui| {
                    ui.add_sized(
                        Vec2::new(label_w, h),
                        egui::Label::new(egui::RichText::new(pd.name).size(sz).color(crate::constants::text())),
                    );
                    let decimals = if (hi - lo) > 20.0 { 0 } else { 2 };
                    let resp = ui.add_sized(
                        Vec2::new(slider_w, h),
                        egui::Slider::new(&mut v, lo..=hi)
                            .show_value(false)
                            .step_by(0.01),
                    );
                    if resp.changed() {
                        *self.effect.num_mut(pd.name) = ((v * 100.0).round() / 100.0) as f64;
                    }
                    let txt = if decimals == 0 {
                        format!("{}", v.round() as i32)
                    } else {
                        format!("{:.2}", v)
                    };
                    ui.add_sized(
                        Vec2::new(58.0 * font, h),
                        egui::Label::new(egui::RichText::new(txt).size(sz).color(crate::constants::accent())),
                    );
                });
            }
        }
    }

    /// Recomputes the preview image: grabs the active layer, downsizes if needed,
    /// applies effect, and uploads result into texture.
    fn update_effect_preview(&mut self, ctx: &egui::Context, tab: usize) {
        let (w, h) = (self.docs[tab].width, self.docs[tab].height);
        if w == 0 || h == 0 {
            return;
        }
        let sig = format!(
            "{}|{}x{}|l{}f{}",
            self.effect.signature(),
            w,
            h,
            self.docs[tab].active_layer,
            self.docs[tab].active_frame,
        );
        // Small layers that fit completely into the preview are recomputed every frame cheaply.
        // Larger layers recompute on parameter changes or at least once every 0.4s.
        let now = ctx.input(|i| i.time);
        let cheap = w * h <= PREVIEW_MAX * PREVIEW_MAX;
        let stale = sig != self.effect_prev_sig || now - self.effect_prev_time > 0.4;
        if !cheap && !stale {
            return;
        }
        self.effect_prev_sig = sig;
        self.effect_prev_time = now;

        let sel = self.docs[tab].sel;
        let (px, pw, ph) = preview_source(&self.docs[tab], PREVIEW_MAX);
        if pw == 0 || ph == 0 {
            return;
        }
        let mut buf = px;
        effects::apply(&mut buf, pw, ph, &self.effect, sel);

        if self.effect_prev_size != (pw, ph) {
            self.effect_prev_tex = None;
            self.effect_prev_size = (pw, ph);
        }
        self.effect_prev_px = buf;
        let ci = ColorImage::from_rgba_unmultiplied(
            [pw, ph],
            &rgba_bytes(&self.effect_prev_px),
        );
        self.effect_prev_tex =
            Some(ctx.load_texture("effect_prev", ci, egui::TextureOptions::NEAREST));
    }
}

/// Downscales layer pixels using nearest-neighbour to `max_dim` along longest side.
fn preview_source(doc: &Document, max_dim: usize) -> (Vec<Color32>, usize, usize) {
    let (w, h) = (doc.width, doc.height);
    let Some(cel) = doc.layers.get(doc.active_layer).and_then(|l| l.cels.get(doc.active_frame))
    else {
        return (Vec::new(), 0, 0);
    };
    let step = w.max(h).div_ceil(max_dim).max(1);
    let pw = (w / step).max(1);
    let ph = (h / step).max(1);
    let mut out = Vec::with_capacity(pw * ph);
    for y in 0..ph {
        for x in 0..pw {
            let i = (y * step * w + x * step).min(cel.len().saturating_sub(1));
            out.push(cel[i]);
        }
    }
    (out, pw, ph)
}

fn rgba_bytes(px: &[Color32]) -> Vec<u8> {
    let mut raw = Vec::with_capacity(px.len() * 4);
    for c in px {
        let s = c.to_srgba_unmultiplied();
        raw.extend_from_slice(&s);
    }
    raw
}

// ── Small panel styling widgets ────────

fn line(ui: &mut egui::Ui, w: f32) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(w, 2.0), Sense::hover());
    ui.painter().hline(r.x_range(), r.center().y, Stroke::new(2.0_f32, crate::constants::border()));
}

/// Compact toggle segment button (category / effect / variant).
fn seg_btn(ui: &mut egui::Ui, label: &str, active: bool, font: f32) -> bool {
    let sz = 20.0 * font;
    let w = label.len() as f32 * crate::constants::char_w() * (sz / crate::constants::font_sz()) + 20.0;
    let h = 30.0 * font;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    let t_hover = ui.ctx().animate_bool(resp.id.with("hov"), resp.hovered());
    let t_act = ui.ctx().animate_bool(resp.id.with("act"), active);
    let mut bg = crate::constants::panel_light();
    bg = lerp_color(bg, crate::constants::hover(), t_hover);
    bg = lerp_color(bg, crate::constants::accent(), t_act);
    let p = ui.painter();
    if !resp.is_pointer_button_down_on() {
        p.rect_filled(rect.translate(Vec2::new(0.0, 2.0)), 0.0, crate::constants::border());
    }
    p.rect_filled(rect, 0.0, bg);
    p.rect_stroke(rect, 0.0, Stroke::new(2.0_f32, crate::constants::border()), egui::StrokeKind::Inside);
    p.text(rect.center(), egui::Align2::CENTER_CENTER, label, egui::FontId::proportional(sz), crate::constants::text());
    resp.clicked()
}
