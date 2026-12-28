//! Repairs every object with simulated fingers, only by touching the places the
//! hints point at. Finds parts that can not be reached on a real screen.

use repair_core::app::{App, Check, Touch};
use repair_core::levels;
use repair_core::model::{Fault, Kind};
use repair_core::repair::Action;

const DT: f32 = 1.0 / 60.0;

struct Player {
    app: App,
    density: f32,
}

impl Player {
    fn wait(&mut self, frames: usize) {
        (0..frames).for_each(|_| { self.app.frame(DT); });
    }

    fn gesture(&mut self, a: (f32, f32), b: (f32, f32), hold: usize) {
        self.app.touch(Touch::Down, 0, a.0, a.1);
        self.wait(2);
        for i in 1..=12 {
            let k = i as f32 / 12.0;
            self.app.touch(Touch::Move, 0, a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k);
            self.wait(1);
        }
        self.wait(hold);
        self.app.touch(Touch::Up, 0, b.0, b.1);
        self.wait(24);
    }

    /// Number of gestures, or a description of where it got stuck.
    fn repair(&mut self) -> Result<usize, String> {
        let mut last = (None, 0);
        let mut log = vec![];
        for step in 0..500 {
            if self.app.bench().alive.is_some() {
                return Ok(step);
            }
            self.app.bench().ask_hint();
            self.wait(50);
            let Some(hint) = self.app.bench().hint else { continue };
            last = if last.0 == Some(hint) { (last.0, last.1 + 1) } else { (Some(hint), 0) };
            let b = self.app.bench();
            let name = |s: usize| b.repair.part(s).id.clone();
            let (points, screw) = (b.hint_points(), |s: usize| b.repair.part(s).kind == Kind::Screw);
            log.push(format!("{hint:?} {}", match hint { Action::Remove(s) | Action::Tighten(s) | Action::Install(_, s) => name(s), _ => String::new() }));
            if last.1 > 25 {
                return Err(match hint {
                    Action::Rub(i) => format!("rubbing {} {:?}", name(b.repair.items[i].part), b.repair.items[i].spots),
                    Action::Remove(s) => format!("removing {}", name(s)),
                    Action::Tighten(s) => format!("tightening {}", name(s)),
                    Action::Install(_, s) => format!("installing {}", name(s)),
                    Action::Finish => "finishing".into(),
                } + &format!(" at {points:?}"));
            }
            let (a, b) = points.expect("place of the hint");
            let (a, b) = ((a.x, a.y), (b.x, b.y));
            match hint {
                // Some tools only have to stay where they are.
                Action::Rub(_) if a == b => self.gesture(a, a, 215),
                Action::Rub(_) => {
                    self.gesture(a, b, 0);
                    self.gesture(b, a, 0);
                }
                Action::Finish => self.gesture(a, a, 0),
                Action::Tighten(_) => self.gesture(a, a, 70),
                Action::Remove(s) if screw(s) => self.gesture(a, a, 70),
                Action::Remove(_) => self.gesture(a, b, 0),
                Action::Install(..) => self.gesture(a, (b.0, b.1 + 34.0 * self.density), 12),
            }
        }
        Err(format!("too many steps, the last ones: {:?}", &log[log.len() - 6..]))
    }
}

fn play_all(w: i32, h: i32, density: f32, seed: Option<u32>) {
    let results: Vec<(&str, Result<usize, String>)> = std::thread::scope(|s| {
        let all: Vec<_> = (0..levels::count())
            .map(|i| {
                s.spawn(move || {
                    let mut p = Player { app: App::new("en", "", seed.unwrap_or(1)), density };
                    p.app.resize(w, h, density, [0.0; 4]);
                    if seed.is_some() {
                        p.app.start_free(i);
                    } else {
                        p.app.start_level_with_story_faults(i);
                        p.app.skip_talk();
                    }
                    p.wait(90);
                    (levels::ALL[i]().id, p.repair())
                })
            })
            .collect();
        all.into_iter().map(|t| t.join().expect("player")).collect()
    });
    let stuck: Vec<_> = results.iter().filter(|r| r.1.is_err()).collect();
    assert!(stuck.is_empty(), "{w}x{h}, seed {seed:?}: {stuck:#?}");
}

#[test]
fn on_a_phone() {
    play_all(1080, 2340, 2.75, None);
}

#[test]
fn on_a_small_old_phone() {
    play_all(480, 800, 1.5, None);
}

#[test]
fn on_a_phone_held_sideways() {
    play_all(2340, 1080, 2.75, None);
}

#[test]
fn on_a_tablet() {
    play_all(1600, 1200, 1.6, None);
}

#[test]
fn with_random_faults() {
    for seed in 1..=60 {
        play_all(1080, 2340, 2.75, Some(seed * 7919));
    }
}

/// One object with one part that needs this work, on the table and ready.
fn with_fault(level: &str, part: &str, f: Fault, (w, h): (i32, i32), density: f32) -> Player {
    let mut p = Player { app: App::new("en", &format!("work=free|0|{level}|{part}:{f:?}|new"), 1), density };
    p.app.resize(w, h, density, [0.0; 4]);
    p.app.carry_on();
    p.wait(90);
    p
}

const BY_HAND: [Fault; 4] = [Fault::Hole, Fault::Slipped, Fault::Unwound, Fault::Detuned];

#[test]
fn every_work_by_hand_can_be_done_wherever_it_may_be() {
    let mut count = 0;
    for l in levels::ALL.iter().map(|l| l()) {
        for part in &l.parts {
            for f in part.can.iter().copied().filter(|f| BY_HAND.contains(f)) {
                count += 1;
                for (size, density) in [((1080, 2340), 2.75), ((480, 800), 1.5), ((2340, 1080), 2.75)] {
                    let mut p = with_fault(l.id, &part.id, f, size, density);
                    assert!(p.app.bench().repair.items.iter().any(|i| i.flaw == Some(f) && !i.clean()), "{} {} has no {f:?}", l.id, part.id);
                    if let Err(e) = p.repair() {
                        panic!("{} {} {f:?} on {size:?}: {e}", l.id, part.id);
                    }
                }
            }
        }
    }
    assert!(count >= 20, "only {count} places");
}

/// Goes on until the work by hand and returns the item and where to touch it.
fn up_to_the_work(p: &mut Player) -> (usize, (f32, f32), (f32, f32)) {
    while !matches!(p.app.bench().repair.next(), Action::Rub(_)) {
        p.app.auto_step();
    }
    p.wait(90);
    p.app.bench().ask_hint();
    p.wait(60);
    let Some(Action::Rub(i)) = p.app.bench().hint else { panic!("no work by hand") };
    let (a, b) = p.app.bench().hint_points().expect("place");
    (i, (a.x, a.y), (b.x, b.y))
}

#[test]
fn circling_is_faster_than_holding() {
    for (level, part, f) in [("radio", "tuner", Fault::Unwound), ("radio", "knob1", Fault::Detuned)] {
        let done = |circle: bool| {
            let mut p = with_fault(level, part, f, (1080, 2340), 2.75);
            let (item, a, _) = up_to_the_work(&mut p);
            p.app.touch(Touch::Down, 0, a.0, a.1);
            for i in 0..60 {
                if circle {
                    let t = i as f32 * 0.16;
                    p.app.touch(Touch::Move, 0, a.0 + 90.0 * t.cos(), a.1 + 90.0 * t.sin());
                }
                p.wait(1);
            }
            p.app.bench().repair.items[item].spots[0]
        };
        let (circled, held) = (done(true), done(false));
        assert!(held > 0.1 && circled > held * 1.5, "{f:?}: {circled} by circling, {held} by holding");
    }
}

#[test]
fn a_spring_slips_back_unless_it_reaches_its_hook() {
    let mut p = with_fault("telephone", "yoke", Fault::Slipped, (1080, 2340), 2.75);
    let (item, a, b) = up_to_the_work(&mut p);
    p.gesture(a, ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5), 0);
    p.wait(60);
    assert_eq!(p.app.bench().repair.items[item].spots[0], 0.0);
    // Holding still does nothing.
    p.gesture(a, a, 200);
    p.wait(60);
    assert_eq!(p.app.bench().repair.items[item].spots[0], 0.0);
    p.gesture(a, b, 0);
    p.wait(60);
    assert_eq!(p.app.bench().repair.items[item].spots[0], 1.0);
}

/// What the app remembers under this name.
fn saved(save: &str, key: &str) -> String {
    save.lines().find_map(|l| l.strip_prefix(&format!("{key}="))).unwrap_or_default().to_string()
}

#[test]
fn a_finished_object_is_shown_and_counted() {
    let (w, h, density) = (1080, 2340, 2.75);
    let mut p = Player { app: App::new("en", "", 1), density };
    p.app.resize(w, h, density, [0.0; 4]);
    p.app.start_level_with_story_faults(0);
    p.app.skip_talk();
    while p.app.auto_step() {}
    p.wait(90);
    p.repair().expect("only the last tap is missing");
    p.wait(150);
    let save = p.app.take_save().expect("save");
    assert_eq!((saved(&save, "mended"), saved(&save, "chapter"), saved(&save, "work")), ("lantern".into(), "1".into(), String::new()));
    p.app.take_say();
    // The conversation follows, and its first line has a recording.
    p.app.back();
    assert_eq!(p.app.take_say().as_deref(), Some("voice/en/lantern-out-1.ogg"));
}

#[test]
fn a_repair_goes_on_after_a_restart() {
    let (w, h, density) = (1080, 2340, 2.75);
    for free in [false, true] {
        let mut p = Player { app: App::new("en", "", 5), density };
        p.app.resize(w, h, density, [0.0; 4]);
        if free { p.app.start_free(3) } else { p.app.start_level_with_story_faults(0) }
        p.wait(90);
        p.app.skip_talk();
        (0..25).for_each(|_| { p.app.auto_step(); });
        p.wait(30);
        let before = p.app.bench().repair.save();
        p.app.suspend();
        let save = p.app.take_save().expect("save");

        let mut q = Player { app: App::new("en", &save, 9), density };
        q.app.resize(w, h, density, [0.0; 4]);
        q.wait(60);
        q.app.carry_on();
        q.wait(90);
        assert_eq!(q.app.bench().repair.save(), before);
        q.app.skip_talk();
        q.repair().unwrap_or_else(|e| panic!("{e}"));
    }
}

#[test]
fn only_a_player_who_asked_hears_about_updates() {
    let mut app = App::new("ru", "", 1);
    app.checked(Check::Failed);
    assert_eq!(app.check, None);
    app.check = Some(Check::Idle);
    app.checked(Check::Failed);
    assert_eq!(app.check, Some(Check::Idle));
    app.check = Some(Check::Looking);
    app.checked(Check::Latest("0.2.1".into()));
    assert_eq!(app.check, Some(Check::Latest("0.2.1".into())));
}

#[test]
fn the_logo_gives_way_to_the_title() {
    let mut app = App::new("ru", "dark=1\nroad=1", 1);
    app.play_intro();
    app.resize(1080, 2340, 2.75, [0.0; 4]);
    (0..60).for_each(|_| { app.frame(DT); });
    // Back during the logo opens the title, only there it closes the game.
    assert!(app.back());
    (0..60).for_each(|_| { app.frame(DT); });
    assert!(!app.back());

    app.play_intro();
    (0..240).for_each(|_| { app.frame(DT); });
    assert!(!app.back(), "the title comes by itself");
    assert!(app.settings.dark, "the dark theme is remembered");
}

#[test]
fn every_object_gives_its_secret_once() {
    std::thread::scope(|s| {
        for i in 0..levels::count() {
            s.spawn(move || {
                let id = levels::ALL[i]().id;
                if repair_core::secrets::of(id).is_none() {
                    return;
                }
                let density = 2.75;
                let mut p = Player { app: App::new("en", "", 1), density };
                p.app.resize(1080, 2340, density, [0.0; 4]);
                p.app.start_level_with_story_faults(i);
                p.app.skip_talk();
                p.wait(90);
                let mut steps = 0;
                while !p.app.reading() {
                    assert!(p.app.auto_step(), "{id}: nothing was found");
                    p.wait(70);
                    steps += 1;
                }
                assert!(steps > 1, "{id}: found too early");
                // It is kept at once, even if the game is closed now.
                let save = p.app.take_save().expect("save");
                assert_eq!(saved(&save, "finds"), id);
                // One touch puts the card away and moves nothing.
                p.wait(120);
                let before = p.app.bench().repair.next();
                p.gesture((540.0, 1170.0), (540.0, 1500.0), 0);
                assert!(!p.app.reading(), "{id}: the card stays");
                assert_eq!(p.app.bench().repair.next(), before, "{id}");
                p.repair().unwrap_or_else(|e| panic!("{id}: {e}"));
                assert!(!p.app.reading(), "{id}: found twice");
                // A repair of an object without its secret.
                let mut p = Player { app: App::new("en", &save, 1), density };
                p.app.resize(1080, 2340, density, [0.0; 4]);
                p.app.start_level_with_story_faults(i);
                p.app.skip_talk();
                p.wait(90);
                while p.app.auto_step() {
                    p.wait(4);
                    assert!(!p.app.reading(), "{id}: found again");
                }
            });
        }
    });
}

#[test]
fn a_painted_object_keeps_its_look() {
    let id = levels::ALL[0]().id;
    let look = format!("looks={id}:3b4d78:4\nmended={id}\n");
    let mut p = Player { app: App::new("en", &look, 1), density: 2.75 };
    p.app.resize(1080, 2340, 2.75, [0.0; 4]);
    p.app.start_look(0);
    p.wait(30);
    assert_eq!(repair_core::paint::original(&p.app.bench().repair.level), 0x3B4D78);
}

/// The cat and the weather move a little for a while, then the phone may sleep.
#[test]
fn everything_comes_to_rest() {
    let mut app = App::new("en", "", 1);
    app.resize(1080, 2340, 2.75, [0.0; 4]);
    app.set_date(1, 1);
    app.start_free(0);
    let (mut full, mut slow, mut time) = (0, 0, 0.0);
    loop {
        if app.frame(DT) {
            full += 1;
            time += DT;
        } else if let Some(nap) = app.nap() {
            // The shell waits and then asks for the next picture.
            app.frame(nap);
            slow += 1;
            time += nap;
        } else {
            break;
        }
        assert!(time < 900.0, "it never rests: {full} quick and {slow} slow pictures");
    }
    println!("{full} quick and {slow} slow pictures in {time} seconds");
    assert!(full < 600 && slow < 8000, "{full} quick and {slow} slow pictures");
    app.touch(Touch::Down, 0, 500.0, 900.0);
    assert!(app.frame(DT), "a touch wakes it up");
}
