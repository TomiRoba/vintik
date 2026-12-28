//! The workbench: shows a repair in three dimensions and lets fingers work on it.

use crate::canvas::Canvas;
use crate::cat::{self, Cat};
use crate::coat::Coat;
use crate::gfx::{Draw, Gfx, Light, MeshId, Pass};
use crate::hands;
use crate::kit;
use crate::mesh::{cable, Mesh, Vertex};
use crate::model::{Alive, Fault, Kind, Level, Tool, Voice, WHOLE};
use crate::rack::{self, Area};
use crate::repair::{Action, ItemId, Refusal, Repair, Rng, SlotId};
use crate::scene::{self, PLACES};
use crate::theme::{rgb, Theme, REACH};
use glam::{vec2, vec3, Mat4, Quat, Vec2, Vec3, Vec4};
use std::f32::consts::{PI, TAU};

/// Things the player hears or feels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    Tap, Pick, Snap, Drop, Scrap, Refuse, Rub, Glue, Spot(u32), Healed,
    /// Clicks of a screw, 0 to 1 tells how tight it is.
    Ratchet(f32),
    ScrewOut, ScrewIn, Ready, Voice(Voice), Win, Oil, Solder, Wind, Tool, Purr,
    /// A spring is pulled, or a radio tuned: how far, from 0 to 1.
    Stretch(f32), Static(f32),
    /// Heard at the case, and how loud.
    Listen(crate::ear::Sound, f32),
}

/// Messages shown on top of the bench.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Note { Held(&'static str), Inside(&'static str), Broken, NoPlace }

pub const FOV: f32 = 28.0;
const CENTER: Vec3 = vec3(0.0, 2.0, 0.0);
pub const TO_EYE: Vec3 = vec3(0.0, 0.8, 0.6);
const UP: Vec3 = vec3(0.0, 0.6, -0.8);

#[derive(Clone, Copy, Debug)]
struct Pose {
    pos: Vec3,
    rot: Quat,
    scale: f32,
}

impl Pose {
    fn matrix(&self) -> Mat4 {
        Mat4::from_scale_rotation_translation(Vec3::splat(self.scale), self.rot, self.pos)
    }
    fn mix(&self, o: &Pose, k: f32) -> Pose {
        Pose { pos: self.pos.lerp(o.pos, k), rot: self.rot.slerp(o.rot, k), scale: self.scale + (o.scale - self.scale) * k }
    }
}

pub(crate) struct Spot {
    pub a: Vec3,
    /// End of this piece of a crack; the same as `a` for dirt.
    pub b: Vec3,
    pub normal: Vec3,
    pub size: f32,
}

struct View {
    pose: Pose,
    from: Pose,
    /// Progress of the current move, 1 when it rests.
    k: f32,
    shake: f32,
    /// Place in the dish, for screws.
    cell: Option<usize>,
    spots: Vec<Spot>,
}

pub(crate) struct Looks {
    pub cpu: Mesh,
    gpu: Vec<(MeshId, Pass)>,
    pub center: Vec3,
    pub radius: f32,
    /// How it lies on the table: rotation, width and height seen from above, lowest point.
    rest: Quat,
    span: Vec2,
    low: f32,
}

/// A tool on its way between its place on the table and the work.
struct Held {
    kind: Tool,
    home: Pose,
    pose: Pose,
    work: Option<Pose>,
    /// Seconds until it goes back.
    stay: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Grab {
    None,
    /// The finger is on the cat.
    Stroke,
    /// Not decided yet: a tap, a pull or turning the object.
    Maybe { item: Option<ItemId>, start: Vec2 },
    Turn,
    Drag { item: ItemId, from: Option<SlotId> },
    Screw { slot: SlotId, tighten: bool, angle: f32 },
    Rub { item: ItemId },
    /// The brush is on the object.
    Paint,
}

struct Camera {
    vp: Mat4,
    inv: Mat4,
    eye: Vec3,
    w: f32,
    h: f32,
}

impl Camera {
    /// Position in pixels.
    fn project(&self, p: Vec3) -> Vec2 {
        let c = self.vp * p.extend(1.0);
        vec2((c.x / c.w * 0.5 + 0.5) * self.w, (0.5 - c.y / c.w * 0.5) * self.h)
    }
    fn ray(&self, p: Vec2) -> Vec3 {
        let n = vec2(p.x / self.w * 2.0 - 1.0, 1.0 - p.y / self.h * 2.0);
        (self.inv.project_point3(n.extend(0.5)) - self.eye).normalize()
    }
    fn on_plane(&self, p: Vec2, point: Vec3, normal: Vec3) -> Vec3 {
        let d = self.ray(p);
        self.eye + d * ((point - self.eye).dot(normal) / d.dot(normal))
    }
}

struct Spark {
    pos: Vec3,
    vel: Vec3,
    life: f32,
    color: u32,
    /// A note of music rises instead of falling.
    note: bool,
}

struct Tools {
    /// In the order of `Bench::rack`.
    rack: Vec<Vec<(MeshId, Pass)>>,
    dish: Vec<(MeshId, Pass)>,
    mug: Vec<(MeshId, Pass)>,
    decor: [Vec<(MeshId, Pass)>; PLACES],
    carton: Vec<(MeshId, Pass)>,
    napkin: MeshId,
    tape: Vec<(MeshId, Pass)>,
    drop: Vec<(MeshId, Pass)>,
    dirt: MeshId,
    seam: MeshId,
    table: MeshId,
    cable: Vec<MeshId>,
    /// Patches, springs and windings.
    hands: Vec<hands::Overlay>,
}

/// Things on a table for a picture: `look` is the height and depth of the middle.
pub struct Still {
    pub place: (crate::theme::Surface, usize),
    /// Colours of a smooth backdrop instead of the table, from the light behind the things to the corners.
    pub plain: Option<[u32; 2]>,
    pub look: (f32, f32),
    pub size: f32,
    pub things: Vec<(Vec<crate::model::Part>, Mat4)>,
}

pub struct Bench {
    pub repair: Repair,
    looks: Vec<Looks>,
    views: Vec<View>,
    tools: Option<Tools>,
    grab: Grab,
    pointer: Vec2,
    second: Option<Vec2>,
    yaw: f32,
    pitch: f32,
    aim: (f32, f32),
    spin: Vec2,
    zoom: f32,
    /// Slow turning on the title screen.
    pub idle_turn: bool,
    tall: bool,
    pub locked: bool,
    /// Colours of the tools and the mug. Set it before `attach`.
    pub style: rack::Style,
    cam: Camera,
    dist: f32,
    /// Where every part lies once it is out, and its size there.
    homes: Vec<(Vec3, f32)>,
    rack: Vec<Held>,
    dish: Pose,
    mug: Option<Pose>,
    /// The box for broken parts, if there are any, and how much it shakes.
    carton: Option<Pose>,
    jolt: f32,
    cloth: Cloth,
    cat: Cat,
    /// Things that only lie there, and where.
    decor: [Option<Pose>; PLACES],
    /// Start of a touch that may become a tap on the finished object.
    tap: Option<Vec2>,
    still: f32,
    sparks: Vec<Spark>,
    rng: Rng,
    time: f32,
    /// Seconds since the object works.
    pub alive: Option<f32>,
    ready: bool,
    pub cues: Vec<Cue>,
    pub note: Option<(Note, f32)>,
    pub hint: Option<Action>,
    pub hint_time: f32,
    pub guide: bool,
    flash: Vec<(SlotId, f32)>,
    entrance: f32,
    density: f32,
    ticks: i32,
    rubbed: f32,
    /// Where the hint grabs its item, in item coordinates.
    grip: Option<(ItemId, Vec3)>,
    /// Parts with wet paint: their former colours and how far the new one has spread.
    wet: Vec<Wet>,
    /// Better tools, set it before `attach`.
    pub help: rack::Help,
    /// The object is being painted. Nothing on it moves meanwhile.
    pub coat: Option<Coat>,
    /// Parts whose repair disappeared under new paint.
    hidden: Vec<usize>,
    /// Meshes to delete with the next picture.
    trash: Vec<MeshId>,
}

struct Wet {
    part: usize,
    old: Vec<[u8; 4]>,
    k: f32,
}

fn smooth(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    1.0 - (1.0 - k).powi(3)
}

fn front_turn(dir: Vec3) -> Quat {
    Quat::from_rotation_arc(Vec3::Z, dir.normalize())
}

impl Bench {
    pub fn new(level: Level, faults: &[(&str, Fault)]) -> Bench {
        Bench::again(level, faults, &[])
    }

    /// An object that was mended before: the golden glue and the patches of the last time are still there.
    pub fn again(level: Level, faults: &[(&str, Fault)], past: &[(String, Fault)]) -> Bench {
        let view = level.view;
        let old: Vec<(&str, Fault)> = past.iter().map(|p| (p.0.as_str(), p.1)).filter(|p| faults.iter().all(|f| f.0 != p.0) && level.parts.iter().any(|q| q.id == p.0 && q.can.contains(&p.1))).collect();
        let mut repair = Repair::new(level, &[faults, &old].concat());
        for i in 0..repair.items.len() {
            if old.iter().any(|o| o.0 == repair.level.parts[repair.items[i].part].id) {
                repair.items[i].spots.fill(1.0);
            }
        }
        let looks: Vec<Looks> = repair
            .level
            .parts
            .iter()
            .map(|p| {
                let cpu = Mesh::build(&p.shape);
                let (center, radius) = cpu.bounds();
                let dir = Vec3::from(p.dir);
                // The front faces up, whatever stands upright keeps standing.
                let front = if p.kind != Kind::Part || dir.y.abs() > 0.5 { Quat::IDENTITY } else { Quat::from_rotation_x(-PI * 0.5) * Quat::from_rotation_y(-dir.x.atan2(dir.z)) };
                let rest = Quat::from_rotation_y((p.at[0] * 7.0 + p.at[1] * 5.0).sin() * 0.16) * front;
                let (mut lo, mut hi, mut low) = (Vec2::MAX, Vec2::MIN, f32::MAX);
                for v in cpu.solid.iter().chain(&cpu.lit).chain(&cpu.glass) {
                    let v = rest * Vec3::from(v.pos);
                    let q = vec2(v.x, v.dot(UP));
                    (lo, hi, low) = (lo.min(q), hi.max(q), low.min(v.y));
                }
                Looks { cpu, gpu: vec![], center, radius, rest, span: (hi - lo).max(Vec2::splat(0.1)), low }
            })
            .collect();
        let mut rng = Rng(77 + repair.level.id.len() as u32 * 31);
        let rest = Pose { pos: CENTER, rot: Quat::IDENTITY, scale: 0.0 };
        let views = repair
            .items
            .iter()
            .map(|i| {
                let part = &repair.level.parts[i.part];
                let dir = if part.kind == Kind::Part { Vec3::from(part.dir) } else { Vec3::Z };
                let spots = match i.flaw {
                    Some(Fault::Cracked) => crack(&looks[i.part], dir, &mut rng),
                    Some(Fault::Slack) => {
                        let l = &looks[i.part];
                        let (at, normal) = surface(l, dir, 0.0, 0.0).unwrap_or((l.center, dir));
                        vec![Spot { a: at, b: at, normal, size: 0.2 }]
                    }
                    Some(f) => hands::spots(f, &looks[i.part], dir, &mut rng).unwrap_or_else(|| dirt(&looks[i.part], dir, f, &mut rng)),
                    None => vec![],
                };
                View { pose: rest, from: rest, k: 1.0, shake: 0.0, cell: None, spots }
            })
            .collect();
        let (pitch, yaw) = (view.0.to_radians(), view.1.to_radians());
        let mut kinds = vec![Tool::Driver];
        for t in repair.items.iter().filter(|i| !i.clean()).filter_map(|i| i.flaw?.tool()) {
            if !kinds.contains(&t) {
                kinds.push(t);
            }
        }
        let rack = kinds.into_iter().map(|kind| Held { kind, home: rest, pose: rest, work: None, stay: 0.0 }).collect();
        let homes = vec![(CENTER, 1.0); repair.level.parts.len()];
        Bench {
            repair, looks, views, tools: None, grab: Grab::None, pointer: Vec2::ZERO, second: None, yaw, pitch, aim: (pitch, yaw), spin: Vec2::ZERO, zoom: 1.0,
            idle_turn: false, tall: true, locked: false, style: rack::Style::default(),
            cam: Camera { vp: Mat4::IDENTITY, inv: Mat4::IDENTITY, eye: Vec3::Y, w: 1.0, h: 1.0 },
            dist: 10.0, homes, rack, dish: rest, mug: None, carton: None, jolt: 0.0, cloth: Cloth::default(), cat: Cat::default(), decor: Default::default(), tap: None, still: 0.0, sparks: vec![], rng, time: 0.0, alive: None, ready: false,
            cues: vec![], note: None, hint: None, hint_time: 0.0, guide: false, flash: vec![], entrance: 0.0, density: 1.0, ticks: 0, rubbed: 0.0, grip: None, wet: vec![], help: rack::Help::default(), coat: None, hidden: vec![], trash: vec![],
        }
    }

    /// Creates all buffers, also after the graphics context was lost.
    pub fn attach(&mut self, gfx: &mut Gfx) {
        for l in &mut self.looks {
            l.gpu = upload(gfx, &l.cpu);
        }
        self.cat.attach(gfx);
        // Those of a lost surface are gone.
        self.coat.as_mut().map(Coat::meshes);
        self.trash.clear();
        use kit::*;
        let m = |gfx: &mut Gfx, s: Vec<crate::model::Shape>| upload(gfx, &Mesh::build(&s));
        let dressed = |mut s: Vec<crate::model::Shape>| { rack::dress(&mut s, self.style.tools); s };
        // Wide screens see a little more than the picture, whose border goes on there.
        let n = REACH * 1.6;
        let v = |x: f32, z: f32| Vertex { pos: [x, 0.0, z], nrm: [0, 127, 0, 0], col: [255; 4], uv: [x / REACH * 0.5 + 0.5, z / REACH * 0.5 + 0.5] };
        let table = [v(-n, -n), v(-n, n), v(n, n), v(-n, -n), v(n, n), v(n, -n)];
        let (r, g) = (|a: f32| 0.82 + 0.13 * (a * 3.0).sin() + 0.08 * (a * 7.0 + 1.0).sin(), 18);
        let mut blot = vec![];
        for i in 0..g {
            let (a, b) = (i as f32 / g as f32 * TAU, (i + 1) as f32 / g as f32 * TAU);
            for (p, alpha) in [(Vec2::ZERO, 255), (Vec2::from_angle(a) * r(a), 150), (Vec2::from_angle(b) * r(b), 150)] {
                blot.push(Vertex { pos: [p.x, p.y, 0.0], nrm: [0, 0, 127, 0], col: [120, 92, 74, alpha], uv: [p.x * 0.4, p.y * 0.4] });
            }
        }
        // One unit long along X, slightly thicker in the middle.
        let seam: Vec<Vertex> = [(0.0, -0.5), (1.0, -0.5), (1.0, 0.5), (0.0, -0.5), (1.0, 0.5), (0.0, 0.5)]
            .map(|(x, y): (f32, f32)| Vertex { pos: [x, y, 0.0], nrm: [0, 0, 127, 0], col: [255; 4], uv: [x * 0.3, y * 0.3] })
            .to_vec();
        self.tools = Some(Tools {
            rack: self.rack.iter().map(|t| m(gfx, dressed(if self.help.has(t.kind) { rack::better(t.kind) } else { rack::tool(t.kind).0 }))).collect(),
            dish: m(gfx, dressed(rack::dish())),
            mug: m(gfx, rack::mug_of(self.style.mug)),
            decor: scene::of(self.repair.level.id).map(|s| s.things().map(|t| upload(gfx, &Mesh::detailed(&t, 0.6)))).unwrap_or_default(),
            carton: m(gfx, rack::carton()),
            napkin: gfx.add(&self.cloth.mesh()),
            tape: m(gfx, rack::tape()),
            drop: m(gfx, vec![blob(1.0, [1.0, 1.0, 0.55], WHITE, O)]),
            dirt: gfx.add(&blot),
            seam: gfx.add(&seam),
            table: gfx.add(&table),
            cable: self.repair.level.parts.iter().filter(|p| p.cable.is_some()).map(|_| gfx.add(&[])).collect(),
            hands: self.repair.items.iter().enumerate().filter(|(_, i)| i.flaw.is_some_and(|f| hands::hint(f).is_some())).map(|(i, _)| hands::Overlay::new(i, gfx.add(&[]))).collect(),
        });
    }

    /// Deletes all buffers.
    pub fn release(&mut self, gfx: &mut Gfx) {
        for l in &mut self.looks {
            l.gpu.drain(..).for_each(|m| gfx.remove(m.0));
        }
        self.cat.release(gfx);
        self.trash.drain(..).chain(self.coat.as_mut().map(Coat::meshes).unwrap_or_default()).for_each(|m| gfx.remove(m));
        if let Some(t) = self.tools.take() {
            for m in t.rack.into_iter().flatten().chain(t.dish).chain(t.mug).chain(t.decor.into_iter().flatten()).chain(t.carton).chain(t.tape).chain(t.drop) {
                gfx.remove(m.0);
            }
            for m in [t.dirt, t.seam, t.table, t.napkin].into_iter().chain(t.cable).chain(t.hands.into_iter().map(|h| h.mesh)) {
                gfx.remove(m);
            }
        }
    }

    /// `density` is the size of a point in pixels.
    pub fn resize(&mut self, w: f32, h: f32, density: f32) {
        self.density = density;
        let aspect = w / h;
        let half = (FOV.to_radians() * 0.5).tan();
        let size = self.repair.level.size;
        // Wide screens have the table beside the object, all others below it.
        let tall = aspect < 1.9;
        let dist = if tall { (size / (half * aspect * 0.86)).max(size / (half * 0.42)) } else { size / (half * 0.76) };
        self.dist = dist;
        self.tall = tall;
        let shift = if tall { -0.22 } else { 0.05 };
        let target = CENTER + UP * shift * dist * half;
        let eye = target + TO_EYE * dist;
        let proj = Mat4::perspective_rh_gl(FOV.to_radians(), aspect, dist * 0.3, dist * 2.5);
        let vp = proj * Mat4::look_at_rh(eye, target, UP);
        self.cam = Camera { vp, inv: vp.inverse(), eye, w, h };

        self.arrange(tall, aspect);
    }

    /// Finds a place for everything on the table.
    fn arrange(&mut self, tall: bool, aspect: f32) {
        let (w, h) = (self.cam.w, self.cam.h);
        let at = |n: Vec2, y: f32| self.cam.on_plane(vec2((n.x * 0.5 + 0.5) * w, (0.5 - n.y * 0.5) * h), Vec3::Y * y, Vec3::Y);
        // Size of one unit in screen coordinates.
        let uy = 1.0 / ((FOV.to_radians() * 0.5).tan() * self.dist);
        let u = vec2(uy / aspect, uy);
        let n = self.rack.len() as f32;
        let scrap = self.repair.items.iter().any(|i| i.worn);
        let (strip, areas, k) = if tall {
            let strip = Area::new(-0.97, 0.97, -0.985, -0.71);
            let k = (strip.half.y * 2.0 / u.y / 1.72).min(strip.half.x * 2.0 / u.x / if scrap { 2.62 + n * 0.44 } else { 2.0 + n * 0.42 }).min(1.15);
            // The narrower the screen, the more room is left below the object.
            let top = if aspect < 0.56 { -0.16 } else { -0.24 };
            (strip, vec![Area::new(-0.97, 0.97, -0.70, top)], k)
        } else {
            let first = (0.76 / aspect + 0.03).min(0.7);
            let strip = Area::new(-0.98, -first, -0.95, 0.5);
            let k = (strip.half.x * 2.0 / u.x / (0.3 + n * 0.44).max(if scrap { 2.55 } else { 1.4 })).min(1.1);
            (strip, vec![Area::new(first, 0.98, -0.95, 0.62)], k)
        };

        let start;
        if tall {
            let left = strip.mid.x - strip.half.x;
            self.dish = Pose { pos: at(vec2(left + 0.6 * k * u.x, strip.mid.y), 0.0), rot: Quat::IDENTITY, scale: k };
            start = vec2(left + 1.5 * k * u.x, strip.mid.y);
            let mug = start.x + (n * 0.42 + 0.55) * k * u.x;
            let carton = start.x + ((n - 1.0) * 0.44 + 1.02) * k * u.x;
            self.carton = scrap.then(|| Pose { pos: at(vec2(carton, strip.mid.y - 0.02), 0.0), rot: Quat::from_rotation_y(-0.12), scale: k });
            self.mug = (mug < 1.1 && !scrap).then(|| Pose { pos: at(vec2(mug.max(0.9), strip.mid.y - 0.03), 0.0), rot: Quat::from_rotation_y(0.5), scale: k * 0.95 });
        } else {
            let side = if scrap { 0.66 * k * u.x } else { 0.0 };
            self.dish = Pose { pos: at(vec2(strip.mid.x - side, -0.62), 0.0), rot: Quat::IDENTITY, scale: k };
            self.carton = scrap.then(|| Pose { pos: at(vec2(strip.mid.x + side * 0.92, -0.62), 0.0), rot: Quat::from_rotation_y(-0.12), scale: k });
            start = vec2(strip.mid.x - (n - 1.0) * 0.22 * k * u.x, 0.08);
            self.mug = None;
        }
        if self.mug.is_none() && self.style.mug > 0 {
            // Its place is taken, but a mug from the shop wants to be seen: it stands behind the object, across from the cat.
            let (n, k) = if tall { (vec2(-0.84, 0.62), 0.6) } else { (vec2(0.52, 0.74), 0.7) };
            self.mug = Some(Pose { pos: at(n, 0.0), rot: Quat::from_rotation_y(if tall { 2.7 } else { 0.5 }), scale: k * self.dist * 0.11 });
        }
        for (i, t) in self.rack.iter_mut().enumerate() {
            let length = rack::tool(t.kind).1;
            let mid = at(start + vec2(i as f32 * 0.44 * k * u.x, 0.0), 0.17 * k);
            let turn = Quat::from_rotation_y([0.06, -0.09, 0.05, -0.04, 0.08][i % 5]);
            t.home = if length == 0.0 {
                Pose { pos: at(start + vec2(i as f32 * 0.44 * k * u.x, 0.0), 0.02), rot: turn * Quat::from_rotation_x(-PI * 0.5), scale: k * 0.52 }
            } else {
                let rot = turn * Quat::from_rotation_y(PI);
                Pose { pos: mid - rot * Vec3::Z * length * 0.5 * k, rot, scale: k }
            };
            t.pose = t.home;
        }

        // Behind the object and half off the screen beside it, so nobody takes these things for parts.
        let (spots, k) = if tall {
            ([(-0.66, 0.62), (-0.1, 0.66), (-1.0, 0.33), (1.0, 0.3), (-1.0, -0.06), (1.0, -0.02)], 0.4 / u.x)
        } else {
            ([(-0.35, 0.52), (0.26, 0.7), (-0.36, 0.0), (0.0, 0.0), (-0.3, -0.72), (0.0, 0.0)], 0.32 / u.y)
        };
        let taken = self.mug.is_some() && self.style.mug > 0;
        self.decor = std::array::from_fn(|i| {
            // The title is behind the object there, and a mug from the shop has its place too.
            // Wide screens have the parts on the right.
            let free = !(self.idle_turn && i < 2 || !tall && (i == 3 || i == 5) || taken && tall && i == 0 && scrap);
            free.then(|| Pose { pos: at(spots[i].into(), 0.0), rot: Quat::IDENTITY, scale: k })
        });

        self.cat.lie(self.cat_place(tall, u).map(|(n, k)| Mat4::from_scale_rotation_translation(Vec3::splat(k), Quat::from_rotation_y(0.12), at(n, 0.0))));

        let parts: Vec<usize> = (0..self.looks.len()).filter(|&i| { let p = self.repair.part(i); p.kind == Kind::Part && !p.fixed }).collect();
        let mut s = 1.0f32;
        loop {
            // Small things stay big enough for a finger.
            let scale = |i: usize| s.max(0.38 / self.looks[i].span.max_element()).min(1.2);
            let boxes: Vec<Vec2> = parts.iter().map(|&i| (self.looks[i].span * scale(i) + 0.05) * u).collect();
            let (mids, fits) = rack::pack(&boxes, &areas);
            if fits || s < 0.16 {
                for (&i, mid) in parts.iter().zip(mids) {
                    let (l, k) = (&self.looks[i], scale(i));
                    let up = (l.rest * l.center).y * k - l.low * k + 0.01;
                    self.homes[i] = (at(mid, up) - l.rest * l.center * k, k);
                }
                break;
            }
            s *= 0.96;
        }
    }

    /// A free corner for the cat and its size there, `u` is the size of one unit on the screen.
    fn cat_place(&self, tall: bool, u: Vec2) -> Option<(Vec2, f32)> {
        let points = vec2(self.cam.w, self.cam.h) / self.density * 0.5;
        let fit = |wide: f32, high: f32| (wide / (cat::ROOM.x * u.x)).min(high / (cat::ROOM.y * u.y)).min(1.1);
        // Nothing else is on the table of the title screen.
        if self.idle_turn {
            return Some(if self.cam.w < self.cam.h { (vec2(-0.5, -0.4), fit(0.86, 0.3)) } else { (vec2(0.7, -0.55), fit(0.5, 0.5)) });
        }
        // Below the buttons, behind the object.
        let (left, right, top, high) = if tall {
            (0.2, 1.02, 1.0 - 82.0 / points.y, 0.24)
        } else {
            // Beside the pause button, above the tools.
            (-1.0 + 74.0 / points.x, -(0.76 * self.cam.h / self.cam.w + 0.03).min(0.7) + 0.1, 0.97, 0.42)
        };
        let k = fit((right - left) * if tall { 0.75 } else { 1.0 }, high);
        let half = cat::ROOM * k * u * 0.5;
        (k > 0.4).then(|| (vec2(if tall { right - half.x } else { (left + right) * 0.5 }, top - half.y), k))
    }

    /// The tool that is being used right now.
    pub fn using(&self) -> Option<Tool> {
        self.rack.iter().find(|t| t.work.is_some()).map(|t| t.kind)
    }

    fn object(&self) -> Pose {
        let rise = smooth(self.entrance);
        let bounce = self.alive.map_or(0.0, |t| (-t * 4.0).exp() * (t * 18.0).sin() * 0.12);
        let mut o = Pose {
            pos: CENTER + Vec3::Y * ((1.0 - rise) * 1.4 + bounce),
            rot: Quat::from_rotation_x(self.pitch) * Quat::from_rotation_y(self.yaw + (1.0 - rise) * -0.7),
            scale: self.zoom,
        };
        if let (Some(t), false) = (self.alive, self.locked) {
            let still = self.coat.is_some();
            let ease = smooth(t * 1.2 - 0.2);
            // Closer to the middle now that nothing else is on the table.
            if self.tall {
                o.pos -= UP * 0.4 * ease;
                o.scale *= 1.0 + 0.12 * ease;
            }
            for (_, a) in self.repair.level.alive.iter().filter(|a| a.0 == WHOLE && !still) {
                match a {
                    Alive::Bob(v) => o.pos += o.rot * Vec3::from(*v) * (t * 2.6).sin() * ease,
                    // Shakes for a moment, then rests.
                    Alive::Swing(v) => o.rot *= Quat::from_scaled_axis(Vec3::from(*v) * (t * 30.0).sin() * ease * (1.0 - smooth(t * 0.6 - 1.0))),
                    _ => {}
                }
            }
        }
        o
    }

    /// Where an item sits when it is mounted, in world coordinates.
    fn seat(&self, slot: SlotId) -> Pose {
        let part = self.repair.part(slot);
        let o = self.object();
        let dir = Vec3::from(part.dir);
        let mut at = Vec3::from(part.at);
        let mut rot = if part.kind == Kind::Part { Quat::IDENTITY } else { front_turn(dir) };
        if part.kind == Kind::Screw {
            let loose = 1.0 - self.repair.slots[slot].tight;
            at += dir * loose * 0.24;
            rot *= Quat::from_rotation_z(loose * 9.0);
        }
        if let Some((i, item)) = self.detuned() {
            if self.repair.items[i].slot == Some(slot) {
                rot *= Quat::from_rotation_z(-item * TAU * 1.6);
            } else if part.id == "needle" {
                at += hands::off_station(item);
            }
        }
        if let Some(t) = self.alive.filter(|_| self.coat.is_none()) {
            let ease = smooth(t * 1.2 - 0.2);
            for (_, a) in self.repair.level.alive.iter().filter(|a| a.0 == part.id) {
                match a {
                    Alive::Spin(v) => rot = Quat::from_scaled_axis(Vec3::from(*v) * (t - 0.3).max(0.0)) * rot,
                    Alive::Swing(v) => rot = Quat::from_scaled_axis(Vec3::from(*v) * (t * 7.0).sin() * ease) * rot,
                    Alive::Bob(v) => at += Vec3::from(*v) * (t * 5.0).sin() * ease,
                    Alive::Show => {}
                }
            }
        }
        Pose { pos: o.pos + o.rot * at * o.scale, rot: o.rot * rot, scale: o.scale }
    }

    /// The knob that is out of tune, and how far it is turned.
    fn detuned(&self) -> Option<(ItemId, f32)> {
        self.repair.items.iter().enumerate().find(|i| i.1.flaw == Some(Fault::Detuned)).map(|(i, item)| (i, item.spots[0]))
    }

    fn goal(&self, i: ItemId) -> Pose {
        let item = &self.repair.items[i];
        let part = &self.repair.level.parts[item.part];
        let looks = &self.looks[item.part];
        if let Grab::Drag { item: d, .. } = self.grab {
            if d == i {
                let slot = self.best_slot(i).unwrap_or(item.part);
                let seat = self.seat_empty(slot);
                // Lifted above the finger, or the finger would hide it.
                let p = self.pointer - vec2(0.0, 34.0 * self.density);
                let pos = self.cam.on_plane(p, CENTER + TO_EYE * (self.repair.level.size * 0.5 + 0.5), TO_EYE);
                return Pose { pos: pos - seat.rot * looks.center * seat.scale, rot: seat.rot, scale: seat.scale };
            }
        }
        if let Some(s) = item.slot {
            return self.seat(s);
        }
        if let (true, Some(c)) = (item.scrapped, &self.carton) {
            // Thrown into the box, one on top of the other.
            let n = self.repair.items[..i].iter().filter(|i| i.scrapped).count();
            let (x, y, z) = [(-0.2, 0.28, 0.06), (0.2, 0.3, -0.08), (0.0, 0.42, 0.08), (-0.16, 0.52, -0.1), (0.18, 0.54, 0.06)][n % 5];
            let scale = (0.56 * c.scale / looks.span.max_element()).min(self.homes[item.part].1);
            let rot = Quat::from_rotation_y(n as f32 * 1.9 + 0.5) * Quat::from_rotation_x(0.4) * looks.rest;
            let mid = c.pos + c.rot * vec3(x, y, z) * c.scale + self.away();
            return Pose { pos: mid - rot * looks.center * scale, rot, scale };
        }
        if let (Kind::Plug, Some(c)) = (part.kind, part.cable) {
            let o = self.object();
            return Pose { pos: o.pos + o.rot * Vec3::from(c.rest) * o.scale, rot: o.rot * front_turn(part.dir.into()) * Quat::from_rotation_z(0.6), scale: o.scale };
        }
        if part.kind == Kind::Screw {
            // In the dish, one layer on top of the other.
            let c = self.views[i].cell.unwrap_or(0);
            let (ring, layer) = (c % 6, c / 6);
            let a = c as f32 * 2.4 + layer as f32 * 0.8;
            let far = if ring == 0 { 0.03 } else { 0.27 - layer as f32 * 0.05 };
            let at = vec3(a.cos() * far, 0.14 + layer as f32 * 0.1, a.sin() * far) * self.dish.scale;
            let rot = Quat::from_rotation_y(a * 1.7) * Quat::from_rotation_x(-0.5 - 0.6 * (c as f32 * 1.3).sin().abs());
            return Pose { pos: self.dish.pos + at, rot, scale: self.dish.scale * 1.05 };
        }
        let (pos, scale) = self.homes[item.part];
        Pose { pos, rot: looks.rest, scale }
    }

    /// Everything on the table is put away when the work is done.
    fn away(&self) -> Vec3 {
        UP * -4.0 * self.alive.map_or(0.0, |t| smooth(t - 0.3))
    }

    /// Lays the napkin over whatever is below it, so that nothing pokes through.
    fn drape(&mut self, dt: f32) -> bool {
        let Some(t) = self.rack.iter().find(|t| t.kind == Tool::Napkin) else { return false };
        let mut goal = [0.0; NODES * NODES];
        if t.work.is_some() {
            goal = [-0.1; NODES * NODES];
            let inv = t.pose.matrix().inverse();
            for i in (0..self.views.len()).filter(|&i| self.visible(i)) {
                let (l, m) = (&self.looks[self.repair.items[i].part], inv * self.views[i].pose.matrix());
                let (c, r) = (m.transform_point3(l.center), l.radius * self.views[i].pose.scale / t.pose.scale);
                if c.truncate().abs().max_element() - r < CLOTH && c.z + r > -0.1 {
                    rasterise(&l.cpu, &m, &mut goal);
                }
            }
            relax(&mut goal);
        }
        self.cloth.follow(&goal, dt)
    }

    fn seat_empty(&self, slot: SlotId) -> Pose {
        let mut p = self.seat(slot);
        let part = self.repair.part(slot);
        if part.kind == Kind::Screw {
            let o = self.object();
            p.pos = o.pos + o.rot * (Vec3::from(part.at) + Vec3::from(part.dir) * 0.24) * o.scale;
        }
        p
    }

    /// The empty place an item most likely belongs to: a possible one first, then the nearest to the finger.
    fn best_slot(&self, i: ItemId) -> Option<SlotId> {
        let cost = |s: SlotId| {
            let p = self.cam.project(self.seat_empty(s).pos);
            let blocked = self.repair.check_install(i, s).is_err();
            p.distance(self.pointer) + if blocked { 1e5 } else { 0.0 } + if self.facing(s) { 0.0 } else { 1e4 }
        };
        self.repair.open_for(i).into_iter().min_by(|a, b| cost(*a).total_cmp(&cost(*b)))
    }

    fn facing(&self, slot: SlotId) -> bool {
        (self.object().rot * Vec3::from(self.repair.part(slot).dir)).dot(TO_EYE) > 0.2
    }

    fn face(&mut self, slot: SlotId) {
        if !self.facing(slot) {
            self.turn_front(slot);
        }
    }

    fn turn_front(&mut self, slot: SlotId) {
        self.turn_side(self.repair.part(slot).dir.into());
    }

    /// Shows this side of the finished object for a while.
    pub fn show_side(&mut self, d: Vec3) {
        self.still = 0.0;
        self.turn_side(d);
    }

    fn turn_side(&mut self, d: Vec3) {
        let level = &self.repair.level;
        let pitch = if d.y > 0.7 { 0.25 } else if d.y < -0.7 { -2.4 } else { level.view.0.to_radians().min(-0.2) };
        let mut yaw = if d.y.abs() > 0.7 { self.yaw } else { -d.x.atan2(d.z) + level.view.1.to_radians() * 0.5 };
        yaw += ((self.yaw - yaw) / TAU).round() * TAU;
        self.aim = (pitch, yaw);
        self.spin = Vec2::ZERO;
    }

    /// Turns the object around.
    pub fn flip(&mut self) {
        let half = ((self.aim.1 - self.repair.level.view.1.to_radians()) / PI).round();
        self.aim = (self.repair.level.view.0.to_radians(), (half + 1.0) * PI + self.repair.level.view.1.to_radians() * if half as i32 % 2 == 0 { -1.0 } else { 1.0 });
        self.spin = Vec2::ZERO;
    }

    fn go(&mut self, i: ItemId) {
        self.views[i].from = self.views[i].pose;
        self.views[i].k = 0.0;
    }

    fn take_cell(&mut self, i: ItemId) {
        if self.views[i].cell.is_none() && self.repair.level.parts[self.repair.items[i].part].kind == Kind::Screw {
            let used: Vec<_> = self.views.iter().filter_map(|v| v.cell).collect();
            self.views[i].cell = (0..).find(|c| !used.contains(c));
        }
    }

    fn part_name(&self, slot: SlotId) -> &'static str {
        self.repair.part(slot).name
    }

    fn refuse(&mut self, r: Refusal) {
        let (note, by) = match r {
            Refusal::Held(by) => (Note::Held(self.part_name(by[0])), by),
            Refusal::Inside(by) => (Note::Inside(self.part_name(by[0])), by),
            Refusal::Worn => (Note::Broken, vec![]),
        };
        self.note = Some((note, 2.6));
        self.flash = by.into_iter().map(|s| (s, 1.0)).collect();
        self.cues.push(Cue::Refuse);
    }

    fn visible(&self, i: ItemId) -> bool {
        let part = &self.repair.level.parts[self.repair.items[i].part];
        let hidden = self.repair.level.alive.iter().any(|a| a.0 == part.id && matches!(a.1, Alive::Show));
        // A loose cable under a closed cover would poke through it.
        let inside = part.kind == Kind::Plug && self.repair.items[i].slot.is_none() && !self.repair.holders(self.repair.items[i].part).is_empty();
        !hidden && !inside && !self.repair.items[i].scrapped
    }

    /// Ray against one item: distance and the point and normal in item coordinates.
    fn hit(&self, i: ItemId, px: Vec2) -> Option<(f32, Vec3)> {
        let pose = &self.views[i].pose;
        if pose.scale < 0.01 {
            return None;
        }
        let inv = pose.rot.inverse();
        let from = inv * (self.cam.eye - pose.pos) / pose.scale;
        let dir = inv * self.cam.ray(px);
        self.looks[self.repair.items[i].part].cpu.hit(from, dir).map(|h| (h.0 * pose.scale, h.1))
    }

    /// A screw that is not in its hole.
    fn loose_screw(&self, i: ItemId) -> bool {
        self.repair.items[i].slot.is_none() && self.repair.part(self.repair.items[i].part).kind == Kind::Screw
    }

    /// The most useful screw in the dish, if the finger is there.
    fn screw_in_dish(&self, px: Vec2) -> Option<ItemId> {
        let at = self.cam.on_plane(px, self.dish.pos + Vec3::Y * 0.12, Vec3::Y);
        if at.distance(self.dish.pos) > rack::DISH * self.dish.scale * 1.12 {
            return None;
        }
        let all = || (0..self.views.len()).filter(|&i| self.loose_screw(i));
        let wanted = match self.hint { Some(Action::Install(i, _)) if self.loose_screw(i) => Some(i), _ => None };
        wanted.or_else(|| all().find(|&i| self.repair.open_for(i).into_iter().any(|s| self.facing(s) && self.repair.check_install(i, s).is_ok())))
            .or_else(|| all().find(|&i| self.repair.open_for(i).into_iter().any(|s| self.repair.check_install(i, s).is_ok())))
            .or_else(|| all().next())
    }

    fn pick(&self, px: Vec2) -> Option<ItemId> {
        if let Some(i) = self.screw_in_dish(px) {
            return Some(i);
        }
        let hits: Vec<(f32, ItemId)> = (0..self.views.len()).filter(|&i| self.visible(i) && !self.loose_screw(i)).filter_map(|i| Some((self.hit(i, px)?.0, i))).collect();
        let first = hits.iter().copied().min_by(|a, b| a.0.total_cmp(&b.0));
        // Small things win if they are close to the finger.
        let direct = first.is_some_and(|f| self.repair.items[f.1].slot.is_some_and(|s| !self.repair.part(s).fixed && self.repair.check_remove(s).is_ok()));
        let reach = if direct { 13.0 } else { 26.0 } * self.density;
        let small = (0..self.views.len())
            .filter(|&i| {
                let it = &self.repair.items[i];
                self.visible(i) && !self.loose_screw(i) && match it.slot {
                    Some(s) => self.repair.part(s).kind != Kind::Part && self.repair.check_remove(s).is_ok() && self.facing(s),
                    None => true,
                }
            })
            .filter_map(|i| {
                let c = self.views[i].pose;
                let p = c.pos + c.rot * self.looks[self.repair.items[i].part].center * c.scale;
                let d = self.cam.project(p).distance(px);
                (d < reach && first.is_none_or(|f| f.0 > p.distance(self.cam.eye) - 0.5)).then_some((d, i))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        small.or(first).map(|h| h.1)
    }

    /// Whether the finger is on the object itself, not on a part that lies on the table.
    pub fn touches(&self, px: Vec2) -> bool {
        self.pick(px).is_some_and(|i| self.repair.items[i].slot.is_some())
    }

    /// The middle of a part in its place, in pixels.
    pub fn heart(&self, s: SlotId) -> Vec2 {
        let seat = if self.repair.slots[s].item.is_some() { self.seat(s) } else { self.seat_empty(s) };
        self.cam.project(seat.pos + seat.rot * self.looks[s].center * seat.scale)
    }

    /// The nearest of these faults that is still in the object, and its distance in pixels.
    /// The ear hears through the case.
    pub fn hear(&self, px: Vec2, faults: impl Iterator<Item = (usize, SlotId, Fault)>) -> Option<(usize, Fault, f32)> {
        faults
            .filter(|&(_, s, f)| if f == Fault::Loose { self.repair.slots[s].item.is_none() } else { self.repair.slots[s].item.is_some_and(|i| self.repair.items[i].worn || !self.repair.items[i].clean()) })
            .map(|(n, s, f)| {
                (n, f, self.heart(s).distance(px))
            })
            .min_by(|a, b| a.2.total_cmp(&b.2))
    }

    /// A part lights up for a moment.
    pub fn point_out(&mut self, slot: SlotId) {
        self.flash.push((slot, 1.0));
    }

    /// Turns the object without touching anything on it.
    pub fn hold(&mut self, px: Vec2) {
        self.pointer = px;
        self.spin = Vec2::ZERO;
        self.aim = (self.pitch, self.yaw);
        self.grab = Grab::Turn;
    }

    pub fn down(&mut self, px: Vec2) {
        self.pointer = px;
        self.spin = Vec2::ZERO;
        self.aim = (self.pitch, self.yaw);
        self.still = 0.0;
        if self.cat.hit(self.cam.eye, self.cam.ray(px)) && self.pick(px).is_none() && self.pick_spot(px).is_none() {
            self.grab = Grab::Stroke;
            self.cat.stroke(&mut self.cues);
            return;
        }
        if self.coat.as_ref().is_some_and(|c| !c.finished()) && !self.locked && self.brush(px) {
            self.grab = Grab::Paint;
            self.cues.push(Cue::Pick);
            return;
        }
        if self.locked || self.alive.is_some() {
            self.tap = Some(px);
            self.grab = Grab::Turn;
            return;
        }
        if self.ready {
            // Everything is in place: a tap tries it out, dragging turns it.
            self.grab = Grab::Maybe { item: self.pick(px), start: px };
            return;
        }
        // Screws win over dirt next to them.
        let on_screw = (0..self.repair.slots.len()).any(|s| {
            let part = self.repair.part(s);
            part.kind == Kind::Screw && self.repair.slots[s].item.is_some() && self.repair.check_remove(s).is_ok() && self.facing(s)
                && self.cam.project(self.seat(s).pos).distance(px) < 13.0 * self.density
        });
        if let Some(i) = self.pick_spot(px).filter(|&i| !on_screw || self.hint == Some(Action::Rub(i))) {
            self.grab = Grab::Rub { item: i };
            self.moved(px);
            return;
        }
        let item = self.pick(px);
        self.grab = Grab::Maybe { item, start: px };
        let Some(i) = item else { return };
        let it = &self.repair.items[i];
        if let Some(s) = it.slot {
            if self.repair.part(s).kind == Kind::Screw {
                match self.repair.check_remove(s) {
                    Ok(()) => {
                        let tight = self.repair.slots[s].tight;
                        self.grab = Grab::Screw { slot: s, tighten: tight < 1.0, angle: 0.0 };
                        self.ticks = (tight * 6.0) as i32;
                        self.cues.push(Cue::Pick);
                    }
                    Err(r) => self.refuse(r),
                }
            }
        } else {
            self.lift(i, None);
        }
    }

    fn lift(&mut self, i: ItemId, from: Option<SlotId>) {
        self.grab = Grab::Drag { item: i, from };
        self.go(i);
        self.cues.push(Cue::Pick);
        if from.is_none() {
            if let Some(s) = self.best_slot(i) {
                self.face(s);
            }
        }
    }

    pub fn moved(&mut self, px: Vec2) {
        let step = px - self.pointer;
        let before = self.pointer;
        self.pointer = px;
        match self.grab {
            Grab::None => {}
            Grab::Stroke => self.cat.stroke(&mut self.cues),
            Grab::Paint => {
                let n = (step.length() / (12.0 * self.density)).ceil().clamp(1.0, 6.0);
                for i in 1..=n as i32 {
                    self.brush(before.lerp(px, i as f32 / n));
                }
                self.rubbed += step.length() / self.density;
                if self.rubbed > 60.0 {
                    self.rubbed = 0.0;
                    self.cues.push(if self.help.spray { Cue::Oil } else { Cue::Rub });
                }
            }
            Grab::Maybe { item, start } => {
                if px.distance(start) < 8.0 * self.density {
                    return;
                }
                let slot = item.and_then(|i| self.repair.items[i].slot);
                match (item, slot) {
                    (Some(i), Some(s)) if !self.ready && !self.repair.part(s).fixed && self.repair.check_remove(s).is_ok() => {
                        self.repair.remove(s);
                        self.take_cell(i);
                        self.lift(i, Some(s));
                    }
                    _ => self.grab = Grab::Turn,
                }
            }
            Grab::Turn => {
                if self.tap.is_some_and(|t| t.distance(px) > 8.0 * self.density) {
                    self.tap = None;
                }
                let k = 0.0075 / self.density;
                self.yaw += step.x * k;
                self.pitch = (self.pitch + step.y * k).clamp(-2.6, 1.0);
                self.aim = (self.pitch, self.yaw);
                self.spin = self.spin * 0.6 + step * k * 0.4 * 60.0;
            }
            Grab::Screw { slot, tighten, .. } => {
                // Circling around the screw turns it faster than just holding.
                let c = self.cam.project(self.seat(slot).pos);
                let (a, b) = (before - c, px - c);
                if a.length() > 6.0 * self.density && b.length() > 6.0 * self.density {
                    self.turn_screw(slot, tighten, a.angle_to(b).abs() / TAU * 0.5);
                }
            }
            Grab::Rub { item } => {
                if let Some(k) = self.repair.items[item].flaw.and_then(hands::per_circle) {
                    let c = self.cam.project(self.views[item].pose.matrix().transform_point3(self.views[item].spots[0].a));
                    let (a, b) = (before - c, px - c);
                    if a.length().min(b.length()) > 6.0 * self.density {
                        self.treat(item, 0, a.angle_to(b).abs() / TAU * k * self.repair.items[item].flaw.map_or(1.0, |f| self.help.speed(f)));
                    }
                }
                for k in [0.5, 1.0] {
                    self.rub(item, before.lerp(px, k), step.length() * 0.5);
                    if self.repair.items[item].clean() {
                        break;
                    }
                }
            }
            Grab::Drag { item, .. } => self.swap_screw(item),
        }
    }

    /// Screws of different sizes lie in one dish: the hand always has the one for the nearest hole.
    fn swap_screw(&mut self, held: ItemId) {
        if !self.loose_screw(held) {
            return;
        }
        let near = (0..self.repair.slots.len())
            .filter(|&s| self.repair.part(s).kind == Kind::Screw && self.repair.slots[s].item.is_none() && self.facing(s))
            .min_by(|a, b| self.reach_of(*a).total_cmp(&self.reach_of(*b)));
        let Some(s) = near.filter(|&s| !self.repair.fits(held, s) && self.reach_of(s) < 60.0 * self.density) else { return };
        let other = (0..self.views.len()).find(|&i| i != held && self.loose_screw(i) && self.repair.fits(i, s) && self.repair.check_install(i, s).is_ok());
        if let Some(i) = other {
            (self.views[i].pose, self.views[held].pose) = (self.views[held].pose, self.views[i].pose);
            (self.views[i].cell, self.views[held].cell) = (self.views[held].cell, self.views[i].cell);
            self.go(i);
            self.go(held);
            self.grab = Grab::Drag { item: i, from: None };
        }
    }

    /// Distance in pixels between the held thing and a place.
    fn reach_of(&self, s: SlotId) -> f32 {
        self.cam.project(self.seat_empty(s).pos).distance(self.pointer - vec2(0.0, 34.0 * self.density))
    }

    /// Distance in pixels from the finger to a spot, and how far away it still counts.
    fn spot_distance(&self, i: ItemId, k: usize, px: Vec2) -> (f32, f32) {
        let (s, pose) = (&self.views[i].spots[k], self.views[i].pose);
        let at = |v: Vec3| self.cam.project(pose.pos + pose.rot * v * pose.scale);
        if self.repair.items[i].flaw == Some(Fault::Slipped) {
            // It has to be taken by its free end.
            return (px.distance(at(hands::spring_end(s, self.repair.items[i].spots[k]))), 24.0 * self.density);
        }
        let (a, b) = (at(s.a), at(s.b));
        let ab = b - a;
        let t = if ab.length_squared() > 1e-3 { ((px - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
        let unit = self.cam.h / (2.0 * (FOV.to_radians() * 0.5).tan() * self.dist);
        let size = if self.repair.items[i].flaw == Some(Fault::Cracked) { 0.0 } else { s.size * pose.scale * unit };
        (px.distance(a + ab * t), size.max(17.0 * self.density))
    }

    /// A dirty or cracked place under the finger that nothing covers.
    fn pick_spot(&self, px: Vec2) -> Option<ItemId> {
        let mut best: Option<(f32, ItemId)> = None;
        for i in (0..self.views.len()).filter(|&i| self.visible(i) && !self.repair.items[i].clean()) {
            if self.repair.items[i].flaw == Some(Fault::Detuned) && !self.repair.tunable() {
                continue;
            }
            for (k, s) in self.views[i].spots.iter().enumerate().filter(|(k, _)| self.repair.items[i].spots[*k] < 1.0) {
                let (d, reach) = self.spot_distance(i, k, px);
                let pose = self.views[i].pose;
                if d > reach || best.is_some_and(|b| b.0 <= d) || self.repair.items[i].slot.is_some_and(|s| !self.facing(s)) {
                    continue;
                }
                // One visible point is enough, the finger is bigger than the spot anyway.
                let open = [s.a, (s.a + s.b) * 0.5, s.b].into_iter().any(|v| {
                    let v = pose.pos + pose.rot * v * pose.scale;
                    let (depth, p) = (v.distance(self.cam.eye) - 0.06, self.cam.project(v));
                    !(0..self.views.len()).any(|o| o != i && self.visible(o) && self.hit(o, p).is_some_and(|h| h.0 < depth))
                });
                // Behind the rim of the body it still counts, behind a loose part it does not.
                let direct = || self.pick(px).is_none_or(|p| p == i || self.repair.items[p].slot.is_some_and(|s| self.repair.part(s).fixed));
                if open || self.hint == Some(Action::Rub(i)) || direct() {
                    best = Some((d, i));
                }
            }
        }
        // A loose part right under the finger is not dirt, even if the dirt goes on behind it.
        let other = |i: ItemId| {
            self.pick(px).filter(|&p| p != i).and_then(|p| self.repair.items[p].slot)
                .is_some_and(|s| !self.repair.part(s).fixed && self.repair.check_remove(s).is_ok())
        };
        // What the hint asks for always works.
        best.map(|b| b.1).filter(|&i| self.hint == Some(Action::Rub(i)) || !other(i))
    }

    fn rub(&mut self, i: ItemId, px: Vec2, moved: f32) {
        let flaw = self.repair.items[i].flaw.unwrap_or(Fault::Dirty);
        let pose = self.views[i].pose;
        let hold = flaw.hold();
        let mut near: Option<(f32, usize)> = None;
        for k in 0..self.views[i].spots.len() {
            let (d, reach) = self.spot_distance(i, k, px);
            let done = self.repair.items[i].spots[k];
            if done < 1.0 && near.is_none_or(|n| d < n.0) {
                near = Some((d, k));
            }
            if hold.is_none() && flaw != Fault::Slipped && d < reach && done < 1.0 {
                let gain = moved / self.density / if flaw == Fault::Cracked { 36.0 } else { 80.0 };
                self.treat(i, k, gain * self.help.speed(flaw));
            }
        }
        if flaw == Fault::Slipped {
            self.pull(i, px);
        }
        if let Some((_, k)) = near {
            let s = &self.views[i].spots[k];
            let normal = pose.rot * s.normal;
            // Held tools stay at the spot, the others follow the finger on the surface.
            let p = if hold.is_some() { s.a } else { self.hit(i, px).map_or((s.a + s.b) * 0.5, |h| h.1) };
            let done = self.repair.items[i].spots[k];
            let lean = (normal + TO_EYE * 0.8 + vec3(0.8, 0.0, 0.0)).normalize();
            let (rot, off) = match flaw {
                Fault::Dirty => (front_turn(normal) * Quat::from_rotation_z((self.time * 9.0).sin() * 0.3), 0.01),
                Fault::Slack => (front_turn((normal + vec3(0.12, 0.1, 0.0)).normalize()) * Quat::from_rotation_z(-done * TAU * 5.0), -0.05),
                Fault::Dry => (front_turn(lean), 0.1),
                // The spool goes around in front of the coil.
                Fault::Unwound => (front_turn(lean) * Quat::from_rotation_z(done * TAU * 5.0), 0.3),
                _ => (front_turn(lean), 0.02),
            };
            let scale = if flaw == Fault::Dirty { 0.62 } else { 0.95 };
            let p = match flaw {
                Fault::Slipped => hands::spring_end(s, done),
                Fault::Unwound => { let d = Vec2::from_angle(done * TAU * 5.0) * 0.46; p + pose.rot.inverse() * (Vec3::X * d.x + UP * d.y) }
                _ => p,
            };
            if let Some(tool) = flaw.tool() {
                self.take_up(tool, Pose { pos: pose.pos + pose.rot * p * pose.scale + normal * off, rot, scale });
            }
        }
        self.rubbed += moved / self.density;
        if self.rubbed > 45.0 && hold.is_none() && flaw != Fault::Slipped {
            self.rubbed = 0.0;
            self.cues.push(if flaw == Fault::Cracked { Cue::Glue } else { Cue::Rub });
        }
        if self.repair.items[i].clean() {
            self.cues.push(Cue::Healed);
            let at = pose.pos + pose.rot * self.looks[self.repair.items[i].part].center * pose.scale;
            self.burst(at, 12, 0xF2C14E);
            self.hint = None;
            self.grab = Grab::Turn;
        }
    }

    /// The free end of a spring follows the finger on the way to its hook.
    fn pull(&mut self, i: ItemId, px: Vec2) {
        let (s, pose, old) = (&self.views[i].spots[0], self.views[i].pose, self.repair.items[i].spots[0]);
        let at = |k: f32| self.cam.project(pose.matrix().transform_point3(hands::spring_end(s, k)));
        let (a, ab) = (at(0.0), at(1.0) - at(0.0));
        let k = ((px - a).dot(ab) / ab.length_squared().max(1.0)).clamp(0.0, 1.0);
        // Not far from the hook it slips on by itself.
        let near = (1.0 - k) * ab.length() < 7.0 * self.density;
        if (k * 9.0) as i32 != (old * 9.0) as i32 {
            self.cues.push(Cue::Stretch(k));
        }
        if near {
            self.treat(i, 0, 1.0);
            self.cues.push(Cue::Snap);
        } else if old < 1.0 {
            self.repair.items[i].spots[0] = k;
        }
    }

    /// Springs that were let go on the way slip back.
    fn slip(&mut self, dt: f32) -> bool {
        let held = match self.grab { Grab::Rub { item } => Some(item), _ => None };
        let mut busy = false;
        for (_, i) in self.repair.items.iter_mut().enumerate().filter(|(i, v)| v.flaw == Some(Fault::Slipped) && Some(*i) != held) {
            if i.spots[0] > 0.0 && i.spots[0] < 1.0 {
                i.spots[0] = (i.spots[0] - dt * 5.0).max(0.0);
                busy = true;
            }
        }
        busy
    }

    /// Goes on with one spot.
    fn treat(&mut self, i: ItemId, k: usize, gain: f32) {
        let done = &mut self.repair.items[i].spots[k];
        *done = (*done + gain).min(1.0);
        if *done >= 1.0 {
            let count = self.repair.items[i].spots.iter().filter(|s| **s >= 1.0).count() as u32;
            self.cues.push(Cue::Spot(count));
            let (s, pose) = (&self.views[i].spots[k], self.views[i].pose);
            let at = pose.pos + pose.rot * (s.a + s.b) * 0.5 * pose.scale;
            let gold = matches!(self.repair.items[i].flaw, Some(Fault::Cracked | Fault::Dry));
            self.burst(at, 3, if gold { 0xF2C14E } else { 0xFFFFFF });
        }
    }

    /// Oil, solder and the pencil work while the finger rests on the place.
    fn hold_tool(&mut self, i: ItemId, dt: f32) {
        let Some(seconds) = self.repair.items[i].flaw.and_then(Fault::hold) else {
            if self.repair.items[i].flaw == Some(Fault::Slipped) {
                self.rub(i, self.pointer, 0.0);
            }
            return;
        };
        // A finger that circles may swing out far.
        let wide = self.repair.items[i].flaw.and_then(hands::per_circle).is_some();
        let open = (0..self.views[i].spots.len()).filter(|&k| self.repair.items[i].spots[k] < 1.0);
        let near = open.map(|k| (self.spot_distance(i, k, self.pointer), k)).filter(|(d, _)| wide || d.0 < d.1 * 1.6).min_by(|a, b| a.0 .0.total_cmp(&b.0 .0));
        if let Some((_, k)) = near {
            self.rubbed -= dt;
            if self.rubbed < 0.0 {
                let (cue, wait) = match self.repair.items[i].flaw {
                    Some(Fault::Dry) => (Cue::Oil, 0.5),
                    Some(Fault::Joint) => (Cue::Solder, 0.35),
                    Some(Fault::Detuned) => (Cue::Static(self.repair.items[i].spots[k]), 0.2),
                    _ => (Cue::Wind, 0.16),
                };
                self.cues.push(cue);
                self.rubbed = wait;
                if cue == Cue::Solder {
                    let (s, pose) = (&self.views[i].spots[k], self.views[i].pose);
                    let at = pose.pos + pose.rot * s.a * pose.scale;
                    self.burst(at, 1, 0xE9E4EC);
                }
            }
            self.treat(i, k, dt / seconds * self.repair.items[i].flaw.map_or(1.0, |f| self.help.speed(f)));
        }
        self.rub(i, self.pointer, 0.0);
    }

    fn take_up(&mut self, kind: Tool, at: Pose) {
        if let Some(t) = self.rack.iter_mut().find(|t| t.kind == kind) {
            t.work = Some(at);
            t.stay = 0.45;
        }
    }

    fn turn_screw(&mut self, slot: SlotId, tighten: bool, by: f32) {
        let by = by * if self.help.driver { 1.9 } else { 1.0 };
        let s = &mut self.repair.slots[slot];
        let Some(item) = s.item else { return };
        s.tight = (s.tight + if tighten { by } else { -by }).clamp(0.0, 1.0);
        let tight = s.tight;
        let tick = (tight * 6.0) as i32;
        if tick != self.ticks {
            self.ticks = tick;
            self.cues.push(Cue::Ratchet(tight));
        }
        if tighten && tight >= 1.0 {
            self.cues.push(Cue::ScrewIn);
            let at = self.seat(slot).pos;
            self.burst(at, 4, 0xFFF3CF);
            self.grab = Grab::None;
            self.hint = None;
        } else if !tighten && tight <= 0.0 {
            self.cues.push(Cue::ScrewOut);
            self.repair.remove(slot);
            self.take_cell(item);
            self.go(item);
            self.grab = Grab::None;
            self.hint = None;
        }
    }

    pub fn up(&mut self) {
        self.second = None;
        match std::mem::replace(&mut self.grab, Grab::None) {
            Grab::Maybe { item, .. } => self.tapped(item),
            Grab::Drag { item, from } => self.dropped(item, from),
            Grab::Paint => self.lay_down(),
            Grab::Turn => {
                self.aim = (self.pitch, self.yaw);
                if self.tap.take().is_some_and(|t| t.distance(self.pointer) < 8.0 * self.density) && self.alive.is_some_and(|t| t > 1.0) && !self.locked
                    && self.pick(self.pointer).is_some()
                {
                    self.alive = Some(0.0);
                    self.cues.push(Cue::Voice(self.repair.level.voice));
                }
            }
            _ => {}
        }
        self.still = 0.0;
    }

    /// The system took the finger away, or a second one arrived.
    pub fn cancel(&mut self) {
        if let Grab::Drag { item, from } = self.grab {
            self.grab = Grab::None;
            self.dropped(item, from);
        }
        self.grab = Grab::None;
        self.second = None;
        if let Some(c) = &mut self.coat {
            c.hold(None);
        }
    }

    /// Begins to paint the finished object. `plain` is how it was made.
    pub fn start_coat(&mut self, plain: &Level, look: Option<u32>) {
        self.coat = Some(Coat::new(plain, &self.repair.level, look, self.help.spray));
        self.aim = (self.repair.level.view.0.to_radians(), self.repair.level.view.1.to_radians() + ((self.yaw - self.repair.level.view.1.to_radians()) / TAU).round() * TAU);
        self.settle();
    }

    /// Ends it at once, for everybody who does not want to paint.
    pub fn drop_coat(&mut self) {
        if let Some(mut c) = self.coat.take() {
            self.trash.append(&mut c.meshes());
            self.settle();
        }
    }

    /// Moving parts glide to where they are now.
    fn settle(&mut self) {
        for i in 0..self.views.len() {
            if self.repair.items[i].slot.is_some_and(|s| self.repair.level.alive.iter().any(|a| a.0 == self.repair.part(s).id)) {
                self.go(i);
            }
        }
    }

    /// Paints where the finger is. Returns whether it is on the object.
    fn brush(&mut self, px: Vec2) -> bool {
        let Some(i) = self.pick(px).filter(|&i| self.repair.items[i].slot.is_some()) else { return false };
        let Some((_, p)) = self.hit(i, px) else { return false };
        let world = self.views[i].pose.matrix().transform_point3(p);
        let o = self.object();
        let at = o.matrix().inverse().transform_point3(world);
        let out = (o.rot * at).normalize_or(TO_EYE);
        if let Some(c) = &mut self.coat {
            c.stroke(at);
            if !c.finished() {
                c.hold(Some((world, out)));
            }
        }
        true
    }

    /// The brush leaves the object, which turns to where paint is missing.
    fn lay_down(&mut self) {
        let turn = self.object().rot;
        let Some(c) = &mut self.coat else { return };
        c.hold(None);
        if let Some(side) = c.next_side(turn) {
            self.show_side(side);
        }
    }

    /// Where a point of a part is on the screen.
    pub fn point_of(&self, part: usize, p: Vec3) -> Vec2 {
        self.cam.project(self.seat(part).matrix().transform_point3(p))
    }

    /// Something golden around the middle of the screen.
    pub fn sparkle(&mut self, px: Vec2, n: usize) {
        let at = self.cam.on_plane(px, CENTER + TO_EYE * self.repair.level.size * 0.4, TO_EYE);
        self.burst(at, n, 0xF2C14E);
        self.burst(at, n / 2, 0xFFFFFF);
    }

    /// Two fingers: zoom.
    pub fn pinch(&mut self, a: Vec2, b: Vec2) {
        if self.second.is_none() {
            self.cancel();
        }
        let now = a - b;
        if let Some(old) = self.second {
            self.zoom = (self.zoom * now.length() / old.length().max(1.0)).clamp(0.75, 1.7);
        }
        self.second = Some(now);
    }

    fn tapped(&mut self, item: Option<ItemId>) {
        let Some(i) = item else { return };
        if self.ready {
            self.finish();
            return;
        }
        let Some(s) = self.repair.items[i].slot else { return };
        if self.repair.part(s).fixed {
            return;
        }
        self.views[i].shake = 1.0;
        match self.repair.check_remove(s) {
            Err(r) => self.refuse(r),
            Ok(()) => self.cues.push(Cue::Tap),
        }
    }

    fn dropped(&mut self, i: ItemId, from: Option<SlotId>) {
        let slot = self.best_slot(i);
        let near = |b: &Self, s: SlotId, points: f32| {
            let r = b.looks[b.repair.items[i].part].radius * 0.6 / b.dist;
            let looks = &b.looks[b.repair.items[i].part];
            let seat = b.seat_empty(s);
            let target = b.cam.project(seat.pos + seat.rot * looks.center * seat.scale);
            let held = b.pointer - vec2(0.0, 34.0 * b.density);
            held.distance(target).min(b.pointer.distance(target)) < points * b.density + r * b.cam.h
        };
        self.go(i);
        if self.repair.items[i].scrapped {
            // It lands in the box a moment later, see `update`.
            self.cues.push(Cue::Tool);
            self.hint = None;
            return;
        }
        if let Some(s) = slot {
            // A short pull lets the part slip back, a real one puts it into the tray.
            if near(self, s, if from.is_some() { 24.0 } else { 70.0 }) {
                match self.repair.install(i, s) {
                    Ok(()) => {
                        self.views[i].cell = None;
                        self.cues.push(Cue::Snap);
                        self.hint = None;
                        if from.is_none() {
                            let at = self.seat(s).pos;
                            self.burst(at, 6, 0xFFF3CF);
                        }
                        return;
                    }
                    // Pulled out just now: it simply goes to the tray.
                    Err(_) if from.is_some() => {}
                    Err(r) => self.refuse(r),
                }
            } else if from.is_some() {
                self.hint = None;
            }
        }
        if self.repair.part(self.repair.items[i].part).kind != Kind::Plug {
            self.take_cell(i);
        }
        self.cues.push(Cue::Drop);
    }

    fn finish(&mut self) {
        self.alive = Some(0.0);
        self.ready = false;
        self.hint = None;
        self.zoom = 1.0;
        self.still = 0.0;
        self.cues.push(Cue::Voice(self.repair.level.voice));
        self.cues.push(Cue::Win);
        let (pitch, yaw) = (self.repair.level.view.0.to_radians(), self.repair.level.view.1.to_radians());
        self.aim = (pitch, yaw + ((self.yaw - yaw) / TAU).round() * TAU);
        for _ in 0..5 {
            let at = CENTER + vec3(self.rng.range(-1.5, 1.5), self.rng.range(0.0, 1.0), self.rng.range(-0.5, 1.0));
            let color = [0xF2C14E, 0xE2725B, 0x3F9490, 0xFFF3CF, 0x8FBFD6][self.rng.below(5)];
            self.burst(at, 10, color);
        }
    }

    pub fn set_view(&mut self, yaw: f32, pitch: f32) {
        (self.yaw, self.pitch, self.aim) = (yaw, pitch, (pitch, yaw));
    }

    /// Shows a finished object, for the title screen.
    pub fn show_off(&mut self) {
        self.alive = Some(1.0);
        self.locked = true;
        self.idle_turn = true;
    }

    /// A finished object that works and can be looked at.
    pub fn play_again(&mut self) {
        self.alive = Some(0.0);
        self.cues.push(Cue::Voice(self.repair.level.voice));
    }

    fn burst(&mut self, pos: Vec3, n: usize, color: u32) {
        for _ in 0..n {
            let d = vec3(self.rng.range(-1.0, 1.0), self.rng.range(0.2, 1.4), self.rng.range(-1.0, 1.0));
            self.sparks.push(Spark { pos, vel: d * self.rng.range(1.0, 2.4), life: self.rng.range(0.6, 1.0), color, note: false });
        }
    }

    pub fn ask_hint(&mut self) {
        let a = self.repair.next();
        self.hint = Some(a);
        self.hint_time = 0.0;
        self.grip = None;
        self.turn_to(a);
    }

    fn turn_to(&mut self, a: Action) {
        match a {
            Action::Remove(s) | Action::Tighten(s) => {
                // Facing the player is not enough when the rim of the body hides it.
                let hidden = self.repair.slots[s].item.is_some_and(|i| {
                    let grip = if self.repair.part(s).kind == Kind::Screw { self.looks[s].center } else { self.find_grip(i) };
                    let pose = self.views[i].pose;
                    self.pick(self.cam.project(pose.pos + pose.rot * grip * pose.scale)) != Some(i)
                });
                if hidden {
                    let looked = self.pitch;
                    self.turn_front(s);
                    // Something tall stands in front of a screw on top: bring it to the player's side.
                    let (at, dir) = (self.repair.part(s).at, self.repair.part(s).dir);
                    let near = |yaw: f32| yaw + ((self.yaw - yaw) / TAU).round() * TAU;
                    let view = self.repair.level.view;
                    if dir[1] > 0.7 && at[0].hypot(at[2]) > 0.5 {
                        self.aim = (view.0.to_radians(), near(-at[0].atan2(at[2])));
                    } else if dir[1] > 0.7 && (looked - self.aim.0).abs() < 0.05 {
                        // From above it was hidden as well. Near the middle the front is the best side.
                        self.aim.1 = near(view.1.to_radians());
                    }
                } else {
                    self.face(s);
                }
            }
            Action::Install(_, s) => self.face(s),
            Action::Rub(i) => {
                if let Some(s) = self.repair.items[i].slot {
                    self.face(s);
                }
            }
            Action::Finish => {}
        }
    }

    /// Whether the player has to turn the object to reach the hinted place.
    pub fn hint_is_behind(&self) -> bool {
        match self.hint {
            Some(Action::Remove(s) | Action::Install(_, s) | Action::Tighten(s)) => !self.facing(s),
            Some(Action::Rub(i)) => self.repair.items[i].slot.is_some_and(|s| !self.facing(s)),
            _ => false,
        }
    }

    pub fn is_busy_turning(&self) -> bool {
        (self.aim.0 - self.pitch).abs() + (self.aim.1 - self.yaw).abs() > 0.05
    }

    /// Looks for a place where the finger really touches the item, not a hole in it.
    fn find_grip(&self, i: ItemId) -> Vec3 {
        let looks = &self.looks[self.repair.items[i].part];
        let pose = self.views[i].pose;
        let touches = |v: Vec3| self.pick(self.cam.project(pose.pos + pose.rot * v * pose.scale)) == Some(i);
        let all: Vec<&[Vertex]> = looks.cpu.solid.chunks(3).chain(looks.cpu.glass.chunks(3)).collect();
        let step = (all.len() / 160).max(1);
        let middles = all.iter().step_by(step).map(|t| (Vec3::from(t[0].pos) + Vec3::from(t[1].pos) + Vec3::from(t[2].pos)) / 3.0);
        std::iter::once(looks.center).chain(middles).find(|v| touches(*v)).unwrap_or(looks.center)
    }

    /// Start and end of the gesture the hint asks for, in pixels.
    pub fn hint_points(&self) -> Option<(Vec2, Vec2)> {
        let of = |i: ItemId| {
            let p = self.views[i].pose;
            let grip = self.grip.filter(|g| g.0 == i).map_or(self.looks[self.repair.items[i].part].center, |g| g.1);
            self.cam.project(p.pos + p.rot * grip * p.scale)
        };
        let seat = |s: SlotId| {
            let p = if self.repair.slots[s].item.is_some() { self.seat(s) } else { self.seat_empty(s) };
            self.cam.project(p.pos + p.rot * self.looks[s].center * p.scale)
        };
        Some(match self.hint? {
            Action::Rub(i) => {
                let k = self.repair.items[i].spots.iter().position(|s| *s < 1.0)?;
                let (s, p) = (&self.views[i].spots[k], self.views[i].pose);
                let at = |v: Vec3| self.cam.project(p.pos + p.rot * v * p.scale);
                if self.repair.items[i].flaw == Some(Fault::Slipped) {
                    return Some((at(hands::spring_end(s, self.repair.items[i].spots[k])), at(hands::spring_end(s, 1.0))));
                }
                if s.a == s.b { let c = at(s.a); if self.repair.items[i].flaw.is_some_and(|f| f.hold().is_some()) { (c, c) } else { (c - vec2(11.0, 0.0) * self.density, c + vec2(11.0, 0.0) * self.density) } } else { (at(s.a), at(s.b)) }
            }
            Action::Remove(s) if self.repair.part(s).kind == Kind::Screw => { let p = seat(s); (p, p) }
            Action::Remove(s) => {
                // Over to where it will lie on the table.
                let p = of(self.repair.slots[s].item?);
                let worn = self.repair.slots[s].item.is_some_and(|i| self.repair.items[i].worn);
                if let (true, Some(c)) = (worn, &self.carton) {
                    return Some((p, self.cam.project(c.pos + Vec3::Y * 0.3 * c.scale)));
                }
                let home = self.cam.project(self.homes[s].0 + self.looks[s].rest * self.looks[s].center * self.homes[s].1);
                (p, if self.repair.part(s).kind == Kind::Part { home } else { p + vec2(0.0, 110.0) * self.density })
            }
            Action::Install(i, s) => (of(i), seat(s)),
            Action::Tighten(s) => { let p = seat(s); (p, p) }
            Action::Finish => { let p = self.cam.project(CENTER); (p, p) }
        })
    }

    pub fn item_fault(&self, i: ItemId) -> Option<Fault> {
        self.repair.items[i].flaw
    }

    /// Advances time. Returns false when nothing moves and no new picture is needed.
    pub fn update(&mut self, dt: f32) -> bool {
        self.time += dt;
        self.entrance = (self.entrance + dt * 1.5).min(1.0);
        let mut busy = self.entrance < 1.0 || self.grab != Grab::None || !self.sparks.is_empty() || self.alive.is_some() || self.idle_turn;

        if let Some(t) = &mut self.alive {
            *t += dt;
        }
        for w in &mut self.wet {
            w.k = (w.k + dt * 1.7).min(1.0);
        }
        if let Some(c) = &mut self.coat {
            let was = c.finished();
            if c.update(dt) {
                self.hidden.extend(c.parts());
                // From now on the simple meshes have the same colours.
                self.drop_coat();
            } else if c.finished() && !was || c.finished() && self.grab == Grab::Paint {
                self.grab = Grab::None;
            }
            busy = true;
        }
        self.still += dt;
        let showing = self.alive.is_some() && !self.locked && self.still > 3.0 && self.coat.is_none();
        if (self.idle_turn || showing) && self.grab == Grab::None {
            self.yaw += dt * 0.25;
            self.aim.1 = self.yaw;
        }
        self.sing(dt);
        busy |= self.cat.update(dt, self.grab == Grab::None, &mut self.cues);
        if let Grab::Rub { item } = self.grab {
            self.hold_tool(item, dt);
        }
        if self.grab == Grab::None || matches!(self.grab, Grab::Drag { .. }) {
            if self.spin.length() > 0.02 {
                self.yaw += self.spin.x * dt;
                self.pitch = (self.pitch + self.spin.y * dt).clamp(-2.6, 1.0);
                self.spin *= (-dt * 5.0).exp();
                self.aim = (self.pitch, self.yaw);
                busy = true;
            }
            let k = 1.0 - (-dt * 9.0).exp();
            let (dp, dy) = (self.aim.0 - self.pitch, self.aim.1 - self.yaw);
            if dp.abs() + dy.abs() > 0.002 {
                self.pitch += dp * k;
                self.yaw += dy * k;
                busy = true;
            }
        } else if self.grab != Grab::Turn {
            self.spin = Vec2::ZERO;
        } else {
            self.spin *= (-dt * 8.0).exp();
        }
        if let Grab::Screw { slot, tighten, angle } = self.grab {
            self.grab = Grab::Screw { slot, tighten, angle: angle + dt };
            let p = self.seat(slot);
            let dir = self.object().rot * Vec3::from(self.repair.part(slot).dir);
            let turn = front_turn(dir) * Quat::from_rotation_z(self.repair.slots[slot].tight * -14.0);
            self.take_up(Tool::Driver, Pose { pos: p.pos + dir * 0.05, rot: turn, scale: 0.95 });
            // The screw waits until the screwdriver is there.
            if angle > 0.12 {
                self.turn_screw(slot, tighten, dt * 1.2);
            }
        }
        busy |= self.move_tools(dt) | self.slip(dt);
        busy |= self.drape(dt);
        if self.jolt > 0.0 {
            self.jolt = (self.jolt - dt * 2.8).max(0.0);
            busy = true;
        }
        for i in 0..self.views.len() {
            if !self.repair.items[i].scrapped && self.repair.items[i].slot.is_none() && self.views[i].cell.is_none()
                && self.repair.part(self.repair.items[i].part).kind != Kind::Plug && self.grab != (Grab::Drag { item: i, from: None })
            {
                self.take_cell(i);
            }
            let goal = self.goal(i);
            let thrown = self.repair.items[i].scrapped;
            let dragged = matches!(self.grab, Grab::Drag { item, .. } if item == i);
            let v = &mut self.views[i];
            if v.k < 1.0 {
                v.k = (v.k + dt * if dragged { 7.0 } else if thrown { 2.0 } else { 3.4 }).min(1.0);
                busy = true;
                if thrown && !dragged && v.k >= 1.0 {
                    self.jolt = 1.0;
                    self.cues.push(Cue::Scrap);
                }
            }
            // What is thrown flies evenly, everything else settles down gently.
            let k = if thrown && !dragged { v.k * v.k * (3.0 - 2.0 * v.k) } else { smooth(v.k) };
            v.pose = v.from.mix(&goal, k);
            if !dragged && v.k < 1.0 {
                v.pose.pos += TO_EYE * (PI * k).sin() * if thrown { 1.2 } else { 0.35 };
            }
            if v.shake > 0.0 {
                v.shake = (v.shake - dt * 2.6).max(0.0);
                v.pose.pos += vec3((v.shake * 32.0).sin() * v.shake * 0.05, 0.0, 0.0);
                busy = true;
            }
        }
        for s in &mut self.sparks {
            s.life -= dt * if s.note { 0.5 } else { 1.3 };
            s.vel.y -= dt * if s.note { 0.0 } else { 5.0 };
            s.pos += s.vel * dt;
        }
        self.sparks.retain(|s| s.life > 0.0);
        self.flash.iter_mut().for_each(|f| f.1 -= dt * 0.7);
        self.flash.retain(|f| f.1 > 0.0);
        if let Some(n) = &mut self.note {
            n.1 -= dt;
            busy = true;
            if n.1 <= 0.0 {
                self.note = None;
            }
        }
        if !self.ready && self.alive.is_none() && !self.locked && self.grab == Grab::None && self.repair.done() {
            self.ready = true;
            self.cues.push(Cue::Ready);
            self.hint = Some(Action::Finish);
            self.hint_time = 0.0;
        }
        if self.guide && self.alive.is_none() && self.grab == Grab::None {
            let next = self.repair.next();
            if self.hint != Some(next) {
                self.hint = Some(next);
                self.hint_time = 0.0;
                self.grip = None;
            }
        }
        if let Some(h) = self.hint {
            let item = match h {
                Action::Install(i, _) => Some(i),
                Action::Remove(s) => self.repair.slots[s].item,
                _ => None,
            };
            if self.grip.map(|g| g.0) != item && self.hint_time > 0.3 && self.grab == Grab::None && !self.is_busy_turning() {
                self.grip = item.filter(|&i| self.views[i].k >= 1.0).map(|i| (i, self.find_grip(i)));
            }
            self.hint_time += dt;
            busy = true;
            if self.hint_time > 7.0 && !self.guide && !self.ready {
                self.hint = None;
            }
        }
        busy || !self.flash.is_empty()
    }

    /// Tools fly to the work and lie down again when they are not needed any more.
    fn move_tools(&mut self, dt: f32) -> bool {
        let mut busy = false;
        for t in &mut self.rack {
            t.stay -= dt;
            if t.stay < 0.0 && t.work.take().is_some() {
                self.cues.push(Cue::Tool);
            }
            let (goal, speed) = match t.work { Some(w) => (w, 17.0), None => (t.home, 6.5) };
            let far = t.pose.pos.distance(goal.pos);
            if far < 0.004 && t.work.is_none() {
                t.pose = t.home;
                continue;
            }
            busy = true;
            let k = 1.0 - (-dt * speed).exp();
            // A little arc on the way home, so that it does not go through anything.
            let over = if t.work.is_none() { TO_EYE * (far * 0.35).min(0.8) } else { Vec3::ZERO };
            t.pose = t.pose.mix(&Pose { pos: goal.pos + over, ..goal }, k);
        }
        busy
    }

    /// Notes rise from things that play music, and long sounds start again.
    fn sing(&mut self, dt: f32) {
        let Some(t) = self.alive.filter(|_| !self.locked && self.coat.is_none()) else { return };
        let before = t - dt;
        let voice = self.repair.level.voice;
        let long = matches!(voice, Voice::Song | Voice::MusicBox | Voice::Radio | Voice::Tick | Voice::Whirr);
        if long && t > 1.0 && (t / 3.0).floor() > (before / 3.0).floor() {
            self.cues.push(Cue::Voice(voice));
        }
        if matches!(voice, Voice::Song | Voice::MusicBox | Voice::Radio | Voice::Arcade) && (t / 0.45).floor() > (before.max(0.0) / 0.45).floor() {
            let pos = CENTER + UP * self.repair.level.size * 0.5 + vec3(self.rng.range(-0.9, 0.9), 0.4, 0.0);
            let color = [0xF2C14E, 0xE2725B, 0x3F9490, 0xFFF8EA][self.rng.below(4)];
            let vel = UP * self.rng.range(0.7, 1.1) + Vec3::X * self.rng.range(-0.25, 0.25);
            self.sparks.push(Spark { pos, vel, life: 1.0, color, note: true });
        }
    }

    /// Gives the object another look, see `paint::apply`. The new colour spreads from below.
    pub fn recolour(&mut self, level: Level) {
        for (i, p) in level.parts.iter().enumerate() {
            let new = Mesh::build(&p.shape);
            if new.solid != self.looks[i].cpu.solid {
                let old = self.looks[i].cpu.solid.iter().map(|v| v.col).collect();
                self.looks[i].cpu = new;
                self.wet.retain(|w| w.part != i);
                self.wet.push(Wet { part: i, old, k: 0.0 });
            }
        }
        self.repair.level = level;
    }

    fn dry(&mut self, gfx: &mut Gfx) {
        for w in &self.wet {
            let l = &self.looks[w.part];
            let mut v = l.cpu.solid.clone();
            let at = l.center.y - l.radius + (w.k * 1.25 - 0.1) * l.radius * 2.0;
            for (v, old) in v.iter_mut().zip(&w.old) {
                let k = ((at - v.pos[1] + 0.06 * (v.pos[0] * 7.0).sin()) / (l.radius * 0.16)).clamp(0.0, 1.0);
                for (new, old) in v.col.iter_mut().zip(old).take(3) {
                    *new = (*old as f32 + (*new as f32 - *old as f32) * k) as u8;
                }
            }
            if let Some(m) = l.gpu.iter().find(|m| m.1 == Pass::Solid) {
                gfx.update(m.0, &v);
            }
        }
        self.wet.retain(|w| w.k < 1.0);
    }

    /// Whether the hands are free and nothing is in the air.
    pub fn calm(&self) -> bool {
        self.grab == Grab::None && self.views.iter().all(|v| v.k >= 1.0)
    }

    /// Where a part belongs, in pixels.
    pub fn spot_of(&self, slot: SlotId) -> Vec2 {
        self.cam.project(self.seat_empty(slot).pos)
    }

    pub fn ready(&self) -> bool {
        self.ready
    }

    pub fn light(theme: &Theme) -> Light {
        Light { sun: theme.sun.normalize(), sun_color: rgb(theme.sun_color) * theme.sun_power, above: rgb(theme.above) * 0.68, below: rgb(theme.below) * 0.62,
            shade: (rgb(theme.shade) / rgb(theme.lit())).lerp(Vec3::ONE, 0.12) }
    }

    fn item_draws(&self, i: ItemId, out: &mut Vec<Draw>) {
        let item = &self.repair.items[i];
        let part = &self.repair.level.parts[item.part];
        let beam = self.repair.level.alive.iter().any(|a| a.0 == part.id && matches!(a.1, Alive::Show));
        let shine = self.alive.map_or(0.0, |t| smooth(t * 2.0));
        let v = &self.views[i];
        if beam && shine == 0.0 || item.scrapped && self.idle_turn {
            return;
        }
        let model = v.pose.matrix();
        let pulse = 0.5 + 0.5 * (self.hint_time * 5.0).sin();
        let hinted = match self.hint {
            Some(Action::Rub(h) | Action::Install(h, _)) => h == i,
            Some(Action::Remove(s) | Action::Tighten(s)) => item.slot == Some(s),
            Some(Action::Finish) => true,
            None => false,
        };
        let mut glow = if hinted && !self.hint_is_behind() { pulse * if self.hint == Some(Action::Finish) { 0.25 } else { 0.75 } } else { 0.0 };
        if let Some(f) = self.flash.iter().find(|f| item.slot == Some(f.0)) {
            glow = glow.max(f.1 * (f.1 * 14.0).sin().abs());
        }
        for &(mesh, pass) in &self.looks[item.part].gpu {
            let coat = self.coat.as_ref().filter(|_| pass == Pass::Solid).and_then(|c| c.mesh(item.part));
            let mut d = Draw::new(coat.unwrap_or(mesh), model, pass);
            d.worn = if item.worn { 0.85 } else { 0.0 };
            d.glow = if pass == Pass::Lit { shine } else { glow };
            if beam {
                d.glow = 0.9;
                d.tint.w = shine * 0.75;
            }
            out.push(d);
        }
        let Some(t) = &self.tools else { return };
        out.extend(t.hands.iter().filter(|h| h.item == i).map(|h| Draw::new(h.mesh, model, Pass::Solid)));
        for (k, (s, done)) in v.spots.iter().zip(&item.spots).enumerate() {
            let turn = Quat::from_rotation_arc(Vec3::Z, s.normal);
            if t.hands.iter().any(|h| h.item == i) {
                break;
            } else if item.flaw == Some(Fault::Cracked) {
                if self.hidden.contains(&item.part) {
                    break;
                }
                let under = 1.0 - self.coat.as_ref().and_then(|c| c.covers(item.part, (s.a + s.b) * 0.5)).unwrap_or(0.0);
                if under < 0.02 {
                    continue;
                }
                let ab = s.b - s.a;
                // Thin at both ends.
                let wide = 0.45 + 0.75 * ((k as f32 + 0.5) / v.spots.len() as f32 * PI).sin();
                let x = ab.normalize_or(Vec3::X);
                let y = s.normal.cross(x).normalize_or(Vec3::Y);
                let bar = |len: f32, w: f32, lift: f32| {
                    model * Mat4::from_cols((x * len).extend(0.0), (y * w).extend(0.0), x.cross(y).extend(0.0), (s.a + s.normal * lift).extend(1.0))
                };
                let mut d = Draw::new(t.seam, bar(ab.length() * 1.06, 0.05 * wide, 0.012), Pass::Glass);
                d.tint = vec3(0.16, 0.11, 0.13).extend((1.0 - done * 0.9) * under);
                out.push(d);
                if *done > 0.0 {
                    let mut d = Draw::new(t.seam, bar(ab.length() * 1.08 * done, 0.07 * wide, 0.016), Pass::Glass);
                    d.tint = vec3(1.0, 0.80, 0.34).extend(under);
                    d.glow = 0.25;
                    out.push(d);
                }
            } else if item.flaw == Some(Fault::Slack) {
                if *done < 1.0 {
                    let covered = item.slot.is_some_and(|s| !self.repair.holders(s).is_empty());
                    let size = if covered { 0.55 } else { 1.0 } * (1.0 - done);
                    let m = model * Mat4::from_scale_rotation_translation(Vec3::splat(size.max(0.01)), turn * Quat::from_rotation_z(-done * 9.0), s.a + s.normal * 0.02);
                    out.extend(t.tape.iter().map(|&(id, pass)| Draw::new(id, m, pass)));
                }
            } else if matches!(item.flaw, Some(Fault::Joint | Fault::Dry)) {
                let joint = item.flaw == Some(Fault::Joint);
                if *done < 1.0 {
                    let m = model * Mat4::from_scale_rotation_translation(Vec3::splat(s.size * 1.5), turn * Quat::from_rotation_z(s.a.y * 7.0), s.a + s.normal * 0.015);
                    let mut d = Draw::new(t.dirt, m, Pass::Glass);
                    d.tint = if joint { Vec4::new(0.4, 0.4, 0.5, 1.0 - done * 0.7) } else { Vec4::new(1.7, 0.95, 0.5, 1.0 - done * 0.9) };
                    out.push(d);
                }
                // A silver drop of solder or a golden one of oil.
                let size = s.size * if joint { 0.35 + 0.4 * done } else { 0.6 * done };
                if joint || *done > 0.0 {
                    let m = model * Mat4::from_scale_rotation_translation(Vec3::splat(size), turn, s.a + s.normal * 0.01);
                    for &(id, _) in &t.drop {
                        let mut d = Draw::new(id, m, if joint { Pass::Solid } else { Pass::Glass });
                        d.tint = if !joint { Vec4::new(1.0, 0.72, 0.25, 0.75) } else if *done < 1.0 { Vec4::new(0.55, 0.42, 0.38, 1.0) } else { Vec4::new(0.88, 0.92, 0.96, 1.0) };
                        d.glow = if joint && *done > 0.0 && *done < 1.0 { 0.9 } else { 0.0 };
                        out.push(d);
                    }
                }
            } else if *done < 1.0 {
                for (k, size) in [(0.0, 1.0), (2.1, 0.7)] {
                    let off = turn * (Vec2::from_angle(k * 1.9 + s.a.x * 9.0) * s.size * 0.4 * f32::from(k > 0.0)).extend(0.014 + k * 0.001);
                    let m = model * Mat4::from_scale_rotation_translation(Vec3::splat(s.size * size * (1.0 - done * 0.35)), turn * Quat::from_rotation_z(k + s.a.y * 7.0), s.a + off);
                    let mut d = Draw::new(t.dirt, m, Pass::Glass);
                    d.tint = Vec4::new(1.0, 1.0, 1.0, 0.9 * (1.0 - done * done));
                    out.push(d);
                }
            }
        }
    }

    pub fn draw(&mut self, gfx: &mut Gfx, theme: &Theme) {
        self.trash.drain(..).for_each(|m| gfx.remove(m));
        if let Some(c) = &mut self.coat {
            c.refresh(gfx);
        }
        if !self.wet.is_empty() {
            self.dry(gfx);
        }
        if let Some(t) = &self.tools {
            if std::mem::take(&mut self.cloth.moved) {
                gfx.update(t.napkin, &self.cloth.mesh());
            }
        }
        if let Some(t) = &mut self.tools {
            for h in &mut t.hands {
                let (i, item) = (h.item, &self.repair.items[h.item]);
                let awake = if item.flaw == Some(Fault::Detuned) { self.repair.tunable() } else { item.slot.is_none_or(|s| !self.repair.covered(s)) };
                if let Some(v) = item.flaw.and_then(|f| h.refresh(f, &self.looks[item.part], &self.views[i].spots, &item.spots, awake)) {
                    gfx.update(h.mesh, &v);
                }
            }
        }
        let mut draws = Vec::with_capacity(64);
        for i in 0..self.views.len() {
            self.item_draws(i, &mut draws);
        }
        if let Some(c) = &self.coat {
            c.draws(&mut draws);
        }
        let ready = matches!(self.grab, Grab::Drag { .. });
        if let Grab::Drag { item, .. } = self.grab {
            // A ghost shows where the part goes.
            if let Some(s) = self.best_slot(item).filter(|&s| ready && self.repair.check_install(item, s).is_ok() && self.facing(s)) {
                let m = self.seat_empty(s).matrix();
                for &(mesh, _) in &self.looks[self.repair.items[item].part].gpu {
                    let mut d = Draw::new(mesh, m, Pass::Glass);
                    d.tint = vec3(1.0, 0.95, 0.75).extend(0.3 + 0.12 * (self.time * 6.0).sin());
                    d.glow = 0.5;
                    out_push(&mut draws, d);
                }
            }
        }
        let table = self.tools.as_ref().map(|t| t.table);
        if let Some(t) = &self.tools {
            if !self.idle_turn {
                let away = self.away();
                let mut lay = |mesh: &[(MeshId, Pass)], p: &Pose| draws.extend(mesh.iter().map(|&(id, pass)| Draw::new(id, Mat4::from_translation(away) * p.matrix(), pass)));
                lay(&t.dish, &self.dish);
                if let Some(m) = &self.mug {
                    lay(&t.mug, m);
                }
                if let Some(c) = &self.carton {
                    // Whatever falls in shakes it.
                    let rot = c.rot * Quat::from_rotation_z((self.jolt * 22.0).sin() * self.jolt * 0.05);
                    lay(&t.carton, &Pose { rot, scale: c.scale * (1.0 + 0.04 * (self.jolt * PI).sin()), ..*c });
                }
                for (mesh, tool) in t.rack.iter().zip(&self.rack) {
                    if tool.kind == Tool::Napkin { lay(&[(t.napkin, Pass::Solid)], &tool.pose) } else { lay(mesh, &tool.pose) }
                }
            }
            for (mesh, p) in t.decor.iter().zip(&self.decor) {
                let Some(p) = p else { continue };
                draws.extend(mesh.iter().map(|&(id, pass)| {
                    let mut d = Draw::new(id, p.matrix(), pass);
                    // Candles burn.
                    d.glow = if pass == Pass::Lit { 0.9 + 0.1 * (self.time * 9.0).sin() } else { 0.0 };
                    d
                }));
            }
            self.cat.draws(&mut draws);
            let cables = self.repair.level.parts.iter().enumerate().filter_map(|(i, p)| Some((i, p.cable?)));
            for ((i, c), mesh) in cables.zip(&t.cable) {
                if !self.visible(i) {
                    continue;
                }
                let (o, v) = (self.object(), self.views[i].pose);
                let end = v.pos - v.rot * vec3(0.0, 0.0, -0.12);
                let start = o.pos + o.rot * Vec3::from(c.from) * o.scale;
                let out = o.rot * Vec3::from(self.repair.level.parts[i].dir);
                gfx.update(*mesh, &cable(start, end, out * 0.12, c.color));
                draws.push(Draw::new(*mesh, Mat4::IDENTITY, Pass::Solid));
            }
        }
        let radius = (self.dist * 0.42).max(4.0);
        gfx.scene((self.cam.w as i32, self.cam.h as i32), self.cam.vp, self.cam.eye, &Self::light(theme), table, &draws, vec3(0.0, 0.6, 0.6), radius);
    }

    /// Makes the cat do something at once, for screenshots.
    pub fn wake_cat(&mut self, act: &str) {
        self.cat.wake(act);
    }

    /// Whether something lives on the table even when the player rests.
    pub fn lively(&self) -> bool {
        self.cat.here()
    }

    /// Whether the cat is in the middle of something.
    pub fn stirs(&self) -> bool {
        self.cat.stirs()
    }

    pub fn draw_sparks(&self, c: &mut Canvas) {
        let s = c.s;
        self.cat.draw_hearts(c, |p| self.cam.project(p) / s);
        for s in &self.sparks {
            let p = self.cam.project(s.pos) / c.s;
            if s.note {
                let a = (s.life * 2.0).min(1.0) * ((1.0 - s.life) * 8.0).min(1.0);
                c.oval(p, vec2(6.5, 5.0), -0.3, s.color, a);
                c.line(p + vec2(5.0, -1.0), p + vec2(5.0, -21.0), 2.6, s.color, a);
                c.line(p + vec2(5.0, -21.0), p + vec2(12.0, -15.0), 3.4, s.color, a);
                continue;
            }
            c.circle(p, 1.0 + 3.4 * s.life, s.color, s.life.min(1.0));
        }
    }

    /// Draws things standing on the table, for the icon.
    pub fn scene(&self, still: &Still, gfx: &mut Gfx, theme: &Theme, size: (i32, i32)) {
        let Some(t) = &self.tools else { return };
        let look = vec3(0.0, still.look.0, still.look.1);
        let dist = still.size / (FOV.to_radians() * 0.5).tan();
        let eye = look + TO_EYE * dist;
        let vp = Mat4::perspective_rh_gl(FOV.to_radians(), size.0 as f32 / size.1 as f32, 1.0, 60.0) * Mat4::look_at_rh(eye, look, UP);
        let mut draws = vec![];
        for (parts, at) in &still.things {
            let meshes: Vec<_> = parts.iter().map(|p| (Mesh::build(&p.shape), *at * Mat4::from_translation(p.at.into()))).collect();
            // Whatever the turn, the lowest point touches the table.
            let low = meshes.iter().flat_map(|(m, at)| m.solid.iter().chain(&m.glass).map(|v| at.transform_point3(v.pos.into()).y)).fold(f32::MAX, f32::min);
            for (mesh, at) in &meshes {
                for (id, pass) in upload(gfx, mesh) {
                    draws.push(Draw::new(id, Mat4::from_translation(Vec3::Y * -low) * *at, pass));
                }
            }
        }
        gfx.scene(size, vp, eye, &Self::light(theme), Some(t.table), &draws, look, still.size * 1.6);
        draws.iter().for_each(|d| gfx.remove(d.mesh));
    }

    pub fn table(&self) -> Option<MeshId> {
        self.tools.as_ref().map(|t| t.table)
    }

    /// Draws of the finished object alone, for its picture on the shelf.
    pub fn portrait(level: Level, gfx: &mut Gfx, theme: &Theme, id: usize) {
        let (pitch, yaw, size) = (level.view.0.to_radians(), level.view.1.to_radians(), level.size);
        let rot = Mat4::from_rotation_x(pitch) * Mat4::from_rotation_y(yaw);
        let half = (FOV.to_radians() * 0.5).tan();
        let eye = TO_EYE * (size * 1.12 / half);
        let vp = Mat4::perspective_rh_gl(FOV.to_radians(), 1.0, 1.0, 40.0) * Mat4::look_at_rh(eye, Vec3::ZERO, UP);
        let mut draws = vec![];
        let hidden: Vec<_> = level.alive.iter().filter(|a| matches!(a.1, Alive::Show)).map(|a| a.0).collect();
        for p in level.parts.iter().filter(|p| !hidden.contains(&p.id.as_str())) {
            let turn = if p.kind == Kind::Part { Quat::IDENTITY } else { front_turn(p.dir.into()) };
            let m = rot * Mat4::from_rotation_translation(turn, p.at.into());
            for (mesh, pass) in upload(gfx, &Mesh::build(&p.shape)) {
                draws.push(Draw::new(mesh, m, pass));
            }
        }
        gfx.take_picture(id, vp, eye, &Self::light(theme), &draws);
        draws.iter().for_each(|d| gfx.remove(d.mesh));
    }
}

fn out_push(v: &mut Vec<Draw>, d: Draw) {
    v.push(d);
}

pub fn upload(gfx: &mut Gfx, m: &Mesh) -> Vec<(MeshId, Pass)> {
    [(&m.solid, Pass::Solid), (&m.lit, Pass::Lit), (&m.glass, Pass::Glass)]
        .into_iter()
        .filter(|(v, _)| !v.is_empty())
        .map(|(v, p)| (gfx.add(v), p))
        .collect()
}

/// Points of the napkin along one side, and half of its size.
const NODES: usize = 17;
const CLOTH: f32 = 0.43;

/// The napkin: a height for every point, above the surface it is moved on.
struct Cloth {
    high: Vec<f32>,
    moved: bool,
}

impl Default for Cloth {
    fn default() -> Self {
        Cloth { high: vec![0.0; NODES * NODES], moved: false }
    }
}

impl Cloth {
    fn follow(&mut self, goal: &[f32], dt: f32) -> bool {
        let k = 1.0 - (-dt * 16.0).exp();
        let mut busy = false;
        for (h, g) in self.high.iter_mut().zip(goal) {
            if (*h - g).abs() > 0.002 {
                // Up at once, or it would be pierced, and down softly.
                *h = if g > h { *g } else { *h + (g - *h) * k };
                busy = true;
            }
        }
        self.moved |= busy;
        busy
    }

    fn mesh(&self) -> Vec<Vertex> {
        let last = NODES as i32 - 1;
        let at = |x: i32, y: i32| {
            let (cx, cy) = (x.clamp(0, last), y.clamp(0, last));
            let p = vec2(cx as f32, cy as f32) / last as f32 * 2.0 - 1.0;
            // Soft corners and a few folds.
            let q = p * CLOTH * (1.0 - 0.05 * (p.x * p.y).powi(2));
            let fold = 0.012 * (q.x * 13.0 + q.y * 5.0).sin();
            vec3(q.x, q.y, self.high[(cy * last + cy + cx) as usize] + 0.05 + fold)
        };
        let normal = |x: i32, y: i32| (at(x + 1, y) - at(x - 1, y)).cross(at(x, y + 1) - at(x, y - 1)).normalize_or(Vec3::Z);
        let mut out = Vec::with_capacity(((last * last + last * 4) * 6) as usize);
        let mut quad = |p: [(Vec3, Vec3); 4], c: u32| {
            let [_, r, g, b] = c.to_be_bytes();
            for (v, n) in [0, 1, 2, 0, 2, 3].map(|i| p[i]) {
                let n = n * 127.0;
                out.push(Vertex { pos: v.into(), nrm: [n.x as i8, n.y as i8, n.z as i8, 0], col: [r, g, b, 255], uv: [v.x * 0.42, v.y * 0.42] });
            }
        };
        for y in 0..last {
            for x in 0..last {
                let edge = x.min(y).min(last - 1 - x).min(last - 1 - y);
                let color = if edge == 0 { kit::WHITE } else if y == 3 || y == last - 4 { kit::CORAL } else { kit::CREAM };
                quad([(x, y), (x + 1, y), (x + 1, y + 1), (x, y + 1)].map(|(x, y)| (at(x, y), normal(x, y))), color);
            }
        }
        for i in 0..last {
            for (a, b, n) in [((i, 0), (i + 1, 0), Vec3::NEG_Y), ((last, i), (last, i + 1), Vec3::X), ((last - i, last), (last - i - 1, last), Vec3::Y), ((0, last - i), (0, last - i - 1), Vec3::NEG_X)] {
                let (a, b, down) = (at(a.0, a.1), at(b.0, b.1), Vec3::Z * 0.05);
                quad([(a - down, n), (b - down, n), (b, n), (a, n)], kit::SAND);
            }
        }
        out
    }
}

/// Raises every point of the napkin to the highest place of a mesh under it.
fn rasterise(mesh: &Mesh, m: &Mat4, high: &mut [f32]) {
    let step = 2.0 * CLOTH / (NODES - 1) as f32;
    for t in mesh.solid.chunks(3).chain(mesh.lit.chunks(3)).chain(mesh.glass.chunks(3)) {
        let [a, b, c] = [0, 1, 2].map(|i| m.transform_point3(t[i].pos.into()));
        let (lo, hi) = (a.min(b).min(c), a.max(b).max(c));
        // Whatever towers above it is beside the napkin, not under it.
        if hi.z < -0.1 || lo.z > 1.6 {
            continue;
        }
        let cell = |v: f32| (v + CLOTH) / step;
        let (x0, x1) = (cell(lo.x).ceil().max(0.0) as usize, cell(hi.x).floor().min(NODES as f32 - 1.0));
        let (y0, y1) = (cell(lo.y).ceil().max(0.0) as usize, cell(hi.y).floor().min(NODES as f32 - 1.0));
        let area = (b - a).truncate().perp_dot((c - a).truncate());
        if x1 < 0.0 || y1 < 0.0 || area.abs() < 1e-9 {
            continue;
        }
        for y in y0..=y1 as usize {
            for x in x0..=x1 as usize {
                let p = vec2(x as f32, y as f32) * step - CLOTH - a.truncate();
                let (u, v) = (p.perp_dot((c - a).truncate()) / area, (b - a).truncate().perp_dot(p) / area);
                if u >= 0.0 && v >= 0.0 && u + v <= 1.0 {
                    let z = a.z + (b.z - a.z) * u + (c.z - a.z) * v;
                    let h = &mut high[y * NODES + x];
                    if z > *h && z < 1.6 {
                        *h = z;
                    }
                }
            }
        }
    }
}

/// Makes the heights as smooth as cloth, never lower than they were.
fn relax(high: &mut [f32]) {
    let n = NODES as i32;
    let around = |h: &[f32], i: usize, f: &mut dyn FnMut(f32)| {
        let (x, y) = (i as i32 % n, i as i32 / n);
        for (dx, dy) in (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (dx, dy))) {
            f(h[((y + dy).clamp(0, n - 1) * n + (x + dx).clamp(0, n - 1)) as usize]);
        }
    };
    // Room for what lies between the points, such as the head of a screw.
    let old = high.to_vec();
    for (i, h) in high.iter_mut().enumerate() {
        around(&old, i, &mut |v| *h = h.max(v));
    }
    // Hangs down from high places with a slope instead of a step.
    let drop = 2.0 * CLOTH / (n - 1) as f32 * 1.3;
    for i in (0..high.len()).chain((0..high.len()).rev()) {
        let mut best = high[i];
        around(high, i, &mut |v| best = best.max(v - drop));
        high[i] = best;
    }
    let old = high.to_vec();
    for (i, h) in high.iter_mut().enumerate() {
        let mut sum = 0.0;
        around(&old, i, &mut |v| sum += v);
        *h = (sum / 9.0).max(*h - drop * 0.5);
    }
}


/// Sends a ray onto the front of a part.
pub(crate) fn surface(l: &Looks, dir: Vec3, x: f32, y: f32) -> Option<(Vec3, Vec3)> {
    let side = if dir.y.abs() > 0.8 { Vec3::X } else { Vec3::Y.cross(dir).normalize_or(Vec3::X) };
    let up = dir.cross(side);
    let from = l.center + (side * x + up * y) * l.radius + dir * l.radius * 2.0;
    let (_, p, n) = l.cpu.hit(from, -dir)?;
    (n.dot(dir) > 0.55).then_some((p, n))
}

fn dirt(l: &Looks, dir: Vec3, fault: Fault, rng: &mut Rng) -> Vec<Spot> {
    let count = fault.spots();
    let size = |r: f32| if fault == Fault::Dirty { l.radius * r } else { (l.radius * 0.16).clamp(0.05, 0.1) };
    let mut out: Vec<Spot> = vec![];
    let mut gap = 0.42;
    for tries in 0..400 {
        if out.len() == count {
            break;
        }
        if tries % 40 == 39 {
            gap *= 0.7;
        }
        if let Some((p, normal)) = surface(l, dir, rng.range(-0.9, 0.9), rng.range(-0.9, 0.9)) {
            if out.iter().all(|s| s.a.distance(p) > gap * l.radius) {
                out.push(Spot { a: p, b: p, normal, size: size(rng.range(0.2, 0.28)) });
            }
        }
    }
    while out.len() < count {
        out.push(Spot { a: l.center + dir * l.radius, b: l.center + dir * l.radius, normal: dir, size: size(0.3) });
    }
    out
}

pub(crate) fn crack(l: &Looks, dir: Vec3, rng: &mut Rng) -> Vec<Spot> {
    const SPOTS: usize = 6;
    // Tries lines at different heights and angles until one stays on the surface.
    let mut best: Vec<(Vec3, Vec3)> = vec![];
    for _ in 0..60 {
        let (a, mid, half) = (rng.range(-0.7, 0.7), vec2(rng.range(-0.3, 0.3), rng.range(-0.4, 0.4)), rng.range(0.3, 0.6));
        let along = Vec2::from_angle(a);
        let line: Vec<_> = (0..=SPOTS)
            .filter_map(|i| {
                let k = i as f32 / SPOTS as f32 * 2.0 - 1.0;
                // Uneven, or it looks like a staircase.
                let zig = if i % 2 == 0 { half } else { -half } * rng.range(0.02, 0.11);
                let p = mid + along * k * half + along.perp() * zig;
                surface(l, dir, p.x, p.y)
            })
            .collect();
        let steady = line.windows(2).all(|w| (w[0].0 - w[1].0).dot(dir).abs() < l.radius * 0.1);
        // Long enough to follow with a finger, even on a small lens.
        let long = |l: &[(Vec3, Vec3)]| l.first().zip(l.last()).map_or(0.0, |(a, b)| a.0.distance(b.0)) * l.len().min(SPOTS) as f32;
        if long(&line) > long(&best) && (steady || best.is_empty()) {
            best = line;
        }
    }
    if best.len() < 2 {
        let p = l.center + dir * l.radius;
        best = vec![(p, dir), (p + dir.any_orthonormal_vector() * 0.2, dir)];
    }
    (0..SPOTS)
        .map(|i| {
            // Missing pieces are filled by splitting the existing ones.
            let at = |k: f32| {
                let x = k * (best.len() - 1) as f32;
                let j = (x as usize).min(best.len() - 2);
                best[j].0.lerp(best[j + 1].0, x - j as f32)
            };
            let k = i as f32 / SPOTS as f32;
            Spot { a: at(k), b: at(k + 1.0 / SPOTS as f32), normal: best[((k * (best.len() - 1) as f32) as usize).min(best.len() - 1)].1, size: 0.1 }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn camera(faults: &[(&str, Fault)]) -> Bench {
        let mut b = Bench::new(crate::levels::ALL[crate::levels::index("camera").unwrap()](), faults);
        b.resize(1080.0, 2340.0, 2.75);
        (0..60).for_each(|_| { b.update(1.0 / 60.0); });
        b
    }

    /// Wipes the lens inside its ring, all the way to the rim and over it.
    #[test]
    fn nothing_pokes_through_the_napkin() {
        let mut b = camera(&[("glass", Fault::Dirty)]);
        let glass = b.repair.items.iter().position(|i| i.flaw.is_some()).unwrap();
        let (mut worst, mut seen) = (0.0f32, 0);
        for step in 0..120 {
            let p = b.views[glass].pose;
            let a = step as f32 * 0.21;
            let at = p.pos + p.rot * (b.looks[glass].center + vec3(a.cos(), a.sin(), 0.0) * 0.42) * p.scale;
            let px = b.cam.project(at);
            b.rub(glass, px, 0.0);
            b.update(1.0 / 60.0);
            if step < 30 {
                continue;
            }
            let cloth = b.rack.iter().find(|t| t.kind == Tool::Napkin).unwrap().pose;
            let inv = cloth.matrix().inverse();
            for t in b.cloth.mesh().chunks(3) {
                let mid = (Vec3::from(t[0].pos) + Vec3::from(t[1].pos) + Vec3::from(t[2].pos)) / 3.0;
                if t[0].col[0..3] == [0xDC, 0xBF, 0x8F] {
                    continue;
                }
                for i in (0..b.views.len()).filter(|&i| b.visible(i)) {
                    let m = b.views[i].pose.matrix().inverse() * cloth.matrix();
                    let (from, dir) = (m.transform_point3(vec3(mid.x, mid.y, 1.5)), m.transform_vector3(Vec3::NEG_Z).normalize());
                    if let Some(h) = b.looks[b.repair.items[i].part].cpu.hit(from, dir) {
                        let z = inv.transform_point3(b.views[i].pose.matrix().transform_point3(h.1)).z;
                        worst = worst.max(z - mid.z);
                        seen += 1;
                    }
                }
            }
        }
        assert!(seen > 1000, "the napkin was never over the camera");
        assert!(worst < 0.01, "{worst} sticks out");
    }

    #[test]
    fn broken_parts_end_up_in_the_box() {
        for (w, h) in [(1080.0, 2340.0), (480.0, 800.0), (2340.0, 1080.0), (1600.0, 1200.0)] {
            let mut b = camera(&[("ring", Fault::Worn), ("dial", Fault::Worn)]);
            b.resize(w, h, 2.0);
            for _ in 0..200 {
                let a = b.repair.next();
                b.repair.apply(a);
            }
            (0..90).for_each(|_| { b.update(1.0 / 60.0); });
            b.alive = None;
            let c = b.carton.expect("a box");
            let old: Vec<_> = (0..b.views.len()).filter(|&i| b.repair.items[i].scrapped).collect();
            assert_eq!(old.len(), 2);
            for i in old {
                let (p, l) = (b.views[i].pose, &b.looks[b.repair.items[i].part]);
                let d = c.rot.inverse() * (p.pos + p.rot * l.center * p.scale - c.pos) / c.scale;
                assert!(d.x.abs() < 0.45 && d.z.abs() < 0.35 && (0.05..0.7).contains(&d.y), "{w}x{h}: {d}");
            }
            for corner in [vec3(-0.65, 0.4, 0.5), vec3(0.7, 0.4, 0.5), vec3(0.7, 0.4, -0.4)] {
                let p = b.cam.project(c.pos + c.rot * corner * c.scale);
                assert!((-2.0..w + 2.0).contains(&p.x) && (0.0..h).contains(&p.y), "{w}x{h}: the box leaves the screen at {p}");
            }
        }
    }

    #[test]
    fn there_is_no_box_without_broken_parts() {
        assert!(camera(&[("glass", Fault::Dirty)]).carton.is_none());
    }

    /// The cat has its own corner, and whatever belongs to the repair wins over it.
    #[test]
    fn the_cat_is_never_in_the_way() {
        let mut seen = 0;
        for l in crate::levels::ALL {
            for (w, h, density) in [(1080.0, 2340.0, 2.75), (480.0, 800.0, 1.41), (2340.0, 1080.0, 2.75), (1600.0, 1200.0, 2.14)] {
                let level = l();
                let faults = level.faults.clone();
                let mut b = Bench::new(level, &faults);
                b.resize(w, h, density);
                let name = format!("{} on {w}x{h}", b.repair.level.id);
                (0..60).for_each(|_| { b.update(1.0 / 60.0); });
                seen += usize::from(b.cat.here());
                let on = |b: &Bench, p: Vec3| b.cat.hit(b.cam.eye, b.cam.ray(b.cam.project(p)));
                // Not over anything on the table.
                for (i, (at, k)) in b.homes.iter().enumerate().filter(|(i, _)| b.repair.part(*i).kind == Kind::Part && !b.repair.part(*i).fixed) {
                    assert!(!on(&b, *at + b.looks[i].rest * b.looks[i].center * *k), "{name}: over the place of {}", b.repair.part(i).id);
                }
                for p in b.rack.iter().map(|t| t.home.pos + t.home.rot * Vec3::Z * rack::tool(t.kind).1 * t.home.scale).chain([b.dish.pos]).chain(b.carton.map(|c| c.pos)) {
                    assert!(!on(&b, p), "{name}: over a tool");
                }
                // Every place that can be picked works as if there was no cat, wherever the object is turned.
                for (yaw, pitch) in [(0.4, -0.6), (1.5, 0.2)] {
                    b.set_view(yaw, pitch);
                    b.update(1.0 / 60.0);
                    for x in 0..12 {
                        for y in 0..12 {
                            let px = vec2((x as f32 + 0.5) * w / 12.0, (y as f32 + 0.5) * h / 12.0);
                            if b.pick(px).is_some() || b.pick_spot(px).is_some() {
                                b.down(px);
                                assert!(b.grab != Grab::Stroke, "{name}: strokes the cat instead");
                                b.grab = Grab::None;
                            }
                        }
                    }
                }
            }
        }
        assert!(seen >= crate::levels::count() * 3, "the cat has room only {seen} times");
    }
}
