//! Shared egui widgets, textures and dialog templates.
//!
//! Each concern lives in its own submodule; this file only declares them and
//! re-exports the names so `use crate::ui::*;` keeps working.

pub(crate) mod buttons;
pub(crate) mod forms;
pub(crate) mod icons;
pub(crate) mod style;
pub(crate) mod text;
pub(crate) mod window;

pub(crate) use buttons::*;
pub(crate) use forms::*;
pub(crate) use icons::*;
pub(crate) use style::*;
pub(crate) use text::*;
pub(crate) use window::*;

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};

    fn input(screen: Rect, events: Vec<Event>) -> RawInput {
        RawInput {
            screen_rect: Some(screen),
            events,
            ..Default::default()
        }
    }

    #[test]
    fn text_button_reports_exactly_one_click() {
        let ctx = egui::Context::default();
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(800.0, 600.0));
        let area_id = egui::Id::new("text_button_test");
        let button_id = egui::Id::new("test_button");
        let local = Rect::from_min_size(Pos2::ZERO, Vec2::new(120.0, 40.0));
        let mut clicks = 0;

        let draw = |ui: &mut egui::Ui, clicks: &mut usize| {
            if text_button(ui, button_id, local, "OK", 20.0, false, false, None) {
                *clicks += 1;
            }
        };

        let _ = ctx.run(input(screen, Vec::new()), |ctx| {
            egui::Area::new(area_id)
                .fixed_pos(Pos2::ZERO)
                .show(ctx, |ui| draw(ui, &mut clicks));
        });
        let area = ctx
            .memory(|m| m.area_rect(area_id))
            .expect("button Area should be visible");
        let pos = area.min + Vec2::new(60.0, 20.0);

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
        for events in [vec![Event::PointerMoved(pos)], vec![press], vec![release]] {
            let _ = ctx.run(input(screen, events), |ctx| {
                egui::Area::new(area_id)
                    .fixed_pos(Pos2::ZERO)
                    .show(ctx, |ui| draw(ui, &mut clicks));
            });
        }

        assert_eq!(clicks, 1);
    }

    /// Clicks once at `point` inside a window action bar and returns both the
    /// clicked index and the body rect the template handed to its content.
    fn click_window_action(actions: &[WindowButton<'_>], point: Pos2) -> (Option<usize>, Rect) {
        let ctx = egui::Context::default();
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(800.0, 600.0));
        let area_id = egui::Id::new("window_action_test");
        let frame = Rect::from_min_size(Pos2::ZERO, Vec2::new(300.0, 200.0));
        let mut offset = Vec2::ZERO;
        let mut body = Rect::NOTHING;
        let mut clicked = None;

        let mut draw = |ui: &mut egui::Ui, clicked: &mut Option<usize>, body: &mut Rect| {
            *clicked = window(
                ui,
                egui::Id::new("window_actions"),
                frame,
                1.0,
                &mut offset,
                actions,
                |content| *body = content.rect,
            );
        };
        let mut render = |ctx: &egui::Context, events: Vec<Event>, draw: &mut dyn FnMut(&mut egui::Ui, &mut Option<usize>, &mut Rect)| {
            let _ = ctx.run(input(screen, events), |ctx| {
                egui::Area::new(area_id)
                    .fixed_pos(Pos2::ZERO)
                    .show(ctx, |ui| draw(ui, &mut clicked, &mut body));
            });
        };

        render(&ctx, Vec::new(), &mut draw);
        render(&ctx, vec![Event::PointerMoved(point)], &mut draw);
        render(&ctx, vec![Event::PointerButton {
            pos: point,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        }], &mut draw);
        render(&ctx, vec![Event::PointerButton {
            pos: point,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }], &mut draw);

        (clicked, body)
    }

    #[test]
    fn window_action_bar_fills_or_splits_the_bottom_row() {
        let y = 200.0 - window_action_h() * 0.5;
        let (one, body) = click_window_action(
            &[WindowButton::plain("OK")],
            Pos2::new(225.0, y),
        );
        assert_eq!(one, Some(0), "a single button must fill the whole row");
        assert_eq!(body.max.y, 200.0 - window_action_h());

        let (left, _) = click_window_action(
            &[WindowButton::plain("Yes"), WindowButton::plain("No")],
            Pos2::new(75.0, y),
        );
        assert_eq!(left, Some(0));
        let (right, _) = click_window_action(
            &[WindowButton::plain("Yes"), WindowButton::plain("No")],
            Pos2::new(225.0, y),
        );
        assert_eq!(right, Some(1), "two buttons must split the row in half");
    }
}
