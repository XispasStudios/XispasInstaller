//! Abrir y guardar archivos: imágenes PNG/JPEG y proyectos .xpc con capas.
//!
//! Formato .xpc (todo en little-endian):
//!   "XPC2" | ancho u32 | alto u32 | nº capas u32 | capa activa u32
//!   por capa: longitud nombre u32 | nombre UTF-8 | visible u8 | opacidad f32
//!             | modo de mezcla u8 | bloqueada u8 | longitud PNG u32 | píxeles en PNG
//!   (los archivos "XPC1" antiguos no llevan el byte de bloqueo)

use crate::document::{BlendMode, Document, Layer};
use image::{ImageFormat, RgbaImage};
use std::io::{Cursor, Read};
use std::path::Path;

const MAGIC: &[u8; 4] = b"XPC2";
const MAGIC_V1: &[u8; 4] = b"XPC1";
pub const MAX_SIDE: u32 = 8192;

pub fn is_project(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("xpc"))
}

pub fn open(path: &Path) -> Result<Document, String> {
    if is_project(path) {
        let bytes = std::fs::read(path).map_err(|e| format!("No se pudo leer el archivo: {e}"))?;
        let mut doc = decode_project(&bytes)?;
        doc.path = Some(path.to_path_buf());
        Ok(doc)
    } else {
        let img = load_image(path)?;
        Ok(Document::from_image(img, Some(path.to_path_buf())))
    }
}

pub fn load_image(path: &Path) -> Result<RgbaImage, String> {
    let img = image::open(path).map_err(|e| format!("No se pudo abrir la imagen: {e}"))?;
    if img.width() > MAX_SIDE || img.height() > MAX_SIDE {
        return Err(format!("La imagen supera el máximo de {MAX_SIDE} píxeles por lado."));
    }
    Ok(img.to_rgba8())
}

/// Exporta la imagen compuesta. JPEG no admite transparencia: se pone sobre blanco.
pub fn export(doc: &Document, path: &Path) -> Result<(), String> {
    let img = doc.composite();
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "jpg" | "jpeg" => {
            let rgb = image::RgbImage::from_fn(img.width(), img.height(), |x, y| {
                let p = img.get_pixel(x, y).0;
                let a = p[3] as f32 / 255.0;
                let m = |c: u8| (c as f32 * a + 255.0 * (1.0 - a)).round() as u8;
                image::Rgb([m(p[0]), m(p[1]), m(p[2])])
            });
            let file = std::fs::File::create(path).map_err(|e| format!("No se pudo crear el archivo: {e}"))?;
            let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(std::io::BufWriter::new(file), 92);
            enc.encode_image(&rgb).map_err(|e| format!("No se pudo guardar el JPEG: {e}"))
        }
        "png" => img.save_with_format(path, ImageFormat::Png).map_err(|e| format!("No se pudo guardar el PNG: {e}")),
        _ => Err("Usa la extensión .png o .jpg para exportar.".into()),
    }
}

pub fn save_project(doc: &Document, path: &Path) -> Result<(), String> {
    let bytes = encode_project(doc)?;
    let tmp = path.with_extension("xpc.tmp");
    std::fs::write(&tmp, bytes).map_err(|e| format!("No se pudo guardar: {e}"))?;
    std::fs::rename(&tmp, path).map_err(|e| format!("No se pudo guardar: {e}"))
}

pub fn encode_project(doc: &Document) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    out.extend_from_slice(MAGIC);
    for v in [doc.width, doc.height, doc.layers.len() as u32, doc.active as u32] {
        out.extend_from_slice(&v.to_le_bytes());
    }
    for l in &doc.layers {
        let name = l.name.as_bytes();
        out.extend_from_slice(&(name.len() as u32).to_le_bytes());
        out.extend_from_slice(name);
        out.push(l.visible as u8);
        out.extend_from_slice(&l.opacity.to_le_bytes());
        out.push(l.blend.to_u8());
        out.push(l.locked as u8);
        let mut png = Vec::new();
        l.pixels
            .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
            .map_err(|e| format!("No se pudo codificar la capa: {e}"))?;
        out.extend_from_slice(&(png.len() as u32).to_le_bytes());
        out.extend_from_slice(&png);
    }
    Ok(out)
}

pub fn decode_project(bytes: &[u8]) -> Result<Document, String> {
    let bad = || "El archivo no es un proyecto de Photocraft válido.".to_string();
    let mut r = Cursor::new(bytes);
    let mut magic = [0u8; 4];
    r.read_exact(&mut magic).map_err(|_| bad())?;
    let v1 = &magic == MAGIC_V1;
    if &magic != MAGIC && !v1 {
        return Err(bad());
    }
    let mut u32_ = || -> Result<u32, String> {
        let mut b = [0u8; 4];
        r.read_exact(&mut b).map_err(|_| bad())?;
        Ok(u32::from_le_bytes(b))
    };
    let (w, h, n, active) = (u32_()?, u32_()?, u32_()?, u32_()?);
    if w == 0 || h == 0 || w > MAX_SIDE || h > MAX_SIDE || n == 0 || n > 1000 {
        return Err(bad());
    }
    let mut layers = Vec::with_capacity(n as usize);
    for _ in 0..n {
        let name_len = read_u32(&mut r).ok_or_else(bad)? as usize;
        let name = String::from_utf8(read_bytes(&mut r, name_len).ok_or_else(bad)?).map_err(|_| bad())?;
        let visible = read_bytes(&mut r, 1).ok_or_else(bad)?[0] != 0;
        let opacity = f32::from_le_bytes(read_bytes(&mut r, 4).ok_or_else(bad)?.try_into().unwrap());
        let blend = BlendMode::from_u8(read_bytes(&mut r, 1).ok_or_else(bad)?[0]);
        let locked = !v1 && read_bytes(&mut r, 1).ok_or_else(bad)?[0] != 0;
        let png_len = read_u32(&mut r).ok_or_else(bad)? as usize;
        let png = read_bytes(&mut r, png_len).ok_or_else(bad)?;
        let pixels = image::load_from_memory_with_format(&png, ImageFormat::Png).map_err(|_| bad())?.to_rgba8();
        if pixels.dimensions() != (w, h) {
            return Err(bad());
        }
        layers.push(Layer { name, pixels, visible, opacity: opacity.clamp(0.0, 1.0), blend, locked });
    }
    let mut doc = Document::from_layers(w, h, layers);
    doc.active = (active as usize).min(doc.layers.len() - 1);
    Ok(doc)
}

fn read_u32(r: &mut Cursor<&[u8]>) -> Option<u32> {
    read_bytes(r, 4).map(|b| u32::from_le_bytes(b.try_into().unwrap()))
}

fn read_bytes(r: &mut Cursor<&[u8]>, n: usize) -> Option<Vec<u8>> {
    let remaining = r.get_ref().len().saturating_sub(r.position() as usize);
    if n > remaining {
        return None;
    }
    let mut v = vec![0u8; n];
    r.read_exact(&mut v).ok()?;
    Some(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    #[test]
    fn project_roundtrip() {
        let mut d = Document::new(3, 2, false);
        d.add_layer();
        d.layers[1].name = "Ñandú ✨".into();
        d.layers[1].opacity = 0.25;
        d.layers[1].blend = BlendMode::Screen;
        d.layers[1].visible = false;
        d.layers[1].locked = true;
        d.layers[1].pixels.put_pixel(2, 1, Rgba([1, 2, 3, 4]));
        let back = decode_project(&encode_project(&d).unwrap()).unwrap();
        assert_eq!((back.width, back.height, back.layers.len(), back.active), (3, 2, 2, 1));
        let l = &back.layers[1];
        assert_eq!((l.name.as_str(), l.opacity, l.blend, l.visible), ("Ñandú ✨", 0.25, BlendMode::Screen, false));
        assert!(l.locked && !back.layers[0].locked);
        assert_eq!(l.pixels.get_pixel(2, 1).0, [1, 2, 3, 4]);
    }

    #[test]
    fn rejects_garbage_and_truncated() {
        assert!(decode_project(b"hola").is_err());
        let d = Document::new(2, 2, true);
        let bytes = encode_project(&d).unwrap();
        assert!(decode_project(&bytes[..bytes.len() - 3]).is_err());
    }
}
