use crate::kit::*;

pub fn level() -> Level {
    let reel = |c: u32| {
        let mut p = plate(1.3, 1.3, 0.12, 0.65, c, O);
        for i in 0..5 {
            let a = (i as f32 * 72.0 + 18.0).to_radians();
            p = p.drill(a.cos() * 0.38, a.sin() * 0.38, 0.17);
        }
        vec![p, hoop(0.55, 0.3, 0.08, INK, [0.0, 0.0, -0.09], Z)]
    };
    let mut light = body(vec![cone(0.2, 0.95, 2.0, 0xFFF3C0, [2.75, 0.15, 0.0], X).glass(0.3)]).named("Light");
    light.id = "beam".into();
    let mut parts = vec![
        body(vec![
            frame(2.4, 1.7, 1.0, 0.2, 0.1, NAVY, O),
            plate(2.3, 1.6, 0.08, 0.16, SAND, [0.0, 0.0, -0.12]),
            block(0.2, 0.9, 0.2, NAVY, [-0.75, 1.1, 0.0]), block(0.2, 0.9, 0.2, NAVY, [0.75, 1.1, 0.0]),
            rod(0.06, 0.5, STEEL, [-0.75, 1.45, 0.2], Z), rod(0.06, 0.5, STEEL, [0.75, 1.45, 0.2], Z),
            block(2.0, 0.16, 1.2, DARK, [0.0, -0.95, 0.0]),
            hoop(0.32, 0.24, 0.12, STEEL, [1.24, 0.15, 0.0], X),
        ]),
        part("reel1", "Film reel", [-0.75, 1.5, 0.5], F, reel(CORAL)).fit("reel").by(&["hub1"]).can(&[Slack, Cracked]),
        part("reel2", "Film reel", [0.75, 1.5, 0.5], F, reel(MUSTARD)).fit("reel2").by(&["hub2"]).can(&[Worn, Dry]),
        part("lamp", "Projector lamp", [-0.72, -0.08, 0.1], F, vec![
            rod(0.16, 0.2, BRASS, [0.0, -0.14, 0.0], Y), blob(0.23, [1.0, 1.25, 1.0], WHITE, [0.0, 0.2, 0.0]).lit(),
        ]).by(&["shade"]).can(&[Worn]),
        part("shade", "Lamp housing", [-0.72, 0.0, 0.38], F, vec![plate(0.7, 1.0, 0.05, 0.08, STEEL, O).cut(0.0, 0.25, 0.4, 0.06).cut(0.0, 0.12, 0.4, 0.06).cut(0.0, -0.01, 0.4, 0.06)])
            .by(&["shade1", "shade2"]).can(&[Worn, Cracked]),
        part("gear1", "Gear", [0.36, 0.3, 0.08], F, cog(0.42, BRASS)).by(&["bridge"]).can(&[Worn, Dry]),
        part("gear2", "Small gear", [0.42, -0.35, 0.08], F, cog(0.25, CORAL)).by(&["bridge"]).can(&[Worn, Dry]),
        part("bridge", "Bridge", [0.4, 0.0, 0.25], F, vec![plate(0.24, 1.3, 0.05, 0.1, SAND, O), rod(0.07, 0.07, RED, [-0.03, 0.3, 0.02], Z), rod(0.07, 0.07, RED, [0.02, -0.35, 0.02], Z)])
            .by(&["bridge1", "bridge2"]).can(&[Cracked]),
        plug("wire", "Lamp plug", [-0.05, -0.55, 0.1], F, ([-0.4, -0.7, 0.0], [-0.1, 0.05, 0.36], RED)).by(&["door"]),
        part("lens", "Lens", [1.5, 0.15, 0.0], RT, vec![
            hoop(0.26, 0.19, 0.6, STEEL, O, X), hoop(0.31, 0.2, 0.14, TEAL, [0.1, 0.0, 0.0], X),
        ]).by(&["glass"]).can(&[Dry, Worn]),
        part("glass", "Front lens", [1.82, 0.15, 0.0], RT, vec![hoop(0.33, 0.24, 0.12, BRASS, O, X), rod(0.25, 0.05, SKY, O, X).glass(0.6)]).can(&[Cracked, Dirty]),
        part("door", "Side door", [0.0, 0.0, 0.54], F, vec![
            plate(2.34, 1.64, 0.08, 0.18, NAVY, O).cut(-0.6, 0.2, 0.5, 0.06).cut(-0.6, 0.06, 0.5, 0.06).cut(-0.6, -0.08, 0.5, 0.06),
            plate(0.8, 0.26, 0.04, 0.05, CREAM, [0.45, 0.38, 0.05]),
        ]).by(&["door1", "door2", "door3", "door4", "crank"]).can(&[Cracked]),
        part("crank", "Crank", [0.42, -0.35, 0.64], F, vec![
            rod(0.07, 0.16, BRASS, O, Z), block(0.12, 0.42, 0.08, BRASS, [0.0, -0.16, 0.1]), rod(0.09, 0.26, RED, [0.0, -0.32, 0.24], Z),
        ]).can(&[Worn]),
        part("motor", "Motor", [-0.5, 0.2, -0.32], BK, motor(0.2, 0.7, TEAL)).by(&["clamp"]).can(&[Worn, Dry, Unwound]),
        part("clamp", "Motor clamp", [-0.5, 0.2, -0.54], BK, vec![plate(0.2, 0.8, 0.04, 0.05, STEEL, O)]).by(&["clamp1", "clamp2"]).can(&[Slipped]),
        part("board", "Circuit board", [0.55, -0.3, -0.2], BK, board(0.9, 0.6, -1.0)).by(&["cover", "board1", "board2"]).can(&[Joint, Worn]),
        part("fuse", "Fuse", [0.55, 0.36, -0.25], BK, fuse(0.7, 0.09)).by(&["cover"]).can(&[Worn]),
        part("cover", "Back cover", [0.0, 0.0, -0.62], BK, vec![plate(2.3, 1.6, 0.08, 0.18, NAVY, O), plate(1.0, 0.2, 0.04, 0.05, CREAM, [0.0, 0.3, -0.05])])
            .by(&["back1", "back2", "back3", "back4"]).can(&[Cracked, Hole]),
        light,
    ];
    parts.push(screw("hub1", 0.13, [-0.75, 1.5, 0.57], F));
    parts.push(screw("hub2", 0.13, [0.75, 1.5, 0.57], F));
    parts.extend(screws("door", 0.09, &corners(1.0, 0.65, 0.59), F));
    parts.extend(inner("shade", 0.065, &[[-0.72, 0.4, 0.41], [-0.72, -0.4, 0.41]], F, &["door"]));
    parts.extend(inner("bridge", 0.065, &[[0.4, 0.55, 0.28], [0.4, -0.57, 0.28]], F, &["door"]));
    parts.extend(inner("clamp", 0.065, &[[-0.5, 0.52, -0.56], [-0.5, -0.12, -0.56]], BK, &["cover"]));
    parts.extend(inner("board", 0.06, &[[0.18, -0.53, -0.23], [0.92, -0.53, -0.23]], BK, &["cover"]));
    parts.extend(screws("back", 0.09, &corners(1.0, 0.65, -0.67), BK));
    Level {
        id: "projector", name: "Film projector", place: (Surface::Planks, 2), view: (-28.0, -16.0), size: 2.15, parts,
        faults: vec![("lamp", Worn), ("reel1", Slack), ("glass", Cracked), ("gear2", Worn), ("wire", Loose), ("motor", Unwound), ("cover", Hole), ("fuse", Worn), ("lens", Dry), ("door", Cracked)],
        alive: vec![
            ("beam", Show), ("reel1", Spin([0.0, 0.0, -2.0])), ("reel2", Spin([0.0, 0.0, -2.0])), ("hub1", Spin([0.0, 0.0, -2.0])), ("hub2", Spin([0.0, 0.0, -2.0])),
            ("crank", Spin([0.0, 0.0, -2.5])), ("gear1", Spin([0.0, 0.0, 1.4])), ("gear2", Spin([0.0, 0.0, -2.2])), (WHOLE, Bob([0.004, 0.006, 0.0])),
        ],
        voice: Voice::Whirr,
    }
}
