//! What the customers do with their hands and faces while they talk, listen and wait.

use crate::story::Who;
use glam::{vec3, Vec3};
use std::f32::consts::TAU;

/// A posture at one moment. Everything glides from one to the next, see `follow`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Act {
    /// Where the left and the right hand of the picture are, and how much that counts against hanging down.
    pub hands: [(Vec3, f32); 2],
    /// Up and down, to the sides, and to the shoulder.
    pub head: Vec3,
    /// The body leans to the side and forward, and how high it jumps.
    pub lean: f32,
    pub bow: f32,
    pub hop: f32,
    /// Shoulders go up.
    pub shrug: f32,
    pub brows: f32,
    /// Minus one is sad, plus one happy.
    pub mood: f32,
    pub open: f32,
    /// Eyes: laughing ones are closed, surprised ones wide.
    pub glad: f32,
    pub wide: f32,
    pub look: [f32; 2],
    /// Little dots above the head.
    pub think: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gesture {
    Wave, Salute, Bow, Explain, Point, Think, Clap, Laugh, Shrug, Nod, Shake, Surprise, Cheer, Heart, Sad, Proud, Sway, Listen,
    /// With something that is not there: an accordion, a camera, a receiver, the buttons of a console.
    Accordion, Photo, Phone, Buttons,
    /// Habits for the time between.
    Moustache, Glasses, Beard, Warm, Fold, Fan, Watch, Bounce, Look,
}
use Gesture::*;

fn both(x: f32, y: f32, z: f32) -> [(Vec3, f32); 2] {
    [(vec3(-x, y, z), 1.0), (vec3(x, y, z), 1.0)]
}

fn right(x: f32, y: f32, z: f32) -> [(Vec3, f32); 2] {
    [(Vec3::ZERO, 0.0), (vec3(x, y, z), 1.0)]
}

impl Gesture {
    /// The posture `t` seconds after the beginning.
    pub fn at(self, t: f32) -> Act {
        let s = |speed: f32| (t * speed).sin();
        let a = Act { mood: 0.4, ..Act::default() };
        match self {
            Wave => Act { hands: right(0.5 + 0.09 * s(11.0), 1.22, 0.16), head: vec3(0.0, 0.0, 0.08), brows: 0.5, mood: 1.0, ..a },
            Salute => Act { hands: right(0.31, 1.43, 0.25), head: vec3(-0.06, 0.0, 0.0), brows: 0.3, bow: -0.03, ..a },
            Bow => { let k = (t * 2.2).min(TAU * 0.5).sin(); Act { hands: both(0.05, 0.74, 0.34), bow: 0.34 * k, head: vec3(0.3 * k, 0.0, 0.0), mood: 0.7, ..a } }
            Explain => Act {
                hands: [(vec3(-0.34 - 0.05 * s(3.1), 0.84 + 0.09 * s(5.2), 0.34), 1.0), (vec3(0.34 + 0.05 * s(3.7), 0.86 + 0.1 * (t * 4.3 + 1.7).sin(), 0.34), 1.0)],
                head: vec3(0.04 * s(5.2), 0.12 * s(1.9), 0.05 * s(2.6)), brows: 0.3 + 0.3 * s(2.6), lean: 0.03 * s(1.9), ..a
            },
            Point => Act { hands: right(0.5, 0.78 + 0.03 * s(6.0), 0.38), head: vec3(0.2, 0.42, 0.0), look: [0.6, -0.5], lean: 0.05, brows: 0.2, ..a },
            Think => Act { hands: [(vec3(0.06, 0.72, 0.31), 1.0), (vec3(0.1, 0.99 + 0.012 * s(5.0), 0.37), 1.0)], head: vec3(-0.12, -0.16, 0.16), look: [-0.6, 0.8], brows: 0.55, mood: 0.0, think: 1.0, ..a },
            Clap => { let k = 0.5 + 0.5 * s(21.0); Act { hands: both(0.035 + 0.13 * k, 0.92, 0.4), glad: 1.0, mood: 1.0, hop: 0.03 * s(10.5).abs(), head: vec3(-0.05, 0.0, 0.07 * s(5.2)), brows: 0.6, open: 0.4, ..a } }
            Laugh => Act { hands: [(vec3(-0.06, 0.72, 0.33), 1.0), (vec3(0.12, 0.76, 0.33), 1.0)], glad: 1.0, mood: 1.0, open: 0.65 + 0.35 * s(17.0), head: vec3(-0.2 + 0.05 * s(17.0), 0.0, 0.08 * s(3.0)), hop: 0.025 * s(8.5).abs(), shrug: 0.3 + 0.3 * s(17.0), brows: 0.5, ..a },
            Shrug => { let k = (t * 3.4).min(1.2).sin(); Act { hands: both(0.48, 0.9, 0.24), shrug: k, head: vec3(0.0, 0.0, 0.2 * k), brows: 0.9, mood: 0.0, ..a } }
            Nod => Act { head: vec3(0.05 + 0.16 * s(8.5), 0.0, 0.03), mood: 0.8, brows: 0.2, hands: both(0.1, 0.72, 0.33), ..a },
            Shake => Act { head: vec3(0.03, 0.34 * s(8.0), 0.0), brows: -0.3, mood: -0.3, hands: [(Vec3::ZERO, 0.0), (vec3(0.3 + 0.07 * s(8.0), 0.95, 0.38), 1.0)], ..a },
            Surprise => Act { hands: both(0.27, 1.08, 0.3), wide: 1.0, brows: 1.0, open: 0.75, bow: -0.06, hop: (0.12 * (t * 9.0).sin() * (1.0 - t * 2.8)).max(0.0), ..a },
            Cheer => Act { hands: both(0.42 + 0.03 * s(12.0), 1.26, 0.16), glad: 1.0, mood: 1.0, open: 0.7, brows: 0.8, hop: 0.13 * s(7.5).abs(), head: vec3(-0.12, 0.0, 0.05 * s(7.5)), ..a },
            Heart => Act { hands: [(Vec3::ZERO, 0.0), (vec3(-0.07, 0.86, 0.29), 1.0)], head: vec3(0.08, 0.0, 0.14), glad: if (0.5..1.5).contains(&t) { 1.0 } else { 0.0 }, mood: 0.9, brows: 0.35, ..a },
            Sad => Act { hands: both(0.045, 0.72, 0.33), head: vec3(0.27, 0.05 * s(1.7), 0.07), brows: -0.9, mood: -1.0, look: [0.0, -0.8], bow: 0.05, ..a },
            Proud => Act { hands: both(0.33, 0.66, 0.1), bow: -0.07, head: vec3(-0.12, 0.05 * s(2.0), 0.0), mood: 0.9, brows: 0.4, shrug: 0.15, ..a },
            Sway => Act { hands: [(vec3(-0.2 + 0.08 * s(3.4), 0.83, 0.36), 1.0), (vec3(0.2 + 0.08 * s(3.4), 0.83, 0.36), 1.0)], lean: 0.11 * s(3.4), head: vec3(0.0, 0.0, 0.17 * s(3.4)), glad: 1.0, mood: 1.0, brows: 0.4, ..a },
            Listen => Act { hands: right(0.39, 1.29, 0.12), head: vec3(0.04, -0.2, -0.17), look: [0.7, 0.0], brows: 0.6, wide: 0.3, lean: 0.06, ..a },
            Accordion => { let w = 0.2 + 0.1 * s(3.6); Act { hands: both(w, 0.82, 0.37), lean: 0.08 * s(1.8), head: vec3(0.05, 0.0, 0.14 * s(1.8)), glad: 1.0, mood: 0.9, brows: 0.4, ..a } }
            Photo => Act { hands: both(0.17, 1.2, 0.4), head: vec3(0.0, 0.0, 0.1), mood: 0.8, brows: 0.3, bow: 0.04, ..a },
            Phone => Act { hands: [(vec3(-0.34, 0.87 + 0.07 * s(5.0), 0.34), 1.0), (vec3(0.34, 1.2, 0.17), 1.0)], head: vec3(0.0, 0.15 * s(1.6), -0.14), brows: 0.5 * s(2.7), ..a },
            Buttons => Act { hands: [(vec3(-0.13, 0.8 + 0.025 * s(19.0), 0.38), 1.0), (vec3(0.13, 0.8 + 0.025 * s(23.0), 0.38), 1.0)], head: vec3(0.25, 0.0, 0.05 * s(4.0)), look: [0.0, -0.9], brows: -0.4, lean: 0.05 * s(4.0), mood: 0.1, ..a },
            Moustache => Act { hands: right(0.13 + 0.03 * s(7.0), 1.15 + 0.02 * (t * 7.0).cos(), 0.42), head: vec3(0.0, 0.1, 0.05), mood: 0.7, look: [0.5, 0.2], ..a },
            Glasses => Act { hands: right(0.23, 1.29 + 0.015 * s(5.0), 0.38), head: vec3(0.1, 0.0, 0.0), brows: 0.6, ..a },
            Beard => Act { hands: right(0.05, 0.98 - 0.045 * (0.5 + 0.5 * s(4.0)), 0.42), head: vec3(-0.05, 0.12, 0.05), look: [0.4, 0.3], ..a },
            Warm => Act { hands: [(vec3(-0.035, 0.84 + 0.035 * s(13.0), 0.38), 1.0), (vec3(0.035, 0.84 - 0.035 * s(13.0), 0.38), 1.0)], shrug: 0.45, mood: 0.6, lean: 0.03 * s(3.0), ..a },
            Fold => Act { hands: both(0.045, 0.72, 0.33), head: vec3(0.05, 0.0, 0.05 * s(1.3)), mood: 0.6, ..a },
            Fan => Act { hands: right(0.3 + 0.06 * s(12.0), 1.08, 0.4), head: vec3(-0.07, 0.12 * s(1.5), 0.0), mood: 0.5, ..a },
            Watch => Act { hands: [(vec3(-0.02, 0.86, 0.38), 1.0), (vec3(0.13, 0.8, 0.38), 1.0)], head: vec3(0.27, -0.08, 0.0), look: [-0.2, -0.9], brows: 0.3, mood: 0.1, ..a },
            Bounce => Act { hop: 0.045 * s(5.0).abs(), lean: 0.05 * s(2.5), head: vec3(0.0, 0.15 * s(2.5), 0.08 * s(5.0)), mood: 0.9, brows: 0.4, hands: both(0.26, 0.72, -0.05), ..a },
            Look => Act { head: vec3(-0.02, 0.45 * s(1.5), 0.0), look: [0.8 * s(1.5), 0.2], brows: 0.3, ..a },
        }
    }
}

impl Act {
    /// Glides towards another posture.
    pub fn follow(&mut self, goal: &Act, dt: f32) {
        let k = 1.0 - (-dt * 13.0).exp();
        for (h, g) in self.hands.iter_mut().zip(&goal.hands) {
            // A hand that hung down starts from there, not from the middle of the body.
            if g.1 > 0.0 {
                h.0 = if h.1 < 0.02 { g.0 } else { h.0.lerp(g.0, k) };
            }
            h.1 += (g.1 - h.1) * k * 0.8;
        }
        self.head = self.head.lerp(goal.head, k);
        let mix = |a: &mut f32, b: f32| *a += (b - *a) * k;
        mix(&mut self.lean, goal.lean);
        mix(&mut self.bow, goal.bow);
        mix(&mut self.hop, goal.hop);
        mix(&mut self.shrug, goal.shrug);
        mix(&mut self.brows, goal.brows);
        mix(&mut self.mood, goal.mood);
        mix(&mut self.open, goal.open);
        mix(&mut self.glad, goal.glad);
        mix(&mut self.wide, goal.wide);
        mix(&mut self.think, goal.think);
        mix(&mut self.look[0], goal.look[0]);
        mix(&mut self.look[1], goal.look[1]);
    }
}

/// How long somebody needs to say a text.
pub fn seconds(text: &str) -> f32 {
    (text.chars().count() as f32 / 15.0).clamp(1.2, 9.0)
}

/// How far the mouth is open while speaking: syllables, and short breaks between the words.
pub fn mouth(t: f32) -> f32 {
    let word = (t * 2.1).sin() + 0.6 * (t * 3.7 + 1.0).sin();
    if word < -0.9 { 0.0 } else { ((t * 15.0).sin() * 0.55 + (t * 23.0 + 0.7).sin() * 0.3 + 0.4).clamp(0.0, 1.0) }
}

/// What the customers do with a line, one after the other. When the hero speaks, it is how they listen.
/// The name is the one of its recording, see `story::line_id`.
pub fn line(id: &str) -> &'static [Gesture] {
    match id {
        "lantern-in-1" => &[Surprise, Salute, Proud],
        "lantern-in-2" => &[Nod, Surprise],
        "lantern-in-3" => &[Point, Explain],
        "lantern-out-1" => &[Cheer, Clap, Heart],
        "lantern-out-2" => &[Nod],
        "lantern-out-3" => &[Point, Nod],
        "lantern-out-4" => &[Surprise, Think],
        "lantern-out-5" => &[Listen, Heart, Nod],
        "lantern-out-6" => &[Explain, Point, Wave],
        "clock-in-1" => &[Bow, Explain, Point, Sad],
        "clock-in-2" => &[Shrug],
        "clock-in-3" => &[Shake, Laugh],
        "clock-out-1" => &[Surprise, Clap],
        "clock-out-2" => &[Clap, Nod],
        "clock-out-3" => &[Think, Explain, Wave],
        "player-in-1" => &[Wave, Point, Heart],
        "player-in-2" => &[Heart, Nod],
        "player-in-3" => &[Accordion, Think],
        "player-out-1" => &[Listen, Surprise, Cheer],
        "player-out-2" => &[Sway],
        "player-out-3" => &[Accordion, Explain, Wave],
        "tram-in-1" => &[Point, Explain, Proud],
        "tram-in-2" => &[Sad, Proud, Sad],
        "tram-in-3" => &[Surprise, Clap],
        "tram-out-1" => &[Cheer, Clap],
        "tram-out-2" => &[Nod],
        "tram-out-3" => &[Point, Think],
        "tram-out-4" => &[Nod, Clap],
        "tram-out-5" => &[Point, Laugh],
        "camera-in-1" => &[Bow, Heart, Photo],
        "camera-in-2" => &[Point, Shake, Explain],
        "camera-in-3" => &[Nod, Heart],
        "camera-out-1" => &[Photo, Laugh],
        "camera-out-2" => &[Heart, Clap],
        "camera-out-3" => &[Explain, Think, Cheer],
        "console-in-1" => &[Wave, Surprise, Point],
        "console-in-2" => &[Sad, Buttons, Shake],
        "console-in-3" => &[Laugh],
        "console-out-1" => &[Cheer, Shake, Clap],
        "console-out-2" => &[Think],
        "console-out-3" => &[Photo, Buttons, Cheer],
        "radio-in-1" => &[Surprise, Wave, Bow],
        "radio-in-2" => &[Warm, Listen],
        "radio-in-3" => &[Listen, Shrug, Sad],
        "radio-out-1" => &[Cheer, Listen],
        "radio-out-2" => &[Laugh, Warm],
        "radio-out-3" => &[Listen, Sway],
        "radio-out-4" => &[Surprise, Clap],
        "radio-out-5" => &[Heart, Explain, Wave],
        "musicbox-in-1" => &[Bow, Point, Sway],
        "musicbox-in-2" => &[Explain, Laugh, Nod],
        "musicbox-in-3" => &[Laugh],
        "musicbox-in-4" => &[Sad, Think],
        "musicbox-in-5" => &[Heart, Bow],
        "musicbox-out-1" => &[Surprise, Listen],
        "musicbox-out-2" => &[Heart, Explain],
        "musicbox-out-3" => &[Nod, Sway],
        "watch-in-1" => &[Salute, Proud, Shake],
        "watch-in-2" => &[Watch, Sad, Point],
        "watch-in-3" => &[Nod, Salute],
        "watch-out-1" => &[Listen, Sway],
        "watch-out-2" => &[Watch, Salute],
        "watch-out-3" => &[Surprise, Explain, Wave],
        "phone-in-1" => &[Shrug, Laugh, Wave],
        "phone-in-2" => &[Laugh],
        "phone-in-3" => &[Point, Explain],
        "phone-out-1" => &[Cheer, Surprise, Buttons],
        "phone-out-2" => &[Buttons, Nod],
        "phone-out-3" => &[Cheer, Surprise],
        "telephone-in-1" => &[Wave, Fan, Phone],
        "telephone-in-2" => &[Shake, Sad],
        "telephone-in-3" => &[Shrug, Explain, Phone],
        "telephone-out-1" => &[Phone, Shake, Phone],
        "telephone-out-2" => &[Laugh],
        "telephone-out-3" => &[Explain, Proud, Laugh],
        "projector-in-1" => &[Wave, Explain, Point],
        "projector-in-2" => &[Shrug, Point],
        "projector-in-3" => &[Nod],
        "projector-in-4" => &[Cheer, Point],
        "projector-out-1" => &[Point, Wave, Heart],
        "projector-out-2" => &[Accordion, Sway],
        "projector-out-3" => &[Nod, Clap],
        "projector-out-4" => &[Point, Clap],
        "projector-out-5" => &[Shake, Explain, Laugh],
        "projector-out-6" => &[Cheer, Wave],
        "lantern-back-in-1" => &[Wave, Laugh, Proud],
        "lantern-back-in-2" => &[Shrug, Sad],
        "lantern-back-in-3" => &[Explain, Proud, Sad],
        "lantern-back-in-4" => &[Laugh, Clap],
        "lantern-back-out-1" => &[Cheer, Clap, Think],
        "lantern-back-out-2" => &[Heart],
        "lantern-back-out-3" => &[Laugh, Photo, Wave],
        "player-back-in-1" => &[Wave, Heart, Accordion],
        "player-back-in-2" => &[Shrug, Explain, Sad],
        "player-back-in-3" => &[Laugh],
        "player-back-out-1" => &[Listen, Cheer],
        "player-back-out-2" => &[Laugh, Nod],
        "player-back-out-3" => &[Heart, Accordion, Wave],
        "tram-back-in-1" => &[Wave, Point, Think],
        "tram-back-in-2" => &[Explain, Shake, Shrug],
        "tram-back-in-3" => &[Nod, Clap],
        "tram-back-out-1" => &[Laugh, Point, Bounce],
        "tram-back-out-2" => &[Salute],
        "tram-back-out-3" => &[Watch, Cheer, Wave],
        "van-wheel-in-1" => &[Surprise, Listen],
        "van-wheel-in-2" => &[Shake, Explain, Point],
        "van-wheel-in-3" => &[Fan, Nod],
        "van-wheel-out-1" => &[Clap, Shake, Laugh],
        "van-wheel-out-2" => &[Think],
        "van-wheel-out-3" => &[Point, Laugh],
        _ => &[],
    }
}

/// What everybody does while waiting.
pub fn habits(who: Who) -> [Gesture; 3] {
    match who {
        Who::Otto => [Moustache, Look, Proud],
        Who::Varga => [Glasses, Fold, Look],
        Who::Mira => [Bounce, Look, Sway],
        Who::Leon => [Sway, Look, Accordion],
        Who::Sam => [Bounce, Watch, Look],
        Who::Nadia => [Glasses, Look, Fold],
        Who::Arun => [Bounce, Buttons, Look],
        Who::Tashi => [Warm, Look, Nod],
        Who::Hana => [Fold, Look, Sway],
        Who::Stepan => [Watch, Beard, Proud],
        Who::Rosa => [Fan, Look, Fold],
        Who::You => [Look, Nod, Fold],
    }
}

/// The posture while waiting: habits, with calm moments between them.
pub fn waiting(who: Who, t: f32) -> Act {
    let t = t + who as i32 as f32 * 1.7;
    let part = t.rem_euclid(3.6);
    if part > 2.3 {
        return Act { mood: 0.5, ..Act::default() };
    }
    habits(who)[(t / 3.6) as usize % 3].at(part)
}

/// Those who only listen to `id` join in when everybody claps or laughs.
pub fn listening(id: &str, who: Who, t: f32, long: f32) -> Act {
    let list = line(id);
    let now = list[((t / long * list.len() as f32) as usize).min(list.len() - 1)];
    let t = t + who as i32 as f32 * 0.31;
    match now {
        Clap | Cheer | Laugh => Clap.at(t),
        Sway | Accordion => Sway.at(t),
        _ if (t * 0.4).fract() < 0.4 => Nod.at(t),
        _ => Act { mood: 0.6, brows: 0.2, ..Act::default() },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::story::{line_id, Meeting, Who, CHAPTERS, VISITS};

    #[test]
    fn every_line_is_played() {
        let mut used = std::collections::HashSet::new();
        let alone = |m: &Meeting| m.intro.iter().chain(m.outro).all(|l| l.0 == Who::You);
        for m in (0..CHAPTERS.len()).map(Meeting::chapter).chain(VISITS.iter().map(|v| v.talk)).filter(|m| !alone(m)) {
            for (outro, lines) in [(false, m.intro), (true, m.outro)] {
                let mut last: &[Gesture] = &[];
                for i in 0..lines.len() {
                    let id = line_id(m.id, outro, i, None);
                    let now = line(&id);
                    assert!(!now.is_empty(), "nobody moves at {id}");
                    assert_ne!(now, last, "the same twice at {id}");
                    used.extend(now.iter().map(|g| format!("{g:?}")));
                    last = now;
                }
            }
        }
        assert!(used.len() > 18, "{used:?}");
    }

    #[test]
    fn nobody_jumps_from_one_posture_to_the_next() {
        let mut a = Act::default();
        let all = [Clap, Think, Cheer, Phone, Salute, Sad];
        for i in 0..600 {
            let old = a;
            a.follow(&all[i / 100].at((i % 100) as f32 / 60.0), 1.0 / 60.0);
            let weight = a.hands[1].1.min(old.hands[1].1);
            assert!(weight < 0.1 || a.hands[1].0.distance(old.hands[1].0) < 0.16, "step {i}");
            assert!((a.head - old.head).length() < 0.12, "step {i}");
        }
    }
}
