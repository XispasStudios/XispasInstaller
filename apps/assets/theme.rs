//! Tema visual común de Xispa Creative Suite (launcher y aplicaciones).
//!
//! Estilo: fondo casi negro, líneas de rejilla finas, esquinas rectas,
//! títulos en una fuente ancha (Unbounded) y etiquetas en mayúsculas
//! espaciadas (Space Mono). Los botones principales son blancos con texto negro.

#![allow(dead_code)]

use eframe::egui::{self, Color32, FontData, FontDefinitions, FontFamily, FontId, RichText, Rounding, Stroke};

pub const BG: Color32 = Color32::from_rgb(15, 16, 19);
pub const PANEL: Color32 = Color32::from_rgb(21, 22, 27);
pub const PANEL_LIGHT: Color32 = Color32::from_rgb(32, 34, 41);
pub const BORDER: Color32 = Color32::from_rgb(44, 46, 55);
/// Botones principales y herramienta activa: blanco.
pub const ACCENT: Color32 = Color32::from_rgb(244, 244, 245);
pub const ACCENT_HOVER: Color32 = Color32::WHITE;
/// Texto sobre fondo blanco.
pub const ON_ACCENT: Color32 = Color32::from_rgb(12, 12, 14);
/// Resaltado discreto (elementos seleccionados en listas, texto seleccionado).
pub const HIGHLIGHT: Color32 = Color32::from_rgb(58, 61, 72);
pub const TEXT: Color32 = Color32::from_rgb(236, 236, 239);
pub const MUTED: Color32 = Color32::from_rgb(139, 141, 152);
pub const OK: Color32 = Color32::from_rgb(74, 222, 128);
pub const WARN: Color32 = Color32::from_rgb(250, 204, 21);

const DISPLAY: &str = "display";
const LABEL: &str = "label";

/// Fuente ancha para títulos grandes.
pub fn display(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(DISPLAY.into()))
}

/// Fuente monoespaciada para etiquetas en mayúsculas.
pub fn label_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(LABEL.into()))
}

/// Etiqueta en mayúsculas espaciadas.
pub fn caps(text: &str, size: f32) -> RichText {
    RichText::new(text.to_uppercase()).font(label_font(size)).extra_letter_spacing(size * 0.12)
}

/// Título con la fuente ancha.
pub fn title(text: &str, size: f32) -> RichText {
    RichText::new(text).font(display(size))
}

/// Botón principal: blanco con texto negro en mayúsculas.
pub fn primary_button(text: &str) -> egui::Button<'static> {
    egui::Button::new(caps(text, 12.5).color(ON_ACCENT)).fill(ACCENT).rounding(0.0).min_size(egui::vec2(0.0, 32.0))
}

/// Botón secundario: solo contorno.
pub fn secondary_button(text: &str) -> egui::Button<'static> {
    egui::Button::new(caps(text, 12.5).color(TEXT))
        .fill(Color32::TRANSPARENT)
        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(78, 81, 92)))
        .rounding(0.0)
        .min_size(egui::vec2(0.0, 32.0))
}

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert("Unbounded".into(), FontData::from_static(include_bytes!("fonts/Unbounded-ExtraBold.ttf")));
    fonts.font_data.insert("SpaceMono".into(), FontData::from_static(include_bytes!("fonts/SpaceMono-Bold.ttf")));
    let fallback: Vec<String> = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let mut display = vec!["Unbounded".to_string()];
    display.extend(fallback.iter().cloned());
    let mut label = vec!["SpaceMono".to_string()];
    label.extend(fallback);
    fonts.families.insert(FontFamily::Name(DISPLAY.into()), display);
    fonts.families.insert(FontFamily::Name(LABEL.into()), label);
    ctx.set_fonts(fonts);
}

pub fn apply(ctx: &egui::Context) {
    install_fonts(ctx);
    let mut v = egui::Visuals::dark();
    let square = Rounding::same(0.0);
    let soft = Rounding::same(2.0);
    v.panel_fill = PANEL;
    v.window_fill = PANEL;
    v.window_stroke = Stroke::new(1.0_f32, BORDER);
    v.window_rounding = soft;
    v.window_shadow = egui::epaint::Shadow { offset: egui::vec2(0.0, 18.0), blur: 40.0, spread: 0.0, color: Color32::from_black_alpha(140) };
    v.menu_rounding = soft;
    v.extreme_bg_color = Color32::from_rgb(10, 11, 13);
    v.faint_bg_color = PANEL_LIGHT;
    v.selection.bg_fill = HIGHLIGHT;
    v.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);
    v.hyperlink_color = Color32::WHITE;
    v.override_text_color = None;
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    v.widgets.noninteractive.rounding = square;

    v.widgets.inactive.weak_bg_fill = PANEL_LIGHT;
    v.widgets.inactive.bg_fill = PANEL_LIGHT;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(44, 47, 56);
    v.widgets.hovered.bg_fill = Color32::from_rgb(200, 202, 208);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(110, 113, 125));
    v.widgets.hovered.fg_stroke = Stroke::new(1.5_f32, Color32::WHITE);
    v.widgets.active.weak_bg_fill = HIGHLIGHT;
    v.widgets.active.bg_fill = ACCENT;
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    v.widgets.active.fg_stroke = Stroke::new(1.5_f32, Color32::WHITE);
    v.widgets.open.weak_bg_fill = PANEL_LIGHT;
    for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.rounding = square;
    }
    ctx.set_visuals(v);

    ctx.style_mut(|s| {
        s.spacing.item_spacing = egui::vec2(8.0, 6.0);
        s.spacing.button_padding = egui::vec2(12.0, 5.0);
        s.spacing.slider_width = 150.0;
        s.text_styles.insert(egui::TextStyle::Heading, display(20.0));
    });
}
