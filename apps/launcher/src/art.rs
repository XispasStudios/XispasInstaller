//! Logotipo del launcher e iconos de las aplicaciones, dibujados en código.

use eframe::egui::{self, vec2, Color32, Painter, Pos2, Rect, Shape, Stroke};
use image::{Rgba, RgbaImage};

/// Color de un tono (0..360) con saturación y luminosidad fijas.
pub fn hue_color(hue: f32, light: f32) -> Color32 {
    egui::ecolor::Hsva::new(hue / 360.0, 0.72, light, 1.0).into()
}

/// Logotipo de Xispa: una X angular formada por dos trazos con los extremos cortados en diagonal.
/// Coordenadas en un cuadrado unidad.
pub const MARK: [[(f32, f32); 4]; 2] = [
    [(0.04, 0.12), (0.36, 0.12), (0.96, 0.88), (0.64, 0.88)],
    [(0.64, 0.12), (0.96, 0.12), (0.36, 0.88), (0.04, 0.88)],
];

/// Dibuja la X de Xispa en `r` con el color `c`.
pub fn paint_mark(p: &Painter, r: Rect, c: Color32) {
    let s = r.width().min(r.height());
    let o = r.center() - vec2(s, s) / 2.0;
    for quad in MARK {
        let pts: Vec<Pos2> = quad.iter().map(|&(x, y)| o + vec2(x * s, y * s)).collect();
        p.add(Shape::convex_polygon(pts, c, Stroke::NONE));
    }
}

/// Insignia de Xispa: cuadrado coral redondeado con la X blanca.
pub fn paint_logo(p: &Painter, r: Rect) {
    p.rect_filled(r, r.width() * 0.26, crate::theme::ACCENT);
    paint_mark(p, r.shrink(r.width() * 0.22), Color32::WHITE);
}

/// Icono de una aplicación: degradado de su tono con sus iniciales.
/// Photocraft usa su propio dibujo (sol y montañas).
pub fn paint_app_icon(p: &Painter, r: Rect, id: &str, hue: f32, initials: &str, dim: bool) {
    let alpha = if dim { 0.45 } else { 1.0 };
    // Brillo suave del color de la app alrededor del icono.
    for k in 1..=6 {
        let g = hue_color(hue, 0.9).gamma_multiply(0.045 * alpha * (7 - k) as f32 / 6.0);
        p.rect_filled(r.expand(k as f32 * 3.0), r.width() * 0.3 + k as f32 * 3.0, g);
    }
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
    } else if id == "illustrate" {
        let s = r.width();
        let at = |x: f32, y: f32| -> Pos2 { r.min + vec2(x * s, y * s) };
        let nib = vec![at(0.5, 0.16), at(0.74, 0.5), at(0.5, 0.84), at(0.26, 0.5)];
        p.add(Shape::closed_line(nib, Stroke::new(s * 0.075, white)));
        p.circle_filled(at(0.5, 0.52), s * 0.07, white);
    } else {
        p.text(r.center(), egui::Align2::CENTER_CENTER, initials, crate::theme::display(r.width() * 0.32), white);
    }
}

fn in_quad(p: (f32, f32), q: &[(f32, f32); 4]) -> bool {
    let mut sign = 0.0f32;
    for i in 0..4 {
        let (a, b) = (q[i], q[(i + 1) % 4]);
        let cross = (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0);
        if cross != 0.0 {
            if sign == 0.0 {
                sign = cross.signum();
            } else if cross.signum() != sign {
                return false;
            }
        }
    }
    true
}

/// Logotipo como imagen (icono de la ventana y del menú): X blanca sobre coral.
pub fn render_logo(size: u32) -> RgbaImage {
    const SS: u32 = 4;
    let inside_rr = |x: f32, y: f32, rad: f32| -> bool {
        let qx = (x - 0.5).abs() - (0.5 - rad);
        let qy = (y - 0.5).abs() - (0.5 - rad);
        (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) <= rad
    };
    let mut img = RgbaImage::new(size, size);
    for (x, y, px) in img.enumerate_pixels_mut() {
        let (mut cov, mut white) = (0.0f32, 0.0f32);
        for sy in 0..SS {
            for sx in 0..SS {
                let u = (x as f32 + (sx as f32 + 0.5) / SS as f32) / size as f32;
                let v = (y as f32 + (sy as f32 + 0.5) / SS as f32) / size as f32;
                if !inside_rr(u, v, 0.26) {
                    continue;
                }
                cov += 1.0;
                // La X ocupa el 56 % central.
                let (mu, mv) = ((u - 0.22) / 0.56, (v - 0.22) / 0.56);
                if MARK.iter().any(|q| in_quad((mu, mv), q)) {
                    white += 1.0;
                }
            }
        }
        let n = (SS * SS) as f32;
        if cov == 0.0 {
            *px = Rgba([0, 0, 0, 0]);
            continue;
        }
        let t = white / cov;
        let c = |bg: f32| (bg * (1.0 - t) + 255.0 * t).round() as u8;
        *px = Rgba([c(255.0), c(106.0), c(61.0), (cov / n * 255.0).round() as u8]);
    }
    img
}

#[cfg(test)]
mod tests {
    #[test]
    fn logo_render() {
        let img = super::render_logo(64);
        assert_eq!(img.get_pixel(0, 0).0[3], 0);
        let centre = img.get_pixel(32, 32).0;
        assert!(centre[0] > 200, "el centro de la X es blanco");
        let side = img.get_pixel(32, 14).0;
        assert_eq!(&side[..3], &[255, 106, 61], "entre los brazos de la X se ve el coral");
    }
}
