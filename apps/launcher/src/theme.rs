//! Tema visual de Xispa: fondo negro, paneles gris oscuro y controles azules redondeados.

use eframe::egui::{self, Color32, Rounding, Stroke};

pub const BG: Color32 = Color32::from_rgb(8, 8, 10);
pub const PANEL: Color32 = Color32::from_rgb(28, 29, 33);
pub const PANEL_LIGHT: Color32 = Color32::from_rgb(40, 42, 48);
pub const BORDER: Color32 = Color32::from_rgb(52, 55, 63);
pub const ACCENT: Color32 = Color32::from_rgb(59, 130, 246);
pub const ACCENT_HOVER: Color32 = Color32::from_rgb(96, 155, 255);
pub const TEXT: Color32 = Color32::from_rgb(230, 233, 240);
pub const MUTED: Color32 = Color32::from_rgb(150, 156, 170);

pub fn apply(ctx: &egui::Context) {
    let mut v = egui::Visuals::dark();
    let r = Rounding::same(8.0);
    v.panel_fill = PANEL;
    v.window_fill = PANEL;
    v.window_stroke = Stroke::new(1.0_f32, BORDER);
    v.window_rounding = Rounding::same(12.0);
    v.menu_rounding = r;
    v.extreme_bg_color = BG;
    v.faint_bg_color = PANEL_LIGHT;
    v.selection.bg_fill = ACCENT;
    v.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);
    v.hyperlink_color = ACCENT_HOVER;
    v.override_text_color = Some(TEXT);

    for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.rounding = r;
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    v.widgets.noninteractive.rounding = r;
    v.widgets.inactive.weak_bg_fill = PANEL_LIGHT;
    v.widgets.inactive.bg_fill = PANEL_LIGHT;
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(52, 56, 66);
    v.widgets.hovered.bg_fill = ACCENT_HOVER;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    v.widgets.active.weak_bg_fill = ACCENT;
    v.widgets.active.bg_fill = ACCENT;
    v.widgets.open.weak_bg_fill = PANEL_LIGHT;
    ctx.set_visuals(v);

    ctx.style_mut(|s| {
        s.spacing.item_spacing = egui::vec2(8.0, 6.0);
        s.spacing.button_padding = egui::vec2(10.0, 5.0);
        s.spacing.slider_width = 150.0;
    });
}
