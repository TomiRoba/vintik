//! The stops on the way around the world: colours of the sky and the ground, and what is built there.
//! They stand small on the planet and large behind the window of the van.

use crate::kit::*;
use std::f32::consts::TAU;

pub struct Place {
    /// Colours of the sky, above and at the horizon.
    pub sky: [u32; 2],
    pub ground: u32,
    /// About 2.8 wide and 2.4 high, on the ground around the origin, seen from the front.
    pub things: fn() -> Vec<Shape>,
}

const fn place(sky: [u32; 2], ground: u32, things: fn() -> Vec<Shape>) -> Place {
    Place { sky, ground, things }
}

/// One for every chapter of the story.
pub const ALL: [Place; 12] = [
    place([0x6C7FB8, 0xF6BE8E], 0xB8B69A, vienna),
    place([0x7FBBD8, 0xFBE3B4], 0xA3BE84, budapest),
    place([0x6FB6DA, 0xDDF1EC], 0xE4D3A6, thessaloniki),
    place([0x7D9CCB, 0xFBC9A2], 0xCDB992, istanbul),
    place([0x86BFD6, 0xFBE2A8], 0xE6C684, cairo),
    place([0xF09A7E, 0xFBDD9C], 0xC4A878, mumbai),
    place([0x5E93CC, 0xDDEBF4], 0x9DB283, himalayas),
    place([0xA6A4D6, 0xF9CFCB], 0xA9BF8C, kyoto),
    place([0x7FA5CF, 0xE8F1F6], 0xE9EEF2, baikal),
    place([0x6E9FD0, 0xF5D2B6], 0xAEB1B4, new_york),
    place([0x59B2D2, 0xFCE3A6], 0xD9AE78, oaxaca),
    place([0x5C5C9E, 0xF79D7E], 0x9FAE78, cape),
];

const STONE: u32 = 0xE9DCC0;
const TILE: u32 = 0xC9694F;
const LEAF: u32 = 0x6FA061;
const PINE: u32 = 0x4F8068;
const SEA: u32 = 0x4F9DB6;

fn leaf(r: f32, color: u32, at: V3) -> Shape {
    blob(r, [1.0, 1.1, 1.0], color, at)
}

fn tree(x: f32, z: f32, k: f32, color: u32) -> Vec<Shape> {
    vec![rod(0.05 * k, 0.4 * k, WALNUT, [x, 0.2 * k, z], Y), leaf(0.24 * k, color, [x, 0.6 * k, z]), leaf(0.16 * k, color, [x + 0.15 * k, 0.48 * k, z + 0.06])]
}

fn fir(x: f32, z: f32, k: f32, snow: bool) -> Vec<Shape> {
    let mut v = vec![rod(0.045 * k, 0.24 * k, WALNUT, [x, 0.12 * k, z], Y)];
    for (y, r) in [(0.36, 0.27), (0.6, 0.21), (0.82, 0.14)] {
        v.push(cone(r * k, 0.02, 0.32 * k, PINE, [x, y * k, z], Y));
    }
    if snow {
        v.push(cone(0.1 * k, 0.015, 0.2 * k, WHITE, [x, 0.92 * k, z], Y));
    }
    v
}

fn palm(x: f32, z: f32, k: f32) -> Vec<Shape> {
    let top = [x + 0.12 * k, 1.05 * k, z];
    let mut v = vec![tube(&[[x, 0.0, z], [x + 0.02 * k, 0.6 * k, z], top], 0.045 * k, 0xA5784F)];
    for i in 0..6 {
        let a = i as f32 / 6.0 * TAU + 0.3;
        let at = |r: f32, y: f32| [top[0] + a.cos() * r * k, top[1] + y * k, top[2] + a.sin() * r * k * 0.7];
        v.push(tube(&[top, at(0.22, 0.09), at(0.42, -0.08)], 0.04 * k, 0x5F9A5B));
    }
    v
}

/// A house with a gable roof towards the street, and rows of windows.
fn house(x: f32, z: f32, w: f32, h: f32, wall: u32, roof: u32) -> Vec<Shape> {
    let mut v = vec![block(w, h, 0.5, wall, [x, h * 0.5, z])];
    let top = glam::vec2(0.0, w * 0.42);
    v.push(outline(vec![glam::vec2(-w * 0.58, 0.0), glam::vec2(w * 0.58, 0.0), top], 0.56, roof, [x, h - 0.02, z]));
    windows(&mut v, x, z + 0.26, w, 0.0, h, 0x6A6F92);
    v
}

fn windows(v: &mut Vec<Shape>, x: f32, z: f32, w: f32, low: f32, high: f32, color: u32) {
    let (columns, rows) = (((w / 0.24) as i32).max(1), (((high - low) / 0.3) as i32).max(1));
    for r in 0..rows {
        for c in 0..columns {
            let at = [x + (c as f32 - (columns as f32 - 1.0) * 0.5) * w / columns as f32, low + (r as f32 + 0.55) * (high - low) / rows as f32, z];
            v.push(block(0.1, 0.15, 0.03, color, at));
        }
    }
}

fn dome(r: f32, color: u32, at: V3) -> Vec<Shape> {
    vec![blob(r, [1.0, 0.95, 1.0], color, at), rod(0.015, r * 0.6, BRASS, [at[0], at[1] + r * 1.15, at[2]], Y), ball(0.035, BRASS, [at[0], at[1] + r * 1.45, at[2]])]
}

fn mountain(x: f32, z: f32, r: f32, h: f32, color: u32) -> Vec<Shape> {
    vec![cone(r, 0.03, h, color, [x, h * 0.5, z], Y), cone(r * 0.37, 0.025, h * 0.36, WHITE, [x, h * 0.825, z + 0.01], Y)]
}

fn small_tram(x: f32, z: f32, color: u32) -> Vec<Shape> {
    let mut v = vec![block(1.0, 0.3, 0.36, color, [x, 0.24, z]), block(1.0, 0.24, 0.34, CREAM, [x, 0.46, z]), block(1.06, 0.07, 0.4, color, [x, 0.61, z]), tube(&[[x, 0.62, z], [x + 0.16, 0.78, z], [x - 0.02, 0.92, z]], 0.014, INK)];
    for i in 0..4 {
        v.push(block(0.16, 0.16, 0.03, 0x6A8FA8, [x - 0.36 + i as f32 * 0.24, 0.46, z + 0.17]));
    }
    v.extend([-0.3, 0.3].map(|d| rod(0.09, 0.4, INK, [x + d, 0.09, z], Z)));
    v
}

fn vienna() -> Vec<Shape> {
    let mut v = [house(-1.2, -0.3, 0.6, 1.1, 0xF0CF94, TILE), house(-0.55, -0.4, 0.6, 1.35, STONE, 0x7F8F9E), house(1.25, -0.3, 0.62, 1.0, 0xE9B8A0, TILE)].concat();
    // The big wheel of the Prater.
    let m = [0.42, 1.12, -0.5];
    v.extend([torus(0.86, 0.035, CORAL, m, Z), torus(0.7, 0.02, CORAL, m, Z), rod(0.09, 0.3, INK, m, Z)]);
    for i in 0..10 {
        let a = i as f32 / 10.0 * TAU;
        let at = |r: f32| [m[0] + a.cos() * r, m[1] + a.sin() * r, m[2]];
        v.push(tube(&[m, at(0.86)], 0.012, CREAM));
        v.push(block(0.15, 0.13, 0.15, if i % 2 == 0 { MUSTARD } else { RED }, at(0.93)));
    }
    v.extend([-0.36, 0.36].map(|d| tube(&[m, [m[0] + d, 0.0, m[2] + 0.12]], 0.035, 0x8A93A6)));
    v.extend(small_tram(-0.35, 0.55, RED));
    v.extend(tree(1.15, 0.4, 0.9, LEAF));
    v
}

fn budapest() -> Vec<Shape> {
    let mut v = vec![block(2.3, 0.62, 0.5, STONE, [0.0, 0.31, -0.4]), block(0.62, 0.95, 0.6, STONE, [0.0, 0.48, -0.35]), rod(0.3, 0.3, STONE, [0.0, 1.05, -0.35], Y)];
    v.extend(dome(0.31, 0xB4604C, [0.0, 1.2, -0.35]));
    windows(&mut v, 0.0, -0.14, 2.2, 0.05, 0.6, 0x6A6F92);
    for i in 0..8 {
        let x = -1.1 + i as f32 * 0.314;
        v.extend([rod(0.045, 0.5, STONE, [x, 0.8, -0.2], Y), cone(0.06, 0.005, 0.28, 0xB4604C, [x, 1.18, -0.2], Y)]);
    }
    // The river and the chain bridge.
    v.push(block(3.0, 0.05, 0.75, SEA, [0.0, 0.02, 0.4]));
    v.push(block(3.0, 0.05, 0.2, 0xB9A98C, [0.0, 0.3, 0.5]));
    for x in [-0.75, 0.75] {
        v.push(block(0.2, 0.75, 0.26, 0xCFBF9E, [x, 0.38, 0.5]));
    }
    v.push(tube(&[[-1.45, 0.32, 0.6], [-0.75, 0.74, 0.6], [0.0, 0.38, 0.6], [0.75, 0.74, 0.6], [1.45, 0.32, 0.6]], 0.02, 0x6D7568));
    v
}

fn thessaloniki() -> Vec<Shape> {
    let mut v = vec![block(3.4, 0.05, 1.0, SEA, [0.0, 0.02, -0.75])];
    // The White Tower.
    v.extend([rod(0.42, 1.3, WHITE, [-0.6, 0.65, -0.2], Y), rod(0.47, 0.1, STONE, [-0.6, 1.3, -0.2], Y), rod(0.26, 0.34, WHITE, [-0.6, 1.5, -0.2], Y), rod(0.3, 0.06, STONE, [-0.6, 1.68, -0.2], Y)]);
    for i in 0..9 {
        let a = i as f32 / 9.0 * TAU;
        v.push(block(0.09, 0.11, 0.09, STONE, [-0.6 + a.cos() * 0.41, 1.4, -0.2 + a.sin() * 0.41]));
    }
    v.extend([(0.35, -0.7), (0.75, -0.5), (1.1, -0.72)].map(|(y, x)| block(0.09, 0.16, 0.04, 0x6A6F92, [x, y, 0.21])));
    // A sailing boat and a café umbrella.
    v.extend([blob(0.3, [1.4, 0.45, 0.6], CORAL, [0.65, 0.12, -0.75]), rod(0.02, 1.0, WALNUT, [0.65, 0.65, -0.75], Y)]);
    v.push(outline(vec![glam::vec2(0.0, 0.0), glam::vec2(0.42, 0.0), glam::vec2(0.0, 0.85)], 0.02, WHITE, [0.69, 0.28, -0.75]));
    v.extend([rod(0.02, 0.75, WHITE, [1.15, 0.38, 0.2], Y), cone(0.42, 0.03, 0.2, TEAL, [1.15, 0.78, 0.2], Y), rod(0.16, 0.03, WOOD, [1.15, 0.3, 0.2], Y)]);
    v.extend(palm(0.25, 0.1, 1.15));
    v
}

fn istanbul() -> Vec<Shape> {
    let c = 0xD9DDD6;
    let mut v = vec![block(1.5, 0.55, 0.8, c, [0.0, 0.28, -0.5])];
    v.extend(dome(0.5, 0x8FA6B4, [0.0, 0.7, -0.5]));
    for x in [-0.55, 0.55] {
        v.extend(dome(0.24, 0x8FA6B4, [x, 0.56, -0.25]));
    }
    for x in [-1.05, 1.05] {
        v.extend([rod(0.075, 1.75, c, [x, 0.87, -0.5], Y), rod(0.12, 0.06, STONE, [x, 1.3, -0.5], Y), cone(0.09, 0.005, 0.42, 0x6F8797, [x, 1.95, -0.5], Y)]);
    }
    windows(&mut v, 0.0, -0.09, 1.3, 0.02, 0.42, 0x6A6F92);
    v.extend(small_tram(0.25, 0.5, RED));
    v.extend(tree(-1.1, 0.35, 0.95, 0x7DA866));
    v
}

fn cairo() -> Vec<Shape> {
    let mut v = vec![];
    // Four sided cones.
    for (x, z, r, c) in [(-0.65, -0.7, 1.15, 0xE0B66C), (0.75, -0.9, 0.85, 0xD6A95F), (1.45, -0.5, 0.45, 0xE0B66C)] {
        for i in 0..7 {
            let k = 1.0 - i as f32 / 7.0;
            v.push(block(r * 1.35 * k, r * 0.17, r * 1.2 * k, if i % 2 == 0 { c } else { 0xD0A255 }, [x, r * 0.16 * (i as f32 + 0.5), z]));
        }
    }
    v.extend(palm(-1.35, 0.3, 1.25));
    v.extend(palm(1.1, 0.3, 1.0));
    // A camel.
    let c = 0xC08E55;
    v.extend([blob(0.2, [1.3, 0.8, 0.7], c, [0.1, 0.45, 0.4]), ball(0.12, c, [0.1, 0.61, 0.4]), tube(&[[0.32, 0.47, 0.4], [0.45, 0.5, 0.4], [0.49, 0.74, 0.4]], 0.045, c), blob(0.08, [1.4, 0.8, 0.8], c, [0.55, 0.77, 0.4]), block(0.2, 0.05, 0.28, CORAL, [0.1, 0.65, 0.4])]);
    v.extend([-0.07, 0.24].into_iter().flat_map(|x| [0.33, 0.47].map(|z| rod(0.025, 0.4, c, [x, 0.2, z], Y))));
    v
}

fn mumbai() -> Vec<Shape> {
    // The Gateway of India.
    let c = 0xE2B884;
    let mut v = vec![block(0.32, 1.1, 0.5, c, [-0.62, 0.55, -0.4]), block(0.32, 1.1, 0.5, c, [0.62, 0.55, -0.4]), block(0.2, 0.95, 0.45, c, [-0.27, 0.47, -0.4]), block(0.2, 0.95, 0.45, c, [0.27, 0.47, -0.4]), block(1.65, 0.36, 0.56, c, [0.0, 1.16, -0.4]), block(1.75, 0.06, 0.6, 0xC99A66, [0.0, 1.34, -0.4])];
    for x in [-0.72, -0.24, 0.24, 0.72] {
        v.extend([rod(0.08, 0.3, c, [x, 1.5, -0.3], Y), blob(0.1, [1.0, 0.9, 1.0], 0xC99A66, [x, 1.68, -0.3])]);
    }
    v.extend(house(-1.3, -0.4, 0.5, 0.9, 0x7FB6B0, ROSE));
    v.extend(house(1.35, -0.4, 0.5, 1.05, 0xE98F8A, MUSTARD));
    v.extend(palm(-1.0, 0.25, 1.2));
    // A rickshaw.
    v.extend([block(0.5, 0.2, 0.3, 0x3F7F5E, [0.75, 0.2, 0.5]), block(0.44, 0.08, 0.32, MUSTARD, [0.72, 0.56, 0.5]), block(0.05, 0.3, 0.28, INK, [0.52, 0.4, 0.5]), rod(0.02, 0.3, INK, [0.95, 0.42, 0.5], Y), rod(0.08, 0.06, INK, [0.92, 0.08, 0.5], Z), rod(0.08, 0.38, INK, [0.6, 0.08, 0.5], Z)]);
    v
}

fn himalayas() -> Vec<Shape> {
    let mut v = [mountain(-0.7, -0.9, 0.95, 1.9, 0x8794AC), mountain(0.45, -1.0, 1.05, 2.35, 0x7785A2), mountain(1.35, -0.7, 0.7, 1.35, 0x8E9BB0)].concat();
    v.extend(house(-0.75, 0.15, 0.7, 0.55, 0xE8D7B4, 0x9A5A48));
    // Flags in the wind.
    let (a, b) = ([-0.35f32, 0.95f32], [1.3f32, 1.15f32]);
    v.extend([rod(0.02, 1.0, WOOD, [a[0], 0.5, 0.35], Y), rod(0.02, 1.2, WOOD, [b[0], 0.6, 0.35], Y)]);
    let at = |k: f32| [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k - 0.8 * k * (1.0 - k), 0.35];
    v.push(tube(&[at(0.0), at(0.25), at(0.5), at(0.75), at(1.0)], 0.01, INK));
    for i in 0..10 {
        let [x, y, z] = at((i as f32 + 0.5) / 10.0);
        v.push(block(0.12, 0.14, 0.015, [0x5B8FC4, WHITE, RED, GREEN, MUSTARD][i % 5], [x, y - 0.08, z]));
    }
    v.extend(fir(0.35, 0.05, 0.8, false));
    v.extend(fir(0.75, 0.0, 0.65, false));
    v
}

fn kyoto() -> Vec<Shape> {
    let red = 0xD2523F;
    let mut v = mountain(-0.1, -1.3, 1.3, 1.5, 0x8C93BE);
    // A pagoda.
    for i in 0..4 {
        let (y, k) = (i as f32 * 0.4, 1.0 - i as f32 * 0.17);
        v.extend([block(0.5 * k, 0.3, 0.5 * k, CREAM, [0.85, y + 0.17, -0.45]), cone(0.52 * k, 0.2 * k, 0.14, 0x4F5A70, [0.85, y + 0.38, -0.45], Y)]);
    }
    v.push(rod(0.02, 0.45, BRASS, [0.85, 1.75, -0.45], Y));
    // The gate.
    for x in [-1.1, -0.2] {
        v.extend([rod(0.055, 1.1, red, [x, 0.55, 0.3], Y), rod(0.075, 0.1, INK, [x, 0.05, 0.3], Y)]);
    }
    v.extend([block(1.35, 0.1, 0.16, red, [-0.65, 1.14, 0.3]), block(1.5, 0.06, 0.2, INK, [-0.65, 1.22, 0.3]), block(1.05, 0.08, 0.1, red, [-0.65, 0.88, 0.3])]);
    v.extend(tree(1.35, 0.25, 1.35, 0xF2AFBB));
    v.extend(tree(0.3, 0.0, 1.0, 0xF6C3C8));
    v
}

fn baikal() -> Vec<Shape> {
    let mut v = [mountain(-0.9, -1.2, 1.0, 1.15, 0x8FA3C2), mountain(0.7, -1.3, 1.2, 1.4, 0x9FB2CC)].concat();
    v.push(block(3.4, 0.05, 0.6, 0x8FC4DA, [0.0, 0.02, -0.4]));
    for (x, z, k) in [(-1.35, 0.0, 1.35), (-1.0, 0.1, 0.9), (1.3, 0.05, 1.25), (0.95, 0.0, 0.8)] {
        v.extend(fir(x, z, k, true));
    }
    // The train along the shore.
    v.push(block(3.4, 0.05, 0.36, 0x9C8E86, [0.0, 0.04, 0.5]));
    for (i, c) in [0x3F7F6E, 0x3F7F6E, 0xC9483F].into_iter().enumerate() {
        let x = -0.75 + i as f32 * 0.72;
        v.extend([block(0.67, 0.36, 0.3, c, [x, 0.32, 0.5]), block(0.67, 0.05, 0.31, MUSTARD, [x, 0.24, 0.5]), block(0.68, 0.07, 0.33, SILVER, [x, 0.52, 0.5])]);
        v.extend([-0.2, 0.0, 0.2].map(|d| block(0.11, 0.12, 0.03, 0xFFE6A8, [x + d, 0.38, 0.65])));
        v.extend([-0.2, 0.2].map(|d| rod(0.07, 0.34, INK, [x + d, 0.1, 0.5], Z)));
    }
    v
}

fn new_york() -> Vec<Shape> {
    let mut v = vec![];
    for (x, z, w, h, c) in [(-1.3, -0.5, 0.45, 1.5, 0xB8867A), (-0.8, -0.7, 0.42, 1.95, 0x8FA3B8), (0.45, -0.6, 0.45, 1.6, 0xD8C39E), (0.95, -0.7, 0.42, 2.05, 0x7F93AC), (1.4, -0.4, 0.42, 1.15, 0xC08874)] {
        v.push(block(w, h, 0.45, c, [x, h * 0.5, z]));
        windows(&mut v, x, z + 0.235, w, 0.1, h - 0.05, 0xFFE3A0);
    }
    // The tallest one goes up in steps.
    for (w, y, h) in [(0.6, 0.0, 1.2), (0.44, 1.2, 0.6), (0.26, 1.8, 0.35)] {
        v.push(block(w, h, w * 0.8, STONE, [-0.2, y + h * 0.5, -0.45]));
    }
    windows(&mut v, -0.2, -0.2, 0.55, 0.1, 1.15, 0x6A6F92);
    v.push(cone(0.06, 0.005, 0.5, SILVER, [-0.2, 2.4, -0.45], Y));
    // A taxi and a water tower.
    v.extend([block(0.72, 0.18, 0.32, MUSTARD, [0.45, 0.2, 0.5]), block(0.4, 0.16, 0.29, MUSTARD, [0.42, 0.36, 0.5]), block(0.34, 0.11, 0.3, 0x6A8FA8, [0.42, 0.36, 0.5]), block(0.12, 0.05, 0.1, WHITE, [0.42, 0.47, 0.5])]);
    v.extend([-0.22, 0.22].map(|d| rod(0.08, 0.34, INK, [0.45 + d, 0.08, 0.5], Z)));
    v.extend([rod(0.12, 0.2, WOOD, [-1.3, 1.68, -0.5], Y), cone(0.14, 0.01, 0.12, WALNUT, [-1.3, 1.84, -0.5], Y)]);
    v.extend(tree(-0.85, 0.4, 0.9, LEAF));
    v
}

fn cactus(x: f32, z: f32, k: f32) -> Vec<Shape> {
    let c = 0x4F8F62;
    let at = |a: f32, b: f32| [x + a * k, b * k, z];
    vec![tube(&[at(0.0, 0.0), at(0.0, 0.5), at(0.0, 0.95)], 0.09 * k, c), ball(0.09 * k, c, at(0.0, 0.95)), tube(&[at(0.0, 0.4), at(0.24, 0.42), at(0.25, 0.7)], 0.06 * k, c), ball(0.06 * k, c, at(0.25, 0.7)), tube(&[at(0.0, 0.3), at(-0.22, 0.32), at(-0.23, 0.55)], 0.06 * k, c), ball(0.06 * k, c, at(-0.23, 0.55)), ball(0.05 * k, 0xE86F8F, at(0.0, 1.05))]
}

fn oaxaca() -> Vec<Shape> {
    // A yellow church between coloured houses.
    let c = 0xEFC05A;
    let mut v = vec![block(0.8, 0.95, 0.5, c, [0.0, 0.48, -0.5]), block(0.2, 0.42, 0.04, WALNUT, [0.0, 0.21, -0.24]), rod(0.1, 0.04, 0x6A6F92, [0.0, 0.7, -0.24], Z)];
    for x in [-0.45, 0.45] {
        v.extend([block(0.3, 1.35, 0.4, c, [x, 0.68, -0.45]), block(0.34, 0.05, 0.44, WHITE, [x, 1.36, -0.45]), block(0.12, 0.2, 0.42, 0x6A6F92, [x, 1.15, -0.45])]);
        v.extend(dome(0.16, CORAL, [x, 1.45, -0.45]));
    }
    for (x, w, h, a) in [(-1.25, 0.65, 0.65, 0x4FA0A8), (1.25, 0.65, 0.75, 0xD9648A)] {
        v.extend([block(w, h, 0.5, a, [x, h * 0.5, -0.4]), block(w + 0.06, 0.06, 0.54, WHITE, [x, h, -0.4]), block(0.16, 0.34, 0.04, WHITE, [x - 0.14, 0.17, -0.14]), block(0.16, 0.18, 0.04, WHITE, [x + 0.16, 0.4, -0.14])]);
    }
    v.extend(cactus(-0.95, 0.35, 0.95));
    v.extend(cactus(1.25, 0.3, 0.7));
    // Paper flags across the street.
    let at = |k: f32| [-1.5 + 3.0 * k, 1.72 - 0.9 * k * (1.0 - k), 0.1];
    v.push(tube(&[at(0.0), at(0.25), at(0.5), at(0.75), at(1.0)], 0.01, INK));
    for i in 0..9 {
        let [x, y, z] = at((i as f32 + 0.5) / 9.0);
        v.push(block(0.2, 0.15, 0.015, [0xE86F8F, MUSTARD, TEAL, 0x8F6BB0, CORAL][i % 5], [x, y - 0.09, z]));
    }
    v
}

fn cape() -> Vec<Shape> {
    let mut v = vec![block(3.6, 0.05, 1.2, 0x5C86AC, [0.0, 0.02, -1.0]), blob(0.9, [1.25, 0.42, 0.7], 0x8C9A6C, [-0.6, 0.06, -0.25]), blob(0.5, [1.3, 0.35, 0.8], 0xA89B80, [0.4, 0.04, 0.0])];
    // The lighthouse.
    for i in 0..5 {
        let r = 0.25 - i as f32 * 0.022;
        v.push(cone(r, r - 0.022, 0.26, if i % 2 == 0 { WHITE } else { RED }, [-0.7, 0.5 + i as f32 * 0.26, -0.25], Y));
    }
    v.extend([rod(0.21, 0.05, INK, [-0.7, 1.7, -0.25], Y), rod(0.12, 0.2, 0xFFE28A, [-0.7, 1.82, -0.25], Y).lit(), cone(0.18, 0.01, 0.17, RED, [-0.7, 2.0, -0.25], Y)]);
    // The screen for the evening, chairs in front of it.
    v.extend([block(1.15, 0.75, 0.04, WHITE, [0.85, 0.85, -0.1]), rod(0.025, 1.3, WOOD, [0.25, 0.65, -0.12], Y), rod(0.025, 1.3, WOOD, [1.45, 0.65, -0.12], Y)]);
    for i in 0..4 {
        let x = 0.35 + i as f32 * 0.33;
        let c = [CORAL, TEAL, MUSTARD, PLUM][i];
        v.extend([block(0.2, 0.05, 0.2, c, [x, 0.2, 0.45]), block(0.2, 0.22, 0.04, c, [x, 0.32, 0.56]), block(0.16, 0.18, 0.14, WALNUT, [x, 0.1, 0.45])]);
    }
    v
}

/// A cloud around the origin, about one wide.
pub fn cloud() -> Vec<Shape> {
    [(-0.32, 0.0, 0.2), (0.0, 0.08, 0.29), (0.32, 0.0, 0.21), (0.12, -0.04, 0.22)].map(|(x, y, r)| blob(r, [1.15, 0.8, 0.7], WHITE, [x, y, 0.0])).into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::Mesh;

    #[test]
    fn every_chapter_has_a_place_of_the_right_size() {
        assert_eq!(ALL.len(), crate::story::CHAPTERS.len());
        for (p, c) in ALL.iter().zip(crate::story::CHAPTERS) {
            let m = Mesh::detailed(&(p.things)(), 0.5);
            let (mut lo, mut hi) = (glam::Vec3::MAX, glam::Vec3::MIN);
            m.solid.iter().for_each(|v| (lo, hi) = (lo.min(v.pos.into()), hi.max(v.pos.into())));
            assert!(lo.x > -2.4 && hi.x < 2.4 && hi.y > 1.2 && hi.y < 3.0, "{}: {lo} {hi}", c.place);
            assert!(m.solid.len() < 150_000, "{}: {} corners", c.place, m.solid.len());
        }
    }
}
