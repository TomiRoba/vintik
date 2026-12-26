//! The icon of the app, built from the same shapes as the objects of the game.

use repair_core::bench::Still;
use repair_core::glam::{vec3, Mat4, Vec3};
use repair_core::kit::*;
use repair_core::levels;
use repair_core::model::Tool;
use repair_core::rack;

/// Moves, turns (degrees, Y first) and scales a thing.
fn put(x: f32, z: f32, scale: f32, pitch: f32, yaw: f32, roll: f32) -> Mat4 {
    Mat4::from_translation(vec3(x, 0.0, z)) * Mat4::from_scale(Vec3::splat(scale)) * Mat4::from_rotation_y(yaw.to_radians())
        * Mat4::from_rotation_x(pitch.to_radians()) * Mat4::from_rotation_z(roll.to_radians())
}

fn object(id: &str) -> Vec<Part> {
    levels::ALL[levels::index(id).expect("level")]().parts.into_iter().filter(|p| p.id != "beam").collect()
}

/// Launchers cut the outer third off, so everything keeps to the middle.
pub fn icon(name: &str) -> Still {
    let still = |place, look, size, things| Still { place, look, size, things };
    let one = |id, place, scale, pitch, yaw, look| still(place, look, 2.85, vec![(object(id), put(0.0, 0.0, scale, pitch, yaw, 0.0))]);
    match name {
        "lantern" => one("lantern", (Surface::Planks, 0), 0.98, -24.0, -22.0, (1.25, 0.0)),
        "telephone" => one("telephone", (Surface::Tiles, 3), 0.92, -26.0, 20.0, (1.0, 0.0)),
        "clock" => one("clock", (Surface::Stones, 4), 0.86, -24.0, -18.0, (1.3, 0.0)),
        "radio" => one("radio", (Surface::Planks, 2), 0.92, -24.0, -20.0, (1.15, 0.0)),
        "camera" => one("camera", (Surface::Parquet, 1), 0.9, -26.0, -22.0, (0.95, 0.0)),
        "cassette" => still((Surface::Stones, 1), (0.1, 0.0), 2.85, vec![
            (vec![body(cassette())], put(-0.1, -0.35, 1.0, -90.0, 12.0, 0.0)),
            (vec![body(rack::tool(Tool::Pencil).0)], put(-1.15, 0.75, 1.75, 0.0, 68.0, 0.0)),
        ]),
        "driver" => still((Surface::Tiles, 3), (0.35, 0.0), 2.85, vec![
            (vec![body(rack::tool(Tool::Driver).0)], put(-1.0, 1.25, 1.9, 0.0, 135.0, 0.0)),
            (vec![body(screw_in_table(CREAM, WHITE, NAVY))], put(-0.5, -0.3, 0.62, 0.0, 0.0, 0.0)),
        ]),
        _ => still((Surface::Tiles, 1), (1.32, 0.0), 2.85, vec![(vec![body(screw_in_table(CREAM, WHITE, NAVY))], put(0.2, 0.0, 1.0, 0.0, 0.0, 0.0))]),
    }
}

/// A cassette facing +Z.
fn cassette() -> Vec<Shape> {
    let mut v = vec![
        plate(2.9, 1.86, 0.34, 0.14, CREAM, O), plate(2.5, 1.2, 0.06, 0.1, CORAL, [0.0, 0.16, 0.18]), plate(2.5, 0.42, 0.07, 0.08, WHITE, [0.0, 0.54, 0.19]),
        plate(1.7, 0.56, 0.07, 0.26, NAVY, [0.0, 0.0, 0.2]), plate(1.9, 0.3, 0.1, 0.06, SAND, [0.0, -0.76, 0.17]),
        block(1.7, 0.05, 0.02, INK, [0.0, 0.54, 0.235]),
    ];
    for x in [-0.52, 0.52] {
        v.push(rod(0.21, 0.08, WHITE, [x, 0.0, 0.22], Z));
        v.push(rod(0.13, 0.09, INK, [x, 0.0, 0.225], Z));
        for a in 0..3 {
            v.push(block(0.05, 0.3, 0.05, WHITE, [x, 0.0, 0.26]).turned(0.0, 0.0, a as f32 * 60.0));
        }
    }
    for x in [-1.3, 1.3] {
        for y in [-0.78, 0.78] {
            v.push(rod(0.07, 0.04, SILVER, [x, y, 0.18], Z));
        }
    }
    v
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
