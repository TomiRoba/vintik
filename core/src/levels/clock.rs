use crate::kit::*;

pub fn level() -> Level {
    let mut dial = vec![rod(0.96, 0.07, CREAM, O, Z)];
    for i in 0..12 {
        let a = (i as f32 * 30.0).to_radians();
        let long = i % 3 == 0;
        dial.push(block(if long { 0.07 } else { 0.04 }, if long { 0.18 } else { 0.1 }, 0.03, if long { CORAL } else { DARK }, [a.sin() * 0.8, a.cos() * 0.8, 0.04])
            .turned(0.0, 0.0, -(i as f32) * 30.0));
    }
    let bell = || vec![
        blob(0.42, [1.0, 0.72, 1.0], BRASS, [0.0, 0.1, 0.0]),
        rod(0.44, 0.07, BRASS, [0.0, 0.0, 0.0], Y),
    ];
    let foot = |s: f32| vec![cone(0.09, 0.13, 0.36, DARK, O, Y).turned(0.0, 0.0, 30.0 * s), ball(0.1, CORAL, [0.08 * s, -0.17, 0.0])];
    let rim = |a: f32| { let a = a.to_radians(); [a.sin() * 1.03, a.cos() * 1.03, 0.53] };
    let mut parts = vec![
        body(vec![
            hoop(1.18, 1.02, 0.9, TEAL, O, Z),
            rod(1.05, 0.08, SAND, [0.0, 0.0, 0.0], Z),
            rod(0.05, 0.3, STEEL, [0.0, 0.0, 0.2], Z),
            rod(0.05, 0.4, STEEL, [-0.62, 1.12, 0.0], Y).turned(0.0, 0.0, 28.0),
            rod(0.05, 0.4, STEEL, [0.62, 1.12, 0.0], Y).turned(0.0, 0.0, -28.0),
        ]),
        part("dial", "Dial", [0.0, 0.0, 0.12], F, dial).by(&["alarm", "dial1", "dial2"]).can(&[Cracked, Worn]),
        part("alarm", "Alarm hand", [0.0, 0.0, 0.19], F, vec![block(0.06, 0.4, 0.04, CORAL, [0.0, 0.15, 0.0]).turned(0.0, 0.0, 40.0), rod(0.1, 0.05, CORAL, O, Z)]).by(&["hour"]).can(&[Worn]),
        part("hour", "Hour hand", [0.0, 0.0, 0.25], F, vec![
            block(0.11, 0.5, 0.05, DARK, [0.0, 0.2, 0.0]).turned(0.0, 0.0, 148.0), rod(0.1, 0.06, DARK, O, Z),
        ]).by(&["minute"]),
        part("minute", "Minute hand", [0.0, 0.0, 0.32], F, vec![
            block(0.08, 0.8, 0.05, NAVY, [0.0, 0.32, 0.0]).turned(0.0, 0.0, 30.0), rod(0.08, 0.08, CORAL, O, Z),
        ]).by(&["glass"]).can(&[Worn]),
        part("glass", "Glass", [0.0, 0.0, 0.42], F, vec![hoop(1.0, 0.93, 0.06, DARK, O, Z), rod(0.95, 0.04, SKY, O, Z).glass(0.22)]).by(&["ring"]).can(&[Cracked, Dirty]),
        part("ring", "Front ring", [0.0, 0.0, 0.49], F, vec![hoop(1.15, 0.92, 0.09, BRASS, O, Z)]).by(&["front1", "front2", "front3"]),
        part("bell1", "Bell", [-0.76, 1.3, 0.0], [-0.42, 0.907, 0.0], bell()).fit("bell").by(&["nut1"]).can(&[Cracked, Worn]),
        part("bell2", "Bell", [0.76, 1.3, 0.0], [0.42, 0.907, 0.0], bell()).fit("bell").by(&["nut2"]).can(&[Worn, Cracked]),
        part("hammer", "Hammer", [0.0, 1.16, 0.0], UP, vec![
            rod(0.04, 0.36, STEEL, [0.0, 0.14, 0.0], Y), block(0.34, 0.16, 0.16, CORAL, [0.0, 0.34, 0.0]),
        ]).can(&[Worn, Dry]),
        part("foot1", "Foot", [-0.72, -1.13, 0.0], [-0.54, -0.842, 0.0], foot(-1.0)).can(&[Worn]),
        part("foot2", "Foot", [0.72, -1.13, 0.0], [0.54, -0.842, 0.0], foot(1.0)).can(&[Worn]),
        part("gear1", "Gear", [-0.36, 0.3, -0.18], BK, cog(0.44, BRASS)).by(&["bridge"]).can(&[Worn, Dry]),
        part("gear2", "Small gear", [0.33, 0.4, -0.18], BK, cog(0.28, STEEL)).by(&["bridge"]).can(&[Worn, Dry]),
        part("bridge", "Bridge", [0.0, 0.34, -0.36], BK, vec![
            plate(1.7, 0.3, 0.05, 0.14, SAND, O), rod(0.07, 0.07, RED, [-0.36, -0.03, -0.02], Z), rod(0.06, 0.07, RED, [0.33, 0.06, -0.02], Z),
        ]).by(&["bridge1", "bridge2"]).can(&[Cracked]),
        part("spring", "Mainspring", [0.3, -0.42, -0.2], BK, coil(0.42, 0.16, CORAL)).by(&["bar"]).can(&[Worn, Dry]),
        part("gear3", "Third gear", [-0.42, -0.36, -0.18], BK, cog(0.33, CORAL)).by(&["bar"]).can(&[Worn, Dry]),
        part("bar", "Lower bridge", [0.0, -0.4, -0.35], BK, vec![
            plate(1.6, 0.24, 0.05, 0.12, STEEL, O), rod(0.07, 0.07, RED, [-0.42, 0.04, -0.02], Z), rod(0.07, 0.07, RED, [0.3, -0.02, -0.02], Z),
        ]).by(&["bar1", "bar2"]).can(&[Slipped]),
        part("cover", "Back cover", [0.0, 0.0, -0.48], BK, vec![
            rod(1.0, 0.08, SAND, O, Z), hoop(0.3, 0.2, 0.06, WOOD, [0.0, 0.0, -0.05], Z),
        ]).by(&["back1", "back2", "back3", "back4", "key"]).can(&[Cracked, Hole]),
        part("key", "Winding key", [0.0, 0.0, -0.64], BK, vec![
            rod(0.06, 0.24, BRASS, O, Z), hoop(0.16, 0.08, 0.07, BRASS, [-0.16, 0.0, -0.14], Z), hoop(0.16, 0.08, 0.07, BRASS, [0.16, 0.0, -0.14], Z),
        ]).can(&[Worn]),
    ];
    parts.extend(screws("front", 0.075, &[rim(0.0), rim(120.0), rim(240.0)], F));
    parts.extend(inner("dial", 0.07, &[[-0.5, 0.0, 0.16], [0.5, 0.0, 0.16]], F, &["glass"]));
    parts.push(screw("nut1", 0.1, [-0.92, 1.65, 0.0], [-0.42, 0.907, 0.0]));
    parts.push(screw("nut2", 0.1, [0.92, 1.65, 0.0], [0.42, 0.907, 0.0]));
    parts.extend(inner("bridge", 0.075, &[[-0.72, 0.34, -0.39], [0.72, 0.34, -0.39]], BK, &["cover"]));
    parts.extend(inner("bar", 0.075, &[[-0.68, -0.4, -0.38], [0.68, -0.4, -0.38]], BK, &["cover"]));
    parts.extend(screws("back", 0.1, &corners(0.52, 0.52, -0.53), BK));
    Level {
        id: "clock", name: "Alarm clock", place: (Surface::Tiles, 3), view: (-38.0, -14.0), size: 1.9, parts,
        faults: vec![("dial", Cracked), ("gear1", Worn), ("spring", Worn), ("gear3", Dry), ("bell2", Worn), ("hammer", Dry), ("foot1", Worn), ("bar", Slipped), ("bridge", Cracked), ("key", Worn)],
        alive: vec![
            ("minute", Spin([0.0, 0.0, -3.0])), ("hour", Spin([0.0, 0.0, -0.25])), ("hammer", Swing([0.0, 0.0, 0.35])),
            ("gear1", Spin([0.0, 0.0, 1.0])), ("gear2", Spin([0.0, 0.0, -1.6])), ("gear3", Spin([0.0, 0.0, 1.4])), ("key", Spin([0.0, 0.0, -0.6])),
            (WHOLE, Swing([0.0, 0.0, 0.03])),
        ],
        voice: Voice::Bell,
    }
}
