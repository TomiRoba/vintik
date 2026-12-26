use crate::kit::*;

pub fn level() -> Level {
    let wheel = || vec![rod(0.32, 0.14, DARK, O, Z), rod(0.24, 0.17, STEEL, O, Z), block(0.4, 0.06, 0.18, BRASS, O), block(0.06, 0.4, 0.18, BRASS, O)];
    let side = |c: u32| plate(2.6, 1.15, 0.1, 0.08, c, O).cut(-0.8, 0.2, 0.55, 0.46).cut(0.0, 0.2, 0.75, 0.46).cut(0.8, 0.2, 0.55, 0.46);
    let seat = || vec![block(0.36, 0.1, 0.6, WOOD, O), block(0.09, 0.36, 0.6, WOOD, [-0.14, 0.16, 0.0])];
    let lamp = || vec![rod(0.17, 0.14, BRASS, O, X), blob(0.13, [0.6, 1.0, 1.0], WHITE, [0.07, 0.0, 0.0]).lit()];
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
            rod(0.04, 0.4, STEEL, [0.98, -0.3, 0.2], Y),
        ]),
        part("motor", "Motor", [-0.72, -0.3, 0.0], F, motor(0.22, 0.56, TEAL)).by(&["bracket"]).can(&[Worn, Dry, Unwound]),
        part("bracket", "Motor clamp", [-0.72, -0.3, 0.26], F, vec![plate(0.2, 0.44, 0.05, 0.05, STEEL, O)]).by(&["bracket1", "bracket2"]),
        part("seat1", "Seat", [0.0, -0.42, 0.0], UP, seat()).fit("seat").by(&["roof"]).can(&[Cracked, Worn]),
        part("seat2", "Seat", [0.46, -0.42, 0.0], UP, seat()).fit("seat").by(&["roof"]).can(&[Worn]),
        part("driver", "Little driver", [0.92, -0.22, -0.05], UP, vec![
            cone(0.2, 0.13, 0.45, NAVY, [0.0, 0.0, 0.0], Y), ball(0.15, 0xF0C4A0, [0.0, 0.34, 0.0]),
            rod(0.16, 0.08, NAVY, [0.0, 0.45, 0.0], Y), block(0.14, 0.03, 0.16, DARK, [0.13, 0.42, 0.0]),
        ]).by(&["roof"]).can(&[Cracked]),
        part("side", "Side panel", [0.0, 0.0, 0.5], F, vec![
            side(RED), block(2.5, 0.07, 0.05, MUSTARD, [0.0, -0.14, 0.05]),
            plate(2.4, 0.5, 0.02, 0.04, SKY, [0.0, 0.2, 0.0]).glass(0.22),
        ]).by(&["side1", "side2", "side3", "side4"]).can(&[Cracked, Dirty]),
        part("roof", "Roof", [0.0, 0.66, 0.0], UP, vec![
            block(2.9, 0.18, 1.2, CREAM, O), plate(1.9, 0.1, 0.66, 0.04, SAND, [0.0, 0.1, 0.0]),
        ]).by(&["roof1", "roof2", "roof3", "roof4", "vent"]).can(&[Cracked, Hole]),
        part("vent", "Roof hatch", [0.0, 0.86, 0.0], UP, vec![block(2.0, 0.12, 0.7, CREAM, O), block(1.6, 0.05, 0.08, SAND, [0.0, 0.06, 0.2]), block(1.6, 0.05, 0.08, SAND, [0.0, 0.06, -0.2])])
            .by(&["vent1", "vent2", "pole"]),
        part("pole", "Trolley pole", [-0.3, 0.98, 0.0], UP, vec![
            rod(0.12, 0.1, DARK, O, Y), tube(&[[0.0, 0.0, 0.0], [0.45, 0.35, 0.0], [0.95, 0.55, 0.0]], 0.035, STEEL), rod(0.09, 0.08, BRASS, [0.97, 0.57, 0.0], Z),
        ]).can(&[Worn, Dry]),
        part("lamp1", "Headlamp", [1.36, -0.2, 0.26], RT, lamp()).fit("lamp").can(&[Worn]),
        part("lamp2", "Headlamp", [1.36, -0.2, -0.26], RT, lamp()).fit("lamp").can(&[Worn, Joint]),
        part("bumper", "Bumper", [1.42, -0.56, 0.0], RT, vec![block(0.14, 0.14, 1.0, DARK, O), block(0.06, 0.06, 0.7, STEEL, [0.07, 0.0, 0.0])]).can(&[Worn, Cracked]),
    ];
    for (i, (x, z)) in [(-0.75, 0.5), (0.75, 0.5), (-0.75, -0.5), (0.75, -0.5)].into_iter().enumerate() {
        let dir = if z > 0.0 { F } else { BK };
        let nut = format!("hub{}", i + 1);
        parts.push(part(&format!("wheel{}", i + 1), "Wheel", [x, -0.76, z], dir, wheel()).fit("wheel").by(&[&nut]).can(&[Worn, Dry]));
        parts.push(screw(&nut, 0.08, [x, -0.76, z * 1.2], dir));
    }
    parts.extend(screws("side", 0.08, &corners(1.18, 0.44, 0.56), F));
    parts.extend(inner("bracket", 0.065, &[[-0.72, -0.14, 0.29], [-0.72, -0.46, 0.29]], F, &["side"]));
    parts.extend(screws("roof", 0.09, &[[-1.22, 0.76, -0.4], [1.22, 0.76, -0.4], [1.22, 0.76, 0.4], [-1.22, 0.76, 0.4]], UP));
    parts.extend(screws("vent", 0.08, &[[-0.84, 0.93, 0.0], [0.84, 0.93, 0.0]], UP));
    Level {
        id: "tram", name: "Toy tram", place: (Surface::Linen, 4), view: (-12.0, -24.0), size: 1.85, parts,
        faults: vec![("driver", Cracked), ("motor", Unwound), ("roof", Hole), ("wheel2", Worn), ("wheel4", Dry), ("wheel3", Worn), ("lamp2", Joint), ("seat2", Worn), ("pole", Dry), ("side", Cracked), ("bumper", Worn)],
        alive: vec![
            ("wheel1", Spin([0.0, 0.0, -5.0])), ("wheel2", Spin([0.0, 0.0, -5.0])), ("wheel3", Spin([0.0, 0.0, -5.0])), ("wheel4", Spin([0.0, 0.0, -5.0])),
            ("hub1", Spin([0.0, 0.0, -5.0])), ("hub2", Spin([0.0, 0.0, -5.0])), ("hub3", Spin([0.0, 0.0, -5.0])), ("hub4", Spin([0.0, 0.0, -5.0])),
            ("driver", Swing([0.0, 0.5, 0.0])), ("motor", Spin([6.0, 0.0, 0.0])), (WHOLE, Bob([0.32, 0.03, 0.0])),
        ],
        voice: Voice::Ring,
    }
}
