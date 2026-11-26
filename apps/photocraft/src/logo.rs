//! Icono de la aplicación, generado por software (sin archivos externos).
//!
//! Diseño: cuadrado redondeado con degradado azul → violeta, un sol y dos
//! montañas blancas.

use image::{Rgba, RgbaImage};

fn inside_triangle(p: (f32, f32), a: (f32, f32), b: (f32, f32), c: (f32, f32)) -> bool {
    let s = |p1: (f32, f32), p2: (f32, f32), p3: (f32, f32)| (p1.0 - p3.0) * (p2.1 - p3.1) - (p2.0 - p3.0) * (p1.1 - p3.1);
    let (d1, d2, d3) = (s(p, a, b), s(p, b, c), s(p, c, a));
    let neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
    let pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
    !(neg && pos)
}

fn inside_rounded(p: (f32, f32), r: f32) -> bool {
    // cuadrado unidad con esquinas de radio r
    let qx = (p.0 - 0.5).abs() - (0.5 - r);
    let qy = (p.1 - 0.5).abs() - (0.5 - r);
    let outside = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
    outside + qx.max(qy).min(0.0) <= r
}

/// Color del logotipo en un punto (coordenadas 0..1), con alfa.
fn sample(p: (f32, f32)) -> [f32; 4] {
    if !inside_rounded(p, 0.23) {
        return [0.0; 4];
    }
    let t = ((p.0 + p.1) / 2.0).clamp(0.0, 1.0);
    let blue = [59.0, 130.0, 246.0];
    let violet = [139.0, 92.0, 246.0];
    let mut c = [0.0; 4];
    for i in 0..3 {
        c[i] = (blue[i] * (1.0 - t) + violet[i] * t) / 255.0;
    }
    c[3] = 1.0;
    let white = |c: &mut [f32; 4], a: f32| {
        for v in c.iter_mut().take(3) {
            *v = *v * (1.0 - a) + a;
        }
    };
    let (sx, sy) = (p.0 - 0.69, p.1 - 0.31);
    if sx * sx + sy * sy <= 0.11 * 0.11 {
        white(&mut c, 1.0);
    }
    if inside_triangle(p, (0.46, 0.81), (0.65, 0.56), (0.86, 0.81)) {
        white(&mut c, 0.78);
    }
    if inside_triangle(p, (0.14, 0.81), (0.42, 0.43), (0.67, 0.81)) {
        white(&mut c, 1.0);
    }
    c
}

/// Renderiza el icono a `size` × `size` píxeles con suavizado 4×4.
pub fn render(size: u32) -> RgbaImage {
    const SS: u32 = 4;
    let mut img = RgbaImage::new(size, size);
    for (x, y, px) in img.enumerate_pixels_mut() {
        let mut acc = [0.0f32; 4];
        for sy in 0..SS {
            for sx in 0..SS {
                let p = (
                    (x as f32 + (sx as f32 + 0.5) / SS as f32) / size as f32,
                    (y as f32 + (sy as f32 + 0.5) / SS as f32) / size as f32,
                );
                let c = sample(p);
                for i in 0..3 {
                    acc[i] += c[i] * c[3];
                }
                acc[3] += c[3];
            }
        }
        let n = (SS * SS) as f32;
        let a = acc[3] / n;
        let un = |v: f32| if acc[3] > 0.0 { (v / acc[3] * 255.0).round().clamp(0.0, 255.0) as u8 } else { 0 };
        *px = Rgba([un(acc[0]), un(acc[1]), un(acc[2]), (a * 255.0).round() as u8]);
    }
    img
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logo_has_transparent_corners_and_white_sun() {
        let img = render(64);
        assert_eq!(img.get_pixel(0, 0).0[3], 0);
        assert_eq!(img.get_pixel(32, 5).0[3], 255);
        let sun = img.get_pixel(44, 20).0;
        assert!(sun[0] > 240 && sun[1] > 240 && sun[2] > 240);
    }
}
