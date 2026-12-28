//! Work that takes more than a tool in one place: patches, springs, windings and tuning.
//! Finds the places on a part and builds the meshes that change while the finger moves.

use crate::bench::{crack, surface, Looks, Spot};
use crate::kit::{BRASS, CREAM, INK, MUSTARD, ROSE, SILVER, STEEL, TEAL};
use crate::mesh::Vertex;
use crate::model::Fault;
use crate::repair::Rng;
use glam::{vec3, Quat, Vec2, Vec3};
use std::f32::consts::TAU;

/// Every text of this module, so that tests can look for missing translations.
pub const TEXTS: &[&str] = &[HOLE, SLIPPED, UNWOUND, DETUNED];

const HOLE: &str = "Roll the patch flat over the hole, up to the corners";
const SLIPPED: &str = "Pull the end of the spring to its hook";
const UNWOUND: &str = "Circle around the coil to wind up the wire";
const DETUNED: &str = "Circle around the knob until the station comes in clearly";

pub fn hint(f: Fault) -> Option<&'static str> {
    match f {
        Fault::Hole => Some(HOLE),
        Fault::Slipped => Some(SLIPPED),
        Fault::Unwound => Some(UNWOUND),
        Fault::Detuned => Some(DETUNED),
        _ => None,
    }
}

/// Share of the work done by one circle of the finger, for the faults that are turned.
pub fn per_circle(f: Fault) -> Option<f32> {
    match f {
        Fault::Unwound => Some(0.22),
        Fault::Detuned => Some(0.3),
        _ => None,
    }
}

/// How much of a spring is stretched before it is pulled.
const SLACK: f32 = 0.4;
const COPPER: u32 = 0xF0955A;
const TURNS: f32 = 11.0;

/// Places to work on, or none if the fault is not one of these.
pub(crate) fn spots(fault: Fault, l: &Looks, dir: Vec3, rng: &mut Rng) -> Option<Vec<Spot>> {
    let middle = || surface(l, dir, 0.0, 0.0).unwrap_or((l.center + dir * l.radius * 0.5, dir));
    match fault {
        Fault::Hole => Some(patch_spots(l, dir, rng)),
        Fault::Slipped => {
            let line = crack(l, dir, rng);
            let (from, to) = (line[0].a, line[line.len() - 1].b);
            let normal = line[0].normal;
            let long = from.distance(to);
            // Neither lost on a big plate nor longer than a hand can see.
            let to = from + (to - from) * (1.3 / long.max(1e-3)).min(1.0);
            Some(vec![Spot { a: from.lerp(to, SLACK), b: to, normal, size: (long * 0.09).clamp(0.055, 0.08) }])
        }
        Fault::Unwound => {
            let (a, _) = middle();
            Some(vec![Spot { a, b: a, normal: dir, size: 0.2 }])
        }
        Fault::Detuned => {
            let (a, normal) = middle();
            Some(vec![Spot { a, b: a, normal, size: l.radius }])
        }
        _ => None,
    }
}

/// The middle and four corners of a square on a flat piece of the surface.
fn patch_spots(l: &Looks, dir: Vec3, rng: &mut Rng) -> Vec<Spot> {
    let mut half = (l.radius * 0.24).clamp(0.13, 0.3);
    // Near the middle at first. A tyre has something to patch only at the edge.
    let mut reach = 0.55;
    let mut any = None;
    for tries in 0..320 {
        if tries % 40 == 39 {
            half *= 0.85;
            reach = 0.9;
        }
        let Some((c, normal)) = surface(l, dir, rng.range(-reach, reach), rng.range(-reach, reach)) else { continue };
        if any.is_none_or(|(_, n): (Vec3, Vec3)| normal.dot(dir) > n.dot(dir)) {
            any = Some((c, normal));
        }
        let x = Vec3::Y.cross(normal).normalize_or(Vec3::X);
        let (x, y) = (Quat::from_axis_angle(normal, rng.range(-0.25, 0.25)) * x, normal);
        let up = y.cross(x);
        let k = half / l.radius;
        let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(u, v)| c + (x * u + up * v) * half);
        let flat = corners.iter().chain([&(c + x * half), &(c - x * half), &(c + up * half), &(c - up * half)]).all(|p| {
            let from = *p + dir * l.radius * 2.0;
            l.cpu.hit(from, -dir).is_some_and(|(_, q, n)| q.distance(*p) < 0.02 + k * 0.01 && n.dot(normal) > 0.95)
        });
        if flat {
            let spot = |a: Vec3| Spot { a, b: a, normal, size: half * 0.5 };
            return std::iter::once(c).chain(corners.map(|p| c.lerp(p, 0.72))).map(spot).collect();
        }
    }
    let c = l.center + dir * l.radius * 0.5;
    let (c, normal) = any.unwrap_or((c, dir));
    let x = Vec3::Y.cross(normal).normalize_or(Vec3::X) * half * 0.72;
    let y = normal.cross(x);
    [Vec3::ZERO, -x - y, x - y, x + y, y - x].map(|d| Spot { a: c + d, b: c + d, normal, size: half * 0.5 }).into()
}

/// Where the free end of a spring is now.
pub(crate) fn spring_end(s: &Spot, done: f32) -> Vec3 {
    s.a.lerp(s.b, done) + s.normal * (s.size + 0.03)
}

/// The changing mesh of one item, rebuilt only when something moved.
pub struct Overlay {
    pub item: usize,
    pub mesh: crate::gfx::MeshId,
    state: Vec<f32>,
}

impl Overlay {
    pub fn new(item: usize, mesh: crate::gfx::MeshId) -> Overlay {
        Overlay { item, mesh, state: vec![] }
    }

    /// The new mesh if the progress changed. `awake` tells whether it can be worked on now:
    /// under a closed cover a loose wire would poke through.
    pub(crate) fn refresh(&mut self, fault: Fault, l: &Looks, spots: &[Spot], done: &[f32], awake: bool) -> Option<Vec<Vertex>> {
        let state: Vec<f32> = done.iter().copied().chain([f32::from(awake)]).collect();
        if state == self.state {
            return None;
        }
        self.state = state;
        let mut out = vec![];
        match fault {
            Fault::Hole => patch(&mut out, spots, done),
            Fault::Slipped if awake => spring(&mut out, &spots[0], done[0]),
            Fault::Unwound => winding(&mut out, l, &spots[0], done[0], awake),
            Fault::Detuned if awake && done[0] < 1.0 => pips(&mut out, l, &spots[0], done[0]),
            _ => {}
        }
        Some(out)
    }
}

fn corner(p: Vec3, n: Vec3, c: u32) -> Vertex {
    let ([_, r, g, b], n) = (c.to_be_bytes(), n * 127.0);
    Vertex { pos: p.into(), nrm: [n.x as i8, n.y as i8, n.z as i8, 0], col: [r, g, b, 255], uv: [(p.x + p.z) * 0.42, p.y * 0.42] }
}

fn quad(out: &mut Vec<Vertex>, p: [Vec3; 4], n: [Vec3; 4], c: u32) {
    out.extend([0, 1, 2, 0, 2, 3].map(|i| corner(p[i], n[i], c)));
}

/// A round wire through all points.
fn wire(out: &mut Vec<Vertex>, p: &[Vec3], t: f32, c: u32) {
    const SIDES: usize = 6;
    let mut side = Vec3::ZERO;
    let rings: Vec<[Vec3; SIDES]> = (0..p.len())
        .map(|i| {
            let along = (p[(i + 1).min(p.len() - 1)] - p[i.saturating_sub(1)]).normalize_or(Vec3::X);
            // Carried on from ring to ring, or the wire would be twisted.
            side = (side - along * side.dot(along)).try_normalize().unwrap_or(along.any_orthonormal_vector());
            let up = along.cross(side);
            std::array::from_fn(|k| { let d = Vec2::from_angle(k as f32 / SIDES as f32 * TAU); side * d.x + up * d.y })
        })
        .collect();
    for i in 1..p.len() {
        let (a, b) = (&rings[i - 1], &rings[i]);
        for k in 0..SIDES {
            let j = (k + 1) % SIDES;
            quad(out, [p[i - 1] + a[k] * t, p[i - 1] + a[j] * t, p[i] + b[j] * t, p[i] + b[k] * t], [a[k], a[j], b[j], b[k]], c);
        }
    }
    for (i, turn) in [(0, true), (p.len() - 1, false)] {
        let r = &rings[i];
        let n = r[0].cross(r[1]).normalize_or(Vec3::Z) * if turn { -1.0 } else { 1.0 };
        for k in 1..SIDES - 1 {
            let (a, b) = if turn { (k + 1, k) } else { (k, k + 1) };
            out.extend([0, a, b].map(|k| corner(p[i] + r[k] * t, n, c)));
        }
    }
}

/// A post with a round head, standing on the surface.
fn post(out: &mut Vec<Vertex>, at: Vec3, n: Vec3, high: f32, r: f32) {
    wire(out, &[at - n * 0.01, at + n * high], r * 0.6, STEEL);
    wire(out, &[at + n * high, at + n * (high + r * 0.7)], r, BRASS);
}

fn patch(out: &mut Vec<Vertex>, s: &[Spot], done: &[f32]) {
    let (c, n) = (s[0].a, s[0].normal);
    let (x, y) = ((s[2].a - s[1].a) / 1.44, (s[4].a - s[1].a) / 1.44);
    let begun = done.iter().any(|d| *d > 0.0);
    if !done.iter().all(|d| *d >= 1.0) {
        // The hole with its frayed border.
        for (size, lift, color, sides) in [(0.74, 0.008, 0x8A6552, 17), (0.56, 0.014, INK, 13)] {
            let at = |i: usize| {
                let a = i as f32 / sides as f32 * TAU;
                let r = size * (0.86 + 0.15 * (a * 3.0 + 1.0).sin() + if i.is_multiple_of(2) { 0.1 } else { -0.06 });
                c + (x * a.cos() + y * a.sin()) * r + n * lift
            };
            for i in 0..sides {
                out.extend([c + n * lift, at(i), at((i + 1) % sides)].map(|p| corner(p, n, color)));
            }
        }
    }
    if !begun {
        return;
    }
    const N: i32 = 8;
    let size = x.length();
    let at = |i: i32, j: i32| {
        let (u, v) = (i as f32 / N as f32 * 2.0 - 1.0, j as f32 / N as f32 * 2.0 - 1.0);
        let mut lift = (1.0 - done[0]) * 0.16 * (1.0 - u * u) * (1.0 - v * v);
        for (k, (a, b)) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].into_iter().enumerate() {
            let w = ((u * a + v * b) * 0.5).max(0.0);
            lift += w * w * (1.0 - done[k + 1]) * 0.85;
        }
        c + x * u + y * v + n * (0.022 + lift * size)
    };
    let normal = |i: i32, j: i32| {
        let (a, b) = ((i - 1).max(0), (i + 1).min(N));
        let (d, e) = ((j - 1).max(0), (j + 1).min(N));
        (at(b, j) - at(a, j)).cross(at(i, e) - at(i, d)).normalize_or(n)
    };
    for i in 0..N {
        for j in 0..N {
            let q = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
            let (p, m) = (q.map(|q| at(q.0, q.1)), q.map(|q| normal(q.0, q.1)));
            let check = (i / 2 + j / 2) % 2 == 0;
            quad(out, p, m, if check { TEAL } else { 0x57ACA2 });
            // The back of it shows below a corner that stands up.
            quad(out, [p[3], p[2], p[1], p[0]], [-m[3], -m[2], -m[1], -m[0]], CREAM);
        }
    }
    // Stitches along the border.
    for k in 0..N {
        for (a, b) in [((k, 0), (0, 1)), ((k, N), (0, -1)), ((0, k), (1, 0)), ((N, k), (-1, 0))] {
            let next = if b.0 == 0 { (a.0 + 1, a.1) } else { (a.0, a.1 + 1) };
            let inside = |p: (i32, i32)| at(p.0, p.1).lerp(at(p.0 + b.0, p.1 + b.1), 0.55) + normal(p.0, p.1) * 0.008;
            let (p, q) = (inside(a), inside(next));
            wire(out, &[p.lerp(q, 0.2), p.lerp(q, 0.75)], size * 0.03, CREAM);
        }
    }
}

fn spring(out: &mut Vec<Vertex>, s: &Spot, done: f32) {
    let n = s.normal;
    let high = s.size + 0.03;
    let anchor = s.a - (s.b - s.a) * (SLACK / (1.0 - SLACK));
    let (from, to) = (anchor + n * high, spring_end(s, done));
    let along = (to - from).normalize_or(Vec3::X);
    let side = along.cross(n).normalize_or(Vec3::Y);
    let up = side.cross(along);
    post(out, anchor, n, high, s.size * 0.55);
    post(out, s.b, n, high, s.size * 0.55);
    let (turns, lead) = (9.0, 0.12);
    let count = 90;
    let mut p = vec![from];
    p.extend((0..=count).map(|i| {
        let k = i as f32 / count as f32;
        let d = Vec2::from_angle(k * turns * TAU + TAU * 0.25);
        // Thinner towards both ends and while it is pulled.
        let r = s.size * (1.0 - 0.3 * done) * (k * 8.0).min((1.0 - k) * 8.0).min(1.0);
        from.lerp(to, lead + k * (1.0 - 2.0 * lead)) + (side * d.x + up * d.y) * r
    }));
    p.push(to);
    wire(out, &p, s.size * 0.2, if done >= 1.0 { SILVER } else { 0xE9EEF0 });
    // The eye at its free end.
    let r = s.size * 0.75;
    let eye: Vec<Vec3> = (0..=12).map(|i| { let d = Vec2::from_angle(i as f32 / 12.0 * TAU + TAU * 0.5); to + (along * d.x + side * d.y) * r }).collect();
    wire(out, &eye, s.size * 0.22, if done >= 1.0 { BRASS } else { ROSE });
}

/// Axis, half length and radius of a part that is a rod.
fn rod(l: &Looks, s: &Spot) -> (Vec3, f32, f32) {
    let size = l.cpu.solid.iter().fold(Vec3::ZERO, |m, v| m.max((Vec3::from(v.pos) - l.center).abs()));
    let axis = if size.x >= size.y && size.x >= size.z { Vec3::X } else if size.y >= size.z { Vec3::Y } else { Vec3::Z };
    let out = s.a - l.center;
    (axis, size.dot(axis), (out - axis * out.dot(axis)).length())
}

fn winding(out: &mut Vec<Vertex>, l: &Looks, s: &Spot, done: f32, loose: bool) {
    let (axis, half, radius) = rod(l, s);
    let half = half * 0.62;
    let t = half / TURNS * 0.8;
    let (x, y) = (s.normal, axis.cross(s.normal));
    let r = radius + t * 0.7;
    let at = |k: f32| { let d = Vec2::from_angle(k * TURNS * TAU); l.center + axis * half * (k * 2.0 - 1.0) + (x * d.x + y * d.y) * r };
    let n = (TURNS * 14.0 * done).ceil() as usize;
    let mut p: Vec<Vec3> = (0..=n).map(|i| at((i as f32 / (TURNS * 14.0)).min(done))).collect();
    if done < 1.0 && loose {
        // The rest hangs loose in wide loops before the coil.
        let start = p[p.len() - 1];
        let left = 1.0 - done;
        let front = l.center + x * (radius + 0.1) + axis * half * (done * 2.0 - 1.0);
        let count = 60;
        p.extend((1..=count).map(|i| {
            let k = i as f32 / count as f32;
            let a = k * 5.0 * TAU * (0.4 + 0.6 * left) + done * 9.0;
            let wide = (0.1 + 0.2 * left) * (0.7 + 0.3 * (k * 7.0).sin());
            let loose = front + axis * (a.cos() * wide + k * 0.34 * left) + y * (a.sin() * wide - k * 0.22) + x * (0.05 + 0.05 * (a * 0.7).sin());
            start.lerp(loose, (k * 7.0).min(1.0))
        }));
    }
    wire(out, &p, t, COPPER);
}

fn pips(out: &mut Vec<Vertex>, l: &Looks, s: &Spot, done: f32) {
    const N: usize = 13;
    let x = Vec3::Y.cross(s.normal).normalize_or(Vec3::X);
    let up = s.normal.cross(x);
    for i in 0..N {
        let k = i as f32 / (N - 1) as f32;
        // Like a scale around a knob, open at the bottom.
        let d = Vec2::from_angle((222.0 - 264.0 * k).to_radians());
        let c = l.center + (x * d.x + up * d.y) * l.radius * 1.32;
        let on = done > 0.0 && k <= done;
        let r = if on { 0.036 } else { 0.022 };
        wire(out, &[c, c + s.normal * 0.06], r, if on { MUSTARD } else { CREAM });
    }
}

/// Moves the needle of a radio away from its station.
pub fn off_station(done: f32) -> Vec3 {
    vec3((1.0 - done) * 0.5 * (1.0 + 0.1 * (done * 40.0).sin()), 0.0, 0.0)
}
