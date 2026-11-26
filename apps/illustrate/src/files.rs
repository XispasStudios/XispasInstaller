//! Archivos: proyectos .xvec (JSON), exportar a SVG y a PNG.

use crate::fonts::Fonts;
use crate::model::{Color, Document, Kind, Seg};
use serde::{Deserialize, Serialize};
use std::fmt::Write as _;
use std::path::Path;

const FORMAT: &str = "xispa-illustrate";
const VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
struct FileV1 {
    format: String,
    version: u32,
    document: Document,
}

pub fn is_project(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("xvec"))
}

pub fn save(doc: &Document, path: &Path) -> Result<(), String> {
    let f = FileV1 { format: FORMAT.into(), version: VERSION, document: doc.clone() };
    let json = serde_json::to_string_pretty(&f).map_err(|e| format!("No se pudo preparar el archivo: {e}"))?;
    let tmp = path.with_extension("xvec.tmp");
    std::fs::write(&tmp, json).map_err(|e| format!("No se pudo guardar: {e}"))?;
    std::fs::rename(&tmp, path).map_err(|e| format!("No se pudo guardar: {e}"))
}

pub fn load(path: &Path) -> Result<Document, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("No se pudo leer el archivo: {e}"))?;
    parse(&text)
}

pub fn parse(text: &str) -> Result<Document, String> {
    let bad = || "El archivo no es un proyecto de Illustrate válido.".to_string();
    let f: FileV1 = serde_json::from_str(text).map_err(|_| bad())?;
    if f.format != FORMAT || f.version == 0 || f.version > VERSION {
        return Err(bad());
    }
    let mut d = f.document;
    if !(d.width.is_finite() && d.height.is_finite()) || d.width < 1.0 || d.height < 1.0 || d.width > 20000.0 || d.height > 20000.0 {
        return Err(bad());
    }
    // Ids únicos y siguiente id por encima de todos.
    let max = d.shapes.iter().map(|s| s.id).max().unwrap_or(0);
    d.next_id = d.next_id.max(max + 1);
    let mut seen = std::collections::HashSet::new();
    for s in d.shapes.iter_mut() {
        if !seen.insert(s.id) {
            s.id = d.next_id;
            d.next_id += 1;
            seen.insert(s.id);
        }
        s.style.opacity = if s.style.opacity.is_finite() { s.style.opacity.clamp(0.0, 1.0) } else { 1.0 };
        s.style.width = if s.style.width.is_finite() { s.style.width.clamp(0.0, 1000.0) } else { 1.0 };
    }
    Ok(d)
}

fn color(c: Color) -> String {
    format!("#{:02x}{:02x}{:02x}", c.0[0], c.0[1], c.0[2])
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn path_data(segs: &[Seg]) -> String {
    let mut d = String::new();
    for s in segs {
        let _ = match *s {
            Seg::Move(q) => write!(d, "M{:.2} {:.2}", q.x, q.y),
            Seg::Line(q) => write!(d, "L{:.2} {:.2}", q.x, q.y),
            Seg::Cubic(a, b, q) => write!(d, "C{:.2} {:.2} {:.2} {:.2} {:.2} {:.2}", a.x, a.y, b.x, b.y, q.x, q.y),
            Seg::Close => write!(d, "Z"),
        };
    }
    d
}

/// Documento como SVG. Con `text_as_paths`, el texto se convierte en contornos
/// (se ve igual en cualquier equipo); si no, queda como texto editable.
pub fn to_svg(doc: &Document, fonts: &Fonts, text_as_paths: bool) -> String {
    let mut s = String::new();
    let _ = writeln!(
        s,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\">",
        w = doc.width,
        h = doc.height
    );
    if let Some(bg) = doc.background {
        let _ = writeln!(s, "  <rect width=\"100%\" height=\"100%\" fill=\"{}\"/>", color(bg));
    }
    for sh in doc.shapes.iter().filter(|s| s.visible) {
        let st = &sh.style;
        let is_text = matches!(sh.kind, Kind::Text { .. });
        let fill = match st.fill {
            Some(c) if sh.kind.is_closed() => format!("fill=\"{}\" fill-opacity=\"{:.3}\"", color(c), c.0[3] as f32 / 255.0),
            None if is_text && st.stroke.is_none() => "fill=\"#1b1a1c\"".to_string(),
            _ => "fill=\"none\"".to_string(),
        };
        let stroke = match st.stroke {
            Some(c) if st.width > 0.0 => format!(
                " stroke=\"{}\" stroke-opacity=\"{:.3}\" stroke-width=\"{}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"",
                color(c),
                c.0[3] as f32 / 255.0,
                st.width
            ),
            _ => String::new(),
        };
        let common = format!("{fill}{stroke} opacity=\"{:.3}\"", st.opacity);
        let _ = match &sh.kind {
            Kind::Rect { x, y, w, h, r } => writeln!(s, "  <rect x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" rx=\"{r}\" {common}/>"),
            Kind::Ellipse { cx, cy, rx, ry } => writeln!(s, "  <ellipse cx=\"{cx}\" cy=\"{cy}\" rx=\"{rx}\" ry=\"{ry}\" {common}/>"),
            Kind::Line { a, b } => writeln!(s, "  <line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" {common}/>", a.x, a.y, b.x, b.y),
            Kind::Path { .. } => writeln!(s, "  <path d=\"{}\" fill-rule=\"evenodd\" {common}/>", path_data(&sh.kind.segments())),
            Kind::Text { pos, text, size, font, .. } if text_as_paths => {
                let segs = fonts.outline(font, text, *size, *pos);
                writeln!(s, "  <path d=\"{}\" {common}/>", path_data(&segs))
            }
            Kind::Text { pos, text, size, font, .. } => {
                let asc = fonts.ascent(font, *size);
                let (_, line_h) = fonts.measure(font, "A", *size);
                let mut t = format!("  <text font-family=\"{}\" font-size=\"{size}\" {common}>", esc(font));
                for (i, line) in text.split('\n').enumerate() {
                    let _ = write!(t, "<tspan x=\"{}\" y=\"{:.2}\">{}</tspan>", pos.x, pos.y + asc + i as f32 * line_h, esc(line));
                }
                writeln!(s, "{t}</text>")
            }
        };
    }
    s.push_str("</svg>\n");
    s
}

pub fn export_svg(doc: &Document, fonts: &Fonts, path: &Path, text_as_paths: bool) -> Result<(), String> {
    std::fs::write(path, to_svg(doc, fonts, text_as_paths)).map_err(|e| format!("No se pudo guardar el SVG: {e}"))
}

pub fn export_png(doc: &Document, fonts: &Fonts, path: &Path, scale: f32) -> Result<(), String> {
    let img = crate::render::render_image(doc, fonts, scale).ok_or("La imagen es demasiado grande para exportarla.")?;
    img.save_with_format(path, image::ImageFormat::Png).map_err(|e| format!("No se pudo guardar el PNG: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{p, Node, Style};

    fn sample(fonts: &Fonts) -> Document {
        let mut d = Document::new(200.0, 100.0);
        d.add(Kind::Rect { x: 1.0, y: 2.0, w: 30.0, h: 20.0, r: 4.0 }, Style::default());
        d.add(Kind::Ellipse { cx: 50.0, cy: 50.0, rx: 10.0, ry: 5.0 }, Style { fill: None, ..Style::default() });
        d.add(Kind::Line { a: p(0.0, 0.0), b: p(10.0, 10.0) }, Style::default());
        d.add(Kind::Path { nodes: vec![Node::corner(p(0.0, 0.0)), Node::corner(p(5.0, 9.0))], closed: false }, Style::default());
        d.add(Kind::Text { pos: p(10.0, 60.0), text: "A & B <c>\nlinea 2".into(), size: 20.0, font: fonts.default_name(), w: 0.0, h: 0.0 }, Style::default());
        d
    }

    #[test]
    fn project_roundtrip_and_validation() {
        let fonts = Fonts::load();
        let d = sample(&fonts);
        let dir = std::env::temp_dir().join(format!("xispa-illustrate-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("prueba.xvec");
        save(&d, &f).unwrap();
        assert_eq!(load(&f).unwrap(), d);
        assert!(parse("{}").is_err());
        assert!(parse("no es json").is_err());
        let mut dup = d.clone();
        dup.shapes[1].id = dup.shapes[0].id;
        let fixed = parse(&serde_json::to_string(&FileV1 { format: FORMAT.into(), version: 1, document: dup }).unwrap()).unwrap();
        assert_ne!(fixed.shapes[0].id, fixed.shapes[1].id, "los ids repetidos se corrigen");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn svg_has_every_shape_and_escapes_text() {
        let fonts = Fonts::load();
        let svg = to_svg(&sample(&fonts), &fonts, false);
        for tag in ["<rect x=", "<ellipse", "<line", "<path d=\"M0.00 0.00L5.00 9.00\"", "<text", "<tspan"] {
            assert!(svg.contains(tag), "falta {tag}");
        }
        assert!(svg.contains("A &amp; B &lt;c&gt;"));
        assert!(svg.trim_end().ends_with("</svg>"));
        let outlined = to_svg(&sample(&fonts), &fonts, true);
        assert!(!outlined.contains("<text") && outlined.matches("<path").count() == 2, "el texto pasa a ser un trazado");
    }
}
