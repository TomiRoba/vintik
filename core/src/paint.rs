//! Colours and stickers for a mended object.

use crate::bench::{Cue, TO_EYE};
use crate::canvas::{rect, Canvas, Rect};
use crate::keep::Look;
use crate::kit::{self, outline};
use crate::mesh::{Mesh, Vertex};
use crate::model::{Alive, Kind, Level, Part, Shape, WHOLE};
use glam::{vec2, EulerRot, Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

/// Every text of this module, so that tests can look for missing translations.
pub const TEXTS: &[&str] = &[
    "A coat of paint, and nobody sees the repair", "Choose a colour and lead the brush over it", "Paint the rest for me", "Our sticker is our guarantee",
    "If it ever breaks again, we mend it for free", "Put on the sticker", "Paint it afresh", "Put on our guarantee sticker",
];

pub const COLORS: [u32; 8] = [kit::CORAL, kit::MUSTARD, kit::GREEN, kit::TEAL, kit::SKY, kit::NAVY, kit::PLUM, kit::ROSE];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sticker { Star, Heart, Flower, Paw, Lightning, Sun, Moon, Note, Screw }

pub const STICKERS: [Sticker; 9] = [Sticker::Star, Sticker::Heart, Sticker::Flower, Sticker::Paw, Sticker::Lightning, Sticker::Sun, Sticker::Moon, Sticker::Note, Sticker::Screw];

/// The sticker of the workshop: a little screw. It is the guarantee.
pub const GUARANTEE: usize = 8;

const EDGE: u32 = kit::WHITE;

fn round(at: Vec2, r: Vec2, turn: f32) -> Vec<Vec2> {
    (0..20).map(|i| at + Vec2::from_angle(turn).rotate(Vec2::from_angle(i as f32 / 20.0 * TAU) * r)).collect()
}

fn bar(a: Vec2, b: Vec2, w: f32) -> Vec<Vec2> {
    let n = (b - a).normalize().perp() * w * 0.5;
    vec![a - n, b - n, b + n, a + n]
}

impl Sticker {
    /// Convex counter clockwise pieces, y points up, all within a circle of radius 1. Later ones lie on top.
    fn pieces(self) -> Vec<(u32, Vec<Vec2>)> {
        let mut out = vec![(EDGE, (0..36).map(|i| Vec2::from_angle(i as f32 / 36.0 * TAU)).collect::<Vec<_>>())];
        let mut add = |c: u32, p: Vec<Vec2>| out.push((c, p));
        let dot = |x: f32, y: f32, r: f32| round(vec2(x, y), Vec2::splat(r), 0.0);
        match self {
            Sticker::Star => (0..5).for_each(|i| {
                let at = |a: f32, r: f32| Vec2::from_angle(PI * 0.5 + i as f32 / 5.0 * TAU + a) * r;
                add(kit::MUSTARD, vec![at(PI, 0.08), at(-PI / 5.0, 0.37), at(0.0, 0.8), at(PI / 5.0, 0.37)]);
            }),
            Sticker::Heart => {
                add(kit::RED, dot(-0.29, 0.2, 0.36));
                add(kit::RED, dot(0.29, 0.2, 0.36));
                add(kit::RED, vec![vec2(0.0, 0.38), vec2(-0.56, -0.04), vec2(0.0, -0.66), vec2(0.56, -0.04)]);
            }
            Sticker::Flower => {
                for i in 0..5 {
                    let a = PI * 0.5 + i as f32 / 5.0 * TAU;
                    add(kit::PLUM, round(Vec2::from_angle(a) * 0.44, vec2(0.32, 0.26), a));
                }
                add(kit::MUSTARD, dot(0.0, 0.0, 0.24));
            }
            Sticker::Paw => {
                add(kit::DARK, round(vec2(0.0, -0.24), vec2(0.42, 0.33), 0.0));
                for (x, y, t) in [(-0.55, 0.12, 0.5), (-0.21, 0.42, 0.15), (0.21, 0.42, -0.15), (0.55, 0.12, -0.5)] {
                    add(kit::DARK, round(vec2(x, y), vec2(0.15, 0.22), t));
                }
            }
            Sticker::Lightning => {
                add(kit::MUSTARD, vec![vec2(-0.42, -0.08), vec2(0.08, -0.08), vec2(0.34, 0.74), vec2(0.0, 0.74)]);
                add(kit::MUSTARD, vec![vec2(-0.2, -0.78), vec2(0.46, 0.14), vec2(-0.04, 0.14)]);
            }
            Sticker::Sun => {
                for i in 0..8 {
                    let d = Vec2::from_angle(i as f32 / 8.0 * TAU);
                    add(kit::CORAL, bar(d * 0.55, d * 0.8, 0.13));
                }
                add(kit::MUSTARD, dot(0.0, 0.0, 0.44));
            }
            Sticker::Moon => {
                add(kit::NAVY, dot(-0.06, 0.0, 0.66));
                add(EDGE, dot(0.24, 0.16, 0.54));
                add(kit::MUSTARD, dot(0.3, 0.2, 0.13));
            }
            Sticker::Note => {
                add(kit::TEAL, round(vec2(-0.34, -0.42), vec2(0.24, 0.18), 0.35));
                add(kit::TEAL, round(vec2(0.34, -0.26), vec2(0.24, 0.18), 0.35));
                add(kit::TEAL, bar(vec2(-0.17, -0.4), vec2(-0.17, 0.4), 0.11));
                add(kit::TEAL, bar(vec2(0.51, -0.24), vec2(0.51, 0.56), 0.11));
                add(kit::TEAL, bar(vec2(-0.225, 0.36), vec2(0.565, 0.54), 0.22));
            }
            Sticker::Screw => {
                add(kit::CORAL, dot(0.0, 0.0, 0.9));
                // A seal: little dots all around.
                for i in 0..14 {
                    let p = Vec2::from_angle(i as f32 / 14.0 * TAU) * 0.73;
                    add(EDGE, (0..8).map(|k| p + Vec2::from_angle(k as f32 / 8.0 * TAU) * 0.055).collect());
                }
                add(0xB37B2C, dot(0.0, -0.03, 0.52));
                add(0xF2C14E, dot(0.0, 0.0, 0.5));
                add(0xF7D27A, dot(-0.03, 0.04, 0.4));
                for a in [0.45, 0.45 + PI * 0.5] {
                    let d = Vec2::from_angle(a) * 0.33;
                    add(0x8A5A22, bar(-d, d, 0.15));
                }
            }
        }
        out
    }

    pub fn draw(self, c: &mut Canvas, m: Vec2, r: f32) {
        for (i, (color, p)) in self.pieces().into_iter().enumerate() {
            let p: Vec<Vec2> = p.into_iter().rev().map(|p| m + vec2(p.x, -p.y) * r).collect();
            if i == 0 {
                c.shadow(rect(m.x - r, m.y - r, r * 2.0, r * 2.0), r, 4.0, 0.2);
            }
            c.poly(&p, color, 1.0);
        }
    }

    /// Lies on a surface at `at`; `turn` leads from the front to the side it faces.
    fn shapes(self, at: Vec3, turn: Quat, r: f32) -> Vec<Shape> {
        // A little crooked, as a sticker should be.
        let turn = turn * Quat::from_rotation_z(0.14);
        let (x, y, z) = turn.to_euler(EulerRot::XYZ);
        self.pieces().into_iter().enumerate().map(|(i, (color, p))| {
            let d = 0.012 + i.min(1) as f32 * 0.008 + i as f32 * 0.0006;
            outline(p.into_iter().map(|p| p * r).collect(), d, color, (at + turn * Vec3::Z * d * 0.5).into())
                .turned(x.to_degrees(), y.to_degrees(), z.to_degrees())
        }).collect()
    }
}

/// Name of a colour from the pots.
pub fn colour_name(c: u32) -> Option<&'static str> {
    const NAMES: [&str; 8] = ["coral", "mustard", "green", "teal", "sky blue", "navy", "plum", "pink"];
    COLORS.iter().position(|p| *p == c).map(|i| NAMES[i])
}

/// The colour that paint covers.
pub fn original(level: &Level) -> u32 {
    level.parts.iter().find(|p| p.fixed && p.id == "body").map_or(kit::CREAM, |p| p.shape[0].color)
}

/// Paints the shell of an object and puts the sticker on it. Call it before the meshes are built.
pub fn apply(level: &mut Level, look: &Look) {
    if let Some(c) = look.paint {
        let old = original(level);
        // Parts inside may have the same colour, but nobody paints those.
        const SHELL: [&str; 9] = ["body", "cover", "door", "face", "lid", "side", "ring", "back", "top"];
        for p in level.parts.iter_mut().filter(|p| SHELL.contains(&p.id.as_str())) {
            // The back of a phone is the largest thing to paint, whatever its colour.
            if p.id == "back" {
                p.shape[0].color = c;
            }
            p.shape.iter_mut().filter(|s| s.color == old).for_each(|s| s.color = c);
        }
    }
    if let Some(s) = look.sticker.and_then(|s| STICKERS.get(s)) {
        if let Some((part, at, turn, r)) = place(level) {
            level.parts[part].shape.extend(s.shapes(at, turn, r));
        }
    }
}

const GRID: usize = 72;

/// Part, middle in its coordinates, direction and radius.
pub type Place = (usize, Vec3, Quat, f32);

/// The best free flat place for a sticker.
pub fn place(level: &Level) -> Option<Place> {
    let ways = [Quat::IDENTITY, Quat::from_rotation_y(PI * 0.5), Quat::from_rotation_y(-PI * 0.5), Quat::from_rotation_x(-PI * 0.5), Quat::from_rotation_y(PI)];
    // How it stands in its picture on the shelf.
    let pose = Quat::from_rotation_x(level.view.0.to_radians()) * Quat::from_rotation_y(level.view.1.to_radians());
    let want = level.size * 0.15;
    let shown = |p: &Part| !level.alive.iter().any(|a| a.0 == p.id && matches!(a.1, Alive::Show));
    let meshes: Vec<(usize, Mesh)> = level.parts.iter().enumerate().filter(|p| shown(p.1)).map(|(i, p)| (i, Mesh::build(&p.shape))).collect();
    let mut best: Option<(f32, Place)> = None;
    for turn in ways {
        let (r, found) = free_disc(level, &meshes, turn, want);
        let Some((part, at)) = found else { continue };
        // What faces the player is best, the back is for objects without any other place.
        let seen = (pose * turn * Vec3::Z).dot(TO_EYE).max(0.05);
        // On a thin edge a sticker looks lost.
        let least = if (turn * Vec3::Z).z.abs() < 0.5 { 0.1 } else { 0.04 };
        let score = if r < level.size * least { 0.0 } else { r * seen };
        if best.as_ref().is_none_or(|b| score > b.0) {
            best = Some((score, (part, at, turn, r)));
        }
    }
    best.map(|b| b.1).filter(|b| b.3 > 0.05)
}

/// The sides from which an object is painted. Below nobody sees anything.
pub const SIDES: [Vec3; 5] = [Vec3::Z, Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Z];

/// The outermost surface from every side.
pub struct Views {
    reach: f32,
    step: f32,
    seen: Vec<(Quat, Vec<f32>)>,
}

impl Views {
    pub fn new(level: &Level) -> Views {
        let reach = level.size * 1.25;
        let step = 2.0 * reach / (GRID - 1) as f32;
        let meshes: Vec<(Vec3, Quat, Mesh)> = level.parts.iter().map(|p| (p.at.into(), if p.kind == Kind::Part { Quat::IDENTITY } else { Quat::from_rotation_arc(Vec3::Z, p.dir.into()) }, Mesh::build(&p.shape))).collect();
        let seen = SIDES.map(|d| {
            let turn = Quat::from_rotation_arc(d, Vec3::Z);
            let mut grid = vec![(f32::MIN, 0); GRID * GRID];
            for (at, facing, m) in &meshes {
                m.solid.chunks(3).for_each(|t| cover(&mut grid, t, |v| turn * (*at + *facing * v), 0, reach, step));
            }
            (turn, grid.into_iter().map(|g| g.0).collect())
        });
        Views { reach, step, seen: seen.into() }
    }

    /// The side from which a point of the surface can be touched, if there is one.
    pub fn open(&self, p: Vec3, normal: Vec3) -> Option<usize> {
        let mut best: Option<(f32, usize)> = None;
        for (i, (turn, grid)) in self.seen.iter().enumerate() {
            let (q, n) = (*turn * p, (*turn * normal).z);
            let cell = |v: f32| ((v + self.reach) / self.step).round().clamp(0.0, (GRID - 1) as f32) as usize;
            if n > 0.35 && q.z > grid[cell(q.y) * GRID + cell(q.x)] - self.step * 1.5 && best.is_none_or(|b| n > b.0) {
                best = Some((n, i));
            }
        }
        best.map(|b| b.1)
    }
}

/// Looks at the object from one side and finds the middle of a disc that touches nothing else.
fn free_disc(level: &Level, meshes: &[(usize, Mesh)], turn: Quat, want: f32) -> (f32, Option<(usize, Vec3)>) {
    let reach = level.size * 1.25;
    let step = 2.0 * reach / (GRID - 1) as f32;
    // Height and part at every point; glass belongs to nobody.
    let mut seen = vec![(f32::MIN, usize::MAX); GRID * GRID];
    let back = turn.inverse();
    for (i, m) in meshes {
        let part = &level.parts[*i];
        let looks_like_shell = part.kind == Kind::Part && !level.alive.iter().any(|a| a.0 == part.id && a.0 != WHOLE);
        let facing = if part.kind == Kind::Part { Quat::IDENTITY } else { Quat::from_rotation_arc(Vec3::Z, Vec3::from(part.dir)) };
        for (list, owner) in [(&m.solid, if looks_like_shell { *i } else { usize::MAX }), (&m.lit, usize::MAX), (&m.glass, usize::MAX)] {
            for t in list.chunks(3) {
                cover(&mut seen, t, |v| back * (Vec3::from(part.at) + facing * v), owner, reach, step);
            }
        }
    }
    let mut best = (0.0, None);
    let far = (want * 1.2 / step).ceil() as i32;
    for y in far..GRID as i32 - far {
        for x in far..GRID as i32 - far {
            let (z, owner) = seen[y as usize * GRID + x as usize];
            if owner == usize::MAX {
                continue;
            }
            let mut r = far as f32 * step;
            for (dx, dy) in (-far..=far).flat_map(|dy| (-far..=far).map(move |dx| (dx, dy))) {
                let (h, o) = seen[(y + dy) as usize * GRID + (x + dx) as usize];
                if o != owner || (h - z).abs() > 0.012 {
                    r = r.min((dx as f32).hypot(dy as f32) * step - step * 0.5);
                }
            }
            let r = r.min(want * 1.2) / 1.2;
            let p = vec2(x as f32, y as f32) * step - reach;
            // Of equally good places the one low on the right.
            let score = r + (p.x * 0.5 - p.y) * 0.004;
            if r > 0.0 && score > best.0 {
                best = (score, Some((r, owner, p.extend(z))));
            }
        }
    }
    match best.1 {
        Some((r, owner, p)) => (r, Some((owner, turn * p - Vec3::from(level.parts[owner].at)))),
        None => (0.0, None),
    }
}

/// Writes the points of the grid below one triangle.
fn cover(seen: &mut [(f32, usize)], t: &[Vertex], place: impl Fn(Vec3) -> Vec3, owner: usize, reach: f32, step: f32) {
    let [a, b, c] = [0, 1, 2].map(|i| place(t[i].pos.into()));
    let area = (b - a).truncate().perp_dot((c - a).truncate());
    if area.abs() < 1e-9 {
        return;
    }
    let cell = |v: f32| (v + reach) / step;
    let (lo, hi) = (a.min(b).min(c), a.max(b).max(c));
    let last = (GRID - 1) as f32;
    let range = |lo: f32, hi: f32| (cell(lo).ceil().max(0.0) as usize, (cell(hi).floor().min(last) + 1.0).max(0.0) as usize);
    let ((x0, x1), (y0, y1)) = (range(lo.x, hi.x), range(lo.y, hi.y));
    for y in y0..y1 {
        for x in x0..x1 {
            let p = vec2(x as f32, y as f32) * step - reach - a.truncate();
            let (u, v) = (p.perp_dot((c - a).truncate()) / area, (b - a).truncate().perp_dot(p) / area);
            if u >= -1e-4 && v >= -1e-4 && u + v <= 1.0001 {
                let z = a.z + (b.z - a.z) * u + (c.z - a.z) * v;
                let s = &mut seen[y * GRID + x];
                if z > s.0 {
                    *s = (z, owner);
                }
            }
        }
    }
}

/// The colours and stickers beside the finished object.
#[derive(Default)]
pub struct Panel {
    pub open: bool,
    k: f32,
}

impl Panel {
    pub fn update(&mut self, dt: f32) -> bool {
        let old = self.k;
        self.k = if self.open { (old + dt * 5.0).min(1.0) } else { (old - dt * 6.0).max(0.0) };
        old != self.k
    }

    pub fn visible(&self) -> bool {
        self.k > 0.0
    }

    /// Above the button `done`. Held sideways it is narrow, so there are more rows.
    pub fn area(c: &Canvas, done: Rect) -> Rect {
        let s = c.safe;
        if s.w > s.h * 1.3 {
            return rect(done.x, done.y - 196.0, done.w, 184.0);
        }
        let w = (s.w - 24.0).min(420.0);
        rect(s.x + (s.w - w) * 0.5, done.y - 118.0, w, 104.0)
    }

    /// Returns what the choice sounds like when the look changed.
    pub fn draw(&mut self, c: &mut Canvas, done: Rect, accent: u32, first: u32, look: &mut Look) -> Option<Cue> {
        if self.k <= 0.0 {
            return None;
        }
        let k = 1.0 - (1.0 - self.k).powi(3);
        let r = Self::area(c, done);
        let (alpha, shift) = (c.alpha, c.shift);
        c.alpha *= k;
        c.shift.y += (1.0 - k) * 24.0;
        c.shadow(r, 24.0, 12.0, 0.25);
        c.rrect(r, 24.0, c.look.paper, 1.0);
        let wide = c.safe.w > c.safe.h * 1.3;
        let columns = if wide { 5 } else { 9 };
        let step = vec2((r.w - 16.0) / columns as f32, (r.h - 16.0) / if wide { 4.0 } else { 2.0 });
        let size = (step.min_element() * 0.5 - 3.0).min(17.0);
        let mut cue = None;
        for i in 0..18usize {
            let (group, n) = (i / 9, i % 9);
            let row = n / columns + group * if wide { 2 } else { 1 };
            let p = vec2(r.x, r.y) + 8.0 + step * vec2((n % columns) as f32 + 0.5, row as f32 + 0.5);
            let (tap, held) = c.press(300 + i as u32, rect(p.x - step.x * 0.5, p.y - step.y * 0.5, step.x, step.y));
            let choice = n.checked_sub(1);
            // The sticker of the workshop comes first.
            let sticker = choice.unwrap_or(GUARANTEE);
            let on = if group == 0 { choice.map(|n| COLORS[n]) == look.paint } else { Some(sticker) == look.sticker };
            if on {
                c.circle(p, size + 3.0, accent, 1.0);
                c.circle(p, size + 1.0, c.look.paper, 1.0);
            }
            let size = if held { size - 3.0 } else { size - 1.0 };
            match (group, choice) {
                (0, None) => undo(c, p, size, first),
                (0, Some(n)) => c.circle(p, size, COLORS[n], 1.0),
                _ => STICKERS[sticker].draw(c, p, size),
            }
            if tap && !on && self.open {
                if group == 0 {
                    look.paint = choice.map(|n| COLORS[n]);
                    cue = Some(Cue::Spot(n as u32 % 6 + 1));
                } else {
                    look.sticker = Some(sticker);
                    cue = Some(Cue::Snap);
                }
            }
        }
        (c.alpha, c.shift) = (alpha, shift);
        cue
    }
}

/// The colour an object had, with an arrow back.
fn undo(c: &mut Canvas, p: Vec2, size: f32, first: u32) {
    c.circle(p, size, first, 1.0);
    c.arc(p, size * 0.42, -2.4, 2.2, 2.2, EDGE, 1.0);
    let e = p + Vec2::from_angle(-2.4) * size * 0.42;
    c.line(e, e + vec2(size * 0.36, 0.0), 2.2, EDGE, 1.0);
    c.line(e, e + vec2(0.0, -size * 0.36), 2.2, EDGE, 1.0);
}

/// Where the pots of paint stand above the button `done`.
pub fn pots_area(c: &Canvas, done: Rect) -> Rect {
    let s = c.safe;
    if s.w > s.h * 1.3 {
        return rect(done.x, done.y - 112.0, done.w, 100.0);
    }
    let w = (s.w - 24.0).min(420.0);
    rect(s.x + (s.w - w) * 0.5, done.y - 70.0, w, 58.0)
}

/// The pots of paint. Returns whether another colour was chosen.
pub fn pots(c: &mut Canvas, done: Rect, accent: u32, first: u32, chosen: &mut Option<u32>) -> bool {
    let r = pots_area(c, done);
    let columns = if c.safe.w > c.safe.h * 1.3 { 5 } else { 9 };
    let rows = 9usize.div_ceil(columns);
    c.shadow(r, 26.0, 12.0, 0.25);
    c.rrect(r, 26.0, c.look.paper, 1.0);
    let step = vec2((r.w - 16.0) / columns as f32, (r.h - 10.0) / rows as f32);
    let size = (step.min_element() * 0.5 - 2.5).min(18.0);
    let mut changed = false;
    for i in 0..9usize {
        let p = vec2(r.x + 8.0, r.y + 5.0) + step * vec2((i % columns) as f32 + 0.5, (i / columns) as f32 + 0.5);
        let id = 340 + i as u32;
        let (tap, held) = c.press(id, rect(p.x - step.x * 0.5, p.y - step.y * 0.5, step.x, step.y));
        let press = c.feel(id, held);
        let color = i.checked_sub(1).map(|n| COLORS[n]);
        let on = color == *chosen;
        if on {
            c.circle(p, size + 2.0, accent, 1.0);
            c.circle(p, size, c.look.paper, 1.0);
        }
        let size = size * (1.0 - 0.14 * press) - if on { 2.5 } else { 1.0 };
        match color {
            None => undo(c, p, size, first),
            Some(color) => c.circle(p, size, color, 1.0),
        }
        if tap && !on {
            *chosen = color;
            changed = true;
        }
    }
    changed
}

/// A brush in a round button.
pub fn brush(c: &mut Canvas, p: Vec2, handle: u32, hair: u32) {
    let at = |x: f32, y: f32| p + vec2(x, y);
    c.line(at(9.0, -9.5), at(0.5, 0.5), 4.0, handle, 1.0);
    c.line(at(-0.5, 1.5), at(-3.0, 4.5), 7.5, handle, 1.0);
    c.line(at(-4.0, 5.5), at(-9.0, 10.0), 6.0, hair, 1.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::levels;

    #[test]
    fn every_object_has_room_for_a_sticker() {
        for l in levels::ALL {
            let level = l();
            let (part, at, turn, r) = place(&level).unwrap_or_else(|| panic!("{}: no place", level.id));
            println!("{}: on {} at {at:.2} radius {r:.2} facing {:.0}", level.id, level.parts[part].id, turn * Vec3::Z);
            assert!(r > level.size * 0.04, "{}: only {r}", level.id);
        }
    }

    #[test]
    fn a_look_changes_the_shell_and_nothing_else() {
        for l in levels::ALL {
            let (plain, mut level) = (l(), l());
            apply(&mut level, &Look::default());
            assert_eq!(format!("{plain:?}"), format!("{level:?}"));
            let new = 0x123456;
            apply(&mut level, &Look { paint: Some(new), sticker: Some(2) });
            assert_eq!(original(&level), new, "{}", level.id);
            assert_eq!(level.parts.len(), plain.parts.len());
            let more: usize = level.parts.iter().zip(&plain.parts).map(|(a, b)| a.shape.len() - b.shape.len()).sum();
            assert_eq!(more, STICKERS[2].pieces().len(), "{}", level.id);
            for p in level.parts.iter().filter(|p| p.kind != Kind::Part) {
                assert!(p.shape.iter().all(|s| s.color != new));
            }
            // An unknown sticker of a later version is left out.
            apply(&mut level, &Look { paint: None, sticker: Some(99) });
        }
    }

    #[test]
    fn stickers_are_convex_and_stay_inside() {
        for s in STICKERS {
            for (_, p) in s.pieces() {
                let n = p.len();
                for i in 0..n {
                    let (a, b, c) = (p[i], p[(i + 1) % n], p[(i + 2) % n]);
                    assert!((b - a).perp_dot(c - b) > -1e-4, "{s:?}");
                    assert!(a.length() < 1.001, "{s:?}");
                }
            }
        }
    }
}
