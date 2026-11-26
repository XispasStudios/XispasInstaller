//! Selecciones de cualquier forma: rectángulo, elipse, lazo y varita mágica.
//!
//! Una selección es una máscara (0 = fuera, 255 = dentro, valores intermedios
//! para bordes suaves) del tamaño del lienzo, más el rectángulo que la contiene.

use crate::document::IRect;
use image::{GrayImage, Luma, RgbaImage};

#[derive(Clone, Debug, PartialEq)]
pub struct Selection {
    pub bounds: IRect,
    pub mask: GrayImage,
}

impl Selection {
    /// Crea la selección a partir de una máscara; `None` si está vacía.
    pub fn from_mask(mask: GrayImage) -> Option<Selection> {
        let (w, h) = mask.dimensions();
        let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
        for (x, y, p) in mask.enumerate_pixels() {
            if p[0] > 0 {
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x + 1);
                y1 = y1.max(y + 1);
            }
        }
        (x1 > x0 && y1 > y0).then_some(Selection { bounds: IRect { x0, y0, x1, y1 }, mask })
    }

    pub fn rect(r: IRect, w: u32, h: u32) -> Option<Selection> {
        let r = r.intersect(IRect::full(w, h));
        if r.is_empty() {
            return None;
        }
        let mut mask = GrayImage::new(w, h);
        for y in r.y0..r.y1 {
            for x in r.x0..r.x1 {
                mask.put_pixel(x, y, Luma([255]));
            }
        }
        Some(Selection { bounds: r, mask })
    }

    /// Elipse inscrita en `r`, con borde suavizado.
    pub fn ellipse(r: IRect, w: u32, h: u32) -> Option<Selection> {
        if r.is_empty() {
            return None;
        }
        let mut mask = GrayImage::new(w, h);
        let (cx, cy) = ((r.x0 + r.x1) as f32 / 2.0, (r.y0 + r.y1) as f32 / 2.0);
        let (rx, ry) = (r.width() as f32 / 2.0, r.height() as f32 / 2.0);
        let area = r.intersect(IRect::full(w, h));
        for y in area.y0..area.y1 {
            for x in area.x0..area.x1 {
                let dx = (x as f32 + 0.5 - cx) / rx;
                let dy = (y as f32 + 0.5 - cy) / ry;
                let d = (dx * dx + dy * dy).sqrt();
                let cov = ((1.0 - d) * rx.min(ry) + 0.5).clamp(0.0, 1.0);
                mask.put_pixel(x, y, Luma([(cov * 255.0).round() as u8]));
            }
        }
        Selection::from_mask(mask)
    }

    /// Polígono cerrado (lazo) con relleno par-impar y suavizado 4×.
    pub fn polygon(pts: &[(f32, f32)], w: u32, h: u32) -> Option<Selection> {
        if pts.len() < 3 {
            return None;
        }
        let min_x = pts.iter().map(|p| p.0).fold(f32::MAX, f32::min).floor().max(0.0) as u32;
        let max_x = (pts.iter().map(|p| p.0).fold(f32::MIN, f32::max).ceil().max(0.0) as u32).min(w);
        let min_y = pts.iter().map(|p| p.1).fold(f32::MAX, f32::min).floor().max(0.0) as u32;
        let max_y = (pts.iter().map(|p| p.1).fold(f32::MIN, f32::max).ceil().max(0.0) as u32).min(h);
        let mut mask = GrayImage::new(w, h);
        const SUB: u32 = 4;
        let mut xs: Vec<f32> = Vec::new();
        for y in min_y..max_y {
            let mut row = vec![0u32; (max_x.saturating_sub(min_x)) as usize];
            for s in 0..SUB {
                let sy = y as f32 + (s as f32 + 0.5) / SUB as f32;
                xs.clear();
                for i in 0..pts.len() {
                    let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
                    if (a.1 <= sy && b.1 > sy) || (b.1 <= sy && a.1 > sy) {
                        xs.push(a.0 + (sy - a.1) / (b.1 - a.1) * (b.0 - a.0));
                    }
                }
                xs.sort_by(|a, b| a.total_cmp(b));
                for pair in xs.chunks_exact(2) {
                    for (i, cell) in row.iter_mut().enumerate() {
                        let x = (min_x as usize + i) as f32;
                        // cobertura horizontal de este píxel en el tramo
                        let cov = (pair[1].min(x + 1.0) - pair[0].max(x)).clamp(0.0, 1.0);
                        *cell += (cov * 255.0 / SUB as f32).round() as u32;
                    }
                }
            }
            for (i, v) in row.iter().enumerate() {
                if *v > 0 {
                    mask.put_pixel(min_x + i as u32, y, Luma([(*v).min(255) as u8]));
                }
            }
        }
        Selection::from_mask(mask)
    }

    /// Varita mágica: píxeles contiguos de color parecido al del punto (x, y).
    pub fn magic_wand(img: &RgbaImage, x: u32, y: u32, tolerance: u8, contiguous: bool) -> Option<Selection> {
        let (w, h) = img.dimensions();
        if x >= w || y >= h {
            return None;
        }
        let target = img.get_pixel(x, y).0;
        let near = |p: [u8; 4]| (0..4).all(|c| (p[c] as i16 - target[c] as i16).unsigned_abs() <= tolerance as u16);
        let mut mask = GrayImage::new(w, h);
        if contiguous {
            let mut stack = vec![(x, y)];
            while let Some((px, py)) = stack.pop() {
                if mask.get_pixel(px, py)[0] != 0 || !near(img.get_pixel(px, py).0) {
                    continue;
                }
                mask.put_pixel(px, py, Luma([255]));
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
        } else {
            for (px, py, p) in img.enumerate_pixels() {
                if near(p.0) {
                    mask.put_pixel(px, py, Luma([255]));
                }
            }
        }
        Selection::from_mask(mask)
    }

    #[inline]
    pub fn alpha(&self, x: u32, y: u32) -> u8 {
        if self.bounds.contains(x, y) {
            self.mask.get_pixel(x, y)[0]
        } else {
            0
        }
    }

    pub fn dimensions(&self) -> (u32, u32) {
        self.mask.dimensions()
    }

    /// Todo lo que no estaba seleccionado.
    pub fn inverted(&self) -> Option<Selection> {
        let mut m = self.mask.clone();
        for p in m.pixels_mut() {
            p[0] = 255 - p[0];
        }
        Selection::from_mask(m)
    }

    /// Unión (`add`) o resta (`!add`) con otra selección.
    pub fn combine(&self, other: &Selection, add: bool) -> Option<Selection> {
        let mut m = self.mask.clone();
        for (p, o) in m.pixels_mut().zip(other.mask.pixels()) {
            p[0] = if add { p[0].max(o[0]) } else { p[0].min(255 - o[0]) };
        }
        Selection::from_mask(m)
    }

    pub fn translated(&self, dx: i64, dy: i64) -> Option<Selection> {
        let (w, h) = self.mask.dimensions();
        let mut m = GrayImage::new(w, h);
        let b = self.bounds;
        for y in b.y0..b.y1 {
            for x in b.x0..b.x1 {
                let (nx, ny) = (x as i64 + dx, y as i64 + dy);
                if nx >= 0 && ny >= 0 && nx < w as i64 && ny < h as i64 {
                    m.put_pixel(nx as u32, ny as u32, *self.mask.get_pixel(x, y));
                }
            }
        }
        Selection::from_mask(m)
    }

    /// Mezcla `edited` con `original` según la máscara: fuera de la selección
    /// se recupera el original, en el borde se mezclan.
    pub fn apply(&self, original: &RgbaImage, edited: &mut RgbaImage, area: IRect) {
        if original.dimensions() != edited.dimensions() || self.mask.dimensions() != edited.dimensions() {
            return;
        }
        let area = area.intersect(IRect::full(edited.width(), edited.height()));
        for y in area.y0..area.y1 {
            for x in area.x0..area.x1 {
                let m = self.alpha(x, y);
                if m == 255 {
                    continue;
                }
                let o = original.get_pixel(x, y).0;
                let e = edited.get_pixel_mut(x, y);
                if m == 0 {
                    e.0 = o;
                } else {
                    let t = m as f32 / 255.0;
                    for (v, &ov) in e.0.iter_mut().zip(o.iter()) {
                        *v = (ov as f32 * (1.0 - t) + *v as f32 * t).round() as u8;
                    }
                }
            }
        }
    }

    /// Bordes de la selección (entre píxeles dentro y fuera), en coordenadas
    /// de píxel, unidos en segmentos horizontales y verticales.
    pub fn outline(&self) -> Vec<[(u32, u32); 2]> {
        let inside = |x: i64, y: i64| x >= 0 && y >= 0 && self.alpha(x as u32, y as u32) >= 128;
        let b = self.bounds;
        let mut segs = Vec::new();
        // horizontales: entre la fila y-1 y la y
        for y in b.y0..=b.y1 {
            let mut start: Option<u32> = None;
            for x in b.x0..=b.x1 {
                let edge = x < b.x1 && inside(x as i64, y as i64) != inside(x as i64, y as i64 - 1);
                match (edge, start) {
                    (true, None) => start = Some(x),
                    (false, Some(s)) => {
                        segs.push([(s, y), (x, y)]);
                        start = None;
                    }
                    _ => {}
                }
            }
        }
        for x in b.x0..=b.x1 {
            let mut start: Option<u32> = None;
            for y in b.y0..=b.y1 {
                let edge = y < b.y1 && inside(x as i64, y as i64) != inside(x as i64 - 1, y as i64);
                match (edge, start) {
                    (true, None) => start = Some(y),
                    (false, Some(s)) => {
                        segs.push([(x, s), (x, y)]);
                        start = None;
                    }
                    _ => {}
                }
            }
        }
        segs
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    #[test]
    fn rect_and_ellipse() {
        let r = Selection::rect(IRect { x0: 2, y0: 2, x1: 6, y1: 5 }, 10, 10).unwrap();
        assert_eq!(r.alpha(3, 3), 255);
        assert_eq!(r.alpha(7, 7), 0);
        assert_eq!(r.outline().len(), 4);
        let e = Selection::ellipse(IRect { x0: 0, y0: 0, x1: 20, y1: 20 }, 20, 20).unwrap();
        assert_eq!(e.alpha(10, 10), 255);
        assert_eq!(e.alpha(0, 0), 0);
    }

    #[test]
    fn lasso_triangle() {
        let s = Selection::polygon(&[(0.0, 0.0), (20.0, 0.0), (0.0, 20.0)], 20, 20).unwrap();
        assert_eq!(s.alpha(2, 2), 255);
        assert_eq!(s.alpha(18, 18), 0);
        assert!(Selection::polygon(&[(1.0, 1.0), (2.0, 2.0)], 5, 5).is_none());
    }

    #[test]
    fn magic_wand_contiguous_and_global() {
        let mut img = RgbaImage::from_pixel(10, 4, Rgba([255, 255, 255, 255]));
        for y in 0..4 {
            img.put_pixel(5, y, Rgba([0, 0, 0, 255]));
        }
        let c = Selection::magic_wand(&img, 1, 1, 10, true).unwrap();
        assert_eq!((c.alpha(4, 0), c.alpha(7, 0)), (255, 0));
        let g = Selection::magic_wand(&img, 1, 1, 10, false).unwrap();
        assert_eq!((g.alpha(7, 0), g.alpha(5, 0)), (255, 0));
    }

    #[test]
    fn invert_combine_translate_apply() {
        let a = Selection::rect(IRect { x0: 0, y0: 0, x1: 5, y1: 10 }, 10, 10).unwrap();
        let inv = a.inverted().unwrap();
        assert_eq!((inv.alpha(2, 2), inv.alpha(7, 2)), (0, 255));
        let b = Selection::rect(IRect { x0: 5, y0: 0, x1: 10, y1: 10 }, 10, 10).unwrap();
        assert_eq!(a.combine(&b, true).unwrap().bounds, IRect::full(10, 10));
        assert!(a.combine(&a, false).is_none());
        let t = a.translated(3, 0).unwrap();
        assert_eq!((t.alpha(1, 1), t.alpha(6, 1)), (0, 255));

        let orig = RgbaImage::from_pixel(10, 10, Rgba([0, 0, 0, 255]));
        let mut ed = RgbaImage::from_pixel(10, 10, Rgba([255, 0, 0, 255]));
        a.apply(&orig, &mut ed, IRect::full(10, 10));
        assert_eq!(ed.get_pixel(2, 2).0, [255, 0, 0, 255]);
        assert_eq!(ed.get_pixel(8, 2).0, [0, 0, 0, 255]);
    }
}
