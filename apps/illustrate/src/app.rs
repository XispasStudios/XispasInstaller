//! Interfaz de Xispa Illustrate.

use crate::files;
use crate::fonts::Fonts;
use crate::icons::{self, Icon};
use crate::model::{p, smooth_path, Bounds, Color, Document, History, Kind, Node, Shape, Style, P};
use crate::render;
use crate::theme;
use eframe::egui::{
    self, pos2, vec2, Color32, ColorImage, CursorIcon, Key, KeyboardShortcut, Modifiers, PointerButton, Pos2, Rect, RichText, Sense, Stroke,
    TextureHandle, TextureOptions, Vec2,
};
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Tool {
    Select,
    Direct,
    Pen,
    Pencil,
    Rect,
    Ellipse,
    Line,
    Text,
    Picker,
    Hand,
    Zoom,
}

impl Tool {
    const ALL: [Tool; 11] = [
        Tool::Select,
        Tool::Direct,
        Tool::Pen,
        Tool::Pencil,
        Tool::Rect,
        Tool::Ellipse,
        Tool::Line,
        Tool::Text,
        Tool::Picker,
        Tool::Hand,
        Tool::Zoom,
    ];
    const GROUP_ENDS: [usize; 3] = [1, 3, 7];

    fn label(self) -> &'static str {
        match self {
            Tool::Select => "Selección",
            Tool::Direct => "Selección directa",
            Tool::Pen => "Pluma",
            Tool::Pencil => "Lápiz",
            Tool::Rect => "Rectángulo",
            Tool::Ellipse => "Elipse",
            Tool::Line => "Línea",
            Tool::Text => "Texto",
            Tool::Picker => "Cuentagotas",
            Tool::Hand => "Mano",
            Tool::Zoom => "Zoom",
        }
    }

    fn key(self) -> Key {
        match self {
            Tool::Select => Key::V,
            Tool::Direct => Key::A,
            Tool::Pen => Key::P,
            Tool::Pencil => Key::N,
            Tool::Rect => Key::M,
            Tool::Ellipse => Key::L,
            Tool::Line => Key::Backslash,
            Tool::Text => Key::T,
            Tool::Picker => Key::I,
            Tool::Hand => Key::H,
            Tool::Zoom => Key::Z,
        }
    }

    fn key_label(self) -> &'static str {
        match self {
            Tool::Line => "\\",
            _ => "",
        }
    }

    fn icon(self) -> Icon {
        match self {
            Tool::Select => Icon::Arrow,
            Tool::Direct => Icon::DirectArrow,
            Tool::Pen => Icon::PenNib,
            Tool::Pencil => Icon::Pencil,
            Tool::Rect => Icon::RectShape,
            Tool::Ellipse => Icon::EllipseShape,
            Tool::Line => Icon::LineShape,
            Tool::Text => Icon::Text,
            Tool::Picker => Icon::Picker,
            Tool::Hand => Icon::Hand,
            Tool::Zoom => Icon::Zoom,
        }
    }
}

/// Parte de un nodo que se arrastra con la selección directa.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Part {
    Point,
    In,
    Out,
}

enum Drag {
    None,
    Move { start: P, orig: Vec<Shape>, before: Document, moved: bool },
    Resize { handle: usize, from: Bounds, orig: Vec<Shape>, before: Document },
    Marquee { start: P, add: bool },
    Create { start: P, id: u64 },
    Pencil { pts: Vec<P> },
    Node { id: u64, idx: usize, part: Part, before: Document },
    PenHandle { id: u64 },
}

enum Pending {
    New,
    Open(Option<PathBuf>),
    Quit,
}

enum Dialog {
    NewDoc { w: f32, h: f32, transparent: bool },
    Text { pos: P, text: String, edit: Option<u64> },
    ExportPng { scale: f32 },
    Discard(Pending),
    Shortcuts,
    About,
    Error(String),
}

const PRESETS: [(&str, f32, f32); 6] = [
    ("1920 × 1080 (HD)", 1920.0, 1080.0),
    ("1080 × 1080 (cuadrado)", 1080.0, 1080.0),
    ("1080 × 1920 (historia)", 1080.0, 1920.0),
    ("A4 vertical (595 × 842)", 595.0, 842.0),
    ("Icono (512 × 512)", 512.0, 512.0),
    ("Póster (1200 × 1800)", 1200.0, 1800.0),
];

pub struct IllustrateApp {
    doc: Document,
    history: History,
    fonts: Fonts,
    path: Option<PathBuf>,
    modified: bool,
    tool: Tool,
    style: Style,
    corner: f32,
    text_size: f32,
    font: String,
    sel: Vec<u64>,
    zoom: f32,
    pan: Vec2,
    fit_next: bool,
    rev: u64,
    tex: Option<TextureHandle>,
    tex_key: Option<(u64, [i32; 4], u32)>,
    tex_rect: Rect,
    drag: Drag,
    pen: Option<u64>,
    node: Option<(u64, usize)>,
    clipboard: Vec<Shape>,
    panel_edit: bool,
    renaming: Option<u64>,
    dialog: Option<Dialog>,
    status: String,
    hover: Option<P>,
    allow_close: bool,
    title: String,
    headless: bool,
    pub internal_errors: u32,
}

fn c32(c: Color) -> Color32 {
    Color32::from_rgba_unmultiplied(c.0[0], c.0[1], c.0[2], c.0[3])
}

fn from32(c: Color32) -> Color {
    Color(c.to_srgba_unmultiplied())
}

impl IllustrateApp {
    pub fn new(cc: &eframe::CreationContext<'_>, path: Option<PathBuf>) -> Self {
        Self::create(&cc.egui_ctx, path)
    }

    #[cfg(test)]
    pub fn headless(ctx: &egui::Context, doc: Document) -> Self {
        let mut a = Self::create(ctx, None);
        a.doc = doc;
        a.headless = true;
        a
    }

    fn create(ctx: &egui::Context, path: Option<PathBuf>) -> Self {
        theme::apply(ctx);
        let fonts = Fonts::load();
        let font = fonts.default_name();
        let mut app = Self {
            doc: Document::new(1200.0, 800.0),
            history: History::default(),
            fonts,
            path: None,
            modified: false,
            tool: Tool::Select,
            style: Style::default(),
            corner: 0.0,
            text_size: 64.0,
            font,
            sel: Vec::new(),
            zoom: 1.0,
            pan: Vec2::ZERO,
            fit_next: true,
            rev: 0,
            tex: None,
            tex_key: None,
            tex_rect: Rect::NOTHING,
            drag: Drag::None,
            pen: None,
            node: None,
            clipboard: Vec::new(),
            panel_edit: false,
            renaming: None,
            dialog: None,
            status: "Listo".into(),
            hover: None,
            allow_close: false,
            title: String::new(),
            headless: false,
            internal_errors: 0,
        };
        if let Some(p) = path {
            app.open(Some(p));
        }
        app
    }

    // ---------- estado ----------

    fn changed(&mut self) {
        self.rev += 1;
        self.modified = true;
    }

    fn checkpoint(&mut self) {
        self.history.push(self.doc.clone());
    }

    fn set_doc(&mut self, doc: Document, path: Option<PathBuf>) {
        self.doc = doc;
        self.path = path;
        self.history.clear();
        self.sel.clear();
        self.node = None;
        self.pen = None;
        self.drag = Drag::None;
        self.modified = false;
        self.fit_next = true;
        self.rev += 1;
    }

    fn doc_name(&self) -> String {
        self.path.as_ref().and_then(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "Sin título".into())
    }

    fn selected_alive(&mut self) {
        let doc = &self.doc;
        self.sel.retain(|id| doc.get(*id).is_some());
        if self.node.is_some_and(|(id, _)| doc.get(id).is_none()) {
            self.node = None;
        }
        if self.pen.is_some_and(|id| doc.get(id).is_none()) {
            self.pen = None;
        }
    }

    fn set_tool(&mut self, t: Tool) {
        if t == self.tool {
            return;
        }
        self.finish_pen();
        self.drag = Drag::None;
        if t != Tool::Direct {
            self.node = None;
        }
        self.tool = t;
    }

    /// Termina el trazado de la pluma; si tiene menos de dos nodos, lo quita.
    fn finish_pen(&mut self) {
        if let Some(id) = self.pen.take() {
            let short = matches!(self.doc.get(id).map(|s| &s.kind), Some(Kind::Path { nodes, .. }) if nodes.len() < 2);
            if short {
                self.doc.remove(&[id]);
                self.sel.retain(|s| *s != id);
                self.changed();
            } else {
                self.status = "Trazado terminado".into();
            }
        }
    }

    fn undo(&mut self) {
        self.finish_pen();
        if self.history.undo(&mut self.doc) {
            self.status = "Deshecho".into();
            self.changed();
        } else {
            self.status = "Nada que deshacer".into();
        }
        self.selected_alive();
    }

    fn redo(&mut self) {
        self.finish_pen();
        if self.history.redo(&mut self.doc) {
            self.status = "Rehecho".into();
            self.changed();
        } else {
            self.status = "Nada que rehacer".into();
        }
        self.selected_alive();
    }

    fn delete_selection(&mut self) {
        if let Some((id, idx)) = self.node {
            let can = matches!(self.doc.get(id).map(|s| &s.kind), Some(Kind::Path { nodes, .. }) if nodes.len() > 2);
            if can {
                self.checkpoint();
                if let Some(Kind::Path { nodes, .. }) = self.doc.get_mut(id).map(|s| &mut s.kind)
                    && idx < nodes.len() {
                        nodes.remove(idx);
                    }
                self.node = None;
                self.changed();
                self.status = "Nodo eliminado".into();
                return;
            }
        }
        if self.sel.is_empty() {
            return;
        }
        self.checkpoint();
        let sel = std::mem::take(&mut self.sel);
        self.doc.remove(&sel);
        self.node = None;
        self.changed();
        self.status = format!("{} objeto(s) eliminado(s)", sel.len());
    }

    fn copy(&mut self) {
        self.clipboard = self.doc.shapes.iter().filter(|s| self.sel.contains(&s.id)).cloned().collect();
        self.status = format!("{} objeto(s) copiado(s)", self.clipboard.len());
    }

    fn paste(&mut self) {
        if self.clipboard.is_empty() {
            return;
        }
        self.checkpoint();
        let mut ids = Vec::new();
        for mut s in self.clipboard.clone() {
            s.id = self.doc.next_id;
            self.doc.next_id += 1;
            s.kind.translate(12.0, 12.0);
            ids.push(s.id);
            self.doc.shapes.push(s);
        }
        // La próxima vez se pega un poco más abajo.
        for s in self.clipboard.iter_mut() {
            s.kind.translate(12.0, 12.0);
        }
        self.sel = ids;
        self.changed();
    }

    fn duplicate(&mut self) {
        if self.sel.is_empty() {
            return;
        }
        self.checkpoint();
        let sel = self.sel.clone();
        self.sel = self.doc.duplicate(&sel, 12.0, 12.0);
        self.changed();
    }

    fn select_all(&mut self) {
        self.sel = self.doc.shapes.iter().filter(|s| s.visible && !s.locked).map(|s| s.id).collect();
    }

    fn nudge(&mut self, dx: f32, dy: f32) {
        if self.sel.is_empty() {
            return;
        }
        self.checkpoint();
        for id in self.sel.clone() {
            if let Some(s) = self.doc.get_mut(id) {
                s.kind.translate(dx, dy);
            }
        }
        self.changed();
    }

    fn restack(&mut self, up: bool, all: bool) {
        if self.sel.is_empty() {
            return;
        }
        self.checkpoint();
        let sel = self.sel.clone();
        self.doc.restack(&sel, up, all);
        self.changed();
    }

    /// Alinea la selección (o un objeto suelto con la mesa de trabajo).
    fn align(&mut self, how: Icon) {
        if self.sel.is_empty() {
            return;
        }
        let target = if self.sel.len() == 1 { Bounds { min: p(0.0, 0.0), max: p(self.doc.width, self.doc.height) } } else { self.doc.bounds_of(&self.sel) };
        self.checkpoint();
        for id in self.sel.clone() {
            let Some(s) = self.doc.get_mut(id) else { continue };
            let b = s.kind.bounds();
            let (dx, dy) = match how {
                Icon::AlignLeft => (target.min.x - b.min.x, 0.0),
                Icon::AlignCenterH => (target.center().x - b.center().x, 0.0),
                Icon::AlignRight => (target.max.x - b.max.x, 0.0),
                Icon::AlignTop => (0.0, target.min.y - b.min.y),
                Icon::AlignCenterV => (0.0, target.center().y - b.center().y),
                _ => (0.0, target.max.y - b.max.y),
            };
            s.kind.translate(dx, dy);
        }
        self.changed();
    }

    /// Cambia el estilo de la selección (y el estilo para formas nuevas).
    fn apply_style(&mut self, f: impl Fn(&mut Style)) {
        f(&mut self.style);
        if self.sel.is_empty() {
            return;
        }
        if !self.panel_edit {
            self.checkpoint();
            self.panel_edit = true;
        }
        for id in self.sel.clone() {
            if let Some(s) = self.doc.get_mut(id) {
                f(&mut s.style);
            }
        }
        self.changed();
    }

    // ---------- archivos ----------

    fn file_dialog(&self) -> Option<rfd::FileDialog> {
        (!self.headless).then(rfd::FileDialog::new)
    }

    fn request(&mut self, p: Pending) {
        if self.modified {
            self.dialog = Some(Dialog::Discard(p));
        } else {
            self.run_pending(p);
        }
    }

    fn run_pending(&mut self, p: Pending) {
        match p {
            Pending::New => self.dialog = Some(Dialog::NewDoc { w: 1920.0, h: 1080.0, transparent: false }),
            Pending::Open(path) => self.open(path),
            Pending::Quit => self.allow_close = true,
        }
    }

    fn open(&mut self, path: Option<PathBuf>) {
        let path = path.or_else(|| self.file_dialog()?.set_title("Abrir").add_filter("Proyecto de Illustrate", &["xvec"]).pick_file());
        let Some(path) = path else { return };
        match files::load(&path) {
            Ok(d) => {
                self.status = format!("Abierto: {}", path.display());
                self.set_doc(d, Some(path));
            }
            Err(e) => self.dialog = Some(Dialog::Error(e)),
        }
    }

    fn save(&mut self, ask: bool) -> bool {
        let path = match self.path.clone().filter(|p| files::is_project(p)) {
            Some(p) if !ask => Some(p),
            _ => {
                let name = format!("{}.xvec", self.path.as_ref().and_then(|p| p.file_stem()).map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "sin título".into()));
                self.file_dialog()
                    .and_then(|d| d.set_title("Guardar proyecto").add_filter("Proyecto de Illustrate", &["xvec"]).set_file_name(name).save_file())
                    .map(|p| if files::is_project(&p) { p } else { p.with_extension("xvec") })
            }
        };
        let Some(path) = path else { return false };
        match files::save(&self.doc, &path) {
            Ok(()) => {
                self.status = format!("Guardado: {}", path.display());
                self.path = Some(path);
                self.modified = false;
                true
            }
            Err(e) => {
                self.dialog = Some(Dialog::Error(e));
                false
            }
        }
    }

    fn export(&mut self, svg: bool, scale: f32, text_as_paths: bool) {
        let stem = self.path.as_ref().and_then(|p| p.file_stem()).map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "dibujo".into());
        let (ext, label) = if svg { ("svg", "SVG") } else { ("png", "PNG") };
        let Some(mut path) = self.file_dialog().and_then(|d| d.set_title(format!("Exportar {label}")).add_filter(label, &[ext]).set_file_name(format!("{stem}.{ext}")).save_file()) else {
            return;
        };
        if path.extension().is_none() {
            path.set_extension(ext);
        }
        let r = if svg { files::export_svg(&self.doc, &self.fonts, &path, text_as_paths) } else { files::export_png(&self.doc, &self.fonts, &path, scale) };
        match r {
            Ok(()) => self.status = format!("Exportado: {}", path.display()),
            Err(e) => self.dialog = Some(Dialog::Error(e)),
        }
    }

    // ---------- atajos ----------

    fn shortcuts(&mut self, ctx: &egui::Context) {
        if self.dialog.is_some() {
            return;
        }
        let typing = ctx.wants_keyboard_input();
        let cmd = Modifiers::COMMAND;
        let cs = Modifiers::COMMAND | Modifiers::SHIFT;
        let hit = |m: Modifiers, k: Key| ctx.input_mut(|i| i.consume_shortcut(&KeyboardShortcut::new(m, k)));
        let busy = !matches!(self.drag, Drag::None);
        if hit(cmd, Key::S) {
            self.save(false);
        }
        if hit(cs, Key::S) {
            self.save(true);
        }
        if hit(cmd, Key::N) {
            self.request(Pending::New);
        }
        if hit(cmd, Key::O) {
            self.request(Pending::Open(None));
        }
        if hit(cmd, Key::E) {
            self.export(true, 1.0, true);
        }
        if typing || busy {
            return;
        }
        if hit(cs, Key::Z) || hit(cmd, Key::Y) {
            self.redo();
        } else if hit(cmd, Key::Z) {
            self.undo();
        }
        if hit(cmd, Key::C) {
            self.copy();
        }
        if hit(cmd, Key::X) {
            self.copy();
            self.delete_selection();
        }
        if hit(cmd, Key::V) {
            self.paste();
        }
        if hit(cmd, Key::D) {
            self.duplicate();
        }
        if hit(cmd, Key::A) {
            self.select_all();
        }
        if hit(cs, Key::CloseBracket) {
            self.restack(true, true);
        } else if hit(cmd, Key::CloseBracket) {
            self.restack(true, false);
        }
        if hit(cs, Key::OpenBracket) {
            self.restack(false, true);
        } else if hit(cmd, Key::OpenBracket) {
            self.restack(false, false);
        }
        if hit(cmd, Key::Num0) {
            self.fit_next = true;
        }
        if hit(cmd, Key::Num1) {
            self.zoom = 1.0;
        }
        let mut keys: Vec<(Key, bool)> = Vec::new();
        ctx.input(|i| {
            for e in &i.events {
                if let egui::Event::Text(t) = e {
                    match t.as_str() {
                        "+" => self.zoom = (self.zoom * 1.25).clamp(0.05, 64.0),
                        "-" => self.zoom = (self.zoom / 1.25).clamp(0.05, 64.0),
                        _ => {}
                    }
                }
            }
            for k in [Key::Delete, Key::Backspace, Key::Enter, Key::Escape, Key::ArrowLeft, Key::ArrowRight, Key::ArrowUp, Key::ArrowDown] {
                if i.key_pressed(k) {
                    keys.push((k, i.modifiers.shift));
                }
            }
            if i.modifiers.command || i.modifiers.alt {
                return;
            }
            for t in Tool::ALL {
                if i.key_pressed(t.key()) {
                    keys.push((t.key(), false));
                }
            }
        });
        for (k, shift) in keys {
            if let Some(t) = Tool::ALL.into_iter().find(|t| t.key() == k) {
                self.set_tool(t);
                continue;
            }
            let step = if shift { 10.0 } else { 1.0 };
            match k {
                Key::Delete | Key::Backspace => self.delete_selection(),
                Key::Enter => self.finish_pen(),
                Key::Escape => {
                    if self.pen.is_some() {
                        self.finish_pen();
                    } else {
                        self.sel.clear();
                        self.node = None;
                    }
                }
                Key::ArrowLeft => self.nudge(-step, 0.0),
                Key::ArrowRight => self.nudge(step, 0.0),
                Key::ArrowUp => self.nudge(0.0, -step),
                Key::ArrowDown => self.nudge(0.0, step),
                _ => {}
            }
        }
    }

    // ---------- menús y paneles ----------

    fn menu_bar(&mut self, ui: &mut egui::Ui) {
        egui::menu::bar(ui, |ui| {
            let (r, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
            icons::paint_logo(ui.painter(), r);
            ui.menu_button("Archivo", |ui| {
                for (label, act) in [
                    ("Nuevo…   Ctrl+N", 0),
                    ("Abrir…   Ctrl+O", 1),
                    ("Guardar   Ctrl+S", 2),
                    ("Guardar como…   Ctrl+Mayús+S", 3),
                    ("Exportar SVG…   Ctrl+E", 4),
                    ("Exportar SVG con texto editable…", 7),
                    ("Exportar PNG…", 5),
                    ("Salir", 6),
                ] {
                    if act == 2 || act == 4 || act == 6 {
                        ui.separator();
                    }
                    if ui.button(label).clicked() {
                        ui.close_menu();
                        match act {
                            0 => self.request(Pending::New),
                            1 => self.request(Pending::Open(None)),
                            2 => {
                                self.save(false);
                            }
                            3 => {
                                self.save(true);
                            }
                            4 => self.export(true, 1.0, true),
                            7 => self.export(true, 1.0, false),
                            5 => self.dialog = Some(Dialog::ExportPng { scale: 1.0 }),
                            _ => ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close),
                        }
                    }
                }
            });
            ui.menu_button("Editar", |ui| {
                let has = !self.sel.is_empty();
                for (label, enabled, act) in [
                    ("Deshacer   Ctrl+Z", self.history.can_undo(), 0),
                    ("Rehacer   Ctrl+Mayús+Z", self.history.can_redo(), 1),
                    ("Cortar   Ctrl+X", has, 2),
                    ("Copiar   Ctrl+C", has, 3),
                    ("Pegar   Ctrl+V", !self.clipboard.is_empty(), 4),
                    ("Duplicar   Ctrl+D", has, 5),
                    ("Eliminar   Supr", has, 6),
                    ("Seleccionar todo   Ctrl+A", true, 7),
                ] {
                    if act == 2 || act == 7 {
                        ui.separator();
                    }
                    if ui.add_enabled(enabled, egui::Button::new(label)).clicked() {
                        ui.close_menu();
                        match act {
                            0 => self.undo(),
                            1 => self.redo(),
                            2 => {
                                self.copy();
                                self.delete_selection();
                            }
                            3 => self.copy(),
                            4 => self.paste(),
                            5 => self.duplicate(),
                            6 => self.delete_selection(),
                            _ => self.select_all(),
                        }
                    }
                }
            });
            ui.menu_button("Objeto", |ui| {
                let has = !self.sel.is_empty();
                for (label, act) in [
                    ("Traer al frente   Ctrl+Mayús+]", 0),
                    ("Traer adelante   Ctrl+]", 1),
                    ("Enviar atrás   Ctrl+[", 2),
                    ("Enviar al fondo   Ctrl+Mayús+[", 3),
                    ("Bloquear", 4),
                    ("Ocultar", 5),
                ] {
                    if ui.add_enabled(has, egui::Button::new(label)).clicked() {
                        ui.close_menu();
                        match act {
                            0 => self.restack(true, true),
                            1 => self.restack(true, false),
                            2 => self.restack(false, false),
                            3 => self.restack(false, true),
                            _ => {
                                self.checkpoint();
                                for id in self.sel.clone() {
                                    if let Some(s) = self.doc.get_mut(id) {
                                        if act == 4 {
                                            s.locked = true;
                                        } else {
                                            s.visible = false;
                                        }
                                    }
                                }
                                self.sel.clear();
                                self.changed();
                            }
                        }
                    }
                }
                ui.separator();
                if ui.button("Mostrar y desbloquear todo").clicked() {
                    ui.close_menu();
                    self.checkpoint();
                    for s in self.doc.shapes.iter_mut() {
                        s.visible = true;
                        s.locked = false;
                    }
                    self.changed();
                }
                if ui.button("Tamaño de la mesa de trabajo…").clicked() {
                    ui.close_menu();
                    self.dialog = Some(Dialog::NewDoc { w: self.doc.width, h: self.doc.height, transparent: self.doc.background.is_none() });
                }
            });
            ui.menu_button("Vista", |ui| {
                if ui.button("Acercar   +").clicked() {
                    self.zoom = (self.zoom * 1.25).clamp(0.05, 64.0);
                }
                if ui.button("Alejar   −").clicked() {
                    self.zoom = (self.zoom / 1.25).clamp(0.05, 64.0);
                }
                if ui.button("Ajustar a la ventana   Ctrl+0").clicked() {
                    ui.close_menu();
                    self.fit_next = true;
                }
                if ui.button("Tamaño real   Ctrl+1").clicked() {
                    ui.close_menu();
                    self.zoom = 1.0;
                }
            });
            ui.menu_button("Ayuda", |ui| {
                if ui.button("Atajos de teclado").clicked() {
                    ui.close_menu();
                    self.dialog = Some(Dialog::Shortcuts);
                }
                if ui.button("Acerca de Illustrate").clicked() {
                    ui.close_menu();
                    self.dialog = Some(Dialog::About);
                }
            });
        });
    }

    fn options_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_centered(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::hover());
            icons::paint(ui.painter(), r, self.tool.icon(), theme::ACCENT_HOVER);
            ui.label(theme::caps(self.tool.label(), 12.5));
            ui.separator();
            match self.tool {
                Tool::Select | Tool::Direct => {
                    if self.sel.is_empty() {
                        ui.label(if self.tool == Tool::Select {
                            "Haz clic en un objeto o arrastra para seleccionar varios. Mayús añade."
                        } else {
                            "Haz clic en un trazado para editar sus nodos y tiradores."
                        });
                    } else {
                        let b = self.doc.bounds_of(&self.sel);
                        let (mut x, mut y, mut w, mut h) = (b.min.x, b.min.y, b.width(), b.height());
                        let mut changed = false;
                        for (label, v, min) in [("X", &mut x, -100000.0), ("Y", &mut y, -100000.0), ("An", &mut w, 0.1), ("Al", &mut h, 0.1)] {
                            ui.label(label);
                            changed |= ui.add(egui::DragValue::new(v).range(min..=100000.0).speed(1.0).max_decimals(1)).changed();
                        }
                        if changed {
                            let to = Bounds { min: p(x, y), max: p(x + w.max(0.1), y + h.max(0.1)) };
                            if !self.panel_edit {
                                self.checkpoint();
                                self.panel_edit = true;
                            }
                            for id in self.sel.clone() {
                                if let Some(s) = self.doc.get_mut(id) {
                                    let sb = s.kind.bounds();
                                    // Cada objeto conserva su sitio dentro del conjunto.
                                    let map = |q: P| {
                                        let fx = if b.width() > 1e-4 { (q.x - b.min.x) / b.width() } else { 0.0 };
                                        let fy = if b.height() > 1e-4 { (q.y - b.min.y) / b.height() } else { 0.0 };
                                        p(to.min.x + fx * to.width(), to.min.y + fy * to.height())
                                    };
                                    s.kind.fit(sb, Bounds::from_points(map(sb.min), map(sb.max)));
                                }
                            }
                            self.changed();
                        }
                        ui.label(RichText::new(format!("{} seleccionado(s)", self.sel.len())).color(theme::MUTED));
                    }
                }
                Tool::Rect => {
                    ui.label("Radio de esquinas");
                    ui.add(egui::DragValue::new(&mut self.corner).range(0.0..=1000.0).suffix(" px"));
                    ui.label(RichText::new("Arrastra para dibujar. Mayús: cuadrado.").color(theme::MUTED));
                }
                Tool::Ellipse => {
                    ui.label(RichText::new("Arrastra para dibujar. Mayús: círculo.").color(theme::MUTED));
                }
                Tool::Line => {
                    ui.label(RichText::new("Arrastra para dibujar. Mayús: ángulos de 45°.").color(theme::MUTED));
                }
                Tool::Pen => {
                    ui.label(RichText::new("Clic: punto recto · arrastrar: curva · clic en el primer punto: cerrar · clic en el último o Intro: terminar").color(theme::MUTED));
                }
                Tool::Pencil => {
                    ui.label(RichText::new("Dibuja a mano alzada; la línea se suaviza sola.").color(theme::MUTED));
                }
                Tool::Text => {
                    ui.label("Fuente");
                    egui::ComboBox::from_id_salt("fuente").width(200.0).selected_text(self.font.clone()).show_ui(ui, |ui| {
                        for f in &self.fonts.list {
                            ui.selectable_value(&mut self.font, f.name.clone(), &f.name);
                        }
                    });
                    ui.label("Tamaño");
                    ui.add(egui::DragValue::new(&mut self.text_size).range(4.0..=1000.0).suffix(" px"));
                    ui.label(RichText::new("Clic donde quieras escribir.").color(theme::MUTED));
                }
                Tool::Picker => {
                    ui.label(RichText::new("Clic en un objeto para copiar su estilo (a la selección, si hay).").color(theme::MUTED));
                }
                Tool::Hand | Tool::Zoom => {
                    if ui.add(theme::secondary_button("Ajustar")).clicked() {
                        self.fit_next = true;
                    }
                    if ui.add(theme::secondary_button("100 %")).clicked() {
                        self.zoom = 1.0;
                    }
                    ui.label(RichText::new(if self.tool == Tool::Zoom { "Clic: acercar · Alt+clic: alejar" } else { "Arrastra para mover la vista" }).color(theme::MUTED));
                }
            }
        });
    }

    fn tools_panel(&mut self, ui: &mut egui::Ui) {
        ui.add_space(4.0);
        ui.vertical_centered(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            for (i, t) in Tool::ALL.into_iter().enumerate() {
                if i > 0 && Tool::GROUP_ENDS.contains(&(i - 1)) {
                    ui.add_space(2.0);
                    ui.separator();
                }
                let key = if t.key_label().is_empty() { format!("{:?}", t.key()) } else { t.key_label().to_string() };
                if icons::button(ui, t.icon(), 34.0, self.tool == t, true, &format!("{} ({key})", t.label())).clicked() {
                    self.set_tool(t);
                }
            }
            ui.add_space(12.0);
            // Muestras de relleno y trazo
            let (rect, _) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::hover());
            let pt = ui.painter();
            let back = Rect::from_min_size(rect.min + vec2(14.0, 14.0), vec2(24.0, 24.0));
            let front = Rect::from_min_size(rect.min + vec2(2.0, 2.0), vec2(24.0, 24.0));
            match self.style.stroke {
                Some(c) => {
                    pt.rect_filled(back, 4.0, c32(c));
                    pt.rect_filled(back.shrink(6.0), 2.0, theme::PANEL);
                }
                None => {
                    pt.rect_stroke(back, 4.0, Stroke::new(1.0_f32, theme::BORDER));
                    pt.line_segment([back.left_bottom(), back.right_top()], Stroke::new(1.5_f32, Color32::from_rgb(239, 68, 68)));
                }
            }
            match self.style.fill {
                Some(c) => {
                    pt.rect_filled(front, 4.0, c32(c));
                }
                None => {
                    pt.rect_filled(front, 4.0, theme::PANEL);
                    pt.line_segment([front.left_bottom(), front.right_top()], Stroke::new(1.5_f32, Color32::from_rgb(239, 68, 68)));
                }
            }
            pt.rect_stroke(front, 4.0, Stroke::new(1.0_f32, Color32::WHITE));
        });
    }

    fn side_panel(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            section(ui, "Apariencia");
            let mut fill = self.style.fill;
            let mut stroke = self.style.stroke;
            let mut width = self.style.width;
            let mut opacity = self.style.opacity;
            // Si hay un objeto seleccionado se muestran sus valores.
            if let Some(s) = self.sel.first().and_then(|id| self.doc.get(*id)) {
                fill = s.style.fill;
                stroke = s.style.stroke;
                width = s.style.width;
                opacity = s.style.opacity;
            }
            egui::Grid::new("apariencia").num_columns(3).spacing(vec2(8.0, 8.0)).show(ui, |ui| {
                ui.label("Relleno");
                let mut on = fill.is_some();
                let mut col = c32(fill.unwrap_or(self.style.fill.unwrap_or(Color::CORAL)));
                let r1 = ui.checkbox(&mut on, "");
                let r2 = egui::color_picker::color_edit_button_srgba(ui, &mut col, egui::color_picker::Alpha::OnlyBlend);
                if r1.changed() || r2.changed() {
                    let v = on.then(|| from32(col));
                    self.apply_style(|s| s.fill = v);
                }
                ui.end_row();
                ui.label("Trazo");
                let mut on = stroke.is_some();
                let mut col = c32(stroke.unwrap_or(self.style.stroke.unwrap_or(Color::BLACK)));
                let r1 = ui.checkbox(&mut on, "");
                let r2 = egui::color_picker::color_edit_button_srgba(ui, &mut col, egui::color_picker::Alpha::OnlyBlend);
                if r1.changed() || r2.changed() {
                    let v = on.then(|| from32(col));
                    self.apply_style(|s| s.stroke = v);
                }
                ui.end_row();
                ui.label("Grosor");
                if ui.add(egui::DragValue::new(&mut width).range(0.0..=500.0).speed(0.2).suffix(" px")).changed() {
                    self.apply_style(|s| s.width = width);
                }
                ui.label("");
                ui.end_row();
                ui.label("Opacidad");
                let mut pct = opacity * 100.0;
                if ui.add(egui::DragValue::new(&mut pct).range(0.0..=100.0).suffix(" %")).changed() {
                    self.apply_style(|s| s.opacity = pct / 100.0);
                }
                ui.label("");
                ui.end_row();
            });
            // Radio de esquinas de los rectángulos seleccionados
            let rect_r = self.sel.iter().filter_map(|id| self.doc.get(*id)).find_map(|s| if let Kind::Rect { r, .. } = s.kind { Some(r) } else { None });
            if let Some(mut r) = rect_r {
                ui.horizontal(|ui| {
                    ui.label("Esquinas");
                    if ui.add(egui::DragValue::new(&mut r).range(0.0..=1000.0).suffix(" px")).changed() {
                        if !self.panel_edit {
                            self.checkpoint();
                            self.panel_edit = true;
                        }
                        for id in self.sel.clone() {
                            if let Some(Kind::Rect { r: rr, .. }) = self.doc.get_mut(id).map(|s| &mut s.kind) {
                                *rr = r;
                            }
                        }
                        self.changed();
                    }
                });
            }

            section(ui, "Alinear");
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let has = !self.sel.is_empty();
                for (icon, tip) in [
                    (Icon::AlignLeft, "Alinear a la izquierda"),
                    (Icon::AlignCenterH, "Centrar en horizontal"),
                    (Icon::AlignRight, "Alinear a la derecha"),
                    (Icon::AlignTop, "Alinear arriba"),
                    (Icon::AlignCenterV, "Centrar en vertical"),
                    (Icon::AlignBottom, "Alinear abajo"),
                ] {
                    if icons::button(ui, icon, 30.0, false, has, tip).clicked() {
                        self.align(icon);
                    }
                }
            });
            ui.label(RichText::new("Con un objeto, se alinea con la mesa de trabajo.").small().color(theme::MUTED));

            section(ui, "Capas");
            self.layers(ui);
        });
    }

    fn layers(&mut self, ui: &mut egui::Ui) {
        if self.renaming.is_some_and(|id| self.doc.get(id).is_none()) {
            self.renaming = None;
        }
        let mut click: Option<(u64, bool)> = None;
        let mut toggle: Option<(u64, bool)> = None;
        egui::Frame::none().fill(theme::BG).rounding(8.0).inner_margin(4.0).show(ui, |ui| {
            ui.set_width(ui.available_width());
            if self.doc.shapes.is_empty() {
                ui.label(RichText::new("Aún no hay objetos. Dibuja algo con las herramientas.").color(theme::MUTED));
            }
            egui::ScrollArea::vertical().id_salt("capas").max_height(320.0).show(ui, |ui| {
                for i in (0..self.doc.shapes.len()).rev() {
                    let s = &self.doc.shapes[i];
                    let id = s.id;
                    let selected = self.sel.contains(&id);
                    let (row, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
                    let pt = ui.painter();
                    if selected {
                        pt.rect_filled(row, 6.0, theme::HIGHLIGHT);
                    } else if resp.hovered() {
                        pt.rect_filled(row, 6.0, theme::PANEL_LIGHT);
                    }
                    let eye = Rect::from_center_size(pos2(row.left() + 14.0, row.center().y), vec2(18.0, 18.0));
                    let lock = Rect::from_center_size(pos2(row.right() - 14.0, row.center().y), vec2(14.0, 14.0));
                    icons::paint(pt, eye, if s.visible { Icon::Eye } else { Icon::EyeOff }, if s.visible { theme::TEXT } else { theme::MUTED });
                    icons::paint(pt, lock, Icon::Lock, if s.locked { theme::ACCENT_HOVER } else { theme::BORDER });
                    let sw = Rect::from_center_size(pos2(row.left() + 36.0, row.center().y), vec2(14.0, 14.0));
                    pt.rect_filled(sw, 3.0, s.style.fill.map(c32).unwrap_or(theme::PANEL_LIGHT));
                    pt.rect_stroke(sw, 3.0, Stroke::new(1.5_f32, s.style.stroke.map(c32).unwrap_or(theme::BORDER)));
                    if self.renaming == Some(id) {
                        let r = Rect::from_min_max(pos2(row.left() + 50.0, row.top() + 4.0), pos2(row.right() - 30.0, row.bottom() - 4.0));
                        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r));
                        let mut name = s.name.clone();
                        let te = child.add(egui::TextEdit::singleline(&mut name).desired_width(r.width()));
                        if !te.has_focus() && !te.lost_focus() {
                            te.request_focus();
                        }
                        if name != self.doc.shapes[i].name {
                            self.doc.shapes[i].name = name;
                            self.modified = true;
                        }
                        if te.lost_focus() {
                            self.renaming = None;
                        }
                    } else {
                        pt.text(pos2(row.left() + 50.0, row.center().y), egui::Align2::LEFT_CENTER, &s.name, egui::FontId::proportional(14.0), if s.visible { theme::TEXT } else { theme::MUTED });
                    }
                    if resp.clicked() {
                        let at = resp.interact_pointer_pos().unwrap_or_default();
                        if eye.expand(4.0).contains(at) {
                            toggle = Some((id, true));
                        } else if lock.expand(4.0).contains(at) {
                            toggle = Some((id, false));
                        } else {
                            click = Some((id, ui.input(|i| i.modifiers.shift)));
                        }
                    }
                    if resp.double_clicked() {
                        self.renaming = Some(id);
                    }
                }
            });
        });
        if let Some((id, vis)) = toggle {
            self.checkpoint();
            if let Some(s) = self.doc.get_mut(id) {
                if vis {
                    s.visible = !s.visible;
                } else {
                    s.locked = !s.locked;
                }
                if !s.visible || s.locked {
                    self.sel.retain(|x| *x != id);
                }
            }
            self.changed();
        }
        if let Some((id, add)) = click {
            let usable = self.doc.get(id).is_some_and(|s| s.visible && !s.locked);
            if usable {
                if add {
                    if let Some(i) = self.sel.iter().position(|x| *x == id) {
                        self.sel.remove(i);
                    } else {
                        self.sel.push(id);
                    }
                } else {
                    self.sel = vec![id];
                }
            }
        }
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            let has = !self.sel.is_empty();
            for (icon, tip, act) in [
                (Icon::Front, "Traer al frente", 0),
                (Icon::Up, "Traer adelante", 1),
                (Icon::Down, "Enviar atrás", 2),
                (Icon::Back, "Enviar al fondo", 3),
                (Icon::Duplicate, "Duplicar", 4),
                (Icon::Trash, "Eliminar", 5),
            ] {
                if icons::button(ui, icon, 28.0, false, has, tip).clicked() {
                    match act {
                        0 => self.restack(true, true),
                        1 => self.restack(true, false),
                        2 => self.restack(false, false),
                        3 => self.restack(false, true),
                        4 => self.duplicate(),
                        _ => self.delete_selection(),
                    }
                }
            }
        });
    }

    fn status_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let mut pct = self.zoom * 100.0;
            if ui.add(egui::DragValue::new(&mut pct).range(5.0..=6400.0).suffix(" %").max_decimals(1)).changed() {
                self.zoom = pct / 100.0;
            }
            let mut s = format!("{:.0} × {:.0} px", self.doc.width, self.doc.height);
            if let Some(h) = self.hover {
                s += &format!("  ·  x {:.0}, y {:.0}", h.x, h.y);
            }
            s += &format!("  ·  {} objeto(s)", self.doc.shapes.len());
            ui.label(RichText::new(s).monospace().color(theme::MUTED));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.label(RichText::new(&self.status).color(theme::MUTED)));
        });
    }

    fn doc_tab(&mut self, ui: &mut egui::Ui) {
        let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
        let pt = ui.painter();
        pt.rect_filled(bar, 0.0, theme::PANEL);
        let text = format!("{}{} @ {:.0} %", self.doc_name(), if self.modified { " •" } else { "" }, self.zoom * 100.0);
        let galley = pt.layout_no_wrap(text, egui::FontId::proportional(13.0), theme::TEXT);
        let tab = Rect::from_min_size(bar.min + vec2(4.0, 4.0), vec2(galley.size().x + 24.0, 26.0));
        pt.rect_filled(tab, egui::Rounding { nw: 8.0, ne: 8.0, sw: 0.0, se: 0.0 }, theme::BG);
        pt.line_segment([tab.left_bottom(), tab.right_bottom()], Stroke::new(2.0_f32, theme::ACCENT));
        pt.galley(pos2(tab.left() + 12.0, tab.center().y - galley.size().y / 2.0), galley, theme::TEXT);
    }

    // ---------- lienzo ----------

    fn canvas(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let (resp, painter) = ui.allocate_painter(ui.available_size(), Sense::click_and_drag());
        let area = resp.rect;
        painter.rect_filled(area, 0.0, theme::BG);
        let (dw, dh) = (self.doc.width, self.doc.height);
        if self.fit_next {
            self.zoom = ((area.width() - 60.0) / dw).min((area.height() - 60.0) / dh).clamp(0.05, 4.0);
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
        let zoom = self.zoom;
        let origin = area.center() + self.pan - vec2(dw, dh) * zoom / 2.0;
        let to_doc = move |q: Pos2| p((q.x - origin.x) / zoom, (q.y - origin.y) / zoom);
        let to_scr = move |q: P| origin + vec2(q.x, q.y) * zoom;
        let board = Rect::from_min_size(origin, vec2(dw, dh) * zoom);
        let painter = painter.with_clip_rect(area);

        // Mesa de trabajo: sombra, damero si es transparente, y el dibujo.
        painter.rect_filled(board.translate(vec2(0.0, 6.0)).expand(4.0), 6.0, Color32::from_black_alpha(80));
        if self.doc.background.is_none() {
            let cell = 10.0;
            let vis = board.intersect(area);
            let (mut y, mut row) = (board.top(), 0);
            while y < board.bottom() {
                let mut x = board.left() + if row % 2 == 0 { 0.0 } else { cell };
                while x < board.right() {
                    let r = Rect::from_min_size(pos2(x, y), vec2(cell, cell)).intersect(board);
                    if r.intersects(vis) {
                        painter.rect_filled(r, 0.0, Color32::from_gray(60));
                    }
                    x += cell * 2.0;
                }
                y += cell;
                row += 1;
            }
            painter.rect_filled(board, 0.0, Color32::from_gray(48).gamma_multiply(0.0));
        }
        self.update_texture(&ctx, area, board);
        if let Some(t) = &self.tex {
            painter.image(t.id(), self.tex_rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        }
        painter.rect_stroke(board, 0.0, Stroke::new(1.0_f32, theme::BORDER));

        self.hover = hover.map(to_doc);
        let tol = 5.0 / zoom;

        // Resalta lo que hay bajo el cursor
        if interactive && matches!(self.tool, Tool::Select | Tool::Direct | Tool::Picker) && matches!(self.drag, Drag::None)
            && let Some(id) = self.hover.and_then(|q| self.doc.pick(q, tol))
                && let Some(s) = self.doc.get(id) {
                    outline_shape(&painter, s, &self.fonts, &to_scr, Stroke::new(1.5_f32, theme::ACCENT_HOVER));
                }
        // Selección: contornos, caja y tiradores
        for id in &self.sel {
            if let Some(s) = self.doc.get(*id) {
                outline_shape(&painter, s, &self.fonts, &to_scr, Stroke::new(1.0_f32, theme::ACCENT));
            }
        }
        let sel_b = self.doc.bounds_of(&self.sel);
        let handles = if self.tool == Tool::Select && sel_b.is_valid() { handle_points(sel_b) } else { Vec::new() };
        if !handles.is_empty() {
            let r = Rect::from_min_max(to_scr(sel_b.min), to_scr(sel_b.max));
            painter.rect_stroke(r, 0.0, Stroke::new(1.0_f32, theme::ACCENT));
            for h in &handles {
                let c = to_scr(*h);
                painter.rect_filled(Rect::from_center_size(c, vec2(9.0, 9.0)), 2.0, Color32::WHITE);
                painter.rect_stroke(Rect::from_center_size(c, vec2(9.0, 9.0)), 2.0, Stroke::new(1.2_f32, theme::ACCENT));
            }
        }
        // Nodos de trazados (selección directa y pluma)
        let node_ids: Vec<u64> = if self.tool == Tool::Direct { self.sel.clone() } else { self.pen.into_iter().collect() };
        for id in &node_ids {
            if let Some(s) = self.doc.get(*id) {
                draw_nodes(&painter, &s.kind, &to_scr, self.node.filter(|(n, _)| n == id).map(|(_, i)| i));
            }
        }
        // Línea elástica de la pluma
        if self.tool == Tool::Pen
            && let (Some(id), Some(h)) = (self.pen, hover)
                && let Some(Kind::Path { nodes, .. }) = self.doc.get(id).map(|s| &s.kind)
                    && let Some(last) = nodes.last() {
                        painter.line_segment([to_scr(last.p), h], Stroke::new(1.0_f32, theme::ACCENT_HOVER));
                    }

        if !interactive {
            return;
        }
        let (space, middle, primary_down, mods) = ctx.input(|i| (i.key_down(Key::Space), i.pointer.middle_down(), i.pointer.primary_down(), i.modifiers));
        let space = space && !ctx.wants_keyboard_input();
        if self.tool == Tool::Hand || space || middle {
            if resp.hovered() {
                ctx.set_cursor_icon(if resp.dragged() { CursorIcon::Grabbing } else { CursorIcon::Grab });
            }
            if resp.dragged() {
                self.pan += resp.drag_delta();
            }
            return;
        }
        if resp.hovered() {
            ctx.set_cursor_icon(match self.tool {
                Tool::Select | Tool::Direct => CursorIcon::Default,
                Tool::Text => CursorIcon::Text,
                Tool::Zoom => {
                    if mods.alt {
                        CursorIcon::ZoomOut
                    } else {
                        CursorIcon::ZoomIn
                    }
                }
                _ => CursorIcon::Crosshair,
            });
        }
        let pointer = resp.interact_pointer_pos().or(hover);
        let pressed = resp.is_pointer_button_down_on() && primary_down;
        let started = resp.drag_started_by(PointerButton::Primary);
        let clicked = resp.clicked_by(PointerButton::Primary);
        let stopped = resp.drag_stopped() || (!primary_down && !matches!(self.drag, Drag::None));
        let Some(ptr) = pointer else { return };
        let q = to_doc(ptr);

        match self.tool {
            Tool::Zoom => {
                if clicked {
                    self.zoom_at(area, ptr, if mods.alt { 1.0 / 1.5 } else { 1.5 });
                }
            }
            Tool::Hand => {}
            Tool::Picker => {
                if clicked
                    && let Some(st) = self.doc.pick(q, tol).and_then(|id| self.doc.get(id)).map(|s| s.style) {
                        self.style = st;
                        if !self.sel.is_empty() {
                            self.checkpoint();
                            for id in self.sel.clone() {
                                if let Some(s) = self.doc.get_mut(id) {
                                    s.style = st;
                                }
                            }
                            self.changed();
                        }
                        self.status = "Estilo copiado".into();
                    }
            }
            Tool::Text => {
                if clicked {
                    let existing = self.doc.pick(q, tol).filter(|id| matches!(self.doc.get(*id).map(|s| &s.kind), Some(Kind::Text { .. })));
                    self.open_text_dialog(q, existing);
                }
            }
            Tool::Rect | Tool::Ellipse | Tool::Line => {
                if started {
                    self.checkpoint();
                    let kind = match self.tool {
                        Tool::Rect => Kind::Rect { x: q.x, y: q.y, w: 0.0, h: 0.0, r: self.corner },
                        Tool::Ellipse => Kind::Ellipse { cx: q.x, cy: q.y, rx: 0.0, ry: 0.0 },
                        _ => Kind::Line { a: q, b: q },
                    };
                    let style = if self.tool == Tool::Line && self.style.stroke.is_none() { Style { stroke: Some(Color::BLACK), ..self.style } } else { self.style };
                    let id = self.doc.add(kind, style);
                    self.drag = Drag::Create { start: q, id };
                    self.sel = vec![id];
                    self.changed();
                }
                if let Drag::Create { start, id } = self.drag {
                    let mut end = q;
                    if mods.shift {
                        let (dx, dy) = (end.x - start.x, end.y - start.y);
                        if self.tool == Tool::Line {
                            let ang = dy.atan2(dx);
                            let snap = (ang / std::f32::consts::FRAC_PI_4).round() * std::f32::consts::FRAC_PI_4;
                            let len = (dx * dx + dy * dy).sqrt();
                            end = p(start.x + len * snap.cos(), start.y + len * snap.sin());
                        } else {
                            let m = dx.abs().max(dy.abs());
                            end = p(start.x + m * dx.signum(), start.y + m * dy.signum());
                        }
                    }
                    let b = Bounds::from_points(start, end);
                    if let Some(s) = self.doc.get_mut(id) {
                        s.kind = match s.kind {
                            Kind::Rect { r, .. } => Kind::Rect { x: b.min.x, y: b.min.y, w: b.width(), h: b.height(), r },
                            Kind::Ellipse { .. } => Kind::Ellipse { cx: b.center().x, cy: b.center().y, rx: b.width() / 2.0, ry: b.height() / 2.0 },
                            _ => Kind::Line { a: start, b: end },
                        };
                    }
                    self.changed();
                    if stopped {
                        self.drag = Drag::None;
                        let tiny = self.doc.get(id).is_some_and(|s| {
                            let bb = s.kind.bounds();
                            bb.width() * zoom < 2.0 && bb.height() * zoom < 2.0
                        });
                        if tiny {
                            // Un clic sin arrastrar no crea nada.
                            self.history.undo(&mut self.doc);
                            self.history.clear_redo();
                            self.sel.clear();
                            self.changed();
                        } else {
                            self.status = format!("{} creado", self.tool.label());
                        }
                    }
                }
            }
            Tool::Pencil => {
                if started {
                    self.drag = Drag::Pencil { pts: vec![q] };
                }
                if let Drag::Pencil { pts } = &mut self.drag {
                    if pts.last().is_none_or(|l| l.dist(q) * zoom > 1.5) {
                        pts.push(q);
                    }
                    let scr: Vec<Pos2> = pts.iter().map(|x| to_scr(*x)).collect();
                    let col = self.style.stroke.map(c32).unwrap_or(Color32::BLACK);
                    painter.add(egui::Shape::line(scr, Stroke::new((self.style.width * zoom).max(1.0), col)));
                    if stopped {
                        let pts = std::mem::take(pts);
                        self.drag = Drag::None;
                        if pts.len() >= 2 {
                            self.checkpoint();
                            let style = Style { fill: None, stroke: Some(self.style.stroke.unwrap_or(Color::BLACK)), ..self.style };
                            let id = self.doc.add(Kind::Path { nodes: smooth_path(&pts), closed: false }, style);
                            self.sel = vec![id];
                            self.changed();
                        }
                    }
                }
            }
            Tool::Pen => {
                if started || (clicked && matches!(self.drag, Drag::None)) {
                    self.pen_click(q, tol);
                    if started
                        && let Some(id) = self.pen {
                            self.drag = Drag::PenHandle { id };
                        }
                }
                if let Drag::PenHandle { id } = self.drag {
                    if let Some(Kind::Path { nodes, .. }) = self.doc.get_mut(id).map(|s| &mut s.kind)
                        && let Some(last) = nodes.last_mut()
                            && last.p.dist(q) * zoom > 2.0 {
                                last.cout = q;
                                last.cin = p(2.0 * last.p.x - q.x, 2.0 * last.p.y - q.y);
                            }
                    self.changed();
                    if stopped {
                        self.drag = Drag::None;
                    }
                }
            }
            Tool::Select => self.select_tool(q, tol, mods, started, clicked, pressed, stopped, &handles, &painter, &to_scr),
            Tool::Direct => self.direct_tool(q, tol, mods, started, clicked, stopped),
        }
        if !primary_down && !matches!(self.drag, Drag::None) {
            self.drag = Drag::None;
        }
        if !primary_down {
            self.panel_edit = false;
        }
    }

    fn pen_click(&mut self, q: P, tol: f32) {
        match self.pen {
            Some(id) => {
                let first = match self.doc.get(id).map(|s| &s.kind) {
                    Some(Kind::Path { nodes, .. }) => nodes.first().map(|n| (n.p, nodes.len())),
                    _ => None,
                };
                let last = match self.doc.get(id).map(|s| &s.kind) {
                    Some(Kind::Path { nodes, .. }) => nodes.last().map(|n| n.p),
                    _ => None,
                };
                // Clic otra vez sobre el último punto (o doble clic): termina el trazado.
                if last.is_some_and(|l| l.dist(q) <= tol) {
                    self.finish_pen();
                    return;
                }
                if let Some((fp, n)) = first
                    && n >= 2 && fp.dist(q) <= tol * 1.6 {
                        if let Some(Kind::Path { closed, .. }) = self.doc.get_mut(id).map(|s| &mut s.kind) {
                            *closed = true;
                        }
                        self.pen = None;
                        self.changed();
                        self.status = "Trazado cerrado".into();
                        return;
                    }
                self.checkpoint();
                if let Some(Kind::Path { nodes, .. }) = self.doc.get_mut(id).map(|s| &mut s.kind) {
                    nodes.push(Node::corner(q));
                }
                self.changed();
            }
            None => {
                self.checkpoint();
                let id = self.doc.add(Kind::Path { nodes: vec![Node::corner(q)], closed: false }, self.style);
                self.pen = Some(id);
                self.sel = vec![id];
                self.changed();
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn select_tool(&mut self, q: P, tol: f32, mods: Modifiers, started: bool, clicked: bool, _pressed: bool, stopped: bool, handles: &[P], painter: &egui::Painter, to_scr: &impl Fn(P) -> Pos2) {
        if clicked && matches!(self.drag, Drag::None) {
            match self.doc.pick(q, tol) {
                Some(id) if mods.shift => {
                    if let Some(i) = self.sel.iter().position(|x| *x == id) {
                        self.sel.remove(i);
                    } else {
                        self.sel.push(id);
                    }
                }
                Some(id) => self.sel = vec![id],
                None if !mods.shift => self.sel.clear(),
                None => {}
            }
        }
        if started {
            let grab = handles.iter().position(|h| h.dist(q) <= tol * 1.4);
            if let (Some(h), false) = (grab, self.sel.is_empty()) {
                let orig = self.doc.shapes.iter().filter(|s| self.sel.contains(&s.id)).cloned().collect();
                self.drag = Drag::Resize { handle: h, from: self.doc.bounds_of(&self.sel), orig, before: self.doc.clone() };
            } else if let Some(id) = self.doc.pick(q, tol) {
                if !self.sel.contains(&id) {
                    if mods.shift {
                        self.sel.push(id);
                    } else {
                        self.sel = vec![id];
                    }
                }
                let orig = self.doc.shapes.iter().filter(|s| self.sel.contains(&s.id)).cloned().collect();
                self.drag = Drag::Move { start: q, orig, before: self.doc.clone(), moved: false };
            } else {
                self.drag = Drag::Marquee { start: q, add: mods.shift };
            }
        }
        match &mut self.drag {
            Drag::Move { start, orig, moved, .. } => {
                let (mut dx, mut dy) = (q.x - start.x, q.y - start.y);
                if mods.shift {
                    if dx.abs() > dy.abs() {
                        dy = 0.0;
                    } else {
                        dx = 0.0;
                    }
                }
                if dx != 0.0 || dy != 0.0 {
                    *moved = true;
                }
                let orig = orig.clone();
                for o in orig {
                    if let Some(s) = self.doc.get_mut(o.id) {
                        s.kind = o.kind.clone();
                        s.kind.translate(dx, dy);
                    }
                }
                self.rev += 1;
            }
            Drag::Resize { handle, from, orig, .. } => {
                let (h, from, orig) = (*handle, *from, orig.clone());
                let (mut x0, mut y0, mut x1, mut y1) = (from.min.x, from.min.y, from.max.x, from.max.y);
                // 0 1 2 / 3 · 4 / 5 6 7 (de izquierda a derecha y de arriba abajo)
                if [0, 3, 5].contains(&h) {
                    x0 = q.x;
                }
                if [2, 4, 7].contains(&h) {
                    x1 = q.x;
                }
                if [0, 1, 2].contains(&h) {
                    y0 = q.y;
                }
                if [5, 6, 7].contains(&h) {
                    y1 = q.y;
                }
                if mods.shift && [0, 2, 5, 7].contains(&h) && from.width() > 0.0 && from.height() > 0.0 {
                    let s = ((x1 - x0) / from.width()).abs().max(((y1 - y0) / from.height()).abs());
                    let (w, hh) = (from.width() * s, from.height() * s);
                    if [0, 5].contains(&h) {
                        x0 = x1 - w;
                    } else {
                        x1 = x0 + w;
                    }
                    if [0, 2].contains(&h) {
                        y0 = y1 - hh;
                    } else {
                        y1 = y0 + hh;
                    }
                }
                let to = Bounds { min: p(x0, y0), max: p(x1, y1) };
                for o in orig {
                    if let Some(s) = self.doc.get_mut(o.id) {
                        s.kind = o.kind.clone();
                        let ob = o.kind.bounds();
                        let map = |q: P| {
                            let fx = if from.width().abs() > 1e-4 { (q.x - from.min.x) / from.width() } else { 0.0 };
                            let fy = if from.height().abs() > 1e-4 { (q.y - from.min.y) / from.height() } else { 0.0 };
                            p(to.min.x + fx * to.width(), to.min.y + fy * to.height())
                        };
                        s.kind.fit(ob, Bounds { min: map(ob.min), max: map(ob.max) });
                    }
                }
                self.rev += 1;
            }
            Drag::Marquee { start, .. } => {
                let r = Rect::from_two_pos(to_scr(*start), to_scr(q));
                painter.rect_filled(r, 0.0, theme::ACCENT.gamma_multiply(0.08));
                painter.rect_stroke(r, 0.0, Stroke::new(1.0_f32, theme::ACCENT));
            }
            _ => {}
        }
        if stopped {
            match std::mem::replace(&mut self.drag, Drag::None) {
                Drag::Move { before, moved, .. } => {
                    if moved {
                        self.history.push(before);
                        self.changed();
                    }
                }
                Drag::Resize { before, .. } => {
                    self.history.push(before);
                    self.changed();
                }
                Drag::Marquee { start, add } => {
                    let area = Bounds::from_points(start, q);
                    let hits: Vec<u64> = self.doc.shapes.iter().filter(|s| s.visible && !s.locked && s.kind.bounds().intersects(&area)).map(|s| s.id).collect();
                    if add {
                        for h in hits {
                            if !self.sel.contains(&h) {
                                self.sel.push(h);
                            }
                        }
                    } else {
                        self.sel = hits;
                    }
                }
                _ => {}
            }
        }
    }

    fn direct_tool(&mut self, q: P, tol: f32, mods: Modifiers, started: bool, clicked: bool, stopped: bool) {
        let find_node = |doc: &Document, sel: &[u64]| -> Option<(u64, usize, Part)> {
            for id in sel {
                let Some(s) = doc.get(*id) else { continue };
                match &s.kind {
                    Kind::Path { nodes, .. } => {
                        for (i, n) in nodes.iter().enumerate() {
                            if n.cout != n.p && n.cout.dist(q) <= tol {
                                return Some((*id, i, Part::Out));
                            }
                            if n.cin != n.p && n.cin.dist(q) <= tol {
                                return Some((*id, i, Part::In));
                            }
                            if n.p.dist(q) <= tol {
                                return Some((*id, i, Part::Point));
                            }
                        }
                    }
                    Kind::Line { a, b } => {
                        if a.dist(q) <= tol {
                            return Some((*id, 0, Part::Point));
                        }
                        if b.dist(q) <= tol {
                            return Some((*id, 1, Part::Point));
                        }
                    }
                    _ => {}
                }
            }
            None
        };
        if started || (clicked && matches!(self.drag, Drag::None)) {
            if let Some((id, idx, part)) = find_node(&self.doc, &self.sel) {
                self.node = Some((id, idx));
                if started {
                    self.drag = Drag::Node { id, idx, part, before: self.doc.clone() };
                }
            } else {
                self.node = None;
                match self.doc.pick(q, tol) {
                    Some(id) => self.sel = vec![id],
                    None => self.sel.clear(),
                }
            }
        }
        if let Drag::Node { id, idx, part, .. } = self.drag {
            if let Some(s) = self.doc.get_mut(id) {
                match &mut s.kind {
                    Kind::Path { nodes, .. } => {
                        if let Some(n) = nodes.get_mut(idx) {
                            match part {
                                Part::Point => {
                                    let (dx, dy) = (q.x - n.p.x, q.y - n.p.y);
                                    n.p = q;
                                    n.cin = n.cin.add(dx, dy);
                                    n.cout = n.cout.add(dx, dy);
                                }
                                // Por defecto el otro tirador se mueve en simetría; Alt los separa.
                                Part::Out => {
                                    n.cout = q;
                                    if !mods.alt {
                                        n.cin = p(2.0 * n.p.x - q.x, 2.0 * n.p.y - q.y);
                                    }
                                }
                                Part::In => {
                                    n.cin = q;
                                    if !mods.alt {
                                        n.cout = p(2.0 * n.p.x - q.x, 2.0 * n.p.y - q.y);
                                    }
                                }
                            }
                        }
                    }
                    Kind::Line { a, b } => {
                        if idx == 0 {
                            *a = q;
                        } else {
                            *b = q;
                        }
                    }
                    _ => {}
                }
            }
            self.rev += 1;
            if stopped
                && let Drag::Node { before, .. } = std::mem::replace(&mut self.drag, Drag::None) {
                    self.history.push(before);
                    self.changed();
                }
        }
    }

    fn zoom_at(&mut self, area: Rect, c: Pos2, factor: f32) {
        let (w, h) = (self.doc.width, self.doc.height);
        let origin = area.center() + self.pan - vec2(w, h) * self.zoom / 2.0;
        let pt = (c - origin) / self.zoom;
        let nz = (self.zoom * factor).clamp(0.05, 64.0);
        self.pan = c - pt * nz + vec2(w, h) * nz / 2.0 - area.center();
        self.zoom = nz;
    }

    /// Dibuja solo la parte visible de la mesa de trabajo, a la resolución de la pantalla.
    fn update_texture(&mut self, ctx: &egui::Context, area: Rect, board: Rect) {
        let vis = board.intersect(area);
        if vis.width() < 1.0 || vis.height() < 1.0 {
            self.tex = None;
            self.tex_key = None;
            return;
        }
        let ppp = ctx.pixels_per_point();
        let key = (self.rev, [vis.min.x as i32, vis.min.y as i32, vis.max.x as i32, vis.max.y as i32], (self.zoom * ppp * 1000.0) as u32);
        if self.tex_key == Some(key) && self.tex.is_some() {
            return;
        }
        let z = self.zoom;
        let region = Bounds { min: p((vis.min.x - board.min.x) / z, (vis.min.y - board.min.y) / z), max: p((vis.max.x - board.min.x) / z, (vis.max.y - board.min.y) / z) };
        let Some(pm) = render::render_region(&self.doc, &self.fonts, region, z * ppp) else { return };
        let img = ColorImage::from_rgba_premultiplied([pm.width() as usize, pm.height() as usize], pm.data());
        match &mut self.tex {
            Some(t) if t.size() == img.size => t.set(img, TextureOptions::LINEAR),
            _ => self.tex = Some(ctx.load_texture("dibujo", img, TextureOptions::LINEAR)),
        }
        self.tex_rect = Rect::from_min_size(vis.min, vec2(pm.width() as f32, pm.height() as f32) / ppp);
        self.tex_key = Some(key);
    }

    fn open_text_dialog(&mut self, pos: P, edit: Option<u64>) {
        let text = edit.and_then(|id| self.doc.get(id)).and_then(|s| if let Kind::Text { text, size, font, .. } = &s.kind { Some((text.clone(), *size, font.clone())) } else { None });
        let t = match text {
            Some((t, size, font)) => {
                self.text_size = size;
                self.font = font;
                t
            }
            None => String::new(),
        };
        self.dialog = Some(Dialog::Text { pos, text: t, edit });
    }

    fn commit_text(&mut self, pos: P, text: &str, edit: Option<u64>) {
        if text.trim().is_empty() {
            return;
        }
        let (w, h) = self.fonts.measure(&self.font, text, self.text_size);
        self.checkpoint();
        match edit.and_then(|id| self.doc.get_mut(id)) {
            Some(s) => {
                if let Kind::Text { pos: tp, .. } = s.kind {
                    s.kind = Kind::Text { pos: tp, text: text.into(), size: self.text_size, font: self.font.clone(), w, h };
                }
            }
            None => {
                let style = Style { fill: Some(self.style.fill.unwrap_or(Color::BLACK)), stroke: None, ..self.style };
                let id = self.doc.add(Kind::Text { pos, text: text.into(), size: self.text_size, font: self.font.clone(), w, h }, style);
                if let Some(s) = self.doc.get_mut(id) {
                    s.name = text.lines().next().unwrap_or("Texto").chars().take(24).collect();
                }
                self.sel = vec![id];
            }
        }
        self.changed();
    }

    // ---------- diálogos ----------

    fn show_dialog(&mut self, ctx: &egui::Context, d: &mut Dialog) -> bool {
        let mut keep = true;
        let title = match d {
            Dialog::NewDoc { .. } => "Mesa de trabajo",
            Dialog::Text { edit: Some(_), .. } => "Editar texto",
            Dialog::Text { .. } => "Texto",
            Dialog::ExportPng { .. } => "Exportar PNG",
            Dialog::Discard(_) => "Cambios sin guardar",
            Dialog::Shortcuts => "Atajos de teclado",
            Dialog::About => "Acerca de Illustrate",
            Dialog::Error(_) => "No se ha podido completar",
        };
        let mut after: Option<Pending> = None;
        egui::Window::new(title).collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).min_width(340.0).show(ctx, |ui| match d {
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
                    ui.add(egui::DragValue::new(w).range(1.0..=20000.0).suffix(" px"));
                    ui.label("Alto");
                    ui.add(egui::DragValue::new(h).range(1.0..=20000.0).suffix(" px"));
                });
                ui.checkbox(transparent, "Fondo transparente");
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.add(theme::primary_button("Documento nuevo")).clicked() {
                        let mut doc = Document::new(*w, *h);
                        if *transparent {
                            doc.background = None;
                        }
                        self.set_doc(doc, None);
                        keep = false;
                    }
                    if ui.add(theme::secondary_button("Cambiar tamaño")).on_hover_text("Cambia el tamaño de la mesa de trabajo actual sin borrar nada").clicked() {
                        self.checkpoint();
                        self.doc.width = *w;
                        self.doc.height = *h;
                        self.doc.background = if *transparent { None } else { Some(self.doc.background.unwrap_or(Color::WHITE)) };
                        self.changed();
                        self.fit_next = true;
                        keep = false;
                    }
                    if ui.button("Cancelar").clicked() {
                        keep = false;
                    }
                });
            }
            Dialog::Text { pos, text, edit } => {
                let te = ui.add(egui::TextEdit::multiline(text).desired_rows(3).desired_width(320.0).hint_text("Tu texto"));
                if !te.has_focus() && text.is_empty() {
                    te.request_focus();
                }
                ui.horizontal(|ui| {
                    ui.label("Fuente");
                    egui::ComboBox::from_id_salt("fuente-dialogo").width(200.0).selected_text(self.font.clone()).show_ui(ui, |ui| {
                        for f in &self.fonts.list {
                            ui.selectable_value(&mut self.font, f.name.clone(), &f.name);
                        }
                    });
                });
                ui.horizontal(|ui| {
                    ui.label("Tamaño");
                    ui.add(egui::DragValue::new(&mut self.text_size).range(4.0..=1000.0).suffix(" px"));
                });
                ui.horizontal(|ui| {
                    if ui.add_enabled(!text.trim().is_empty(), theme::primary_button(if edit.is_some() { "Guardar" } else { "Añadir" })).clicked() {
                        let (p0, t, e) = (*pos, text.clone(), *edit);
                        self.commit_text(p0, &t, e);
                        keep = false;
                    }
                    if ui.button("Cancelar").clicked() {
                        keep = false;
                    }
                });
            }
            Dialog::ExportPng { scale } => {
                ui.label("Resolución");
                ui.horizontal(|ui| {
                    for s in [1.0, 2.0, 4.0] {
                        ui.selectable_value(scale, s, format!("{s:.0}×  ({:.0} × {:.0} px)", self.doc.width * s, self.doc.height * s));
                    }
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.add(theme::primary_button("Exportar")).clicked() {
                        let s = *scale;
                        keep = false;
                        self.export(false, s, true);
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
                    }
                    if ui.add(theme::secondary_button("Descartar cambios")).clicked() {
                        keep = false;
                        self.modified = false;
                    }
                    if ui.button("Cancelar").clicked() {
                        keep = false;
                        return;
                    }
                    if !keep
                        && let Dialog::Discard(pd) = std::mem::replace(d, Dialog::Shortcuts) {
                            after = Some(pd);
                        }
                });
            }
            Dialog::Shortcuts => {
                egui::Grid::new("atajos").striped(true).show(ui, |ui| {
                    for (k, v) in [
                        ("V A", "Selección, selección directa"),
                        ("P N", "Pluma, lápiz"),
                        ("M L \\", "Rectángulo, elipse, línea"),
                        ("T I H Z", "Texto, cuentagotas, mano, zoom"),
                        ("Flechas (Mayús)", "Mover 1 px (10 px)"),
                        ("Ctrl+C / X / V / D", "Copiar, cortar, pegar, duplicar"),
                        ("Ctrl+] / [", "Adelante / atrás (con Mayús: al extremo)"),
                        ("Ctrl+Z / Ctrl+Mayús+Z", "Deshacer / rehacer"),
                        ("Ctrl+S / Ctrl+E", "Guardar / exportar SVG"),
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
                ui.label(theme::title("Xispa Illustrate", 22.0));
                ui.label(format!("Versión {}", env!("CARGO_PKG_VERSION")));
                ui.label("Editor vectorial de Xispa Creative Suite, escrito desde cero en Rust.");
                if ui.button("Cerrar").clicked() {
                    keep = false;
                }
            }
            Dialog::Error(m) => {
                ui.label(m.as_str());
                if ui.button("Aceptar").clicked() {
                    keep = false;
                }
            }
        });
        if let Some(pd) = after {
            let quit = matches!(pd, Pending::Quit);
            self.run_pending(pd);
            if quit {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
        keep
    }

    // ---------- fotograma ----------

    pub fn frame(&mut self, ctx: &egui::Context) {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.ui(ctx)));
        if let Err(e) = r {
            self.internal_errors += 1;
            let what = e.downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| e.downcast_ref::<String>().cloned()).unwrap_or_else(|| "error desconocido".into());
            self.drag = Drag::None;
            self.pen = None;
            self.selected_alive();
            self.tex_key = None;
            let mut msg = format!("Ha ocurrido un error interno ({what}). Puedes seguir trabajando.");
            if !self.headless
                && let Some(dir) = std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share/xispa-illustrate")) {
                    let f = dir.join("recuperado.xvec");
                    if std::fs::create_dir_all(&dir).is_ok() && files::save(&self.doc, &f).is_ok() {
                        msg += &format!("\n\nSe ha guardado una copia en:\n{}", f.display());
                    }
                }
            self.dialog = Some(Dialog::Error(msg));
        }
    }

    fn ui(&mut self, ctx: &egui::Context) {
        self.selected_alive();
        if ctx.input(|i| i.viewport().close_requested()) && self.modified && !self.allow_close {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            if self.dialog.is_none() {
                self.dialog = Some(Dialog::Discard(Pending::Quit));
            }
        }
        let dropped: Option<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().find_map(|f| f.path.clone()));
        if let Some(pth) = dropped.filter(|_| self.dialog.is_none()) {
            self.request(Pending::Open(Some(pth)));
        }
        self.shortcuts(ctx);
        let free = self.dialog.is_none();
        egui::TopBottomPanel::top("menu").show(ctx, |ui| ui.add_enabled_ui(free, |ui| self.menu_bar(ui)));
        egui::TopBottomPanel::top("opciones")
            .exact_height(40.0)
            .frame(egui::Frame::none().fill(theme::PANEL).inner_margin(egui::Margin::symmetric(10.0, 4.0)).stroke(Stroke::new(1.0_f32, theme::BORDER)))
            .show(ctx, |ui| ui.add_enabled_ui(free, |ui| self.options_bar(ui)));
        egui::TopBottomPanel::bottom("estado").show(ctx, |ui| self.status_bar(ui));
        egui::SidePanel::left("herramientas").exact_width(50.0).resizable(false).show(ctx, |ui| ui.add_enabled_ui(free, |ui| self.tools_panel(ui)));
        egui::SidePanel::right("paneles").default_width(290.0).min_width(260.0).show(ctx, |ui| ui.add_enabled_ui(free, |ui| self.side_panel(ui)));
        egui::CentralPanel::default().frame(egui::Frame::none().fill(theme::BG)).show(ctx, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            self.doc_tab(ui);
            self.canvas(ui);
        });
        if let Some(mut d) = self.dialog.take() {
            let keep = self.show_dialog(ctx, &mut d);
            if keep && self.dialog.is_none() {
                self.dialog = Some(d);
            }
        }
        let title = format!("{}{} — Xispa Illustrate", if self.modified { "• " } else { "" }, self.doc_name());
        if title != self.title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.title = title;
        }
    }
}

impl eframe::App for IllustrateApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.frame(ctx);
    }
}

fn section(ui: &mut egui::Ui, title: &str) {
    ui.add_space(12.0);
    ui.label(theme::caps(title, 12.5).color(theme::MUTED));
    ui.add_space(2.0);
}

/// Posiciones de los 8 tiradores de una caja.
fn handle_points(b: Bounds) -> Vec<P> {
    let (x0, y0, x1, y1) = (b.min.x, b.min.y, b.max.x, b.max.y);
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    vec![p(x0, y0), p(cx, y0), p(x1, y0), p(x0, cy), p(x1, cy), p(x0, y1), p(cx, y1), p(x1, y1)]
}

fn outline_shape(painter: &egui::Painter, s: &Shape, fonts: &Fonts, to_scr: &impl Fn(P) -> Pos2, st: Stroke) {
    if let Kind::Text { .. } = s.kind {
        let b = s.kind.bounds();
        painter.rect_stroke(Rect::from_min_max(to_scr(b.min), to_scr(b.max)), 0.0, st);
        let _ = fonts;
        return;
    }
    for poly in crate::model::flatten(&s.kind.segments()) {
        painter.add(egui::Shape::line(poly.iter().map(|q| to_scr(*q)).collect(), st));
    }
}

fn draw_nodes(painter: &egui::Painter, k: &Kind, to_scr: &impl Fn(P) -> Pos2, active: Option<usize>) {
    let sq = |c: Pos2, on: bool| {
        let r = Rect::from_center_size(c, vec2(8.0, 8.0));
        painter.rect_filled(r, 1.0, if on { theme::ACCENT } else { Color32::WHITE });
        painter.rect_stroke(r, 1.0, Stroke::new(1.2_f32, theme::ACCENT));
    };
    match k {
        Kind::Path { nodes, .. } => {
            for (i, n) in nodes.iter().enumerate() {
                let c = to_scr(n.p);
                for h in [n.cin, n.cout] {
                    if h != n.p {
                        painter.line_segment([c, to_scr(h)], Stroke::new(1.0_f32, theme::ACCENT_HOVER));
                        painter.circle_filled(to_scr(h), 3.5, theme::ACCENT_HOVER);
                    }
                }
                sq(c, active == Some(i));
            }
        }
        Kind::Line { a, b } => {
            sq(to_scr(*a), active == Some(0));
            sq(to_scr(*b), active == Some(1));
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, MouseWheelUnit, RawInput};

    fn run(ctx: &egui::Context, app: &mut IllustrateApp, events: Vec<Event>, t: f64, mods: Modifiers) {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 800.0))),
            time: Some(t),
            predicted_dt: 1.0 / 30.0,
            modifiers: mods,
            events,
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| app.frame(ctx));
    }

    fn press(pos: Pos2, down: bool) -> Event {
        Event::PointerButton { pos, button: PointerButton::Primary, pressed: down, modifiers: Modifiers::NONE }
    }

    /// Arrastra de `a` a `b` con la herramienta activa.
    fn drag(ctx: &egui::Context, app: &mut IllustrateApp, a: Pos2, b: Pos2, t: &mut f64) {
        let mut step = |app: &mut IllustrateApp, ev: Vec<Event>| {
            *t += 0.04;
            run(ctx, app, ev, *t, Modifiers::NONE);
        };
        step(app, vec![Event::PointerMoved(a)]);
        step(app, vec![press(a, true)]);
        for k in 1..=10 {
            step(app, vec![Event::PointerMoved(a + (b - a) * (k as f32 / 10.0))]);
        }
        step(app, vec![press(b, false)]);
        step(app, vec![]);
    }

    fn click(ctx: &egui::Context, app: &mut IllustrateApp, a: Pos2, t: &mut f64) {
        for ev in [vec![Event::PointerMoved(a)], vec![press(a, true)], vec![press(a, false)], vec![]] {
            *t += 0.04;
            run(ctx, app, ev, *t, Modifiers::NONE);
        }
    }

    #[test]
    fn every_tool_does_its_job() {
        let ctx = egui::Context::default();
        let mut app = IllustrateApp::headless(&ctx, Document::new(800.0, 600.0));
        let mut t = 0.0;
        for _ in 0..3 {
            t += 0.1;
            run(&ctx, &mut app, vec![], t, Modifiers::NONE);
        }
        let (a, b) = (pos2(400.0, 300.0), pos2(520.0, 400.0));
        for (tool, kind) in [(Tool::Rect, "Rectángulo"), (Tool::Ellipse, "Elipse"), (Tool::Line, "Línea")] {
            app.set_tool(tool);
            let n = app.doc.shapes.len();
            drag(&ctx, &mut app, a, b, &mut t);
            assert_eq!(app.doc.shapes.len(), n + 1, "{tool:?}");
            assert_eq!(app.doc.shapes.last().unwrap().kind.type_name(), kind);
            assert_eq!(app.sel.len(), 1);
        }
        // Un clic sin arrastrar no crea nada.
        app.set_tool(Tool::Rect);
        let n = app.doc.shapes.len();
        click(&ctx, &mut app, pos2(600.0, 500.0), &mut t);
        assert_eq!(app.doc.shapes.len(), n);

        // Lápiz
        app.set_tool(Tool::Pencil);
        drag(&ctx, &mut app, pos2(300.0, 250.0), pos2(420.0, 330.0), &mut t);
        assert!(matches!(app.doc.shapes.last().unwrap().kind, Kind::Path { closed: false, .. }));

        // Pluma: tres clics y cierre en el primero
        app.set_tool(Tool::Pen);
        let n = app.doc.shapes.len();
        for q in [pos2(300.0, 450.0), pos2(380.0, 470.0), pos2(340.0, 520.0), pos2(300.0, 450.0)] {
            click(&ctx, &mut app, q, &mut t);
        }
        assert_eq!(app.doc.shapes.len(), n + 1);
        match &app.doc.shapes.last().unwrap().kind {
            Kind::Path { nodes, closed } => assert!(*closed && nodes.len() == 3, "{} nodos, cerrado {closed}", nodes.len()),
            k => panic!("{k:?}"),
        }
        assert!(app.pen.is_none());

        // Selección: clic, mover y deshacer
        app.set_tool(Tool::Select);
        let rect_id = app.doc.shapes[0].id;
        let before = app.doc.get(rect_id).unwrap().kind.bounds();
        click(&ctx, &mut app, pos2(470.0, 310.0), &mut t);
        assert!(app.sel.contains(&rect_id) || !app.sel.is_empty());
        let sel_id = app.sel[0];
        let sb = app.doc.get(sel_id).unwrap().kind.bounds();
        drag(&ctx, &mut app, pos2(470.0, 310.0), pos2(500.0, 340.0), &mut t);
        let moved = app.doc.get(sel_id).unwrap().kind.bounds();
        assert!(moved.min.x > sb.min.x, "se ha movido");
        app.undo();
        assert_eq!(app.doc.get(sel_id).unwrap().kind.bounds(), sb, "deshacer devuelve el sitio");
        let _ = before;

        // Selección por marco
        app.sel.clear();
        drag(&ctx, &mut app, pos2(120.0, 120.0), pos2(1000.0, 760.0), &mut t);
        assert_eq!(app.sel.len(), app.doc.shapes.len(), "el marco selecciona todo");

        // Texto
        app.set_tool(Tool::Text);
        click(&ctx, &mut app, pos2(250.0, 200.0), &mut t);
        assert!(matches!(app.dialog, Some(Dialog::Text { .. })));
        let pos = match &app.dialog {
            Some(Dialog::Text { pos, .. }) => *pos,
            _ => unreachable!(),
        };
        app.dialog = None;
        app.commit_text(pos, "Hola", None);
        assert!(matches!(app.doc.shapes.last().unwrap().kind, Kind::Text { .. }));

        // Copiar, pegar, duplicar, ordenar, alinear y borrar
        let n = app.doc.shapes.len();
        app.sel = vec![app.doc.shapes[0].id];
        app.copy();
        app.paste();
        app.duplicate();
        assert_eq!(app.doc.shapes.len(), n + 2);
        app.restack(false, true);
        assert_eq!(app.doc.shapes[0].id, app.sel[0]);
        app.align(Icon::AlignLeft);
        assert!(app.doc.get(app.sel[0]).unwrap().kind.bounds().min.x.abs() < 0.01);
        app.delete_selection();
        assert_eq!(app.doc.shapes.len(), n + 1);
        assert_eq!(app.internal_errors, 0);
    }

    /// Uso al azar de toda la interfaz: nunca debe haber errores internos.
    #[test]
    fn random_use_has_no_errors() {
        for seed in 1..=5u64 {
            let ctx = egui::Context::default();
            let mut app = IllustrateApp::headless(&ctx, Document::new(900.0, 600.0));
            let mut s = seed;
            let mut rnd = |n: u32| {
                s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                ((s >> 33) % n.max(1) as u64) as u32
            };
            let keys: Vec<Key> = Tool::ALL.iter().map(|t| t.key()).collect();
            let mut pos = pos2(500.0, 400.0);
            let mut down = false;
            for f in 0..2500 {
                let mut ev = Vec::new();
                let mut mods = Modifiers::NONE;
                match rnd(22) {
                    0..=8 => {
                        pos = if rnd(5) == 0 { pos2(rnd(1280) as f32, 24.0 + rnd(770) as f32) } else { pos2(80.0 + rnd(900) as f32, 110.0 + rnd(650) as f32) };
                        ev.push(Event::PointerMoved(pos));
                    }
                    9..=11 => {
                        down = !down;
                        ev.push(press(pos, down));
                    }
                    12 => ev.push(Event::Key { key: keys[rnd(keys.len() as u32) as usize], physical_key: None, pressed: true, repeat: false, modifiers: mods }),
                    13 => {
                        let k = [Key::Delete, Key::Enter, Key::Escape, Key::ArrowLeft, Key::ArrowDown][rnd(5) as usize];
                        ev.push(Event::Key { key: k, physical_key: None, pressed: true, repeat: false, modifiers: mods });
                    }
                    14 => {
                        mods = if rnd(3) == 0 { Modifiers::COMMAND | Modifiers::SHIFT } else { Modifiers::COMMAND };
                        let k = [Key::Z, Key::Y, Key::C, Key::V, Key::X, Key::D, Key::A, Key::CloseBracket, Key::OpenBracket, Key::Num0][rnd(10) as usize];
                        ev.push(Event::Key { key: k, physical_key: None, pressed: true, repeat: false, modifiers: mods });
                    }
                    15 => ev.push(Event::MouseWheel { unit: MouseWheelUnit::Point, delta: vec2(0.0, rnd(200) as f32 - 100.0), modifiers: mods }),
                    16 => {
                        for d in [true, false, true, false] {
                            ev.push(press(pos, d));
                        }
                        down = false;
                    }
                    17 => mods = Modifiers::SHIFT,
                    _ => {}
                }
                run(&ctx, &mut app, ev, f as f64 / 30.0, mods);
                assert_eq!(app.internal_errors, 0, "error interno (semilla {seed}, fotograma {f})");
                if app.dialog.is_some() && rnd(30) == 0 {
                    app.dialog = None;
                }
            }
            assert!(app.rev > 20, "la prueba apenas ha dibujado (semilla {seed})");
        }
    }
}
