//! The place around every object: a picture painted onto its table and things that lie about.
//! Nothing here can be touched, it only makes a level easy to remember.

use crate::kit::*;
use crate::theme::{blend, REACH, TABLE};
use glam::{vec2, Vec2};
use std::f32::consts::{PI, TAU};

/// Where a thing lies: left and right behind the object, then at the edges beside it, from the back to the front.
pub const PLACES: usize = 6;

pub struct Scene {
    /// Middle, light and dark colour of the table, unless the player chose a mood.
    pub table: Option<[u32; 3]>,
    paint: fn(&mut Art),
    things: fn() -> [Vec<Shape>; PLACES],
}

pub fn of(id: &str) -> Option<Scene> {
    let s = |table, paint, things| Some(Scene { table, paint, things });
    match id {
        "lantern" => s(None, trail_map, camping),
        "clock" => s(None, bedside_rug, breakfast),
        "player" => s(Some([0x8FB9A6, 0xB4D3BB, 0x5F9490]), chalk, tapes),
        "tram" => s(None, town, houses),
        "camera" => s(None, footprints, photos),
        "console" => s(Some([0x9A6BA8, 0xBC8CC0, 0x6F4A8C]), maze, games),
        "radio" => s(None, stars, evening),
        "musicbox" => s(Some([0xDC9AA2, 0xF0BEBB, 0xB86F84]), melody, dressing_table),
        "watch" => s(Some([0xD9A566, 0xEDC68C, 0xA9704C]), compass_rose, journey),
        "phone" => s(None, metro, errands),
        "telephone" => s(Some([0xC98B72, 0xE0AA8A, 0x9C5F58]), lace, parlour),
        "projector" => s(Some([0x7A4468, 0x98587E, 0x4E2C52]), carpet, cinema),
        "snowglobe" => s(None, pond, presents),
        "nutcracker" => s(Some([0x4F8A70, 0x74A886, 0x2F6458]), ballroom, feast),
        "headlamp" => s(Some([0x55648C, 0x7283AC, 0x39456A]), night_road, night_drive),
        "stove" => s(Some([0xB9CAD8, 0xD8E4EA, 0x8DA4BC]), snowflakes, tea_time),
        "wheel" => s(Some([0xDDB27C, 0xF0CF9A, 0xB88758]), desert, roadside),
        _ => None,
    }
}

impl Scene {
    /// Colour and opacity of the painted picture, as large as the table.
    pub fn picture(&self) -> Vec<[u8; 4]> {
        let mut px = vec![[0; 4]; TABLE * TABLE];
        let threads = std::thread::available_parallelism().map_or(2, |n| n.get()).min(6);
        // Narrow bands, because most of the painting is in the middle.
        let rows = TABLE.div_ceil(threads * 4);
        let bands = std::sync::Mutex::new(px.chunks_mut(rows * TABLE).enumerate());
        std::thread::scope(|s| {
            for _ in 0..threads {
                s.spawn(|| loop {
                    let next = bands.lock().unwrap().next();
                    let Some((i, px)) = next else { break };
                    (self.paint)(&mut Art { top: i * rows, cover: vec![0.0; px.len()], px });
                });
            }
        });
        px
    }

    pub fn things(&self) -> [Vec<Shape>; PLACES] {
        (self.things)()
    }
}

/// A picture on the table. X goes to the right and Y towards the player.
/// Behind the object is about (0, -2), a tall screen shows X from -2.2 to 2.2.
/// Every thread paints a band of it.
pub struct Art<'a> {
    px: &'a mut [[u8; 4]],
    top: usize,
    /// Work space for lines.
    cover: Vec<f32>,
}

const UNIT: f32 = TABLE as f32 / (2.0 * REACH);

/// Painted by hand: borders waver a little.
fn waver(p: Vec2) -> Vec2 {
    p + vec2((p.y * 5.1).sin() + (p.y * 2.3 + 1.0).sin(), (p.x * 4.7).sin() + (p.x * 2.1 + 2.0).sin()) * 0.012
}

impl Art<'_> {
    /// The cells between two corners which are in this band: rows and columns.
    fn cells(&self, lo: Vec2, hi: Vec2) -> (std::ops::Range<usize>, std::ops::Range<usize>) {
        let cell = |v: f32| ((v + REACH) * UNIT).clamp(0.0, TABLE as f32) as usize;
        let end = self.top + self.px.len() / TABLE;
        ((cell(lo.y - 0.05).max(self.top))..(cell(hi.y + 0.05) + 1).min(end), cell(lo.x - 0.05)..(cell(hi.x + 0.05) + 1).min(TABLE))
    }

    fn blend(v: &mut [u8; 4], [r, g, b]: [u8; 3], k: f32) {
        let below = v[3] as f32 / 255.0;
        let all = k + below * (1.0 - k);
        for (v, c) in v.iter_mut().zip([r, g, b]) {
            *v = ((c as f32 * k + *v as f32 * below * (1.0 - k)) / all) as u8;
        }
        v[3] = (all * 255.0) as u8;
    }

    /// Paints where `inside` is above zero, it tells the distance to the border.
    fn mark(&mut self, lo: Vec2, hi: Vec2, color: u32, alpha: f32, inside: impl Fn(Vec2) -> f32) {
        let [_, r, g, b] = color.to_be_bytes();
        let (rows, columns) = self.cells(lo, hi);
        for y in rows {
            for x in columns.clone() {
                let p = vec2(x as f32 + 0.5, y as f32 + 0.5) / UNIT - REACH;
                let k = alpha * (inside(waver(p)) * UNIT + 0.5).clamp(0.0, 1.0);
                if k > 0.0 {
                    Self::blend(&mut self.px[(y - self.top) * TABLE + x], [r, g, b], k);
                }
            }
        }
    }

    fn disc(&mut self, c: Vec2, r: f32, color: u32, a: f32) {
        self.mark(c - r, c + r, color, a, |p| r - p.distance(c));
    }

    fn ring(&mut self, c: Vec2, r: f32, w: f32, color: u32, a: f32) {
        self.mark(c - r - w, c + r + w, color, a, |p| w * 0.5 - (p.distance(c) - r).abs());
    }

    fn oval(&mut self, c: Vec2, r: Vec2, turn: f32, color: u32, a: f32) {
        let d = Vec2::from_angle(-turn);
        self.mark(c - r.max_element(), c + r.max_element(), color, a, |p| (1.0 - (d.rotate(p - c) / r).length()) * r.min_element());
    }

    fn line(&mut self, points: &[Vec2], w: f32, color: u32, a: f32) {
        let [_, r, g, b] = color.to_be_bytes();
        // First where the line is, then the paint: bends must not be painted twice.
        for s in points.windows(2) {
            let (rows, columns) = self.cells(s[0].min(s[1]) - w * 0.5, s[0].max(s[1]) + w * 0.5);
            for y in rows {
                for x in columns.clone() {
                    let p = vec2(x as f32 + 0.5, y as f32 + 0.5) / UNIT - REACH;
                    let k = ((w * 0.5 - near(waver(p), s[0], s[1])) * UNIT + 0.5).clamp(0.0, 1.0);
                    let c = &mut self.cover[(y - self.top) * TABLE + x];
                    *c = c.max(k);
                }
            }
        }
        for s in points.windows(2) {
            let (rows, columns) = self.cells(s[0].min(s[1]) - w * 0.5, s[0].max(s[1]) + w * 0.5);
            for y in rows {
                for x in columns.clone() {
                    let i = (y - self.top) * TABLE + x;
                    let k = std::mem::take(&mut self.cover[i]) * a;
                    if k > 0.0 {
                        Self::blend(&mut self.px[i], [r, g, b], k);
                    }
                }
            }
        }
    }

    /// Short pieces along a line.
    fn dashes(&mut self, points: &[Vec2], w: f32, long: f32, gap: f32, color: u32, a: f32) {
        let mut way = 0.0;
        for s in points.windows(2) {
            let (len, dir) = (s[0].distance(s[1]), (s[1] - s[0]).normalize_or_zero());
            let mut at = -(way % (long + gap));
            while at < len {
                let (from, to) = (at.max(0.0), (at + long).min(len));
                if to > from {
                    self.line(&[s[0] + dir * from, s[0] + dir * to], w, color, a);
                }
                at += long + gap;
            }
            way += len;
        }
    }

    fn slab(&mut self, c: Vec2, size: Vec2, round: f32, turn: f32, color: u32, a: f32) {
        let (d, h) = (Vec2::from_angle(-turn), size * 0.5);
        let r = h.length();
        self.mark(c - r, c + r, color, a, |p| {
            let q = d.rotate(p - c).abs() - h + round;
            round - q.max(Vec2::ZERO).length() - q.max_element().min(0.0)
        });
    }

    /// `n` points between two radii; two points make a lens.
    fn star(&mut self, c: Vec2, (r1, r0): (f32, f32), n: usize, turn: f32, color: u32, a: f32) {
        let half = PI / n as f32;
        let (tip, dent) = (vec2(r1, 0.0), Vec2::from_angle(half) * r0);
        let out = (tip - dent).perp().normalize();
        let out = if out.dot(tip) < 0.0 { -out } else { out };
        self.mark(c - r1, c + r1, color, a, |p| {
            let d = p - c;
            let angle = ((d.to_angle() - turn + half).rem_euclid(2.0 * half) - half).abs();
            (tip - Vec2::from_angle(angle) * d.length()).dot(out)
        });
    }
}

fn near(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let d = b - a;
    p.distance(a + d * ((p - a).dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0))
}

/// A smooth line through all points.
fn curve(p: &[(f32, f32)]) -> Vec<Vec2> {
    let get = |i: isize| Vec2::from(p[i.clamp(0, p.len() as isize - 1) as usize]);
    let mut out = vec![];
    for i in 0..p.len() as isize - 1 {
        let (a, b, c, d) = (get(i - 1), get(i), get(i + 1), get(i + 2));
        out.extend((0..8).map(|k| k as f32 / 8.0).map(|k| 0.5 * (2.0 * b + (c - a) * k + (2.0 * a - 5.0 * b + 4.0 * c - d) * k * k + (3.0 * b - a - 3.0 * c + d) * k * k * k)));
    }
    out.push(get(p.len() as isize - 1));
    out
}

fn round(c: Vec2, r: f32, from: f32, to: f32) -> Vec<Vec2> {
    (0..=24).map(|i| c + Vec2::from_angle(from + (to - from) * i as f32 / 24.0) * r).collect()
}

fn chance(i: usize, k: usize) -> f32 {
    let v = ((i as f32 + 1.7) * 12.9898 + k as f32 * 78.233).sin() * 43758.547;
    v - v.floor()
}

// Pictures

fn trail_map(a: &mut Art<'_>) {
    // An old map, unfolded below everything.
    a.slab(vec2(0.1, -0.5), vec2(8.6, 8.6), 0.1, -0.06, 0x8A5A3C, 0.35);
    a.slab(vec2(0.0, -0.6), vec2(8.6, 8.6), 0.1, -0.06, 0xF2DDAE, 0.9);
    for (c, n) in [(vec2(-1.7, -3.0), 5), (vec2(2.6, 1.3), 4), (vec2(-3.2, 2.0), 4)] {
        for i in 1..=n {
            a.mark(c - 2.4, c + 2.4, 0xB98B54, 0.6, |p| {
                let d = (p - c) * vec2(0.8, 1.0);
                0.022 - (d.length() - i as f32 * 0.36 - 0.12 * (d.to_angle() * 3.0 + c.x).sin()).abs()
            });
        }
    }
    let river = curve(&[(4.4, -4.6), (2.4, -3.2), (1.5, -1.6), (-0.3, -0.2), (-0.9, 1.6), (-2.6, 3.8)]);
    a.line(&river, 0.34, 0x7FB4B4, 0.85);
    for i in 0..26 {
        let c = vec2(1.0 + 3.0 * chance(i, 1), -4.4 + 2.4 * chance(i, 2));
        a.star(c, (0.26, 0.13), 3, -PI / 2.0, 0x7F9E63, 0.85);
    }
    a.dashes(&curve(&[(-3.8, -3.9), (-2.0, -1.5), (-1.4, 0.4), (0.4, 1.0), (1.6, 0.2), (2.0, -1.2)]), 0.09, 0.22, 0.16, 0xC9483F, 0.9);
    for d in [1.0, -1.0] {
        a.line(&[vec2(2.0 - 0.2, -1.2 - 0.2 * d), vec2(2.0 + 0.2, -1.2 + 0.2 * d)], 0.1, 0xC9483F, 0.95);
    }
    // Folds
    for x in [-1.45, 1.45] {
        a.line(&[vec2(x - 0.26, -4.9), vec2(x + 0.26, 3.7)], 0.05, 0xC79D66, 0.5);
    }
    a.line(&[vec2(-4.3, -0.34), vec2(4.3, -0.86)], 0.05, 0xC79D66, 0.5);
}

fn bedside_rug(a: &mut Art<'_>) {
    let c = vec2(0.0, -0.8);
    // Braided from old clothes.
    for (i, color) in [0x3F6E86, 0xF2E3C4, 0xE8AE3F, 0xF2E3C4, 0x5FA39B, 0xE2725B, 0xF2E3C4, 0x3F6E86, 0xE8AE3F].into_iter().enumerate() {
        a.disc(c, 3.7 - i as f32 * 0.4, color, 0.9);
        let r = 3.5 - i as f32 * 0.4;
        let n = (r * 22.0) as usize;
        for k in 0..n {
            let d = Vec2::from_angle(k as f32 / n as f32 * TAU);
            a.line(&[c + d * (r - 0.13), c + d.rotate(Vec2::from_angle(0.12 / r)) * (r + 0.13)], 0.035, 0x2F4258, 0.25);
        }
    }
    for i in 0..70 {
        let d = Vec2::from_angle(i as f32 / 70.0 * TAU);
        a.line(&[c + d * 3.7, c + d * 3.95], 0.06, 0xF2E3C4, 0.9);
    }
}

fn chalk(a: &mut Art<'_>) {
    let white = 0xFFFDF2;
    // Hopscotch
    let (o, d) = (vec2(-1.55, 1.7), Vec2::from_angle(-1.42));
    let mut boxes = vec![];
    for (i, n) in [1, 1, 2, 1, 2, 1].into_iter().enumerate() {
        for k in 0..n {
            let side = if n == 1 { 0.0 } else { k as f32 - 0.5 };
            boxes.push(o + d * i as f32 * 0.98 + d.perp() * side * 1.0);
        }
    }
    for (i, c) in boxes.iter().enumerate() {
        a.slab(*c, Vec2::splat(0.92), 0.05, 0.15, [0xF3A6A0, 0xF4D27A, 0x9ED2E0][i % 3], 0.6);
        let corner = |x: f32, y: f32| *c + Vec2::from_angle(0.15).rotate(vec2(x, y)) * 0.47;
        a.line(&[corner(-1.0, -1.0), corner(1.0, -1.0), corner(1.0, 1.0), corner(-1.0, 1.0), corner(-1.0, -1.0)], 0.07, white, 0.85);
        a.star(*c, (0.24, 0.1), 4 + i % 3, i as f32, white, 0.75);
    }
    let sun = vec2(2.0, -3.2);
    a.disc(sun, 0.62, 0xF7CF5E, 0.8);
    a.ring(sun, 0.64, 0.07, white, 0.8);
    for i in 0..12 {
        let r = Vec2::from_angle(i as f32 * TAU / 12.0);
        a.line(&[sun + r * 0.85, sun + r * (1.1 + 0.2 * (i % 2) as f32)], 0.08, 0xF7CF5E, 0.85);
    }
    for (i, color) in [0xE98B80, 0xF4D27A, 0x9BD3A8, 0x8FC4E8].into_iter().enumerate() {
        a.line(&round(vec2(2.4, 1.9), 2.2 - i as f32 * 0.2, PI, TAU), 0.17, color, 0.75);
    }
    for (x, y) in [(-3.6, -2.6), (4.2, -1.6), (-4.4, 1.2)] {
        for i in 0..5 {
            a.disc(vec2(x, y) + Vec2::from_angle(i as f32 * TAU / 5.0) * 0.32, 0.22, 0xF3B6CC, 0.75);
        }
        a.disc(vec2(x, y), 0.17, 0xF7CF5E, 0.9);
    }
}

fn town(a: &mut Art<'_>) {
    // A mat to play on, with streets for the tram.
    let road = curve(&[(-9.0, -2.7), (-3.0, -2.9), (0.0, -3.3), (3.0, -2.8), (9.0, -3.1)]);
    a.line(&road, 1.25, 0xF0E4C6, 0.8);
    a.line(&road, 1.05, 0x7D8590, 0.92);
    a.dashes(&road, 0.07, 0.3, 0.25, 0xFFF8EA, 0.9);
    let c = vec2(0.0, 0.1);
    let track: Vec<Vec2> = (0..=60).map(|i| Vec2::from_angle(i as f32 / 60.0 * TAU)).map(|d| c + vec2(d.x.abs().powf(0.7) * d.x.signum() * 1.85, d.y.abs().powf(0.7) * d.y.signum() * 1.75)).collect();
    a.line(&track, 0.72, 0xE2C793, 0.95);
    for (i, s) in track.windows(2).enumerate() {
        if i.is_multiple_of(2) {
            let n = (s[1] - s[0]).perp().normalize_or_zero() * 0.27;
            a.line(&[s[0] - n, s[0] + n], 0.1, 0x8A5A44, 0.95);
        }
    }
    for side in [-0.15, 0.15] {
        let rail: Vec<Vec2> = track.iter().map(|p| *p + (*p - c).normalize_or_zero() * side).collect();
        a.line(&rail, 0.06, 0x5B6470, 1.0);
    }
    for i in 0..5 {
        a.slab(vec2(-0.62 + i as f32 * 0.3, -3.22), vec2(0.16, 0.9), 0.02, 0.05, 0xFFF8EA, 0.95);
    }
    a.oval(vec2(3.6, 0.2), vec2(1.2, 0.8), 0.3, 0xF4E6B8, 0.9);
    a.oval(vec2(3.6, 0.2), vec2(1.05, 0.66), 0.3, 0x7FC0D0, 0.95);
    for i in 0..40 {
        let p = vec2(-8.0 + 16.0 * chance(i, 1), -7.0 + 14.0 * chance(i, 2));
        if (p.y + 3.0).abs() > 0.9 && ((p - c) / 2.2).length() > 1.15 && p.distance(vec2(3.6, 0.2)) > 1.4 {
            a.disc(p, 0.09, [0xFFF3C0, 0xF3B6CC, 0xFFFFFF][i % 3], 0.9);
        }
    }
}

fn footprints(a: &mut Art<'_>) {
    // Somebody walked through fresh snow, and a bird crossed the way.
    let way = curve(&[(-3.4, 4.2), (-1.9, 2.4), (-1.5, 0.4), (-1.9, -1.6), (-0.8, -3.4), (1.2, -4.6), (4.0, -5.6)]);
    for (i, s) in way.windows(2).enumerate().filter(|(i, _)| i.is_multiple_of(2)) {
        let d = (s[1] - s[0]).normalize_or_zero();
        let p = s[0] + d.perp() * if i.is_multiple_of(4) { 0.24 } else { -0.24 };
        let turn = d.to_angle();
        for (shift, color, k) in [(0.05, 0xFFFFFF, 0.8), (0.0, 0x8AA2D2, 0.85)] {
            a.oval(p + d * 0.13 + shift, vec2(0.24, 0.13), turn, color, k);
            a.oval(p - d * 0.2 + shift, vec2(0.13, 0.1), turn, color, k);
        }
    }
    let bird = curve(&[(4.0, 2.0), (2.1, 0.7), (1.5, -1.0), (2.1, -2.8), (3.2, -4.0)]);
    for (i, s) in bird.windows(2).enumerate() {
        let d = (s[1] - s[0]).normalize_or_zero();
        let p = s[0] + d.perp() * if i.is_multiple_of(2) { 0.09 } else { -0.09 };
        for t in [-0.6, 0.0, 0.6] {
            a.line(&[p, p + Vec2::from_angle(t).rotate(d) * 0.19], 0.045, 0x7F95C6, 0.8);
        }
    }
    for (x, y, r) in [(-3.6, -2.6, 1.0), (3.6, 0.0, 0.9), (0.4, 2.9, 0.7), (-0.2, -6.0, 1.2)] {
        a.oval(vec2(x, y + 0.12), vec2(r * 1.5, r * 0.6), 0.1, 0xA9BCE4, 0.4);
        a.oval(vec2(x, y), vec2(r * 1.4, r * 0.5), 0.1, 0xFFFFFF, 0.7);
    }
}

/// Rows of `#` and other signs as squares.
fn pixels(a: &mut Art<'_>, at: Vec2, unit: f32, rows: &[&str], color: impl Fn(char) -> u32, alpha: f32) {
    for (y, row) in rows.iter().enumerate() {
        for (x, c) in row.chars().enumerate().filter(|c| c.1 != ' ') {
            let p = at + vec2(x as f32 + 0.5, y as f32 + 0.5) * unit;
            let h = unit * 0.5;
            a.mark(p - h, p + h, color(c), alpha, |q| h * 1.02 - (q - p).abs().max_element());
        }
    }
}

fn maze(a: &mut Art<'_>) {
    let blue = 0x4FD0D8;
    for i in 0..17 {
        let v = -8.0 + i as f32;
        a.line(&[vec2(v, -9.0), vec2(v, 9.0)], 0.03, 0xE9B8F0, 0.25);
        a.line(&[vec2(-9.0, v), vec2(9.0, v)], 0.03, 0xE9B8F0, 0.25);
    }
    // Corridors with dots, like in an old arcade.
    let halls: [&[(f32, f32)]; 5] = [
        &[(-2.0, -4.4), (-2.0, -2.0), (-4.0, -2.0), (-4.0, 1.0), (-1.9, 1.0), (-1.9, 2.6)],
        &[(2.0, -4.4), (2.0, -1.0), (4.2, -1.0), (4.2, 1.6), (1.9, 1.6)], &[(-1.0, -3.0), (1.0, -3.0), (1.0, -1.2)], &[(-6.4, -4.0), (-6.4, 3.0)], &[(6.4, -4.0), (6.4, 3.0)],
    ];
    for h in halls {
        let p: Vec<Vec2> = h.iter().map(|p| vec2(p.0, p.1)).collect();
        a.line(&p, 0.34, blue, 0.85);
        a.line(&p, 0.2, 0x4B2F6E, 0.95);
    }
    for i in 0..13 {
        a.disc(vec2(-1.45, -4.3 + i as f32 * 0.42), 0.075, 0xFFE08A, 0.95);
        a.disc(vec2(1.5, -4.3 + i as f32 * 0.42), 0.075, 0xFFE08A, 0.95);
    }
    let ghost = ["  ####  ", " ###### ", "#oo##oo#", "#ok##ok#", "########", "########", "## ## ##"];
    let paint = |main: u32| move |c: char| match c { 'o' => 0xFFFFFF, 'k' => 0x2B2833, 'g' => 0x5BBE7A, _ => main };
    pixels(a, vec2(-0.55, -4.75), 0.14, &ghost, paint(0xF3708A), 0.95);
    pixels(a, vec2(0.6, 1.55), 0.13, &ghost, paint(0x59C8D8), 0.8);
    pixels(a, vec2(-4.0, -4.6), 0.17, &ghost, paint(0xF2A24E), 0.9);
    let heart = [" ## ## ", "#######", "#######", " ##### ", "  ###  ", "   #   "];
    for (x, y) in [(-1.9, -0.9), (1.75, 0.1), (3.6, -3.8)] {
        pixels(a, vec2(x - 0.1, y), 0.1, &heart, paint(0xF3708A), 0.95);
    }
}

fn stars(a: &mut Art<'_>) {
    let gold = 0xF4DE9A;
    let c = vec2(0.0, -0.9);
    // A chart of the sky
    for r in [1.7, 2.7, 3.7] {
        a.ring(c, r, 0.04, 0xA9B6E8, 0.6);
    }
    a.ring(c, 4.1, 0.1, gold, 0.75);
    a.ring(c, 4.35, 0.04, gold, 0.7);
    for i in 0..48 {
        let d = Vec2::from_angle(i as f32 / 48.0 * TAU);
        a.line(&[c + d * 4.1, c + d * if i % 4 == 0 { 3.8 } else { 3.95 }], 0.05, gold, 0.75);
        if i % 8 == 0 {
            a.line(&[c + d * 1.7, c + d * 3.7], 0.03, 0xA9B6E8, 0.45);
        }
    }
    let bear = [(-2.0, -3.9), (-1.35, -3.6), (-0.85, -3.25), (-0.35, -2.8), (0.55, -2.95), (0.75, -2.2), (-0.15, -2.05), (-0.35, -2.8)];
    let swan = [(1.9, 1.6), (1.65, 0.7), (1.45, -0.2), (1.3, -1.0)];
    let wing = [(0.8, 0.9), (1.65, 0.7), (2.4, 0.2)];
    let crown = [(-2.0, -0.4), (-1.75, 0.3), (-1.85, 1.0), (-1.4, 1.5), (-0.8, 1.55)];
    for s in [&bear[..], &swan, &wing, &crown] {
        let p: Vec<Vec2> = s.iter().map(|p| vec2(p.0, p.1)).collect();
        a.line(&p, 0.045, 0xD5DCF8, 0.8);
        p.iter().enumerate().for_each(|(i, p)| a.star(*p, (0.2 + 0.07 * (i % 3) as f32, 0.07), 4, 0.0, 0xFFF6D6, 1.0));
    }
    for i in 0..90 {
        let p = vec2(chance(i, 1), chance(i, 2)) * 17.0 - 8.5;
        a.disc(p, 0.03 + 0.04 * chance(i, 3), 0xFFF6D6, 0.9);
    }
    let moon = vec2(1.75, -3.55);
    a.disc(moon, 0.85, gold, 0.18);
    a.mark(moon - 0.6, moon + 0.6, gold, 0.95, |p| (0.58 - p.distance(moon)).min(p.distance(moon + vec2(0.27, -0.16)) - 0.5));
}

fn melody(a: &mut Art<'_>) {
    let (cream, wine) = (0xFFF0DC, 0x8C3F5C);
    a.oval(vec2(0.0, -0.8), vec2(4.3, 4.2), 0.0, wine, 0.55);
    a.oval(vec2(0.0, -0.8), vec2(4.1, 4.0), 0.0, 0xF4CFC4, 0.85);
    // The song winds around the box.
    let way = |t: f32, side: f32| {
        let angle = -2.7 + t * 5.6;
        vec2(0.0, -0.8) + Vec2::from_angle(angle) * vec2(2.35, 2.75) * (1.0 + side * 0.09 + 0.06 * (t * 14.0).sin())
    };
    for l in 0..5 {
        let p: Vec<Vec2> = (0..=90).map(|i| way(i as f32 / 90.0, l as f32 - 2.0)).collect();
        a.line(&p, 0.035, wine, 0.75);
    }
    for i in 0..19 {
        let (t, high) = ((i as f32 + 0.7) / 19.6, [0.0, 1.0, -1.0, 0.5, -0.5, 1.5][i * 5 % 6]);
        let (p, out) = (way(t, high), (way(t, 2.0) - way(t, -2.0)).normalize_or_zero());
        let flip = if high > 0.4 { -1.0 } else { 1.0 };
        let stem = p + out.perp() * 0.13 * flip;
        a.line(&[stem, stem + out * 0.72 * flip], 0.06, wine, 0.95);
        a.oval(p, vec2(0.18, 0.13), out.to_angle() + 1.2, wine, 0.95);
        if i.is_multiple_of(3) {
            let tip = stem + out * 0.72 * flip;
            a.line(&[tip, tip + out.perp() * 0.24 - out * 0.22 * flip], 0.08, wine, 0.95);
        }
    }
    for i in 0..44 {
        let d = Vec2::from_angle(i as f32 / 44.0 * TAU);
        a.disc(vec2(0.0, -0.8) + d * vec2(4.2, 4.1), 0.2, cream, 0.9);
        a.disc(vec2(0.0, -0.8) + d * vec2(4.22, 4.12), 0.07, wine, 0.8);
    }
}

fn compass_rose(a: &mut Art<'_>) {
    let (c, ink) = (vec2(0.0, -0.9), 0x6E3F3A);
    // The sea and its shores on a globe-maker's sheet
    a.slab(vec2(0.0, -0.6), vec2(12.4, 9.6), 0.15, 0.03, 0xF3DDB0, 0.9);
    for i in 0..5 {
        let v = -4.4 + i as f32 * 2.2;
        a.line(&[vec2(-6.0, v - 0.18), vec2(6.0, v + 0.18)], 0.035, 0xB9976A, 0.55);
        a.line(&[vec2(v + 0.12, -5.2), vec2(v - 0.12, 4.0)], 0.035, 0xB9976A, 0.55);
    }
    for (x, y, r, p) in [(-3.9, -3.4, 1.5, 0.4), (3.9, -3.0, 1.7, 2.0), (-3.9, 2.2, 1.3, 4.0), (3.6, 2.6, 1.2, 1.0)] {
        let m = vec2(x, y);
        let land = move |q: Vec2| { let d = q - m; let w = d.to_angle(); r * (1.0 + 0.2 * (w * 3.0 + p).sin() + 0.1 * (w * 7.0 + p * 2.0).sin()) - d.length() };
        a.mark(m - r * 1.5, m + r * 1.5, 0x7FB0B4, 0.6, move |q| land(q) + 0.16);
        a.mark(m - r * 1.5, m + r * 1.5, 0xC9A760, 0.95, land);
    }
    a.ring(c, 2.55, 0.07, ink, 0.8);
    a.ring(c, 2.3, 0.04, ink, 0.7);
    for i in 0..72 {
        let d = Vec2::from_angle(i as f32 / 72.0 * TAU);
        a.line(&[c + d * 2.3, c + d * 2.55], if i % 6 == 0 { 0.09 } else { 0.035 }, ink, 0.75);
    }
    a.star(c, (1.95, 0.5), 4, PI / 4.0, 0x3F7F86, 0.85);
    a.star(c, (2.9, 0.62), 4, 0.0, 0xC9584A, 0.92);
    // One half of every point lies in the shade.
    for i in 0..4 {
        let d = Vec2::from_angle(i as f32 * PI / 2.0);
        for k in 0..12 {
            let t = k as f32 / 12.0;
            a.line(&[c + d * 2.85 * t, c + (d * 0.44 + d.perp() * 0.44) * t], 0.1, 0x8E3A3C, 0.3);
        }
    }
    a.dashes(&curve(&[(-4.2, -2.6), (-2.6, -4.0), (0.0, -4.6), (2.4, -4.1), (3.8, -2.6)]), 0.09, 0.24, 0.17, 0xC9483F, 0.9);
}

fn metro(a: &mut Art<'_>) {
    let white = 0xF8F6EE;
    a.slab(vec2(0.0, -0.5), vec2(12.0, 11.0), 0.3, 0.04, white, 0.62);
    a.line(&curve(&[(-9.0, 0.2), (-3.0, -0.8), (-0.4, 0.6), (2.8, 1.5), (9.0, 0.4)]), 0.6, 0x9CCBDD, 0.8);
    let p = |v: &[(f32, f32)]| v.iter().map(|p| vec2(p.0, p.1)).collect::<Vec<_>>();
    let lines = [
        (p(&[(-1.75, -6.0), (-1.75, -1.6), (-1.0, -0.4), (-1.0, 0.0), (-1.75, 1.0), (-1.75, 5.0)]), 0xD9534F),
        (p(&[(-6.0, -3.4), (-0.9, -3.4), (0.4, -4.2), (6.0, -4.2)]), 0x3F9490), (p(&[(1.7, -6.0), (1.7, -2.4), (1.95, -1.6), (1.95, 1.0), (1.2, 2.0), (1.2, 5.0)]), 0xE8AE3F),
        (p(&[(-6.0, 1.9), (-2.6, 1.9), (-1.4, 2.6), (6.0, 2.6)]), 0x6F62A8), (p(&[(3.6, -5.0), (3.6, -1.0), (4.4, 0.4), (4.4, 4.0)]), 0x5C9A62), (p(&[(-3.7, -5.0), (-3.7, 0.0), (-4.5, 1.0), (-4.5, 4.0)]), 0x4B86C2),
    ];
    for (l, color) in &lines {
        a.line(l, 0.23, *color, 0.95);
        for s in l.windows(2) {
            let n = (s[0].distance(s[1]) / 0.95) as usize;
            for k in 1..n {
                a.disc(s[0].lerp(s[1], k as f32 / n as f32), 0.085, white, 1.0);
            }
        }
    }
    for (x, y) in [(-1.75, -3.4), (1.7, -4.2), (-1.65, 2.45), (1.2, 2.6), (3.6, -4.2), (-3.7, -3.4)] {
        a.disc(vec2(x, y), 0.3, 0x2F3B4C, 0.95);
        a.disc(vec2(x, y), 0.2, white, 1.0);
    }
}

fn lace(a: &mut Art<'_>) {
    let (c, white) = (vec2(0.0, -0.9), 0xFFF9EE);
    // A crocheted cloth
    a.disc(c + 0.08, 3.25, 0x6E3A3E, 0.3);
    a.disc(c, 2.95, white, 0.9);
    for i in 0..28 {
        let d = Vec2::from_angle(i as f32 / 28.0 * TAU);
        a.disc(c + d * 3.05, 0.34, white, 0.9);
        a.disc(c + d * 3.08, 0.15, 0xC98B72, 0.75);
    }
    for (r, n, big) in [(2.55, 40, 0.1), (2.0, 24, 0.17), (1.35, 16, 0.15)] {
        for i in 0..n {
            let d = Vec2::from_angle((i as f32 + 0.5) / n as f32 * TAU);
            a.disc(c + d * r, big, 0xC98B72, 0.65);
        }
        a.ring(c, r + 0.27, 0.05, 0xDDB9A0, 0.8);
    }
    a.star(c, (1.0, 0.45), 8, 0.0, 0xD98F86, 0.7);
    // Roses on the tablecloth around it
    for i in 0..26 {
        let p = vec2(chance(i, 1), chance(i, 2)) * 16.0 - 8.0;
        if p.distance(c) > 4.0 {
            let turn = chance(i, 3) * TAU;
            for s in [0.4, 2.6] {
                let d = Vec2::from_angle(turn + s);
                a.oval(p + d * 0.4, vec2(0.28, 0.12), turn + s, 0x6F9468, 0.85);
            }
            a.disc(p, 0.3, 0xB94A55, 0.9);
            a.ring(p, 0.17, 0.05, 0xE79A94, 0.9);
            a.disc(p, 0.07, 0xE79A94, 0.9);
        }
    }
}

fn carpet(a: &mut Art<'_>) {
    let gold = 0xF0C45E;
    // The red carpet leads to the screen.
    a.slab(vec2(0.0, 0.0), vec2(3.9, 20.0), 0.0, 0.0, 0xC23B4A, 0.9);
    for x in [-1.72, 1.72] {
        a.line(&[vec2(x, -9.0), vec2(x, 9.0)], 0.1, gold, 0.9);
    }
    for i in 0..7 {
        let y = -6.0 + i as f32 * 1.75;
        a.star(vec2(if i % 2 == 0 { -0.95 } else { 0.95 }, y), (0.44, 0.19), 5, -PI / 2.0, gold, 0.85);
    }
    // Film on both sides
    for x in [-2.95, 2.95] {
        a.slab(vec2(x, 0.0), vec2(1.5, 20.0), 0.0, 0.0, 0x2B2440, 0.95);
        for i in 0..40 {
            let y = -8.8 + i as f32 * 0.45;
            for s in [-0.61, 0.61] {
                a.slab(vec2(x + s, y), vec2(0.15, 0.22), 0.04, 0.0, 0xF6E7C8, 0.9);
            }
        }
        for i in 0..13 {
            a.slab(vec2(x, -8.4 + i as f32 * 1.4), vec2(0.9, 1.15), 0.08, 0.0, [0xE8AE3F, 0x5FA39B, 0xE2725B, 0x8FBFD6][i % 4], 0.75);
        }
    }
}

fn pond(a: &mut Art<'_>) {
    let c = vec2(0.1, -0.7);
    let shore = |grow: f32| move |p: Vec2| { let d = (p - c) / vec2(1.12, 1.0); let w = d.to_angle(); 2.9 + grow + 0.22 * (w * 3.0 + 0.6).sin() + 0.12 * (w * 5.0).sin() - d.length() };
    a.mark(c - 4.4, c + 4.4, 0xFFFFFF, 0.9, shore(0.35));
    a.mark(c - 4.4, c + 4.4, 0x6FA6CE, 0.9, shore(0.05));
    a.mark(c - 4.4, c + 4.4, 0xA9D6E8, 0.95, shore(-0.06));
    // Lines of skates
    for (i, (x, y, r)) in [(-0.9, -1.9, 0.75), (-0.9, -1.9, 0.68), (0.9, -2.0, 0.75), (1.3, 0.8, 0.8), (1.3, 0.8, 0.71), (-1.3, 0.7, 0.6)].into_iter().enumerate() {
        a.line(&round(vec2(x, y), r, i as f32, i as f32 + 5.4), 0.04, 0xFFFFFF, 0.95);
    }
    a.line(&curve(&[(-2.5, -0.6), (-0.8, -0.2), (0.9, -0.9), (2.6, -0.5)]), 0.045, 0xFFFFFF, 0.95);
    a.line(&curve(&[(-2.2, 0.0), (-0.2, 1.4), (1.6, -0.2), (1.9, -2.2)]), 0.045, 0xFFFFFF, 0.9);
    for i in 0..34 {
        let d = Vec2::from_angle(i as f32 * 2.4);
        let p = c + d * vec2(4.3 + 3.0 * chance(i, 1), 4.0 + 2.4 * chance(i, 1));
        let r = 0.4 + 0.25 * chance(i, 2);
        a.oval(p + vec2(0.12, 0.2), vec2(r * 0.8, r * 0.3), 0.0, 0x8FA6D6, 0.6);
        for k in 0..3 {
            let q = p - vec2(0.0, k as f32 * r * 0.5);
            a.star(q, (r * (1.0 - k as f32 * 0.24), r * 0.5 * (1.0 - k as f32 * 0.24)), 3, -PI / 2.0, blend(0x3F7F6E, 0xA9D0C0, k as f32 * 0.3), 0.95);
        }
    }
}

fn ballroom(a: &mut Art<'_>) {
    let (red, gold, cream) = (0xB8413F, 0xE9BE5C, 0xF7E8CC);
    let m = vec2(0.0, -0.8);
    a.slab(m, vec2(9.0, 9.0), 0.1, 0.0, gold, 0.9);
    a.slab(m, vec2(8.7, 8.7), 0.1, 0.0, red, 0.95);
    // A chessboard of a dance floor, standing on its corner
    for y in -4i32..=4 {
        for x in -4i32..=4 {
            let p = m + vec2((x - y) as f32, (x + y) as f32) * 0.72;
            if (p - m).abs().max_element() < 3.5 {
                a.slab(p, Vec2::splat(1.02), 0.02, PI / 4.0, if (x + y).rem_euclid(2) == 0 { cream } else { 0x3F7A66 }, 0.92);
            }
        }
    }
    for s in 0..4 {
        let d = Vec2::from_angle(s as f32 * PI / 2.0);
        for i in 0..9 {
            let p = m + d * 3.95 + d.perp() * (i as f32 - 4.0) * 0.95;
            a.star(p, (0.3, 0.1), 6, 0.0, cream, 0.95);
        }
        for w in [3.5, 4.32] {
            a.line(&[m + d * w - d.perp() * w, m + d * w + d.perp() * w], 0.09, gold, 0.95);
        }
    }
    a.star(m, (1.5, 0.62), 8, 0.0, gold, 0.95);
    a.star(m, (1.1, 0.45), 8, PI / 8.0, red, 0.95);
    a.disc(m, 0.36, cream, 0.95);
}

fn night_road(a: &mut Art<'_>) {
    // The way ahead in the light of one lamp, between hills and stars.
    let way = curve(&[(-3.4, 6.5), (-1.6, 3.2), (0.2, 0.6), (0.3, -1.6), (-1.2, -3.6), (-0.4, -6.5)]);
    a.line(&way, 3.4, 0x2C3452, 0.75);
    for side in [-1.0, 1.0] {
        let edge: Vec<Vec2> = way.windows(2).map(|s| s[0] + (s[1] - s[0]).perp().normalize_or_zero() * 1.5 * side).collect();
        a.line(&edge, 0.09, 0xF6E7C8, 0.8);
    }
    a.dashes(&way, 0.13, 0.55, 0.45, 0xF4D27A, 0.95);
    a.oval(vec2(0.1, 0.4), vec2(2.3, 1.7), 0.2, 0xFFE9A8, 0.35);
    a.oval(vec2(0.1, 0.4), vec2(1.7, 1.2), 0.2, 0xFFF3CF, 0.4);
    for i in 0..60 {
        let p = vec2(-8.0 + 16.0 * chance(i, 3), -7.0 + 14.0 * chance(i, 4));
        if way.iter().all(|w| w.distance(p) > 2.1) {
            a.star(p, (0.1 + 0.14 * chance(i, 5), 0.045), 4, 0.0, 0xFFF3CF, 0.85);
        }
    }
    for (x, y) in [(3.2, 1.6), (-3.1, -2.2), (3.4, -3.4), (-4.2, 1.0)] {
        a.star(vec2(x, y), (0.62, 0.32), 3, -PI / 2.0, 0x4F7F78, 0.95);
        a.star(vec2(x, y - 0.4), (0.48, 0.25), 3, -PI / 2.0, 0x639A8C, 0.95);
    }
}

fn snowflakes(a: &mut Art<'_>) {
    // A warm knitted blanket against the cold.
    a.slab(vec2(0.0, -0.4), vec2(5.6, 5.2), 0.35, -0.05, 0xB5483F, 0.92);
    a.slab(vec2(0.0, -0.4), vec2(5.2, 4.8), 0.25, -0.05, 0xF6E7C8, 0.95);
    a.slab(vec2(0.0, -0.4), vec2(4.9, 4.5), 0.2, -0.05, 0xC9554A, 0.95);
    let flake = |a: &mut Art<'_>, c: Vec2, r: f32, color: u32| for i in 0..6 {
        let d = Vec2::from_angle(i as f32 * TAU / 6.0 + 0.26);
        a.line(&[c, c + d * r], r * 0.13, color, 0.9);
        for s in [-0.6, 0.6] {
            a.line(&[c + d * r * 0.58, c + d * r * 0.58 + d.rotate(Vec2::from_angle(s)) * r * 0.34], r * 0.11, color, 0.9);
        }
    };
    for (i, (x, y)) in [(-1.6, -1.8), (0.0, -2.1), (1.6, -1.7), (-1.8, 0.0), (1.8, 0.2), (-1.5, 1.4), (0.1, 1.5), (1.6, 1.5)].into_iter().enumerate() {
        flake(a, vec2(x, y), 0.5 + 0.12 * (i % 2) as f32, 0xFFF8EA);
    }
    for i in 0..34 {
        let p = vec2(-7.0 + 14.0 * chance(i, 6), -6.5 + 13.0 * chance(i, 7));
        if p.x.abs() > 3.1 || (p.y + 0.4).abs() > 2.9 {
            flake(a, p, 0.16 + 0.2 * chance(i, 8), 0xFFFFFF);
        }
    }
}

fn desert(a: &mut Art<'_>) {
    // The tracks of one very round and one rather flat wheel, and the sun.
    a.disc(vec2(2.2, -3.0), 1.0, 0xF08A5A, 0.8);
    a.ring(vec2(2.2, -3.0), 1.3, 0.12, 0xF4B27A, 0.7);
    for (i, y) in [-1.9, 0.2, 2.3].into_iter().enumerate() {
        let dune = curve(&[(-9.0, y), (-4.0, y - 0.7), (0.0, y + 0.2), (4.0, y - 0.6), (9.0, y + 0.1)]);
        a.line(&dune, 0.3, if i % 2 == 0 { 0xC98F58 } else { 0xF6DDAE }, 0.55);
    }
    for side in [-0.55, 0.55] {
        let track = curve(&[(-5.0 + side, 6.5), (-2.4 + side, 2.6), (-0.6 + side, 0.0), (0.6 + side, -2.2), (0.2 + side, -6.5)]);
        a.line(&track, 0.46, 0xA87446, 0.6);
        a.dashes(&track, 0.4, 0.09, 0.13, 0x7F5334, 0.65);
    }
    for (x, y, k) in [(-2.7, -2.4, 1.0), (2.9, 0.9, 1.2), (-3.6, 0.9, 0.8), (3.9, -1.6, 0.8)] {
        let c = vec2(x, y);
        let green = 0x5F9468;
        a.line(&[c + vec2(0.0, 0.6) * k, c - vec2(0.0, 0.6) * k], 0.34 * k, green, 0.95);
        a.line(&[c + vec2(0.0, 0.15) * k, c + vec2(0.42, 0.1) * k, c + vec2(0.42, -0.3) * k], 0.2 * k, green, 0.95);
        a.line(&[c + vec2(0.0, 0.3) * k, c + vec2(-0.4, 0.25) * k, c + vec2(-0.4, -0.12) * k], 0.2 * k, green, 0.95);
        a.disc(c - vec2(0.0, 0.72) * k, 0.12 * k, 0xE86F8F, 0.95);
    }
}

// Things. They stand on the table around the origin and are about one unit wide.

/// A plate that lies on the table.
fn flat(w: f32, h: f32, d: f32, color: u32, at: V3) -> Shape {
    plate(w, h, d, w.min(h) * 0.12, color, at).along(Y)
}

fn put(s: Vec<Shape>, k: f32, turn: f32, at: V3) -> Vec<Shape> {
    use glam::{EulerRot, Quat, Vec3};
    let q = Quat::from_rotation_y(turn.to_radians());
    let to = |p: V3| -> V3 { (q * Vec3::from(p) * k + Vec3::from(at)).into() };
    s.into_iter()
        .map(|mut s| {
            use crate::model::{Form::*, Hole};
            let [x, y, z] = s.turn.map(f32::to_radians);
            let (a, b, c) = (q * Quat::from_euler(EulerRot::XYZ, x, y, z)).to_euler(EulerRot::XYZ);
            let whole = matches!(s.form, Tube { .. });
            s.at = to(s.at);
            if !whole {
                s.turn = [a, b, c].map(f32::to_degrees);
            }
            match &mut s.form {
                Slab { w, h, d, round, bevel, holes } => {
                    [w, h, d, round, bevel].into_iter().for_each(|v| *v *= k);
                    for o in holes {
                        match o {
                            Hole::Round { x, y, r } => [x, y, r].into_iter().for_each(|v| *v *= k),
                            Hole::Rect { x, y, w, h, round } => [x, y, w, h, round].into_iter().for_each(|v| *v *= k),
                        }
                    }
                }
                Gear { r, d, .. } => [r, d].into_iter().for_each(|v| *v *= k),
                Cone { r1, r2, len } => [r1, r2, len].into_iter().for_each(|v| *v *= k),
                Ball { r, .. } => *r *= k,
                Torus { r, t } => [r, t].into_iter().for_each(|v| *v *= k),
                Outline { points, d } => {
                    *d *= k;
                    points.iter_mut().flatten().for_each(|v| *v *= k);
                }
                Tube { points, t } => {
                    *t *= k;
                    let o = Vec3::from(at);
                    for p in points {
                        *p = (Vec3::from(to(*p)) - o).into();
                    }
                }
            }
            s
        })
        .collect()
}

fn group(all: Vec<Vec<Shape>>) -> Vec<Shape> {
    all.into_iter().flatten().collect()
}

fn sun_compass() -> Vec<Shape> {
    vec![
        rod(0.52, 0.16, BRASS, [0.0, 0.08, 0.0], Y), rod(0.43, 0.03, WHITE, [0.0, 0.17, 0.0], Y), torus(0.47, 0.05, MUSTARD, [0.0, 0.17, 0.0], Y), torus(0.13, 0.035, BRASS, [0.0, 0.08, -0.63], Y),
        cone(0.075, 0.005, 0.32, RED, [0.1, 0.21, -0.13], X).turned(0.0, 52.0, 0.0), cone(0.075, 0.005, 0.32, NAVY, [-0.1, 0.21, 0.13], X).turned(0.0, 232.0, 0.0), rod(0.05, 0.08, BRASS, [0.0, 0.21, 0.0], Y),
        block(0.04, 0.02, 0.11, DARK, [0.0, 0.19, -0.35]), block(0.04, 0.02, 0.11, DARK, [0.0, 0.19, 0.35]), block(0.11, 0.02, 0.04, DARK, [0.35, 0.19, 0.0]), block(0.11, 0.02, 0.04, DARK, [-0.35, 0.19, 0.0]),
    ]
}

fn matches() -> Vec<Shape> {
    let mut v = vec![block(0.8, 0.22, 0.5, CORAL, [0.0, 0.11, 0.0]), block(0.62, 0.16, 0.42, CREAM, [0.16, 0.11, 0.0]), flat(0.44, 0.34, 0.02, MUSTARD, [-0.08, 0.225, 0.0]), rod(0.11, 0.03, RED, [-0.08, 0.235, 0.0], Y)];
    for (x, z, a) in [(0.1, 0.5, 14.0), (-0.1, 0.66, -9.0)] {
        v.extend(put(vec![rod(0.025, 0.5, SAND, [0.0, 0.03, 0.0], X), blob(0.05, [1.4, 1.0, 1.0], RED, [0.26, 0.035, 0.0])], 1.0, a, [x, 0.0, z]));
    }
    v
}

fn pine_cone() -> Vec<Shape> {
    let mut v: Vec<Shape> = (0..6).map(|i| gear([0.24, 0.3, 0.31, 0.27, 0.2, 0.11][i], 9, 0.09, if i.is_multiple_of(2) { WOOD } else { WALNUT }, [0.0, 0.06 + i as f32 * 0.085, 0.0], Y).turned(0.0, i as f32 * 20.0, 0.0)).collect();
    v.push(ball(0.06, WOOD, [0.0, 0.56, 0.0]));
    v
}

fn stones() -> Vec<Shape> {
    vec![blob(0.3, [1.0, 0.55, 0.8], STEEL, [0.0, 0.13, 0.0]), blob(0.2, [1.0, 0.6, 0.9], SAND, [0.36, 0.1, 0.2]), blob(0.13, [1.0, 0.7, 1.0], SKY, [0.02, 0.08, 0.36])]
}

fn camping() -> [Vec<Shape>; PLACES] {
    [
        group(vec![matches()]), put(sun_compass(), 1.15, -12.0, O), put(pine_cone(), 1.1, 0.0, [0.1, 0.0, 0.0]),
        group(vec![pine_cone(), put(pine_cone(), 0.75, 30.0, [-0.5, 0.0, 0.35])]), stones(), put(stones(), 1.0, 160.0, O),
    ]
}

fn fried_egg() -> Vec<Shape> {
    let mut v = vec![
        rod(0.7, 0.06, SKY, [0.0, 0.04, 0.0], Y), torus(0.68, 0.05, WHITE, [0.0, 0.08, 0.0], Y),
        blob(0.36, [1.1, 0.13, 0.85], WHITE, [-0.1, 0.09, 0.02]), blob(0.22, [1.0, 0.2, 1.0], WHITE, [0.16, 0.09, 0.18]), blob(0.15, [1.0, 0.7, 1.0], MUSTARD, [-0.08, 0.14, 0.02]),
        blob(0.13, [1.0, 0.5, 1.0], RED, [0.36, 0.12, -0.2]), blob(0.12, [1.0, 0.5, 1.0], RED, [0.2, 0.12, -0.38]), blob(0.11, [1.5, 0.25, 0.8], GREEN, [-0.3, 0.1, -0.35]),
    ];
    // The fork
    v.push(tube(&[[0.95, 0.04, 0.55], [0.95, 0.07, 0.1], [0.95, 0.04, -0.2]], 0.035, SILVER));
    v.extend((0..3).map(|i| tube(&[[0.95, 0.04, -0.2], [0.87 + i as f32 * 0.08, 0.04, -0.3], [0.87 + i as f32 * 0.08, 0.05, -0.55]], 0.022, SILVER)));
    v
}

fn open_book() -> Vec<Shape> {
    let mut v = vec![flat(1.3, 0.9, 0.05, TEAL, [0.0, 0.03, 0.0])];
    for s in [-1.0, 1.0] {
        v.push(flat(0.6, 0.82, 0.09, WHITE, [s * 0.31, 0.09, 0.0]).turned(0.0, 0.0, s * -4.0));
        v.extend((0..5).map(|i| block(if i == 4 { 0.26 } else { 0.42 }, 0.012, 0.035, STEEL, [s * 0.31, 0.145, -0.26 + i as f32 * 0.13]).turned(0.0, 0.0, s * -4.0)));
    }
    v.push(block(0.06, 0.02, 1.0, CORAL, [0.05, 0.15, 0.09]));
    v
}

fn glasses() -> Vec<Shape> {
    vec![
        torus(0.2, 0.035, DARK, [-0.25, 0.06, 0.0], Y), torus(0.2, 0.035, DARK, [0.25, 0.06, 0.0], Y), rod(0.19, 0.02, SKY, [-0.25, 0.06, 0.0], Y).glass(0.35), rod(0.19, 0.02, SKY, [0.25, 0.06, 0.0], Y).glass(0.35),
        tube(&[[-0.07, 0.07, -0.05], [0.0, 0.08, -0.09], [0.07, 0.07, -0.05]], 0.03, DARK), tube(&[[-0.44, 0.06, -0.05], [-0.42, 0.05, -0.4], [-0.3, 0.05, -0.62]], 0.025, DARK), tube(&[[0.44, 0.06, -0.05], [0.4, 0.05, -0.4], [0.24, 0.05, -0.6]], 0.025, DARK),
    ]
}

fn slipper(color: u32) -> Vec<Shape> {
    vec![blob(0.42, [0.5, 0.13, 1.15], CREAM, [0.0, 0.07, 0.0]), blob(0.27, [0.85, 0.75, 1.0], color, [0.0, 0.1, -0.2]), ball(0.09, WHITE, [0.0, 0.3, -0.24])]
}

fn breakfast() -> [Vec<Shape>; PLACES] {
    let pair = |c: u32| group(vec![put(slipper(c), 1.1, 12.0, [-0.24, 0.0, 0.0]), put(slipper(c), 1.1, -8.0, [0.26, 0.0, 0.08])]);
    [put(open_book(), 0.95, 14.0, O), put(fried_egg(), 0.92, -8.0, O), put(glasses(), 1.1, 60.0, [0.2, 0.0, 0.0]), vec![], pair(CORAL), vec![]]
}

fn cassette(color: u32, label: u32) -> Vec<Shape> {
    vec![
        plate(1.0, 0.64, 0.13, 0.06, color, [0.0, 0.07, 0.0]).along(Y), plate(0.84, 0.4, 0.03, 0.04, CREAM, [0.0, 0.14, -0.05]).along(Y), block(0.84, 0.03, 0.08, label, [0.0, 0.147, -0.2]), block(0.84, 0.03, 0.04, label, [0.0, 0.147, 0.1]),
        block(0.42, 0.04, 0.17, INK, [0.0, 0.147, -0.02]), rod(0.075, 0.05, WHITE, [-0.16, 0.15, -0.02], Y), rod(0.075, 0.05, WHITE, [0.16, 0.15, -0.02], Y), block(0.5, 0.05, 0.1, blend(color, INK, 0.3), [0.0, 0.135, 0.26]),
    ]
}

fn headphones() -> Vec<Shape> {
    let arc: Vec<V3> = (0..=12).map(|i| i as f32 / 12.0 * PI).map(|a| [a.cos() * 0.55, 0.12, -a.sin() * 0.62]).collect();
    let mut v = vec![tube(&arc, 0.05, DARK), tube(&[[-0.5, 0.05, 0.3], [-0.55, 0.04, 0.7], [-0.1, 0.04, 0.75], [0.3, 0.04, 1.0]], 0.022, INK)];
    for s in [-1.0, 1.0] {
        v.extend([rod(0.24, 0.12, CORAL, [s * 0.55, 0.2, 0.12], X), rod(0.27, 0.1, DARK, [s * 0.45, 0.2, 0.12], X), rod(0.1, 0.16, CREAM, [s * 0.57, 0.2, 0.12], X)]);
    }
    v
}

fn chalks() -> Vec<Shape> {
    [(WHITE, 0.0, 10.0), (ROSE, 0.22, -14.0), (SKY, 0.42, 22.0), (MUSTARD, 0.62, -4.0)].into_iter().flat_map(|(c, z, a)| put(vec![rod(0.08, 0.5, c, [0.0, 0.08, 0.0], X)], 1.0, a, [0.0, 0.0, z])).collect()
}

fn tapes() -> [Vec<Shape>; PLACES] {
    [
        group(vec![put(cassette(CORAL, TEAL), 0.92, 16.0, O), put(cassette(MUSTARD, PLUM), 0.92, -10.0, [0.12, 0.13, 0.08])]), put(headphones(), 0.95, -14.0, O),
        chalks(), put(cassette(SKY, RED), 0.9, 70.0, O), put(cassette(PLUM, MUSTARD), 0.9, 100.0, O), put(chalks(), 1.0, 60.0, O),
    ]
}

fn house(wall: u32, roof: u32) -> Vec<Shape> {
    let mut v = vec![
        block(0.62, 0.56, 0.5, wall, [0.0, 0.28, 0.0]), outline(vec![vec2(-0.4, 0.0), vec2(0.4, 0.0), vec2(0.0, 0.42)], 0.58, roof, [0.0, 0.54, 0.0]),
        block(0.1, 0.24, 0.1, WALNUT, [0.2, 0.86, 0.0]), block(0.15, 0.27, 0.04, WALNUT, [0.0, 0.14, 0.25]),
    ];
    for x in [-0.19, 0.19] {
        v.extend([block(0.14, 0.15, 0.04, WHITE, [x, 0.38, 0.25]), block(0.1, 0.11, 0.05, SKY, [x, 0.38, 0.252])]);
    }
    v
}

fn tree() -> Vec<Shape> {
    vec![rod(0.06, 0.3, WALNUT, [0.0, 0.15, 0.0], Y), ball(0.25, GREEN, [0.0, 0.48, 0.0]), ball(0.18, MINT, [-0.08, 0.66, 0.04]), ball(0.17, GREEN, [0.16, 0.6, 0.05])]
}

fn houses() -> [Vec<Shape>; PLACES] {
    let stop = vec![rod(0.03, 0.8, STEEL, [0.0, 0.4, 0.0], Y), rod(0.17, 0.05, NAVY, [0.0, 0.82, 0.0], Z), rod(0.12, 0.06, WHITE, [0.0, 0.82, 0.0], Z), block(0.13, 0.05, 0.07, CORAL, [0.0, 0.82, 0.0]), rod(0.12, 0.05, STEEL, [0.0, 0.02, 0.0], Y), block(0.5, 0.05, 0.16, WOOD, [0.45, 0.17, 0.0]), block(0.05, 0.16, 0.14, DARK, [0.27, 0.08, 0.0]), block(0.05, 0.16, 0.14, DARK, [0.63, 0.08, 0.0])];
    let row = |a: u32, b: u32, c: u32, d: u32| group(vec![put(house(a, b), 0.95, 6.0, [-0.36, 0.0, 0.0]), put(house(c, d), 1.1, -5.0, [0.36, 0.0, -0.06])]);
    [
        row(MUSTARD, RED, SKY, NAVY), group(vec![put(house(ROSE, TEAL), 1.05, 4.0, O), put(tree(), 0.95, 0.0, [0.62, 0.0, 0.1])]), group(vec![tree(), put(tree(), 0.8, 90.0, [0.1, 0.0, 0.55])]),
        put(tree(), 1.1, 40.0, O), stop, group(vec![put(tree(), 0.9, 10.0, O)]),
    ]
}

fn photo(sky: u32, land: u32, sun: u32) -> Vec<Shape> {
    vec![
        flat(0.78, 0.9, 0.03, WHITE, [0.0, 0.02, 0.0]), flat(0.64, 0.62, 0.02, sky, [0.0, 0.035, -0.07]), block(0.64, 0.012, 0.2, land, [0.0, 0.047, 0.14]),
        blob(0.2, [1.1, 0.06, 0.6], land, [-0.12, 0.045, 0.06]), blob(0.16, [1.0, 0.06, 0.7], blend(land, WHITE, 0.25), [0.15, 0.045, 0.07]), rod(0.08, 0.02, sun, [0.13, 0.045, -0.23], Y),
    ]
}

fn film_roll() -> Vec<Shape> {
    vec![rod(0.17, 0.42, MUSTARD, [0.0, 0.21, 0.0], Y), rod(0.18, 0.05, INK, [0.0, 0.03, 0.0], Y), rod(0.18, 0.05, INK, [0.0, 0.41, 0.0], Y), rod(0.07, 0.1, INK, [0.0, 0.46, 0.0], Y), block(0.3, 0.3, 0.03, 0x5B4636, [0.27, 0.2, 0.1]).turned(0.0, -20.0, 0.0)]
}

fn mitten(color: u32) -> Vec<Shape> {
    vec![blob(0.36, [0.78, 0.32, 1.1], color, [0.0, 0.12, 0.0]), blob(0.17, [0.75, 0.55, 1.2], color, [0.3, 0.11, 0.08]).turned(0.0, -30.0, 0.0), block(0.5, 0.24, 0.24, CREAM, [0.0, 0.13, 0.44]), block(0.36, 0.02, 0.06, CREAM, [0.0, 0.235, -0.02]), block(0.06, 0.02, 0.3, CREAM, [0.0, 0.235, -0.02])]
}

fn photos() -> [Vec<Shape>; PLACES] {
    [
        group(vec![put(photo(0xF4B07A, 0x6F5A86, 0xFFE9A8), 1.0, 18.0, [-0.2, 0.0, 0.0]), put(photo(SKY, GREEN, MUSTARD), 1.0, -9.0, [0.28, 0.03, 0.05])]), group(vec![film_roll(), put(film_roll(), 1.0, 130.0, [0.55, 0.0, 0.1])]),
        put(mitten(RED), 1.1, 24.0, O), put(photo(0x8C9AD0, 0xE8EEF8, WHITE), 1.0, -16.0, O), put(photo(MINT, TEAL, CREAM), 1.0, 12.0, O), put(mitten(RED), 1.1, -30.0, O),
    ]
}

fn cartridge(color: u32, label: u32) -> Vec<Shape> {
    vec![plate(0.68, 0.76, 0.13, 0.05, color, [0.0, 0.07, 0.0]).along(Y), flat(0.5, 0.42, 0.03, label, [0.0, 0.14, 0.08]), block(0.2, 0.02, 0.08, WHITE, [0.0, 0.16, 0.02]), block(0.08, 0.02, 0.2, WHITE, [0.0, 0.16, 0.08]), block(0.5, 0.03, 0.03, blend(color, INK, 0.35), [0.0, 0.135, -0.24]), block(0.5, 0.03, 0.03, blend(color, INK, 0.35), [0.0, 0.135, -0.31])]
}

fn token() -> Vec<Shape> {
    vec![rod(0.2, 0.07, MUSTARD, [0.0, 0.035, 0.0], Y), torus(0.16, 0.02, BRASS, [0.0, 0.072, 0.0], Y), block(0.06, 0.03, 0.17, BRASS, [0.0, 0.07, 0.0])]
}

fn sweet(color: u32) -> Vec<Shape> {
    vec![blob(0.17, [1.1, 0.85, 0.9], color, [0.0, 0.14, 0.0]), cone(0.14, 0.03, 0.18, color, [-0.24, 0.13, 0.0], X), cone(0.03, 0.14, 0.18, color, [0.24, 0.13, 0.0], X), torus(0.15, 0.022, WHITE, [0.0, 0.14, 0.0], X)]
}

fn joystick() -> Vec<Shape> {
    vec![block(0.8, 0.26, 0.76, INK, [0.0, 0.14, 0.0]), rod(0.17, 0.08, DARK, [-0.08, 0.3, 0.04], Y), rod(0.055, 0.5, SILVER, [-0.08, 0.5, 0.04], Y).turned(0.0, 0.0, -10.0), ball(0.16, RED, [-0.035, 0.8, 0.04]), rod(0.09, 0.08, MUSTARD, [0.26, 0.3, -0.2], Y), rod(0.09, 0.08, TEAL, [0.26, 0.3, 0.08], Y)]
}

fn games() -> [Vec<Shape>; PLACES] {
    [
        group(vec![put(cartridge(TEAL, MUSTARD), 0.95, 14.0, [-0.24, 0.0, 0.0]), put(cartridge(CORAL, SKY), 0.95, -12.0, [0.24, 0.1, 0.04])]), joystick(),
        group(vec![token(), put(token(), 1.0, 40.0, [0.07, 0.07, 0.03]), put(token(), 1.0, 80.0, [0.02, 0.14, 0.0]), put(token(), 1.0, 10.0, [0.2, 0.0, 0.42])]), group(vec![sweet(MINT), put(sweet(MUSTARD), 1.0, 50.0, [-0.2, 0.0, 0.4])]),
        group(vec![sweet(SKY), put(sweet(ROSE), 1.0, -40.0, [0.1, 0.0, 0.42])]), group(vec![token(), put(token(), 1.0, 60.0, [-0.4, 0.0, 0.2])]),
    ]
}

fn candle() -> Vec<Shape> {
    vec![
        rod(0.42, 0.06, BRASS, [0.0, 0.04, 0.0], Y), torus(0.4, 0.04, BRASS, [0.0, 0.07, 0.0], Y), torus(0.13, 0.035, BRASS, [0.5, 0.1, 0.0], Z), rod(0.16, 0.14, BRASS, [0.0, 0.12, 0.0], Y), rod(0.12, 0.5, WHITE, [0.0, 0.42, 0.0], Y),
        blob(0.05, [1.0, 1.6, 1.0], WHITE, [0.11, 0.55, 0.04]), rod(0.012, 0.1, INK, [0.0, 0.7, 0.0], Y), blob(0.085, [0.8, 1.7, 0.8], 0xFFD36A, [0.0, 0.84, 0.0]).lit(), blob(0.24, [1.0, 1.15, 1.0], 0xFFD98A, [0.0, 0.84, 0.0]).glass(0.16),
    ]
}

fn valve() -> Vec<Shape> {
    let mut v = vec![rod(0.17, 0.18, DARK, [0.0, 0.17, 0.0], Y), rod(0.09, 0.32, STEEL, [0.0, 0.42, 0.0], Y), rod(0.15, 0.03, MUSTARD, [0.0, 0.33, 0.0], Y), rod(0.15, 0.4, SKY, [0.0, 0.46, 0.0], Y).glass(0.35), blob(0.15, [1.0, 0.8, 1.0], SKY, [0.0, 0.66, 0.0]).glass(0.35)];
    v.extend((0..4).map(|i| Vec2::from_angle(i as f32 * PI / 2.0 + 0.7) * 0.09).map(|p| rod(0.018, 0.1, SILVER, [p.x, 0.05, p.y], Y)));
    v
}

fn score() -> Vec<Shape> {
    let mut v = vec![flat(0.95, 1.2, 0.02, CREAM, [0.06, 0.015, 0.04]).turned(0.0, 8.0, 0.0), flat(0.95, 1.2, 0.02, WHITE, [0.0, 0.035, 0.0])];
    for s in 0..3 {
        let z = -0.38 + s as f32 * 0.36;
        v.extend((0..4).map(|i| block(0.78, 0.008, 0.014, STEEL, [0.0, 0.048, z + i as f32 * 0.05])));
        for i in 0..5 {
            let (x, y) = (-0.3 + i as f32 * 0.15, z + 0.05 * ((i * 3 + s * 2) % 4) as f32);
            v.extend([blob(0.04, [1.2, 0.3, 0.9], INK, [x, 0.055, y]), block(0.014, 0.01, 0.15, INK, [x + 0.04, 0.055, y - 0.075])]);
        }
    }
    v
}

fn evening() -> [Vec<Shape>; PLACES] {
    [put(score(), 0.95, 16.0, O), candle(), group(vec![valve(), put(valve(), 0.8, 30.0, [0.05, 0.0, 0.42])]), put(valve(), 1.05, 0.0, O), put(score(), 0.9, -20.0, O), put(glasses(), 1.0, -70.0, O)]
}

fn rose() -> Vec<Shape> {
    let mut v = vec![tube(&[[0.0, 0.1, 0.1], [0.05, 0.07, 0.5], [-0.05, 0.05, 1.0]], 0.035, GREEN), blob(0.14, [1.5, 0.25, 0.8], GREEN, [0.2, 0.08, 0.55]).turned(0.0, 30.0, 0.0), blob(0.13, [1.5, 0.25, 0.8], GREEN, [-0.14, 0.08, 0.7]).turned(0.0, -40.0, 0.0), ball(0.14, RED, [0.0, 0.2, -0.05])];
    v.extend((0..6).map(|i| i as f32 * 60.0).map(|a| { let p = Vec2::from_angle(a.to_radians()) * 0.16; blob(0.15, [0.6, 1.0, 1.0], if a as i32 % 120 == 0 { CORAL } else { RED }, [p.x, 0.18, -p.y - 0.05]).turned(0.0, a, 24.0) }));
    v
}

fn pearls() -> Vec<Shape> {
    (0..20).map(|i| i as f32 / 20.0 * TAU).map(|a| ball(0.062, WHITE, [a.cos() * (0.44 + 0.07 * (a * 2.0).sin()), 0.06, a.sin() * (0.34 + 0.06 * (a * 3.0).cos())])).collect()
}

fn perfume() -> Vec<Shape> {
    vec![block(0.42, 0.44, 0.28, ROSE, [0.0, 0.23, 0.0]).glass(0.6), block(0.34, 0.24, 0.2, PLUM, [0.0, 0.16, 0.0]), rod(0.09, 0.1, BRASS, [0.0, 0.49, 0.0], Y), ball(0.13, MUSTARD, [0.0, 0.62, 0.0]), tube(&[[0.08, 0.5, 0.0], [0.3, 0.55, 0.05], [0.42, 0.35, 0.1]], 0.025, CORAL), ball(0.1, CORAL, [0.43, 0.27, 0.1])]
}

fn ribbon(color: u32) -> Vec<Shape> {
    let mut v: Vec<Shape> = [(-0.2, 25.0), (0.2, -25.0)].into_iter().map(|(x, a)| torus(0.17, 0.05, color, [x, 0.06, 0.0], Y).turned(0.0, a, 0.0)).collect();
    v.extend([ball(0.09, color, [0.0, 0.08, 0.0]), tube(&[[0.0, 0.05, 0.05], [-0.15, 0.05, 0.3], [-0.08, 0.05, 0.5], [-0.25, 0.05, 0.75]], 0.045, color), tube(&[[0.0, 0.05, 0.05], [0.14, 0.05, 0.3], [0.1, 0.05, 0.48], [0.3, 0.05, 0.7]], 0.045, color)]);
    v
}

fn dressing_table() -> [Vec<Shape>; PLACES] {
    [put(rose(), 1.0, 62.0, [-0.2, 0.0, 0.1]), group(vec![perfume(), put(pearls(), 0.8, 0.0, [-0.62, 0.0, 0.2])]), put(ribbon(PLUM), 1.0, 0.0, O), put(ribbon(TEAL), 1.0, 20.0, O), pearls(), put(rose(), 0.9, -30.0, O)]
}

fn suitcase() -> Vec<Shape> {
    let mut v = vec![block(1.1, 0.72, 0.36, WOOD, [0.0, 0.38, 0.0]), tube(&[[-0.18, 0.74, 0.0], [-0.12, 0.88, 0.0], [0.12, 0.88, 0.0], [0.18, 0.74, 0.0]], 0.04, WALNUT)];
    for x in [-0.32, 0.32] {
        v.extend([block(0.09, 0.76, 0.4, WALNUT, [x, 0.38, 0.0]), block(0.13, 0.1, 0.05, MUSTARD, [x, 0.58, 0.2])]);
    }
    v.extend([rod(0.13, 0.02, CORAL, [0.0, 0.42, 0.185], Z), rod(0.08, 0.03, CREAM, [0.0, 0.42, 0.186], Z), plate(0.17, 0.12, 0.02, 0.02, TEAL, [0.08, 0.2, 0.185]).turned(0.0, 0.0, 12.0), plate(0.13, 0.15, 0.02, 0.02, MUSTARD, [0.46, 0.25, 0.185])]);
    v
}

fn ticket(color: u32) -> Vec<Shape> {
    let mut v = vec![plate(0.9, 0.42, 0.025, 0.04, color, [0.0, 0.015, 0.0]).drill(-0.45, 0.0, 0.07).drill(0.45, 0.0, 0.07).along(Y), block(0.02, 0.01, 0.34, WHITE, [0.2, 0.03, 0.0])];
    v.extend((0..3).map(|i| block(0.36, 0.01, 0.04, WHITE, [-0.12, 0.03, -0.1 + i as f32 * 0.1])));
    v
}

fn passport() -> Vec<Shape> {
    vec![flat(0.6, 0.84, 0.07, NAVY, [0.0, 0.04, 0.0]), torus(0.13, 0.018, MUSTARD, [0.0, 0.078, -0.05], Y), torus(0.06, 0.014, MUSTARD, [0.0, 0.078, -0.05], Y), block(0.32, 0.012, 0.04, MUSTARD, [0.0, 0.077, -0.27]), block(0.24, 0.012, 0.03, MUSTARD, [0.0, 0.077, 0.22])]
}

fn journey() -> [Vec<Shape>; PLACES] {
    [
        group(vec![put(ticket(CORAL), 1.0, 14.0, [-0.1, 0.0, -0.1]), put(ticket(TEAL), 1.0, -10.0, [0.1, 0.03, 0.12])]), suitcase(), put(passport(), 1.0, 12.0, O), put(sun_compass(), 0.85, 30.0, O),
        put(ticket(MUSTARD), 1.0, 80.0, O), put(passport(), 1.0, -18.0, O),
    ]
}

fn keys() -> Vec<Shape> {
    let key = |a: f32, c: u32| put(vec![hoop(0.13, 0.06, 0.05, c, [0.36, 0.04, 0.0], Y), block(0.42, 0.05, 0.06, c, [0.66, 0.04, 0.0]), block(0.06, 0.05, 0.12, c, [0.8, 0.04, 0.05]), block(0.05, 0.05, 0.09, c, [0.7, 0.04, 0.05])], 1.0, a, O);
    group(vec![vec![torus(0.22, 0.025, SILVER, [0.0, 0.05, 0.0], Y), blob(0.2, [1.0, 0.35, 1.0], CORAL, [-0.36, 0.08, 0.0]), rod(0.07, 0.04, WHITE, [-0.36, 0.14, 0.0], Y)], key(-22.0, BRASS), key(24.0, STEEL)])
}

fn notes() -> Vec<Shape> {
    let note = |c: u32| vec![flat(0.6, 0.6, 0.03, c, [0.0, 0.02, 0.0]).turned(3.0, 0.0, 0.0), block(0.38, 0.01, 0.03, INK, [0.0, 0.045, -0.12]), block(0.3, 0.01, 0.03, INK, [-0.04, 0.045, 0.0]), block(0.34, 0.01, 0.03, INK, [-0.02, 0.045, 0.12])];
    group(vec![put(note(MUSTARD), 1.0, 12.0, [-0.22, 0.0, 0.0]), put(note(ROSE), 1.0, -9.0, [0.28, 0.03, 0.1])])
}

fn paper_cup() -> Vec<Shape> {
    vec![cone(0.21, 0.29, 0.72, WHITE, [0.0, 0.37, 0.0], Y), cone(0.25, 0.285, 0.3, WOOD, [0.0, 0.38, 0.0], Y), rod(0.31, 0.08, DARK, [0.0, 0.76, 0.0], Y), rod(0.25, 0.07, DARK, [0.0, 0.82, 0.0], Y), rod(0.04, 0.02, INK, [0.14, 0.86, 0.1], Y)]
}

fn plant() -> Vec<Shape> {
    let mut v = vec![cone(0.22, 0.32, 0.4, CORAL, [0.0, 0.2, 0.0], Y), rod(0.35, 0.09, CORAL, [0.0, 0.42, 0.0], Y), rod(0.29, 0.04, WALNUT, [0.0, 0.46, 0.0], Y)];
    v.extend((0..8).map(|i| i as f32 * 45.0).map(|a| { let p = Vec2::from_angle(a.to_radians()) * 0.26; blob(0.27, [1.0, 0.16, 0.45], if a as i32 % 90 == 0 { GREEN } else { MINT }, [p.x, 0.64, -p.y]).turned(0.0, a, 34.0) }));
    v.push(blob(0.16, [0.6, 1.2, 0.6], GREEN, [0.0, 0.7, 0.0]));
    v
}

fn errands() -> [Vec<Shape>; PLACES] {
    [put(notes(), 0.95, 0.0, O), group(vec![put(paper_cup(), 0.95, 20.0, [-0.3, 0.0, 0.0]), put(plant(), 0.85, 0.0, [0.42, 0.0, 0.0])]), put(plant(), 1.0, 0.0, O), put(keys(), 0.9, 170.0, [-0.1, 0.0, 0.0]), put(keys(), 0.9, -20.0, O), put(notes(), 0.9, 30.0, O)]
}

fn wool(color: u32) -> Vec<Shape> {
    let light = blend(color, WHITE, 0.3);
    let mut v = vec![ball(0.34, color, [0.0, 0.34, 0.0]), tube(&[[0.2, 0.05, 0.25], [0.5, 0.04, 0.4], [0.4, 0.04, 0.75], [0.8, 0.04, 0.8]], 0.03, color)];
    for (x, z) in [(20.0, 0.0), (20.0, 50.0), (-30.0, 100.0), (70.0, 20.0)] {
        v.push(torus(0.33, 0.035, light, [0.0, 0.34, 0.0], Y).turned(x, 0.0, z));
    }
    for (x, a) in [(-0.05, 38.0), (0.08, 62.0)] {
        let d = Vec2::from_angle(f32::to_radians(a));
        v.extend([tube(&[[x - d.x * 0.5, 0.36 - d.y * 0.3, 0.1], [x, 0.4, 0.1], [x + d.x * 0.7, 0.4 + d.y * 0.6, 0.1]], 0.028, SAND), ball(0.06, CORAL, [x + d.x * 0.72, 0.4 + d.y * 0.62, 0.1])]);
    }
    v
}

fn bouquet() -> Vec<Shape> {
    let mut v = vec![cone(0.2, 0.3, 0.34, SKY, [0.0, 0.18, 0.0], Y), cone(0.3, 0.17, 0.2, SKY, [0.0, 0.44, 0.0], Y), torus(0.18, 0.035, WHITE, [0.0, 0.55, 0.0], Y), torus(0.29, 0.025, NAVY, [0.0, 0.34, 0.0], Y)];
    for (i, color) in [CORAL, MUSTARD, ROSE, WHITE, PLUM].into_iter().enumerate() {
        let d = Vec2::from_angle(i as f32 * TAU / 5.0) * 0.24;
        let (x, y, z) = (d.x, 0.92 + 0.1 * (i % 2) as f32, d.y);
        v.push(tube(&[[0.0, 0.5, 0.0], [x * 0.5, 0.72, z * 0.5], [x, y, z]], 0.022, GREEN));
        v.extend((0..5).map(|k| Vec2::from_angle(k as f32 * TAU / 5.0) * 0.1).map(|p| blob(0.08, [1.0, 0.5, 1.0], color, [x + p.x, y, z + p.y])));
        v.push(ball(0.055, if color == MUSTARD { WALNUT } else { MUSTARD }, [x, y + 0.03, z]));
    }
    v
}

fn address_book() -> Vec<Shape> {
    let mut v = vec![flat(0.7, 0.95, 0.05, NAVY, [0.02, 0.03, 0.0]), flat(0.64, 0.88, 0.07, WHITE, [0.0, 0.08, 0.0])];
    v.extend((0..6).map(|i| block(0.44, 0.01, 0.025, if i == 0 { CORAL } else { STEEL }, [0.03, 0.12, -0.28 + i as f32 * 0.11])));
    v.extend((0..6).map(|i| torus(0.06, 0.018, SILVER, [-0.33, 0.09, -0.34 + i as f32 * 0.136], Z)));
    v.extend(put(vec![rod(0.045, 0.7, MUSTARD, [0.0, 0.17, 0.0], X), cone(0.045, 0.008, 0.12, SAND, [0.41, 0.17, 0.0], X), rod(0.047, 0.08, ROSE, [-0.38, 0.17, 0.0], X)], 1.0, -58.0, [0.12, 0.0, 0.05]));
    v
}

fn parlour() -> [Vec<Shape>; PLACES] {
    [
        put(address_book(), 0.95, 12.0, O), group(vec![bouquet(), put(sweet(MINT), 0.8, 30.0, [0.6, 0.0, 0.25])]), group(vec![sweet(ROSE), put(sweet(MUSTARD), 1.0, 60.0, [0.1, 0.0, 0.4])]), put(wool(TEAL), 0.95, 30.0, O),
        put(wool(CORAL), 1.0, 0.0, O), group(vec![sweet(CORAL), put(sweet(SKY), 1.0, 70.0, [-0.2, 0.0, 0.4])]),
    ]
}

fn popcorn() -> Vec<Shape> {
    let mut v: Vec<Shape> = vec![];
    for i in 0..12 {
        let a = i as f32 * 30.0;
        let p = Vec2::from_angle(a.to_radians()) * 0.27;
        v.push(block(0.09, 0.72, 0.16, if i % 2 == 0 { RED } else { WHITE }, [p.x, 0.36, -p.y]).turned(0.0, a, -7.0));
    }
    v.push(rod(0.26, 0.06, CREAM, [0.0, 0.66, 0.0], Y));
    for i in 0..22 {
        let (a, r) = (i as f32 * 2.4, 0.3 * (i as f32 / 22.0).sqrt());
        v.push(blob(0.085 + 0.03 * chance(i, 1), [1.0, 0.85, 1.1], if i.is_multiple_of(4) { MUSTARD } else { CREAM }, [a.cos() * r, 0.9 - r * 0.5, a.sin() * r]));
    }
    v.extend([(0.55, 0.2), (0.42, 0.45), (-0.5, 0.35)].map(|(x, z)| blob(0.09, [1.0, 0.8, 1.1], CREAM, [x, 0.07, z])));
    v
}

fn clapper() -> Vec<Shape> {
    let mut v = vec![flat(1.05, 0.72, 0.07, INK, [0.0, 0.04, 0.1])];
    let stripes = |z: f32, y: f32| (0..5).map(move |i| block(0.11, 0.03, 0.16, if i % 2 == 0 { WHITE } else { CREAM }, [-0.42 + i as f32 * 0.21, y, z]).turned(0.0, 25.0, 0.0));
    v.extend([block(1.05, 0.08, 0.15, DARK, [0.0, 0.06, -0.32])]);
    v.extend(stripes(-0.32, 0.09));
    v.extend(put(group(vec![vec![block(1.05, 0.08, 0.15, DARK, [0.5, 0.06, 0.0])], put(stripes(0.0, 0.09).collect(), 1.0, 0.0, [0.5, 0.0, 0.0])]), 1.0, 17.0, [-0.5, 0.0, -0.45]));
    v.extend([block(0.84, 0.012, 0.025, WHITE, [0.0, 0.08, 0.0]), block(0.84, 0.012, 0.025, WHITE, [0.0, 0.08, 0.2]), block(0.025, 0.012, 0.2, WHITE, [-0.1, 0.08, 0.1]), block(0.025, 0.012, 0.2, WHITE, [0.2, 0.08, 0.1])]);
    v
}

fn reel(color: u32) -> Vec<Shape> {
    let mut disc = plate(1.0, 1.0, 0.05, 0.5, color, [0.0, 0.17, 0.0]).drill(0.0, 0.0, 0.05);
    for i in 0..5 {
        let p = Vec2::from_angle(i as f32 * TAU / 5.0) * 0.28;
        disc = disc.drill(p.x, p.y, 0.11);
    }
    vec![disc.along(Y), rod(0.42, 0.1, INK, [0.0, 0.1, 0.0], Y), rod(0.5, 0.04, color, [0.0, 0.03, 0.0], Y), rod(0.09, 0.22, SILVER, [0.0, 0.11, 0.0], Y), tube(&[[0.42, 0.1, 0.0], [0.6, 0.08, 0.3], [0.45, 0.06, 0.6], [0.75, 0.05, 0.85]], 0.03, INK)]
}

fn cinema() -> [Vec<Shape>; PLACES] {
    [
        put(clapper(), 0.95, 9.0, O), popcorn(), put(reel(STEEL), 1.0, 0.0, O), group(vec![put(ticket(MUSTARD), 1.0, 60.0, O), put(ticket(TEAL), 1.0, 84.0, [-0.1, 0.03, 0.1])]),
        put(ticket(MUSTARD), 1.0, 76.0, O), put(reel(BRASS), 0.95, 200.0, O),
    ]
}

fn gift(color: u32, band: u32) -> Vec<Shape> {
    vec![
        block(0.66, 0.46, 0.66, color, [0.0, 0.23, 0.0]), block(0.7, 0.12, 0.7, blend(color, WHITE, 0.14), [0.0, 0.46, 0.0]), block(0.13, 0.54, 0.72, band, [0.0, 0.26, 0.0]), block(0.72, 0.54, 0.13, band, [0.0, 0.26, 0.0]),
        torus(0.12, 0.04, band, [-0.12, 0.6, 0.0], Z).turned(0.0, 0.0, 30.0), torus(0.12, 0.04, band, [0.12, 0.6, 0.0], Z), ball(0.065, band, [0.0, 0.56, 0.0]),
    ]
}

fn candy_cane() -> Vec<Shape> {
    let at = |t: f32| -> V3 { if t < 0.6 { [0.0, 0.07, 0.6 - t * 1.5] } else { let a = (t - 0.6) / 0.4 * PI * 1.1; [0.17 - a.cos() * 0.17, 0.07, -0.3 - a.sin() * 0.2] } };
    (0..14).map(|i| { let t = |k: f32| at((i as f32 + k) / 14.0); tube(&[t(0.0), t(0.5), t(1.0)], 0.068, if i % 2 == 0 { RED } else { WHITE }) }).collect()
}

fn fir() -> Vec<Shape> {
    let mut v = vec![tube(&[[-0.6, 0.08, 0.0], [0.0, 0.1, 0.05], [0.65, 0.08, -0.02]], 0.035, WALNUT)];
    for i in 0..13 {
        let x = -0.5 + i as f32 * 0.095;
        for s in [-1.0, 1.0] {
            v.push(tube(&[[x, 0.09, 0.03], [x + 0.12, 0.13, s * 0.14], [x + 0.2, 0.1, s * (0.32 - i as f32 * 0.012)]], 0.028, if i % 2 == 0 { GREEN } else { 0x3F7F5C }));
        }
    }
    v.extend([ball(0.08, RED, [-0.42, 0.14, 0.06]), ball(0.075, RED, [-0.33, 0.13, -0.08])]);
    v
}

fn presents() -> [Vec<Shape>; PLACES] {
    [
        group(vec![put(gift(RED, MUSTARD), 0.85, 12.0, [-0.3, 0.0, 0.0]), put(gift(TEAL, WHITE), 0.65, -16.0, [0.35, 0.0, 0.14])]), group(vec![put(fir(), 0.95, 8.0, O), put(candy_cane(), 0.8, -60.0, [0.1, 0.06, 0.32])]),
        put(mitten(TEAL), 1.1, 16.0, O), put(gift(MUSTARD, RED), 0.9, 20.0, O), put(candy_cane(), 1.0, -24.0, O), put(fir(), 1.0, 70.0, O),
    ]
}

fn walnut() -> Vec<Shape> {
    vec![blob(0.2, [1.15, 0.95, 1.0], WOOD, [0.0, 0.18, 0.0]), torus(0.2, 0.025, SAND, [0.0, 0.18, 0.0], Z).turned(12.0, 0.0, 0.0), ball(0.035, WALNUT, [0.225, 0.19, 0.0])]
}

fn drum() -> Vec<Shape> {
    let mut v = vec![rod(0.42, 0.5, NAVY, [0.0, 0.27, 0.0], Y), torus(0.42, 0.05, MUSTARD, [0.0, 0.05, 0.0], Y), torus(0.42, 0.05, MUSTARD, [0.0, 0.51, 0.0], Y), rod(0.39, 0.04, WHITE, [0.0, 0.53, 0.0], Y)];
    for i in 0..10 {
        let at = |k: f32, y: f32| { let p = Vec2::from_angle((i as f32 + k) * TAU / 10.0) * 0.435; [p.x, y, p.y] };
        v.extend([tube(&[at(0.0, 0.08), at(0.25, 0.28), at(0.5, 0.48)], 0.018, WHITE), tube(&[at(0.5, 0.48), at(0.75, 0.28), at(1.0, 0.08)], 0.018, WHITE)]);
    }
    for (z, a) in [(-0.08, 20.0), (0.12, -16.0)] {
        v.extend(put(vec![rod(0.03, 0.75, SAND, [0.0, 0.59, 0.0], X), ball(0.06, WOOD, [-0.38, 0.6, 0.0])], 1.0, a, [0.12, 0.0, z]));
    }
    v
}

fn mandarin() -> Vec<Shape> {
    vec![blob(0.25, [1.0, 0.84, 1.0], 0xEE8A35, [0.0, 0.21, 0.0]), rod(0.03, 0.05, GREEN, [0.0, 0.42, 0.0], Y), blob(0.13, [1.4, 0.2, 0.7], GREEN, [0.13, 0.43, 0.0]).turned(0.0, 20.0, 12.0)]
}

fn mouse() -> Vec<Shape> {
    let grey = 0xA9A3B0;
    let mut v = vec![blob(0.26, [0.85, 0.75, 1.15], grey, [0.0, 0.2, 0.0]), blob(0.17, [0.9, 0.85, 1.15], grey, [0.0, 0.24, 0.32]), ball(0.035, ROSE, [0.0, 0.24, 0.52]), tube(&[[0.0, 0.1, -0.28], [0.15, 0.05, -0.5], [0.0, 0.05, -0.7], [0.2, 0.05, -0.88]], 0.022, ROSE)];
    for s in [-1.0, 1.0] {
        v.extend([blob(0.11, [1.0, 1.0, 0.35], grey, [s * 0.13, 0.42, 0.24]), blob(0.075, [1.0, 1.0, 0.35], ROSE, [s * 0.13, 0.42, 0.265]), ball(0.026, INK, [s * 0.075, 0.3, 0.46])]);
    }
    v
}

fn feast() -> [Vec<Shape>; PLACES] {
    [
        group(vec![drum()]), group(vec![put(mandarin(), 1.05, 0.0, [-0.3, 0.0, 0.0]), put(mandarin(), 0.95, 70.0, [0.2, 0.0, 0.14]), put(walnut(), 0.9, 20.0, [-0.06, 0.0, 0.5])]), group(vec![put(walnut(), 1.1, 0.0, O), put(walnut(), 1.0, 60.0, [0.1, 0.0, 0.42])]),
        put(mouse(), 1.05, -62.0, O), put(candy_cane(), 1.0, -20.0, O), group(vec![put(walnut(), 1.1, 30.0, O), put(walnut(), 1.0, -40.0, [-0.38, 0.0, 0.2])]),
    ]
}

fn road_cone() -> Vec<Shape> {
    vec![block(0.62, 0.06, 0.62, DARK, [0.0, 0.03, 0.0]), cone(0.24, 0.05, 0.78, CORAL, [0.0, 0.44, 0.0], Y), rod(0.165, 0.13, WHITE, [0.0, 0.4, 0.0], Y), rod(0.115, 0.09, WHITE, [0.0, 0.62, 0.0], Y)]
}

fn spanner(color: u32) -> Vec<Shape> {
    vec![block(0.8, 0.06, 0.13, color, [0.0, 0.04, 0.0]), hoop(0.17, 0.09, 0.07, color, [0.46, 0.04, 0.0], Y), hoop(0.15, 0.08, 0.07, color, [-0.45, 0.04, 0.0], Y)]
}

fn small_cactus() -> Vec<Shape> {
    let mut v = (crate::gifts::ALL[10].shapes)();
    v.push(rod(0.2, 0.03, SAND, [0.0, 0.015, 0.0], Y));
    put(v, 1.45, 0.0, O)
}

fn cup() -> Vec<Shape> {
    vec![rod(0.34, 0.04, CREAM, [0.0, 0.02, 0.0], Y), cone(0.15, 0.23, 0.28, TEAL, [0.0, 0.18, 0.0], Y), rod(0.2, 0.02, 0x9A5A34, [0.0, 0.32, 0.0], Y), torus(0.09, 0.03, TEAL, [0.26, 0.19, 0.0], Z)]
}

fn night_drive() -> [Vec<Shape>; PLACES] {
    [put(road_cone(), 1.0, 15.0, O), suitcase(), put(spanner(STEEL), 1.0, 30.0, O), put(spanner(CORAL), 0.9, -40.0, O), put(matches(), 1.0, 10.0, O), put(road_cone(), 0.75, 0.0, O)]
}

fn tea_time() -> [Vec<Shape>; PLACES] {
    [group(vec![put(cup(), 1.1, 20.0, [-0.2, 0.0, 0.1])]), put(wool(CORAL), 1.0, 0.0, O), put(mitten(TEAL), 1.0, 20.0, O), put(mitten(TEAL), 1.0, -30.0, O), cup(), put(matches(), 1.0, 60.0, O)]
}

fn roadside() -> [Vec<Shape>; PLACES] {
    [small_cactus(), put(road_cone(), 1.0, 30.0, O), put(spanner(STEEL), 1.0, 40.0, O), put(spanner(TEAL), 0.9, -25.0, O), stones(), put(small_cactus(), 0.8, 0.0, O)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_level_has_its_own_place() {
        let mut seen: Vec<Vec<[u8; 4]>> = vec![];
        for l in crate::levels::ALL {
            let l = l();
            let s = of(l.id).unwrap_or_else(|| panic!("{} has no scene", l.id));
            let t = std::time::Instant::now();
            let p = s.picture();
            println!("{} {:?}", l.id, t.elapsed());
            assert!(p.iter().any(|p| p[3] > 0) && !seen.contains(&p));
            seen.push(p);
            let things = s.things();
            assert!(things.iter().filter(|t| !t.is_empty()).count() >= 4, "{}", l.id);
            let n: usize = things.iter().map(|t| crate::mesh::Mesh::detailed(t, 0.6).solid.len() / 3).sum();
            println!("  {n} triangles");
            assert!(n < 45_000, "{} has {n} triangles", l.id);
        }
    }
}
