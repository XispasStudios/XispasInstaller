//! Iconos propios de Photocraft, dibujados con formas vectoriales.
//!
//! Todos se diseñan sobre una rejilla de 24 × 24 unidades con trazos de
//! extremos redondeados, para que se vean nítidos a cualquier tamaño.

use eframe::egui::{self, vec2, Color32, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, Ui};
use std::f32::consts::{PI, TAU};

/// Juego de iconos común (algunos son de otras apps de la suite).
#[allow(dead_code)]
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
    Lasso,
    Wand,
    Clone,
    BlurDrop,
    Dodge,
    Smudge,
    Text,
    Arrow,
    DirectArrow,
    PenNib,
    Pencil,
    RectShape,
    EllipseShape,
    LineShape,
    AlignLeft,
    AlignCenterH,
    AlignRight,
    AlignTop,
    AlignCenterV,
    AlignBottom,
    Front,
    Back,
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

/// Lápiz sobre una rejilla de 24 × 24 dentro de un rectángulo.
struct Pen<'a> {
    p: &'a Painter,
    o: Pos2,
    k: f32,
    c: Color32,
}

impl Pen<'_> {
    fn at(&self, x: f32, y: f32) -> Pos2 {
        self.o + vec2(x * self.k, y * self.k)
    }
    fn w(&self, w: f32) -> f32 {
        (w * self.k).max(1.0)
    }
    /// Línea con extremos redondeados.
    fn line(&self, a: (f32, f32), b: (f32, f32), w: f32) {
        let (pa, pb, ww) = (self.at(a.0, a.1), self.at(b.0, b.1), self.w(w));
        self.p.line_segment([pa, pb], Stroke::new(ww, self.c));
        self.p.circle_filled(pa, ww / 2.0, self.c);
        self.p.circle_filled(pb, ww / 2.0, self.c);
    }
    /// Polilínea con uniones redondeadas.
    fn path(&self, pts: &[(f32, f32)], w: f32, closed: bool) {
        let mut v: Vec<Pos2> = pts.iter().map(|&(x, y)| self.at(x, y)).collect();
        if closed {
            v.push(v[0]);
        }
        let ww = self.w(w);
        for q in &v {
            self.p.circle_filled(*q, ww / 2.0, self.c);
        }
        self.p.add(Shape::line(v, Stroke::new(ww, self.c)));
    }
    fn fill(&self, pts: &[(f32, f32)], col: Color32) {
        let v: Vec<Pos2> = pts.iter().map(|&(x, y)| self.at(x, y)).collect();
        self.p.add(Shape::convex_polygon(v, col, Stroke::NONE));
    }
    fn dot(&self, x: f32, y: f32, r: f32) {
        self.p.circle_filled(self.at(x, y), r * self.k, self.c);
    }
    fn ring(&self, x: f32, y: f32, r: f32, w: f32) {
        self.p.circle_stroke(self.at(x, y), r * self.k, Stroke::new(self.w(w), self.c));
    }
    fn rect(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> Rect {
        Rect::from_min_max(self.at(x0, y0), self.at(x1, y1))
    }
    fn rrect_fill(&self, x0: f32, y0: f32, x1: f32, y1: f32, r: f32, col: Color32) {
        self.p.rect_filled(self.rect(x0, y0, x1, y1), r * self.k, col);
    }
    fn rrect_line(&self, x0: f32, y0: f32, x1: f32, y1: f32, r: f32, w: f32) {
        self.p.rect_stroke(self.rect(x0, y0, x1, y1), r * self.k, Stroke::new(self.w(w), self.c));
    }
    /// Arco de circunferencia (ángulos en radianes).
    fn arc(&self, cx: f32, cy: f32, r: f32, a0: f32, a1: f32, w: f32) {
        let n = 16;
        let pts: Vec<(f32, f32)> = (0..=n)
            .map(|i| {
                let a = a0 + (a1 - a0) * i as f32 / n as f32;
                (cx + r * a.cos(), cy + r * a.sin())
            })
            .collect();
        self.path(&pts, w, false);
    }
}

/// Dibuja `icon` dentro de `r` con el color `c`.
pub fn paint(p: &Painter, r: Rect, icon: Icon, c: Color32) {
    let s = r.width().min(r.height());
    let pen = Pen { p, o: r.center() - vec2(s, s) / 2.0, k: s / 24.0, c };
    let soft = c.gamma_multiply(0.45);
    const W: f32 = 1.9;

    match icon {
        Icon::Move => {
            pen.line((12.0, 3.0), (12.0, 21.0), W);
            pen.line((3.0, 12.0), (21.0, 12.0), W);
            pen.path(&[(9.0, 6.0), (12.0, 3.0), (15.0, 6.0)], W, false);
            pen.path(&[(9.0, 18.0), (12.0, 21.0), (15.0, 18.0)], W, false);
            pen.path(&[(6.0, 9.0), (3.0, 12.0), (6.0, 15.0)], W, false);
            pen.path(&[(18.0, 9.0), (21.0, 12.0), (18.0, 15.0)], W, false);
        }
        Icon::Marquee => {
            // Rectángulo de trazos con esquinas marcadas
            for (a, b) in [
                ((4.0, 4.0), (7.0, 4.0)),
                ((10.5, 4.0), (13.5, 4.0)),
                ((17.0, 4.0), (20.0, 4.0)),
                ((4.0, 20.0), (7.0, 20.0)),
                ((10.5, 20.0), (13.5, 20.0)),
                ((17.0, 20.0), (20.0, 20.0)),
                ((4.0, 7.0), (4.0, 7.0)),
                ((4.0, 10.5), (4.0, 13.5)),
                ((4.0, 17.0), (4.0, 17.0)),
                ((20.0, 10.5), (20.0, 13.5)),
                ((20.0, 7.0), (20.0, 7.0)),
                ((20.0, 17.0), (20.0, 17.0)),
            ] {
                pen.line(a, b, W);
            }
        }
        Icon::Crop => {
            pen.path(&[(7.0, 2.5), (7.0, 17.0), (21.5, 17.0)], W, false);
            pen.path(&[(2.5, 7.0), (17.0, 7.0), (17.0, 21.5)], W, false);
        }
        Icon::Brush => {
            // Mango, virola y pelo del pincel
            pen.line((20.5, 3.5), (13.0, 11.0), 2.6);
            pen.fill(&[(11.0, 10.0), (14.0, 13.0), (12.3, 14.7), (9.3, 11.7)], c);
            pen.fill(&[(9.3, 11.7), (12.3, 14.7), (9.0, 19.0), (6.0, 20.5), (3.5, 21.0), (4.5, 17.5), (6.0, 15.0)], c);
        }
        Icon::Eraser => {
            // Goma inclinada en dos tonos
            let a = (13.0, 3.5);
            let b = (21.0, 11.5);
            let m1 = (9.0, 7.5);
            let m2 = (17.0, 15.5);
            let d1 = (3.5, 13.0);
            let d2 = (11.5, 21.0);
            pen.fill(&[a, b, m2, m1], c);
            pen.fill(&[m1, m2, d2, d1], soft);
            pen.path(&[a, b, d2, d1], 1.4, true);
            pen.line((11.5, 21.0), (20.5, 21.0), 1.4);
        }
        Icon::Fill => {
            // Cubo inclinado con gota
            pen.path(&[(10.0, 3.5), (18.5, 12.0), (11.5, 19.0), (3.0, 10.5)], W, true);
            pen.fill(&[(3.0, 10.5), (18.5, 12.0), (11.5, 19.0)], c);
            pen.line((8.0, 5.5), (5.0, 2.5), W);
            pen.fill(&[(20.0, 14.0), (22.0, 18.0), (18.0, 18.0)], c);
            pen.dot(20.0, 18.6, 2.0);
        }
        Icon::Gradient => {
            let r0 = pen.rect(3.0, 5.0, 21.0, 19.0);
            let n = 12;
            for i in 0..n {
                let t0 = i as f32 / n as f32;
                let t1 = (i + 1) as f32 / n as f32;
                let seg = Rect::from_min_max(
                    egui::pos2(r0.left() + r0.width() * t0, r0.top()),
                    egui::pos2(r0.left() + r0.width() * t1 + 0.5, r0.bottom()),
                );
                p.rect_filled(seg, 0.0, c.gamma_multiply(0.08 + 0.92 * t0));
            }
            pen.rrect_line(3.0, 5.0, 21.0, 19.0, 2.5, 1.6);
        }
        Icon::Shape => {
            pen.rrect_line(3.0, 3.0, 14.0, 14.0, 1.5, W);
            pen.dot(15.5, 15.5, 6.0);
        }
        Icon::Picker => {
            // Cuentagotas: bulbo, anillo y tubo
            pen.dot(17.5, 6.5, 3.8);
            pen.line((12.5, 8.0), (16.0, 11.5), 2.4);
            pen.line((14.0, 9.8), (5.5, 18.3), 2.0);
            pen.line((5.5, 18.3), (3.5, 20.5), 1.4);
        }
        Icon::Hand => {
            // Palma y dedos como cápsulas
            for (x, top) in [(7.5, 7.5), (10.5, 4.5), (13.5, 5.0), (16.5, 7.5)] {
                pen.line((x, top), (x, 13.0), 2.6);
            }
            pen.fill(&[(6.2, 12.0), (17.8, 12.0), (17.6, 16.0), (15.0, 20.5), (9.0, 20.5), (6.0, 16.5)], c);
            pen.line((4.0, 11.5), (7.0, 15.5), 2.6);
        }
        Icon::Zoom => {
            pen.ring(10.0, 10.0, 6.5, W);
            pen.line((15.0, 15.0), (20.5, 20.5), 2.8);
            pen.line((7.0, 10.0), (13.0, 10.0), 1.6);
            pen.line((10.0, 7.0), (10.0, 13.0), 1.6);
        }
        Icon::Lasso => {
            let loop_pts: Vec<(f32, f32)> = (0..=20)
                .map(|i| {
                    let a = i as f32 / 20.0 * TAU;
                    (12.5 + 8.5 * a.cos(), 9.0 + 5.5 * a.sin())
                })
                .collect();
            pen.path(&loop_pts, 1.8, false);
            pen.path(&[(7.0, 13.0), (6.0, 16.5), (8.5, 18.0), (7.0, 21.0)], 1.8, false);
        }
        Icon::Wand => {
            pen.line((3.5, 20.5), (14.0, 10.0), 2.4);
            for (a, b) in [((17.0, 2.5), (17.0, 6.0)), ((17.0, 11.0), (17.0, 14.5)), ((11.0, 8.5), (14.0, 8.5)), ((20.0, 8.5), (22.5, 8.5)), ((19.5, 4.5), (21.0, 3.0)), ((19.5, 12.5), (21.0, 14.0))] {
                pen.line(a, b, 1.5);
            }
        }
        Icon::Clone => {
            // Tampón: mango, cuello y base
            pen.rrect_fill(9.0, 2.5, 15.0, 8.5, 3.0, c);
            pen.line((12.0, 8.5), (12.0, 12.5), 2.6);
            pen.rrect_fill(4.0, 12.5, 20.0, 17.0, 1.5, c);
            pen.line((5.0, 20.5), (19.0, 20.5), 1.6);
        }
        Icon::BlurDrop => {
            // Gota: punta arriba y arco por debajo
            let mut full = vec![(12.0, 2.5)];
            full.extend((0..=24).map(|i| {
                let a = -PI * 0.2 + i as f32 / 24.0 * PI * 1.4;
                (12.0 + 6.5 * a.cos(), 14.5 + 6.5 * a.sin())
            }));
            pen.fill(&full, c);
        }
        Icon::Dodge => {
            pen.ring(9.5, 9.0, 5.5, 1.9);
            pen.line((13.5, 13.0), (20.5, 20.5), 2.2);
        }
        Icon::Smudge => {
            // Dedo índice apuntando abajo a la izquierda
            pen.line((18.5, 5.5), (8.0, 16.0), 4.2);
            pen.dot(6.8, 17.2, 2.4);
            pen.path(&[(15.0, 3.0), (21.0, 3.0), (21.0, 9.0)], 1.6, false);
        }
        Icon::Text => {
            pen.line((4.5, 4.5), (19.5, 4.5), 2.4);
            pen.line((12.0, 4.5), (12.0, 20.0), 2.4);
            pen.line((9.0, 20.0), (15.0, 20.0), 1.8);
        }
        Icon::Arrow | Icon::DirectArrow => {
            let pts = [(6.0, 3.0), (6.0, 19.5), (10.0, 15.5), (13.0, 21.5), (15.8, 20.2), (12.8, 14.3), (18.5, 14.0)];
            if icon == Icon::Arrow {
                pen.fill(&[(6.0, 3.0), (6.0, 19.5), (18.5, 14.0)], c);
                pen.fill(&[(10.0, 15.5), (12.8, 14.3), (15.8, 20.2), (13.0, 21.5)], c);
            } else {
                pen.path(&pts, 1.6, true);
            }
        }
        Icon::PenNib => {
            pen.path(&[(12.0, 3.0), (18.5, 11.0), (14.5, 19.0), (9.5, 19.0), (5.5, 11.0)], 1.8, true);
            pen.line((12.0, 3.0), (12.0, 10.5), 1.4);
            pen.dot(12.0, 12.0, 1.6);
            pen.line((9.0, 21.5), (15.0, 21.5), 1.8);
        }
        Icon::Pencil => {
            pen.line((18.0, 4.5), (6.5, 16.0), 3.4);
            pen.fill(&[(5.0, 15.0), (7.8, 17.8), (3.5, 19.5)], c);
            pen.line((15.5, 3.0), (20.0, 7.5), 1.4);
        }
        Icon::RectShape => pen.rrect_line(3.5, 5.5, 20.5, 18.5, 1.5, 1.9),
        Icon::EllipseShape => pen.ring(12.0, 12.0, 8.5, 1.9),
        Icon::LineShape => {
            pen.line((4.0, 20.0), (20.0, 4.0), 1.9);
            pen.dot(4.0, 20.0, 2.2);
            pen.dot(20.0, 4.0, 2.2);
        }
        Icon::AlignLeft | Icon::AlignCenterH | Icon::AlignRight => {
            let x = match icon { Icon::AlignLeft => 4.0, Icon::AlignCenterH => 12.0, _ => 20.0 };
            pen.line((x, 3.0), (x, 21.0), 1.6);
            let (w1, w2) = (12.0, 7.0);
            let place = |w: f32| match icon { Icon::AlignLeft => (x + 2.0, x + 2.0 + w), Icon::AlignCenterH => (x - w / 2.0, x + w / 2.0), _ => (x - 2.0 - w, x - 2.0) };
            let (a0, a1) = place(w1);
            let (b0, b1) = place(w2);
            pen.rrect_fill(a0, 6.0, a1, 10.5, 1.0, c);
            pen.rrect_fill(b0, 13.5, b1, 18.0, 1.0, c);
        }
        Icon::AlignTop | Icon::AlignCenterV | Icon::AlignBottom => {
            let y = match icon { Icon::AlignTop => 4.0, Icon::AlignCenterV => 12.0, _ => 20.0 };
            pen.line((3.0, y), (21.0, y), 1.6);
            let place = |h: f32| match icon { Icon::AlignTop => (y + 2.0, y + 2.0 + h), Icon::AlignCenterV => (y - h / 2.0, y + h / 2.0), _ => (y - 2.0 - h, y - 2.0) };
            let (a0, a1) = place(12.0);
            let (b0, b1) = place(7.0);
            pen.rrect_fill(6.0, a0, 10.5, a1, 1.0, c);
            pen.rrect_fill(13.5, b0, 18.0, b1, 1.0, c);
        }
        Icon::Front | Icon::Back => {
            let (front, back) = ((9.5, 9.5, 20.0, 20.0), (4.0, 4.0, 14.5, 14.5));
            let (top, bottom) = if icon == Icon::Front { (front, back) } else { (back, front) };
            pen.rrect_line(bottom.0, bottom.1, bottom.2, bottom.3, 1.5, 1.6);
            pen.rrect_fill(top.0, top.1, top.2, top.3, 1.5, c);
        }
        Icon::Eye | Icon::EyeOff => {
            let top: Vec<(f32, f32)> = (0..=14).map(|i| {
                let t = i as f32 / 14.0;
                (2.5 + 19.0 * t, 12.0 - 6.0 * (PI * t).sin())
            }).collect();
            let bot: Vec<(f32, f32)> = (0..=14).map(|i| {
                let t = i as f32 / 14.0;
                (2.5 + 19.0 * t, 12.0 + 6.0 * (PI * t).sin())
            }).collect();
            pen.path(&top, 1.6, false);
            pen.path(&bot, 1.6, false);
            if icon == Icon::Eye {
                pen.dot(12.0, 12.0, 3.2);
            } else {
                pen.line((4.0, 20.0), (20.0, 4.0), 1.8);
            }
        }
        Icon::Lock => {
            pen.rrect_fill(5.0, 11.0, 19.0, 21.0, 2.0, c);
            pen.arc(12.0, 11.0, 4.5, PI, TAU, 2.2);
            pen.line((7.5, 11.0), (7.5, 11.0), 2.2);
            pen.line((16.5, 11.0), (16.5, 11.0), 2.2);
        }
        Icon::Plus => {
            pen.line((12.0, 5.0), (12.0, 19.0), W);
            pen.line((5.0, 12.0), (19.0, 12.0), W);
        }
        Icon::Duplicate => {
            pen.rrect_line(3.5, 3.5, 14.5, 14.5, 2.0, 1.7);
            pen.rrect_fill(9.5, 9.5, 20.5, 20.5, 2.0, c);
        }
        Icon::Trash => {
            pen.line((4.0, 6.5), (20.0, 6.5), W);
            pen.path(&[(9.0, 6.5), (9.5, 3.5), (14.5, 3.5), (15.0, 6.5)], 1.6, false);
            pen.path(&[(6.0, 6.5), (7.2, 20.5), (16.8, 20.5), (18.0, 6.5)], W, false);
            pen.line((10.0, 10.0), (10.3, 17.0), 1.4);
            pen.line((14.0, 10.0), (13.7, 17.0), 1.4);
        }
        Icon::Merge => {
            pen.line((12.0, 3.5), (12.0, 14.5), W);
            pen.path(&[(7.5, 10.5), (12.0, 15.0), (16.5, 10.5)], W, false);
            pen.line((4.5, 20.0), (19.5, 20.0), W);
        }
        Icon::Up => {
            pen.line((12.0, 19.0), (12.0, 5.5), W);
            pen.path(&[(6.5, 10.5), (12.0, 5.0), (17.5, 10.5)], W, false);
        }
        Icon::Down => {
            pen.line((12.0, 5.0), (12.0, 18.5), W);
            pen.path(&[(6.5, 13.5), (12.0, 19.0), (17.5, 13.5)], W, false);
        }
        Icon::Swap => {
            pen.arc(12.0, 12.0, 7.0, -PI * 0.95, -PI * 0.05, 1.8);
            pen.path(&[(16.0, 7.5), (19.0, 11.0), (21.5, 7.0)], 1.8, false);
            pen.arc(12.0, 12.0, 7.0, PI * 0.05, PI * 0.95, 1.8);
            pen.path(&[(8.0, 16.5), (5.0, 13.0), (2.5, 17.0)], 1.8, false);
        }
        Icon::Reset => {
            pen.rrect_fill(3.0, 3.0, 14.0, 14.0, 1.5, Color32::BLACK);
            pen.rrect_line(3.0, 3.0, 14.0, 14.0, 1.5, 1.3);
            pen.rrect_fill(10.0, 10.0, 21.0, 21.0, 1.5, Color32::WHITE);
            pen.rrect_line(10.0, 10.0, 21.0, 21.0, 1.5, 1.3);
        }
        Icon::Close => {
            pen.line((6.5, 6.5), (17.5, 17.5), W);
            pen.line((17.5, 6.5), (6.5, 17.5), W);
        }
        Icon::Sun => {
            pen.dot(12.0, 12.0, 4.2);
            for i in 0..8 {
                let a = i as f32 * TAU / 8.0;
                pen.line((12.0 + 7.2 * a.cos(), 12.0 + 7.2 * a.sin()), (12.0 + 9.3 * a.cos(), 12.0 + 9.3 * a.sin()), 1.7);
            }
        }
        Icon::HueSat => {
            let n = 24;
            for i in 0..n {
                let a0 = i as f32 * TAU / n as f32;
                let a1 = a0 + TAU / n as f32 + 0.02;
                let col: Color32 = egui::ecolor::Hsva::new(i as f32 / n as f32, 0.8, 0.95, 1.0).into();
                pen.fill(&[(12.0, 12.0), (12.0 + 9.0 * a0.cos(), 12.0 + 9.0 * a0.sin()), (12.0 + 9.0 * a1.cos(), 12.0 + 9.0 * a1.sin())], col);
            }
            pen.p.circle_filled(pen.at(12.0, 12.0), 3.2 * pen.k, Color32::from_gray(235));
        }
        Icon::Posterize => {
            for (i, h) in [6.0_f32, 10.5, 15.0].iter().enumerate() {
                let x0 = 3.5 + i as f32 * 6.0;
                pen.rrect_fill(x0, 20.5 - h, x0 + 5.0, 20.5, 1.0, c);
            }
        }
        Icon::Threshold => {
            pen.ring(12.0, 12.0, 8.5, 1.7);
            let half: Vec<(f32, f32)> = (0..=16).map(|i| {
                let a = -PI / 2.0 + PI * i as f32 / 16.0;
                (12.0 + 8.5 * a.cos(), 12.0 + 8.5 * a.sin())
            }).collect();
            pen.fill(&half, c);
        }
        Icon::Invert => {
            pen.rrect_line(3.5, 3.5, 20.5, 20.5, 3.0, 1.7);
            pen.fill(&[(3.5, 20.5), (20.5, 3.5), (20.5, 20.5)], c);
        }
        Icon::Gray => {
            for (i, g) in [70u8, 140, 215].iter().enumerate() {
                let y0 = 3.5 + i as f32 * 6.0;
                pen.rrect_fill(3.5, y0, 20.5, y0 + 5.0, 1.0, Color32::from_gray(*g));
            }
        }
        Icon::Sepia => {
            for (i, (r_, g, b)) in [(96u8, 62u8, 36u8), (164, 122, 80), (226, 198, 152)].iter().enumerate() {
                let y0 = 3.5 + i as f32 * 6.0;
                pen.rrect_fill(3.5, y0, 20.5, y0 + 5.0, 1.0, Color32::from_rgb(*r_, *g, *b));
            }
        }
        Icon::Blur => {
            for (rr, a) in [(9.0, 0.15), (7.0, 0.3), (5.0, 0.55), (3.2, 1.0)] {
                pen.p.circle_filled(pen.at(12.0, 12.0), rr * pen.k, c.gamma_multiply(a));
            }
        }
        Icon::Sharpen => {
            pen.path(&[(12.0, 3.0), (21.0, 20.0), (3.0, 20.0)], W, true);
            pen.line((12.0, 9.5), (12.0, 14.5), W);
            pen.dot(12.0, 17.3, 1.1);
        }
    }
}

/// Logotipo de Illustrate: plumilla blanca sobre naranja.
pub fn paint_logo(p: &Painter, r: Rect) {
    let s = r.width().min(r.height());
    let k = s / 24.0;
    let o = r.center() - vec2(s, s) / 2.0;
    let at = |x: f32, y: f32| o + vec2(x * k, y * k);
    p.rect_filled(r, 5.5 * k, Color32::from_rgb(217, 119, 47));
    let nib = vec![at(12.0, 3.8), at(17.3, 12.0), at(12.0, 20.2), at(6.7, 12.0)];
    p.add(Shape::closed_line(nib, Stroke::new(1.8 * k, Color32::WHITE)));
    p.circle_filled(at(12.0, 12.5), 1.7 * k, Color32::WHITE);
}

/// Botón cuadrado con icono. `selected` lo resalta en azul.
pub fn button(ui: &mut Ui, icon: Icon, size: f32, selected: bool, enabled: bool, tooltip: &str) -> Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), sense);
    let bg = if selected {
        crate::theme::ACCENT
    } else if enabled && resp.hovered() {
        ui.visuals().widgets.hovered.weak_bg_fill
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, 7.0, bg);
    let fg = if !enabled {
        crate::theme::MUTED.gamma_multiply(0.45)
    } else if selected {
        crate::theme::ON_ACCENT
    } else {
        crate::theme::TEXT
    };
    paint(ui.painter(), rect.shrink(size * 0.17), icon, fg);
    resp.on_hover_text(tooltip)
}
