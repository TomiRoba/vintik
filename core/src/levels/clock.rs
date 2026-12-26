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
        ball(0.07, CORAL, [0.0, 0.42, 0.0]),
    ];
    let mut parts = vec![
        body(vec![
            hoop(1.18, 1.02, 0.9, TEAL, O, Z),
            rod(1.05, 0.08, SAND, [0.0, 0.0, 0.0], Z),
            rod(0.05, 0.3, STEEL, [0.0, 0.0, 0.2], Z),
            cone(0.09, 0.13, 0.4, DARK, [-0.72, -1.15, 0.0], Y).turned(0.0, 0.0, -30.0),
            cone(0.09, 0.13, 0.4, DARK, [0.72, -1.15, 0.0], Y).turned(0.0, 0.0, 30.0),
            rod(0.05, 0.4, STEEL, [-0.62, 1.12, 0.0], Y).turned(0.0, 0.0, 28.0),
            rod(0.05, 0.4, STEEL, [0.62, 1.12, 0.0], Y).turned(0.0, 0.0, -28.0),
        ]),
        part("dial", "Dial", [0.0, 0.0, 0.12], F, dial).by(&["hour"]).can(&[Dirty, Cracked]),
        part("hour", "Hour hand", [0.0, 0.0, 0.24], F, vec![
            block(0.11, 0.55, 0.05, DARK, [0.0, 0.2, 0.0]), rod(0.1, 0.06, DARK, O, Z),
        ]).by(&["minute"]),
        part("minute", "Minute hand", [0.0, 0.0, 0.32], F, vec![
            block(0.08, 0.8, 0.05, NAVY, [0.0, 0.32, 0.0]), rod(0.08, 0.08, CORAL, O, Z),
        ]).by(&["glass"]).can(&[Worn]),
        part("glass", "Glass", [0.0, 0.0, 0.46], F, vec![
            hoop(1.12, 0.94, 0.12, BRASS, O, Z), rod(0.95, 0.04, SKY, O, Z).glass(0.22),
        ]).can(&[Dirty, Cracked]),
        part("bell1", "Bell", [-0.76, 1.3, 0.0], [-0.42, 0.9, 0.0], bell()).fit("bell").can(&[Dirty, Cracked]),
        part("bell2", "Bell", [0.76, 1.3, 0.0], [0.42, 0.9, 0.0], bell()).fit("bell").can(&[Dirty, Worn]),
        part("hammer", "Hammer", [0.0, 1.16, 0.0], UP, vec![
            rod(0.04, 0.36, STEEL, [0.0, 0.14, 0.0], Y), block(0.34, 0.16, 0.16, CORAL, [0.0, 0.34, 0.0]),
        ]).can(&[Worn]),
        part("gear1", "Gear", [-0.36, 0.22, -0.2], BK, cog(0.44, BRASS)).by(&["cover"]).can(&[Worn, Dirty]),
        part("gear2", "Small gear", [0.33, 0.36, -0.2], BK, cog(0.28, STEEL)).by(&["cover"]).can(&[Worn]),
        part("spring", "Mainspring", [0.16, -0.42, -0.22], BK, vec![
            hoop(0.4, 0.33, 0.16, STEEL, O, Z), hoop(0.27, 0.21, 0.14, STEEL, O, Z), rod(0.13, 0.16, CORAL, O, Z),
        ]).by(&["cover"]).can(&[Worn]),
        part("cover", "Back cover", [0.0, 0.0, -0.44], BK, vec![
            rod(1.0, 0.08, SAND, O, Z), hoop(0.3, 0.2, 0.06, WOOD, [0.0, 0.0, -0.05], Z),
        ]).by(&["back1", "back2", "back3", "key"]),
        part("key", "Winding key", [0.0, 0.0, -0.6], BK, vec![
            rod(0.06, 0.24, BRASS, O, Z), hoop(0.16, 0.08, 0.07, BRASS, [-0.16, 0.0, -0.14], Z), hoop(0.16, 0.08, 0.07, BRASS, [0.16, 0.0, -0.14], Z),
        ]),
    ];
    parts.extend(screws("back", 0.1, &[[0.0, 0.76, -0.49], [-0.66, -0.4, -0.49], [0.66, -0.4, -0.49]], BK));
    Level {
        id: "clock", name: "Alarm clock", view: (-38.0, -14.0), size: 1.85, parts,
        faults: vec![("gear1", Worn), ("dial", Dirty)],
        alive: vec![
            ("minute", Spin([0.0, 0.0, -3.0])), ("hour", Spin([0.0, 0.0, -0.25])), ("hammer", Swing([0.0, 0.0, 0.35])),
            ("gear1", Spin([0.0, 0.0, 1.0])), ("gear2", Spin([0.0, 0.0, -1.6])), ("key", Spin([0.0, 0.0, -0.6])),
        ],
        voice: Voice::Bell,
    }
}
