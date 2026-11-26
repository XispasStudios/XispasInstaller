//! Iconos propios de Photocraft, dibujados con formas vectoriales.

use eframe::egui::{self, pos2, vec2, Color32, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, Ui};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon {
    Move,
    Marquee,
    Crop,
    Brush,
    Eraser,
    Fill,
    Gradient,
    Shape,
    Picker,
    Hand,
    Zoom,
    Eye,
    EyeOff,
    Lock,
    Plus,
    Duplicate,
    Trash,
    Merge,
    Up,
    Down,
    Swap,
    Reset,
    Close,
    Sun,
    HueSat,
    Posterize,
    Threshold,
    Invert,
    Gray,
    Sepia,
    Blur,
    Sharpen,
}

/// Dibuja `icon` dentro de `r` con el color `c`.
pub fn paint(p: &Painter, r: Rect, icon: Icon, c: Color32) {
    // Coordenadas relativas (0..1) dentro del cuadrado del icono.
    let s = r.width().min(r.height());
    let o = r.center() - vec2(s, s) / 2.0;
    let at = |x: f32, y: f32| -> Pos2 { o + vec2(x * s, y * s) };
    let st = Stroke::new(s * 0.085, c);
    let thin = Stroke::new(s * 0.06, c);
    let line = |a: (f32, f32), b: (f32, f32)| p.line_segment([at(a.0, a.1), at(b.0, b.1)], st);
    let poly = |pts: &[(f32, f32)], closed: bool, fill: Color32, stroke: Stroke| {
        let pts: Vec<Pos2> = pts.iter().map(|&(x, y)| at(x, y)).collect();
        if closed {
            p.add(Shape::convex_polygon(pts, fill, stroke));
        } else {
            p.add(Shape::line(pts, stroke));
        }
    };
    let rect = |x0: f32, y0: f32, x1: f32, y1: f32| Rect::from_min_max(at(x0, y0), at(x1, y1));

    match icon {
        Icon::Move => {
            line((0.5, 0.12), (0.5, 0.88));
            line((0.12, 0.5), (0.88, 0.5));
            for (a, b, d) in [((0.5, 0.12), (0.38, 0.26), (0.62, 0.26)), ((0.5, 0.88), (0.38, 0.74), (0.62, 0.74)), ((0.12, 0.5), (0.26, 0.38), (0.26, 0.62)), ((0.88, 0.5), (0.74, 0.38), (0.74, 0.62))] {
                poly(&[a, b, d], true, c, Stroke::NONE);
            }
        }
        Icon::Marquee => {
            let pts = [at(0.18, 0.2), at(0.82, 0.2), at(0.82, 0.8), at(0.18, 0.8), at(0.18, 0.2)];
            p.extend(Shape::dashed_line(&pts, thin, s * 0.1, s * 0.07));
        }
        Icon::Crop => {
            poly(&[(0.3, 0.1), (0.3, 0.7), (0.9, 0.7)], false, c, st);
            poly(&[(0.1, 0.3), (0.7, 0.3), (0.7, 0.9)], false, c, st);
        }
        Icon::Brush => {
            line((0.82, 0.14), (0.42, 0.56));
            p.circle_filled(at(0.33, 0.66), s * 0.13, c);
            poly(&[(0.24, 0.72), (0.12, 0.9), (0.32, 0.8)], true, c, Stroke::NONE);
        }
        Icon::Eraser => {
            poly(&[(0.42, 0.2), (0.86, 0.5), (0.6, 0.86), (0.16, 0.56)], true, Color32::TRANSPARENT, st);
            poly(&[(0.16, 0.56), (0.38, 0.71), (0.6, 0.86), (0.38, 0.71)], false, c, st);
            poly(&[(0.27, 0.41), (0.71, 0.71)], false, c, thin);
        }
        Icon::Fill => {
            poly(&[(0.42, 0.14), (0.78, 0.48), (0.48, 0.82), (0.14, 0.5)], true, Color32::TRANSPARENT, st);
            poly(&[(0.14, 0.5), (0.78, 0.48), (0.48, 0.82)], true, c, Stroke::NONE);
            p.circle_filled(at(0.84, 0.74), s * 0.09, c);
        }
        Icon::Gradient => {
            let r0 = rect(0.14, 0.24, 0.86, 0.76);
            for i in 0..6 {
                let t = i as f32 / 6.0;
                let a = (40.0 + 215.0 * t) as u8;
                let seg = Rect::from_min_max(pos2(r0.left() + r0.width() * t, r0.top()), pos2(r0.left() + r0.width() * (t + 1.0 / 6.0), r0.bottom()));
                p.rect_filled(seg, 0.0, c.gamma_multiply(a as f32 / 255.0));
            }
            p.rect_stroke(r0, s * 0.06, thin);
        }
        Icon::Shape => {
            p.rect_stroke(rect(0.12, 0.14, 0.6, 0.6), 0.0, st);
            p.circle_filled(at(0.64, 0.64), s * 0.24, c);
        }
        Icon::Picker => {
            line((0.2, 0.8), (0.62, 0.38));
            p.circle_filled(at(0.72, 0.28), s * 0.15, c);
            p.circle_filled(at(0.17, 0.83), s * 0.05, c);
        }
        Icon::Hand => {
            for (x, top) in [(0.3, 0.3), (0.44, 0.18), (0.58, 0.2), (0.72, 0.32)] {
                p.line_segment([at(x, top), at(x, 0.58)], Stroke::new(s * 0.1, c));
            }
            p.rect_filled(rect(0.25, 0.5, 0.77, 0.84), s * 0.14, c);
            line((0.22, 0.48), (0.14, 0.38));
        }
        Icon::Zoom => {
            p.circle_stroke(at(0.42, 0.42), s * 0.25, st);
            p.line_segment([at(0.6, 0.6), at(0.86, 0.86)], Stroke::new(s * 0.13, c));
        }
        Icon::Eye | Icon::EyeOff => {
            let top: Vec<Pos2> = (0..=12).map(|i| { let t = i as f32 / 12.0; at(0.1 + 0.8 * t, 0.5 - 0.26 * (std::f32::consts::PI * t).sin()) }).collect();
            let bot: Vec<Pos2> = (0..=12).map(|i| { let t = i as f32 / 12.0; at(0.1 + 0.8 * t, 0.5 + 0.26 * (std::f32::consts::PI * t).sin()) }).collect();
            p.add(Shape::line(top, thin));
            p.add(Shape::line(bot, thin));
            if icon == Icon::Eye {
                p.circle_filled(at(0.5, 0.5), s * 0.13, c);
            } else {
                line((0.15, 0.85), (0.85, 0.15));
            }
        }
        Icon::Lock => {
            p.rect_filled(rect(0.24, 0.46, 0.76, 0.86), s * 0.06, c);
            let arc: Vec<Pos2> = (0..=10).map(|i| { let a = std::f32::consts::PI * (i as f32 / 10.0); at(0.5 - 0.17 * a.cos(), 0.46 - 0.24 * a.sin()) }).collect();
            p.add(Shape::line(arc, st));
        }
        Icon::Plus => {
            line((0.5, 0.18), (0.5, 0.82));
            line((0.18, 0.5), (0.82, 0.5));
        }
        Icon::Duplicate => {
            p.rect_stroke(rect(0.14, 0.14, 0.62, 0.62), s * 0.05, st);
            p.rect_filled(rect(0.38, 0.38, 0.86, 0.86), s * 0.05, c);
        }
        Icon::Trash => {
            line((0.16, 0.24), (0.84, 0.24));
            line((0.4, 0.14), (0.6, 0.14));
            poly(&[(0.24, 0.3), (0.76, 0.3), (0.7, 0.88), (0.3, 0.88)], true, Color32::TRANSPARENT, st);
        }
        Icon::Merge => {
            line((0.5, 0.12), (0.5, 0.62));
            poly(&[(0.3, 0.46), (0.5, 0.68), (0.7, 0.46)], false, c, st);
            line((0.16, 0.84), (0.84, 0.84));
        }
        Icon::Up | Icon::Down => {
            let (a, b) = if icon == Icon::Up { (0.24, 0.76) } else { (0.76, 0.24) };
            line((0.5, a), (0.5, b));
            poly(&[(0.26, 0.5), (0.5, a), (0.74, 0.5)], false, c, st);
        }
        Icon::Swap => {
            poly(&[(0.2, 0.36), (0.8, 0.36), (0.62, 0.2)], false, c, thin);
            poly(&[(0.8, 0.64), (0.2, 0.64), (0.38, 0.8)], false, c, thin);
        }
        Icon::Reset => {
            p.rect_filled(rect(0.12, 0.12, 0.6, 0.6), s * 0.04, Color32::BLACK);
            p.rect_stroke(rect(0.12, 0.12, 0.6, 0.6), s * 0.04, thin);
            p.rect_filled(rect(0.4, 0.4, 0.88, 0.88), s * 0.04, Color32::WHITE);
            p.rect_stroke(rect(0.4, 0.4, 0.88, 0.88), s * 0.04, thin);
        }
        Icon::Close => {
            line((0.25, 0.25), (0.75, 0.75));
            line((0.75, 0.25), (0.25, 0.75));
        }
        Icon::Sun => {
            p.circle_filled(at(0.5, 0.5), s * 0.17, c);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0;
                let (cs, sn) = (a.cos(), a.sin());
                p.line_segment([at(0.5 + 0.28 * cs, 0.5 + 0.28 * sn), at(0.5 + 0.4 * cs, 0.5 + 0.4 * sn)], thin);
            }
        }
        Icon::HueSat => {
            for i in 0..12 {
                let a0 = i as f32 * std::f32::consts::TAU / 12.0;
                let a1 = a0 + std::f32::consts::TAU / 12.0;
                let col = egui::ecolor::Hsva::new(i as f32 / 12.0, 0.75, 0.95, 1.0);
                poly(&[(0.5, 0.5), (0.5 + 0.38 * a0.cos(), 0.5 + 0.38 * a0.sin()), (0.5 + 0.38 * a1.cos(), 0.5 + 0.38 * a1.sin())], true, col.into(), Stroke::NONE);
            }
        }
        Icon::Posterize => {
            for (i, f) in [0.35_f32, 0.6, 0.85].iter().enumerate() {
                let x0 = 0.14 + i as f32 * 0.24;
                p.rect_filled(rect(x0, 0.86 - 0.7 * f, x0 + 0.2, 0.86), 0.0, c);
            }
        }
        Icon::Threshold => {
            p.circle_stroke(at(0.5, 0.5), s * 0.36, thin);
            let half: Vec<Pos2> = (0..=12).map(|i| { let a = -std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * (i as f32 / 12.0); at(0.5 + 0.36 * a.cos(), 0.5 + 0.36 * a.sin()) }).collect();
            p.add(Shape::convex_polygon(half, c, Stroke::NONE));
        }
        Icon::Invert => {
            p.rect_filled(rect(0.14, 0.14, 0.5, 0.86), 0.0, c);
            p.rect_stroke(rect(0.14, 0.14, 0.86, 0.86), 0.0, thin);
        }
        Icon::Gray => {
            for (i, g) in [60u8, 130, 200].iter().enumerate() {
                let y0 = 0.14 + i as f32 * 0.24;
                p.rect_filled(rect(0.14, y0, 0.86, y0 + 0.2), 0.0, Color32::from_gray(*g));
            }
        }
        Icon::Sepia => {
            for (i, col) in [(94u8, 64u8, 38u8), (160, 120, 80), (222, 196, 150)].iter().enumerate() {
                let y0 = 0.14 + i as f32 * 0.24;
                p.rect_filled(rect(0.14, y0, 0.86, y0 + 0.2), 0.0, Color32::from_rgb(col.0, col.1, col.2));
            }
        }
        Icon::Blur => {
            for (rr, a) in [(0.4, 0.2), (0.3, 0.4), (0.2, 1.0)] {
                p.circle_filled(at(0.5, 0.5), s * rr, c.gamma_multiply(a));
            }
        }
        Icon::Sharpen => {
            poly(&[(0.5, 0.12), (0.86, 0.84), (0.14, 0.84)], true, Color32::TRANSPARENT, st);
            line((0.5, 0.36), (0.5, 0.64));
        }
    }
}

/// Botón cuadrado con icono. `selected` lo resalta en azul.
pub fn button(ui: &mut Ui, icon: Icon, size: f32, selected: bool, enabled: bool, tooltip: &str) -> Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), sense);
    let v = ui.visuals();
    let bg = if selected {
        crate::theme::ACCENT
    } else if enabled && resp.hovered() {
        v.widgets.hovered.weak_bg_fill
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, 6.0, bg);
    let fg = if !enabled {
        crate::theme::MUTED.gamma_multiply(0.5)
    } else if selected {
        Color32::WHITE
    } else {
        crate::theme::TEXT
    };
    paint(ui.painter(), rect.shrink(size * 0.2), icon, fg);
    resp.on_hover_text(tooltip)
}
