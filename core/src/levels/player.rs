use crate::kit::*;

pub fn level() -> Level {
    let reel = || vec![hoop(0.17, 0.08, 0.12, WHITE, O, Z), block(0.05, 0.12, 0.1, WHITE, [0.0, 0.07, 0.0]), block(0.05, 0.12, 0.1, WHITE, [0.0, -0.07, 0.0]), block(0.12, 0.05, 0.1, WHITE, [0.07, 0.0, 0.0])];
    let mut parts = vec![
        body(vec![
            frame(2.0, 2.7, 0.9, 0.25, 0.1, NAVY, O),
            plate(1.84, 2.54, 0.08, 0.18, STEEL, [0.0, 0.0, -0.02]),
            block(0.26, 0.14, 0.3, CORAL, [-0.6, 1.4, 0.0]),
            block(0.26, 0.12, 0.3, CREAM, [-0.25, 1.39, 0.0]),
            block(0.26, 0.12, 0.3, CREAM, [0.1, 1.39, 0.0]),
            rod(0.14, 0.1, DARK, [0.65, 1.37, 0.0], Y),
            rod(0.06, 0.24, SILVER, [-0.3, 0.12, 0.14], Z), rod(0.06, 0.24, SILVER, [0.3, 0.12, 0.14], Z),
            rod(0.24, 0.16, DARK, [-0.45, 0.6, -0.12], Z), rod(0.2, 0.18, BRASS, [-0.45, 0.6, -0.16], Z),
            rod(0.4, 0.14, SILVER, [0.35, 0.6, -0.12], Z),
            block(0.4, 0.3, 0.16, GREEN, [0.55, -0.08, -0.12]),
        ]),
        part("head", "Tape head", [0.0, -0.62, 0.14], F, vec![
            block(0.5, 0.26, 0.2, SILVER, O), block(0.1, 0.18, 0.06, DARK, [0.0, 0.0, 0.1]),
        ]).by(&["cassette"]).can(&[Dirty]),
        part("cassette", "Cassette", [0.0, 0.12, 0.16], F, vec![
            plate(1.5, 0.98, 0.18, 0.08, CREAM, O).drill(-0.3, 0.0, 0.19).drill(0.3, 0.0, 0.19),
            block(1.3, 0.16, 0.03, CORAL, [0.0, 0.34, 0.09]),
            block(1.3, 0.05, 0.03, MUSTARD, [0.0, 0.23, 0.09]),
            block(0.9, 0.1, 0.05, SAND, [0.0, -0.4, 0.08]),
        ]).by(&["reel1", "reel2"]).can(&[Cracked, Dirty]),
        part("reel1", "Reel", [-0.3, 0.12, 0.2], F, reel()).fit("reel").by(&["door"]).can(&[Worn]),
        part("reel2", "Reel", [0.3, 0.12, 0.2], F, reel()).fit("reel").by(&["door"]).can(&[Worn]),
        part("door", "Door", [0.0, 0.0, 0.42], F, vec![
            plate(1.8, 2.3, 0.1, 0.16, SKY, O).cut(0.0, 0.14, 1.3, 0.8),
            plate(1.34, 0.84, 0.03, 0.05, WHITE, [0.0, 0.14, 0.0]).glass(0.25),
            block(1.2, 0.1, 0.04, CREAM, [0.0, -0.75, 0.06]), block(0.8, 0.06, 0.04, CORAL, [0.0, -0.92, 0.06]),
        ]).can(&[Dirty, Cracked]),
        part("belt", "Drive belt", [0.0, 0.6, -0.24], BK, vec![
            tube(&[[-0.45, 0.22, 0.0], [0.35, 0.42, 0.0], [0.66, 0.3, 0.0], [0.78, 0.0, 0.0], [0.66, -0.3, 0.0], [0.35, -0.42, 0.0], [-0.45, -0.22, 0.0], [-0.66, 0.0, 0.0], [-0.45, 0.22, 0.0]], 0.045, CORAL),
        ]).by(&["cover"]).can(&[Worn]),
        part("battery1", "Battery", [0.0, -0.58, -0.24], BK, battery(1.4, 0.16)).fit("battery").by(&["cover"]).can(&[Worn]),
        part("battery2", "Battery", [0.0, -0.98, -0.24], BK, battery(1.4, 0.16)).fit("battery").by(&["cover"]).can(&[Worn]),
        plug("wire", "Power plug", [0.55, -0.08, -0.24], BK, ([-0.8, -0.3, -0.1], [-0.25, 0.0, -0.24], CORAL)).by(&["cover"]),
        part("cover", "Back cover", [0.0, 0.0, -0.43], BK, vec![
            plate(1.82, 2.5, 0.08, 0.18, NAVY, O), block(1.0, 0.05, 0.05, SKY, [0.0, -0.3, -0.04]), block(1.0, 0.05, 0.05, SKY, [0.0, -0.45, -0.04]),
        ]).by(&["back1", "back2"]),
    ];
    parts.extend(screws("back", 0.1, &[[-0.65, 1.0, -0.48], [0.65, 1.0, -0.48]], BK));
    Level {
        id: "player", name: "Cassette player", view: (-38.0, 16.0), size: 1.75, parts,
        faults: vec![("belt", Worn), ("head", Dirty), ("wire", Loose)],
        alive: vec![("reel1", Spin([0.0, 0.0, -2.2])), ("reel2", Spin([0.0, 0.0, -2.2])), ("belt", Bob([0.0, 0.0, 0.01]))],
        voice: Voice::Song,
    }
}
