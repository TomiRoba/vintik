//! Small things hidden inside the objects, and their stories.

use crate::canvas::{rect, Canvas, Face, Rect};
use crate::kit::{BRASS, CORAL, CREAM, DARK, GREEN, MUSTARD, NAVY, PLUM, RED, ROSE, SAND, SILVER, SKY, TEAL, WALNUT, WHITE};
use crate::lang::Lang;
use glam::{vec2, Vec2};
use std::collections::BTreeSet;
use std::f32::consts::{PI, TAU};

pub struct Secret {
    /// The object, and the part that covers the thing.
    pub level: &'static str,
    pub under: &'static str,
    pub title: &'static str,
    pub story: &'static str,
    /// Colour behind the picture.
    back: u32,
}

/// One for every object, in the order of the shelf.
pub const ALL: [Secret; 12] = [
    Secret {
        level: "lantern", under: "strap", back: 0xBFE0D3, title: "The very first ticket",
        story: "A tram ticket with the number 000001, folded small and tucked behind the batteries. Otto sold it on his first morning and bought it himself, because nobody else had come yet. The second passenger was a lady from Budapest with a very small suitcase.",
    },
    Secret {
        level: "clock", under: "bridge", back: 0xF6E2A6, title: "A pressed forget-me-not",
        story: "A dry blue flower between the wheels, wrapped in stamp paper. Mr. Varga left one on her counter at the post office every Monday, and never said a word about it. So this is where the last one went.",
    },
    Secret {
        level: "player", under: "cassette", back: 0xC4DDEB, title: "A note behind the tape",
        story: "\"Leon, when you forget the middle part, do not worry. I always forgot it too, and hummed until it came back.\" The handwriting leans to the right, as if it were in a hurry to sing.",
    },
    Secret {
        level: "tram", under: "roof", back: 0xF3C5BC, title: "A tiny photograph",
        story: "Under the roof sits a photo no bigger than a stamp: Grandpa in his driver's cap with a very small Mira on his knee. On the back he wrote: \"My best conductor. Never lets anybody ride without a smile.\"",
    },
    Secret {
        level: "camera", under: "press", back: 0xF6D3B4, title: "A lucky coin",
        story: "An old coin, worn smooth by a thumb. Nadia's father held it whenever he waited for the right light. She says that explains why he was always a little late, and why every picture was worth it.",
    },
    Secret {
        level: "console", under: "card", back: 0xD9CDE8, title: "The secret code",
        story: "A scrap of paper in the cartridge slot: \"Up, up, left, jump. Do not tell Arun!\" Under it, in another pen: \"Arun, I know you will look here one day. Now you may use it. Your sister.\"",
    },
    Secret {
        level: "radio", under: "cloth", back: 0xF6E2A6, title: "Five at the door",
        story: "Five people in woolly hats stand in front of the lodge, and all of them are laughing. Tashi is the one without a moustache. He says the joke was so good that the soup got cold, for the only time that year.",
    },
    Secret {
        level: "musicbox", under: "table", back: 0xD9CDE8, title: "A little key",
        story: "It hangs on a red thread with a paper tag: \"For whoever hums along.\" It fits no lock in the tea house. Hana wears it on her sleeve now, and says that it has opened quite a lot already.",
    },
    Secret {
        level: "watch", under: "back", back: 0xBFE0D3, title: "The smallest timetable",
        story: "Every departure of the lake train is written on a paper as thin as a petal. Beside the last one Stepan's grandfather made a note: \"Wait two more minutes. Somebody is always running.\"",
    },
    Secret {
        level: "phone", under: "back", back: 0xC4DDEB, title: "A four-leaf clover",
        story: "Sam pressed it into the case on the first day as a parcel courier. It has been through rain, two dogs and three hundred stairs a day. Sam is sure it works: the rails broke the glass, but not the phone.",
    },
    Secret {
        level: "telephone", under: "cover", back: 0xF3C5BC, title: "A number on a slip",
        story: "\"Line 3, ask for the lady with the pearls.\" It is the hand of Rosa's husband. He rang the exchange by mistake, she connected the call, and he kept dialling the wrong number for a whole summer.",
    },
    Secret {
        level: "projector", under: "shade", back: 0xF6D3B4, title: "Three frames of film",
        story: "Hold it up to the lamp: two children wave from the platform, and an empty tram waves back with its wipers. Nobody knows who the girl is. The boy is saluting, just as Otto still does every morning.",
    },
];

/// Every text of this module, so that tests can look for missing translations.
pub const TEXTS: &[&str] = &[
    "Found inside", "Tap to put it away", "Finds", "Things that waited inside", "Not found yet",
    ALL[0].title, ALL[1].title, ALL[2].title, ALL[3].title, ALL[4].title, ALL[5].title, ALL[6].title, ALL[7].title, ALL[8].title, ALL[9].title, ALL[10].title, ALL[11].title,
    ALL[0].story, ALL[1].story, ALL[2].story, ALL[3].story, ALL[4].story, ALL[5].story, ALL[6].story, ALL[7].story, ALL[8].story, ALL[9].story, ALL[10].story, ALL[11].story,
];

/// What is hidden in this object.
pub fn of(level: &str) -> Option<usize> {
    ALL.iter().position(|s| s.level == level)
}

/// Seconds until the thing has floated up, and until its card is open.
const FLIGHT: f32 = 1.1;
const OPEN: f32 = 1.45;

/// A find on its way up, and then its story.
pub struct Card {
    which: usize,
    /// Where it came from, in points.
    from: Vec2,
    t: f32,
    /// Seconds left while it goes away.
    leaving: Option<f32>,
}

impl Card {
    pub fn found(which: usize, from: Vec2) -> Card {
        Card { which, from, t: 0.0, leaving: None }
    }

    /// Opens at once, to read it again.
    pub fn again(which: usize) -> Card {
        Card { which, from: Vec2::ZERO, t: FLIGHT, leaving: None }
    }

    /// Whether the card takes this touch, which then puts it away. Before that the hands stay free.
    pub fn touch(&mut self) -> bool {
        if self.leaving.is_none() && self.t >= FLIGHT {
            self.leaving = Some(0.2);
            return true;
        }
        false
    }

    /// Returns false when it is gone.
    pub fn update(&mut self, dt: f32) -> bool {
        self.t += dt;
        if let Some(l) = &mut self.leaving {
            *l -= dt;
            return *l > 0.0;
        }
        true
    }

    pub fn draw(&self, c: &mut Canvas, lang: &Lang, accent: u32) {
        let s = c.safe;
        let secret = &ALL[self.which];
        let gone = self.leaving.map_or(1.0, |l| (l / 0.2).max(0.0));
        let beside = s.w > s.h * 1.3;
        let w = if beside { (s.w - 40.0).min(600.0) } else { (s.w - 32.0).min(400.0) };
        let half = if beside { (s.h * 0.27).min(84.0) } else { (s.h * 0.12).clamp(62.0, 92.0) };
        let left = if beside { half * 2.0 + 44.0 } else { 22.0 };
        let room = w - left - 22.0;
        let (story, title) = (lang.t(secret.story), lang.t(secret.title));
        let mut size = 16.0;
        let tall = |c: &Canvas, size: f32| c.wrap(Face::Body, size, room, story).len() as f32 * size * 1.36 + 104.0;
        let above = if beside { 0.0 } else { half * 2.0 + 12.0 };
        while size > 11.0 && tall(c, size) + above > s.h - 24.0 {
            size -= 0.5;
        }
        let h = (tall(c, size) + above).max(if beside { half * 2.0 + 44.0 } else { 0.0 });
        let r = rect(s.x + (s.w - w) * 0.5, s.y + (s.h - h) * 0.5, w, h);
        let goal = if beside { vec2(r.x + 22.0 + half, r.center().y) } else { vec2(r.center().x, r.y + 20.0 + half) };

        let fly = (self.t / FLIGHT).clamp(0.0, 1.0);
        let open = ((self.t - FLIGHT) / (OPEN - FLIGHT)).clamp(0.0, 1.0);
        let open = (1.0 - (1.0 - open).powi(3)) * gone;
        c.alpha = open;
        c.rrect(rect(-4.0, -4.0, c.size.x + 8.0, c.size.y + 8.0), 0.0, 0x2B1D2E, 0.5);
        c.zoom = (0.9 + 0.1 * open, goal);
        c.shadow(r, 28.0, 20.0, 0.35);
        c.rrect(r, 28.0, c.look.paper, 1.0);
        let (x, mut y) = (r.x + left, r.y + above + 30.0);
        c.text(Face::Bold, 13.0, x, y, 0.0, lang.t("Found inside"), accent, 1.0);
        y += 28.0;
        let big = c.fit(Face::Heading, 25.0, room, title);
        c.text(Face::Heading, big, x, y, 0.0, title, c.look.ink, 1.0);
        c.paragraph(Face::Body, size, rect(x, y + 9.0, room, 0.0), 0.0, story, c.look.ink, 1.0);
        c.text(Face::Bold, 12.5, x, r.y + r.h - 15.0, 0.0, lang.t("Tap to put it away"), c.look.soft, 1.0);
        c.zoom = (1.0, Vec2::ZERO);

        // The thing itself is there from the start: it rises and grows.
        let k = fly * fly * (3.0 - 2.0 * fly);
        let p = self.from.lerp(goal, k) + vec2((fly * 9.0).sin() * 9.0, -46.0 * (fly * PI).sin()) * (1.0 - open);
        c.alpha = (fly * 6.0).min(1.0) * gone;
        let size = half * (0.16 + 0.84 * k);
        for i in 0..10 {
            // Sparks around it on the way.
            let a = i as f32 * 2.4;
            let life = (fly * 2.2 + i as f32 * 0.31).fract();
            c.circle(p + Vec2::from_angle(a) * size * (0.7 + life * 1.1), (1.0 - life) * 4.0, if i % 2 == 0 { MUSTARD } else { WHITE }, (1.0 - life) * (1.0 - open));
        }
        picture(c, self.which, p, size);
        c.alpha = 1.0;
    }
}

/// Rows and columns of the page with all finds.
struct Grid {
    columns: usize,
    cell: Vec2,
    left: f32,
    top: f32,
}

const GAP: f32 = 14.0;

fn grid(c: &Canvas) -> Grid {
    let s = c.safe;
    let columns = (((s.w - 20.0) / 150.0) as usize).clamp(2, 6);
    let w = ((s.w - 32.0 + GAP) / columns as f32 - GAP).min(190.0);
    Grid { columns, cell: vec2(w, w * 0.8 + 50.0), left: s.x + (s.w - (w + GAP) * columns as f32 + GAP) * 0.5, top: s.y + 94.0 }
}

/// How far the page can be scrolled.
pub fn depth(c: &Canvas) -> f32 {
    let g = grid(c);
    let rows = ALL.len().div_ceil(g.columns) as f32;
    (g.top + rows * (g.cell.y + GAP) + 10.0 - c.safe.y - c.safe.h).max(0.0)
}

/// All finds on one page. Returns the one that was tapped.
pub fn page(c: &mut Canvas, lang: &Lang, finds: &BTreeSet<String>, scroll: f32) -> Option<usize> {
    let s = c.safe;
    c.rrect(rect(-4.0, -4.0, c.size.x + 8.0, c.size.y + 8.0), 0.0, c.look.wall, 1.0);
    c.text(Face::Heading, 34.0, s.x + 78.0, s.y + 48.0 - scroll, 0.0, lang.t("Finds"), c.look.ink, 1.0);
    let line = format!("{}: {} / {}", lang.t("Things that waited inside"), count(finds), ALL.len());
    let size = c.fit(Face::Body, 15.0, s.w - 92.0, &line);
    c.text(Face::Body, size, s.x + 79.0, s.y + 72.0 - scroll, 0.0, &line, c.look.soft, 1.0);
    let g = grid(c);
    let mut tapped = None;
    for (i, secret) in ALL.iter().enumerate() {
        let r = rect(g.left + (i % g.columns) as f32 * (g.cell.x + GAP), g.top + (i / g.columns) as f32 * (g.cell.y + GAP) - scroll, g.cell.x, g.cell.y);
        if r.y > c.size.y || r.y + r.h < 0.0 {
            continue;
        }
        let known = finds.contains(secret.level);
        let (tap, held) = if known { c.press(400 + i as u32, r) } else { (false, false) };
        if held {
            c.zoom = (0.97, r.center());
        }
        c.shadow(r, 22.0, 8.0, 0.14);
        c.rrect(r, 22.0, c.look.paper, 1.0);
        let m = vec2(r.center().x, r.y + 8.0 + g.cell.x * 0.4);
        let d = g.cell.x * 0.4;
        picture(c, i, m, d);
        if !known {
            // Only its shape can be guessed.
            c.rrect(square(m, d + 0.5), d * 0.24, c.look.line, 0.88);
        }
        let name = lang.t(if known { secret.title } else { "Not found yet" });
        // Long names take two lines.
        let lines = c.wrap(Face::Bold, 12.5, g.cell.x - 16.0, name);
        for (k, l) in lines.iter().take(2).enumerate() {
            let y = r.y + r.h - if lines.len() > 1 { 24.0 - k as f32 * 15.0 } else { 16.0 };
            c.text(Face::Bold, 12.5, m.x, y, 0.5, l, if known { c.look.ink } else { c.look.soft }, 1.0);
        }
        c.zoom = (1.0, Vec2::ZERO);
        if tap {
            tapped = Some(i);
        }
    }
    tapped
}

pub fn count(finds: &BTreeSet<String>) -> usize {
    ALL.iter().filter(|s| finds.contains(s.level)).count()
}

fn square(m: Vec2, half: f32) -> Rect {
    rect(m.x - half, m.y - half, half * 2.0, half * 2.0)
}

/// The painted picture of a find, `r` is half of its side.
fn picture(c: &mut Canvas, which: usize, m: Vec2, r: f32) {
    c.rrect(square(m, r), r * 0.24, ALL[which].back, 1.0);
    let at = |x: f32, y: f32| m + vec2(x, y) * r;
    // Turned rectangles around a middle; everything on a sheet turns with it.
    let sheet = |c: &mut Canvas, turn: f32, x: f32, y: f32, w: f32, h: f32, col: u32| {
        let d = Vec2::from_angle(turn);
        let p = [(-w, -h), (w, -h), (w, h), (-w, h)].map(|(a, b)| m + d.rotate(vec2(x + a * 0.5, y + b * 0.5)) * r);
        c.poly(&p, col, 1.0);
    };
    let on = |turn: f32, x: f32, y: f32| m + Vec2::from_angle(turn).rotate(vec2(x, y)) * r;
    let lines = |c: &mut Canvas, turn: f32, rows: &[(f32, f32, f32)], col: u32| {
        for (y, a, b) in rows {
            // Handwriting: small waves.
            let n = ((b - a) * 14.0) as usize;
            for i in 0..n {
                let p = |i: usize| on(turn, a + (b - a) * i as f32 / n as f32, y + if i.is_multiple_of(2) { 0.022 } else { -0.022 });
                c.line(p(i), p(i + 1), r * 0.028, col, 1.0);
            }
        }
    };
    let person = |c: &mut Canvas, x: f32, y: f32, k: f32, coat: u32, hair: u32, cap: bool| {
        c.oval(at(x, y + 0.34 * k), vec2(0.2, 0.24) * k * r, 0.0, coat, 1.0);
        c.circle(at(x, y), 0.13 * k * r, 0xEBC0A4, 1.0);
        c.oval(at(x, y - 0.09 * k), vec2(0.14, 0.075) * k * r, 0.0, if cap { NAVY } else { hair }, 1.0);
        if cap {
            c.line(at(x - 0.12 * k, y - 0.045 * k), at(x + 0.17 * k, y - 0.045 * k), 0.035 * k * r, DARK, 1.0);
        }
    };
    match which {
        // Ticket
        0 => {
            sheet(c, -0.2, 0.02, 0.05, 1.42, 0.72, 0x9FBFB2);
            sheet(c, -0.2, 0.0, 0.0, 1.42, 0.72, CREAM);
            sheet(c, -0.2, 0.0, -0.24, 1.42, 0.13, CORAL);
            c.text(Face::Bold, r * 0.27, m.x, m.y + r * 0.13, 0.5, "000001", DARK, 1.0);
            for i in 0..9 {
                c.circle(on(-0.2, 0.42, -0.14 + i as f32 * 0.055), r * 0.013, WALNUT, 1.0);
            }
            c.circle(on(-0.2, 0.58, 0.1), r * 0.06, ALL[0].back, 1.0);
            lines(c, -0.2, &[(0.24, -0.6, 0.2)], 0x9A8A88);
        }
        // Flower
        1 => {
            sheet(c, 0.12, 0.0, 0.0, 1.1, 1.44, WHITE);
            c.line(at(0.05, 0.6), at(0.0, -0.1), r * 0.045, GREEN, 1.0);
            c.oval(at(0.18, 0.3), vec2(0.19, 0.07) * r, -0.6, GREEN, 1.0);
            c.oval(at(-0.12, 0.42), vec2(0.16, 0.06) * r, 0.6, GREEN, 1.0);
            for (x, y, k) in [(0.0, -0.22, 1.0), (-0.3, 0.02, 0.6), (0.28, 0.0, 0.55)] {
                if k < 1.0 {
                    c.line(at(x, y), at(0.03, 0.22), r * 0.03, GREEN, 1.0);
                }
                for i in 0..5 {
                    c.circle(at(x, y) + Vec2::from_angle(i as f32 / 5.0 * TAU - 1.57) * r * 0.17 * k, r * 0.13 * k, 0x6F92D0, 1.0);
                }
                c.circle(at(x, y), r * 0.08 * k, MUSTARD, 1.0);
            }
        }
        // Note
        2 => {
            sheet(c, 0.13, 0.04, 0.05, 1.2, 1.3, 0xA4C0D0);
            sheet(c, 0.08, 0.0, 0.0, 1.2, 1.3, WHITE);
            lines(c, 0.08, &[(-0.42, -0.45, 0.0), (-0.24, -0.45, 0.42), (-0.08, -0.45, 0.45), (0.08, -0.45, 0.2)], NAVY);
            c.oval(at(0.1, 0.42), vec2(0.09, 0.07) * r, -0.3, CORAL, 1.0);
            c.line(at(0.18, 0.4), at(0.18, 0.14), r * 0.035, CORAL, 1.0);
            c.line(at(0.18, 0.14), at(0.32, 0.22), r * 0.05, CORAL, 1.0);
        }
        // Grandpa and Mira
        3 => {
            sheet(c, -0.07, 0.0, 0.0, 1.24, 1.44, WHITE);
            sheet(c, -0.07, 0.0, -0.1, 1.04, 1.04, SAND);
            person(c, -0.1, -0.24, 1.35, NAVY, WHITE, true);
            c.oval(at(-0.1, -0.15), vec2(0.1, 0.035) * r, 0.0, WHITE, 1.0);
            person(c, 0.2, 0.06, 0.85, RED, WALNUT, false);
            lines(c, -0.07, &[(0.58, -0.35, 0.3)], 0x9A8A88);
        }
        // Coin
        4 => {
            c.oval(at(0.05, 0.1), vec2(0.62, 0.62) * r, 0.0, 0xCF9E78, 1.0);
            c.circle(m, r * 0.62, BRASS, 1.0);
            c.circle(m, r * 0.52, 0xE6BE6A, 1.0);
            for i in 0..28 {
                let d = Vec2::from_angle(i as f32 / 28.0 * TAU) * r;
                c.line(m + d * 0.545, m + d * 0.585, r * 0.02, 0xA87A34, 1.0);
            }
            c.text(Face::Heading, r * 0.72, m.x, m.y + r * 0.24, 0.5, "1", 0xA87A34, 1.0);
            c.arc(m, r * 0.43, -2.6, -1.7, r * 0.05, WHITE, 0.7);
        }
        // Code
        5 => {
            sheet(c, -0.1, 0.0, 0.0, 1.4, 1.0, 0xFFF1B8);
            for (i, a) in [-PI * 0.5, -PI * 0.5, PI, 0.0].into_iter().enumerate() {
                let p = on(-0.1, -0.48 + i as f32 * 0.32, -0.2);
                if i == 3 {
                    c.circle(p, r * 0.12, CORAL, 1.0);
                    continue;
                }
                let d = Vec2::from_angle(a) * r * 0.13;
                c.line(p - d, p + d, r * 0.055, PLUM, 1.0);
                c.line(p + d, p + d.rotate(vec2(0.0, 0.8)) * 0.8, r * 0.055, PLUM, 1.0);
                c.line(p + d, p + d.rotate(vec2(0.0, -0.8)) * 0.8, r * 0.055, PLUM, 1.0);
            }
            lines(c, -0.1, &[(0.14, -0.55, 0.5), (0.3, -0.55, 0.25)], TEAL);
        }
        // Drivers
        6 => {
            sheet(c, 0.05, 0.0, 0.0, 1.6, 1.2, WHITE);
            sheet(c, 0.05, 0.0, 0.0, 1.46, 1.06, SKY);
            c.rrect(rect(m.x - r * 0.62, m.y - r * 0.42, r * 1.24, r * 0.66), r * 0.07, RED, 1.0);
            for i in 0..4 {
                c.rrect(rect(m.x + r * (-0.54 + i as f32 * 0.28), m.y - r * 0.34, r * 0.22, r * 0.2), r * 0.03, CREAM, 1.0);
            }
            for (i, x) in [-0.5, -0.25, 0.0, 0.25, 0.5].into_iter().enumerate() {
                person(c, x, if i % 2 == 0 { 0.06 } else { 0.0 }, 0.72, [NAVY, TEAL][i % 2], DARK, true);
            }
        }
        // Key
        7 => {
            sheet(c, 0.3, -0.24, 0.42, 0.62, 0.32, CREAM);
            c.line(at(-0.33, -0.18), at(-0.42, 0.24), r * 0.03, RED, 1.0);
            c.line(at(-0.24, -0.14), at(-0.42, 0.24), r * 0.03, RED, 1.0);
            lines(c, 0.3, &[(0.38, -0.46, -0.04), (0.47, -0.46, -0.14)], DARK);
            for (w, col) in [(0.13, 0x9A7434), (0.09, BRASS)] {
                c.arc(at(-0.2, -0.3), r * 0.2, 0.0, TAU, r * w, col, 1.0);
                c.line(at(-0.06, -0.16), at(0.5, 0.4), r * w, col, 1.0);
                c.line(at(0.44, 0.34), at(0.56, 0.22), r * w, col, 1.0);
                c.line(at(0.3, 0.2), at(0.4, 0.1), r * w, col, 1.0);
            }
        }
        // Timetable
        8 => {
            sheet(c, 0.06, 0.0, 0.0, 1.16, 1.5, CREAM);
            c.circle(on(0.06, 0.0, -0.52), r * 0.15, RED, 1.0);
            c.text(Face::Bold, r * 0.22, on(0.06, 0.0, -0.52).x, on(0.06, 0.0, -0.44).y, 0.5, "9", WHITE, 1.0);
            for i in 0..6 {
                for k in 0..3 {
                    sheet(c, 0.06, -0.34 + k as f32 * 0.34, -0.26 + i as f32 * 0.12, 0.22, 0.045, if k == 0 { TEAL } else { 0xA99B94 });
                }
            }
            c.arc(on(0.06, 0.34, 0.34), r * 0.13, 0.0, TAU, r * 0.03, RED, 1.0);
            lines(c, 0.06, &[(0.58, -0.42, 0.42)], RED);
        }
        // Clover
        9 => {
            c.line(at(0.0, 0.0), at(0.16, 0.66), r * 0.06, 0x3F7A48, 1.0);
            for i in 0..4 {
                let d = Vec2::from_angle(i as f32 / 4.0 * TAU + 0.6);
                for s in [-1.0, 1.0] {
                    c.circle(at(0.0, -0.1) + (d * 0.32 + d.perp() * 0.125 * s) * r, r * 0.17, GREEN, 1.0);
                }
                c.line(at(0.0, -0.1), at(0.0, -0.1) + d * r * 0.3, r * 0.17, GREEN, 1.0);
                c.line(at(0.0, -0.1), at(0.0, -0.1) + d * r * 0.36, r * 0.022, 0x9CCB94, 1.0);
            }
        }
        // Number
        10 => {
            sheet(c, -0.12, 0.0, 0.0, 1.46, 0.96, WHITE);
            sheet(c, -0.12, -0.6, 0.0, 0.03, 0.96, ROSE);
            c.text(Face::Heading, r * 0.42, m.x + r * 0.06, m.y - r * 0.02, 0.5, "3 - 07", NAVY, 1.0);
            lines(c, -0.12, &[(0.2, -0.45, 0.5), (0.34, -0.45, 0.1)], NAVY);
            for i in 0..5 {
                c.circle(on(-0.12, 0.24 + i as f32 * 0.08, 0.35 + ((i as f32 - 2.0) * 0.25).powi(2) * -0.12), r * 0.035, 0xDCD3E4, 1.0);
            }
        }
        // Film
        _ => {
            sheet(c, 0.1, 0.0, 0.0, 0.92, 1.72, DARK);
            for i in 0..8 {
                for x in [-0.38, 0.38] {
                    sheet(c, 0.1, x, -0.74 + i as f32 * 0.21, 0.08, 0.1, ALL[11].back);
                }
            }
            for i in 0..3 {
                let y = -0.54 + i as f32 * 0.54;
                sheet(c, 0.1, 0.0, y, 0.6, 0.46, [0xF2D9A0, SAND, 0xE9C88A][i]);
                let p = |x: f32, dy: f32| (on(0.1, x, y + dy) - m) / r;
                let (a, b) = (p(-0.13, -0.04), p(0.13, 0.0));
                person(c, a.x, a.y, 0.52, CORAL, WALNUT, false);
                person(c, b.x, b.y, 0.48, TEAL, DARK, i == 2);
                let wave = p(-0.26, -0.12 + i as f32 * 0.03);
                c.line(at(a.x - 0.06, a.y + 0.12), at(wave.x, wave.y), r * 0.04, CORAL, 1.0);
            }
            c.line(on(0.1, -0.46, -0.6), on(0.1, -0.46, 0.6), r * 0.015, SILVER, 0.6);
        }
    }
}
