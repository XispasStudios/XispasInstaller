//! Herramientas que pintan sobre una capa.

use crate::document::IRect;
use image::RgbaImage;

#[derive(Clone, Copy, Debug)]
pub struct Brush {
    /// Radio en píxeles.
    pub radius: f32,
    /// 0 = muy suave, 1 = borde duro.
    pub hardness: f32,
    /// Intensidad de cada toque (0..1).
    pub flow: f32,
    pub color: [u8; 4],
    pub erase: bool,
}

#[inline]
fn falloff(dist: f32, radius: f32, hardness: f32) -> f32 {
    if dist >= radius {
        return 0.0;
    }
    let inner = radius * hardness.clamp(0.0, 0.99);
    if dist <= inner {
        return 1.0;
    }
    let t = 1.0 - (dist - inner) / (radius - inner);
    t * t * (3.0 - 2.0 * t)
}

/// Pinta `src` (0..1, sin premultiplicar) con alfa `a` encima del píxel.
#[inline]
fn blend_over(px: &mut [u8; 4], src: [f32; 3], a: f32) {
    let da = px[3] as f32 / 255.0;
    let out_a = a + da * (1.0 - a);
    if out_a <= 0.0 {
        *px = [0, 0, 0, 0];
        return;
    }
    for c in 0..3 {
        let dc = px[c] as f32 / 255.0;
        let v = (src[c] * a + dc * da * (1.0 - a)) / out_a;
        px[c] = (v * 255.0).round().clamp(0.0, 255.0) as u8;
    }
    px[3] = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
}

/// Un toque del pincel centrado en (cx, cy). Devuelve la zona modificada.
pub fn stamp(img: &mut RgbaImage, cx: f32, cy: f32, b: &Brush, clip: IRect) -> IRect {
    let (w, h) = img.dimensions();
    let r = b.radius.max(0.5);
    let rect = IRect::clamped(
        (cx - r).floor() as i64,
        (cy - r).floor() as i64,
        (cx + r).ceil() as i64 + 1,
        (cy + r).ceil() as i64 + 1,
        w,
        h,
    )
    .intersect(clip);
    let col = [b.color[0] as f32 / 255.0, b.color[1] as f32 / 255.0, b.color[2] as f32 / 255.0];
    let strength = b.flow.clamp(0.0, 1.0) * b.color[3] as f32 / 255.0;
    for y in rect.y0..rect.y1 {
        for x in rect.x0..rect.x1 {
            let dx = x as f32 + 0.5 - cx;
            let dy = y as f32 + 0.5 - cy;
            let a = falloff((dx * dx + dy * dy).sqrt(), r, b.hardness) * strength;
            if a <= 0.0 {
                continue;
            }
            let px = &mut img.get_pixel_mut(x, y).0;
            if b.erase {
                let na = px[3] as f32 * (1.0 - a);
                px[3] = na.round() as u8;
            } else {
                blend_over(px, col, a);
            }
        }
    }
    rect
}

/// Trazo continuo entre dos puntos (sin repetir el toque inicial).
pub fn stroke(img: &mut RgbaImage, from: (f32, f32), to: (f32, f32), b: &Brush, clip: IRect) -> Option<IRect> {
    let dx = to.0 - from.0;
    let dy = to.1 - from.1;
    let dist = (dx * dx + dy * dy).sqrt();
    let spacing = (b.radius * 0.25).max(0.5);
    let steps = (dist / spacing).ceil() as usize;
    let mut dirty: Option<IRect> = None;
    for i in 1..=steps {
        let t = i as f32 / steps as f32;
        let r = stamp(img, from.0 + dx * t, from.1 + dy * t, b, clip);
        dirty = Some(dirty.map_or(r, |d| d.union(r)));
    }
    dirty
}

/// Relleno por inundación con tolerancia (0..255) desde (x, y).
pub fn flood_fill(img: &mut RgbaImage, x: u32, y: u32, color: [u8; 4], tolerance: u8, clip: IRect) -> Option<IRect> {
    let (w, h) = img.dimensions();
    if x >= w || y >= h || !clip.contains(x, y) {
        return None;
    }
    let target = img.get_pixel(x, y).0;
    if target == color {
        return None;
    }
    let matches = |p: [u8; 4]| -> bool {
        (0..4).all(|c| (p[c] as i16 - target[c] as i16).unsigned_abs() <= tolerance as u16)
    };
    let mut visited = vec![false; (w * h) as usize];
    let mut stack = vec![(x, y)];
    let (mut x0, mut y0, mut x1, mut y1) = (x, y, x, y);
    while let Some((px, py)) = stack.pop() {
        let idx = (py * w + px) as usize;
        if visited[idx] || !clip.contains(px, py) || !matches(img.get_pixel(px, py).0) {
            continue;
        }
        visited[idx] = true;
        img.put_pixel(px, py, image::Rgba(color));
        x0 = x0.min(px);
        y0 = y0.min(py);
        x1 = x1.max(px);
        y1 = y1.max(py);
        if px > 0 {
            stack.push((px - 1, py));
        }
        if px + 1 < w {
            stack.push((px + 1, py));
        }
        if py > 0 {
            stack.push((px, py - 1));
        }
        if py + 1 < h {
            stack.push((px, py + 1));
        }
    }
    Some(IRect { x0, y0, x1: x1 + 1, y1: y1 + 1 })
}

/// Degradado lineal de `c0` (en `a`) a `c1` (en `b`) encima de toda la capa.
pub fn linear_gradient(img: &mut RgbaImage, a: (f32, f32), b: (f32, f32), c0: [u8; 4], c1: [u8; 4], clip: IRect) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len2 = (dx * dx + dy * dy).max(1e-6);
    for (x, y, p) in img.enumerate_pixels_mut() {
        if !clip.contains(x, y) {
            continue;
        }
        let t = (((x as f32 + 0.5 - a.0) * dx + (y as f32 + 0.5 - a.1) * dy) / len2).clamp(0.0, 1.0);
        let mix = |i: usize| c0[i] as f32 / 255.0 * (1.0 - t) + c1[i] as f32 / 255.0 * t;
        let alpha = mix(3);
        blend_over(&mut p.0, [mix(0), mix(1), mix(2)], alpha);
    }
}

/// Rectángulo o elipse (relleno o solo contorno de `stroke` px) dentro de `r`.
pub fn shape(img: &mut RgbaImage, r: IRect, ellipse: bool, stroke: Option<f32>, color: [u8; 4], clip: IRect) -> IRect {
    let area = r.intersect(clip);
    let col = [color[0] as f32 / 255.0, color[1] as f32 / 255.0, color[2] as f32 / 255.0];
    let alpha = color[3] as f32 / 255.0;
    let (cx, cy) = ((r.x0 + r.x1) as f32 / 2.0, (r.y0 + r.y1) as f32 / 2.0);
    let (rx, ry) = ((r.width() as f32 / 2.0).max(0.5), (r.height() as f32 / 2.0).max(0.5));
    for y in area.y0..area.y1 {
        for x in area.x0..area.x1 {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            // cobertura con borde suavizado de 1 px
            let inside = |shrink: f32| -> f32 {
                if ellipse {
                    let (ax, ay) = ((rx - shrink).max(0.01), (ry - shrink).max(0.01));
                    let d = (((px - cx) / ax).powi(2) + ((py - cy) / ay).powi(2)).sqrt();
                    ((1.0 - d) * ax.min(ay) + 0.5).clamp(0.0, 1.0)
                } else {
                    let dx = (rx - shrink) - (px - cx).abs();
                    let dy = (ry - shrink) - (py - cy).abs();
                    (dx.min(dy) + 0.5).clamp(0.0, 1.0)
                }
            };
            let cov = match stroke {
                Some(t) => inside(0.0) * (1.0 - inside(t)),
                None => inside(0.0),
            };
            if cov > 0.0 {
                blend_over(&mut img.get_pixel_mut(x, y).0, col, cov * alpha);
            }
        }
    }
    area
}

/// Desplaza el contenido de la capa (`dx`, `dy`) px; lo que sale se pierde.
/// Con `area` solo se mueve esa zona y su hueco queda transparente.
pub fn shift(original: &RgbaImage, dx: i64, dy: i64, area: Option<IRect>) -> RgbaImage {
    let (w, h) = original.dimensions();
    let src = area.unwrap_or(IRect::full(w, h));
    let mut out = original.clone();
    for y in src.y0..src.y1 {
        for x in src.x0..src.x1 {
            out.put_pixel(x, y, image::Rgba([0, 0, 0, 0]));
        }
    }
    for y in src.y0..src.y1 {
        for x in src.x0..src.x1 {
            let (nx, ny) = (x as i64 + dx, y as i64 + dy);
            if nx >= 0 && ny >= 0 && nx < w as i64 && ny < h as i64 {
                let p = *original.get_pixel(x, y);
                if area.is_some() {
                    blend_over(&mut out.get_pixel_mut(nx as u32, ny as u32).0, [p[0] as f32 / 255.0, p[1] as f32 / 255.0, p[2] as f32 / 255.0], p[3] as f32 / 255.0);
                } else {
                    out.put_pixel(nx as u32, ny as u32, p);
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    fn brush(erase: bool) -> Brush {
        Brush { radius: 3.0, hardness: 1.0, flow: 1.0, color: [255, 0, 0, 255], erase }
    }

    #[test]
    fn stamp_paints_center_only() {
        let mut img = RgbaImage::from_pixel(20, 20, Rgba([0, 0, 0, 0]));
        let r = stamp(&mut img, 10.0, 10.0, &brush(false), IRect::full(20, 20));
        assert_eq!(img.get_pixel(10, 10).0, [255, 0, 0, 255]);
        assert_eq!(img.get_pixel(0, 0).0, [0, 0, 0, 0]);
        assert!(r.x0 <= 10 && r.x1 > 10);
    }

    #[test]
    fn eraser_clears_alpha() {
        let mut img = RgbaImage::from_pixel(20, 20, Rgba([9, 9, 9, 255]));
        stamp(&mut img, 5.0, 5.0, &brush(true), IRect::full(20, 20));
        assert_eq!(img.get_pixel(5, 5).0[3], 0);
        assert_eq!(img.get_pixel(15, 15).0[3], 255);
    }

    #[test]
    fn stroke_connects_points() {
        let mut img = RgbaImage::from_pixel(40, 10, Rgba([0, 0, 0, 0]));
        stroke(&mut img, (2.0, 5.0), (37.0, 5.0), &brush(false), IRect::full(40, 10));
        assert!((2..37).all(|x| img.get_pixel(x, 5).0[3] == 255));
    }

    #[test]
    fn flood_fill_stays_inside_border() {
        let mut img = RgbaImage::from_pixel(10, 10, Rgba([255, 255, 255, 255]));
        for i in 0..10 {
            img.put_pixel(5, i, Rgba([0, 0, 0, 255]));
        }
        let r = flood_fill(&mut img, 1, 1, [0, 255, 0, 255], 10, IRect::full(10, 10)).unwrap();
        assert_eq!(img.get_pixel(0, 9).0, [0, 255, 0, 255]);
        assert_eq!(img.get_pixel(7, 7).0, [255, 255, 255, 255]);
        assert_eq!(r, IRect { x0: 0, y0: 0, x1: 5, y1: 10 });
    }

    #[test]
    fn gradient_goes_from_c0_to_c1() {
        let mut img = RgbaImage::from_pixel(11, 1, Rgba([0, 0, 0, 0]));
        linear_gradient(&mut img, (0.0, 0.0), (11.0, 0.0), [0, 0, 0, 255], [255, 255, 255, 255], IRect::full(11, 1));
        assert!(img.get_pixel(0, 0).0[0] < 20);
        assert!(img.get_pixel(10, 0).0[0] > 235);
    }

    #[test]
    fn selection_clips_painting() {
        let mut img = RgbaImage::from_pixel(20, 20, Rgba([0, 0, 0, 0]));
        let clip = IRect { x0: 0, y0: 0, x1: 10, y1: 20 };
        stroke(&mut img, (2.0, 5.0), (18.0, 5.0), &brush(false), clip);
        assert_eq!(img.get_pixel(8, 5).0[3], 255);
        assert_eq!(img.get_pixel(12, 5).0[3], 0);
    }

    #[test]
    fn shapes_fill_and_outline() {
        let mut img = RgbaImage::from_pixel(20, 20, Rgba([0, 0, 0, 0]));
        let r = IRect { x0: 2, y0: 2, x1: 18, y1: 18 };
        shape(&mut img, r, false, Some(2.0), [255, 0, 0, 255], IRect::full(20, 20));
        assert_eq!(img.get_pixel(2, 10).0[3], 255);
        assert_eq!(img.get_pixel(10, 10).0[3], 0);
        shape(&mut img, r, true, None, [0, 0, 255, 255], IRect::full(20, 20));
        assert_eq!(img.get_pixel(10, 10).0, [0, 0, 255, 255]);
        assert_eq!(img.get_pixel(2, 2).0[2], 0);
    }

    #[test]
    fn shift_moves_content() {
        let mut img = RgbaImage::from_pixel(5, 5, Rgba([0, 0, 0, 0]));
        img.put_pixel(1, 1, Rgba([9, 9, 9, 255]));
        let out = shift(&img, 2, 1, None);
        assert_eq!(out.get_pixel(3, 2).0, [9, 9, 9, 255]);
        assert_eq!(out.get_pixel(1, 1).0[3], 0);
    }
}
