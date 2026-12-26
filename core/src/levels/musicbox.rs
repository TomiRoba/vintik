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
    let clamp = || vec![block(0.2, 0.1, 0.62, SILVER, O), block(0.14, 0.05, 0.2, BRASS, [0.0, 0.06, 0.0])];
    let foot = || vec![rod(0.16, 0.14, BRASS, O, Y), rod(0.12, 0.06, DARK, [0.0, -0.09, 0.0], Y)];
    let mut parts = vec![
        body(vec![
            frame(2.8, 2.0, 1.0, 0.14, 0.12, WOOD, O).along(Y),
            block(2.6, 0.1, 1.8, WALNUT, [0.0, -0.44, 0.0]),
            block(0.12, 0.42, 0.3, STEEL, [-1.12, -0.24, -0.35]), block(0.12, 0.42, 0.3, STEEL, [0.46, -0.24, -0.35]),
            block(1.3, 0.24, 0.3, WALNUT, [-0.33, -0.3, 0.52]),
        ]),
        part("drum", "Music drum", [-0.33, -0.02, -0.35], UP, drum).by(&["comb", "cog", "hold1", "hold2"]).can(&[Dry, Worn]),
        part("hold1", "Drum clamp", [-1.13, 0.14, -0.35], UP, clamp()).fit("hold").by(&["hold1a", "hold1b"]),
        part("hold2", "Drum clamp", [0.46, 0.14, -0.35], UP, clamp()).fit("hold").by(&["hold2a", "hold2b"]),
        part("comb", "Steel comb", [-0.33, -0.05, 0.36], UP, comb).by(&["comb1", "comb2", "comb3"]).can(&[Worn, Cracked]),
        part("cog", "Gear", [0.7, 0.0, -0.35], UP, vec![
            gear(0.34, 12, 0.12, CORAL, O, X), rod(0.1, 0.2, DARK, O, X),
        ]).by(&["table"]).can(&[Worn, Dry]),
        part("spring", "Mainspring", [0.95, -0.27, 0.42], UP, vec![rod(0.32, 0.18, BRASS, O, Y), rod(0.24, 0.2, STEEL, O, Y), rod(0.06, 0.34, DARK, O, Y)]).by(&["table"]).can(&[Worn, Dry]),
        part("table", "Turntable", [0.92, 0.1, 0.1], UP, vec![block(0.62, 0.06, 1.3, MUSTARD, O), rod(0.26, 0.07, CREAM, [0.0, 0.04, 0.3], Y)])
            .by(&["bird", "table1", "table2"]).can(&[Cracked]),
        part("bird", "Singing bird", [0.92, 0.2, 0.4], UP, vec![
            rod(0.2, 0.06, CREAM, [0.0, 0.0, 0.0], Y), rod(0.04, 0.1, BRASS, [0.0, 0.03, 0.0], Y),
            blob(0.17, [1.25, 0.95, 0.9], TEAL, [0.0, 0.14, 0.0]), ball(0.11, TEAL, [0.14, 0.26, 0.0]),
            cone(0.045, 0.0, 0.1, MUSTARD, [0.28, 0.26, 0.0], X), blob(0.1, [1.6, 0.4, 0.7], NAVY, [-0.23, 0.15, 0.0]),
            blob(0.1, [1.0, 0.8, 0.5], CORAL, [0.02, 0.12, 0.13]),
        ]).by(&["lid"]).can(&[Cracked, Worn]),
        part("lid", "Glass lid", [0.0, 0.64, 0.0], UP, vec![
            frame(2.8, 2.0, 0.22, 0.14, 0.2, WOOD, O).along(Y),
            plate(2.44, 1.64, 0.04, 0.05, SKY, O).along(Y).glass(0.22),
        ]).by(&["lid1", "lid2", "lid3", "lid4"]).can(&[Cracked, Dirty]),
        part("crank", "Crank", [1.5, -0.05, -0.35], RT, vec![
            rod(0.06, 0.26, BRASS, O, X), block(0.08, 0.5, 0.1, BRASS, [0.12, 0.2, 0.0]), rod(0.09, 0.28, RED, [0.26, 0.42, 0.0], X),
        ]).can(&[Worn, Dry]),
        part("inlay", "Brass inlay", [0.0, 0.0, 1.02], F, vec![plate(2.0, 0.6, 0.06, 0.1, MUSTARD, O), plate(1.6, 0.36, 0.04, 0.16, WALNUT, [0.0, 0.0, 0.03]), rod(0.1, 0.05, CORAL, [0.0, 0.0, 0.05], Z)])
            .by(&["inlay1", "inlay2"]).can(&[Cracked, Worn]),
        part("foot1", "Foot", [-1.15, -0.58, 0.75], DN, foot()).fit("foot").can(&[Worn]),
        part("foot2", "Foot", [1.15, -0.58, 0.75], DN, foot()).fit("foot").can(&[Worn]),
        part("foot3", "Foot", [-1.15, -0.58, -0.75], DN, foot()).fit("foot").can(&[Worn]),
        part("foot4", "Foot", [1.15, -0.58, -0.75], DN, foot()).fit("foot").can(&[Worn]),
    ];
    parts.extend(inner("comb", 0.07, &[[-0.95, 0.0, 0.48], [-0.33, 0.0, 0.48], [0.29, 0.0, 0.48]], UP, &["lid"]));
    for (n, x) in [("hold1", -1.13), ("hold2", 0.46)] {
        for (k, z) in [("a", -0.58), ("b", -0.12)] {
            parts.push(screw(&format!("{n}{k}"), 0.065, [x, 0.19, z], UP).by(&["lid"]));
        }
    }
    parts.extend(inner("table", 0.065, &[[0.92, 0.13, -0.42], [0.72, 0.13, 0.02]], UP, &["lid"]));
    parts.extend(screws("lid", 0.08, &[[-1.3, 0.75, -0.9], [1.3, 0.75, -0.9], [1.3, 0.75, 0.9], [-1.3, 0.75, 0.9]], UP));
    parts.extend(screws("inlay", 0.07, &[[-0.88, 0.0, 1.05], [0.88, 0.0, 1.05]], F));
    Level {
        id: "musicbox", name: "Music box", place: (Surface::Linen, 1), view: (4.0, -20.0), size: 1.85, parts,
        faults: vec![("drum", Worn), ("comb", Worn), ("bird", Cracked), ("spring", Worn), ("inlay", Worn), ("crank", Dry), ("foot2", Worn), ("lid", Cracked), ("foot3", Worn), ("table", Cracked)],
        alive: vec![
            ("drum", Spin([1.2, 0.0, 0.0])), ("cog", Spin([1.2, 0.0, 0.0])), ("crank", Spin([1.2, 0.0, 0.0])), ("bird", Spin([0.0, 1.0, 0.0])),
            (WHOLE, Swing([0.0, 0.0, 0.015])),
        ],
        voice: Voice::MusicBox,
    }
}
