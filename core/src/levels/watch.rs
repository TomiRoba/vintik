use crate::kit::*;

pub fn level() -> Level {
    let mut dial = vec![rod(0.95, 0.06, NAVY, O, Z)];
    for i in 0..12 {
        let a = (i as f32 * 30.0).to_radians();
        dial.push(block(0.05, 0.16, 0.03, BRASS, [a.sin() * 0.78, a.cos() * 0.78, 0.04]).turned(0.0, 0.0, -(i as f32) * 30.0));
    }
    let strap = |s: f32| {
        let mut v = vec![
            plate(0.96, 1.1, 0.16, 0.12, WALNUT, [0.0, s * 0.1, 0.0]),
            block(0.04, 0.9, 0.02, SAND, [-0.4, s * 0.1, 0.09]), block(0.04, 0.9, 0.02, SAND, [0.4, s * 0.1, 0.09]),
        ];
        for i in 0..3 {
            v.push(rod(0.045, 0.02, DARK, [0.0, s * (0.0 + i as f32 * 0.2), 0.085], Z));
        }
        v
    };
    let around = |a: f32, r: f32, z: f32| { let a = a.to_radians(); [a.cos() * r, a.sin() * r, z] };
    let lug = |x: f32, y: f32| block(0.16, 0.34, 0.26, BRASS, [x, y, 0.0]);
    let mut parts = vec![
        body(vec![
            hoop(1.14, 0.98, 0.6, BRASS, O, Z), rod(1.0, 0.07, SAND, [0.0, 0.0, 0.0], Z), rod(0.04, 0.24, STEEL, [0.0, 0.0, 0.12], Z),
            lug(-0.6, 1.1), lug(0.6, 1.1), lug(-0.6, -1.1), lug(0.6, -1.1),
        ]),
        part("strap1", "Strap", [0.0, 1.62, -0.02], UP, strap(1.0)).by(&["pin1"]).can(&[Cracked, Worn]),
        part("strap2", "Strap", [0.0, -1.62, -0.02], DN, strap(-1.0)).by(&["pin2"]).can(&[Worn, Cracked]),
        part("dial", "Dial", [0.0, 0.0, 0.08], F, dial).by(&["hour", "dial1", "dial2"]).can(&[Cracked, Worn]),
        part("hour", "Hour hand", [0.0, 0.0, 0.15], F, vec![block(0.1, 0.46, 0.04, CREAM, [0.0, 0.17, 0.0]).turned(0.0, 0.0, 60.0), rod(0.09, 0.05, CREAM, O, Z)]).by(&["minute"]),
        part("minute", "Minute hand", [0.0, 0.0, 0.2], F, vec![block(0.07, 0.72, 0.04, WHITE, [0.0, 0.3, 0.0]).turned(0.0, 0.0, -60.0), rod(0.07, 0.06, CORAL, O, Z)]).by(&["second"]).can(&[Worn]),
        part("second", "Second hand", [0.0, 0.0, 0.25], F, vec![block(0.035, 0.8, 0.03, RED, [0.0, 0.26, 0.0]).turned(0.0, 0.0, 165.0), rod(0.05, 0.05, RED, O, Z)]).by(&["crystal"]).can(&[Worn]),
        part("crystal", "Glass", [0.0, 0.0, 0.32], F, vec![rod(0.97, 0.05, SKY, O, Z).glass(0.22), hoop(0.99, 0.93, 0.06, SILVER, O, Z)]).by(&["ring"]).can(&[Cracked, Worn]),
        part("ring", "Front ring", [0.0, 0.0, 0.38], F, vec![hoop(1.13, 0.92, 0.09, BRASS, O, Z)]).by(&["front1", "front2", "front3", "front4"]),
        part("crown", "Crown", [1.25, 0.0, 0.0], RT, vec![gear(0.17, 12, 0.18, BRASS, O, X), rod(0.05, 0.2, STEEL, [-0.12, 0.0, 0.0], X)]).can(&[Worn, Dry]),
        part("wheel1", "Gear", [-0.34, 0.36, -0.12], BK, cog(0.38, BRASS)).by(&["bridge"]).can(&[Worn, Dry]),
        part("wheel2", "Small gear", [0.3, 0.42, -0.12], BK, cog(0.25, CORAL)).by(&["bridge"]).can(&[Worn, Dry]),
        part("balance", "Balance wheel", [0.38, -0.36, -0.12], BK, vec![
            torus(0.34, 0.045, BRASS, O, Z), block(0.66, 0.05, 0.05, BRASS, O), hoop(0.2, 0.16, 0.05, NAVY, [0.0, 0.0, -0.04], Z), rod(0.06, 0.14, RED, O, Z),
        ]).by(&["cock"]).can(&[Worn, Dry]),
        part("cock", "Balance bridge", [0.5, -0.46, -0.25], BK, vec![plate(0.62, 0.24, 0.05, 0.12, SILVER, O).turned(0.0, 0.0, -40.0), rod(0.06, 0.07, RED, [-0.12, 0.1, -0.02], Z)])
            .by(&["cock1"]),
        part("spring", "Mainspring", [-0.4, -0.42, -0.11], BK, coil(0.38, 0.12, RED)).by(&["back"]).can(&[Worn, Dry]),
        part("bridge", "Bridge", [0.0, 0.46, -0.25], BK, vec![plate(1.3, 0.26, 0.05, 0.12, STEEL, O), rod(0.06, 0.08, RED, [-0.34, -0.04, -0.02], Z), rod(0.06, 0.08, RED, [0.24, 0.0, -0.02], Z)])
            .by(&["bridge1", "bridge2"]).can(&[Cracked, Slipped]),
        part("back", "Case back", [0.0, 0.0, -0.36], BK, vec![rod(1.08, 0.07, BRASS, O, Z), hoop(0.6, 0.55, 0.04, SAND, [0.0, 0.0, -0.04], Z)])
            .by(&["back1", "back2", "back3", "back4"]).can(&[Cracked]),
    ];
    parts.extend(screws("front", 0.065, &[around(45.0, 1.025, 0.425), around(135.0, 1.025, 0.425), around(225.0, 1.025, 0.425), around(315.0, 1.025, 0.425)], F));
    parts.extend(inner("dial", 0.055, &[[-0.45, 0.0, 0.11], [0.45, 0.0, 0.11]], F, &["crystal"]));
    parts.push(screw("pin1", 0.065, [0.69, 1.14, 0.0], RT));
    parts.push(screw("pin2", 0.065, [0.69, -1.14, 0.0], RT));
    parts.extend(inner("bridge", 0.06, &[[-0.56, 0.46, -0.28], [0.56, 0.46, -0.28]], BK, &["back"]));
    parts.push(screw("cock1", 0.06, [0.66, -0.58, -0.28], BK).by(&["back"]));
    parts.extend(screws("back", 0.08, &corners(0.62, 0.62, -0.4), BK));
    Level {
        id: "watch", name: "Wristwatch", place: (Surface::Stones, 1), view: (-42.0, 14.0), size: 2.15, parts,
        faults: vec![("crystal", Cracked), ("dial", Worn), ("wheel1", Dry), ("balance", Worn), ("spring", Worn), ("strap2", Worn), ("crown", Worn), ("bridge", Cracked), ("strap1", Cracked)],
        alive: vec![
            ("minute", Spin([0.0, 0.0, -2.0])), ("hour", Spin([0.0, 0.0, -0.17])), ("second", Spin([0.0, 0.0, -6.0])), ("balance", Swing([0.0, 0.0, 1.2])),
            ("wheel1", Spin([0.0, 0.0, 0.8])), ("wheel2", Spin([0.0, 0.0, -1.2])), ("crown", Spin([0.8, 0.0, 0.0])), (WHOLE, Swing([0.0, 0.0, 0.012])),
        ],
        voice: Voice::Tick,
    }
}
