use crate::kit::*;

/// One eye of the van.
pub fn level() -> Level {
    let mut parts = vec![
        body(vec![
            hoop(1.16, 1.02, 0.96, TEAL, [0.0, 0.0, 0.06], Z), rod(1.06, 0.08, TEAL, [0.0, 0.0, -0.04], Z),
            block(0.6, 0.5, 0.6, DARK, [0.0, -1.24, 0.0]), block(1.5, 0.16, 1.0, STEEL, [0.0, -1.5, 0.0]), rod(0.08, 0.05, SILVER, [-0.55, -1.42, 0.25], Y), rod(0.08, 0.05, SILVER, [0.55, -1.42, 0.25], Y),
        ]),
        part("socket", "Bulb socket", [0.0, 0.0, 0.05], F, vec![plate(1.0, 0.34, 0.07, 0.1, SAND, O), hoop(0.24, 0.14, 0.14, BRASS, [0.0, 0.0, 0.06], Z)]).by(&["bulb", "sock1", "sock2"]).can(&[Worn, Joint]),
        part("bulb", "Bulb", [0.0, 0.0, 0.2], F, vec![rod(0.13, 0.2, BRASS, [0.0, 0.0, -0.06], Z), ball(0.2, WHITE, [0.0, 0.0, 0.16]).lit()]).by(&["reflector"]).can(&[Worn]),
        part("reflector", "Reflector", [0.0, 0.0, 0.3], F, vec![
            hoop(0.96, 0.74, 0.06, SILVER, [0.0, 0.0, 0.06], Z), hoop(0.77, 0.52, 0.06, SILVER, [0.0, 0.0, -0.02], Z), hoop(0.55, 0.27, 0.06, SILVER, [0.0, 0.0, -0.1], Z),
        ]).by(&["gasket"]).can(&[Cracked, Dirty]),
        part("gasket", "Rubber ring", [0.0, 0.0, 0.43], F, vec![hoop(0.99, 0.84, 0.07, DARK, O, Z)]).by(&["lens"]).can(&[Worn]),
        part("lens", "Lens", [0.0, 0.0, 0.52], F, vec![
            hoop(1.0, 0.88, 0.09, BRASS, O, Z), rod(0.9, 0.05, SKY, O, Z).glass(0.3), block(0.03, 1.5, 0.03, WHITE, [-0.3, 0.0, 0.03]).glass(0.5), block(0.03, 1.5, 0.03, WHITE, [0.3, 0.0, 0.03]).glass(0.5), block(0.03, 1.7, 0.03, WHITE, [0.0, 0.0, 0.03]).glass(0.5),
        ]).by(&["bezel"]).can(&[Cracked, Dirty]),
        part("bezel", "Front ring", [0.0, 0.0, 0.64], F, vec![hoop(1.24, 0.88, 0.12, SILVER, O, Z)]).by(&["front1", "front2", "front3", "front4"]).can(&[Cracked]),
        part("visor", "Visor", [0.0, 1.2, 0.35], UP, vec![block(1.5, 0.08, 1.0, TEAL, [0.0, 0.02, 0.1]), block(1.5, 0.1, 0.08, CREAM, [0.0, 0.0, 0.62])]).by(&["visor1", "visor2"]).can(&[Cracked, Worn]),
        part("knob", "Knob", [1.24, 0.0, 0.0], RT, vec![rod(0.28, 0.2, CREAM, O, X), rod(0.2, 0.06, BRASS, [0.1, 0.0, 0.0], X), block(0.04, 0.16, 0.05, DARK, [0.14, 0.1, 0.0])]).can(&[Dry, Worn]),
        part("board", "Circuit board", [0.0, 0.42, -0.2], BK, board(1.3, 0.4, -1.0)).by(&["cover", "wire", "fuse", "board1", "board2"]).can(&[Joint, Worn]),
        part("fuse", "Fuse", [-0.22, 0.62, -0.32], BK, fuse(0.44, 0.06)).by(&["cover"]).can(&[Worn]),
        plug("wire", "Power plug", [0.12, 0.42, -0.32], BK, ([-0.8, 0.0, -0.12], [-0.12, 0.02, -0.52], MUSTARD)).by(&["cover"]),
        part("relay", "Relay", [-0.48, -0.32, -0.2], BK, vec![block(0.46, 0.4, 0.26, NAVY, O), rod(0.09, 0.06, BRASS, [0.0, 0.06, -0.15], Z), block(0.26, 0.05, 0.03, CREAM, [0.0, -0.12, -0.14])]).by(&["cover", "relay1"]).can(&[Worn, Joint]),
        part("motor", "Motor", [0.42, -0.3, -0.24], BK, motor(0.17, 0.5, CORAL)).by(&["clamp"]).can(&[Worn, Dry, Unwound]),
        part("clamp", "Motor clamp", [0.42, -0.3, -0.44], BK, vec![plate(0.16, 0.66, 0.04, 0.05, STEEL, O)]).by(&["clamp1", "clamp2"]).can(&[Worn]),
        part("cover", "Back cover", [0.0, 0.0, -0.62], BK, vec![rod(1.05, 0.1, CREAM, O, Z), block(0.9, 0.07, 0.05, DARK, [0.0, 0.4, -0.05]), block(1.1, 0.07, 0.05, DARK, [0.0, 0.2, -0.05])]).by(&["back1", "back2", "back3", "back4"]).can(&[Cracked, Hole]),
        body(vec![cone(0.8, 1.7, 2.4, 0xFFF0B0, [0.0, 0.0, 1.95], Z).glass(0.3)]).named("Light"),
    ];
    parts.last_mut().unwrap().id = "beam".into();
    parts.extend(screws("front", 0.1, &corners(0.75, 0.75, 0.71), F));
    parts.extend(inner("sock", 0.08, &[[-0.4, 0.0, 0.1], [0.4, 0.0, 0.1]], F, &["reflector"]));
    parts.extend(screws("visor", 0.09, &[[-0.55, 1.27, 0.2], [0.55, 1.27, 0.2]], UP));
    parts.extend(screws("back", 0.1, &corners(0.62, 0.62, -0.68), BK));
    parts.extend(inner("board", 0.065, &[[-0.55, 0.42, -0.24], [0.55, 0.42, -0.24]], BK, &["cover"]));
    parts.extend(inner("clamp", 0.065, &[[0.42, -0.05, -0.47], [0.42, -0.55, -0.47]], BK, &["cover"]));
    parts.push(screw("relay1", 0.065, [-0.48, -0.44, -0.35], BK).by(&["cover"]));
    Level {
        id: "headlamp", name: "Headlamp of the van", place: (Surface::Stones, 2), view: (-33.0, -20.0), size: 1.8, parts,
        faults: vec![("bulb", Worn), ("lens", Cracked), ("reflector", Cracked), ("socket", Joint), ("gasket", Worn), ("fuse", Worn), ("relay", Worn), ("motor", Unwound), ("visor", Cracked), ("knob", Dry)],
        alive: vec![("beam", Show), ("knob", Swing([0.5, 0.0, 0.0]))],
        voice: Voice::Click,
    }
}
