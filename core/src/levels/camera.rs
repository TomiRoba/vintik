use crate::kit::*;

pub fn level() -> Level {
    let mut blades = vec![hoop(0.46, 0.36, 0.08, DARK, O, Z)];
    for i in 0..6 {
        let a = i as f32 * 60.0;
        let r = a.to_radians();
        blades.push(block(0.36, 0.2, 0.03, STEEL, [r.cos() * 0.24, r.sin() * 0.24, 0.01 * (i % 2) as f32]).turned(0.0, 0.0, a + 35.0));
    }
    let around = |a: f32, r: f32, z: f32| { let a = a.to_radians(); [a.cos() * r, -0.05 + a.sin() * r, z] };
    let mut parts = vec![
        body(vec![
            frame(2.8, 1.6, 0.9, 0.24, 0.1, SAND, O),
            plate(2.7, 1.5, 0.08, 0.2, WALNUT, [0.0, 0.0, 0.4]),
            hoop(0.8, 0.5, 0.12, SILVER, [0.0, -0.05, 0.48], Z),
            plate(1.3, 0.9, 0.06, 0.04, DARK, [0.0, 0.0, -0.06]).cut(0.0, 0.0, 0.8, 0.55),
        ]),
        part("shutter", "Shutter", [0.0, -0.05, 0.56], F, blades).by(&["barrel"]).can(&[Worn, Dry]),
        part("barrel", "Lens barrel", [0.0, -0.05, 0.8], F, vec![
            hoop(0.64, 0.48, 0.38, DARK, O, Z), hoop(0.67, 0.6, 0.1, STEEL, [0.0, 0.0, 0.05], Z), hoop(0.84, 0.6, 0.06, SILVER, [0.0, 0.0, -0.2], Z),
        ]).by(&["glass", "lens1", "lens2", "lens3"]).can(&[Dry]),
        part("glass", "Lens", [0.0, -0.05, 1.02], F, vec![
            rod(0.5, 0.1, SKY, O, Z).glass(0.55), blob(0.4, [1.0, 1.0, 0.22], SKY, [0.0, 0.0, 0.03]).glass(0.4),
        ]).by(&["ring"]).can(&[Dirty, Cracked]),
        part("ring", "Front ring", [0.0, -0.05, 1.1], F, vec![hoop(0.64, 0.47, 0.12, BRASS, O, Z)]).by(&["ring1", "ring2"]).can(&[Worn]),
        part("top", "Top cover", [0.0, 0.92, 0.0], UP, vec![
            block(1.0, 0.3, 0.8, SAND, O), plate(0.44, 0.17, 0.06, 0.05, SKY, [0.0, 0.0, 0.41]), block(0.4, 0.06, 0.36, DARK, [0.0, 0.17, 0.0]),
        ]).by(&["top1", "top2"]).can(&[Cracked]),
        part("prism", "Finder prism", [0.0, 0.84, 0.0], UP, vec![block(0.4, 0.16, 0.44, SKY, O), block(0.46, 0.05, 0.5, DARK, [0.0, -0.08, 0.0])]).by(&["top"]).can(&[Dirty, Worn]),
        part("dial", "Speed dial", [0.95, 0.9, 0.0], UP, vec![
            rod(0.28, 0.16, SILVER, O, Y), rod(0.2, 0.06, DARK, [0.0, 0.1, 0.0], Y),
        ]).by(&["dialpin"]).can(&[Worn, Dry]),
        part("release", "Shutter button", [-0.72, 0.86, 0.12], UP, vec![rod(0.13, 0.14, CORAL, O, Y), rod(0.18, 0.05, SILVER, [0.0, -0.05, 0.0], Y)]).can(&[Dry, Worn]),
        part("lever", "Film lever", [-1.1, 0.88, 0.0], UP, vec![rod(0.17, 0.12, SILVER, O, Y), block(0.12, 0.06, 0.5, SILVER, [-0.06, 0.03, 0.22])]).can(&[Dry, Worn]),
        part("grip", "Leather grip", [-1.05, -0.02, 0.46], F, vec![plate(0.44, 1.2, 0.08, 0.12, CORAL, O)]).can(&[Cracked, Worn]),
        part("strip", "Film", [0.0, 0.0, -0.18], BK, vec![
            plate(1.5, 0.66, 0.04, 0.02, INK, O).cut(-0.5, 0.0, 0.36, 0.36).cut(0.0, 0.0, 0.36, 0.36).cut(0.5, 0.0, 0.36, 0.36),
        ]).by(&["roll", "spool", "press"]).can(&[Slack]),
        part("press", "Pressure plate", [0.0, 0.0, -0.28], BK, vec![plate(1.0, 0.9, 0.05, 0.05, STEEL, O), block(0.7, 0.1, 0.03, BRASS, [0.0, 0.2, -0.03]), block(0.7, 0.1, 0.03, BRASS, [0.0, -0.2, -0.03])])
            .by(&["press1", "press2"]).can(&[Worn, Cracked, Slipped]),
        part("roll", "Film roll", [-0.92, 0.0, -0.18], BK, vec![
            rod(0.23, 0.8, MUSTARD, O, Y), rod(0.24, 0.08, DARK, [0.0, 0.42, 0.0], Y), rod(0.24, 0.08, DARK, [0.0, -0.42, 0.0], Y), rod(0.08, 0.14, DARK, [0.0, 0.5, 0.0], Y),
        ]).by(&["door"]).can(&[Worn]),
        part("spool", "Take-up spool", [0.92, 0.0, -0.18], BK, vec![
            rod(0.13, 0.9, CREAM, O, Y), rod(0.23, 0.06, CREAM, [0.0, 0.42, 0.0], Y), rod(0.23, 0.06, CREAM, [0.0, -0.42, 0.0], Y),
        ]).by(&["door"]).can(&[Worn, Dry]),
        part("door", "Back door", [0.0, 0.0, -0.49], BK, vec![
            plate(2.7, 1.5, 0.08, 0.2, WALNUT, O), plate(0.7, 0.5, 0.05, 0.08, SAND, [0.3, 0.0, -0.05]),
        ]).by(&["back1", "back2", "back3", "back4"]).can(&[Hole]),
    ];
    parts.extend(screws("ring", 0.055, &[around(35.0, 0.555, 1.16), around(215.0, 0.555, 1.16)], F));
    parts.extend(screws("lens", 0.07, &[around(90.0, 0.745, 0.63), around(210.0, 0.745, 0.63), around(330.0, 0.745, 0.63)], F));
    parts.extend(screws("top", 0.075, &[[-0.36, 1.07, 0.0], [0.36, 1.07, 0.0]], UP));
    parts.push(screw("dialpin", 0.08, [0.95, 1.03, 0.0], UP));
    parts.extend(inner("press", 0.07, &[[-0.4, 0.0, -0.3], [0.4, 0.0, -0.3]], BK, &["door"]));
    parts.extend(screws("back", 0.09, &corners(1.14, 0.56, -0.54), BK));
    Level {
        id: "camera", name: "Film camera", place: (Surface::Parquet, 5), view: (-36.0, -20.0), size: 1.75, parts,
        faults: vec![("glass", Dirty), ("shutter", Worn), ("spool", Worn), ("strip", Slack), ("press", Slipped), ("grip", Cracked), ("dial", Worn), ("prism", Worn), ("lever", Dry), ("top", Cracked), ("barrel", Dry)],
        alive: vec![
            ("shutter", Spin([0.0, 0.0, 4.0])), ("ring", Swing([0.0, 0.0, 0.4])), ("dial", Swing([0.0, 0.7, 0.0])), ("release", Bob([0.0, -0.04, 0.0])),
            ("lever", Swing([0.0, 0.6, 0.0])), (WHOLE, Bob([0.0, 0.03, 0.0])),
        ],
        voice: Voice::Shutter,
    }
}
