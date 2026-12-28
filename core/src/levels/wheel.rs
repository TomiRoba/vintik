use crate::kit::*;
use std::f32::consts::TAU;

/// A wheel of the van with its brake, on a stand.
pub fn level() -> Level {
    let shoe = |s: f32| vec![tube(&[[s * 0.3, 0.62, 0.0], [s * 0.66, 0.36, 0.0], [s * 0.74, 0.0, 0.0], [s * 0.66, -0.36, 0.0], [s * 0.3, -0.62, 0.0]], 0.1, SAND), block(0.2, 0.16, 0.12, STEEL, [s * 0.58, 0.0, 0.0])];
    let nuts: Vec<V3> = (0..5).map(|i| i as f32 / 5.0 * TAU + 0.3).map(|a| [a.cos() * 0.36, a.sin() * 0.36, 0.52]).collect();
    let mut rim = vec![hoop(1.02, 0.82, 0.3, CREAM, O, Z), rod(0.86, 0.08, CREAM, [0.0, 0.0, 0.04], Z)];
    rim.extend((0..5).map(|i| i as f32 / 5.0 * TAU).map(|a| rod(0.12, 0.02, DARK, [a.cos() * 0.62, a.sin() * 0.62, 0.085], Z)));
    let mut tyre = vec![torus(1.24, 0.25, INK, O, Z)];
    tyre.extend((0..28).map(|i| i as f32 / 28.0 * TAU).map(|a| block(0.05, 0.12, 0.34, DARK, [a.cos() * 1.47, a.sin() * 1.47, 0.0]).turned(0.0, 0.0, a.to_degrees())));
    let mut parts = vec![
        body(vec![
            rod(1.0, 0.1, TEAL, [0.0, 0.0, -0.2], Z), rod(0.16, 0.86, STEEL, [0.0, 0.0, 0.1], Z), block(0.5, 1.3, 0.3, WALNUT, [0.0, -1.15, -0.62]), block(1.9, 0.18, 1.5, WOOD, [0.0, -1.78, -0.2]),
            block(0.24, 0.9, 0.24, WALNUT, [0.0, -0.3, -0.62]), rod(0.2, 0.5, DARK, [0.0, 0.0, -0.45], Z),
        ]),
        part("shoe1", "Brake shoe", [0.0, 0.0, -0.04], F, shoe(-1.0)).fit("shoe").by(&["spring", "cylinder"]).can(&[Worn]),
        part("shoe2", "Brake shoe", [0.0, 0.0, -0.04], F, shoe(1.0)).fit("shoe2").by(&["spring", "cylinder"]).can(&[Worn]),
        part("spring", "Brake spring", [0.0, 0.42, 0.04], F, vec![tube(&(0..13).map(|i| [-0.42 + i as f32 * 0.07, if i % 2 == 0 { 0.05 } else { -0.05 }, 0.0]).collect::<Vec<_>>(), 0.03, SILVER), plate(0.84, 0.13, 0.02, 0.05, STEEL, [0.0, 0.0, -0.02])]).by(&["drum"]).can(&[Slipped, Worn]),
        part("cylinder", "Brake cylinder", [0.0, -0.44, 0.02], F, vec![rod(0.12, 0.42, NAVY, O, X), rod(0.07, 0.6, SILVER, O, X), rod(0.05, 0.08, BRASS, [0.0, 0.0, 0.12], Z)]).by(&["drum"]).can(&[Worn, Dry]),
        part("bearing", "Bearing", [0.0, 0.0, 0.08], F, (0..8).map(|i| i as f32 / 8.0 * TAU).map(|a| ball(0.05, STEEL, [a.cos() * 0.24, a.sin() * 0.24, 0.0])).chain([hoop(0.32, 0.27, 0.12, SILVER, O, Z), hoop(0.21, 0.17, 0.12, SILVER, O, Z)]).collect()).by(&["drum"]).can(&[Dry, Worn]),
        part("drum", "Brake drum", [0.0, 0.0, 0.2], F, vec![hoop(0.92, 0.84, 0.24, STEEL, [0.0, 0.0, -0.1], Z), rod(0.9, 0.07, STEEL, O, Z), rod(0.3, 0.12, SILVER, O, Z)]).by(&["rim"]).can(&[Cracked, Dirty]),
        part("tube", "Inner tube", [0.0, 0.0, 0.3], F, vec![torus(1.24, 0.17, CORAL, O, Z)]).by(&["tyre", "valve"]).can(&[Hole, Worn]),
        part("tyre", "Tyre", [0.0, 0.0, 0.34], F, tyre).by(&["rim"]).can(&[Hole, Worn]),
        part("valve", "Valve", [0.0, 0.0, 0.5], F, vec![rod(0.06, 0.3, BRASS, [0.0, 0.93, 0.08], Z), rod(0.09, 0.1, DARK, [0.0, 0.93, 0.24], Z)]).can(&[Worn, Dry]),
        part("rim", "Rim", [0.0, 0.0, 0.42], F, rim).by(&["nut1", "nut2", "nut3", "nut4", "nut5", "valve"]).can(&[Cracked, Dirty]),
        part("cap", "Hub cap", [0.0, 0.0, 0.66], F, vec![rod(0.56, 0.1, TEAL, O, Z), hoop(0.5, 0.42, 0.04, SILVER, [0.0, 0.0, 0.06], Z)]).by(&["cap1"]).can(&[Cracked, Worn]),
        part("sensor", "Speed sensor", [-0.55, 0.3, -0.36], BK, vec![block(0.4, 0.3, 0.2, NAVY, O), rod(0.08, 0.1, BRASS, [0.0, 0.0, -0.12], Z)]).by(&["wire", "sensor1"]).can(&[Worn, Joint]),
        plug("wire", "Sensor plug", [-0.55, 0.42, -0.52], BK, ([-0.75, -0.3, -0.35], [-0.3, 0.72, -0.62], MUSTARD)).by(&["cover"]),
        part("coil", "Magnet coil", [0.55, 0.3, -0.38], BK, vec![rod(0.17, 0.44, 0xC4683F, O, X), rod(0.22, 0.06, DARK, [-0.23, 0.0, 0.0], X), rod(0.22, 0.06, DARK, [0.23, 0.0, 0.0], X)]).by(&["cover"]).can(&[Unwound, Worn]),
        part("hose", "Brake hose", [0.0, -0.4, -0.36], BK, vec![tube(&[[-0.6, 0.0, 0.0], [-0.3, 0.12, -0.02], [0.3, -0.12, -0.02], [0.6, 0.0, 0.0]], 0.06, INK), rod(0.09, 0.12, BRASS, [-0.6, 0.0, 0.0], X), rod(0.09, 0.12, BRASS, [0.6, 0.0, 0.0], X)]).by(&["hose1", "hose2", "cover"]).can(&[Worn, Cracked]),
        part("cover", "Back cover", [0.0, 0.12, -0.72], BK, vec![rod(0.98, 0.08, CREAM, O, Z), rod(0.24, 0.12, DARK, O, Z)]).by(&["back1", "back2", "back3", "back4"]).can(&[Cracked, Hole]),
    ];
    parts.extend(inner("nut", 0.1, &nuts, F, &["cap"]));
    parts.push(screw("cap1", 0.12, [0.0, 0.0, 0.73], F));
    parts.push(screw("sensor1", 0.06, [-0.55, 0.2, -0.47], BK).by(&["cover"]));
    parts.extend(inner("hose", 0.06, &[[-0.3, -0.3, -0.44], [0.3, -0.52, -0.44]], BK, &["cover"]));
    parts.extend(screws("back", 0.09, &corners(0.58, 0.58, -0.77).map(|p| [p[0], p[1] + 0.12, p[2]]), BK));
    let roll = Spin([0.0, 0.0, -3.0]);
    Level {
        id: "wheel", name: "Wheel of the van", place: (Surface::Terrazzo, 4), view: (-32.0, -20.0), size: 2.0, parts,
        faults: vec![("tube", Hole), ("tyre", Hole), ("bearing", Dry), ("valve", Worn), ("spring", Slipped), ("shoe1", Worn), ("shoe2", Worn), ("cap", Cracked), ("coil", Unwound), ("sensor", Joint), ("hose", Worn)],
        alive: vec![("tyre", roll), ("rim", roll), ("valve", roll), ("cap", roll), ("drum", roll), ("tube", roll)],
        voice: Voice::Whirr,
    }
}
