//! Tema visual común de Xispa Creative Suite (launcher y aplicaciones).
//!
//! Identidad de Xispa: grafito cálido, coral como color propio, esquinas
//! suaves y títulos en Bricolage Grotesque. Los botones principales son
//! píldoras coral con texto blanco.

#![allow(dead_code)]

use eframe::egui::{
    self, Color32, FontData, FontDefinitions, FontFamily, FontId, RichText, Rounding, Stroke,
};

pub const BG: Color32 = Color32::from_rgb(19, 18, 20);
pub const PANEL: Color32 = Color32::from_rgb(28, 27, 30);
pub const PANEL_LIGHT: Color32 = Color32::from_rgb(40, 38, 42);
pub const BORDER: Color32 = Color32::from_rgb(52, 50, 55);
/// Color propio de Xispa: coral.
pub const ACCENT: Color32 = Color32::from_rgb(255, 106, 61);
pub const ACCENT_HOVER: Color32 = Color32::from_rgb(255, 136, 98);
/// Texto sobre coral.
pub const ON_ACCENT: Color32 = Color32::WHITE;
/// Resaltado discreto (elementos seleccionados en listas, texto seleccionado).
pub const HIGHLIGHT: Color32 = Color32::from_rgb(78, 44, 34);
pub const TEXT: Color32 = Color32::from_rgb(240, 237, 234);
pub const MUTED: Color32 = Color32::from_rgb(158, 152, 148);
pub const OK: Color32 = Color32::from_rgb(74, 222, 128);
pub const WARN: Color32 = Color32::from_rgb(250, 204, 21);

const DISPLAY: &str = "display";
const LABEL: &str = "label";

/// Fuente de títulos (Bricolage Grotesque ExtraBold).
pub fn display(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(DISPLAY.into()))
}

/// Fuente de etiquetas y botones (Bricolage Grotesque SemiBold).
pub fn label_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(LABEL.into()))
}

/// Etiqueta destacada (botones, pestañas, estados).
pub fn caps(text: &str, size: f32) -> RichText {
    RichText::new(text).font(label_font(size + 1.5))
}

/// Título.
pub fn title(text: &str, size: f32) -> RichText {
    RichText::new(text).font(display(size))
}

/// Botón principal: píldora coral con texto blanco.
pub fn primary_button(text: &str) -> egui::Button<'static> {
    egui::Button::new(caps(text, 13.0).color(ON_ACCENT))
        .fill(ACCENT)
        .rounding(16.0)
        .min_size(egui::vec2(0.0, 32.0))
}

/// Botón secundario: píldora con contorno.
pub fn secondary_button(text: &str) -> egui::Button<'static> {
    egui::Button::new(caps(text, 13.0).color(TEXT))
        .fill(PANEL_LIGHT)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .rounding(16.0)
        .min_size(egui::vec2(0.0, 32.0))
}

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "BricolageXB".into(),
        FontData::from_static(include_bytes!("fonts/BricolageGrotesque-ExtraBold.ttf")),
    );
    fonts.font_data.insert(
        "BricolageSB".into(),
        FontData::from_static(include_bytes!("fonts/BricolageGrotesque-SemiBold.ttf")),
    );
    let fallback: Vec<String> = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let mut display = vec!["BricolageXB".to_string()];
    display.extend(fallback.iter().cloned());
    let mut label = vec!["BricolageSB".to_string()];
    label.extend(fallback);
    fonts
        .families
        .insert(FontFamily::Name(DISPLAY.into()), display);
    fonts.families.insert(FontFamily::Name(LABEL.into()), label);
    ctx.set_fonts(fonts);
}

pub fn apply(ctx: &egui::Context) {
    install_fonts(ctx);
    let mut v = egui::Visuals::dark();
    let r = Rounding::same(7.0);
    v.panel_fill = PANEL;
    v.window_fill = PANEL;
    v.window_stroke = Stroke::new(1.0_f32, BORDER);
    v.window_rounding = Rounding::same(14.0);
    v.window_shadow = egui::epaint::Shadow {
        offset: egui::vec2(0.0, 16.0),
        blur: 36.0,
        spread: 0.0,
        color: Color32::from_black_alpha(150),
    };
    v.menu_rounding = Rounding::same(10.0);
    v.extreme_bg_color = Color32::from_rgb(14, 13, 15);
    v.faint_bg_color = PANEL_LIGHT;
    v.selection.bg_fill = HIGHLIGHT;
    v.selection.stroke = Stroke::new(1.0_f32, ACCENT_HOVER);
    v.hyperlink_color = ACCENT_HOVER;
    v.override_text_color = None;
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    v.widgets.noninteractive.rounding = r;

    v.widgets.inactive.weak_bg_fill = PANEL_LIGHT;
    v.widgets.inactive.bg_fill = PANEL_LIGHT;
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(54, 51, 56);
    v.widgets.hovered.bg_fill = ACCENT_HOVER;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    v.widgets.hovered.fg_stroke = Stroke::new(1.5_f32, Color32::WHITE);
    v.widgets.active.weak_bg_fill = HIGHLIGHT;
    v.widgets.active.bg_fill = ACCENT;
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    v.widgets.active.fg_stroke = Stroke::new(1.5_f32, Color32::WHITE);
    v.widgets.open.weak_bg_fill = PANEL_LIGHT;
    for w in [
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.rounding = r;
    }
    ctx.set_visuals(v);

    ctx.style_mut(|s| {
        s.spacing.item_spacing = egui::vec2(8.0, 6.0);
        s.spacing.button_padding = egui::vec2(12.0, 5.0);
        s.spacing.slider_width = 150.0;
        s.text_styles
            .insert(egui::TextStyle::Heading, display(20.0));
    });
}
