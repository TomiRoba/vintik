//! What the time of the year changes: the weather in front of the table, and what lies on it.

use crate::canvas::{Canvas, Rect};
use crate::theme::{rgb, REACH, TABLE};
use glam::{vec2, Vec2, Vec3};
use std::f32::consts::TAU;

/// Every text of this module, so that tests can look for missing translations.
pub const TEXTS: &[&str] = &[];

/// Objects for the holidays. In winter they come first on the shelf.
pub const FESTIVE: &[&str] = &["snowglobe", "nutcracker"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Time { Winter, Spring, Summer, Autumn }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Season {
    pub time: Time,
    /// The weeks around New Year.
    pub lights: bool,
}

impl Season {
    /// From the calendar, none if that is no date.
    pub fn of(month: u32, day: u32) -> Option<Season> {
        if !(1..=31).contains(&day) {
            return None;
        }
        let time = match month {
            12 | 1 | 2 => Time::Winter,
            3..=5 => Time::Spring,
            6..=8 => Time::Summer,
            9..=11 => Time::Autumn,
            _ => return None,
        };
        Some(Season { time, lights: month == 12 && day >= 10 || month == 1 && day <= 14 })
    }
}

/// The order of the shelf: `ids` in their own order, but festive ones first in winter.
pub fn order(ids: &[&str], season: Option<Season>) -> Vec<usize> {
    let first = |i: &usize| season.is_some_and(|s| s.time == Time::Winter) && FESTIVE.contains(&ids[*i]);
    (0..ids.len()).filter(first).chain((0..ids.len()).filter(|i| !first(i))).collect()
}

/// A number from 0 to 1 that belongs to `i` and `k`.
pub(crate) fn chance(i: usize, k: usize) -> f32 {
    let mut h = (i as u32).wrapping_mul(374_761_393) ^ (k as u32 + 7).wrapping_mul(668_265_263);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    ((h ^ (h >> 16)) & 0xFFFF) as f32 / 65535.0
}

const LEAVES: [u32; 4] = [0xE08A3C, 0xC9543A, 0xE8B544, 0xA8643A];

/// Half of the width of a leaf along its length, 0 to 1.
fn leaf_width(u: f32) -> f32 {
    (u.powf(0.75) * std::f32::consts::PI).sin().max(0.0) * 0.42
}

/// The weather, behind the cards. `k` fades it in, `bar` is the free part of the top of the screen.
pub fn weather(c: &mut Canvas, s: Season, dark: bool, t: f32, k: f32) {
    let size = c.size;
    // Falls from above the screen to below it, over and over.
    let fall = |i: usize, speed: f32| {
        let high = size.y + 60.0;
        let way = chance(i, 1) * high + t * speed;
        (vec2(chance(i, 2 + (way / high) as usize) * size.x, way % high - 30.0), way)
    };
    // Wide screens get more of everything.
    let more = (size.x * size.y / 330_000.0).clamp(0.6, 2.0);
    let count = |n: f32| (n * more) as usize;
    match s.time {
        Time::Winter => for i in 0..count(34.0) {
            let near = chance(i, 0);
            let (p, way) = fall(i, 16.0 + 26.0 * near);
            c.circle(p + vec2((way * 0.02 + i as f32).sin() * 14.0, 0.0), 1.1 + 2.1 * near, 0xFFFFFF, k * (0.45 + 0.4 * near));
        },
        Time::Autumn => {
            for i in 0..count(20.0) {
                let (p, _) = fall(i + 50, 420.0 + 160.0 * chance(i, 0));
                let d = vec2(-2.4, 17.0 + 9.0 * chance(i, 0));
                c.line(p, p + d, 1.2, 0xDDE8F2, k * 0.26);
            }
            for i in 0..count(5.0) {
                let (p, way) = fall(i, 26.0 + 14.0 * chance(i, 0));
                let sway = way * 0.017 + i as f32 * 2.0;
                leaf(c, p + vec2(sway.sin() * 38.0, 0.0), 13.0 + 6.0 * chance(i, 9), sway.cos() * 1.1 + i as f32, 0.35 + 0.65 * (sway * 1.7).cos().abs(), LEAVES[i % 4], k * 0.92);
            }
        }
        Time::Spring => for i in 0..count(13.0) {
            let (p, way) = fall(i, 17.0 + 13.0 * chance(i, 0));
            let sway = way * 0.022 + i as f32;
            let r = 3.0 + 2.2 * chance(i, 9);
            c.oval(p + vec2(sway.sin() * 26.0, 0.0), vec2(r, r * (0.35 + 0.35 * (sway * 1.9).sin().abs())), sway * 1.3, [0xFFD3DC, 0xF9B4C4, 0xFFEEF0][i % 3], k * 0.85);
        },
        Time::Summer => for i in 0..count(if dark { 10.0 } else { 18.0 }) {
            // Wanders around its place.
            let (a, b) = (t * (0.13 + 0.1 * chance(i, 3)) + i as f32, t * (0.11 + 0.08 * chance(i, 4)) + i as f32 * 1.7);
            let p = vec2(chance(i, 1), chance(i, 2)) * size + vec2(a.sin(), b.cos()) * 46.0;
            let pulse = 0.5 + 0.5 * (t * (0.8 + chance(i, 5)) + i as f32 * 2.3).sin();
            if dark {
                for (r, a) in [(11.0, 0.1), (6.0, 0.2), (2.2, 0.95)] {
                    c.circle(p, r, 0xE6F27A, k * a * pulse);
                }
            } else {
                c.circle(p, 0.9 + 1.1 * chance(i, 6), 0xFFF3C4, k * (0.25 + 0.45 * pulse));
            }
        },
    }
}

fn leaf(c: &mut Canvas, p: Vec2, len: f32, turn: f32, thin: f32, color: u32, a: f32) {
    let d = Vec2::from_angle(turn);
    let at = |u: f32, side: f32| p + d.rotate(vec2((u - 0.5) * len, side * leaf_width(u) * len * thin));
    let mut out: Vec<Vec2> = (0..=7).map(|i| at(i as f32 / 7.0, -1.0)).collect();
    out.extend((1..7).rev().map(|i| at(i as f32 / 7.0, 1.0)));
    c.poly(&out, color, a);
    c.line(at(-0.25, 0.0), at(0.85, 0.0), 1.0, 0x7A3F2A, a * 0.7);
}

/// A string of lamps along the top of `free`, hanging down by `deep`.
pub fn lights(c: &mut Canvas, free: Rect, deep: f32, t: f32, k: f32) {
    let swags = (free.w / 190.0).round().max(2.0);
    let wide = free.w / swags;
    let at = |x: f32| { let u = (x / wide).fract() * 2.0 - 1.0; vec2(free.x + x, free.y + 1.0 + deep * (1.0 - u * u)) };
    let n = (free.w / 9.0) as usize;
    let step = free.w / n as f32;
    for i in 0..n {
        c.line(at(i as f32 * step), at(((i + 1) as f32 * step).min(free.w - 0.01)), 1.6, 0x3E4A3C, k * 0.9);
    }
    let lamps = (free.w / 27.0) as usize;
    for i in 0..lamps {
        let p = at((i as f32 + 0.5) * free.w / lamps as f32);
        let color = [0xF2C14E, 0xE2725B, 0x7CC6A4, 0x8FC4F0, 0xF3A6C0][i % 5];
        // Every second one gets brighter while the others get darker.
        let on = 0.62 + 0.38 * (t * 1.3 + (i % 2) as f32 * std::f32::consts::PI + (i % 3) as f32 * 0.4).sin();
        for (r, a) in [(15.0, 0.1), (9.5, 0.18)] {
            c.circle(p + vec2(0.0, 6.0), r, color, k * a * on);
        }
        c.line(p, p + vec2(0.0, 2.5), 3.6, 0x3E4A3C, k);
        c.oval(p + vec2(0.0, 7.0), vec2(3.7, 5.2), 0.0, crate::theme::blend(color, 0x4A3A44, 0.4 * (1.0 - on)), k);
        c.circle(p + vec2(-1.1, 5.2), 1.2, 0xFFFFFF, k * 0.75 * on);
    }
}

/// A small mark for festive objects on the shelf.
pub fn flake(c: &mut Canvas, p: Vec2, r: f32, color: u32) {
    for i in 0..6 {
        let d = Vec2::from_angle(i as f32 * TAU / 6.0 + TAU / 12.0);
        c.line(p, p + d * r, r * 0.17, color, 1.0);
        for s in [-0.8, 0.8] {
            c.line(p + d * r * 0.55, p + d * r * 0.55 + Vec2::from_angle(s).rotate(d) * r * 0.34, r * 0.15, color, 1.0);
        }
    }
}

/// Lays frost, leaves or petals onto the picture of a table.
pub fn dress(px: &mut [u8], s: Season, dark: bool) {
    let light = if dark { 0.5 } else { 1.0 };
    let unit = TABLE as f32 / (2.0 * REACH);
    let mut mix = |x: usize, y: usize, c: Vec3, k: f32| {
        for (v, c) in px[(y * TABLE + x) * 3..][..3].iter_mut().zip(c.to_array()) {
            *v = (*v as f32 + (c * 255.0 - *v as f32) * k) as u8;
        }
    };
    let mut lay = |i: usize, at: Vec2, len: f32, wide: f32, color: u32| {
        let d = Vec2::from_angle(chance(i, 21) * TAU);
        // The shadow first.
        for (shift, c, k) in [(vec2(0.05, 0.05), Vec3::new(0.2, 0.14, 0.2), 0.3), (Vec2::ZERO, rgb(color) * light, 0.9)] {
            let m = (at + shift + REACH) * unit;
            let r = len * unit * 0.5;
            for y in (m.y - r).max(0.0) as usize..=((m.y + r) as usize).min(TABLE - 1) {
                for x in (m.x - r).max(0.0) as usize..=((m.x + r) as usize).min(TABLE - 1) {
                    let q = vec2(x as f32, y as f32) - m;
                    let (u, v) = (q.dot(d) / (2.0 * r) + 0.5, q.dot(d.perp()).abs());
                    if (0.0..=1.0).contains(&u) {
                        let edge = (leaf_width(u) * wide * 2.0 * r - v).clamp(0.0, 1.0);
                        // A vein in the middle.
                        mix(x, y, c, k * edge * if v < 0.8 && wide < 1.2 { 0.72 } else { 1.0 });
                    }
                }
            }
        }
    };
    // Left and right of the middle, where the work is. Nothing big lies among the parts in front.
    let place = |i: usize, low: f32| {
        let side = if i.is_multiple_of(2) { 1.0 } else { -1.0 };
        let far = if i.is_multiple_of(3) { 2.3 + 5.5 * chance(i, 31) } else { 1.35 + 1.1 * chance(i, 32) };
        vec2(side * far, -7.0 + (7.0 + low) * (i as f32 * 0.618 + 0.1 * chance(i, 33)).fract())
    };
    match s.time {
        Time::Autumn => (0..22).for_each(|i| lay(i, place(i, -0.6), 0.5 + 0.25 * chance(i, 34), 1.0, LEAVES[i % 4])),
        Time::Spring => (0..44).for_each(|i| lay(i, place(i, 4.0), 0.17 + 0.09 * chance(i, 34), 1.6, [0xFFD3DC, 0xF9B4C4, 0xFFEEF0][i % 3])),
        Time::Summer => {}
        Time::Winter => {
            for y in 0..TABLE {
                for x in 0..TABLE {
                    let p = (vec2(x as f32, y as f32) / TABLE as f32 * 2.0 - 1.0) * REACH;
                    let far = (p * vec2(0.46, 0.2)).length_squared();
                    if far > 0.55 {
                        mix(x, y, Vec3::new(0.93, 0.97, 1.0) * light, ((far - 0.55) * 0.45).min(0.55));
                    }
                }
            }
            // Ice crystals on top.
            for i in 0..30 {
                let (at, r) = (place(i, 0.5), 0.2 + 0.26 * chance(i, 34));
                let turn = chance(i, 35) * TAU;
                let mut stroke = |a: Vec2, b: Vec2| {
                    let (a, b) = ((a + REACH) * unit, (b + REACH) * unit);
                    let (lo, hi) = (a.min(b) - 2.0, a.max(b) + 2.0);
                    for y in lo.y.max(0.0) as usize..=(hi.y.max(0.0) as usize).min(TABLE - 1) {
                        for x in lo.x.max(0.0) as usize..=(hi.x.max(0.0) as usize).min(TABLE - 1) {
                            let q = vec2(x as f32, y as f32);
                            let near = a + (b - a) * ((q - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
                            mix(x, y, Vec3::new(0.97, 0.99, 1.0) * light, 0.5 * (1.7 - q.distance(near)).clamp(0.0, 1.0));
                        }
                    }
                };
                for arm in 0..6 {
                    let d = Vec2::from_angle(turn + arm as f32 * TAU / 6.0) * r;
                    stroke(at, at + d);
                    for s in [-0.9, 0.9] {
                        stroke(at + d * 0.55, at + d * 0.55 + Vec2::from_angle(s).rotate(d) * 0.36);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_day_has_its_season() {
        let time = |m, d| Season::of(m, d).unwrap().time;
        assert_eq!([time(12, 1), time(2, 28), time(3, 1), time(8, 31), time(11, 30)], [Time::Winter, Time::Winter, Time::Spring, Time::Summer, Time::Autumn]);
        let lights: Vec<bool> = [(12, 9), (12, 10), (12, 31), (1, 14), (1, 15), (7, 1)].map(|(m, d)| Season::of(m, d).unwrap().lights).to_vec();
        assert_eq!(lights, [false, true, true, true, false, false]);
        for (m, d) in [(0, 0), (13, 1), (0, 5), (5, 0), (5, 32)] {
            assert_eq!(Season::of(m, d), None);
        }
    }

    #[test]
    fn festive_objects_come_first_in_winter() {
        let ids: Vec<&str> = crate::levels::ALL.iter().map(|l| l().id).collect();
        assert!(FESTIVE.iter().all(|f| ids.contains(f)));
        let winter = order(&ids, Season::of(1, 1));
        assert_eq!(winter[..2].iter().map(|i| ids[*i]).collect::<Vec<_>>(), FESTIVE);
        assert_eq!(winter[2..], (0..ids.len() - 2).collect::<Vec<_>>());
        for s in [None, Season::of(7, 1)] {
            assert_eq!(order(&ids, s), (0..ids.len()).collect::<Vec<_>>());
        }
    }

    #[test]
    fn dressing_the_table_changes_it_quickly() {
        let plain = vec![120u8; TABLE * TABLE * 3];
        for (m, changes) in [(1, true), (4, true), (7, false), (10, true)] {
            let mut px = plain.clone();
            let t = std::time::Instant::now();
            dress(&mut px, Season::of(m, 5).unwrap(), false);
            println!("{m}: {:?}", t.elapsed());
            assert_eq!(px != plain, changes);
        }
    }
}
