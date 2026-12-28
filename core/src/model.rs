//! What a level is made of. Plain data without any graphics.

use crate::theme::Surface;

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
    /// Give it a few drops of oil.
    Dry,
    /// Solder the broken joints.
    Joint,
    /// Wind the loose tape back up.
    Slack,
    /// Roll a patch flat over the hole.
    Hole,
    /// Pull the end of the spring back to its hook.
    Slipped,
    /// Wind the wire around the coil again.
    Unwound,
    /// Turn the knob until the station is clear; the last thing to do.
    Detuned,
}

impl Fault {
    pub const ALL: [Fault; 11] = [Fault::Worn, Fault::Dirty, Fault::Cracked, Fault::Loose, Fault::Dry, Fault::Joint, Fault::Slack, Fault::Hole, Fault::Slipped, Fault::Unwound, Fault::Detuned];

    /// The fault with this name in a saved text.
    pub fn named(name: &str) -> Option<Fault> {
        Fault::ALL.into_iter().find(|f| format!("{f:?}") == name)
    }

    /// Number of places to work on.
    pub fn spots(self) -> usize {
        match self {
            Fault::Worn | Fault::Loose => 0,
            Fault::Cracked => 6,
            Fault::Dirty => 5,
            Fault::Dry => 3,
            Fault::Joint => 4,
            Fault::Hole => 5,
            Fault::Slack | Fault::Slipped | Fault::Unwound | Fault::Detuned => 1,
        }
    }

    /// Seconds to hold the tool on each place; the others are rubbed or traced.
    pub fn hold(self) -> Option<f32> {
        match self {
            Fault::Dry => Some(0.7),
            Fault::Joint => Some(1.0),
            Fault::Slack => Some(3.4),
            Fault::Unwound => Some(3.4),
            Fault::Detuned => Some(3.0),
            _ => None,
        }
    }

    pub fn tool(self) -> Option<Tool> {
        match self {
            Fault::Worn | Fault::Loose | Fault::Detuned => None,
            Fault::Cracked => Some(Tool::Glue),
            Fault::Dirty => Some(Tool::Napkin),
            Fault::Dry => Some(Tool::Oil),
            Fault::Joint => Some(Tool::Iron),
            Fault::Slack => Some(Tool::Pencil),
            Fault::Hole => Some(Tool::Roller),
            Fault::Slipped => Some(Tool::Tweezers),
            Fault::Unwound => Some(Tool::Spool),
        }
    }
}

/// What lies beside the object and is taken up when it is needed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool { Driver, Glue, Napkin, Oil, Iron, Pencil, Roller, Tweezers, Spool }

impl Tool {
    pub fn name(self) -> &'static str {
        match self {
            Tool::Driver => "Screwdriver",
            Tool::Glue => "Golden glue",
            Tool::Napkin => "Napkin",
            Tool::Oil => "Oil can",
            Tool::Iron => "Soldering iron",
            Tool::Pencil => "Pencil",
            Tool::Roller => "Patch roller",
            Tool::Tweezers => "Tweezers",
            Tool::Spool => "Copper wire",
        }
    }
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
    /// Counter clockwise outline, cut from a sheet of this thickness.
    Outline { points: Vec<[f32; 2]>, d: f32 },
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

/// Stands for the whole object in `Level::alive`.
pub const WHOLE: &str = "*";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Voice { Click, Tick, Bell, Song, Shutter, Arcade, Radio, MusicBox, Ring, Whirr, Chime }

#[derive(Clone, Debug)]
pub struct Level {
    /// The table it lies on and the mood of the light, an index of `THEMES`.
    pub place: (Surface, usize),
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
