//! Logotipo de Kcodosz Hub: una «K» blanca sobre coral.

use eframe::egui::{self, Color32, Painter, Pos2, Rect, Shape, Stroke};
use image::{Rgba, RgbaImage};

/// Piezas de la K en un cuadrado unidad.
const K: [[(f32, f32); 4]; 3] = [
    [(0.27, 0.22), (0.41, 0.22), (0.41, 0.78), (0.27, 0.78)],
    [(0.39, 0.53), (0.62, 0.22), (0.78, 0.22), (0.47, 0.62)],
    [(0.44, 0.46), (0.78, 0.78), (0.61, 0.78), (0.38, 0.56)],
];

pub fn paint(p: &Painter, r: Rect) {
    p.rect_filled(r, r.width() * 0.26, crate::theme::ACCENT);
    for q in K {
        let pts: Vec<Pos2> = q
            .iter()
            .map(|&(x, y)| r.min + egui::vec2(x * r.width(), y * r.height()))
            .collect();
        p.add(Shape::convex_polygon(pts, Color32::WHITE, Stroke::NONE));
    }
}

fn in_quad(q: (f32, f32), pts: &[(f32, f32); 4]) -> bool {
    let mut inside = false;
    for i in 0..4 {
        let (a, b) = (pts[i], pts[(i + 1) % 4]);
        if (a.1 > q.1) != (b.1 > q.1) && q.0 < a.0 + (q.1 - a.1) / (b.1 - a.1) * (b.0 - a.0) {
            inside = !inside;
        }
    }
    inside
}

pub fn render(size: u32) -> RgbaImage {
    const SS: u32 = 4;
    let mut img = RgbaImage::new(size, size);
    for (x, y, px) in img.enumerate_pixels_mut() {
        let (mut cov, mut white) = (0.0f32, 0.0f32);
        for sy in 0..SS {
            for sx in 0..SS {
                let u = (x as f32 + (sx as f32 + 0.5) / SS as f32) / size as f32;
                let v = (y as f32 + (sy as f32 + 0.5) / SS as f32) / size as f32;
                let r = 0.26;
                let qx = (u - 0.5).abs() - (0.5 - r);
                let qy = (v - 0.5).abs() - (0.5 - r);
                if (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) > r {
                    continue;
                }
                cov += 1.0;
                if K.iter().any(|q| in_quad((u, v), q)) {
                    white += 1.0;
                }
            }
        }
        if cov == 0.0 {
            *px = Rgba([0, 0, 0, 0]);
            continue;
        }
        let t = white / cov;
        let c = |bg: f32| (bg * (1.0 - t) + 255.0 * t).round() as u8;
        *px = Rgba([
            c(255.0),
            c(106.0),
            c(61.0),
            (cov / (SS * SS) as f32 * 255.0).round() as u8,
        ]);
    }
    img
}

#[cfg(test)]
mod tests {
    #[test]
    fn logo() {
        let img = super::render(64);
        assert_eq!(img.get_pixel(0, 0).0[3], 0);
        assert_eq!(
            img.get_pixel(22, 32).0,
            [255, 255, 255, 255],
            "el palo de la K es blanco"
        );
        assert_eq!(
            &img.get_pixel(54, 32).0[..3],
            &[255, 106, 61],
            "a la derecha se ve el coral"
        );
    }
}
