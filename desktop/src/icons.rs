//! Icons of the app, built from the same shapes as the objects of the game.

use repair_core::kit::*;
use repair_core::levels;

fn object(shape: Vec<Shape>, view: (f32, f32), size: f32) -> Level {
    Level { id: "icon", name: "", view, size, parts: vec![body(shape)], faults: vec![], alive: vec![], voice: Voice::Click }
}

/// The object and the colour behind it.
pub fn icon(name: &str) -> (Level, u32) {
    let of = |id: &str, size: f32| Level { size, ..levels::ALL[levels::index(id).expect("object")]() };
    match name {
        "tram" => (of("tram", 2.0), 0x2F7F7B),
        "clock" => (of("clock", 2.1), 0x4B4A7C),
        "screw" => (screw_head(), 0xE9B44C),
        _ => (cup(), 0x2F7F7B),
    }
}

/// A big screw with the cross slot, seen from the front.
fn screw_head() -> Level {
    object(vec![
        rod(0.42, 1.9, STEEL, [0.0, 0.0, -1.0], Z),
        rod(1.2, 0.3, SILVER, O, Z),
        cone(1.2, 0.85, 0.22, SILVER, [0.0, 0.0, 0.26], Z),
        block(1.15, 0.27, 0.06, INK, [0.0, 0.0, 0.36]).turned(0.0, 0.0, 20.0),
        block(0.27, 1.15, 0.06, INK, [0.0, 0.0, 0.36]).turned(0.0, 0.0, 20.0),
    ], (-22.0, -34.0), 1.8)
}

/// A mended cup with a golden crack.
fn cup() -> Level {
    let r = |y: f32| 0.72 + 0.16 * (y + 0.7) / 1.4;
    let mut s = vec![
        cone(0.72, 0.88, 1.4, CREAM, O, Y),
        rod(0.5, 0.12, CREAM, [0.0, -0.74, 0.0], Y),
        torus(0.88, 0.05, WHITE, [0.0, 0.7, 0.0], Y),
        rod(0.82, 0.03, WALNUT, [0.0, 0.705, 0.0], Y),
        torus(0.4, 0.1, CREAM, [1.0, 0.02, 0.0], Z),
        rod(1.35, 0.1, CORAL, [0.0, -0.86, 0.0], Y),
    ];
    // The crack follows the wall of the cup.
    let wall = |a: f32, y: f32| { let q = r(y) + 0.012; [q * a.sin(), y, q * a.cos()] };
    let main = [(-0.05, 0.7), (-0.25, 0.45), (0.0, 0.25), (-0.2, 0.0), (0.05, -0.22), (-0.1, -0.5), (0.0, -0.68)];
    s.push(tube(&main.map(|(a, y)| wall(a, y)), 0.045, BRASS));
    s.push(tube(&[wall(0.0, 0.25), wall(0.25, 0.33), wall(0.42, 0.2)], 0.035, BRASS));
    s.push(tube(&[wall(-0.2, 0.0), wall(-0.42, -0.08), wall(-0.6, 0.06)], 0.035, BRASS));
    object(s, (-34.0, -8.0), 1.75)
}
