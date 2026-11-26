//! Documento de Photocraft: capas, mezcla y deshacer/rehacer.

use crate::selection::Selection;
use image::{Rgba, RgbaImage};
use std::path::PathBuf;

/// Rectángulo de píxeles con límites exclusivos en x1/y1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IRect {
    pub x0: u32,
    pub y0: u32,
    pub x1: u32,
    pub y1: u32,
}

impl IRect {
    pub fn full(w: u32, h: u32) -> Self {
        Self { x0: 0, y0: 0, x1: w, y1: h }
    }
    pub fn union(self, o: IRect) -> IRect {
        IRect {
            x0: self.x0.min(o.x0),
            y0: self.y0.min(o.y0),
            x1: self.x1.max(o.x1),
            y1: self.y1.max(o.y1),
        }
    }
    pub fn width(&self) -> u32 {
        self.x1.saturating_sub(self.x0)
    }
    pub fn height(&self) -> u32 {
        self.y1.saturating_sub(self.y0)
    }
    pub fn contains(&self, x: u32, y: u32) -> bool {
        x >= self.x0 && x < self.x1 && y >= self.y0 && y < self.y1
    }
    pub fn intersect(self, o: IRect) -> IRect {
        let x0 = self.x0.max(o.x0);
        let y0 = self.y0.max(o.y0);
        IRect { x0, y0, x1: self.x1.min(o.x1).max(x0), y1: self.y1.min(o.y1).max(y0) }
    }
    pub fn is_empty(&self) -> bool {
        self.width() == 0 || self.height() == 0
    }
    /// Recorta el rectángulo (en coordenadas con signo) a la imagen.
    pub fn clamped(x0: i64, y0: i64, x1: i64, y1: i64, w: u32, h: u32) -> IRect {
        let c = |v: i64, m: u32| v.clamp(0, m as i64) as u32;
        IRect { x0: c(x0, w), y0: c(y0, h), x1: c(x1, w), y1: c(y1, h) }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BlendMode {
    Normal,
    Multiply,
    Screen,
    Overlay,
    Darken,
    Lighten,
}

impl BlendMode {
    pub const ALL: [BlendMode; 6] = [
        BlendMode::Normal,
        BlendMode::Multiply,
        BlendMode::Screen,
        BlendMode::Overlay,
        BlendMode::Darken,
        BlendMode::Lighten,
    ];

    pub fn label(self) -> &'static str {
        match self {
            BlendMode::Normal => "Normal",
            BlendMode::Multiply => "Multiplicar",
            BlendMode::Screen => "Trama",
            BlendMode::Overlay => "Superponer",
            BlendMode::Darken => "Oscurecer",
            BlendMode::Lighten => "Aclarar",
        }
    }

    pub fn to_u8(self) -> u8 {
        BlendMode::ALL.iter().position(|m| *m == self).unwrap_or(0) as u8
    }

    pub fn from_u8(v: u8) -> BlendMode {
        BlendMode::ALL.get(v as usize).copied().unwrap_or(BlendMode::Normal)
    }

    /// Mezcla de un canal (0..1): `d` es el fondo y `s` la capa.
    #[inline]
    fn apply(self, d: f32, s: f32) -> f32 {
        match self {
            BlendMode::Normal => s,
            BlendMode::Multiply => d * s,
            BlendMode::Screen => d + s - d * s,
            BlendMode::Overlay => {
                if d <= 0.5 {
                    2.0 * d * s
                } else {
                    1.0 - 2.0 * (1.0 - d) * (1.0 - s)
                }
            }
            BlendMode::Darken => d.min(s),
            BlendMode::Lighten => d.max(s),
        }
    }
}

#[derive(Clone)]
pub struct Layer {
    pub name: String,
    pub pixels: RgbaImage,
    pub visible: bool,
    pub opacity: f32,
    pub blend: BlendMode,
    /// Una capa bloqueada no se puede pintar ni modificar.
    pub locked: bool,
}

impl Layer {
    pub fn new(name: impl Into<String>, w: u32, h: u32, fill: Rgba<u8>) -> Self {
        Self {
            name: name.into(),
            pixels: RgbaImage::from_pixel(w, h, fill),
            visible: true,
            opacity: 1.0,
            blend: BlendMode::Normal,
            locked: false,
        }
    }

    pub fn from_image(name: impl Into<String>, pixels: RgbaImage) -> Self {
        Self { name: name.into(), pixels, visible: true, opacity: 1.0, blend: BlendMode::Normal, locked: false }
    }
}

enum Snapshot {
    Layer { index: usize, pixels: RgbaImage },
    Full { layers: Vec<Layer>, active: usize, width: u32, height: u32, selection: Option<Selection> },
}

const UNDO_LIMIT: usize = 40;

pub struct Document {
    pub width: u32,
    pub height: u32,
    pub layers: Vec<Layer>,
    pub active: usize,
    pub path: Option<PathBuf>,
    pub modified: bool,
    /// Zona que hay que volver a pintar en pantalla.
    pub dirty: Option<IRect>,
    /// Zona seleccionada; las herramientas solo actúan dentro de ella.
    pub selection: Option<Selection>,
    /// Aumenta con cada cambio (sirve para refrescar miniaturas).
    pub revision: u64,
    /// Aumenta cada vez que cambia la selección.
    pub selection_rev: u64,
    layer_counter: u32,
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
}

impl Document {
    pub fn new(width: u32, height: u32, transparent: bool) -> Self {
        let fill = if transparent { Rgba([0, 0, 0, 0]) } else { Rgba([255, 255, 255, 255]) };
        Self::from_layers(width, height, vec![Layer::new("Fondo", width, height, fill)])
    }

    pub fn from_image(img: RgbaImage, path: Option<PathBuf>) -> Self {
        let (w, h) = img.dimensions();
        let mut d = Self::from_layers(w, h, vec![Layer::from_image("Fondo", img)]);
        d.path = path;
        d
    }

    pub fn from_layers(width: u32, height: u32, layers: Vec<Layer>) -> Self {
        let n = layers.len() as u32;
        Self {
            width,
            height,
            active: layers.len().saturating_sub(1),
            layers,
            path: None,
            modified: false,
            dirty: Some(IRect::full(width, height)),
            selection: None,
            revision: 0,
            selection_rev: 0,
            layer_counter: n,
            undo: Vec::new(),
            redo: Vec::new(),
        }
    }

    pub fn full_rect(&self) -> IRect {
        IRect::full(self.width, self.height)
    }

    pub fn mark_dirty(&mut self, r: IRect) {
        if r.is_empty() {
            return;
        }
        self.dirty = Some(match self.dirty {
            Some(d) => d.union(r),
            None => r,
        });
        self.modified = true;
        self.revision += 1;
    }

    pub fn mark_all_dirty(&mut self) {
        self.mark_dirty(self.full_rect());
    }

    pub fn active_layer(&mut self) -> &mut Layer {
        &mut self.layers[self.active]
    }

    // ---------- deshacer / rehacer ----------

    fn push_undo(&mut self, s: Snapshot) {
        self.undo.push(s);
        if self.undo.len() > UNDO_LIMIT {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    /// Guarda los píxeles de la capa activa antes de modificarlos.
    pub fn checkpoint_layer(&mut self) {
        let s = Snapshot::Layer { index: self.active, pixels: self.layers[self.active].pixels.clone() };
        self.push_undo(s);
    }

    /// Guarda una copia previa de los píxeles de la capa activa ya conocida.
    pub fn checkpoint_layer_with(&mut self, original: RgbaImage) {
        let s = Snapshot::Layer { index: self.active, pixels: original };
        self.push_undo(s);
    }

    /// Guarda el documento entero (cambios de capas o de tamaño).
    pub fn checkpoint_full(&mut self) {
        let s = self.full_snapshot();
        self.push_undo(s);
    }

    fn full_snapshot(&self) -> Snapshot {
        Snapshot::Full {
            layers: self.layers.clone(),
            active: self.active,
            width: self.width,
            height: self.height,
            selection: self.selection.clone(),
        }
    }

    /// Corrige cualquier incoherencia (capas de otro tamaño, índices fuera de
    /// rango, selección fuera del lienzo) para que nada pueda fallar después.
    pub fn repair(&mut self) {
        if self.width == 0 || self.height == 0 {
            self.width = self.width.max(1);
            self.height = self.height.max(1);
        }
        if self.layers.is_empty() {
            self.layers.push(Layer::new("Fondo", self.width, self.height, Rgba([255, 255, 255, 255])));
        }
        let (w, h) = (self.width, self.height);
        let mut fixed = false;
        for l in &mut self.layers {
            if l.pixels.dimensions() != (w, h) {
                let mut px = RgbaImage::from_pixel(w, h, Rgba([0, 0, 0, 0]));
                image::imageops::replace(&mut px, &l.pixels, 0, 0);
                l.pixels = px;
                fixed = true;
            }
            if !l.opacity.is_finite() {
                l.opacity = 1.0;
            }
            l.opacity = l.opacity.clamp(0.0, 1.0);
        }
        self.active = self.active.min(self.layers.len() - 1);
        if self.selection.as_ref().is_some_and(|s| s.dimensions() != (w, h)) {
            self.selection = None;
            self.selection_rev += 1;
        }
        if let Some(d) = self.dirty {
            self.dirty = Some(d.intersect(self.full_rect()));
        }
        if fixed {
            self.mark_all_dirty();
        }
    }

    /// Zona donde se puede pintar: la selección o todo el lienzo.
    pub fn edit_area(&self) -> IRect {
        self.selection.as_ref().map_or_else(|| self.full_rect(), |s| s.bounds)
    }

    /// Fuera de la selección recupera los píxeles de `original` (en `area`).
    pub fn mask_to_selection(&self, original: &RgbaImage, img: &mut RgbaImage, area: IRect) {
        if let Some(sel) = &self.selection {
            sel.apply(original, img, area);
        }
    }

    /// Igual que `mask_to_selection` para toda la imagen.
    pub fn keep_outside_selection(&self, original: &RgbaImage, img: &mut RgbaImage) {
        self.mask_to_selection(original, img, self.full_rect());
    }

    #[cfg(test)]
    pub fn select_rect(&mut self, r: IRect) {
        self.set_selection(Selection::rect(r, self.width, self.height));
    }

    pub fn set_selection(&mut self, s: Option<Selection>) {
        self.selection = s.filter(|s| s.dimensions() == (self.width, self.height));
        self.selection_rev += 1;
    }

    /// Recorta el documento al rectángulo `r`.
    pub fn crop(&mut self, r: IRect) {
        let r = r.intersect(self.full_rect());
        if r.is_empty() {
            return;
        }
        self.transform_all(|img| image::imageops::crop_imm(img, r.x0, r.y0, r.width(), r.height()).to_image());
    }

    /// Vacía (hace transparente) la selección de la capa activa.
    pub fn clear_selection_pixels(&mut self) {
        let area = self.edit_area();
        self.checkpoint_layer();
        let sel = self.selection.clone();
        let px = &mut self.layers[self.active].pixels;
        for y in area.y0..area.y1 {
            for x in area.x0..area.x1 {
                let m = sel.as_ref().map_or(255, |s| s.alpha(x, y));
                if m > 0 {
                    let p = px.get_pixel_mut(x, y);
                    p.0[3] = (p.0[3] as f32 * (1.0 - m as f32 / 255.0)).round() as u8;
                }
            }
        }
        self.mark_dirty(area);
    }

    fn restore(&mut self, s: Snapshot) -> Snapshot {
        match s {
            Snapshot::Layer { index, pixels } => {
                let index = index.min(self.layers.len() - 1);
                let old = std::mem::replace(&mut self.layers[index].pixels, pixels);
                self.active = index;
                Snapshot::Layer { index, pixels: old }
            }
            Snapshot::Full { layers, active, width, height, selection } => {
                let inverse = self.full_snapshot();
                self.layers = layers;
                self.active = active.min(self.layers.len() - 1);
                self.width = width;
                self.height = height;
                self.selection = selection;
                self.selection_rev += 1;
                inverse
            }
        }
    }

    /// Olvida lo que se podía rehacer (tras cancelar una vista previa).
    pub fn redo_clear(&mut self) {
        self.redo.clear();
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn undo(&mut self) -> bool {
        let Some(s) = self.undo.pop() else { return false };
        let inv = self.restore(s);
        self.redo.push(inv);
        self.mark_all_dirty();
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(s) = self.redo.pop() else { return false };
        let inv = self.restore(s);
        self.undo.push(inv);
        self.mark_all_dirty();
        true
    }

    // ---------- capas ----------

    pub fn add_layer(&mut self) {
        self.checkpoint_full();
        self.layer_counter += 1;
        let l = Layer::new(format!("Capa {}", self.layer_counter), self.width, self.height, Rgba([0, 0, 0, 0]));
        self.layers.insert(self.active + 1, l);
        self.active += 1;
        self.mark_all_dirty();
    }

    /// Añade una imagen como capa nueva, centrada en el lienzo.
    pub fn add_image_layer(&mut self, name: String, img: &RgbaImage) {
        self.checkpoint_full();
        let mut layer = Layer::new(name, self.width, self.height, Rgba([0, 0, 0, 0]));
        let x = (self.width as i64 - img.width() as i64) / 2;
        let y = (self.height as i64 - img.height() as i64) / 2;
        image::imageops::overlay(&mut layer.pixels, img, x, y);
        self.layers.insert(self.active + 1, layer);
        self.active += 1;
        self.mark_all_dirty();
    }

    pub fn duplicate_layer(&mut self) {
        self.checkpoint_full();
        let mut l = self.layers[self.active].clone();
        l.name = format!("{} copia", l.name);
        self.layers.insert(self.active + 1, l);
        self.active += 1;
        self.mark_all_dirty();
    }

    pub fn delete_layer(&mut self) -> bool {
        if self.layers.len() <= 1 {
            return false;
        }
        self.checkpoint_full();
        self.layers.remove(self.active);
        self.active = self.active.saturating_sub(1).min(self.layers.len() - 1);
        self.mark_all_dirty();
        true
    }

    pub fn move_layer(&mut self, up: bool) -> bool {
        let target = if up { self.active + 1 } else { self.active.wrapping_sub(1) };
        if target >= self.layers.len() {
            return false;
        }
        self.checkpoint_full();
        self.layers.swap(self.active, target);
        self.active = target;
        self.mark_all_dirty();
        true
    }

    /// Fusiona la capa activa con la de debajo.
    pub fn merge_down(&mut self) -> bool {
        if self.active == 0 {
            return false;
        }
        self.checkpoint_full();
        let top = self.layers.remove(self.active);
        let below = &mut self.layers[self.active - 1];
        let mut base = Layer { opacity: 1.0, blend: BlendMode::Normal, ..below.clone() };
        // Mezcla la capa inferior (con su opacidad) y la superior en una sola.
        let merged = composite_layers(&[Layer { visible: true, ..below.clone() }, Layer { visible: true, ..top }], self.width, self.height, IRect::full(self.width, self.height));
        base.pixels = RgbaImage::from_raw(self.width, self.height, merged).expect("tamaño correcto");
        *below = base;
        self.active -= 1;
        self.mark_all_dirty();
        true
    }

    pub fn flatten(&mut self) {
        self.checkpoint_full();
        let px = self.composite();
        self.layers = vec![Layer::from_image("Fondo", px)];
        self.active = 0;
        self.mark_all_dirty();
    }

    // ---------- operaciones de imagen ----------

    pub fn transform_all(&mut self, f: impl Fn(&RgbaImage) -> RgbaImage) {
        self.checkpoint_full();
        for l in &mut self.layers {
            l.pixels = f(&l.pixels);
        }
        let (w, h) = self.layers[0].pixels.dimensions();
        self.width = w;
        self.height = h;
        self.selection = None;
        self.selection_rev += 1;
        self.mark_all_dirty();
    }

    // ---------- composición ----------

    pub fn composite(&self) -> RgbaImage {
        let raw = composite_layers(&self.layers, self.width, self.height, self.full_rect());
        RgbaImage::from_raw(self.width, self.height, raw).expect("tamaño correcto")
    }

    /// Devuelve los bytes RGBA de la zona `r` ya compuesta.
    pub fn composite_region(&self, r: IRect) -> Vec<u8> {
        composite_layers(&self.layers, self.width, self.height, r)
    }

    pub fn sample(&self, x: u32, y: u32) -> Option<[u8; 4]> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let px = self.composite_region(IRect { x0: x, y0: y, x1: x + 1, y1: y + 1 });
        Some([px[0], px[1], px[2], px[3]])
    }
}

/// Compone `layers` (de abajo arriba) en la región `r`, devolviendo RGBA8.
pub fn composite_layers(layers: &[Layer], _w: u32, _h: u32, r: IRect) -> Vec<u8> {
    let rw = r.width() as usize;
    let rh = r.height() as usize;
    let mut acc = vec![[0f32; 4]; rw * rh];
    for layer in layers.iter().filter(|l| l.visible && l.opacity > 0.0) {
        let op = layer.opacity.clamp(0.0, 1.0);
        for yy in 0..rh {
            let y = r.y0 + yy as u32;
            for xx in 0..rw {
                let x = r.x0 + xx as u32;
                let s = layer.pixels.get_pixel(x, y).0;
                let sa = s[3] as f32 / 255.0 * op;
                if sa <= 0.0 {
                    continue;
                }
                let d = &mut acc[yy * rw + xx];
                let da = d[3];
                let out_a = sa + da * (1.0 - sa);
                for c in 0..3 {
                    let sc = s[c] as f32 / 255.0;
                    let dc = d[c];
                    let b = layer.blend.apply(dc, sc);
                    d[c] = (sa * (1.0 - da) * sc + sa * da * b + (1.0 - sa) * da * dc) / out_a;
                }
                d[3] = out_a;
            }
        }
    }
    let mut out = Vec::with_capacity(rw * rh * 4);
    for p in acc {
        for v in p {
            out.push((v * 255.0).round().clamp(0.0, 255.0) as u8);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solid(name: &str, c: [u8; 4]) -> Layer {
        Layer::new(name, 2, 2, Rgba(c))
    }

    #[test]
    fn opaque_top_layer_wins() {
        let d = Document::from_layers(2, 2, vec![solid("a", [255, 0, 0, 255]), solid("b", [0, 0, 255, 255])]);
        assert_eq!(d.sample(0, 0), Some([0, 0, 255, 255]));
    }

    #[test]
    fn hidden_layer_ignored_and_opacity_mixes() {
        let mut top = solid("b", [0, 0, 255, 255]);
        top.opacity = 0.5;
        let d = Document::from_layers(2, 2, vec![solid("a", [255, 0, 0, 255]), top]);
        let p = d.sample(1, 1).unwrap();
        assert!((127..=128).contains(&p[0]) && (127..=128).contains(&p[2]) && p[3] == 255);

        let mut hidden = solid("c", [0, 255, 0, 255]);
        hidden.visible = false;
        let d = Document::from_layers(2, 2, vec![solid("a", [255, 0, 0, 255]), hidden]);
        assert_eq!(d.sample(0, 1), Some([255, 0, 0, 255]));
    }

    #[test]
    fn multiply_blend() {
        let mut top = solid("b", [128, 255, 0, 255]);
        top.blend = BlendMode::Multiply;
        let d = Document::from_layers(2, 2, vec![solid("a", [255, 128, 255, 255]), top]);
        assert_eq!(d.sample(0, 0), Some([128, 128, 0, 255]));
    }

    #[test]
    fn undo_redo_layer_pixels_and_structure() {
        let mut d = Document::new(2, 2, false);
        d.checkpoint_layer();
        d.active_layer().pixels.put_pixel(0, 0, Rgba([1, 2, 3, 255]));
        d.add_layer();
        assert_eq!(d.layers.len(), 2);
        assert!(d.undo());
        assert_eq!(d.layers.len(), 1);
        assert!(d.undo());
        assert_eq!(d.layers[0].pixels.get_pixel(0, 0).0, [255, 255, 255, 255]);
        assert!(!d.undo());
        assert!(d.redo() && d.redo());
        assert_eq!(d.layers.len(), 2);
        assert_eq!(d.layers[0].pixels.get_pixel(0, 0).0, [1, 2, 3, 255]);
    }

    #[test]
    fn merge_down_keeps_look() {
        let mut top = solid("b", [0, 0, 255, 255]);
        top.opacity = 0.5;
        let mut d = Document::from_layers(2, 2, vec![solid("a", [255, 0, 0, 255]), top]);
        let before = d.sample(0, 0);
        assert!(d.merge_down());
        assert_eq!(d.layers.len(), 1);
        assert_eq!(d.sample(0, 0), before);
    }

    #[test]
    fn cannot_delete_last_layer() {
        let mut d = Document::new(2, 2, true);
        assert!(!d.delete_layer());
    }

    #[test]
    fn crop_and_clear_selection() {
        let mut d = Document::new(10, 8, false);
        d.select_rect(IRect { x0: 2, y0: 2, x1: 4, y1: 4 });
        d.clear_selection_pixels();
        assert_eq!(d.layers[0].pixels.get_pixel(3, 3).0[3], 0);
        assert_eq!(d.layers[0].pixels.get_pixel(5, 5).0[3], 255);
        d.crop(IRect { x0: 1, y0: 1, x1: 6, y1: 5 });
        assert_eq!((d.width, d.height, d.selection.is_none()), (5, 4, true));
        assert!(d.undo());
        assert_eq!((d.width, d.height), (10, 8));
    }

    #[test]
    fn random_operations_never_break_the_document() {
        use crate::paint;
        let mut seed: u64 = 0x5eed;
        let mut rnd = |n: u32| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((seed >> 33) % n.max(1) as u64) as u32
        };
        let mut d = Document::new(40, 30, false);
        for step in 0..6000 {
            let (w, h) = (d.width, d.height);
            match rnd(16) {
                0 => d.add_layer(),
                1 => d.duplicate_layer(),
                2 => {
                    d.delete_layer();
                }
                3 => {
                    d.move_layer(rnd(2) == 0);
                }
                4 => {
                    d.merge_down();
                }
                5 => {
                    d.undo();
                }
                6 => {
                    d.redo();
                }
                7 => {
                    let r = IRect::clamped(rnd(w) as i64, rnd(h) as i64, rnd(w + 5) as i64, rnd(h + 5) as i64, w, h);
                    d.crop(r);
                }
                8 => d.transform_all(image::imageops::rotate90),
                9 => {
                    let r = IRect::clamped(rnd(w) as i64 - 3, rnd(h) as i64 - 3, rnd(w + 6) as i64, rnd(h + 6) as i64, w, h);
                    d.selection = match rnd(4) {
                        0 => Selection::ellipse(r, w, h),
                        1 => Selection::polygon(&[(r.x0 as f32, r.y0 as f32), (r.x1 as f32, r.y0 as f32 + 2.0), (r.x0 as f32 + 1.0, r.y1 as f32)], w, h),
                        2 => Selection::magic_wand(&d.layers[d.active].pixels, rnd(w), rnd(h), rnd(60) as u8, rnd(2) == 0),
                        _ => Selection::rect(r, w, h),
                    };
                    if rnd(5) == 0 {
                        d.selection = d.selection.as_ref().and_then(|s| s.inverted());
                    }
                }
                10 => d.selection = None,
                11 => {
                    let clip = d.edit_area();
                    d.checkpoint_layer();
                    let b = paint::Brush { radius: 1.0 + rnd(8) as f32, hardness: 0.5, flow: 1.0, color: [9, 9, 9, 255], erase: rnd(2) == 0 };
                    let from = (rnd(w + 20) as f32 - 10.0, rnd(h + 20) as f32 - 10.0);
                    let to = (rnd(w + 20) as f32 - 10.0, rnd(h + 20) as f32 - 10.0);
                    if let Some(r) = paint::stroke(&mut d.active_layer().pixels, from, to, &b, clip) {
                        d.mark_dirty(r);
                    }
                }
                12 => {
                    let clip = d.edit_area();
                    d.checkpoint_layer();
                    paint::flood_fill(&mut d.active_layer().pixels, rnd(w), rnd(h), [1, 2, 3, 255], rnd(255) as u8, clip);
                }
                13 => {
                    let clip = d.edit_area();
                    let r = IRect::clamped(rnd(w) as i64, rnd(h) as i64, rnd(w + 4) as i64, rnd(h + 4) as i64, w, h);
                    d.checkpoint_layer();
                    paint::shape(&mut d.active_layer().pixels, r, rnd(2) == 0, (rnd(2) == 0).then_some(2.0), [200, 0, 0, 255], clip);
                }
                14 => {
                    let sel = d.selection.clone();
                    let px = paint::shift(&d.layers[d.active].pixels, rnd(30) as i64 - 15, rnd(30) as i64 - 15, sel.as_ref());
                    d.active_layer().pixels = px;
                    d.mark_all_dirty();
                }
                _ => {
                    if rnd(3) == 0 {
                        d.flatten();
                    } else {
                        d.clear_selection_pixels();
                    }
                }
            }
            // Invariantes que la interfaz da por supuestas.
            assert!(!d.layers.is_empty(), "paso {step}");
            assert!(d.active < d.layers.len(), "paso {step}");
            assert!(d.width >= 1 && d.height >= 1, "paso {step}");
            for l in &d.layers {
                assert_eq!(l.pixels.dimensions(), (d.width, d.height), "paso {step}");
            }
            if let Some(sel) = &d.selection {
                assert!(sel.bounds.x1 <= d.width && sel.bounds.y1 <= d.height, "paso {step}");
                assert_eq!(sel.dimensions(), (d.width, d.height), "paso {step}");
            }
            let _ = d.composite_region(d.full_rect());
        }
    }

    #[test]
    fn repair_fixes_mismatched_layers() {
        let mut d = Document::new(10, 10, false);
        d.layers.push(Layer::new("rara", 4, 20, Rgba([1, 1, 1, 255])));
        d.active = 9;
        d.selection = Selection::rect(IRect { x0: 5, y0: 5, x1: 50, y1: 50 }, 60, 60);
        d.repair();
        assert_eq!(d.layers[1].pixels.dimensions(), (10, 10));
        assert_eq!(d.active, 1);
        assert!(d.selection.is_none(), "una selección de otro tamaño se descarta");
    }
}
