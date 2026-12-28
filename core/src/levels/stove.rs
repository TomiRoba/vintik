use crate::kit::*;

/// It keeps the van warm, and the tea.
pub fn level() -> Level {
    let knob = || vec![rod(0.17, 0.14, CREAM, O, Z), block(0.05, 0.2, 0.08, DARK, [0.0, 0.0, 0.07])];
    let flame = |x: f32, h: f32| [cone(0.13, 0.01, h, 0xFF9A3C, [x, h * 0.5, 0.0], Y).lit(), cone(0.07, 0.01, h * 0.6, 0xFFE28A, [x, h * 0.3, 0.07], Y).lit()];
    let mut parts = vec![
        body(vec![
            frame(2.3, 1.9, 1.3, 0.22, 0.12, CORAL, O), plate(2.12, 1.74, 0.06, 0.15, INK, [0.0, 0.0, -0.1]), plate(2.2, 1.8, 0.08, 0.2, CORAL, [0.0, 0.0, 0.58]).cut(0.0, 0.14, 1.36, 1.0),
            block(0.24, 0.34, 0.24, DARK, [-0.85, -1.1, 0.35]), block(0.24, 0.34, 0.24, DARK, [0.85, -1.1, 0.35]), block(0.24, 0.34, 0.24, DARK, [-0.85, -1.1, -0.35]), block(0.24, 0.34, 0.24, DARK, [0.85, -1.1, -0.35]),
        ]),
        part("brick", "Fire brick", [0.0, 0.16, 0.0], F, vec![block(1.36, 0.9, 0.12, 0xC98A62, O), block(1.3, 0.03, 0.03, WALNUT, [0.0, 0.15, 0.06]), block(1.3, 0.03, 0.03, WALNUT, [0.0, -0.15, 0.06])]).by(&["burner", "igniter"]).can(&[Cracked, Dirty]),
        part("burner", "Burner", [-0.1, -0.26, 0.3], F, vec![rod(0.1, 0.9, STEEL, O, X), rod(0.05, 0.92, BRASS, [0.0, 0.08, 0.0], X), rod(0.15, 0.1, DARK, [-0.42, 0.0, 0.0], X)]).by(&["grate"]).can(&[Worn, Dry]),
        part("igniter", "Lighter", [0.5, -0.14, 0.3], F, vec![rod(0.08, 0.3, WHITE, [0.0, 0.0, 0.0], Y), rod(0.03, 0.46, STEEL, [0.0, 0.08, 0.0], Y), rod(0.1, 0.08, BRASS, [0.0, -0.14, 0.0], Y)]).by(&["grate"]).can(&[Joint, Worn]),
        part("grate", "Grate", [0.0, 0.12, 0.5], F, (0..6).map(|i| block(0.05, 0.86, 0.05, STEEL, [-0.5 + i as f32 * 0.2, 0.0, 0.0])).chain([-0.38, 0.38].map(|y| block(1.24, 0.06, 0.06, STEEL, [0.0, y, 0.0]))).collect()).by(&["door"]).can(&[Worn, Cracked]),
        part("door", "Door", [0.0, 0.14, 0.7], F, vec![frame(1.72, 1.36, 0.1, 0.16, 0.24, NAVY, O), plate(1.3, 0.94, 0.03, 0.08, 0xFFD9A0, O).glass(0.2)]).by(&["door1", "door2", "door3", "door4", "latch"]).can(&[Cracked, Dirty]),
        part("latch", "Latch", [0.62, 0.14, 0.82], F, vec![block(0.12, 0.4, 0.1, BRASS, O), ball(0.08, CREAM, [0.0, 0.18, 0.06])]).can(&[Dry, Worn]),
        part("knob1", "Knob", [-0.5, -0.74, 0.7], F, knob()).fit("knob").can(&[Dry, Worn]),
        part("knob2", "Knob", [0.5, -0.74, 0.7], F, knob()).fit("knob").can(&[Dry, Worn]),
        part("lid", "Lid", [0.0, 1.0, 0.0], UP, vec![block(2.4, 0.14, 1.36, NAVY, O), rod(0.36, 0.05, INK, [0.5, 0.08, 0.05], Y)]).by(&["lid1", "lid2", "lid3", "lid4", "pipe", "kettle"]).can(&[Cracked]),
        part("pipe", "Chimney", [-0.62, 1.4, -0.1], UP, vec![rod(0.22, 0.7, STEEL, O, Y), rod(0.27, 0.08, SILVER, [0.0, 0.1, 0.0], Y), rod(0.36, 0.06, SILVER, [0.0, -0.31, 0.0], Y), rod(0.16, 0.02, INK, [0.0, 0.35, 0.0], Y)]).by(&["pipe1", "pipe2"]).can(&[Hole, Cracked]),
        part("kettle", "Kettle", [0.5, 1.36, 0.05], UP, vec![
            blob(0.36, [1.0, 0.8, 1.0], MUSTARD, O), rod(0.27, 0.06, MUSTARD, [0.0, -0.24, 0.0], Y), rod(0.16, 0.05, CREAM, [0.0, 0.27, 0.0], Y), ball(0.06, DARK, [0.0, 0.33, 0.0]),
            tube(&[[0.28, 0.0, 0.0], [0.42, 0.06, 0.0], [0.5, 0.2, 0.0]], 0.06, MUSTARD), tube(&[[-0.24, 0.2, 0.0], [-0.12, 0.5, 0.0], [0.12, 0.5, 0.0], [0.24, 0.2, 0.0]], 0.04, DARK),
        ]).can(&[Joint, Dirty]),
        part("fan", "Fan", [0.5, 0.3, -0.3], BK, (0..5).map(|i| { let a = i as f32 / 5.0 * std::f32::consts::TAU; block(0.3, 0.14, 0.04, SKY, [a.cos() * 0.2, a.sin() * 0.2, 0.0]).turned(0.0, 0.0, a.to_degrees()) }).chain([rod(0.11, 0.16, BRASS, O, Z)]).collect()).by(&["guard"]).can(&[Dry, Worn]),
        part("guard", "Fan guard", [0.5, 0.3, -0.46], BK, vec![hoop(0.46, 0.4, 0.06, STEEL, O, Z), block(0.84, 0.05, 0.04, STEEL, O), block(0.05, 0.84, 0.04, STEEL, O)]).by(&["guard1", "guard2"]).can(&[Worn]),
        part("coil", "Heating coil", [-0.5, 0.36, -0.28], BK, vec![rod(0.17, 0.7, 0xC4683F, O, X), rod(0.22, 0.06, DARK, [-0.37, 0.0, 0.0], X), rod(0.22, 0.06, DARK, [0.37, 0.0, 0.0], X)]).by(&["cover", "wire"]).can(&[Unwound, Worn]),
        plug("wire", "Power plug", [-0.5, 0.36, -0.52], BK, ([-0.95, -0.1, -0.2], [-0.35, -0.02, -0.56], CREAM)).by(&["cover"]),
        part("tank", "Fuel tank", [0.0, -0.5, -0.32], BK, vec![rod(0.24, 1.3, GREEN, O, X), rod(0.1, 0.12, BRASS, [0.45, 0.24, 0.0], Y)]).by(&["strap"]).can(&[Hole, Worn]),
        part("strap", "Tank clamp", [0.0, -0.5, -0.58], BK, vec![plate(0.2, 0.7, 0.04, 0.06, STEEL, O)]).by(&["strap1", "strap2"]).can(&[Worn]),
        part("cover", "Back cover", [0.0, 0.0, -0.7], BK, vec![plate(2.1, 1.72, 0.08, 0.2, NAVY, O).cut(0.5, 0.42, 0.6, 0.08).cut(0.5, 0.24, 0.6, 0.08)]).by(&["back1", "back2", "back3", "back4"]).can(&[Cracked]),
        body([flame(-0.42, 0.34), flame(-0.14, 0.52), flame(0.14, 0.4)].concat()).named("Fire"),
    ];
    let f = parts.last_mut().unwrap();
    (f.id, f.at) = ("fire".into(), [0.0, -0.16, 0.3]);
    parts.extend(screws("door", 0.08, &corners(0.74, 0.56, 0.76).map(|p| [p[0], p[1] + 0.14, p[2]]), F));
    parts.extend(screws("lid", 0.09, &[[-1.04, 1.08, 0.5], [1.04, 1.08, 0.5], [1.04, 1.08, -0.5], [-1.04, 1.08, -0.5]], UP));
    parts.extend(screws("pipe", 0.06, &[[-0.86, 1.13, 0.13], [-0.38, 1.13, 0.13]], UP));
    parts.extend(screws("back", 0.09, &corners(0.9, 0.7, -0.75), BK));
    parts.extend(inner("guard", 0.06, &[[0.07, 0.3, -0.5], [0.93, 0.3, -0.5]], BK, &["cover"]));
    parts.extend(inner("strap", 0.06, &[[0.0, -0.22, -0.61], [0.0, -0.78, -0.61]], BK, &["cover"]));
    Level {
        id: "stove", name: "Stove of the van", place: (Surface::Tiles, 5), view: (-34.0, -18.0), size: 1.95, parts,
        faults: vec![("igniter", Joint), ("burner", Worn), ("brick", Cracked), ("latch", Dry), ("knob2", Dry), ("pipe", Hole), ("kettle", Joint), ("fan", Dry), ("coil", Unwound), ("strap", Worn), ("lid", Cracked)],
        alive: vec![("fire", Show), ("fan", Spin([0.0, 0.0, 9.0])), ("kettle", Bob([0.0, 0.012, 0.0]))],
        voice: Voice::Whirr,
    }
}
