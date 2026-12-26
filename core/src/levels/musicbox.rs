use crate::kit::*;

pub fn level() -> Level {
    let mut drum = vec![rod(0.34, 1.3, BRASS, O, X), rod(0.36, 0.08, WALNUT, [0.66, 0.0, 0.0], X), rod(0.36, 0.08, WALNUT, [-0.66, 0.0, 0.0], X)];
    for i in 0..40 {
        let (x, a) = ((i * 7 % 13) as f32 * 0.09 - 0.54, i as f32 * 0.9);
        drum.push(block(0.04, 0.06, 0.04, WHITE, [x, a.cos() * 0.35, a.sin() * 0.35]).turned(a.to_degrees(), 0.0, 0.0));
    }
    let mut comb = vec![block(1.4, 0.1, 0.24, STEEL, [0.0, 0.0, 0.12])];
    for i in 0..13 {
        comb.push(block(0.07, 0.04, 0.34 - i as f32 * 0.008, SILVER, [-0.54 + i as f32 * 0.09, 0.02, -0.14]));
    }
    let mut parts = vec![
        body(vec![
            frame(2.8, 2.0, 1.0, 0.14, 0.12, WOOD, O).along(Y),
            block(2.6, 0.1, 1.8, WALNUT, [0.0, -0.44, 0.0]),
            block(0.1, 0.05, 1.7, MUSTARD, [-1.42, 0.0, 0.0]), block(0.1, 0.05, 1.7, MUSTARD, [1.42, 0.0, 0.0]),
            block(2.4, 0.05, 0.1, MUSTARD, [0.0, 0.0, 1.0]),
            block(0.12, 0.5, 0.3, STEEL, [-1.05, -0.2, -0.2]), block(0.12, 0.5, 0.3, STEEL, [0.4, -0.2, -0.2]),
            block(1.3, 0.3, 0.3, WALNUT, [-0.33, -0.28, 0.52]),
        ]),
        part("drum", "Music drum", [-0.33, 0.0, -0.2], UP, drum).by(&["comb"]).can(&[Dirty, Worn]),
        part("comb", "Steel comb", [-0.33, -0.05, 0.42], UP, comb).by(&["comb1", "comb2"]).can(&[Worn, Dirty]),
        part("cog", "Gear", [0.6, 0.0, -0.2], UP, vec![
            gear(0.34, 12, 0.12, CORAL, O, X), rod(0.1, 0.2, DARK, O, X),
        ]).by(&["lid"]).can(&[Worn]),
        part("bird", "Singing bird", [0.88, -0.1, 0.45], UP, vec![
            rod(0.3, 0.08, CREAM, [0.0, -0.2, 0.0], Y), rod(0.04, 0.2, BRASS, [0.0, -0.08, 0.0], Y),
            blob(0.2, [1.25, 0.95, 0.9], TEAL, [0.0, 0.12, 0.0]), ball(0.13, TEAL, [0.17, 0.28, 0.0]),
            cone(0.05, 0.0, 0.12, MUSTARD, [0.33, 0.28, 0.0], X), blob(0.12, [1.6, 0.4, 0.7], NAVY, [-0.28, 0.14, 0.0]),
            blob(0.12, [1.0, 0.8, 0.5], CORAL, [0.02, 0.1, 0.15]),
        ]).by(&["lid"]).can(&[Cracked, Dirty]),
        part("lid", "Glass lid", [0.0, 0.58, 0.0], UP, vec![
            frame(2.8, 2.0, 0.14, 0.14, 0.2, WOOD, O).along(Y),
            plate(2.44, 1.64, 0.04, 0.05, SKY, O).along(Y).glass(0.22),
        ]).by(&["lid1", "lid2"]).can(&[Dirty, Cracked]),
        part("crank", "Crank", [1.5, -0.05, -0.2], RT, vec![
            rod(0.06, 0.26, BRASS, O, X), block(0.08, 0.5, 0.1, BRASS, [0.12, 0.2, 0.0]), rod(0.09, 0.28, RED, [0.26, 0.42, 0.0], X),
        ]).can(&[Worn]),
    ];
    parts.extend(screws("comb", 0.07, &[[-0.85, 0.03, 0.56], [0.19, 0.03, 0.56]], UP).into_iter().map(|s| s.by(&["lid"])));
    parts.extend(screws("lid", 0.09, &[[-1.28, 0.67, 0.0], [1.28, 0.67, 0.0]], UP));
    Level {
        id: "musicbox", name: "Music box", view: (4.0, -20.0), size: 1.85, parts,
        faults: vec![("comb", Worn), ("bird", Cracked), ("drum", Dirty)],
        alive: vec![("drum", Spin([1.2, 0.0, 0.0])), ("cog", Spin([1.2, 0.0, 0.0])), ("crank", Spin([1.2, 0.0, 0.0])), ("bird", Spin([0.0, 1.0, 0.0]))],
        voice: Voice::MusicBox,
    }
}
