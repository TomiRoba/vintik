//! The room with the living shelf, and the shop for it.

use crate::app::{ease, Icon};
use crate::bench::{upload, Bench, Cue};
use crate::canvas::{rect, Canvas, Face, Rect};
use crate::gfx::{Draw, Gfx, MeshId, Pass};
use crate::keep::Keep;
use crate::kit::*;
use crate::lang::Lang;
use crate::levels;
use crate::mesh::{Mesh, Vertex};
use crate::model::{Alive, Tool, Voice, WHOLE};
use crate::paint;
use crate::season::{chance, Time};
use crate::theme::{blend, THEMES};
use glam::{vec2, vec3, Mat4, Quat, Vec2, Vec3, Vec4};
use std::collections::HashSet;
use std::f32::consts::{PI, TAU};

/// Every text of this module, so that tests can look for missing translations.
pub const TEXTS: &[&str] = &[
    "My room", "Cosy things", "For the room", "For the table", "In use", "Put away", "Coins for the repair: {}", "Mend something, and it will stand here",
    "Floor lamp", "Soft rug", "Rubber plant", "Painting", "Garland", "Curtains", "Armchair", "Teapot", "Stool", "Dotted mug", "Striped mug", "Sea tools", "Berry tools",
    "For work", "Fast screwdriver", "Glue gun", "Soft cloth", "Oil pump", "Hot iron", "Winding crank", "Spray gun",
];

// --- coins and things -----------------------------------------------------

/// The meshes of one thing.
type Pieces = Vec<(MeshId, Pass)>;

/// Something to buy with coins of the game.
pub struct Ware {
    pub id: &'static str,
    pub name: &'static str,
    pub price: u32,
    /// Of the mugs and of the tool sets only one is in use. Things without a group stand in the room.
    pub group: Option<&'static str>,
}

const fn ware(id: &'static str, name: &'static str, price: u32, group: Option<&'static str>) -> Ware {
    Ware { id, name, price, group }
}

pub const WARES: &[Ware] = &[
    ware("stool", "Stool", 15, None), ware("teapot", "Teapot", 20, None), ware("plant", "Rubber plant", 20, None),
    ware("painting", "Painting", 25, None), ware("rug", "Soft rug", 30, None), ware("curtains", "Curtains", 30, None),
    ware("garland", "Garland", 35, None), ware("lamp", "Floor lamp", 40, None), ware("armchair", "Armchair", 60, None),
    ware("mug-dots", "Dotted mug", 15, Some("mug")), ware("mug-stripes", "Striped mug", 15, Some("mug")),
    ware("tools-sea", "Sea tools", 45, Some("tools")), ware("tools-berry", "Berry tools", 45, Some("tools")),
    // Everything here makes the work faster, see `rack::Help`.
    ware("pro-cloth", "Soft cloth", 30, Some("pro")), ware("pro-glue", "Glue gun", 35, Some("pro")), ware("pro-driver", "Fast screwdriver", 40, Some("pro")),
    ware("pro-oil", "Oil pump", 40, Some("pro")), ware("pro-iron", "Hot iron", 45, Some("pro")), ware("pro-crank", "Winding crank", 45, Some("pro")),
    ware("pro-spray", "Spray gun", 55, Some("pro")),
];

/// Coins for a finished repair; `effort` is the time it takes in seconds, see `repair::effort`.
pub fn pay(first: bool, effort: f32) -> u32 {
    let long = ((effort - crate::repair::LONG) / 5.0).clamp(0.0, 10.0) as u32;
    if first { 20 + long } else { 10 + long / 2 }
}

/// What a player gets who mended this many things before there were coins.
pub fn welcome(mended: usize) -> u32 {
    mended as u32 * 20
}

/// Buys a thing, or takes it out or away when it is owned already. Returns false without enough coins.
pub fn choose(keep: &mut Keep, w: &Ware) -> bool {
    if !keep.own.contains(w.id) {
        if keep.coins < w.price {
            return false;
        }
        keep.coins -= w.price;
        keep.own.insert(w.id.into());
    } else if keep.used.remove(w.id) {
        return true;
    }
    if w.group.is_some_and(|g| g != "pro") {
        for other in WARES.iter().filter(|o| o.group == w.group) {
            keep.used.remove(other.id);
        }
    }
    keep.used.insert(w.id.into());
    true
}

/// The shapes of a thing, standing around the origin.
fn shapes(id: &str) -> Vec<Shape> {
    match id {
        "stool" => {
            let mut s = vec![rod(0.36, 0.12, CORAL, [0.0, 0.72, 0.0], Y), rod(0.33, 0.06, WOOD, [0.0, 0.63, 0.0], Y), torus(0.26, 0.025, WALNUT, [0.0, 0.26, 0.0], Y)];
            for i in 0..4 {
                let a = (45.0 + i as f32 * 90.0f32).to_radians();
                s.push(tube(&[[a.cos() * 0.22, 0.62, a.sin() * 0.22], [a.cos() * 0.32, 0.0, a.sin() * 0.32]], 0.04, WOOD));
            }
            s
        }
        "teapot" => vec![
            blob(0.24, [1.0, 0.82, 1.0], TEAL, [0.0, 0.2, 0.0]), rod(0.13, 0.03, MINT, [0.0, 0.385, 0.0], Y), ball(0.045, CREAM, [0.0, 0.43, 0.0]),
            tube(&[[-0.18, 0.16, 0.0], [-0.3, 0.2, 0.0], [-0.35, 0.33, 0.0], [-0.42, 0.36, 0.0]], 0.035, TEAL),
            tube(&[[0.18, 0.3, 0.0], [0.33, 0.32, 0.0], [0.35, 0.18, 0.0], [0.2, 0.11, 0.0]], 0.028, TEAL),
            hoop(0.236, 0.2, 0.05, CREAM, [0.0, 0.2, 0.0], Y),
        ],
        "plant" => {
            let mut s = vec![cone(0.2, 0.29, 0.42, CORAL, [0.0, 0.23, 0.0], Y), rod(0.32, 0.1, CORAL, [0.0, 0.46, 0.0], Y), rod(0.27, 0.03, WALNUT, [0.0, 0.51, 0.0], Y)];
            for i in 0..9 {
                let a = i as f32 * 2.4;
                let (h, r) = (0.75 + i as f32 * 0.13, 0.36 - i as f32 * 0.02);
                let tip = [a.cos() * r, h + 0.12, a.sin() * r * 0.7];
                s.push(tube(&[[0.0, 0.5, 0.0], [a.cos() * 0.08, h * 0.75, a.sin() * 0.08], tip], 0.018, GREEN));
                let lean = -a.cos() * 42.0;
                s.push(blob(0.24, [0.5, 1.0, 0.16], if i % 3 == 0 { 0x79B36B } else { GREEN }, [tip[0] * 1.25, tip[1] + 0.1, tip[2] * 1.25]).turned(-a.sin() * 26.0, a.sin() * 20.0, lean));
            }
            s
        }
        "painting" => vec![
            frame(1.2, 0.92, 0.1, 0.05, 0.09, BRASS, [0.0, 0.0, 0.05]), block(1.06, 0.8, 0.03, 0xF6D3A4, [0.0, 0.0, 0.03]),
            // Hills, the sea and a low sun.
            block(1.02, 0.24, 0.02, 0x5F9FB0, [0.0, -0.26, 0.045]), rod(0.13, 0.02, CORAL, [0.2, -0.06, 0.042], Z),
            blob(0.34, [1.0, 0.5, 0.05], 0x4E7F76, [-0.18, -0.16, 0.044]), blob(0.22, [1.0, 0.5, 0.05], 0x3C6470, [0.33, -0.15, 0.05]),
            block(0.22, 0.012, 0.01, CREAM, [0.18, -0.22, 0.058]), block(0.14, 0.012, 0.01, CREAM, [0.21, -0.28, 0.058]),
        ],
        "rug" => {
            let mut s = vec![];
            for (r, h, c) in [(1.0, 0.02, 0xC9604F), (0.86, 0.03, CREAM), (0.76, 0.04, TEAL), (0.5, 0.05, MUSTARD), (0.36, 0.06, 0xC9604F), (0.14, 0.07, CREAM)] {
                s.push(plate(r * 2.9, r * 1.5, 0.03, r * 0.75, c, [0.0, 0.0, 0.0]).turned(-90.0, 0.0, 0.0));
                s.last_mut().expect("just added").at[1] = h;
            }
            s
        }
        "curtains" => {
            let mut s = vec![rod(0.035, 2.3, BRASS, [0.0, 0.86, 0.2], X), ball(0.07, BRASS, [-1.17, 0.86, 0.2]), ball(0.07, BRASS, [1.17, 0.86, 0.2])];
            for side in [-1.0, 1.0] {
                for i in 0..5 {
                    let x = side * (0.68 + i as f32 * 0.1);
                    let c = if i % 2 == 0 { CORAL } else { 0xD5654F };
                    // Gathered by a band in the lower half.
                    let waist = side * (0.98 + (i as f32 - 2.0) * 0.045);
                    s.push(tube(&[[x, 0.84, 0.2], [x, 0.3, 0.2], [waist, -0.3, 0.2]], 0.062, c));
                    s.push(tube(&[[waist, -0.3, 0.2], [x + side * 0.02, -0.7, 0.2], [x + side * 0.03, -0.98, 0.2]], 0.062, c));
                }
                s.push(block(0.32, 0.09, 0.19, MUSTARD, [side * 0.98, -0.3, 0.2]));
            }
            s
        }
        "lamp" => vec![
            rod(0.3, 0.06, WALNUT, [0.0, 0.03, 0.0], Y), rod(0.03, 2.0, BRASS, [0.0, 1.0, 0.0], Y), ball(0.13, 0xFFE3A4, [0.0, 2.02, 0.0]).lit(),
            cone(0.46, 0.27, 0.56, 0xF9DDA0, [0.0, 2.05, 0.0], Y).lit(), torus(0.455, 0.022, CORAL, [0.0, 1.78, 0.0], Y), torus(0.27, 0.02, CORAL, [0.0, 2.33, 0.0], Y),
            rod(0.008, 0.3, BRASS, [0.18, 1.64, 0.14], Y), ball(0.028, CORAL, [0.18, 1.48, 0.14]),
        ],
        "armchair" => {
            let (c, d) = (0x4F9A95, 0x3F827E);
            vec![
                block(1.3, 0.34, 1.05, d, [0.0, 0.42, 0.0]), block(0.92, 0.24, 0.9, c, [0.0, 0.66, 0.12]), plate(1.24, 1.05, 0.32, 0.3, c, [0.0, 1.05, -0.42]).turned(-9.0, 0.0, 0.0),
                rod(0.17, 1.05, c, [-0.62, 0.82, 0.02], Z), rod(0.17, 1.05, c, [0.62, 0.82, 0.02], Z), block(0.3, 0.5, 1.0, d, [-0.62, 0.55, 0.0]), block(0.3, 0.5, 1.0, d, [0.62, 0.55, 0.0]),
                rod(0.1, 0.02, MUSTARD, [-0.62, 0.82, 0.55], Z), rod(0.1, 0.02, MUSTARD, [0.62, 0.82, 0.55], Z),
                plate(0.56, 0.5, 0.18, 0.12, MUSTARD, [0.12, 0.98, -0.14]).turned(-18.0, 0.0, 12.0), ball(0.035, DARK, [0.12, 1.1, -0.17]), ball(0.035, DARK, [0.12, 0.98, -0.045]),
                cone(0.04, 0.07, 0.26, WALNUT, [-0.5, 0.13, 0.4], Y), cone(0.04, 0.07, 0.26, WALNUT, [0.5, 0.13, 0.4], Y),
            ]
        }
        "mug-dots" => crate::rack::mug_of(1),
        "mug-stripes" => crate::rack::mug_of(2),
        "tools-sea" => tools(1),
        "tools-berry" => tools(2),
        "pro-driver" => upright(Tool::Driver),
        "pro-glue" => upright(Tool::Glue),
        "pro-oil" => upright(Tool::Oil),
        "pro-iron" => upright(Tool::Iron),
        "pro-crank" => upright(Tool::Spool),
        "pro-spray" => crate::coat::sprayer_shapes(),
        "pro-cloth" => vec![
            block(1.3, 0.13, 0.9, SKY, [0.0, 0.07, 0.0]), block(1.24, 0.12, 0.86, WHITE, [0.02, 0.19, 0.0]), block(1.2, 0.13, 0.84, 0x9CCBE0, [-0.01, 0.31, 0.01]),
            block(0.12, 0.01, 0.85, CORAL, [0.36, 0.38, 0.01]), block(0.12, 0.01, 0.85, CORAL, [0.18, 0.38, 0.01]),
        ],
        _ => vec![],
    }
}

/// A better tool that stands on its tip.
fn upright(t: Tool) -> Vec<Shape> {
    let mut s = crate::rack::better(t);
    for p in &mut s {
        // Forward becomes up.
        p.at = [p.at[0], p.at[2], -p.at[1]];
        p.turn = [p.turn[0] - 90.0, p.turn[1], p.turn[2]];
    }
    s
}

/// A tool set for the shop: a screwdriver in its dish.
fn tools(set: usize) -> Vec<Shape> {
    let mut s = crate::rack::dish();
    let (mut d, _) = crate::rack::tool(Tool::Driver);
    for p in &mut d {
        // Leaning over the rim.
        let q = Quat::from_rotation_x(-1.12);
        p.at = (q * Vec3::from(p.at) + vec3(0.0, 0.1, -0.5)).into();
        p.turn = [-64.2, 0.0, 0.0];
    }
    s.append(&mut d);
    crate::rack::dress(&mut s, set);
    s
}

// --- the shelf ------------------------------------------------------------

const ROW: f32 = 1.62;
const CELL: f32 = 1.5;
/// The boards begin this high above the floor.
const FLOOR: f32 = 3.3;
/// Wall above the highest board, behind the buttons.
const HEAD: f32 = 1.0;
const FOV: f32 = 28.0;
/// Everything is small here, so that it needs fewer triangles than on the workbench.
const DETAIL: f32 = 0.55;
/// Towards the eye.
const LOOK: Vec3 = vec3(0.0, 0.28, 0.96);

/// A moving part of an object.
struct Limb {
    mesh: Pieces,
    at: Vec3,
    turn: Quat,
    moves: Vec<Alive>,
    /// Small parts do without a shadow.
    small: bool,
}

/// An object on the shelf.
pub struct Thing {
    still: Pieces,
    limbs: Vec<Limb>,
    /// Where light comes out towards the eye.
    front: Option<Vec3>,
    /// Its middle, half width and height, and how it stands: lowest point and scale.
    base: Vec3,
    scale: f32,
    yaw: f32,
    whole: Vec<Alive>,
    voice: Voice,
    pub on: bool,
    /// How much it is at work, 0 to 1, and for how long.
    shine: f32,
    time: f32,
    hop: f32,
    age: f32,
    sing: f32,
}

#[derive(Default)]
pub struct Room {
    things: Vec<Option<Thing>>,
    /// Chalk outlines of what is still missing.
    gaps: Vec<Option<MeshId>>,
    house: Pieces,
    /// The first ones of them throw no shadow.
    wall: usize,
    halo: Option<MeshId>,
    /// Snow or leaves behind the window.
    fall: Option<(Time, MeshId)>,
    shape: (usize, i32, usize),
    wares: Vec<(&'static str, Pieces, f32)>,
    time: f32,
    pub shop: bool,
    shop_k: f32,
    /// Things for the room, for the table or for work.
    pub page: usize,
    /// A thing that is too expensive shakes its price for a moment.
    poor: (usize, f32),
    coins: f32,
    notes: Vec<(Vec3, f32, u32)>,
}

struct Eye {
    vp: Mat4,
    pos: Vec3,
    target: Vec3,
    columns: usize,
    rows: usize,
    wide: f32,
    high: f32,
    /// Largest useful scroll in points.
    max: f32,
}

impl Eye {
    fn project(&self, p: Vec3, c: &Canvas) -> Vec2 {
        let q = self.vp.project_point3(p);
        vec2((q.x * 0.5 + 0.5) * c.size.x, (0.5 - q.y * 0.5) * c.size.y)
    }
}

/// Number of columns and rows, and the width in units, for a screen.
fn layout(size: Vec2, n: usize) -> (usize, usize, f32) {
    let aspect = size.x / size.y;
    let columns = if aspect < 0.72 { 3 } else if aspect < 1.5 { 4 } else { 6 };
    // The front of the boards is nearer to the eye, more so on a wide screen.
    (columns, n.div_ceil(columns), columns as f32 * CELL + if columns > 3 { 1.3 } else { 0.5 })
}

fn eye(size: Vec2, scroll: f32) -> Eye {
    let (columns, rows, wide) = layout(size, levels::count());
    let high = wide * size.y / size.x;
    // The floor in front of the wall reaches further down.
    let (top, low) = (FLOOR + rows as f32 * ROW + HEAD, -0.95);
    let max = (top - low - high).max(0.0);
    let start = if max > 0.0 { top } else { low + high };
    let scale = size.x / wide;
    let target = vec3(0.0, start - high * 0.5 - (scroll / scale).clamp(-0.3, max + 0.3), 0.0);
    let dist = high * 0.5 / (FOV.to_radians() * 0.5).tan();
    let dir = LOOK.normalize();
    let pos = target + dir * dist;
    let vp = Mat4::perspective_rh_gl(FOV.to_radians(), size.x / size.y, dist * 0.4, dist * 2.0) * Mat4::look_at_rh(pos, target, Vec3::Y);
    Eye { vp, pos, target, columns, rows, wide, high, max: max * scale }
}

impl Eye {
    /// Where the object of this number stands.
    fn spot(&self, i: usize) -> Vec3 {
        let (c, r) = (i % self.columns, i / self.columns);
        vec3((c as f32 - (self.columns as f32 - 1.0) * 0.5) * CELL, FLOOR + (self.rows - 1 - r) as f32 * ROW, 0.56)
    }

    fn sees(&self, y: f32, high: f32) -> bool {
        let half = self.high * 0.5 + 0.7;
        y < self.target.y + half && y + high > self.target.y - half
    }
}

/// Puts a mesh into another one.
fn append(to: &mut Mesh, m: &Mesh, at: Mat4) {
    let q = Quat::from_mat4(&at);
    let turned = |v: &Vertex| {
        let n = q * vec3(v.nrm[0] as f32, v.nrm[1] as f32, v.nrm[2] as f32);
        Vertex { pos: at.transform_point3(v.pos.into()).into(), nrm: [n.x as i8, n.y as i8, n.z as i8, v.nrm[3]], ..*v }
    };
    to.solid.extend(m.solid.iter().map(turned));
    to.lit.extend(m.lit.iter().map(turned));
    to.glass.extend(m.glass.iter().map(turned));
}

/// Which meshes can be seen from the front: most of an object is hidden inside it.
fn seen(all: &[(Mesh, Mat4)]) -> Vec<bool> {
    const N: usize = 110;
    let mut out = vec![false; all.len()];
    let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
    for (m, at) in all {
        for v in m.solid.iter().chain(&m.lit).chain(&m.glass) {
            let p = at.transform_point3(v.pos.into());
            (lo, hi) = (lo.min(p), hi.max(p));
        }
    }
    let (mid, r) = ((lo + hi) * 0.5, (hi - lo).length() * 0.5);
    for (yaw, pitch) in [(-0.45, 0.3), (0.0, 0.3), (0.45, 0.3), (0.0, 0.75)] {
        let view = Quat::from_rotation_x(pitch) * Quat::from_rotation_y(yaw);
        let mut buffer = vec![(f32::MIN, usize::MAX); N * N];
        for (id, (m, at)) in all.iter().enumerate() {
            for t in m.solid.chunks(3).chain(m.lit.chunks(3)) {
                let [a, b, c] = [0, 1, 2].map(|i| {
                    let p = view * (at.transform_point3(t[i].pos.into()) - mid) / r;
                    vec3((p.x * 0.5 + 0.5) * N as f32, (p.y * 0.5 + 0.5) * N as f32, p.z)
                });
                let area = (b - a).truncate().perp_dot((c - a).truncate());
                if area <= 1e-6 {
                    continue;
                }
                let (lo, hi) = (a.min(b).min(c).max(Vec3::ZERO), a.max(b).max(c));
                for y in lo.y as usize..=(hi.y as usize).min(N - 1) {
                    for x in lo.x as usize..=(hi.x as usize).min(N - 1) {
                        let p = vec2(x as f32 + 0.5, y as f32 + 0.5) - a.truncate();
                        let (u, v) = (p.perp_dot((c - a).truncate()) / area, (b - a).truncate().perp_dot(p) / area);
                        let z = a.z + (b.z - a.z) * u + (c.z - a.z) * v;
                        if u >= 0.0 && v >= 0.0 && u + v <= 1.0 && z > buffer[y * N + x].0 {
                            buffer[y * N + x] = (z, id);
                        }
                    }
                }
            }
        }
        buffer.iter().filter(|b| b.1 < all.len()).for_each(|b| out[b.1] = true);
    }
    all.iter().zip(out).map(|((m, _), o)| o || !m.glass.is_empty()).collect()
}

/// Leaves out triangles that face the wall.
fn front_only(m: &mut Mesh) {
    for list in [&mut m.solid, &mut m.lit] {
        *list = list.chunks(3).filter(|t| {
            let [a, b, c] = [0, 1, 2].map(|i| Vec3::from(t[i].pos));
            let n = (b - a).cross(c - a).normalize_or_zero();
            n.z > -0.5 || n.y > 0.3
        }).flatten().copied().collect();
    }
}

impl Thing {
    pub fn new(i: usize, gfx: &mut Gfx, keep: &Keep) -> Thing {
        let mut level = levels::ALL[i]();
        if let Some(look) = keep.looks.get(level.id) {
            paint::apply(&mut level, look);
        }

        let turn = |p: &Part| if p.kind == crate::model::Kind::Part { Quat::IDENTITY } else { Quat::from_rotation_arc(Vec3::Z, Vec3::from(p.dir).normalize()) };
        let all: Vec<(Mesh, Mat4)> = level.parts.iter().map(|p| (Mesh::detailed(&p.shape, DETAIL), Mat4::from_rotation_translation(turn(p), p.at.into()))).collect();
        let moves = |id: &str| -> Vec<Alive> { level.alive.iter().filter(|a| a.0 == id).map(|a| a.1).collect() };
        let shown = seen(&all);
        let mut still = Mesh::default();
        let (mut limbs, mut front) = (vec![], None);
        let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
        for ((p, (mesh, at)), _) in level.parts.iter().zip(&all).zip(&shown).filter(|(_, s)| **s) {
            let m = moves(&p.id);
            let beam = m.iter().any(|a| matches!(a, Alive::Show));
            if !beam {
                for v in mesh.solid.iter().chain(&mesh.lit).chain(&mesh.glass) {
                    let v = at.transform_point3(v.pos.into());
                    (lo, hi) = (lo.min(v), hi.max(v));
                }
            }
            if beam && mesh.bounds().0.z > 1.0 {
                // It shines into the room: a glow is enough, the cone would end at the eye.
                front = Some(Vec3::from(p.at) + Vec3::Z * 0.75);
            } else if m.is_empty() {
                append(&mut still, mesh, *at);
            } else {
                limbs.push(Limb { mesh: upload(gfx, mesh), at: p.at.into(), turn: turn(p), moves: m, small: beam || mesh.bounds().1 < 0.35 });
            }
        }
        front_only(&mut still);
        let span = hi - lo;
        Thing {
            still: upload(gfx, &still), limbs, front, base: vec3((lo.x + hi.x) * 0.5, lo.y, (lo.z + hi.z) * 0.5),
            scale: (1.26 / span.x).min(1.2 / span.y).min(0.95 / span.z), yaw: level.view.1.to_radians() * 0.75,
            whole: moves(WHOLE), voice: level.voice, on: true, shine: 0.0, time: i as f32 * 1.7, hop: 0.0, age: 0.0, sing: 0.0,
        }
    }

    pub fn release(self, gfx: &mut Gfx) {
        self.still.into_iter().chain(self.limbs.into_iter().flat_map(|l| l.mesh)).for_each(|m| gfx.remove(m.0));
    }

    pub fn update(&mut self, dt: f32) {
        let step = dt * if self.on { 1.4 } else { -2.2 };
        self.shine = (self.shine + step).clamp(0.0, 1.0);
        self.time += dt * self.shine;
        self.age += dt;
        self.hop = (self.hop - dt * 2.2).max(0.0);
        self.sing = (self.sing - dt).max(0.0);
    }

    pub fn draws(&self, at: Vec3, halo: Option<MeshId>, out: &mut Vec<Draw>) {
        let k = ease(self.shine);
        let grow = { let a = (self.age * 2.6).min(1.0) - 1.0; 1.0 + 2.2 * a * a * a + 1.2 * a * a };
        let hop = (self.hop * PI).sin().abs();
        let mut pos = at + Vec3::Y * hop * 0.16;
        let mut rot = Quat::from_rotation_y(self.yaw + (self.hop * TAU).sin() * 0.16);
        for a in &self.whole {
            match a {
                // There is not much room to drive on a shelf.
                Alive::Bob(v) => pos += rot * Vec3::from(*v).clamp_length_max(0.12) * (self.time * 2.6).sin() * k * self.scale,
                Alive::Swing(v) => rot *= Quat::from_scaled_axis(Vec3::from(*v) * (self.time * 30.0).sin() * (self.sing / 1.2).min(1.0)),
                _ => {}
            }
        }
        let squash = vec3(1.0 + (1.0 - hop) * self.hop * 0.05, 1.0 - (1.0 - hop) * self.hop * 0.08, 1.0);
        let m = Mat4::from_scale_rotation_translation(squash * self.scale * grow, rot, pos) * Mat4::from_translation(-self.base);
        put(out, k, &self.still, m, false, false);
        if let (Some(at), Some(id)) = (self.front, halo) {
            put(out, k, &[(id, Pass::Glass)], m * Mat4::from_scale_rotation_translation(Vec3::splat(0.5), Quat::IDENTITY, at), true, true);
            if let Some(d) = out.last_mut() {
                d.tint.w = k;
            }
        }
        for l in &self.limbs {
            let (mut at, mut turn) = (l.at, l.turn);
            let mut beam = false;
            for a in &l.moves {
                match a {
                    Alive::Spin(v) => turn = Quat::from_scaled_axis(Vec3::from(*v) * self.time) * turn,
                    Alive::Swing(v) => turn = Quat::from_scaled_axis(Vec3::from(*v) * (self.time * 5.0).sin() * k) * turn,
                    Alive::Bob(v) => at += Vec3::from(*v) * (self.time * 4.0).sin() * k,
                    Alive::Show => beam = true,
                }
            }
            if !beam || k > 0.02 {
                put(out, k, &l.mesh, m * Mat4::from_rotation_translation(turn, at), beam, l.small);
            }
        }
    }
}

/// Draws a piece of an object that is at work by `k`.
fn put(out: &mut Vec<Draw>, k: f32, mesh: &[(MeshId, Pass)], m: Mat4, beam: bool, small: bool) {
    for &(id, pass) in mesh {
        let mut d = Draw::new(id, m, pass);
        d.shadow &= !small;
        if pass == Pass::Lit {
            d.glow = k;
        }
        if beam {
            d.glow = 0.9;
            d.tint.w = k * 0.2;
        }
        out.push(d);
    }
}

/// A dashed outline of an object, as if drawn on the wall with chalk.
fn outline(i: usize) -> Vec<Vertex> {
    let level = levels::ALL[i]();
    let hidden: Vec<_> = level.alive.iter().filter(|a| matches!(a.1, Alive::Show)).map(|a| a.0).collect();
    let yaw = Quat::from_rotation_y(level.view.1.to_radians() * 0.75);
    let mut p: Vec<Vec2> = vec![];
    for part in level.parts.iter().filter(|p| !hidden.contains(&p.id.as_str())) {
        let m = Mesh::build(&part.shape);
        let turn = if part.kind == crate::model::Kind::Part { Quat::IDENTITY } else { continue };
        // Along the edges too, long ones have nothing between their ends.
        for t in m.solid.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|i| (yaw * (turn * Vec3::from(t[i].pos) + Vec3::from(part.at))).truncate());
            for (a, b) in [(a, b), (b, c), (c, a)] {
                let n = ((b - a).length() / 0.04) as usize + 1;
                p.extend((0..n).map(|i| a.lerp(b, i as f32 / n as f32)));
            }
        }
    }
    let (lo, hi) = p.iter().fold((Vec2::MAX, Vec2::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
    let k = (1.2 / (hi.x - lo.x)).min(1.14 / (hi.y - lo.y));
    let base = vec2((lo.x + hi.x) * 0.5, lo.y);
    // The farthest point in every direction, pulled in where the outline is hollow.
    p.iter_mut().for_each(|v| *v = (*v - base) * k);
    let mid = vec2(0.0, (hi.y - lo.y) * k * 0.5);
    const N: usize = 72;
    let mut far = [0.0f32; N];
    for v in &p {
        let d = *v - mid;
        let a = (d.to_angle() / TAU).rem_euclid(1.0) * N as f32;
        let c = a as usize % N;
        far[c] = far[c].max(d.length());
    }
    let ring: Vec<Vec2> = (0..N).map(|i| {
        let (a, b, c) = (far[(i + N - 1) % N], far[i], far[(i + 1) % N]);
        mid + Vec2::from_angle((i as f32 + 0.5) / N as f32 * TAU) * (a.max(b).max(c) * 0.5 + (a + b + c) / 6.0 + 0.02)
    }).collect();
    let mut out = vec![];
    let mut push = |p: Vec2, a: u8| out.push(Vertex { pos: [p.x, p.y, 0.0], nrm: [0, 0, 127, 0], col: [255, 255, 255, a], uv: [p.x * 0.7, p.y * 0.7] });
    for i in 0..N {
        let (a, b) = (ring[i], ring[(i + 1) % N]);
        [mid, a, b].into_iter().for_each(|p| push(p, 22));
        if i % 3 < 2 {
            let n = (b - a).perp().normalize_or_zero() * 0.013;
            [a + n, a - n, b - n, a + n, b - n, b + n].into_iter().for_each(|p| push(p, 150));
        }
    }
    out
}

/// Light that falls on the wall behind a lamp, fading outwards.
fn halo() -> Vec<Vertex> {
    const N: usize = 40;
    let mut out = vec![];
    let point = |r: f32, i: usize, a: f32| {
        let p = Vec2::from_angle(i as f32 / N as f32 * TAU) * r;
        Vertex { pos: [p.x, p.y, 0.0], nrm: [0, 0, 127, 0], col: [255, 214, 140, (a * 255.0) as u8], uv: [p.x * 0.7, p.y * 0.7] }
    };
    let rings: Vec<(f32, f32)> = (0..=7).map(|i| i as f32 / 7.0).map(|k| (k * 2.1, 0.6 * (1.0 - k) * (1.0 - k))).collect();
    for r in rings.windows(2) {
        for i in 0..N {
            let [a, b, c, d] = [point(r[0].0, i, r[0].1), point(r[1].0, i, r[1].1), point(r[1].0, i + 1, r[1].1), point(r[0].0, i + 1, r[0].1)];
            out.extend([a, b, c, a, c, d]);
        }
    }
    out
}

/// Wall and floor, and the boards, the window and a small table.
fn house(e: &Eye) -> (Vec<Shape>, Vec<Shape>) {
    let (w, top) = (e.wide * 0.5 + 0.9, FLOOR + e.rows as f32 * ROW + HEAD);
    let high = top.max(e.high) + 2.0;
    const WALL: u32 = 0xB4D3C0;
    let mut s = vec![block(w * 2.0, high, 0.4, WALL, [0.0, high * 0.5, -0.2])];
    // Wallpaper with narrow stripes.
    let n = (w * 2.0 / 0.5) as i32;
    for i in -n / 2..=n / 2 {
        s.push(plate(0.2, high, 0.02, 0.0, 0xC3DDCB, [i as f32 * 0.5, high * 0.5, 0.0]));
    }
    // Panelling and the floor.
    s.push(block(w * 2.0, 0.92, 0.1, CREAM, [0.0, 0.46, 0.03]));
    s.push(block(w * 2.0, 0.09, 0.2, WHITE, [0.0, 0.95, 0.06]));
    s.push(block(w * 2.0, 0.16, 0.18, WHITE, [0.0, 0.08, 0.08]));
    for i in -(w / 0.7) as i32..=(w / 0.7) as i32 {
        s.push(plate(0.5, 0.52, 0.03, 0.04, 0xEBD9B6, [i as f32 * 0.7, 0.54, 0.09]));
    }
    for i in 0..5 {
        s.push(block(w * 2.0, 0.08, 0.7, if i % 2 == 0 { 0xB97C55 } else { 0xAE7250 }, [0.0, -0.045, 0.35 + i as f32 * 0.71]));
    }
    // Boards on brackets.
    let wall = std::mem::take(&mut s);
    let long = e.columns as f32 * CELL + 0.16;
    for r in 0..e.rows {
        let y = FLOOR + r as f32 * ROW;
        s.push(block(long, 0.09, 1.02, WOOD, [0.0, y - 0.045, 0.52]));
        s.push(block(long, 0.035, 0.05, 0xC58A63, [0.0, y - 0.03, 1.03]));
        for x in [-1.0, 1.0] {
            let x = x * (long * 0.5 - 0.45);
            s.push(block(0.07, 0.42, 0.07, WALNUT, [x, y - 0.29, 0.05]));
            s.push(tube(&[[x, y - 0.44, 0.08], [x, y - 0.33, 0.45], [x, y - 0.1, 0.72]], 0.035, WALNUT));
        }
    }
    let win = window(e);
    // Evening or morning, the season decides what is behind the panes.
    s.push(block(1.56, 1.5, 0.04, 0xFFF1C8, win + 0.02).lit());
    s.push(frame(1.72, 1.66, 0.14, 0.06, 0.12, WHITE, win + 0.07));
    s.push(block(0.07, 1.5, 0.08, WHITE, win + 0.07));
    s.push(block(1.5, 0.07, 0.08, WHITE, win + 0.07));
    s.push(block(1.9, 0.08, 0.34, WHITE, [win[0], win[1] - 0.86, 0.17]));
    // A small table for the tea.
    let [x, _, z] = tea(e);
    s.push(rod(0.5, 0.07, WOOD, [x, 0.86, z], Y));
    s.push(rod(0.055, 0.8, WALNUT, [x, 0.43, z], Y));
    s.push(rod(0.27, 0.06, WALNUT, [x, 0.03, z], Y));
    (wall, s)
}

/// A point on the wall that can be lifted off it.
#[derive(Clone, Copy)]
struct OnWall(f32, f32);
impl std::ops::Add<f32> for OnWall {
    type Output = V3;
    fn add(self, z: f32) -> V3 {
        [self.0, self.1, z]
    }
}
impl std::ops::Index<usize> for OnWall {
    type Output = f32;
    fn index(&self, i: usize) -> &f32 {
        if i == 0 { &self.0 } else { &self.1 }
    }
}

fn window(e: &Eye) -> OnWall {
    OnWall(-0.23 * e.wide, 2.05)
}

fn tea(e: &Eye) -> V3 {
    [0.2 * e.wide, 0.0, 0.95]
}

/// Where a thing from the shop stands.
fn stand(id: &str, e: &Eye) -> (Vec3, f32) {
    let w = e.wide;
    match id {
        "curtains" => (vec3(window(e).0, 2.12, 0.0), 0.0),
        "painting" => (vec3(0.19 * w, 2.25, 0.0), 0.0),
        "armchair" => (vec3(-0.27 * w, 0.0, 1.0), 0.42),
        "lamp" => (vec3(0.0, 0.0, 0.5), 0.0),
        "teapot" => (Vec3::from(tea(e)) + vec3(0.14, 0.89, -0.05), -0.3),
        // Made for the workbench, `draw` makes them smaller.
        "mug-dots" | "mug-stripes" => (Vec3::from(tea(e)) + vec3(-0.28, 0.895, 0.2), 2.6),
        "plant" => (vec3(0.4 * w, 0.0, 0.72), 0.3),
        "rug" => (vec3(-0.04 * w, 0.0, 1.95), 0.0),
        "stool" => (vec3(0.1 * w, 0.0, 1.75), 0.2),
        _ => (vec3(0.0, FLOOR, 0.0), 0.0),
    }
}

/// Little lights along the edge of every board.
fn garland(e: &Eye) -> Vec<Shape> {
    let mut s = vec![];
    let long = e.columns as f32 * CELL + 0.1;
    for r in 0..e.rows {
        let y = FLOOR + r as f32 * ROW - 0.09;
        let n = e.columns * 2;
        for i in 0..n {
            let x = |k: f32| (i as f32 + k) / n as f32 * long - long * 0.5;
            let at = |k: f32| [x(k), y - 0.17 * (1.0 - (2.0 * k - 1.0).powi(2)), 1.07];
            s.push(tube(&[at(0.0), at(0.25), at(0.5), at(0.75), at(1.0)], 0.011, DARK));
            for (j, k) in [0.2, 0.5, 0.8].into_iter().enumerate() {
                let c = [0xFFD77A, 0xFF9C7A, 0x9FE0C8, 0xFFF1C8][(i * 3 + j + r) % 4];
                let [x, y, z] = at(k);
                s.push(blob(0.042, [1.0, 1.35, 1.0], c, [x, y - 0.05, z]).lit());
            }
        }
    }
    s
}

pub enum Event { Leave, Changed }

/// What the room has to know about the rest of the game.
pub struct View<'a> {
    pub lang: &'a Lang,
    pub mended: &'a HashSet<String>,
    pub accent: u32,
    pub dark: bool,
    pub season: Option<Time>,
    /// Where the shelf stands, in points.
    pub scroll: f32,
}

impl Room {
    /// All buffers were lost together with the graphics context.
    pub fn forget(&mut self) {
        *self = Room { shop: self.shop, page: self.page, coins: self.coins, ..Room::default() };
    }

    /// Deletes all buffers. The room is built anew next time.
    pub fn release(&mut self, gfx: &mut Gfx) {
        let things = self.things.drain(..).flatten().flat_map(|t| t.still.into_iter().chain(t.limbs.into_iter().flat_map(|l| l.mesh)));
        let wares = self.wares.drain(..).flat_map(|w| w.1);
        for (id, _) in things.chain(wares).chain(self.house.drain(..)) {
            gfx.remove(id);
        }
        self.gaps.drain(..).chain([self.halo, self.fall.map(|f| f.1)]).flatten().for_each(|id| gfx.remove(id));
        self.forget();
        self.shop = false;
    }

    pub fn enter(&mut self, keep: &Keep) {
        (self.coins, self.shop, self.shop_k) = (keep.coins as f32, false, 0.0);
    }

    pub fn update(&mut self, dt: f32, coins: u32) {
        self.time += dt;
        self.things.iter_mut().flatten().for_each(|t| t.update(dt));
        self.wares.iter_mut().for_each(|w| w.2 += dt);
        self.shop_k = (self.shop_k + dt * if self.shop { 5.0 } else { -5.0 }).clamp(0.0, 1.0);
        self.poor.1 = (self.poor.1 - dt * 2.0).max(0.0);
        self.coins += (coins as f32 - self.coins) * (1.0 - (-dt * 7.0).exp());
        self.notes.iter_mut().for_each(|n| {
            n.0 += vec3((n.1 * 5.0).sin() * 0.15, 0.55, 0.0) * dt;
            n.1 -= dt * 0.7;
        });
        self.notes.retain(|n| n.1 > 0.0);
    }

    /// Builds one thing per frame, so that the room opens without a pause. Returns whether more is to come.
    fn build(&mut self, gfx: &mut Gfx, e: &Eye, keep: &Keep, mended: &HashSet<String>) -> bool {
        self.halo.get_or_insert_with(|| gfx.add(&halo()));
        let n = levels::count();
        self.things.resize_with(n, || None);
        self.gaps.resize_with(n, || None);
        let shape = (e.columns, e.high as i32, n);
        if self.shape != shape || self.house.is_empty() {
            self.house.drain(..).for_each(|m| gfx.remove(m.0));
            // The wall and the floor only receive shadows.
            let (wall, rest) = house(e);
            self.house = upload(gfx, &Mesh::detailed(&wall, DETAIL));
            self.wall = self.house.len();
            self.house.extend(upload(gfx, &Mesh::detailed(&rest, 0.85)));
            // The garland follows the boards.
            if let Some(i) = self.wares.iter().position(|w| w.0 == "garland") {
                self.wares.remove(i).1.into_iter().for_each(|m| gfx.remove(m.0));
            }
            self.shape = shape;
        }
        for w in WARES.iter().filter(|w| !matches!(w.group, Some("tools" | "pro"))) {
            let here = self.wares.iter().position(|o| o.0 == w.id);
            match (keep.used.contains(w.id), here) {
                (true, None) => {
                    let mesh = if w.id == "garland" { Mesh::detailed(&garland(e), 0.42) } else { Mesh::detailed(&shapes(w.id), 0.85) };
                    self.wares.push((w.id, upload(gfx, &mesh), 0.0));
                }
                (false, Some(i)) => self.wares.remove(i).1.into_iter().for_each(|m| gfx.remove(m.0)),
                _ => {}
            }
        }
        for i in 0..n {
            let done = mended.contains(levels::ALL[i]().id);
            if done && self.things[i].is_none() {
                self.things[i] = Some(Thing::new(i, gfx, keep));
                return true;
            }
            if !done && self.gaps[i].is_none() {
                self.gaps[i] = Some(gfx.add(&outline(i)));
                return true;
            }
        }
        if self.shop {
            for (i, w) in WARES.iter().enumerate() {
                if !gfx.has_picture(PICTURES + i) {
                    portrait(gfx, w.id, PICTURES + i);
                    return true;
                }
            }
        }
        false
    }

    /// Draws the room. Returns whether something is still being built.
    pub fn draw(&mut self, gfx: &mut Gfx, size: (i32, i32), points: Vec2, view: &View, keep: &Keep) -> bool {
        let (e, dark) = (eye(points, view.scroll), view.dark);
        let more = self.build(gfx, &e, keep, view.mended);
        let theme = if dark { THEMES[0].night() } else { THEMES[0] };
        let mut light = Bench::light(&theme);
        // From the upper left, in front of the wall.
        light.sun = vec3(-0.36, 0.62, 0.9).normalize();
        light.sun_color *= if dark { 0.62 } else { 1.0 };
        let lamp = keep.used.contains("lamp");
        if dark {
            let k = if lamp { 0.86 } else { 0.72 };
            (light.above, light.below) = (light.above * k, light.below * k);
        }
        let mut draws = Vec::with_capacity(96);
        for (i, &(id, pass)) in self.house.iter().enumerate() {
            let mut d = Draw::new(id, Mat4::IDENTITY, pass);
            d.shadow = i >= self.wall;
            if pass == Pass::Lit {
                // The sky behind the window.
                d.tint = if dark { Vec4::new(0.24, 0.3, 0.5, 1.0) } else if view.season == Some(Time::Winter) { Vec4::new(0.52, 0.7, 0.98, 1.0) } else { Vec4::new(0.86, 1.0, 1.06, 1.0) };
                d.glow = 0.95;
                d.shadow = false;
            }
            draws.push(d);
        }
        if let (true, Some(id)) = (dark && lamp, self.halo) {
            let mut d = Draw::new(id, Mat4::from_translation(stand("lamp", &e).0 * vec3(1.0, 0.0, 0.0) + vec3(0.0, 2.0, 0.12)), Pass::Glass);
            d.glow = 0.6;
            d.tint.w = 0.96 + 0.04 * (self.time * 1.3).sin();
            draws.push(d);
        }
        if e.sees(1.2, 1.7) {
            if let Some(id) = view.season.and_then(|s| self.flakes(gfx, s)) {
                self.outside(&e, id, &mut draws);
            }
        }
        for (id, mesh, age) in &self.wares {
            let (at, yaw) = stand(id, &e);
            let garland = *id == "garland";
            let (y, high) = if garland { (FLOOR, 99.0) } else { (at.y - 1.0, 3.6) };
            if !e.sees(y, high) {
                continue;
            }
            let a = (age * 2.4).min(1.0) - 1.0;
            let grow = (1.0 + 2.2 * a * a * a + 1.2 * a * a) * if id.starts_with("mug") { 0.36 } else { 1.0 };
            let m = if garland { Mat4::IDENTITY } else { Mat4::from_scale_rotation_translation(Vec3::splat(grow), Quat::from_rotation_y(yaw), at) };
            for &(id, pass) in mesh {
                let mut d = Draw::new(id, m, pass);
                d.shadow &= !garland;
                if pass == Pass::Lit {
                    d.glow = if garland { 0.82 + 0.18 * (self.time * 2.2).sin() } else { 0.95 };
                }
                draws.push(d);
            }
        }
        for i in 0..self.things.len() {
            let at = e.spot(i);
            if !e.sees(at.y, 1.4) {
                continue;
            }
            if let Some(t) = &self.things[i] {
                t.draws(at, self.halo, &mut draws);
            } else if let Some(id) = self.gaps[i] {
                let mut d = Draw::new(id, Mat4::from_translation(vec3(at.x, at.y + 0.03, 0.3)), Pass::Glass);
                d.tint = Vec4::new(1.0, 0.97, 0.88, if dark { 0.55 } else { 0.95 });
                d.glow = 0.5;
                draws.push(d);
            }
        }
        gfx.scene(size, e.vp, e.pos, &light, None, &draws, e.target + vec3(0.0, 0.0, 0.8), (e.high.max(e.wide) * 0.5 + 0.6).min(9.0));
        more
    }

    /// What falls behind the window, nothing in summer.
    fn flakes(&mut self, gfx: &mut Gfx, season: Time) -> Option<MeshId> {
        let shape = match season {
            Time::Winter => blob(0.026, [1.0, 1.0, 0.3], WHITE, [0.0; 3]),
            Time::Autumn => blob(0.055, [1.0, 0.55, 0.12], 0xE08A3C, [0.0; 3]),
            Time::Spring => blob(0.036, [1.0, 0.7, 0.15], 0xF5A9BC, [0.0; 3]),
            Time::Summer => return None,
        };
        if self.fall.is_none_or(|f| f.0 != season) {
            if let Some((_, old)) = self.fall.take() {
                gfx.remove(old);
            }
            self.fall = Some((season, gfx.add(&Mesh::detailed(&[shape.lit()], 0.5).lit)));
        }
        self.fall.map(|f| f.1)
    }

    fn outside(&self, e: &Eye, id: MeshId, draws: &mut Vec<Draw>) {
        let win = window(e);
        for i in 0..22 {
            let k = i as f32;
            let way = (k + chance(i, 1)) / 22.0 + self.time * (0.07 + 0.05 * chance(i, 2));
            // Every time at another place.
            let x = (chance(i, 3 + way as usize) - 0.5) * 1.36 + (self.time * 0.9 + k * 2.0).sin() * 0.06;
            // Small at the edges, so that nothing appears out of thin air.
            let way = way.fract();
            let grow = ((way * PI).sin() * 5.0).min(1.0) * (0.75 + 0.5 * chance(i, 0));
            let turn = Quat::from_rotation_z(self.time * 0.8 + k) * Quat::from_rotation_x((self.time * 1.1 + k).sin() * 0.7);
            let mut d = Draw::new(id, Mat4::from_scale_rotation_translation(Vec3::splat(grow), turn, vec3(win[0] + x, win[1] + 0.72 - way * 1.44, 0.062)), Pass::Lit);
            (d.glow, d.shadow) = (0.9, false);
            draws.push(d);
        }
    }

    /// The largest scroll in points.
    pub fn reach(&self, points: Vec2) -> f32 {
        eye(points, 0.0).max
    }

    /// The buttons, the coins and the shop.
    pub fn interface(&mut self, c: &mut Canvas, gfx: &Gfx, view: &View, keep: &mut Keep, cues: &mut Vec<Cue>) -> Option<Event> {
        let lang = view.lang;
        let mut event = None;
        let s = c.safe;
        let e = eye(c.size, view.scroll);
        for (pos, life, color) in &self.notes {
            let p = e.project(*pos, c);
            let a = (life * 2.0).min(1.0) * ((1.0 - life) * 8.0).min(1.0);
            c.oval(p, vec2(5.5, 4.2), -0.3, *color, a);
            c.line(p + vec2(4.3, -1.0), p + vec2(4.3, -17.0), 2.2, *color, a);
            c.line(p + vec2(4.3, -17.0), p + vec2(10.0, -12.0), 3.0, *color, a);
        }
        // Buttons are asked before the things behind them.
        let (back, basket) = (vec2(s.x + 36.0, s.y + 36.0), vec2(s.x + s.w - 36.0, s.y + 36.0));
        let panel = panel(c);
        let k = ease(self.shop_k);
        if k > 0.0 {
            let away = if panel.w < s.w * 0.7 { vec2((1.0 - k) * (panel.w + 40.0), 0.0) } else { vec2(0.0, (1.0 - k) * (panel.h + 40.0)) };
            c.shift = away;
            if self.shelves(c, gfx, view, keep, panel, cues) {
                event = Some(Event::Changed);
            }
            c.shift = Vec2::ZERO;
        }
        if round(c, 300, back, Icon::Back) {
            cues.push(Cue::Tap);
            if self.shop { self.shop = false } else { return Some(Event::Leave) }
        }
        if round(c, 301, basket, Icon::Basket) {
            cues.push(Cue::Tap);
            self.shop = !self.shop;
        }
        let text = format!("{}", self.coins.round() as u32);
        let w = c.width(Face::Bold, 18.0, &text) + 54.0;
        let r = rect(basket.x - 34.0 - w, s.y + 15.0, w, 42.0);
        c.shadow(r, 21.0, 8.0, 0.22);
        c.rrect(r, 21.0, c.look.paper, 1.0);
        coin(c, vec2(r.x + 22.0, r.center().y), 13.0);
        c.text(Face::Bold, 18.0, r.x + 41.0, r.center().y + 6.3, 0.0, &text, c.look.ink, 1.0);
        let name = lang.t("My room");
        let room = r.x - back.x - 46.0;
        let size = c.fit(Face::Heading, 21.0, room - 30.0, name);
        let w = c.width(Face::Heading, size, name) + 32.0;
        let r = rect(back.x + 34.0, s.y + 15.0, w, 42.0);
        c.shadow(r, 21.0, 8.0, 0.2);
        c.rrect(r, 21.0, c.look.paper, 1.0);
        c.text(Face::Heading, size, r.center().x, r.center().y + size * 0.33, 0.5, name, c.look.ink, 1.0);
        if view.mended.is_empty() && k == 0.0 {
            let lines = c.wrap(Face::Bold, 15.0, (s.w - 90.0).min(320.0), lang.t("Mend something, and it will stand here"));
            let w = lines.iter().map(|l| c.width(Face::Bold, 15.0, l)).fold(0.0, f32::max) + 36.0;
            let r = rect(s.x + (s.w - w) * 0.5, s.y + 74.0, w, lines.len() as f32 * 21.0 + 18.0);
            c.shadow(r, 18.0, 10.0, 0.25);
            c.rrect(r, 18.0, c.look.paper, 1.0);
            for (i, l) in lines.iter().enumerate() {
                c.text(Face::Bold, 15.0, r.center().x, r.y + 24.0 + i as f32 * 21.0, 0.5, l, c.look.ink, 1.0);
            }
        }
        if self.shop {
            // Beside the shop closes it.
            if c.press(302, rect(0.0, 0.0, c.size.x, c.size.y)).0 {
                self.shop = false;
            }
            return event;
        }
        for i in 0..self.things.len() {
            let at = e.spot(i);
            let (a, b) = (e.project(at + vec3(-CELL * 0.48, ROW * 0.82, 0.0), c), e.project(at + vec3(CELL * 0.48, -0.04, 0.3), c));
            let Some(t) = &mut self.things[i] else { continue };
            if c.press(310 + i as u32, rect(a.x, a.y, b.x - a.x, b.y - a.y)).0 {
                t.on = !t.on;
                t.hop = 1.0;
                if t.on {
                    t.sing = 1.2;
                    cues.push(Cue::Voice(t.voice));
                    if matches!(t.voice, Voice::Song | Voice::MusicBox | Voice::Radio | Voice::Arcade) {
                        for n in 0..4 {
                            let color = [0xF2C14E, 0xE2725B, 0x3F9490, 0xFFF8EA][n % 4];
                            self.notes.push((at + vec3(n as f32 * 0.22 - 0.33, 0.9 + (n % 2) as f32 * 0.25, 0.5), 1.0, color));
                        }
                    }
                } else {
                    cues.push(Cue::Drop);
                }
            }
        }
        event
    }

    /// The panel of the shop. Returns whether something was bought, taken out or put away.
    fn shelves(&mut self, c: &mut Canvas, gfx: &Gfx, view: &View, keep: &mut Keep, r: Rect, cues: &mut Vec<Cue>) -> bool {
        let (lang, accent, mut changed) = (view.lang, view.accent, false);
        c.shadow(r, 28.0, 18.0, 0.3);
        c.rrect(r, 28.0, c.look.paper, 1.0);
        c.text(Face::Heading, 24.0, r.x + 20.0, r.y + 36.0, 0.0, lang.t("Cosy things"), c.look.ink, 1.0);
        let third = (r.w - 44.0) / 3.0;
        for (i, name) in ["For the room", "For the table", "For work"].into_iter().enumerate() {
            let b = rect(r.x + 16.0 + i as f32 * (third + 6.0), r.y + 50.0, third, 36.0);
            let on = self.page == i;
            c.rrect(b, 18.0, if on { accent } else { c.look.line }, 1.0);
            let name = lang.t(name);
            let size = c.fit(Face::Bold, 14.0, b.w - 16.0, name);
            c.text(Face::Bold, size, b.center().x, b.center().y + size * 0.35, 0.5, name, if on { 0xFFFFFF } else { c.look.ink }, 1.0);
            if c.press([303, 304, 306][i], b.grow(3.0)).0 && !on {
                self.page = i;
                cues.push(Cue::Tap);
            }
        }
        let gap = 8.0;
        let w = (r.w - 32.0 - gap * 2.0) / 3.0;
        let h = (r.h - 96.0 - 14.0 - gap * 2.0) / 3.0;
        let list = WARES.iter().enumerate().filter(|w| match w.1.group { None => 0, Some("pro") => 2, _ => 1 } == self.page);
        for (n, (i, ware)) in list.enumerate() {
            let at = vec2(r.x + 16.0 + (n % 3) as f32 * (w + gap), r.y + 96.0 + (n / 3) as f32 * (h + gap));
            let b = rect(at.x, at.y, w, h);
            let (own, used) = (keep.own.contains(ware.id), keep.used.contains(ware.id));
            let (tap, held) = c.press(320 + i as u32, b);
            let old = c.zoom;
            if held {
                c.zoom = (0.96, b.center());
            }
            if used {
                c.rrect(b.grow(2.5), 18.5, accent, 1.0);
            }
            c.rrect(b, 16.0, blend(c.look.line, c.look.paper, if used { 0.55 } else { 0.0 }), 1.0);
            // In low cells the picture stands beside the text.
            let low = h < 72.0;
            let d = if low { (h - 6.0).min(w * 0.38) } else { (h - 40.0).min(w) };
            if gfx.has_picture(PICTURES + i) {
                c.picture(PICTURES + i, if low { rect(b.x + 3.0, b.center().y - d * 0.5, d, d) } else { rect(b.center().x - d * 0.5, b.y + 1.0, d, d) });
            }
            let (mid, w, h) = if low { (b.x + d + (w - d) * 0.5 - 1.0, w - d + 2.0, h * 0.5 + 24.0) } else { (b.center().x, w, h) };
            let name = lang.t(ware.name);
            let size = c.fit(Face::Bold, 12.5, w - 10.0, name);
            c.text(Face::Bold, size, mid, b.y + h - 25.0, 0.5, name, c.look.ink, 1.0);
            let y = b.y + h - 8.5;
            if own {
                let text = lang.t(if used { "In use" } else { "Put away" });
                let size = c.fit(Face::Body, 11.5, w - 10.0, text);
                c.text(Face::Body, size, mid, y, 0.5, text, if used { accent } else { c.look.soft }, 1.0);
            } else {
                let price = ware.price.to_string();
                let poor = keep.coins < ware.price;
                let shake = if self.poor.0 == i { (self.poor.1 * 26.0).sin() * self.poor.1 * 5.0 } else { 0.0 };
                let x = mid - (c.width(Face::Bold, 13.0, &price) + 17.0) * 0.5 + shake;
                coin(c, vec2(x + 6.5, y - 4.5), 6.5);
                c.text(Face::Bold, 13.0, x + 17.0, y, 0.0, &price, if poor { c.look.soft } else { c.look.ink }, 1.0);
            }
            c.zoom = old;
            if tap {
                if choose(keep, ware) {
                    changed = true;
                    cues.push(if own { Cue::Tap } else { Cue::Healed });
                } else {
                    self.poor = (i, 1.0);
                    cues.push(Cue::Refuse);
                }
            }
        }
        // The panel itself does nothing.
        c.press(305, r);
        changed
    }
}

/// Pictures of the wares come after those of the objects.
const PICTURES: usize = 1000;

fn portrait(gfx: &mut Gfx, id: &str, picture: usize) {
    let shapes = if id == "garland" {
        garland(&Eye { vp: Mat4::IDENTITY, pos: Vec3::ZERO, target: Vec3::ZERO, columns: 1, rows: 1, wide: 1.0, high: 1.0, max: 0.0 })
    } else {
        shapes(id)
    };
    let tilt = if id == "rug" { 0.9 } else if id.starts_with("tools") || id == "pro-cloth" { 0.65 } else { 0.32 };
    let flat = matches!(id, "painting" | "curtains" | "garland" | "rug");
    picture_of(gfx, &shapes, picture, tilt, if flat { 0.0 } else { -0.4 });
}

/// A small picture of a thing, seen from a little above and turned.
pub(crate) fn picture_of(gfx: &mut Gfx, shapes: &[Shape], picture: usize, tilt: f32, turn: f32) {
    let mesh = Mesh::build(shapes);
    let (mid, radius) = mesh.bounds();
    let dir = vec3(0.0, tilt, 1.0).normalize();
    let eye = mid + dir * radius * 5.2;
    let vp = Mat4::perspective_rh_gl(23f32.to_radians(), 1.0, radius, radius * 12.0) * Mat4::look_at_rh(eye, mid, Vec3::Y);
    let mut light = Bench::light(&THEMES[0]);
    light.sun = vec3(-0.5, 0.72, 0.62).normalize();
    let turn = Mat4::from_translation(mid) * Mat4::from_rotation_y(turn) * Mat4::from_translation(-mid);
    let meshes = upload(gfx, &mesh);
    let draws: Vec<Draw> = meshes.iter().map(|&(m, pass)| { let mut d = Draw::new(m, turn, pass); d.glow = f32::from(pass == Pass::Lit) * 0.9; d }).collect();
    let old = std::mem::replace(&mut gfx.picture_size, 256);
    gfx.take_picture(picture, vp, eye, &light, &draws);
    gfx.picture_size = old;
    meshes.into_iter().for_each(|m| gfx.remove(m.0));
}

/// The shop covers the lower part of a tall screen and the right side of a wide one.
fn panel(c: &Canvas) -> Rect {
    let s = c.safe;
    if c.size.x > c.size.y {
        let (w, h) = ((s.w * 0.46).clamp(300.0, 400.0), (s.h - 76.0).min(500.0));
        rect(s.x + s.w - w - 10.0, s.y + 68.0, w, h)
    } else {
        let (w, h) = ((s.w - 16.0).min(480.0), (s.h * 0.58).min(470.0));
        rect(s.x + (s.w - w) * 0.5, s.y + s.h - h - 8.0, w, h)
    }
}

fn round(c: &mut Canvas, id: u32, at: Vec2, icon: Icon) -> bool {
    let r = rect(at.x - 23.0, at.y - 23.0, 46.0, 46.0);
    let (tap, held) = c.press(id, r.grow(4.0));
    let old = c.zoom;
    if held {
        c.zoom = (0.92, at);
    }
    c.shadow(r, 23.0, 8.0, 0.22);
    c.circle(at, 23.0, c.look.paper, 1.0);
    icon.draw(c, at, c.look.ink);
    c.zoom = old;
    tap
}

/// A brass coin with the slot of a screw.
pub fn coin(c: &mut Canvas, p: Vec2, r: f32) {
    c.circle(p + vec2(0.0, r * 0.12), r, 0xB37B2C, 1.0);
    c.circle(p, r, 0xF0BE50, 1.0);
    c.circle(p, r * 0.76, 0xDDA23C, 1.0);
    c.circle(p + vec2(0.0, r * 0.06), r * 0.7, 0xF7D27A, 1.0);
    for a in [0.4, 0.4 + PI * 0.5] {
        let d = Vec2::from_angle(a) * r * 0.36;
        c.line(p - d, p + d, r * 0.24, 0xA8702A, 1.0);
    }
}

/// The line on the last card of a repair: coins that count up. `t` is the time since the card appeared.
pub fn wages(c: &mut Canvas, lang: &Lang, r: Rect, coins: u32, t: f32) {
    let now = (coins as f32 * ease((t - 0.25) / 0.9)).round() as u32;
    let text = lang.t("Coins for the repair: {}").replace("{}", "");
    let number = format!("+{now}");
    let wide = |c: &Canvas| c.width(Face::Body, 15.0, &text) + c.width(Face::Bold, 18.0, &number) + 32.0;
    let x = r.center().x - wide(c) * 0.5;
    let y = r.center().y;
    c.text(Face::Body, 15.0, x, y + 5.0, 0.0, &text, c.look.soft, 1.0);
    let x = x + c.width(Face::Body, 15.0, &text) + 14.0;
    let hop = (((t - 0.25) / 0.9).clamp(0.0, 1.0) * PI * 3.0).sin().abs() * 3.0;
    coin(c, vec2(x, y - hop), 10.0);
    c.text(Face::Bold, 18.0, x + 17.0, y + 6.0, 0.0, &number, c.look.ink, 1.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn find(id: &str) -> &'static Ware {
        WARES.iter().find(|w| w.id == id).unwrap()
    }

    #[test]
    fn things_cost_coins_once() {
        let mut k = Keep { coins: 50, ..Keep::default() };
        assert!(choose(&mut k, find("rug")));
        assert_eq!((k.coins, k.used.contains("rug")), (20, true));
        // Away and out again for nothing.
        assert!(choose(&mut k, find("rug")) && !k.used.contains("rug"));
        assert!(choose(&mut k, find("rug")) && k.used.contains("rug"));
        assert_eq!(k.coins, 20);
        let before = k.clone();
        assert!(!choose(&mut k, find("armchair")), "it costs more than there is");
        assert_eq!(k, before);
    }

    #[test]
    fn only_one_mug_and_one_set_of_tools_is_in_use() {
        let mut k = Keep { coins: 500, ..Keep::default() };
        for id in ["mug-dots", "tools-sea", "mug-stripes", "rug", "tools-berry"] {
            assert!(choose(&mut k, find(id)));
        }
        assert_eq!(k.used.iter().map(String::as_str).collect::<Vec<_>>(), ["mug-stripes", "rug", "tools-berry"]);
        assert_eq!(k.own.len(), 5);
        assert_eq!(crate::rack::Style::of(&k), crate::rack::Style { mug: 2, tools: 2 });
    }

    #[test]
    fn everything_for_sale_can_be_built() {
        for w in WARES {
            let e = eye(vec2(400.0, 860.0), 0.0);
            let s = if w.id == "garland" { garland(&e) } else { shapes(w.id) };
            assert!(!s.is_empty(), "{}", w.id);
            assert!(TEXTS.contains(&w.name), "{}", w.name);
        }
        // Mending everything once buys a good part of it, but not all.
        let all: u32 = WARES.iter().map(|w| w.price).sum();
        assert!(all > welcome(levels::count()) && all < welcome(levels::count()) * 3, "{all}");
        // Every page has nine places.
        assert!([None, Some("pro")].iter().all(|g| WARES.iter().filter(|w| w.group == *g).count() <= 9));
    }

    #[test]
    fn the_whole_shelf_can_be_reached() {
        for size in [vec2(411.0, 890.0), vec2(360.0, 600.0), vec2(890.0, 411.0), vec2(800.0, 600.0)] {
            let mut c = Canvas::default();
            c.size = size;
            let e = eye(size, 0.0);
            let first = e.project(e.spot(0) + vec3(0.0, 1.2, 0.0), &c);
            assert!(first.y > 45.0 && first.x > 0.0, "{size}: {first}");
            let e = eye(size, e.max);
            let floor = e.project(vec3(0.0, 0.0, 0.5), &c);
            assert!(floor.y < size.y, "{size}: the floor is at {floor}");
        }
    }
}
