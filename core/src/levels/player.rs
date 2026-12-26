use crate::kit::*;

pub fn level() -> Level {
    let reel = || vec![hoop(0.17, 0.08, 0.12, WHITE, O, Z), block(0.05, 0.12, 0.1, WHITE, [0.0, 0.07, 0.0]), block(0.05, 0.12, 0.1, WHITE, [0.0, -0.07, 0.0]), block(0.12, 0.05, 0.1, WHITE, [0.07, 0.0, 0.0])];
    let key = |c: u32| vec![block(0.26, 0.14, 0.34, c, O), block(0.12, 0.03, 0.08, DARK, [0.0, 0.07, 0.0])];
    let mut parts = vec![
        body(vec![
            frame(2.0, 2.7, 0.9, 0.25, 0.1, NAVY, O),
            plate(1.84, 2.54, 0.08, 0.18, STEEL, [0.0, 0.0, -0.02]),
            rod(0.06, 0.24, SILVER, [-0.3, 0.12, 0.14], Z), rod(0.06, 0.24, SILVER, [0.3, 0.12, 0.14], Z),
        ]),
        part("head", "Tape head", [-0.2, -0.66, 0.12], F, vec![
            block(0.5, 0.26, 0.18, SILVER, O), block(0.1, 0.18, 0.06, DARK, [0.0, 0.0, 0.09]), plate(0.86, 0.14, 0.05, 0.05, BRASS, [0.0, 0.0, -0.06]),
        ]).by(&["cassette", "head1", "head2"]).can(&[Worn, Joint]),
        part("roller", "Pinch roller", [0.52, -0.66, 0.14], F, vec![rod(0.17, 0.18, DARK, O, Z), rod(0.06, 0.24, SILVER, O, Z)]).by(&["cassette"]).can(&[Dry, Worn]),
        part("cassette", "Cassette", [0.0, 0.12, 0.16], F, vec![
            plate(1.5, 0.98, 0.18, 0.08, CREAM, O).drill(-0.3, 0.0, 0.19).drill(0.3, 0.0, 0.19),
            block(1.3, 0.16, 0.03, CORAL, [0.0, 0.34, 0.09]),
            block(1.3, 0.05, 0.03, MUSTARD, [0.0, 0.23, 0.09]),
            block(0.9, 0.1, 0.05, SAND, [0.0, -0.4, 0.08]),
        ]).by(&["reel1", "reel2"]).can(&[Slack, Cracked]),
        part("reel1", "Reel", [-0.3, 0.12, 0.2], F, reel()).fit("reel").by(&["door"]).can(&[Worn]),
        part("reel2", "Reel", [0.3, 0.12, 0.2], F, reel()).fit("reel").by(&["door"]).can(&[Worn]),
        part("door", "Door", [0.0, 0.0, 0.42], F, vec![
            plate(1.8, 2.44, 0.1, 0.16, SKY, O).cut(0.0, 0.14, 1.3, 0.8),
            plate(1.34, 0.84, 0.03, 0.05, WHITE, [0.0, 0.14, 0.0]).glass(0.25),
            block(1.1, 0.1, 0.04, CREAM, [0.0, -0.66, 0.06]), block(0.7, 0.06, 0.04, CORAL, [0.0, -0.84, 0.06]),
        ]).by(&["front1", "front2", "front3", "front4"]).can(&[Cracked, Dirty]),
        part("key1", "Button", [-0.6, 1.4, 0.0], UP, key(CORAL)).can(&[Worn]),
        part("key2", "Button", [-0.25, 1.4, 0.0], UP, key(CREAM)).fit("key").can(&[Worn, Dry]),
        part("key3", "Button", [0.1, 1.4, 0.0], UP, key(CREAM)).fit("key").can(&[Worn]),
        part("volume", "Volume wheel", [0.62, 1.38, 0.0], UP, vec![gear(0.22, 18, 0.12, DARK, O, Y), rod(0.1, 0.16, MUSTARD, O, Y)]).can(&[Dry, Worn]),
        part("motor", "Motor", [-0.5, 0.72, -0.14], BK, vec![rod(0.27, 0.18, DARK, O, Z), rod(0.11, 0.2, BRASS, [0.0, 0.0, -0.06], Z)]).by(&["belt"]).can(&[Worn, Dry]),
        part("flywheel", "Flywheel", [0.36, 0.72, -0.14], BK, vec![rod(0.42, 0.12, SILVER, O, Z), rod(0.3, 0.16, STEEL, O, Z), rod(0.08, 0.22, BRASS, O, Z)]).by(&["belt"]).can(&[Dry, Worn]),
        part("belt", "Drive belt", [0.0, 0.72, -0.27], BK, vec![
            tube(&[[-0.5, 0.2, 0.0], [0.35, 0.4, 0.0], [0.66, 0.28, 0.0], [0.77, 0.0, 0.0], [0.66, -0.28, 0.0], [0.35, -0.4, 0.0], [-0.5, -0.2, 0.0], [-0.7, 0.0, 0.0], [-0.5, 0.2, 0.0]], 0.045, CORAL),
        ]).by(&["cover"]).can(&[Worn]),
        part("board", "Circuit board", [0.0, 0.02, -0.12], BK, board(1.6, 0.42, -1.0)).by(&["wire", "board1", "board2"]).can(&[Joint, Worn]),
        plug("wire", "Power plug", [0.12, 0.02, -0.25], BK, ([-0.85, -0.42, -0.1], [-0.2, 0.3, -0.36], CORAL)).by(&["cover"]),
        part("battery1", "Battery", [0.0, -0.52, -0.22], BK, battery(1.4, 0.16)).fit("battery").by(&["lid"]).can(&[Worn]),
        part("battery2", "Battery", [0.0, -0.94, -0.22], BK, battery(1.4, 0.16)).fit("battery").by(&["lid"]).can(&[Worn]),
        part("lid", "Battery clamp", [0.0, -0.73, -0.41], BK, vec![plate(0.34, 0.92, 0.04, 0.08, MUSTARD, O)]).by(&["lid1", "lid2"]).can(&[Worn, Slipped]),
        part("cover", "Back cover", [0.0, 0.0, -0.52], BK, vec![
            plate(1.94, 2.6, 0.08, 0.2, NAVY, O), block(1.0, 0.05, 0.05, SKY, [0.0, -0.3, -0.04]), block(1.0, 0.05, 0.05, SKY, [0.0, -0.45, -0.04]),
        ]).by(&["back1", "back2", "back3", "back4"]).can(&[Cracked, Hole]),
    ];
    parts.extend(screws("front", 0.085, &corners(0.76, 1.08, 0.48), F));
    parts.extend(inner("head", 0.07, &[[-0.55, -0.66, 0.1], [0.15, -0.66, 0.1]], F, &["cassette"]));
    parts.extend(inner("board", 0.07, &[[-0.7, 0.02, -0.15], [0.7, 0.02, -0.15]], BK, &["cover"]));
    parts.extend(inner("lid", 0.075, &[[0.0, -0.35, -0.43], [0.0, -1.11, -0.43]], BK, &["cover"]));
    parts.extend(screws("back", 0.1, &corners(0.76, 1.08, -0.57), BK));
    Level {
        id: "player", name: "Cassette player", place: (Surface::Stones, 4), view: (-38.0, 16.0), size: 1.75, parts,
        faults: vec![("cassette", Slack), ("roller", Dry), ("belt", Worn), ("motor", Worn), ("board", Joint), ("wire", Loose), ("battery2", Worn), ("key1", Worn), ("door", Cracked), ("head", Joint)],
        alive: vec![
            ("reel1", Spin([0.0, 0.0, -2.2])), ("reel2", Spin([0.0, 0.0, -2.2])), ("key1", Bob([0.0, -0.05, 0.0])), ("volume", Swing([0.0, 0.5, 0.0])),
            ("flywheel", Spin([0.0, 0.0, 3.0])), (WHOLE, Swing([0.0, 0.0, 0.04])),
        ],
        voice: Voice::Song,
    }
}
