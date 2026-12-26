use crate::kit::*;

pub fn level() -> Level {
    let wheel = || vec![rod(0.32, 0.14, DARK, O, Z), rod(0.24, 0.17, STEEL, O, Z), rod(0.08, 0.22, BRASS, O, Z), block(0.4, 0.06, 0.18, BRASS, O)];
    let side = |c: u32| plate(2.6, 1.15, 0.1, 0.08, c, O).cut(-0.8, 0.2, 0.55, 0.46).cut(0.0, 0.2, 0.75, 0.46).cut(0.8, 0.2, 0.55, 0.46);
    let mut back = side(RED);
    back.at = [0.0, 0.0, -0.5];
    let mut parts = vec![
        body(vec![
            back,
            block(2.7, 0.14, 1.1, DARK, [0.0, -0.6, 0.0]),
            block(0.12, 1.15, 0.95, RED, [-1.28, 0.0, 0.0]),
            block(0.12, 0.6, 0.95, RED, [1.28, -0.28, 0.0]),
            block(0.12, 0.12, 0.95, CREAM, [1.28, 0.52, 0.0]),
            block(0.1, 0.5, 0.1, CREAM, [1.28, 0.25, -0.42]), block(0.1, 0.5, 0.1, CREAM, [1.28, 0.25, 0.42]),
            block(0.4, 0.12, 0.7, WOOD, [0.2, -0.3, -0.05]), block(0.1, 0.4, 0.7, WOOD, [0.05, -0.14, -0.05]),
            block(0.2, 0.1, 0.8, DARK, [-1.42, -0.55, 0.0]), block(0.2, 0.1, 0.8, DARK, [1.42, -0.55, 0.0]),
        ]),
        part("motor", "Motor", [-0.75, -0.3, 0.0], F, vec![
            rod(0.24, 0.6, TEAL, O, X), rod(0.27, 0.1, BRASS, [0.1, 0.0, 0.0], X), rod(0.06, 0.85, SILVER, O, X),
        ]).by(&["side"]).can(&[Worn, Dirty]),
        part("driver", "Little driver", [0.82, -0.22, 0.0], UP, vec![
            cone(0.2, 0.13, 0.45, NAVY, [0.0, 0.0, 0.0], Y), ball(0.15, 0xF0C4A0, [0.0, 0.34, 0.0]),
            rod(0.16, 0.08, NAVY, [0.0, 0.45, 0.0], Y), block(0.14, 0.03, 0.16, DARK, [0.13, 0.42, 0.0]),
        ]).by(&["roof"]).can(&[Cracked, Dirty]),
        part("side", "Side panel", [0.0, 0.0, 0.5], F, vec![
            side(RED), block(2.5, 0.07, 0.05, MUSTARD, [0.0, -0.14, 0.05]),
            plate(2.4, 0.5, 0.02, 0.04, SKY, [0.0, 0.2, 0.0]).glass(0.22),
        ]).by(&["side1", "side2"]).can(&[Dirty, Cracked]),
        part("roof", "Roof", [0.0, 0.66, 0.0], UP, vec![
            block(2.9, 0.18, 1.2, CREAM, O), block(2.3, 0.14, 0.7, CREAM, [0.0, 0.14, 0.0]),
        ]).by(&["roof1", "roof2", "pole"]).can(&[Dirty]),
        part("pole", "Trolley pole", [-0.3, 0.9, 0.0], UP, vec![
            rod(0.12, 0.1, DARK, O, Y), tube(&[[0.0, 0.0, 0.0], [0.45, 0.35, 0.0], [0.95, 0.55, 0.0]], 0.035, STEEL), rod(0.09, 0.08, BRASS, [0.97, 0.57, 0.0], Z),
        ]).can(&[Worn]),
        part("lamp", "Headlamp", [1.36, -0.2, 0.0], RT, vec![
            rod(0.2, 0.14, BRASS, O, X), blob(0.15, [0.6, 1.0, 1.0], WHITE, [0.07, 0.0, 0.0]).lit(),
        ]).can(&[Worn, Dirty]),
        part("wheel1", "Wheel", [-0.75, -0.76, 0.5], F, wheel()).fit("wheel").can(&[Worn]),
        part("wheel2", "Wheel", [0.75, -0.76, 0.5], F, wheel()).fit("wheel").can(&[Worn]),
        part("wheel3", "Wheel", [-0.75, -0.76, -0.5], BK, wheel()).fit("wheel").can(&[Worn]),
        part("wheel4", "Wheel", [0.75, -0.76, -0.5], BK, wheel()).fit("wheel").can(&[Worn, Dirty]),
    ];
    parts.extend(screws("side", 0.09, &[[-1.15, -0.4, 0.56], [1.15, -0.4, 0.56]], F));
    parts.extend(screws("roof", 0.1, &[[-1.0, 0.89, 0.0], [1.0, 0.89, 0.0]], UP));
    Level {
        id: "tram", name: "Toy tram", view: (-12.0, -24.0), size: 1.85, parts,
        faults: vec![("wheel2", Worn), ("motor", Dirty), ("driver", Cracked)],
        alive: vec![
            ("wheel1", Spin([0.0, 0.0, -5.0])), ("wheel2", Spin([0.0, 0.0, -5.0])), ("wheel3", Spin([0.0, 0.0, -5.0])), ("wheel4", Spin([0.0, 0.0, -5.0])),
            ("driver", Swing([0.0, 0.5, 0.0])), ("motor", Spin([6.0, 0.0, 0.0])),
        ],
        voice: Voice::Ring,
    }
}
