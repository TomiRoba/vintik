use crate::kit::*;

pub fn level() -> Level {
    let button = |c: u32| vec![rod(0.17, 0.2, c, O, Z)];
    let mut screen = vec![plate(1.42, 1.1, 0.06, 0.04, 0x9CC36B, O).lit()];
    for (x, y, w, h) in [(-0.4, -0.3, 0.5, 0.1), (0.25, -0.1, 0.4, 0.1), (0.45, 0.2, 0.3, 0.1), (-0.35, -0.12, 0.12, 0.22), (0.3, 0.08, 0.1, 0.1)] {
        screen.push(plate(w, h, 0.03, 0.0, 0x3E5B34, [x, y, 0.04]));
    }
    let mut parts = vec![
        body(vec![
            frame(3.2, 1.7, 0.6, 0.45, 0.1, PLUM, O),
            plate(3.1, 1.6, 0.08, 0.4, PLUM, [0.0, 0.0, 0.24]).cut(0.0, 0.05, 1.46, 1.14),
            plate(1.5, 1.2, 0.04, 0.02, DARK, [0.0, 0.05, 0.12]),
            plate(3.0, 1.5, 0.05, 0.36, DARK, [0.0, 0.0, 0.06]),
            block(0.3, 0.09, 0.08, ROSE, [-1.15, -0.55, 0.28]).turned(0.0, 0.0, 25.0),
            block(0.3, 0.09, 0.08, ROSE, [1.0, -0.6, 0.28]).turned(0.0, 0.0, 25.0),
        ]),
        part("display", "Screen", [0.0, 0.05, 0.2], F, screen).by(&["window"]).can(&[Worn]),
        part("window", "Screen glass", [0.0, 0.05, 0.31], F, vec![
            plate(1.62, 1.3, 0.05, 0.08, SKY, O).glass(0.25),
            frame(1.68, 1.36, 0.06, 0.1, 0.07, DARK, O),
        ]).can(&[Dirty, Cracked]),
        part("cross", "Direction pad", [-1.15, 0.12, 0.32], F, vec![
            block(0.54, 0.18, 0.18, INK, O), block(0.18, 0.54, 0.18, INK, O),
        ]).can(&[Dirty, Worn]),
        part("button1", "Button", [1.0, 0.02, 0.32], F, button(CORAL)).fit("button").can(&[Worn, Dirty]),
        part("button2", "Button", [1.32, 0.3, 0.32], F, button(CORAL)).fit("button").can(&[Worn]),
        part("card", "Game cartridge", [-0.4, 0.92, -0.08], UP, vec![
            plate(0.9, 0.7, 0.14, 0.06, STEEL, O), plate(0.7, 0.36, 0.03, 0.04, MUSTARD, [0.0, 0.1, -0.08]), block(0.6, 0.08, 0.06, BRASS, [0.0, -0.34, 0.0]),
        ]).can(&[Dirty]),
        part("pack", "Battery", [0.75, -0.1, -0.1], BK, vec![
            plate(1.0, 1.0, 0.18, 0.08, TEAL, O), plate(0.7, 0.3, 0.02, 0.03, CREAM, [0.0, 0.1, -0.1]),
        ]).by(&["cover", "wire"]).can(&[Worn]),
        part("board", "Circuit board", [-0.55, -0.15, -0.06], BK, vec![
            plate(1.4, 1.0, 0.07, 0.05, GREEN, O), block(0.4, 0.4, 0.08, INK, [0.1, 0.1, -0.06]),
            block(0.2, 0.12, 0.08, BRASS, [-0.4, 0.2, -0.06]), block(0.12, 0.3, 0.08, STEEL, [-0.4, -0.2, -0.06]), rod(0.07, 0.14, SKY, [0.45, -0.25, -0.08], Z),
        ]).by(&["cover", "wire", "board1", "board2"]).can(&[Dirty]),
        plug("wire", "Battery plug", [-0.05, -0.45, -0.18], BK, ([0.45, -0.45, -0.1], [0.15, 0.55, -0.16], RED)).by(&["cover"]),
        part("cover", "Back cover", [0.0, 0.0, -0.3], BK, vec![plate(3.0, 1.5, 0.08, 0.38, PLUM, O), plate(1.2, 0.3, 0.04, 0.05, ROSE, [0.0, -0.4, -0.05])])
            .by(&["back1", "back2", "back3", "back4", "card"]).can(&[Dirty]),
    ];
    parts.extend(screws("board", 0.07, &[[-1.12, -0.52, -0.1], [-1.12, 0.22, -0.1]], BK).into_iter().map(|s| s.by(&["cover"])));
    parts.extend(screws("back", 0.09, &corners(1.2, 0.5, -0.35), BK));
    Level {
        id: "console", name: "Pocket console", view: (-42.0, 10.0), size: 1.75, parts,
        faults: vec![("window", Dirty), ("button1", Worn), ("pack", Worn), ("card", Dirty)],
        alive: vec![("button1", Bob([0.0, 0.0, -0.04])), ("button2", Bob([0.0, 0.0, 0.04])), ("cross", Swing([0.12, 0.12, 0.0]))],
        voice: Voice::Arcade,
    }
}
