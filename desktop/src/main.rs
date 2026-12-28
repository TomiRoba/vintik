//! Desktop shell for development.
//!
//! ```text
//! repair-desktop                      interactive window (without sound)
//! repair-desktop --shot out.png ...   renders one picture and quits
//!   --size 1080x2340 --lang ru --theme 0..4 --frames 60 --density 2.6
//!   --level clock      opens an object in free mode, --chapter 0 one of the story
//!   --steps 5          solves that many steps first, --turn yaw,pitch in degrees
//!   --season winter|spring|summer|autumn   around New Year with --season holidays
//!   --cat look|yawn|pat|pet   what the cat does
//!   --work "clock|gear:Worn,hand:Dirty"  opens an object with these faults
//!   --tap .5,.5,.2,.9   touches these places one after another
//!   --drag .4,.4,.5,.4  leaves a finger on the screen after moving it there
//!   --visit van-light  opens something that happens on the way
//!   --at 6.5            seconds into the film or a trip, --to 3 the chapter of the trip
//!   --card 1            tells which graphics card draws
//!   --dark              dark theme
//!   --screen intro|hero|film|trip|halt|rest|letter|van|ear|wages|title|talk|note|thanks|work|tasks|tool|show|paint|find|shelf|finds|room|shop|goods|paint|seal|admire|pause|win
//! repair-desktop --shot out.png --size 1024x1024 --icon screw  draws an icon
//! repair-desktop --lines ru            prints the lines of the story for recording
//! repair-desktop --wav out.wav        writes a minute of music, --track 0..2
//! ```

use glutin::config::ConfigTemplateBuilder;
use glutin::context::{ContextApi, ContextAttributesBuilder, NotCurrentGlContext, PossiblyCurrentContext, Version};
use glutin::display::{GetGlDisplay, GlDisplay};
use glutin::surface::{GlSurface, Surface, SwapInterval, WindowSurface};
use glutin_winit::{DisplayBuilder, GlWindow};
use repair_core::app::{App, Check, Touch};
use repair_core::lang::Lang;
use repair_core::repair::Action;
use repair_core::road::Ride;
use repair_core::{audio, levels, story};
use std::num::NonZeroU32;
use std::time::Instant;
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::{ElementState, KeyEvent, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::raw_window_handle::HasWindowHandle;
use winit::window::{Window, WindowId};

mod icons;

/// Laptops with two graphics cards draw with the weak one unless the driver of the strong one is loaded first.
#[cfg(windows)]
fn wake_strong_card() {
    #[link(name = "kernel32")]
    extern "system" {
        fn LoadLibraryA(name: *const std::ffi::c_char) -> *mut std::ffi::c_void;
    }
    unsafe { LoadLibraryA(c"nvapi64.dll".as_ptr()) };
}
#[cfg(not(windows))]
fn wake_strong_card() {}

const DT: f32 = 1.0 / 60.0;

struct Gl {
    window: Window,
    surface: Surface<WindowSurface>,
    context: PossiblyCurrentContext,
}

struct Shell {
    app: App,
    gl: Option<Gl>,
    args: Vec<String>,
    last: Instant,
    cursor: (f32, f32),
}

impl Shell {
    fn arg(&self, name: &str) -> Option<&str> {
        let i = self.args.iter().position(|a| a == name)?;
        self.args.get(i + 1).map(String::as_str)
    }

    fn num<T: std::str::FromStr>(&self, name: &str, default: T) -> T {
        self.arg(name).and_then(|v| v.parse().ok()).unwrap_or(default)
    }

    fn run(&mut self, frames: usize) {
        for _ in 0..frames {
            self.app.frame(DT);
        }
    }

    fn prepare(&mut self) {
        let screen = self.arg("--screen").unwrap_or("work").to_owned();
        if let Some(l) = self.arg("--level") {
            let i = levels::index(l).expect("unknown level");
            self.app.start_free(i);
            self.run(60);
        } else if let Some(c) = self.arg("--chapter").and_then(|c| c.parse().ok()) {
            self.app.start_story(c);
            self.run(60);
            if !matches!(screen.as_str(), "talk" | "thanks" | "note") {
                self.app.skip_talk();
            }
        }
        if let Some(id) = self.arg("--visit").map(str::to_owned) {
            self.app.start_visit(&id);
            self.run(60);
            if !matches!(screen.as_str(), "talk" | "thanks" | "note") {
                self.app.skip_talk();
            }
        }
        if screen != "letter" {
            self.app.skip_post();
        }
        if self.arg("--work").is_some() {
            self.app.carry_on();
            self.run(60);
        }
        for _ in 0..self.num("--steps", 0) {
            self.app.auto_step();
        }
        if let Some((y, p)) = self.arg("--turn").and_then(|v| v.split_once(',')) {
            let (y, p): (f32, f32) = (y.parse().unwrap(), p.parse().unwrap());
            self.app.bench().set_view(y.to_radians(), p.to_radians());
        }
        match screen.as_str() {
            "intro" => self.app.play_intro(),
            "hero" => self.app.open_road(Ride::Choice(self.num("--part", 0.0)), self.num("--at", 1.0)),
            "film" => self.app.open_road(Ride::Film, self.num("--at", 0.0)),
            "trip" => {
                let to = self.num("--to", 1);
                self.app.open_road(Ride::Trip(to - 1, to), self.num("--at", 0.0));
            }
            "halt" | "rest" => {
                let to = self.num("--to", 2);
                self.app.open_road(if screen == "halt" { Ride::Halt(to - 1, to) } else { Ride::Rest(to - 1, to) }, self.num("--at", 0.0));
            }
            // The van with its presents, --part 3 is chosen.
            "van" => {
                self.app.open_van(self.arg("--part").and_then(|p| p.parse().ok()));
                self.run(60);
            }
            "letter" => {
                self.app.start_story(self.num("--chapter", 2));
                self.run((self.num("--at", 2.0f32) * 60.0) as usize + 30);
            }
            // Listens to the fault number --part, --at points beside it.
            "ear" => {
                self.run(60);
                for _ in 0..self.num("--frames", 30) {
                    self.app.put_ear(self.num("--part", 0), repair_core::glam::vec2(self.num("--at", 0.0f32), 0.0));
                    self.run(1);
                }
            }
            // The customer at the window, and how the thing goes to the shelf or home.
            "talk" => {
                self.run(90);
                // --line 2 --at 1.5: a moment of a later line.
                for _ in 1..self.num("--line", 1) {
                    self.app.next_line();
                }
                self.run((self.num("--at", 0.7f32) * 60.0) as usize);
            }
            "note" | "tasks" => self.app.open_note(),
            "thanks" => {
                self.app.skip_talk();
                while self.app.auto_step() {}
                self.app.end_chapter();
                self.run(70);
                for _ in 1..self.num("--line", 1) {
                    self.app.next_line();
                }
                self.run((self.num("--at", 0.0f32) * 60.0) as usize);
            }
            "shelf" => self.app.open_shelf(),
            "finds" => self.app.open_finds(),
            "room" => self.app.open_room(false, 0, self.num("--scroll", 0.0)),
            "shop" | "goods" => self.app.open_room(true, if screen == "goods" { 1 } else { self.num("--page", 0) }, self.num("--scroll", 0.0)),
            "pause" => {
                self.app.check = Some(match self.arg("--check") {
                    Some("latest") => Check::Latest("0.2.1".into()),
                    Some("failed") => Check::Failed,
                    _ => Check::Idle,
                });
                self.app.open_menu();
            }
            "tool" => {
                // Does what the hint says and stops in the middle.
                self.run(60);
                self.app.bench().ask_hint();
                self.run(50);
                let (a, _) = self.app.bench().hint_points().expect("hint");
                self.app.touch(Touch::Down, 0, a.x, a.y);
                self.run(2);
                self.app.touch(Touch::Move, 0, a.x + 1.0, a.y);
            }
            "hand" => {
                // Up to the first work by hand, of which --part is done.
                while matches!(self.app.bench().repair.next(), a if !matches!(a, Action::Rub(_) | Action::Finish)) {
                    self.app.auto_step();
                }
                self.run(90);
                self.app.bench().ask_hint();
                self.run(60);
                let part: f32 = self.arg("--part").map_or(0.5, |p| p.parse().expect("number"));
                let Some((a, b)) = self.app.bench().hint_points() else { return };
                let mut at = (a.x, a.y);
                self.app.touch(Touch::Down, 0, at.0, at.1);
                self.run(2);
                for i in 1..400 {
                    let Some(Action::Rub(item)) = self.app.bench().hint else { break };
                    let spots = &self.app.bench().repair.items[item].spots;
                    if spots.iter().sum::<f32>() / spots.len() as f32 >= part {
                        break;
                    }
                    let k = (i as f32 / 40.0).min(1.0);
                    let turn = i as f32 * 0.15;
                    at = if a == b { (a.x + turn.cos() * 90.0, a.y + turn.sin() * 90.0) } else { (a.x + (b.x - a.x) * k, a.y + (b.y - a.y) * k) };
                    self.app.touch(Touch::Move, 0, at.0, at.1);
                    self.run(1);
                }
            }
            "show" => {
                for _ in 0..400 {
                    self.app.auto_step();
                }
                let size = self.gl.as_ref().unwrap().window.inner_size();
                self.run(120);
                self.app.touch(Touch::Down, 0, size.width as f32 * 0.5, size.height as f32 * 0.4);
                self.run(3);
                self.app.touch(Touch::Up, 0, size.width as f32 * 0.5, size.height as f32 * 0.4);
                self.run(120);
            }
            "paint" | "seal" | "admire" => {
                for _ in 0..400 {
                    self.app.auto_step();
                }
                self.run(2);
                self.app.bench().play_again();
                self.run(190);
                let size = self.gl.as_ref().unwrap().window.inner_size();
                let (w, h) = (size.width as f32, size.height as f32);
                if let Some(c) = self.arg("--paint").and_then(|c| u32::from_str_radix(c, 16).ok()) {
                    self.app.choose_paint(c);
                }
                // Some strokes from left to right.
                let part = self.num("--part", 0.45f32);
                for row in 0..6 {
                    let y = h * (0.3 + row as f32 * 0.055);
                    if row as f32 / 6.0 >= part {
                        break;
                    }
                    self.app.touch(Touch::Down, 0, w * 0.5, y);
                    for i in 0..30 {
                        self.app.touch(Touch::Move, 0, w * (0.2 + 0.6 * i as f32 / 30.0), y);
                        self.run(1);
                    }
                    if ((row + 1) as f32 / 6.0) < part {
                        self.app.touch(Touch::Up, 0, w * 0.8, y);
                        self.run(1);
                    }
                }
                if screen != "paint" {
                    self.app.paint_all();
                    self.run(110);
                }
                if screen == "admire" {
                    self.app.seal();
                    self.run(90);
                    if self.arg("--open").is_some() {
                        self.app.open_palette();
                        self.run(20);
                    }
                }
            }
            "find" => {
                // Takes the object apart until something falls out.
                self.run(60);
                while !self.app.reading() && self.app.auto_step() {
                    (0..70).for_each(|_| if !self.app.reading() { self.run(1) });
                }
            }
            "win" => {
                self.run(120);
                self.app.open_win();
            }
            // The same after a chapter or a visit.
            "wages" => {
                self.run(120);
                self.app.win_chapter();
                self.run(90);
            }
            _ => {}
        }
    }

    /// Taps on places given as parts of the screen, one after another.
    fn tap(&mut self) {
        let Some(v) = self.arg("--tap").map(|v| v.split(',').map(|v| v.parse::<f32>().expect("number")).collect::<Vec<_>>()) else { return };
        let s = self.gl.as_ref().unwrap().window.inner_size();
        for p in v.chunks(2) {
            let (x, y) = (p[0] * s.width as f32, p[1] * s.height as f32);
            self.app.touch(Touch::Down, 0, x, y);
            self.run(4);
            self.app.touch(Touch::Up, 0, x, y);
            self.run(50);
        }
    }

    fn drag(&mut self) {
        let Some(v) = self.arg("--drag").map(|v| v.split(',').map(|v| v.parse::<f32>().expect("number")).collect::<Vec<_>>()) else { return };
        let s = self.gl.as_ref().unwrap().window.inner_size();
        let at = |k: f32| ((v[0] + (v[2] - v[0]) * k) * s.width as f32, (v[1] + (v[3] - v[1]) * k) * s.height as f32);
        self.app.touch(Touch::Down, 0, at(0.0).0, at(0.0).1);
        for i in 1..=40 {
            self.run(1);
            self.app.touch(Touch::Move, 0, at(i as f32 / 40.0).0, at(i as f32 / 40.0).1);
        }
    }

    fn shot(&mut self, path: &str) {
        self.app.dirty();
        self.app.frame(0.0);
        if let Some(name) = self.arg("--icon") {
            self.app.draw_icon(icons::icon(name));
        }
        let s = self.gl.as_ref().unwrap().window.inner_size();
        let px = self.app.pixels().expect("picture");
        let row = s.width as usize * 4;
        let flipped: Vec<u8> = px.chunks(row).rev().flat_map(|r| r.chunks(4).flat_map(|p| [p[0], p[1], p[2], 255])).collect();
        let mut e = png::Encoder::new(std::fs::File::create(path).unwrap(), s.width, s.height);
        e.set_color(png::ColorType::Rgba);
        e.write_header().unwrap().write_image_data(&flipped).unwrap();
    }
}

impl ApplicationHandler for Shell {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        let shot = self.arg("--shot").map(str::to_owned);
        let hidden = shot.is_some();
        let size = self.arg("--size").and_then(|s| s.split_once('x')).map_or((540, 1100), |(w, h)| (w.parse().expect("width"), h.parse().expect("height")));
        let attributes = Window::default_attributes().with_title("Vintik").with_visible(!hidden).with_inner_size(PhysicalSize::new(size.0, size.1));
        let template = ConfigTemplateBuilder::new().with_depth_size(24).with_multisampling(4);
        let (window, config) = DisplayBuilder::new()
            .with_window_attributes(Some(attributes))
            .build(el, template, |mut c| c.next().expect("OpenGL config"))
            .expect("window");
        let window = window.unwrap();
        let handle = window.window_handle().unwrap().as_raw();
        let display = config.display();
        let ctx = ContextAttributesBuilder::new().with_context_api(ContextApi::Gles(Some(Version::new(2, 0)))).build(Some(handle));
        let surface = unsafe { display.create_window_surface(&config, &window.build_surface_attributes(Default::default()).unwrap()).expect("surface") };
        let context = unsafe { display.create_context(&config, &ctx).expect("OpenGL ES context") }.make_current(&surface).unwrap();
        let _ = surface.set_swap_interval(&context, if hidden { SwapInterval::DontWait } else { SwapInterval::Wait(NonZeroU32::MIN) });
        let gl = unsafe { repair_core::glow::Context::from_loader_function_cstr(|s| display.get_proc_address(s)) };
        if self.arg("--card").is_some() {
            use repair_core::glow::HasContext;
            println!("{}", unsafe { gl.get_parameter_string(repair_core::glow::RENDERER) });
        }
        unsafe { self.app.attach(gl).unwrap_or_else(|e| panic!("{e}")) };
        let s = window.inner_size();
        self.app.resize(s.width as i32, s.height as i32, self.num("--density", if hidden { 2.0 } else { 1.4 }), [0.0; 4]);
        if let Some(m) = self.arg("--theme").and_then(|m| m.parse().ok()) {
            self.app.use_mood(m);
        }
        let day = match self.arg("--season") { Some("winter") => 2, Some("spring") => 4, Some("summer") => 7, Some("autumn") => 10, Some("holidays") => 1, _ => 0 };
        self.app.set_date(day, 1);
        self.gl = Some(Gl { window, surface, context });
        if let Some(path) = shot {
            self.prepare();
            let start = Instant::now();
            let n = self.num("--frames", 60);
            self.run(n);
            self.tap();
            self.drag();
            if let Some(act) = self.arg("--cat").map(str::to_owned) {
                self.app.bench().wake_cat(&act);
                self.run(self.num("--after", 70));
            }
            self.run(1);
            println!("{:.2} ms per frame, {} draw calls", start.elapsed().as_secs_f32() * 1000.0 / n.max(1) as f32, self.app.calls());
            self.shot(&path);
            el.exit();
        } else {
            if self.args.is_empty() {
                self.app.play_intro();
            }
            self.prepare();
        }
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, e: WindowEvent) {
        let Some(gl) = &self.gl else { return };
        match e {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::Resized(s) => {
                if let (Some(w), Some(h)) = (NonZeroU32::new(s.width), NonZeroU32::new(s.height)) {
                    gl.surface.resize(&gl.context, w, h);
                    self.app.resize(s.width as i32, s.height as i32, 1.4, [0.0; 4]);
                }
            }
            WindowEvent::CursorMoved { position: p, .. } => {
                self.cursor = (p.x as f32, p.y as f32);
                self.app.touch(Touch::Move, 0, self.cursor.0, self.cursor.1);
            }
            WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => {
                let kind = if state == ElementState::Pressed { Touch::Down } else { Touch::Up };
                self.app.touch(kind, 0, self.cursor.0, self.cursor.1);
            }
            WindowEvent::KeyboardInput { event: KeyEvent { physical_key: PhysicalKey::Code(k), state: ElementState::Pressed, .. }, .. } => match k {
                KeyCode::Escape => {
                    if !self.app.back() {
                        el.exit();
                    }
                }
                KeyCode::KeyN => {
                    self.app.auto_step();
                }
                _ => {}
            },
            WindowEvent::RedrawRequested => {
                let dt = self.last.elapsed().as_secs_f32();
                self.last = Instant::now();
                self.app.frame(dt);
                self.app.cues.clear();
                let _ = gl.surface.swap_buffers(&gl.context);
                gl.window.request_redraw();
            }
            _ => {}
        }
    }
}

fn wav(path: &str, track: usize) {
    let mut a = audio::Audio::new(44100);
    a.set(0.8, 0.8, track, false);
    let mut out = vec![0i16; 44100 * 2 * 60];
    out.chunks_mut(2048).for_each(|c| a.fill(c));
    let bytes = (out.len() * 2) as u32;
    let mut f = Vec::from(*b"RIFF");
    f.extend((36 + bytes).to_le_bytes());
    f.extend(b"WAVEfmt \x10\0\0\0\x01\0\x02\0");
    f.extend(44100u32.to_le_bytes());
    f.extend((44100u32 * 4).to_le_bytes());
    f.extend(b"\x04\0\x10\0data");
    f.extend(bytes.to_le_bytes());
    f.extend(out.iter().flat_map(|s| s.to_le_bytes()));
    std::fs::write(path, f).unwrap();
}

/// The script for the voice actors, see docs/VOICES.md.
fn lines(code: &str) {
    let lang = Lang::new(Lang::find(code));
    for m in (0..story::CHAPTERS.len()).map(story::Meeting::chapter).chain(story::VISITS.iter().map(|v| v.talk)) {
        for (outro, part) in [(false, m.intro), (true, m.outro)] {
            // What the hero remembers is different for everybody and has no recording.
            for (i, (who, text)) in part.iter().enumerate().filter(|l| !l.1.1.is_empty()) {
                let heroes: &[Option<bool>] = if *who == story::Who::You { &[Some(true), Some(false)] } else { &[None] };
                for h in heroes {
                    println!("{}\t{}\t{}", story::line_id(m.id, outro, i, *h), lang.t(who.name()), lang.t(text));
                }
            }
        }
    }
}

fn main() {
    wake_strong_card();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let get = |n: &str| args.iter().position(|a| a == n).and_then(|i| args.get(i + 1)).cloned();
    if let Some(path) = get("--wav") {
        return wav(&path, get("--track").and_then(|t| t.parse().ok()).unwrap_or(0));
    }
    if let Some(code) = get("--lines") {
        return lines(&code);
    }
    let lang = get("--lang").unwrap_or("en".into());
    let mut save = get("--save").map(|s| s.replace(';', "\n")).unwrap_or_default();
    if let Some(w) = get("--work") {
        save += &format!("\nwork=free|0|{w}|new");
    }
    if args.iter().any(|a| a == "--dark") {
        save += "\ndark=1";
    }
    let mut shell = Shell { app: App::new(&lang, &save, 12345), gl: None, args, last: Instant::now(), cursor: (0.0, 0.0) };
    EventLoop::new().unwrap().run_app(&mut shell).unwrap();
}
