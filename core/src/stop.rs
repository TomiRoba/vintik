//! The window of the van from inside: a customer comes to the counter, tells what is broken,
//! and the thing goes onto the shelf. Later the customer takes it back.

use crate::acting::{self, Act};
use crate::bench::{upload, Cue, FOV};
use crate::gfx::{Draw, Gfx, MeshId, Pass};
use crate::gifts;
use crate::keep::Keep;
use crate::kit::*;
use crate::levels;
use crate::mesh::Mesh;
use crate::people::{Figure, Pose, HEAD};
use crate::places;
use crate::road::{daylight, dusk, Sky};
use crate::room::Thing;
use crate::story::{Meeting, Who, LETTERS};
use glam::{vec2, vec3, Mat4, Vec2, Vec3};

/// Seconds after which the customer stands at the counter and has put the thing onto it.
const HERE: f32 = 1.25;
const PUT: f32 = 1.9;
/// The street outside.
const STREET: f32 = -1.05;
/// Where the thing stands: on the counter and on the shelf.
const COUNTER: Vec3 = vec3(0.62, 0.0, 0.12);
const SHELF: Vec3 = vec3(0.3, 3.1, -0.12);

fn smooth(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

#[derive(Default)]
pub struct Stop {
    meet: Meeting,
    outro: bool,
    /// Nobody comes: the van is being decorated.
    furnish: bool,
    /// Chapters that are over; as many postcards hang at the counter.
    pub chapter: usize,
    time: f32,
    /// Seconds since the thing went to the shelf, or away with its owner.
    done: Option<f32>,
    /// Who is speaking, the name of the line, its length, and for how long it goes on already.
    line: Option<(Who, String, f32, f32)>,
    acts: Vec<Act>,
    /// Where everybody is on the screen, in pixels: above the head, and beside the cheek.
    heads: Vec<(Who, [Vec2; 2])>,
    /// Where the places for presents are on the screen, in pixels.
    pub spots: Vec<Vec2>,
    presents: Vec<(usize, Vec<(MeshId, Pass)>)>,
    /// What `presents` was built for.
    placed: Option<std::collections::BTreeMap<usize, String>>,
    guests: Vec<(Who, Figure)>,
    thing: Option<Thing>,
    van: Vec<(MeshId, Pass)>,
    street: Vec<(MeshId, Pass)>,
    cloud: Vec<(MeshId, Pass)>,
    sky: Sky,
}

/// Everybody but the hero who talks in this part of the chapter.
fn guests(meet: &Meeting, outro: bool) -> Vec<Who> {
    let mut all = vec![];
    for (who, _) in meet.lines(outro) {
        if *who != Who::You && !all.contains(who) {
            all.push(*who);
        }
    }
    all
}

/// The wall with the window, the counter and the shelf.
fn van() -> Vec<Shape> {
    let mut v = vec![
        plate(18.0, 14.0, 0.2, 0.0, CREAM, [0.0, 1.5, -0.6]).cut(0.0, -0.25, 3.3, 2.7),
        frame(3.5, 2.9, 0.34, 0.16, 0.13, WOOD, [0.0, 1.25, -0.5]),
        // Counter and cupboards.
        block(18.0, 0.13, 1.2, 0xBE8157, [0.0, -0.065, 0.1]), block(18.0, 0.05, 0.06, WALNUT, [0.0, -0.09, 0.7]), block(18.0, 3.4, 0.2, TEAL, [0.0, -1.85, 0.5]),
        // The shelf.
        block(3.5, 0.1, 0.8, 0xBE8157, [0.0, 3.05, -0.15]), block(3.5, 0.03, 0.05, 0xD79E72, [0.0, 3.08, 0.26]),
        // Another shelf for presents.
        block(3.5, 0.08, 0.72, 0xBE8157, [0.0, 4.32, -0.18]), block(3.5, 0.03, 0.05, 0xD79E72, [0.0, 4.34, 0.19]),
        // A bell on the counter.
        rod(0.2, 0.05, WALNUT, [-1.42, 0.03, 0.25], Y), blob(0.17, [1.0, 0.8, 1.0], BRASS, [-1.42, 0.08, 0.25]), ball(0.04, BRASS, [-1.42, 0.24, 0.25]),
        // On the shelf: books, a teapot and a plant.
        block(0.13, 0.62, 0.42, CORAL, [-1.55, 3.41, -0.1]), block(0.12, 0.54, 0.42, NAVY, [-1.41, 3.37, -0.1]), block(0.15, 0.58, 0.42, MUSTARD, [-1.26, 3.39, -0.1]),
        blob(0.26, [1.0, 0.85, 1.0], 0xD98A8A, [-0.78, 3.31, -0.1]), rod(0.13, 0.03, CREAM, [-0.78, 3.52, -0.1], Y), ball(0.045, CREAM, [-0.78, 3.56, -0.1]), tube(&[[-0.6, 3.3, -0.1], [-0.48, 3.35, -0.1], [-0.42, 3.5, -0.1]], 0.035, 0xD98A8A), torus(0.13, 0.026, 0xD98A8A, [-1.02, 3.32, -0.1], Z),
        cone(0.14, 0.2, 0.28, CORAL, [1.46, 3.24, -0.1], Y), rod(0.21, 0.06, CORAL, [1.46, 3.39, -0.1], Y),
    ];
    for i in 0..7 {
        let a = i as f32 * 0.9;
        v.push(blob(0.17, [0.45, 1.0, 0.3], if i % 2 == 0 { GREEN } else { 0x79B36B }, [1.46 + a.cos() * 0.13, 3.56 + (i % 3) as f32 * 0.07, -0.1 + a.sin() * 0.1]).turned(0.0, 0.0, -a.cos() * 38.0));
    }
    for x in [-1.35, 1.35] {
        v.push(tube(&[[x, 2.72, -0.48], [x, 2.8, -0.2], [x, 2.99, 0.08]], 0.035, WALNUT));
        v.push(tube(&[[x * 0.52, 4.02, -0.48], [x * 0.52, 4.1, -0.24], [x * 0.52, 4.27, 0.04]], 0.03, WALNUT));
    }
    // Drawers and wooden panels.
    for i in -5..=5 {
        let x = i as f32 * 1.5;
        v.extend([block(1.36, 0.62, 0.05, 0x4FA39F, [x, -0.62, 0.61]), rod(0.07, 0.08, BRASS, [x, -0.62, 0.66], Z), block(1.36, 1.8, 0.05, 0x4FA39F, [x, -1.95, 0.61]), rod(0.07, 0.08, BRASS, [x + 0.45, -1.35, 0.66], Z)]);
    }
    for i in -8..=8 {
        let x = i as f32 * 1.05;
        if x.abs() > 1.9 {
            v.push(block(0.05, 14.0, 0.03, SAND, [x, 1.5, -0.49]));
        }
        v.push(block(0.05, 3.6, 0.03, SAND, [x, 5.2, -0.49]));
    }
    // The awning outside, in stripes.
    for i in 0..11 {
        v.push(block(0.32, 0.05, 1.0, if i % 2 == 0 { CORAL } else { WHITE }, [-1.6 + i as f32 * 0.32, 2.5, -1.15]).turned(14.0, 0.0, 0.0));
    }
    // Tools on the wall, and a map with the way around the world on the other side.
    v.push(block(1.7, 0.09, 0.08, WOOD, [2.95, 2.3, -0.45]));
    for (x, c) in [(2.35, CORAL), (2.75, TEAL), (3.15, MUSTARD)] {
        v.extend([rod(0.09, 0.42, c, [x, 1.95, -0.4], Y), rod(0.028, 0.5, SILVER, [x, 1.5, -0.4], Y)]);
    }
    v.extend([torus(0.13, 0.045, STEEL, [3.55, 1.98, -0.4], Z), block(0.1, 0.6, 0.06, STEEL, [3.55, 1.56, -0.4])]);
    v.extend([block(2.3, 1.5, 0.04, 0xA9D0D6, [-3.2, 1.6, -0.46]), frame(2.42, 1.62, 0.07, 0.04, 0.08, WOOD, [-3.2, 1.6, -0.45])]);
    for (x, y, r, s) in [(-3.75, 1.85, 0.3, 0.7), (-3.6, 1.3, 0.2, 1.4), (-3.0, 1.95, 0.25, 0.7), (-3.0, 1.45, 0.24, 1.25), (-2.55, 1.9, 0.38, 0.6), (-2.4, 1.3, 0.16, 0.7)] {
        v.push(blob(r, [1.0, s, 0.05], 0xE4D3A6, [x, y, -0.435]));
    }
    v.push(tube(&[[-3.05, 1.95, -0.41], [-2.9, 1.75, -0.41], [-2.6, 1.95, -0.41], [-2.3, 1.85, -0.41]], 0.014, CORAL));
    v
}

/// The postcards that have come so far, on a string along the counter.
fn post(chapter: usize) -> Vec<Shape> {
    let mut v = vec![];
    for (i, l) in LETTERS.iter().enumerate().filter(|l| l.1.before < chapter) {
        let (x, p) = (-1.44 + i as f32 * 0.32, &places::ALL[l.place]);
        let turn = ((i * 7) % 5) as f32 * 2.2 - 4.4;
        let mut add = |s: Shape| v.push(s.turned(0.0, 0.0, turn));
        add(block(0.27, 0.36, 0.02, WHITE, [x, -0.4, 0.75]));
        add(block(0.22, 0.13, 0.02, p.sky[0], [x, -0.33, 0.757]));
        add(block(0.22, 0.07, 0.02, p.sky[1], [x, -0.39, 0.759]));
        add(block(0.22, 0.09, 0.02, p.ground, [x, -0.45, 0.761]));
        add(block(0.035, 0.1, 0.05, CORAL, [x, -0.22, 0.77]));
    }
    if !v.is_empty() {
        v.push(tube(&[[-1.75, -0.13, 0.76], [-0.8, -0.2, 0.76], [0.8, -0.2, 0.76], [1.75, -0.13, 0.76]], 0.012, SAND));
    }
    v
}

impl Stop {
    /// The van from inside without anybody, to decorate it.
    pub fn furnish(&mut self, place: usize) {
        self.enter(Meeting { place, ..Meeting::default() }, false);
        self.furnish = true;
        self.street.push((usize::MAX, Pass::Solid));
    }

    pub fn enter(&mut self, meet: Meeting, outro: bool) {
        let same = self.meet.id == meet.id && self.outro == outro && !self.furnish;
        (self.meet, self.outro, self.furnish, self.time, self.done) = (meet, outro, false, if outro { HERE } else { 0.0 }, None);
        self.line = None;
        self.acts.clear();
        if !same {
            // Built anew by the next picture.
            self.street.push((usize::MAX, Pass::Solid));
        }
    }

    /// The customer has arrived and can be heard.
    pub fn ready(&self) -> bool {
        self.time >= HERE
    }

    pub fn hurry(&mut self) {
        self.time = self.time.max(HERE);
    }

    /// The thing goes to the shelf, or home.
    pub fn take(&mut self) {
        self.done.get_or_insert(0.0);
        self.line = None;
    }

    /// Somebody begins to speak, the hero or a customer.
    pub fn say(&mut self, who: Who, id: String, text: &str) {
        if self.line.as_ref().is_none_or(|l| l.1 != id) {
            self.line = Some((who, id, acting::seconds(text), 0.0));
        }
    }

    /// Where the words of somebody come from, see `heads`.
    pub fn head(&self, who: Who) -> Option<[Vec2; 2]> {
        let [top, cheek] = self.heads.iter().find(|h| h.0 == who)?.1;
        Some([top, cheek])
    }

    /// Whether more than one customer is here.
    pub fn crowd(&self) -> bool {
        self.heads.len() > 1
    }

    /// Whether a line is still being spoken.
    pub fn speaking(&self) -> bool {
        self.line.as_ref().is_some_and(|l| l.3 < l.2)
    }

    /// Everybody plays what is said, and has little habits otherwise.
    fn play(&mut self, dt: f32) {
        if let Some(l) = self.line.as_mut().filter(|_| self.time >= HERE) {
            l.3 += dt;
        }
        let all = if self.furnish { vec![] } else { guests(&self.meet, self.outro) };
        self.acts.resize(all.len(), Act::default());
        for (i, who) in all.iter().enumerate() {
            let goal = match &self.line {
                _ if self.done.is_some() => Act { mood: 1.0, brows: 0.4, ..Act::default() },
                Some((by, id, long, t)) if t < long => {
                    let list = acting::line(id);
                    // The hero is heard by the first one, the others only join in.
                    if by == who || *by == Who::You && i == 0 {
                        let each = long / list.len().max(1) as f32;
                        let n = ((t / each) as usize).min(list.len().saturating_sub(1));
                        list.get(n).map_or(Act::default(), |g| g.at(t - n as f32 * each))
                    } else {
                        let mut a = acting::listening(id, *who, *t, *long);
                        // They look at whoever speaks.
                        if let Some(j) = all.iter().position(|w| w == by) {
                            a.head.y += if j < i { -0.4 } else { 0.4 };
                        }
                        a
                    }
                }
                _ if self.time < PUT && !self.outro => Act { mood: 0.8, ..Act::default() },
                _ => acting::waiting(*who, self.time),
            };
            self.acts[i].follow(&goal, dt);
        }
    }

    pub fn update(&mut self, dt: f32, cues: &mut Vec<Cue>) {
        let old = (self.time, self.done);
        self.time += dt;
        self.done = self.done.map(|t| t + dt);
        self.play(dt);
        if self.furnish {
            return;
        }
        let passed = |old: f32, now: f32, t: f32| old < t && now >= t;
        if !self.outro && passed(old.0, self.time, HERE - 0.1) {
            cues.push(Cue::Spot(6));
        }
        if !self.outro && passed(old.0, self.time, PUT) {
            cues.push(Cue::Drop);
        }
        if let (false, Some(a), Some(b)) = (self.outro, old.1, self.done) {
            if passed(a, b, 0.75) {
                cues.push(Cue::Snap);
            }
        }
        if let Some(t) = &mut self.thing {
            t.update(dt);
        }
    }

    pub fn release(&mut self, gfx: &mut Gfx) {
        for (id, _) in self.van.drain(..).chain(self.street.drain(..)).chain(self.cloud.drain(..)).filter(|m| m.0 != usize::MAX) {
            gfx.remove(id);
        }
        self.guests.drain(..).for_each(|g| g.1.release(gfx));
        self.presents.drain(..).flat_map(|p| p.1).for_each(|m| gfx.remove(m.0));
        self.placed = None;
        if let Some(t) = self.thing.take() {
            t.release(gfx);
        }
        self.sky.release(gfx);
    }

    /// The meshes went away together with the surface.
    pub fn forget(&mut self) {
        *self = Stop { meet: self.meet, furnish: self.furnish, chapter: self.chapter, outro: self.outro, time: self.time, done: self.done, line: self.line.take(), acts: std::mem::take(&mut self.acts), ..Stop::default() };
    }

    /// Presents may move at any time.
    fn unwrap(&mut self, gfx: &mut Gfx, keep: &Keep) {
        if self.placed.as_ref() == Some(&keep.van) {
            return;
        }
        self.presents.drain(..).flat_map(|p| p.1).for_each(|m| gfx.remove(m.0));
        self.presents = keep.van.iter().filter_map(|(&spot, id)| {
            let g = &gifts::ALL[gifts::of(id)?];
            (spot < gifts::SPOTS.len()).then(|| (spot, upload(gfx, &Mesh::detailed(&(g.shapes)(), 0.8))))
        }).collect();
        self.placed = Some(keep.van.clone());
    }

    fn load(&mut self, gfx: &mut Gfx, keep: &Keep) {
        self.unwrap(gfx, keep);
        if !self.street.is_empty() && self.street.iter().all(|m| m.0 != usize::MAX) {
            return;
        }
        self.release(gfx);
        self.unwrap(gfx, keep);
        let place = &places::ALL[self.meet.place];
        self.van = upload(gfx, &Mesh::detailed(&[van(), post(self.chapter)].concat(), 0.7));
        let mut street = Mesh::detailed(&(place.things)(), 0.75);
        for v in street.solid.iter_mut().chain(&mut street.lit) {
            v.pos = (Vec3::from(v.pos) * 1.7 + vec3(0.0, STREET, -5.2)).into();
        }
        self.street = upload(gfx, &street);
        self.street.extend(upload(gfx, &Mesh::build(&[block(26.0, 0.2, 12.0, place.ground, [0.0, STREET - 0.1, -7.0]), block(26.0, 0.03, 1.5, crate::theme::blend(place.ground, WHITE, 0.45), [0.0, STREET, -1.7])])));
        self.cloud = upload(gfx, &Mesh::detailed(&places::cloud(), 0.8));
        if self.furnish {
            return;
        }
        self.guests = guests(&self.meet, self.outro).into_iter().map(|w| (w, Figure::new(gfx, w, false))).collect();
        let i = levels::index(self.meet.level).expect("level of the chapter");
        let mut thing = Thing::new(i, gfx, keep);
        thing.on = self.outro;
        self.thing = Some(thing);
    }

    /// `beside` leaves the left half of a wide screen to the words.
    pub fn draw(&mut self, gfx: &mut Gfx, size: (i32, i32), dark: bool, beside: bool, keep: &Keep) {
        self.load(gfx, keep);
        let t = self.time;
        let aspect = size.0 as f32 / size.1 as f32;
        let half = if beside && self.furnish { 3.3 } else if beside { 2.6 } else { (1.8 / aspect).max(3.2) };
        let target = vec3(if beside { -half * aspect * 0.44 } else { 0.0 }, if beside && self.furnish { 2.25 } else if beside { 1.55 } else { 1.0 + (half - 3.2) * 0.12 + if self.furnish { 0.8 } else { 0.0 } }, 0.0);
        let dist = half / (FOV.to_radians() * 0.5).tan();
        // The view settles while the customer comes.
        let calm = smooth(t / 1.6);
        let eye = target + vec3(0.25 * (1.0 - calm), 0.1, 1.0).normalize() * dist * (1.0 + 0.06 * (1.0 - calm));
        let view = Mat4::look_at_rh(eye, target, Vec3::Y);
        let vp = Mat4::perspective_rh_gl(FOV.to_radians(), aspect, dist * 0.4, dist + 30.0) * view;
        let mut draws = vec![self.sky.draw(gfx, view, aspect, dist + 16.0, dusk(places::ALL[self.meet.place].sky, dark), -0.25)];
        draws.extend(self.van.iter().chain(&self.street).map(|&(id, pass)| {
            let mut d = Draw::new(id, Mat4::IDENTITY, pass);
            d.glow = if pass == Pass::Lit { 1.0 } else { 0.0 };
            d
        }));
        for i in 0..3 {
            let x = (i as f32 * 4.1 + t * 0.09).rem_euclid(12.0) - 6.0;
            let m = Mat4::from_translation(vec3(x, 3.2 + (i % 2) as f32 * 0.8, -9.5)) * Mat4::from_scale(Vec3::splat(1.5));
            draws.extend(self.cloud.iter().map(|&(id, pass)| Draw { shadow: false, ..Draw::new(id, m, pass) }));
        }

        let pixel = |p: Vec3| { let q = vp.project_point3(p); vec2((q.x * 0.5 + 0.5) * size.0 as f32, (0.5 - q.y * 0.5) * size.1 as f32) };
        self.spots = gifts::SPOTS.iter().enumerate().map(|(i, p)| pixel(Vec3::from(*p) + Vec3::Y * if gifts::hanging(i) { -0.26 } else { 0.24 })).collect();
        for (spot, mesh) in &self.presents {
            // What hangs moves a little in the wind.
            let sway = if gifts::hanging(*spot) { (t * 1.3 + *spot as f32).sin() * 0.05 } else { 0.0 };
            let turn = -gifts::SPOTS[*spot][0] * 0.16;
            let m = Mat4::from_translation(gifts::SPOTS[*spot].into()) * Mat4::from_rotation_z(sway) * Mat4::from_rotation_y(turn);
            draws.extend(mesh.iter().map(|&(id, pass)| Draw { glow: if pass == Pass::Lit { 1.0 } else { 0.0 }, ..Draw::new(id, m, pass) }));
        }

        let n = self.guests.len();
        let done = self.done.unwrap_or(-1.0);
        // They wave first and then walk away.
        let away = smooth((done - 1.1) / 1.6);
        // The things of the van come from the hero, on this side of the counter.
        let mut owner = vec3(0.4, -2.6, 1.3);
        self.heads.clear();
        for (i, (who, f)) in self.guests.iter().enumerate() {
            let x = match n { 1 => -0.5, 2 => [-0.85, 0.35][i], _ => (i as f32 - (n as f32 - 1.0) * 0.5) * if n > 3 { 0.78 } else { 1.0 } };
            let late = i as f32 * 0.12;
            let come = smooth((t - 0.15 - late) / (HERE - 0.25));
            let from = 3.4 * (1.0 - come);
            let k = match who { Who::Mira => 1.38, Who::Arun | Who::Hana => 1.55, Who::Varga | Who::Rosa => 1.6, _ => 1.7 } * if n > 2 { 0.86 } else { 1.0 };
            let at = vec3(x + from - away * 4.5, STREET, -1.25 - 0.3 * (i % 2) as f32);
            let moving = (1.0 - come).min(0.25) * 4.0 + if away > 0.0 && away < 1.0 { 1.0 } else { 0.0 };
            let turn = -1.1 * (moving.min(1.0));
            let talks = self.ready() && self.speaking() && self.line.as_ref().is_some_and(|l| l.0 == *who);
            let put = smooth((t - HERE) / 0.3) * (1.0 - smooth((t - PUT) / 0.3));
            let pose = Pose {
                time: t + i as f32 * 0.7, walk: moving.min(1.0),
                wave: if done >= 0.0 && i == 0 { smooth(done / 0.3) * (1.0 - smooth((done - 1.0) / 0.3)) } else { 0.0 },
                reach: if self.outro { 0.0 } else if i == 0 { put } else { 0.0 },
                talk: if talks { 1.0 } else { 0.0 },
                act: self.acts.get(i).copied().unwrap_or_default(),
                joy: if self.outro && done < 0.0 && self.line.is_none() { 1.0 } else { 0.0 },
            };
            self.heads.push((*who, [pixel(at + Vec3::Y * (HEAD + 0.5) * k), pixel(at + vec3(-0.42, HEAD - 0.08, 0.0) * k)]));
            if i == 0 {
                owner = at + vec3(0.0, 1.0 * k * 0.66, 0.5);
            }
            if away < 1.0 {
                f.draws(Mat4::from_translation(at) * Mat4::from_rotation_y(turn) * Mat4::from_scale(Vec3::splat(k)), pose, &mut draws);
            }
        }

        if let Some(thing) = &self.thing {
            let spot = if n > 2 { vec3(0.0, 0.0, 0.3) } else { COUNTER };
            let mut k = if n > 2 { 0.62 } else { 0.78 };
            let mut seen = true;
            let at = if self.outro {
                // Its owner carries it home.
                let up = smooth((done - 0.35) / 0.6);
                k *= 1.0 - 0.3 * up;
                seen = away < 1.0;
                spot.lerp(owner, up) + Vec3::Y * 0.7 * up * (1.0 - up)
            } else if done >= 0.0 {
                let up = smooth(done / 0.75);
                k += 0.02 * up;
                spot.lerp(SHELF, up) + Vec3::Z * 3.0 * up * (1.0 - up)
            } else {
                let up = smooth((t - HERE - 0.1) / (PUT - HERE - 0.1));
                seen = t > HERE + 0.1;
                owner.lerp(spot, up) + Vec3::Y * 1.6 * up * (1.0 - up)
            };
            if seen {
                let from = draws.len();
                thing.draws(Vec3::ZERO, None, &mut draws);
                let m = Mat4::from_translation(at) * Mat4::from_scale(Vec3::splat(k));
                draws[from..].iter_mut().for_each(|d| d.model = m * d.model);
            }
        }
        gfx.scene(size, vp, eye, &daylight(dark), None, &draws, vec3(0.0, 1.0, -1.0), 4.4);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::story::{CHAPTERS, VISITS};

    #[test]
    fn somebody_comes_in_every_chapter() {
        for m in (0..CHAPTERS.len()).map(Meeting::chapter).chain(VISITS.iter().filter(|v| !v.van).map(|v| v.talk)) {
            for outro in [false, true] {
                let g = guests(&m, outro);
                assert!((1..=4).contains(&g.len()) && !g.contains(&Who::You), "{}: {g:?}", m.id);
            }
        }
    }
}
