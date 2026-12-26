//! Every level has to be solvable with every fault it can have.

use repair_core::kit::Fault;
use repair_core::levels;
use repair_core::model::{Alive, Kind, Level, WHOLE};
use repair_core::repair::{effort, random_faults, Action, Repair, Rng, LONG};
use std::collections::HashSet;

/// Plays by the hints until everything works; returns the number of steps.
fn solve(level: Level, faults: &[(&str, Fault)]) -> usize {
    let id = level.id;
    let mut r = Repair::new(level, faults);
    for step in 0..400 {
        let a = r.next();
        if a == Action::Finish {
            assert!(r.done(), "{id}: stuck with {faults:?}");
            return step;
        }
        if let Action::Remove(s) = a {
            assert!(r.check_remove(s).is_ok(), "{id}: hint removes a blocked part {}", r.part(s).id);
        }
        r.apply(a);
    }
    panic!("{id}: endless hints with {faults:?}");
}

#[test]
fn story_faults_are_solvable() {
    for l in levels::ALL {
        println!("{}: {} parts, {:.0} s", l().id, l().parts.len(), effort(&l(), &l().faults));
    }
    for l in levels::ALL {
        let level = l();
        let faults = level.faults.clone();
        let time = effort(&level, &faults);
        assert!(time >= LONG, "{}: only {time:.0} seconds", level.id);
        assert!(solve(level, &faults) > 40);
    }
}

#[test]
fn dirt_is_rare_and_every_object_has_its_own_table() {
    let dirty = levels::ALL.iter().filter(|l| l().faults.iter().any(|f| f.1 == Fault::Dirty)).count();
    assert!(dirty <= 2, "{dirty} stories with dirt");
    let places: HashSet<_> = levels::ALL.iter().map(|l| l().place).collect();
    assert_eq!(places.len(), levels::count());
}

#[test]
fn a_repair_can_be_put_aside() {
    for l in levels::ALL {
        let level = l();
        let faults = level.faults.clone();
        let mut r = Repair::new(level, &faults);
        for _ in 0..200 {
            let a = r.next();
            r.apply(a);
            let mut other = Repair::new(l(), &faults);
            assert!(other.load(&r.save()));
            assert_eq!(other.save(), r.save());
            assert_eq!(other.next(), r.next());
        }
        let mut other = Repair::new(l(), &faults);
        for bad in ["", "x", "1:1:,2:1:", &r.save().replacen(':', ":9", 1)] {
            assert!(!other.load(bad), "{bad}");
        }
    }
}

#[test]
fn single_faults_are_solvable() {
    for l in levels::ALL {
        for p in &l().parts {
            for f in &p.can {
                solve(l(), &[(p.id.as_str(), *f)]);
            }
        }
    }
}

#[test]
fn random_faults_are_solvable() {
    let mut rng = Rng(7);
    for l in levels::ALL {
        for _ in 0..200 {
            let faults = random_faults(&l(), &mut rng);
            assert!(faults.iter().filter(|f| f.1 == Fault::Dirty).count() <= 1);
            let f: Vec<_> = faults.iter().map(|f| (f.0.as_str(), f.1)).collect();
            assert!(effort(&l(), &f) >= LONG, "{}: too few parts can break", l().id);
            solve(l(), &f);
        }
    }
}

#[test]
fn levels_are_well_formed() {
    let mut ids = HashSet::new();
    for l in levels::ALL {
        let level = l();
        assert!(ids.insert(level.id), "{} exists twice", level.id);
        let names: HashSet<_> = level.parts.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(names.len(), level.parts.len(), "{}: part ids are not unique", level.id);
        for (id, a) in &level.alive {
            if *id == WHOLE {
                continue;
            }
            let p = level.parts.iter().find(|p| p.id == *id).unwrap_or_else(|| panic!("{}: no part {id}", level.id));
            assert!(!matches!(a, Alive::Show) || p.fixed, "{}: {id} must be fixed to be shown later", level.id);
        }
        for (id, f) in &level.faults {
            let p = level.parts.iter().find(|p| p.id == *id).unwrap();
            assert!(p.can.contains(f), "{}: {id} can not be {f:?}", level.id);
        }
        for p in &level.parts {
            let d = glam::Vec3::from(p.dir).length();
            assert!((d - 1.0).abs() < 0.02, "{}: direction of {}", level.id, p.id);
            assert!(p.kind != Kind::Plug || p.cable.is_some());
            assert!(!p.can.contains(&Fault::Loose) || p.kind == Kind::Plug);
        }
    }
}

#[test]
fn a_worn_part_is_refused_and_inner_parts_come_first() {
    let level = levels::ALL[0]();
    let slot = |r: &Repair, id: &str| r.level.parts.iter().position(|p| p.id == id).unwrap();
    let mut r = Repair::new(level, &[("bulb", Fault::Worn)]);
    let (lens, bulb) = (slot(&r, "lens"), slot(&r, "bulb"));
    assert!(r.remove(lens).is_none(), "the lens is held by screws");
    for s in ["front1", "front2", "front3", "front4", "bezel"] {
        let s = slot(&r, s);
        r.remove(s).unwrap();
    }
    let lens_item = r.remove(lens).unwrap();
    for s in ["gasket", "reflector"] {
        let s = slot(&r, s);
        r.remove(s).unwrap();
    }
    let old = r.remove(bulb).unwrap();
    assert!(r.items[old].scrapped);
    assert!(r.install(old, bulb).is_err());
    assert!(r.install(lens_item, lens).is_err(), "the bulb is still missing");
}

#[test]
fn frames_are_open_inside() {
    use repair_core::{kit, mesh::Mesh};
    for (w, h, d, round, t) in [(1.7, 3.2, 0.36, 0.26, 0.07), (3.2, 1.7, 0.6, 0.45, 0.1), (2.4, 1.8, 1.2, 0.3, 0.12), (2.8, 2.0, 1.0, 0.14, 0.12)] {
        let m = Mesh::build(&[kit::frame(w, h, d, round, t, kit::CORAL, kit::O)]);
        for i in 0..=10 {
            for j in 0..=10 {
                let p = glam::vec3((i as f32 / 10.0 - 0.5) * (w - 2.0 * t) * 0.85, (j as f32 / 10.0 - 0.5) * (h - 2.0 * t) * 0.85, 5.0);
                assert!(m.hit(p, -glam::Vec3::Z).is_none(), "{w}x{h}: wall at {p}");
            }
        }
    }
}
