//! What plays when the game starts: a little machine is put together, and the screw of the logo makes it run.

use crate::bench::{upload, Bench, Cue, FOV, TO_EYE};
use crate::gfx::{Draw, Gfx, MeshId, Pass};
use crate::kit::*;
use crate::mesh::Mesh;
use crate::rack;
use crate::theme::Theme;
use glam::{vec3, Mat4, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

/// Seconds until the wheels, the bridge above them and the screw have landed.
const WHEELS: [f32; 3] = [0.34, 0.44, 0.54];
const BRIDGE: f32 = 0.78;
const LANDS: f32 = 1.12;
/// The screwdriver works between these.
const START: f32 = 1.36;
pub const DONE: f32 = 2.5;
/// The title follows.
pub const END: f32 = 3.7;

/// Twists of the hand, and turns of the screw in all of them.
const TWISTS: f32 = 3.0;
const TURNS: f32 = 4.0;
/// The screw sinks by this with every turn, exactly as its thread says.
const PITCH: f32 = 0.2;
const DEPTH: f32 = TURNS * PITCH;

/// Upper side of the bridge, where the head of the screw rests.
const SEAT: f32 = 1.36;
const DECK: f32 = 0.92;
/// Teeth, distance and direction of every wheel from the screw. Neighbours touch.
const TRAIN: [(usize, f32, f32, u32); 3] = [(22, 1.16, 195.0, BRASS), (14, 0.95, 129.7, SILVER), (18, 1.05, 68.3, CORAL)];
/// Size of the head compared to the one of the icon.
const HEAD: f32 = 0.52;

enum Piece { Base, Wheel(usize), Bridge, Screw, Head, Driver, Lamp, Halo, Needle }

#[derive(Default)]
pub struct Intro {
    gpu: Vec<(Piece, Vec<(MeshId, Pass)>)>,
}

fn smooth(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// A point on the deck, `a` in degrees, as seen from above.
fn spot(d: f32, a: f32, y: f32) -> V3 {
    let p = Vec2::from_angle(a.to_radians()) * d;
    [p.x, y, -p.y]
}

const LAMP: V3 = [1.3, DECK, 0.12];
const DIAL: V3 = [0.36, DECK, 1.12];

fn base() -> Vec<Shape> {
    let slab = |w: f32, h: f32, d: f32, round: f32, color: u32, y: f32| plate(w, h, d, round, color, [0.0, y, 0.0]).drill(0.0, 0.0, 0.34).along(Y);
    let mut v = vec![
        slab(4.3, 3.7, 0.2, 0.6, WALNUT, 0.16),
        slab(4.05, 3.45, 0.62, 0.5, TEAL, 0.55),
        slab(3.7, 3.1, 0.06, 0.4, CREAM, DECK - 0.03),
        // The hole for the screw goes deep into the machine.
        hoop(0.36, 0.28, 0.8, DARK, [0.0, 0.5, 0.0], Y),
        rod(0.3, 0.06, INK, [0.0, 0.1, 0.0], Y),
        hoop(0.4, 0.28, 0.24, BRASS, [0.0, DECK + 0.12, 0.0], Y),
        rod(0.27, 0.1, BRASS, [LAMP[0], DECK + 0.05, LAMP[2]], Y),
        rod(0.19, 0.14, STEEL, [LAMP[0], DECK + 0.12, LAMP[2]], Y),
        rod(0.4, 0.1, NAVY, [DIAL[0], DECK + 0.05, DIAL[2]], Y),
        rod(0.33, 0.02, WHITE, [DIAL[0], DECK + 0.11, DIAL[2]], Y),
        // The wire of the lamp.
        tube(&[[LAMP[0], DECK + 0.03, LAMP[2] + 0.2], [1.35, DECK + 0.03, 0.7], [1.1, DECK + 0.03, 1.1], [0.7, DECK + 0.03, 1.12]], 0.03, CORAL),
    ];
    for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        v.push(rod(0.24, 0.1, INK, [x * 1.7, 0.05, z * 1.4], Y));
        let at = [x * 1.62, DECK + 0.02, z * 1.32];
        v.push(rod(0.1, 0.06, STEEL, at, Y));
        v.push(block(0.14, 0.02, 0.03, DARK, [at[0], at[1] + 0.03, at[2]]).turned(0.0, 40.0 * x * z, 0.0));
    }
    for i in 0..5 {
        let a = 210.0 - i as f32 * 60.0;
        let p = spot(0.27, a, 0.0);
        v.push(block(0.07, 0.02, 0.025, if i == 4 { CORAL } else { NAVY }, [DIAL[0] + p[0], DECK + 0.125, DIAL[2] + p[2]]).turned(0.0, a, 0.0));
    }
    // Pins on which the wheels turn.
    v.extend(TRAIN.iter().map(|w| rod(0.07, 0.36, STEEL, spot(w.1, w.2, DECK + 0.18), Y)));
    v
}

fn wheel(i: usize) -> Vec<Shape> {
    let (teeth, _, _, color) = TRAIN[i];
    let r = pitch_radius(teeth) + 0.045;
    let mut v = vec![gear(r, teeth, 0.12, color, O, Y), hoop(r * 0.74, r * 0.62, 0.15, WHITE, O, Y), rod(0.15, 0.18, DARK, O, Y)];
    // Marks make the turning easy to see.
    v.extend((0..4).map(|k| rod(r * 0.13, 0.135, INK, spot(r * 0.44, 45.0 + k as f32 * 90.0, 0.0), Y)));
    v
}

fn pitch_radius(teeth: usize) -> f32 {
    teeth as f32 * 0.032
}

/// The origin is the hole at the height where the screw rests.
fn bridge() -> Vec<Shape> {
    let mut v = vec![hoop(0.56, 0.35, 0.14, BRASS, [0.0, -0.07, 0.0], Y), hoop(0.5, 0.36, 0.16, MUSTARD, [0.0, -0.07, 0.0], Y)];
    for (_, d, a, _) in TRAIN {
        v.push(plate(d - 0.3, 0.26, 0.09, 0.12, BRASS, spot((d + 0.56) * 0.5, a, -0.075)).along(Y).turned(0.0, a, 0.0));
        v.push(rod(0.19, 0.11, BRASS, spot(d, a, -0.07), Y));
        v.push(rod(0.1, 0.13, CORAL, spot(d, a, -0.06), Y));
        v.push(rod(0.05, 0.145, SILVER, spot(d, a, -0.06), Y));
    }
    v
}

/// Shaft with a true thread, below the origin.
fn screw_shaft() -> Vec<Shape> {
    let n = 60;
    let thread: Vec<V3> = (0..=n)
        .map(|i| {
            let k = i as f32 / n as f32;
            let r = 0.215 * (1.0 - smooth((k - 0.88) / 0.12) * 0.45);
            // Clockwise on the way down, so turning it clockwise pulls it in.
            spot(r, -k * 5.0 * 360.0, -0.06 - k * 5.0 * PITCH)
        })
        .collect();
    vec![rod(0.2, 0.96, STEEL, [0.0, -0.48, 0.0], Y), cone(0.07, 0.2, 0.18, STEEL, [0.0, -1.05, 0.0], Y), tube(&thread, 0.045, SILVER)]
}

/// The origin is the bottom of the cross in the head.
fn driver() -> Vec<Shape> {
    let mut v = vec![
        block(0.36, 0.26, 0.09, STEEL, [0.0, 0.1, 0.0]), block(0.09, 0.26, 0.36, STEEL, [0.0, 0.1, 0.0]),
        cone(0.17, 0.12, 0.2, STEEL, [0.0, 0.3, 0.0], Y),
        rod(0.12, 1.7, SILVER, [0.0, 1.2, 0.0], Y),
        cone(0.17, 0.27, 0.2, BRASS, [0.0, 2.05, 0.0], Y),
        rod(0.35, 1.5, CORAL, [0.0, 2.88, 0.0], Y), rod(0.38, 0.14, CREAM, [0.0, 2.35, 0.0], Y),
        blob(0.34, [1.0, 0.45, 1.0], CORAL, [0.0, 3.6, 0.0]),
    ];
    v.extend((0..8).map(|i| rod(0.055, 1.0, RED, spot(0.34, i as f32 * 45.0, 2.98), Y)));
    v
}

fn needle() -> Vec<Shape> {
    vec![block(0.3, 0.02, 0.035, CORAL, [0.12, 0.0, 0.0]), rod(0.05, 0.05, DARK, O, Y)]
}

/// How far the screw is in: turns done so far.
fn turned(t: f32) -> f32 {
    let k = ((t - START) / (DONE - START)).clamp(0.0, 1.0) * TWISTS;
    // The hand rests for a moment between the twists.
    (k.floor() + smooth((k.fract()) / 0.82)) / TWISTS * TURNS
}

/// Height above the resting place of something that lands at `land` and bounces once.
fn drop(t: f32, land: f32, time: f32, from: f32) -> f32 {
    if t < land {
        let k = ((land - t) / time).min(1.0);
        return from * (1.0 - (1.0 - k) * (1.0 - k));
    }
    let k = ((t - land) / 0.16).min(1.0);
    0.09 * 4.0 * k * (1.0 - k)
}

/// Angle of the first wheel: the machine speeds up once the screw is tight.
fn running(t: f32) -> f32 {
    let t = (t - DONE).max(0.0);
    let ramp = 0.5;
    1.9 * if t < ramp { t * t / (2.0 * ramp) } else { t - ramp * 0.5 }
}

/// Angles of all wheels, so that teeth always meet gaps.
fn wheels(first: f32) -> [f32; 3] {
    let mut a = [first; 3];
    for i in 1..3 {
        let at = |k: usize| Vec2::from_angle(TRAIN[k].2.to_radians()) * TRAIN[k].1;
        let dir = (at(i) - at(i - 1)).to_angle();
        let (n, m) = (TRAIN[i - 1].0 as f32, TRAIN[i].0 as f32);
        // The middle of a tooth is at 0.71 of a step, the middle of a gap at 0.21.
        let ahead = (dir - a[i - 1]) * n / TAU - 0.71;
        a[i] = dir + PI - TAU / m * (0.21 - ahead);
    }
    a
}

/// Sounds between two moments.
pub fn cues(old: f32, now: f32, out: &mut Vec<Cue>) {
    let passed = |t: f32| old < t && now >= t;
    if WHEELS.into_iter().any(passed) {
        out.push(Cue::Ratchet(0.2));
    }
    if passed(BRIDGE) {
        out.push(Cue::Snap);
    }
    if passed(LANDS) {
        out.push(Cue::Drop);
    }
    // A click for every quarter of a turn.
    let (a, b) = (turned(old), turned(now));
    if (a * 4.0).floor() < (b * 4.0).floor() && b < TURNS {
        out.push(Cue::Ratchet(b / TURNS));
    }
    if passed(DONE) {
        out.push(Cue::ScrewIn);
    }
    if passed(DONE + 0.2) {
        out.push(Cue::Ready);
    }
}

impl Intro {
    fn load(&mut self, gfx: &mut Gfx) {
        let mut add = |p: Piece, s: Vec<Shape>| self.gpu.push((p, upload(gfx, &Mesh::build(&s))));
        add(Piece::Base, base());
        (0..3).for_each(|i| add(Piece::Wheel(i), wheel(i)));
        add(Piece::Bridge, bridge());
        add(Piece::Screw, screw_shaft());
        add(Piece::Head, rack::logo_head(&|y| [0.0, y, 0.0], O, CREAM, WHITE, NAVY));
        add(Piece::Driver, driver());
        add(Piece::Lamp, vec![blob(0.25, [1.0, 1.15, 1.0], 0xFFD98A, [0.0, 0.4, 0.0]).lit()]);
        add(Piece::Halo, [0.33, 0.42, 0.53].map(|r| ball(r, 0xFFE08A, [0.0, 0.4, 0.0]).glass(0.2)).into());
        add(Piece::Needle, needle());
    }

    pub fn release(&mut self, gfx: &mut Gfx) {
        self.gpu.drain(..).flat_map(|p| p.1).for_each(|m| gfx.remove(m.0));
    }

    /// The meshes went away together with the surface.
    pub fn forget(&mut self) {
        self.gpu.clear();
    }

    /// `t` seconds after the start of the game.
    pub fn draw(&mut self, gfx: &mut Gfx, theme: &Theme, table: Option<MeshId>, size: (i32, i32), t: f32) {
        if self.gpu.is_empty() {
            self.load(gfx);
        }
        let aspect = size.0 as f32 / size.1 as f32;
        // Close to the screw while it goes in, then back to show all of the machine.
        let close = smooth((t - 0.75) / 0.6) * (1.0 - smooth((t - DONE + 0.05) / 0.75));
        let half = 2.75 - 0.75 * close;
        let dist = half / ((FOV.to_radians() * 0.5).tan() * aspect.min(1.0));
        let target = vec3(0.0, 0.8 + 0.5 * close, 0.0) - Vec3::Y * (1.0 - close) * if aspect < 1.0 { 0.65 } else { 0.75 };
        let dir = TO_EYE.lerp(vec3(0.0, 0.66, 0.75), close).normalize();
        let eye = target + dir * dist;
        let vp = Mat4::perspective_rh_gl(FOV.to_radians(), aspect, dist * 0.3, dist * 2.5) * Mat4::look_at_rh(eye, target, Vec3::Y);

        // The last twist presses everything together a little.
        let hit = (t - DONE).max(0.0);
        let thump = if hit > 0.0 { 0.035 * (-hit * 9.0).exp() * (hit * 34.0).sin() } else { 0.0 };
        let world = Mat4::from_rotation_y(0.2 - 0.12 * close) * Mat4::from_scale(vec3(1.0 + thump * 0.5, 1.0 - thump, 1.0 + thump * 0.5));
        let turns = turned(t);
        let fly = ((LANDS - t) / 0.36).clamp(0.0, 1.0);
        let spin = Mat4::from_rotation_y(-turns * TAU - fly * 3.0 + 0.5);
        let height = SEAT + DEPTH - turns * PITCH + drop(t, LANDS, 0.36, 7.0);
        let angles = wheels(running(t));
        let power = smooth((t - DONE - 0.12) / 0.4);
        let mut draws = vec![];
        for (piece, mesh) in &self.gpu {
            let up = |y: f32| Mat4::from_translation(Vec3::Y * y);
            let (mut glow, mut seen) = (0.0, 1.0);
            let m = match piece {
                Piece::Base => Mat4::IDENTITY,
                Piece::Wheel(i) => {
                    let w = TRAIN[*i];
                    let y = DECK + 0.13 + drop(t, WHEELS[*i], 0.32, 7.0);
                    Mat4::from_translation(spot(w.1, w.2, y).into()) * Mat4::from_rotation_y(angles[*i])
                }
                Piece::Bridge => up(SEAT + drop(t, BRIDGE, 0.32, 7.0)),
                Piece::Screw => up(height) * spin,
                Piece::Head => {
                    glow = if hit > 0.0 { 0.45 * (-hit * 5.0).exp() } else { 0.0 };
                    up(height - 1.55 * HEAD) * spin * Mat4::from_scale(Vec3::splat(HEAD))
                }
                Piece::Driver => {
                    let away = 1.0 - smooth((t - LANDS - 0.02) / (START - LANDS - 0.04)) + smooth((t - DONE - 0.06) / 0.4);
                    if away >= 1.0 {
                        continue;
                    }
                    // It comes from the side and straightens up above the screw.
                    let side = Mat4::from_translation(vec3(2.6, 6.0, 0.0) * away) * Mat4::from_rotation_z(-0.7 * away);
                    up(height + (2.1 - 1.55) * HEAD - 0.05) * side * spin
                }
                Piece::Lamp => {
                    glow = power;
                    Mat4::from_translation(LAMP.into())
                }
                Piece::Halo => {
                    if power == 0.0 {
                        continue;
                    }
                    (glow, seen) = (0.6, power);
                    Mat4::from_translation(LAMP.into())
                }
                Piece::Needle => {
                    let shake = if power >= 1.0 { (t * 23.0).sin() * 0.03 } else { 0.0 };
                    let a = 210.0f32.to_radians() - power * 3.6 + shake;
                    Mat4::from_translation(Vec3::from(DIAL) + Vec3::Y * 0.15) * Mat4::from_rotation_y(a)
                }
            };
            for &(id, pass) in mesh {
                let mut d = Draw::new(id, world * m, pass);
                d.glow = glow;
                d.tint.w = seen;
                draws.push(d);
            }
        }
        gfx.scene(size, vp, eye, &Bench::light(theme), table, &draws, vec3(0.0, 1.0, 0.0), 5.5);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbours_touch_and_run_against_each_other() {
        let at = |k: usize| Vec2::from_angle(TRAIN[k].2.to_radians()) * TRAIN[k].1;
        let (a, b) = (wheels(0.0), wheels(0.1));
        for i in 1..3 {
            let gap = at(i).distance(at(i - 1)) - pitch_radius(TRAIN[i].0) - pitch_radius(TRAIN[i - 1].0);
            assert!(gap.abs() < 0.01, "{gap}");
            assert!((b[i] - a[i]) * (b[i - 1] - a[i - 1]) < 0.0);
        }
    }

    #[test]
    fn the_screw_only_ever_goes_deeper() {
        let all: Vec<f32> = (0..400).map(|i| turned(i as f32 * 0.01)).collect();
        assert!(all.windows(2).all(|w| w[1] >= w[0]));
        assert_eq!((all[0], all[399]), (0.0, TURNS));
    }
}
