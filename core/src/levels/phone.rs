use crate::kit::*;

pub fn level() -> Level {
    let mut screen = vec![
        plate(1.6, 3.1, 0.06, 0.2, INK, O),
        plate(1.46, 2.92, 0.04, 0.14, 0x6FB7C4, [0.0, 0.0, 0.03]).lit(),
        plate(0.9, 0.3, 0.02, 0.06, CREAM, [0.0, 0.9, 0.06]),
        rod(0.05, 0.03, INK, [0.0, 1.36, 0.05], Z),
    ];
    for (i, c) in [CORAL, MUSTARD, GREEN, WHITE, ROSE, NAVY, MINT, PLUM].into_iter().enumerate() {
        screen.push(plate(0.24, 0.24, 0.03, 0.07, c, [-0.48 + (i % 4) as f32 * 0.32, -0.75 - (i / 4) as f32 * 0.36, 0.06]));
    }
    let mut parts = vec![
        body(vec![
            frame(1.7, 3.2, 0.36, 0.26, 0.07, SILVER, O),
            plate(1.64, 3.14, 0.07, 0.24, MINT, [0.0, 0.0, -0.15]),
            plate(0.62, 0.62, 0.1, 0.16, SILVER, [-0.4, 1.1, -0.2]),
            rod(0.14, 0.08, INK, [-0.4, 1.24, -0.26], Z), rod(0.14, 0.08, INK, [-0.4, 0.94, -0.26], Z),
            block(0.05, 0.4, 0.12, SILVER, [0.87, 0.6, 0.0]),
        ]),
        part("battery", "Battery", [-0.22, -0.35, 0.0], F, vec![
            plate(0.96, 1.7, 0.14, 0.08, DARK, O), plate(0.7, 0.4, 0.02, 0.04, CREAM, [0.0, 0.4, 0.08]), block(0.5, 0.06, 0.02, MUSTARD, [0.0, -0.1, 0.08]),
        ]).by(&["wire"]).can(&[Worn]),
        part("board", "Main board", [0.3, 0.98, -0.02], F, vec![
            plate(0.86, 0.96, 0.07, 0.06, GREEN, O), block(0.34, 0.34, 0.07, INK, [-0.12, 0.12, 0.05]), block(0.16, 0.16, 0.07, STEEL, [0.24, 0.2, 0.05]), block(0.3, 0.12, 0.06, BRASS, [0.1, -0.32, 0.05]),
        ]).by(&["shield", "wire"]).can(&[Dirty]),
        part("lens", "Camera module", [-0.4, 1.1, 0.0], F, vec![
            plate(0.46, 0.6, 0.16, 0.08, STEEL, O), rod(0.14, 0.1, INK, [0.0, 0.12, 0.08], Z), rod(0.08, 0.1, SKY, [0.0, 0.12, 0.1], Z),
        ]).by(&["screen"]).can(&[Dirty, Worn]),
        part("shield", "Metal shield", [0.3, 1.1, 0.08], F, vec![plate(0.8, 0.62, 0.04, 0.05, STEEL, O)]).by(&["shield1", "shield2"]),
        part("speaker", "Loudspeaker", [0.4, -1.3, 0.0], F, vec![
            plate(0.6, 0.34, 0.14, 0.06, INK, O), block(0.4, 0.04, 0.03, STEEL, [0.0, 0.06, 0.07]), block(0.4, 0.04, 0.03, STEEL, [0.0, -0.06, 0.07]),
        ]).by(&["screen"]).can(&[Dirty, Worn]),
        part("buzzer", "Vibration motor", [-0.4, -1.32, 0.0], F, vec![rod(0.12, 0.5, BRASS, O, X), rod(0.13, 0.12, STEEL, [0.26, 0.0, 0.0], X)]).by(&["screen"]).can(&[Worn]),
        plug("wire", "Battery plug", [0.5, 0.3, 0.04], F, ([0.2, -0.1, 0.06], [0.5, -0.5, 0.04], RED)).by(&["screen"]),
        part("screen", "Touch screen", [0.0, 0.0, 0.17], F, screen).by(&["foot1", "foot2"]).can(&[Worn, Cracked, Dirty]),
    ];
    parts.extend(screws("shield", 0.06, &[[0.02, 1.32, 0.11], [0.58, 0.88, 0.11]], F).into_iter().map(|s| s.by(&["screen"])));
    parts.extend(screws("foot", 0.07, &[[-0.3, -1.61, 0.0], [0.3, -1.61, 0.0]], DN));
    Level {
        id: "phone", name: "Smartphone", view: (-44.0, -16.0), size: 1.85, parts,
        faults: vec![("screen", Worn), ("battery", Worn), ("speaker", Dirty)],
        alive: vec![("buzzer", Spin([12.0, 0.0, 0.0])), ("screen", Bob([0.004, 0.004, 0.0]))],
        voice: Voice::Chime,
    }
}
