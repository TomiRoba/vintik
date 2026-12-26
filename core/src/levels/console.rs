use crate::kit::*;

pub fn level() -> Level {
    let button = |c: u32| vec![rod(0.17, 0.2, c, O, Z)];
    let mut screen = vec![plate(1.42, 1.1, 0.06, 0.04, 0x9CC36B, O).lit()];
    for (x, y, w, h) in [(-0.4, -0.3, 0.5, 0.1), (0.25, -0.1, 0.4, 0.1), (0.45, 0.2, 0.3, 0.1), (-0.35, -0.12, 0.12, 0.22), (0.3, 0.08, 0.1, 0.1)] {
        screen.push(plate(w, h, 0.03, 0.0, 0x3E5B34, [x, y, 0.04]));
    }
    let pad = |w: f32| vec![plate(w, 0.5, 0.05, 0.14, ROSE, O), rod(0.1, 0.05, CREAM, [-w * 0.2, -0.06, 0.03], Z), rod(0.1, 0.05, CREAM, [w * 0.2, 0.06, 0.03], Z)];
    let mut parts = vec![
        body(vec![
            frame(3.2, 1.7, 0.6, 0.45, 0.1, PLUM, O),
            plate(3.06, 1.56, 0.05, 0.36, DARK, [0.0, 0.0, 0.0]),
        ]),
        part("display", "Screen", [0.0, 0.05, 0.12], F, screen).by(&["window", "face"]).can(&[Worn]),
        part("face", "Front panel", [0.0, 0.0, 0.24], F, vec![
            plate(3.1, 1.6, 0.08, 0.4, PLUM, O).cut(0.0, 0.05, 1.46, 1.14),
            block(0.3, 0.09, 0.08, ROSE, [-1.12, -0.56, 0.04]).turned(0.0, 0.0, 25.0),
        ]).by(&["cross", "button1", "button2", "window", "face1", "face2", "face3", "face4"]).can(&[Cracked]),
        part("window", "Screen glass", [0.0, 0.05, 0.31], F, vec![
            plate(1.5, 1.18, 0.05, 0.08, SKY, O).glass(0.25),
            frame(1.6, 1.3, 0.06, 0.1, 0.07, DARK, O),
        ]).can(&[Cracked, Dirty]),
        part("cross", "Direction pad", [-1.15, 0.02, 0.32], F, vec![
            block(0.54, 0.18, 0.18, INK, O), block(0.18, 0.54, 0.18, INK, O),
        ]).can(&[Worn, Dry]),
        part("button1", "Button", [1.0, -0.06, 0.32], F, button(CORAL)).fit("button").can(&[Worn]),
        part("button2", "Button", [1.3, 0.2, 0.32], F, button(CORAL)).fit("button").can(&[Worn]),
        part("rubber1", "Rubber pad", [-1.14, 0.02, 0.08], F, pad(0.62)).by(&["face"]).fit("rubber").can(&[Worn, Cracked]),
        part("rubber2", "Rubber pad", [1.14, 0.06, 0.08], F, pad(0.62)).by(&["face"]).fit("rubber").can(&[Worn]),
        part("card", "Game cartridge", [-0.4, 0.92, -0.12], UP, vec![
            plate(0.9, 0.7, 0.14, 0.06, STEEL, O), plate(0.7, 0.36, 0.03, 0.04, MUSTARD, [0.0, 0.1, -0.08]), block(0.6, 0.08, 0.06, BRASS, [0.0, -0.34, 0.0]),
        ]).can(&[Dirty, Joint]),
        part("speaker", "Speaker", [1.12, -0.42, -0.1], BK, vec![rod(0.24, 0.1, INK, O, Z), rod(0.14, 0.13, STEEL, O, Z)]).by(&["cover"]).can(&[Worn, Joint]),
        part("pack", "Battery", [0.62, 0.12, -0.14], BK, vec![
            plate(0.9, 0.86, 0.18, 0.08, TEAL, O), plate(0.6, 0.3, 0.02, 0.03, CREAM, [0.0, 0.1, -0.1]),
        ]).by(&["cover", "wire", "clamp"]).can(&[Worn]),
        part("clamp", "Battery clamp", [0.62, 0.06, -0.26], BK, vec![plate(1.3, 0.2, 0.04, 0.05, STEEL, O)]).by(&["clamp1", "clamp2"]).can(&[Worn, Slipped]),
        part("board", "Circuit board", [-0.72, -0.1, -0.08], BK, board(1.36, 1.06, -1.0)).by(&["cover", "wire", "board1", "board2", "board3"]).can(&[Joint, Worn]),
        plug("wire", "Battery plug", [-0.2, -0.32, -0.22], BK, ([0.4, -0.42, -0.1], [0.2, -0.62, -0.26], RED)).by(&["cover"]),
        part("cover", "Back cover", [0.0, 0.0, -0.35], BK, vec![plate(3.1, 1.6, 0.08, 0.4, PLUM, O), plate(1.2, 0.3, 0.04, 0.05, ROSE, [0.0, -0.4, -0.05])])
            .by(&["back1", "back2", "back3", "back4", "card"]).can(&[Cracked, Hole]),
    ];
    parts.extend(screws("face", 0.07, &[[-1.0, 0.62, 0.28], [1.0, 0.62, 0.28], [1.0, -0.62, 0.28], [-0.92, -0.42, 0.28]], F));
    parts.extend(inner("board", 0.065, &[[-1.3, -0.52, -0.11], [-1.3, 0.32, -0.11], [-0.16, 0.32, -0.11]], BK, &["cover"]));
    parts.extend(inner("clamp", 0.065, &[[0.04, 0.06, -0.28], [1.2, 0.06, -0.28]], BK, &["cover"]));
    parts.extend(screws("back", 0.09, &corners(1.2, 0.5, -0.4), BK));
    Level {
        id: "console", name: "Pocket console", place: (Surface::Terrazzo, 1), view: (-42.0, 10.0), size: 1.75, parts,
        faults: vec![("window", Cracked), ("rubber2", Worn), ("display", Worn), ("board", Joint), ("pack", Worn), ("clamp", Slipped), ("speaker", Worn), ("wire", Loose), ("cover", Cracked), ("button1", Worn), ("cross", Dry)],
        alive: vec![
            ("button1", Bob([0.0, 0.0, -0.05])), ("button2", Bob([0.0, 0.0, 0.05])), ("cross", Swing([0.12, 0.12, 0.0])), (WHOLE, Swing([0.0, 0.0, 0.05])),
        ],
        voice: Voice::Arcade,
    }
}
