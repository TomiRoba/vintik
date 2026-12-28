//! The house on wheels and the little planet it drives around: the film at the first start,
//! the choice of the hero before it, and the way from one chapter to the next.

use crate::bench::{upload, Bench, Cue, FOV};
use crate::gfx::{Draw, Gfx, Light, MeshId, Pass};
use crate::kit::*;
use crate::mesh::{Mesh, Vertex};
use crate::people::{Figure, Pose};
use crate::places;
use crate::story::Who;
use crate::theme::{blend, THEMES};
use glam::{vec3, Mat4, Vec3};
use std::f32::consts::{PI, TAU};

/// What the film tells, and when each part of it begins.
pub const LINES: [(f32, &str); 4] = [
    (0.0, "The world is big, and somewhere something always breaks."),
    (4.4, "So the tools moved into a house on wheels, and off we went."),
    (9.4, "Wherever the house stops, people bring the things they love."),
    (13.6, "Every thing gets a place on the shelf and a note that says what to do. And then we begin."),
];
/// Every text of this module, so that tests can look for missing translations.
pub const TEXTS: &[&str] = &[LINES[0].1, LINES[1].1, LINES[2].1, LINES[3].1, "Who is travelling?", "She", "He", "Off we go", "Next stop", "Begin", "What was that?"];

/// The film stays at its last picture from here on.
pub const FILM_END: f32 = 17.0;
pub const TRIP_END: f32 = 3.4;

/// The van stops, its hatch opens and people come.
const HALT: f32 = 10.2;
const HATCH: f32 = 10.6;
const GUESTS: [(Who, f32, f32); 3] = [(Who::Otto, -0.74, 11.2), (Who::Mira, -0.3, 11.7), (Who::Leon, 0.72, 12.1)];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ride {
    /// Both heroes stand in front of the van, how much each of them is chosen.
    Choice(f32),
    Film,
    /// From one place to another, numbers of chapters.
    Trip(usize, usize),
    /// Something breaks halfway, and later the rest of the way.
    Halt(usize, usize),
    Rest(usize, usize),
}

impl Ride {
    /// Between two chapters.
    pub fn drives(self) -> bool {
        matches!(self, Ride::Trip(..) | Ride::Halt(..) | Ride::Rest(..))
    }
}

/// The van stands from here on.
const STUCK: f32 = 1.7;

const R: f32 = 5.0;
const VAN: f32 = 0.62;
/// Between two places.
const STEP: f32 = TAU / 12.0;

fn smooth(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// Goes a little too far, then back.
fn spring(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.7 * k * k * k + 1.7 * k * k
}

// --- the sky ---------------------------------------------------------------

/// A backdrop with two colours that fills the picture.
#[derive(Default)]
pub struct Sky(Option<MeshId>);

impl Sky {
    pub fn forget(&mut self) {
        self.0 = None;
    }

    pub fn release(&mut self, gfx: &mut Gfx) {
        if let Some(id) = self.0.take() {
            gfx.remove(id);
        }
    }

    /// `far` is the distance from the eye, `horizon` the height where the lower colour begins, -1 to 1.
    pub fn draw(&mut self, gfx: &mut Gfx, view: Mat4, aspect: f32, far: f32, [top, low]: [u32; 2], horizon: f32) -> Draw {
        let h = (FOV.to_radians() * 0.5).tan() * far * 1.02;
        let w = h * aspect;
        let mut v = vec![];
        let rows: Vec<(f32, u32)> = (0..=6).map(|i| i as f32 / 6.0).map(|k| (horizon + (1.0 - horizon) * k, blend(low, top, k))).collect();
        let mut band = |(y0, c0): (f32, u32), (y1, c1): (f32, u32)| {
            for (x, y, c) in [(-w, y0, c0), (w, y0, c0), (w, y1, c1), (-w, y0, c0), (w, y1, c1), (-w, y1, c1)] {
                let [_, r, g, b] = c.to_be_bytes();
                v.push(Vertex { pos: [x, y * h, 0.0], nrm: [0, 0, 127, 0], col: [r, g, b, 255], uv: [x / far * 1.5, y * 0.6] });
            }
        };
        band((-1.0, low), (horizon, low));
        rows.windows(2).for_each(|r| band(r[0], r[1]));
        let id = *self.0.get_or_insert_with(|| gfx.add(&v));
        gfx.update(id, &v);
        let mut d = Draw::new(id, view.inverse() * Mat4::from_translation(vec3(0.0, 0.0, -far)), Pass::Lit);
        (d.glow, d.shadow) = (1.0, false);
        d
    }
}

/// The light outdoors, in the evening with the dark theme, and the sky that belongs to it.
pub fn daylight(dark: bool) -> Light {
    let mut l = Bench::light(&if dark { THEMES[2] } else { THEMES[0] });
    l.sun = vec3(-0.45, 0.75, 0.62).normalize();
    if dark {
        l.sun_color *= 0.6;
    }
    l
}

pub fn dusk([top, low]: [u32; 2], dark: bool) -> [u32; 2] {
    if dark { [blend(top, 0x1C2048, 0.78), blend(low, 0x6A4F80, 0.7)] } else { [top, low] }
}

// --- the van ---------------------------------------------------------------

/// It drives towards +X, the hatch is on the side of the eye. The origin is on the road.
fn van() -> Vec<Shape> {
    let mut v = vec![
        block(1.9, 0.44, 0.8, TEAL, [0.0, 0.44, 0.0]),
        block(1.78, 0.62, 0.76, CREAM, [-0.03, 0.92, 0.0]),
        block(1.92, 0.05, 0.83, WHITE, [0.0, 0.65, 0.0]),
        block(1.84, 0.12, 0.84, TEAL, [-0.03, 1.26, 0.0]),
        // Windscreen, front and bumpers.
        block(0.05, 0.36, 0.62, 0x8FBFD6, [0.855, 0.95, 0.0]),
        block(0.06, 0.08, 0.82, SILVER, [0.96, 0.27, 0.0]), block(0.06, 0.08, 0.82, SILVER, [-0.96, 0.27, 0.0]),
        rod(0.075, 0.05, 0xFFE7A0, [0.955, 0.48, 0.27], X).lit(), rod(0.075, 0.05, 0xFFE7A0, [0.955, 0.48, -0.27], X).lit(),
        rod(0.05, 0.04, CORAL, [-0.955, 0.48, 0.3], X),
        // The window of the driver, dark inside.
        block(0.4, 0.38, 0.03, 0x4F6E80, [0.6, 0.95, 0.375]), frame(0.46, 0.44, 0.05, 0.08, 0.04, WHITE, [0.6, 0.95, 0.385]),
        block(0.12, 0.03, 0.04, SILVER, [0.28, 0.52, 0.41]),
        // The workshop behind the hatch: warm light, a shelf and things on it.
        block(0.94, 0.5, 0.03, 0xFFD890, [-0.32, 0.93, 0.375]).lit(), frame(1.0, 0.56, 0.05, 0.05, 0.04, WHITE, [-0.32, 0.93, 0.385]),
        block(0.92, 0.03, 0.08, WOOD, [-0.32, 0.98, 0.41]), block(1.08, 0.05, 0.2, WOOD, [-0.32, 0.655, 0.46]),
        rod(0.06, 0.03, CORAL, [-0.62, 1.06, 0.42], Z), block(0.14, 0.12, 0.05, PLUM, [-0.42, 1.055, 0.42]), block(0.05, 0.15, 0.05, TEAL, [-0.27, 1.07, 0.42]), block(0.05, 0.13, 0.05, MUSTARD, [-0.21, 1.06, 0.42]), ball(0.06, NAVY, [-0.02, 1.05, 0.42]),
        // Luggage on the roof.
        block(0.5, 0.2, 0.42, WALNUT, [-0.45, 1.44, 0.0]), block(0.06, 0.22, 0.44, MUSTARD, [-0.58, 1.44, 0.0]), block(0.06, 0.22, 0.44, MUSTARD, [-0.32, 1.44, 0.0]), block(0.36, 0.15, 0.36, CORAL, [-0.45, 1.61, 0.0]),
        rod(0.1, 0.6, ROSE, [0.0, 1.42, 0.0], Z), rod(0.055, 0.62, CREAM, [0.0, 1.42, 0.0], Z),
        rod(0.05, 0.34, SILVER, [0.4, 1.46, -0.15], Y), cone(0.1, 0.03, 0.08, STEEL, [0.4, 1.66, -0.15], Y),
    ];
    // Arches above the wheels, and a flower box.
    v.extend([-0.56, 0.58].map(|x| rod(0.27, 0.84, 0x2F6E6B, [x, 0.3, 0.0], Z)));
    v.extend((0..4).map(|i| ball(0.045, [CORAL, MUSTARD, 0xE86F8F, WHITE][i], [0.46 + i as f32 * 0.09, 0.73, 0.44])));
    v.push(block(0.4, 0.07, 0.08, WALNUT, [0.6, 0.69, 0.43]));
    v
}

fn wheel(hub: u32) -> Vec<Shape> {
    let mut v = vec![rod(0.21, 0.88, INK, O, Z), rod(0.13, 0.9, hub, O, Z), rod(0.05, 0.92, SILVER, O, Z)];
    v.extend((0..5).map(|i| { let a = i as f32 / 5.0 * TAU; rod(0.022, 0.915, DARK, [a.cos() * 0.09, a.sin() * 0.09, 0.0], Z) }));
    v
}

/// The awning, hinged at its upper edge. Closed it covers the workshop.
fn hatch() -> Vec<Shape> {
    (0..6).map(|i| block(0.166, 0.52, 0.035, if i % 2 == 0 { CORAL } else { WHITE }, [-0.415 + i as f32 * 0.166, -0.26, 0.0])).collect()
}

fn planet() -> Vec<Shape> {
    let mut v = vec![ball(R, 0x8FB27C, O), hoop(R + 0.035, R - 0.4, 0.95, 0x8D8794, O, Z)];
    let spoke = |a: f32, r: f32| [a.sin() * r, a.cos() * r, 0.0];
    for (i, p) in places::ALL.iter().enumerate() {
        v.push(ball(4.0, p.ground, spoke(i as f32 * STEP, 1.05)));
    }
    // Lakes, hills and woods on the side of the eye, for the view from far away.
    for i in 0..46 {
        let (a, k) = (i as f32 * 2.4, ((i as f32 + 0.5) / 46.0).sqrt() * 0.86);
        let out = vec3(a.cos() * k, a.sin() * k, (1.0 - k * k).sqrt());
        let (x, y, z) = glam::Quat::from_rotation_arc(Vec3::Y, out).to_euler(glam::EulerRot::XYZ);
        let mut add = |s: Shape, high: f32| v.push(Shape { at: (out * (R + high)).into(), ..s }.turned(x.to_degrees(), y.to_degrees(), z.to_degrees()));
        match i % 6 {
            0 => add(blob(0.5 + (i % 4) as f32 * 0.12, [1.0, 0.1, 0.72], 0x7FB6CF, O), 0.0),
            1 => add(blob(0.55, [1.0, 0.5, 1.0], 0x7FA56E, O), -0.05),
            2 => add(cone(0.34, 0.03, 0.6, 0xA79CB0, O, Y), 0.2),
            3 => add(blob(0.8, [1.0, 0.1, 0.8], 0xE2CF9A, O), -0.02),
            _ => for (n, high) in [0.2, 0.42].into_iter().enumerate() {
                add(cone(0.24 - n as f32 * 0.07, 0.02, 0.36, if i % 2 == 0 { 0x4F8A5B } else { 0x6BA05C }, O, Y), high);
            },
        }
    }
    for i in 0..60 {
        let a = i as f32 / 60.0 * TAU;
        v.push(block(0.22, 0.012, 0.05, CREAM, spoke(a, R + 0.037)).turned(0.0, 0.0, -a.to_degrees()));
    }
    v
}

/// What a place looks like on the planet, and the way there from its middle.
fn on_planet(i: usize) -> Mat4 {
    Mat4::from_rotation_z(-(i as f32) * STEP) * Mat4::from_rotation_x(-0.29) * Mat4::from_translation(Vec3::Y * (R - 0.02)) * Mat4::from_scale(Vec3::splat(0.78))
}

enum Piece { Planet, Place(usize), Van, Wheel, Hatch, Cloud, Lamp }

#[derive(Default)]
pub struct Road {
    gpu: Vec<(Piece, Vec<(MeshId, Pass)>)>,
    heroes: Vec<Figure>,
    guests: Vec<Figure>,
    sky: Sky,
    /// Paint of the wheels, set it before `draw`.
    pub hub: Option<u32>,
}

/// How far the planet has turned, and how fast it does.
fn turned(ride: Ride, t: f32) -> (f32, f32) {
    match ride {
        Ride::Choice(_) => (0.0, 0.0),
        Ride::Film => {
            // Slows down towards the first stop.
            let left = (HALT - t).max(0.0);
            let speed = 0.42 * (left / 1.6).min(1.0);
            (-if left < 1.6 { 0.42 * left * left / 3.2 } else { 0.42 * (left - 0.8) }, speed)
        }
        Ride::Halt(a, b) => {
            let way = (b - a) as f32 * STEP;
            let k = (t / STUCK).clamp(0.0, 1.0);
            (a as f32 * STEP + way * 0.5 * (1.0 - (1.0 - k) * (1.0 - k)), way * (1.0 - k) / STUCK * 4.0)
        }
        Ride::Rest(a, b) => {
            let (all, speed) = turned(Ride::Trip(a, b), t);
            ((all + b as f32 * STEP) * 0.5, speed * 0.5)
        }
        Ride::Trip(a, b) => {
            let way = if b > a { b - a } else { b + 12 - a } as f32 * STEP;
            let k = (t / (TRIP_END - 0.5)).clamp(0.0, 1.0);
            (a as f32 * STEP + way * smooth(k), way * 6.0 * k * (1.0 - k) / (TRIP_END - 0.5))
        }
    }
}

/// Sounds between two moments.
pub fn cues(ride: Ride, old: f32, now: f32, out: &mut Vec<Cue>) {
    let passed = |t: f32| old < t && now >= t;
    match ride {
        Ride::Choice(_) => {}
        Ride::Film => {
            if passed(HATCH) {
                out.push(Cue::Tool);
            }
            if GUESTS.iter().any(|g| passed(g.2)) {
                out.push(Cue::Pick);
            }
            if passed(LINES[3].0 + 0.6) {
                out.push(Cue::Ready);
            }
        }
        Ride::Halt(..) => {
            if passed(STUCK - 0.75) || passed(STUCK - 0.4) {
                out.push(Cue::Scrap);
            }
            if passed(STUCK) {
                out.push(Cue::Refuse);
            }
        }
        Ride::Trip(..) | Ride::Rest(..) => if passed(TRIP_END - 0.6) { out.push(Cue::Snap) },
    }
}

/// Adds a piece and returns it for changes.
fn put<'a>(draws: &'a mut Vec<Draw>, mesh: &[(MeshId, Pass)], m: Mat4, glow: f32) -> impl Iterator<Item = &'a mut Draw> {
    let from = draws.len();
    draws.extend(mesh.iter().map(|&(id, pass)| Draw { glow: if pass == Pass::Lit { glow } else { 0.0 }, ..Draw::new(id, m, pass) }));
    draws[from..].iter_mut()
}

impl Road {
    fn load(&mut self, gfx: &mut Gfx) {
        let mut add = |p: Piece, s: Vec<Shape>, detail: f32| self.gpu.push((p, upload(gfx, &Mesh::detailed(&s, detail))));
        add(Piece::Planet, planet(), 1.0);
        (0..places::ALL.len()).for_each(|i| add(Piece::Place(i), (places::ALL[i].things)(), 0.45));
        add(Piece::Van, van(), 0.8);
        add(Piece::Wheel, wheel(self.hub.unwrap_or(CREAM)), 0.8);
        add(Piece::Hatch, hatch(), 0.6);
        add(Piece::Cloud, places::cloud(), 0.6);
        add(Piece::Lamp, vec![ball(0.1, 0xFFE28A, O).lit()], 0.6);
        self.heroes = [true, false].map(|w| Figure::new(gfx, Who::You, w)).into();
        self.guests = GUESTS.map(|g| Figure::new(gfx, g.0, false)).into();
    }

    pub fn release(&mut self, gfx: &mut Gfx) {
        self.gpu.drain(..).flat_map(|p| p.1).for_each(|m| gfx.remove(m.0));
        self.heroes.drain(..).chain(self.guests.drain(..)).for_each(|f| f.release(gfx));
        self.sky.release(gfx);
    }

    /// The meshes went away together with the surface.
    pub fn forget(&mut self) {
        *self = Road::default();
    }

    /// `t` seconds after the start of the ride.
    pub fn draw(&mut self, gfx: &mut Gfx, size: (i32, i32), dark: bool, woman: bool, ride: Ride, t: f32) {
        if self.gpu.is_empty() {
            self.load(gfx);
        }
        let aspect = size.0 as f32 / size.1 as f32;
        let (angle, speed) = turned(ride, t);
        // Where the eye looks, how much it sees and from how high.
        let top = R + 0.75;
        let (target, half, height) = match ride {
            Ride::Choice(_) => (vec3(0.0, R + 0.52, 0.4), 1.35, 0.14),
            Ride::Trip(..) | Ride::Halt(..) | Ride::Rest(..) => (vec3(0.0, top - 0.15, 0.0), 1.9 - 0.25 * smooth(t / TRIP_END), 0.2),
            Ride::Film => {
                let near = smooth((t - 3.4) / 2.2);
                let halt = smooth((t - HALT + 0.8) / 1.4);
                let last = smooth((t - LINES[3].0) / 1.6);
                let far = (vec3(0.0, 0.4, 0.0), 7.3 - 0.12 * t);
                let ride = (vec3(0.0, top - 0.1, 0.0), 1.95);
                let stop = (vec3(0.05, R + 0.62, 0.0), 1.3);
                let close = (vec3(-0.02, R + 0.56, 0.0), 1.08);
                let mix = |a: (Vec3, f32), b: (Vec3, f32), k: f32| (a.0.lerp(b.0, k), a.1 + (b.1 - a.1) * k);
                let (c, h) = mix(mix(mix(far, ride, near), stop, halt), close, last);
                (c, h, 0.34 - 0.2 * halt)
            }
        };
        // Held sideways the words cover the lower half.
        let (target, half) = if aspect > 1.3 && !ride.drives() { {
            let near = if ride == Ride::Film { 0.3 + 0.7 * smooth((t - 3.4) / 2.2) } else { 1.0 };
            (target - Vec3::Y * half * 0.62 * near, half * (1.1 + 0.32 * near))
        } } else { (target, half) };
        let dist = half / ((FOV.to_radians() * 0.5).tan() * aspect.clamp(0.5, 1.0));
        let eye = target + vec3(0.0, height, 1.0).normalize() * dist;
        let view = Mat4::look_at_rh(eye, target, Vec3::Y);
        let vp = Mat4::perspective_rh_gl(FOV.to_radians(), aspect, dist * 0.2, dist + 34.0) * view;

        // The sky of the place below, or of the next one a little already.
        let at = (angle / STEP).rem_euclid(12.0);
        let (i, k) = (at as usize % 12, at.fract());
        let sky = [0, 1].map(|s| blend(places::ALL[i].sky[s], places::ALL[(i + 1) % 12].sky[s], smooth(k)));
        let mut draws = vec![self.sky.draw(gfx, view, aspect, dist + 24.0, dusk(sky, dark), -0.5)];

        let world = Mat4::from_rotation_z(angle);
        // It jerks before it stops.
        let jerk = if matches!(ride, Ride::Halt(..)) && (STUCK - 0.8..STUCK + 0.15).contains(&t) { 0.055 } else { 0.0 };
        let shake = speed.min(1.0) * 0.022 + jerk;
        let van = Mat4::from_translation(vec3(0.0, R + 0.035 + shake * (t * 17.0).sin().abs(), 0.0)) * Mat4::from_rotation_z(shake * 0.6 * (t * 8.3).sin()) * Mat4::from_scale(Vec3::splat(VAN));
        let open = match ride { Ride::Film => spring((t - HATCH) / 0.55), Ride::Choice(_) => 1.0, _ => 0.0 };
        for (piece, mesh) in &self.gpu {
            match piece {
                Piece::Planet => put(&mut draws, mesh, world, 0.0).for_each(drop),
                Piece::Place(i) => {
                    // The ones on the far side are hidden by the planet.
                    let m = world * on_planet(*i);
                    if half > 3.0 || m.transform_point3(Vec3::ZERO).y > 1.0 {
                        put(&mut draws, mesh, m, 1.0).for_each(drop);
                    }
                }
                Piece::Van => put(&mut draws, mesh, van, 0.95).for_each(drop),
                Piece::Wheel => for x in [-0.56, 0.58] {
                    put(&mut draws, mesh, van * Mat4::from_translation(vec3(x, 0.21, 0.0)) * Mat4::from_rotation_z(-angle * R / (0.21 * VAN)), 0.0).for_each(drop);
                },
                Piece::Hatch => put(&mut draws, mesh, van * Mat4::from_translation(vec3(-0.32, 1.19, 0.42)) * Mat4::from_rotation_x(-1.25 * open), 0.0).for_each(drop),
                Piece::Cloud => for i in 0..9 {
                    let a = i as f32 * 0.698 + angle * 0.55 + t * 0.012;
                    let r = R + 2.0 + (i % 3) as f32 * 0.45;
                    let p = vec3(-a.sin() * r, a.cos() * r, if i % 2 == 0 { -2.2 } else { -3.0 });
                    put(&mut draws, mesh, Mat4::from_translation(p) * Mat4::from_rotation_z(a) * Mat4::from_scale(Vec3::splat(0.75 + (i % 4) as f32 * 0.16)), 0.0).for_each(|d| d.shadow = false);
                },
                Piece::Lamp => {
                    if matches!(ride, Ride::Halt(..)) && t > STUCK - 0.8 {
                        // Dark clouds from the front of it.
                        for i in 0..6 {
                            let k = ((t - STUCK + 0.8) * 0.6 - i as f32 * 0.16).max(0.0).fract();
                            let p = van * vec3(0.95 + 0.1 * (i as f32 * 2.1).sin() - k * 0.35, 0.6 + k * 1.1, 0.25).extend(1.0);
                            let size = 1.5 * (k * std::f32::consts::PI).sin().max(0.0).sqrt();
                            put(&mut draws, mesh, Mat4::from_translation(p.truncate()) * Mat4::from_scale(Vec3::splat(size)), 1.0).for_each(|d| {
                                (d.pass, d.shadow) = (Pass::Solid, false);
                                d.tint = glam::vec4(0.36, 0.42, 0.75, 1.0);
                            });
                        }
                    }
                    if let Ride::Film = ride {
                        // Smoke of the kettle rises from the chimney.
                        for i in 0..4 {
                            let k = (t * 0.5 + i as f32 * 0.25).fract();
                            let p = van * vec3(0.4 - speed * 1.6 * k, 1.75 + k * 0.7, -0.15).extend(1.0);
                            put(&mut draws, mesh, Mat4::from_translation(p.truncate()) * Mat4::from_scale(Vec3::splat(0.35 + 0.7 * k)), 1.0).for_each(|d| {
                                (d.pass, d.shadow) = (Pass::Glass, false);
                                d.tint = glam::vec4(1.0, 1.1, 1.5, 0.5 * (1.0 - k));
                            });
                        }
                    }
                }
            }
        }
        let stand = |x: f32, z: f32, turn: f32, k: f32| Mat4::from_translation(vec3(x, (R * R - z * z).sqrt() + if z.abs() < 0.47 { 0.035 } else { 0.0 }, z)) * Mat4::from_rotation_y(turn) * Mat4::from_scale(Vec3::splat(k));
        match ride {
            Ride::Choice(k) => {
                for (i, f) in self.heroes.iter().enumerate() {
                    let on = if i == 0 { 1.0 - k } else { k };
                    let pose = Pose { time: t, wave: on.clamp(0.0, 1.0), joy: (on * PI).sin().max(0.0) * 0.5, ..Pose::default() };
                    f.draws(stand([-0.36, 0.36][i], 0.75 + 0.12 * on, 0.0, 0.46 + 0.12 * on), pose, &mut draws);
                }
            }
            _ => {
                // The hero looks out of the window of the driver, and later stands behind the counter.
                let work = if ride == Ride::Film { smooth((t - HATCH - 0.3) / 0.5) } else { 0.0 };
                let hero = &self.heroes[usize::from(!woman)];
                let bob = (t * 1.7).sin() * 0.02;
                let front = van * Mat4::from_translation(vec3(0.58, 0.92 - 0.62 - work * 0.8 + bob, 0.33)) * Mat4::from_rotation_y(0.5) * Mat4::from_scale(Vec3::splat(0.47));
                if work < 1.0 {
                    hero.draws(front, Pose { time: t, ..Pose::default() }, &mut draws);
                }
                if work > 0.0 {
                    let m = van * Mat4::from_translation(vec3(-0.12, 0.28 - 0.62 * (1.0 - spring(work)), 0.36)) * Mat4::from_scale(Vec3::splat(0.47));
                    hero.draws(m, Pose { time: t, wave: smooth((t - 12.6) / 0.4) * (1.0 - smooth((t - 15.6) / 0.4)), ..Pose::default() }, &mut draws);
                }
                if ride == Ride::Film {
                    for (f, (who, x, from)) in self.guests.iter().zip(GUESTS) {
                        let k = (t - from) / 1.1;
                        if k <= 0.0 {
                            continue;
                        }
                        let far = x.signum() * 1.5 * (1.0 - smooth(k));
                        // Sideways first, then towards the counter.
                        let turn = -x.signum() * (1.3 + 0.6 * smooth((k - 1.0) * 3.0));
                        let size = if who == Who::Mira { 0.36 } else { 0.44 };
                        let pose = Pose { time: t + x, walk: 1.0 - smooth((k - 0.8) * 5.0), joy: 0.35 * smooth((k - 1.4) * 2.0), ..Pose::default() };
                        f.draws(stand(x + far, 0.62, turn, size), pose, &mut draws);
                    }
                }
            }
        }
        gfx.scene(size, vp, eye, &daylight(dark), None, &draws, vec3(0.0, R + 0.4, 0.0), 4.2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_van_ends_where_the_story_begins() {
        assert_eq!(turned(Ride::Film, HALT).0, 0.0);
        assert_eq!(turned(Ride::Trip(3, 4), TRIP_END).0, 4.0 * STEP);
        // A break on the way: the rest begins where it stopped.
        assert!((turned(Ride::Halt(3, 4), TRIP_END).0 - turned(Ride::Rest(3, 4), 0.0).0).abs() < 1e-5);
        assert!((turned(Ride::Rest(3, 4), TRIP_END).0 - 4.0 * STEP).abs() < 1e-5);
        assert!((turned(Ride::Trip(11, 0), TRIP_END).0 - TAU).abs() < 1e-4);
        // It never drives backwards or jumps.
        let all: Vec<f32> = (0..700).map(|i| turned(Ride::Film, i as f32 * 0.02).0).collect();
        assert!(all.windows(2).all(|w| (0.0..0.02).contains(&(w[1] - w[0]))));
    }

    #[test]
    fn there_is_time_to_read_every_line() {
        let ends = LINES[1..].iter().map(|l| l.0).chain([FILM_END + 1.0]);
        for ((from, text), to) in LINES.iter().zip(ends) {
            assert!(to - from > text.len() as f32 / 21.0, "{text}");
        }
    }
}
