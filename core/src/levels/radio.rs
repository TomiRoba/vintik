use crate::kit::*;

pub fn level() -> Level {
    let knob = || vec![rod(0.26, 0.2, CREAM, O, Z), rod(0.2, 0.06, BRASS, [0.0, 0.0, 0.1], Z), block(0.05, 0.16, 0.04, DARK, [0.0, 0.1, 0.14])];
    let valve = || vec![
        rod(0.16, 0.16, DARK, [0.0, -0.36, 0.0], Y), rod(0.15, 0.5, WHITE, [0.0, 0.0, 0.0], Y).glass(0.35), blob(0.15, [1.0, 0.7, 1.0], WHITE, [0.0, 0.25, 0.0]).glass(0.35),
        rod(0.07, 0.4, 0xFFB45A, [0.0, -0.05, 0.0], Y).lit(),
    ];
    let mut grille = vec![plate(1.46, 1.44, 0.08, 0.16, SAND, O)];
    for i in 0..6 {
        grille.push(block(1.1, 0.07, 0.05, WALNUT, [0.0, -0.45 + i as f32 * 0.18, 0.05]));
    }
    let mut parts = vec![
        body(vec![
            frame(3.4, 1.9, 1.1, 0.3, 0.12, WOOD, O),
            plate(3.3, 1.8, 0.08, 0.25, WOOD, [0.0, 0.0, 0.46]).drill(-0.75, 0.0, 0.62),
            plate(3.2, 1.7, 0.06, 0.2, WALNUT, [0.0, 0.0, 0.0]),
            block(3.0, 0.12, 0.5, WALNUT, [0.0, -0.45, -0.2]),
            rod(0.06, 0.12, STEEL, [0.5, -0.42, 0.52], Z), rod(0.06, 0.12, STEEL, [1.2, -0.42, 0.52], Z),
        ]),
        part("scale", "Tuning scale", [0.85, 0.36, 0.53], F, vec![
            plate(1.2, 0.6, 0.06, 0.08, 0xFFDFA0, O).lit(), block(0.7, 0.03, 0.02, DARK, [0.0, 0.1, 0.04]), block(0.5, 0.03, 0.02, DARK, [-0.05, -0.1, 0.04]),
        ]).by(&["needle"]).can(&[Worn]),
        part("needle", "Needle", [0.7, 0.36, 0.6], F, vec![block(0.05, 0.5, 0.04, RED, O)]).by(&["frame"]).can(&[Worn]),
        part("frame", "Scale frame", [0.85, 0.36, 0.66], F, vec![
            frame(1.42, 0.82, 0.08, 0.1, 0.12, BRASS, O), plate(1.2, 0.6, 0.02, 0.04, SKY, O).glass(0.2),
        ]).by(&["scale1", "scale2"]).can(&[Cracked]),
        part("speaker", "Speaker", [-0.75, 0.0, 0.42], F, vec![
            hoop(0.6, 0.46, 0.1, STEEL, O, Z), cone(0.16, 0.5, 0.2, DARK, [0.0, 0.0, -0.08], Z), blob(0.17, [1.0, 1.0, 0.5], INK, [0.0, 0.0, 0.03]),
        ]).by(&["cloth"]).can(&[Cracked, Joint]),
        part("cloth", "Speaker cloth", [-0.75, 0.0, 0.53], F, vec![plate(1.36, 1.36, 0.05, 0.12, CORAL, O)]).by(&["grille"]).can(&[Worn, Hole]),
        part("grille", "Grille", [-0.75, 0.0, 0.62], F, grille).by(&["front1", "front2", "front3", "front4"]).can(&[Cracked, Dirty]),
        part("knob1", "Knob", [0.5, -0.42, 0.65], F, knob()).fit("knob").can(&[Worn, Dry, Detuned]),
        part("knob2", "Knob", [1.2, -0.42, 0.65], F, knob()).fit("knob").can(&[Worn, Dry]),
        part("handle", "Handle", [0.0, 0.98, 0.0], UP, vec![
            tube(&[[-0.9, 0.0, 0.0], [-0.8, 0.26, 0.0], [0.8, 0.26, 0.0], [0.9, 0.0, 0.0]], 0.07, WALNUT),
            block(0.4, 0.06, 0.3, BRASS, [-1.02, 0.0, 0.0]), block(0.4, 0.06, 0.3, BRASS, [1.02, 0.0, 0.0]),
        ]).by(&["handle1", "handle2"]).can(&[Cracked, Worn]),
        part("valve1", "Radio valve", [-1.1, 0.1, -0.26], BK, valve()).fit("valve").by(&["clip"]).can(&[Worn]),
        part("valve2", "Radio valve", [-0.65, 0.1, -0.26], BK, valve()).fit("valve").by(&["clip"]).can(&[Worn]),
        part("valve3", "Radio valve", [-0.2, 0.1, -0.26], BK, valve()).fit("valve").by(&["clip"]).can(&[Worn]),
        part("clip", "Valve clamp", [-0.65, 0.04, -0.45], BK, vec![plate(1.5, 0.12, 0.04, 0.05, BRASS, O)]).by(&["clip1", "clip2"]),
        part("tuner", "Tuning coil", [0.42, 0.34, -0.24], BK, vec![
            rod(0.2, 0.5, 0xC4683F, O, X), rod(0.25, 0.06, DARK, [-0.28, 0.0, 0.0], X), rod(0.25, 0.06, DARK, [0.28, 0.0, 0.0], X),
        ]).by(&["cover"]).can(&[Worn, Joint, Unwound]),
        part("board", "Circuit board", [0.85, -0.06, -0.12], BK, board(1.1, 0.5, -1.0)).by(&["cover", "wire", "tuner", "board1", "board2"]).can(&[Joint, Worn]),
        plug("wire", "Aerial plug", [1.12, 0.08, -0.26], BK, ([1.2, 0.7, -0.1], [0.85, 0.5, -0.42], MUSTARD)).by(&["cover"]),
        part("cover", "Back cover", [0.0, 0.0, -0.6], BK, vec![
            plate(3.3, 1.8, 0.08, 0.26, WALNUT, O).cut(0.0, 0.4, 1.4, 0.08).cut(0.0, 0.2, 1.4, 0.08).cut(0.0, 0.0, 1.4, 0.08),
        ]).by(&["back1", "back2", "back3", "back4"]).can(&[Cracked]),
    ];
    parts.extend(screws("front", 0.075, &corners(0.61, 0.6, 0.66).map(|p| [p[0] - 0.75, p[1], p[2]]), F));
    parts.extend(screws("scale", 0.055, &[[0.2, 0.36, 0.7], [1.5, 0.36, 0.7]], F));
    parts.extend(screws("handle", 0.08, &[[-1.12, 1.01, 0.0], [1.12, 1.01, 0.0]], UP));
    parts.extend(inner("clip", 0.07, &[[-1.32, 0.04, -0.47], [0.02, 0.04, -0.47]], BK, &["cover"]));
    parts.extend(inner("board", 0.065, &[[0.38, -0.22, -0.15], [1.3, -0.22, -0.15]], BK, &["cover"]));
    parts.extend(screws("back", 0.1, &corners(1.45, 0.7, -0.65), BK));
    Level {
        id: "radio", name: "Valve radio", place: (Surface::Parquet, 2), view: (-34.0, -14.0), size: 1.95, parts,
        faults: vec![("speaker", Cracked), ("scale", Worn), ("valve2", Worn), ("board", Joint), ("wire", Loose), ("knob2", Dry), ("tuner", Unwound), ("cloth", Hole), ("knob1", Detuned), ("handle", Worn), ("cover", Cracked)],
        alive: vec![
            ("needle", Bob([0.24, 0.0, 0.0])), ("knob1", Swing([0.0, 0.0, 0.6])), ("knob2", Swing([0.0, 0.0, -0.3])), (WHOLE, Swing([0.0, 0.0, 0.02])),
        ],
        voice: Voice::Radio,
    }
}
