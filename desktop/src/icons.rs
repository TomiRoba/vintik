//! The icon of the app, built from the same shapes as the objects of the game.

use repair_core::kit::*;

/// Things on a table; `view` is the height and depth of the point to look at.
fn scene(place: (Surface, usize), shape: Vec<Shape>, view: (f32, f32), size: f32) -> Level {
    Level { place, id: "icon", name: "", view, size, parts: vec![Part { at: [0.2, 0.0, 0.0], ..body(shape) }], faults: vec![], alive: vec![], voice: Voice::Click }
}

pub fn icon(name: &str) -> Level {
    // Launchers cut the outer third off, so the screw keeps to the middle.
    let of = |place, metal, edge, slot| scene(place, screw_in_table(metal, edge, slot), (1.32, 0.0), 2.85);
    match name {
        "teal" => of((Surface::Tiles, 3), CREAM, WHITE, CORAL),
        "gold" => of((Surface::Tiles, 1), MUSTARD, 0xF2C46A, INK),
        "wood" => of((Surface::Planks, 1), TEAL, 0x5DB0A6, CREAM),
        _ => of((Surface::Tiles, 1), CREAM, WHITE, NAVY),
    }
}

/// A big screw, almost driven in, that throws a long shadow.
fn screw_in_table(metal: u32, edge: u32, slot: u32) -> Vec<Shape> {
    let turn = [-9.0, 0.0, 13.0];
    // Everything follows the axis of the leaning screw.
    let axis = |y: f32| { let (a, b) = (13f32.to_radians(), -9f32.to_radians()); [-a.sin() * y, y * a.cos() * b.cos(), y * b.sin()] };
    let tilt = |s: Shape| s.turned(turn[0], turn[1], turn[2]);
    let mut v = vec![
        tilt(rod(0.42, 1.7, STEEL, axis(0.6), Y)),
        tilt(cone(0.45, 1.12, 0.42, metal, axis(1.5), Y)),
        tilt(rod(1.2, 0.2, metal, axis(1.81), Y)),
        tilt(blob(1.12, [1.0, 0.2, 1.0], edge, axis(1.89))),
    ];
    // The slot follows the dome.
    for i in -6..=6 {
        let x = i as f32 * 0.115;
        let y = 1.89 + 0.224 * (1.0 - (x / 1.12).powi(2)).sqrt() - 0.012;
        let lean = -(x / 1.12 * 0.2 / (1.0 - (x / 1.12).powi(2)).sqrt()).atan().to_degrees();
        let (up, right, front) = (axis(1.0), leaning([1.0, 0.0, 0.0], turn), leaning([0.0, 0.0, 1.0], turn));
        let at = |side: [f32; 3]| [0, 1, 2].map(|k| up[k] * y + side[k] * x);
        v.push(block(0.15, 0.06, 0.34, slot, at(right)).turned(turn[0], turn[1], turn[2] + lean));
        v.push(block(0.34, 0.06, 0.15, slot, at(front)).turned(turn[0] - lean, turn[1], turn[2]));
    }
    for i in 0..5 {
        v.push(tilt(torus(0.46, 0.085, SILVER, axis(0.08 + i as f32 * 0.29), Y)));
    }
    v
}

/// A direction leaning like the screw.
fn leaning(v: V3, turn: V3) -> V3 {
    use repair_core::glam::{EulerRot, Quat, Vec3};
    let [x, y, z] = turn.map(f32::to_radians);
    (Quat::from_euler(EulerRot::XYZ, x, y, z) * Vec3::from(v)).into()
}
