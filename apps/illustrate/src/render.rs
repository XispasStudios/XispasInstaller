//! Dibujo del documento con tiny-skia: la misma función sirve para la vista
//! en pantalla y para exportar a PNG, así lo que se ve es lo que se exporta.

use crate::fonts::Fonts;
use crate::model::{Bounds, Color, Document, Kind, Seg, Shape};
use tiny_skia::{FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Stroke, Transform};

fn paint(c: Color, opacity: f32) -> Paint<'static> {
    let mut p = Paint::default();
    let a = (c.0[3] as f32 * opacity.clamp(0.0, 1.0)).round() as u8;
    p.set_color_rgba8(c.0[0], c.0[1], c.0[2], a);
    p.anti_alias = true;
    p
}

pub fn build_path(segs: &[Seg]) -> Option<tiny_skia::Path> {
    let mut pb = PathBuilder::new();
    for s in segs {
        match *s {
            Seg::Move(q) => pb.move_to(q.x, q.y),
            Seg::Line(q) => pb.line_to(q.x, q.y),
            Seg::Cubic(a, b, q) => pb.cubic_to(a.x, a.y, b.x, b.y, q.x, q.y),
            Seg::Close => pb.close(),
        }
    }
    pb.finish()
}

fn draw_shape(pm: &mut Pixmap, s: &Shape, fonts: &Fonts, tr: Transform) {
    if !s.visible {
        return;
    }
    let st = &s.style;
    let segs = match &s.kind {
        Kind::Text { pos, text, size, font, .. } => fonts.outline(font, text, *size, *pos),
        k => k.segments(),
    };
    let Some(path) = build_path(&segs) else { return };
    let is_text = matches!(s.kind, Kind::Text { .. });
    if let Some(fill) = st.fill.or(if is_text && st.stroke.is_none() { Some(Color::BLACK) } else { None })
        && s.kind.is_closed() {
            let rule = if is_text { FillRule::Winding } else { FillRule::EvenOdd };
            pm.fill_path(&path, &paint(fill, st.opacity), rule, tr, None);
        }
    if let Some(col) = st.stroke
        && st.width > 0.0 {
            let stroke = Stroke { width: st.width, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Stroke::default() };
            pm.stroke_path(&path, &paint(col, st.opacity), &stroke, tr, None);
        }
}

/// Dibuja la zona `region` del documento (en unidades del documento) a escala
/// `scale`. Devuelve `None` si la zona queda vacía.
pub fn render_region(doc: &Document, fonts: &Fonts, region: Bounds, scale: f32) -> Option<Pixmap> {
    let w = (region.width() * scale).ceil().max(1.0) as u32;
    let h = (region.height() * scale).ceil().max(1.0) as u32;
    if !region.is_valid() || w > 16384 || h > 16384 {
        return None;
    }
    let mut pm = Pixmap::new(w, h)?;
    let tr = Transform::from_translate(-region.min.x, -region.min.y).post_scale(scale, scale);
    if let Some(bg) = doc.background {
        let rect = tiny_skia::Rect::from_xywh(0.0, 0.0, doc.width, doc.height)?;
        pm.fill_rect(rect, &paint(bg, 1.0), tr, None);
    }
    for s in &doc.shapes {
        draw_shape(&mut pm, s, fonts, tr);
    }
    Some(pm)
}

/// Documento completo como imagen RGBA sin premultiplicar.
pub fn render_image(doc: &Document, fonts: &Fonts, scale: f32) -> Option<image::RgbaImage> {
    let region = Bounds { min: crate::model::p(0.0, 0.0), max: crate::model::p(doc.width, doc.height) };
    let pm = render_region(doc, fonts, region, scale)?;
    let mut out = image::RgbaImage::new(pm.width(), pm.height());
    for (o, px) in out.pixels_mut().zip(pm.pixels()) {
        let c = px.demultiply();
        o.0 = [c.red(), c.green(), c.blue(), c.alpha()];
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{p, Style};

    #[test]
    fn renders_shapes_and_background() {
        let fonts = Fonts::load();
        let mut d = Document::new(100.0, 50.0);
        d.add(Kind::Rect { x: 10.0, y: 10.0, w: 30.0, h: 30.0, r: 0.0 }, Style { fill: Some(Color([255, 0, 0, 255])), stroke: None, width: 0.0, opacity: 1.0 });
        let img = render_image(&d, &fonts, 1.0).unwrap();
        assert_eq!((img.width(), img.height()), (100, 50));
        assert_eq!(img.get_pixel(25, 25).0, [255, 0, 0, 255]);
        assert_eq!(img.get_pixel(80, 25).0, [255, 255, 255, 255]);
        d.background = None;
        let img = render_image(&d, &fonts, 2.0).unwrap();
        assert_eq!(img.width(), 200);
        assert_eq!(img.get_pixel(160, 50).0[3], 0, "sin fondo es transparente");
    }

    #[test]
    fn text_is_drawn() {
        let fonts = Fonts::load();
        let mut d = Document::new(200.0, 80.0);
        d.background = None;
        d.add(
            Kind::Text { pos: p(5.0, 5.0), text: "Xispa".into(), size: 48.0, font: fonts.default_name(), w: 0.0, h: 0.0 },
            Style { fill: Some(Color::BLACK), stroke: None, width: 0.0, opacity: 1.0 },
        );
        let img = render_image(&d, &fonts, 1.0).unwrap();
        let ink = img.pixels().filter(|p| p[3] > 128).count();
        assert!(ink > 500, "{ink} píxeles con tinta");
    }

    #[test]
    fn region_render_matches_offset() {
        let fonts = Fonts::load();
        let mut d = Document::new(100.0, 100.0);
        d.add(Kind::Rect { x: 50.0, y: 50.0, w: 10.0, h: 10.0, r: 0.0 }, Style { fill: Some(Color([0, 0, 255, 255])), stroke: None, width: 0.0, opacity: 1.0 });
        let pm = render_region(&d, &fonts, Bounds { min: p(40.0, 40.0), max: p(70.0, 70.0) }, 2.0).unwrap();
        let c = pm.pixel(30, 30).unwrap().demultiply();
        assert_eq!((c.red(), c.green(), c.blue()), (0, 0, 255));
    }
}
