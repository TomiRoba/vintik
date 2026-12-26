//! The cat on the workbench. It sleeps most of the time and likes to be stroked.

use crate::bench::{upload, Cue};
use crate::canvas::Canvas;
use crate::gfx::{Draw, Gfx, MeshId, Pass};
use crate::kit::*;
use crate::mesh::Mesh;
use crate::repair::Rng;
use glam::{vec2, vec3, Mat4, Quat, Vec2, Vec3};
use std::f32::consts::PI;

/// Every text of this module, so that tests can look for missing translations.
pub const TEXTS: &[&str] = &[];

/// How much room it needs on the table at size one: width, and height as the camera sees it.
pub const ROOM: Vec2 = vec2(1.7, 0.95);

const FUR: u32 = 0xE9A05A;
const STRIPE: u32 = 0xC9743A;
const SOFT: u32 = 0xFFF1DC;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Act { Sleep, Look, Yawn, Pat, Pet }

impl Act {
    fn seconds(self) -> f32 {
        match self {
            Act::Sleep => f32::MAX,
            Act::Look => 4.5,
            Act::Yawn => 3.2,
            Act::Pat => 3.6,
            Act::Pet => 2.6,
        }
    }
}

struct Heart {
    pos: Vec3,
    life: f32,
    side: f32,
}

type Piece = Vec<(MeshId, Pass)>;

struct Meshes {
    body: Piece,
    head: Piece,
    ear: Piece,
    shut: Piece,
    open: Piece,
    mouth: Piece,
    paw: Piece,
    tail: Piece,
    toy: Piece,
}

pub struct Cat {
    /// Where it lies, none when there is no room for it.
    place: Option<Mat4>,
    meshes: Option<Meshes>,
    act: Act,
    since: f32,
    /// Seconds until it stirs.
    next: f32,
    time: f32,
    /// How far the head is up, 0 to 1.
    up: f32,
    /// Time since the last twitch of an ear, and which one.
    ear: (f32, usize),
    /// How fast the toy screw rolls to and fro.
    toy: f32,
    purr: f32,
    hearts: Vec<Heart>,
    rng: Rng,
}

impl Default for Cat {
    fn default() -> Self {
        Cat { place: None, meshes: None, act: Act::Sleep, since: 0.0, next: 7.0, time: 0.0, up: 0.0, ear: (0.0, 0), toy: 0.0, purr: 0.0, hearts: vec![], rng: Rng(4711) }
    }
}

/// From 0 up to 1 and back to 0 while `t` goes from `a` to `b`.
fn hump(t: f32, a: f32, b: f32) -> f32 {
    (((t - a) / (b - a)).clamp(0.0, 1.0) * PI).sin().max(0.0)
}

impl Cat {
    pub fn lie(&mut self, place: Option<Mat4>) {
        self.place = place;
    }

    pub fn here(&self) -> bool {
        self.place.is_some()
    }

    /// Whether it is awake.
    pub fn stirs(&self) -> bool {
        self.here() && (self.act != Act::Sleep || self.up > 0.02)
    }

    pub fn attach(&mut self, gfx: &mut Gfx) {
        let mut m = |s: Vec<Shape>| upload(gfx, &Mesh::build(&s));
        self.meshes = Some(Meshes { body: m(body_shape()), head: m(head()), ear: m(ear()), shut: m(shut()), open: m(open()), mouth: m(mouth()), paw: m(paw()), tail: m(tail()), toy: m(toy()) });
    }

    pub fn release(&mut self, gfx: &mut Gfx) {
        if let Some(m) = self.meshes.take() {
            [m.body, m.head, m.ear, m.shut, m.open, m.mouth, m.paw, m.tail, m.toy].into_iter().flatten().for_each(|m| gfx.remove(m.0));
        }
    }

    /// Whether a ray in world coordinates touches it.
    pub fn hit(&self, from: Vec3, dir: Vec3) -> bool {
        let Some(place) = self.place else { return false };
        let inv = place.inverse();
        let (from, dir) = (inv.transform_point3(from), inv.transform_vector3(dir).normalize());
        [(vec3(-0.42, 0.36, 0.24), 0.36), (vec3(0.12, 0.28, 0.06), 0.45), (vec3(0.45, 0.2, 0.2), 0.36)].into_iter().any(|(c, r)| {
            let to = c - from;
            to.distance(dir * to.dot(dir)) < r
        })
    }

    /// A finger is on it.
    pub fn stroke(&mut self, cues: &mut Vec<Cue>) {
        if self.act != Act::Pet || self.since > 0.5 {
            self.heart();
        }
        (self.act, self.since) = (Act::Pet, 0.0);
        if self.purr <= 0.0 {
            self.purr = 1.0;
            cues.push(Cue::Purr);
        }
    }

    fn heart(&mut self) {
        let side = self.rng.range(-1.0, 1.0);
        self.hearts.push(Heart { pos: vec3(-0.42 + side * 0.2, 0.75, 0.2), life: 1.0, side });
    }

    /// `quiet` is false while the player works: then it does not move about. Returns whether it is being stroked.
    pub fn update(&mut self, dt: f32, quiet: bool, cues: &mut Vec<Cue>) -> bool {
        if self.place.is_none() {
            return false;
        }
        self.time += dt;
        self.since += dt;
        self.ear.0 += dt;
        self.toy = (self.toy - dt * 0.8).max(0.0);
        if self.ear.0 > 3.4 {
            self.ear = (0.0, self.rng.below(5));
        }
        if self.act == Act::Sleep {
            self.next -= dt;
            if self.next < 0.0 && quiet {
                let act = [Act::Look, Act::Pat, Act::Yawn, Act::Pat][self.rng.below(4)];
                self.stir(act);
            }
        } else if self.since > self.act.seconds() {
            // A yawn ends a look around.
            let again = self.act == Act::Look && self.rng.below(3) == 0;
            self.stir(if again { Act::Yawn } else { Act::Sleep });
        }
        if self.act == Act::Pat && [0.9, 1.5, 2.1].iter().any(|t| self.since >= *t && self.since - dt < *t) {
            self.toy = 1.0;
        }
        let up = match self.act { Act::Sleep => 0.0, Act::Pet => 0.55, _ => 1.0 };
        self.up += (up - self.up) * (1.0 - (-dt * 5.0).exp());
        let petted = self.act == Act::Pet;
        if self.purr > 0.0 {
            self.purr -= dt;
            if self.purr <= 0.0 && petted && self.since < 1.4 {
                self.purr = 1.0;
                cues.push(Cue::Purr);
                self.heart();
            }
        }
        for h in &mut self.hearts {
            h.life -= dt * 0.55;
            h.pos.y += dt * 0.55;
        }
        self.hearts.retain(|h| h.life > 0.0);
        petted || !self.hearts.is_empty()
    }

    /// For screenshots.
    pub fn wake(&mut self, act: &str) {
        self.stir(match act { "look" => Act::Look, "yawn" => Act::Yawn, "pat" => Act::Pat, "pet" => Act::Pet, _ => Act::Sleep });
        if act == "pet" {
            self.stroke(&mut vec![]);
        }
    }

    fn stir(&mut self, act: Act) {
        (self.act, self.since) = (act, 0.0);
        self.next = self.rng.range(8.0, 17.0);
    }

    pub fn draws(&self, out: &mut Vec<Draw>) {
        let (Some(m), Some(place)) = (&self.meshes, self.place) else { return };
        let mut put = |p: &Piece, at: Mat4| out.extend(p.iter().map(|&(id, pass)| Draw::new(id, place * at, pass)));
        let t = self.time;
        let petted = self.act == Act::Pet;
        let breath = (t * if petted { 3.0 } else { 1.7 }).sin();
        put(&m.body, Mat4::from_scale(vec3(1.0 + breath * 0.006, 1.0 + breath * 0.024, 1.0 + breath * 0.012)));

        // Asleep the chin rests on the paws, awake the head looks around.
        let up = self.up * self.up * (3.0 - 2.0 * self.up);
        let look = if self.act == Act::Look || self.act == Act::Pat { (self.since * 1.5).sin() * 0.4 } else { 0.0 };
        let yawn = if self.act == Act::Yawn { hump(self.since, 0.7, 2.6) } else { 0.0 };
        let nuzzle = if petted { (t * 5.0).sin() * 0.12 } else { 0.0 };
        let down = if self.act == Act::Pat { 0.28 } else { 0.0 };
        let turn = Quat::from_rotation_y(-0.1 + look * up - 0.15 * down) * Quat::from_rotation_x(-0.38 - yawn * 0.35 + down * up) * Quat::from_rotation_z((1.0 - up) * 0.2 + nuzzle);
        let head = Mat4::from_rotation_translation(turn, vec3(-0.42, 0.3 + breath * 0.008 + 0.16 * up, 0.28 - 0.04 * up));
        put(&m.head, head);
        for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
            let twitch = if self.ear.1 == i { hump(self.ear.0, 0.0, 0.16) + hump(self.ear.0, 0.2, 0.34) } else { 0.0 };
            let flat = if petted { 0.35 } else { 0.0 } + yawn * 0.4;
            let rot = Quat::from_rotation_z(-side * (0.34 + flat + twitch * 0.4)) * Quat::from_rotation_x(-0.05 - twitch * 0.25);
            put(&m.ear, head * Mat4::from_rotation_translation(rot, vec3(side * 0.175, 0.175, -0.02)));
        }
        let blink = (t % 3.3) < 0.14;
        let awake = matches!(self.act, Act::Look | Act::Pat) && self.up > 0.45 && !blink;
        put(if awake { &m.open } else { &m.shut }, head);
        if yawn > 0.05 {
            put(&m.mouth, head * Mat4::from_translation(vec3(0.0, -0.13, 0.255)) * Mat4::from_scale(vec3(0.6 + 0.4 * yawn, yawn, 1.0)));
        }
        let pat = if self.act == Act::Pat { [0.9, 1.5, 2.1].iter().map(|s| hump(self.since, s - 0.35, s + 0.2)).fold(0.0, f32::max) } else { 0.0 };
        put(&m.paw, Mat4::from_rotation_translation(Quat::from_rotation_x(pat * 0.3), vec3(-0.2, 0.09 + 0.17 * pat, 0.46 + 0.16 * pat)));
        let flick = hump(t % 5.2, 0.0, 0.9) * 0.5 * (t * 6.0).sin() + (t * 0.8).sin() * 0.08 + nuzzle;
        put(&m.tail, Mat4::from_rotation_translation(Quat::from_rotation_y(flick) * Quat::from_rotation_z(-flick.abs() * 0.3), vec3(0.3, 0.09, 0.57)));
        let roll = (self.toy * 13.0).sin() * self.toy * 0.6;
        put(&m.toy, Mat4::from_rotation_translation(Quat::from_rotation_y(0.7 + roll) * Quat::from_rotation_x(roll * 0.7), vec3(-0.26, 0.075, 0.8)));
    }

    /// Little hearts; `at` tells where a place in the world is on the canvas.
    pub fn draw_hearts(&self, c: &mut Canvas, at: impl Fn(Vec3) -> Vec2) {
        let Some(place) = self.place else { return };
        for h in &self.hearts {
            let p = at(place.transform_point3(h.pos)) + vec2((h.life * 7.0 + h.side * 3.0).sin() * 5.0, 0.0);
            let a = (h.life * 2.5).min(1.0) * ((1.0 - h.life) * 8.0).min(1.0);
            heart(c, p, 6.0 + 2.0 * h.side, a);
        }
    }
}

fn heart(c: &mut Canvas, p: Vec2, r: f32, a: f32) {
    // One outline, or the halves would show through each other.
    let point = |i: usize| {
        let t = i as f32 / 22.0 * PI * 2.0;
        p + vec2(16.0 * t.sin().powi(3), -(13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos())) * r / 16.0
    };
    let out: Vec<Vec2> = (0..22).map(point).collect();
    for i in 0..22 {
        c.poly(&[p, out[i], out[(i + 1) % 22]], 0xE8697A, a);
    }
}

fn body_shape() -> Vec<Shape> {
    let mut v = vec![
        blob(0.5, [1.12, 0.68, 0.84], FUR, [0.1, 0.31, 0.0]), blob(0.31, [1.05, 0.95, 0.8], FUR, [0.4, 0.27, 0.2]),
        blob(0.27, [0.95, 0.85, 0.85], SOFT, [-0.3, 0.22, 0.2]), blob(0.12, [0.95, 0.72, 1.7], SOFT, [-0.52, 0.08, 0.44]), blob(0.13, [1.5, 0.6, 0.9], SOFT, [0.32, 0.08, 0.42]),
        tube(&[[0.55, 0.22, -0.16], [0.74, 0.15, 0.04], [0.76, 0.1, 0.3], [0.6, 0.09, 0.5], [0.3, 0.09, 0.57]], 0.08, FUR),
    ];
    for x in [-0.08f32, 0.12, 0.32, 0.5] {
        let k = (1.0f32 - (x / 0.56 - 0.18).powi(2)).max(0.05).sqrt();
        let arc: Vec<V3> = (0..=8).map(|i| { let a = (28.0 + i as f32 * 15.5).to_radians(); [x + 0.02 * a.cos(), 0.31 + 0.332 * k * a.sin(), 0.41 * k * a.cos()] }).collect();
        v.push(tube(&arc, 0.026, STRIPE));
    }
    v
}

fn head() -> Vec<Shape> {
    let mut v = vec![
        blob(0.3, [1.14, 0.93, 0.95], FUR, O), blob(0.11, [1.05, 0.8, 0.8], SOFT, [-0.075, -0.085, 0.225]), blob(0.11, [1.05, 0.8, 0.8], SOFT, [0.075, -0.085, 0.225]),
        blob(0.1, [1.2, 0.7, 0.8], SOFT, [0.0, -0.16, 0.17]), blob(0.036, [1.3, 0.85, 0.8], ROSE, [0.0, -0.035, 0.308]),
        blob(0.05, [0.4, 1.8, 0.5], STRIPE, [0.0, 0.19, 0.2]).turned(-40.0, 0.0, 0.0), blob(0.045, [0.4, 1.6, 0.5], STRIPE, [-0.085, 0.185, 0.19]).turned(-40.0, 0.0, 12.0), blob(0.045, [0.4, 1.6, 0.5], STRIPE, [0.085, 0.185, 0.19]).turned(-40.0, 0.0, -12.0),
    ];
    for s in [-1.0, 1.0] {
        for (y, dy) in [(-0.06, 0.03), (-0.1, -0.03)] {
            v.push(tube(&[[s * 0.15, y, 0.26], [s * 0.3, y + dy, 0.25], [s * 0.43, y + dy * 1.4, 0.2]], 0.006, WHITE));
        }
    }
    v
}

fn ear() -> Vec<Shape> {
    vec![cone(0.125, 0.012, 0.24, FUR, [0.0, 0.1, 0.0], Y), cone(0.085, 0.006, 0.18, ROSE, [0.0, 0.085, 0.05], Y)]
}

fn shut() -> Vec<Shape> {
    [-0.125f32, 0.125].into_iter().map(|x| tube(&[[x - 0.055, 0.045, 0.268], [x - 0.03, 0.02, 0.282], [x, 0.012, 0.288], [x + 0.03, 0.02, 0.282], [x + 0.055, 0.045, 0.268]], 0.013, INK)).collect()
}

fn open() -> Vec<Shape> {
    [-0.125f32, 0.125].into_iter().flat_map(|x| [blob(0.06, [0.95, 1.05, 0.5], MINT, [x, 0.04, 0.26]), blob(0.043, [0.8, 1.15, 0.5], INK, [x, 0.04, 0.28]), ball(0.014, WHITE, [x + 0.017, 0.062, 0.3])]).collect()
}

fn mouth() -> Vec<Shape> {
    vec![blob(0.085, [0.9, 1.0, 0.5], 0x8E3B46, O), blob(0.05, [0.95, 0.7, 0.6], ROSE, [0.0, -0.035, 0.025])]
}

fn paw() -> Vec<Shape> {
    vec![blob(0.12, [0.95, 0.75, 1.6], SOFT, O)]
}

/// The end of the tail; it starts at the origin.
fn tail() -> Vec<Shape> {
    vec![ball(0.08, FUR, O), tube(&[[0.0, 0.0, 0.0], [-0.12, 0.0, 0.02], [-0.22, 0.01, 0.0]], 0.078, FUR), blob(0.085, [1.3, 0.95, 0.95], SOFT, [-0.26, 0.012, -0.01])]
}

/// A screw of its own to play with. The ones of the repair stay in their dish.
fn toy() -> Vec<Shape> {
    vec![rod(0.085, 0.05, BRASS, [0.0, 0.0, 0.1], Z), block(0.11, 0.028, 0.02, INK, [0.0, 0.0, 0.125]), block(0.028, 0.11, 0.02, INK, [0.0, 0.0, 0.125]), rod(0.04, 0.2, STEEL, [0.0, -0.02, -0.02], Z)]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cat() -> Cat {
        let mut c = Cat::default();
        c.lie(Some(Mat4::IDENTITY));
        c
    }

    #[test]
    fn it_wakes_up_and_falls_asleep_again() {
        let (mut c, mut cues) = (cat(), vec![]);
        let mut seen = vec![];
        for _ in 0..60 * 240 {
            assert!(!c.update(1.0 / 60.0, true, &mut cues), "nobody strokes it");
            if seen.last() != Some(&c.act) {
                seen.push(c.act);
            }
        }
        for a in [Act::Sleep, Act::Look, Act::Yawn, Act::Pat] {
            assert!(seen.contains(&a), "{a:?} never happens");
        }
        assert!(cues.is_empty());
    }

    #[test]
    fn it_does_not_stir_while_the_player_works() {
        let mut c = cat();
        (0..60 * 60).for_each(|_| { c.update(1.0 / 60.0, false, &mut vec![]); });
        assert_eq!(c.act, Act::Sleep);
    }

    #[test]
    fn it_purrs_when_stroked() {
        let (mut c, mut cues) = (cat(), vec![]);
        for _ in 0..90 {
            c.stroke(&mut cues);
            assert!(c.update(1.0 / 60.0, false, &mut cues));
        }
        assert!(cues.len() >= 2 && cues.iter().all(|q| *q == Cue::Purr));
        assert!(!c.hearts.is_empty());
        (0..400).for_each(|_| { c.update(1.0 / 60.0, false, &mut cues); });
        assert!(c.act == Act::Sleep && c.hearts.is_empty());
    }
}
