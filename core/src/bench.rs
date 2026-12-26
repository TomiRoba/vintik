//! The workbench: shows a repair in three dimensions and lets fingers work on it.

use crate::canvas::Canvas;
use crate::gfx::{Draw, Gfx, Light, MeshId, Pass};
use crate::kit;
use crate::mesh::{cable, Mesh, Vertex};
use crate::model::{Alive, Fault, Finish, Kind, Level, Voice};
use crate::repair::{Action, ItemId, Refusal, Repair, Rng, SlotId, SPOTS};
use crate::theme::{rgb, Theme};
use glam::{vec2, vec3, Mat4, Quat, Vec2, Vec3, Vec4};
use std::f32::consts::{PI, TAU};

/// Things the player hears or feels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    Tap, Pick, Snap, Drop, Scrap, Refuse, Rub, Glue, Spot(u32), Healed,
    /// Clicks of a screw, 0 to 1 tells how tight it is.
    Ratchet(f32),
    ScrewOut, ScrewIn, Ready, Voice(Voice), Win,
}

/// Messages shown on top of the bench.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Note { Held(&'static str), Inside(&'static str), Broken, NoPlace }

const FOV: f32 = 28.0;
const CENTER: Vec3 = vec3(0.0, 2.0, 0.0);
const TO_EYE: Vec3 = vec3(0.0, 0.8, 0.6);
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

struct Spot {
    a: Vec3,
    /// End of this piece of a crack; the same as `a` for dirt.
    b: Vec3,
    normal: Vec3,
    size: f32,
}

struct View {
    pose: Pose,
    from: Pose,
    /// Progress of the current move, 1 when it rests.
    k: f32,
    shake: f32,
    cell: Option<usize>,
    spots: Vec<Spot>,
    /// Sinks into the scrap box when positive.
    fade: f32,
}

struct Looks {
    cpu: Mesh,
    gpu: Vec<(MeshId, Pass)>,
    center: Vec3,
    radius: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Grab {
    None,
    /// Not decided yet: a tap, a pull or turning the object.
    Maybe { item: Option<ItemId>, start: Vec2 },
    Turn,
    Drag { item: ItemId, from: Option<SlotId> },
    Screw { slot: SlotId, tighten: bool, angle: f32 },
    Rub { item: ItemId },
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
}

struct Tools {
    driver: Vec<(MeshId, Pass)>,
    cloth: Vec<(MeshId, Pass)>,
    glue: Vec<(MeshId, Pass)>,
    dirt: MeshId,
    seam: MeshId,
    table: MeshId,
    mat: MeshId,
    cable: Vec<MeshId>,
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
    pub locked: bool,
    cam: Camera,
    dist: f32,
    cells: Vec<(Vec3, f32)>,
    sparks: Vec<Spark>,
    rng: Rng,
    time: f32,
    /// Seconds since the object works.
    pub alive: Option<f32>,
    ready: bool,
    tool: Option<(Vec3, Vec3, Fault)>,
    tool_seen: f32,
    pub cues: Vec<Cue>,
    pub note: Option<(Note, f32)>,
    pub hint: Option<Action>,
    pub hint_time: f32,
    pub guide: bool,
    flash: Vec<(SlotId, f32)>,
    entrance: f32,
    mat: (u32, u32),
    density: f32,
    ticks: i32,
    rubbed: f32,
    /// Where the hint grabs its item, in item coordinates.
    grip: Option<(ItemId, Vec3)>,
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
        let view = level.view;
        let repair = Repair::new(level, faults);
        let looks: Vec<Looks> = repair
            .level
            .parts
            .iter()
            .map(|p| {
                let cpu = Mesh::build(&p.shape);
                let (center, radius) = cpu.bounds();
                Looks { cpu, gpu: vec![], center, radius }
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
                    Some(_) => dirt(&looks[i.part], dir, &mut rng),
                    None => vec![],
                };
                View { pose: rest, from: rest, k: 1.0, shake: 0.0, cell: None, spots, fade: 0.0 }
            })
            .collect();
        let (pitch, yaw) = (view.0.to_radians(), view.1.to_radians());
        Bench {
            repair, looks, views, tools: None, grab: Grab::None, pointer: Vec2::ZERO, second: None, yaw, pitch, aim: (pitch, yaw), spin: Vec2::ZERO, zoom: 1.0,
            idle_turn: false, locked: false,
            cam: Camera { vp: Mat4::IDENTITY, inv: Mat4::IDENTITY, eye: Vec3::Y, w: 1.0, h: 1.0 },
            dist: 10.0, cells: vec![], sparks: vec![], rng, time: 0.0, alive: None, ready: false, tool: None, tool_seen: 0.0,
            cues: vec![], note: None, hint: None, hint_time: 0.0, guide: false, flash: vec![], entrance: 0.0, mat: (0, 0), density: 1.0, ticks: 0, rubbed: 0.0, grip: None,
        }
    }

    /// Creates all buffers, also after the graphics context was lost.
    pub fn attach(&mut self, gfx: &mut Gfx, theme: &Theme) {
        for l in &mut self.looks {
            l.gpu = upload(gfx, &l.cpu);
        }
        use kit::*;
        let m = |gfx: &mut Gfx, s: Vec<crate::model::Shape>| upload(gfx, &Mesh::build(&s));
        let n = 14.0;
        let v = |x: f32, z: f32| Vertex { pos: [x, 0.0, z], nrm: [0, 127, 0, 0], col: [255; 4], uv: [x / n * 0.5 + 0.5, z / n * 0.5 + 0.5] };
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
            driver: m(gfx, vec![
                rod(0.045, 1.0, STEEL, [0.0, 0.0, 0.5], Z), rod(0.15, 0.7, CORAL, [0.0, 0.0, 1.3], Z), rod(0.17, 0.1, CREAM, [0.0, 0.0, 0.98], Z),
                rod(0.11, 0.1, MUSTARD, [0.0, 0.0, 1.68], Z),
            ]),
            cloth: m(gfx, vec![
                blob(0.3, [1.2, 1.0, 0.35], WHITE, [0.0, 0.0, 0.1]), blob(0.2, [1.0, 1.2, 0.5], SKY, [0.12, 0.05, 0.18]), blob(0.17, [1.1, 0.8, 0.6], WHITE, [-0.14, 0.06, 0.2]),
            ]),
            glue: m(gfx, vec![
                cone(0.02, 0.09, 0.3, MUSTARD, [0.0, 0.0, 0.16], Z), rod(0.18, 0.55, TEAL, [0.0, 0.0, 0.6], Z), rod(0.185, 0.2, CREAM, [0.0, 0.0, 0.6], Z), rod(0.1, 0.1, CORAL, [0.0, 0.0, 0.92], Z),
            ]),
            dirt: gfx.add(&blot),
            seam: gfx.add(&seam),
            table: gfx.add(&table),
            mat: gfx.add(&mat_mesh(theme)),
            cable: self.repair.level.parts.iter().filter(|p| p.cable.is_some()).map(|_| gfx.add(&[])).collect(),
        });
        self.mat = (theme.mat, theme.mat_edge);
    }

    /// Deletes all buffers.
    pub fn release(&mut self, gfx: &mut Gfx) {
        for l in &mut self.looks {
            l.gpu.drain(..).for_each(|m| gfx.remove(m.0));
        }
        if let Some(t) = self.tools.take() {
            for m in t.driver.into_iter().chain(t.cloth).chain(t.glue) {
                gfx.remove(m.0);
            }
            for m in [t.dirt, t.seam, t.table, t.mat].into_iter().chain(t.cable) {
                gfx.remove(m);
            }
        }
    }

    pub fn repaint(&mut self, gfx: &mut Gfx, theme: &Theme) {
        if let (Some(t), true) = (&self.tools, self.mat != (theme.mat, theme.mat_edge)) {
            gfx.update(t.mat, &mat_mesh(theme));
            self.mat = (theme.mat, theme.mat_edge);
        }
    }

    /// `density` is the size of a point in pixels.
    pub fn resize(&mut self, w: f32, h: f32, density: f32) {
        self.density = density;
        let aspect = w / h;
        let half = (FOV.to_radians() * 0.5).tan();
        let size = self.repair.level.size;
        let tall = aspect < 1.0;
        let dist = if tall { (size / (half * aspect * 0.86)).max(size / (half * 0.44)) } else { size / (half * 0.74) };
        self.dist = dist;
        // On upright screens the object sits above the tray.
        let shift = if tall { -0.2 } else { 0.04 };
        let target = CENTER + UP * shift * dist * half;
        let eye = target + TO_EYE * dist;
        let proj = Mat4::perspective_rh_gl(FOV.to_radians(), aspect, dist * 0.3, dist * 2.5);
        let vp = proj * Mat4::look_at_rh(eye, target, UP);
        self.cam = Camera { vp, inv: vp.inverse(), eye, w, h };

        let mut spots = vec![];
        if tall {
            for y in [-0.36, -0.52, -0.68, -0.84] {
                for x in [0.0, -0.4, 0.4, -0.8, 0.8] {
                    spots.push(vec2(x, y));
                }
            }
        } else {
            let first = (0.74 / aspect + 0.13).min(0.7);
            let columns = (((0.92 - first) * aspect / 0.34) as usize + 1).clamp(1, 3);
            for c in 0..columns {
                let x = if columns == 1 { (first + 0.92) * 0.5 } else { first + (0.92 - first) * c as f32 / (columns - 1) as f32 };
                for y in [0.0, -0.33, 0.33, -0.66] {
                    spots.push(vec2(x, y));
                    spots.push(vec2(-x, y));
                }
            }
        }
        let table = vec3(0.0, 0.35, 0.0);
        let at = |n: Vec2| self.cam.on_plane(vec2((n.x * 0.5 + 0.5) * w, (0.5 - n.y * 0.5) * h), table, Vec3::Y);
        let points: Vec<Vec3> = spots.iter().map(|s| at(*s)).collect();
        self.cells = points
            .iter()
            .map(|p| (*p, points.iter().filter(|q| *q != p).map(|q| q.distance(*p)).fold(9.0, f32::min) * 0.5))
            .collect();
    }

    fn object(&self) -> Pose {
        let rise = smooth(self.entrance);
        let bounce = self.alive.map_or(0.0, |t| (-t * 4.0).exp() * (t * 18.0).sin() * 0.12);
        Pose {
            pos: CENTER + Vec3::Y * ((1.0 - rise) * 1.4 + bounce),
            rot: Quat::from_rotation_x(self.pitch) * Quat::from_rotation_y(self.yaw + (1.0 - rise) * -0.7),
            scale: self.zoom,
        }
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
        if let Some(t) = self.alive {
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
        if let (Kind::Plug, Some(c)) = (part.kind, part.cable) {
            let o = self.object();
            return Pose { pos: o.pos + o.rot * Vec3::from(c.rest) * o.scale, rot: o.rot * front_turn(part.dir.into()) * Quat::from_rotation_z(0.6), scale: o.scale };
        }
        let (cell, room) = self.views[i].cell.and_then(|c| self.cells.get(c)).copied().unwrap_or((CENTER, 0.5));
        // Lying in the tray with the front up.
        let front = if part.kind == Kind::Part { Vec3::from(part.dir) } else { Vec3::Z };
        let mut rot = Quat::from_rotation_arc(front.normalize(), vec3(0.42, 0.72, 0.5).normalize());
        if front.y.abs() > 0.5 {
            // Upright things are easier to recognise standing.
            rot = Quat::from_rotation_x(-0.35);
        }
        let rot = Quat::from_rotation_y((i as f32 * 1.7).sin() * 0.22) * rot;
        let scale = (room * 0.92 / looks.radius).min(if part.kind == Kind::Screw { 1.5 } else { 1.1 });
        let lift = if item.scrapped { -1.0 } else { looks.radius * scale * 0.25 };
        Pose { pos: cell + Vec3::Y * lift - rot * looks.center * scale, rot, scale }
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
        let d = Vec3::from(self.repair.part(slot).dir);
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
        if self.views[i].cell.is_none() {
            let used: Vec<_> = self.views.iter().filter_map(|v| v.cell).collect();
            self.views[i].cell = Some((0..).find(|c| !used.contains(c)).unwrap().min(self.cells.len().max(1) - 1));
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
        !hidden && self.views[i].fade < 1.0 && !self.repair.items[i].scrapped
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

    fn pick(&self, px: Vec2) -> Option<ItemId> {
        let hits: Vec<(f32, ItemId)> = (0..self.views.len()).filter(|&i| self.visible(i)).filter_map(|i| Some((self.hit(i, px)?.0, i))).collect();
        let first = hits.iter().copied().min_by(|a, b| a.0.total_cmp(&b.0));
        // Small things win if they are close to the finger.
        let direct = first.is_some_and(|f| self.repair.items[f.1].slot.is_some_and(|s| !self.repair.part(s).fixed && self.repair.check_remove(s).is_ok()));
        let reach = if direct { 13.0 } else { 26.0 } * self.density;
        let small = (0..self.views.len())
            .filter(|&i| {
                let it = &self.repair.items[i];
                self.visible(i) && match it.slot {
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

    pub fn down(&mut self, px: Vec2) {
        self.pointer = px;
        self.spin = Vec2::ZERO;
        self.aim = (self.pitch, self.yaw);
        if self.locked || self.alive.is_some() {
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
        if let Some(i) = self.pick_spot(px).filter(|_| !on_screw) {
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
                for k in [0.5, 1.0] {
                    self.rub(item, before.lerp(px, k), step.length() * 0.5);
                }
            }
            Grab::Drag { .. } => {}
        }
    }

    /// Distance in pixels from the finger to a spot, and how far away it still counts.
    fn spot_distance(&self, i: ItemId, k: usize, px: Vec2) -> (f32, f32) {
        let (s, pose) = (&self.views[i].spots[k], self.views[i].pose);
        let at = |v: Vec3| self.cam.project(pose.pos + pose.rot * v * pose.scale);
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
                if open || direct() {
                    best = Some((d, i));
                }
            }
        }
        // A loose part right under the finger is not dirt, even if the dirt goes on behind it.
        let other = |i: ItemId| {
            self.pick(px).filter(|&p| p != i).and_then(|p| self.repair.items[p].slot)
                .is_some_and(|s| !self.repair.part(s).fixed && self.repair.check_remove(s).is_ok())
        };
        best.map(|b| b.1).filter(|&i| !other(i))
    }

    fn rub(&mut self, i: ItemId, px: Vec2, moved: f32) {
        let flaw = self.repair.items[i].flaw.unwrap_or(Fault::Dirty);
        let pose = self.views[i].pose;
        let mut near: Option<(f32, usize)> = None;
        for k in 0..self.views[i].spots.len() {
            let (d, reach) = self.spot_distance(i, k, px);
            if near.is_none_or(|n| d < n.0) {
                near = Some((d, k));
            }
            let done = self.repair.items[i].spots[k];
            if d < reach && done < 1.0 {
                let gain = moved / self.density / if flaw == Fault::Cracked { 30.0 } else { 80.0 };
                let now = (done + gain).min(1.0);
                self.repair.items[i].spots[k] = now;
                if now >= 1.0 {
                    let count = self.repair.items[i].spots.iter().filter(|s| **s >= 1.0).count() as u32;
                    self.cues.push(Cue::Spot(count));
                    let s = &self.views[i].spots[k];
                    let at = pose.pos + pose.rot * (s.a + s.b) * 0.5 * pose.scale;
                    self.burst(at, 3, if flaw == Fault::Cracked { 0xF2C14E } else { 0xFFFFFF });
                }
            }
        }
        if let Some((_, k)) = near {
            // The tool follows the finger on the surface, or stays at the nearest spot.
            let s = &self.views[i].spots[k];
            let p = self.hit(i, px).map_or((s.a + s.b) * 0.5, |h| h.1);
            self.tool = Some((pose.pos + pose.rot * p * pose.scale, pose.rot * s.normal, flaw));
            self.tool_seen = 0.25;
        }
        self.rubbed += moved / self.density;
        if self.rubbed > 45.0 {
            self.rubbed = 0.0;
            self.cues.push(if flaw == Fault::Cracked { Cue::Glue } else { Cue::Rub });
        }
        if self.repair.items[i].clean() {
            self.cues.push(Cue::Healed);
            let at = pose.pos + pose.rot * self.looks[self.repair.items[i].part].center * pose.scale;
            self.burst(at, 12, 0xF2C14E);
            self.hint = None;
            self.grab = Grab::Turn;
            self.tool_seen = 0.0;
        }
    }

    fn turn_screw(&mut self, slot: SlotId, tighten: bool, by: f32) {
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
            Grab::Turn => self.aim = (self.pitch, self.yaw),
            _ => {}
        }
    }

    /// The system took the finger away, or a second one arrived.
    pub fn cancel(&mut self) {
        if let Grab::Drag { item, from } = self.grab {
            self.grab = Grab::None;
            self.dropped(item, from);
        }
        self.grab = Grab::None;
        self.second = None;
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
            self.cues.push(Cue::Scrap);
            self.views[i].fade = 0.01;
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

    fn burst(&mut self, pos: Vec3, n: usize, color: u32) {
        for _ in 0..n {
            let d = vec3(self.rng.range(-1.0, 1.0), self.rng.range(0.2, 1.4), self.rng.range(-1.0, 1.0));
            self.sparks.push(Spark { pos, vel: d * self.rng.range(1.0, 2.4), life: self.rng.range(0.6, 1.0), color });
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
                if hidden { self.turn_front(s) } else { self.face(s) }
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
        let step = (all.len() / 60).max(1);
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
                if s.a == s.b { let c = at(s.a); (c - vec2(11.0, 0.0) * self.density, c + vec2(11.0, 0.0) * self.density) } else { (at(s.a), at(s.b)) }
            }
            Action::Remove(s) if self.repair.part(s).kind == Kind::Screw => { let p = seat(s); (p, p) }
            Action::Remove(s) => {
                let p = of(self.repair.slots[s].item?);
                (p, p + vec2(0.0, 110.0) * self.density)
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
        if self.idle_turn && self.grab == Grab::None {
            self.yaw += dt * 0.25;
            self.aim.1 = self.yaw;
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
            self.turn_screw(slot, tighten, dt * 1.7);
        }
        for i in 0..self.views.len() {
            if !self.repair.items[i].scrapped && self.repair.items[i].slot.is_none() && self.views[i].cell.is_none()
                && self.repair.part(self.repair.items[i].part).kind != Kind::Plug && self.grab != (Grab::Drag { item: i, from: None })
            {
                self.take_cell(i);
            }
            let goal = self.goal(i);
            let dragged = matches!(self.grab, Grab::Drag { item, .. } if item == i);
            let v = &mut self.views[i];
            if v.k < 1.0 {
                v.k = (v.k + dt * if dragged { 7.0 } else { 3.4 }).min(1.0);
                busy = true;
            }
            let k = smooth(v.k);
            v.pose = v.from.mix(&goal, k);
            if !dragged && v.k < 1.0 {
                v.pose.pos += TO_EYE * (PI * k).sin() * 0.35;
            }
            if v.shake > 0.0 {
                v.shake = (v.shake - dt * 2.6).max(0.0);
                v.pose.pos += vec3((v.shake * 32.0).sin() * v.shake * 0.05, 0.0, 0.0);
                busy = true;
            }
            if v.fade > 0.0 && v.fade < 1.0 {
                v.fade = (v.fade + dt * 2.4).min(1.0);
                v.pose.scale *= 1.0 - v.fade;
                busy = true;
            }
        }
        for s in &mut self.sparks {
            s.life -= dt * 1.3;
            s.vel.y -= dt * 5.0;
            s.pos += s.vel * dt;
        }
        self.sparks.retain(|s| s.life > 0.0);
        self.flash.iter_mut().for_each(|f| f.1 -= dt * 0.7);
        self.flash.retain(|f| f.1 > 0.0);
        self.tool_seen -= dt;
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

    pub fn ready(&self) -> bool {
        self.ready
    }

    pub fn light(theme: &Theme) -> Light {
        Light { sun: theme.sun.normalize(), sun_color: rgb(theme.sun_color) * theme.sun_power, above: rgb(theme.above) * 0.68, below: rgb(theme.below) * 0.62 }
    }

    fn item_draws(&self, i: ItemId, out: &mut Vec<Draw>) {
        let item = &self.repair.items[i];
        let part = &self.repair.level.parts[item.part];
        let beam = self.repair.level.alive.iter().any(|a| a.0 == part.id && matches!(a.1, Alive::Show));
        let shine = self.alive.map_or(0.0, |t| smooth(t * 2.0));
        let v = &self.views[i];
        if beam && shine == 0.0 || v.fade >= 1.0 {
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
            let mut d = Draw::new(mesh, model, pass);
            d.worn = if item.worn { 0.85 } else { 0.0 };
            d.glow = if pass == Pass::Lit { shine } else { glow };
            if beam {
                d.glow = 0.9;
                d.tint.w = shine * 0.75;
            }
            out.push(d);
        }
        let Some(t) = &self.tools else { return };
        for (s, done) in v.spots.iter().zip(&item.spots) {
            let turn = Quat::from_rotation_arc(Vec3::Z, s.normal);
            if item.flaw == Some(Fault::Cracked) {
                let ab = s.b - s.a;
                let x = ab.normalize_or(Vec3::X);
                let y = s.normal.cross(x).normalize_or(Vec3::Y);
                let bar = |len: f32, w: f32, lift: f32| {
                    model * Mat4::from_cols((x * len).extend(0.0), (y * w).extend(0.0), x.cross(y).extend(0.0), (s.a + s.normal * lift).extend(1.0))
                };
                let mut d = Draw::new(t.seam, bar(ab.length() * 1.06, 0.055, 0.012), Pass::Glass);
                d.tint = vec3(0.16, 0.11, 0.13).extend(1.0 - done * 0.9);
                out.push(d);
                if *done > 0.0 {
                    let mut d = Draw::new(t.seam, bar(ab.length() * 1.08 * done, 0.075, 0.016), Pass::Glass);
                    d.tint = vec3(1.0, 0.80, 0.34).extend(1.0);
                    d.glow = 0.25;
                    out.push(d);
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
        let mut draws = Vec::with_capacity(64);
        for i in 0..self.views.len() {
            self.item_draws(i, &mut draws);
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
            draws.push(Draw { shadow: false, ..Draw::new(t.mat, Mat4::IDENTITY, Pass::Solid) });
            let cables = self.repair.level.parts.iter().enumerate().filter_map(|(i, p)| Some((i, p.cable?)));
            for ((i, c), mesh) in cables.zip(&t.cable) {
                let (o, v) = (self.object(), self.views[i].pose);
                let end = v.pos - v.rot * vec3(0.0, 0.0, -0.12);
                let start = o.pos + o.rot * Vec3::from(c.from) * o.scale;
                let out = o.rot * Vec3::from(self.repair.level.parts[i].dir);
                gfx.update(*mesh, &cable(start, end, out * 0.12, c.color));
                draws.push(Draw::new(*mesh, Mat4::IDENTITY, Pass::Solid));
            }
            if let Grab::Screw { slot, angle, .. } = self.grab {
                let p = self.seat(slot);
                let part = self.repair.part(slot);
                let dir = self.object().rot * Vec3::from(part.dir);
                let come = smooth(angle * 8.0);
                let turn = front_turn(dir) * Quat::from_rotation_z(self.repair.slots[slot].tight * -14.0);
                let m = Mat4::from_scale_rotation_translation(Vec3::splat(0.95), turn, p.pos + dir * (0.05 + (1.0 - come) * 0.8));
                draws.extend(t.driver.iter().map(|&(id, pass)| Draw::new(id, m, pass)));
            }
            if let (Some((at, n, flaw)), true) = (self.tool, self.tool_seen > 0.0) {
                let (mesh, tilt) = if flaw == Fault::Cracked { (&t.glue, (n + TO_EYE + vec3(0.7, 0.0, 0.0)).normalize()) } else { (&t.cloth, n) };
                let wiggle = if flaw == Fault::Cracked { 0.0 } else { (self.time * 9.0).sin() * 0.3 };
                let m = Mat4::from_rotation_translation(front_turn(tilt) * Quat::from_rotation_z(wiggle), at + n * 0.03);
                draws.extend(mesh.iter().map(|&(id, pass)| Draw::new(id, m, pass)));
            }
        }
        let radius = (self.dist * 0.42).max(4.0);
        gfx.scene((self.cam.w as i32, self.cam.h as i32), self.cam.vp, self.cam.eye, &Self::light(theme), table, &draws, vec3(0.0, 0.6, 0.6), radius);
    }

    pub fn draw_sparks(&self, c: &mut Canvas) {
        for s in &self.sparks {
            let p = self.cam.project(s.pos) / c.s;
            c.circle(p, 1.0 + 3.4 * s.life, s.color, s.life.min(1.0));
        }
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

fn upload(gfx: &mut Gfx, m: &Mesh) -> Vec<(MeshId, Pass)> {
    [(&m.solid, Pass::Solid), (&m.lit, Pass::Lit), (&m.glass, Pass::Glass)]
        .into_iter()
        .filter(|(v, _)| !v.is_empty())
        .map(|(v, p)| (gfx.add(v), p))
        .collect()
}

fn mat_mesh(t: &Theme) -> Vec<Vertex> {
    use kit::*;
    let mut s = vec![rod(2.5, 0.08, t.mat, [0.0, 0.04, 0.0], Y)];
    for i in 0..44 {
        let a = i as f32 / 44.0 * TAU;
        s.push(block(0.2, 0.02, 0.045, t.mat_edge, [a.cos() * 2.3, 0.085, a.sin() * 2.3]).turned(0.0, -a.to_degrees() + 90.0, 0.0));
    }
    let m = Mesh::build(&s);
    debug_assert!(s.iter().all(|s| s.finish == Finish::Solid));
    m.solid
}

/// Sends a ray onto the front of a part.
fn surface(l: &Looks, dir: Vec3, x: f32, y: f32) -> Option<(Vec3, Vec3)> {
    let side = if dir.y.abs() > 0.8 { Vec3::X } else { Vec3::Y.cross(dir).normalize_or(Vec3::X) };
    let up = dir.cross(side);
    let from = l.center + (side * x + up * y) * l.radius + dir * l.radius * 2.0;
    let (_, p, n) = l.cpu.hit(from, -dir)?;
    (n.dot(dir) > 0.55).then_some((p, n))
}

fn dirt(l: &Looks, dir: Vec3, rng: &mut Rng) -> Vec<Spot> {
    let mut out: Vec<Spot> = vec![];
    let mut gap = 0.42;
    for tries in 0..400 {
        if out.len() == SPOTS {
            break;
        }
        if tries % 40 == 39 {
            gap *= 0.7;
        }
        if let Some((p, normal)) = surface(l, dir, rng.range(-0.9, 0.9), rng.range(-0.9, 0.9)) {
            if out.iter().all(|s| s.a.distance(p) > gap * l.radius) {
                out.push(Spot { a: p, b: p, normal, size: l.radius * rng.range(0.2, 0.28) });
            }
        }
    }
    while out.len() < SPOTS {
        out.push(Spot { a: l.center + dir * l.radius, b: l.center + dir * l.radius, normal: dir, size: l.radius * 0.3 });
    }
    out
}

fn crack(l: &Looks, dir: Vec3, rng: &mut Rng) -> Vec<Spot> {
    // Tries lines at different heights and angles until one stays on the surface.
    let mut best: Vec<(Vec3, Vec3)> = vec![];
    for _ in 0..60 {
        let (a, mid, half) = (rng.range(-0.7, 0.7), vec2(rng.range(-0.3, 0.3), rng.range(-0.4, 0.4)), rng.range(0.3, 0.6));
        let along = Vec2::from_angle(a);
        let line: Vec<_> = (0..=SPOTS)
            .filter_map(|i| {
                let k = i as f32 / SPOTS as f32 * 2.0 - 1.0;
                let zig = if i % 2 == 0 { 0.06 } else { -0.06 } * rng.range(0.6, 1.3);
                let p = mid + along * k * half + along.perp() * zig;
                surface(l, dir, p.x, p.y)
            })
            .collect();
        let steady = line.windows(2).all(|w| (w[0].0 - w[1].0).dot(dir).abs() < l.radius * 0.1);
        if line.len() > best.len() && (steady || best.is_empty()) {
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
