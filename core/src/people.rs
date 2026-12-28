//! The people of the story as little figures, matching their portraits in `faces.rs`.

use crate::acting::Act;
use crate::bench::upload;
use crate::faces;
use crate::gfx::{Draw, Gfx, MeshId, Pass};
use crate::kit::*;
use crate::mesh::Mesh;
use crate::story::Who;
use glam::{vec3, Mat4, Quat, Vec3};
use std::f32::consts::TAU;

/// Height of the shoulders and of the middle of the head. The feet are at the origin.
const SHOULDER: f32 = 0.86;
pub const HEAD: f32 = 1.3;

type Pieces = Vec<(MeshId, Pass)>;

pub struct Figure {
    body: Pieces,
    head: Pieces,
    eyes: Pieces,
    /// Eyes of somebody who laughs.
    glad: Pieces,
    brows: [Pieces; 2],
    /// How high they are: some caps sit low.
    brow: f32,
    smile: Pieces,
    mouth: Pieces,
    /// From the shoulder to the elbow, and from there to the hand.
    arm: Pieces,
    hand: Pieces,
    /// Somebody thinks.
    dot: Pieces,
    /// Blinks at a time of its own.
    beat: f32,
}

/// What a figure does at the moment.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    pub time: f32,
    /// How fast it walks, 0 to 1.
    pub walk: f32,
    /// The right arm waves, or both reach forward.
    pub wave: f32,
    pub reach: f32,
    /// It is talking.
    pub talk: f32,
    pub joy: f32,
    pub act: Act,
}

/// Length of both halves of an arm.
const ARM: f32 = 0.225;

fn body(who: Who) -> Vec<Shape> {
    let l = faces::look(who);
    let dress = matches!(who, Who::Varga | Who::Mira | Who::Hana | Who::Rosa);
    let mut v = vec![
        cone(if dress { 0.4 } else { 0.31 }, 0.21, 0.66, l.coat, [0.0, 0.6, 0.0], Y),
        blob(0.23, [1.0, 0.55, 0.9], l.coat, [0.0, 0.91, 0.0]),
        rod(0.1, 0.18, l.skin, [0.0, 1.0, 0.0], Y),
    ];
    for x in [-0.13, 0.13] {
        v.extend([rod(0.085, 0.3, if dress { l.skin } else { 0x4A4A62 }, [x, 0.2, 0.0], Y), blob(0.12, [0.9, 0.6, 1.3], 0x5A3E3A, [x, 0.06, 0.04])]);
    }
    let front = |y: f32| 0.31 - (y - 0.27) * 0.15;
    let buttons = |v: &mut Vec<Shape>, c: u32| v.extend([0.5, 0.65, 0.8].map(|y| ball(0.028, c, [0.0, y, front(y)])));
    match who {
        Who::Otto => buttons(&mut v, BRASS),
        Who::Stepan => {
            buttons(&mut v, BRASS);
            v.push(torus(0.25, 0.03, RED, [0.0, 0.62, 0.0], Y));
        }
        Who::Varga => v.extend((0..9).map(|i| { let a = i as f32 / 9.0 * TAU; ball(0.03, WHITE, [a.cos() * 0.16, 0.99, a.sin() * 0.15]) })),
        Who::Leon => v.push(torus(0.16, 0.06, 0xF2D58A, [0.0, 0.99, 0.0], Y)),
        Who::Tashi => v.push(torus(0.16, 0.065, MUSTARD, [0.0, 0.99, 0.0], Y)),
        Who::Sam => v.extend([block(0.36, 0.34, 0.2, 0x3A2F3C, [0.0, 0.68, -0.3]), tube(&[[-0.18, 0.96, 0.12], [0.0, 0.75, 0.28], [0.24, 0.5, 0.16]], 0.025, INK)]),
        Who::Nadia => v.extend([tube(&[[-0.13, 0.98, 0.14], [0.0, 0.72, 0.27], [0.13, 0.98, 0.14]], 0.015, INK), block(0.2, 0.13, 0.1, INK, [0.0, 0.66, 0.29]), rod(0.05, 0.08, STEEL, [0.0, 0.66, 0.36], Z)]),
        Who::Hana => v.extend([rod(0.31, 0.16, 0xF2AFBB, [0.0, 0.66, 0.0], Y), tube(&[[-0.12, 0.98, 0.12], [0.04, 0.78, 0.25]], 0.025, WHITE), tube(&[[0.12, 0.98, 0.12], [-0.04, 0.78, 0.25]], 0.025, WHITE)]),
        Who::Rosa => v.extend([torus(0.24, 0.035, 0xF2D58A, [0.0, 0.9, 0.0], Y), rod(0.385, 0.05, TEAL, [0.0, 0.38, 0.0], Y), rod(0.375, 0.03, MUSTARD, [0.0, 0.45, 0.0], Y)]),
        Who::You => v.extend([plate(0.36, 0.5, 0.05, 0.06, 0xF2D58A, [0.0, 0.58, 0.28]).turned(-8.0, 0.0, 0.0), torus(0.29, 0.02, 0xF2D58A, [0.0, 0.58, 0.0], Y), block(0.18, 0.1, 0.03, SAND, [0.0, 0.52, 0.33])]),
        Who::Mira | Who::Arun => {}
    }
    v
}

/// The origin is the middle of the head.
fn head(who: Who, woman: bool) -> Vec<Shape> {
    let l = faces::look(who);
    let dark = blend(l.skin, 0x9A4B4B, 0.3);
    let blush = blend(l.skin, 0xE2725B, 0.35);
    let mut v = vec![blob(0.34, [1.0, 1.02, 0.95], l.skin, O), blob(0.045, [1.0, 1.0, 0.9], dark, [0.0, -0.05, 0.335]), ball(0.06, l.skin, [-0.33, -0.02, 0.0]), ball(0.06, l.skin, [0.33, -0.02, 0.0])];
    v.extend([-0.19, 0.19].map(|x| blob(0.06, [1.0, 0.7, 0.3], blush, [x, -0.1, 0.265])));
    // Hair leaves the face free.
    let cap = |k: f32| blob(0.345, [k, 1.02, 0.98], l.hair, [0.0, 0.055, -0.055]);
    let fringe = |v: &mut Vec<Shape>| v.extend([(-0.17, 0.2), (0.0, 0.235), (0.17, 0.2)].map(|(x, y)| blob(0.13, [1.1, 0.62, 0.6], l.hair, [x, y, 0.22])));
    let long = |v: &mut Vec<Shape>, low: f32| v.extend([-0.27, 0.27].map(|x| blob(0.15, [0.75, low, 0.9], l.hair, [x, -0.16, -0.08])));
    v.push(cap(1.06));
    match who {
        Who::Otto => v.extend([
            blob(0.09, [1.35, 0.6, 0.7], l.hair, [-0.07, -0.12, 0.31]), blob(0.09, [1.35, 0.6, 0.7], l.hair, [0.07, -0.12, 0.31]),
            rod(0.35, 0.1, 0x2C3A5C, [0.0, 0.2, 0.0], Y), blob(0.4, [1.0, 0.36, 1.0], l.coat, [0.0, 0.29, 0.0]), blob(0.24, [1.0, 0.12, 0.7], INK, [0.0, 0.17, 0.3]), ball(0.045, BRASS, [0.0, 0.25, 0.37]),
        ]),
        Who::Stepan => v.extend([
            blob(0.2, [1.0, 0.95, 0.7], l.hair, [0.0, -0.26, 0.17]), blob(0.12, [0.8, 1.2, 0.8], l.hair, [-0.2, -0.17, 0.18]), blob(0.12, [0.8, 1.2, 0.8], l.hair, [0.2, -0.17, 0.18]),
            rod(0.35, 0.1, RED, [0.0, 0.2, 0.0], Y), blob(0.4, [1.0, 0.34, 1.0], l.coat, [0.0, 0.29, 0.0]), blob(0.24, [1.0, 0.12, 0.7], INK, [0.0, 0.17, 0.3]), ball(0.045, BRASS, [0.0, 0.25, 0.37]),
        ]),
        Who::Varga => {
            fringe(&mut v);
            v.push(ball(0.16, l.hair, [0.0, 0.4, -0.08]));
            v.extend([-0.12, 0.12].map(|x| torus(0.075, 0.013, 0x9A5470, [x, 0.02, 0.33], Z)));
        }
        Who::Nadia => {
            fringe(&mut v);
            long(&mut v, 1.7);
            v.extend([-0.12, 0.12].map(|x| torus(0.085, 0.015, CORAL, [x, 0.02, 0.33], Z)));
        }
        Who::Mira => {
            fringe(&mut v);
            for x in [-1.0, 1.0] {
                v.extend([ball(0.06, CORAL, [x * 0.33, 0.12, -0.04]), blob(0.12, [0.8, 1.5, 0.8], l.hair, [x * 0.42, 0.0, -0.05])]);
            }
        }
        Who::Leon => {
            for i in 0..11 {
                let a = i as f32 / 11.0 * TAU;
                v.push(ball(0.125, l.hair, [a.cos() * 0.27, 0.2 + (i % 2) as f32 * 0.04, a.sin() * 0.24 - 0.04]));
            }
            v.extend([ball(0.16, l.hair, [0.0, 0.32, -0.02]), blob(0.08, [1.2, 0.7, 0.6], l.hair, [0.0, -0.26, 0.25])]);
        }
        Who::Sam => {
            fringe(&mut v);
            v.extend([blob(0.375, [1.0, 0.72, 1.0], CORAL, [0.0, 0.14, -0.03]), blob(0.24, [1.0, 0.13, 0.9], 0xC4543F, [0.0, 0.18, 0.32]), ball(0.035, 0xC4543F, [0.0, 0.41, -0.03])]);
        }
        Who::Arun => {
            fringe(&mut v);
            v.push(tube(&[[-0.37, 0.0, 0.0], [-0.3, 0.29, 0.0], [0.0, 0.42, 0.0], [0.3, 0.29, 0.0], [0.37, 0.0, 0.0]], 0.03, MUSTARD));
            v.extend([-0.37, 0.37].map(|x| rod(0.11, 0.08, CORAL, [x, 0.0, 0.0], X)));
        }
        Who::Tashi => v.extend([blob(0.37, [1.0, 0.85, 1.0], TEAL, [0.0, 0.19, -0.03]), rod(0.392, 0.12, CREAM, [0.0, 0.215, -0.03], Y), ball(0.09, CREAM, [0.0, 0.53, -0.03])]),
        Who::Hana => {
            v.push(block(0.5, 0.15, 0.12, l.hair, [0.0, 0.2, 0.25]));
            long(&mut v, 1.35);
            v.extend((0..5).map(|i| { let a = i as f32 / 5.0 * TAU; ball(0.045, 0xF2AFBB, [0.3 + a.cos() * 0.055, 0.24 + a.sin() * 0.055, 0.16]) }));
            v.push(ball(0.03, MUSTARD, [0.31, 0.24, 0.2]));
        }
        Who::Rosa => {
            fringe(&mut v);
            v.extend([-0.3, 0.3].map(|x| tube(&[[x, 0.0, -0.05], [x * 1.1, -0.25, 0.05], [x * 0.85, -0.48, 0.17]], 0.055, l.hair)));
            v.extend([(-0.2, 0.33, 0xE86F8F), (0.0, 0.4, MUSTARD), (0.2, 0.33, 0xE86F8F)].into_iter().flat_map(|(x, y, c)| [blob(0.1, [1.0, 0.9, 0.7], c, [x, y, 0.12]), ball(0.035, WHITE, [x, y, 0.2])]));
        }
        Who::You => {
            fringe(&mut v);
            if woman { long(&mut v, 1.6) } else { v.push(blob(0.2, [1.4, 0.6, 1.0], l.hair, [0.04, 0.32, 0.06])) }
        }
    }
    v
}

fn blend(a: u32, b: u32, k: f32) -> u32 {
    crate::theme::blend(a, b, k)
}

impl Figure {
    pub fn new(gfx: &mut Gfx, who: Who, woman: bool) -> Figure {
        let l = faces::look(who);
        let mut add = |s: Vec<Shape>| upload(gfx, &Mesh::detailed(&s, 0.8));
        Figure {
            body: add(body(who)),
            head: add(head(who, woman)),
            eyes: add([-0.12, 0.12].map(|x| blob(0.042, [1.0, 1.35, 0.6], INK, [x, 0.0, 0.0])).into()),
            glad: add([-0.12, 0.12].map(|x| tube(&[[x - 0.05, -0.018, 0.0], [x - 0.025, 0.018, 0.01], [x, 0.03, 0.012], [x + 0.025, 0.018, 0.01], [x + 0.05, -0.018, 0.0]], 0.015, INK)).into()),
            brows: [-1.0, 1.0].map(|s| add(vec![tube(&[[s * 0.05, 0.0, -0.012], [0.0, 0.012, 0.0], [s * -0.045, 0.004, 0.01]], 0.015, blend(l.hair, INK, 0.35))])),
            brow: if who == Who::Tashi { 0.1 } else { 0.122 },
            // The moustache hides it.
            smile: if who == Who::Otto { vec![] } else { add(vec![tube(&[[-0.08, 0.013, -0.006], [-0.04, -0.006, 0.002], [0.0, -0.013, 0.004], [0.04, -0.006, 0.002], [0.08, 0.013, -0.006]], 0.014, blend(l.skin, 0x7A2E35, 0.75))]) },
            // Straight above and round below, like a laugh.
            mouth: add(vec![
                outline((0..=12).map(|i| glam::Vec2::from_angle(std::f32::consts::PI * (1.0 + i as f32 / 12.0)) * glam::vec2(0.072, 0.095) + glam::vec2(0.0, 0.035)).collect(), 0.03, 0x6E2A33, O),
                blob(0.034, [1.1, 0.6, 0.3], 0xE58A86, [0.0, -0.03, 0.012]),
            ]),
            arm: add(vec![tube(&[O, [0.0, -ARM * 0.5, 0.0], [0.0, -ARM, 0.0]], 0.075, l.coat), ball(0.076, l.coat, [0.0, -ARM, 0.0])]),
            hand: add(vec![tube(&[O, [0.0, -ARM * 0.45, 0.0], [0.0, -ARM * 0.8, 0.0]], 0.07, l.coat), ball(0.082, l.skin, [0.0, -ARM, 0.0]), blob(0.035, [0.8, 1.5, 0.8], l.skin, [0.0, -ARM - 0.02, 0.075])]),
            dot: add(vec![ball(0.05, WHITE, O).lit()]),
            beat: who as i32 as f32 * 0.37,
        }
    }

    pub fn release(self, gfx: &mut Gfx) {
        for (id, _) in [self.body, self.head, self.eyes, self.glad, self.smile, self.mouth, self.arm, self.hand, self.dot].into_iter().chain(self.brows).flatten() {
            gfx.remove(id);
        }
    }

    pub fn draws(&self, at: Mat4, p: Pose, out: &mut Vec<Draw>) {
        let a = &p.act;
        let step = p.time * 9.0;
        let hop = p.walk * step.sin().abs() * 0.09 + p.joy * (p.time * 7.0).sin().abs() * 0.12 + a.hop;
        let breath = 1.0 + 0.012 * (p.time * 2.2 + self.beat).sin();
        // The weight goes from one foot to the other.
        let rest = 0.018 * (p.time * 0.8 + self.beat * 3.0).sin();
        let m = at * Mat4::from_translation(Vec3::Y * hop) * Mat4::from_rotation_z(p.walk * step.sin() * 0.06 - a.lean - rest) * Mat4::from_rotation_x(a.bow) * Mat4::from_scale(vec3(1.0 / breath, breath, 1.0 / breath));
        let nod = p.talk * 0.05 * (p.time * 7.3).sin() - p.joy * 0.12 + a.head.x;
        let tilt = 0.04 * (p.time * 0.9 + self.beat).sin() + p.talk * 0.04 * (p.time * 3.1).sin() - a.head.z;
        let yaw = a.head.y + 0.05 * (p.time * 0.63 + self.beat * 2.0).sin();
        let head = m * Mat4::from_translation(Vec3::Y * HEAD) * Mat4::from_rotation_y(yaw) * Mat4::from_rotation_x(nod) * Mat4::from_rotation_z(tilt);
        let mut put = |mesh: &Pieces, m: Mat4| out.extend(mesh.iter().map(|&(id, pass)| { let mut d = Draw::new(id, m, pass); d.glow = f32::from(pass == Pass::Lit); d }));
        put(&self.body, m);
        put(&self.head, head);

        let on = |x: f32, y: f32, z: f32| head * Mat4::from_translation(vec3(x, y, z));
        if a.glad > 0.5 {
            put(&self.glad, on(0.0, 0.02, 0.33));
        } else {
            // Twice in a row now and then.
            let beat = (p.time * 0.29 + self.beat).fract();
            let blink = if beat < 0.035 || (0.07..0.1).contains(&beat) && (p.time * 0.145 + self.beat).fract() < 0.5 { 0.12 } else { 1.0 - a.glad };
            // Eyes jump from one thing to the next.
            let glance = ((p.time * 0.55 + self.beat * 5.0).floor() * 2.4).sin() * 0.25;
            let wide = 1.0 + a.wide * 0.32;
            put(&self.eyes, on((a.look[0] + glance) * 0.022, 0.02 + a.look[1] * 0.02, 0.315) * Mat4::from_scale(vec3(1.0 + a.wide * 0.05, blink * wide, 1.0)));
        }
        for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
            // Worried brows rise in the middle.
            let worry = (-a.brows).max(0.0) * if a.mood < -0.5 { 1.0 } else { -0.8 };
            put(&self.brows[i], on(side * 0.125, self.brow + a.brows.max(0.0) * if self.brow < 0.12 { 0.03 } else { 0.045 }, 0.317 - a.brows.max(0.0) * 0.012) * Mat4::from_rotation_z(-side * worry * 0.42));
        }
        let open = (a.open + p.talk * crate::acting::mouth(p.time + self.beat)).min(1.0);
        if open > 0.12 {
            put(&self.mouth, on(0.0, -0.172, 0.29) * Mat4::from_rotation_x(0.45) * Mat4::from_scale(vec3(1.0 + a.mood.max(0.0) * 0.25 - open * 0.15, 0.2 + open * 0.8, 1.0)));
        } else {
            let bend = 0.5 + a.mood.abs() * 1.1;
            // Upside down it is a sad one.
            let turn = if a.mood < -0.25 { Mat4::from_rotation_z(std::f32::consts::PI) } else { Mat4::IDENTITY };
            put(&self.smile, on(0.0, -0.165, 0.3) * turn * Mat4::from_scale(vec3(1.0 + a.mood.max(0.0) * 0.15, bend, 1.0)));
        }
        if a.think > 0.2 {
            for i in 0..3 {
                let k = ((p.time * 1.1).fract() * 4.0 - i as f32).clamp(0.0, 1.0) * a.think;
                if k > 0.0 {
                    let i = i as f32;
                    put(&self.dot, m * Mat4::from_translation(vec3(-0.4 - i * 0.1, HEAD + 0.34 + i * 0.1, 0.12)) * Mat4::from_scale(Vec3::splat(k * (0.55 + i * 0.3))));
                }
            }
        }

        for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
            let shoulder = vec3(side * 0.22, SHOULDER + a.shrug * 0.07, 0.0);
            let swing = p.walk * step.sin() * 0.22 * side;
            let mut to = vec3(side * 0.33, 0.45, 0.07 + swing);
            let wave = if side > 0.0 { p.wave } else { 0.0 };
            to = to.lerp(vec3(side * 0.22, 0.86, 0.45), p.reach);
            to = to.lerp(vec3(0.5 + 0.09 * (p.time * 11.0).sin(), 1.22, 0.16), wave.clamp(0.0, 1.0));
            to = to.lerp(vec3(side * 0.42, 1.26, 0.14), p.joy.clamp(0.0, 1.0));
            to = to.lerp(a.hands[i].0, a.hands[i].1);
            let (elbow, hand) = bend(shoulder, to, side);
            let bone = |from: Vec3, to: Vec3| m * Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::NEG_Y, (to - from).normalize_or(Vec3::NEG_Y)), from);
            put(&self.arm, bone(shoulder, elbow));
            put(&self.hand, bone(elbow, hand));
        }
    }
}

/// Where the elbow and the hand are when the hand wants to be at `to`. Elbows point outwards and down.
fn bend(from: Vec3, to: Vec3, side: f32) -> (Vec3, Vec3) {
    let way = to - from;
    let long = way.length().clamp(0.1, ARM * 1.98);
    let dir = way.normalize_or(Vec3::NEG_Y);
    let out = vec3(side * 0.9, -0.8, -0.35);
    let out = (out - dir * out.dot(dir)).normalize_or(Vec3::X * side);
    let half = long * 0.5;
    (from + dir * half + out * (ARM * ARM - half * half).max(0.0).sqrt(), from + dir * long)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arms_keep_their_length() {
        for to in [vec3(0.5, 1.4, 0.2), vec3(0.0, 0.7, 0.3), vec3(0.22, 0.8, 0.02), vec3(3.0, 0.0, 0.0)] {
            let from = vec3(0.22, SHOULDER, 0.0);
            let (e, h) = bend(from, to, 1.0);
            assert!((e.distance(from) - ARM).abs() < 1e-3 && (h.distance(e) - ARM).abs() < 1e-3, "{to}");
        }
    }
}
