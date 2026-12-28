//! All objects of the game. To add one, copy a file, list it here and run `cargo test`.

use crate::model::Level;

macro_rules! levels {
    ($($name:ident),* $(,)?) => {
        $(mod $name;)*
        /// Every object, in the order of the workshop shelf.
        pub const ALL: &[fn() -> Level] = &[$($name::level),*];
    };
}

levels! {
    lantern, clock, player, tram, camera, console, radio, musicbox, watch, phone, telephone, projector, headlamp, stove, wheel, snowglobe, nutcracker,
}

pub fn count() -> usize {
    ALL.len()
}

pub fn index(id: &str) -> Option<usize> {
    ALL.iter().position(|l| l().id == id)
}
