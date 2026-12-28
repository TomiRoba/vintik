//! Music and sounds, all synthesised: nothing to download, nothing to license.
//!
//! `Audio::fill` runs on the sound thread of the platform.

use crate::bench::Cue;
use crate::ear::Sound;
use crate::model::Voice as V;
use crate::repair::Rng;
use std::f32::consts::TAU;

pub struct Track {
    pub name: &'static str,
    /// Beats per minute and beats per bar.
    bpm: f32,
    beats: usize,
    /// One chord per bar, lowest note first.
    chords: &'static [[u8; 4]],
    /// Bar, beat, note, length in beats.
    melody: &'static [(u8, f32, u8, f32)],
    lead: Wave,
    crackle: f32,
    rain: f32,
}

pub const TRACKS: &[Track] = &[
    Track {
        name: "Warm tea", bpm: 74.0, beats: 4,
        chords: &[[48, 64, 67, 71], [45, 60, 64, 67], [41, 60, 64, 69], [43, 59, 62, 69], [40, 59, 62, 67], [45, 60, 64, 67], [38, 60, 65, 69], [43, 59, 65, 69]],
        melody: &[
            (0, 0.0, 76, 1.5), (0, 1.5, 74, 0.5), (0, 2.0, 71, 2.0), (1, 0.5, 72, 0.5), (1, 1.0, 74, 1.0), (1, 2.0, 67, 2.0),
            (2, 0.0, 69, 1.0), (2, 1.0, 72, 1.0), (2, 2.0, 76, 1.5), (2, 3.5, 74, 0.5), (3, 0.0, 74, 3.0),
            (4, 0.0, 79, 1.5), (4, 1.5, 76, 0.5), (4, 2.0, 74, 2.0), (5, 0.5, 72, 0.5), (5, 1.0, 76, 1.0), (5, 2.0, 72, 2.0),
            (6, 0.0, 77, 1.0), (6, 1.0, 76, 0.5), (6, 1.5, 74, 1.0), (6, 2.5, 72, 1.0), (7, 0.0, 71, 2.0), (7, 2.5, 67, 1.0),
        ],
        lead: Wave::Keys, crackle: 0.5, rain: 0.0,
    },
    Track {
        name: "Night tram", bpm: 62.0, beats: 4,
        chords: &[[45, 60, 64, 71], [41, 60, 64, 67], [48, 59, 64, 67], [43, 59, 62, 66], [38, 60, 65, 69], [45, 60, 64, 67], [41, 57, 64, 67], [40, 56, 62, 71]],
        melody: &[
            (0, 1.0, 76, 1.0), (0, 2.0, 79, 1.0), (0, 3.0, 83, 2.0), (1, 1.5, 81, 0.5), (1, 2.0, 79, 2.0),
            (2, 1.0, 76, 1.0), (2, 2.0, 74, 1.0), (2, 3.0, 71, 2.0), (3, 2.0, 74, 1.0), (3, 3.0, 78, 1.0),
            (4, 0.0, 77, 2.0), (4, 2.5, 76, 0.5), (4, 3.0, 74, 1.0), (5, 0.0, 72, 3.0), (6, 1.0, 69, 1.0), (6, 2.0, 72, 1.0), (6, 3.0, 76, 1.0), (7, 0.0, 74, 1.5), (7, 1.5, 71, 2.5),
        ],
        lead: Wave::Glass, crackle: 0.3, rain: 0.0,
    },
    Track {
        name: "Soft rain", bpm: 84.0, beats: 3,
        chords: &[[50, 61, 66, 69], [47, 62, 66, 69], [43, 59, 66, 74], [45, 61, 64, 71], [42, 61, 64, 69], [47, 62, 66, 69], [40, 59, 66, 67], [45, 59, 64, 67]],
        melody: &[
            (0, 0.0, 78, 2.0), (0, 2.0, 76, 1.0), (1, 0.0, 74, 3.0), (2, 0.0, 71, 1.0), (2, 1.0, 74, 1.0), (2, 2.0, 78, 1.0), (3, 0.0, 76, 3.0),
            (4, 0.0, 81, 2.0), (4, 2.0, 78, 1.0), (5, 0.0, 74, 2.0), (5, 2.0, 73, 1.0), (6, 0.0, 71, 1.0), (6, 1.0, 76, 1.0), (6, 2.0, 74, 1.0), (7, 0.0, 73, 2.5),
        ],
        lead: Wave::Keys, crackle: 0.0, rain: 1.0,
    },
];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Wave { Pad, Keys, Glass, Bass, Sine, Square, Noise }

#[derive(Clone, Copy)]
struct Note {
    wave: Wave,
    /// Frequency at the start and the end. For noise: cutoff.
    f0: f32,
    f1: f32,
    /// Seconds until it starts, then its age.
    at: f32,
    attack: f32,
    len: f32,
    vol: f32,
    pan: f32,
    phase: f32,
    low: f32,
    music: bool,
}

fn pitch(note: f32) -> f32 {
    440.0 * 2f32.powf((note - 69.0) / 12.0)
}

/// Fast sine for a phase in turns.
fn sine(p: f32) -> f32 {
    let x = p - p.floor() - 0.5;
    let y = x * (8.0 - 16.0 * x.abs());
    -(0.225 * (y * y.abs() - y) + y)
}

struct Echo {
    buf: Vec<f32>,
    i: usize,
    low: f32,
}

impl Echo {
    fn new(rate: f32, ms: f32) -> Echo {
        Echo { buf: vec![0.0; (rate * ms / 1000.0) as usize], i: 0, low: 0.0 }
    }
    fn comb(&mut self, x: f32) -> f32 {
        let y = self.buf[self.i];
        self.low += (y - self.low) * 0.55;
        self.buf[self.i] = x + self.low * 0.8;
        self.i = (self.i + 1) % self.buf.len();
        y
    }
    fn pass(&mut self, x: f32) -> f32 {
        let y = self.buf[self.i];
        self.buf[self.i] = x + y * 0.5;
        self.i = (self.i + 1) % self.buf.len();
        y - x * 0.5
    }
}

pub struct Audio {
    rate: f32,
    notes: Vec<Note>,
    combs: [Vec<Echo>; 2],
    passes: [Vec<Echo>; 2],
    track: usize,
    bar: usize,
    /// Seconds until the next bar.
    wait: f32,
    music: f32,
    sound: f32,
    gain: f32,
    muffle: f32,
    muffled: bool,
    low: [f32; 2],
    rng: Rng,
    noise: f32,
}

impl Audio {
    pub fn new(rate: u32) -> Audio {
        let r = rate as f32;
        let make = |ms: [f32; 4], d: f32| ms.iter().map(|m| Echo::new(r, m + d)).collect::<Vec<_>>();
        Audio {
            rate: r, notes: Vec::with_capacity(64),
            combs: [make([29.7, 37.1, 41.1, 43.7], 0.0), make([29.7, 37.1, 41.1, 43.7], 0.7)],
            passes: [vec![Echo::new(r, 5.0), Echo::new(r, 1.7)], vec![Echo::new(r, 5.3), Echo::new(r, 1.9)]],
            track: 0, bar: 0, wait: 0.4, music: 0.7, sound: 0.8, gain: 0.0, muffle: 0.0, muffled: false, low: [0.0; 2], rng: Rng(99), noise: 0.0,
        }
    }

    pub fn set(&mut self, music: f32, sound: f32, track: usize, muffled: bool) {
        (self.music, self.sound, self.muffled) = (music, sound, muffled);
        if track != self.track {
            self.track = track.min(TRACKS.len() - 1);
            self.bar = 0;
            self.wait = 0.25;
            // Let what still sounds fade quickly.
            self.notes.iter_mut().filter(|n| n.music).for_each(|n| n.len = n.len.min(n.at.max(0.0) + 0.4));
        }
    }

    fn play(&mut self, wave: Wave, at: f32, f: (f32, f32), attack: f32, len: f32, vol: f32) {
        if self.notes.len() < 60 {
            let pan = self.rng.range(-0.15, 0.15);
            self.notes.push(Note { wave, f0: f.0, f1: f.1, at: -at, attack, len, vol, pan, phase: 0.0, low: 0.0, music: false });
        }
    }

    fn tune(&mut self, wave: Wave, notes: &[(f32, f32)], len: f32, vol: f32) {
        for (at, n) in notes {
            self.play(wave, *at, (pitch(*n), pitch(*n)), 0.004, len, vol);
        }
    }

    pub fn cue(&mut self, c: Cue) {
        use Wave::*;
        match c {
            Cue::Tap => self.play(Sine, 0.0, (520.0, 380.0), 0.002, 0.07, 0.22),
            Cue::Pick => { self.play(Sine, 0.0, (300.0, 520.0), 0.004, 0.09, 0.25); self.play(Noise, 0.0, (2500.0, 1200.0), 0.002, 0.04, 0.12) }
            Cue::Drop => { self.play(Sine, 0.05, (190.0, 110.0), 0.002, 0.13, 0.4); self.play(Noise, 0.05, (900.0, 300.0), 0.002, 0.08, 0.22) }
            Cue::Snap => {
                self.play(Noise, 0.0, (5200.0, 2500.0), 0.001, 0.03, 0.4);
                self.play(Sine, 0.01, (240.0, 150.0), 0.002, 0.12, 0.45);
                self.tune(Glass, &[(0.03, 79.0)], 0.5, 0.12);
            }
            Cue::Scrap => { for (t, f) in [(0.05, 420.0), (0.13, 610.0), (0.19, 350.0)] { self.play(Square, t, (f, f * 0.8), 0.001, 0.06, 0.06); self.play(Noise, t, (3500.0, 1500.0), 0.001, 0.05, 0.22) } }
            Cue::Refuse => { self.play(Sine, 0.0, (180.0, 150.0), 0.003, 0.09, 0.4); self.play(Sine, 0.11, (150.0, 120.0), 0.003, 0.12, 0.4) }
            Cue::Rub => { let f = self.rng.range(1800.0, 2800.0); self.play(Noise, 0.0, (f, f * 0.6), 0.05, 0.16, 0.16) }
            Cue::Glue => { let f = self.rng.range(300.0, 420.0); self.play(Sine, 0.0, (f, f * 1.5), 0.03, 0.12, 0.1) }
            Cue::Spot(n) => self.tune(Glass, &[(0.0, [72.0, 74.0, 76.0, 79.0, 81.0, 84.0][(n.max(1) as usize - 1) % 6])], 0.7, 0.22),
            Cue::Healed => self.tune(Glass, &[(0.0, 84.0), (0.08, 88.0), (0.16, 91.0)], 1.2, 0.2),
            Cue::Ratchet(t) => { let f = 900.0 + 700.0 * t; self.play(Noise, 0.0, (f * 4.0, f * 2.0), 0.001, 0.022, 0.4); self.play(Square, 0.0, (f, f * 0.7), 0.001, 0.018, 0.05) }
            Cue::ScrewOut => { self.play(Sine, 0.0, (400.0, 900.0), 0.002, 0.09, 0.28); self.tune(Glass, &[(0.18, 93.0), (0.26, 90.0)], 0.25, 0.08) }
            Cue::ScrewIn => { self.play(Noise, 0.0, (3000.0, 900.0), 0.001, 0.05, 0.4); self.play(Sine, 0.0, (300.0, 190.0), 0.002, 0.1, 0.4); self.tune(Glass, &[(0.02, 84.0)], 0.4, 0.09) }
            Cue::Ready => self.tune(Keys, &[(0.0, 72.0), (0.12, 76.0), (0.24, 79.0)], 1.4, 0.24),
            Cue::Win => self.tune(Keys, &[(0.9, 60.0), (0.9, 67.0), (1.05, 72.0), (1.2, 76.0), (1.35, 79.0), (1.6, 84.0)], 2.6, 0.2),
            Cue::Voice(v) => self.voice(v),
            Cue::Oil => { self.play(Sine, 0.0, (520.0, 1150.0), 0.004, 0.07, 0.24); self.play(Sine, 0.09, (700.0, 1500.0), 0.004, 0.05, 0.1) }
            Cue::Solder => { let f = self.rng.range(5200.0, 7000.0); self.play(Noise, 0.0, (f, f * 0.7), 0.06, 0.4, 0.13) }
            Cue::Wind => { let f = self.rng.range(1300.0, 1700.0); self.play(Noise, 0.0, (f * 2.0, f), 0.001, 0.03, 0.26); self.play(Sine, 0.0, (f * 0.3, f * 0.2), 0.002, 0.04, 0.1) }
            Cue::Stretch(t) => { let f = 260.0 + 420.0 * t; self.play(Sine, 0.0, (f, f * 1.12), 0.004, 0.07, 0.16); self.play(Noise, 0.0, (f * 9.0, f * 6.0), 0.002, 0.03, 0.1) }
            Cue::Static(t) => {
                // The hiss gives way to the station.
                let f = self.rng.range(1800.0, 4200.0);
                self.play(Noise, 0.0, (f, f * 0.7), 0.03, 0.3, 0.26 * (1.0 - t * t));
                self.play(Sine, 0.0, (1900.0 - 1450.0 * t, 1800.0 - 1360.0 * t), 0.04, 0.26, 0.05 + 0.05 * (1.0 - t));
                if t > 0.45 {
                    let n = [60.0, 64.0, 67.0, 72.0][(t * 16.0) as usize % 4];
                    self.tune(Keys, &[(0.02, n)], 0.6, 0.26 * t);
                }
            }
            Cue::Purr => for i in 0..22 {
                let f = if i < 11 { 420.0 } else { 330.0 };
                self.play(Noise, i as f32 * 0.045, (f, f * 0.6), 0.008, 0.03, 0.5 * (0.4 + 0.6 * (i as f32 / 21.0 * 3.1).sin()));
            },
            Cue::Listen(s, loud) => match s {
                Sound::Fine => { self.play(Sine, 0.0, (62.0, 54.0), 0.02, 0.14, 0.5 * loud); self.play(Sine, 0.2, (56.0, 48.0), 0.02, 0.16, 0.36 * loud) }
                Sound::Clicks => { self.play(Noise, 0.0, (5600.0, 2600.0), 0.001, 0.018, 0.6 * loud); self.play(Square, 0.0, (1500.0, 900.0), 0.001, 0.014, 0.08 * loud); self.play(Sine, 0.0, (330.0, 210.0), 0.001, 0.05, 0.24 * loud) }
                Sound::Buzzes => { self.play(Square, 0.0, (98.0, 96.0), 0.03, 0.24, 0.11 * loud); self.play(Square, 0.0, (197.0, 194.0), 0.03, 0.24, 0.05 * loud); self.play(Noise, 0.0, (3800.0, 3200.0), 0.03, 0.22, 0.07 * loud) }
                Sound::Creaks => { let f = self.rng.range(420.0, 560.0); self.play(Square, 0.0, (f, f * 1.5), 0.05, 0.3, 0.04 * loud); self.play(Noise, 0.0, (f * 5.0, f * 7.0), 0.06, 0.32, 0.14 * loud) }
                // Only a very faint breath: here nothing moves any more.
                Sound::Silence => self.play(Noise, 0.0, (240.0, 180.0), 0.3, 0.8, 0.03),
            },
            Cue::Tool => { self.play(Sine, 0.22, (260.0, 170.0), 0.002, 0.08, 0.26); self.play(Noise, 0.22, (1400.0, 500.0), 0.002, 0.06, 0.16) }
        }
    }

    /// The sound an object makes once it works again.
    fn voice(&mut self, v: V) {
        use Wave::*;
        match v {
            V::Click => { self.play(Noise, 0.0, (4500.0, 1500.0), 0.001, 0.03, 0.6); self.play(Sine, 0.0, (700.0, 300.0), 0.001, 0.05, 0.4) }
            V::Tick => for i in 0..10 { self.play(Noise, i as f32 * 0.25, (if i % 2 == 0 { 6500.0 } else { 4800.0 }, 3000.0), 0.001, 0.025, 0.42) },
            V::Bell => for i in 0..18 { self.tune(Glass, &[(0.25 + i as f32 * 0.075, if i % 2 == 0 { 91.0 } else { 88.0 })], 0.3, 0.16) },
            V::Ring => for i in 0..2 { for k in 0..9 { self.tune(Glass, &[(i as f32 * 1.0 + k as f32 * 0.06, if k % 2 == 0 { 86.0 } else { 83.0 })], 0.35, 0.15) } },
            V::Song => {
                self.play(Noise, 0.0, (3000.0, 2500.0), 0.3, 2.8, 0.05);
                self.tune(Keys, &[(0.2, 67.0), (0.55, 72.0), (0.9, 76.0), (1.25, 74.0), (1.6, 72.0), (1.95, 69.0), (2.3, 72.0)], 0.8, 0.26);
            }
            V::MusicBox => self.tune(Glass, &[(0.1, 79.0), (0.4, 84.0), (0.7, 88.0), (1.0, 86.0), (1.3, 84.0), (1.6, 81.0), (1.9, 84.0), (2.2, 91.0)], 1.4, 0.2),
            V::Shutter => for t in [0.1, 0.9] {
                self.play(Noise, t, (6000.0, 2500.0), 0.001, 0.035, 0.6);
                self.play(Noise, t + 0.09, (4000.0, 1200.0), 0.001, 0.05, 0.5);
            },
            V::Arcade => for (i, n) in [72.0, 76.0, 79.0, 84.0, 79.0, 84.0, 88.0, 96.0].into_iter().enumerate() {
                self.play(Square, 0.1 + i as f32 * 0.1, (pitch(n), pitch(n)), 0.002, 0.1, 0.07);
            },
            V::Radio => {
                self.play(Noise, 0.0, (1500.0, 6000.0), 0.02, 0.8, 0.2);
                self.play(Sine, 0.2, (900.0, 2200.0), 0.05, 0.5, 0.05);
                self.tune(Keys, &[(0.9, 64.0), (0.9, 67.0), (1.3, 71.0), (1.7, 69.0), (2.1, 67.0), (2.1, 60.0)], 1.0, 0.2);
            }
            V::Whirr => for i in 0..26 { self.play(Noise, i as f32 * 0.09, (1600.0, 900.0), 0.004, 0.05, 0.22) },
            V::Chime => self.tune(Glass, &[(0.1, 76.0), (0.28, 83.0), (0.46, 88.0)], 1.5, 0.24),
        }
    }

    /// Writes down the next bar of the song.
    fn compose(&mut self) {
        let t = &TRACKS[self.track];
        let beat = 60.0 / t.bpm;
        let n = t.chords.len();
        let (bar, round) = (self.bar % n, self.bar / n);
        self.bar += 1;
        self.wait += beat * t.beats as f32;
        let chord = t.chords[bar];
        let length = beat * t.beats as f32;
        // Arrangement over four rounds: chords alone, melody, melody an octave higher and sparse, rest.
        let part = round % 4;
        let mut add = |rng: &mut Rng, wave, at: f32, note: f32, attack, len, vol: f32, pan| {
            let f = pitch(note);
            let at = at + rng.range(0.0, 0.018);
            self.notes.push(Note { wave, f0: f, f1: f, at: -at, attack, len, vol: vol * rng.range(0.85, 1.0), pan, phase: rng.unit(), low: 0.0, music: true });
        };
        let mut rng = self.rng;
        for (i, c) in chord.iter().skip(1).enumerate() {
            add(&mut rng, Wave::Pad, 0.0, *c as f32, 0.9, length + 1.3, 0.055, [-0.5, 0.0, 0.5][i]);
        }
        add(&mut rng, Wave::Bass, 0.0, chord[0] as f32, 0.02, length * 0.6, 0.2, 0.0);
        if t.beats == 4 && part != 3 {
            add(&mut rng, Wave::Bass, beat * 2.5, chord[0] as f32 + if bar % 2 == 0 { 7.0 } else { 0.0 }, 0.02, beat * 1.2, 0.12, 0.0);
        }
        // Broken chord, changing a little every time.
        let steps = t.beats * 2;
        for s in 0..steps {
            if rng.unit() < if part == 3 { 0.45 } else { 0.72 } {
                let c = chord[1 + (s * 2 + bar + rng.below(2)) % 3] as f32;
                add(&mut rng, Wave::Keys, s as f32 * beat * 0.5, c, 0.004, 1.5, if s % t.beats == 0 { 0.07 } else { 0.045 }, if s % 2 == 0 { -0.35 } else { 0.3 });
            }
        }
        if part == 1 || part == 2 {
            for (_, at, note, len) in t.melody.iter().filter(|m| m.0 as usize == bar) {
                if part == 2 && rng.unit() < 0.25 {
                    continue;
                }
                let up = if part == 2 { 12.0 } else { 0.0 };
                add(&mut rng, if part == 2 { Wave::Glass } else { t.lead }, at * beat, *note as f32 + up, 0.006, len * beat + 1.1, if part == 2 { 0.055 } else { 0.12 }, 0.08);
            }
        }
        self.rng = rng;
    }

    fn white(&mut self) -> f32 {
        self.rng.unit() * 2.0 - 1.0
    }

    /// Fills interleaved stereo samples.
    pub fn fill(&mut self, out: &mut [i16]) {
        let frames = out.len() / 2;
        let dt = 1.0 / self.rate;
        if self.music > 0.001 {
            self.wait -= frames as f32 * dt;
            while self.wait < 0.3 {
                // Notes are placed relative to the start of this buffer.
                let start = self.wait + frames as f32 * dt;
                let first = self.notes.len();
                self.compose();
                self.notes[first..].iter_mut().for_each(|n| n.at -= start.max(0.0));
            }
        }
        let mut dry = vec![[0f32; 2]; frames];
        let mut wet = vec![0f32; frames];
        let mut notes = std::mem::take(&mut self.notes);
        for n in &mut notes {
            let vol = if n.music { self.music } else { self.sound };
            let (l, r) = ((1.0 - n.pan) * 0.5 * 1.4, (1.0 + n.pan) * 0.5 * 1.4);
            let send = match n.wave { Wave::Pad => 0.5, Wave::Keys | Wave::Glass => 0.45, Wave::Bass => 0.05, _ => 0.12 };
            let cutoff = (1.0 - (-TAU * 900.0 * dt).exp()).min(1.0);
            let mut noise = self.rng;
            for i in 0..frames {
                n.at += dt;
                if n.at < 0.0 {
                    continue;
                }
                if n.at > n.len {
                    break;
                }
                let k = n.at / n.len;
                let f = n.f0 + (n.f1 - n.f0) * k;
                n.phase += f * dt;
                if n.phase > 64.0 {
                    n.phase -= 64.0;
                }
                let up = (n.at / n.attack).min(1.0);
                let release = ((n.len - n.at) * 12.0).min(1.0);
                let p = n.phase;
                let v = match n.wave {
                    Wave::Pad => {
                        let tri = |p: f32| 4.0 * (p - p.floor() - 0.5).abs() - 1.0;
                        let x = tri(p) + tri(p * 1.0045 + 0.3);
                        n.low += (x - n.low) * cutoff;
                        n.low * up * ((n.len - n.at) / 1.3).min(1.0)
                    }
                    Wave::Keys => {
                        let e = (-n.at * 2.6).exp();
                        (sine(p + 0.12 * e * sine(p)) + 0.22 * e * sine(p * 2.0) + 0.05 * (-n.at * 14.0).exp() * sine(p * 7.0)) * e * up
                    }
                    Wave::Glass => (sine(p) * (-n.at * 3.2).exp() + 0.35 * sine(p * 2.756) * (-n.at * 9.0).exp() + 0.12 * sine(p * 5.4) * (-n.at * 18.0).exp()) * up,
                    Wave::Bass => (sine(p) + 0.18 * sine(p * 2.0)) * (-n.at * 1.1).exp() * up,
                    Wave::Sine => sine(p) * up * (1.0 - k),
                    Wave::Square => if p.fract() < 0.5 { up * (1.0 - k) } else { -up * (1.0 - k) },
                    Wave::Noise => {
                        let a = 1.0 - (-TAU * f * dt).exp();
                        n.low += (noise.unit() * 2.0 - 1.0 - n.low) * a;
                        n.low * up * (1.0 - k) * 1.6
                    }
                } * n.vol * release;
                let v = v * vol;
                dry[i][0] += v * l;
                dry[i][1] += v * r;
                wet[i] += v * send;
            }
            self.rng = noise;
        }
        notes.retain(|n| n.at < n.len);
        self.notes = notes;

        let t = &TRACKS[self.track];
        for i in 0..frames {
            self.gain += (1.0 - self.gain) * dt * 1.5;
            self.muffle += (f32::from(self.muffled) - self.muffle) * dt * 4.0;
            // Record crackle and rain
            let w = self.white();
            self.noise += (w - self.noise) * 0.12;
            let mut air = self.noise * 0.03 * t.rain + self.noise * 0.004 * t.crackle;
            if t.crackle > 0.0 && self.rng.roll().is_multiple_of(9000) {
                air += self.rng.range(-0.09, 0.09) * t.crackle;
            }
            if t.rain > 0.0 && self.rng.roll().is_multiple_of(1600) {
                air += self.rng.range(-0.05, 0.05);
            }
            air *= self.music;
            for c in 0..2 {
                let mut e: f32 = self.combs[c].iter_mut().map(|e| e.comb(wet[i])).sum::<f32>() * 0.25;
                for p in &mut self.passes[c] {
                    e = p.pass(e);
                }
                let x = (dry[i][c] + e * 0.8 + air) * self.gain;
                // In a break the music sounds like from the next room.
                let a = 1.0 - self.muffle * 0.93;
                self.low[c] += (x - self.low[c]) * a;
                let y = self.low[c] * (1.0 - 0.25 * self.muffle) * 1.5;
                out[i * 2 + c] = ((y / (1.0 + y.abs() * 0.35)).clamp(-1.0, 1.0) * 32000.0) as i16;
            }
        }
    }
}
