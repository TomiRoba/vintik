use crate::kit::*;

pub fn level() -> Level {
    let knob = || vec![rod(0.26, 0.2, CREAM, O, Z), rod(0.2, 0.06, BRASS, [0.0, 0.0, 0.1], Z), block(0.05, 0.16, 0.04, DARK, [0.0, 0.1, 0.14])];
    let valve = || vec![
        rod(0.16, 0.16, DARK, [0.0, -0.36, 0.0], Y), rod(0.15, 0.5, WHITE, [0.0, 0.0, 0.0], Y).glass(0.35), blob(0.15, [1.0, 0.7, 1.0], WHITE, [0.0, 0.25, 0.0]).glass(0.35),
        rod(0.07, 0.4, 0xFFB45A, [0.0, -0.05, 0.0], Y).lit(),
    ];
    let mut grille = vec![plate(1.5, 1.4, 0.08, 0.16, SAND, O)];
    for i in 0..6 {
        grille.push(block(1.2, 0.07, 0.05, WALNUT, [0.0, -0.45 + i as f32 * 0.18, 0.05]));
    }
    let mut parts = vec![
        body(vec![
            frame(3.4, 1.9, 1.1, 0.3, 0.12, WOOD, O),
            plate(3.3, 1.8, 0.08, 0.25, WOOD, [0.0, 0.0, 0.46]).drill(-0.75, 0.0, 0.6),
            plate(3.2, 1.7, 0.06, 0.2, WALNUT, [0.0, 0.0, 0.0]),
            plate(1.2, 0.6, 0.06, 0.08, 0xFFDFA0, [0.85, 0.36, 0.5]).lit(),
            frame(1.3, 0.7, 0.1, 0.1, 0.06, BRASS, [0.85, 0.36, 0.51]),
            block(0.7, 0.03, 0.02, DARK, [0.85, 0.42, 0.55]), block(0.5, 0.03, 0.02, DARK, [0.8, 0.28, 0.55]),
            tube(&[[-0.9, 0.95, 0.0], [-0.8, 1.22, 0.0], [0.8, 1.22, 0.0], [0.9, 0.95, 0.0]], 0.07, WALNUT),
            block(3.0, 0.12, 0.5, WALNUT, [0.0, -0.45, -0.2]),
            block(0.35, 0.3, 0.3, GREEN, [1.1, 0.1, -0.18]),
        ]),
        part("needle", "Needle", [0.7, 0.36, 0.58], F, vec![block(0.05, 0.52, 0.04, RED, O)]).can(&[Worn]),
        part("speaker", "Speaker", [-0.75, 0.0, 0.42], F, vec![
            hoop(0.6, 0.48, 0.1, STEEL, O, Z), cone(0.16, 0.5, 0.2, DARK, [0.0, 0.0, -0.08], Z), blob(0.17, [1.0, 1.0, 0.5], INK, [0.0, 0.0, 0.03]),
        ]).by(&["grille"]).can(&[Cracked, Dirty]),
        part("grille", "Grille", [-0.75, 0.0, 0.56], F, grille).by(&["front1", "front2"]).can(&[Dirty, Cracked]),
        part("knob1", "Knob", [0.5, -0.42, 0.62], F, knob()).fit("knob").can(&[Worn, Dirty]),
        part("knob2", "Knob", [1.2, -0.42, 0.62], F, knob()).fit("knob").can(&[Worn]),
        part("valve1", "Radio valve", [-1.0, 0.05, -0.28], BK, valve()).fit("valve").by(&["cover"]).can(&[Worn, Dirty]),
        part("valve2", "Radio valve", [-0.45, 0.05, -0.28], BK, valve()).fit("valve").by(&["cover"]).can(&[Worn]),
        part("valve3", "Radio valve", [0.1, 0.05, -0.28], BK, valve()).fit("valve").by(&["cover"]).can(&[Worn]),
        plug("wire", "Aerial plug", [1.1, 0.1, -0.38], BK, ([0.6, 0.6, -0.1], [0.55, -0.1, -0.36], MUSTARD)).by(&["cover"]),
        part("cover", "Back cover", [0.0, 0.0, -0.54], BK, vec![
            plate(3.1, 1.6, 0.08, 0.22, WALNUT, O).cut(0.0, 0.4, 1.4, 0.08).cut(0.0, 0.2, 1.4, 0.08).cut(0.0, 0.0, 1.4, 0.08),
        ]).by(&["back1", "back2", "back3", "back4"]).can(&[Dirty]),
    ];
    parts.extend(screws("front", 0.09, &[[-0.75, 0.6, 0.62], [-0.75, -0.6, 0.62]], F));
    parts.extend(screws("back", 0.1, &corners(1.35, 0.6, -0.59), BK));
    Level {
        id: "radio", name: "Valve radio", view: (-34.0, -14.0), size: 1.95, parts,
        faults: vec![("speaker", Cracked), ("valve2", Worn), ("wire", Loose)],
        alive: vec![("needle", Bob([0.28, 0.0, 0.0])), ("knob1", Swing([0.0, 0.0, 0.6])), ("speaker", Bob([0.0, 0.0, 0.02]))],
        voice: Voice::Radio,
    }
}
