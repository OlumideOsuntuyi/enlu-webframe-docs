//! Points, rectangles and the path helpers styles share.

use serde::{Deserialize, Serialize};

use crate::svg::num;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Pt {
    pub x: f64,
    pub y: f64,
}

impl Pt {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn dist(self, o: Pt) -> f64 {
        ((self.x - o.x).powi(2) + (self.y - o.y).powi(2)).sqrt()
    }

    pub fn lerp(self, o: Pt, t: f64) -> Pt {
        Pt::new(self.x + (o.x - self.x) * t, self.y + (o.y - self.y) * t)
    }

    pub fn add(self, dx: f64, dy: f64) -> Pt {
        Pt::new(self.x + dx, self.y + dy)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    pub const fn new(x: f64, y: f64, w: f64, h: f64) -> Self {
        Self { x, y, w, h }
    }

    pub fn centered(c: Pt, w: f64, h: f64) -> Self {
        Self::new(c.x - w / 2.0, c.y - h / 2.0, w, h)
    }

    pub fn center(&self) -> Pt {
        Pt::new(self.x + self.w / 2.0, self.y + self.h / 2.0)
    }

    pub fn right(&self) -> f64 {
        self.x + self.w
    }

    pub fn bottom(&self) -> f64 {
        self.y + self.h
    }

    pub fn inflate(&self, dx: f64, dy: f64) -> Rect {
        Rect::new(self.x - dx, self.y - dy, self.w + dx * 2.0, self.h + dy * 2.0)
    }

    pub fn union(&self, o: &Rect) -> Rect {
        let x = self.x.min(o.x);
        let y = self.y.min(o.y);
        Rect::new(x, y, self.right().max(o.right()) - x, self.bottom().max(o.bottom()) - y)
    }

    pub fn overlaps(&self, o: &Rect) -> bool {
        self.x < o.right() && o.x < self.right() && self.y < o.bottom() && o.y < self.bottom()
    }

    /// The point on `side` at `t` (0..1) along it.
    pub fn side_point(&self, side: Side, t: f64) -> Pt {
        match side {
            Side::Left => Pt::new(self.x, self.y + self.h * t),
            Side::Right => Pt::new(self.right(), self.y + self.h * t),
            Side::Top => Pt::new(self.x + self.w * t, self.y),
            Side::Bottom => Pt::new(self.x + self.w * t, self.bottom()),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    Left,
    #[default]
    Right,
    Top,
    Bottom,
}

impl Side {
    /// Unit vector pointing out of the side.
    pub fn normal(self) -> (f64, f64) {
        match self {
            Side::Left => (-1.0, 0.0),
            Side::Right => (1.0, 0.0),
            Side::Top => (0.0, -1.0),
            Side::Bottom => (0.0, 1.0),
        }
    }

    pub fn is_horizontal(self) -> bool {
        matches!(self, Side::Left | Side::Right)
    }
}

/// `M x y L ...` through every point.
pub fn polyline_path(points: &[Pt]) -> String {
    use std::fmt::Write;
    let mut d = String::with_capacity(points.len() * 14);
    for (i, p) in points.iter().enumerate() {
        let _ = write!(d, "{}{} {}", if i == 0 { "M" } else { " L" }, num(p.x), num(p.y));
    }
    d
}

/// A polyline with its corners rounded by up to `radius`.
pub fn rounded_path(points: &[Pt], radius: f64) -> String {
    if points.len() < 3 || radius <= 0.0 {
        return polyline_path(points);
    }
    use std::fmt::Write;
    let mut d = String::with_capacity(points.len() * 32);
    let _ = write!(d, "M{} {}", num(points[0].x), num(points[0].y));
    for i in 1..points.len() - 1 {
        let (a, b, c) = (points[i - 1], points[i], points[i + 1]);
        let r = radius.min(a.dist(b) / 2.0).min(b.dist(c) / 2.0);
        if r < 0.5 {
            let _ = write!(d, " L{} {}", num(b.x), num(b.y));
            continue;
        }
        let p1 = b.lerp(a, r / a.dist(b));
        let p2 = b.lerp(c, r / b.dist(c));
        let _ = write!(d, " L{} {} Q{} {} {} {}", num(p1.x), num(p1.y), num(b.x), num(b.y), num(p2.x), num(p2.y));
    }
    let last = points[points.len() - 1];
    let _ = write!(d, " L{} {}", num(last.x), num(last.y));
    d
}

/// Control points of a smooth cubic from `a` (leaving `sa`) to `b` (entering `sb`).
pub fn curve_controls(a: Pt, sa: Side, b: Pt, sb: Side, bend: f64) -> (Pt, Pt) {
    let reach = (a.dist(b) * bend).clamp(24.0, 240.0);
    let (ax, ay) = sa.normal();
    let (bx, by) = sb.normal();
    (a.add(ax * reach, ay * reach), b.add(bx * reach, by * reach))
}

/// A smooth cubic curve path between two anchors.
pub fn curve_path(a: Pt, sa: Side, b: Pt, sb: Side, bend: f64) -> String {
    let (c1, c2) = curve_controls(a, sa, b, sb, bend);
    format!(
        "M{} {} C{} {} {} {} {} {}",
        num(a.x), num(a.y), num(c1.x), num(c1.y), num(c2.x), num(c2.y), num(b.x), num(b.y)
    )
}

/// Point on a cubic Bezier at `t`.
pub fn cubic_at(a: Pt, c1: Pt, c2: Pt, b: Pt, t: f64) -> Pt {
    let u = 1.0 - t;
    let (w0, w1, w2, w3) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
    Pt::new(
        a.x * w0 + c1.x * w1 + c2.x * w2 + b.x * w3,
        a.y * w0 + c1.y * w1 + c2.y * w2 + b.y * w3,
    )
}

/// The point halfway along a polyline, with the direction of travel there.
pub fn midpoint(points: &[Pt]) -> (Pt, (f64, f64)) {
    point_along(points, 0.5)
}

/// The point at fraction `t` (0..1) of a polyline's length, with the direction there.
pub fn point_along(points: &[Pt], t: f64) -> (Pt, (f64, f64)) {
    if points.len() < 2 {
        return (points.first().copied().unwrap_or_default(), (1.0, 0.0));
    }
    let total: f64 = points.windows(2).map(|w| w[0].dist(w[1])).sum();
    let mut left = total * t.clamp(0.0, 1.0);
    for w in points.windows(2) {
        let len = w[0].dist(w[1]);
        if len >= left && len > 0.0 {
            let dir = ((w[1].x - w[0].x) / len, (w[1].y - w[0].y) / len);
            return (w[0].lerp(w[1], left / len), dir);
        }
        left -= len;
    }
    (points[points.len() - 1], (1.0, 0.0))
}

/// Polygon points of an arrow head with its tip at `tip`, pointing along `dir`.
pub fn arrow_head(tip: Pt, dir: (f64, f64), size: f64) -> String {
    let (dx, dy) = dir;
    let back = tip.add(-dx * size, -dy * size);
    let (px, py) = (-dy * size * 0.5, dx * size * 0.5);
    format!(
        "{},{} {},{} {},{}",
        num(tip.x), num(tip.y), num(back.x + px), num(back.y + py), num(back.x - px), num(back.y - py)
    )
}

/// Direction of the last segment of a polyline (towards the end).
pub fn end_dir(points: &[Pt]) -> (f64, f64) {
    let n = points.len();
    if n < 2 {
        return (1.0, 0.0);
    }
    unit(points[n - 2], points[n - 1])
}

/// Direction of the first segment of a polyline (towards the start).
pub fn start_dir(points: &[Pt]) -> (f64, f64) {
    if points.len() < 2 {
        return (-1.0, 0.0);
    }
    unit(points[1], points[0])
}

pub fn unit(a: Pt, b: Pt) -> (f64, f64) {
    let len = a.dist(b);
    if len == 0.0 { (1.0, 0.0) } else { ((b.x - a.x) / len, (b.y - a.y) / len) }
}

/// Convex hull of `points` (Andrew's monotone chain), counter-clockwise.
pub fn convex_hull(points: &[Pt]) -> Vec<Pt> {
    let mut p: Vec<Pt> = points.to_vec();
    p.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    p.dedup();
    if p.len() < 3 {
        return p;
    }
    let cross = |o: Pt, a: Pt, b: Pt| (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x);
    let mut hull: Vec<Pt> = Vec::with_capacity(p.len() * 2);
    for pass in 0..2 {
        let start = hull.len();
        let iter: Box<dyn Iterator<Item = &Pt>> = if pass == 0 { Box::new(p.iter()) } else { Box::new(p.iter().rev()) };
        for &pt in iter {
            while hull.len() >= start + 2 && cross(hull[hull.len() - 2], hull[hull.len() - 1], pt) <= 0.0 {
                hull.pop();
            }
            hull.push(pt);
        }
        hull.pop();
    }
    hull
}

/// Small deterministic random numbers (xorshift), for hand-drawn jitter and the like.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed.max(1))
    }

    /// Seeded from a string, so the same id always jitters the same way.
    pub fn seeded(s: &str) -> Self {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for b in s.bytes() {
            h = (h ^ b as u64).wrapping_mul(0x100_0000_01b3);
        }
        Self::new(h)
    }

    /// Uniform in `0..1`.
    pub fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Uniform in `-amp..amp`.
    pub fn jitter(&mut self, amp: f64) -> f64 {
        (self.unit() * 2.0 - 1.0) * amp
    }
}
