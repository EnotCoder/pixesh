use std::sync::Arc;

use eframe::egui::Color32;

use crate::app::document::{Document, MASCOT_SIDE};
use crate::constants::{BrushShape, PaintMode};

fn half_blue() -> Color32 {
    Color32::from_rgba_unmultiplied(0, 0, 255, 128)
}

fn opaque_red() -> Color32 {
    Color32::from_rgb(255, 0, 0)
}

#[test]
fn default_document_carries_the_mascot() {
    let doc = Document::new_logo("Untitled");
    assert_eq!(
        (doc.width, doc.height),
        (MASCOT_SIDE, MASCOT_SIDE),
        "стартовый холст подгонен под размер совы"
    );
    let px = &doc.layers[0].cels[0];
    assert_eq!(px.len(), MASCOT_SIDE * MASCOT_SIDE, "залит весь холст");
    assert!(px.iter().any(|c| c.a() > 0), "сова нарисована, а не пустой холст");
    assert!(!doc.unsaved, "совы по умолчанию — не правка пользователя");
}

#[test]
fn blank_document_stays_blank() {
    let doc = Document::new("Untitled");
    assert!(
        doc.layers[0].cels[0].iter().all(|c| c.a() == 0),
        "Document::new по-прежнему даёт пустой холст — на нём держатся другие тесты"
    );
}

#[test]
fn clear_all_layers_is_a_single_undoable_step() {
    let mut doc = Document::new_logo("t");
    doc.add_layer();
    let owl = doc.layers[0].cels[0].clone();

    doc.clear_all_layers();
    assert!(
        doc.layers.iter().all(|l| l.cels[0].iter().all(|c| c.a() == 0)),
        "очищены все слои, а не только активный"
    );

    doc.undo();
    assert_eq!(doc.layers[0].cels[0], owl, "одного Ctrl+Z хватает, чтобы вернуть всё");
    assert_eq!(doc.layers.len(), 2, "структура слоёв не пострадала");
}

#[test]
fn composite_blends_translucent_layers_instead_of_hiding_lower_ones() {
    let mut doc = Document::new_sized("t", 1, 1);
    doc.layers[0].cels[0] = Arc::new(vec![opaque_red()]);
    doc.add_layer();
    doc.layers[1].cels[0] = Arc::new(vec![half_blue()]);

    let flat = doc.composite();
    assert_eq!(
        flat[0].to_srgba_unmultiplied(),
        [127, 0, 128, 255],
        "полупрозрачный верхний слой смешивается с нижним"
    );
    assert_eq!(doc.composite_at(0), flat, "компоновка кадра работает так же");
}

#[test]
fn translucent_brush_blends_with_pixels_already_on_the_layer() {
    let mut doc = Document::new_sized("t", 4, 4);
    doc.handle_brush_press(1, 1, opaque_red(), 1.0, BrushShape::Square, PaintMode::Blend);
    doc.handle_brush_press(1, 1, half_blue(), 1.0, BrushShape::Square, PaintMode::Blend);

    let px = doc.layers[0].cels[0][4 + 1];
    assert_eq!(
        px.to_srgba_unmultiplied(),
        [127, 0, 128, 255],
        "прозрачная кисть не перезаписывает, а смешивает цвет"
    );
}

#[test]
fn one_translucent_stroke_does_not_build_up_on_overlapping_dabs() {
    let mut doc = Document::new_sized("t", 4, 4);
    doc.handle_brush_press(1, 1, opaque_red(), 1.0, BrushShape::Square, PaintMode::Blend);
    doc.handle_brush_press(1, 1, half_blue(), 1.0, BrushShape::Square, PaintMode::Blend);
    let single = doc.layers[0].cels[0][4 + 1];

    let mut doc2 = Document::new_sized("t", 4, 4);
    doc2.handle_brush_press(1, 1, opaque_red(), 1.0, BrushShape::Square, PaintMode::Blend);
    doc2.handle_brush_press(1, 1, half_blue(), 1.0, BrushShape::Square, PaintMode::Blend);
    doc2.paint_line(1, 1, 3, 1, half_blue(), 1.0, BrushShape::Square, PaintMode::Blend);

    assert_eq!(
        doc2.layers[0].cels[0][4 + 1], single,
        "перекрывающиеся мазки одного штриха не должны затемнять пиксель"
    );
}

#[test]
fn eraser_still_clears_the_pixel() {
    let mut doc = Document::new_sized("t", 2, 2);
    doc.handle_brush_press(0, 0, opaque_red(), 1.0, BrushShape::Square, PaintMode::Blend);
    doc.handle_brush_press(0, 0, Color32::TRANSPARENT, 1.0, BrushShape::Square, PaintMode::Blend);
    assert_eq!(doc.layers[0].cels[0][0], Color32::TRANSPARENT);
}

#[test]
fn translucent_fill_blends_with_the_existing_colour() {
    let mut doc = Document::new_sized("t", 2, 2);
    doc.handle_fill(0, 0, opaque_red(), PaintMode::Blend);
    doc.handle_fill(0, 0, half_blue(), PaintMode::Blend);
    assert_eq!(
        doc.layers[0].cels[0][0].to_srgba_unmultiplied(),
        [127, 0, 128, 255],
        "заливка с прозрачностью ведёт себя как кисть"
    );
}

#[test]
fn display_blends_translucent_pixel_with_checkerboard_once() {
    let mut doc = Document::new_sized("t", 1, 1);
    doc.layers[0].cels[0] = Arc::new(vec![half_blue()]);

    let display = doc.composite_display();
    assert_eq!(
        display[0].to_srgba_unmultiplied(),
        [100, 100, 228, 255],
        "альфа не должна применяться дважды при показе поверх шашечки"
    );
}

#[test]
fn mascot_is_a_faithful_copy_of_the_source_png() {
    let doc = Document::new_logo("t");
    let src = image::load_from_memory(include_bytes!("../../../img/pixel_logo.png"))
        .expect("совы должна декодироваться")
        .to_rgba8();
    assert_eq!(
        src.dimensions(),
        (MASCOT_SIDE as u32, MASCOT_SIDE as u32),
        "источник обязан совпадать с холстом — иначе маскот начнёт ужиматься"
    );
    let px = &doc.layers[0].cels[0];
    for y in 0..MASCOT_SIDE {
        for x in 0..MASCOT_SIDE {
            let p = src.get_pixel(x as u32, y as u32);
            let want = Color32::from_rgba_unmultiplied(p[0], p[1], p[2], p[3]);
            assert_eq!(px[y * MASCOT_SIDE + x], want, "пиксель ({x},{y}) разошёлся");
        }
    }
}


#[test]
fn overwrite_brush_replaces_pixel_with_chosen_rgba() {
    let mut doc = Document::new_sized("t", 2, 2);
    doc.handle_brush_press(0, 0, opaque_red(), 1.0, BrushShape::Square, PaintMode::Blend);
    doc.handle_brush_press(0, 0, half_blue(), 1.0, BrushShape::Square, PaintMode::Overwrite);
    assert_eq!(
        doc.layers[0].cels[0][0].to_srgba_unmultiplied(),
        [0, 0, 255, 128],
        "overwrite keeps the chosen alpha instead of blending"
    );
}

#[test]
fn overwrite_fill_replaces_pixels_with_chosen_rgba() {
    let mut doc = Document::new_sized("t", 2, 2);
    doc.handle_fill(0, 0, opaque_red(), PaintMode::Blend);
    doc.handle_fill(0, 0, half_blue(), PaintMode::Overwrite);
    assert_eq!(
        doc.layers[0].cels[0][0].to_srgba_unmultiplied(),
        [0, 0, 255, 128],
        "overwrite fill replaces the existing colour"
    );
}

#[test]
fn transparent_color_still_erases_in_overwrite_mode() {
    let mut doc = Document::new_sized("t", 2, 2);
    doc.handle_brush_press(0, 0, opaque_red(), 1.0, BrushShape::Square, PaintMode::Blend);
    doc.handle_brush_press(0, 0, Color32::TRANSPARENT, 1.0, BrushShape::Square, PaintMode::Overwrite);
    assert_eq!(doc.layers[0].cels[0][0], Color32::TRANSPARENT);
}
