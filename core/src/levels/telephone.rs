use crate::kit::*;

pub fn level() -> Level {
    let mut wheel = plate(1.44, 1.44, 0.07, 0.72, CREAM, O);
    let mut numbers = vec![rod(0.76, 0.06, WHITE, O, Z)];
    for i in 0..10 {
        let a = (60.0 + i as f32 * 29.0_f32).to_radians();
        wheel = wheel.drill(a.cos() * 0.51, a.sin() * 0.51, 0.115);
        numbers.push(rod(0.05, 0.03, CORAL, [a.cos() * 0.51, a.sin() * 0.51, 0.04], Z));
    }
    let gong = || vec![blob(0.4, [1.0, 1.0, 0.5], BRASS, [0.0, 0.0, -0.02]), rod(0.4, 0.06, BRASS, [0.0, 0.0, 0.02], Z)];
    let cap = || vec![cone(0.32, 0.24, 0.22, CORAL, O, Y), rod(0.22, 0.05, DARK, [0.0, -0.12, 0.0], Y)];
    let mut parts = vec![
        body(vec![
            frame(2.7, 1.9, 1.1, 0.34, 0.12, TEAL, O),
            plate(2.6, 1.8, 0.1, 0.3, TEAL, [0.0, 0.0, 0.46]),
            plate(2.5, 1.7, 0.06, 0.24, SAND, [0.0, 0.0, 0.0]),
            block(0.3, 0.3, 0.7, TEAL, [-0.72, 1.0, 0.0]), block(0.3, 0.3, 0.7, TEAL, [0.72, 1.0, 0.0]),
            rod(0.06, 0.16, STEEL, [0.0, -0.05, 0.56], Z),
            rod(0.06, 0.2, STEEL, [-0.58, 0.32, -0.08], Z), rod(0.06, 0.2, STEEL, [0.58, 0.32, -0.08], Z),
            block(0.4, 0.14, 0.9, DARK, [-0.95, -0.98, 0.0]), block(0.4, 0.14, 0.9, DARK, [0.95, -0.98, 0.0]),
        ]),
        part("disc", "Number disc", [0.0, -0.05, 0.54], F, numbers).by(&["wheel", "disc1", "disc2"]).can(&[Cracked, Worn]),
        part("spring", "Return spring", [0.0, -0.05, 0.6], F, vec![hoop(0.3, 0.25, 0.05, STEEL, O, Z), hoop(0.2, 0.15, 0.05, STEEL, O, Z)]).by(&["wheel"]).can(&[Worn, Dry]),
        part("wheel", "Finger wheel", [0.0, -0.05, 0.68], F, vec![wheel]).by(&["hub"]).can(&[Cracked, Worn]),
        screw("hub", 0.17, [0.0, -0.05, 0.74], F),
        part("handset", "Handset", [0.0, 1.32, 0.0], UP, vec![
            tube(&[[-1.05, -0.02, 0.0], [-0.8, 0.16, 0.0], [0.0, 0.22, 0.0], [0.8, 0.16, 0.0], [1.05, -0.02, 0.0]], 0.15, CORAL),
            rod(0.21, 0.14, CORAL, [-1.1, -0.04, 0.0], Y), rod(0.21, 0.14, CORAL, [1.1, -0.04, 0.0], Y),
        ]).by(&["cap1", "cap2"]).can(&[Cracked]),
        part("cap1", "Earpiece", [-1.1, 1.18, 0.0], [-1.0, 0.0, 0.0], cap()).fit("cap").can(&[Worn, Joint]),
        part("cap2", "Mouthpiece", [1.1, 1.18, 0.0], RT, cap()).fit("cap").can(&[Joint, Worn]),
        part("gong1", "Bell", [-0.58, 0.32, -0.24], BK, gong()).fit("gong").by(&["nut1"]).can(&[Cracked, Worn]),
        part("gong2", "Bell", [0.58, 0.32, -0.24], BK, gong()).fit("gong").by(&["nut2"]).can(&[Worn, Cracked]),
        part("clapper", "Clapper", [0.0, 0.12, -0.2], BK, vec![rod(0.04, 0.5, STEEL, [0.0, 0.1, 0.0], Y), ball(0.1, CORAL, [0.0, 0.34, 0.0]), rod(0.1, 0.12, DARK, [0.0, -0.12, 0.0], Z)])
            .by(&["yoke"]).can(&[Worn, Dry]),
        part("yoke", "Clapper bridge", [0.0, -0.06, -0.32], BK, vec![plate(0.66, 0.16, 0.05, 0.06, STEEL, O)]).by(&["yoke1", "yoke2"]).can(&[Worn, Slipped]),
        part("coil", "Coil", [-0.55, -0.48, -0.22], BK, vec![
            rod(0.18, 0.7, 0xC4683F, O, X), rod(0.23, 0.07, DARK, [-0.38, 0.0, 0.0], X), rod(0.23, 0.07, DARK, [0.38, 0.0, 0.0], X),
        ]).by(&["cover"]).can(&[Worn, Joint, Unwound]),
        part("board", "Circuit board", [0.52, -0.5, -0.08], BK, board(1.1, 0.5, -1.0)).by(&["wire", "board1", "board2"]).can(&[Joint, Worn]),
        plug("wire", "Line plug", [0.7, -0.45, -0.22], BK, ([1.1, -0.12, -0.08], [0.25, -0.2, -0.5], CORAL)).by(&["cover"]),
        part("cover", "Back cover", [0.0, 0.0, -0.6], BK, vec![plate(2.6, 1.8, 0.08, 0.3, DARK, O), plate(1.2, 0.3, 0.04, 0.06, SAND, [0.0, 0.3, -0.05])])
            .by(&["back1", "back2", "back3", "back4"]).can(&[Cracked, Hole]),
    ];
    parts.extend(inner("disc", 0.055, &[[-0.32, -0.05, 0.57], [0.32, -0.05, 0.57]], F, &["wheel"]));
    parts.push(screw("nut1", 0.075, [-0.58, 0.32, -0.46], BK).by(&["cover"]));
    parts.push(screw("nut2", 0.075, [0.58, 0.32, -0.46], BK).by(&["cover"]));
    parts.extend(inner("yoke", 0.06, &[[-0.25, -0.06, -0.35], [0.25, -0.06, -0.35]], BK, &["cover"]));
    parts.extend(inner("board", 0.06, &[[0.06, -0.68, -0.11], [0.98, -0.68, -0.11]], BK, &["cover"]));
    parts.extend(screws("back", 0.1, &corners(1.1, 0.7, -0.65), BK));
    Level {
        id: "telephone", name: "Rotary telephone", place: (Surface::Parquet, 0), view: (-32.0, 18.0), size: 1.9, parts,
        faults: vec![("wire", Loose), ("coil", Unwound), ("disc", Worn), ("gong1", Worn), ("clapper", Worn), ("handset", Cracked), ("cap2", Joint), ("board", Joint), ("cap1", Worn), ("cover", Cracked), ("yoke", Slipped), ("wheel", Cracked)],
        alive: vec![
            ("wheel", Swing([0.0, 0.0, 1.4])), ("clapper", Swing([0.0, 0.0, 0.3])), ("handset", Bob([0.0, 0.05, 0.0])), ("cap1", Bob([0.0, 0.05, 0.0])), ("cap2", Bob([0.0, 0.05, 0.0])),
            (WHOLE, Swing([0.0, 0.0, 0.035])),
        ],
        voice: Voice::Ring,
    }
}
