//! What the player has earned and made: coins, things for the room, painted objects and finds.

use std::collections::{BTreeMap, BTreeSet};

/// How the player finished an object.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Look {
    /// Colour of the shell, none for the original one.
    pub paint: Option<u32>,
    /// Index of a sticker.
    pub sticker: Option<usize>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Keep {
    pub coins: u32,
    /// Ids of things bought for the room, and those of them that are in use.
    pub own: BTreeSet<String>,
    pub used: BTreeSet<String>,
    /// By the id of the object.
    pub looks: BTreeMap<String, Look>,
    /// Ids of the secrets that were found.
    pub finds: BTreeSet<String>,
}

/// Names of the lines in the saved text.
const KEYS: [&str; 5] = ["coins", "own", "used", "looks", "finds"];

impl Keep {
    /// Reads the lines written by `save`; whatever is damaged or unknown is left out.
    pub fn load<'a>(get: impl Fn(&str) -> Option<&'a str>) -> Keep {
        let set = |k: &str| get(k).unwrap_or("").split(',').filter(|s| !s.is_empty()).map(String::from).collect();
        let looks = get(KEYS[3]).unwrap_or("").split(',').filter_map(|l| {
            let mut f = l.split(':');
            let id = f.next().filter(|s| !s.is_empty())?;
            let paint = u32::from_str_radix(f.next()?, 16).ok().filter(|c| *c <= 0xFFFFFF);
            Some((id.to_string(), Look { paint, sticker: f.next()?.parse().ok() }))
        });
        Keep { coins: get(KEYS[0]).and_then(|v| v.parse().ok()).unwrap_or(0), own: set(KEYS[1]), used: set(KEYS[2]), looks: looks.collect(), finds: set(KEYS[4]) }
    }

    /// Lines of `key=value`, every one with a line end.
    pub fn save(&self) -> String {
        let join = |s: &BTreeSet<String>| s.iter().map(String::as_str).collect::<Vec<_>>().join(",");
        let looks: Vec<_> = self.looks.iter().map(|(id, l)| {
            format!("{id}:{}:{}", l.paint.map_or("-".into(), |c| format!("{c:06x}")), l.sticker.map_or("-".into(), |s| s.to_string()))
        }).collect();
        let values = [self.coins.to_string(), join(&self.own), join(&self.used), looks.join(","), join(&self.finds)];
        KEYS.iter().zip(values).map(|(k, v)| format!("{k}={v}\n")).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_comes_back() {
        let mut k = Keep { coins: 42, ..Keep::default() };
        k.own.extend(["rug".into(), "lamp".into()]);
        k.used.insert("rug".into());
        k.finds.insert("clock".into());
        k.looks.insert("tram".into(), Look { paint: Some(0x3F9490), sticker: None });
        k.looks.insert("radio".into(), Look { paint: None, sticker: Some(3) });
        let text = k.save();
        let get = |key: &str| text.lines().find_map(|l| l.strip_prefix(key)?.strip_prefix('='));
        assert_eq!(Keep::load(get), k);
        assert_eq!(Keep::load(|_| None), Keep::default());
        assert_eq!(Keep::load(|_| Some("%,:,:::")).coins, 0);
    }
}
