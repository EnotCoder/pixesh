use eframe::egui::{self, Color32, ColorImage, Pos2, Rect, Sense, Stroke, Vec2};

use crate::color::*;
use crate::constants::*;
use crate::ui::*;
use crate::app::PixeshApp;

impl PixeshApp {
    pub(crate) fn ui_layers(&mut self, ctx: &egui::Context) {
        let edge = self.layers_edge;
        let id = PanelId::Layers.ui_id(edge);
        let def_w = 280.0;
        let mut body = |ui: &mut egui::Ui| {
            // Keep the drag grip fixed, but scroll everything else below it:
            // on a short window the layers list, buttons and colour picker
            // would otherwise be clipped with no way to reach them.
            self.grab_handle(ui, PanelId::Layers);
            // Both axes: short windows scroll vertically, very narrow ones
            // horizontally as well.
            egui::ScrollArea::both()
                .id_salt("layers_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| self.layers_body(ctx, ui));
        };
        // Layers panel is a vertical list, restricted to Left or Right edges
        let panel = if edge == Edge::Left {
            egui::SidePanel::left(id)
        } else {
            egui::SidePanel::right(id)
        };
        panel
            .resizable(true)
            .default_width(def_w)
            .min_width(120.0)
            .max_width(500.0)
            .frame(egui::Frame::new().fill(crate::constants::panel()))
            .show_separator_line(false)
            .show(ctx, &mut body);
    }

    fn layers_body(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
                ui.add_space(8.0);

                let header = "Layers";
                let hdr_w = header.len() as f32 * crate::constants::char_w() * 1.5;
                let (hdr, _) = ui.allocate_exact_size(
                    Vec2::new(hdr_w + 12.0, crate::constants::row_h() * 1.5 + 8.0),
                    Sense::hover(),
                );
                ui.painter().text(
                    hdr.min + Vec2::new(crate::constants::panel_pad(), 4.0),
                    egui::Align2::LEFT_TOP,
                    header,
                    egui::FontId::proportional(crate::constants::font_sz() * 1.5),
                    crate::constants::text(),
                );

                ui.add_space(4.0);

                let i = self.active_tab;
                let n = self.docs[i].layers.len();
                let active_layer = self.docs[i].active_layer;
                let mut visual_rows: Vec<(usize, Rect)> = Vec::with_capacity(n);
                let mut dropped_from: Option<usize> = None;
                for li in (0..n).rev() {
                    let is_active = active_layer == li;
                    let cb = self.docs[i].layers[li].visible;
                    let renaming = self.renaming_layer == Some(li);
                    let dragging_this = self.dragging_layer == Some(li);

                    let row_h = crate::constants::row_h() * 1.5 + 16.0;
                    let (rect, resp) = ui.allocate_exact_size(
                        Vec2::new(ui.available_size().x, row_h),
                        Sense::click_and_drag(),
                    );
                    visual_rows.push((li, rect));

                    let t_active = ui.ctx().animate_bool(resp.id.with("lay_act"), is_active);
                    let t_hover = ui.ctx().animate_bool(resp.id.with("lay_hov"), resp.hovered());
                    let bg = lerp_color(crate::constants::panel(), crate::constants::hover(), t_hover.max(t_active));
                    let bg = if dragging_this {
                        lerp_color(bg, crate::constants::accent(), 0.25)
                    } else {
                        bg
                    };

                    ui.painter().rect_filled(rect, 0.0, bg);

                    let cbs = 18.0;
                    let cb_rect = Rect::from_min_size(
                        Pos2::new(rect.min.x + crate::constants::panel_pad(), rect.center().y - cbs * 0.5),
                        Vec2::splat(cbs),
                    );

                    let cb_clicked = check_row(
                        ui,
                        egui::Id::new(("lc", li)),
                        cb_rect,
                        "",
                        cb,
                        1.0,
                        CheckLabelSide::Right,
                    );
                    // Gate must not sense clicks: the shared checkbox owns the click.
                    let cb_resp = ui.interact(
                        cb_rect,
                        egui::Id::new(("lc_gate", li)),
                        Sense::hover(),
                    );
                    if cb_clicked {
                        self.docs[i].layers[li].visible = !cb;
                        self.docs[i].canvas_dirty = true;
                    }

                    let p = ui.painter();
                    let text_x = cb_rect.max.x + 8.0;
                    let text_w = rect.max.x - text_x - crate::constants::panel_pad();
                    if renaming {
                        let te_rect = Rect::from_min_size(
                            Pos2::new(text_x, rect.min.y + 4.0),
                            Vec2::new(text_w, row_h - 8.0),
                        );
                        let te_resp = ui.put(
                            te_rect,
                            egui::TextEdit::singleline(&mut self.rename_buf)
                                .return_key(None)
                                .desired_width(text_w)
                                .font(egui::TextStyle::Body),
                        );

                        let enter = ctx.input_mut(|i| {
                            i.consume_key(egui::Modifiers::NONE, egui::Key::Enter)
                        });
                        let escape = ctx.input_mut(|i| {
                            i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)
                        });

                        if escape {
                            self.renaming_layer = None;
                        } else if enter {
                            if !self.rename_buf.is_empty() {
                                self.docs[i].layers[li].name =
                                    std::mem::take(&mut self.rename_buf);
                            }
                            self.renaming_layer = None;
                        } else if te_resp.lost_focus() {
                            if !self.rename_buf.is_empty() {
                                self.docs[i].layers[li].name =
                                    std::mem::take(&mut self.rename_buf);
                            }
                            self.renaming_layer = None;
                        }
                    } else {
                        let text_color = lerp_color(crate::constants::text(), Color32::WHITE, t_hover);
                        p.text(
                            Pos2::new(text_x, rect.min.y + 8.0),
                            egui::Align2::LEFT_TOP,
                            &self.docs[i].layers[li].name,
                            egui::FontId::proportional(crate::constants::font_sz() * 1.5),
                            text_color,
                        );
                        if resp.double_clicked() && !cb_clicked {
                            self.rename_buf = self.docs[i].layers[li].name.clone();
                            self.renaming_layer = Some(li);
                        }
                    }

                    if resp.clicked() && !cb_clicked {
                        self.docs[i].active_layer = li;
                    }

                    if (resp.drag_started() || resp.dragged())
                        && !cb_resp.hovered()
                        && self.renaming_layer != Some(li)
                    {
                        self.dragging_layer = Some(li);
                    }
                    if resp.drag_stopped() {
                        if let Some(from) = self.dragging_layer {
                            dropped_from = Some(from);
                        }
                    }
                }

                if self.dragging_layer.is_some() {
                    if let Some(pos) = ui.ctx().pointer_interact_pos() {
                        let mut slot = visual_rows.len();
                        for (vi, &(_, r)) in visual_rows.iter().enumerate() {
                            if pos.y < r.center().y {
                                slot = vi;
                                break;
                            }
                        }
                        self.layer_drop_slot = Some(slot);
                        let y = if slot < visual_rows.len() {
                            visual_rows[slot].1.min.y
                        } else if let Some((_, r)) = visual_rows.last() {
                            r.max.y
                        } else {
                            0.0
                        };
                        if !visual_rows.is_empty() {
                            let x0 = visual_rows[0].1.min.x + crate::constants::panel_pad();
                            let x1 = visual_rows[0].1.max.x - crate::constants::panel_pad();
                            ui.painter().hline(x0..=x1, y, Stroke::new(3.0, crate::constants::accent()));
                        }
                    }
                    if dropped_from.is_none() && !ui.ctx().input(|inp| inp.pointer.any_down()) {
                        // Safety: clear drag if pointer was released outside.
                        self.dragging_layer = None;
                        self.layer_drop_slot = None;
                    }
                } else {
                    self.layer_drop_slot = None;
                }

                if let Some(from) = dropped_from {
                    if let Some(slot) = self.layer_drop_slot.take() {
                        let map = self.docs[i].reorder_layer(from, slot);
                        if let Some(ren) = self.renaming_layer {
                            if ren < map.len() {
                                self.renaming_layer = Some(map[ren]);
                            }
                        }
                    }
                    self.dragging_layer = None;
                    self.layer_drop_slot = None;
                }

                // layer action buttons
                ui.add_space(crate::constants::panel_pad());
                ui.horizontal(|ui| {
                    ui.add_space(crate::constants::panel_pad());

                    let plus_tex = self.plus_layer_tex.get_or_insert_with(|| {
                        load_icon_texture(ui, "plus_layer", include_bytes!("../../../tex/layers/plus_layer.png"))
                    });
                    if icon_btn_tip(ui, plus_tex.id(), false, "Add Layer") {
                        self.docs[i].add_layer();
                    }

                    ui.add_space(4.0);

                    let minus_tex = self.minus_layer_tex.get_or_insert_with(|| {
                        load_icon_texture(ui, "minus_layer", include_bytes!("../../../tex/layers/minus_layer.png"))
                    });
                    if icon_btn_tip(ui, minus_tex.id(), false, "Remove Layer") {
                        let al = self.docs[i].active_layer;
                        self.docs[i].remove_layer(al);
                    }

                    ui.add_space(4.0);

                    // duplicate button
                    let clone_tex = self.clone_layer_tex.get_or_insert_with(|| {
                        load_icon_texture(ui, "clone_layer", include_bytes!("../../../tex/layers/clone_layer.png"))
                    });
                    if icon_btn_tip(ui, clone_tex.id(), false, "Duplicate Layer") {
                        let al = self.docs[i].active_layer;
                        self.docs[i].duplicate_layer(al);
                    }

                    ui.add_space(6.0);

                    // flatten button
                    let set_all_tex = self.set_all_tex.get_or_insert_with(|| {
                        load_icon_texture(ui, "set_all", include_bytes!("../../../tex/layers/set_all.png"))
                    });
                    if icon_btn_tip(ui, set_all_tex.id(), false, "Flatten Layers") {
                        self.docs[i].flatten_layers();
                    }
                });

                // ── HSV picker ──
                ui.add_space(12.0);
                let hdr = "Color";
                let hw = hdr.len() as f32 * crate::constants::char_w() * 1.5;
                let (hr, _) = ui.allocate_exact_size(
                    Vec2::new(hw + 12.0, crate::constants::row_h() * 1.5 + 8.0),
                    Sense::hover(),
                );
                ui.painter().text(
                    hr.min + Vec2::new(crate::constants::panel_pad(), 4.0),
                    egui::Align2::LEFT_TOP,
                    hdr,
                    egui::FontId::proportional(crate::constants::font_sz() * 1.5),
                    crate::constants::text(),
                );

                ui.add_space(4.0);

                // preview + RGB readout
                ui.horizontal(|ui| {
                    ui.add_space(crate::constants::panel_pad());
                    let ps = 100.0;
                    let (pr, pr_resp) = ui.allocate_exact_size(Vec2::new(ps, ps), Sense::hover());
                    let pv = pr.translate(Vec2::new(0.0, -4.0));
                    let pc = Color32::from_rgba_unmultiplied(self.rgb_r as u8, self.rgb_g as u8, self.rgb_b as u8, self.rgb_a as u8);
                    
                    let t_hover = ui.ctx().animate_bool(pr_resp.id, pr_resp.hovered());
                    
                    ui.painter().rect_filled(pv, 0.0, pc);
                    let border_color = lerp_color(crate::constants::border(), Color32::WHITE, t_hover);
                    ui.painter().rect_stroke(pv, 0.0, Stroke::new(4.0_f32, border_color), egui::StrokeKind::Outside);

                    ui.add_space(crate::constants::panel_pad());
                    ui.vertical(|ui| {
                        let mut y = ui.cursor().min.y;
                        let font_sz = crate::constants::font_sz();
                        let row_step = crate::constants::row_h() + 4.0;
                        
                        for (ch, &v) in [("R", &self.rgb_r), ("G", &self.rgb_g), ("B", &self.rgb_b), ("A", &self.rgb_a)] {
                            let txt = format!("{} {}", ch, v as u8);
                            ui.painter().text(
                                Pos2::new(pr.max.x + 8.0, y),
                                egui::Align2::LEFT_TOP,
                                &txt,
                                egui::FontId::proportional(font_sz),
                                crate::constants::text(),
                            );
                            y += row_step;
                        }
                        let _ = ui.allocate_exact_size(Vec2::new(60.0, row_step * 4.0), Sense::hover());
                    });
                });

                self.color = Color32::from_rgba_unmultiplied(self.rgb_r as u8, self.rgb_g as u8, self.rgb_b as u8, self.rgb_a as u8);

                // color history
                if !self.color_history.is_empty() {
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.add_space(crate::constants::panel_pad());
                        let sw = 22.0;
                        let gap = 4.0;
                        let max_cols = ((ui.available_width() - crate::constants::panel_pad()) / (sw + gap)).max(1.0) as usize;
                        let mut rows: Vec<Vec<Color32>> = Vec::new();
                        for (ii, c) in self.color_history.iter().rev().enumerate() {
                            if ii % max_cols == 0 { rows.push(Vec::new()); }
                            rows.last_mut().unwrap().push(*c);
                        }
                        for row in &rows {
                            for &c in row {
                                let (r, resp) = ui.allocate_exact_size(Vec2::splat(sw), Sense::click());
                                let t_hov = ui.ctx().animate_bool(resp.id, resp.hovered());
                                let draw_r = if resp.is_pointer_button_down_on() { r.translate(Vec2::new(0.0, 2.0)) } else { r };
                                
                                if !resp.is_pointer_button_down_on() {
                                    ui.painter().rect_filled(r.translate(Vec2::new(0.0, 2.0)), 0.0, crate::constants::border());
                                }
                                
                                ui.painter().rect_filled(draw_r, 0.0, c);
                                let b_col = lerp_color(crate::constants::border(), Color32::WHITE, t_hov);
                                ui.painter().rect_stroke(draw_r, 0.0, Stroke::new(2.0_f32, b_col), egui::StrokeKind::Outside);
                                if resp.clicked() {
                                    self.color = c;
                                    self.rgb_r = c.r() as f32;
                                    self.rgb_g = c.g() as f32;
                                    self.rgb_b = c.b() as f32;
                                    self.rgb_a = c.a() as f32;
                                    let (h_, s, v) = crate::color::rgb_to_hsv(c.r(), c.g(), c.b());
                                    self.hsv_h = h_;
                                    self.hsv_s = s;
                                    self.hsv_v = v;
                                }
                            }
                            ui.allocate_exact_size(Vec2::new(0.0, gap), Sense::hover());
                        }
                    });
                }

                // SV field + H strip. Size it from the panel width only: inside
                // the scroll area the remaining height shrinks with the content,
                // and the picker would collapse instead of scrolling into view.
                let avail = ui.available_size();
                let fsize = (avail.x - 24.0).min(180.0).max(40.0);
                let strip_w = 14.0;
                ui.horizontal(|ui| {

                    ui.add_space(crate::constants::panel_pad());

                    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(fsize), Sense::click_and_drag());

                    if self.sv_tex.is_none() || (self.sv_tex_h - self.hsv_h).abs() > 0.5 {
                        self.sv_tex_h = self.hsv_h;
                        let ts = 128;
                        let h = self.hsv_h;
                        let mut pix = Vec::with_capacity(ts * ts);
                        for y in 0..ts {
                            for x in 0..ts {
                                let s = x as f32 / (ts - 1) as f32 * 255.0;
                                let v = (ts - 1 - y) as f32 / (ts - 1) as f32 * 255.0;
                                let (r, g, b) = hsv_to_rgb(h, s, v);
                                pix.push(Color32::from_rgb(r, g, b));
                            }
                        }
                        let img = ColorImage { size: [ts, ts], pixels: pix };
                        self.sv_tex = Some(ui.ctx().load_texture("sv", img, egui::TextureOptions::LINEAR));
                    }

                    if let Some(tex) = &self.sv_tex {
                        let p = ui.painter();
                        p.image(tex.id(), rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                        p.rect_stroke(rect, 0.0, Stroke::new(2.0_f32, crate::constants::border()), egui::StrokeKind::Outside);

                        let cx = rect.min.x + (self.hsv_s / 255.0) * rect.width();
                        let cy = rect.min.y + (1.0 - self.hsv_v / 255.0) * rect.height();
                        let cc = if self.hsv_v > 180.0 { Color32::BLACK } else { Color32::WHITE };
                        p.circle_stroke(Pos2::new(cx, cy), 4.0, Stroke::new(3.0_f32, cc));
                        p.circle_filled(Pos2::new(cx, cy), 2.0, cc);
                    }

                    let pick = resp.dragged_by(egui::PointerButton::Primary)
                        || resp.clicked_by(egui::PointerButton::Primary);
                    if pick {
                        if let Some(pos) = resp.interact_pointer_pos() {
                            let rel = pos - rect.min;
                            self.hsv_s = (rel.x / rect.width() * 255.0).clamp(0.0, 255.0);
                            self.hsv_v = (255.0 - rel.y / rect.height() * 255.0).clamp(0.0, 255.0);
                            let (r, g, b) = hsv_to_rgb(self.hsv_h, self.hsv_s, self.hsv_v);
                            self.rgb_r = r as f32;
                            self.rgb_g = g as f32;
                            self.rgb_b = b as f32;
                            self.color = Color32::from_rgba_unmultiplied(r, g, b, self.rgb_a as u8);
                        }
                    }

                    let (srect, sresp) = ui.allocate_exact_size(Vec2::new(strip_w, fsize), Sense::click_and_drag());

                    if self.h_tex.is_none() {
                        let ts = 64;
                        let mut spix = Vec::with_capacity(ts);
                        for y in 0..ts {
                            let hh = y as f32 / (ts - 1) as f32 * 360.0;
                            let (r, g, b) = hsv_to_rgb(hh, 255.0, 255.0);
                            spix.push(Color32::from_rgb(r, g, b));
                        }
                        let simg = ColorImage { size: [1, ts], pixels: spix };
                        self.h_tex = Some(ui.ctx().load_texture("hstrip", simg, egui::TextureOptions::LINEAR));
                    }
                    let stex = self.h_tex.as_ref().unwrap();
                    let sp = ui.painter();
                    sp.image(stex.id(), srect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                    sp.rect_stroke(srect, 0.0, Stroke::new(2.0_f32, crate::constants::border()), egui::StrokeKind::Outside);

                    let hy = srect.min.y + (self.hsv_h / 360.0) * srect.height();
                    sp.hline(srect.x_range(), hy, Stroke::new(4.0_f32, Color32::WHITE));

                    let spick = sresp.dragged_by(egui::PointerButton::Primary)
                        || sresp.clicked_by(egui::PointerButton::Primary);
                    if spick {
                        if let Some(pos) = sresp.interact_pointer_pos() {
                            let rel_y = (pos.y - srect.min.y) / srect.height();
                            self.hsv_h = (rel_y * 360.0).clamp(0.0, 359.99);
                            let (r, g, b) = hsv_to_rgb(self.hsv_h, self.hsv_s, self.hsv_v);
                            self.rgb_r = r as f32;
                            self.rgb_g = g as f32;
                            self.rgb_b = b as f32;
                            self.color = Color32::from_rgba_unmultiplied(r, g, b, self.rgb_a as u8);
                        }
                    }

                    // alpha strip
                    let (arect, aresp) = ui.allocate_exact_size(Vec2::new(strip_w, fsize), Sense::click_and_drag());

                    let ts = 64;
                    let (cr, cg, cb) = (self.rgb_r as u8, self.rgb_g as u8, self.rgb_b as u8);
                    let mut apix = Vec::with_capacity(ts);
                    for y in 0..ts {
                        let a = ((ts - 1 - y) as f32 / (ts - 1) as f32 * 255.0) as u8;
                        let checker = if (y / 4 + 0) % 2 == 0 { Color32::from_gray(200) } else { Color32::from_gray(160) };
                        let alpha = a as f32 / 255.0;
                        let r = (cr as f32 * alpha + checker.r() as f32 * (1.0 - alpha)) as u8;
                        let g = (cg as f32 * alpha + checker.g() as f32 * (1.0 - alpha)) as u8;
                        let b = (cb as f32 * alpha + checker.b() as f32 * (1.0 - alpha)) as u8;
                        apix.push(Color32::from_rgb(r, g, b));
                    }
                    let aimg = ColorImage { size: [1, ts], pixels: apix };
                    let atex = ui.ctx().load_texture("astrip", aimg, egui::TextureOptions::LINEAR);

                    let ap = ui.painter();
                    ap.image(atex.id(), arect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                    ap.rect_stroke(arect, 0.0, Stroke::new(2.0_f32, crate::constants::border()), egui::StrokeKind::Outside);

                    let ay = arect.min.y + (1.0 - self.rgb_a / 255.0) * arect.height();
                    ap.hline(arect.x_range(), ay, Stroke::new(4.0_f32, Color32::WHITE));

                    let apick = aresp.dragged_by(egui::PointerButton::Primary)
                        || aresp.clicked_by(egui::PointerButton::Primary);
                    if apick {
                        if let Some(pos) = aresp.interact_pointer_pos() {
                            let rel_y = (pos.y - arect.min.y) / arect.height();
                            self.rgb_a = ((1.0 - rel_y) * 255.0).clamp(0.0, 255.0);
                            self.color = Color32::from_rgba_unmultiplied(cr, cg, cb, self.rgb_a as u8);
                        }
                    }
                });

                ui.add_space(4.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Event, Modifiers, PointerButton, RawInput};

    fn input(screen: egui::Rect, events: Vec<Event>) -> RawInput {
        RawInput {
            screen_rect: Some(screen),
            events,
            ..Default::default()
        }
    }

    /// The layer checkbox owns its click even though the row behind it also
    /// senses clicks and drags; clicking the square must not select the layer.
    #[test]
    fn clicking_a_layer_checkbox_toggles_visibility_only() {
        let mut app = PixeshApp::new();
        let ctx = egui::Context::default();
        let screen = egui::Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, 800.0));

        let _ = ctx.run(input(screen, Vec::new()), |ctx| app.ui_layers(ctx));
        let rect = ctx
            .read_response(egui::Id::new(("lc", 0)))
            .expect("layer checkbox should be interactive")
            .rect;
        let pos = rect.center();
        let visible = app.docs[app.active_tab].layers[0].visible;
        let active = app.docs[app.active_tab].active_layer;

        let press = Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        };
        let release = Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        };
        let _ = ctx.run(input(screen, vec![Event::PointerMoved(pos)]), |ctx| {
            app.ui_layers(ctx)
        });
        let _ = ctx.run(input(screen, vec![press]), |ctx| app.ui_layers(ctx));
        let _ = ctx.run(input(screen, vec![release]), |ctx| app.ui_layers(ctx));

        assert_eq!(app.docs[app.active_tab].layers[0].visible, !visible);
        assert_eq!(app.docs[app.active_tab].active_layer, active);
    }
}
