//! Herramienta de texto: fuentes del sistema y dibujo de texto sobre una capa.

use crate::document::IRect;
use ab_glyph::{Font, FontArc, PxScale, ScaleFont};
use image::RgbaImage;
use std::path::{Path, PathBuf};

/// Una fuente disponible para el texto.
#[derive(Clone)]
pub struct FontEntry {
    pub name: String,
    pub font: FontArc,
}

/// Fuentes incluidas en el programa (siempre disponibles) y las del sistema.
pub fn available_fonts() -> Vec<FontEntry> {
    let mut out = Vec::new();
    let defs = eframe::egui::FontDefinitions::default();
    for (key, name) in [("Ubuntu-Light", "Ubuntu Light (incluida)"), ("Hack", "Hack (incluida)")] {
        if let Some(data) = defs.font_data.get(key)
            && let Ok(f) = FontArc::try_from_vec(data.font.to_vec()) {
                out.push(FontEntry { name: name.into(), font: f });
            }
    }
    let mut files = Vec::new();
    let mut dirs: Vec<PathBuf> = vec!["/usr/share/fonts".into(), "/usr/local/share/fonts".into()];
    if let Some(home) = std::env::var_os("HOME") {
        dirs.push(Path::new(&home).join(".local/share/fonts"));
        dirs.push(Path::new(&home).join(".fonts"));
    }
    for d in dirs {
        collect_fonts(&d, &mut files, 0);
    }
    files.sort();
    files.dedup();
    for f in files.into_iter().take(400) {
        let Ok(bytes) = std::fs::read(&f) else { continue };
        let Ok(font) = FontArc::try_from_vec(bytes) else { continue };
        let name = f.file_stem().map(|s| s.to_string_lossy().replace(['-', '_'], " ")).unwrap_or_default();
        out.push(FontEntry { name, font });
    }
    out
}

fn collect_fonts(dir: &Path, out: &mut Vec<PathBuf>, depth: u32) {
    if depth > 5 {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            collect_fonts(&p, out, depth + 1);
        } else if p.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("ttf") || e.eq_ignore_ascii_case("otf")) {
            out.push(p);
        }
    }
}

/// Dibuja `text` (admite varias líneas) con la esquina superior izquierda en
/// `pos`. Devuelve la zona modificada.
pub fn draw(img: &mut RgbaImage, font: &FontArc, text: &str, size: f32, color: [u8; 4], pos: (f32, f32), clip: IRect) -> IRect {
    let (w, h) = img.dimensions();
    let scale = PxScale::from(size.max(1.0));
    let sf = font.as_scaled(scale);
    let line_h = sf.ascent() - sf.descent() + sf.line_gap();
    let col = [color[0] as f32 / 255.0, color[1] as f32 / 255.0, color[2] as f32 / 255.0];
    let alpha = color[3] as f32 / 255.0;
    let mut dirty: Option<IRect> = None;
    for (li, line) in text.lines().enumerate() {
        let baseline = pos.1 + sf.ascent() + li as f32 * line_h;
        let mut x = pos.0;
        let mut prev = None;
        for ch in line.chars() {
            let id = font.glyph_id(ch);
            if let Some(p) = prev {
                x += sf.kern(p, id);
            }
            let glyph = id.with_scale_and_position(scale, ab_glyph::point(x, baseline));
            x += sf.h_advance(id);
            prev = Some(id);
            let Some(outline) = font.outline_glyph(glyph) else { continue };
            let b = outline.px_bounds();
            outline.draw(|gx, gy, cov| {
                let px = b.min.x as i64 + gx as i64;
                let py = b.min.y as i64 + gy as i64;
                if px < 0 || py < 0 || px >= w as i64 || py >= h as i64 || cov <= 0.0 {
                    return;
                }
                let (px, py) = (px as u32, py as u32);
                if !clip.contains(px, py) {
                    return;
                }
                crate::paint::blend_px(&mut img.get_pixel_mut(px, py).0, col, cov.min(1.0) * alpha);
            });
            let r = IRect::clamped(b.min.x.floor() as i64, b.min.y.floor() as i64, b.max.x.ceil() as i64 + 1, b.max.y.ceil() as i64 + 1, w, h);
            if !r.is_empty() {
                dirty = Some(dirty.map_or(r, |d| d.union(r)));
            }
        }
    }
    dirty.unwrap_or(IRect { x0: 0, y0: 0, x1: 0, y1: 0 })
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    #[test]
    fn draws_text_with_builtin_font() {
        let fonts = available_fonts();
        assert!(fonts.len() >= 2, "las fuentes incluidas siempre existen");
        let mut img = RgbaImage::from_pixel(200, 60, Rgba([0, 0, 0, 0]));
        let r = draw(&mut img, &fonts[0].font, "Hola\nXispa", 24.0, [255, 0, 0, 255], (5.0, 5.0), IRect::full(200, 60));
        assert!(!r.is_empty());
        let painted = img.pixels().filter(|p| p[3] > 128).count();
        assert!(painted > 100, "{painted} píxeles pintados");
        assert!(r.y1 > 30, "la segunda línea va debajo");
    }
}
