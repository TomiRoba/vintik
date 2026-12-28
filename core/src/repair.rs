//! The whole puzzle without any graphics.

use crate::model::{Fault, Kind, Level, Part};

pub type SlotId = usize;
pub type ItemId = usize;

/// Something that can be held in the hand. Looks like the part `part`.
#[derive(Clone, Debug)]
pub struct Item {
    pub part: usize,
    pub slot: Option<SlotId>,
    pub worn: bool,
    /// Worn parts go to the scrap box once they are out.
    pub scrapped: bool,
    /// Dirt or crack: progress of every spot from 0 to 1. Empty for healthy parts.
    pub spots: Vec<f32>,
    pub flaw: Option<Fault>,
}

impl Item {
    pub fn clean(&self) -> bool {
        self.spots.iter().all(|s| *s >= 1.0)
    }
}

/// A place in the object. Slot `i` belongs to part `i` of the level.
#[derive(Clone, Debug)]
pub struct Slot {
    pub item: Option<ItemId>,
    /// Screws: 0 is loose, 1 is tight.
    pub tight: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Rub(ItemId),
    Remove(SlotId),
    Install(ItemId, SlotId),
    Tighten(SlotId),
    Finish,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// These parts are in the way.
    Held(Vec<SlotId>),
    /// Something underneath is missing or still broken.
    Inside(Vec<SlotId>),
    Worn,
}

#[derive(Clone, Debug)]
pub struct Repair {
    pub level: Level,
    pub slots: Vec<Slot>,
    pub items: Vec<Item>,
    held_by: Vec<Vec<SlotId>>,
}

impl Repair {
    pub fn new(level: Level, faults: &[(&str, Fault)]) -> Repair {
        let find = |id: &str| level.parts.iter().position(|p| p.id == id).unwrap_or_else(|| panic!("{}: no part {id}", level.id));
        let mut held_by: Vec<Vec<SlotId>> = level.parts.iter().map(|p| p.held_by.iter().map(|h| find(h)).collect()).collect();
        // A loose plug holds nothing, but what covers the plug also covers the part behind it.
        for i in 0..held_by.len() {
            let plugs: Vec<SlotId> = held_by[i].iter().copied().filter(|&h| level.parts[h].kind == Kind::Plug).collect();
            let covers: Vec<SlotId> = plugs.into_iter().flat_map(|p| held_by[p].clone()).collect();
            for over in covers {
                if !held_by[i].contains(&over) {
                    held_by[i].push(over);
                }
            }
        }
        let mut slots = Vec::new();
        let mut items = Vec::new();
        let mut spares = Vec::new();
        for (i, p) in level.parts.iter().enumerate() {
            let fault = faults.iter().find(|f| f.0 == p.id).map(|f| f.1);
            let flaw = fault.filter(|f| f.spots() > 0);
            let loose = fault == Some(Fault::Loose);
            items.push(Item {
                part: i,
                slot: (!loose).then_some(i),
                worn: fault == Some(Fault::Worn),
                scrapped: false,
                spots: vec![0.0; flaw.map_or(0, Fault::spots)],
                flaw,
            });
            slots.push(Slot { item: (!loose).then_some(i), tight: 1.0 });
            if fault == Some(Fault::Worn) {
                spares.push(Item { part: i, slot: None, worn: false, scrapped: false, spots: vec![], flaw: None });
            }
        }
        items.extend(spares);
        Repair { level, slots, items, held_by }
    }

    pub fn part(&self, slot: SlotId) -> &Part {
        &self.level.parts[slot]
    }

    pub fn holders(&self, slot: SlotId) -> Vec<SlotId> {
        self.held_by[slot].iter().copied().filter(|&h| self.slots[h].item.is_some()).collect()
    }

    /// Whether something other than screws lies over it.
    pub fn covered(&self, slot: SlotId) -> bool {
        self.holders(slot).into_iter().any(|h| self.part(h).kind != Kind::Screw || self.covered(h))
    }

    pub fn good(&self, slot: SlotId) -> bool {
        let s = &self.slots[slot];
        s.item.is_some_and(|i| !self.items[i].worn && self.items[i].clean()) && s.tight >= 1.0
    }

    pub fn check_remove(&self, slot: SlotId) -> Result<(), Refusal> {
        let by = self.holders(slot);
        if by.is_empty() { Ok(()) } else { Err(Refusal::Held(by)) }
    }

    pub fn check_install(&self, item: ItemId, slot: SlotId) -> Result<(), Refusal> {
        if self.items[item].worn {
            return Err(Refusal::Worn);
        }
        let by: Vec<_> = (0..self.slots.len()).filter(|&q| self.held_by[q].contains(&slot) && !self.good(q)).collect();
        if by.is_empty() { Ok(()) } else { Err(Refusal::Inside(by)) }
    }

    pub fn remove(&mut self, slot: SlotId) -> Option<ItemId> {
        if self.part(slot).fixed || self.check_remove(slot).is_err() {
            return None;
        }
        let item = self.slots[slot].item.take()?;
        self.items[item].slot = None;
        self.items[item].scrapped = self.items[item].worn;
        Some(item)
    }

    pub fn install(&mut self, item: ItemId, slot: SlotId) -> Result<(), Refusal> {
        self.check_install(item, slot)?;
        assert!(self.slots[slot].item.is_none() && self.fits(item, slot));
        self.slots[slot] = Slot { item: Some(item), tight: if self.part(slot).kind == Kind::Screw { 0.0 } else { 1.0 } };
        self.items[item].slot = Some(slot);
        Ok(())
    }

    pub fn fits(&self, item: ItemId, slot: SlotId) -> bool {
        self.part(slot).fit == self.part(self.items[item].part).fit
    }

    /// Empty slots this item could go to.
    pub fn open_for(&self, item: ItemId) -> Vec<SlotId> {
        (0..self.slots.len()).filter(|&s| self.slots[s].item.is_none() && self.fits(item, s)).collect()
    }

    /// Whether everything else is in order, so that the tuning can begin.
    pub fn tunable(&self) -> bool {
        (0..self.slots.len()).all(|s| self.good(s) || self.slots[s].tight >= 1.0 && self.slots[s].item.is_some_and(|i| !self.items[i].worn && self.items[i].flaw == Some(Fault::Detuned)))
    }

    pub fn done(&self) -> bool {
        (0..self.slots.len()).all(|s| self.good(s))
    }

    /// The outermost part that has to come off to reach this one.
    fn reach(&self, slot: SlotId) -> Option<Action> {
        let h = *self.holders(slot).first()?;
        // A dirty part is cleaned before it comes off.
        let item = self.slots[h].item?;
        let step = if self.items[item].clean() || self.items[item].flaw == Some(Fault::Detuned) { Action::Remove(h) } else { Action::Rub(item) };
        Some(self.reach(h).unwrap_or(step))
    }

    /// The next useful step. Drives the hint, the tutorial and the level tests.
    pub fn next(&self) -> Action {
        for (i, item) in self.items.iter().enumerate().filter(|i| !i.1.scrapped) {
            if item.worn {
                if let Some(s) = item.slot {
                    return self.reach(s).unwrap_or(Action::Remove(s));
                }
            }
            // Nothing can be tuned before it works.
            if !item.clean() && item.flaw != Some(Fault::Detuned) {
                return item.slot.and_then(|s| self.reach(s)).unwrap_or(Action::Rub(i));
            }
        }
        let empty: Vec<_> = (0..self.slots.len()).filter(|&s| self.slots[s].item.is_none()).collect();
        if let Some(a) = empty.iter().find_map(|&s| self.reach(s)) {
            return a;
        }
        if let Some(s) = (0..self.slots.len()).find(|&s| self.slots[s].item.is_some() && self.slots[s].tight < 1.0) {
            return Action::Tighten(s);
        }
        for &s in &empty {
            let item = (0..self.items.len()).find(|&i| {
                self.items[i].slot.is_none() && !self.items[i].scrapped && self.fits(i, s) && self.check_install(i, s).is_ok()
            });
            if let Some(i) = item {
                return Action::Install(i, s);
            }
        }
        if let Some(i) = self.items.iter().position(|i| !i.clean()) {
            return Action::Rub(i);
        }
        Action::Finish
    }

    /// Does what a hint asks for at once.
    pub fn apply(&mut self, a: Action) {
        match a {
            Action::Rub(i) => self.items[i].spots.iter_mut().for_each(|s| *s = 1.0),
            Action::Remove(s) => { self.remove(s); }
            Action::Install(i, s) => self.install(i, s).expect("hinted install"),
            Action::Tighten(s) => self.slots[s].tight = 1.0,
            Action::Finish => {}
        }
    }

    /// The state of every item in one line, to go on later.
    pub fn save(&self) -> String {
        let items: Vec<String> = self.items.iter().map(|i| {
            let place = match (i.slot, i.scrapped) { (Some(s), _) => s.to_string(), (_, true) => "x".into(), _ => "-".into() };
            let spots: Vec<String> = i.spots.iter().map(|s| format!("{s:.2}")).collect();
            format!("{place}:{}:{}", i.slot.map_or(1.0, |s| self.slots[s].tight), spots.join("/"))
        }).collect();
        items.join(",")
    }

    /// Brings back what `save` wrote. Changes nothing and returns false if it does not fit this object.
    pub fn load(&mut self, text: &str) -> bool {
        let mut new = self.clone();
        new.slots.iter_mut().for_each(|s| *s = Slot { item: None, tight: 1.0 });
        let rows: Vec<&str> = text.split(',').collect();
        if rows.len() != self.items.len() {
            return false;
        }
        for (i, row) in rows.iter().enumerate() {
            let f: Vec<&str> = row.split(':').collect();
            let [place, tight, spots] = f[..] else { return false };
            let spots: Option<Vec<f32>> = spots.split('/').filter(|s| !s.is_empty()).map(|s| s.parse().ok().filter(|v| (0.0..=1.0).contains(v))).collect();
            let (Some(spots), Ok(tight)) = (spots, tight.parse::<f32>()) else { return false };
            if spots.len() != new.items[i].spots.len() || !(0.0..=1.0).contains(&tight) {
                return false;
            }
            new.items[i].spots = spots;
            (new.items[i].slot, new.items[i].scrapped) = (None, place == "x");
            if let Ok(s) = place.parse::<usize>() {
                if s >= new.slots.len() || new.slots[s].item.is_some() || !new.fits(i, s) {
                    return false;
                }
                new.items[i].slot = Some(s);
                new.slots[s] = Slot { item: Some(i), tight };
            } else if new.part(new.items[i].part).fixed || (place == "x" && !new.items[i].worn) {
                return false;
            }
        }
        *self = new;
        true
    }

    /// Share of the work that is finished, for the progress bar.
    pub fn progress(&self) -> f32 {
        let good = (0..self.slots.len()).filter(|&s| self.good(s)).count();
        good as f32 / self.slots.len() as f32
    }
}

/// Small deterministic random generator (xorshift).
#[derive(Clone, Copy, Debug)]
pub struct Rng(pub u32);

impl Rng {
    pub fn roll(&mut self) -> u32 {
        let mut x = self.0.max(1);
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.roll() >> 8) as usize % n.max(1)
    }
    pub fn unit(&mut self) -> f32 {
        (self.roll() >> 8) as f32 / 16_777_216.0
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }
}

/// Roughly how many seconds an unhurried player needs, found by playing through the hints.
pub fn effort(level: &Level, faults: &[(&str, Fault)]) -> f32 {
    let mut r = Repair::new(level.clone(), faults);
    let mut dir = glam::Vec3::Z;
    // Looking around first, and finding out what is wrong.
    let mut time = 8.0 + faults.len() as f32 * 5.0;
    for _ in 0..600 {
        let action = r.next();
        let slot = match action {
            Action::Remove(s) | Action::Install(_, s) | Action::Tighten(s) => Some(s),
            Action::Rub(i) => r.items[i].slot,
            Action::Finish => break,
        };
        if let Some(s) = slot {
            let d = glam::Vec3::from(r.part(s).dir);
            if d.dot(dir) < 0.5 {
                time += 2.0;
            }
            dir = d;
        }
        let screw = slot.is_some_and(|s| r.part(s).kind == Kind::Screw);
        time += match action {
            Action::Remove(_) => if screw { 2.6 } else { 3.2 },
            Action::Install(..) => if screw { 3.4 } else { 4.6 },
            Action::Tighten(_) => 2.6,
            Action::Rub(i) => match r.items[i].flaw {
                Some(f) => f.spots() as f32 * f.hold().map_or(1.0, |h| h + 0.7) + 2.0,
                None => 0.0,
            },
            Action::Finish => 0.0,
        };
        r.apply(action);
    }
    time
}

/// A repair is meant to take at least this many seconds.
pub const LONG: f32 = 300.0;

/// Free mode: another set of faults every time.
pub fn random_faults(level: &Level, rng: &mut Rng) -> Vec<(String, Fault)> {
    // Dirt is rare: one part in every fourth repair at most.
    let mut dirt = rng.below(4) == 0;
    let mut pool: Vec<&Part> = level.parts.iter().filter(|p| !p.can.is_empty()).collect();
    for i in (1..pool.len()).rev() {
        pool.swap(i, rng.below(i + 1));
    }
    let mut out: Vec<(String, Fault)> = vec![];
    for p in pool {
        let can: Vec<Fault> = p.can.iter().copied().filter(|f| dirt || *f != Fault::Dirty).collect();
        if can.is_empty() {
            continue;
        }
        let f = can[rng.below(can.len())];
        dirt &= f != Fault::Dirty;
        out.push((p.id.clone(), f));
        let now: Vec<_> = out.iter().map(|f| (f.0.as_str(), f.1)).collect();
        if out.len() >= 4 && effort(level, &now) >= LONG {
            break;
        }
    }
    out
}
