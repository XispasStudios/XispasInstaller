//! Logotipo del launcher e iconos de las aplicaciones, dibujados en código.

use eframe::egui::{self, vec2, Color32, Painter, Pos2, Rect, Shape, Stroke};
use image::{Rgba, RgbaImage};

const TILES: [[u8; 3]; 4] = [[59, 130, 246], [139, 92, 246], [20, 184, 166], [236, 72, 153]];

/// Color de un tono (0..360) con saturación y luminosidad fijas.
pub fn hue_color(hue: f32, light: f32) -> Color32 {
    egui::ecolor::Hsva::new(hue / 360.0, 0.72, light, 1.0).into()
}

/// Logotipo de la suite: cuatro piezas redondeadas sobre fondo oscuro.
pub fn paint_logo(p: &Painter, r: Rect) {
    let s = r.width().min(r.height());
    let o = r.center() - vec2(s, s) / 2.0;
    p.rect_filled(Rect::from_min_size(o, vec2(s, s)), s * 0.23, Color32::from_rgb(18, 19, 24));
    let gap = s * 0.06;
    let cell = (s - gap * 3.0) / 2.0;
    for (i, c) in TILES.iter().enumerate() {
        let (cx, cy) = ((i % 2) as f32, (i / 2) as f32);
        let min = o + vec2(gap + cx * (cell + gap), gap + cy * (cell + gap));
        p.rect_filled(Rect::from_min_size(min, vec2(cell, cell)), cell * 0.28, Color32::from_rgb(c[0], c[1], c[2]));
    }
}

/// Icono de una aplicación: degradado de su tono con sus iniciales.
/// Photocraft usa su propio dibujo (sol y montañas).
pub fn paint_app_icon(p: &Painter, r: Rect, id: &str, hue: f32, initials: &str, dim: bool) {
    let alpha = if dim { 0.45 } else { 1.0 };
    let top = hue_color(hue, 0.95).gamma_multiply(alpha);
    let bottom = hue_color(hue + 25.0, 0.62).gamma_multiply(alpha);
    let rounding = r.width() * 0.24;
    // Degradado vertical en bandas finas, recortado por el borde redondeado.
    p.rect_filled(r, rounding, bottom);
    let mut mesh = egui::Mesh::default();
    let inner = r.shrink(r.width() * 0.07);
    mesh.colored_vertex(inner.left_top(), top);
    mesh.colored_vertex(inner.right_top(), top);
    mesh.colored_vertex(inner.left_bottom(), bottom);
    mesh.colored_vertex(inner.right_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 3, 2);
    p.rect_filled(r.shrink(r.width() * 0.04), rounding * 0.9, top.lerp_to_gamma(bottom, 0.5));
    p.add(Shape::mesh(mesh));
    p.rect_stroke(r, rounding, Stroke::new(1.0_f32, Color32::from_white_alpha((40.0 * alpha) as u8)));
    let white = Color32::WHITE.gamma_multiply(alpha);
    if id == "photocraft" {
        let s = r.width();
        let at = |x: f32, y: f32| -> Pos2 { r.min + vec2(x * s, y * s) };
        p.circle_filled(at(0.69, 0.31), s * 0.11, white);
        p.add(Shape::convex_polygon(vec![at(0.46, 0.81), at(0.65, 0.56), at(0.86, 0.81)], white.gamma_multiply(0.78), Stroke::NONE));
        p.add(Shape::convex_polygon(vec![at(0.14, 0.81), at(0.42, 0.43), at(0.67, 0.81)], white, Stroke::NONE));
    } else {
        p.text(r.center(), egui::Align2::CENTER_CENTER, initials, egui::FontId::proportional(r.width() * 0.42), white);
    }
}

/// Logotipo como imagen (para el icono de la ventana y del menú).
pub fn render_logo(size: u32) -> RgbaImage {
    const SS: u32 = 4;
    let inside_rr = |x: f32, y: f32, x0: f32, y0: f32, w: f32, rad: f32| -> bool {
        let qx = (x - (x0 + w / 2.0)).abs() - (w / 2.0 - rad);
        let qy = (y - (y0 + w / 2.0)).abs() - (w / 2.0 - rad);
        (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) <= rad
    };
    let gap = 0.06;
    let cell = (1.0 - gap * 3.0) / 2.0;
    let mut img = RgbaImage::new(size, size);
    for (x, y, px) in img.enumerate_pixels_mut() {
        let mut acc = [0f32; 4];
        for sy in 0..SS {
            for sx in 0..SS {
                let u = (x as f32 + (sx as f32 + 0.5) / SS as f32) / size as f32;
                let v = (y as f32 + (sy as f32 + 0.5) / SS as f32) / size as f32;
                if !inside_rr(u, v, 0.0, 0.0, 1.0, 0.23) {
                    continue;
                }
                let mut c = [18.0, 19.0, 24.0];
                for (i, t) in TILES.iter().enumerate() {
                    let (cx, cy) = ((i % 2) as f32, (i / 2) as f32);
                    if inside_rr(u, v, gap + cx * (cell + gap), gap + cy * (cell + gap), cell, cell * 0.28) {
                        c = [t[0] as f32, t[1] as f32, t[2] as f32];
                    }
                }
                acc[0] += c[0];
                acc[1] += c[1];
                acc[2] += c[2];
                acc[3] += 1.0;
            }
        }
        let n = (SS * SS) as f32;
        *px = if acc[3] > 0.0 {
            Rgba([(acc[0] / acc[3]) as u8, (acc[1] / acc[3]) as u8, (acc[2] / acc[3]) as u8, (acc[3] / n * 255.0).round() as u8])
        } else {
            Rgba([0, 0, 0, 0])
        };
    }
    img
}

#[cfg(test)]
mod tests {
    #[test]
    fn logo_render() {
        let img = super::render_logo(64);
        assert_eq!(img.get_pixel(0, 0).0[3], 0);
        let tile = img.get_pixel(14, 14).0;
        assert_eq!(&tile[..3], &[59, 130, 246]);
    }
}
