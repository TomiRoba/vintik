//! Screens, menus, settings and saving.

use crate::audio::TRACKS;
use crate::bench::{Bench, Cue, Note};
use crate::canvas::{rect, Canvas, Face, Rect, DARK, LIGHT};
use crate::ear::{self, Ear};
use crate::faces;
use crate::gifts;
use crate::hands;
use crate::intro::{self, Intro};
use crate::keep::Keep;
use crate::gfx::Gfx;
use crate::lang::{Lang, LANGUAGES};
use crate::levels;
use crate::model::{Fault, Kind, Tool, Voice};
use crate::note;
use crate::places;
use crate::paint;
use crate::rack;
use crate::repair::{effort, random_faults, Action, Rng};
use crate::road::{self, Ride, Road};
use crate::room::{self, Room};
use crate::scene::{self, Scene};
use crate::season::{self, Season};
use crate::secrets;
use crate::stop::Stop;
use crate::story::{self, Meeting, Who, CHAPTERS, LETTERS, VISITS};
use crate::theme::{self, Surface, THEMES};
use glam::{vec2, Vec2, Vec3};
use std::collections::{HashMap, HashSet, VecDeque};

/// Always light and always dark, for what lies directly on the table.
const PAPER: u32 = LIGHT.paper;
const INK: u32 = LIGHT.ink;

/// The table of the logo from far away, for the moment before the first picture. Also in the Android styles.
const START_LIGHT: u32 = 0xCB7444;
const START_DARK: u32 = 0x5D3126;

/// Name of the game on the title screen; the Android name is in `android/res/values/config.xml`.
pub const TITLE: &str = "Vintik";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Touch { Down, Move, Up, Cancel }

#[derive(Clone, Copy, Debug, PartialEq)]
enum Screen {
    /// The screw of the logo makes a little machine run.
    Intro,
    Title,
    /// Who is going to travel?
    Hero,
    /// The film about the van, or the way to the next chapter.
    Road(Ride),
    /// A customer at the window of the van.
    Talk { outro: bool, line: usize },
    /// The thing stands on the shelf, and the note says what to do.
    Note,
    Work,
    /// The mended object at work, to look at from all sides.
    Show,
    Shelf,
    /// Everything that was hidden in the objects.
    Finds,
    /// The room where the mended things stand.
    Room,
    /// The van from inside, to decorate it with presents.
    Van,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Mode {
    Story(usize),
    /// Something on the way between two chapters, see `story::VISITS`.
    Visit(usize),
    Free(usize),
    Look(usize),
}

impl Mode {
    /// A part of the journey, with somebody who talks.
    fn tale(self) -> bool {
        matches!(self, Mode::Story(_) | Mode::Visit(_))
    }
}

/// What the player knows about a fault.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Known { No, Seen, Heard }

/// A postcard that lies on the counter: its number, since when, and since when it flies to the others.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Post { letter: usize, since: f32, away: Option<f32> }

#[derive(Clone, Copy, Debug, PartialEq)]
enum Start { New, Again, Resume }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sheet { Pause, Win, Note }

/// The last steps with a mended object.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Stage { Paint, Seal, Admire }

/// The sticker on its way from the roll to the object.
#[derive(Default)]
struct Seal {
    place: Option<paint::Place>,
    /// Under the finger, in points.
    held: Option<Vec2>,
    /// From where it flies, and for how long already.
    fly: Option<(Vec2, f32)>,
}

/// What the curtain opens to.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Next { Title, Open(Mode, Start), Go(Screen) }

/// State of the self update, reported by the platform.
#[derive(Clone, Debug, PartialEq)]
pub enum Update { None, Loading(String, f32), Installing, Failed }

/// The button that looks for a new version, and the answer it shows.
#[derive(Clone, Debug, PartialEq)]
pub enum Check { Idle, Looking, Latest(String), Failed }

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub music: f32,
    pub sound: f32,
    pub track: usize,
    /// Light of the workshop, or none to use the one that belongs to the object.
    pub mood: Option<usize>,
    /// The hero is a woman.
    pub woman: bool,
    pub lang: usize,
    pub haptics: bool,
    /// Evening in the workshop, and dark cards.
    pub dark: bool,
}

pub struct App {
    gfx: Option<Gfx>,
    canvas: Canvas,
    bench: Bench,
    screen: Screen,
    mode: Mode,
    sheet: Option<Sheet>,
    sheet_k: f32,
    /// The sheet to draw while it fades out.
    closing: Sheet,
    screen_k: f32,
    /// Runs from 0 to 1 while a new bench replaces the old one behind a curtain.
    curtain: Option<(f32, Next)>,
    pub settings: Settings,
    lang: Lang,
    /// Next chapter of the story.
    chapter: usize,
    mended: HashSet<String>,
    /// Coins, purchases, paint and finds.
    pub keep: Keep,
    palette: paint::Panel,
    /// Pictures of objects that look different now.
    stale: Vec<usize>,
    found: Option<secrets::Card>,
    room: Room,
    /// Coins for the last repair, and since when they are shown.
    wages: (u32, f32),
    size: (i32, i32),
    density: f32,
    insets: [f32; 4],
    touches: VecDeque<(Touch, i32, Vec2)>,
    fingers: HashMap<i32, Vec2>,
    on_bench: bool,
    scroll: (f32, f32),
    dragging: Option<(Vec2, bool)>,
    rng: Rng,
    time: f32,
    pub cues: Vec<Cue>,
    dirty: bool,
    save: bool,
    win_at: Option<f32>,
    pub update: Update,
    /// None where the platform cannot update the game itself.
    pub check: Option<Check>,
    ask: bool,
    pub tier: u8,
    slow: (f32, u32),
    awake: f32,
    slider: Option<u32>,
    /// What the table shows at the moment.
    painted: Option<(usize, Surface, bool, &'static str)>,
    season: Option<Season>,
    /// Seconds without a touch or a movement, and how visible the weather is.
    rest: f32,
    weather: f32,
    /// Seconds since the game started, and what is shown then.
    intro: f32,
    stage: Stage,
    seal: Seal,
    logo: Intro,
    road: Road,
    stop: Stop,
    /// Seconds on the road, whether the film was seen, and what follows it.
    ride: f32,
    seen: bool,
    after: Next,
    /// How much the man is chosen instead of the woman, and how fast that changes.
    hero: (f32, f32),
    /// The first line waits until the customer is there.
    unsaid: bool,
    /// Seconds since the words of this line began to appear.
    said: f32,
    /// Seconds since the screen was opened: things on it appear one after another.
    since: f32,
    faults: Vec<(String, Fault)>,
    /// Which of `faults` were found already.
    known: Vec<Known>,
    ear: Ear,
    /// What the ear has just found, and for how long that is shown.
    news: (String, f32),
    post: Option<Post>,
    /// The present that gets another place in the van.
    present: Option<usize>,
    /// A repair that was put aside, see `keep_work`.
    work: String,
    /// The tool shown at the top, and how visible it is.
    tool: (Option<Tool>, f32),
    say: Option<String>,
    /// Set by the platform while a voice speaks: the music gets quieter.
    pub speaking: bool,
}

/// Numbers of the pictures of presents and postcards; objects and wares come before them.
const GIFTS: usize = 1200;
const CARDS: usize = 1300;

/// Seconds after which only the cat still moves now and then.
const RESTLESS: f32 = 45.0;

/// Where the object belongs, its faults and the state of its parts.
struct Kept<'a> { mode: Mode, faults: Vec<(String, Fault)>, known: Vec<Known>, state: &'a str }

impl App {
    /// `locale` is a language code such as "ru", `save` what `take_save` returned earlier.
    pub fn new(locale: &str, save: &str, seed: u32) -> App {
        let kv: HashMap<&str, &str> = save.lines().filter_map(|l| l.split_once('=')).collect();
        let num = |k: &str, d: f32| kv.get(k).and_then(|v| v.parse::<f32>().ok()).filter(|v| v.is_finite()).unwrap_or(d);
        let settings = Settings {
            music: num("music", 0.7).clamp(0.0, 1.0),
            sound: num("sound", 0.8).clamp(0.0, 1.0),
            track: (num("track", 0.0) as usize).min(TRACKS.len() - 1),
            mood: Some(num("mood", -1.0)).filter(|m| *m >= 0.0).map(|m| (m as usize).min(THEMES.len() - 1)),
            woman: num("woman", 1.0) > 0.0,
            lang: Lang::find(kv.get("lang").unwrap_or(&locale)),
            haptics: num("haptics", 1.0) > 0.0,
            dark: num("dark", 0.0) > 0.0,
        };
        let mended: HashSet<String> = kv.get("mended").map(|m| m.split(',').filter(|s| !s.is_empty()).map(String::from).collect()).unwrap_or_default();
        let mut keep = Keep::load(|k| kv.get(k).copied());
        if !kv.contains_key("coins") {
            // Saved before there were coins.
            keep.coins = room::welcome(mended.len());
        }
        App {
            gfx: None, canvas: Canvas::new(), bench: title_bench(), screen: Screen::Title, mode: Mode::Free(0), sheet: None, sheet_k: 0.0, closing: Sheet::Pause, screen_k: 0.0,
            curtain: None, lang: Lang::new(settings.lang), settings, chapter: (num("chapter", 0.0) as usize).min(CHAPTERS.len()), mended, keep, palette: paint::Panel::default(), stale: vec![], found: None, room: Room::default(), wages: (0, 0.0),
            size: (1, 1), density: 1.0, insets: [0.0; 4], touches: VecDeque::new(), fingers: HashMap::new(), on_bench: false, scroll: (0.0, 0.0), dragging: None,
            rng: Rng(seed | 1), time: 0.0, cues: vec![], dirty: true, save: false, win_at: None, update: Update::None, check: None, ask: false, tier: num("tier", 2.0).clamp(0.0, 2.0) as u8,
            slow: (0.0, 0), awake: 1.0, slider: None, painted: None, season: None, rest: 0.0, weather: 0.0, intro: 0.0, stage: Stage::Admire, seal: Seal::default(), logo: Intro::default(), road: Road::default(), stop: Stop::default(), ride: 0.0, seen: num("road", 0.0) > 0.0, after: Next::Title, hero: (0.0, 0.0), unsaid: false, said: 0.0, since: 9.0, faults: vec![], known: vec![], ear: Ear::default(), news: (String::new(), 0.0), post: None, present: None, work: kv.get("work").unwrap_or(&"").to_string(), tool: (None, 0.0), say: None, speaking: false,
        }
    }

    fn saved(&self) -> String {
        let s = &self.settings;
        let mut mended: Vec<_> = self.mended.iter().map(String::as_str).collect();
        mended.sort_unstable();
        format!(
            "music={}\nsound={}\ntrack={}\nmood={}\nwoman={}\nlang={}\nhaptics={}\ndark={}\nchapter={}\nmended={}\ntier={}\nroad={}\nwork={}\n{}",
            s.music, s.sound, s.track, s.mood.map_or(-1, |m| m as i32), i32::from(s.woman), LANGUAGES[s.lang].code, i32::from(s.haptics), i32::from(s.dark), self.chapter, mended.join(","), self.tier, i32::from(self.seen), self.work, self.keep.save()
        )
    }

    /// Text to store when something worth keeping changed.
    pub fn take_save(&mut self) -> Option<String> {
        std::mem::take(&mut self.save).then(|| self.saved())
    }

    /// # Safety
    /// A context with OpenGL ES 2.0 has to be current. Everything is created anew.
    pub unsafe fn attach(&mut self, gl: glow::Context) -> Result<(), String> {
        let mut gfx = Gfx::new(gl, self.tier)?;
        self.painted = None;
        self.logo.forget();
        self.road.forget();
        self.stop.forget();
        self.room.forget();
        self.bench.attach(&mut gfx);
        self.canvas.forget_glyphs();
        self.gfx = Some(gfx);
        self.paint();
        Ok(())
    }

    /// The date of the device; anything that is no date means no season.
    pub fn set_date(&mut self, month: u32, day: u32) {
        self.season = Season::of(month, day);
        self.painted = None;
        self.paint();
    }

    /// Starts with the logo. Any touch skips it.
    pub fn play_intro(&mut self) {
        self.go(Screen::Intro);
        self.intro = 0.0;
        self.paint();
    }

    /// Size in pixels, pixels per point and covered borders (left, top, right, bottom) in pixels.
    pub fn resize(&mut self, w: i32, h: i32, density: f32, insets: [f32; 4]) {
        let short = w.min(h) as f32;
        self.size = (w.max(1), h.max(1));
        self.density = density.clamp(short / 560.0, short / 340.0);
        self.insets = insets;
        let s = self.density;
        self.canvas.s = s;
        self.canvas.size = vec2(w as f32, h as f32) / s;
        let [l, t, r, b] = insets.map(|v| v / s);
        self.canvas.safe = rect(l, t, w as f32 / s - l - r, h as f32 / s - t - b);
        self.bench.resize(w as f32, h as f32, s);
        self.dirty = true;
    }

    pub fn touch(&mut self, kind: Touch, id: i32, x: f32, y: f32) {
        self.touches.push_back((kind, id, vec2(x, y)));
        self.awake = 1.0;
    }

    /// The back button. Returns false when the app should close.
    pub fn back(&mut self) -> bool {
        self.dirty = true;
        if self.found.as_mut().is_some_and(|f| f.touch()) {
            return true;
        }
        match (self.screen, self.sheet) {
            (_, Some(Sheet::Pause | Sheet::Note)) => self.sheet = None,
            (Screen::Title, _) => return false,
            (Screen::Work, None) if self.ear.on => self.ear = Ear::default(),
            (Screen::Work, None) => self.sheet = Some(Sheet::Pause),
            (Screen::Show, None) if self.palette.open => self.palette.open = false,
            (Screen::Show, None) => self.admired(),
            (Screen::Finds, _) => self.go(Screen::Shelf),
            (Screen::Shelf, _) => self.go(Screen::Title),
            (Screen::Room, _) if self.room.shop => self.room.shop = false,
            (Screen::Room | Screen::Van, _) => self.go(Screen::Title),
            // The game goes on where the film would have led to.
            (Screen::Road(_), _) => self.arrive(),
            _ => self.leave(),
        }
        true
    }

    pub fn paused(&self) -> bool {
        self.sheet == Some(Sheet::Pause)
    }

    /// Called when the app goes to the background.
    pub fn suspend(&mut self) {
        self.bench.cancel();
        self.ear = Ear::default();
        self.fingers.clear();
        self.touches.clear();
        self.keep_work();
        self.hush();
        self.found = None;
        if self.screen == Screen::Work && self.sheet.is_none() && self.win_at.is_none() {
            self.sheet = Some(Sheet::Pause);
        }
        self.dirty = true;
    }

    /// Resolution relative to the screen that suits the speed of the device.
    pub fn render_scale(&self) -> f32 {
        [0.62, 0.8, 1.0][self.tier as usize]
    }

    pub fn pixels(&self) -> Option<Vec<u8>> {
        Some(self.gfx.as_ref()?.read(self.size.0, self.size.1))
    }

    pub fn calls(&self) -> u32 {
        self.gfx.as_ref().map_or(0, |g| g.calls)
    }

    // --- navigation -------------------------------------------------------

    fn go(&mut self, s: Screen) {
        self.screen = s;
        self.palette.open = false;
        self.screen_k = 0.0;
        self.since = 0.0;
        self.sheet = None;
        self.scroll.1 = 0.0;
    }

    /// Closes the curtain, and opens it for something else.
    fn pass(&mut self, to: Next) {
        self.curtain = Some((0.0, to));
    }

    /// After the logo: the first time everybody sees who travels, and how it began.
    fn enter(&mut self) {
        if self.seen {
            self.pass(Next::Title);
        } else {
            let new = self.chapter == 0 && self.mended.is_empty() && self.kept().is_none();
            self.choose(if new { Next::Open(Mode::Story(0), Start::New) } else { Next::Title });
        }
    }

    fn choose(&mut self, after: Next) {
        self.after = after;
        self.hero = (f32::from(!self.settings.woman), 0.0);
        self.pass(Next::Go(Screen::Hero));
    }

    /// The end of a film or a trip.
    fn arrive(&mut self) {
        if self.curtain.is_some() {
            return;
        }
        if self.screen == Screen::Road(Ride::Film) {
            self.seen = true;
            self.save = true;
        }
        self.pass(self.after);
    }

    /// Drives to the place of a chapter.
    fn travel(&mut self, chapter: usize) {
        if let Some(v) = story::due(chapter, |id| self.keep.visits.contains(id)).filter(|_| self.seen) {
            // Something happens first.
            let to = Next::Open(Mode::Visit(v), Start::New);
            self.after = to;
            let halt = VISITS[v].van && VISITS[v].before == chapter;
            self.pass(if halt { Next::Go(Screen::Road(Ride::Halt(chapter - 1, chapter))) } else { to });
            return;
        }
        if chapter >= CHAPTERS.len() {
            self.pass(Next::Title);
            return;
        }
        // The van has just been mended halfway.
        let rest = matches!(self.mode, Mode::Visit(v) if VISITS[v].van && VISITS[v].before == chapter);
        let to = Next::Open(Mode::Story(chapter), Start::New);
        if !self.seen {
            self.choose(to);
        } else if chapter == 0 && self.chapter == 0 {
            // The film has just been seen.
            self.pass(to);
        } else if chapter == 0 {
            self.after = to;
            self.pass(Next::Go(Screen::Road(Ride::Film)));
        } else {
            self.after = to;
            self.pass(Next::Go(Screen::Road(if rest { Ride::Rest(chapter - 1, chapter) } else { Ride::Trip(chapter - 1, chapter) })));
        }
    }

    fn leave(&mut self) {
        self.keep_work();
        self.hush();
        self.sheet = None;
        self.pass(Next::Title);
    }

    /// Opens an object behind the curtain.
    pub fn start_story(&mut self, chapter: usize) {
        self.pass(Next::Open(Mode::Story(chapter.min(CHAPTERS.len() - 1)), Start::New));
    }

    pub fn start_free(&mut self, level: usize) {
        self.pass(Next::Open(Mode::Free(level), Start::New));
    }

    /// Goes on with the repair that was put aside.
    pub fn carry_on(&mut self) {
        if let Some(mode) = self.kept().map(|k| k.mode) {
            self.pass(Next::Open(mode, Start::Resume));
        }
    }

    /// Shows a mended object once more.
    pub fn start_look(&mut self, level: usize) {
        self.pass(Next::Open(Mode::Look(level), Start::New));
    }

    /// Remembers a repair that is not finished yet.
    fn keep_work(&mut self) {
        let r = &self.bench.repair;
        let begun = r.items.iter().any(|i| i.scrapped || i.spots.iter().any(|s| *s > 0.0)) || (0..r.slots.len()).any(|s| r.slots[s].item.is_none() && r.part(s).kind != Kind::Plug);
        if !matches!(self.screen, Screen::Work) || self.bench.alive.is_some() || !begun {
            return;
        }
        let mode = match self.mode { Mode::Story(c) => format!("story|{c}"), Mode::Visit(v) => format!("visit|{}", VISITS[v].talk.id), _ => "free|0".into() };
        let faults: Vec<_> = self.faults.iter().zip(&self.known).map(|((p, f), k)| format!("{p}:{f:?}{}", match k { Known::No => "", Known::Seen => "!", Known::Heard => "*" })).collect();
        self.work = format!("{mode}|{}|{}|{}", r.level.id, faults.join(","), r.save());
        self.save = true;
    }

    /// The repair that was put aside.
    fn kept(&self) -> Option<Kept<'_>> {
        let f: Vec<&str> = self.work.split('|').collect();
        let [kind, chapter, id, faults, state] = f[..] else { return None };
        let level = levels::index(id)?;
        let parts = levels::ALL[level]().parts;
        let known = faults.split(',').map(|f| if f.ends_with('*') { Known::Heard } else if f.ends_with('!') { Known::Seen } else { Known::No }).collect();
        let faults: Option<Vec<(String, Fault)>> = faults.split(',').map(|f: &str| {
            let (p, f) = f.split_once(':')?;
            parts.iter().find(|q| q.id == p)?;
            Some((p.to_string(), Fault::named(f.trim_end_matches(['*', '!']))?))
        }).collect();
        let mode = if kind == "visit" {
            Mode::Visit(VISITS.iter().position(|v| v.talk.id == chapter && v.talk.level == id)?)
        } else if kind == "story" { Mode::Story(chapter.parse::<usize>().ok().filter(|c| CHAPTERS.get(*c).is_some_and(|c| c.level == id))?) } else { Mode::Free(level) };
        Some(Kept { mode, faults: faults?, known, state })
    }

    /// Mood and table of what is on the bench.
    fn place(&self) -> (usize, Surface) {
        if self.screen == Screen::Intro {
            // The table of the icon.
            return (1, Surface::Tiles);
        }
        let (surface, mood) = self.bench.repair.level.place;
        (self.settings.mood.unwrap_or(mood), surface)
    }

    /// What surrounds the object on the bench.
    fn scene(&self) -> Option<Scene> {
        if self.screen == Screen::Intro { None } else { scene::of(self.bench.repair.level.id) }
    }

    fn mood(&self) -> theme::Theme {
        let mut t = THEMES[self.place().0];
        if let Some(table) = self.scene().and_then(|s| s.table).filter(|_| self.settings.mood.is_none()) {
            t = t.on(table);
        }
        if self.settings.dark { t.night() } else { t }
    }

    fn paint(&mut self) {
        let (t, surface) = self.place();
        let (now, mood) = (Some((t, surface, self.settings.dark, if self.screen == Screen::Intro { "" } else { self.bench.repair.level.id })), self.mood());
        if self.painted != now {
            let art = self.scene().map(|s| s.picture());
            if let Some(g) = &mut self.gfx {
                let mut px = theme::table(&mood, surface, art.as_deref());
                if let Some(s) = self.season.filter(|_| self.screen != Screen::Intro) {
                    season::dress(&mut px, s, self.settings.dark);
                }
                g.paint_table(&px);
                self.painted = now;
            }
        }
        self.dirty = true;
    }

    // --- voices -----------------------------------------------------------

    /// A recording to play now, or an empty text to be silent. See docs/VOICES.md.
    pub fn take_say(&mut self) -> Option<String> {
        self.say.take()
    }

    /// Whether the player asked to look for a new version.
    pub fn take_check(&mut self) -> bool {
        std::mem::take(&mut self.ask)
    }

    /// The answer of the platform. It matters only to a player who asked.
    pub fn checked(&mut self, answer: Check) {
        if self.check == Some(Check::Looking) {
            self.check = Some(answer);
        }
    }

    fn hush(&mut self) {
        self.say = Some(String::new());
    }

    /// The conversation that belongs to what is on the bench.
    fn meeting(&self) -> Option<Meeting> {
        match self.mode {
            Mode::Story(c) => Some(Meeting::chapter(c)),
            Mode::Visit(v) => Some(VISITS[v].talk),
            _ => None,
        }
    }

    fn speak(&mut self, outro: bool, line: usize) {
        let Some(m) = self.meeting() else { return };
        let who = m.lines(outro)[line].0;
        self.say = Some(format!("voice/{}/{}.ogg", LANGUAGES[self.settings.lang].code, story::line_id(m.id, outro, line, (who == Who::You).then_some(self.settings.woman))));
        if story::line_id(m.id, outro, line, None) == "radio-out-3" {
            // The song of Leon, from the radio.
            self.cues.push(Cue::Voice(Voice::Song));
        }
    }

    /// Who speaks and what, in the language of the player. The hero remembers how a thing was painted.
    fn words(&self, m: &Meeting, outro: bool, line: usize) -> Option<(Who, String)> {
        let (who, text) = *m.lines(outro).get(line)?;
        let memory = if let Mode::Visit(v) = self.mode { VISITS[v].memory } else { None };
        let (Some([painted, plain]), true) = (memory, text.is_empty()) else { return Some((who, self.lang.t(text).to_string())) };
        let paint = self.keep.looks.get(m.level).and_then(|l| l.paint).and_then(paint::colour_name);
        Some((who, paint.map_or_else(|| self.lang.t(plain).to_string(), |c| self.lang.with(painted, c))))
    }

    /// Whoever takes a part out or begins to work on it has found it as well.
    fn notice(&mut self) {
        let r = &self.bench.repair;
        let hint = match self.bench.hint { Some(Action::Rub(i)) => Some(r.items[i].part), Some(Action::Remove(s) | Action::Install(_, s)) => Some(s), _ => None };
        for ((part, f), known) in self.faults.iter().zip(&mut self.known).filter(|k| *k.1 == Known::No) {
            let Some(s) = r.level.parts.iter().position(|p| p.id == *part) else { continue };
            let out = r.slots[s].item.is_none() && *f != Fault::Loose || *f == Fault::Loose && r.slots[s].item.is_some();
            let begun = r.items.iter().any(|i| i.part == s && (i.scrapped || i.spots.iter().any(|v| *v > 0.0)));
            if out || begun || hint == Some(s) {
                *known = Known::Seen;
            }
        }
    }

    /// Listens where the finger is.
    fn listen(&mut self, dt: f32) -> bool {
        self.news.1 = (self.news.1 - dt).max(0.0);
        if self.screen != Screen::Work || self.sheet.is_some() || self.bench.alive.is_some() {
            self.ear = Ear::default();
            return false;
        }
        self.notice();
        let near = self.ear.at.and_then(|p| {
            let parts = &self.bench.repair.level.parts;
            let unknown = self.faults.iter().enumerate().filter(|(i, _)| self.known[*i] == Known::No).filter_map(|(i, f)| Some((i, parts.iter().position(|p| p.id == f.0)?, f.1)));
            self.bench.hear(p * self.canvas.s, unknown)
        });
        let (play, sure) = self.ear.update(dt, near.map(|(i, f, d)| (i, f, d / self.canvas.s)));
        if let Some((sound, loud)) = play {
            self.cues.push(Cue::Listen(sound, loud));
        }
        if let Some(i) = sure {
            self.hear(i);
        }
        self.ear.on || self.news.1 > 0.0
    }

    /// The ear has found a fault.
    fn hear(&mut self, i: usize) {
        self.known[i] = Known::Heard;
        let (part, f) = &self.faults[i];
        if let Some(s) = self.bench.repair.level.parts.iter().position(|p| p.id == *part) {
            let name = self.lang.t(self.bench.repair.level.parts[s].name).to_lowercase();
            self.news = (format!("{}: {name}. {}", self.lang.t(ear::Sound::of(*f).text()), self.lang.t(note::verb(*f))), 3.2);
            self.bench.point_out(s);
        }
        self.cues.push(Cue::Healed);
        if !self.known.contains(&Known::No) {
            let all = self.known.iter().all(|k| *k == Known::Heard);
            self.news = (if all { self.lang.with("Everything found by ear! +{} coins", &ear::BONUS.to_string()) } else { self.lang.t("Everything found").to_string() }, 4.0);
            if all {
                self.keep.coins += ear::BONUS;
                self.save = true;
            }
            self.ear = Ear::default();
        }
    }

    /// The music makes room for the ear.
    pub fn listening(&self) -> bool {
        self.ear.on
    }

    /// An object with the paint and the sticker the player gave it.
    fn level(&self, i: usize) -> crate::model::Level {
        let mut level = levels::ALL[i]();
        if let Some(look) = self.keep.looks.get(level.id) {
            paint::apply(&mut level, look);
        }
        level
    }

    /// Something hidden in the object appears once the part above it is out.
    fn look_inside(&mut self) {
        let r = &self.bench.repair;
        if self.screen != Screen::Work || self.sheet.is_some() || self.curtain.is_some() || self.found.is_some() || self.bench.locked {
            return;
        }
        let Some(i) = secrets::of(r.level.id).filter(|_| !self.keep.finds.contains(r.level.id)) else { return };
        let Some(slot) = r.level.parts.iter().position(|p| p.id == secrets::ALL[i].under) else { return };
        if r.slots[slot].item.is_none() && self.bench.calm() {
            self.found = Some(secrets::Card::found(i, self.bench.spot_of(slot) / self.canvas.s));
            self.keep.finds.insert(r.level.id.to_string());
            self.cues.push(Cue::Healed);
            self.save = true;
        }
    }

    fn open(&mut self, to: Option<(Mode, Start)>) {
        let mut state = None;
        let mut bench = match to {
            None => title_bench(),
            Some((mode, start)) => {
                let i = match mode {
                    Mode::Story(c) => levels::index(CHAPTERS[c].level).expect("level of the chapter"),
                    Mode::Visit(v) => levels::index(VISITS[v].talk.level).expect("level of the visit"),
                    Mode::Free(i) | Mode::Look(i) => i,
                };
                let mut level = self.level(i);
                if !matches!(mode, Mode::Look(_)) {
                    // The guarantee is put on again when the work is done.
                    let look = crate::keep::Look { sticker: None, ..self.keep.looks.get(level.id).copied().unwrap_or_default() };
                    level = levels::ALL[i]();
                    paint::apply(&mut level, &look);
                }
                let kept = if start == Start::Resume { self.kept().map(|k| (k.faults, k.known, k.state.to_string())) } else { None };
                self.known.clear();
                self.faults = match (mode, kept) {
                    (_, Some(k)) => { state = Some(k.2); self.known = k.1; k.0 }
                    (Mode::Visit(v), _) => VISITS[v].faults.iter().map(|f| (f.0.to_string(), f.1)).collect(),
                    (Mode::Look(_), _) => vec![],
                    (Mode::Story(_), _) => level.faults.iter().map(|f| (f.0.to_string(), f.1)).collect(),
                    (Mode::Free(_), _) if start == Start::Again => std::mem::take(&mut self.faults),
                    (Mode::Free(_), _) => random_faults(&level, &mut self.rng),
                };
                let f: Vec<_> = self.faults.iter().map(|f| (f.0.as_str(), f.1)).collect();
                // The first customer tells everything, later the player listens.
                self.known.resize(f.len(), if mode == Mode::Story(0) { Known::Seen } else { Known::No });
                let past = self.keep.past.get(level.id).filter(|_| matches!(mode, Mode::Visit(_)));
                let mut b = Bench::again(level, &f, past.map_or(&[], Vec::as_slice));
                if let Some(s) = &state {
                    b.repair.load(s);
                }
                b.guide = mode == Mode::Story(0);
                b
            }
        };
        bench.style = rack::Style::of(&self.keep);
        bench.help = rack::Help::of(&self.keep);
        if let Some(gfx) = &mut self.gfx {
            self.bench.release(gfx);
            bench.attach(gfx);
        }
        bench.resize(self.size.0 as f32, self.size.1 as f32, self.density);
        self.bench = bench;
        if self.screen == Screen::Intro {
            // Or the table of the logo would stay.
            self.screen = Screen::Title;
        }
        self.paint();
        self.win_at = None;
        self.found = None;
        self.post = None;
        self.ear = Ear::default();
        self.news.1 = 0.0;
        match to {
            None => self.go(Screen::Title),
            Some((mode, _)) => {
                self.mode = mode;
                self.stage = Stage::Admire;
                if let Mode::Look(_) = mode {
                    self.bench.play_again();
                    self.go(Screen::Show);
                } else if let (Some(m), None) = (self.meeting(), state) {
                    self.bench.locked = true;
                    self.go(Screen::Talk { outro: false, line: 0 });
                    self.stop.chapter = self.chapter;
                    self.stop.enter(m, false);
                    if let Mode::Story(c) = mode {
                        self.post = LETTERS.iter().position(|l| l.before == c).map(|letter| Post { letter, since: 0.0, away: None });
                    }
                    self.unsaid = true;
                } else {
                    self.go(Screen::Work);
                }
            }
        }
    }

    // --- one frame --------------------------------------------------------

    /// Handles input, draws a picture if something changed and returns whether to go on.
    pub fn frame(&mut self, dt: f32) -> bool {
        let real = dt;
        let dt = dt.clamp(0.0, 0.05);
        self.time += dt;
        self.input();
        let frozen = self.sheet == Some(Sheet::Pause);
        let mut busy = if frozen { false } else { self.bench.update(dt) };
        // The logo takes equally long on slow devices.
        busy |= self.animate(dt) | self.play_logo(real.clamp(0.0, 0.25));
        if self.screen == Screen::Room {
            self.room.update(dt, self.keep.coins);
            busy = true;
        }
        busy |= self.visit(dt) | self.listen(dt);
        self.finishing(dt);
        self.cues.append(&mut self.bench.cues);
        self.look_inside();
        if self.bench.alive.is_some() && self.screen == Screen::Work && self.win_at.is_none() {
            self.win_at = Some(self.time + 1.5);
        }
        if self.win_at.is_some_and(|t| self.time > t) && self.screen == Screen::Work && self.sheet.is_none() && self.curtain.is_none() {
            self.finished();
        }
        busy |= self.update != Update::None || self.scroll.1.abs() > 2.0;
        self.rest = if busy || !self.fingers.is_empty() { 0.0 } else { self.rest + real.min(10.0) };
        let shown = if self.rest < RESTLESS - 4.0 { 1.0 } else { -1.0 };
        self.weather = (self.weather + dt * 0.5 * shown).clamp(0.0, 1.0);
        self.awake = if busy || !self.fingers.is_empty() { 0.35 } else { self.awake - dt };
        if self.dirty || self.awake > 0.0 || !self.touches.is_empty() || self.nap().is_some() {
            self.dirty = false;
            self.draw();
            self.pace(real, busy);
        }
        self.awake > 0.0 || self.dirty
    }

    /// When nothing needs a new picture at once: seconds until the cat and the weather would like one.
    /// They go on slowly for a while, then only the cat stirs now and then, and at last everything rests.
    pub fn nap(&self) -> Option<f32> {
        if matches!(self.screen, Screen::Hero | Screen::Road(_) | Screen::Talk { .. } | Screen::Note | Screen::Van) && self.rest < 600.0 {
            // People breathe and blink.
            return Some(0.033);
        }
        let still = matches!(self.screen, Screen::Shelf | Screen::Intro) || self.sheet.is_some() || !(self.bench.lively() || self.season.is_some());
        if still || self.rest > 600.0 && !self.bench.stirs() {
            return None;
        }
        const STEP: f32 = 0.033;
        if self.rest < RESTLESS || self.bench.stirs() {
            return Some(STEP);
        }
        let k = self.rest % 9.0;
        Some(if k < 1.8 { STEP } else { 9.0 - k })
    }

    fn animate(&mut self, dt: f32) -> bool {
        let step = |v: &mut f32, goal: f32, speed: f32| {
            let old = *v;
            *v = if goal > *v { (*v + dt * speed).min(goal) } else { (*v - dt * speed).max(goal) };
            old != *v
        };
        let tool = self.bench.using();
        if tool.is_some() {
            self.tool.0 = tool;
        }
        step(&mut self.tool.1, f32::from(tool.is_some()), 6.0);
        let mut busy = step(&mut self.sheet_k, f32::from(self.sheet.is_some()), 5.0) | self.canvas.tick(dt);
        busy |= self.since < 1.2;
        self.since += dt;
        self.said += dt;
        if self.sheet == Some(Sheet::Win) && self.wages.1 < 1.5 {
            self.wages.1 += dt;
            busy = true;
        }
        busy |= step(&mut self.screen_k, 1.0, 3.6);
        busy |= self.palette.update(dt);
        if let Some(f) = &mut self.found {
            busy = true;
            if !f.update(dt) {
                self.found = None;
            }
        }
        if self.dragging.is_none() {
            self.scroll.0 += self.scroll.1 * dt;
            self.scroll.1 *= (-dt * 4.0).exp();
        }
        if let Some((k, to)) = self.curtain {
            let next = k + dt * 2.6;
            if k < 0.5 && next >= 0.5 {
                match to {
                    Next::Title => self.open(None),
                    Next::Open(mode, start) => self.open(Some((mode, start))),
                    Next::Go(screen) => self.turn_to(screen),
                }
            }
            self.curtain = (next < 1.0).then_some((next, to));
            busy = true;
        }
        busy
    }

    fn turn_to(&mut self, screen: Screen) {
        match screen {
            Screen::Talk { outro: true, .. } => if let Some(m) = self.meeting() {
                self.stop.chapter = self.chapter;
                self.stop.enter(m, true);
                self.said = 0.0;
            },
            Screen::Work => self.bench.locked = false,
            Screen::Room => {
                self.scroll = (0.0, 0.0);
                self.room.enter(&self.keep);
                (self.room.shop, self.room.page) = (true, 2);
            }
            Screen::Van => {
                self.stop.chapter = self.chapter;
                self.stop.furnish(self.chapter.saturating_sub(1));
                self.present = None;
            }
            _ => {}
        }
        self.ride = 0.0;
        self.go(screen);
    }

    /// Moves the customers. Returns whether something important moves.
    fn visit(&mut self, dt: f32) -> bool {
        match self.screen {
            Screen::Hero => {
                let goal = f32::from(!self.settings.woman);
                for _ in 0..4 {
                    self.hero.1 += ((goal - self.hero.0) * 190.0 - self.hero.1 * 17.0) * dt * 0.25;
                    self.hero.0 += self.hero.1 * dt * 0.25;
                }
                self.ride += dt;
                self.hero.1.abs() > 0.02
            }
            Screen::Talk { outro, line } => {
                let Some(m) = self.meeting() else { return false };
                if let Some(p) = &mut self.post {
                    // The customer comes when the postcard has been read.
                    p.since += dt;
                    if let Some(a) = &mut p.away {
                        *a += dt;
                    }
                    if p.away.is_some_and(|a| a > 0.45) {
                        self.post = None;
                        self.cues.push(Cue::Snap);
                    }
                    return true;
                }
                let was = self.stop.ready();
                self.stop.update(dt, &mut self.cues);
                if self.unsaid && self.stop.ready() {
                    self.unsaid = false;
                    self.speak(false, 0);
                }
                if !was && self.stop.ready() {
                    // Now the first words appear.
                    self.screen_k = 0.0;
                    self.said = 0.0;
                }
                if self.sheet.is_none() {
                    if let Some((who, text)) = self.words(&m, outro, line) {
                        self.stop.say(who, story::line_id(m.id, outro, line, None), &text);
                    }
                }
                !self.stop.ready() || self.said < 3.0 || self.stop.speaking()
            }
            Screen::Note | Screen::Van => {
                self.stop.update(dt, &mut self.cues);
                self.since < 3.0
            }
            _ => false,
        }
    }

    fn play_logo(&mut self, dt: f32) -> bool {
        if let Screen::Road(ride) = self.screen {
            let old = self.ride;
            self.ride += dt;
            road::cues(ride, old, self.ride, &mut self.cues);
            if ride != Ride::Film && self.ride > road::TRIP_END {
                self.arrive();
            }
            return self.ride < road::FILM_END;
        }
        if self.screen != Screen::Intro {
            return false;
        }
        let (old, now) = (self.intro, self.intro + dt);
        self.intro = now;
        intro::cues(old, now, &mut self.cues);
        if now > intro::END && self.curtain.is_none() {
            self.enter();
        }
        true
    }

    fn finished(&mut self) {
        let level = &self.bench.repair.level;
        let faults: Vec<_> = self.faults.iter().map(|f| (f.0.as_str(), f.1)).collect();
        let coins = room::pay(self.mended.insert(level.id.to_string()), effort(level, &faults));
        self.keep.coins += coins;
        self.wages = (coins, 0.0);
        if self.mode == Mode::Story(self.chapter) {
            self.chapter += 1;
        }
        if let Mode::Visit(v) = self.mode {
            self.keep.visits.insert(VISITS[v].talk.id.to_string());
        }
        // What was glued or patched stays that way until the part is replaced.
        let mut past = self.keep.past.remove(level.id).unwrap_or_default();
        past.retain(|p| faults.iter().all(|f| f.0 != p.0));
        past.extend(self.faults.iter().filter(|f| matches!(f.1, Fault::Cracked | Fault::Hole)).cloned());
        self.keep.past.insert(level.id.to_string(), past);
        self.work.clear();
        self.save = true;
        self.stage = Stage::Paint;
        let id = self.bench.repair.level.id;
        let plain = levels::ALL[levels::index(id).unwrap_or(0)]();
        self.bench.start_coat(&plain, self.keep.looks.get(id).and_then(|l| l.paint));
        self.go(Screen::Show);
    }

    /// Paint, sticker, and then the object shows what it can do.
    fn finishing(&mut self, dt: f32) {
        if self.screen != Screen::Show {
            return;
        }
        if self.stage == Stage::Paint && self.bench.coat.is_none() {
            self.stage = Stage::Seal;
            self.since = 0.0;
            self.cues.push(Cue::Healed);
            let place = paint::place(&self.bench.repair.level);
            self.bench.sparkle(self.canvas.size * 0.5 * self.canvas.s, 16);
            if let Some(p) = &place {
                self.bench.show_side(p.2 * Vec3::Z);
            }
            self.seal = Seal { place, ..Seal::default() };
        }
        if let (Stage::Seal, Some((_, t))) = (self.stage, &mut self.seal.fly) {
            *t += dt;
            if *t >= 0.5 {
                self.stick();
            }
        }
    }

    /// Now there is a guarantee on it.
    fn stick(&mut self) {
        let id = self.bench.repair.level.id;
        let i = levels::index(id).unwrap_or(0);
        if let Some(at) = self.seal_target(&self.canvas) {
            self.bench.sparkle(at.0 * self.canvas.s, 10);
        }
        self.keep.looks.entry(id.to_string()).or_default().sticker = Some(paint::GUARANTEE);
        self.bench.recolour(self.level(i));
        self.bench.play_again();
        self.stale.push(i);
        self.cues.extend([Cue::Snap, Cue::Win]);
        self.seal = Seal::default();
        self.stage = Stage::Admire;
        self.since = 0.0;
        self.save = true;
    }

    /// Where the sticker belongs, and its radius, in points.
    fn seal_target(&self, c: &Canvas) -> Option<(Vec2, f32)> {
        let (part, at, turn, r) = self.seal.place?;
        let mid = self.bench.point_of(part, at) / c.s;
        let edge = self.bench.point_of(part, at + turn * Vec3::Y * r) / c.s;
        Some((mid, mid.distance(edge).max(8.0)))
    }

    /// Where the roll of stickers lies.
    fn seal_home(c: &Canvas) -> Vec2 {
        let done = wide_button(c);
        vec2(done.center().x, done.y - 66.0)
    }

    /// The player has looked at the mended object long enough.
    fn admired(&mut self) {
        match self.mode {
            Mode::Story(_) | Mode::Visit(_) if self.curtain.is_none() => {
                self.bench.drop_coat();
                self.bench.locked = true;
                self.pass(Next::Go(Screen::Talk { outro: true, line: 0 }));
                self.speak(true, 0);
            }
            Mode::Story(_) | Mode::Visit(_) => {}
            Mode::Free(_) => {
                self.bench.drop_coat();
                self.stage = Stage::Admire;
                self.sheet = Some(Sheet::Win);
            }
            Mode::Look(_) => self.go(Screen::Shelf),
        }
    }

    /// Lowers the quality on devices that are too slow.
    fn pace(&mut self, dt: f32, busy: bool) {
        if !busy || dt > 0.25 || self.curtain.is_some() || self.time < 3.0 {
            self.slow = (0.0, 0);
            return;
        }
        self.slow.0 += dt;
        self.slow.1 += 1;
        if self.slow.1 >= 100 {
            if self.slow.0 / 100.0 > 0.0235 && self.tier > 0 {
                self.tier -= 1;
                self.save = true;
                if let Some(g) = &mut self.gfx {
                    g.set_tier(self.tier);
                }
            }
            self.slow = (0.0, 0);
        }
    }

    fn input(&mut self) {
        while let Some((kind, id, px)) = self.touches.pop_front() {
            let p = px / self.canvas.s;
            // The bench only works while nothing lies on top of it.
            let free = self.sheet.is_none() && self.curtain.is_none() && matches!(self.screen, Screen::Work | Screen::Show | Screen::Title);
            let ptr = &mut self.canvas.pointer;
            match kind {
                Touch::Down => {
                    self.fingers.insert(id, px);
                    // An open card takes the whole gesture.
                    if self.fingers.len() == 1 && self.found.as_mut().is_some_and(|f| f.touch()) {
                        self.cues.push(Cue::Tap);
                        break;
                    }
                    if self.fingers.len() == 1 {
                        (ptr.pos, ptr.down, ptr.pressed) = (p, true, true);
                        self.dragging = Some((p, false));
                        self.scroll.1 = 0.0;
                        let over = self.over_interface(p);
                        self.on_bench = free && !over;
                        let at = p - vec2(0.0, ear::LIFT);
                        if self.on_bench && self.ear.on {
                            if self.bench.touches(px) || self.bench.touches(at * self.canvas.s) {
                                self.ear.at = Some(at);
                                self.on_bench = false;
                            } else {
                                self.bench.hold(px);
                            }
                        } else if self.on_bench {
                            self.bench.down(px);
                        }
                        // Buttons get to see every press, even if the finger is up again before the next frame.
                        break;
                    }
                }
                Touch::Move => {
                    let Some(f) = self.fingers.get_mut(&id) else { continue };
                    if *f == px {
                        continue;
                    }
                    *f = px;
                    if self.fingers.len() == 1 {
                        let step = p - ptr.pos;
                        ptr.pos = p;
                        if let Some(at) = &mut self.ear.at {
                            *at = p - vec2(0.0, ear::LIFT);
                        }
                        if let Some((start, moving)) = &mut self.dragging {
                            if *moving || start.distance(p) > 8.0 {
                                *moving = true;
                                self.scroll.0 -= step.y;
                                self.scroll.1 = self.scroll.1 * 0.5 - step.y * 60.0 * 0.5;
                                if matches!(self.screen, Screen::Shelf | Screen::Finds | Screen::Room) && self.sheet.is_none() {
                                    self.canvas.let_go();
                                }
                            }
                        }
                        if self.on_bench {
                            self.bench.moved(px);
                        }
                    } else if self.on_bench {
                        let mut f = self.fingers.values();
                        if let (Some(a), Some(b)) = (f.next(), f.next()) {
                            self.bench.pinch(*a, *b);
                        }
                    }
                }
                Touch::Up | Touch::Cancel => {
                    self.fingers.remove(&id);
                    if self.fingers.is_empty() {
                        ptr.down = false;
                        ptr.released = kind == Touch::Up;
                        self.dragging = None;
                        self.slider = None;
                        self.ear.at = None;
                        if self.on_bench {
                            if kind == Touch::Up { self.bench.up() } else { self.bench.cancel() }
                        }
                        self.on_bench = false;
                        break;
                    }
                    if self.on_bench {
                        self.bench.cancel();
                    }
                }
            }
        }
    }

    /// Areas of the bench screen that belong to buttons.
    fn over_interface(&self, p: Vec2) -> bool {
        let s = self.canvas.safe;
        if self.screen == Screen::Title {
            return title_buttons(&self.canvas, true).iter().any(|r| r.grow(6.0).contains(p));
        }
        if self.screen == Screen::Show {
            let done = done_button(&self.canvas);
            let wide = Rect { w: done.w + 58.0, ..done };
            match self.stage {
                Stage::Paint if paint::pots_area(&self.canvas, wide).contains(p) => return true,
                Stage::Seal if App::seal_home(&self.canvas).distance(p) < 58.0 => return true,
                _ => {}
            }
            return wide.grow(6.0).contains(p) || self.palette.open && paint::Panel::area(&self.canvas, done).contains(p);
        }
        self.ear_button().is_some_and(|e| e.distance(p) < 30.0) || self.name_card(&self.canvas).contains(p) || p.y < s.y + 66.0 && (p.x < s.x + 70.0 || p.x > s.x + s.w - 126.0)
    }

    fn set_mood(&mut self, mood: Option<usize>) {
        self.settings.mood = mood;
        self.paint();
        self.save = true;
    }

    fn accent(&self) -> u32 {
        self.mood().accent
    }

    // --- drawing ----------------------------------------------------------

    fn draw(&mut self) {
        let Some(mut gfx) = self.gfx.take() else { return };
        if self.screen == Screen::Shelf {
            self.stale.drain(..).for_each(|i| gfx.forget_picture(i));
            // One picture per frame, so the shelf opens without a pause.
            if let Some(i) = (0..levels::count()).find(|&i| !gfx.has_picture(i)) {
                Bench::portrait(self.level(i), &mut gfx, &THEMES[0], i);
                self.dirty = true;
            }
        }
        if self.screen == Screen::Intro {
            self.logo.draw(&mut gfx, &self.mood(), self.bench.table(), self.size, self.intro);
        } else {
            self.logo.release(&mut gfx);
        }
        let dark = self.settings.dark;
        if self.screen == Screen::Van || self.sheet == Some(Sheet::Win) {
            if let Some(i) = (0..gifts::ALL.len()).find(|i| !gfx.has_picture(GIFTS + i)) {
                room::picture_of(&mut gfx, &(gifts::ALL[i].shapes)(), GIFTS + i, 0.3, -0.35);
                self.dirty = true;
            }
        }
        if let Some(p) = self.post.filter(|p| !gfx.has_picture(CARDS + p.letter)) {
            room::picture_of(&mut gfx, &(places::ALL[LETTERS[p.letter].place].things)(), CARDS + p.letter, 0.2, 0.0);
        }
        let on_the_road = matches!(self.screen, Screen::Hero | Screen::Road(_));
        let at_the_window = matches!(self.screen, Screen::Talk { .. } | Screen::Note | Screen::Van);
        if !on_the_road {
            self.road.release(&mut gfx);
        }
        if !at_the_window {
            self.stop.release(&mut gfx);
        }
        if on_the_road {
            let ride = if let Screen::Road(r) = self.screen { r } else { Ride::Choice(self.hero.0) };
            self.road.hub = self.keep.looks.get("wheel").and_then(|l| l.paint);
            self.road.draw(&mut gfx, self.size, dark, self.settings.woman, ride, self.ride);
        } else if at_the_window {
            self.stop.draw(&mut gfx, self.size, dark, beside(&self.canvas), &self.keep);
        }
        if on_the_road || at_the_window {
            self.room.release(&mut gfx);
        } else if self.screen == Screen::Room {
            let max = self.room.reach(self.canvas.size);
            self.scroll.0 = self.scroll.0.clamp(0.0, max);
            let view = room::View { lang: &self.lang, mended: &self.mended, accent: 0, dark: self.settings.dark, season: self.season.map(|s| s.time), scroll: self.scroll.0 };
            self.dirty |= self.room.draw(&mut gfx, self.size, self.canvas.size, &view, &self.keep);
        } else if self.screen != Screen::Intro {
            self.room.release(&mut gfx);
            self.bench.draw(&mut gfx, &self.mood());
        }
        let mut c = std::mem::take(&mut self.canvas);
        c.begin();
        c.look = if self.settings.dark { DARK } else { LIGHT };
        if !(on_the_road || at_the_window || matches!(self.screen, Screen::Intro | Screen::Room)) {
            self.bench.draw_sparks(&mut c);
            if let Some(s) = self.season.filter(|_| self.screen != Screen::Shelf) {
                season::weather(&mut c, s, self.settings.dark, self.time, self.weather);
                if s.lights {
                    // Just below the buttons, or at the very top.
                    let below = self.screen == Screen::Work && c.size.y > c.size.x;
                    let free = rect(0.0, c.safe.y + if below { 63.0 } else { 0.0 }, c.size.x, c.safe.h);
                    season::lights(&mut c, free, if below { 13.0 } else { 20.0 }, self.time, 1.0);
                }
            }
        }
        match self.screen {
            Screen::Intro => self.intro(&mut c),
            Screen::Title => {
                c.block(self.sheet.is_some());
                self.title(&mut c);
                c.block(false);
            }
            Screen::Hero => self.choice(&mut c),
            Screen::Road(ride) => self.road(&mut c, ride),
            Screen::Note => self.note(&mut c),
            Screen::Talk { .. } if self.sheet_k > 0.0 => {}
            Screen::Talk { outro, line } => {
                self.talk(&mut c, outro, line);
                self.postcard(&mut c, &gfx);
            }
            Screen::Van => self.decorate(&mut c, &gfx),
            Screen::Work => self.work(&mut c),
            Screen::Show => self.show(&mut c),
            Screen::Shelf => self.shelf(&mut c, &gfx),
            Screen::Finds => self.finds(&mut c),
            Screen::Room => {
                c.alpha = ease(self.screen_k);
                let view = room::View { lang: &self.lang, mended: &self.mended, accent: self.accent(), dark: self.settings.dark, season: self.season.map(|s| s.time), scroll: self.scroll.0 };
                match self.room.interface(&mut c, &gfx, &view, &mut self.keep, &mut self.cues) {
                    Some(room::Event::Leave) => self.go(Screen::Title),
                    Some(room::Event::Changed) => self.save = true,
                    None => {}
                }
            }
        }
        if let (Some(f), None) = (&self.found, self.sheet) {
            f.draw(&mut c, &self.lang, self.mood().accent);
        }
        if self.sheet_k > 0.0 {
            self.sheets(&mut c, &gfx);
        } else if self.check.as_ref().is_some_and(|k| *k != Check::Looking) {
            self.check = Some(Check::Idle);
        }
        if self.update != Update::None {
            self.updating(&mut c);
        }
        if let Some((k, _)) = self.curtain {
            curtain(&mut c, k);
        }
        c.end(&mut gfx, self.size);
        self.canvas = c;
        self.gfx = Some(gfx);
    }

    fn button(&mut self, c: &mut Canvas, id: u32, r: Rect, label: &str, main: bool) -> bool {
        let label = self.lang.t(label).to_string();
        self.button_raw(c, id, r, &label, main)
    }

    fn button_raw(&mut self, c: &mut Canvas, id: u32, r: Rect, label: &str, main: bool) -> bool {
        let (tap, held) = c.press(id, r);
        let old = c.zoom;
        let press = c.feel(id, held);
        c.scale(1.0 - 0.055 * press, r.center());
        let (back, ink) = if main { (self.accent(), 0xFFFFFF) } else { (c.look.paper, c.look.ink) };
        c.shadow(r, r.h * 0.5, 9.0 - 5.0 * press.clamp(0.0, 1.0), 0.22);
        c.rrect(r, r.h * 0.5, back, 1.0);
        let size = c.fit(Face::Bold, 17.0, r.w - 28.0, label);
        c.text(Face::Bold, size, r.center().x, r.center().y + size * 0.35, 0.5, label, ink, 1.0);
        c.zoom = old;
        if tap {
            self.cues.push(Cue::Tap);
        }
        tap
    }

    fn icon(&mut self, c: &mut Canvas, id: u32, at: Vec2, icon: Icon) -> bool {
        let r = rect(at.x - 23.0, at.y - 23.0, 46.0, 46.0);
        let (tap, held) = c.press(id, r.grow(4.0));
        let old = c.zoom;
        let press = c.feel(id, held);
        c.scale(1.0 - 0.1 * press, at);
        c.shadow(r, 23.0, 8.0 - 4.0 * press.clamp(0.0, 1.0), 0.22);
        c.circle(at, 23.0, c.look.paper, 1.0);
        icon.draw(c, at, c.look.ink);
        c.zoom = old;
        if tap {
            self.cues.push(Cue::Tap);
        }
        tap
    }

    /// The name of the game below the machine, one letter after the other.
    fn intro(&mut self, c: &mut Canvas) {
        // The window has this colour before the first picture, see config.xml.
        let cover = 1.0 - self.intro / 0.25;
        if cover > 0.0 {
            c.rrect(rect(0.0, 0.0, c.size.x, c.size.y), 0.0, if self.settings.dark { START_DARK } else { START_LIGHT }, cover);
        }
        let s = c.safe;
        let tall = c.size.y > c.size.x;
        let name = self.lang.t(TITLE).to_string();
        let size = c.fit(Face::Heading, if tall { 76.0 } else { 60.0 }, s.w - 60.0, &name);
        let mut x = (c.size.x - c.width(Face::Heading, size, &name)) * 0.5;
        let y = c.size.y * if tall { 0.73 } else { 0.94 };
        for (i, ch) in name.chars().enumerate() {
            let ch = ch.to_string();
            let k = ((self.intro - intro::DONE - 0.1 - i as f32 * 0.06) / 0.4).clamp(0.0, 1.0);
            // A little too far, then back.
            let rise = 1.0 + 2.7 * (k - 1.0).powi(3) + 1.7 * (k - 1.0).powi(2);
            for (dy, color, a) in [(4.0, INK, 0.35), (2.0, INK, 0.35), (0.0, PAPER, 1.0)] {
                c.text(Face::Heading, size, x, y + dy + (1.0 - rise) * 46.0, 0.0, &ch, color, a * (k * 2.5).min(1.0));
            }
            x += c.width(Face::Heading, size, &ch);
        }
        if c.press(5, rect(0.0, 0.0, c.size.x, c.size.y)).0 && self.curtain.is_none() {
            self.enter();
        }
    }

    fn title(&mut self, c: &mut Canvas) {
        let s = c.safe;
        let tall = c.size.y > c.size.x;
        let k = ease(self.screen_k);
        c.alpha = k;
        let (x, align, top, width) = if tall { (s.x + s.w * 0.5, 0.5, s.y + 34.0, s.w - 48.0) } else { (s.x + 36.0, 0.0, s.y + s.h * 0.16, s.w * 0.34) };
        let words = c.wrap(Face::Heading, 64.0, width.min(330.0), self.lang.t(TITLE));
        let size = words.iter().map(|w| c.fit(Face::Heading, 64.0, width, w)).fold(64.0, f32::min);
        for (i, w) in words.iter().enumerate() {
            let y = top + size + i as f32 * size * 1.02 - (1.0 - k) * 14.0;
            for d in [vec2(0.0, 3.5), vec2(0.0, 2.0)] {
                c.text(Face::Heading, size, x + d.x, y + d.y, align, w, 0x3A2F3C, 0.35);
            }
            c.text(Face::Heading, size, x, y, align, w, PAPER, 1.0);
        }
        let kept = self.kept().map(|k| k.mode);
        let resume = kept.map(|_| self.lang.with("Carry on: {}", levels::ALL[levels::index(self.work.split('|').nth(2).unwrap_or("")).unwrap_or(0)]().name));
        let own = kept.is_some_and(Mode::tale);
        let mut all = title_buttons(c, resume.is_some() && !own);
        // From below, one after another.
        for (r, i) in all.iter_mut().zip([1.0, 2.0, 5.0, 0.0, 4.0, 3.0]) {
            r.y += (1.0 - spring((self.since - 0.05 - i * 0.055) / 0.42)) * 70.0;
        }
        let [story, shop, cog, extra, home, van] = all;
        let waiting = self.chapter >= CHAPTERS.len() && story::due(self.chapter, |id| self.keep.visits.contains(id)).is_some();
        if let (Some(label), false) = (&resume, own) {
            if self.button_raw(c, 4, extra, label, true) {
                self.carry_on();
            }
        }
        let label = if let (Some(label), true) = (&resume, own) {
            label.clone()
        } else if waiting {
            self.lang.t("Somebody is waiting for you").to_string()
        } else if self.chapter >= CHAPTERS.len() {
            self.lang.t("Read the story again").to_string()
        } else if self.chapter == 0 {
            self.lang.t("Start the story").to_string()
        } else {
            self.lang.with("Chapter {}", &(self.chapter + 1).to_string())
        };
        if self.button_raw(c, 1, story, &label, resume.is_none() || own) {
            if own {
                self.carry_on();
                return;
            }
            self.travel(if self.chapter >= CHAPTERS.len() && !waiting { 0 } else { self.chapter });
        }
        if self.button(c, 2, shop, "Workshop", false) {
            self.go(Screen::Shelf);
            self.scroll = (0.0, 0.0);
        }
        if self.icon(c, 6, home.center(), Icon::Home) {
            self.go(Screen::Room);
            self.scroll = (0.0, 0.0);
            self.room.enter(&self.keep);
        }
        if self.icon(c, 7, van.center(), Icon::Van) {
            self.pass(Next::Go(Screen::Van));
        }
        if self.icon(c, 3, cog.center(), Icon::Settings) {
            self.sheet = Some(Sheet::Pause);
        }
    }

    fn talk(&mut self, c: &mut Canvas, outro: bool, line: usize) {
        let Some(m) = self.meeting().filter(|_| self.post.is_none()) else { return };
        let lines = m.lines(outro);
        let Some((who, text)) = self.words(&m, outro, line.min(lines.len() - 1)) else { return };
        let s = c.safe;
        let k = ease(self.screen_k);
        if !self.stop.ready() {
            // A tap brings the customer to the window at once.
            if self.icon(c, 10, vec2(s.x + s.w - 34.0, s.y + 38.0), Icon::Skip) {
                self.read_note();
            } else if c.press(11, rect(0.0, 0.0, c.size.x, c.size.y)).0 {
                self.stop.hurry();
                self.screen_k = 0.0;
                self.said = 0.0;
            }
            return;
        }
        // On a phone held sideways the words stand beside the window, not over it.
        let beside = beside(c);
        let w = if beside { (s.w * 0.5 - 122.0).clamp(250.0, 420.0) } else { (s.w - 24.0).min(620.0) };
        let left = if beside { s.x + 12.0 } else { s.x + (s.w - w) * 0.5 };
        if line == 0 && !outro {
            c.alpha = k;
            let what = match self.mode {
                Mode::Visit(v) if VISITS[v].van => self.lang.t("A breakdown on the way").to_string(),
                Mode::Visit(_) => self.lang.t("Under guarantee").to_string(),
                _ => self.lang.with("Chapter {}", &(m.place + 1).to_string()),
            };
            let head = format!("{what} · {}", self.lang.t(CHAPTERS[m.place].place));
            let title = self.lang.t(m.title);
            let size = c.fit(Face::Heading, 32.0, if beside { w - 52.0 } else { s.w - 76.0 }, title);
            let card = c.width(Face::Heading, size, title).max(c.width(Face::Body, 13.0, &head)) + 52.0;
            let r = rect(if beside { left } else { s.x + (s.w - card) * 0.5 }, if beside { s.y + 8.0 } else if who == Who::You { s.y + 74.0 } else { s.y + s.h - 100.0 }, card, 78.0);
            c.shadow(r, 20.0, 12.0, 0.2);
            c.rrect(r, 20.0, c.look.paper, 1.0);
            c.text(Face::Body, 13.0, r.center().x, r.y + 25.0, 0.5, &head, c.look.soft, 1.0);
            c.text(Face::Heading, size, r.center().x, r.y + 57.0, 0.5, title, c.look.ink, 1.0);
        }
        c.alpha = 1.0;
        // Above a crowd there is more room to the sides than up.
        let title = left + w;
        let w = if beside && self.stop.crowd() && who != Who::You { w * 1.3 } else { w };
        let words = c.wrap(Face::Body, 17.0, w - 44.0, &text);
        let h = words.len() as f32 * 17.0 * 1.36 + 58.0;
        // It pops out of the mouth of whoever speaks. The hero stands on this side of the counter.
        let head = self.stop.head(who).map(|h| h.map(|p| p / c.s));
        let grow = spring(self.said / 0.32).max(0.02);
        let (r, tip, base) = match head {
            Some([_, cheek]) if beside && !self.stop.crowd() => {
                // Close to the window, so that the tail stays short.
                let near = (cheek.x - w - 46.0).min(c.size.x * 0.5 - w - 20.0).max(left);
                let r = rect(near, (cheek.y - h * 0.5).clamp(s.y + if line == 0 && !outro { 94.0 } else { 14.0 }, (s.y + s.h - h - 14.0).max(s.y + 14.0)), w, h);
                (r, cheek, vec2(r.x + r.w, cheek.y.clamp(r.y + 40.0, r.y + r.h - 30.0)))
            }
            Some([top, _]) => {
                // In a crowd the tail must not cross other faces, so the bubble stays above.
                let (x, y) = if beside { ((top.x - w * 0.5).max(title + 10.0).min(s.x + s.w - w - 80.0), 8.0) } else { (left, 70.0) };
                let r = rect(x, (top.y - 20.0 - h).max(s.y + y), w, h);
                (r, vec2(top.x, top.y.max(r.y + r.h + 14.0)), vec2(top.x.clamp(r.x + 50.0, r.x + r.w - 50.0), r.y + r.h))
            }
            None => {
                let face = vec2(left + 46.0, s.y + s.h - 46.0);
                let r = rect(left, face.y - 56.0 - h, w, h);
                (r, face - vec2(-8.0, 38.0), vec2(face.x + 26.0, r.y + r.h))
            }
        };
        if head.is_none() {
            faces::draw(c, who, vec2(left + 46.0, s.y + s.h - 46.0), 36.0 * grow.min(1.05), self.settings.woman, self.time);
        }
        let old = c.scale(grow, tip);
        c.shadow(r, 26.0, 14.0, 0.26);
        // The tail is wide at the bubble and bends a little on its way.
        let side = (tip - base).perp().normalize_or(Vec2::X) * 15.0;
        let mid = base.lerp(tip, 0.55) + side * 0.22;
        let inside = (base - tip).normalize_or(Vec2::Y) * 6.0;
        for p in [[base + inside + side, base + inside - side, mid - side * 0.42, mid + side * 0.42], [mid + side * 0.42, mid - side * 0.42, tip, tip + side * 0.04]] {
            let area: f32 = (0..4).map(|i| p[i].perp_dot(p[(i + 1) % 4])).sum();
            let p: Vec<Vec2> = if area < 0.0 { p.into_iter().rev().collect() } else { p.into() };
            c.poly(&p, c.look.paper, 1.0);
        }
        c.rrect(r, 26.0, c.look.paper, 1.0);
        let name = self.lang.t(who.name());
        let size = c.fit(Face::Bold, 14.0, w - 44.0, name);
        c.text(Face::Bold, size, r.x + 22.0, r.y + 27.0, 0.0, name, self.accent(), 1.0);
        // Word after word, about as fast as one reads.
        let mut n = 0;
        for (row, words) in words.iter().enumerate() {
            let mut x = r.x + 22.0;
            for word in words.split(' ') {
                let k = ((self.said - 0.15 - n as f32 * WORD) / 0.18).clamp(0.0, 1.0);
                c.text(Face::Body, 17.0, x, r.y + 51.0 + row as f32 * 17.0 * 1.36 + (1.0 - ease(k)) * 5.0, 0.0, word, c.look.ink, k);
                x += c.width(Face::Body, 17.0, word) + c.width(Face::Body, 17.0, " ");
                n += 1;
            }
        }
        let complete = 0.33 + n as f32 * WORD;
        for i in 0..lines.len() {
            c.circle(vec2(r.x + r.w - 20.0 - (lines.len() - 1 - i) as f32 * 11.0, r.y + 22.0), if i == line { 3.6 } else { 2.6 }, if i == line { self.accent() } else { c.look.line }, 1.0);
        }
        c.zoom = old;
        let skip = vec2(s.x + s.w - 34.0, s.y + 38.0);
        let skipped = self.icon(c, 10, skip, Icon::Skip);
        let tap = c.press(11, rect(0.0, 0.0, c.size.x, c.size.y)).0;
        if tap && !skipped && self.said < complete {
            // The first tap shows the whole text.
            self.said = complete;
        } else if skipped || tap {
            if !skipped {
                self.cues.push(Cue::Tap);
            }
            if line + 1 < lines.len() && !skipped {
                self.screen = Screen::Talk { outro, line: line + 1 };
                self.said = 0.0;
                self.speak(outro, line + 1);
            } else if outro {
                self.hush();
                self.stop.take();
                self.sheet = Some(Sheet::Win);
            } else {
                self.read_note();
            }
        }
    }

    /// The thing goes to the shelf.
    fn read_note(&mut self) {
        self.hush();
        self.unsaid = false;
        self.stop.hurry();
        self.stop.take();
        self.go(Screen::Note);
    }

    fn note(&mut self, c: &mut Canvas) {
        let since = self.since - 0.55;
        if since > 0.0 && self.task_card(c, "To work", since) {
            self.pass(Next::Go(Screen::Work));
        }
    }

    /// The note with its button. Returns whether that was pressed.
    fn task_card(&mut self, c: &mut Canvas, label: &str, since: f32) -> bool {
        let s = c.safe;
        let over = self.screen == Screen::Work;
        let beside = beside(c) && !over;
        let w = if beside { (s.w * 0.5 - 90.0).clamp(260.0, 420.0) } else { (s.w - 28.0).min(440.0) };
        let mut all = note::tasks(&self.bench.repair, &self.faults, &self.known.iter().map(|k| *k != Known::No).collect::<Vec<_>>(), &self.lang);
        all.extend(["Paint it afresh", "Put on our guarantee sticker"].map(|verb| note::Task { verb, parts: String::new(), done: false }));
        let h = note::height(c, w, &all, &self.lang) + 72.0;
        let fit = ((s.h - 30.0) / h).min(1.0);
        let y = if over || beside { s.y + (s.h - h) * 0.5 } else { s.y + s.h - h * (1.0 + fit) * 0.5 - 14.0 };
        let r = rect(if beside { s.x + 14.0 } else { s.x + (s.w - w) * 0.5 }, y + if over { 0.0 } else { (1.0 - spring(since / 0.45)) * h * 1.1 }, w, h);
        let (old, pointer) = (c.zoom, c.pointer.pos);
        c.scale(fit, r.center());
        c.pointer.pos = (pointer - r.center() - c.shift) / fit + r.center() + c.shift;
        let title = self.lang.t(self.bench.repair.level.name).to_string();
        let accent = self.accent();
        note::draw(c, r, &title, &all, &self.lang, accent, since);
        let tap = self.button(c, 97, rect(r.x + 20.0, r.y + r.h - 66.0, w - 40.0, 50.0), label, true);
        (c.zoom, c.pointer.pos) = (old, pointer);
        tap && self.curtain.is_none()
    }

    /// Two heroes in front of the van: a tap chooses one.
    fn choice(&mut self, c: &mut Canvas) {
        let s = c.safe;
        let wide = s.w > s.h * 1.3;
        c.alpha = ease(self.screen_k);
        let text = self.lang.t("Who is travelling?").to_string();
        let size = c.fit(Face::Heading, 34.0, s.w - 48.0, &text);
        let y = s.y + if wide { 46.0 } else { 74.0 } - (1.0 - spring(self.since / 0.5)) * 40.0;
        c.text(Face::Heading, size, c.size.x * 0.5, y + 2.5, 0.5, &text, INK, 0.35);
        c.text(Face::Heading, size, c.size.x * 0.5, y, 0.5, &text, PAPER, 1.0);
        let go = |i: f32| (1.0 - spring((self.since - 0.1 - i * 0.07) / 0.45)) * 150.0;
        let w = (s.w - 40.0).min(380.0);
        let base = s.y + s.h - 74.0;
        let main = rect(s.x + (s.w - w) * 0.5, base + go(1.0), w, 54.0);
        let pill = rect(main.x, base - 66.0 + go(0.0), w, 52.0);
        // The mark slides from one name to the other.
        c.shadow(pill, 26.0, 9.0, 0.22);
        c.rrect(pill, 26.0, c.look.paper, 1.0);
        let half = pill.w * 0.5;
        let accent = self.accent();
        c.rrect(rect(pill.x + 5.0 + self.hero.0 * half, pill.y + 5.0, half - 10.0, 42.0), 21.0, accent, 1.0);
        let mut chosen = None;
        for (i, name) in ["She", "He"].into_iter().enumerate() {
            let on = if i == 0 { 1.0 - self.hero.0 } else { self.hero.0 };
            let m = vec2(pill.x + half * (i as f32 + 0.5), pill.center().y);
            c.text(Face::Bold, 17.0, m.x, m.y + 6.0, 0.5, self.lang.t(name), if on > 0.5 { 0xFFFFFF } else { c.look.ink }, 1.0);
            let side = c.press(24 + i as u32, rect(pill.x + half * i as f32, pill.y, half, pill.h)).0;
            // The figures can be touched as well.
            let figure = c.press(26 + i as u32, rect(c.size.x * 0.5 * i as f32, s.y + 90.0, c.size.x * 0.5, (pill.y - s.y - 100.0).max(1.0))).0;
            if side || figure {
                chosen = Some(i == 0);
            }
        }
        if let Some(woman) = chosen.filter(|w| *w != self.settings.woman) {
            self.settings.woman = woman;
            self.save = true;
            self.cues.push(Cue::Pick);
        }
        if self.button(c, 28, main, "Off we go", true) && self.curtain.is_none() {
            self.pass(Next::Go(Screen::Road(Ride::Film)));
        }
        c.alpha = 1.0;
    }

    /// The words of the film, or the name of the next place.
    fn road(&mut self, c: &mut Canvas, ride: Ride) {
        let s = c.safe;
        let t = self.ride;
        if let Ride::Trip(_, to) | Ride::Halt(_, to) | Ride::Rest(_, to) = ride {
            // Another sign when the van stops suddenly.
            let stuck = matches!(ride, Ride::Halt(..)) && t > 1.75;
            let k = spring(if stuck { (t - 1.75) / 0.35 } else { (t - 0.35) / 0.5 });
            let place = self.lang.t(if stuck { "What was that?" } else { CHAPTERS[to].place });
            let size = c.fit(Face::Heading, 34.0, s.w - 96.0, place);
            let next = if stuck { "..." } else { self.lang.t("Next stop") };
            let w = c.width(Face::Heading, size, place).max(c.width(Face::Body, 14.0, next)) + 60.0;
            let r = rect(s.x + (s.w - w) * 0.5, s.y + s.h * 0.1 - (1.0 - k) * 190.0, w, 90.0);
            // A road sign on two posts would hide the van, so it hangs from above.
            for x in [r.x + 26.0, r.x + r.w - 26.0] {
                c.line(vec2(x, -10.0), vec2(x, r.y + 6.0), 4.0, INK, 0.5);
            }
            c.shadow(r, 16.0, 12.0, 0.25);
            c.rrect(r, 16.0, 0x3F9490, 1.0);
            c.rrect(rect(r.x + 4.0, r.y + 4.0, r.w - 8.0, r.h - 8.0), 13.0, PAPER, 1.0);
            c.rrect(rect(r.x + 7.0, r.y + 7.0, r.w - 14.0, r.h - 14.0), 11.0, 0x3F9490, 1.0);
            c.text(Face::Body, 14.0, r.center().x, r.y + 31.0, 0.5, next, PAPER, 0.85);
            c.text(Face::Heading, size, r.center().x, r.y + 65.0, 0.5, place, PAPER, 1.0);
        } else {
            let i = road::LINES.iter().rposition(|l| t >= l.0).unwrap_or(0);
            let end = road::LINES.get(i + 1).map_or(f32::MAX, |l| l.0);
            let since = t - road::LINES[i].0;
            let last = i + 1 == road::LINES.len();
            let shown = (since / 0.35).min((end - t) / 0.25).clamp(0.0, 1.0);
            let w = (s.w - 36.0).min(460.0);
            let words: Vec<String> = c.wrap(Face::Bold, 18.0, w - 44.0, self.lang.t(road::LINES[i].1));
            let h = words.len() as f32 * 25.0 + 36.0;
            // Room for the button below the last line.
            let up = if last { 72.0 * spring((since - 1.6) / 0.45) } else { 0.0 };
            let r = rect(s.x + (s.w - w) * 0.5, s.y + s.h - h - 20.0 - up + (1.0 - ease(shown)) * 16.0, w, h);
            c.alpha = shown;
            c.shadow(r, 24.0, 14.0, 0.26);
            c.rrect(r, 24.0, c.look.paper, 1.0);
            let mut n = 0;
            for (row, line) in words.iter().enumerate() {
                // Word after word, as somebody would say it.
                let mut x = r.center().x - c.width(Face::Bold, 18.0, line) * 0.5;
                for word in line.split(' ') {
                    let k = ((since - 0.15 - n as f32 * 0.07) / 0.25).clamp(0.0, 1.0);
                    c.text(Face::Bold, 18.0, x, r.y + 38.0 + row as f32 * 25.0 + (1.0 - ease(k)) * 7.0, 0.0, word, c.look.ink, k);
                    x += c.width(Face::Bold, 18.0, word) + c.width(Face::Bold, 18.0, " ");
                    n += 1;
                }
            }
            c.alpha = 1.0;
            if last && since > 1.6 {
                let y = s.y + s.h - 74.0 + (1.0 - spring((since - 1.6) / 0.45)) * 90.0;
                if self.button(c, 29, rect(r.x, y, w, 54.0), "Begin", true) {
                    self.arrive();
                }
            }
            if self.icon(c, 10, vec2(s.x + s.w - 34.0, s.y + 38.0), Icon::Skip) {
                self.arrive();
            } else if c.press(11, rect(0.0, 0.0, c.size.x, c.size.y)).0 && !last && since > 0.5 {
                self.ride = end;
            }
            return;
        }
        if c.press(11, rect(0.0, 0.0, c.size.x, c.size.y)).0 {
            self.arrive();
        }
    }

    /// The name of the object at the top of the bench. It opens the note.
    fn name_card(&self, c: &Canvas) -> Rect {
        let s = c.safe;
        let mid = (s.x + 70.0 + s.x + s.w - 120.0) * 0.5;
        let name = self.lang.t(self.bench.repair.level.name);
        let size = c.fit(Face::Heading, 18.0, (s.w - 222.0).min(260.0), name);
        let wide = c.width(Face::Heading, size, name).max(104.0) + 28.0;
        rect(mid - wide * 0.5, s.y + 13.0, wide, 46.0)
    }

    fn work(&mut self, c: &mut Canvas) {
        let top = self.hint_top();
        let s = c.safe;
        let k = ease(self.screen_k);
        c.alpha = k;
        if self.sheet.is_none() && self.bench.alive.is_none() {
            if self.icon(c, 20, vec2(s.x + 36.0, s.y + 36.0), Icon::Pause) {
                self.sheet = Some(Sheet::Pause);
            }
            if self.icon(c, 21, vec2(s.x + s.w - 36.0, s.y + 36.0), Icon::Hint) {
                self.bench.ask_hint();
            }
            if let Some(p) = self.ear_button() {
                if self.ear.on || !self.known.contains(&Known::Heard) && !self.known.contains(&Known::Seen) {
                    // Nothing is found yet: it calls for attention.
                    let k = if self.ear.on { 0.5 } else { 0.5 + 0.5 * (self.time * 3.4).sin() };
                    c.circle(p, 26.0 + 4.0 * k, self.accent(), if self.ear.on { 1.0 } else { 0.35 + 0.35 * k });
                }
                if self.icon(c, 24, p, Icon::Ear) {
                    self.ear = Ear::put(!self.ear.on);
                    self.bench.hint = None;
                }
            }
            if self.icon(c, 22, vec2(s.x + s.w - 90.0, s.y + 36.0), Icon::Flip) {
                self.bench.flip();
            }
        }
        let name = self.lang.t(self.bench.repair.level.name);
        let size = c.fit(Face::Heading, 18.0, (s.w - 222.0).min(260.0), name);
        let card = self.name_card(c);
        let mid = card.center().x;
        let (tap, held) = c.press(23, card);
        if tap && self.sheet.is_none() && self.bench.alive.is_none() {
            self.cues.push(Cue::Pick);
            self.sheet = Some(Sheet::Note);
        }
        let old = c.zoom;
        let press = c.feel(23, held);
        c.scale(1.0 - 0.06 * press, card.center());
        c.shadow(card, 23.0, 8.0, 0.2);
        c.rrect(card, 23.0, c.look.paper, 1.0);
        c.text(Face::Heading, size, mid, s.y + 35.0, 0.5, name, c.look.ink, 1.0);
        let bar = rect(mid - 46.0, s.y + 45.0, 92.0, 5.0);
        c.rrect(bar, 2.5, c.look.ink, 0.16);
        c.rrect(rect(bar.x, bar.y, (bar.w * self.bench.repair.progress()).max(5.0), 5.0), 2.5, self.accent(), 1.0);
        c.zoom = old;

        if let (Some(t), true) = (self.tool.0, self.tool.1 > 0.0) {
            self.tool_sign(c, t, s.y + 74.0, self.tool.1);
        }
        if let Some((note, left)) = self.bench.note {
            let text = match note {
                Note::Held(p) => self.lang.with("Still held by: {}", p),
                Note::Inside(p) => self.lang.with("Not yet, first take care of: {}", p),
                Note::Broken => self.lang.t("This one is broken for good. Take the new one").to_string(),
                Note::NoPlace => self.lang.t("It does not fit there").to_string(),
            };
            bubble(c, &text, top, (left * 4.0).min((2.6 - left) * 8.0).clamp(0.0, 1.0));
        } else if self.news.1 > 0.0 {
            bubble(c, &self.news.0, top, (self.news.1 * 4.0).min(1.0));
        } else if self.ear.on {
            if self.ear.at.is_none() {
                bubble(c, self.lang.t(ear::TEXTS[5]), top, 1.0);
            }
        } else if let Some(h) = self.bench.hint.filter(|_| self.tool.1 == 0.0) {
            let text = self.hint_text(h);
            bubble(c, &text, top, (self.bench.hint_time * 4.0).min(1.0));
            self.finger(c);
        }
        if self.ear.at.is_some() && self.sheet.is_none() {
            let words = self.lang.t(self.ear.sound().text()).to_string();
            self.ear.draw(c, self.accent(), &words);
        }
    }

    /// Upper edge of the hints: on a narrow screen below the ear.
    fn hint_top(&self) -> f32 {
        let s = self.canvas.safe;
        s.y + if self.ear_button().is_some() && s.w < 560.0 { 126.0 } else { 74.0 }
    }

    /// Where the button for listening is, as long as something is left to be found.
    fn ear_button(&self) -> Option<Vec2> {
        let s = self.canvas.safe;
        (self.known.contains(&Known::No) && self.bench.alive.is_none()).then(|| vec2(s.x + 36.0, s.y + 90.0))
    }

    fn hint_text(&self, a: Action) -> String {
        let r = &self.bench.repair;
        let l = &self.lang;
        if self.bench.hint_is_behind() && !self.bench.is_busy_turning() {
            return l.t("Drag beside the object to turn it around").to_string();
        }
        match a {
            Action::Rub(i) => l.t(match self.bench.item_fault(i) {
                Some(Fault::Cracked) => "Trace the crack to fill it with golden glue",
                Some(Fault::Dry) => "Hold your finger on a rusty spot to oil it",
                Some(Fault::Joint) => "Hold your finger on a burnt spot to solder it",
                Some(Fault::Slack) => "Hold your finger on the tape, the pencil winds it up",
                f => f.and_then(hands::hint).unwrap_or("Wipe the dirt off with the napkin"),
            }).into(),
            Action::Remove(s) => match r.part(s).kind {
                Kind::Screw => l.t("Hold your finger on the screw to undo it").into(),
                _ if r.slots[s].item.is_some_and(|i| r.items[i].worn) => l.with("Broken: {}. Pull it out, it goes into the box", r.part(s).name),
                _ => l.with("Pull this out: {}", r.part(s).name),
            },
            Action::Install(_, s) => match r.part(s).kind {
                Kind::Screw => l.t("Take a screw from the dish and put it into its hole").into(),
                Kind::Plug => l.t("Plug the cable back in").into(),
                _ => l.with("Drag it into place: {}", r.part(s).name),
            },
            Action::Tighten(_) => l.t("Hold the screw to tighten it").into(),
            Action::Finish => l.t("Everything is in place. Tap it to try it out!").into(),
        }
    }

    /// Name of the tool in use.
    fn tool_sign(&self, c: &mut Canvas, t: Tool, y: f32, a: f32) {
        let name = self.lang.t(t.name());
        let w = c.width(Face::Bold, 15.0, name) + 62.0;
        let r = rect(c.safe.x + (c.safe.w - w) * 0.5, y - (1.0 - a) * 8.0, w, 38.0);
        let old = c.alpha;
        c.alpha *= a;
        c.shadow(r, 19.0, 9.0, 0.22);
        c.rrect(r, 19.0, c.look.paper, 1.0);
        let m = vec2(r.x + 25.0, r.center().y);
        let at = |x: f32, y: f32| m + vec2(x, y);
        match t {
            Tool::Napkin => {
                c.rrect(rect(m.x - 9.0, m.y - 9.0, 18.0, 18.0), 3.0, LIGHT.line, 1.0);
                c.line(at(-7.0, 4.5), at(7.0, 4.5), 2.0, 0xE2725B, 1.0);
                c.line(at(-7.0, -4.5), at(7.0, -4.5), 2.0, 0xE2725B, 1.0);
            }
            Tool::Oil | Tool::Glue => {
                let col = if t == Tool::Oil { 0xE2725B } else { 0xE8AE3F };
                c.line(at(9.0, -10.0), at(2.0, 0.0), 2.6, 0x85747C, 1.0);
                c.line(at(0.0, 1.0), at(-5.0, 7.0), 9.0, col, 1.0);
            }
            Tool::Tweezers => {
                c.line(at(8.0, -8.0), at(-2.0, 9.0), 2.8, 0xE2725B, 1.0);
                c.line(at(8.0, -8.0), at(-9.0, 2.0), 2.8, 0xE2725B, 1.0);
                c.line(at(9.0, -9.0), at(7.0, -7.0), 5.0, 0x85747C, 1.0);
            }
            Tool::Roller => {
                c.line(at(-9.0, -6.0), at(5.0, -6.0), 7.0, 0x85747C, 1.0);
                c.line(at(8.5, -6.0), at(8.5, 0.0), 2.0, 0x85747C, 1.0);
                c.line(at(8.5, 0.0), at(0.0, 1.0), 2.0, 0x85747C, 1.0);
                c.line(at(0.0, 3.0), at(0.0, 9.0), 4.5, 0x3F9490, 1.0);
            }
            Tool::Spool => {
                c.line(at(-7.0, -8.0), at(7.0, -8.0), 3.4, 0xD8B07A, 1.0);
                c.line(at(-7.0, 8.0), at(7.0, 8.0), 3.4, 0xD8B07A, 1.0);
                for y in [-4.2, 0.0, 4.2] {
                    c.line(at(-5.0, y), at(5.0, y), 3.6, 0xE08A4E, 1.0);
                }
            }
            _ => {
                let col = match t { Tool::Iron => 0x3F9490, Tool::Pencil => 0xE8AE3F, _ => 0xE2725B };
                c.line(at(9.0, -9.0), at(0.0, 0.0), 2.6, 0x85747C, 1.0);
                c.line(at(0.0, 0.0), at(-7.0, 7.0), if t == Tool::Pencil { 4.0 } else { 7.0 }, col, 1.0);
            }
        }
        c.text(Face::Bold, 15.0, r.x + 44.0, r.center().y + 5.3, 0.0, name, c.look.ink, 1.0);
        c.alpha = old;
    }

    /// The finished object at work.
    fn show(&mut self, c: &mut Canvas) {
        if self.sheet_k > 0.0 {
            return;
        }
        let s = c.safe;
        let k = ease(self.screen_k);
        c.alpha = k;
        let name = self.lang.t(self.bench.repair.level.name);
        let size = c.fit(Face::Heading, 30.0, s.w - 90.0, name);
        let line = self.lang.t(match self.stage { Stage::Paint => "A coat of paint, and nobody sees the repair", Stage::Seal => "Our sticker is our guarantee", Stage::Admire => "Works like new!" });
        let w = c.width(Face::Heading, size, name).max(c.width(Face::Bold, 14.0, line)) + 56.0;
        let beside = s.w > s.h * 1.3;
        let r = rect(if beside { s.x + 18.0 } else { s.x + (s.w - w) * 0.5 }, s.y + 18.0 - (1.0 - k) * 24.0, w, 80.0);
        c.shadow(r, 22.0, 12.0, 0.22);
        c.rrect(r, 22.0, c.look.paper, 1.0);
        c.text(Face::Heading, size, r.center().x, r.y + 38.0, 0.5, name, c.look.ink, 1.0);
        c.text(Face::Bold, 14.0, r.center().x, r.y + 62.0, 0.5, line, self.accent(), 1.0);
        match self.stage {
            Stage::Paint => return self.painting(c, r),
            Stage::Seal => return self.sealing(c),
            Stage::Admire => {}
        }
        let done = done_button(c);
        if self.icon(c, 31, vec2(done.x + done.w + 35.0, done.center().y), Icon::Brush) {
            self.palette.open = !self.palette.open;
        }
        let id = self.bench.repair.level.id;
        let i = levels::index(id).unwrap_or(0);
        if self.palette.visible() {
            let mut look = self.keep.looks.get(id).copied().unwrap_or_default();
            let accent = self.accent();
            if let Some(cue) = self.palette.draw(c, done, accent, paint::original(&levels::ALL[i]()), &mut look) {
                self.cues.push(cue);
                self.keep.looks.insert(id.to_string(), look);
                let level = self.level(i);
                if look.sticker.is_some() && cue == Cue::Snap {
                    if let Some(place) = paint::place(&level) {
                        self.bench.show_side(place.2 * Vec3::Z);
                    }
                }
                self.bench.recolour(level);
                self.stale.push(i);
                self.save = true;
            }
        }
        let tip = self.lang.t("Drag to look around, tap it to hear it again");
        let lines = c.wrap(Face::Bold, 13.5, if beside { done.w - 24.0 } else { s.w - 60.0 }, tip);
        let tw = lines.iter().map(|l| c.width(Face::Bold, 13.5, l)).fold(0.0, f32::max) + 28.0;
        let th = lines.len() as f32 * 18.0 + 12.0;
        let t = rect(done.center().x - tw * 0.5, done.y - 12.0 - th, tw, th);
        // The colours take its place.
        let lines = if self.palette.visible() { vec![] } else { lines };
        if !lines.is_empty() {
            c.rrect(t, 15.0, 0x3A2F3C, 0.6);
        }
        for (i, l) in lines.iter().enumerate() {
            c.text(Face::Bold, 13.5, t.center().x, t.y + 19.5 + i as f32 * 18.0, 0.5, l, PAPER, 1.0);
        }
        if self.button(c, 30, done, "Done", true) {
            self.admired();
        }
    }

    /// A line of help above the buttons.
    fn tip(&self, c: &mut Canvas, text: &str, x: f32, bottom: f32) {
        let s = c.safe;
        let beside = s.w > s.h * 1.3;
        let lines = c.wrap(Face::Bold, 13.5, if beside { wide_button(c).w - 24.0 } else { s.w - 60.0 }, self.lang.t(text));
        let w = lines.iter().map(|l| c.width(Face::Bold, 13.5, l)).fold(0.0, f32::max) + 28.0;
        let h = lines.len() as f32 * 18.0 + 12.0;
        let t = rect(x - w * 0.5, bottom - h, w, h);
        c.rrect(t, 15.0, 0x3A2F3C, 0.6);
        for (i, l) in lines.iter().enumerate() {
            c.text(Face::Bold, 13.5, x, t.y + 19.5 + i as f32 * 18.0, 0.5, l, PAPER, 1.0);
        }
    }

    /// Pots of paint, and how much is done below the name on `card`.
    fn painting(&mut self, c: &mut Canvas, card: Rect) {
        let Some(share) = self.bench.coat.as_ref().map(crate::coat::Coat::share) else { return };
        let done = wide_button(c);
        let accent = self.accent();
        let bar = rect(card.x + 28.0, card.y + card.h - 11.0, card.w - 56.0, 5.0);
        c.rrect(bar, 2.5, c.look.line, 1.0);
        c.rrect(Rect { w: (bar.w * share).max(5.0), ..bar }, 2.5, accent, 1.0);
        let id = self.bench.repair.level.id;
        let plain = levels::ALL[levels::index(id).unwrap_or(0)]();
        let mut look = self.keep.looks.get(id).copied().unwrap_or_default();
        let area = paint::pots_area(c, done);
        self.tip(c, "Choose a colour and lead the brush over it", area.center().x, area.y - 10.0);
        if share < 1.0 && paint::pots(c, done, accent, paint::original(&plain), &mut look.paint) {
            self.keep.looks.insert(id.to_string(), look);
            self.save = true;
            self.cues.push(Cue::Spot(3));
            self.stale.push(levels::index(id).unwrap_or(0));
            if let Some(coat) = &mut self.bench.coat {
                coat.recolour(&plain, look.paint);
            }
        }
        if self.button(c, 32, done, "Paint the rest for me", share > 0.5) {
            if let Some(coat) = &mut self.bench.coat {
                coat.finish();
            }
        }
        // The simple meshes get the new colour before they are seen again.
        if share >= 1.0 && self.bench.repair.level.parts.iter().zip(&self.level(levels::index(id).unwrap_or(0)).parts).any(|(a, b)| a.shape.iter().zip(&b.shape).any(|(a, b)| a.color != b.color)) {
            let mut level = plain;
            paint::apply(&mut level, &crate::keep::Look { sticker: None, ..look });
            self.bench.recolour(level);
        }
    }

    /// The sticker of the workshop goes onto the object, by hand or with the button.
    fn sealing(&mut self, c: &mut Canvas) {
        let done = wide_button(c);
        let home = App::seal_home(c);
        let Some((target, radius)) = self.seal_target(c) else {
            self.stage = Stage::Admire;
            return;
        };
        let here = c.pointer.pos;
        if c.pointer.pressed && here.distance(home) < 58.0 && self.seal.fly.is_none() && self.since > 0.3 {
            self.seal.held = Some(here);
            self.cues.push(Cue::Pick);
        }
        if let Some(at) = &mut self.seal.held {
            if c.pointer.down {
                *at = here;
            } else {
                // It finds its place from wherever it is let go.
                self.seal.fly = Some((*at, 0.0));
                self.seal.held = None;
            }
        }
        if self.seal.fly.is_none() {
            // A ring shows where it goes.
            let k = 0.5 + 0.5 * (self.time * 4.0).sin();
            for i in 0..12 {
                let a = i as f32 / 12.0 * std::f32::consts::TAU + self.time * 0.5;
                c.arc(target, radius + 3.0 + 2.0 * k, a, a + 0.3, 3.0, PAPER, 0.75 + 0.25 * k);
            }
            self.tip(c, "If it ever breaks again, we mend it for free", home.x, home.y - 62.0);
        }
        let big = 42.0;
        let (at, size) = match (self.seal.held, self.seal.fly) {
            (Some(p), _) => (p - vec2(0.0, 26.0), big * 1.08),
            (_, Some((from, t))) => {
                let k = ease(t / 0.42);
                // Pressed on at the end.
                let press = 1.0 - 0.14 * ((t - 0.38) / 0.12).clamp(0.0, 1.0);
                (from.lerp(target, k) - vec2(0.0, 70.0 * k * (1.0 - k)), (big + (radius - big) * k) * press)
            }
            _ => (home + vec2(0.0, (self.time * 2.2).sin() * 2.0), big * spring(self.since / 0.45).max(0.01)),
        };
        paint::STICKERS[paint::GUARANTEE].draw(c, at, size);
        if self.button(c, 33, done, "Put on the sticker", true) && self.seal.fly.is_none() {
            self.seal.fly = Some((home, 0.0));
        }
    }

    /// Shows the gesture: a finger that presses, pulls or rubs.
    fn finger(&self, c: &mut Canvas) {
        let t = self.bench.hint_time;
        if t < 0.35 || self.bench.is_busy_turning() || c.pointer.down {
            return;
        }
        let Some((mut a, mut b)) = self.bench.hint_points().map(|(a, b)| (a / c.s, b / c.s)) else { return };
        if self.bench.hint_is_behind() {
            a = vec2(c.size.x * 0.25, c.size.y * 0.55);
            b = vec2(c.size.x * 0.75, c.size.y * 0.55);
        }
        let cycle = (t * 0.62).fract();
        let hold = a == b;
        let k = if hold { 0.0 } else { ease(((cycle - 0.2) / 0.55).clamp(0.0, 1.0)) };
        let show = (cycle * 9.0).min((1.0 - cycle) * 9.0).min(1.0);
        let p = a.lerp(b, k);
        if hold {
            c.arc(p, 25.0, -1.57, -1.57 + std::f32::consts::TAU * ((cycle - 0.15) / 0.7).clamp(0.02, 1.0), 4.0, self.accent(), show);
        } else {
            c.line(a, p, 4.0, PAPER, show * 0.6);
        }
        let press: f32 = if (0.12..0.86).contains(&cycle) { 0.9 } else { 1.0 };
        hand(c, p, press, show);
    }

    fn shelf(&mut self, c: &mut Canvas, gfx: &Gfx) {
        let s = c.safe;
        let k = ease(self.screen_k);
        c.alpha = k;
        c.rrect(rect(-4.0, -4.0, c.size.x + 8.0, c.size.y + 8.0), 0.0, c.look.wall, 1.0);
        let n = levels::count();
        let columns = f32::max(((s.w - 20.0) / 172.0).floor(), 2.0);
        let gap = 14.0;
        let w = ((s.w - 32.0 + gap) / columns - gap).min(220.0);
        let h = w * 1.12;
        let left = s.x + (s.w - (w + gap) * columns + gap) * 0.5;
        let top = s.y + 150.0;
        let rows = (n as f32 / columns).ceil();
        let max = (top + rows * (h + gap) + 20.0 - s.y - s.h).max(0.0);
        if self.dragging.is_none() || !self.dragging.unwrap().1 {
            self.scroll.0 = self.scroll.0.clamp(0.0, max);
        } else {
            self.scroll.0 = self.scroll.0.clamp(-50.0, max + 50.0);
        }
        let y0 = -self.scroll.0;
        c.text(Face::Heading, 34.0, s.x + 78.0, s.y + 48.0 + y0, 0.0, self.lang.t("Workshop"), c.look.ink, 1.0);
        let count = format!("{} {} / {}", self.lang.t("Mended:"), self.mended.len(), n);
        c.text(Face::Body, 15.0, s.x + 79.0, s.y + 72.0 + y0, 0.0, &count, c.look.soft, 1.0);
        let row = (s.w - 32.0).min(480.0);
        let surprise = rect(s.x + 16.0, s.y + 92.0 + y0, row * 0.6 - 5.0, 46.0);
        let finds = format!("{} {} / {}", self.lang.t("Finds"), secrets::count(&self.keep.finds), secrets::ALL.len());
        if self.button_raw(c, 42, rect(surprise.x + row * 0.6 + 5.0, surprise.y, row * 0.4 - 5.0, 46.0), &finds, false) {
            self.go(Screen::Finds);
            self.scroll = (0.0, 0.0);
            return;
        }
        if self.button(c, 40, surprise, "Surprise me", true) {
            let last = if let Mode::Free(i) | Mode::Look(i) = self.mode { i } else { n };
            let mut i = self.rng.below(n);
            if i == last {
                i = (i + 1) % n;
            }
            self.start_free(i);
        }
        let ids: Vec<&str> = levels::ALL.iter().map(|l| l().id).collect();
        for (place, i) in season::order(&ids, self.season).into_iter().enumerate() {
            let (col, row) = ((place as f32 % columns), (place as f32 / columns).floor());
            // Row by row, only when the shelf opens.
            let come = spring((self.since - 0.03 - (row + col * 0.5) * 0.06) / 0.4);
            let r = rect(left + col * (w + gap), top + row * (h + gap) + y0 + (1.0 - come) * 46.0, w, h);
            if r.y > c.size.y || r.y + r.h < 0.0 {
                continue;
            }
            let done = self.mended.contains(levels::ALL[i]().id);
            let eye = vec2(r.x + w - 30.0, r.y + 30.0);
            let look = done && c.press(200 + i as u32, rect(eye.x - 24.0, eye.y - 24.0, 48.0, 48.0)).0;
            let (tap, held) = c.press(100 + i as u32, r);
            let press = c.feel(100 + i as u32, held);
            c.scale(1.0 - 0.04 * press, r.center());
            let level = levels::ALL[i]();
            c.shadow(r, 22.0, 8.0, 0.14);
            c.rrect(r, 22.0, c.look.paper, 1.0);
            let back = [0xBFE0D3, 0xF6D3B4, 0xD9CDE8, 0xF6E2A6, 0xC4DDEB, 0xF3C5BC][i % 6];
            let back = if self.settings.dark { theme::blend(back, c.look.wall, 0.62) } else { back };
            c.rrect(rect(r.x + 8.0, r.y + 8.0, w - 16.0, h - 50.0), 16.0, back, 1.0);
            if gfx.has_picture(i) {
                let d = (h - 40.0).min(w + 6.0);
                c.picture(i, rect(r.x + (w - d) * 0.5, r.y + 8.0 + (h - 50.0 - d) * 0.5, d, d));
            }
            let name = self.lang.t(level.name);
            let size = c.fit(Face::Bold, 15.0, w - if done { 52.0 } else { 26.0 }, name);
            c.text(Face::Bold, size, r.x + 15.0, r.y + h - 17.0, 0.0, name, c.look.ink, 1.0);
            if done {
                let p = vec2(r.x + w - 23.0, r.y + h - 22.0);
                c.circle(p, 10.0, 0x5C9A62, 1.0);
                c.line(p + vec2(-4.0, 0.5), p + vec2(-1.0, 3.5), 2.2, 0xFFFFFF, 1.0);
                c.line(p + vec2(-1.0, 3.5), p + vec2(4.5, -3.0), 2.2, 0xFFFFFF, 1.0);
            }
            if season::FESTIVE.contains(&ids[i]) {
                season::flake(c, vec2(r.x + 27.0, r.y + 27.0), 10.0, 0xFFFFFF);
            }
            if done {
                c.circle(eye, 16.0, c.look.paper, 0.92);
                Icon::Eye.draw(c, eye, c.look.ink);
            }
            c.zoom = (1.0, Vec2::ZERO);
            if look {
                self.cues.push(Cue::Tap);
                self.start_look(i);
            } else if tap {
                self.cues.push(Cue::Tap);
                self.start_free(i);
            }
        }
        if self.icon(c, 41, vec2(s.x + 38.0, s.y + 44.0 + y0), Icon::Back) {
            self.go(Screen::Title);
        }
    }

    fn finds(&mut self, c: &mut Canvas) {
        c.alpha = ease(self.screen_k);
        let max = secrets::depth(c);
        let slack = if self.dragging.is_some_and(|d| d.1) { 50.0 } else { 0.0 };
        self.scroll.0 = self.scroll.0.clamp(-slack, max + slack);
        let y = self.scroll.0;
        c.block(self.found.is_some());
        if let Some(i) = secrets::page(c, &self.lang, &self.keep.finds, y) {
            self.found = Some(secrets::Card::again(i));
            self.cues.push(Cue::Pick);
        }
        if self.icon(c, 43, vec2(c.safe.x + 38.0, c.safe.y + 44.0 - y), Icon::Back) {
            self.go(Screen::Shelf);
            self.scroll = (0.0, 0.0);
        }
        c.block(false);
    }

    fn sheets(&mut self, c: &mut Canvas, gfx: &Gfx) {
        let k = ease(self.sheet_k);
        let sheet = *self.sheet.as_ref().unwrap_or(&self.closing);
        self.closing = sheet;
        c.alpha = k;
        c.rrect(rect(-4.0, -4.0, c.size.x + 8.0, c.size.y + 8.0), 0.0, 0x2B1D2E, if sheet == Sheet::Win { 0.18 } else { 0.45 });
        // In with a little spring, out without.
        c.shift = vec2(0.0, (1.0 - if self.sheet.is_some() { spring(self.sheet_k) } else { k }) * 60.0);
        match sheet {
            Sheet::Note => {
                if self.task_card(c, "Carry on", if self.sheet.is_some() { self.sheet_k } else { 9.0 }) && self.sheet.is_some() {
                    self.sheet = None;
                }
            }
            Sheet::Win => self.win(c, gfx),
            Sheet::Pause => self.pause(c),
        }
        c.shift = Vec2::ZERO;
        c.alpha = 1.0;
        // Nothing below reacts while a sheet is open.
        if self.sheet.is_some() {
            c.press(99, rect(0.0, 0.0, c.size.x, c.size.y));
        }
    }

    fn win(&mut self, c: &mut Canvas, gfx: &Gfx) {
        let s = c.safe;
        let story = self.mode.tale();
        let beside = s.w > s.h * 1.3 && s.h < 520.0;
        let w = if beside { (s.w * 0.5 - 122.0).clamp(250.0, 420.0) } else { (s.w - 32.0).min(400.0) };
        let gift = if let Mode::Story(i) = self.mode { Some(i) } else { None };
        let more = if gift.is_some() { 40.0 } else { 0.0 };
        let h = 286.0 + more;
        let r = rect(if beside { s.x + 14.0 } else { s.x + (s.w - w) * 0.5 }, s.y + s.h - h - 18.0, w, h);
        c.shadow(r, 28.0, 18.0, 0.3);
        c.rrect(r, 28.0, c.look.paper, 1.0);
        let over = matches!(self.mode, Mode::Story(i) if i + 1 >= CHAPTERS.len());
        let title = self.lang.t(match self.mode {
            _ if over => "The end, for now",
            Mode::Visit(v) if VISITS[v].van => "The house rolls on!",
            Mode::Visit(_) => "A guarantee is a guarantee",
            _ => "Good as new!",
        });
        let size = c.fit(Face::Heading, 28.0, w - 40.0, title);
        c.text(Face::Heading, size, r.center().x, r.y + 44.0, 0.5, title, c.look.ink, 1.0);
        room::wages(c, &self.lang, rect(r.x, r.y + 60.0, w, 30.0), self.wages.0, self.wages.1);
        if let Some(g) = gift {
            // The present of this customer.
            let k = spring((self.wages.1 - 0.5) / 0.4);
            let text = self.lang.with("A present: {}", self.lang.t(gifts::ALL[g].name));
            let size = c.fit(Face::Bold, 15.0, w - 90.0, &text);
            let x = r.center().x - c.width(Face::Bold, size, &text) * 0.5 - 21.0;
            let old = c.scale(k.max(0.02), vec2(r.center().x, r.y + 113.0));
            if gfx.has_picture(GIFTS + g) {
                c.picture(GIFTS + g, rect(x - 4.0, r.y + 91.0, 44.0, 44.0));
            }
            c.text(Face::Bold, size, x + 44.0, r.y + 118.0, 0.0, &text, c.look.ink, 1.0);
            c.zoom = old;
        }
        let r = Rect { y: r.y + more, ..r };
        let main = rect(r.x + 20.0, r.y + 100.0, w - 40.0, 50.0);
        // On the way there is one button more.
        let half = (w - 50.0) * 0.5;
        let second = rect(r.x + 20.0, r.y + 160.0, if story { half } else { w - 40.0 }, 50.0);
        let last = rect(r.x + 20.0, r.y + 216.0, w - 40.0, 50.0);
        let closing = self.sheet.is_none();
        if story && self.button(c, 53, last, "Decorate the van", false) && !closing {
            self.sheet = None;
            self.pass(Next::Go(Screen::Van));
        }
        let tools = if story { Rect { x: second.x + half + 10.0, ..second } } else { last };
        if self.button(c, 52, tools, if story { "Tools" } else { "Tools for coins" }, false) && !closing {
            self.sheet = None;
            self.pass(Next::Go(Screen::Room));
        }
        let first = match self.mode {
            Mode::Story(_) if over => "Workshop",
            Mode::Story(_) => "Next chapter",
            Mode::Visit(_) => "Drive on",
            _ => "Repair something else",
        };
        if self.button(c, 50, main, first, true) && !closing {
            match self.mode {
                Mode::Story(i) if !over => self.travel(i + 1),
                Mode::Visit(_) => self.travel(self.chapter),
                Mode::Story(_) => self.go(Screen::Shelf),
                _ => self.go(Screen::Shelf),
            }
            self.sheet = None;
        }
        if self.button(c, 51, second, if story { "To the title" } else { "Again, with other faults" }, false) && !closing {
            match self.mode {
                Mode::Story(_) | Mode::Visit(_) => self.leave(),
                Mode::Free(i) | Mode::Look(i) => self.start_free(i),
            }
            self.sheet = None;
        }
    }

    /// A postcard from somebody whose thing was mended.
    fn postcard(&mut self, c: &mut Canvas, gfx: &Gfx) {
        let Some(p) = self.post else { return };
        let (s, l) = (c.safe, &LETTERS[p.letter]);
        let wide = s.w > s.h * 1.3;
        let away = p.away.map_or(0.0, |a| ease(a / 0.45));
        c.alpha = 1.0;
        c.rrect(rect(-4.0, -4.0, c.size.x + 8.0, c.size.y + 8.0), 0.0, 0x2B1D2E, 0.34 * (p.since * 3.0).min(1.0) * (1.0 - away));
        let w = if wide { (s.w - 80.0).min(620.0) } else { (s.w - 36.0).min(400.0) };
        let picture = if wide { vec2(w * 0.42, (s.h - 60.0).min(250.0)) } else { vec2(w - 28.0, (w - 28.0) * 0.62) };
        let text = self.lang.t(l.text).to_string();
        let column = if wide { w - picture.x - 58.0 } else { w - 40.0 };
        let lines = c.wrap(Face::Body, 16.0, column, &text);
        let written = 58.0 + lines.len() as f32 * 21.0;
        let h = if wide { (picture.y + 28.0).max(written + 24.0) } else { picture.y + 28.0 + written + 24.0 };
        let r = rect(s.x + (s.w - w) * 0.5, s.y + (s.h - h) * 0.5 + (1.0 - spring(p.since / 0.5)) * c.size.y * 0.8, w, h);
        // It flies to the others on the string.
        let to = vec2(c.size.x * 0.5, c.size.y * 0.74);
        let old = c.scale(1.0 - 0.92 * away, r.center().lerp(to, away));
        c.alpha = 1.0 - (away * 2.0 - 1.0).max(0.0);
        c.shadow(r, 8.0, 18.0, 0.35);
        c.rrect(r, 8.0, PAPER, 1.0);
        let place = &places::ALL[l.place];
        let b = rect(r.x + 14.0, r.y + 14.0, picture.x, picture.y);
        for i in 0..40 {
            let k = i as f32 / 40.0;
            c.rrect(rect(b.x, b.y + b.h * k, b.w, b.h / 40.0 + 0.6), 0.0, theme::blend(place.sky[0], place.sky[1], k), 1.0);
        }
        c.circle(vec2(b.x + b.w * 0.8, b.y + b.h * 0.24), b.h * 0.1, 0xFFF3CF, 0.9);
        c.rrect(rect(b.x, b.y + b.h * 0.78, b.w, b.h * 0.22), 0.0, place.ground, 1.0);
        if gfx.has_picture(CARDS + p.letter) {
            let d = (b.h * 1.28).min(b.w);
            c.picture(CARDS + p.letter, rect(b.center().x - d * 0.5, b.y + b.h * 0.52 - d * 0.5, d, d));
        }
        let (x, y) = if wide { (b.x + b.w + 20.0, r.y + 14.0) } else { (r.x + 20.0, b.y + b.h + 8.0) };
        let place = self.lang.t(CHAPTERS[l.place].place);
        c.text(Face::Body, 12.5, x, y + 18.0, 0.0, &format!("{} · {place}", self.lang.t("A postcard")), LIGHT.soft, 1.0);
        let name = self.lang.t(l.from.name());
        c.text(Face::Heading, c.fit(Face::Heading, 21.0, column - 50.0, name), x, y + 42.0, 0.0, name, INK, 1.0);
        // The stamp has the little screw on it.
        let stamp = rect(x + column - 38.0, y + 6.0, 38.0, 42.0);
        c.rrect(stamp.grow(2.0), 3.0, LIGHT.line, 1.0);
        c.rrect(stamp, 2.0, 0xE2725B, 1.0);
        c.circle(stamp.center(), 12.0, 0xD5DCDA, 1.0);
        for d in [vec2(7.5, 0.0), vec2(0.0, 7.5)] {
            c.line(stamp.center() - d, stamp.center() + d, 3.4, INK, 1.0);
        }
        for (i, line) in lines.iter().enumerate() {
            let k = ((p.since - 0.45 - i as f32 * 0.12) / 0.3).clamp(0.0, 1.0);
            c.text(Face::Body, 16.0, x, y + 74.0 + i as f32 * 21.0, 0.0, line, INK, k);
        }
        c.zoom = old;
        c.alpha = 1.0;
        if c.press(12, rect(0.0, 0.0, c.size.x, c.size.y)).0 && p.away.is_none() && p.since > 0.4 {
            self.cues.push(Cue::Pick);
            self.post = Some(Post { away: Some(0.0), ..p });
        }
    }

    /// Presents below or beside the window, and places for them in the van.
    fn decorate(&mut self, c: &mut Canvas, gfx: &Gfx) {
        let s = c.safe;
        c.alpha = ease(self.screen_k);
        let beside = beside(c);
        let columns = if beside { 4 } else { 6 };
        let w = if beside { (s.w * 0.5 - 40.0).clamp(250.0, 380.0) } else { (s.w - 20.0).min(520.0) };
        let cell = (w - 20.0) / columns as f32;
        let high = if beside { (s.h - 132.0) / 3.0 } else { cell.min(76.0) };
        let rows = gifts::ALL.len().div_ceil(columns);
        let h = rows as f32 * high + 54.0;
        let r = rect(if beside { s.x + 10.0 } else { s.x + (s.w - w) * 0.5 }, s.y + s.h - h - 8.0 + (1.0 - spring(self.since / 0.45)) * h, w, h);
        let spots: Vec<Vec2> = self.stop.spots.iter().map(|p| *p / c.s).collect();
        let accent = self.accent();
        let mut placed = None;
        for (i, p) in spots.iter().enumerate() {
            let there = self.keep.van.get(&i).and_then(|id| gifts::of(id));
            let open = self.present.is_some_and(|g| gifts::fits(g, i));
            if open {
                let k = 0.5 + 0.5 * (self.time * 4.0).sin();
                c.circle(*p, 21.0 + 3.0 * k, PAPER, 0.25);
                c.arc(*p, 21.0 + 3.0 * k, 0.0, std::f32::consts::TAU, 3.0, accent, 0.95);
            }
            if (open || there.is_some()) && c.press(320 + i as u32, rect(p.x - 27.0, p.y - 27.0, 54.0, 54.0)).0 {
                placed = Some((i, there, open));
            }
        }
        if let Some((i, there, open)) = placed {
            if let (Some(g), true) = (self.present, open) {
                // Two presents can change their places.
                let from = self.keep.van.iter().find(|v| v.1 == gifts::ALL[g].level).map(|v| *v.0);
                let old = self.keep.van.insert(i, gifts::ALL[g].level.to_string());
                if let Some(from) = from.filter(|f| *f != i) {
                    self.keep.van.remove(&from);
                    if let Some(old) = old {
                        self.keep.van.insert(from, old);
                    }
                }
                self.present = None;
                self.cues.push(Cue::Snap);
            } else {
                self.present = there;
                self.keep.van.remove(&i);
                self.cues.push(Cue::Pick);
            }
            self.save = true;
        }
        c.shadow(r, 24.0, 14.0, 0.28);
        c.rrect(r, 24.0, c.look.paper, 1.0);
        let any = gifts::owned(0, self.chapter);
        let text = match self.present {
            Some(g) => format!("{}, {}", self.lang.t(gifts::ALL[g].name), self.lang.with("from: {}", self.lang.t(gifts::ALL[g].from.name()))),
            None if any => self.lang.t("Choose a present, then a place for it").to_string(),
            None => self.lang.t("Mend things on the way around the world, and there will be presents").to_string(),
        };
        c.text(Face::Bold, c.fit(Face::Bold, 14.5, w - 36.0, &text), r.center().x, r.y + 28.0, 0.5, &text, c.look.ink, 1.0);
        for (g, gift) in gifts::ALL.iter().enumerate() {
            let own = gifts::owned(g, self.chapter);
            let b = rect(r.x + 10.0 + (g % columns) as f32 * cell, r.y + 42.0 + (g / columns) as f32 * high, cell, high);
            let used = self.keep.van.values().any(|v| v == gift.level);
            let (tap, held) = c.press(340 + g as u32, b);
            let back = b.grow(-3.0);
            c.rrect(back, 14.0, if self.present == Some(g) { accent } else { c.look.line }, if own { 0.9 } else { 0.4 });
            if !own {
                c.text(Face::Bold, 18.0, b.center().x, b.center().y + 6.0, 0.5, "?", c.look.soft, 0.7);
                continue;
            }
            let d = back.h.min(back.w) * if held { 0.9 } else { 1.0 };
            if gfx.has_picture(GIFTS + g) {
                c.picture(GIFTS + g, rect(b.center().x - d * 0.5, b.center().y - d * 0.5, d, d));
            }
            if used {
                c.circle(vec2(back.x + back.w - 8.0, back.y + 8.0), 5.0, 0x5C9A62, 1.0);
            }
            if tap {
                self.cues.push(Cue::Tap);
                self.present = if self.present == Some(g) { None } else { Some(g) };
            }
        }
        let title = self.lang.t("Our van").to_string();
        let card = rect(s.x + 70.0, s.y + 17.0, c.width(Face::Heading, 24.0, &title) + 36.0, 46.0);
        c.shadow(card, 23.0, 8.0, 0.2);
        c.rrect(card, 23.0, c.look.paper, 1.0);
        c.text(Face::Heading, 24.0, card.center().x, card.y + 32.0, 0.5, &title, c.look.ink, 1.0);
        if self.icon(c, 44, vec2(s.x + 38.0, s.y + 40.0), Icon::Back) {
            self.leave();
        }
        c.alpha = 1.0;
    }

    fn pause(&mut self, c: &mut Canvas) {
        let s = c.safe;
        let playing = self.screen == Screen::Work;
        let wide = s.w > 700.0;
        let w = if wide { 680.0 } else { (s.w - 24.0).min(400.0) };
        let half = if wide { (w - 60.0) * 0.5 } else { w - 40.0 };
        let left: f32 = if playing { 262.0 } else { 146.0 };
        let right = if self.check.is_some() { 416.0 } else { 370.0 };
        let h = if wide { left.max(right) + 44.0 } else { left + right };
        // Small screens get a smaller sheet instead of a scrolling one.
        let fit = ((s.h - 12.0) / h).min(1.0);
        let r = rect(s.x + (s.w - w) * 0.5, s.y + (s.h - h) * 0.5, w, h);
        let old = c.zoom;
        let pointer = c.pointer.pos;
        c.zoom = (fit, r.center());
        c.pointer.pos = (pointer - r.center() - c.shift) / fit + r.center() + c.shift;
        c.shadow(r, 28.0, 20.0, 0.35);
        c.rrect(r, 28.0, c.look.paper, 1.0);

        let x = r.x + 20.0;
        let mut y = r.y + 20.0;
        c.text(Face::Heading, 28.0, x + 2.0, y + 26.0, 0.0, self.lang.t(if playing { "Tea break" } else { "Settings" }), c.look.ink, 1.0);
        y += 46.0;
        if self.button(c, 60, rect(x, y, half, 48.0), if playing { "Carry on" } else { "Done" }, true) {
            self.sheet = None;
        }
        y += 58.0;
        if playing {
            if self.button(c, 61, rect(x, y, half, 46.0), "Start over", false) {
                self.sheet = None;
                self.pass(Next::Open(self.mode, Start::Again));
            }
            y += 56.0;
            if self.button(c, 62, rect(x, y, half, 46.0), "To the title screen", false) {
                self.leave();
            }
            y += 56.0;
        }
        let (x, mut y) = if wide { (x + half + 20.0, r.y + 24.0) } else { (x, y + 4.0) };
        let label = |c: &mut Canvas, y: f32, t: &str| c.text(Face::Bold, 14.0, x + 2.0, y + 13.0, 0.0, t, c.look.soft, 1.0);

        label(c, y, self.lang.t("Mood"));
        let mood = self.settings.mood.map_or("Different for every object", |m| THEMES[m].name);
        c.text(Face::Body, 14.0, x + half - 2.0, y + 13.0, 1.0, self.lang.t(mood), c.look.ink, 1.0);
        y += 24.0;
        let step = half / (THEMES.len() + 1) as f32;
        for i in 0..=THEMES.len() {
            let p = vec2(x + step * (i as f32 + 0.5), y + 20.0);
            let (tap, held) = c.press(70 + i as u32, rect(p.x - step * 0.5, y - 4.0, step, 48.0));
            let choice = i.checked_sub(1);
            let on = choice == self.settings.mood;
            if on {
                c.circle(p, 21.0, self.accent(), 1.0);
                c.circle(p, 18.5, c.look.paper, 1.0);
            }
            let size = if held { 14.0 } else { 16.0 };
            match choice {
                Some(t) => THEMES[t].swatch(c, p, size),
                None => {
                    // A little of everything.
                    c.circle(p, size, c.look.line, 1.0);
                    for (k, t) in [0, 2, 4].into_iter().enumerate() {
                        let d = Vec2::from_angle(k as f32 * 2.094 - 1.57) * size * 0.46;
                        c.circle(p + d, size * 0.4, THEMES[t].table_color(), 1.0);
                    }
                }
            }
            if tap && !on {
                self.set_mood(choice);
                self.cues.push(Cue::Tap);
            }
        }
        y += 54.0;
        label(c, y, self.lang.t("Music"));
        y += 22.0;
        let step = half / TRACKS.len() as f32;
        for (i, t) in TRACKS.iter().enumerate() {
            let b = rect(x + step * i as f32 + 3.0, y, step - 6.0, 34.0);
            let (tap, _) = c.press(80 + i as u32, b.grow(3.0));
            let on = i == self.settings.track;
            c.rrect(b, 17.0, if on { self.accent() } else { c.look.line }, 1.0);
            let name = self.lang.t(t.name);
            let size = c.fit(Face::Bold, 13.5, b.w - 12.0, name);
            c.text(Face::Bold, size, b.center().x, b.center().y + size * 0.35, 0.5, name, if on { 0xFFFFFF } else { c.look.ink }, 1.0);
            if tap && !on {
                self.settings.track = i;
                self.save = true;
                self.cues.push(Cue::Tap);
            }
        }
        y += 46.0;
        let (m, sfx) = (self.settings.music, self.settings.sound);
        self.settings.music = self.slide(c, 90, rect(x, y, half, 36.0), "Music volume", m);
        y += 42.0;
        self.settings.sound = self.slide(c, 91, rect(x, y, half, 36.0), "Sound volume", sfx);
        y += 50.0;
        let hw = (half - 8.0) * 0.5;
        let lang = LANGUAGES[self.settings.lang].name;
        if self.chip(c, 92, rect(x, y, hw, 38.0), lang) {
            self.settings.lang = (self.settings.lang + 1) % LANGUAGES.len();
            self.lang = Lang::new(self.settings.lang);
            self.save = true;
        }
        let buzz = self.lang.t(if self.settings.haptics { "Vibration: on" } else { "Vibration: off" }).to_string();
        if self.chip(c, 93, rect(x + hw + 8.0, y, hw, 38.0), &buzz) {
            self.settings.haptics = !self.settings.haptics;
            self.save = true;
        }
        y += 46.0;
        let who = self.lang.t(if self.settings.woman { "You play as: a woman" } else { "You play as: a man" }).to_string();
        if self.chip(c, 94, rect(x, y, half, 38.0), &who) {
            self.settings.woman = !self.settings.woman;
            self.save = true;
        }
        y += 46.0;
        let dark = self.lang.t(if self.settings.dark { "Dark theme: on" } else { "Dark theme: off" }).to_string();
        if self.chip(c, 96, rect(x, y, half, 38.0), &dark) {
            self.settings.dark = !self.settings.dark;
            self.save = true;
            self.paint();
        }
        y += 46.0;
        if let Some(check) = &self.check {
            let text = match check {
                Check::Idle => self.lang.t("Check for updates").to_string(),
                Check::Looking => self.lang.t("Looking for a new version").to_string(),
                Check::Latest(v) => self.lang.t("You have the latest version, {}").replace("{}", v),
                Check::Failed => self.lang.t("Could not check, try again later").to_string(),
            };
            let looking = *check == Check::Looking;
            if self.chip(c, 95, rect(x, y, half, 38.0), &text) && !looking {
                self.check = Some(Check::Looking);
                self.ask = true;
            }
        }
        c.zoom = old;
        c.pointer.pos = pointer;
    }

    fn chip(&mut self, c: &mut Canvas, id: u32, r: Rect, label: &str) -> bool {
        let (tap, held) = c.press(id, r);
        let press = c.feel(id, held);
        let old = c.scale(1.0 - 0.05 * press, r.center());
        c.rrect(r, r.h * 0.5, if held { c.look.held } else { c.look.line }, 1.0);
        let size = c.fit(Face::Bold, 13.5, r.w - 16.0, label);
        c.text(Face::Bold, size, r.center().x, r.center().y + size * 0.35, 0.5, label, c.look.ink, 1.0);
        c.zoom = old;
        if tap {
            self.cues.push(Cue::Tap);
        }
        tap
    }

    fn slide(&mut self, c: &mut Canvas, id: u32, r: Rect, label: &str, value: f32) -> f32 {
        let text = self.lang.t(label);
        c.text(Face::Body, 14.0, r.x + 2.0, r.y + 23.0, 0.0, text, c.look.ink, 1.0);
        let track = rect(r.x + r.w * 0.48, r.y + 15.0, r.w * 0.52 - 10.0, 6.0);
        c.press(id, r);
        if c.pointer.pressed && c.holds(id) {
            self.slider = Some(id);
        }
        let mut v = value;
        if self.slider == Some(id) && c.pointer.down {
            v = ((c.pointer.pos.x - track.x) / track.w).clamp(0.0, 1.0);
            self.save = true;
        }
        c.rrect(track, 3.0, c.look.line, 1.0);
        c.rrect(rect(track.x, track.y, (track.w * v).max(6.0), 6.0), 3.0, self.accent(), 1.0);
        let p = vec2(track.x + track.w * v, track.center().y);
        c.circle(p, 11.0, self.accent(), 1.0);
        c.circle(p, 6.0, c.look.paper, 1.0);
        v
    }

    /// A big screw that turns in while the new version loads.
    fn updating(&mut self, c: &mut Canvas) {
        let (text, p) = match &self.update {
            Update::None => return,
            Update::Loading(v, p) => (format!("{} {v}: {:.0}%", self.lang.t("New version"), p * 100.0), *p),
            Update::Installing => (self.lang.t("Installing the new version").to_string(), 1.0),
            Update::Failed => (self.lang.t("The update did not work, next time then").to_string(), 1.0),
        };
        let s = c.safe;
        let w = (s.w - 32.0).min(360.0);
        let r = rect(s.x + (s.w - w) * 0.5, s.y + s.h - 84.0, w, 66.0);
        c.shadow(r, 24.0, 12.0, 0.28);
        c.rrect(r, 24.0, c.look.paper, 1.0);
        let m = vec2(r.x + 36.0, r.y + 33.0);
        c.circle(m, 21.0, 0xA9B8BD, 1.0);
        c.circle(m, 17.0, 0xD5DCDA, 1.0);
        for a in [0.0, std::f32::consts::FRAC_PI_2] {
            let d = Vec2::from_angle(p * 12.0 + self.time * 1.5 + a) * 10.0;
            c.line(m - d, m + d, 4.5, INK, 1.0);
        }
        let size = c.fit(Face::Bold, 15.0, w - 88.0, &text);
        c.text(Face::Bold, size, r.x + 68.0, r.y + 29.0, 0.0, &text, c.look.ink, 1.0);
        let bar = rect(r.x + 68.0, r.y + 41.0, w - 92.0, 6.0);
        c.rrect(bar, 3.0, c.look.line, 1.0);
        c.rrect(rect(bar.x, bar.y, (bar.w * p).max(6.0), 6.0), 3.0, self.accent(), 1.0);
    }

    // --- for tests and screenshots ----------------------------------------

    /// Fills the screen with a picture of an object, for the icon of the app.
    pub fn draw_icon(&mut self, still: crate::bench::Still) {
        let Some(mut gfx) = self.gfx.take() else { return };
        let theme = &THEMES[still.place.1];
        gfx.paint_table(&still.plain.map_or_else(|| theme::table(theme, still.place.0, None), theme::backdrop));
        self.bench.scene(&still, &mut gfx, theme, self.size);
        self.gfx = Some(gfx);
    }

    /// Plays one hinted step at once. Returns false when the object is finished.
    pub fn auto_step(&mut self) -> bool {
        let r = &mut self.bench.repair;
        let a = r.next();
        r.apply(a);
        self.dirty = true;
        a != Action::Finish
    }

    /// Opens an object at once with the faults it has in the story.
    pub fn start_level_with_story_faults(&mut self, level: usize) {
        let id = levels::ALL[level]().id;
        let chapter = CHAPTERS.iter().position(|c| c.level == id).unwrap_or(0);
        self.curtain = None;
        self.open(Some((Mode::Story(chapter), Start::New)));
        self.bench.guide = false;
    }

    pub fn dirty(&mut self) {
        self.dirty = true;
    }

    pub fn bench(&mut self) -> &mut Bench {
        &mut self.bench
    }

    pub fn open_shelf(&mut self) {
        self.go(Screen::Shelf);
    }

    pub fn open_finds(&mut self) {
        self.go(Screen::Finds);
    }

    /// The next line of a conversation.
    pub fn next_line(&mut self) {
        if let Screen::Talk { outro, line } = self.screen {
            self.screen = Screen::Talk { outro, line: line + 1 };
            self.said = 0.0;
        }
    }

    /// Chooses a pot of paint.
    pub fn choose_paint(&mut self, color: u32) {
        let id = self.bench.repair.level.id;
        self.keep.looks.entry(id.to_string()).or_default().paint = Some(color);
        if let Some(c) = &mut self.bench.coat {
            c.recolour(&levels::ALL[levels::index(id).unwrap_or(0)](), Some(color));
        }
    }

    /// Paints everything that is left.
    pub fn paint_all(&mut self) {
        if let Some(c) = &mut self.bench.coat {
            c.finish();
        }
    }

    /// Puts the sticker on.
    pub fn seal(&mut self) {
        if self.stage == Stage::Seal {
            self.seal.fly = Some((App::seal_home(&self.canvas), 0.0));
        }
    }

    /// Opens the colours beside the finished object.
    pub fn open_palette(&mut self) {
        self.palette.open = true;
    }

    /// The story of a find is on the screen.
    pub fn reading(&self) -> bool {
        self.found.is_some()
    }

    pub fn open_room(&mut self, shop: bool, page: usize, scroll: f32) {
        self.go(Screen::Room);
        self.scroll = (scroll, 0.0);
        self.room.enter(&self.keep);
        self.room.shop = shop;
        self.room.page = page;
    }

    /// Ends a free repair of the object on the bench.
    pub fn open_win(&mut self) {
        self.mode = Mode::Free(0);
        self.finished();
        self.admired();
    }

    /// The sheet after a repair of the journey.
    pub fn win_chapter(&mut self) {
        self.finished();
        self.sheet = Some(Sheet::Win);
        self.wages.1 = 0.0;
    }

    /// The customer comes back for the mended object of a chapter.
    pub fn end_chapter(&mut self) {
        self.finished();
        self.admired();
    }

    /// Opens something that happens on the way, by its name.
    pub fn start_visit(&mut self, id: &str) {
        let v = VISITS.iter().position(|v| v.talk.id == id).expect("visit");
        self.pass(Next::Open(Mode::Visit(v), Start::New));
    }

    pub fn open_van(&mut self, present: Option<usize>) {
        self.turn_to(Screen::Van);
        self.present = present;
    }

    /// Puts the postcard away.
    pub fn skip_post(&mut self) {
        self.post = None;
    }

    /// Puts the ear onto a fault that nobody knows yet, or a little beside it.
    pub fn put_ear(&mut self, n: usize, beside: Vec2) {
        if !self.ear.on {
            self.ear = Ear::put(true);
        }
        let Some((_, (part, _))) = self.faults.iter().enumerate().filter(|(i, _)| self.known[*i] == Known::No).nth(n) else { return };
        if let Some(s) = self.bench.repair.level.parts.iter().position(|p| p.id == *part) {
            self.ear.at = Some(self.bench.heart(s) / self.canvas.s + beside);
        }
    }

    pub fn open_menu(&mut self) {
        self.sheet = Some(Sheet::Pause);
    }

    /// The film or a trip at a moment, or the choice before it.
    pub fn open_road(&mut self, ride: Ride, t: f32) {
        if let Ride::Choice(k) = ride {
            self.settings.woman = k < 0.5;
            self.hero = (k, 0.0);
            self.go(Screen::Hero);
        } else {
            self.go(Screen::Road(ride));
        }
        self.ride = t;
        self.after = Next::Title;
    }

    /// The note, in the van or on top of the work.
    pub fn open_note(&mut self) {
        if self.screen == Screen::Work { self.sheet = Some(Sheet::Note) } else { self.read_note() }
    }

    /// Goes straight to the bench, without the conversation.
    pub fn skip_talk(&mut self) {
        self.hush();
        self.bench.locked = false;
        self.go(Screen::Work);
    }

    pub fn use_mood(&mut self, i: usize) {
        self.set_mood(Some(i.min(THEMES.len() - 1)));
    }
}

fn title_bench() -> Bench {
    let mut b = Bench::new(levels::ALL[levels::index("tram").expect("tram")](), &[]);
    b.show_off();
    b
}

/// Story, workshop, settings, the unfinished repair, which moves the others only when it is there, the room and the van.
fn title_buttons(c: &Canvas, extra: bool) -> [Rect; 6] {
    let s = c.safe;
    let tall = c.size.y > c.size.x;
    let w = if tall { (s.w - 48.0).min(340.0) } else { (s.w * 0.38).min(304.0) };
    let (x, y) = (if tall { s.x + (s.w - w) * 0.5 } else { s.x + 36.0 }, s.y + s.h - 150.0);
    let first = rect(x, y - 66.0, w, if extra { 56.0 } else { 0.0 });
    [rect(x, y, w, 56.0), rect(x, y + 68.0, w - 174.0, 52.0), rect(x + w - 50.0, y + 70.0, 48.0, 48.0), first, rect(x + w - 106.0, y + 70.0, 48.0, 48.0), rect(x + w - 162.0, y + 70.0, 48.0, 48.0)]
}

fn done_button(c: &Canvas) -> Rect {
    let s = c.safe;
    // Held sideways there is no room below the object.
    let beside = s.w > s.h * 1.3;
    // The brush has its place on the right.
    let w = if beside { (s.w * 0.28).min(260.0) } else { (s.w - 60.0).min(330.0) };
    rect(if beside { s.x + s.w - w - 24.0 } else { s.x + (s.w - w) * 0.5 }, s.y + s.h - 74.0, w - 58.0, 54.0)
}

/// The button without a brush beside it.
fn wide_button(c: &Canvas) -> Rect {
    let done = done_button(c);
    Rect { w: done.w + 58.0, ..done }
}

pub(crate) fn ease(k: f32) -> f32 {
    1.0 - (1.0 - k.clamp(0.0, 1.0)).powi(3)
}

/// Seconds between two words of a conversation.
const WORD: f32 = 0.055;

/// Goes a little too far, then back.
pub(crate) fn spring(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.4 * k * k * k + 1.4 * k * k
}

/// On a phone held sideways the cards stand on the left.
fn beside(c: &Canvas) -> bool {
    c.safe.w > c.safe.h * 1.3 && c.safe.h < 520.0
}

/// A round shutter closes and opens again between two screens.
fn curtain(c: &mut Canvas, k: f32) {
    let open = (k * 2.0 - 1.0).abs();
    let far = c.size.length() * 0.55;
    let r = far * (1.0 - (1.0 - open).powi(2)) * 1.05;
    let m = c.size * 0.5;
    c.alpha = 1.0;
    c.shift = Vec2::ZERO;
    let n = 40;
    for i in 0..n {
        let [a, b] = [i, i + 1].map(|i| Vec2::from_angle(i as f32 / n as f32 * std::f32::consts::TAU));
        let out = far * 1.3;
        c.poly(&[m + a * r, m + a * out, m + b * out, m + b * r], INK, 1.0);
    }
}

fn bubble(c: &mut Canvas, text: &str, y: f32, a: f32) {
    let s = c.safe;
    let lines = c.wrap(Face::Bold, 15.0, (s.w - 72.0).min(420.0), text);
    let w = lines.iter().map(|l| c.width(Face::Bold, 15.0, l)).fold(0.0, f32::max) + 36.0;
    let h = lines.len() as f32 * 21.0 + 18.0;
    let r = rect(s.x + (s.w - w) * 0.5, y - (1.0 - a) * 8.0, w, h);
    let old = c.alpha;
    c.alpha *= a;
    c.shadow(r, 18.0, 10.0, 0.25);
    c.rrect(r, 18.0, c.look.paper, 1.0);
    for (i, l) in lines.iter().enumerate() {
        c.text(Face::Bold, 15.0, r.center().x, r.y + 24.0 + i as f32 * 21.0, 0.5, l, c.look.ink, 1.0);
    }
    c.alpha = old;
}

/// A pointing hand whose finger tip is at `p`.
fn hand(c: &mut Canvas, p: Vec2, k: f32, a: f32) {
    let old = c.zoom;
    c.zoom = (k, p);
    let at = |x: f32, y: f32| p + vec2(x, y);
    for (grow, col) in [(5.0, INK), (0.0, PAPER)] {
        c.line(at(2.0, 6.0), at(8.0, 30.0), 11.0 + grow, col, a);
        c.line(at(14.0, 24.0), at(16.0, 34.0), 10.0 + grow, col, a);
        c.line(at(22.0, 25.0), at(24.0, 36.0), 10.0 + grow, col, a);
        c.line(at(-1.0, 33.0), at(6.0, 42.0), 9.0 + grow, col, a);
        c.oval(at(15.0, 41.0), vec2(13.0, 12.0) + grow * 0.5, 0.2, col, a);
    }
    c.zoom = old;
}

#[derive(Clone, Copy)]
pub(crate) enum Icon { Pause, Hint, Flip, Settings, Back, Skip, Eye, Brush, Home, Basket, Ear, Van }

impl Icon {
    pub(crate) fn draw(self, c: &mut Canvas, p: Vec2, col: u32) {
        let at = |x: f32, y: f32| p + vec2(x, y);
        let w = 3.2;
        match self {
            Icon::Pause => {
                c.line(at(-4.5, -6.5), at(-4.5, 6.5), 4.4, col, 1.0);
                c.line(at(4.5, -6.5), at(4.5, 6.5), 4.4, col, 1.0);
            }
            Icon::Hint => {
                c.arc(at(0.0, -3.0), 7.5, 2.36, 7.07, w, col, 1.0);
                c.line(at(-3.4, 6.0), at(3.4, 6.0), w, col, 1.0);
                c.line(at(-1.8, 10.5), at(1.8, 10.5), w, col, 1.0);
            }
            Icon::Flip => {
                c.arc(p, 8.5, -2.6, 0.2, w, col, 1.0);
                c.arc(p, 8.5, 0.55, 3.35, w, col, 1.0);
                c.line(at(8.6, 1.6), at(4.6, -1.8), w, col, 1.0);
                c.line(at(8.6, 1.6), at(12.0, -2.6), w, col, 1.0);
                c.line(at(-8.6, -1.6), at(-4.6, 1.8), w, col, 1.0);
                c.line(at(-8.6, -1.6), at(-12.0, 2.6), w, col, 1.0);
            }
            Icon::Settings => {
                for (y, x) in [(-6.5, 4.0), (0.0, -4.0), (6.5, 2.0)] {
                    c.line(at(-9.0, y), at(9.0, y), 2.8, col, 1.0);
                    c.circle(at(x, y), 4.2, col, 1.0);
                    c.circle(at(x, y), 1.8, c.look.paper, 1.0);
                }
            }
            Icon::Ear => {
                c.arc(at(0.5, -2.0), 8.2, -3.5, 0.75, w, col, 1.0);
                c.line(at(6.4, 3.6), at(2.6, 7.4), w, col, 1.0);
                c.arc(at(-0.6, 7.0), 3.4, 0.1, 2.7, w, col, 1.0);
                c.arc(at(0.6, -2.0), 3.6, -3.3, 0.6, 2.6, col, 1.0);
                c.line(at(3.4, 0.2), at(0.6, 3.2), 2.6, col, 1.0);
            }
            Icon::Van => {
                c.rrect(rect(p.x - 11.5, p.y - 8.0, 23.0, 13.5), 4.0, col, 1.0);
                c.rrect(rect(p.x - 8.5, p.y - 5.2, 9.0, 4.8), 1.2, c.look.paper, 1.0);
                c.rrect(rect(p.x + 3.4, p.y - 5.2, 5.4, 4.8), 1.2, c.look.paper, 1.0);
                for x in [-5.6, 5.6] {
                    c.circle(at(x, 5.8), 4.6, c.look.paper, 1.0);
                    c.circle(at(x, 5.8), 3.3, col, 1.0);
                }
            }
            Icon::Brush => paint::brush(c, p, col, 0xE2725B),
            Icon::Home => {
                c.line(at(-9.5, -0.5), at(0.0, -9.0), w, col, 1.0);
                c.line(at(0.0, -9.0), at(9.5, -0.5), w, col, 1.0);
                c.line(at(-6.5, 0.0), at(-6.5, 8.0), w, col, 1.0);
                c.line(at(6.5, 0.0), at(6.5, 8.0), w, col, 1.0);
                c.line(at(-6.5, 8.0), at(6.5, 8.0), w, col, 1.0);
                c.line(at(0.0, 7.0), at(0.0, 3.0), 3.6, col, 1.0);
            }
            Icon::Basket => {
                c.line(at(-9.5, -2.0), at(9.5, -2.0), w, col, 1.0);
                c.line(at(-7.8, -1.0), at(-5.5, 8.0), w, col, 1.0);
                c.line(at(7.8, -1.0), at(5.5, 8.0), w, col, 1.0);
                c.line(at(-5.5, 8.0), at(5.5, 8.0), w, col, 1.0);
                c.arc(at(0.0, -2.0), 6.2, 3.3, 6.12, w, col, 1.0);
                c.line(at(0.0, 2.0), at(0.0, 4.2), w, col, 1.0);
            }
            Icon::Back => {
                c.line(at(3.5, -8.0), at(-4.5, 0.0), 3.6, col, 1.0);
                c.line(at(-4.5, 0.0), at(3.5, 8.0), 3.6, col, 1.0);
            }
            Icon::Eye => {
                c.arc(at(0.0, 7.0), 12.0, -2.5, -0.64, 2.4, col, 1.0);
                c.arc(at(0.0, -7.0), 12.0, 0.64, 2.5, 2.4, col, 1.0);
                c.circle(p, 3.6, col, 1.0);
            }
            Icon::Skip => {
                for x in [-5.0, 3.0] {
                    c.line(at(x - 2.5, -6.5), at(x + 3.5, 0.0), w, col, 1.0);
                    c.line(at(x + 3.5, 0.0), at(x - 2.5, 6.5), w, col, 1.0);
                }
            }
        }
    }
}

impl crate::theme::Theme {
    fn swatch(&self, c: &mut Canvas, p: Vec2, r: f32) {
        c.circle(p, r, self.table_color(), 1.0);
        c.circle(p, r * 0.55, self.mat, 1.0);
        c.circle(p + vec2(r * 0.42, -r * 0.42), r * 0.24, self.sun_color, 1.0);
    }
}

/// Every text of the interface, so that tests can look for missing translations.
pub const TEXTS: &[&str] = &[
    "Somebody is waiting for you", "A breakdown on the way", "Under guarantee", "The house rolls on!", "A guarantee is a guarantee", "Drive on", "A postcard",
    "Read the story again", "Start the story", "Chapter {}", "Workshop", "Still held by: {}", "Not yet, first take care of: {}",
    "This one is broken for good. Take the new one", "It does not fit there", "Drag beside the object to turn it around",
    "Trace the crack to fill it with golden glue", "Wipe the dirt off with the napkin", "Hold your finger on a rusty spot to oil it",
    "Hold your finger on a burnt spot to solder it", "Hold your finger on the tape, the pencil winds it up", "Carry on: {}", "Works like new!",
    "Drag to look around, tap it to hear it again", "Different for every object", "You play as: a woman", "You play as: a man", "Hold your finger on the screw to undo it",
    "Broken: {}. Pull it out, it goes into the box", "Pull this out: {}", "Take a screw from the dish and put it into its hole", "Plug the cable back in", "Drag it into place: {}",
    "Hold the screw to tighten it", "Everything is in place. Tap it to try it out!", "Mended:", "Surprise me", "The end, for now", "Good as new!",
    TITLE, "Next chapter", "Repair something else", "To the title screen", "Again, with other faults", "Tea break", "Settings", "Carry on", "Done", "Start over",
    "Mood", "Music", "Music volume", "Sound volume", "Vibration: on", "Vibration: off", "Dark theme: on", "Dark theme: off", "New version", "Installing the new version",
    "The update did not work, next time then", "Check for updates", "Looking for a new version", "You have the latest version, {}", "Could not check, try again later", "To work", "Tools for coins", "Tools", "To the title",
];

/// People who have a portrait.
pub const PEOPLE: &[Who] = &[Who::You, Who::Otto, Who::Varga, Who::Mira, Who::Leon, Who::Sam, Who::Nadia, Who::Arun, Who::Tashi, Who::Hana, Who::Stepan, Who::Rosa];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_repair_pays_once_and_is_saved() {
        let mut app = App::new("en", "", 1);
        assert_eq!(app.keep.coins, 0);
        app.start_level_with_story_faults(1);
        app.skip_talk();
        app.mode = Mode::Free(0);
        while app.auto_step() {}
        // The last tap of the player.
        app.bench.alive = Some(0.0);
        for _ in 0..200 {
            app.frame(1.0 / 60.0);
        }
        assert!(app.screen == Screen::Show, "the repair is finished");
        let first = app.keep.coins;
        assert!((20..=30).contains(&first), "{first}");
        app.start_level_with_story_faults(1);
        app.mode = Mode::Free(0);
        app.finished();
        let second = app.keep.coins - first;
        assert!((10..=15).contains(&second), "{second}");
        let save = app.saved();
        assert_eq!(App::new("en", &save, 1).keep, app.keep);
    }

    fn run(app: &mut App, seconds: f32) {
        (0..(seconds * 60.0) as usize).for_each(|_| { app.frame(1.0 / 60.0); });
    }

    #[test]
    fn the_first_start_tells_how_it_began() {
        let mut app = App::new("en", "", 1);
        app.enter();
        run(&mut app, 2.0);
        assert_eq!(app.screen, Screen::Hero);
        app.pass(Next::Go(Screen::Road(Ride::Film)));
        run(&mut app, road::FILM_END + 2.0);
        assert_eq!(app.screen, Screen::Road(Ride::Film), "it waits for the player");
        app.arrive();
        run(&mut app, 2.0);
        assert!(app.mode == Mode::Story(0) && app.screen == Screen::Talk { outro: false, line: 0 });
        // Only once.
        let mut app = App::new("en", &app.saved(), 1);
        app.enter();
        run(&mut app, 2.0);
        assert_eq!(app.screen, Screen::Title);
        // Who has played already lands on the title after the film.
        let mut app = App::new("en", "mended=clock\nchapter=2", 1);
        app.enter();
        run(&mut app, 2.0);
        assert!(app.screen == Screen::Hero && app.after == Next::Title);
    }

    #[test]
    fn the_van_drives_to_the_next_chapter_by_itself() {
        let mut app = App::new("en", "road=1\nchapter=3", 1);
        app.travel(3);
        run(&mut app, 2.0);
        assert_eq!(app.screen, Screen::Road(Ride::Trip(2, 3)));
        run(&mut app, road::TRIP_END + 2.0);
        assert!(app.mode == Mode::Story(3) && app.screen == Screen::Talk { outro: false, line: 0 });
    }

    #[test]
    fn the_van_breaks_down_halfway_and_drives_on() {
        let mut app = App::new("en", "road=1\nchapter=2", 1);
        app.travel(2);
        run(&mut app, 2.0);
        assert_eq!(app.screen, Screen::Road(Ride::Halt(1, 2)));
        run(&mut app, road::TRIP_END + 2.0);
        assert!(matches!(app.mode, Mode::Visit(v) if VISITS[v].van) && app.screen == Screen::Talk { outro: false, line: 0 });
        // It can be put away in the middle.
        app.skip_talk();
        (0..12).for_each(|_| { app.auto_step(); });
        app.keep_work();
        let known = app.known.clone();
        let mut app = App::new("en", &app.saved(), 1);
        let mode = app.kept().expect("kept repair").mode;
        app.pass(Next::Open(mode, Start::Resume));
        run(&mut app, 1.0);
        let k = app.kept().expect("kept repair");
        assert!(matches!(k.mode, Mode::Visit(_)) && k.known == known);
        app.finished();
        assert!(app.keep.visits.len() == 1 && app.chapter == 2);
        app.travel(2);
        run(&mut app, 2.0);
        assert_eq!(app.screen, Screen::Road(Ride::Rest(1, 2)));
        run(&mut app, road::TRIP_END + 2.0);
        assert_eq!(app.mode, Mode::Story(2));
        // The postcard waits until it has been read, then the customer comes.
        assert!(app.post.is_some());
        run(&mut app, 3.0);
        app.post.as_mut().unwrap().away = Some(0.0);
        run(&mut app, 1.0);
        assert_eq!(app.post, None);
    }

    #[test]
    fn everybody_comes_back_even_to_somebody_who_has_mended_everything() {
        let mut app = App::new("en", "road=1\nchapter=12\nlooks=lantern:3B4D78:0", 1);
        for i in 0..VISITS.len() {
            app.travel(12);
            run(&mut app, 2.0);
            let Mode::Visit(v) = app.mode else { panic!("visit {i}") };
            for (outro, n) in [(false, VISITS[v].talk.intro.len()), (true, VISITS[v].talk.outro.len())] {
                assert!((0..n).all(|l| app.words(&VISITS[v].talk, outro, l).is_some_and(|w| !w.1.is_empty() && !w.1.contains("{}"))));
            }
            app.skip_talk();
            while app.auto_step() {}
            assert!(app.bench.repair.done(), "{}", VISITS[v].talk.id);
            app.finished();
        }
        assert_eq!(app.keep.visits.len(), VISITS.len());
        assert_eq!(App::new("en", &app.saved(), 1).keep, app.keep);
        app.travel(12);
        run(&mut app, 2.0);
        assert_eq!(app.screen, Screen::Title);
    }

    #[test]
    fn the_ear_finds_every_fault_and_earns_coins() {
        for (w, h) in [(1080, 2340), (2340, 1080)] {
            for level in 0..levels::count() {
                let mut app = App::new("en", "road=1\nchapter=12", 1);
                app.resize(w, h, 3.0, [0.0; 4]);
                app.start_level_with_story_faults(level);
                app.skip_talk();
                app.known.fill(Known::No);
                run(&mut app, 1.0);
                assert!(app.known.iter().all(|k| *k == Known::No), "level {level}: {:?}", app.known);
                let coins = app.keep.coins;
                for _ in 0..app.faults.len() {
                    let left = app.known.iter().filter(|k| **k == Known::No).count();
                    for _ in 0..400 {
                        app.put_ear(0, Vec2::ZERO);
                        app.frame(1.0 / 60.0);
                        if app.known.iter().filter(|k| **k == Known::No).count() < left {
                            break;
                        }
                    }
                    assert!(app.known.iter().filter(|k| **k == Known::No).count() < left, "level {level}: {:?} {:?}", app.faults, app.known);
                }
                assert_eq!(app.keep.coins, coins + ear::BONUS, "level {level}: {:?}", app.known);
            }
        }
    }

    #[test]
    fn a_mended_thing_is_painted_and_gets_the_guarantee() {
        let mut app = App::new("en", "", 1);
        app.start_level_with_story_faults(1);
        app.skip_talk();
        while app.auto_step() {}
        app.bench.alive = Some(0.0);
        run(&mut app, 3.0);
        assert!(app.stage == Stage::Paint && app.bench.coat.is_some());
        app.choose_paint(0x3F9490);
        app.paint_all();
        run(&mut app, 1.5);
        assert!(app.stage == Stage::Seal && app.bench.coat.is_none() && app.seal.place.is_some());
        app.seal();
        run(&mut app, 1.0);
        assert_eq!(app.stage, Stage::Admire);
        let look = app.keep.looks[app.bench.repair.level.id];
        assert_eq!((look.paint, look.sticker), (Some(0x3F9490), Some(paint::GUARANTEE)));
        // Leaving in the middle of the work does no harm.
        app.finished();
        app.admired();
        run(&mut app, 2.0);
        assert!(app.bench.coat.is_none());
    }

    #[test]
    fn better_tools_are_faster() {
        let time = |save: &str| {
            let help = rack::Help::of(&App::new("en", save, 1).keep);
            help.speed(Fault::Joint)
        };
        assert_eq!(time(""), 1.0);
        assert!(time("own=pro-iron\nused=pro-iron") > 1.5);
        assert_eq!(time("own=pro-iron"), 1.0, "it was put away");
    }

    #[test]
    fn old_saves_get_coins_for_what_was_mended() {
        let app = App::new("en", "mended=clock,radio,tram", 1);
        assert_eq!(app.keep.coins, 60);
        // Only once: from now on the coins are part of the save.
        assert_eq!(App::new("en", &app.saved(), 1).keep.coins, 60);
        assert_eq!(App::new("en", "mended=clock,radio,tram\ncoins=0", 1).keep.coins, 0);
    }
}
