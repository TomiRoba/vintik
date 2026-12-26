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
        // A folded square of linen; it lies flat and is moved by its middle.
        Tool::Napkin => (vec![
            plate(0.86, 0.86, 0.05, 0.06, WHITE, [0.0, 0.0, 0.03]), plate(0.8, 0.8, 0.05, 0.08, CREAM, [0.03, -0.02, 0.08]).turned(0.0, 0.0, 4.0),
            block(0.72, 0.05, 0.02, CORAL, [0.03, 0.26, 0.11]).turned(0.0, 0.0, 4.0), block(0.72, 0.05, 0.02, CORAL, [0.04, -0.3, 0.11]).turned(0.0, 0.0, 4.0),
            blob(0.2, [1.5, 0.35, 0.4], WHITE, [0.0, 0.05, 0.1]).turned(0.0, 0.0, 35.0),
        ], 0.0),
        Tool::Oil => (vec![
            cone(0.018, 0.055, 0.62, SILVER, [0.0, 0.0, 0.32], Z), cone(0.06, 0.24, 0.26, CORAL, [0.0, 0.0, 0.74], Z), rod(0.25, 0.46, CORAL, [0.0, 0.0, 1.08], Z),
            rod(0.256, 0.16, CREAM, [0.0, 0.0, 1.08], Z), rod(0.26, 0.05, DARK, [0.0, 0.0, 1.32], Z),
        ], 1.34),
        Tool::Iron => (vec![
            cone(0.012, 0.05, 0.2, STEEL, [0.0, 0.0, 0.1], Z), rod(0.05, 0.5, BRASS, [0.0, 0.0, 0.44], Z), rod(0.13, 0.05, DARK, [0.0, 0.0, 0.72], Z),
            cone(0.09, 0.13, 0.3, TEAL, [0.0, 0.0, 0.88], Z), rod(0.13, 0.5, TEAL, [0.0, 0.0, 1.26], Z), rod(0.07, 0.14, DARK, [0.0, 0.0, 1.56], Z),
        ], 1.62),
        Tool::Pencil => (vec![
            cone(0.01, 0.03, 0.08, INK, [0.0, 0.0, 0.04], Z), cone(0.03, 0.08, 0.16, SAND, [0.0, 0.0, 0.16], Z), rod(0.084, 1.1, MUSTARD, [0.0, 0.0, 0.79], Z),
            block(0.03, 0.02, 1.09, CORAL, [0.0, 0.078, 0.79]), block(0.02, 0.03, 1.09, CORAL, [0.078, 0.0, 0.79]), block(0.02, 0.03, 1.09, CORAL, [-0.078, 0.0, 0.79]),
            rod(0.085, 0.12, SILVER, [0.0, 0.0, 1.39], Z), rod(0.08, 0.14, ROSE, [0.0, 0.0, 1.51], Z),
        ], 1.58),
    }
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
