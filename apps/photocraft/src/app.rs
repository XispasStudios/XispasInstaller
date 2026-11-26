//! Interfaz de Xispa Photocraft.
//!
//! Distribución: menú y barra de opciones arriba, herramientas a la izquierda,
//! pestaña del documento sobre el lienzo, y paneles de Color, Ajustes y Capas
//! a la derecha.

use crate::adjust::{self, Adjustment};
use crate::document::{BlendMode, Document, IRect};
use crate::icons::{self, Icon};
use crate::paint::{self, Brush};
use crate::selection::Selection;
use crate::{project, theme};
use eframe::egui::{
    self, pos2, vec2, Color32, ColorImage, CursorIcon, Key, KeyboardShortcut, Modifiers, PointerButton, Pos2, Rect,
    RichText, Sense, Stroke, TextureHandle, TextureOptions, Vec2,
};
use image::RgbaImage;
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Tool {
    Move,
    Marquee,
    Lasso,
    Wand,
    Crop,
    Brush,
    Eraser,
    Clone,
    BlurBrush,
    Dodge,
    Smudge,
    Fill,
    Gradient,
    Shape,
    Text,
    Picker,
    Hand,
    Zoom,
}

impl Tool {
    const ALL: [Tool; 18] = [
        Tool::Move,
        Tool::Marquee,
        Tool::Lasso,
        Tool::Wand,
        Tool::Crop,
        Tool::Brush,
        Tool::Eraser,
        Tool::Clone,
        Tool::BlurBrush,
        Tool::Dodge,
        Tool::Smudge,
        Tool::Fill,
        Tool::Gradient,
        Tool::Shape,
        Tool::Text,
        Tool::Picker,
        Tool::Hand,
        Tool::Zoom,
    ];

    /// Índices tras los que se dibuja un separador en la barra.
    const GROUP_ENDS: [usize; 3] = [4, 10, 14];

    fn label(self) -> &'static str {
        match self {
            Tool::Move => "Mover",
            Tool::Marquee => "Marco de selección",
            Tool::Lasso => "Lazo",
            Tool::Wand => "Varita mágica",
            Tool::Crop => "Recortar",
            Tool::Brush => "Pincel",
            Tool::Eraser => "Borrador",
            Tool::Clone => "Tampón de clonar",
            Tool::BlurBrush => "Desenfocar",
            Tool::Dodge => "Sobreexponer / subexponer",
            Tool::Smudge => "Dedo",
            Tool::Fill => "Cubo de pintura",
            Tool::Gradient => "Degradado",
            Tool::Shape => "Formas y líneas",
            Tool::Text => "Texto",
            Tool::Picker => "Cuentagotas",
            Tool::Hand => "Mano",
            Tool::Zoom => "Zoom",
        }
    }

    fn key(self) -> Key {
        match self {
            Tool::Move => Key::V,
            Tool::Marquee => Key::M,
            Tool::Lasso => Key::L,
            Tool::Wand => Key::W,
            Tool::Crop => Key::C,
            Tool::Brush => Key::B,
            Tool::Eraser => Key::E,
            Tool::Clone => Key::S,
            Tool::BlurBrush => Key::R,
            Tool::Dodge => Key::O,
            Tool::Smudge => Key::J,
            Tool::Fill => Key::K,
            Tool::Gradient => Key::G,
            Tool::Shape => Key::U,
            Tool::Text => Key::T,
            Tool::Picker => Key::I,
            Tool::Hand => Key::H,
            Tool::Zoom => Key::Z,
        }
    }

    fn icon(self) -> Icon {
        match self {
            Tool::Move => Icon::Move,
            Tool::Marquee => Icon::Marquee,
            Tool::Lasso => Icon::Lasso,
            Tool::Wand => Icon::Wand,
            Tool::Crop => Icon::Crop,
            Tool::Brush => Icon::Brush,
            Tool::Eraser => Icon::Eraser,
            Tool::Clone => Icon::Clone,
            Tool::BlurBrush => Icon::BlurDrop,
            Tool::Dodge => Icon::Dodge,
            Tool::Smudge => Icon::Smudge,
            Tool::Fill => Icon::Fill,
            Tool::Gradient => Icon::Gradient,
            Tool::Shape => Icon::Shape,
            Tool::Text => Icon::Text,
            Tool::Picker => Icon::Picker,
            Tool::Hand => Icon::Hand,
            Tool::Zoom => Icon::Zoom,
        }
    }

    /// Herramientas que modifican píxeles de la capa activa.
    fn edits_pixels(self) -> bool {
        matches!(
            self,
            Tool::Move | Tool::Brush | Tool::Eraser | Tool::Clone | Tool::BlurBrush | Tool::Dodge | Tool::Smudge | Tool::Fill | Tool::Gradient | Tool::Shape | Tool::Text
        )
    }

    /// Herramientas que pintan con la punta del pincel.
    fn is_brush(self) -> bool {
        matches!(self, Tool::Brush | Tool::Eraser | Tool::Clone | Tool::BlurBrush | Tool::Dodge | Tool::Smudge)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ShapeKind {
    Rect,
    Ellipse,
    Line,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum SelMode {
    New,
    Add,
    Subtract,
}

enum Pending {
    New,
    Open(Option<PathBuf>),
    Quit,
}

enum Dialog {
    NewDoc { w: u32, h: u32, transparent: bool },
    Adjust { adj: Adjustment, original: RgbaImage, layer: usize },
    Resize { w: u32, h: u32, keep: bool },
    Discard(Pending),
    Shortcuts,
    About,
    Error(String),
    Text { pos: (f32, f32), text: String, layer: usize },
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ColorTab {
    Picker,
    Swatches,
}

const PALETTE: [[u8; 3]; 24] = [
    [0, 0, 0],
    [64, 64, 64],
    [128, 128, 128],
    [192, 192, 192],
    [255, 255, 255],
    [127, 29, 29],
    [239, 68, 68],
    [249, 115, 22],
    [234, 179, 8],
    [253, 230, 138],
    [132, 204, 22],
    [34, 197, 94],
    [20, 83, 45],
    [20, 184, 166],
    [6, 182, 212],
    [59, 130, 246],
    [30, 58, 138],
    [99, 102, 241],
    [168, 85, 247],
    [236, 72, 153],
    [244, 114, 182],
    [120, 53, 15],
    [180, 130, 90],
    [30, 41, 59],
];

const PRESETS: [(&str, u32, u32); 6] = [
    ("1920 × 1080 (HD)", 1920, 1080),
    ("1280 × 800", 1280, 800),
    ("1080 × 1080 (cuadrado)", 1080, 1080),
    ("1080 × 1920 (historia)", 1080, 1920),
    ("2480 × 3508 (A4 a 300 ppp)", 2480, 3508),
    ("800 × 600", 800, 600),
];

type ImageOp = fn(&RgbaImage) -> RgbaImage;
/// Contorno de la selección: (versión, tamaño del lienzo, segmentos).
type OutlineCache = (u64, (u32, u32), Vec<[(u32, u32); 2]>);

struct MoveDrag {
    original: RgbaImage,
    start: (f32, f32),
    offset: (i64, i64),
}

pub struct PhotocraftApp {
    doc: Document,
    tool: Tool,
    primary: Color32,
    secondary: Color32,
    size: f32,
    hardness: f32,
    flow: f32,
    tolerance: u8,
    shape_kind: ShapeKind,
    marquee_ellipse: bool,
    sel_mode: SelMode,
    wand_tolerance: u8,
    wand_contiguous: bool,
    wand_all_layers: bool,
    lasso_pts: Vec<(f32, f32)>,
    clone_src: Option<(f32, f32)>,
    clone_offset: (i64, i64),
    stroke_base: Option<RgbaImage>,
    strength: f32,
    burn: bool,
    fonts: Vec<crate::text::FontEntry>,
    font_idx: usize,
    text_size: f32,
    outline: Option<OutlineCache>,
    shape_filled: bool,
    shape_stroke: f32,
    zoom: f32,
    pan: Vec2,
    fit_next: bool,
    texture: Option<TextureHandle>,
    thumbs: Vec<TextureHandle>,
    thumbs_rev: u64,
    stroking: bool,
    last_pos: (f32, f32),
    drag_from: Option<(f32, f32)>,
    move_drag: Option<MoveDrag>,
    crop_rect: Option<IRect>,
    renaming: Option<usize>,
    color_tab: ColorTab,
    hex: String,
    dialog: Option<Dialog>,
    status: String,
    hover_px: Option<(u32, u32)>,
    allow_close: bool,
    title: String,
    /// Sin diálogos del sistema ni archivos de recuperación (pruebas automáticas).
    headless: bool,
    /// Errores internos capturados durante la sesión.
    pub internal_errors: u32,
}

fn tex_options() -> TextureOptions {
    TextureOptions { magnification: egui::TextureFilter::Nearest, ..TextureOptions::LINEAR }
}

fn rgba(c: Color32) -> [u8; 4] {
    c.to_srgba_unmultiplied()
}

fn to_hex(c: Color32) -> String {
    format!("{:02X}{:02X}{:02X}", c.r(), c.g(), c.b())
}

fn parse_hex(s: &str) -> Option<Color32> {
    let s = s.trim().trim_start_matches('#');
    if s.len() != 6 {
        return None;
    }
    let v = u32::from_str_radix(s, 16).ok()?;
    Some(Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8))
}

/// Rectángulo de píxeles entre dos puntos de la imagen, recortado al lienzo.
fn rect_between(a: (f32, f32), b: (f32, f32), w: u32, h: u32) -> IRect {
    IRect::clamped(
        a.0.min(b.0).floor() as i64,
        a.1.min(b.1).floor() as i64,
        a.0.max(b.0).ceil() as i64,
        a.1.max(b.1).ceil() as i64,
        w,
        h,
    )
}

impl PhotocraftApp {
    pub fn new(cc: &eframe::CreationContext<'_>, path: Option<PathBuf>) -> Self {
        Self::create(&cc.egui_ctx, path)
    }

    /// App sin ventana para pruebas automáticas.
    #[cfg(test)]
    pub fn headless(ctx: &egui::Context, doc: Document) -> Self {
        let mut app = Self::create(ctx, None);
        app.doc = doc;
        app.headless = true;
        app
    }

    fn create(ctx: &egui::Context, path: Option<PathBuf>) -> Self {
        theme::apply(ctx);
        let mut status = String::from("Listo");
        let doc = match path.as_deref().map(project::open) {
            Some(Ok(d)) => d,
            Some(Err(e)) => {
                status = e;
                Document::new(1280, 800, false)
            }
            None => Document::new(1280, 800, false),
        };
        let primary = Color32::from_rgb(20, 20, 24);
        Self {
            doc,
            tool: Tool::Brush,
            primary,
            secondary: Color32::WHITE,
            size: 24.0,
            hardness: 0.7,
            flow: 1.0,
            tolerance: 32,
            shape_kind: ShapeKind::Rect,
            marquee_ellipse: false,
            sel_mode: SelMode::New,
            wand_tolerance: 32,
            wand_contiguous: true,
            wand_all_layers: false,
            lasso_pts: Vec::new(),
            clone_src: None,
            clone_offset: (0, 0),
            stroke_base: None,
            strength: 0.5,
            burn: false,
            fonts: Vec::new(),
            font_idx: 0,
            text_size: 64.0,
            outline: None,
            shape_filled: true,
            shape_stroke: 6.0,
            zoom: 1.0,
            pan: Vec2::ZERO,
            fit_next: true,
            texture: None,
            thumbs: Vec::new(),
            thumbs_rev: u64::MAX,
            stroking: false,
            last_pos: (0.0, 0.0),
            drag_from: None,
            move_drag: None,
            crop_rect: None,
            renaming: None,
            color_tab: ColorTab::Picker,
            hex: to_hex(primary),
            dialog: None,
            status,
            hover_px: None,
            allow_close: false,
            title: String::new(),
            headless: false,
            internal_errors: 0,
        }
    }

    fn file_dialog(&self) -> Option<rfd::FileDialog> {
        (!self.headless).then(rfd::FileDialog::new)
    }

    fn set_tool(&mut self, t: Tool) {
        if t == self.tool {
            return;
        }
        // Termina cualquier arrastre a medias de la herramienta anterior.
        self.stroking = false;
        self.drag_from = None;
        self.move_drag = None;
        if t != Tool::Crop {
            self.crop_rect = None;
        }
        self.tool = t;
    }

    /// Hay una acción de ratón a medias sobre el lienzo.
    fn busy(&self) -> bool {
        self.stroking || self.move_drag.is_some() || self.drag_from.is_some()
    }

    fn doc_name(&self) -> String {
        self.doc
            .path
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Sin título".into())
    }

    fn set_doc(&mut self, doc: Document) {
        self.doc = doc;
        self.texture = None;
        self.thumbs_rev = u64::MAX;
        self.fit_next = true;
        self.stroking = false;
        self.drag_from = None;
        self.move_drag = None;
        self.crop_rect = None;
        self.renaming = None;
    }

    /// Comprueba que la capa activa se puede editar; si no, avisa.
    fn editable(&mut self) -> bool {
        let l = &self.doc.layers[self.doc.active];
        if l.locked {
            self.status = format!("La capa «{}» está bloqueada", l.name);
            false
        } else {
            true
        }
    }

    // ---------- archivos ----------

    fn request(&mut self, p: Pending) {
        if self.doc.modified {
            self.dialog = Some(Dialog::Discard(p));
        } else {
            self.run_pending(p);
        }
    }

    fn run_pending(&mut self, p: Pending) {
        match p {
            Pending::New => self.dialog = Some(Dialog::NewDoc { w: 1920, h: 1080, transparent: false }),
            Pending::Open(path) => self.open(path),
            Pending::Quit => self.allow_close = true,
        }
    }

    fn open(&mut self, path: Option<PathBuf>) {
        let path = path.or_else(|| {
            self.file_dialog()?
                .set_title("Abrir")
                .add_filter("Imágenes y proyectos", &["png", "jpg", "jpeg", "xpc"])
                .pick_file()
        });
        let Some(path) = path else { return };
        match project::open(&path) {
            Ok(d) => {
                self.status = format!("Abierto: {}", path.display());
                self.set_doc(d);
            }
            Err(e) => self.dialog = Some(Dialog::Error(e)),
        }
    }

    fn import_layer(&mut self) {
        let Some(path) = self.file_dialog().and_then(|d| d
            .set_title("Importar como capa")
            .add_filter("Imágenes", &["png", "jpg", "jpeg"])
            .pick_file())
        else {
            return;
        };
        match project::load_image(&path) {
            Ok(img) => {
                let name = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                self.doc.add_image_layer(name, &img);
                self.status = "Imagen importada como capa nueva".into();
            }
            Err(e) => self.dialog = Some(Dialog::Error(e)),
        }
    }

    /// Guarda el proyecto. Devuelve true si se ha guardado.
    fn save(&mut self, ask: bool) -> bool {
        let existing = self.doc.path.clone().filter(|p| project::is_project(p));
        let path = match existing {
            Some(p) if !ask => Some(p),
            _ => {
                let stem = self.doc.path.as_ref().and_then(|p| p.file_stem()).map(|s| s.to_string_lossy().into_owned());
                self.file_dialog()
                    .and_then(|d| {
                        d.set_title("Guardar proyecto")
                            .add_filter("Proyecto de Photocraft", &["xpc"])
                            .set_file_name(format!("{}.xpc", stem.unwrap_or_else(|| "sin título".into())))
                            .save_file()
                    })
                    .map(|p| if project::is_project(&p) { p } else { p.with_extension("xpc") })
            }
        };
        let Some(path) = path else { return false };
        match project::save_project(&self.doc, &path) {
            Ok(()) => {
                self.doc.path = Some(path.clone());
                self.doc.modified = false;
                self.status = format!("Guardado: {}", path.display());
                true
            }
            Err(e) => {
                self.dialog = Some(Dialog::Error(e));
                false
            }
        }
    }

    fn export(&mut self) {
        let stem = self.doc.path.as_ref().and_then(|p| p.file_stem()).map(|s| s.to_string_lossy().into_owned());
        let Some(mut path) = self.file_dialog().and_then(|d| d
            .set_title("Exportar imagen")
            .add_filter("PNG", &["png"])
            .add_filter("JPEG", &["jpg", "jpeg"])
            .set_file_name(format!("{}.png", stem.unwrap_or_else(|| "imagen".into())))
            .save_file())
        else {
            return;
        };
        if path.extension().is_none() {
            path.set_extension("png");
        }
        match project::export(&self.doc, &path) {
            Ok(()) => self.status = format!("Exportado: {}", path.display()),
            Err(e) => self.dialog = Some(Dialog::Error(e)),
        }
    }

    // ---------- acciones de edición ----------

    fn undo(&mut self) {
        self.crop_rect = None;
        self.status = if self.doc.undo() { "Deshecho".into() } else { "Nada que deshacer".into() };
    }

    fn redo(&mut self) {
        self.crop_rect = None;
        self.status = if self.doc.redo() { "Rehecho".into() } else { "Nada que rehacer".into() };
    }

    /// Imagen ajustada que respeta la selección.
    fn adjusted(&self, adj: &Adjustment, original: &RgbaImage) -> RgbaImage {
        let mut out = adj.apply(original);
        self.doc.keep_outside_selection(original, &mut out);
        out
    }

    fn quick_filter(&mut self, name: &str, f: ImageOp) {
        if !self.editable() {
            return;
        }
        self.doc.checkpoint_layer();
        let original = self.doc.active_layer().pixels.clone();
        let mut out = f(&original);
        self.doc.keep_outside_selection(&original, &mut out);
        self.doc.active_layer().pixels = out;
        self.doc.mark_all_dirty();
        self.status = format!("{name} aplicado");
    }

    fn open_adjust(&mut self, adj: Adjustment) {
        if !self.editable() {
            return;
        }
        let original = self.doc.active_layer().pixels.clone();
        self.doc.active_layer().pixels = self.adjusted(&adj, &original);
        self.doc.mark_all_dirty();
        self.dialog = Some(Dialog::Adjust { adj, original, layer: self.doc.active });
    }

    fn fill_area(&mut self, c: [u8; 4]) {
        if !self.editable() {
            return;
        }
        let area = self.doc.edit_area();
        self.doc.checkpoint_layer();
        let px = &mut self.doc.active_layer().pixels;
        for y in area.y0..area.y1 {
            for x in area.x0..area.x1 {
                px.put_pixel(x, y, image::Rgba(c));
            }
        }
        self.doc.mark_dirty(area);
    }

    fn clear_area(&mut self) {
        if self.editable() {
            self.doc.clear_selection_pixels();
            self.status = "Contenido borrado".into();
        }
    }

    fn select_all(&mut self) {
        let full = self.doc.full_rect();
        self.doc.set_selection(Selection::rect(full, self.doc.width, self.doc.height));
        self.status = "Todo seleccionado".into();
    }

    fn deselect(&mut self) {
        self.doc.set_selection(None);
        self.status = "Selección quitada".into();
    }

    fn invert_selection(&mut self) {
        let inv = match &self.doc.selection {
            Some(s) => s.inverted(),
            None => Selection::rect(self.doc.full_rect(), self.doc.width, self.doc.height),
        };
        self.doc.set_selection(inv);
        self.status = "Selección invertida".into();
    }

    /// Aplica una selección nueva según el modo (o Mayús = añadir, Alt = restar).
    fn apply_selection(&mut self, new: Option<Selection>, shift: bool, alt: bool) {
        let mode = if shift { SelMode::Add } else if alt { SelMode::Subtract } else { self.sel_mode };
        let result = match (mode, &self.doc.selection, new) {
            (SelMode::New, _, n) => n,
            (SelMode::Add, Some(cur), Some(n)) => cur.combine(&n, true),
            (SelMode::Add, None, n) => n,
            (SelMode::Subtract, Some(cur), Some(n)) => cur.combine(&n, false),
            (SelMode::Subtract, cur, None) => cur.clone(),
            (SelMode::Subtract, None, Some(_)) => None,
            (SelMode::Add, cur, None) => cur.clone(),
        };
        self.status = match &result {
            Some(s) => format!("Selección de {} × {} px", s.bounds.width(), s.bounds.height()),
            None => "Sin selección".into(),
        };
        self.doc.set_selection(result);
    }

    fn ensure_fonts(&mut self) {
        if self.fonts.is_empty() {
            self.fonts = crate::text::available_fonts();
        }
    }

    /// Abre el diálogo de texto en `pos` con una capa nueva para la vista previa.
    fn start_text(&mut self, pos: (f32, f32)) {
        if !self.editable() {
            return;
        }
        self.ensure_fonts();
        if self.fonts.is_empty() {
            self.dialog = Some(Dialog::Error("No se ha encontrado ninguna fuente.".into()));
            return;
        }
        self.doc.add_layer();
        self.doc.active_layer().name = "Texto".into();
        let layer = self.doc.active;
        self.dialog = Some(Dialog::Text { pos, text: String::new(), layer });
    }

    fn render_text_layer(&mut self, pos: (f32, f32), text: &str, layer: usize) {
        let Some(font) = self.fonts.get(self.font_idx).map(|f| f.font.clone()) else { return };
        // El texto va en su propia capa y no se recorta por la selección.
        let clip = self.doc.full_rect();
        let (w, h) = (self.doc.width, self.doc.height);
        let Some(l) = self.doc.layers.get_mut(layer) else { return };
        l.pixels = RgbaImage::new(w, h);
        crate::text::draw(&mut l.pixels, &font, text, self.text_size, rgba(self.primary), pos, clip);
        let name: String = text.lines().next().unwrap_or("").chars().take(24).collect();
        l.name = if name.trim().is_empty() { "Texto".into() } else { name };
        self.doc.mark_all_dirty();
    }

    fn apply_crop(&mut self) {
        if let Some(r) = self.crop_rect.take()
            && r.width() >= 1 && r.height() >= 1 {
                self.doc.crop(r);
                self.texture = None;
                self.fit_next = true;
                self.status = format!("Recortado a {} × {}", r.width(), r.height());
            }
    }

    fn crop_to_selection(&mut self) {
        if let Some(sel) = &self.doc.selection {
            self.crop_rect = Some(sel.bounds);
            self.apply_crop();
        }
    }

    fn set_primary(&mut self, c: Color32) {
        self.primary = c;
        self.hex = to_hex(c);
    }

    fn swap_colors(&mut self) {
        std::mem::swap(&mut self.primary, &mut self.secondary);
        self.hex = to_hex(self.primary);
    }

    fn reset_colors(&mut self) {
        self.secondary = Color32::WHITE;
        self.set_primary(Color32::BLACK);
    }

    // ---------- atajos ----------

    fn shortcuts(&mut self, ctx: &egui::Context) {
        if self.dialog.is_some() {
            return;
        }
        let cmd = Modifiers::COMMAND;
        let cmd_shift = Modifiers::COMMAND | Modifiers::SHIFT;
        let typing = ctx.wants_keyboard_input();
        let hit = |m: Modifiers, k: Key| ctx.input_mut(|i| i.consume_shortcut(&KeyboardShortcut::new(m, k)));
        // Mientras se escribe en un campo, Ctrl+Z/A/D/I son del campo de texto.
        if !typing && !self.busy() {
            if hit(cmd_shift, Key::Z) || hit(cmd, Key::Y) {
                self.redo();
            } else if hit(cmd, Key::Z) {
                self.undo();
            }
            if hit(cmd, Key::A) {
                self.select_all();
            }
            if hit(cmd, Key::D) {
                self.deselect();
            }
            if hit(cmd_shift, Key::I) {
                self.invert_selection();
            } else if hit(cmd, Key::I) {
                self.quick_filter("Invertir", adjust::invert);
            }
        }
        if hit(cmd_shift, Key::S) {
            self.save(true);
        } else if hit(cmd, Key::S) {
            self.save(false);
        }
        if hit(cmd, Key::N) {
            self.request(Pending::New);
        }
        if hit(cmd, Key::O) {
            self.request(Pending::Open(None));
        }
        if hit(cmd, Key::E) {
            self.export();
        }
        if hit(cmd, Key::Num0) {
            self.fit_next = true;
        }
        if hit(cmd, Key::Num1) {
            self.zoom = 1.0;
        }
        if typing {
            return;
        }
        let mut actions: Vec<Key> = Vec::new();
        ctx.input(|i| {
            // El texto tecleado funciona con cualquier distribución de teclado
            // (en el teclado español «[» y «]» van con AltGr).
            for e in &i.events {
                if let egui::Event::Text(t) = e {
                    match t.as_str() {
                        "[" => self.size = (self.size / 1.2).max(1.0),
                        "]" => self.size = (self.size * 1.2).min(500.0),
                        "+" => self.zoom = (self.zoom * 1.25).clamp(0.02, 64.0),
                        "-" => self.zoom = (self.zoom / 1.25).clamp(0.02, 64.0),
                        _ => {}
                    }
                }
            }
            for k in [Key::Enter, Key::Escape, Key::Delete, Key::Backspace] {
                if i.key_pressed(k) {
                    actions.push(k);
                }
            }
            if i.modifiers.any() {
                return;
            }
            for t in Tool::ALL {
                if i.key_pressed(t.key()) {
                    actions.push(t.key());
                }
            }
            for k in [Key::X, Key::D] {
                if i.key_pressed(k) {
                    actions.push(k);
                }
            }
        });
        for k in actions {
            if let Some(t) = Tool::ALL.into_iter().find(|t| t.key() == k) {
                self.set_tool(t);
                continue;
            }
            match k {
                Key::X => self.swap_colors(),
                Key::D => self.reset_colors(),
                Key::Enter if self.crop_rect.is_some() => self.apply_crop(),
                Key::Escape => {
                    if self.crop_rect.take().is_none() {
                        self.deselect();
                    }
                }
                Key::Delete | Key::Backspace => self.clear_area(),
                _ => {}
            }
        }
    }

    // ---------- barra de menús ----------

    fn menu_bar(&mut self, ui: &mut egui::Ui) {
        egui::menu::bar(ui, |ui| {
            let (r, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
            icons::paint_logo(ui.painter(), r);
            ui.menu_button("Archivo", |ui| {
                if ui.button("Nuevo…            Ctrl+N").clicked() {
                    ui.close_menu();
                    self.request(Pending::New);
                }
                if ui.button("Abrir…             Ctrl+O").clicked() {
                    ui.close_menu();
                    self.request(Pending::Open(None));
                }
                if ui.button("Importar como capa…").clicked() {
                    ui.close_menu();
                    self.import_layer();
                }
                ui.separator();
                if ui.button("Guardar proyecto   Ctrl+S").clicked() {
                    ui.close_menu();
                    self.save(false);
                }
                if ui.button("Guardar como…  Ctrl+Mayús+S").clicked() {
                    ui.close_menu();
                    self.save(true);
                }
                if ui.button("Exportar PNG/JPG…  Ctrl+E").clicked() {
                    ui.close_menu();
                    self.export();
                }
                ui.separator();
                if ui.button("Salir").clicked() {
                    ui.close_menu();
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
            ui.menu_button("Editar", |ui| {
                if ui.add_enabled(self.doc.can_undo(), egui::Button::new("Deshacer   Ctrl+Z")).clicked() {
                    ui.close_menu();
                    self.undo();
                }
                if ui.add_enabled(self.doc.can_redo(), egui::Button::new("Rehacer    Ctrl+Mayús+Z")).clicked() {
                    ui.close_menu();
                    self.redo();
                }
                ui.separator();
                if ui.button("Rellenar con color principal").clicked() {
                    ui.close_menu();
                    self.fill_area(rgba(self.primary));
                }
                if ui.button("Borrar   Supr").clicked() {
                    ui.close_menu();
                    self.clear_area();
                }
            });
            ui.menu_button("Imagen", |ui| {
                if ui.button("Tamaño de imagen…").clicked() {
                    ui.close_menu();
                    self.dialog = Some(Dialog::Resize { w: self.doc.width, h: self.doc.height, keep: true });
                }
                if ui.add_enabled(self.doc.selection.is_some(), egui::Button::new("Recortar a la selección")).clicked() {
                    ui.close_menu();
                    self.crop_to_selection();
                }
                ui.separator();
                let ops: [(&str, ImageOp); 5] = [
                    ("Voltear horizontal", image::imageops::flip_horizontal),
                    ("Voltear vertical", image::imageops::flip_vertical),
                    ("Rotar 90° a la derecha", image::imageops::rotate90),
                    ("Rotar 90° a la izquierda", image::imageops::rotate270),
                    ("Rotar 180°", image::imageops::rotate180),
                ];
                for (name, f) in ops {
                    if ui.button(name).clicked() {
                        ui.close_menu();
                        self.doc.transform_all(f);
                        self.texture = None;
                        self.status = name.into();
                    }
                }
                ui.separator();
                if ui.button("Acoplar imagen").clicked() {
                    ui.close_menu();
                    self.doc.flatten();
                }
            });
            ui.menu_button("Capa", |ui| {
                let n = self.doc.layers.len();
                let a = self.doc.active;
                for (label, enabled, act) in [
                    ("Nueva capa", true, 0),
                    ("Duplicar capa", true, 1),
                    ("Eliminar capa", n > 1, 2),
                    ("Subir", a + 1 < n, 3),
                    ("Bajar", a > 0, 4),
                    ("Fusionar hacia abajo", a > 0, 5),
                ] {
                    if ui.add_enabled(enabled, egui::Button::new(label)).clicked() {
                        ui.close_menu();
                        self.layer_action(act);
                    }
                }
            });
            ui.menu_button("Selección", |ui| {
                if ui.button("Todo   Ctrl+A").clicked() {
                    ui.close_menu();
                    self.select_all();
                }
                if ui.add_enabled(self.doc.selection.is_some(), egui::Button::new("Deseleccionar   Ctrl+D")).clicked() {
                    ui.close_menu();
                    self.deselect();
                }
                if ui.button("Invertir   Ctrl+Mayús+I").clicked() {
                    ui.close_menu();
                    self.invert_selection();
                }
            });
            ui.menu_button("Ajustes", |ui| {
                for (_, name, a) in adjust_dialogs() {
                    if ui.button(format!("{name}…")).clicked() {
                        ui.close_menu();
                        self.open_adjust(a);
                    }
                }
                ui.separator();
                for (_, name, f) in quick_filters() {
                    if ui.button(name).clicked() {
                        ui.close_menu();
                        self.quick_filter(name, f);
                    }
                }
            });
            ui.menu_button("Filtros", |ui| {
                for a in [Adjustment::Blur { radius: 4.0 }, Adjustment::Sharpen { amount: 80.0 }] {
                    if ui.button(format!("{}…", a.title())).clicked() {
                        ui.close_menu();
                        self.open_adjust(a);
                    }
                }
            });
            ui.menu_button("Vista", |ui| {
                if ui.button("Acercar   +").clicked() {
                    self.zoom = (self.zoom * 1.25).clamp(0.02, 64.0);
                }
                if ui.button("Alejar    −").clicked() {
                    self.zoom = (self.zoom / 1.25).clamp(0.02, 64.0);
                }
                if ui.button("Ajustar a la ventana   Ctrl+0").clicked() {
                    ui.close_menu();
                    self.fit_next = true;
                }
                if ui.button("Tamaño real (100 %)   Ctrl+1").clicked() {
                    ui.close_menu();
                    self.zoom = 1.0;
                }
            });
            ui.menu_button("Ayuda", |ui| {
                if ui.button("Atajos de teclado").clicked() {
                    ui.close_menu();
                    self.dialog = Some(Dialog::Shortcuts);
                }
                if ui.button("Acerca de Photocraft").clicked() {
                    ui.close_menu();
                    self.dialog = Some(Dialog::About);
                }
            });
        });
    }

    /// 0 nueva, 1 duplicar, 2 eliminar, 3 subir, 4 bajar, 5 fusionar abajo.
    fn layer_action(&mut self, act: u8) {
        self.renaming = None;
        match act {
            0 => self.doc.add_layer(),
            1 => self.doc.duplicate_layer(),
            2 => {
                self.doc.delete_layer();
            }
            3 => {
                self.doc.move_layer(true);
            }
            4 => {
                self.doc.move_layer(false);
            }
            5 => {
                self.doc.merge_down();
            }
            _ => {}
        }
    }

    // ---------- barra de opciones ----------

    fn options_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_centered(|ui| {
            let r = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::hover()).0;
            icons::paint(ui.painter(), r, self.tool.icon(), theme::ACCENT_HOVER);
            ui.label(RichText::new(self.tool.label()).strong());
            ui.separator();
            let has_sel = self.doc.selection.is_some();
            match self.tool {
                Tool::Move => {
                    ui.label(if has_sel {
                        "Arrastra para mover lo seleccionado en la capa activa."
                    } else {
                        "Arrastra para mover la capa activa."
                    });
                }
                Tool::Marquee | Tool::Lasso | Tool::Wand => {
                    if self.tool == Tool::Marquee {
                        ui.selectable_value(&mut self.marquee_ellipse, false, "Rectangular");
                        ui.selectable_value(&mut self.marquee_ellipse, true, "Elíptico");
                        ui.separator();
                    }
                    if self.tool == Tool::Wand {
                        ui.label("Tolerancia");
                        ui.add(egui::DragValue::new(&mut self.wand_tolerance).range(0..=255));
                        ui.checkbox(&mut self.wand_contiguous, "Contiguo");
                        ui.checkbox(&mut self.wand_all_layers, "Todas las capas");
                        ui.separator();
                    }
                    ui.selectable_value(&mut self.sel_mode, SelMode::New, "Nueva");
                    ui.selectable_value(&mut self.sel_mode, SelMode::Add, "Añadir (Mayús)");
                    ui.selectable_value(&mut self.sel_mode, SelMode::Subtract, "Restar (Alt)");
                    ui.separator();
                    if ui.add_enabled(has_sel, egui::Button::new("Invertir")).clicked() {
                        self.invert_selection();
                    }
                    if ui.add_enabled(has_sel, egui::Button::new("Deseleccionar")).clicked() {
                        self.deselect();
                    }
                    if ui.add_enabled(has_sel, egui::Button::new("Recortar")).clicked() {
                        self.crop_to_selection();
                    }
                }
                Tool::Crop => match self.crop_rect {
                    Some(r) => {
                        ui.label(format!("Nuevo tamaño: {} × {} px", r.width(), r.height()));
                        if ui.add(theme::primary_button("Recortar (Intro)")).clicked() {
                            self.apply_crop();
                        }
                        if ui.button("Cancelar  (Esc)").clicked() {
                            self.crop_rect = None;
                        }
                    }
                    None => {
                        ui.label("Arrastra sobre la imagen para marcar la zona que quieres conservar.");
                    }
                },
                Tool::Brush | Tool::Eraser | Tool::Clone | Tool::BlurBrush | Tool::Dodge | Tool::Smudge => {
                    ui.label("Tamaño");
                    ui.add(egui::DragValue::new(&mut self.size).range(1.0..=500.0).speed(0.5).suffix(" px"));
                    ui.label("Dureza");
                    let mut hard = self.hardness * 100.0;
                    if ui.add(egui::DragValue::new(&mut hard).range(0.0..=100.0).suffix(" %")).changed() {
                        self.hardness = hard / 100.0;
                    }
                    match self.tool {
                        Tool::Brush | Tool::Eraser | Tool::Clone => {
                            ui.label("Flujo");
                            let mut flow = self.flow * 100.0;
                            if ui.add(egui::DragValue::new(&mut flow).range(1.0..=100.0).suffix(" %")).changed() {
                                self.flow = flow / 100.0;
                            }
                        }
                        Tool::Dodge => {
                            ui.selectable_value(&mut self.burn, false, "Sobreexponer");
                            ui.selectable_value(&mut self.burn, true, "Subexponer");
                            ui.label("Exposición");
                            let mut e = self.strength * 100.0;
                            if ui.add(egui::DragValue::new(&mut e).range(1.0..=100.0).suffix(" %")).changed() {
                                self.strength = e / 100.0;
                            }
                        }
                        _ => {
                            ui.label("Intensidad");
                            let mut e = self.strength * 100.0;
                            if ui.add(egui::DragValue::new(&mut e).range(1.0..=100.0).suffix(" %")).changed() {
                                self.strength = e / 100.0;
                            }
                        }
                    }
                    if self.tool == Tool::Clone {
                        ui.separator();
                        ui.label(match self.clone_src {
                            Some((x, y)) => format!("Origen: {:.0}, {:.0} · Alt+clic para cambiarlo", x, y),
                            None => "Alt+clic para elegir el origen".into(),
                        });
                    }
                }
                Tool::Fill => {
                    ui.label("Tolerancia");
                    ui.add(egui::Slider::new(&mut self.tolerance, 0..=255));
                }
                Tool::Gradient => {
                    ui.label("Del color principal al secundario. Arrastra sobre el lienzo.");
                }
                Tool::Shape => {
                    ui.selectable_value(&mut self.shape_kind, ShapeKind::Rect, "Rectángulo");
                    ui.selectable_value(&mut self.shape_kind, ShapeKind::Ellipse, "Elipse");
                    ui.selectable_value(&mut self.shape_kind, ShapeKind::Line, "Línea");
                    ui.separator();
                    if self.shape_kind != ShapeKind::Line {
                        ui.selectable_value(&mut self.shape_filled, true, "Relleno");
                        ui.selectable_value(&mut self.shape_filled, false, "Contorno");
                    }
                    if self.shape_kind == ShapeKind::Line || !self.shape_filled {
                        ui.label("Grosor");
                        ui.add(egui::DragValue::new(&mut self.shape_stroke).range(1.0..=200.0).suffix(" px"));
                    }
                }
                Tool::Text => {
                    self.ensure_fonts();
                    ui.label("Fuente");
                    let name = self.fonts.get(self.font_idx).map(|f| f.name.clone()).unwrap_or_default();
                    egui::ComboBox::from_id_salt("fuente-barra").width(200.0).selected_text(name).show_ui(ui, |ui| {
                        for (i, f) in self.fonts.iter().enumerate() {
                            ui.selectable_value(&mut self.font_idx, i, &f.name);
                        }
                    });
                    ui.label("Tamaño");
                    ui.add(egui::DragValue::new(&mut self.text_size).range(4.0..=1000.0).suffix(" px"));
                    ui.label("Haz clic en la imagen donde quieras escribir.");
                }
                Tool::Picker => {
                    ui.label("Haz clic en la imagen para tomar su color como principal.");
                }
                Tool::Hand | Tool::Zoom => {
                    if self.tool == Tool::Zoom {
                        if ui.button("Acercar").clicked() {
                            self.zoom = (self.zoom * 1.25).clamp(0.02, 64.0);
                        }
                        if ui.button("Alejar").clicked() {
                            self.zoom = (self.zoom / 1.25).clamp(0.02, 64.0);
                        }
                    }
                    if ui.button("Ajustar a la ventana").clicked() {
                        self.fit_next = true;
                    }
                    if ui.button("100 %").clicked() {
                        self.zoom = 1.0;
                    }
                    ui.label(if self.tool == Tool::Zoom { "Clic: acercar · Alt+clic: alejar" } else { "Arrastra para mover la vista" });
                }
            }
        });
    }

    // ---------- barra de herramientas ----------

    fn tools_panel(&mut self, ui: &mut egui::Ui) {
        ui.add_space(4.0);
        // Los botones se encogen si la ventana es baja, para que quepan todas las herramientas.
        let btn = ((ui.available_height() - 120.0) / (Tool::ALL.len() as f32 + 1.5)).clamp(22.0, 34.0);
        ui.vertical_centered(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            for (i, t) in Tool::ALL.into_iter().enumerate() {
                if i > 0 && Tool::GROUP_ENDS.contains(&(i - 1)) {
                    ui.add_space(2.0);
                    ui.separator();
                }
                let tip = format!("{} ({:?})", t.label(), t.key());
                if icons::button(ui, t.icon(), btn, self.tool == t, true, &tip).clicked() {
                    self.set_tool(t);
                }
            }
            ui.add_space(10.0);
            // Colores principal y secundario
            let (rect, resp) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::click());
            let p = ui.painter();
            let back = Rect::from_min_size(rect.min + vec2(14.0, 14.0), vec2(24.0, 24.0));
            let front = Rect::from_min_size(rect.min + vec2(2.0, 2.0), vec2(24.0, 24.0));
            p.rect(back, 3.0, self.secondary, Stroke::new(1.5_f32, theme::BORDER));
            p.rect(front, 3.0, self.primary, Stroke::new(1.5_f32, Color32::WHITE));
            if resp.on_hover_text("Clic: intercambiar colores (X)").clicked() {
                self.swap_colors();
            }
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.add_space(3.0);
                if icons::button(ui, Icon::Reset, 18.0, false, true, "Blanco y negro (D)").clicked() {
                    self.reset_colors();
                }
                if icons::button(ui, Icon::Swap, 18.0, false, true, "Intercambiar (X)").clicked() {
                    self.swap_colors();
                }
            });
        });
    }

    // ---------- paneles de la derecha ----------

    fn side_panel(&mut self, ui: &mut egui::Ui) {
        // Color
        panel_tabs(ui, &mut self.color_tab, &[(ColorTab::Picker, "Color"), (ColorTab::Swatches, "Muestras")]);
        match self.color_tab {
            ColorTab::Picker => {
                let mut c = self.primary;
                ui.spacing_mut().slider_width = ui.available_width() - 20.0;
                if egui::color_picker::color_picker_color32(ui, &mut c, egui::color_picker::Alpha::Opaque) {
                    self.set_primary(c);
                }
                ui.horizontal(|ui| {
                    ui.label("#");
                    let r = ui.add(egui::TextEdit::singleline(&mut self.hex).desired_width(70.0).char_limit(7));
                    if (r.lost_focus() || r.changed())
                        && let Some(c) = parse_hex(&self.hex) {
                            self.primary = c;
                        }
                });
            }
            ColorTab::Swatches => {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(3.0, 3.0);
                    for c in PALETTE {
                        let col = Color32::from_rgb(c[0], c[1], c[2]);
                        let (r, resp) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::click());
                        ui.painter().rect(r, 3.0, col, Stroke::new(1.0_f32, if resp.hovered() { Color32::WHITE } else { theme::BORDER }));
                        if resp.on_hover_text(format!("#{}  ·  clic: principal · clic derecho: secundario", to_hex(col))).clicked() {
                            self.set_primary(col);
                        } else if ui.input(|i| i.pointer.secondary_clicked()) && ui.rect_contains_pointer(r) {
                            self.secondary = col;
                        }
                    }
                });
            }
        }

        // Ajustes
        ui.add_space(8.0);
        let mut tab = 0u8;
        panel_tabs(ui, &mut tab, &[(0, "Ajustes")]);
        ui.label(RichText::new("Añadir un ajuste a la capa activa").small().color(theme::MUTED));
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(2.0, 2.0);
            for (icon, name, a) in adjust_dialogs() {
                if icons::button(ui, icon, 26.0, false, true, name).clicked() {
                    self.open_adjust(a);
                }
            }
            for (icon, name, f) in quick_filters() {
                if icons::button(ui, icon, 26.0, false, true, name).clicked() {
                    self.quick_filter(name, f);
                }
            }
            for (icon, a) in [(Icon::Blur, Adjustment::Blur { radius: 4.0 }), (Icon::Sharpen, Adjustment::Sharpen { amount: 80.0 })] {
                if icons::button(ui, icon, 26.0, false, true, a.title()).clicked() {
                    self.open_adjust(a);
                }
            }
        });

        // Capas
        ui.add_space(8.0);
        panel_tabs(ui, &mut tab, &[(0, "Capas")]);
        self.layers_panel(ui);
    }

    fn refresh_thumbs(&mut self, ctx: &egui::Context) {
        let busy = self.stroking || self.move_drag.is_some() || ctx.input(|i| i.pointer.any_down());
        if (self.thumbs_rev == self.doc.revision && self.thumbs.len() == self.doc.layers.len()) || (busy && self.thumbs.len() == self.doc.layers.len()) {
            return;
        }
        self.thumbs = self
            .doc
            .layers
            .iter()
            .enumerate()
            .map(|(i, l)| {
                let (lw, lh) = l.pixels.dimensions();
                let k = 48.0 / lw.max(lh).max(1) as f32;
                let t = image::imageops::thumbnail(&l.pixels, ((lw as f32 * k).round() as u32).max(1), ((lh as f32 * k).round() as u32).max(1));
                let (w, h) = t.dimensions();
                let mut out = Vec::with_capacity((w * h * 4) as usize);
                for (x, y, p) in t.enumerate_pixels() {
                    let bg = if ((x / 4) + (y / 4)) % 2 == 0 { 210.0 } else { 160.0 };
                    let a = p[3] as f32 / 255.0;
                    for &c in &p.0[..3] {
                        out.push((c as f32 * a + bg * (1.0 - a)).round() as u8);
                    }
                    out.push(255);
                }
                ctx.load_texture(format!("miniatura-{i}"), ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &out), TextureOptions::LINEAR)
            })
            .collect();
        self.thumbs_rev = self.doc.revision;
    }

    fn layers_panel(&mut self, ui: &mut egui::Ui) {
        let active = self.doc.active;
        // Modo de fusión, opacidad y bloqueo de la capa activa
        let mut changed = false;
        ui.horizontal(|ui| {
            let layer = &mut self.doc.layers[active];
            egui::ComboBox::from_id_salt("fusion")
                .width(110.0)
                .selected_text(layer.blend.label())
                .show_ui(ui, |ui| {
                    for m in BlendMode::ALL {
                        changed |= ui.selectable_value(&mut layer.blend, m, m.label()).changed();
                    }
                });
            ui.label("Opacidad");
            let mut op = (layer.opacity * 100.0).round();
            if ui.add(egui::DragValue::new(&mut op).range(0.0..=100.0).suffix(" %")).changed() {
                layer.opacity = op / 100.0;
                changed = true;
            }
        });
        ui.horizontal(|ui| {
            ui.label("Bloquear:");
            let locked = self.doc.layers[active].locked;
            if icons::button(ui, Icon::Lock, 22.0, locked, true, if locked { "Desbloquear la capa" } else { "Bloquear la capa" }).clicked() {
                self.doc.layers[active].locked = !locked;
                self.doc.modified = true;
            }
        });
        if changed {
            self.doc.mark_all_dirty();
        }

        if self.renaming.is_some_and(|i| i >= self.doc.layers.len()) {
            self.renaming = None;
        }
        // Lista de capas (la de arriba primero)
        let list_h = (ui.available_height() - 40.0).max(80.0);
        let mut select = None;
        let mut toggle = None;
        egui::Frame::none().fill(theme::BG).rounding(8.0).inner_margin(4.0).show(ui, |ui| {
            ui.set_width(ui.available_width());
            egui::ScrollArea::vertical().max_height(list_h).auto_shrink([false, true]).show(ui, |ui| {
                for i in (0..self.doc.layers.len()).rev() {
                    let is_active = i == active;
                    let (row, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::click());
                    let p = ui.painter();
                    if is_active {
                        p.rect_filled(row, 6.0, theme::HIGHLIGHT);
                    } else if resp.hovered() {
                        p.rect_filled(row, 6.0, theme::PANEL_LIGHT);
                    }
                    // ojo
                    let eye = Rect::from_center_size(pos2(row.left() + 16.0, row.center().y), vec2(20.0, 20.0));
                    let l = &self.doc.layers[i];
                    icons::paint(p, eye, if l.visible { Icon::Eye } else { Icon::EyeOff }, if l.visible { theme::TEXT } else { theme::MUTED });
                    // miniatura
                    let thumb = Rect::from_min_size(pos2(row.left() + 32.0, row.top() + 4.0), vec2(48.0, 32.0));
                    if let Some(t) = self.thumbs.get(i) {
                        let [tw, th] = t.size();
                        let s = (48.0 / tw as f32).min(32.0 / th as f32);
                        let r = Rect::from_center_size(thumb.center(), vec2(tw as f32, th as f32) * s);
                        p.image(t.id(), r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
                        p.rect_stroke(r, 0.0, Stroke::new(1.0_f32, if is_active { theme::ACCENT_HOVER } else { theme::BORDER }));
                    }
                    if l.locked {
                        icons::paint(p, Rect::from_center_size(pos2(row.right() - 14.0, row.center().y), vec2(14.0, 14.0)), Icon::Lock, theme::MUTED);
                    }
                    let name_pos = pos2(row.left() + 90.0, row.center().y);
                    if self.renaming == Some(i) {
                        let edit_rect = Rect::from_min_max(pos2(name_pos.x, row.top() + 8.0), pos2(row.right() - 28.0, row.bottom() - 8.0));
                        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(edit_rect));
                        let out = egui::TextEdit::singleline(&mut self.doc.layers[i].name).desired_width(edit_rect.width()).show(&mut child);
                        let r = out.response;
                        if !r.has_focus() && !r.lost_focus() {
                            // Primer fotograma: enfoca y selecciona todo el nombre.
                            r.request_focus();
                            let n = self.doc.layers[i].name.chars().count();
                            let mut st = out.state;
                            st.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(n))));
                            st.store(ui.ctx(), r.id);
                        }
                        if r.lost_focus() {
                            self.renaming = None;
                            self.doc.modified = true;
                        }
                    } else {
                        p.text(name_pos, egui::Align2::LEFT_CENTER, &l.name, egui::FontId::proportional(14.0), if l.visible { theme::TEXT } else { theme::MUTED });
                    }
                    if resp.clicked() {
                        let pos = resp.interact_pointer_pos().unwrap_or_default();
                        if eye.expand(4.0).contains(pos) {
                            toggle = Some(i);
                        } else {
                            select = Some(i);
                        }
                    }
                    if resp.double_clicked() {
                        self.renaming = Some(i);
                    }
                    resp.on_hover_text("Clic: seleccionar · doble clic: renombrar · ojo: mostrar u ocultar");
                }
            });
        });
        if let Some(i) = select {
            if self.renaming != Some(i) {
                self.renaming = None;
            }
            self.doc.active = i;
        }
        if let Some(i) = toggle {
            self.doc.layers[i].visible = !self.doc.layers[i].visible;
            self.doc.mark_all_dirty();
        }

        // Botones inferiores
        let n = self.doc.layers.len();
        let a = self.doc.active;
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            for (icon, tip, enabled, act) in [
                (Icon::Plus, "Nueva capa", true, 0),
                (Icon::Duplicate, "Duplicar capa", true, 1),
                (Icon::Merge, "Fusionar hacia abajo", a > 0, 5),
                (Icon::Up, "Subir capa", a + 1 < n, 3),
                (Icon::Down, "Bajar capa", a > 0, 4),
                (Icon::Trash, "Eliminar capa", n > 1, 2),
            ] {
                if icons::button(ui, icon, 28.0, false, enabled, tip).clicked() {
                    self.layer_action(act);
                }
            }
        });
    }

    fn status_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let mut pct = self.zoom * 100.0;
            if ui
                .add(egui::DragValue::new(&mut pct).range(2.0..=6400.0).speed(1.0).suffix(" %").max_decimals(1))
                .on_hover_text("Zoom: arrastra o escribe un valor")
                .changed()
            {
                self.zoom = pct / 100.0;
            }
            let mut s = format!("{} × {} px  ·  RGB/8", self.doc.width, self.doc.height);
            if let Some((x, y)) = self.hover_px {
                s += &format!("  ·  x {x}, y {y}");
            }
            if let Some(sel) = &self.doc.selection {
                s += &format!("  ·  selección {} × {}", sel.bounds.width(), sel.bounds.height());
            }
            ui.label(RichText::new(s).color(theme::MUTED).monospace());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(RichText::new(&self.status).color(theme::MUTED));
            });
        });
    }

    fn doc_tab(&mut self, ui: &mut egui::Ui) {
        let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
        let p = ui.painter();
        p.rect_filled(bar, 0.0, theme::PANEL);
        let text = format!("{}{} @ {:.0} % (RGB/8)", self.doc_name(), if self.doc.modified { " •" } else { "" }, self.zoom * 100.0);
        let galley = p.layout_no_wrap(text, egui::FontId::proportional(13.0), theme::TEXT);
        let tab = Rect::from_min_size(bar.min + vec2(4.0, 4.0), vec2(galley.size().x + 44.0, 26.0));
        p.rect_filled(tab, egui::Rounding { nw: 8.0, ne: 8.0, sw: 0.0, se: 0.0 }, theme::BG);
        p.line_segment([tab.left_bottom(), tab.right_bottom()], Stroke::new(2.0_f32, theme::ACCENT));
        p.galley(pos2(tab.left() + 12.0, tab.center().y - galley.size().y / 2.0), galley, theme::TEXT);
        let close = Rect::from_center_size(pos2(tab.right() - 15.0, tab.center().y), vec2(18.0, 18.0));
        let resp = ui.interact(close, ui.id().with("cerrar-doc"), Sense::click());
        if resp.hovered() {
            ui.painter().rect_filled(close, 5.0, theme::PANEL_LIGHT);
        }
        icons::paint(ui.painter(), close.shrink(3.0), Icon::Close, theme::MUTED);
        if resp.on_hover_text("Cerrar documento (abre uno nuevo en blanco)").clicked() {
            self.request(Pending::New);
        }
    }

    // ---------- lienzo ----------

    fn sync_texture(&mut self, ctx: &egui::Context) {
        let (w, h) = (self.doc.width as usize, self.doc.height as usize);
        let size_ok = self.texture.as_ref().is_some_and(|t| t.size() == [w, h]);
        if !size_ok {
            let img = display_region(&self.doc, self.doc.full_rect());
            self.texture = Some(ctx.load_texture("lienzo", img, tex_options()));
            self.doc.dirty = None;
            return;
        }
        if let Some(r) = self.doc.dirty.take() {
            let img = display_region(&self.doc, r);
            if let Some(t) = &mut self.texture {
                t.set_partial([r.x0 as usize, r.y0 as usize], img, tex_options());
            }
        }
    }

    fn zoom_at(&mut self, area: Rect, c: Pos2, factor: f32) {
        let (w, h) = (self.doc.width as f32, self.doc.height as f32);
        let origin = area.center() + self.pan - vec2(w, h) * self.zoom / 2.0;
        let img_pt = (c - origin) / self.zoom;
        let nz = (self.zoom * factor).clamp(0.02, 64.0);
        let new_origin = c - img_pt * nz;
        self.pan = new_origin + vec2(w, h) * nz / 2.0 - area.center();
        self.zoom = nz;
    }

    fn canvas(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        self.sync_texture(&ctx);
        let (resp, painter) = ui.allocate_painter(ui.available_size(), Sense::click_and_drag());
        let area = resp.rect;
        painter.rect_filled(area, 0.0, theme::BG);

        let (w, h) = (self.doc.width as f32, self.doc.height as f32);
        if self.fit_next {
            self.zoom = ((area.width() - 48.0) / w).min((area.height() - 48.0) / h).clamp(0.02, 1.0);
            self.pan = Vec2::ZERO;
            self.fit_next = false;
        }

        let interactive = self.dialog.is_none();
        let hover = resp.hover_pos();

        if interactive && resp.hovered() {
            let (scroll, pinch) = ctx.input(|i| (i.smooth_scroll_delta.y, i.zoom_delta()));
            let factor = pinch * (scroll * 0.0025).exp();
            if (factor - 1.0).abs() > 1e-4
                && let Some(c) = hover {
                    self.zoom_at(area, c, factor);
                }
        }

        let origin = area.center() + self.pan - vec2(w, h) * self.zoom / 2.0;
        let img_rect = Rect::from_min_size(origin, vec2(w, h) * self.zoom);
        let painter = painter.with_clip_rect(area);
        painter.rect_filled(img_rect.expand(6.0), 4.0, Color32::from_black_alpha(90));
        if let Some(t) = &self.texture {
            painter.image(t.id(), img_rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        }
        painter.rect_stroke(img_rect, 0.0, Stroke::new(1.0_f32, theme::BORDER));

        let zoom = self.zoom;
        let to_img = move |p: Pos2| ((p.x - origin.x) / zoom, (p.y - origin.y) / zoom);
        let to_screen = move |x: f32, y: f32| origin + vec2(x, y) * zoom;
        let screen_rect = move |r: IRect| Rect::from_min_max(to_screen(r.x0 as f32, r.y0 as f32), to_screen(r.x1 as f32, r.y1 as f32));
        self.hover_px = hover.map(to_img).and_then(|(x, y)| (x >= 0.0 && y >= 0.0 && x < w && y < h).then_some((x as u32, y as u32)));

        // Contorno de la selección (en caché hasta que cambie)
        let move_off = self.move_drag.as_ref().map_or((0.0, 0.0), |m| (m.offset.0 as f32, m.offset.1 as f32));
        if let Some(sel) = &self.doc.selection {
            let key = (self.doc.selection_rev, (self.doc.width, self.doc.height));
            if self.outline.as_ref().is_none_or(|(r, d, _)| (*r, *d) != key) {
                self.outline = Some((key.0, key.1, sel.outline()));
            }
            let bounds = sel.bounds;
            if let Some((_, _, segs)) = &self.outline {
                let shifted = |x: u32, y: u32| to_screen(x as f32 + move_off.0, y as f32 + move_off.1);
                if segs.len() > 30_000 {
                    let r = Rect::from_min_max(shifted(bounds.x0, bounds.y0), shifted(bounds.x1, bounds.y1));
                    draw_marching(&painter, r, ctx.input(|i| i.time));
                } else {
                    draw_outline(&painter, segs, shifted, ctx.input(|i| i.time));
                }
            }
            ctx.request_repaint_after(std::time::Duration::from_millis(150));
        }
        // Zona de recorte: oscurece lo que se descartará
        if let Some(cr) = self.crop_rect {
            let keep = screen_rect(cr);
            let dim = Color32::from_black_alpha(150);
            painter.rect_filled(Rect::from_min_max(img_rect.min, pos2(img_rect.right(), keep.top())), 0.0, dim);
            painter.rect_filled(Rect::from_min_max(pos2(img_rect.left(), keep.bottom()), img_rect.max), 0.0, dim);
            painter.rect_filled(Rect::from_min_max(pos2(img_rect.left(), keep.top()), pos2(keep.left(), keep.bottom())), 0.0, dim);
            painter.rect_filled(Rect::from_min_max(pos2(keep.right(), keep.top()), pos2(img_rect.right(), keep.bottom())), 0.0, dim);
            painter.rect_stroke(keep, 0.0, Stroke::new(1.5_f32, Color32::WHITE));
            for k in 1..3 {
                let t = k as f32 / 3.0;
                let x = keep.left() + keep.width() * t;
                let y = keep.top() + keep.height() * t;
                painter.line_segment([pos2(x, keep.top()), pos2(x, keep.bottom())], Stroke::new(1.0_f32, Color32::from_white_alpha(90)));
                painter.line_segment([pos2(keep.left(), y), pos2(keep.right(), y)], Stroke::new(1.0_f32, Color32::from_white_alpha(90)));
            }
        }
        // Origen del tampón de clonar
        if self.tool == Tool::Clone {
            let src = if self.stroking {
                hover.map(to_img).map(|p| (p.0 + self.clone_offset.0 as f32, p.1 + self.clone_offset.1 as f32))
            } else {
                self.clone_src
            };
            if let Some((sx, sy)) = src {
                let c = to_screen(sx, sy);
                for st in [Stroke::new(3.0_f32, Color32::from_black_alpha(160)), Stroke::new(1.2_f32, Color32::WHITE)] {
                    painter.line_segment([c - vec2(8.0, 0.0), c + vec2(8.0, 0.0)], st);
                    painter.line_segment([c - vec2(0.0, 8.0), c + vec2(0.0, 8.0)], st);
                }
            }
        }

        if !interactive {
            return;
        }

        let (space, middle, primary_down, mods) =
            ctx.input(|i| (i.key_down(Key::Space), i.pointer.middle_down(), i.pointer.primary_down(), i.modifiers));
        let alt = mods.alt;
        let space = space && !ctx.wants_keyboard_input();
        if self.tool == Tool::Hand || space || middle {
            if resp.hovered() {
                ctx.set_cursor_icon(if resp.dragged() { CursorIcon::Grabbing } else { CursorIcon::Grab });
            }
            if resp.dragged() {
                self.pan += resp.drag_delta();
            }
            self.stroking = false;
            return;
        }

        let pressed = resp.is_pointer_button_down_on() && primary_down;
        let pointer = resp.interact_pointer_pos().or(hover);
        let (dw, dh) = (self.doc.width, self.doc.height);
        let clip = self.doc.edit_area();

        if resp.hovered() {
            ctx.set_cursor_icon(match self.tool {
                Tool::Move => CursorIcon::Move,
                Tool::Text => CursorIcon::Text,
                Tool::Zoom => {
                    if alt {
                        CursorIcon::ZoomOut
                    } else {
                        CursorIcon::ZoomIn
                    }
                }
                _ => CursorIcon::Crosshair,
            });
        }

        // Una herramienta que pinta sobre una capa bloqueada solo avisa.
        let clone_pick = self.tool == Tool::Clone && alt;
        if self.tool.edits_pixels() && !clone_pick {
            if (resp.drag_started_by(PointerButton::Primary) || resp.clicked_by(PointerButton::Primary)) && !self.editable() {
                return;
            }
            if self.doc.layers[self.doc.active].locked {
                return;
            }
        }

        match self.tool {
            t if t.is_brush() => {
                if clone_pick {
                    if (resp.clicked_by(PointerButton::Primary) || resp.drag_started_by(PointerButton::Primary))
                        && let Some(p) = pointer {
                            let ip = to_img(p);
                            self.clone_src = Some((ip.0.clamp(0.0, w), ip.1.clamp(0.0, h)));
                            self.status = "Origen del tampón elegido".into();
                        }
                } else if pressed {
                    if let Some(p) = pointer {
                        let ip = to_img(p);
                        self.brush_step(t, ip, clip);
                    }
                } else if self.stroking {
                    self.stroking = false;
                    self.stroke_base = None;
                }
                if let Some(c) = hover {
                    let r = (self.size / 2.0 * self.zoom).max(1.5);
                    painter.circle_stroke(c, r, Stroke::new(2.5_f32, Color32::from_black_alpha(160)));
                    painter.circle_stroke(c, r, Stroke::new(1.0_f32, Color32::WHITE));
                }
            }
            Tool::Fill => {
                if resp.clicked_by(PointerButton::Primary)
                    && let Some((x, y)) = self.hover_px {
                        let before = self.doc.active_layer().pixels.clone();
                        let (col, tol) = (rgba(self.primary), self.tolerance);
                        if let Some(r) = paint::flood_fill(&mut self.doc.layers[self.doc.active].pixels, x, y, col, tol, clip) {
                            if let Some(sel) = &self.doc.selection {
                                sel.apply(&before, &mut self.doc.layers[self.doc.active].pixels, r);
                            }
                            self.doc.checkpoint_layer_with(before);
                            self.doc.mark_dirty(r);
                        }
                    }
            }
            Tool::Picker => {
                if pressed
                    && let Some(px) = self.hover_px.and_then(|(x, y)| self.doc.sample(x, y))
                        && px[3] > 0 {
                            self.set_primary(Color32::from_rgb(px[0], px[1], px[2]));
                        }
            }
            Tool::Zoom => {
                if resp.clicked_by(PointerButton::Primary)
                    && let Some(c) = pointer {
                        self.zoom_at(area, c, if alt { 1.0 / 1.5 } else { 1.5 });
                    }
            }
            Tool::Text => {
                if resp.clicked_by(PointerButton::Primary)
                    && let Some(p) = pointer {
                        let ip = to_img(p);
                        if ip.0 >= 0.0 && ip.1 >= 0.0 && ip.0 < w && ip.1 < h {
                            self.start_text(ip);
                        }
                    }
            }
            Tool::Wand => {
                if resp.clicked_by(PointerButton::Primary)
                    && let Some((x, y)) = self.hover_px {
                        let src = if self.wand_all_layers { self.doc.composite() } else { self.doc.layers[self.doc.active].pixels.clone() };
                        let sel = Selection::magic_wand(&src, x, y, self.wand_tolerance, self.wand_contiguous);
                        self.apply_selection(sel, mods.shift, alt);
                    }
            }
            Tool::Lasso => {
                if resp.drag_started_by(PointerButton::Primary) {
                    self.lasso_pts = pointer.map(to_img).into_iter().collect();
                }
                if !self.lasso_pts.is_empty() {
                    if let Some(p) = pointer {
                        let ip = to_img(p);
                        let far = self.lasso_pts.last().is_none_or(|l| ((l.0 - ip.0).powi(2) + (l.1 - ip.1).powi(2)).sqrt() * self.zoom > 2.0);
                        if far && resp.dragged() {
                            self.lasso_pts.push(ip);
                        }
                    }
                    let pts: Vec<Pos2> = self.lasso_pts.iter().map(|&(x, y)| to_screen(x, y)).collect();
                    painter.add(egui::Shape::line(pts.clone(), Stroke::new(2.5_f32, Color32::from_black_alpha(160))));
                    painter.add(egui::Shape::line(pts, Stroke::new(1.0_f32, Color32::WHITE)));
                    if resp.drag_stopped() {
                        let pts = std::mem::take(&mut self.lasso_pts);
                        let sel = Selection::polygon(&pts, dw, dh);
                        self.apply_selection(sel, mods.shift, alt);
                    }
                }
                if resp.clicked_by(PointerButton::Primary) && self.sel_mode == SelMode::New && !mods.shift && !alt {
                    self.deselect();
                }
            }
            Tool::Hand => {}
            Tool::Move => {
                if self.move_drag.as_ref().is_some_and(|md| md.original.dimensions() != (dw, dh)) {
                    self.move_drag = None;
                }
                if resp.drag_started_by(PointerButton::Primary)
                    && let Some(p) = pointer {
                        self.doc.checkpoint_layer();
                        self.move_drag = Some(MoveDrag { original: self.doc.active_layer().pixels.clone(), start: to_img(p), offset: (0, 0) });
                    }
                if let (Some(md), Some(p)) = (&mut self.move_drag, pointer) {
                    let ip = to_img(p);
                    let off = ((ip.0 - md.start.0).round() as i64, (ip.1 - md.start.1).round() as i64);
                    if off != md.offset {
                        md.offset = off;
                        let shifted = paint::shift(&md.original, off.0, off.1, self.doc.selection.as_ref());
                        self.doc.layers[self.doc.active].pixels = shifted;
                        self.doc.mark_all_dirty();
                    }
                }
                if resp.drag_stopped()
                    && let Some(md) = self.move_drag.take() {
                        let moved = self.doc.selection.as_ref().map(|s| s.translated(md.offset.0, md.offset.1));
                        if let Some(moved) = moved {
                            self.doc.set_selection(moved);
                        }
                        self.status = format!("Movido {}, {} px", md.offset.0, md.offset.1);
                    }
            }
            Tool::Marquee | Tool::Crop | Tool::Shape | Tool::Gradient => {
                if resp.drag_started_by(PointerButton::Primary) {
                    self.drag_from = pointer.map(to_img);
                }
                if self.tool == Tool::Marquee && resp.clicked_by(PointerButton::Primary) && self.sel_mode == SelMode::New && !mods.shift && !alt {
                    self.deselect();
                }
                if let (Some(from), Some(p)) = (self.drag_from, pointer) {
                    let to = to_img(p);
                    let r = rect_between(from, to, dw, dh);
                    let sr = screen_rect(r);
                    let ellipse_pts = |sr: Rect| -> Vec<Pos2> {
                        (0..64)
                            .map(|k| {
                                let a = k as f32 / 64.0 * std::f32::consts::TAU;
                                sr.center() + vec2(a.cos() * sr.width() / 2.0, a.sin() * sr.height() / 2.0)
                            })
                            .collect()
                    };
                    match self.tool {
                        Tool::Marquee => {
                            if self.marquee_ellipse {
                                painter.add(egui::Shape::closed_line(ellipse_pts(sr), Stroke::new(2.5_f32, Color32::from_black_alpha(160))));
                                painter.add(egui::Shape::closed_line(ellipse_pts(sr), Stroke::new(1.0_f32, Color32::WHITE)));
                            } else {
                                draw_marching(&painter, sr, 0.0);
                            }
                        }
                        Tool::Crop => self.crop_rect = Some(r),
                        Tool::Shape => {
                            let st = Stroke::new(1.5_f32, self.primary);
                            match self.shape_kind {
                                ShapeKind::Ellipse => {
                                    painter.add(egui::Shape::closed_line(ellipse_pts(sr), st));
                                }
                                ShapeKind::Rect => {
                                    painter.rect_stroke(sr, 0.0, st);
                                }
                                ShapeKind::Line => {
                                    painter.line_segment([to_screen(from.0, from.1), p], Stroke::new((self.shape_stroke * self.zoom).max(1.0), self.primary));
                                }
                            }
                        }
                        Tool::Gradient => {
                            let a = to_screen(from.0, from.1);
                            painter.line_segment([a, p], Stroke::new(3.0_f32, Color32::from_black_alpha(160)));
                            painter.line_segment([a, p], Stroke::new(1.5_f32, Color32::WHITE));
                            painter.circle_filled(a, 4.0, self.primary);
                            painter.circle_filled(p, 4.0, self.secondary);
                        }
                        _ => {}
                    }
                    if resp.drag_stopped() {
                        self.drag_from = None;
                        match self.tool {
                            Tool::Marquee => {
                                let sel = if self.marquee_ellipse { Selection::ellipse(r, dw, dh) } else { Selection::rect(r, dw, dh) };
                                self.apply_selection(sel, mods.shift, alt);
                            }
                            Tool::Crop => {
                                if r.is_empty() {
                                    self.crop_rect = None;
                                } else {
                                    self.status = "Pulsa Intro o «Recortar» para aplicar".into();
                                }
                            }
                            Tool::Shape => {
                                let before = self.doc.layers[self.doc.active].pixels.clone();
                                let col = rgba(self.primary);
                                let img = &mut self.doc.layers[self.doc.active].pixels;
                                let d = match self.shape_kind {
                                    ShapeKind::Line => {
                                        let b = Brush { radius: self.shape_stroke / 2.0, hardness: 0.9, flow: 1.0, color: col, erase: false };
                                        let first = paint::stamp(img, from.0, from.1, &b, clip);
                                        paint::stroke(img, from, to, &b, clip).map_or(first, |r| r.union(first))
                                    }
                                    kind if !r.is_empty() => {
                                        let stroke = (!self.shape_filled).then_some(self.shape_stroke);
                                        paint::shape(img, r, kind == ShapeKind::Ellipse, stroke, col, clip)
                                    }
                                    _ => IRect { x0: 0, y0: 0, x1: 0, y1: 0 },
                                };
                                if !d.is_empty() {
                                    if let Some(sel) = &self.doc.selection {
                                        sel.apply(&before, &mut self.doc.layers[self.doc.active].pixels, d);
                                    }
                                    self.doc.checkpoint_layer_with(before);
                                    self.doc.mark_dirty(d);
                                }
                            }
                            Tool::Gradient => {
                                let before = self.doc.layers[self.doc.active].pixels.clone();
                                let (c0, c1) = (rgba(self.primary), rgba(self.secondary));
                                paint::linear_gradient(&mut self.doc.layers[self.doc.active].pixels, from, to, c0, c1, clip);
                                if let Some(sel) = &self.doc.selection {
                                    sel.apply(&before, &mut self.doc.layers[self.doc.active].pixels, clip);
                                }
                                self.doc.checkpoint_layer_with(before);
                                self.doc.mark_dirty(clip);
                            }
                            _ => {}
                        }
                    }
                }
            }
            _ => {}
        }
    }

    /// Un paso de una herramienta de pincel en el punto `ip` de la imagen.
    fn brush_step(&mut self, tool: Tool, ip: (f32, f32), clip: IRect) {
        let brush = Brush {
            radius: self.size / 2.0,
            hardness: self.hardness,
            flow: if matches!(tool, Tool::Brush | Tool::Eraser | Tool::Clone) { self.flow } else { 1.0 },
            color: rgba(self.primary),
            erase: tool == Tool::Eraser,
        };
        let first = !self.stroking;
        if first {
            if tool == Tool::Clone && self.clone_src.is_none() {
                self.status = "Primero haz Alt+clic para elegir de dónde copiar".into();
                return;
            }
            self.doc.checkpoint_layer();
            self.stroke_base = Some(self.doc.layers[self.doc.active].pixels.clone());
            self.stroking = true;
            if let Some(src) = self.clone_src {
                self.clone_offset = ((src.0 - ip.0).round() as i64, (src.1 - ip.1).round() as i64);
            }
            self.last_pos = ip;
        }
        let (strength, burn, off) = (self.strength, self.burn, self.clone_offset);
        let active = self.doc.active;
        let Some(base) = self.stroke_base.as_ref() else { return };
        let img = &mut self.doc.layers[active].pixels;
        if base.dimensions() != img.dimensions() {
            self.stroking = false;
            self.stroke_base = None;
            return;
        }
        let mut prev = self.last_pos;
        let mut one = |x: f32, y: f32| -> IRect {
            let d = (x - prev.0, y - prev.1);
            prev = (x, y);
            match tool {
                Tool::Clone => paint::clone_stamp(img, base, x, y, off, &brush, clip),
                Tool::BlurBrush => paint::blur_stamp(img, x, y, &brush, strength, clip),
                Tool::Dodge => paint::dodge_burn(img, x, y, &brush, strength, !burn, clip),
                Tool::Smudge => paint::smudge_stamp(img, x, y, d, &brush, strength, clip),
                _ => paint::stamp(img, x, y, &brush, clip),
            }
        };
        let rect = if first { Some(one(ip.0, ip.1)) } else { paint::along(self.last_pos, ip, brush.radius, &mut one) };
        self.last_pos = ip;
        if let Some(r) = rect.filter(|r| !r.is_empty()) {
            if let Some(sel) = &self.doc.selection {
                sel.apply(base, &mut self.doc.layers[active].pixels, r);
            }
            self.doc.mark_dirty(r);
        }
    }

    // ---------- diálogos ----------

    /// Muestra el diálogo. Devuelve false cuando hay que cerrarlo.
    fn show_dialog(&mut self, ctx: &egui::Context, d: &mut Dialog) -> bool {
        let mut keep = true;
        let title = match d {
            Dialog::NewDoc { .. } => "Nuevo documento",
            Dialog::Adjust { adj, .. } => adj.title(),
            Dialog::Resize { .. } => "Tamaño de imagen",
            Dialog::Discard(_) => "Cambios sin guardar",
            Dialog::Shortcuts => "Atajos de teclado",
            Dialog::About => "Acerca de Photocraft",
            Dialog::Error(_) => "No se ha podido completar",
            Dialog::Text { .. } => "Texto",
        };
        // Los diálogos con vista previa se apartan para dejar ver la imagen.
        let (align, offset) = match d {
            Dialog::Text { .. } | Dialog::Adjust { .. } => (egui::Align2::RIGHT_TOP, [-320.0, 110.0]),
            _ => (egui::Align2::CENTER_CENTER, [0.0, 0.0]),
        };
        egui::Window::new(title)
            .collapsible(false)
            .resizable(false)
            .anchor(align, offset)
            .min_width(340.0)
            .show(ctx, |ui| match d {
                Dialog::NewDoc { w, h, transparent } => {
                    for (name, pw, ph) in PRESETS {
                        if ui.selectable_label(*w == pw && *h == ph, name).clicked() {
                            *w = pw;
                            *h = ph;
                        }
                    }
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.label("Ancho");
                        ui.add(egui::DragValue::new(w).range(1..=project::MAX_SIDE).suffix(" px"));
                        ui.label("Alto");
                        ui.add(egui::DragValue::new(h).range(1..=project::MAX_SIDE).suffix(" px"));
                    });
                    ui.horizontal(|ui| {
                        ui.radio_value(transparent, false, "Fondo blanco");
                        ui.radio_value(transparent, true, "Transparente");
                    });
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui.add(theme::primary_button("Crear")).clicked() {
                            self.set_doc(Document::new(*w, *h, *transparent));
                            self.status = format!("Documento nuevo de {w} × {h}");
                            keep = false;
                        }
                        if ui.button("Cancelar").clicked() {
                            keep = false;
                        }
                    });
                }
                Dialog::Adjust { adj, original, layer } => {
                    // Si la capa ya no existe o cambió de tamaño, se cierra sin tocar nada.
                    if *layer >= self.doc.layers.len() || original.dimensions() != (self.doc.width, self.doc.height) {
                        keep = false;
                        return;
                    }
                    self.doc.active = *layer;
                    let before = *adj;
                    match adj {
                        Adjustment::BrightnessContrast { brightness, contrast } => {
                            ui.add(egui::Slider::new(brightness, -100.0..=100.0).text("Brillo"));
                            ui.add(egui::Slider::new(contrast, -100.0..=100.0).text("Contraste"));
                        }
                        Adjustment::HueSaturation { hue, saturation, lightness } => {
                            ui.add(egui::Slider::new(hue, -180.0..=180.0).suffix("°").text("Tono"));
                            ui.add(egui::Slider::new(saturation, -100.0..=100.0).text("Saturación"));
                            ui.add(egui::Slider::new(lightness, -100.0..=100.0).text("Luminosidad"));
                        }
                        Adjustment::Blur { radius } => {
                            ui.add(egui::Slider::new(radius, 0.0..=50.0).step_by(1.0).suffix(" px").text("Radio"));
                        }
                        Adjustment::Sharpen { amount } => {
                            ui.add(egui::Slider::new(amount, 0.0..=300.0).suffix(" %").text("Cantidad"));
                        }
                        Adjustment::Posterize { levels } => {
                            ui.add(egui::Slider::new(levels, 2.0..=32.0).step_by(1.0).text("Niveles"));
                        }
                        Adjustment::Threshold { level } => {
                            ui.add(egui::Slider::new(level, 0.0..=255.0).step_by(1.0).text("Nivel"));
                        }
                    }
                    // Vista previa en directo sobre la capa activa.
                    if before != *adj {
                        let img = self.adjusted(adj, original);
                        self.doc.active_layer().pixels = img;
                        self.doc.mark_all_dirty();
                    }
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui.add(theme::primary_button("Aplicar")).clicked() {
                            self.doc.checkpoint_layer_with(original.clone());
                            self.status = format!("{} aplicado", adj.title());
                            keep = false;
                        }
                        if ui.button("Cancelar").clicked() {
                            self.doc.active_layer().pixels = original.clone();
                            self.doc.mark_all_dirty();
                            keep = false;
                        }
                    });
                }
                Dialog::Resize { w, h, keep: keep_ratio } => {
                    let (ow, oh) = (self.doc.width as f32, self.doc.height as f32);
                    ui.horizontal(|ui| {
                        ui.label("Ancho");
                        if ui.add(egui::DragValue::new(w).range(1..=project::MAX_SIDE).suffix(" px")).changed() && *keep_ratio {
                            *h = ((*w as f32) * oh / ow).round().clamp(1.0, project::MAX_SIDE as f32) as u32;
                        }
                        ui.label("Alto");
                        if ui.add(egui::DragValue::new(h).range(1..=project::MAX_SIDE).suffix(" px")).changed() && *keep_ratio {
                            *w = ((*h as f32) * ow / oh).round().clamp(1.0, project::MAX_SIDE as f32) as u32;
                        }
                    });
                    ui.checkbox(keep_ratio, "Mantener proporción");
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui.add(theme::primary_button("Aplicar")).clicked() {
                            let (nw, nh) = (*w, *h);
                            self.doc.transform_all(|img| {
                                image::imageops::resize(img, nw, nh, image::imageops::FilterType::Lanczos3)
                            });
                            self.texture = None;
                            self.fit_next = true;
                            self.status = format!("Imagen redimensionada a {nw} × {nh}");
                            keep = false;
                        }
                        if ui.button("Cancelar").clicked() {
                            keep = false;
                        }
                    });
                }
                Dialog::Discard(_) => {
                    ui.label(format!("«{}» tiene cambios sin guardar.", self.doc_name()));
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui.add(theme::primary_button("Guardar")).clicked() && self.save(false) {
                            keep = false;
                            self.after_discard(ctx, d);
                        }
                        if ui.button("Descartar cambios").clicked() {
                            keep = false;
                            self.after_discard(ctx, d);
                        }
                        if ui.button("Cancelar").clicked() {
                            keep = false;
                        }
                    });
                }
                Dialog::Shortcuts => {
                    egui::Grid::new("atajos").striped(true).show(ui, |ui| {
                        for (k, v) in [
                            ("V M C", "Mover, selección rectangular, recortar"),
                            ("B E K G U", "Pincel, borrador, cubo, degradado, formas"),
                            ("I H Z", "Cuentagotas, mano, zoom"),
                            ("Ctrl+A / Ctrl+D", "Seleccionar todo / deseleccionar"),
                            ("Supr / Intro / Esc", "Borrar contenido / aplicar recorte / cancelar"),
                            ("[  ]", "Tamaño del pincel"),
                            ("X / D", "Intercambiar colores / blanco y negro"),
                            ("Espacio + arrastrar", "Mover el lienzo"),
                            ("Rueda / + / −", "Acercar y alejar"),
                            ("Ctrl+0 / Ctrl+1", "Ajustar a la ventana / 100 %"),
                            ("Ctrl+Z / Ctrl+Mayús+Z", "Deshacer / rehacer"),
                            ("Ctrl+N / Ctrl+O", "Nuevo / abrir"),
                            ("Ctrl+S / Ctrl+E", "Guardar proyecto / exportar"),
                        ] {
                            ui.label(RichText::new(k).monospace().color(theme::ACCENT_HOVER));
                            ui.label(v);
                            ui.end_row();
                        }
                    });
                    if ui.button("Cerrar").clicked() {
                        keep = false;
                    }
                }
                Dialog::About => {
                    ui.label(theme::title("Xispa Photocraft", 22.0));
                    ui.label(format!("Versión {}", env!("CARGO_PKG_VERSION")));
                    ui.label("Editor de imágenes de Xispa Creative Suite, escrito desde cero en Rust.");
                    ui.label("Capas con miniaturas y bloqueo, modos de fusión, selección, recorte, formas, pinceles, ajustes y proyectos .xpc.");
                    if ui.button("Cerrar").clicked() {
                        keep = false;
                    }
                }
                Dialog::Text { pos, text, layer } => {
                    if *layer >= self.doc.layers.len() {
                        keep = false;
                        return;
                    }
                    let mut changed = false;
                    ui.label("Escribe el texto (Intro añade una línea nueva):");
                    let edit = ui.add(egui::TextEdit::multiline(text).desired_rows(3).desired_width(320.0).hint_text("Tu texto"));
                    if !edit.has_focus() && text.is_empty() {
                        edit.request_focus();
                    }
                    changed |= edit.changed();
                    ui.horizontal(|ui| {
                        ui.label("Fuente");
                        let name = self.fonts.get(self.font_idx).map(|f| f.name.clone()).unwrap_or_default();
                        egui::ComboBox::from_id_salt("fuente-dialogo").width(200.0).selected_text(name).show_ui(ui, |ui| {
                            for (i, f) in self.fonts.iter().enumerate() {
                                changed |= ui.selectable_value(&mut self.font_idx, i, &f.name).changed();
                            }
                        });
                    });
                    ui.horizontal(|ui| {
                        ui.label("Tamaño");
                        changed |= ui.add(egui::DragValue::new(&mut self.text_size).range(4.0..=1000.0).suffix(" px")).changed();
                        ui.label("Color");
                        let mut c = self.primary;
                        if egui::color_picker::color_edit_button_srgba(ui, &mut c, egui::color_picker::Alpha::OnlyBlend).changed() {
                            self.set_primary(c);
                            changed = true;
                        }
                    });
                    if changed {
                        let (p, t, l) = (*pos, text.clone(), *layer);
                        self.render_text_layer(p, &t, l);
                    }
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui.add_enabled(!text.trim().is_empty(), theme::primary_button("Añadir texto")).clicked() {
                            self.status = "Texto añadido en una capa nueva".into();
                            self.thumbs_rev = u64::MAX;
                            keep = false;
                        }
                        if ui.button("Cancelar").clicked() {
                            // Quita la capa de vista previa (deshace su creación).
                            self.doc.undo();
                            self.doc.redo_clear();
                            keep = false;
                        }
                    });
                }
                Dialog::Error(msg) => {
                    ui.label(msg.as_str());
                    if ui.button("Aceptar").clicked() {
                        keep = false;
                    }
                }
            });
        keep
    }

    fn after_discard(&mut self, ctx: &egui::Context, d: &mut Dialog) {
        if let Dialog::Discard(p) = std::mem::replace(d, Dialog::Shortcuts) {
            let quitting = matches!(p, Pending::Quit);
            self.run_pending(p);
            if quitting {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }
}

fn adjust_dialogs() -> [(Icon, &'static str, Adjustment); 4] {
    [
        (Icon::Sun, "Brillo y contraste", Adjustment::BrightnessContrast { brightness: 0.0, contrast: 0.0 }),
        (Icon::HueSat, "Tono y saturación", Adjustment::HueSaturation { hue: 0.0, saturation: 0.0, lightness: 0.0 }),
        (Icon::Posterize, "Posterizar", Adjustment::Posterize { levels: 6.0 }),
        (Icon::Threshold, "Umbral", Adjustment::Threshold { level: 128.0 }),
    ]
}

fn quick_filters() -> [(Icon, &'static str, ImageOp); 3] {
    [
        (Icon::Invert, "Invertir", adjust::invert),
        (Icon::Gray, "Blanco y negro", adjust::grayscale),
        (Icon::Sepia, "Sepia", adjust::sepia),
    ]
}

/// Cabecera de panel con pestañas.
fn panel_tabs<T: PartialEq + Copy>(ui: &mut egui::Ui, current: &mut T, tabs: &[(T, &str)]) {
    let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::hover());
    ui.painter().rect_filled(bar, 6.0, theme::BG);
    let mut x = bar.left() + 4.0;
    for (value, label) in tabs {
        let selected = *current == *value;
        let galley = ui.painter().layout_no_wrap(label.to_string(), theme::label_font(13.5), Color32::WHITE);
        let tab = Rect::from_min_size(pos2(x, bar.top() + 3.0), vec2(galley.size().x + 18.0, 23.0));
        let resp = ui.interact(tab, ui.id().with(("pestaña", *label)), Sense::click());
        if selected {
            ui.painter().rect_filled(tab, egui::Rounding { nw: 6.0, ne: 6.0, sw: 0.0, se: 0.0 }, theme::PANEL);
            ui.painter().line_segment([tab.left_bottom(), tab.right_bottom()], Stroke::new(2.0_f32, theme::ACCENT));
        }
        let col = if selected || resp.hovered() { theme::TEXT } else { theme::MUTED };
        ui.painter().galley(pos2(tab.left() + 9.0, tab.center().y - galley.size().y / 2.0), galley, col);
        if resp.clicked() {
            *current = *value;
        }
        x = tab.right() + 2.0;
    }
    ui.add_space(4.0);
}

/// Borde de selección animado (líneas blancas y negras alternas).
fn draw_marching(p: &egui::Painter, r: Rect, time: f64) {
    let pts = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
    p.add(egui::Shape::line(pts.to_vec(), Stroke::new(1.0_f32, Color32::WHITE)));
    let off = (time * 12.0) as f32 % 10.0;
    let r2 = r;
    // Desplaza el patrón para dar sensación de movimiento.
    let shifted = [
        r2.left_top() + vec2(off.min(r2.width()), 0.0),
        r2.right_top(),
        r2.right_bottom(),
        r2.left_bottom(),
        r2.left_top(),
        r2.left_top() + vec2(off.min(r2.width()), 0.0),
    ];
    p.extend(egui::Shape::dashed_line(&shifted, Stroke::new(1.0_f32, Color32::BLACK), 5.0, 5.0));
}

/// Contorno de una selección de cualquier forma (blanco con trazos negros).
fn draw_outline(p: &egui::Painter, segs: &[[(u32, u32); 2]], to_screen: impl Fn(u32, u32) -> Pos2, time: f64) {
    let white = Stroke::new(1.0_f32, Color32::WHITE);
    let black = Stroke::new(1.0_f32, Color32::BLACK);
    let phase = ((time * 4.0) as i64 % 2) as u32;
    for s in segs {
        let (a, b) = (to_screen(s[0].0, s[0].1), to_screen(s[1].0, s[1].1));
        p.line_segment([a, b], white);
        // Trazos negros de 4 px de imagen que alternan con el tiempo
        let horizontal = s[0].1 == s[1].1;
        let (start, end) = if horizontal { (s[0].0, s[1].0) } else { (s[0].1, s[1].1) };
        let mut k = start;
        while k < end {
            let dash_end = (k + 4).min(end);
            if ((k / 4) + phase).is_multiple_of(2) {
                let (pa, pb) = if horizontal {
                    (to_screen(k, s[0].1), to_screen(dash_end, s[0].1))
                } else {
                    (to_screen(s[0].0, k), to_screen(s[0].0, dash_end))
                };
                p.line_segment([pa, pb], black);
            }
            k = dash_end;
        }
    }
}

/// Imagen para pantalla: la composición sobre un damero que indica transparencia.
fn display_region(doc: &Document, r: IRect) -> ColorImage {
    let raw = doc.composite_region(r);
    let mut out = Vec::with_capacity(raw.len());
    let rw = r.width() as usize;
    for (i, p) in raw.chunks_exact(4).enumerate() {
        let x = r.x0 as usize + i % rw;
        let y = r.y0 as usize + i / rw;
        let bg = if ((x / 8) + (y / 8)).is_multiple_of(2) { 58.0 } else { 44.0 };
        let a = p[3] as f32 / 255.0;
        for &c in &p[..3] {
            out.push((c as f32 * a + bg * (1.0 - a)).round() as u8);
        }
        out.push(255);
    }
    ColorImage::from_rgba_unmultiplied([rw, r.height() as usize], &out)
}

impl eframe::App for PhotocraftApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.frame(ctx);
    }
}

impl PhotocraftApp {
    /// Un fotograma completo. Un fallo interno no cierra el programa: se guarda
    /// una copia de recuperación del trabajo y se avisa.
    pub fn frame(&mut self, ctx: &egui::Context) {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.ui(ctx)));
        if let Err(e) = result {
            self.internal_errors += 1;
            let what = e
                .downcast_ref::<&str>()
                .map(|s| s.to_string())
                .or_else(|| e.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "error desconocido".into());
            self.recover(&what);
        }
    }

    fn recover(&mut self, what: &str) {
        // Deja el documento en un estado coherente y suelta cualquier acción a medias.
        self.doc.repair();
        self.stroking = false;
        self.drag_from = None;
        self.move_drag = None;
        self.crop_rect = None;
        self.renaming = None;
        self.texture = None;
        self.thumbs_rev = u64::MAX;
        let mut msg = format!("Ha ocurrido un error interno ({what}). Puedes seguir trabajando.");
        if !self.headless
            && let Some(dir) = std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share/xispa-photocraft")) {
                let file = dir.join("recuperado.xpc");
                let saved = std::fs::create_dir_all(&dir).is_ok()
                    && std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| project::save_project(&self.doc, &file).is_ok())).unwrap_or(false);
                if saved {
                    msg += &format!("\n\nSe ha guardado una copia de tu trabajo en:\n{}", file.display());
                }
            }
        self.dialog = Some(Dialog::Error(msg));
    }

    fn ui(&mut self, ctx: &egui::Context) {
        self.doc.repair();
        // Cerrar la ventana con cambios sin guardar pide confirmación.
        if ctx.input(|i| i.viewport().close_requested()) && self.doc.modified && !self.allow_close {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            if self.dialog.is_none() {
                self.dialog = Some(Dialog::Discard(Pending::Quit));
            }
        }

        let dropped: Option<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().find_map(|f| f.path.clone()));
        if let Some(p) = dropped.filter(|_| self.dialog.is_none()) {
            self.request(Pending::Open(Some(p)));
        }
        // Con un diálogo abierto, el resto de la interfaz queda en pausa.
        let free = self.dialog.is_none();

        self.shortcuts(ctx);
        self.refresh_thumbs(ctx);

        egui::TopBottomPanel::top("menu").show(ctx, |ui| ui.add_enabled_ui(free, |ui| self.menu_bar(ui)));
        egui::TopBottomPanel::top("opciones")
            .exact_height(38.0)
            .frame(egui::Frame::none().fill(theme::PANEL).inner_margin(egui::Margin::symmetric(10.0, 4.0)).stroke(Stroke::new(1.0_f32, theme::BORDER)))
            .show(ctx, |ui| ui.add_enabled_ui(free, |ui| self.options_bar(ui)));
        egui::TopBottomPanel::bottom("estado").show(ctx, |ui| self.status_bar(ui));
        egui::SidePanel::left("herramientas").exact_width(50.0).resizable(false).show(ctx, |ui| ui.add_enabled_ui(free, |ui| self.tools_panel(ui)));
        egui::SidePanel::right("paneles").default_width(300.0).min_width(270.0).max_width(420.0).show(ctx, |ui| ui.add_enabled_ui(free, |ui| self.side_panel(ui)));
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(theme::BG))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                ui.add_enabled_ui(free, |ui| self.doc_tab(ui));
                self.canvas(ui);
            });

        if let Some(mut d) = self.dialog.take() {
            let keep = self.show_dialog(ctx, &mut d);
            if keep && self.dialog.is_none() {
                self.dialog = Some(d);
            }
        }

        let title = format!("{}{} — Xispa Photocraft", if self.doc.modified { "• " } else { "" }, self.doc_name());
        if title != self.title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.title = title;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, MouseWheelUnit, PointerButton, RawInput};

    /// Usa la interfaz completa al azar (clics, arrastres, teclas, rueda) y
    /// comprueba que nunca hay errores internos ni documentos incoherentes.
    fn monkey(seed: u64, frames: usize) {
        let ctx = egui::Context::default();
        let mut doc = Document::new(320, 200, false);
        doc.add_layer();
        let mut app = PhotocraftApp::headless(&ctx, doc);
        let mut s = seed;
        let mut rnd = |n: u32| {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((s >> 33) % n.max(1) as u64) as u32
        };
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 800.0));
        let mut pos = pos2(600.0, 400.0);
        let mut down = false;
        let tool_keys: Vec<Key> = Tool::ALL.iter().map(|t| t.key()).collect();
        for f in 0..frames {
            let mut events = Vec::new();
            let mut mods = Modifiers::NONE;
            match rnd(20) {
                // movimiento (la mayor parte del tiempo sobre el lienzo)
                0..=7 => {
                    let (x0, x1, y0) = if rnd(5) == 0 { (0.0, 1280.0, 24.0) } else { (60.0, 980.0, 100.0) };
                    pos = pos2(x0 + rnd((x1 - x0) as u32) as f32, y0 + rnd(780 - y0 as u32) as f32);
                    events.push(Event::PointerMoved(pos));
                }
                8..=10 => {
                    down = !down;
                    events.push(Event::PointerButton { pos, button: PointerButton::Primary, pressed: down, modifiers: mods });
                }
                11 => {
                    let k = tool_keys[rnd(tool_keys.len() as u32) as usize];
                    events.push(Event::Key { key: k, physical_key: None, pressed: true, repeat: false, modifiers: mods });
                }
                12 => {
                    let k = [Key::Delete, Key::Enter, Key::Escape, Key::X, Key::D][rnd(5) as usize];
                    events.push(Event::Key { key: k, physical_key: None, pressed: true, repeat: false, modifiers: mods });
                }
                13 => {
                    mods = Modifiers::COMMAND;
                    let k = [Key::Z, Key::Y, Key::A, Key::D, Key::I, Key::Num0, Key::Num1][rnd(7) as usize];
                    events.push(Event::Key { key: k, physical_key: None, pressed: true, repeat: false, modifiers: mods });
                }
                14 => events.push(Event::Text(["[", "]", "+", "-"][rnd(4) as usize].into())),
                15 => events.push(Event::MouseWheel { unit: MouseWheelUnit::Point, delta: vec2(0.0, rnd(200) as f32 - 100.0), modifiers: mods }),
                16 => {
                    // doble clic (renombrar capas, etc.)
                    for pressed in [true, false, true, false] {
                        events.push(Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: mods });
                    }
                    down = false;
                }
                17 => events.push(Event::PointerButton { pos, button: PointerButton::Secondary, pressed: rnd(2) == 0, modifiers: mods }),
                _ => {}
            }
            let input = RawInput {
                screen_rect: Some(screen),
                time: Some(f as f64 / 30.0),
                predicted_dt: 1.0 / 30.0,
                modifiers: mods,
                events,
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| app.frame(ctx));
            // Un diálogo de error indicaría un fallo interno capturado.
            assert_eq!(app.internal_errors, 0, "error interno en el fotograma {f} (semilla {seed})");
            let d = &app.doc;
            assert!(d.active < d.layers.len());
            for l in &d.layers {
                assert_eq!(l.pixels.dimensions(), (d.width, d.height), "fotograma {f}");
            }
            // Cierra diálogos de vez en cuando para que la prueba siga usando el lienzo.
            if app.dialog.is_some() && rnd(40) == 0 {
                app.dialog = None;
            }
        }
        // La prueba tiene que haber modificado la imagen de verdad muchas veces.
        assert!(app.doc.revision > 50, "la prueba apenas ha editado (semilla {seed}, revisión {})", app.doc.revision);
    }

    #[test]
    fn random_use_of_every_tool_has_no_errors() {
        for seed in 1..=6 {
            monkey(seed, 2500);
        }
    }

    #[test]
    fn each_tool_drag_on_canvas_works() {
        let ctx = egui::Context::default();
        let mut app = PhotocraftApp::headless(&ctx, Document::new(300, 200, false));
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 800.0));
        let mut t = 0.0;
        let mut frame = |app: &mut PhotocraftApp, events: Vec<Event>| {
            t += 0.05;
            let input = RawInput { screen_rect: Some(screen), time: Some(t), predicted_dt: 1.0 / 30.0, events, ..Default::default() };
            let _ = ctx.run(input, |ctx| app.frame(ctx));
        };
        for _ in 0..3 {
            frame(&mut app, vec![]);
        }
        let press = |p: Pos2, down: bool| Event::PointerButton { pos: p, button: PointerButton::Primary, pressed: down, modifiers: Modifiers::NONE };
        for tool in Tool::ALL {
            app.set_tool(tool);
            if tool == Tool::Clone {
                app.clone_src = Some((20.0, 20.0));
            }
            if tool == Tool::Fill {
                // Un color distinto del que ya hay bajo el cursor.
                app.set_primary(Color32::from_rgb(10, 200, 90));
            }
            let layers = app.doc.layers.len();
            let rev = app.doc.revision;
            // Centro del lienzo: la imagen siempre queda centrada, también tras recortar.
            let a = pos2(480.0, 420.0);
            let b = pos2(560.0, 470.0);
            frame(&mut app, vec![Event::PointerMoved(a)]);
            if matches!(tool, Tool::Wand | Tool::Text | Tool::Fill | Tool::Zoom | Tool::Picker) {
                frame(&mut app, vec![press(a, true)]);
                frame(&mut app, vec![press(a, false)]);
            } else {
                frame(&mut app, vec![press(a, true)]);
                // El lazo necesita encerrar una zona: recorre un triángulo.
                let path: Vec<Pos2> = if tool == Tool::Lasso { vec![b, pos2(a.x, b.y), a] } else { vec![b] };
                let mut from = a;
                for to in path.iter().copied() {
                    for k in 1..=10 {
                        frame(&mut app, vec![Event::PointerMoved(from + (to - from) * (k as f32 / 10.0))]);
                    }
                    from = to;
                }
                frame(&mut app, vec![press(from, false)]);
            }
            frame(&mut app, vec![]);
            assert_eq!(app.internal_errors, 0, "{tool:?}");
            match tool {
                t if t.is_brush() || matches!(t, Tool::Gradient | Tool::Shape | Tool::Move | Tool::Fill) => {
                    assert!(app.doc.revision > rev, "{tool:?} no ha modificado la imagen");
                }
                Tool::Marquee | Tool::Lasso | Tool::Wand => {
                    assert!(app.doc.selection.is_some(), "{tool:?} no ha creado la selección");
                    app.deselect();
                }
                Tool::Crop => {
                    assert!(app.crop_rect.is_some(), "no hay zona de recorte");
                    let before = (app.doc.width, app.doc.height);
                    app.apply_crop();
                    assert_ne!((app.doc.width, app.doc.height), before);
                }
                Tool::Text => {
                    assert!(matches!(app.dialog, Some(Dialog::Text { .. })), "no se ha abierto el diálogo de texto");
                    assert_eq!(app.doc.layers.len(), layers + 1);
                    let (pos, layer) = match &app.dialog {
                        Some(Dialog::Text { pos, layer, .. }) => (*pos, *layer),
                        _ => unreachable!(),
                    };
                    app.render_text_layer(pos, "Hola", layer);
                    assert!(app.doc.layers[layer].pixels.pixels().any(|p| p[3] > 0), "el texto no se ha dibujado");
                    app.dialog = None;
                }
                Tool::Zoom => assert!(app.zoom > 0.0),
                _ => {}
            }
        }
    }

    #[test]
    fn brushes_respect_a_lasso_selection() {
        let ctx = egui::Context::default();
        let mut app = PhotocraftApp::headless(&ctx, Document::new(100, 100, false));
        app.doc.set_selection(Selection::polygon(&[(0.0, 0.0), (50.0, 0.0), (0.0, 50.0)], 100, 100));
        app.set_primary(Color32::RED);
        app.size = 20.0;
        app.hardness = 1.0;
        let clip = app.doc.edit_area();
        app.brush_step(Tool::Brush, (5.0, 5.0), clip);
        app.brush_step(Tool::Brush, (95.0, 95.0), clip);
        let px = &app.doc.layers[0].pixels;
        assert_eq!(px.get_pixel(5, 5).0, [255, 0, 0, 255], "dentro de la selección se pinta");
        assert_eq!(px.get_pixel(60, 60).0, [255, 255, 255, 255], "fuera no");
    }
}
