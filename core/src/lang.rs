//! Translations. English is written in the code, `lang/*.txt` holds the others
//! as lines of `English = translation`.

use std::collections::HashMap;

pub struct Language {
    pub code: &'static str,
    pub name: &'static str,
    file: &'static str,
}

/// To add a language, translate a copy of `ru.txt` and list it here. The bundled
/// fonts cover Latin and Cyrillic letters.
pub const LANGUAGES: &[Language] = &[
    Language { code: "en", name: "English", file: "" },
    Language { code: "ru", name: "Русский", file: include_str!("../lang/ru.txt") },
];

#[derive(Default)]
pub struct Lang {
    map: HashMap<&'static str, &'static str>,
    pub index: usize,
}

impl Lang {
    pub fn new(index: usize) -> Lang {
        let file = LANGUAGES[index].file;
        let map = file.lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split_once(" = ")).map(|(a, b)| (a.trim(), b.trim())).collect();
        Lang { map, index }
    }

    pub fn find(code: &str) -> usize {
        LANGUAGES.iter().position(|l| code.starts_with(l.code)).unwrap_or(0)
    }

    pub fn has(&self, text: &str) -> bool {
        self.map.contains_key(text)
    }

    pub fn t<'a>(&self, text: &'a str) -> &'a str {
        self.map.get(text).copied().unwrap_or(text)
    }

    /// Translates and fills in `{}`, which is translated as well.
    pub fn with(&self, text: &str, value: &str) -> String {
        self.t(text).replacen("{}", self.t(value), 1)
    }
}
