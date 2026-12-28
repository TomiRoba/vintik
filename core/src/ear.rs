//! Listening to an object: where something is broken it clicks, buzzes, creaks or is silent.

use crate::canvas::{Canvas, Face, Rect};
use crate::model::Fault;
use glam::{vec2, Vec2};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound { Fine, Clicks, Buzzes, Creaks, Silence }

/// Every text of this module, so that tests can look for missing translations.
pub const TEXTS: &[&str] = &[
    "It runs smoothly here", "Something clicks here", "Something buzzes here", "Something creaks here", "It is silent here",
    "Lead the ear over it: where does it click, buzz or creak, and where is it silent?", "Everything found by ear! +{} coins", "Everything found",
];
/// Coins for finding everything without looking.
pub const BONUS: u32 = 5;

impl Sound {
    pub fn of(f: Fault) -> Sound {
        match f {
            Fault::Cracked | Fault::Slack | Fault::Slipped => Sound::Clicks,
            Fault::Joint | Fault::Loose | Fault::Detuned => Sound::Buzzes,
            Fault::Dry | Fault::Dirty => Sound::Creaks,
            Fault::Worn | Fault::Hole | Fault::Unwound => Sound::Silence,
        }
    }

    pub fn text(self) -> &'static str {
        TEXTS[self as usize]
    }

    /// Seconds between two sounds.
    fn pace(self) -> f32 {
        match self { Sound::Fine => 0.9, Sound::Clicks => 0.26, Sound::Buzzes => 0.2, Sound::Creaks => 0.55, Sound::Silence => 0.9 }
    }

    /// The line on the little screen, from -1 to 1.
    fn wave(self, x: f32) -> f32 {
        match self {
            // A calm heartbeat.
            Sound::Fine => { let k = (x * 0.8).rem_euclid(1.0); if k < 0.22 { (k / 0.22 * TAU).sin() * 0.45 } else { 0.0 } }
            Sound::Clicks => { let k = (x * 2.6).rem_euclid(1.0); if k < 0.14 { 1.0 - k / 0.07 } else { 0.0 } }
            Sound::Buzzes => (x * 38.0).sin() * (0.65 + 0.3 * (x * 5.0).sin()),
            Sound::Creaks => { let k = (x * 1.5).rem_euclid(1.0); (k * k * 60.0).sin() * (1.0 - k) * 0.8 }
            Sound::Silence => 0.0,
        }
    }
}

/// Seconds to keep the ear on a place until it is clear what is wrong there.
const SURE: f32 = 0.7;
/// Points around the ear within which something can be heard, and within which it is exact.
pub const REACH: f32 = 96.0;
const EXACT: f32 = 38.0;
/// The finger must not hide the place.
pub const LIFT: f32 = 46.0;

#[derive(Default)]
pub struct Ear {
    pub on: bool,
    /// Where it listens, in points.
    pub at: Option<Vec2>,
    /// What is heard there, how loud, and which fault it is.
    heard: Option<(Sound, f32, usize)>,
    /// Seconds on the same place.
    held: f32,
    beat: f32,
    time: f32,
}

impl Ear {
    /// Taken up, or put away.
    pub fn put(on: bool) -> Ear {
        Ear { on, ..Ear::default() }
    }

    /// What is heard at the moment.
    pub fn sound(&self) -> Sound {
        self.heard.map_or(Sound::Fine, |h| h.0)
    }

    /// Moves on; `near` is the nearest unknown fault with its distance in points.
    /// Returns a sound to play, and the fault that is certain now.
    pub fn update(&mut self, dt: f32, near: Option<(usize, Fault, f32)>) -> (Option<(Sound, f32)>, Option<usize>) {
        self.time += dt;
        if self.at.is_none() {
            (self.heard, self.held, self.beat) = (None, 0.0, 0.0);
            return (None, None);
        }
        let near = near.filter(|n| n.2 < REACH);
        let now = near.map_or((Sound::Fine, 0.5, usize::MAX), |(i, f, d)| (Sound::of(f), 1.0 - (d - EXACT * 0.5).max(0.0) / REACH, i));
        if self.heard.is_none_or(|h| h.2 != now.2) {
            (self.held, self.beat) = (0.0, 0.0);
        }
        self.heard = Some(now);
        self.held = if near.is_some_and(|n| n.2 < EXACT) { self.held + dt } else { (self.held - dt * 2.0).max(0.0) };
        self.beat -= dt;
        let mut play = None;
        if self.beat <= 0.0 {
            self.beat = now.0.pace();
            play = Some((now.0, now.1));
        }
        let sure = (self.held >= SURE).then_some(now.2);
        if sure.is_some() {
            self.held = 0.0;
        }
        (play, sure)
    }

    /// The head of a stethoscope, and what it hears as a line, for those who play without sound.
    pub fn draw(&self, c: &mut Canvas, accent: u32, words: &str) {
        let (Some(p), Some((sound, loud, _))) = (self.at, self.heard) else { return };
        let ring = 1.0 + 0.05 * (self.time * 6.0).sin();
        c.circle(p, 30.0 * ring, 0xFFFFFF, 0.22);
        c.arc(p, 25.0, 0.0, TAU, 6.0, 0xD5DCDA, 1.0);
        c.arc(p, 25.0, 0.0, TAU, 1.6, 0x85747C, 0.8);
        c.line(p + vec2(0.0, 27.0), p + vec2(0.0, LIFT), 6.0, 0x85747C, 1.0);
        if self.held > 0.0 {
            let k = (self.held / SURE).min(1.0);
            c.arc(p, 25.0, -TAU * 0.25, -TAU * 0.25 + TAU * k.max(0.03), 6.0, accent, 1.0);
        }
        let w = (c.width(Face::Bold, 13.5, words) + 32.0).max(150.0);
        let s = c.safe;
        let x = (p.x - w * 0.5).clamp(s.x + 8.0, (s.x + s.w - w - 8.0).max(s.x + 8.0));
        let above = p.y - 112.0 > s.y + 120.0;
        let r = Rect { x, y: if above { p.y - 112.0 } else { p.y + 66.0 }, w, h: 70.0 };
        c.shadow(r, 18.0, 10.0, 0.25);
        c.rrect(r, 18.0, c.look.paper, 1.0);
        c.text(Face::Bold, 13.5, r.center().x, r.y + 60.0, 0.5, words, c.look.ink, 1.0);
        let (y, n) = (r.y + 26.0, 56);
        let color = if sound == Sound::Fine { 0x5C9A62 } else { accent };
        let at = |i: usize| {
            let k = i as f32 / n as f32;
            let edge = (k * (1.0 - k) * 8.0).min(1.0);
            vec2(r.x + 14.0 + (r.w - 28.0) * k, y - sound.wave(k * 1.6 + self.time * 1.1) * 15.0 * (0.25 + 0.75 * loud) * edge)
        };
        for i in 0..n {
            c.line(at(i), at(i + 1), 2.4, color, 1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fault_is_certain_after_a_moment_of_listening() {
        let mut e = Ear { on: true, at: Some(Vec2::ZERO), ..Ear::default() };
        let run = |e: &mut Ear, d: f32, n: usize| (0..n).find_map(|_| e.update(1.0 / 60.0, Some((3, Fault::Joint, d))).1);
        assert_eq!(run(&mut e, 80.0, 200), None, "too far away");
        assert_eq!(run(&mut e, 10.0, 20), None, "too short");
        assert_eq!(run(&mut e, 10.0, 60), Some(3));
        let mut e = Ear { on: true, at: Some(Vec2::ZERO), ..Ear::default() };
        assert_eq!(e.update(0.1, Some((0, Fault::Worn, 5.0))).0.map(|s| s.0), Some(Sound::Silence));
        let mut e = Ear { on: true, at: Some(Vec2::ZERO), ..Ear::default() };
        assert_eq!(e.update(0.1, Some((0, Fault::Worn, 500.0))).0.map(|s| s.0), Some(Sound::Fine));
    }

    #[test]
    fn every_sound_can_be_told_by_its_line() {
        let all = [Sound::Fine, Sound::Clicks, Sound::Buzzes, Sound::Creaks, Sound::Silence];
        let look = |s: Sound| (0..60).map(|i| (s.wave(i as f32 * 0.03) * 100.0) as i32).collect::<Vec<_>>();
        for (i, a) in all.iter().enumerate() {
            assert!(all[..i].iter().all(|b| look(*a) != look(*b)));
            assert!(Fault::ALL.iter().any(|f| Sound::of(*f) == *a) || *a == Sound::Fine);
        }
    }
}
