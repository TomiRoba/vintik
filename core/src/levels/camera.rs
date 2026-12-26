use crate::kit::*;

pub fn level() -> Level {
    let mut blades = vec![hoop(0.46, 0.38, 0.08, DARK, O, Z)];
    for i in 0..6 {
        let a = i as f32 * 60.0;
        let r = a.to_radians();
        blades.push(block(0.36, 0.2, 0.03, STEEL, [r.cos() * 0.24, r.sin() * 0.24, 0.01 * (i % 2) as f32]).turned(0.0, 0.0, a + 35.0));
    }
    let mut parts = vec![
        body(vec![
            frame(2.8, 1.6, 0.9, 0.24, 0.1, SAND, O),
            plate(2.7, 1.5, 0.08, 0.2, WALNUT, [0.0, 0.0, 0.4]),
            hoop(0.76, 0.5, 0.16, SILVER, [0.0, -0.05, 0.5], Z),
            block(1.0, 0.36, 0.8, SAND, [0.0, 0.92, 0.0]),
            plate(0.5, 0.2, 0.06, 0.05, SKY, [0.0, 0.93, 0.41]),
            rod(0.12, 0.12, SILVER, [-0.75, 0.84, 0.0], Y),
            plate(1.3, 0.9, 0.06, 0.04, DARK, [0.0, 0.0, -0.06]).cut(0.0, 0.0, 0.8, 0.55),
        ]),
        part("shutter", "Shutter", [0.0, -0.05, 0.54], F, blades).by(&["barrel"]).can(&[Worn, Dirty]),
        part("barrel", "Lens barrel", [0.0, -0.05, 0.8], F, vec![
            hoop(0.64, 0.48, 0.42, DARK, O, Z), hoop(0.67, 0.6, 0.1, STEEL, [0.0, 0.0, 0.05], Z),
        ]).by(&["glass"]),
        part("glass", "Lens", [0.0, -0.05, 1.02], F, vec![
            rod(0.5, 0.1, SKY, O, Z).glass(0.55), blob(0.4, [1.0, 1.0, 0.22], SKY, [0.0, 0.0, 0.03]).glass(0.4),
        ]).by(&["ring"]).can(&[Dirty, Cracked]),
        part("ring", "Front ring", [0.0, -0.05, 1.1], F, vec![hoop(0.62, 0.47, 0.12, BRASS, O, Z)]).can(&[Worn]),
        part("dial", "Speed dial", [0.9, 0.86, 0.0], UP, vec![
            rod(0.28, 0.16, SILVER, O, Y), rod(0.2, 0.06, DARK, [0.0, 0.1, 0.0], Y), block(0.04, 0.04, 0.16, CORAL, [0.0, 0.13, 0.08]),
        ]).can(&[Worn, Dirty]),
        part("grip", "Leather grip", [-1.0, -0.02, 0.46], F, vec![plate(0.46, 1.2, 0.08, 0.12, CORAL, O)]).can(&[Cracked, Dirty]),
        part("strip", "Film", [0.0, 0.0, -0.18], BK, vec![
            plate(1.5, 0.66, 0.04, 0.02, INK, O).cut(-0.5, 0.0, 0.36, 0.36).cut(0.0, 0.0, 0.36, 0.36).cut(0.5, 0.0, 0.36, 0.36),
        ]).by(&["roll", "spool"]),
        part("roll", "Film roll", [-0.92, 0.0, -0.18], BK, vec![
            rod(0.24, 0.8, MUSTARD, O, Y), rod(0.25, 0.08, DARK, [0.0, 0.42, 0.0], Y), rod(0.25, 0.08, DARK, [0.0, -0.42, 0.0], Y), rod(0.08, 0.14, DARK, [0.0, 0.5, 0.0], Y),
        ]).by(&["door"]).can(&[Worn]),
        part("spool", "Take-up spool", [0.92, 0.0, -0.18], BK, vec![
            rod(0.13, 0.9, CREAM, O, Y), rod(0.24, 0.06, CREAM, [0.0, 0.42, 0.0], Y), rod(0.24, 0.06, CREAM, [0.0, -0.42, 0.0], Y),
        ]).by(&["door"]).can(&[Dirty, Worn]),
        part("door", "Back door", [0.0, 0.0, -0.44], BK, vec![
            plate(2.6, 1.4, 0.08, 0.18, WALNUT, O), plate(0.7, 0.5, 0.05, 0.08, SAND, [0.3, 0.0, -0.05]),
        ]).by(&["back1", "back2"]),
    ];
    parts.extend(screws("back", 0.1, &[[-1.1, 0.0, -0.49], [1.1, 0.0, -0.49]], BK));
    Level {
        id: "camera", name: "Film camera", view: (-36.0, -20.0), size: 1.75, parts,
        faults: vec![("glass", Dirty), ("spool", Worn), ("shutter", Worn), ("grip", Cracked)],
        alive: vec![("shutter", Spin([0.0, 0.0, 4.0])), ("ring", Swing([0.0, 0.0, 0.4])), ("dial", Swing([0.0, 0.7, 0.0]))],
        voice: Voice::Shutter,
    }
}
