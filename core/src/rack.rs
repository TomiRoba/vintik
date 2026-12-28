//! What lies on the table: the tools, the dish for screws, a mug, and how everything finds its place.

use crate::kit::*;
use crate::model::Tool;
use glam::{vec2, Vec2};

/// The shape of a tool and its length. Its tip is at zero, the handle points along +Z.
pub fn tool(t: Tool) -> (Vec<Shape>, f32) {
    match t {
        Tool::Driver => {
            let mut s = vec![
                rod(0.045, 0.85, SILVER, [0.0, 0.0, 0.46], Z), block(0.1, 0.03, 0.1, STEEL, [0.0, 0.0, 0.04]),
                cone(0.07, 0.13, 0.14, DARK, [0.0, 0.0, 0.93], Z), rod(0.155, 0.62, MUSTARD, [0.0, 0.0, 1.32], Z), rod(0.17, 0.1, DARK, [0.0, 0.0, 1.05], Z),
                rod(0.165, 0.07, DARK, [0.0, 0.0, 1.62], Z), cone(0.15, 0.1, 0.08, MUSTARD, [0.0, 0.0, 1.69], Z),
            ];
            for i in 0..6 {
                let a = (i as f32 * 60.0).to_radians();
                s.push(rod(0.034, 0.44, DARK, [a.cos() * 0.145, a.sin() * 0.145, 1.33], Z));
            }
            (s, 1.73)
        }
        Tool::Glue => (vec![
            cone(0.02, 0.08, 0.3, BRASS, [0.0, 0.0, 0.16], Z), rod(0.13, 0.08, DARK, [0.0, 0.0, 0.33], Z), cone(0.13, 0.19, 0.16, CREAM, [0.0, 0.0, 0.45], Z),
            rod(0.19, 0.6, CREAM, [0.0, 0.0, 0.82], Z), rod(0.194, 0.26, MUSTARD, [0.0, 0.0, 0.8], Z), block(0.4, 0.07, 0.14, BRASS, [0.0, 0.0, 1.16]),
        ], 1.22),
        // It lies flat and is moved by its middle. The cloth itself follows what is below it, see `Cloth`.
        Tool::Napkin => (vec![], 0.0),
        Tool::Oil => (vec![
            cone(0.018, 0.055, 0.62, SILVER, [0.0, 0.0, 0.32], Z), cone(0.06, 0.24, 0.26, CORAL, [0.0, 0.0, 0.74], Z), rod(0.25, 0.46, CORAL, [0.0, 0.0, 1.08], Z),
            rod(0.256, 0.16, CREAM, [0.0, 0.0, 1.08], Z), rod(0.26, 0.05, DARK, [0.0, 0.0, 1.32], Z),
        ], 1.34),
        Tool::Iron => (vec![
            cone(0.012, 0.05, 0.2, STEEL, [0.0, 0.0, 0.1], Z), rod(0.05, 0.5, BRASS, [0.0, 0.0, 0.44], Z), rod(0.13, 0.05, DARK, [0.0, 0.0, 0.72], Z),
            cone(0.09, 0.13, 0.3, TEAL, [0.0, 0.0, 0.88], Z), rod(0.13, 0.5, TEAL, [0.0, 0.0, 1.26], Z), rod(0.07, 0.14, DARK, [0.0, 0.0, 1.56], Z),
        ], 1.62),
        Tool::Roller => (vec![
            rod(0.13, 0.4, DARK, [0.0, 0.0, 0.13], X), rod(0.05, 0.5, SILVER, [0.0, 0.0, 0.13], X), block(0.05, 0.06, 0.3, STEEL, [-0.25, 0.0, 0.25]), block(0.05, 0.06, 0.3, STEEL, [0.25, 0.0, 0.25]),
            block(0.55, 0.07, 0.06, STEEL, [0.0, 0.0, 0.4]), rod(0.05, 0.3, SILVER, [0.0, 0.0, 0.54], Z), rod(0.12, 0.62, TEAL, [0.0, 0.0, 0.98], Z), rod(0.13, 0.07, CREAM, [0.0, 0.0, 0.74], Z),
        ], 1.3),
        Tool::Tweezers => (vec![
            block(0.05, 0.11, 0.7, SILVER, [-0.07, 0.0, 0.38]).turned(0.0, -10.0, 0.0), block(0.05, 0.11, 0.7, SILVER, [0.07, 0.0, 0.38]).turned(0.0, 10.0, 0.0),
            block(0.06, 0.15, 0.62, CORAL, [-0.11, 0.0, 1.0]).turned(0.0, 6.0, 0.0), block(0.06, 0.15, 0.62, CORAL, [0.11, 0.0, 1.0]).turned(0.0, -6.0, 0.0), block(0.2, 0.15, 0.16, DARK, [0.0, 0.0, 1.32]),
        ], 1.4),
        Tool::Spool => (vec![
            rod(0.17, 0.5, 0xE08A4E, [0.0, 0.0, 0.34], Z), rod(0.25, 0.07, SAND, [0.0, 0.0, 0.06], Z), rod(0.25, 0.07, SAND, [0.0, 0.0, 0.62], Z), rod(0.07, 0.72, WALNUT, [0.0, 0.0, 0.35], Z),
        ], 0.72),
        Tool::Pencil => (vec![
            cone(0.01, 0.03, 0.08, INK, [0.0, 0.0, 0.04], Z), cone(0.03, 0.08, 0.16, SAND, [0.0, 0.0, 0.16], Z), rod(0.084, 1.1, MUSTARD, [0.0, 0.0, 0.79], Z),
            block(0.03, 0.02, 1.09, CORAL, [0.0, 0.078, 0.79]), block(0.02, 0.03, 1.09, CORAL, [0.078, 0.0, 0.79]), block(0.02, 0.03, 1.09, CORAL, [-0.078, 0.0, 0.79]),
            rod(0.085, 0.12, SILVER, [0.0, 0.0, 1.39], Z), rod(0.08, 0.14, ROSE, [0.0, 0.0, 1.51], Z),
        ], 1.58),
    }
}

/// Which mug and which colours lie on the workbench. Zero is what everybody starts with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Style {
    pub mug: usize,
    pub tools: usize,
}

impl Style {
    pub fn of(keep: &crate::keep::Keep) -> Style {
        let used = |ids: [&str; 2]| ids.iter().position(|i| keep.used.contains(*i)).map_or(0, |i| i + 1);
        Style { mug: used(["mug-dots", "mug-stripes"]), tools: used(["tools-sea", "tools-berry"]) }
    }
}

/// Better tools that were bought: with them the work goes faster.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Help {
    pub driver: bool,
    pub glue: bool,
    pub cloth: bool,
    pub oil: bool,
    pub iron: bool,
    pub crank: bool,
    pub spray: bool,
}

impl Help {
    pub fn of(keep: &crate::keep::Keep) -> Help {
        let has = |id: &str| keep.used.contains(id);
        Help { driver: has("pro-driver"), glue: has("pro-glue"), cloth: has("pro-cloth"), oil: has("pro-oil"), iron: has("pro-iron"), crank: has("pro-crank"), spray: has("pro-spray") }
    }

    /// How many times faster a fault is mended.
    pub fn speed(self, fault: crate::model::Fault) -> f32 {
        use crate::model::Fault::*;
        let better = match fault {
            Cracked | Hole => self.glue,
            Dirty => self.cloth,
            Dry => self.oil,
            Joint => self.iron,
            Slack | Unwound | Detuned => self.crank,
            Worn | Loose | Slipped => false,
        };
        if better { 1.8 } else { 1.0 }
    }

    pub fn has(self, t: Tool) -> bool {
        match t {
            Tool::Driver => self.driver,
            Tool::Glue | Tool::Roller => self.glue,
            Tool::Napkin => self.cloth,
            Tool::Oil => self.oil,
            Tool::Iron => self.iron,
            Tool::Spool | Tool::Pencil => self.crank,
            Tool::Tweezers => false,
        }
    }
}

/// A better tool looks different too. It is as long as the simple one.
pub fn better(t: Tool) -> Vec<Shape> {
    let ring = |r: f32, z: f32| rod(r, 0.07, BRASS, [0.0, 0.0, z], Z);
    match t {
        // A little electric screwdriver.
        Tool::Driver => vec![
            rod(0.045, 0.5, SILVER, [0.0, 0.0, 0.27], Z), block(0.1, 0.03, 0.1, STEEL, [0.0, 0.0, 0.04]), cone(0.07, 0.15, 0.16, STEEL, [0.0, 0.0, 0.56], Z), ring(0.19, 0.68),
            rod(0.2, 0.74, TEAL, [0.0, 0.0, 1.06], Z), rod(0.205, 0.16, DARK, [0.0, 0.0, 1.22], Z), block(0.12, 0.07, 0.2, CORAL, [0.0, 0.19, 0.92]), ball(0.035, 0x9BE08A, [0.0, 0.2, 1.36]).lit(),
            rod(0.21, 0.24, MUSTARD, [0.0, 0.0, 1.52], Z), rod(0.17, 0.08, DARK, [0.0, 0.0, 1.68], Z),
        ],
        Tool::Glue => vec![
            cone(0.02, 0.08, 0.26, BRASS, [0.0, 0.0, 0.14], Z), rod(0.1, 0.12, DARK, [0.0, 0.0, 0.32], Z), block(0.24, 0.3, 0.72, TEAL, [0.0, 0.0, 0.74]), block(0.18, 0.62, 0.22, TEAL, [0.0, -0.36, 0.92]).turned(-12.0, 0.0, 0.0),
            block(0.06, 0.2, 0.07, CORAL, [0.0, -0.24, 0.66]), rod(0.07, 0.36, CREAM, [0.0, 0.0, 1.06], Z), block(0.25, 0.08, 0.4, MUSTARD, [0.0, 0.08, 0.74]),
        ],
        Tool::Iron => {
            let mut s = tool(Tool::Iron).0;
            s.extend([ring(0.14, 1.04), ring(0.14, 1.46), block(0.1, 0.05, 0.22, DARK, [0.0, 0.125, 1.24]), ball(0.035, 0xFF8A5C, [0.0, 0.16, 1.24]).lit(), rod(0.075, 0.12, CORAL, [0.0, 0.0, 0.6], Z)]);
            s
        }
        Tool::Oil => {
            let mut s = tool(Tool::Oil).0;
            // A pump on top.
            s.extend([ring(0.262, 0.9), ring(0.262, 1.26), tube(&[[0.0, 0.2, 1.24], [0.0, 0.42, 1.2], [0.0, 0.46, 0.94]], 0.035, DARK)]);
            s
        }
        Tool::Spool | Tool::Pencil => {
            let (mut s, long) = tool(t);
            s.extend([rod(0.12, 0.08, BRASS, [0.0, 0.0, long], Z), tube(&[[0.0, 0.0, long], [0.26, 0.0, long + 0.02]], 0.035, STEEL), rod(0.05, 0.2, CORAL, [0.26, 0.0, long + 0.12], Z)]);
            s
        }
        _ => tool(t).0,
    }
}

/// Gives the tools and the dish the colours of another set.
pub fn dress(shapes: &mut [Shape], set: usize) {
    const FROM: [u32; 6] = [MUSTARD, CORAL, TEAL, CREAM, ROSE, 0xF6C6BC];
    const SETS: [[u32; 6]; 2] = [[TEAL, NAVY, SKY, WHITE, 0x6FA9BE, 0xA9D2DE], [0xB8456B, PLUM, 0xD9708C, 0xFBE3DF, 0x9A6AA6, 0xC79BCB]];
    let Some(to) = set.checked_sub(1).and_then(|i| SETS.get(i)) else { return };
    for s in shapes {
        if let Some(i) = FROM.iter().position(|c| *c == s.color) {
            s.color = to[i];
        }
    }
}

/// The mug of a style.
pub fn mug_of(style: usize) -> Vec<Shape> {
    let mut s = mug();
    let recolor = |s: &mut Vec<Shape>, body: u32, rim: u32| s.iter_mut().for_each(|s| s.color = match s.color { CREAM => body, WHITE => rim, c => c });
    match style {
        1 => {
            recolor(&mut s, CORAL, WHITE);
            for i in 0..16 {
                let a = i as f32 / 8.0 * std::f32::consts::TAU + if i > 7 { 0.39 } else { 0.0 };
                s.push(ball(0.065, WHITE, [a.cos() * 0.41, if i > 7 { 0.52 } else { 0.24 }, a.sin() * 0.41]));
            }
        }
        2 => {
            recolor(&mut s, NAVY, MUSTARD);
            for y in [0.18, 0.36, 0.54] {
                s.push(hoop(0.452, 0.4, 0.07, CREAM, [0.0, y, 0.0], Y));
            }
        }
        _ => {}
    }
    s
}

/// Radius of the dish for screws.
pub const DISH: f32 = 0.56;

pub fn dish() -> Vec<Shape> {
    vec![
        rod(DISH - 0.08, 0.05, ROSE, [0.0, 0.03, 0.0], Y), hoop(DISH - 0.02, DISH - 0.12, 0.1, ROSE, [0.0, 0.06, 0.0], Y), hoop(DISH, DISH - 0.08, 0.14, 0xF6C6BC, [0.0, 0.15, 0.0], Y),
    ]
}

pub fn mug() -> Vec<Shape> {
    vec![
        hoop(0.44, 0.36, 0.72, CREAM, [0.0, 0.37, 0.0], Y), rod(0.4, 0.06, CREAM, [0.0, 0.04, 0.0], Y), rod(0.37, 0.04, 0x8A4A32, [0.0, 0.62, 0.0], Y),
        torus(0.2, 0.055, CREAM, [-0.52, 0.36, 0.16], Z).turned(0.0, 18.0, 0.0), torus(0.4, 0.045, WHITE, [0.0, 0.73, 0.0], Y),
    ]
}

/// An open cardboard box for parts that are beyond repair. It stands on the table around the origin.
pub fn carton() -> Vec<Shape> {
    const OUT: u32 = 0xCB9E68;
    const FLAP: u32 = 0xDBB280;
    vec![
        block(1.0, 0.04, 0.76, 0x9C7146, [0.0, 0.03, 0.0]),
        block(1.0, 0.5, 0.05, OUT, [0.0, 0.26, 0.37]), block(1.0, 0.5, 0.05, OUT, [0.0, 0.26, -0.37]),
        block(0.05, 0.5, 0.74, OUT, [0.48, 0.26, 0.0]), block(0.05, 0.5, 0.74, OUT, [-0.48, 0.26, 0.0]),
        block(0.96, 0.035, 0.26, FLAP, [0.0, 0.44, 0.49]).turned(32.0, 0.0, 0.0), block(0.96, 0.035, 0.26, FLAP, [0.0, 0.57, -0.47]).turned(38.0, 0.0, 0.0),
        block(0.24, 0.035, 0.7, FLAP, [0.58, 0.46, 0.0]).turned(0.0, 0.0, -28.0), block(0.24, 0.035, 0.7, FLAP, [-0.58, 0.46, 0.0]).turned(0.0, 0.0, 28.0),
        block(0.17, 0.22, 0.02, CREAM, [0.0, 0.16, 0.396]),
    ]
}

/// A big screw, almost driven in, that throws a long shadow.
pub fn logo(metal: u32, edge: u32, slot: u32) -> Vec<Shape> {
    let turn = [-9.0, 0.0, 13.0];
    // Everything follows the axis of the leaning screw.
    let axis = logo_axis;
    let tilt = |s: Shape| s.turned(turn[0], turn[1], turn[2]);
    let mut v = vec![
        tilt(rod(0.42, 1.7, STEEL, axis(0.6), Y)),
    ];
    v.extend(logo_head(&axis, turn, metal, edge, slot));
    for i in 0..5 {
        v.push(tilt(torus(0.46, 0.085, SILVER, axis(0.08 + i as f32 * 0.29), Y)));
    }
    v
}

/// The head alone. `axis` gives points along the screw, which leans by `turn`.
pub fn logo_head(axis: &dyn Fn(f32) -> V3, turn: V3, metal: u32, edge: u32, slot: u32) -> Vec<Shape> {
    let tilt = |s: Shape| s.turned(turn[0], turn[1], turn[2]);
    let mut v = vec![
        tilt(cone(0.45, 1.12, 0.42, metal, axis(1.5), Y)),
        tilt(rod(1.2, 0.2, metal, axis(1.81), Y)),
        tilt(blob(1.12, [1.0, 0.2, 1.0], edge, axis(1.89))),
    ];
    // The slot follows the dome.
    for i in -6..=6 {
        let x = i as f32 * 0.115;
        let y = 1.89 + 0.224 * (1.0 - (x / 1.12).powi(2)).sqrt() - 0.012;
        let lean = -(x / 1.12 * 0.2 / (1.0 - (x / 1.12).powi(2)).sqrt()).atan().to_degrees();
        let (up, right, front) = (axis(1.0), leaning([1.0, 0.0, 0.0], turn), leaning([0.0, 0.0, 1.0], turn));
        let at = |side: [f32; 3]| [0, 1, 2].map(|k| up[k] * y + side[k] * x);
        v.push(block(0.15, 0.06, 0.34, slot, at(right)).turned(turn[0], turn[1], turn[2] + lean));
        v.push(block(0.34, 0.06, 0.15, slot, at(front)).turned(turn[0] - lean, turn[1], turn[2]));
    }
    v
}

/// A direction leaning like the screw.
fn leaning(v: V3, turn: V3) -> V3 {
    use glam::{EulerRot, Quat, Vec3};
    let [x, y, z] = turn.map(f32::to_radians);
    (Quat::from_euler(EulerRot::XYZ, x, y, z) * Vec3::from(v)).into()
}

/// The point at this height on the axis of the leaning screw.
fn logo_axis(y: f32) -> V3 {
    let (a, b) = (13f32.to_radians(), -9f32.to_radians());
    [-a.sin() * y, y * a.cos() * b.cos(), y * b.sin()]
}

/// Pulled out tape in loops around the origin, facing +Z.
pub fn tape() -> Vec<Shape> {
    let p: Vec<V3> = (0..=30)
        .map(|i| {
            let k = i as f32 / 30.0;
            let a = k * 15.0;
            [0.12 + k * 0.95 + a.sin() * 0.22 * k, -0.25 * k + a.cos() * 0.26 * (k * 2.0).min(1.0) - 0.1, 0.05 + (a * 0.7).sin() * 0.05]
        })
        .collect();
    vec![tube(&p, 0.022, WALNUT)]
}

/// A part of the screen: middle, half of the size.
#[derive(Clone, Copy, Debug)]
pub struct Area {
    pub mid: Vec2,
    pub half: Vec2,
}

impl Area {
    pub fn new(x0: f32, x1: f32, y0: f32, y1: f32) -> Area {
        Area { mid: vec2(x0 + x1, y0 + y1) * 0.5, half: vec2(x1 - x0, y1 - y0) * 0.5 }
    }
}

/// Puts boxes into rows, big ones first. Returns the middle of every box and whether all of them fit.
pub fn pack(boxes: &[Vec2], areas: &[Area]) -> (Vec<Vec2>, bool) {
    let mut order: Vec<usize> = (0..boxes.len()).collect();
    order.sort_by(|a, b| boxes[*b].y.total_cmp(&boxes[*a].y));
    let mut out = vec![areas.last().map_or(Vec2::ZERO, |a| a.mid); boxes.len()];
    let mut next = 0;
    for a in areas {
        let mut top = a.mid.y + a.half.y;
        while next < order.len() {
            let high = boxes[order[next]].y;
            if top - high < a.mid.y - a.half.y - 1e-4 {
                break;
            }
            let mut end = next;
            let mut wide = 0.0;
            while end < order.len() && wide + boxes[order[end]].x <= a.half.x * 2.0 + 1e-4 {
                wide += boxes[order[end]].x;
                end += 1;
            }
            if end == next {
                return (out, false);
            }
            // What is left over goes between the boxes, but a short row stays together.
            let gap = ((a.half.x * 2.0 - wide) / (end - next + 1) as f32).min(boxes[order[next]].x * 0.4);
            let mut x = a.mid.x - (wide + gap * (end - next - 1) as f32) * 0.5;
            for &i in &order[next..end] {
                out[i] = vec2(x + boxes[i].x * 0.5, top - high * 0.5);
                x += boxes[i].x + gap;
            }
            top -= high;
            next = end;
        }
    }
    (out, next == order.len())
}
