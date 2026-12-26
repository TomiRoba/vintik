use crate::kit::*;

pub fn level() -> Level {
    let mut dial = vec![rod(0.95, 0.06, NAVY, O, Z)];
    for i in 0..12 {
        let a = (i as f32 * 30.0).to_radians();
        dial.push(block(0.05, 0.16, 0.03, BRASS, [a.sin() * 0.78, a.cos() * 0.78, 0.04]).turned(0.0, 0.0, -(i as f32) * 30.0));
    }
    let strap = |s: f32| vec![
        plate(1.0, 1.1, 0.16, 0.12, WALNUT, [0.0, s * 1.65, -0.05]), block(1.1, 0.16, 0.2, BRASS, [0.0, s * 1.12, 0.0]),
        block(0.04, 0.9, 0.02, SAND, [-0.4, s * 1.65, 0.04]), block(0.04, 0.9, 0.02, SAND, [0.4, s * 1.65, 0.04]),
    ];
    let mut shell = vec![hoop(1.14, 0.98, 0.6, BRASS, O, Z), rod(1.0, 0.07, SAND, [0.0, 0.0, 0.02], Z), rod(0.04, 0.24, STEEL, [0.0, 0.0, 0.12], Z)];
    shell.extend(strap(1.0));
    shell.extend(strap(-1.0));
    let mut parts = vec![
        body(shell),
        part("dial", "Dial", [0.0, 0.0, 0.09], F, dial).by(&["hour"]).can(&[Dirty]),
        part("hour", "Hour hand", [0.0, 0.0, 0.17], F, vec![block(0.1, 0.5, 0.04, CREAM, [0.0, 0.19, 0.0]), rod(0.09, 0.05, CREAM, O, Z)]).by(&["minute"]),
        part("minute", "Minute hand", [0.0, 0.0, 0.23], F, vec![block(0.07, 0.76, 0.04, WHITE, [0.0, 0.32, 0.0]), rod(0.07, 0.06, CORAL, O, Z)]).by(&["crystal"]).can(&[Worn]),
        part("crystal", "Glass", [0.0, 0.0, 0.32], F, vec![hoop(1.1, 0.93, 0.1, BRASS, O, Z), rod(0.95, 0.05, SKY, O, Z).glass(0.22)]).can(&[Cracked, Dirty]),
        part("crown", "Crown", [1.25, 0.0, 0.0], RT, vec![gear(0.17, 12, 0.18, BRASS, O, X), rod(0.05, 0.2, STEEL, [-0.12, 0.0, 0.0], X)]).can(&[Worn]),
        part("wheel1", "Gear", [-0.34, 0.36, -0.1], BK, cog(0.38, BRASS)).by(&["bridge"]).can(&[Worn, Dirty]),
        part("wheel2", "Small gear", [0.3, 0.42, -0.1], BK, cog(0.25, CORAL)).by(&["bridge"]).can(&[Worn]),
        part("balance", "Balance wheel", [0.36, -0.36, -0.12], BK, vec![
            torus(0.36, 0.045, BRASS, O, Z), block(0.7, 0.05, 0.05, BRASS, O), hoop(0.2, 0.16, 0.05, NAVY, [0.0, 0.0, -0.04], Z), rod(0.06, 0.14, RED, O, Z),
        ]).by(&["back"]).can(&[Worn, Dirty]),
        part("spring", "Mainspring", [-0.4, -0.42, -0.1], BK, vec![hoop(0.33, 0.27, 0.12, STEEL, O, Z), hoop(0.21, 0.16, 0.12, STEEL, O, Z), rod(0.09, 0.14, RED, O, Z)])
            .by(&["back"]).can(&[Worn]),
        part("bridge", "Bridge", [0.0, 0.46, -0.2], BK, vec![plate(1.2, 0.3, 0.05, 0.14, STEEL, O), rod(0.07, 0.08, RED, [-0.34, 0.0, -0.02], Z), rod(0.06, 0.08, RED, [0.3, 0.0, -0.02], Z)])
            .by(&["bridge1", "bridge2"]).can(&[Dirty]),
        part("back", "Case back", [0.0, 0.0, -0.3], BK, vec![rod(0.99, 0.07, BRASS, O, Z), hoop(0.6, 0.55, 0.04, SAND, [0.0, 0.0, -0.04], Z)])
            .by(&["back1", "back2", "back3", "back4"]).can(&[Dirty]),
    ];
    parts.extend(screws("bridge", 0.06, &[[-0.05, 0.46, -0.24], [0.52, 0.46, -0.24]], BK).into_iter().map(|s| s.by(&["back"])));
    parts.extend(screws("back", 0.08, &corners(0.56, 0.56, -0.34), BK));
    Level {
        id: "watch", name: "Wristwatch", view: (-42.0, 14.0), size: 2.1, parts,
        faults: vec![("crystal", Cracked), ("wheel1", Dirty), ("balance", Worn)],
        alive: vec![
            ("minute", Spin([0.0, 0.0, -2.0])), ("hour", Spin([0.0, 0.0, -0.17])), ("balance", Swing([0.0, 0.0, 1.2])),
            ("wheel1", Spin([0.0, 0.0, 0.8])), ("wheel2", Spin([0.0, 0.0, -1.2])), ("crown", Spin([0.8, 0.0, 0.0])),
        ],
        voice: Voice::Tick,
    }
}
