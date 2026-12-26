use crate::kit::*;

pub fn level() -> Level {
    let mut parts = vec![
        body(vec![
            frame(2.4, 1.8, 1.2, 0.3, 0.12, CORAL, O),
            plate(2.2, 1.6, 0.08, 0.2, CREAM, [0.0, 0.0, -0.06]),
            plate(2.3, 1.7, 0.1, 0.25, CORAL, [0.0, 0.0, 0.52]).drill(0.0, 0.0, 0.74),
            plate(0.34, 0.1, 0.4, 0.04, DARK, [-0.8, 0.93, 0.0]), plate(0.34, 0.1, 0.4, 0.04, DARK, [0.8, 0.93, 0.0]),
            block(0.4, 0.14, 0.9, DARK, [-0.8, -0.93, 0.0]),
            block(0.4, 0.14, 0.9, DARK, [0.8, -0.93, 0.0]),
        ]),
        part("socket", "Bulb socket", [0.0, 0.0, 0.03], F, vec![
            plate(1.0, 0.34, 0.07, 0.1, SAND, O), hoop(0.24, 0.14, 0.14, BRASS, [0.0, 0.0, 0.06], Z),
        ]).by(&["bulb", "sock1", "sock2"]).can(&[Worn, Joint]),
        part("bulb", "Bulb", [0.0, 0.0, 0.2], F, vec![
            rod(0.13, 0.2, BRASS, [0.0, 0.0, -0.06], Z),
            ball(0.2, WHITE, [0.0, 0.0, 0.16]).lit(),
        ]).by(&["reflector"]).can(&[Worn]),
        part("reflector", "Reflector", [0.0, 0.0, 0.3], F, vec![
            hoop(0.68, 0.52, 0.06, SILVER, [0.0, 0.0, 0.04], Z), hoop(0.55, 0.38, 0.06, SILVER, [0.0, 0.0, -0.03], Z), hoop(0.41, 0.24, 0.06, SILVER, [0.0, 0.0, -0.1], Z),
        ]).by(&["gasket"]).can(&[Cracked]),
        part("gasket", "Rubber ring", [0.0, 0.0, 0.41], F, vec![hoop(0.7, 0.58, 0.07, DARK, O, Z)]).by(&["lens"]).can(&[Worn]),
        part("lens", "Lens", [0.0, 0.0, 0.5], F, vec![
            hoop(0.71, 0.6, 0.09, BRASS, O, Z), rod(0.62, 0.05, SKY, O, Z).glass(0.35),
        ]).by(&["bezel"]).can(&[Cracked, Dirty]),
        part("bezel", "Front ring", [0.0, 0.0, 0.62], F, vec![hoop(0.88, 0.63, 0.1, TEAL, O, Z)])
            .by(&["front1", "front2", "front3", "front4"]),
        part("board", "Circuit board", [0.0, 0.5, -0.2], BK, board(1.7, 0.4, -1.0)).by(&["cover", "wire", "fuse", "board1", "board2"]).can(&[Joint, Worn]),
        part("fuse", "Fuse", [-0.3, 0.68, -0.32], BK, fuse(0.5, 0.06)).by(&["cover"]).can(&[Worn]),
        plug("wire", "Battery plug", [0.12, 0.5, -0.32], BK, ([-0.95, 0.1, -0.2], [-0.2, 0.12, -0.52], RED)).by(&["cover"]),
        part("battery1", "Battery", [0.0, 0.02, -0.28], BK, battery(1.5, 0.19)).fit("battery").by(&["strap"]).can(&[Worn]),
        part("battery2", "Battery", [0.0, -0.42, -0.28], BK, battery(1.5, 0.19)).fit("battery").by(&["strap"]).can(&[Worn]),
        part("strap", "Battery clamp", [0.0, -0.2, -0.5], BK, vec![plate(0.3, 1.0, 0.04, 0.1, STEEL, O)]).by(&["strap1", "strap2"]).can(&[Worn]),
        part("cover", "Back cover", [0.0, 0.0, -0.64], BK, vec![
            plate(2.1, 1.5, 0.1, 0.2, TEAL, O),
            block(1.2, 0.08, 0.05, DARK, [0.0, 0.3, -0.05]),
            block(1.2, 0.08, 0.05, DARK, [0.0, 0.1, -0.05]),
        ]).by(&["back1", "back2", "back3", "back4"]).can(&[Cracked, Hole]),
        part("handle", "Handle", [0.0, 1.0, 0.0], UP, vec![
            tube(&[[-0.74, 0.0, 0.0], [-0.62, 0.3, 0.0], [-0.4, 0.42, 0.0], [0.4, 0.42, 0.0], [0.62, 0.3, 0.0], [0.74, 0.0, 0.0]], 0.09, DARK),
            block(0.34, 0.06, 0.34, STEEL, [-0.86, 0.02, 0.0]), block(0.34, 0.06, 0.34, STEEL, [0.86, 0.02, 0.0]),
        ]).by(&["handle1", "handle2"]).can(&[Cracked, Worn]),
        part("button", "Switch", [0.1, 0.95, 0.2], UP, vec![block(0.4, 0.14, 0.26, MUSTARD, O)]).can(&[Worn, Dry]),
        body(vec![cone(0.55, 1.5, 2.4, 0xFFF0B0, [0.0, 0.0, 1.9], Z).glass(0.3)]).named("Light"),
    ];
    parts.last_mut().unwrap().id = "beam".into();
    parts.extend(screws("front", 0.1, &corners(0.535, 0.535, 0.68), F));
    parts.extend(inner("sock", 0.08, &[[-0.4, 0.0, 0.08], [0.4, 0.0, 0.08]], F, &["reflector"]));
    parts.extend(screws("back", 0.1, &corners(0.88, 0.58, -0.7), BK));
    parts.extend(inner("strap", 0.08, &[[0.0, 0.21, -0.53], [0.0, -0.61, -0.53]], BK, &["cover"]));
    parts.extend(inner("board", 0.07, &[[-0.74, 0.5, -0.24], [0.74, 0.5, -0.24]], BK, &["cover"]));
    parts.extend(screws("handle", 0.09, &[[-0.94, 1.06, 0.0], [0.94, 1.06, 0.0]], UP));
    Level {
        id: "lantern", name: "Hand lantern", place: (Surface::Planks, 0), view: (-35.0, -18.0), size: 1.7, parts,
        faults: vec![("bulb", Worn), ("lens", Cracked), ("socket", Worn), ("fuse", Worn), ("board", Worn), ("battery1", Worn), ("handle", Worn), ("cover", Cracked)],
        alive: vec![("beam", Show), ("button", Bob([0.02, 0.0, 0.0]))],
        voice: Voice::Click,
    }
}
