use crate::kit::*;

pub fn level() -> Level {
    let around = |a: f32, r: f32, y: f32| { let a = a.to_radians(); [a.cos() * r, y, a.sin() * r] };
    let mut drum = vec![rod(0.2, 0.92, BRASS, O, X), rod(0.06, 1.1, STEEL, O, X)];
    for i in 0..22 {
        let (x, a) = ((i * 7 % 11) as f32 * 0.075 - 0.375, i as f32 * 0.9);
        drum.push(block(0.03, 0.05, 0.03, WHITE, [x, a.cos() * 0.205, a.sin() * 0.205]).turned(a.to_degrees(), 0.0, 0.0));
    }
    let mut comb = vec![block(1.0, 0.06, 0.18, STEEL, [0.0, 0.0, 0.08])];
    for i in 0..10 {
        comb.push(block(0.06, 0.03, 0.26 - i as f32 * 0.008, SILVER, [-0.4 + i as f32 * 0.088, 0.0, -0.12]));
    }
    let foot = || vec![ball(0.15, BRASS, O), rod(0.1, 0.08, DARK, [0.0, 0.1, 0.0], Y)];
    // Snow lies on every branch.
    let tree = vec![
        rod(0.06, 0.2, WALNUT, [0.0, -0.22, 0.0], Y), cone(0.3, 0.1, 0.3, GREEN, [0.0, 0.0, 0.0], Y), cone(0.24, 0.07, 0.28, GREEN, [0.0, 0.2, 0.0], Y), cone(0.17, 0.02, 0.28, GREEN, [0.0, 0.4, 0.0], Y),
        cone(0.2, 0.09, 0.06, WHITE, [0.0, 0.1, 0.0], Y), cone(0.15, 0.06, 0.06, WHITE, [0.0, 0.3, 0.0], Y),
        ball(0.04, RED, [0.2, -0.04, 0.14]), ball(0.04, MUSTARD, [-0.06, -0.03, 0.25]), ball(0.04, SKY, [-0.1, 0.18, 0.17]), ball(0.04, RED, [0.08, 0.36, 0.13]),
    ];
    let mut parts = vec![
        body(vec![
            hoop(1.2, 1.06, 0.8, WOOD, [0.0, -0.95, 0.0], Y), hoop(1.26, 1.1, 0.12, WALNUT, [0.0, -1.31, 0.0], Y), hoop(1.24, 1.0, 0.1, WALNUT, [0.0, -0.57, 0.0], Y),
            rod(1.08, 0.07, WALNUT, [0.0, -0.58, 0.0], Y),
        ]),
        part("snow", "Snowy ground", [0.0, -0.48, 0.0], UP, vec![rod(0.69, 0.07, WHITE, O, Y), blob(0.4, [1.0, 0.18, 0.7], WHITE, [-0.2, 0.03, -0.25]), blob(0.3, [1.0, 0.2, 0.8], WHITE, [0.3, 0.03, 0.3])])
            .by(&["house", "tree", "snowman"]).can(&[Worn, Cracked]),
        part("house", "Little house", [-0.24, -0.2, -0.1], UP, vec![
            block(0.56, 0.44, 0.46, CORAL, O), plate(0.14, 0.26, 0.03, 0.05, WALNUT, [0.13, -0.09, 0.235]),
            block(0.16, 0.15, 0.03, MUSTARD, [-0.12, 0.02, 0.235]).lit(), block(0.03, 0.15, 0.04, WHITE, [-0.12, 0.02, 0.24]), block(0.16, 0.03, 0.04, WHITE, [-0.12, 0.02, 0.24]),
        ]).by(&["roof"]).can(&[Cracked, Worn]),
        part("roof", "Snowy roof", [-0.24, 0.12, -0.1], UP, vec![
            block(0.42, 0.09, 0.6, WALNUT, [-0.16, 0.0, 0.0]).turned(0.0, 0.0, 36.0), block(0.42, 0.09, 0.6, WALNUT, [0.16, 0.0, 0.0]).turned(0.0, 0.0, -36.0),
            block(0.4, 0.07, 0.56, WHITE, [-0.17, 0.06, 0.0]).turned(0.0, 0.0, 36.0), block(0.4, 0.07, 0.56, WHITE, [0.17, 0.06, 0.0]).turned(0.0, 0.0, -36.0),
            block(0.12, 0.26, 0.12, RED, [0.18, 0.18, -0.12]), block(0.15, 0.05, 0.15, WHITE, [0.18, 0.32, -0.12]),
        ]).by(&["dome"]).can(&[Worn, Cracked]),
        part("tree", "Fir tree", [0.36, -0.14, -0.1], UP, tree).by(&["star"]).can(&[Worn]),
        part("star", "Star", [0.36, 0.47, -0.1], UP, vec![ball(0.07, MUSTARD, O).lit(), block(0.24, 0.05, 0.04, MUSTARD, O).lit(), block(0.05, 0.24, 0.04, MUSTARD, O).lit()]).by(&["dome"]).can(&[Worn]),
        part("snowman", "Snowman", [0.12, -0.32, 0.4], UP, vec![
            ball(0.15, WHITE, O), ball(0.105, WHITE, [0.0, 0.2, 0.0]), cone(0.03, 0.0, 0.11, MUSTARD, [0.0, 0.2, 0.14], Z), ball(0.017, INK, [-0.04, 0.235, 0.095]), ball(0.017, INK, [0.04, 0.235, 0.095]),
            torus(0.09, 0.03, RED, [0.0, 0.115, 0.0], Y), rod(0.1, 0.02, INK, [0.0, 0.285, 0.0], Y), rod(0.065, 0.1, INK, [0.0, 0.33, 0.0], Y),
        ]).by(&["dome"]).can(&[Cracked, Worn]),
        part("dome", "Glass dome", [0.0, 0.16, 0.0], UP, vec![ball(0.94, SKY, O).glass(0.2), blob(0.14, [1.0, 1.7, 0.35], WHITE, [-0.58, 0.49, 0.47]).turned(0.0, -50.0, -35.0).glass(0.55)])
            .by(&["ring"]).can(&[Dirty, Cracked]),
        part("ring", "Brass ring", [0.0, -0.45, 0.0], UP, vec![hoop(1.1, 0.73, 0.13, BRASS, O, Y)]).by(&["ring1", "ring2", "ring3", "ring4"]).can(&[Worn]),
        part("sign", "Name plate", [0.0, -0.95, 1.2], F, vec![plate(0.92, 0.34, 0.1, 0.1, BRASS, O), plate(0.72, 0.2, 0.04, 0.06, RED, [0.0, 0.0, 0.05]), block(0.3, 0.04, 0.03, WHITE, [0.0, 0.0, 0.08])])
            .by(&["sign1", "sign2"]).can(&[Worn, Cracked]),
        part("key", "Winding key", [1.24, -0.95, 0.0], RT, vec![rod(0.07, 0.24, STEEL, O, X), torus(0.13, 0.045, BRASS, [0.2, 0.15, 0.0], X), torus(0.13, 0.045, BRASS, [0.2, -0.15, 0.0], X)]).can(&[Worn, Dry]),
        part("drum", "Music drum", [0.0, -0.86, -0.46], DN, drum).by(&["comb", "cog"]).can(&[Worn, Dry]),
        part("comb", "Steel comb", [0.0, -0.9, 0.0], DN, comb).by(&["comb1", "comb2"]).can(&[Worn, Cracked]),
        part("cog", "Gear", [0.62, -0.88, -0.36], DN, vec![gear(0.24, 12, 0.1, CORAL, O, X), rod(0.08, 0.18, DARK, O, X)]).by(&["bottom"]).can(&[Worn, Dry]),
        part("spring", "Mainspring", [-0.46, -0.9, 0.55], DN, vec![rod(0.27, 0.24, BRASS, O, Y), rod(0.2, 0.27, STEEL, O, Y), rod(0.06, 0.34, DARK, O, Y)]).by(&["bottom"]).can(&[Worn, Dry]),
        part("motor", "Motor", [0.42, -0.86, 0.58], DN, motor(0.19, 0.42, TEAL)).by(&["bottom", "wire"]).can(&[Worn]),
        plug("wire", "Motor plug", [0.0, -1.0, 0.66], DN, ([0.0, -0.66, 0.9], [0.0, -1.5, 0.7], RED)).by(&["bottom"]),
        part("bottom", "Bottom cover", [0.0, -1.31, 0.0], DN, vec![rod(1.05, 0.08, SAND, O, Y), hoop(0.5, 0.44, 0.04, WALNUT, [0.0, -0.05, 0.0], Y)]).by(&["bottom1", "bottom2", "bottom3"]).can(&[Cracked]),
        part("foot1", "Foot", around(45.0, 1.16, -1.46), DN, foot()).fit("foot").can(&[Worn]),
        part("foot2", "Foot", around(165.0, 1.16, -1.46), DN, foot()).fit("foot").can(&[Worn]),
        part("foot3", "Foot", around(285.0, 1.16, -1.46), DN, foot()).fit("foot").can(&[Worn]),
    ];
    parts.extend(screws("ring", 0.07, &[around(45.0, 1.02, -0.37), around(135.0, 1.02, -0.37), around(225.0, 1.02, -0.37), around(315.0, 1.02, -0.37)], UP));
    parts.extend(screws("sign", 0.055, &[[-0.4, -0.95, 1.26], [0.4, -0.95, 1.26]], F));
    parts.extend(inner("comb", 0.07, &[[-0.4, -0.94, 0.09], [0.4, -0.94, 0.09]], DN, &["bottom"]));
    parts.extend(screws("bottom", 0.09, &[around(105.0, 0.86, -1.36), around(225.0, 0.86, -1.36), around(345.0, 0.86, -1.36)], DN));
    Level {
        id: "snowglobe", name: "Snow globe", place: (Surface::Linen, 5), view: (-34.0, -14.0), size: 1.75, parts,
        faults: vec![("star", Worn), ("house", Cracked), ("snowman", Cracked), ("snow", Worn), ("drum", Worn), ("comb", Worn), ("spring", Dry), ("motor", Worn), ("sign", Worn), ("foot2", Worn), ("bottom", Cracked)],
        alive: vec![
            ("snow", Spin([0.0, 0.7, 0.0])), ("key", Spin([1.0, 0.0, 0.0])), ("star", Bob([0.0, 0.02, 0.0])), ("snowman", Bob([0.0, 0.03, 0.0])), ("tree", Spin([0.0, 0.7, 0.0])),
            (WHOLE, Swing([0.0, 0.0, 0.015])),
        ],
        voice: Voice::MusicBox,
    }
}
