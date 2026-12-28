//! The note that says what has to be done, with ticks for what is done already.

use crate::canvas::{rect, Canvas, Face, Rect};
use crate::lang::Lang;
use crate::model::Fault;
use crate::repair::Repair;
use glam::vec2;

/// In the order in which they are written down.
const KINDS: [(Fault, &str); 11] = [
    (Fault::Worn, "Replace"), (Fault::Cracked, "Glue"), (Fault::Joint, "Solder"), (Fault::Dry, "Oil"), (Fault::Loose, "Plug in"), (Fault::Slack, "Wind up"),
    (Fault::Unwound, "Wind anew"), (Fault::Hole, "Patch"), (Fault::Slipped, "Hook in"), (Fault::Detuned, "Tune"), (Fault::Dirty, "Clean"),
];
/// Every text of this module, so that tests can look for missing translations.
pub const TEXTS: &[&str] = &[
    "What to do", "Find by ear", KINDS[0].1, KINDS[1].1, KINDS[2].1, KINDS[3].1, KINDS[4].1, KINDS[5].1, KINDS[6].1, KINDS[7].1, KINDS[8].1, KINDS[9].1, KINDS[10].1,
];

#[derive(Debug, PartialEq)]
pub struct Task {
    pub verb: &'static str,
    /// Names of the parts, in the language of the player.
    pub parts: String,
    pub done: bool,
}

/// Same names are counted, and only the first letter is a capital one.
fn list(names: &[&str]) -> String {
    let mut seen: Vec<(&str, usize)> = vec![];
    for n in names {
        match seen.iter_mut().find(|s| s.0 == *n) {
            Some(s) => s.1 += 1,
            None => seen.push((n, 1)),
        }
    }
    seen.iter().map(|(n, k)| if *k > 1 { format!("{} ×{k}", n.to_lowercase()) } else { n.to_lowercase() }).collect::<Vec<_>>().join(", ")
}

/// What to do about a fault.
pub fn verb(f: Fault) -> &'static str {
    KINDS.iter().find(|k| k.0 == f).map_or("", |k| k.1)
}

/// Only what is `known` is written down, the rest has to be found first.
pub fn tasks(r: &Repair, faults: &[(String, Fault)], known: &[bool], lang: &Lang) -> Vec<Task> {
    let is_known = |i: usize| known.get(i).copied().unwrap_or(true);
    let hidden = (0..faults.len()).filter(|i| !is_known(*i)).count();
    let search = (hidden > 0).then(|| Task { verb: "Find by ear", parts: hidden.to_string(), done: false });
    KINDS.iter().filter_map(|(kind, verb)| {
        let slots: Vec<usize> = faults.iter().enumerate().filter(|(i, f)| f.1 == *kind && is_known(*i)).filter_map(|(_, f)| r.level.parts.iter().position(|p| p.id == f.0)).collect();
        let names: Vec<&str> = slots.iter().map(|&s| lang.t(r.part(s).name)).collect();
        let done = slots.iter().all(|&s| match kind {
            Fault::Worn | Fault::Loose => r.good(s),
            _ => r.items.iter().any(|i| i.part == s && i.flaw == Some(*kind) && i.clean()),
        });
        (!slots.is_empty()).then(|| Task { verb, parts: list(&names), done })
    }).chain(search).collect()
}

const TEXT: f32 = 15.0;
const GAP: f32 = 9.0;

fn lines(c: &Canvas, width: f32, t: &Task, lang: &Lang) -> Vec<String> {
    c.wrap(Face::Body, TEXT, width - 34.0, &if t.parts.is_empty() { lang.t(t.verb).to_string() } else { format!("{}: {}", lang.t(t.verb), t.parts) })
}

/// Height of the note for this width, without room for buttons.
pub fn height(c: &Canvas, width: f32, all: &[Task], lang: &Lang) -> f32 {
    72.0 + all.iter().map(|t| lines(c, width - 44.0, t, lang).len() as f32 * TEXT * 1.32 + GAP).sum::<f32>()
}

/// `since` are the seconds since it appeared: the lines come one after another.
pub fn draw(c: &mut Canvas, r: Rect, title: &str, all: &[Task], lang: &Lang, accent: u32, since: f32) {
    c.shadow(r, 10.0, 16.0, 0.3);
    c.rrect(r, 10.0, c.look.paper, 1.0);
    // A strip of tape holds it.
    c.rrect(rect(r.center().x - 38.0, r.y - 10.0, 76.0, 22.0), 2.0, accent, 0.55);
    let old = c.alpha;
    c.text(Face::Bold, 12.5, r.x + 22.0, r.y + 28.0, 0.0, lang.t("What to do"), c.look.soft, 1.0);
    let size = c.fit(Face::Heading, 23.0, r.w - 44.0, title);
    c.text(Face::Heading, size, r.x + 22.0, r.y + 53.0, 0.0, title, c.look.ink, 1.0);
    let mut y = r.y + 72.0;
    for (i, t) in all.iter().enumerate() {
        let k = 1.0 - (1.0 - ((since - 0.12 - i as f32 * 0.07) / 0.3).clamp(0.0, 1.0)).powi(3);
        c.alpha = old * k;
        let x = r.x + 22.0 - (1.0 - k) * 14.0;
        let b = rect(x, y + 1.5, 17.0, 17.0);
        c.rrect(b, 5.0, if t.done { 0x5C9A62 } else { c.look.line }, 1.0);
        if t.done {
            c.line(b.center() + vec2(-4.0, 0.5), b.center() + vec2(-1.0, 3.5), 2.2, 0xFFFFFF, 1.0);
            c.line(b.center() + vec2(-1.0, 3.5), b.center() + vec2(4.5, -3.0), 2.2, 0xFFFFFF, 1.0);
        } else {
            c.rrect(rect(b.x + 2.0, b.y + 2.0, 13.0, 13.0), 3.5, c.look.paper, 1.0);
        }
        let wrapped = lines(c, r.w - 44.0, t, lang);
        for (j, l) in wrapped.iter().enumerate() {
            let base = y + TEXT + j as f32 * TEXT * 1.32;
            c.text(Face::Body, TEXT, x + 28.0, base, 0.0, l, if t.done { c.look.soft } else { c.look.ink }, 1.0);
        }
        y += wrapped.len() as f32 * TEXT * 1.32 + GAP;
    }
    c.alpha = old;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::levels;

    #[test]
    fn everything_is_ticked_when_the_object_is_mended() {
        for level in levels::ALL {
            let level = level();
            let faults: Vec<(String, Fault)> = level.faults.iter().map(|f| (f.0.to_string(), f.1)).collect();
            let short: Vec<_> = faults.iter().map(|f| (f.0.as_str(), f.1)).collect();
            let mut r = Repair::new(level.clone(), &short);
            let lang = Lang::new(1);
            let count = |r: &Repair| { let t = tasks(r, &faults, &[], &lang); (t.iter().filter(|t| t.done).count(), t.len()) };
            assert_eq!(count(&r).0, 0, "{}", level.id);
            loop {
                let a = r.next();
                if a == crate::repair::Action::Finish {
                    break;
                }
                r.apply(a);
            }
            let (done, all) = count(&r);
            assert!(done == all && all >= 2, "{}: {done} of {all}", level.id);
        }
    }

    #[test]
    fn what_was_not_found_is_only_counted() {
        let level = levels::ALL[0]();
        let faults: Vec<(String, Fault)> = level.faults.iter().map(|f| (f.0.to_string(), f.1)).collect();
        let r = Repair::new(level, &[]);
        let mut known = vec![false; faults.len()];
        let all = |known: &[bool]| tasks(&r, &faults, known, &Lang::new(0));
        assert_eq!(all(&known), [Task { verb: "Find by ear", parts: faults.len().to_string(), done: false }]);
        known[1] = true;
        assert_eq!(all(&known).iter().map(|t| t.verb).collect::<Vec<_>>(), [verb(faults[1].1), "Find by ear"]);
    }

    #[test]
    fn equal_parts_are_counted() {
        assert_eq!(list(&["Wheel", "Lamp", "Wheel"]), "wheel ×2, lamp");
    }
}
