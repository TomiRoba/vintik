use crate::kit::*;

const SKIN: u32 = 0xF2C9A8;

pub fn level() -> Level {
    let epaulette = || {
        let mut v = vec![block(0.46, 0.1, 0.5, BRASS, O)];
        for i in 0..5 {
            v.push(rod(0.04, 0.16, MUSTARD, [-0.17 + i as f32 * 0.085, -0.08, 0.26], Y));
        }
        v
    };
    let arm = |s: f32| vec![
        rod(0.17, 0.78, RED, [0.0, -0.3, 0.0], Y), ball(0.18, RED, [0.0, 0.1, 0.0]), rod(0.185, 0.14, WHITE, [0.0, -0.68, 0.0], Y), rod(0.19, 0.04, BRASS, [0.0, -0.59, 0.0], Y),
        ball(0.15, SKIN, [s * 0.01, -0.84, 0.0]),
    ];
    let boot = || vec![rod(0.2, 0.5, INK, [0.0, 0.08, 0.0], Y), blob(0.22, [1.0, 0.62, 1.5], INK, [0.0, -0.1, 0.12]), rod(0.21, 0.06, BRASS, [0.0, 0.3, 0.0], Y)];
    let mut parts = vec![
        body(vec![
            frame(1.24, 1.4, 0.72, 0.14, 0.11, RED, [0.0, 0.0, 0.0]), plate(1.1, 1.26, 0.06, 0.08, WALNUT, O),
            rod(0.2, 0.7, WHITE, [-0.29, -0.98, 0.0], Y), rod(0.2, 0.7, WHITE, [0.29, -0.98, 0.0], Y),
            rod(0.44, 0.86, SKIN, [0.0, 1.13, 0.0], Y), rod(0.3, 0.12, BRASS, [0.0, 0.72, 0.0], Y),
            // White hair at the sides and at the back.
            blob(0.2, [0.75, 1.9, 1.25], WHITE, [-0.42, 1.1, -0.06]), blob(0.2, [0.75, 1.9, 1.25], WHITE, [0.42, 1.1, -0.06]), blob(0.3, [1.2, 1.35, 0.6], WHITE, [0.0, 1.1, -0.36]),
            ball(0.075, WHITE, [-0.16, 1.32, 0.385]), ball(0.075, WHITE, [0.16, 1.32, 0.385]), ball(0.042, NAVY, [-0.16, 1.315, 0.435]), ball(0.042, NAVY, [0.16, 1.315, 0.435]),
            block(0.18, 0.05, 0.06, WALNUT, [-0.17, 1.44, 0.4]).turned(0.0, 0.0, -10.0), block(0.18, 0.05, 0.06, WALNUT, [0.17, 1.44, 0.4]).turned(0.0, 0.0, 10.0),
            ball(0.06, ROSE, [-0.27, 1.18, 0.33]), ball(0.06, ROSE, [0.27, 1.18, 0.33]),
        ]),
        part("spring", "Mainspring", [-0.26, 0.24, 0.12], F, coil(0.25, 0.12, BRASS)).by(&["bridge"]).can(&[Worn, Dry]),
        part("wheel1", "Gear", [0.24, 0.26, 0.11], F, cog(0.25, BRASS)).by(&["bridge"]).can(&[Worn, Dry]),
        part("wheel2", "Small gear", [0.27, -0.2, 0.11], F, cog(0.17, TEAL)).by(&["coat"]).can(&[Worn, Dry]),
        part("cam", "Cam", [-0.22, -0.24, 0.11], F, vec![blob(0.2, [1.25, 0.8, 0.4], CORAL, O), rod(0.07, 0.2, STEEL, O, Z)]).by(&["coat"]).can(&[Worn, Cracked]),
        part("bridge", "Bridge", [0.0, 0.25, 0.27], F, vec![plate(0.96, 0.2, 0.05, 0.1, SILVER, O), rod(0.05, 0.07, RED, [-0.24, 0.0, 0.02], Z), rod(0.05, 0.07, RED, [0.22, 0.0, 0.02], Z)])
            .by(&["bridge1", "bridge2"]).can(&[Cracked]),
        part("coat", "Coat", [0.0, 0.0, 0.39], F, vec![
            plate(1.18, 1.34, 0.09, 0.13, RED, O), plate(0.34, 1.0, 0.04, 0.06, WHITE, [0.0, 0.1, 0.05]),
            block(0.6, 0.05, 0.03, BRASS, [0.0, 0.46, 0.06]), block(0.6, 0.05, 0.03, BRASS, [0.0, 0.2, 0.06]), block(0.6, 0.05, 0.03, BRASS, [0.0, -0.06, 0.06]),
        ]).by(&["belt", "coat1", "coat2", "coat3", "coat4"]).can(&[Cracked, Worn]),
        part("belt", "Belt", [0.0, -0.4, 0.47], F, vec![block(1.2, 0.17, 0.07, INK, O), block(0.3, 0.23, 0.05, BRASS, [0.0, 0.0, 0.04]), block(0.16, 0.1, 0.06, INK, [0.0, 0.0, 0.045])]).can(&[Worn]),
        part("jaw", "Jaw", [0.0, 0.93, 0.42], F, vec![block(0.36, 0.2, 0.16, SKIN, O), block(0.3, 0.06, 0.04, WHITE, [0.0, 0.07, 0.08])]).by(&["beard", "moustache"]).can(&[Worn, Dry]),
        part("beard", "Beard", [0.0, 0.76, 0.5], F, vec![blob(0.2, [1.0, 1.3, 0.5], WHITE, [0.0, 0.0, 0.0]), blob(0.13, [0.8, 1.2, 0.5], WHITE, [-0.14, 0.04, 0.0]), blob(0.13, [0.8, 1.2, 0.5], WHITE, [0.14, 0.04, 0.0])])
            .can(&[Worn]),
        part("moustache", "Moustache", [0.0, 1.09, 0.48], F, vec![
            blob(0.14, [1.5, 0.55, 0.5], WHITE, [-0.15, 0.0, 0.0]).turned(0.0, 0.0, 14.0), blob(0.14, [1.5, 0.55, 0.5], WHITE, [0.15, 0.0, 0.0]).turned(0.0, 0.0, -14.0), ball(0.075, ROSE, [0.0, 0.09, 0.02]),
        ]).can(&[Worn, Cracked]),
        part("hat", "Tall hat", [0.0, 1.88, 0.0], UP, vec![
            rod(0.47, 0.66, NAVY, O, Y), rod(0.49, 0.08, BRASS, [0.0, -0.29, 0.0], Y), rod(0.49, 0.06, BRASS, [0.0, 0.32, 0.0], Y), blob(0.28, [1.0, 0.18, 0.8], INK, [0.0, -0.33, 0.36]),
        ]).by(&["badge", "hat1", "hat2"]).can(&[Cracked]),
        part("badge", "Brass badge", [0.0, 1.9, 0.48], F, vec![rod(0.16, 0.06, BRASS, O, Z), block(0.24, 0.05, 0.04, WHITE, [0.0, 0.0, 0.03]), block(0.05, 0.24, 0.04, WHITE, [0.0, 0.0, 0.03])]).can(&[Worn]),
        part("plume", "Feather", [0.0, 2.34, 0.06], UP, vec![rod(0.05, 0.14, BRASS, [0.0, -0.08, 0.0], Y), blob(0.15, [0.8, 1.7, 0.8], CORAL, [0.0, 0.16, 0.0])]).can(&[Worn]),
        part("arm1", "Arm", [-0.8, 0.44, 0.0], F, arm(-1.0)).fit("arm").by(&["shoulder1", "ep1"]).can(&[Cracked, Worn]),
        part("arm2", "Arm", [0.8, 0.44, 0.0], F, arm(1.0)).fit("arm").by(&["shoulder2", "ep2"]).can(&[Cracked, Worn]),
        part("ep1", "Epaulette", [-0.72, 0.74, 0.0], UP, epaulette()).fit("epaulette").can(&[Worn]),
        part("ep2", "Epaulette", [0.72, 0.74, 0.0], UP, epaulette()).fit("epaulette").can(&[Worn]),
        part("back", "Back cover", [0.0, 0.0, -0.39], BK, vec![plate(1.18, 1.34, 0.08, 0.13, RED, O), block(0.05, 1.1, 0.03, BRASS, [-0.36, 0.0, -0.04]), block(0.05, 1.1, 0.03, BRASS, [0.36, 0.0, -0.04])])
            .by(&["lever", "back1", "back2"]).can(&[Cracked]),
        part("lever", "Lever", [0.0, 0.2, -0.56], BK, vec![block(0.2, 1.5, 0.12, WOOD, [0.0, -0.1, 0.0]), ball(0.13, MUSTARD, [0.0, -0.86, 0.0]), rod(0.07, 0.2, STEEL, [0.0, 0.4, 0.08], Z)]).by(&["lever1"]).can(&[Worn, Cracked]),
        part("rod", "Jaw rod", [0.22, 0.05, -0.16], BK, vec![rod(0.06, 0.9, STEEL, O, Y), ball(0.09, BRASS, [0.0, 0.42, 0.0]), ball(0.09, BRASS, [0.0, -0.42, 0.0])]).by(&["back"]).can(&[Worn, Dry]),
        part("coil", "Spring", [-0.22, 0.05, -0.16], BK, (0..7).map(|i| torus(0.12, 0.03, STEEL, [0.0, i as f32 * 0.11 - 0.33, 0.0], Y)).collect()).by(&["back"]).can(&[Worn, Dry]),
        part("boot1", "Boot", [-0.29, -1.4, 0.0], DN, boot()).fit("boot").by(&["base"]).can(&[Worn, Cracked]),
        part("boot2", "Boot", [0.29, -1.4, 0.0], DN, boot()).fit("boot").by(&["base"]).can(&[Worn, Cracked]),
        part("base", "Wooden base", [0.0, -1.72, 0.1], DN, vec![block(1.5, 0.2, 1.2, TEAL, O), block(1.36, 0.06, 1.06, WHITE, [0.0, 0.1, 0.0])]).by(&["base1", "base2"]).can(&[Cracked]),
    ];
    parts.extend(inner("bridge", 0.06, &[[-0.41, 0.25, 0.31], [0.41, 0.25, 0.31]], F, &["coat"]));
    parts.extend(screws("coat", 0.075, &[[-0.44, 0.52, 0.46], [0.44, 0.52, 0.46], [0.44, -0.6, 0.46], [-0.44, -0.6, 0.46]], F));
    parts.extend(screws("hat", 0.07, &[[-0.3, 2.22, 0.0], [0.3, 2.22, 0.0]], UP));
    parts.push(screw("shoulder1", 0.08, [-0.98, 0.52, 0.0], LT));
    parts.push(screw("shoulder2", 0.08, [0.98, 0.52, 0.0], RT));
    parts.push(screw("lever1", 0.07, [0.0, 0.66, -0.63], BK));
    parts.push(screw("back1", 0.075, [-0.48, 0.5, -0.45], BK));
    parts.push(screw("back2", 0.075, [0.48, -0.5, -0.45], BK));
    parts.extend(screws("base", 0.09, &[[-0.55, -1.83, 0.1], [0.55, -1.83, 0.1]], DN));
    Level {
        id: "nutcracker", name: "Nutcracker", place: (Surface::Planks, 1), view: (-34.0, 16.0), size: 2.3, parts,
        faults: vec![("spring", Worn), ("wheel1", Dry), ("cam", Worn), ("coat", Cracked), ("jaw", Worn), ("arm1", Cracked), ("hat", Cracked), ("boot2", Worn), ("lever", Worn), ("rod", Dry), ("ep1", Worn), ("plume", Worn)],
        alive: vec![
            ("jaw", Bob([0.0, -0.07, 0.0])), ("beard", Bob([0.0, -0.07, 0.0])), ("lever", Swing([0.12, 0.0, 0.0])), ("arm1", Swing([0.35, 0.0, 0.0])), ("arm2", Swing([-0.35, 0.0, 0.0])),
            ("plume", Swing([0.0, 0.0, 0.1])), (WHOLE, Swing([0.0, 0.0, 0.02])),
        ],
        voice: Voice::Tick,
    }
}
