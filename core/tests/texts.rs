//! Every text needs a translation in every language.

use repair_core::lang::{Lang, LANGUAGES};
use repair_core::{app, audio, cat, ear, gifts, hands, levels, note, paint, road, room, season, secrets, story, theme};

#[test]
fn everything_is_translated() {
    let mut all: Vec<&str> = [app::TEXTS, cat::TEXTS, ear::TEXTS, gifts::TEXTS, hands::TEXTS, note::TEXTS, paint::TEXTS, road::TEXTS, room::TEXTS, season::TEXTS, secrets::TEXTS].concat();
    all.extend(app::PEOPLE.iter().map(|w| w.name()));
    all.extend(theme::THEMES.iter().map(|t| t.name));
    all.extend(audio::TRACKS.iter().map(|t| t.name));
    use repair_core::model::Tool::*;
    all.extend([Driver, Glue, Napkin, Oil, Iron, Pencil, Roller, Tweezers, Spool].map(|t| t.name()));
    for c in story::CHAPTERS {
        all.extend([c.title, c.place]);
        all.extend(c.intro.iter().chain(c.outro).map(|l| l.1));
        assert!(levels::index(c.level).is_some(), "chapter {} has no level", c.title);
    }
    for v in story::VISITS {
        all.push(v.talk.title);
        all.extend(v.talk.intro.iter().chain(v.talk.outro).map(|l| l.1).filter(|t| !t.is_empty()).chain(v.memory.into_iter().flatten()));
    }
    all.extend(story::LETTERS.iter().map(|l| l.text));
    all.extend(paint::COLORS.iter().map(|c| paint::colour_name(*c).expect("name of the colour")));
    for l in levels::ALL {
        let l = l();
        all.push(l.name);
        all.extend(l.parts.iter().map(|p| p.name));
    }
    for (i, l) in LANGUAGES.iter().enumerate().skip(1) {
        let lang = Lang::new(i);
        let missing: Vec<_> = all.iter().filter(|t| !lang.has(t)).collect();
        assert!(missing.is_empty(), "{}: {missing:#?}", l.name);
        for t in &all {
            assert_eq!(t.contains("{}"), lang.t(t).contains("{}"), "{}: placeholder in {t}", l.name);
        }
    }
}

#[test]
fn music_is_audible_and_never_clips_hard() {
    for track in 0..audio::TRACKS.len() {
        let mut a = audio::Audio::new(32000);
        a.set(1.0, 1.0, track, false);
        let mut out = vec![0i16; 32000 * 2 * 40];
        for c in out.chunks_mut(2048) {
            a.fill(c);
        }
        let tail = &out[64000 * 5..];
        let rms = (tail.iter().map(|s| (*s as f64).powi(2)).sum::<f64>() / tail.len() as f64).sqrt();
        let peak = tail.iter().map(|s| s.unsigned_abs()).max().unwrap();
        assert!((800.0..9000.0).contains(&rms), "track {track}: rms {rms}");
        assert!(peak < 31000, "track {track}: peak {peak}");
    }
}
