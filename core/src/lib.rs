//! Core of the game. The platform shells only pass on touches, provide an
//! OpenGL ES 2.0 context, play samples and store the save text.

pub mod acting;
pub mod app;
pub mod audio;
pub mod bench;
pub mod canvas;
pub mod coat;
pub mod cat;
pub mod faces;
pub mod ear;
pub mod gfx;
pub mod gifts;
pub mod hands;
pub mod intro;
pub mod keep;
pub mod kit;
pub mod lang;
pub mod levels;
pub mod mesh;
pub mod model;
pub mod note;
pub mod paint;
pub mod rack;
pub mod people;
pub mod places;
pub mod repair;
pub mod road;
pub mod room;
pub mod scene;
pub mod season;
pub mod secrets;
pub mod stop;
pub mod story;
pub mod theme;

pub use glam;
pub use glow;
