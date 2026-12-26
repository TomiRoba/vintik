//! Turns shapes into triangles.

use crate::model::{Axis, Finish, Form, Hole, Shape, V3};
use glam::{vec2, vec3, EulerRot, Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub nrm: [i8; 4],
    pub col: [u8; 4],
    pub uv: [f32; 2],
}

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub solid: Vec<Vertex>,
    pub lit: Vec<Vertex>,
    pub glass: Vec<Vertex>,
}

impl Mesh {
    pub fn build(shapes: &[Shape]) -> Mesh {
        Mesh::detailed(shapes, 1.0)
    }

    /// Round things get fewer corners when `detail` is below one, for objects that are small on the screen.
    pub fn detailed(shapes: &[Shape], detail: f32) -> Mesh {
        let mut m = Mesh::default();
        for s in shapes {
            m.add(s, detail);
        }
        m
    }

    fn add(&mut self, s: &Shape, k: f32) {
        let (out, alpha) = match s.finish {
            Finish::Solid => (&mut self.solid, 255),
            Finish::Lit => (&mut self.lit, 255),
            Finish::Glass(a) => (&mut self.glass, (a * 255.0) as u8),
        };
        let q = Quat::from_euler(EulerRot::XYZ, s.turn[0].to_radians(), s.turn[1].to_radians(), s.turn[2].to_radians());
        let at = Vec3::from(s.at);
        let spin = |v: Vec3| {
            q * match s.axis {
                Axis::Z => v,
                Axis::X => vec3(v.z, v.y, -v.x),
                Axis::Y => vec3(v.x, v.z, -v.y),
            }
        };
        let [_, r, g, b] = s.color.to_be_bytes();
        // Every colour gets its own part of the brush texture.
        let shift = (s.color % 97) as f32 * 0.137;
        let mut emit = |p: [Vec3; 3], n: [Vec3; 3], edge: i8| {
            let (p, n) = (p.map(|p| spin(p) + at), n.map(spin));
            let flat = (p[1] - p[0]).cross(p[2] - p[0]);
            if flat.length_squared() < 1e-14 {
                return;
            }
            let a = flat.abs();
            for i in 0..3 {
                let v = p[i];
                let uv = if a.z >= a.x && a.z >= a.y { vec2(v.x, v.y) } else if a.y >= a.x { vec2(v.x, v.z) } else { vec2(v.z, v.y) };
                let m = n[i].normalize_or_zero() * 127.0;
                out.push(Vertex {
                    pos: v.into(),
                    nrm: [m.x as i8, m.y as i8, m.z as i8, edge],
                    col: [r, g, b, alpha],
                    uv: [uv.x * 0.42 + shift, uv.y * 0.42 + shift * 0.7],
                });
            }
        };
        match &s.form {
            Form::Slab { w, h, d, round, bevel, holes } => {
                let mut loops = vec![rounded(*w, *h, *round, k)];
                loops.extend(holes.iter().map(|h| hole(h, k)));
                extrude(&loops, *d, *bevel, &mut emit);
            }
            Form::Gear { r, teeth, d } => extrude(&[gear(*r, *teeth), circle(*r * 0.12, true, k)], *d, d * 0.15, &mut emit),
            Form::Cone { r1, r2, len } => cone(*r1, *r2, *len, k, &mut emit),
            Form::Ball { r, squash } => ball(*r, Vec3::from(*squash), k, &mut emit),
            Form::Torus { r, t } => torus(*r, *t, k, &mut emit),
            Form::Outline { points, d } => extrude(&[points.iter().map(|p| Vec2::from(*p)).collect()], *d, 0.0, &mut emit),
            Form::Tube { points, t } => tube(points, *t, k, &mut emit),
        }
    }

    /// Centre and radius of a sphere around everything.
    pub fn bounds(&self) -> (Vec3, f32) {
        let all = || self.solid.iter().chain(&self.lit).chain(&self.glass).map(|v| Vec3::from(v.pos));
        let (lo, hi) = all().fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(p), b.max(p)));
        if lo.x > hi.x {
            return (Vec3::ZERO, 0.1);
        }
        let c = (lo + hi) * 0.5;
        (c, all().map(|p| p.distance(c)).fold(0.05, f32::max))
    }

    /// Nearest hit of a ray as distance, point and normal.
    pub fn hit(&self, from: Vec3, dir: Vec3) -> Option<(f32, Vec3, Vec3)> {
        let mut best: Option<(f32, Vec3)> = None;
        for t in self.solid.chunks(3).chain(self.lit.chunks(3)).chain(self.glass.chunks(3)) {
            let [a, b, c] = [0, 1, 2].map(|i| Vec3::from(t[i].pos));
            let (e1, e2) = (b - a, c - a);
            let p = dir.cross(e2);
            let det = e1.dot(p);
            if det.abs() < 1e-9 {
                continue;
            }
            let s = (from - a) / det;
            let u = s.dot(p);
            let q = s.cross(e1);
            let v = dir.dot(q);
            let k = e2.dot(q);
            if u >= 0.0 && v >= 0.0 && u + v <= 1.0 && k > 0.0 && best.is_none_or(|b| k < b.0) {
                best = Some((k, e1.cross(e2)));
            }
        }
        best.map(|(k, n)| {
            let n = n.normalize_or_zero();
            (k, from + dir * k, if n.dot(dir) > 0.0 { -n } else { n })
        })
    }
}

/// Receives corners, normals and how much of a bright edge it is.
type Emit<'a> = dyn FnMut([Vec3; 3], [Vec3; 3], i8) + 'a;

fn quad(p: [Vec3; 4], n: [Vec3; 4], emit: &mut Emit) {
    band(p, n, 0, emit);
}

fn band(p: [Vec3; 4], n: [Vec3; 4], edge: i8, emit: &mut Emit) {
    emit([p[0], p[1], p[2]], [n[0], n[1], n[2]], edge);
    emit([p[0], p[2], p[3]], [n[0], n[2], n[3]], edge);
}

/// A number of corners with less detail.
fn fewer(n: usize, k: f32, least: usize) -> usize {
    ((n as f32 * k) as usize).max(least.min(n))
}

fn circle(r: f32, hole: bool, k: f32) -> Vec<Vec2> {
    let n = fewer((14.0 + r * 34.0).min(60.0) as usize, k, 8);
    let s = if hole { -1.0 } else { 1.0 };
    (0..n).map(|i| Vec2::from_angle(s * i as f32 / n as f32 * TAU) * r).collect()
}

/// Counter clockwise outline of a rounded rectangle.
fn rounded(w: f32, h: f32, r: f32, detail: f32) -> Vec<Vec2> {
    let r = r.min(w * 0.5).min(h * 0.5);
    if r < 0.004 {
        return vec![vec2(w, h) * 0.5, vec2(-w, h) * 0.5, vec2(-w, -h) * 0.5, vec2(w, -h) * 0.5];
    }
    if (w - 2.0 * r).abs() < 1e-3 && (h - 2.0 * r).abs() < 1e-3 {
        return circle(r, false, detail);
    }
    let steps = fewer((3.0 + r * 12.0).min(9.0) as usize, detail, 1);
    let mut out = Vec::new();
    for (i, (sx, sy)) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)].into_iter().enumerate() {
        let c = vec2(sx * (w * 0.5 - r), sy * (h * 0.5 - r));
        for k in 0..=steps {
            let p = c + Vec2::from_angle((i as f32 + k as f32 / steps as f32) * PI * 0.5) * r;
            if out.last().is_none_or(|l: &Vec2| l.distance(p) > 1e-4) {
                out.push(p);
            }
        }
    }
    out
}

/// Clockwise outline, so that normals point into the hole.
fn hole(h: &Hole, k: f32) -> Vec<Vec2> {
    match *h {
        Hole::Round { x, y, r } => circle(r, true, k).into_iter().map(|p| p + vec2(x, y)).collect(),
        Hole::Rect { x, y, w, h, round } => {
            let mut p = rounded(w, h, round, k);
            p.reverse();
            p.into_iter().map(|p| p + vec2(x, y)).collect()
        }
    }
}

fn gear(r: f32, teeth: usize) -> Vec<Vec2> {
    let step = TAU / teeth as f32;
    let depth = (r * 0.18).min(0.09);
    (0..teeth)
        .flat_map(|i| {
            let a = i as f32 * step;
            [(0.0, r - depth), (0.42, r - depth), (0.56, r), (0.86, r)].map(|(k, r)| Vec2::from_angle(a + k * step) * r)
        })
        .collect()
}

fn extrude(loops: &[Vec<Vec2>], d: f32, bevel: f32, emit: &mut Emit) {
    let z = d * 0.5;
    let b = bevel.min(z * 0.9);
    let mut flat = Vec::new();
    let mut starts = Vec::new();
    for (i, l) in loops.iter().enumerate() {
        let n = l.len();
        let edge = |i: usize| {
            let e = l[(i + 1) % n] - l[i % n];
            vec2(e.y, -e.x).normalize_or_zero()
        };
        let inset: Vec<Vec2> = (0..n)
            .map(|i| {
                let (a, c) = (edge(i + n - 1), edge(i));
                l[i] - (a + c) / (1.0 + a.dot(c)).max(0.35) * b
            })
            .collect();
        for i in 0..n {
            let j = (i + 1) % n;
            let e = edge(i);
            let smooth = |o: Vec2| if o.dot(e) > 0.75 { (o + e).normalize() } else { e };
            let (na, nb) = (smooth(edge(i + n - 1)), smooth(edge(j)));
            let (n0, n1) = (na.extend(0.0), nb.extend(0.0));
            let up = |n: Vec3, s: f32| (n + Vec3::Z * s).normalize();
            quad([l[i].extend(b - z), l[j].extend(b - z), l[j].extend(z - b), l[i].extend(z - b)], [n0, n1, n1, n0], emit);
            if b > 0.0 {
                band([l[i].extend(z - b), l[j].extend(z - b), inset[j].extend(z), inset[i].extend(z)], [up(n0, 1.0), up(n1, 1.0), up(n1, 1.0), up(n0, 1.0)], 127, emit);
                band([inset[i].extend(-z), inset[j].extend(-z), l[j].extend(b - z), l[i].extend(b - z)], [up(n0, -1.0), up(n1, -1.0), up(n1, -1.0), up(n0, -1.0)], 127, emit);
            }
        }
        if i > 0 {
            starts.push(flat.len() / 2);
        }
        flat.extend(inset.iter().flat_map(|p| [p.x, p.y]));
    }
    let at = |i: usize, z: f32| vec3(flat[i * 2], flat[i * 2 + 1], z);
    for t in earcutr::earcut(&flat, &starts, 2).unwrap_or_default().chunks(3) {
        let (a, b, c) = (at(t[0], z), at(t[1], z), at(t[2], z));
        let up = (b - a).cross(c - a).z > 0.0;
        let (b, c, ib, ic) = if up { (b, c, t[1], t[2]) } else { (c, b, t[2], t[1]) };
        emit([a, b, c], [Vec3::Z; 3], 0);
        emit([at(t[0], -z), at(ic, -z), at(ib, -z)], [-Vec3::Z; 3], 0);
    }
}

fn cone(r1: f32, r2: f32, len: f32, k: f32, emit: &mut Emit) {
    let n = fewer(28, k, 8);
    let slope = (r1 - r2) / len;
    let dir = |i: usize| Vec2::from_angle(i as f32 / n as f32 * TAU);
    for i in 0..n {
        let (a, b) = (dir(i), dir(i + 1));
        let (na, nb) = (a.extend(slope).normalize(), b.extend(slope).normalize());
        let h = len * 0.5;
        quad([(a * r1).extend(-h), (b * r1).extend(-h), (b * r2).extend(h), (a * r2).extend(h)], [na, nb, nb, na], emit);
        emit([Vec3::Z * h, (a * r2).extend(h), (b * r2).extend(h)], [Vec3::Z; 3], 0);
        emit([Vec3::Z * -h, (b * r1).extend(-h), (a * r1).extend(-h)], [-Vec3::Z; 3], 0);
    }
}

fn ball(r: f32, squash: Vec3, k: f32, emit: &mut Emit) {
    let (n, m) = (fewer(22, k, 6), fewer(12, k, 4));
    let at = |i: usize, j: usize| {
        let (a, b) = (i as f32 / n as f32 * TAU, j as f32 / m as f32 * PI);
        vec3(a.cos() * b.sin(), a.sin() * b.sin(), -b.cos())
    };
    for i in 0..n {
        for j in 0..m {
            let d = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
            quad(d.map(|d| d * squash * r), d.map(|d| d / squash), emit);
        }
    }
}

fn torus(r: f32, t: f32, k: f32, emit: &mut Emit) {
    let (n, m) = (fewer(36, k, 12), fewer(10, k, 5));
    let at = |i: usize, j: usize| {
        let (a, b) = (Vec2::from_angle(i as f32 / n as f32 * TAU), j as f32 / m as f32 * TAU);
        ((a * (r + t * b.cos())).extend(t * b.sin()), (a * b.cos()).extend(b.sin()))
    };
    for i in 0..n {
        for j in 0..m {
            let v = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
            quad(v.map(|v| v.0), v.map(|v| v.1), emit);
        }
    }
}

fn tube(points: &[V3], t: f32, detail: f32, emit: &mut Emit) {
    let p: Vec<Vec3> = points.iter().map(|p| Vec3::from(*p)).collect();
    // Smooth curve through all points (Catmull-Rom).
    let get = |i: isize| p[i.clamp(0, p.len() as isize - 1) as usize];
    let steps = fewer(6, detail, 2);
    let mut line = Vec::new();
    for i in 0..p.len() as isize - 1 {
        let (a, b, c, d) = (get(i - 1), get(i), get(i + 1), get(i + 2));
        for k in 0..steps {
            let k = k as f32 / steps as f32;
            line.push(0.5 * (2.0 * b + (c - a) * k + (2.0 * a - 5.0 * b + 4.0 * c - d) * k * k + (3.0 * b - a - 3.0 * c + d) * k * k * k));
        }
    }
    line.push(p[p.len() - 1]);
    rope(&line, t, fewer(10, detail, 4), emit);
}

fn rope(line: &[Vec3], t: f32, sides: usize, emit: &mut Emit) {
    let last = line.len() - 1;
    let dir = |i: usize| (line[(i + 1).min(last)] - line[i.saturating_sub(1)]).normalize_or(Vec3::X);
    let mut side = dir(0).any_orthonormal_vector();
    let rings: Vec<Vec<Vec3>> = (0..=last)
        .map(|i| {
            let d = dir(i);
            side = (side - d * side.dot(d)).normalize_or(d.any_orthonormal_vector());
            let up = d.cross(side);
            (0..sides).map(|k| Vec2::from_angle(k as f32 / sides as f32 * TAU)).map(|a| side * a.x + up * a.y).collect()
        })
        .collect();
    for i in 0..last {
        for k in 0..sides {
            let l = (k + 1) % sides;
            let n = [rings[i][k], rings[i][l], rings[i + 1][l], rings[i + 1][k]];
            quad([line[i] + n[0] * t, line[i] + n[1] * t, line[i + 1] + n[2] * t, line[i + 1] + n[3] * t], n, emit);
        }
    }
    for k in 0..sides {
        let l = (k + 1) % sides;
        let (a, b) = (dir(0), dir(last));
        emit([line[0], line[0] + rings[0][l] * t, line[0] + rings[0][k] * t], [-a; 3], 0);
        emit([line[last], line[last] + rings[last][k] * t, line[last] + rings[last][l] * t], [b; 3], 0);
    }
}

/// A hanging cable between two points.
pub fn cable(a: Vec3, b: Vec3, sag: Vec3, color: u32) -> Vec<Vertex> {
    let c = (a + b) * 0.5 + sag;
    let line: Vec<Vec3> = (0..=10)
        .map(|i| {
            let k = i as f32 / 10.0;
            a.lerp(c, k).lerp(c.lerp(b, k), k)
        })
        .collect();
    let [_, r, g, bl] = color.to_be_bytes();
    let mut out = Vec::new();
    rope(&line, 0.035, 6, &mut |p, n, _| {
        for i in 0..3 {
            let m = n[i] * 127.0;
            out.push(Vertex { pos: p[i].into(), nrm: [m.x as i8, m.y as i8, m.z as i8, 0], col: [r, g, bl, 255], uv: [p[i].x, p[i].y] });
        }
    });
    out
}
