//! Building blocks for levels.
//!
//! Objects face +Z and up is +Y. A typical object is two to three units wide.
#![allow(clippy::upper_case_acronyms)]

pub use crate::model::{Alive, Alive::*, Axis::*, Fault, Fault::*, Level, Part, Shape, Voice, V3, WHOLE};
pub use crate::theme::Surface;
use crate::model::{Axis, Cable, Finish, Form, Hole as Opening, Kind};

pub const F: V3 = [0.0, 0.0, 1.0];
pub const BK: V3 = [0.0, 0.0, -1.0];
pub const UP: V3 = [0.0, 1.0, 0.0];
pub const DN: V3 = [0.0, -1.0, 0.0];
pub const LT: V3 = [-1.0, 0.0, 0.0];
pub const RT: V3 = [1.0, 0.0, 0.0];
pub const O: V3 = [0.0; 3];

pub const CREAM: u32 = 0xF6E7C8;
pub const SAND: u32 = 0xDCBF8F;
pub const CORAL: u32 = 0xE2725B;
pub const RED: u32 = 0xC9483F;
pub const MUSTARD: u32 = 0xE8AE3F;
pub const BRASS: u32 = 0xD0A04C;
pub const TEAL: u32 = 0x3F9490;
pub const MINT: u32 = 0x9FD0B8;
pub const NAVY: u32 = 0x3B4D78;
pub const SKY: u32 = 0x8FBFD6;
pub const PLUM: u32 = 0x74507A;
pub const ROSE: u32 = 0xEBA99B;
pub const STEEL: u32 = 0xA9B8BD;
pub const SILVER: u32 = 0xD5DCDA;
pub const DARK: u32 = 0x40394A;
pub const INK: u32 = 0x2B2833;
pub const WOOD: u32 = 0xB0714C;
pub const WALNUT: u32 = 0x7D4C38;
pub const GREEN: u32 = 0x5C9A62;
pub const WHITE: u32 = 0xFFF8EA;

fn shape(form: Form, color: u32, at: V3, axis: Axis) -> Shape {
    Shape { form, color, at, axis, turn: O, finish: Finish::Solid }
}

/// Rounded block, width, height and depth.
pub fn block(w: f32, h: f32, d: f32, color: u32, at: V3) -> Shape {
    let m = w.min(h).min(d);
    shape(Form::Slab { w, h, d, round: m * 0.22, bevel: m * 0.16, holes: vec![] }, color, at, Z)
}

/// Disc or rod along an axis.
pub fn rod(r: f32, len: f32, color: u32, at: V3, axis: Axis) -> Shape {
    let bevel = (len * 0.22).min(r * 0.2).min(0.06);
    shape(Form::Slab { w: r * 2.0, h: r * 2.0, d: len, round: r, bevel, holes: vec![] }, color, at, axis)
}

/// `r1` is the radius on the negative side of the axis, `r2` on the positive one.
pub fn cone(r1: f32, r2: f32, len: f32, color: u32, at: V3, axis: Axis) -> Shape {
    shape(Form::Cone { r1, r2, len }, color, at, axis)
}

pub fn ball(r: f32, color: u32, at: V3) -> Shape {
    shape(Form::Ball { r, squash: [1.0; 3] }, color, at, Z)
}

pub fn blob(r: f32, squash: V3, color: u32, at: V3) -> Shape {
    shape(Form::Ball { r, squash }, color, at, Z)
}

pub fn torus(r: f32, t: f32, color: u32, at: V3, axis: Axis) -> Shape {
    shape(Form::Torus { r, t }, color, at, axis)
}

/// Flat plate with rounded corners.
pub fn plate(w: f32, h: f32, d: f32, round: f32, color: u32, at: V3) -> Shape {
    shape(Form::Slab { w, h, d, round, bevel: (d * 0.22).min(0.05), holes: vec![] }, color, at, Z)
}

/// Rounded box without front and back, `t` is the thickness of the walls.
pub fn frame(w: f32, h: f32, d: f32, round: f32, t: f32, color: u32, at: V3) -> Shape {
    // The hole follows the outer corners, so the wall is equally thick everywhere.
    let hole = Opening::Rect { x: 0.0, y: 0.0, w: w - 2.0 * t, h: h - 2.0 * t, round: (round - t).max(0.02) };
    shape(Form::Slab { w, h, d, round, bevel: (d * 0.22).min(t * 0.3), holes: vec![hole] }, color, at, Z)
}

/// Round frame with an outer and an inner radius.
pub fn hoop(r1: f32, r0: f32, d: f32, color: u32, at: V3, axis: Axis) -> Shape {
    let mut s = plate(r1 * 2.0, r1 * 2.0, d, r1, color, at).drill(0.0, 0.0, r0);
    s.axis = axis;
    s
}

pub fn gear(r: f32, teeth: usize, d: f32, color: u32, at: V3, axis: Axis) -> Shape {
    shape(Form::Gear { r, teeth, d }, color, at, axis)
}

pub fn tube(points: &[V3], t: f32, color: u32) -> Shape {
    shape(Form::Tube { points: points.to_vec(), t }, color, O, Z)
}

/// Any flat outline, counter clockwise.
pub fn outline(points: Vec<glam::Vec2>, d: f32, color: u32, at: V3) -> Shape {
    shape(Form::Outline { points: points.into_iter().map(Into::into).collect(), d }, color, at, Z)
}

impl Shape {
    pub fn turned(mut self, x: f32, y: f32, z: f32) -> Shape {
        self.turn = [x, y, z];
        self
    }
    pub fn lit(mut self) -> Shape {
        self.finish = Finish::Lit;
        self
    }
    pub fn glass(mut self, opacity: f32) -> Shape {
        self.finish = Finish::Glass(opacity);
        self
    }
    pub fn along(mut self, axis: Axis) -> Shape {
        self.axis = axis;
        self
    }
    /// Rectangular hole through a plate.
    pub fn cut(mut self, x: f32, y: f32, w: f32, h: f32) -> Shape {
        if let Form::Slab { holes, .. } = &mut self.form {
            holes.push(Opening::Rect { x, y, w, h, round: w.min(h) * 0.12 });
        }
        self
    }
    /// Round hole through a plate.
    pub fn drill(mut self, x: f32, y: f32, r: f32) -> Shape {
        if let Form::Slab { holes, .. } = &mut self.form {
            holes.push(Opening::Round { x, y, r });
        }
        self
    }
}

/// The shell of the object: never comes off, but may be dirty or cracked.
pub fn body(shape: Vec<Shape>) -> Part {
    let mut p = part("body", "Body", O, F, shape);
    p.fixed = true;
    p
}

pub fn part(id: &str, name: &'static str, at: V3, dir: V3, shape: Vec<Shape>) -> Part {
    Part {
        id: id.into(), name, kind: Kind::Part, at, dir, shape, held_by: vec![], fit: id.into(), fixed: false, can: vec![], cable: None,
    }
}

pub fn screw(id: &str, r: f32, at: V3, dir: V3) -> Part {
    let mut p = part(id, "Screw", at, dir, vec![
        rod(r, r * 0.6, SILVER, [0.0, 0.0, r * 0.3], Z),
        rod(r * 0.5, r * 2.4, STEEL, [0.0, 0.0, -r * 1.2], Z),
        block(r * 1.4, r * 0.32, r * 0.12, DARK, [0.0, 0.0, r * 0.6]),
        block(r * 0.32, r * 1.4, r * 0.12, DARK, [0.0, 0.0, r * 0.6]),
    ]);
    p.kind = Kind::Screw;
    p.fit = format!("screw{r}");
    p
}

/// Several equal screws named `prefix1`, `prefix2` and so on.
pub fn screws(prefix: &str, r: f32, at: &[V3], dir: V3) -> Vec<Part> {
    at.iter().enumerate().map(|(i, p)| screw(&format!("{prefix}{}", i + 1), r, *p, dir)).collect()
}

/// Screws below other parts.
pub fn inner(prefix: &str, r: f32, at: &[V3], dir: V3, by: &[&str]) -> Vec<Part> {
    screws(prefix, r, at, dir).into_iter().map(|s| s.by(by)).collect()
}

/// Four corners of a rectangle, for screws.
pub fn corners(x: f32, y: f32, z: f32) -> [V3; 4] {
    [[-x, y, z], [x, y, z], [x, -y, z], [-x, -y, z]]
}

pub fn plug(id: &str, name: &'static str, at: V3, dir: V3, cable: (V3, V3, u32)) -> Part {
    let mut p = part(id, name, at, dir, vec![
        block(0.34, 0.24, 0.2, WHITE, [0.0, 0.0, 0.05]),
        block(0.22, 0.12, 0.12, BRASS, [0.0, 0.0, -0.08]),
    ]);
    p.kind = Kind::Plug;
    p.can = vec![Loose];
    p.cable = Some(Cable { from: cable.0, rest: cable.1, color: cable.2 });
    p
}

impl Part {
    /// Names of parts that must come off first.
    pub fn by(mut self, ids: &[&str]) -> Part {
        self.held_by = ids.iter().map(|s| s.to_string()).collect();
        self
    }
    pub fn can(mut self, f: &[Fault]) -> Part {
        self.can = f.to_vec();
        self
    }
    pub fn fit(mut self, f: &str) -> Part {
        self.fit = f.into();
        self
    }
    /// Never comes off.
    pub fn fixed(mut self) -> Part {
        self.fixed = true;
        self
    }
    pub fn named(mut self, name: &'static str) -> Part {
        self.name = name;
        self
    }
}

/// A toothed wheel with a hub.
pub fn cog(r: f32, color: u32) -> Vec<Shape> {
    vec![
        gear(r, ((r * 30.0) as usize).max(8), 0.1, color, O, Z),
        rod(r * 0.34, 0.18, DARK, O, Z),
        rod(r * 0.16, 0.25, SILVER, O, Z),
    ]
}

/// A green board with parts on it, seen from the side `s` of Z (1 or -1).
pub fn board(w: f32, h: f32, s: f32) -> Vec<Shape> {
    let z = |d: f32| s * (0.03 + d * 0.5);
    vec![
        plate(w, h, 0.06, 0.05, GREEN, O),
        block(h * 0.42, h * 0.42, 0.08, INK, [w * 0.02, h * 0.05, z(0.08)]),
        rod(h * 0.13, 0.16, SKY, [-w * 0.22, h * 0.2, z(0.16)], Z),
        rod(h * 0.13, 0.16, CORAL, [-w * 0.22, -h * 0.18, z(0.16)], Z),
        block(w * 0.13, h * 0.12, 0.07, BRASS, [w * 0.26, h * 0.24, z(0.07)]),
        block(w * 0.13, h * 0.12, 0.07, SAND, [w * 0.26, -h * 0.02, z(0.07)]),
        block(w * 0.13, h * 0.12, 0.07, BRASS, [w * 0.26, -h * 0.26, z(0.07)]),
    ]
}

/// A glass fuse along the X axis.
pub fn fuse(len: f32, r: f32) -> Vec<Shape> {
    vec![
        rod(r * 0.35, len * 0.6, CORAL, O, X), rod(r * 0.9, len * 0.6, SKY, O, X).glass(0.45),
        rod(r, len * 0.24, SILVER, [-len * 0.38, 0.0, 0.0], X), rod(r, len * 0.24, SILVER, [len * 0.38, 0.0, 0.0], X),
    ]
}

/// A little electric motor along the X axis.
pub fn motor(r: f32, len: f32, color: u32) -> Vec<Shape> {
    vec![
        rod(r, len, color, O, X), rod(r * 1.08, len * 0.18, BRASS, [len * 0.2, 0.0, 0.0], X), rod(r * 0.6, len * 1.14, DARK, O, X), rod(r * 0.24, len * 1.5, SILVER, O, X),
    ]
}

/// A flat spring wound in circles.
pub fn coil(r: f32, d: f32, hub: u32) -> Vec<Shape> {
    vec![hoop(r, r * 0.86, d, STEEL, O, Z), hoop(r * 0.7, r * 0.57, d, STEEL, O, Z), hoop(r * 0.44, r * 0.33, d, STEEL, O, Z), rod(r * 0.2, d * 1.2, hub, O, Z)]
}

/// A battery along the X axis.
pub fn battery(len: f32, r: f32) -> Vec<Shape> {
    vec![
        rod(r, len * 0.7, TEAL, [-len * 0.15, 0.0, 0.0], X),
        rod(r, len * 0.28, BRASS, [len * 0.34, 0.0, 0.0], X),
        rod(r * 0.4, 0.08, SILVER, [len * 0.5, 0.0, 0.0], X),
    ]
}
