use crate::kit::*;

pub fn level() -> Level {
    let mut parts = vec![
        body(vec![
            frame(2.4, 1.8, 1.2, 0.3, 0.12, CORAL, O),
            plate(2.2, 1.6, 0.08, 0.2, CREAM, [0.0, 0.0, -0.06]),
            plate(2.3, 1.7, 0.1, 0.25, CORAL, [0.0, 0.0, 0.52]).drill(0.0, 0.0, 0.66),
            hoop(0.66, 0.5, 0.2, STEEL, [0.0, 0.0, 0.1], Z),
            rod(0.52, 0.06, SILVER, [0.0, 0.0, 0.02], Z),
            tube(&[[-0.8, 0.85, 0.0], [-0.65, 1.25, 0.0], [-0.4, 1.38, 0.0], [0.4, 1.38, 0.0], [0.65, 1.25, 0.0], [0.8, 0.85, 0.0]], 0.09, DARK),
            block(0.34, 0.12, 0.26, MUSTARD, [0.5, 0.93, 0.2]),
            block(0.4, 0.14, 0.9, DARK, [-0.8, -0.93, 0.0]),
            block(0.4, 0.14, 0.9, DARK, [0.8, -0.93, 0.0]),
        ]),
        part("bulb", "Bulb", [0.0, 0.0, 0.2], F, vec![
            rod(0.13, 0.2, BRASS, [0.0, 0.0, -0.06], Z),
            ball(0.21, WHITE, [0.0, 0.0, 0.16]).lit(),
        ]).by(&["lens"]).can(&[Worn]),
        part("lens", "Lens", [0.0, 0.0, 0.62], F, vec![
            hoop(0.86, 0.6, 0.14, TEAL, O, Z),
            rod(0.62, 0.05, SKY, O, Z).glass(0.35),
        ]).by(&["front1", "front2"]).can(&[Dirty, Cracked]),
        part("battery", "Battery", [0.0, 0.0, -0.32], BK, battery(1.5, 0.23)).by(&["cover"]).can(&[Worn]),
        part("cover", "Back cover", [0.0, 0.0, -0.58], BK, vec![
            plate(2.0, 1.4, 0.1, 0.2, TEAL, O),
            block(1.2, 0.08, 0.05, DARK, [0.0, 0.3, -0.05]),
            block(1.2, 0.08, 0.05, DARK, [0.0, 0.1, -0.05]),
        ]).by(&["back1"]).can(&[Dirty]),
        body(vec![cone(0.55, 1.5, 2.4, 0xFFF0B0, [0.0, 0.0, 1.9], Z).glass(0.3)]).named("Light"),
    ];
    parts[5].id = "beam".into();
    parts.extend(screws("front", 0.11, &[[-0.73, 0.0, 0.7], [0.73, 0.0, 0.7]], F));
    parts.extend(screws("back", 0.12, &[[0.0, -0.45, -0.64]], BK));
    Level {
        id: "lantern", name: "Hand lantern", view: (-35.0, -18.0), size: 1.7, parts,
        faults: vec![("lens", Dirty), ("bulb", Worn), ("battery", Worn)],
        alive: vec![("beam", Show)],
        voice: Voice::Click,
    }
}
