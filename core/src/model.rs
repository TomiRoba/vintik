//! What a level is made of. Plain data without any graphics.

pub type V3 = [f32; 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// Replace the part with a spare.
    Worn,
    /// Rub it clean.
    Dirty,
    /// Fill the crack with glue.
    Cracked,
    /// Put the cable back in.
    Loose,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis { X, Y, Z }

#[derive(Clone, Copy, Debug)]
pub enum Hole {
    Round { x: f32, y: f32, r: f32 },
    Rect { x: f32, y: f32, w: f32, h: f32, round: f32 },
}

#[derive(Clone, Debug)]
pub enum Form {
    Slab { w: f32, h: f32, d: f32, round: f32, bevel: f32, holes: Vec<Hole> },
    Cone { r1: f32, r2: f32, len: f32 },
    Ball { r: f32, squash: V3 },
    Torus { r: f32, t: f32 },
    Gear { r: f32, teeth: usize, d: f32 },
    Tube { points: Vec<V3>, t: f32 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Finish {
    Solid,
    /// A bulb or a screen that wakes up when the repair is finished.
    Lit,
    /// Opacity from 0 to 1.
    Glass(f32),
}

#[derive(Clone, Debug)]
pub struct Shape {
    pub form: Form,
    pub color: u32,
    pub at: V3,
    pub axis: Axis,
    /// Extra rotation in degrees.
    pub turn: V3,
    pub finish: Finish,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind { Part, Screw, Plug }

#[derive(Clone, Copy, Debug)]
pub struct Cable {
    pub from: V3,
    /// Where the loose plug hangs.
    pub rest: V3,
    pub color: u32,
}

#[derive(Clone, Debug)]
pub struct Part {
    pub id: String,
    /// English, translated through `core/lang`.
    pub name: &'static str,
    pub kind: Kind,
    pub at: V3,
    /// The direction the part comes off in.
    pub dir: V3,
    pub shape: Vec<Shape>,
    /// Parts that must come off first.
    pub held_by: Vec<String>,
    /// Parts sharing a fit are interchangeable.
    pub fit: String,
    /// The shell: never comes off.
    pub fixed: bool,
    /// Faults which free mode may give this part.
    pub can: Vec<Fault>,
    pub cable: Option<Cable>,
}

/// How a part moves once everything works.
#[derive(Clone, Copy, Debug)]
pub enum Alive {
    /// Radians per second around the axes.
    Spin(V3),
    /// Radians of swing around the axes.
    Swing(V3),
    /// Units of movement along the axes.
    Bob(V3),
    /// A fixed part that is hidden until the finale.
    Show,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Voice { Click, Tick, Bell, Song, Shutter, Arcade, Radio, MusicBox, Ring, Whirr, Chime }

#[derive(Clone, Debug)]
pub struct Level {
    pub id: &'static str,
    pub name: &'static str,
    /// Starting pitch and yaw in degrees.
    pub view: (f32, f32),
    /// Half of the largest visible dimension.
    pub size: f32,
    pub parts: Vec<Part>,
    /// Faults used in the story.
    pub faults: Vec<(&'static str, Fault)>,
    pub alive: Vec<(&'static str, Alive)>,
    pub voice: Voice,
}
