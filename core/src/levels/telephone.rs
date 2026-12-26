use crate::kit::*;

pub fn level() -> Level {
    let mut wheel = plate(1.44, 1.44, 0.07, 0.72, CREAM, O);
    let mut numbers = vec![rod(0.74, 0.08, WHITE, [0.0, -0.05, 0.52], Z)];
    for i in 0..10 {
        let a = (60.0 + i as f32 * 29.0_f32).to_radians();
        wheel = wheel.drill(a.cos() * 0.51, a.sin() * 0.51, 0.115);
        numbers.push(rod(0.05, 0.03, CORAL, [a.cos() * 0.51, -0.05 + a.sin() * 0.51, 0.57], Z));
    }
    let gong = || vec![blob(0.4, [1.0, 1.0, 0.5], BRASS, [0.0, 0.0, -0.02]), rod(0.4, 0.06, BRASS, [0.0, 0.0, 0.02], Z), rod(0.07, 0.1, DARK, [0.0, 0.0, -0.2], Z)];
    let mut shell = vec![
        frame(2.7, 1.9, 1.1, 0.34, 0.12, TEAL, O),
        plate(2.6, 1.8, 0.1, 0.3, TEAL, [0.0, 0.0, 0.46]),
        plate(2.5, 1.7, 0.06, 0.24, SAND, [0.0, 0.0, 0.0]),
        block(0.3, 0.3, 0.7, TEAL, [-0.72, 1.0, 0.0]), block(0.3, 0.3, 0.7, TEAL, [0.72, 1.0, 0.0]),
        rod(0.06, 0.16, STEEL, [0.0, -0.05, 0.56], Z),
        rod(0.06, 0.3, STEEL, [-0.55, 0.25, -0.1], Z), rod(0.06, 0.3, STEEL, [0.55, 0.25, -0.1], Z),
        block(0.36, 0.3, 0.16, GREEN, [0.85, -0.5, -0.1]),
        block(0.4, 0.14, 0.9, DARK, [-0.95, -0.98, 0.0]), block(0.4, 0.14, 0.9, DARK, [0.95, -0.98, 0.0]),
    ];
    shell.extend(numbers);
    let mut parts = vec![
        body(shell),
        part("wheel", "Finger wheel", [0.0, -0.05, 0.62], F, vec![wheel]).by(&["hub"]).can(&[Dirty, Cracked]),
        screw("hub", 0.17, [0.0, -0.05, 0.68], F),
        part("handset", "Handset", [0.0, 1.32, 0.0], UP, vec![
            tube(&[[-1.05, -0.02, 0.0], [-0.8, 0.16, 0.0], [0.0, 0.22, 0.0], [0.8, 0.16, 0.0], [1.05, -0.02, 0.0]], 0.15, CORAL),
            cone(0.32, 0.22, 0.26, CORAL, [-1.1, -0.1, 0.0], Y), cone(0.32, 0.22, 0.26, CORAL, [1.1, -0.1, 0.0], Y),
            rod(0.26, 0.05, DARK, [-1.1, -0.24, 0.0], Y), rod(0.26, 0.05, DARK, [1.1, -0.24, 0.0], Y),
        ]).can(&[Dirty, Cracked]),
        part("gong1", "Bell", [-0.55, 0.25, -0.24], BK, gong()).fit("gong").by(&["cover"]).can(&[Dirty, Cracked]),
        part("gong2", "Bell", [0.55, 0.25, -0.24], BK, gong()).fit("gong").by(&["cover"]).can(&[Dirty, Worn]),
        part("clapper", "Clapper", [0.0, 0.05, -0.2], BK, vec![rod(0.04, 0.5, STEEL, [0.0, 0.1, 0.0], Y), ball(0.11, CORAL, [0.0, 0.34, 0.0]), rod(0.1, 0.12, DARK, [0.0, -0.12, 0.0], Z)])
            .by(&["cover"]).can(&[Worn]),
        part("coil", "Coil", [-0.2, -0.52, -0.22], BK, vec![
            rod(0.2, 0.7, 0xC4683F, O, X), rod(0.25, 0.07, DARK, [-0.38, 0.0, 0.0], X), rod(0.25, 0.07, DARK, [0.38, 0.0, 0.0], X),
        ]).by(&["cover"]).can(&[Worn, Dirty]),
        plug("wire", "Line plug", [0.85, -0.5, -0.24], BK, ([0.9, 0.55, -0.08], [0.4, -0.3, -0.3], CORAL)).by(&["cover"]),
        part("cover", "Back cover", [0.0, 0.0, -0.53], BK, vec![plate(2.46, 1.66, 0.08, 0.24, DARK, O), plate(1.2, 0.3, 0.04, 0.06, SAND, [0.0, 0.3, -0.05])]).by(&["back1", "back2"]),
    ];
    parts.extend(screws("back", 0.11, &[[-1.0, 0.0, -0.58], [1.0, 0.0, -0.58]], BK));
    Level {
        id: "telephone", name: "Rotary telephone", view: (-32.0, 18.0), size: 1.9, parts,
        faults: vec![("wire", Loose), ("coil", Worn), ("gong1", Dirty), ("handset", Cracked)],
        alive: vec![("wheel", Swing([0.0, 0.0, 1.4])), ("clapper", Swing([0.0, 0.0, 0.3])), ("handset", Bob([0.0, 0.05, 0.0]))],
        voice: Voice::Ring,
    }
}
