//! Icono de la aplicación, generado por software: plumilla blanca sobre naranja.

use image::{Rgba, RgbaImage};

fn in_poly(q: (f32, f32), pts: &[(f32, f32)]) -> bool {
    let mut inside = false;
    for i in 0..pts.len() {
        let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
        if (a.1 > q.1) != (b.1 > q.1) && q.0 < a.0 + (q.1 - a.1) / (b.1 - a.1) * (b.0 - a.0) {
            inside = !inside;
        }
    }
    inside
}

fn sample(u: f32, v: f32) -> Option<[f32; 3]> {
    let r = 0.26;
    let qx = (u - 0.5).abs() - (0.5 - r);
    let qy = (v - 0.5).abs() - (0.5 - r);
    if (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) > r {
        return None;
    }
    let t = (u + v) / 2.0;
    let mut c = [236.0 - 30.0 * t, 140.0 - 40.0 * t, 60.0 - 20.0 * t];
    let outer = [(0.5, 0.15), (0.75, 0.5), (0.5, 0.85), (0.25, 0.5)];
    let inner = [(0.5, 0.25), (0.67, 0.5), (0.5, 0.75), (0.33, 0.5)];
    let dot = ((u - 0.5).powi(2) + (v - 0.53).powi(2)).sqrt() < 0.065;
    if (in_poly((u, v), &outer) && !in_poly((u, v), &inner)) || dot {
        c = [255.0, 255.0, 255.0];
    }
    Some(c)
}

pub fn render(size: u32) -> RgbaImage {
    const SS: u32 = 4;
    let mut img = RgbaImage::new(size, size);
    for (x, y, px) in img.enumerate_pixels_mut() {
        let (mut acc, mut n) = ([0f32; 3], 0.0);
        for sy in 0..SS {
            for sx in 0..SS {
                let u = (x as f32 + (sx as f32 + 0.5) / SS as f32) / size as f32;
                let v = (y as f32 + (sy as f32 + 0.5) / SS as f32) / size as f32;
                if let Some(c) = sample(u, v) {
                    for i in 0..3 {
                        acc[i] += c[i];
                    }
                    n += 1.0;
                }
            }
        }
        *px = if n > 0.0 {
            Rgba([(acc[0] / n) as u8, (acc[1] / n) as u8, (acc[2] / n) as u8, (n / (SS * SS) as f32 * 255.0).round() as u8])
        } else {
            Rgba([0, 0, 0, 0])
        };
    }
    img
}

#[cfg(test)]
mod tests {
    #[test]
    fn logo() {
        let img = super::render(64);
        assert_eq!(img.get_pixel(0, 0).0[3], 0);
        assert!(img.get_pixel(32, 34).0[1] > 240, "el punto central es blanco");
        assert!(img.get_pixel(32, 24).0[2] < 120, "dentro de la plumilla se ve el naranja");
    }
}
