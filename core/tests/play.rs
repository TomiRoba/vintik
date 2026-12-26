//! Repairs every object with simulated fingers, only by touching the places the
//! hints point at. Finds parts that can not be reached on a real screen.

use repair_core::app::{App, Touch};
use repair_core::levels;
use repair_core::model::Kind;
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
        for step in 0..260 {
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
                Action::Rub(_) => {
                    self.gesture(a, b, 0);
                    self.gesture(b, a, 0);
                }
                Action::Finish => self.gesture(a, a, 0),
                Action::Tighten(_) => self.gesture(a, a, 50),
                Action::Remove(s) if screw(s) => self.gesture(a, a, 50),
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
