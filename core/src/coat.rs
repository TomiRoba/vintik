//! A fresh coat of paint for the mended object: the finger leads a brush over the shell.

use crate::bench::{upload, TO_EYE};
use crate::gfx::{Draw, Gfx, MeshId, Pass};
use crate::keep::Look;
use crate::kit::{self, block, cone, rod, tube, X, Y, Z};
use crate::mesh::{Mesh, Vertex};
use crate::model::Level;
use crate::paint;
use glam::{Mat4, Quat, Vec3};

/// So much of what can be reached has to be covered, the rest dries by itself.
const ENOUGH: f32 = 0.86;
/// Points per object at most, for slow devices.
const MOST: usize = 21_000;

/// One part of the shell in small triangles, because every point has a colour of its own.
struct Layer {
    part: usize,
    at: Vec3,
    points: Vec<Vertex>,
    /// Colours: at the beginning, now, and fresh. Points without paint are not touched.
    first: Vec<Vec3>,
    now: Vec<Vec3>,
    fresh: Vec<Vec3>,
    paint: Vec<bool>,
    /// The side from which a point can be reached and how much surface it stands for.
    side: Vec<(u8, f32)>,
    wet: Vec<f32>,
    id: Option<MeshId>,
    dirty: bool,
}

pub struct Coat {
    layers: Vec<Layer>,
    radius: f32,
    /// Seconds since the start, and since everything is covered.
    age: f32,
    over: Option<f32>,
    /// Where the brush is, and how much of it can be seen.
    brush: Option<Mat4>,
    last: Mat4,
    seen: f32,
    color: Vec3,
    spray: bool,
    tool: Vec<(MeshId, Pass)>,
    hair: Vec<(MeshId, Pass)>,
}

fn color(c: [u8; 4]) -> Vec3 {
    Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32)
}

/// Splits long edges until all of them are shorter than `limit`.
fn finer(from: &[Vertex], limit: f32) -> Vec<Vertex> {
    let mut todo: Vec<[Vertex; 3]> = from.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect();
    let mut out = vec![];
    while let Some(t) = todo.pop() {
        let long = |i: usize| Vec3::from(t[i].pos).distance_squared(t[(i + 1) % 3].pos.into());
        let i = (0..3).max_by(|a, b| long(*a).total_cmp(&long(*b))).unwrap_or(0);
        if long(i) <= limit * limit {
            out.extend(t);
            continue;
        }
        let (a, b, c) = (t[i], t[(i + 1) % 3], t[(i + 2) % 3]);
        let mid = |a: f32, b: f32| (a + b) * 0.5;
        let mut m = a;
        for k in 0..3 {
            m.pos[k] = mid(a.pos[k], b.pos[k]);
        }
        for k in 0..4 {
            m.nrm[k] = ((i16::from(a.nrm[k]) + i16::from(b.nrm[k])) / 2) as i8;
        }
        m.uv = [mid(a.uv[0], b.uv[0]), mid(a.uv[1], b.uv[1])];
        todo.extend([[a, m, c], [m, b, c]]);
    }
    out
}

/// What the repair left behind: dull paint, and patches of filler.
fn worn(c: Vec3, p: Vec3) -> Vec3 {
    let n = (p.x * 3.1 + p.y * 1.7 + 0.6).sin() * (p.y * 2.9 - p.z * 2.3 + p.x).sin() + 0.35 * (p.x * 9.0 - p.y * 7.0).sin() * (p.y * 8.0 + p.z * 5.0).sin();
    let patch = ((n - 0.28) / 0.12).clamp(0.0, 1.0);
    let dull = c.lerp(Vec3::new(150.0, 142.0, 136.0), 0.34);
    dull.lerp(Vec3::new(214.0, 204.0, 190.0), patch * 0.85)
}

fn painted(level: &Level, color: Option<u32>) -> Level {
    let mut l = level.clone();
    paint::apply(&mut l, &Look { paint: color, sticker: None });
    l
}

impl Coat {
    /// `plain` is the object as it was made, `now` what lies on the bench.
    pub fn new(plain: &Level, now: &Level, look: Option<u32>, spray: bool) -> Coat {
        let size = plain.size;
        let marks = [0x010203, 0x030201].map(|c| painted(plain, Some(c)));
        let parts: Vec<(usize, Vec<Vertex>, Vec<Vertex>)> = (0..plain.parts.len()).filter_map(|i| {
            let [a, b] = [0, 1].map(|k| Mesh::build(&marks[k].parts[i].shape).solid);
            a.iter().zip(&b).any(|(a, b)| a.col != b.col).then_some((i, a, b))
        }).collect();
        // As fine as the number of points allows.
        let mut limit = size * 0.075;
        while parts.iter().map(|p| finer(&p.1, limit).len()).sum::<usize>() > MOST && limit < size {
            limit *= 1.3;
        }
        let views = paint::Views::new(plain);
        let layers = parts.into_iter().map(|(part, a, b)| {
            let (a, b) = (finer(&a, limit), finer(&b, limit));
            let at = Vec3::from(plain.parts[part].at);
            let paint: Vec<bool> = a.iter().zip(&b).map(|(a, b)| a.col != b.col).collect();
            let points = finer(&Mesh::build(&now.parts[part].shape).solid, limit);
            let first: Vec<Vec3> = points.iter().map(|v| color(v.col)).collect();
            let k = 3.6 / size;
            let dull = points.iter().zip(&paint).zip(&first).map(|((v, on), c)| if *on { worn(*c, (Vec3::from(v.pos) + at) * k) } else { *c }).collect();
            let area: Vec<f32> = points.chunks_exact(3).flat_map(|t| {
                let [a, b, c] = [0, 1, 2].map(|i| Vec3::from(t[i].pos));
                [(b - a).cross(c - a).length() / 6.0; 3]
            }).collect();
            let side = points.iter().zip(&paint).zip(&area).map(|((v, on), area)| {
                let n = Vec3::new(f32::from(v.nrm[0]), f32::from(v.nrm[1]), f32::from(v.nrm[2])) / 127.0;
                views.open(Vec3::from(v.pos) + at, n).filter(|_| *on).map_or((0, 0.0), |s| (s as u8, *area))
            }).collect();
            let n = points.len();
            Layer { part, at, points, first, now: dull, fresh: vec![], paint, side, wet: vec![0.0; n], id: None, dirty: true }
        }).collect();
        let mut c = Coat { layers, radius: size * if spray { 0.3 } else { 0.19 }, age: 0.0, over: None, brush: None, last: Mat4::IDENTITY, seen: 0.0, color: Vec3::ONE, spray, tool: vec![], hair: vec![] };
        c.choose(plain, look, limit);
        c
    }

    /// Another colour: what is painted already has to be covered again.
    fn choose(&mut self, plain: &Level, look: Option<u32>, limit: f32) {
        let level = painted(plain, look);
        for l in &mut self.layers {
            l.fresh = finer(&Mesh::build(&level.parts[l.part].shape).solid, limit).iter().map(|v| color(v.col)).collect();
            l.wet.fill(0.0);
        }
        self.color = crate::theme::rgb(paint::original(&level));
        self.over = None;
    }

    pub fn recolour(&mut self, plain: &Level, look: Option<u32>) {
        let long = self.layers.iter().flat_map(|l| l.points.chunks_exact(3)).flat_map(|t| [0, 1, 2].map(|i| Vec3::from(t[i].pos).distance(t[(i + 1) % 3].pos.into()))).fold(0.0, f32::max);
        // The same grid as before: the number of points tells.
        let mut limit = plain.size * 0.075;
        while limit < long {
            limit *= 1.3;
        }
        self.choose(plain, look, limit);
        debug_assert!(self.layers.iter().all(|l| l.fresh.len() == l.points.len()));
    }

    /// The brush touches the object at `p`, both in the coordinates of the object. Returns whether something changed.
    pub fn stroke(&mut self, p: Vec3) -> bool {
        if self.over.is_some() {
            return false;
        }
        let mut any = false;
        for l in &mut self.layers {
            let near = p - l.at;
            for i in 0..l.points.len() {
                let d = near.distance_squared(l.points[i].pos.into());
                if d > self.radius * self.radius || !l.paint[i] {
                    continue;
                }
                let a = ((1.0 - d.sqrt() / self.radius) * 2.4).min(1.0);
                l.now[i] = l.now[i].lerp(l.fresh[i], a);
                l.wet[i] = l.wet[i].max(a);
                (l.dirty, any) = (true, true);
            }
        }
        if any && self.share() >= 1.0 {
            self.finish();
        }
        any
    }

    fn sum(&self, open: bool, side: Option<usize>) -> f32 {
        self.layers.iter().flat_map(|l| l.side.iter().zip(&l.wet)).filter(|(s, w)| side.is_none_or(|k| s.0 as usize == k) && (!open || **w < 0.45)).map(|(s, _)| s.1).sum()
    }

    /// How much is done, 0 to 1.
    pub fn share(&self) -> f32 {
        if self.over.is_some() { 1.0 } else { ((1.0 - self.sum(true, None) / self.sum(false, None).max(1e-6)) / ENOUGH).min(1.0) }
    }

    /// Where to go on, once hardly anything is left on the sides that face the player.
    pub fn next_side(&self, turn: Quat) -> Option<Vec3> {
        if self.over.is_some() {
            return None;
        }
        let all = self.sum(false, None);
        let left = paint::SIDES.map(|d| ((turn * d).dot(TO_EYE) > 0.4, d));
        let rest: Vec<f32> = (0..left.len()).map(|i| self.sum(true, Some(i))).collect();
        let seen: f32 = left.iter().zip(&rest).filter(|l| l.0 .0).map(|l| l.1).sum();
        let best = (0..left.len()).filter(|&i| !left[i].0).max_by(|a, b| rest[*a].total_cmp(&rest[*b]))?;
        (seen < all * 0.035 && rest[best] > all * 0.03).then_some(left[best].1)
    }

    /// Covers everything that is left.
    pub fn finish(&mut self) {
        self.over.get_or_insert(0.0);
        self.brush = None;
    }

    pub fn finished(&self) -> bool {
        self.over.is_some()
    }

    /// Returns true when the paint is dry.
    pub fn update(&mut self, dt: f32) -> bool {
        let old = self.age;
        self.age += dt;
        if old < 0.6 {
            self.layers.iter_mut().for_each(|l| l.dirty = true);
        }
        self.seen = (self.seen + if self.brush.is_some() { dt * 9.0 } else { -dt * 6.0 }).clamp(0.0, 1.0);
        let Some(t) = &mut self.over else { return false };
        *t += dt;
        let k = 1.0 - (-dt * 7.0).exp();
        for l in &mut self.layers {
            for (now, fresh) in l.now.iter_mut().zip(&l.fresh) {
                *now = now.lerp(*fresh, k);
            }
            l.dirty = true;
        }
        *t > 0.8
    }

    /// Puts the brush at a point of the world, or away.
    pub fn hold(&mut self, at: Option<(Vec3, Vec3)>) {
        self.brush = at.map(|(p, normal)| {
            let lean = (normal * 0.55 + TO_EYE * 0.7 + Vec3::new(0.75, 0.0, 0.0)).normalize();
            let off = if self.spray { 0.42 } else { 0.0 };
            Mat4::from_scale_rotation_translation(Vec3::splat(1.0), Quat::from_rotation_arc(Vec3::Z, lean), p + lean * off)
        });
        if let Some(m) = self.brush {
            self.last = m;
        }
    }

    /// How much a point of a part is covered, 0 to 1.
    pub fn covers(&self, part: usize, p: Vec3) -> Option<f32> {
        let l = self.layers.iter().find(|l| l.part == part)?;
        if self.over.is_some() {
            return Some(1.0);
        }
        let i = (0..l.points.len()).min_by(|a, b| p.distance_squared(l.points[*a].pos.into()).total_cmp(&p.distance_squared(l.points[*b].pos.into())))?;
        Some(l.wet[i])
    }

    pub fn parts(&self) -> impl Iterator<Item = usize> + '_ {
        self.layers.iter().map(|l| l.part)
    }

    pub fn mesh(&self, part: usize) -> Option<MeshId> {
        self.layers.iter().find(|l| l.part == part)?.id
    }

    /// Sends what has changed to the graphics card.
    pub fn refresh(&mut self, gfx: &mut Gfx) {
        let k = (self.age / 0.6).min(1.0);
        for l in self.layers.iter_mut().filter(|l| l.dirty || l.id.is_none()) {
            for (i, v) in l.points.iter_mut().enumerate() {
                let c = l.first[i].lerp(l.now[i], k);
                v.col = [c.x as u8, c.y as u8, c.z as u8, v.col[3]];
            }
            match l.id {
                Some(id) => gfx.update(id, &l.points),
                None => l.id = Some(gfx.add(&l.points)),
            }
            l.dirty = false;
        }
        if self.tool.is_empty() {
            let (tool, hair) = if self.spray { sprayer() } else { brush() };
            self.tool = upload(gfx, &Mesh::build(&tool));
            self.hair = upload(gfx, &Mesh::build(&hair));
        }
    }

    pub fn draws(&self, out: &mut Vec<Draw>) {
        if self.seen <= 0.0 {
            return;
        }
        let m = self.last * Mat4::from_scale(Vec3::splat(self.seen * 0.95));
        out.extend(self.tool.iter().map(|&(id, pass)| Draw::new(id, m, pass)));
        out.extend(self.hair.iter().map(|&(id, pass)| {
            let mut d = Draw::new(id, m, pass);
            d.tint = self.color.extend(if pass == Pass::Glass { 0.4 } else { 1.0 });
            d
        }));
    }

    /// The meshes that are not needed any more.
    pub fn meshes(&mut self) -> Vec<MeshId> {
        self.layers.iter_mut().filter_map(|l| l.id.take()).chain(self.tool.drain(..).chain(self.hair.drain(..)).map(|m| m.0)).collect()
    }
}

/// A flat brush, its tip at zero. The hair is white and takes the colour of the paint.
fn brush() -> (Vec<crate::model::Shape>, Vec<crate::model::Shape>) {
    (vec![
        block(0.44, 0.17, 0.2, kit::SILVER, [0.0, 0.0, 0.5]), block(0.46, 0.19, 0.04, kit::STEEL, [0.0, 0.0, 0.44]), block(0.46, 0.19, 0.04, kit::STEEL, [0.0, 0.0, 0.56]),
        block(0.4, 0.13, 0.16, kit::WOOD, [0.0, 0.0, 0.66]), cone(0.13, 0.06, 0.3, kit::WOOD, [0.0, 0.0, 0.88], Z), tube(&[[0.0, 0.0, 0.95], [0.0, 0.0, 1.3], [0.0, 0.0, 1.62]], 0.075, kit::WOOD),
        rod(0.08, 0.16, kit::CORAL, [0.0, 0.0, 1.58], Z),
    ], vec![block(0.42, 0.14, 0.3, kit::WHITE, [0.0, 0.0, 0.29]), block(0.36, 0.09, 0.24, kit::WHITE, [0.0, 0.0, 0.13])])
}

/// A small spray gun with a cup of paint and the mist in front of it.
fn sprayer() -> (Vec<crate::model::Shape>, Vec<crate::model::Shape>) {
    (vec![
        cone(0.05, 0.1, 0.14, kit::BRASS, [0.0, 0.0, 0.07], Z), rod(0.12, 0.62, kit::SILVER, [0.0, 0.0, 0.44], Z), rod(0.14, 0.08, kit::DARK, [0.0, 0.0, 0.78], Z),
        block(0.16, 0.72, 0.2, kit::CORAL, [0.0, -0.4, 0.62]).turned(-14.0, 0.0, 0.0), block(0.05, 0.26, 0.05, kit::DARK, [0.0, -0.2, 0.4]).turned(16.0, 0.0, 0.0),
        rod(0.06, 0.14, kit::STEEL, [0.0, 0.17, 0.42], Y), rod(0.22, 0.05, kit::DARK, [0.0, 0.64, 0.42], Y), rod(0.03, 0.4, kit::STEEL, [0.0, 0.0, 0.62], X),
    ], vec![rod(0.2, 0.38, kit::WHITE, [0.0, 0.43, 0.42], Y), cone(0.24, 0.03, 0.42, kit::WHITE, [0.0, 0.0, -0.21], Z).glass(0.4)])
}

/// For the shop.
pub fn sprayer_shapes() -> Vec<crate::model::Shape> {
    let (mut s, mut cup) = sprayer();
    cup[0].color = kit::TEAL;
    s.push(cup.swap_remove(0));
    s.iter_mut().for_each(|s| s.at[1] += 0.85);
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::levels;

    #[test]
    fn every_object_can_be_painted() {
        for l in levels::ALL {
            let level = l();
            let mut c = Coat::new(&level, &level, Some(kit::TEAL), false);
            let n: usize = c.layers.iter().map(|l| l.points.len()).sum();
            assert!(n > 500 && n <= MOST * 2, "{}: {n} points", level.id);
            assert_eq!(c.share(), 0.0);
            c.recolour(&level, None);
            assert!(c.layers.iter().all(|l| l.fresh.len() == l.points.len()), "{}", level.id);
            c.recolour(&level, Some(kit::PLUM));
            // Touching what can be reached is enough.
            let spots: Vec<Vec3> = c.layers.iter().flat_map(|l| l.points.iter().zip(&l.side).filter(|s| s.1 .1 > 0.0).map(|p| Vec3::from(p.0.pos) + l.at)).collect();
            assert!(!spots.is_empty(), "{}: nothing can be reached", level.id);
            let mut strokes = 0;
            for p in spots {
                let near = c.layers.iter().any(|l| l.points.iter().zip(&l.wet).any(|(v, w)| *w > 0.45 && (Vec3::from(v.pos) + l.at).distance(p) < 0.02));
                if !near && !c.finished() {
                    c.stroke(p);
                    strokes += 1;
                }
            }
            println!("{}: {n} points, {strokes} strokes", level.id);
            assert!(c.finished() && strokes < 420, "{}: {strokes} strokes, {}", level.id, c.share());
            assert!(!c.update(0.1));
            (0..30).for_each(|_| { c.update(0.05); });
            let l = &c.layers[0];
            assert!(l.now.iter().zip(&l.fresh).all(|(a, b)| a.distance(*b) < 1.0));
        }
    }

    #[test]
    fn small_triangles_cover_the_same_surface() {
        let m = Mesh::build(&[block(1.0, 2.0, 0.5, kit::TEAL, kit::O)]).solid;
        let area = |v: &[Vertex]| v.chunks_exact(3).map(|t| (Vec3::from(t[1].pos) - Vec3::from(t[0].pos)).cross(Vec3::from(t[2].pos) - Vec3::from(t[0].pos)).length()).sum::<f32>();
        let f = finer(&m, 0.2);
        assert!(f.len() > m.len() && (area(&f) - area(&m)).abs() < 1e-3);
    }
}
