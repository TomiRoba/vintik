use crate::kit::*;

pub fn level() -> Level {
    let mut screen = vec![
        plate(1.46, 2.92, 0.05, 0.14, 0x6FB7C4, O).lit(),
        plate(0.9, 0.3, 0.02, 0.06, CREAM, [0.0, 0.9, 0.035]),
    ];
    for (i, c) in [CORAL, MUSTARD, GREEN, WHITE, ROSE, NAVY, MINT, PLUM].into_iter().enumerate() {
        screen.push(plate(0.24, 0.24, 0.03, 0.07, c, [-0.48 + (i % 4) as f32 * 0.32, -0.75 - (i / 4) as f32 * 0.36, 0.035]));
    }
    let mut parts = vec![
        body(vec![
            frame(1.7, 3.2, 0.36, 0.26, 0.07, SILVER, O),
            plate(1.6, 3.1, 0.05, 0.22, STEEL, [0.0, 0.0, -0.06]),
        ]),
        part("battery", "Battery", [-0.26, -0.3, 0.03], F, vec![
            plate(0.86, 1.4, 0.13, 0.08, DARK, O), plate(0.6, 0.36, 0.02, 0.04, CREAM, [0.0, 0.36, 0.07]), block(0.5, 0.06, 0.02, MUSTARD, [0.0, -0.1, 0.07]),
        ]).by(&["wire", "screen"]).can(&[Worn]),
        part("board", "Main board", [0.34, 1.0, 0.0], F, board(0.8, 0.9, 1.0)).by(&["shield", "wire", "board1", "board2"]).can(&[Joint, Worn]),
        part("lens", "Camera module", [-0.4, 1.1, 0.02], F, vec![
            plate(0.46, 0.6, 0.14, 0.08, DARK, O), rod(0.14, 0.1, INK, [0.0, 0.12, 0.06], Z), rod(0.08, 0.1, SKY, [0.0, 0.12, 0.08], Z),
        ]).by(&["clip"]).can(&[Worn, Joint]),
        part("clip", "Camera clip", [-0.4, 0.92, 0.12], F, vec![plate(0.6, 0.14, 0.04, 0.05, BRASS, O)]).by(&["clip1", "clip2"]),
        part("shield", "Metal shield", [0.32, 1.04, 0.11], F, vec![plate(0.62, 0.6, 0.04, 0.05, SILVER, O)]).by(&["shield1", "shield2"]).can(&[Worn]),
        part("speaker", "Loudspeaker", [0.36, -1.28, 0.02], F, vec![
            plate(0.7, 0.3, 0.14, 0.06, INK, O), block(0.4, 0.04, 0.03, STEEL, [0.0, 0.06, 0.07]), block(0.4, 0.04, 0.03, STEEL, [0.0, -0.06, 0.07]),
        ]).by(&["glue"]).can(&[Worn, Joint]),
        part("buzzer", "Vibration motor", [-0.42, -1.28, 0.02], F, vec![rod(0.11, 0.5, BRASS, O, X), rod(0.12, 0.12, STEEL, [0.26, 0.0, 0.0], X)]).by(&["glue"]).can(&[Worn, Dry, Unwound]),
        part("glue", "Lower frame", [0.0, -1.28, 0.12], F, vec![plate(1.5, 0.12, 0.04, 0.04, STEEL, O)]).by(&["glue1", "glue2"]).can(&[Cracked]),
        plug("wire", "Battery plug", [0.44, 0.34, 0.06], F, ([0.2, 0.1, 0.08], [0.48, -0.3, 0.1], RED)).by(&["screen"]),
        part("socket", "Charging port", [0.42, -0.72, 0.02], F, vec![plate(0.4, 0.5, 0.08, 0.05, GREEN, O), block(0.28, 0.2, 0.1, SILVER, [0.0, -0.1, 0.05]), block(0.1, 0.1, 0.08, BRASS, [0.0, 0.14, 0.05])])
            .by(&["screen", "port1"]).can(&[Joint, Worn]),
        part("screen", "Screen", [0.0, 0.0, 0.16], F, screen).by(&["glass"]).can(&[Worn]),
        part("glass", "Touch screen", [0.0, 0.0, 0.22], F, vec![
            plate(1.62, 3.12, 0.05, 0.2, SKY, O).glass(0.25), frame(1.64, 3.15, 0.06, 0.22, 0.09, INK, O),
        ]).by(&["foot1", "foot2", "head1", "head2"]).can(&[Cracked]),
        part("back", "Back cover", [0.0, 0.0, -0.17], BK, vec![
            plate(1.66, 3.16, 0.07, 0.25, MINT, O).cut(-0.4, 1.1, 0.7, 0.7), rod(0.2, 0.03, CORAL, [0.0, 0.0, -0.04], Z),
        ]).by(&["island"]).can(&[Cracked, Worn]),
        part("island", "Camera glass", [-0.4, 1.1, -0.2], BK, vec![
            plate(0.78, 0.78, 0.1, 0.16, SILVER, O), rod(0.14, 0.08, INK, [0.0, 0.17, -0.06], Z), rod(0.14, 0.08, INK, [0.0, -0.17, -0.06], Z),
        ]).by(&["island1", "island2"]).can(&[Cracked]),
        part("coil", "Charging coil", [0.0, -0.4, -0.105], BK, vec![hoop(0.6, 0.46, 0.05, 0xC4683F, O, Z), hoop(0.42, 0.28, 0.05, 0xC4683F, O, Z), plate(0.2, 0.3, 0.05, 0.04, DARK, [0.0, 0.7, 0.0])])
            .by(&["back"]).can(&[Worn, Joint]),
        part("tray", "SIM tray", [0.88, 0.6, 0.0], RT, vec![block(0.08, 0.5, 0.16, SILVER, O), plate(0.3, 0.36, 0.04, 0.03, MUSTARD, [-0.16, 0.0, 0.0])]).can(&[Worn]),
    ];
    parts.extend(inner("board", 0.055, &[[0.04, 0.62, 0.05], [0.66, 0.62, 0.05]], F, &["screen"]));
    parts.extend(inner("shield", 0.055, &[[0.08, 1.26, 0.13], [0.56, 0.82, 0.13]], F, &["screen"]));
    parts.extend(inner("clip", 0.055, &[[-0.63, 0.92, 0.14], [-0.17, 0.92, 0.14]], F, &["screen"]));
    parts.extend(inner("glue", 0.055, &[[-0.66, -1.28, 0.14], [0.0, -1.28, 0.14]], F, &["screen"]));
    parts.push(screw("port1", 0.055, [0.42, -0.52, 0.08], F).by(&["screen"]));
    parts.extend(screws("foot", 0.065, &[[-0.3, -1.61, 0.0], [0.3, -1.61, 0.0]], DN));
    parts.extend(screws("head", 0.065, &[[-0.3, 1.61, 0.0], [0.3, 1.61, 0.0]], UP));
    parts.extend(screws("island", 0.055, &[[-0.7, 1.1, -0.25], [-0.1, 1.1, -0.25]], BK));
    Level {
        id: "phone", name: "Smartphone", place: (Surface::Terrazzo, 3), view: (-44.0, -16.0), size: 1.85, parts,
        faults: vec![("glass", Cracked), ("screen", Worn), ("battery", Worn), ("speaker", Worn), ("board", Joint), ("coil", Worn), ("lens", Worn), ("wire", Loose), ("back", Cracked), ("socket", Joint)],
        alive: vec![("buzzer", Spin([12.0, 0.0, 0.0])), (WHOLE, Swing([0.0, 0.0, 0.03]))],
        voice: Voice::Chime,
    }
}
