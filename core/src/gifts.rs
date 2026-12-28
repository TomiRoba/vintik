//! Presents of the customers. They decorate the house on wheels, wherever the player puts them.

use crate::kit::*;
use crate::story::{Who, CHAPTERS};
use std::f32::consts::TAU;

pub struct Gift {
    /// The chapter whose customer gives it, by its object.
    pub level: &'static str,
    pub from: Who,
    pub name: &'static str,
    /// It hangs from its origin instead of standing on it.
    pub hangs: bool,
    /// About half a unit large.
    pub shapes: fn() -> Vec<Shape>,
}

const fn gift(level: &'static str, from: Who, name: &'static str, hangs: bool, shapes: fn() -> Vec<Shape>) -> Gift {
    Gift { level, from, name, hangs, shapes }
}

/// One for every chapter, in the same order.
pub const ALL: [Gift; 12] = [
    gift("lantern", Who::Otto, "Sign of line 9", false, sign),
    gift("clock", Who::Varga, "String of paprika", true, paprika),
    gift("player", Who::Leon, "Shell from the harbour", false, shell),
    gift("tram", Who::Mira, "Drawing of the brave driver", false, drawing),
    gift("camera", Who::Nadia, "Little pyramid", false, pyramid),
    gift("console", Who::Arun, "Lucky elephant", false, elephant),
    gift("radio", Who::Tashi, "Mountain flags", true, flags),
    gift("musicbox", Who::Hana, "Paper crane", true, crane),
    gift("watch", Who::Stepan, "Tea glass of the railway", false, tea),
    gift("phone", Who::Sam, "Yellow taxi", false, taxi),
    gift("telephone", Who::Rosa, "Cactus in bloom", false, cactus),
    gift("projector", Who::Nadia, "Lucky rooster", false, rooster),
];

/// Every text of this module, so that tests can look for missing translations.
pub const TEXTS: &[&str] = &[
    "Our van", "A present: {}", "Decorate the van", "Choose a present, then a place for it", "Mend things on the way around the world, and there will be presents", "from: {}",
    ALL[0].name, ALL[1].name, ALL[2].name, ALL[3].name, ALL[4].name, ALL[5].name, ALL[6].name, ALL[7].name, ALL[8].name, ALL[9].name, ALL[10].name, ALL[11].name,
];

/// Places in the van: five on the upper shelf, one on the counter, three hang at the window.
pub const SPOTS: [V3; 9] = [
    [-1.42, 4.36, -0.12], [-0.71, 4.36, -0.12], [0.0, 4.36, -0.12], [0.71, 4.36, -0.12], [1.42, 4.36, -0.12],
    [-0.92, 0.0, 0.42], [-1.22, 2.66, -0.12], [1.22, 2.66, -0.12], [0.0, 2.68, -0.12],
];

/// Whether something at this place hangs.
pub fn hanging(spot: usize) -> bool {
    spot >= 6
}

/// Whether a present can be put there.
pub fn fits(gift: usize, spot: usize) -> bool {
    ALL[gift].hangs == hanging(spot)
}

pub fn of(level: &str) -> Option<usize> {
    ALL.iter().position(|g| g.level == level)
}

/// Those that the player has got.
pub fn owned(gift: usize, chapter: usize) -> bool {
    CHAPTERS.iter().position(|c| c.level == ALL[gift].level).is_some_and(|c| c < chapter)
}

fn sign() -> Vec<Shape> {
    vec![
        rod(0.12, 0.05, WALNUT, [0.0, 0.025, 0.0], Y), rod(0.022, 0.5, STEEL, [0.0, 0.27, 0.0], Y), rod(0.17, 0.05, RED, [0.0, 0.42, 0.02], Z), rod(0.14, 0.06, WHITE, [0.0, 0.42, 0.022], Z),
        // The nine.
        torus(0.045, 0.014, INK, [0.0, 0.455, 0.055], Z), tube(&[[0.045, 0.455, 0.055], [0.045, 0.4, 0.055], [0.01, 0.36, 0.055], [-0.03, 0.365, 0.055]], 0.014, INK),
    ]
}

fn paprika() -> Vec<Shape> {
    let mut v = vec![tube(&[[0.0, 0.0, 0.0], [0.0, -0.2, 0.0], [0.0, -0.58, 0.0]], 0.014, SAND)];
    for i in 0..9 {
        let (y, a) = (-0.13 - i as f32 * 0.052, i as f32 * 2.3);
        let (x, z) = (a.cos() * 0.075, a.sin() * 0.05);
        v.push(cone(0.012, 0.05, 0.2, if i % 3 == 1 { CORAL } else { RED }, [x, y - 0.05, z], Y).turned(0.0, 0.0, x * 380.0));
        v.push(ball(0.022, GREEN, [x * 0.4, y + 0.04, z * 0.5]));
    }
    v
}

fn shell() -> Vec<Shape> {
    let mut v = vec![blob(0.2, [1.25, 0.25, 0.9], SAND, [0.0, 0.03, 0.0]), ball(0.05, WHITE, [0.17, 0.09, 0.09])];
    for i in -3..=3 {
        let a = i as f32 * 0.42;
        v.push(blob(0.17, [0.32, 1.0, 0.3], if i % 2 == 0 { ROSE } else { CREAM }, [a.sin() * 0.14, 0.12 + a.cos() * 0.13, 0.0]).turned(-12.0, 0.0, -a.to_degrees()));
    }
    v
}

fn drawing() -> Vec<Shape> {
    vec![
        plate(0.56, 0.46, 0.04, 0.03, MUSTARD, [0.0, 0.25, 0.0]).turned(-10.0, 0.0, 0.0), plate(0.48, 0.38, 0.05, 0.02, WHITE, [0.0, 0.25, 0.004]).turned(-10.0, 0.0, 0.0),
        block(0.3, 0.14, 0.02, RED, [0.0, 0.2, 0.034]).turned(-10.0, 0.0, 0.0), block(0.22, 0.05, 0.02, SKY, [0.0, 0.23, 0.036]).turned(-10.0, 0.0, 0.0),
        rod(0.03, 0.02, INK, [-0.08, 0.12, 0.05], Z), rod(0.03, 0.02, INK, [0.08, 0.12, 0.05], Z), ball(0.04, 0xF0C4A0, [0.07, 0.31, 0.022]), rod(0.045, 0.02, 0xF7CF5E, [-0.16, 0.37, 0.012], Z),
    ]
}

fn pyramid() -> Vec<Shape> {
    let mut v: Vec<Shape> = (0..6).map(|i| { let w = 0.5 - i as f32 * 0.078; block(w, 0.075, w, if i % 2 == 0 { 0xE6C684 } else { 0xD9B36C }, [0.0, 0.037 + i as f32 * 0.07, 0.0]) }).collect();
    v.push(cone(0.06, 0.005, 0.08, BRASS, [0.0, 0.46, 0.0], Y));
    v
}

fn elephant() -> Vec<Shape> {
    let grey = 0x9AA7C4;
    let mut v = vec![
        blob(0.19, [1.15, 0.95, 0.85], grey, [-0.04, 0.27, 0.0]), ball(0.125, grey, [0.2, 0.35, 0.0]), blob(0.11, [0.9, 1.1, 0.25], ROSE, [0.13, 0.36, 0.11]), blob(0.11, [0.9, 1.1, 0.25], ROSE, [0.13, 0.36, -0.11]),
        tube(&[[0.29, 0.34, 0.0], [0.37, 0.27, 0.0], [0.39, 0.36, 0.0], [0.37, 0.46, 0.0]], 0.035, grey), block(0.22, 0.03, 0.36, CORAL, [-0.05, 0.44, 0.0]), block(0.1, 0.05, 0.34, MUSTARD, [-0.05, 0.45, 0.0]),
        ball(0.016, INK, [0.28, 0.4, 0.07]),
    ];
    v.extend([(-0.17, 0.08), (-0.17, -0.08), (0.08, 0.08), (0.08, -0.08)].map(|(x, z)| rod(0.055, 0.2, grey, [x, 0.1, z], Y)));
    v
}

fn flags() -> Vec<Shape> {
    let mut v = vec![tube(&[[-0.42, 0.0, 0.0], [0.0, -0.13, 0.0], [0.42, 0.0, 0.0]], 0.01, SAND)];
    for (i, c) in [0x4F86C6, WHITE, RED, GREEN, 0xF2C14E].into_iter().enumerate() {
        let x = -0.32 + i as f32 * 0.16;
        let y = -0.13 + x * x * 0.74;
        v.push(block(0.13, 0.17, 0.014, c, [x, y - 0.09, 0.0]).turned(6.0 * (i % 2) as f32, 0.0, x * 30.0));
    }
    v
}

fn crane() -> Vec<Shape> {
    vec![
        tube(&[[0.0, 0.0, 0.0], [0.0, -0.1, 0.0], [0.0, -0.24, 0.0]], 0.006, SAND),
        blob(0.13, [1.0, 0.55, 0.4], WHITE, [0.0, -0.3, 0.0]), cone(0.05, 0.004, 0.24, WHITE, [0.16, -0.24, 0.0], X).turned(0.0, 0.0, 42.0), cone(0.018, 0.002, 0.08, CORAL, [0.27, -0.19, 0.0], X).turned(0.0, 0.0, -20.0),
        cone(0.004, 0.05, 0.24, WHITE, [-0.17, -0.25, 0.0], X).turned(0.0, 0.0, -36.0),
        blob(0.17, [0.42, 0.06, 1.0], CORAL, [0.0, -0.22, 0.15]).turned(24.0, 0.0, 0.0), blob(0.17, [0.42, 0.06, 1.0], ROSE, [0.0, -0.22, -0.15]).turned(-24.0, 0.0, 0.0),
    ]
}

fn tea() -> Vec<Shape> {
    vec![
        rod(0.17, 0.04, BRASS, [0.0, 0.02, 0.0], Y), hoop(0.14, 0.125, 0.2, BRASS, [0.0, 0.14, 0.0], Y), rod(0.115, 0.26, 0xB4622E, [0.0, 0.18, 0.0], Y), rod(0.12, 0.38, WHITE, [0.0, 0.24, 0.0], Y).glass(0.28),
        torus(0.08, 0.02, BRASS, [0.2, 0.15, 0.0], Z), rod(0.03, 0.02, RED, [0.0, 0.15, 0.143], Z), rod(0.055, 0.02, 0xF7DE6A, [0.05, 0.32, 0.02], Y), tube(&[[-0.05, 0.1, 0.0], [-0.08, 0.3, 0.0], [-0.13, 0.5, 0.0]], 0.012, SILVER),
    ]
}

fn taxi() -> Vec<Shape> {
    let y = 0xF7C531;
    let mut v = vec![block(0.62, 0.15, 0.27, y, [0.0, 0.15, 0.0]), block(0.34, 0.14, 0.24, y, [-0.03, 0.28, 0.0]), block(0.28, 0.09, 0.25, 0x4F6E80, [-0.03, 0.28, 0.0]), block(0.12, 0.05, 0.08, WHITE, [-0.03, 0.37, 0.0])];
    v.extend([-0.18, 0.18].map(|x| rod(0.07, 0.29, INK, [x, 0.07, 0.0], Z)));
    v.extend((0..7).map(|i| block(0.04, 0.03, 0.28, if i % 2 == 0 { INK } else { WHITE }, [-0.12 + i as f32 * 0.04, 0.18, 0.0])));
    v.push(rod(0.03, 0.02, 0xFFE7A0, [0.31, 0.17, 0.08], X).lit());
    v
}

fn cactus() -> Vec<Shape> {
    let mut v = vec![
        cone(0.11, 0.15, 0.17, CORAL, [0.0, 0.085, 0.0], Y), rod(0.16, 0.045, CORAL, [0.0, 0.18, 0.0], Y), blob(0.11, [1.0, 1.75, 1.0], GREEN, [0.0, 0.36, 0.0]),
        tube(&[[0.08, 0.32, 0.0], [0.19, 0.33, 0.0], [0.2, 0.45, 0.0]], 0.045, GREEN), tube(&[[-0.08, 0.38, 0.0], [-0.17, 0.39, 0.0], [-0.18, 0.49, 0.0]], 0.04, GREEN),
    ];
    for i in 0..6 {
        let a = i as f32 / 6.0 * TAU;
        v.push(ball(0.035, 0xE86F8F, [a.cos() * 0.045, 0.56, a.sin() * 0.045]));
    }
    v.push(ball(0.028, 0xF7CF5E, [0.0, 0.585, 0.0]));
    v
}

fn rooster() -> Vec<Shape> {
    let mut v = vec![
        rod(0.14, 0.05, 0x4F86C6, [0.0, 0.025, 0.0], Y), cone(0.05, 0.1, 0.12, INK, [0.0, 0.1, 0.0], Y), blob(0.17, [1.1, 0.95, 0.6], INK, [0.0, 0.26, 0.0]), cone(0.11, 0.06, 0.2, INK, [0.12, 0.4, 0.0], Y), ball(0.075, INK, [0.13, 0.51, 0.0]),
        cone(0.03, 0.004, 0.08, 0xF7CF5E, [0.23, 0.51, 0.0], X), blob(0.05, [0.5, 1.0, 0.4], RED, [0.19, 0.44, 0.0]), ball(0.017, WHITE, [0.16, 0.53, 0.062]), ball(0.04, RED, [0.02, 0.27, 0.095]), ball(0.02, 0xF7CF5E, [0.02, 0.27, 0.13]),
    ];
    v.extend((0..3).map(|i| ball(0.036, RED, [0.08 + i as f32 * 0.05, 0.595 - (i as f32 - 1.0).abs() * 0.012, 0.0])));
    for (i, c) in [0x4F86C6, RED, 0xF7CF5E, GREEN].into_iter().enumerate() {
        v.push(tube(&[[-0.12, 0.28 + i as f32 * 0.02, 0.0], [-0.25 + i as f32 * 0.02, 0.42 + i as f32 * 0.04, 0.0], [-0.3 + i as f32 * 0.07, 0.38 + i as f32 * 0.07, 0.0]], 0.026, c));
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::Mesh;

    #[test]
    fn every_customer_gives_something_that_fits_everywhere() {
        for (g, c) in ALL.iter().zip(CHAPTERS) {
            assert_eq!(g.level, c.level);
            assert!(c.intro.iter().any(|l| l.0 == g.from), "{}", g.name);
            let m = Mesh::detailed(&(g.shapes)(), 0.7);
            let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
            for v in m.solid.iter().chain(&m.lit).chain(&m.glass) {
                for i in 0..3 {
                    (lo[i], hi[i]) = (lo[i].min(v.pos[i]), hi[i].max(v.pos[i]));
                }
            }
            println!("{}: {lo:.2?} {hi:.2?}, {} corners", g.name, m.solid.len());
            assert!(hi[0] - lo[0] < 0.9 && hi[1] - lo[1] < 0.72 && m.solid.len() < 40_000, "{}", g.name);
            assert!(if g.hangs { hi[1] < 0.05 } else { lo[1] > -0.03 }, "{}", g.name);
        }
        assert!(owned(0, 1) && !owned(1, 1));
    }
}
