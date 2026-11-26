//! Documento vectorial de Illustrate: formas, estilos y geometría.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Color(pub [u8; 4]);

impl Color {
    pub const BLACK: Color = Color([27, 26, 28, 255]);
    pub const WHITE: Color = Color([255, 255, 255, 255]);
    pub const CORAL: Color = Color([255, 106, 61, 255]);
}

#[derive(Clone, Copy, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct P {
    pub x: f32,
    pub y: f32,
}

pub fn p(x: f32, y: f32) -> P {
    P { x, y }
}

impl P {
    pub fn dist(self, o: P) -> f32 {
        ((self.x - o.x).powi(2) + (self.y - o.y).powi(2)).sqrt()
    }
    pub fn add(self, dx: f32, dy: f32) -> P {
        p(self.x + dx, self.y + dy)
    }
    pub fn lerp(self, o: P, t: f32) -> P {
        p(self.x + (o.x - self.x) * t, self.y + (o.y - self.y) * t)
    }
}

/// Rectángulo alineado con los ejes (en unidades del documento).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub min: P,
    pub max: P,
}

impl Bounds {
    pub fn from_points(a: P, b: P) -> Bounds {
        Bounds { min: p(a.x.min(b.x), a.y.min(b.y)), max: p(a.x.max(b.x), a.y.max(b.y)) }
    }
    pub fn empty() -> Bounds {
        Bounds { min: p(f32::MAX, f32::MAX), max: p(f32::MIN, f32::MIN) }
    }
    pub fn is_valid(&self) -> bool {
        self.min.x <= self.max.x && self.min.y <= self.max.y
    }
    pub fn include(&mut self, q: P) {
        self.min = p(self.min.x.min(q.x), self.min.y.min(q.y));
        self.max = p(self.max.x.max(q.x), self.max.y.max(q.y));
    }
    pub fn union(mut self, o: Bounds) -> Bounds {
        if o.is_valid() {
            self.include(o.min);
            self.include(o.max);
        }
        self
    }
    pub fn width(&self) -> f32 {
        self.max.x - self.min.x
    }
    pub fn height(&self) -> f32 {
        self.max.y - self.min.y
    }
    pub fn center(&self) -> P {
        self.min.lerp(self.max, 0.5)
    }
    pub fn contains(&self, q: P) -> bool {
        q.x >= self.min.x && q.x <= self.max.x && q.y >= self.min.y && q.y <= self.max.y
    }
    pub fn intersects(&self, o: &Bounds) -> bool {
        self.min.x <= o.max.x && o.min.x <= self.max.x && self.min.y <= o.max.y && o.min.y <= self.max.y
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Style {
    pub fill: Option<Color>,
    pub stroke: Option<Color>,
    pub width: f32,
    pub opacity: f32,
}

impl Default for Style {
    fn default() -> Self {
        Style { fill: Some(Color::CORAL), stroke: Some(Color::BLACK), width: 2.0, opacity: 1.0 }
    }
}

/// Nodo de un trazado: punto y tiradores de entrada y salida (absolutos).
/// Si un tirador coincide con el punto, ese lado es recto.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Node {
    pub p: P,
    pub cin: P,
    pub cout: P,
}

impl Node {
    pub fn corner(q: P) -> Node {
        Node { p: q, cin: q, cout: q }
    }
    fn map(self, f: &impl Fn(P) -> P) -> Node {
        Node { p: f(self.p), cin: f(self.cin), cout: f(self.cout) }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Kind {
    Rect { x: f32, y: f32, w: f32, h: f32, r: f32 },
    Ellipse { cx: f32, cy: f32, rx: f32, ry: f32 },
    Line { a: P, b: P },
    Path { nodes: Vec<Node>, closed: bool },
    /// `pos` es la esquina superior izquierda; `w` y `h` se miden con la fuente.
    Text { pos: P, text: String, size: f32, font: String, w: f32, h: f32 },
}

/// Tramos de un trazado ya resuelto.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Seg {
    Move(P),
    Line(P),
    Cubic(P, P, P),
    Close,
}

const KAPPA: f32 = 0.552_284_8;

impl Kind {
    pub fn type_name(&self) -> &'static str {
        match self {
            Kind::Rect { .. } => "Rectángulo",
            Kind::Ellipse { .. } => "Elipse",
            Kind::Line { .. } => "Línea",
            Kind::Path { .. } => "Trazado",
            Kind::Text { .. } => "Texto",
        }
    }

    /// Geometría como tramos (el texto se dibuja aparte, con su fuente).
    pub fn segments(&self) -> Vec<Seg> {
        match self {
            Kind::Rect { x, y, w, h, r } => {
                let r = r.max(0.0).min(w.abs() / 2.0).min(h.abs() / 2.0);
                let (x0, y0, x1, y1) = (x.min(x + w), y.min(y + h), x.max(x + w), y.max(y + h));
                if r <= 0.01 {
                    return vec![Seg::Move(p(x0, y0)), Seg::Line(p(x1, y0)), Seg::Line(p(x1, y1)), Seg::Line(p(x0, y1)), Seg::Close];
                }
                let k = r * (1.0 - KAPPA);
                vec![
                    Seg::Move(p(x0 + r, y0)),
                    Seg::Line(p(x1 - r, y0)),
                    Seg::Cubic(p(x1 - k, y0), p(x1, y0 + k), p(x1, y0 + r)),
                    Seg::Line(p(x1, y1 - r)),
                    Seg::Cubic(p(x1, y1 - k), p(x1 - k, y1), p(x1 - r, y1)),
                    Seg::Line(p(x0 + r, y1)),
                    Seg::Cubic(p(x0 + k, y1), p(x0, y1 - k), p(x0, y1 - r)),
                    Seg::Line(p(x0, y0 + r)),
                    Seg::Cubic(p(x0, y0 + k), p(x0 + k, y0), p(x0 + r, y0)),
                    Seg::Close,
                ]
            }
            Kind::Ellipse { cx, cy, rx, ry } => {
                let (kx, ky) = (rx * KAPPA, ry * KAPPA);
                vec![
                    Seg::Move(p(cx + rx, *cy)),
                    Seg::Cubic(p(cx + rx, cy + ky), p(cx + kx, cy + ry), p(*cx, cy + ry)),
                    Seg::Cubic(p(cx - kx, cy + ry), p(cx - rx, cy + ky), p(cx - rx, *cy)),
                    Seg::Cubic(p(cx - rx, cy - ky), p(cx - kx, cy - ry), p(*cx, cy - ry)),
                    Seg::Cubic(p(cx + kx, cy - ry), p(cx + rx, cy - ky), p(cx + rx, *cy)),
                    Seg::Close,
                ]
            }
            Kind::Line { a, b } => vec![Seg::Move(*a), Seg::Line(*b)],
            Kind::Path { nodes, closed } => {
                let mut v = Vec::new();
                let Some(first) = nodes.first() else { return v };
                v.push(Seg::Move(first.p));
                let link = |a: &Node, b: &Node, v: &mut Vec<Seg>| {
                    if a.cout == a.p && b.cin == b.p {
                        v.push(Seg::Line(b.p));
                    } else {
                        v.push(Seg::Cubic(a.cout, b.cin, b.p));
                    }
                };
                for w in nodes.windows(2) {
                    link(&w[0], &w[1], &mut v);
                }
                if *closed && nodes.len() > 1 {
                    link(&nodes[nodes.len() - 1], &nodes[0], &mut v);
                    v.push(Seg::Close);
                }
                v
            }
            Kind::Text { .. } => Vec::new(),
        }
    }

    pub fn is_closed(&self) -> bool {
        match self {
            Kind::Rect { .. } | Kind::Ellipse { .. } | Kind::Text { .. } => true,
            Kind::Line { .. } => false,
            Kind::Path { closed, .. } => *closed,
        }
    }

    /// Caja que contiene la forma (sin contar el grosor del trazo).
    pub fn bounds(&self) -> Bounds {
        match self {
            Kind::Rect { x, y, w, h, .. } => Bounds::from_points(p(*x, *y), p(x + w, y + h)),
            Kind::Ellipse { cx, cy, rx, ry } => Bounds::from_points(p(cx - rx.abs(), cy - ry.abs()), p(cx + rx.abs(), cy + ry.abs())),
            Kind::Line { a, b } => Bounds::from_points(*a, *b),
            Kind::Path { nodes, .. } => {
                let mut b = Bounds::empty();
                for n in nodes {
                    b.include(n.p);
                    b.include(n.cin);
                    b.include(n.cout);
                }
                b
            }
            Kind::Text { pos, w, h, .. } => Bounds::from_points(*pos, pos.add(*w, *h)),
        }
    }

    /// Aplica una transformación de puntos que conserva los ejes (mover y escalar).
    pub fn map(&mut self, f: impl Fn(P) -> P, sx: f32, sy: f32) {
        match self {
            Kind::Rect { x, y, w, h, r } => {
                let a = f(p(*x, *y));
                let b = f(p(*x + *w, *y + *h));
                let bb = Bounds::from_points(a, b);
                *x = bb.min.x;
                *y = bb.min.y;
                *w = bb.width();
                *h = bb.height();
                *r *= (sx.abs() + sy.abs()) / 2.0;
            }
            Kind::Ellipse { cx, cy, rx, ry } => {
                let c = f(p(*cx, *cy));
                *cx = c.x;
                *cy = c.y;
                *rx = (*rx * sx).abs();
                *ry = (*ry * sy).abs();
            }
            Kind::Line { a, b } => {
                *a = f(*a);
                *b = f(*b);
            }
            Kind::Path { nodes, .. } => {
                for n in nodes.iter_mut() {
                    *n = n.map(&f);
                }
            }
            Kind::Text { pos, size, w, h, .. } => {
                let a = f(*pos);
                let b = f(pos.add(*w, *h));
                let bb = Bounds::from_points(a, b);
                *pos = bb.min;
                *size = (*size * sy.abs()).max(1.0);
                *w = bb.width();
                *h = bb.height();
            }
        }
    }

    pub fn translate(&mut self, dx: f32, dy: f32) {
        self.map(|q| q.add(dx, dy), 1.0, 1.0);
    }

    /// Escala la forma para que su caja `from` pase a ser `to`.
    pub fn fit(&mut self, from: Bounds, to: Bounds) {
        let sx = if from.width().abs() > 1e-4 { to.width() / from.width() } else { 1.0 };
        let sy = if from.height().abs() > 1e-4 { to.height() / from.height() } else { 1.0 };
        let (fx, fy, tx, ty) = (from.min.x, from.min.y, to.min.x, to.min.y);
        self.map(|q| p(tx + (q.x - fx) * sx, ty + (q.y - fy) * sy), sx, sy);
    }
}

/// Convierte los tramos en polígonos (curvas aproximadas con 16 rectas).
pub fn flatten(segs: &[Seg]) -> Vec<Vec<P>> {
    let mut out: Vec<Vec<P>> = Vec::new();
    let mut cur: Vec<P> = Vec::new();
    for s in segs {
        match *s {
            Seg::Move(q) => {
                if cur.len() > 1 {
                    out.push(std::mem::take(&mut cur));
                }
                cur = vec![q];
            }
            Seg::Line(q) => cur.push(q),
            Seg::Cubic(c1, c2, q) => {
                let p0 = *cur.last().unwrap_or(&q);
                for i in 1..=16 {
                    let t = i as f32 / 16.0;
                    let a = p0.lerp(c1, t).lerp(c1.lerp(c2, t), t);
                    let b = c1.lerp(c2, t).lerp(c2.lerp(q, t), t);
                    cur.push(a.lerp(b, t));
                }
            }
            Seg::Close => {
                if let Some(&f) = cur.first() {
                    cur.push(f);
                }
            }
        }
    }
    if cur.len() > 1 {
        out.push(cur);
    }
    out
}

fn dist_to_segment(q: P, a: P, b: P) -> f32 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let len2 = dx * dx + dy * dy;
    if len2 <= 1e-9 {
        return q.dist(a);
    }
    let t = (((q.x - a.x) * dx + (q.y - a.y) * dy) / len2).clamp(0.0, 1.0);
    q.dist(a.lerp(b, t))
}

fn inside_polys(q: P, polys: &[Vec<P>]) -> bool {
    let mut inside = false;
    for poly in polys {
        for i in 0..poly.len() {
            let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
            if (a.y > q.y) != (b.y > q.y) && q.x < a.x + (q.y - a.y) / (b.y - a.y) * (b.x - a.x) {
                inside = !inside;
            }
        }
    }
    inside
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shape {
    pub id: u64,
    pub name: String,
    pub kind: Kind,
    pub style: Style,
    pub visible: bool,
    pub locked: bool,
}

impl Shape {
    /// ¿Toca el punto `q` la forma? `tol` es la tolerancia en unidades del documento.
    pub fn hit(&self, q: P, tol: f32) -> bool {
        if let Kind::Text { .. } = self.kind {
            return self.kind.bounds().contains(q);
        }
        let polys = flatten(&self.kind.segments());
        let filled = self.style.fill.is_some() && self.kind.is_closed();
        if filled && inside_polys(q, &polys) {
            return true;
        }
        let reach = self.style.stroke.map_or(0.0, |_| self.style.width / 2.0) + tol;
        polys.iter().any(|poly| poly.windows(2).any(|w| dist_to_segment(q, w[0], w[1]) <= reach))
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Document {
    pub width: f32,
    pub height: f32,
    pub background: Option<Color>,
    pub shapes: Vec<Shape>,
    pub next_id: u64,
}

impl Document {
    pub fn new(width: f32, height: f32) -> Document {
        Document { width, height, background: Some(Color::WHITE), shapes: Vec::new(), next_id: 1 }
    }

    /// Añade una forma encima de todas y devuelve su id.
    pub fn add(&mut self, kind: Kind, style: Style) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        let n = self.shapes.iter().filter(|s| s.kind.type_name() == kind.type_name()).count() + 1;
        let name = format!("{} {n}", kind.type_name());
        self.shapes.push(Shape { id, name, kind, style, visible: true, locked: false });
        id
    }

    pub fn get(&self, id: u64) -> Option<&Shape> {
        self.shapes.iter().find(|s| s.id == id)
    }

    pub fn get_mut(&mut self, id: u64) -> Option<&mut Shape> {
        self.shapes.iter_mut().find(|s| s.id == id)
    }

    /// La forma visible y desbloqueada más alta bajo el punto.
    pub fn pick(&self, q: P, tol: f32) -> Option<u64> {
        self.shapes.iter().rev().filter(|s| s.visible && !s.locked).find(|s| s.hit(q, tol)).map(|s| s.id)
    }

    pub fn bounds_of(&self, ids: &[u64]) -> Bounds {
        ids.iter().filter_map(|id| self.get(*id)).fold(Bounds::empty(), |b, s| b.union(s.kind.bounds()))
    }

    pub fn remove(&mut self, ids: &[u64]) {
        self.shapes.retain(|s| !ids.contains(&s.id));
    }

    /// Copia las formas `ids` desplazadas y devuelve los ids nuevos.
    pub fn duplicate(&mut self, ids: &[u64], dx: f32, dy: f32) -> Vec<u64> {
        let copies: Vec<Shape> = self.shapes.iter().filter(|s| ids.contains(&s.id)).cloned().collect();
        let mut out = Vec::new();
        for mut s in copies {
            s.id = self.next_id;
            self.next_id += 1;
            s.name = format!("{} copia", s.name);
            s.kind.translate(dx, dy);
            out.push(s.id);
            self.shapes.push(s);
        }
        out
    }

    /// Mueve las formas un puesto (`up`) o al extremo (`all`).
    pub fn restack(&mut self, ids: &[u64], up: bool, all: bool) {
        if all {
            let (sel, rest): (Vec<Shape>, Vec<Shape>) = self.shapes.drain(..).partition(|s| ids.contains(&s.id));
            self.shapes = if up { rest.into_iter().chain(sel).collect() } else { sel.into_iter().chain(rest).collect() };
            return;
        }
        let n = self.shapes.len();
        if up {
            for i in (0..n.saturating_sub(1)).rev() {
                if ids.contains(&self.shapes[i].id) && !ids.contains(&self.shapes[i + 1].id) {
                    self.shapes.swap(i, i + 1);
                }
            }
        } else {
            for i in 1..n {
                if ids.contains(&self.shapes[i].id) && !ids.contains(&self.shapes[i - 1].id) {
                    self.shapes.swap(i, i - 1);
                }
            }
        }
    }
}

/// Historial de deshacer/rehacer con copias completas del documento.
#[derive(Default)]
pub struct History {
    undo: Vec<Document>,
    redo: Vec<Document>,
}

impl History {
    const LIMIT: usize = 100;

    pub fn push(&mut self, before: Document) {
        self.undo.push(before);
        if self.undo.len() > Self::LIMIT {
            self.undo.remove(0);
        }
        self.redo.clear();
    }
    pub fn undo(&mut self, current: &mut Document) -> bool {
        let Some(prev) = self.undo.pop() else { return false };
        self.redo.push(std::mem::replace(current, prev));
        true
    }
    pub fn redo(&mut self, current: &mut Document) -> bool {
        let Some(next) = self.redo.pop() else { return false };
        self.undo.push(std::mem::replace(current, next));
        true
    }
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
    /// Olvida lo que se podía rehacer (tras descartar una acción a medias).
    pub fn clear_redo(&mut self) {
        self.redo.clear();
    }
    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }
}

/// Curva suave que pasa por los puntos (Catmull-Rom convertida a Bézier).
pub fn smooth_path(points: &[P]) -> Vec<Node> {
    // Primero quita puntos casi alineados (Ramer–Douglas–Peucker).
    fn rdp(pts: &[P], eps: f32, out: &mut Vec<P>) {
        if pts.len() < 3 {
            out.extend_from_slice(&pts[..pts.len().saturating_sub(1)]);
            return;
        }
        let (a, b) = (pts[0], pts[pts.len() - 1]);
        let (mut idx, mut dmax) = (0, 0.0);
        for (i, q) in pts.iter().enumerate().take(pts.len() - 1).skip(1) {
            let d = dist_to_segment(*q, a, b);
            if d > dmax {
                dmax = d;
                idx = i;
            }
        }
        if dmax > eps {
            rdp(&pts[..=idx], eps, out);
            rdp(&pts[idx..], eps, out);
        } else {
            out.push(a);
        }
    }
    if points.len() < 2 {
        return points.iter().map(|q| Node::corner(*q)).collect();
    }
    let mut simple = Vec::new();
    rdp(points, 1.5, &mut simple);
    simple.push(points[points.len() - 1]);
    let n = simple.len();
    (0..n)
        .map(|i| {
            let prev = simple[i.saturating_sub(1)];
            let next = simple[(i + 1).min(n - 1)];
            let c = simple[i];
            let t = p((next.x - prev.x) / 6.0, (next.y - prev.y) / 6.0);
            Node {
                p: c,
                cin: if i == 0 { c } else { p(c.x - t.x, c.y - t.y) },
                cout: if i == n - 1 { c } else { p(c.x + t.x, c.y + t.y) },
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x: f32, y: f32, w: f32, h: f32) -> Kind {
        Kind::Rect { x, y, w, h, r: 0.0 }
    }

    #[test]
    fn hit_test_fill_stroke_and_open_paths() {
        let mut d = Document::new(200.0, 200.0);
        let a = d.add(rect(10.0, 10.0, 50.0, 50.0), Style::default());
        let b = d.add(Kind::Ellipse { cx: 100.0, cy: 100.0, rx: 30.0, ry: 20.0 }, Style { fill: None, ..Style::default() });
        let c = d.add(Kind::Line { a: p(0.0, 190.0), b: p(200.0, 190.0) }, Style::default());
        assert_eq!(d.pick(p(30.0, 30.0), 1.0), Some(a));
        assert_eq!(d.pick(p(100.0, 100.0), 1.0), None, "elipse sin relleno: el centro no cuenta");
        assert_eq!(d.pick(p(130.0, 100.0), 1.0), Some(b), "pero su borde sí");
        assert_eq!(d.pick(p(50.0, 191.0), 1.0), Some(c));
        d.get_mut(a).unwrap().locked = true;
        assert_eq!(d.pick(p(30.0, 30.0), 1.0), None, "las bloqueadas no se seleccionan");
    }

    #[test]
    fn fit_and_translate() {
        let mut k = Kind::Ellipse { cx: 50.0, cy: 50.0, rx: 10.0, ry: 10.0 };
        k.fit(k.bounds(), Bounds::from_points(p(0.0, 0.0), p(100.0, 40.0)));
        assert_eq!(k, Kind::Ellipse { cx: 50.0, cy: 20.0, rx: 50.0, ry: 20.0 });
        let mut r = rect(0.0, 0.0, 10.0, 10.0);
        r.translate(5.0, -5.0);
        assert_eq!(r.bounds(), Bounds::from_points(p(5.0, -5.0), p(15.0, 5.0)));
        // escalar en negativo (volteo) mantiene un rectángulo válido
        r.fit(r.bounds(), Bounds { min: p(20.0, 0.0), max: p(10.0, 10.0) });
        let b = r.bounds();
        assert!(b.width() >= 0.0 && b.height() >= 0.0);
    }

    #[test]
    fn rounded_rect_and_path_segments() {
        let s = Kind::Rect { x: 0.0, y: 0.0, w: 40.0, h: 20.0, r: 50.0 }.segments();
        assert!(s.iter().any(|x| matches!(x, Seg::Cubic(..))), "radio limitado pero redondeado");
        let path = Kind::Path { nodes: vec![Node::corner(p(0.0, 0.0)), Node::corner(p(10.0, 0.0)), Node::corner(p(10.0, 10.0))], closed: true };
        let segs = path.segments();
        assert_eq!(segs.len(), 5);
        assert_eq!(segs[4], Seg::Close);
    }

    #[test]
    fn restack_duplicate_remove_and_history() {
        let mut d = Document::new(100.0, 100.0);
        let a = d.add(rect(0.0, 0.0, 1.0, 1.0), Style::default());
        let b = d.add(rect(0.0, 0.0, 1.0, 1.0), Style::default());
        let c = d.add(rect(0.0, 0.0, 1.0, 1.0), Style::default());
        d.restack(&[a], true, true);
        assert_eq!(d.shapes.iter().map(|s| s.id).collect::<Vec<_>>(), [b, c, a]);
        d.restack(&[a], false, false);
        assert_eq!(d.shapes.iter().map(|s| s.id).collect::<Vec<_>>(), [b, a, c]);
        let mut h = History::default();
        h.push(d.clone());
        let new = d.duplicate(&[b], 10.0, 10.0);
        assert_eq!(d.shapes.len(), 4);
        assert_eq!(d.get(new[0]).unwrap().kind.bounds().min, p(10.0, 10.0));
        h.push(d.clone());
        d.remove(&[a, c]);
        assert_eq!(d.shapes.len(), 2);
        assert!(h.undo(&mut d) && d.shapes.len() == 4);
        assert!(h.undo(&mut d) && d.shapes.len() == 3);
        assert!(h.redo(&mut d) && d.shapes.len() == 4);
    }

    #[test]
    fn smoothing_keeps_endpoints() {
        let pts: Vec<P> = (0..50).map(|i| p(i as f32, (i as f32 * 0.3).sin() * 10.0)).collect();
        let nodes = smooth_path(&pts);
        assert!(nodes.len() < pts.len());
        assert_eq!(nodes.first().unwrap().p, pts[0]);
        assert_eq!(nodes.last().unwrap().p, pts[49]);
    }

    #[test]
    fn json_roundtrip() {
        let mut d = Document::new(300.0, 200.0);
        d.add(Kind::Text { pos: p(1.0, 2.0), text: "Hola ñ".into(), size: 20.0, font: "x".into(), w: 50.0, h: 24.0 }, Style::default());
        let s = serde_json::to_string(&d).unwrap();
        assert_eq!(serde_json::from_str::<Document>(&s).unwrap(), d);
    }
}
