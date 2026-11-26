//! Fuentes para el texto: incluidas y del sistema. Mide el texto y lo
//! convierte en contornos para dibujarlo y exportarlo.

use crate::model::{p, Seg, P};
use ab_glyph::{Font, FontArc, OutlineCurve, PxScale, ScaleFont};
use std::path::{Path, PathBuf};

pub struct FontEntry {
    pub name: String,
    pub font: FontArc,
}

pub struct Fonts {
    pub list: Vec<FontEntry>,
}

impl Fonts {
    pub fn load() -> Fonts {
        let mut list = Vec::new();
        let builtin: [(&str, &'static [u8]); 2] = [
            ("Bricolage Grotesque", include_bytes!("../../assets/fonts/BricolageGrotesque-ExtraBold.ttf")),
            ("Bricolage Grotesque SemiBold", include_bytes!("../../assets/fonts/BricolageGrotesque-SemiBold.ttf")),
        ];
        for (name, bytes) in builtin {
            if let Ok(f) = FontArc::try_from_slice(bytes) {
                list.push(FontEntry { name: name.into(), font: f });
            }
        }
        let defs = eframe::egui::FontDefinitions::default();
        if let Some(data) = defs.font_data.get("Ubuntu-Light")
            && let Ok(f) = FontArc::try_from_vec(data.font.to_vec()) {
                list.push(FontEntry { name: "Ubuntu Light".into(), font: f });
            }
        let mut files = Vec::new();
        let mut dirs: Vec<PathBuf> = vec!["/usr/share/fonts".into(), "/usr/local/share/fonts".into()];
        if let Some(home) = std::env::var_os("HOME") {
            dirs.push(Path::new(&home).join(".local/share/fonts"));
        }
        for d in dirs {
            collect(&d, &mut files, 0);
        }
        files.sort();
        for f in files.into_iter().take(400) {
            let Ok(bytes) = std::fs::read(&f) else { continue };
            let Ok(font) = FontArc::try_from_vec(bytes) else { continue };
            let name = f.file_stem().map(|s| s.to_string_lossy().replace(['-', '_'], " ")).unwrap_or_default();
            if !list.iter().any(|e| e.name == name) {
                list.push(FontEntry { name, font });
            }
        }
        Fonts { list }
    }

    /// La fuente con ese nombre o, si no existe, la primera.
    pub fn get(&self, name: &str) -> Option<&FontArc> {
        self.list.iter().find(|e| e.name == name).or_else(|| self.list.first()).map(|e| &e.font)
    }

    pub fn default_name(&self) -> String {
        self.list.first().map(|e| e.name.clone()).unwrap_or_default()
    }

    /// Ancho y alto del texto (varias líneas).
    pub fn measure(&self, font: &str, text: &str, size: f32) -> (f32, f32) {
        let Some(f) = self.get(font) else { return (0.0, 0.0) };
        let sf = f.as_scaled(PxScale::from(size.max(1.0)));
        let line_h = sf.ascent() - sf.descent() + sf.line_gap();
        let mut w: f32 = 0.0;
        let mut lines = 0;
        for line in text.split('\n') {
            lines += 1;
            let mut x = 0.0;
            let mut prev = None;
            for ch in line.chars() {
                let id = f.glyph_id(ch);
                if let Some(pr) = prev {
                    x += sf.kern(pr, id);
                }
                x += sf.h_advance(id);
                prev = Some(id);
            }
            w = w.max(x);
        }
        (w, line_h * lines.max(1) as f32)
    }

    /// Contornos de las letras como tramos, con la esquina superior izquierda en `pos`.
    pub fn outline(&self, font: &str, text: &str, size: f32, pos: P) -> Vec<Seg> {
        let Some(f) = self.get(font) else { return Vec::new() };
        let size = size.max(1.0);
        let sf = f.as_scaled(PxScale::from(size));
        let line_h = sf.ascent() - sf.descent() + sf.line_gap();
        // Las unidades de la fuente se pasan a píxeles con esta escala.
        let k = sf.scale().y / f.height_unscaled();
        let mut segs = Vec::new();
        for (li, line) in text.split('\n').enumerate() {
            let base = pos.y + sf.ascent() + li as f32 * line_h;
            let mut x = pos.x;
            let mut prev = None;
            for ch in line.chars() {
                let id = f.glyph_id(ch);
                if let Some(pr) = prev {
                    x += sf.kern(pr, id);
                }
                prev = Some(id);
                if let Some(outline) = f.outline(id) {
                    let tr = |q: ab_glyph::Point| p(x + q.x * k, base - q.y * k);
                    let mut last: Option<P> = None;
                    for c in &outline.curves {
                        let (a, seg) = match *c {
                            OutlineCurve::Line(a, b) => (tr(a), Seg::Line(tr(b))),
                            OutlineCurve::Quad(a, c1, b) => {
                                let (a, c1, b) = (tr(a), tr(c1), tr(b));
                                (a, Seg::Cubic(a.lerp(c1, 2.0 / 3.0), b.lerp(c1, 2.0 / 3.0), b))
                            }
                            OutlineCurve::Cubic(a, c1, c2, b) => (tr(a), Seg::Cubic(tr(c1), tr(c2), tr(b))),
                        };
                        // Un contorno nuevo empieza donde no continúa el anterior.
                        if last.is_none_or(|l| l.dist(a) > 1e-3) {
                            if last.is_some() {
                                segs.push(Seg::Close);
                            }
                            segs.push(Seg::Move(a));
                        }
                        last = Some(match seg {
                            Seg::Line(b) | Seg::Cubic(_, _, b) => b,
                            _ => a,
                        });
                        segs.push(seg);
                    }
                    if last.is_some() {
                        segs.push(Seg::Close);
                    }
                }
                x += sf.h_advance(id);
            }
        }
        segs
    }

    /// Altura desde arriba hasta la línea base (para exportar a SVG).
    pub fn ascent(&self, font: &str, size: f32) -> f32 {
        self.get(font).map_or(size * 0.8, |f| f.as_scaled(PxScale::from(size.max(1.0))).ascent())
    }
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>, depth: u32) {
    if depth > 5 {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let path = e.path();
        if path.is_dir() {
            collect(&path, out, depth + 1);
        } else if path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("ttf") || e.eq_ignore_ascii_case("otf")) {
            out.push(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measure_and_outline() {
        let f = Fonts::load();
        let name = f.default_name();
        let (w1, h1) = f.measure(&name, "Hola", 40.0);
        let (w2, h2) = f.measure(&name, "Hola\nmundo", 40.0);
        assert!(w1 > 40.0 && h1 > 30.0);
        assert!(w2 >= w1 && h2 > h1 * 1.8);
        let segs = f.outline(&name, "Ho", 40.0, p(0.0, 0.0));
        assert!(segs.iter().filter(|s| matches!(s, Seg::Move(_))).count() >= 3, "H y o tienen varios contornos");
        assert!(f.outline("no existe", "a", 10.0, p(0.0, 0.0)).len() > 1, "usa otra fuente si falta");
    }
}
