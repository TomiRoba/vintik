//! Two dimensional drawing for the interface: shapes with soft edges and text.
//! All sizes are in points; `s` converts them to pixels.

use crate::gfx::{Flat, Gfx, Run, ATLAS};
use fontdue::{Font, FontSettings};
use glam::{vec2, Vec2};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Face { Heading, Body, Bold }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

pub const fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect { x, y, w, h }
}

impl Rect {
    pub fn contains(&self, p: Vec2) -> bool {
        p.x >= self.x && p.y >= self.y && p.x < self.x + self.w && p.y < self.y + self.h
    }
    pub fn center(&self) -> Vec2 {
        vec2(self.x + self.w * 0.5, self.y + self.h * 0.5)
    }
    pub fn grow(&self, d: f32) -> Rect {
        rect(self.x - d, self.y - d, self.w + 2.0 * d, self.h + 2.0 * d)
    }
}

#[derive(Clone, Copy)]
struct Glyph {
    uv: [f32; 4],
    off: Vec2,
    size: Vec2,
    advance: f32,
}

/// The finger as the interface sees it during one frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pointer {
    pub pos: Vec2,
    pub down: bool,
    pub pressed: bool,
    pub released: bool,
}

/// Colours of cards and text.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub paper: u32,
    pub ink: u32,
    pub soft: u32,
    pub line: u32,
    /// A pressed chip.
    pub held: u32,
    /// Behind the shelf.
    pub wall: u32,
}

pub const LIGHT: Palette = Palette { paper: 0xFFF8EA, ink: 0x3A2F3C, soft: 0x85747C, line: 0xEBDDC6, held: 0xDECBAE, wall: 0xF7EAD3 };
pub const DARK: Palette = Palette { paper: 0x352D3E, ink: 0xF6EBDC, soft: 0xB5A6B4, line: 0x51465C, held: 0x65586F, wall: 0x211B28 };

pub struct Canvas {
    pub look: Palette,
    pub s: f32,
    /// Size in points, and the part of it which is not covered by system bars.
    pub size: Vec2,
    pub safe: Rect,
    pub pointer: Pointer,
    pub alpha: f32,
    /// Scale and pivot for pressed buttons and appearing cards.
    pub zoom: (f32, Vec2),
    pub shift: Vec2,
    hot: Option<u32>,
    /// How far things are pressed in, how fast that changes, and where it goes.
    springs: HashMap<u32, [f32; 3]>,
    pub claimed: bool,
    verts: Vec<Flat>,
    runs: Vec<Run>,
    fonts: Vec<Font>,
    glyphs: HashMap<(Face, char, u16), Glyph>,
    pen: (usize, usize, usize),
    uploads: Vec<(usize, usize, usize, usize, Vec<u8>)>,
}

const WHITE_UV: f32 = 2.0 / ATLAS as f32;

fn load(data: &[u8]) -> Font {
    Font::from_bytes(data, FontSettings::default()).expect("bundled font")
}

impl Default for Canvas {
    /// Without fonts, only a placeholder. Use `new` for a real one.
    fn default() -> Self {
        Canvas {
            look: LIGHT, s: 1.0, size: Vec2::ONE, safe: rect(0.0, 0.0, 1.0, 1.0), pointer: Pointer::default(), alpha: 1.0, zoom: (1.0, Vec2::ZERO), shift: Vec2::ZERO,
            hot: None, springs: HashMap::new(), claimed: false, verts: vec![], runs: vec![], fonts: vec![], glyphs: HashMap::new(), pen: (8, 0, 8), uploads: vec![],
        }
    }
}

impl Canvas {
    pub fn new() -> Canvas {
        let fonts = [&include_bytes!("../fonts/heading.ttf")[..], include_bytes!("../fonts/body.ttf"), include_bytes!("../fonts/bold.ttf")];
        let mut c = Canvas { fonts: fonts.into_iter().map(load).collect(), ..Canvas::default() };
        c.forget_glyphs();
        c
    }

    pub fn begin(&mut self) {
        self.verts.clear();
        self.runs.clear();
        self.alpha = 1.0;
        self.zoom = (1.0, Vec2::ZERO);
        self.shift = Vec2::ZERO;
        self.claimed = false;
        if self.pointer.pressed {
            self.hot = None;
        }
    }

    pub fn end(&mut self, gfx: &mut Gfx, size: (i32, i32)) {
        for (x, y, w, h, a) in self.uploads.drain(..) {
            gfx.glyph(x, y, w, h, &a);
        }
        gfx.interface(size, &self.verts, &self.runs);
        self.pointer.pressed = false;
        self.pointer.released = false;
    }

    /// The atlas is empty again after the graphics context was lost.
    pub fn forget_glyphs(&mut self) {
        self.glyphs.clear();
        self.pen = (8, 0, 8);
        self.uploads = vec![(0, 0, 4, 4, vec![255; 16])];
    }

    fn vertex(&mut self, p: Vec2, uv: [f32; 2], c: u32, a: f32) {
        let p = ((p - self.zoom.1) * self.zoom.0 + self.zoom.1 + self.shift) * self.s;
        let [_, r, g, b] = c.to_be_bytes();
        self.verts.push(Flat { pos: p.into(), uv, col: [r, g, b, ((a * self.alpha).clamp(0.0, 1.0) * 255.0) as u8] });
    }

    fn count(&mut self, picture: Option<usize>, n: usize) {
        match self.runs.last_mut() {
            Some(r) if r.picture == picture => r.count += n,
            _ => self.runs.push(Run { picture, count: n }),
        }
    }

    /// Convex polygon, clockwise on screen, with an antialiased border.
    pub fn poly(&mut self, p: &[Vec2], c: u32, a: f32) {
        self.soft_poly(p, c, a, 1.0 / self.s);
    }

    fn soft_poly(&mut self, p: &[Vec2], c: u32, a: f32, edge: f32) {
        let n = p.len();
        if n < 3 || a <= 0.0 {
            return;
        }
        let uv = [WHITE_UV; 2];
        let out: Vec<Vec2> = (0..n)
            .map(|i| {
                let e = |a: Vec2, b: Vec2| { let d = (b - a).normalize_or_zero(); vec2(d.y, -d.x) };
                let (u, v) = (e(p[(i + n - 1) % n], p[i]), e(p[i], p[(i + 1) % n]));
                (u + v) / (1.0 + u.dot(v)).max(0.4)
            })
            .collect();
        for i in 1..n - 1 {
            for k in [0, i, i + 1] {
                self.vertex(p[k] - out[k] * edge * 0.5, uv, c, a);
            }
        }
        for i in 0..n {
            let j = (i + 1) % n;
            let (a0, b0, a1, b1) = (p[i] - out[i] * edge * 0.5, p[j] - out[j] * edge * 0.5, p[i] + out[i] * edge * 0.5, p[j] + out[j] * edge * 0.5);
            for (q, k) in [(a0, a), (b0, a), (b1, 0.0), (a0, a), (b1, 0.0), (a1, 0.0)] {
                self.vertex(q, uv, c, k);
            }
        }
        self.count(None, (n - 2) * 3 + n * 6);
    }

    fn rounded(r: Rect, rad: f32) -> Vec<Vec2> {
        let rad = rad.min(r.w * 0.5).min(r.h * 0.5).max(0.01);
        let steps = 3 + (rad * 0.45) as usize;
        let mut p = Vec::with_capacity(steps * 4 + 4);
        for (i, (x, y)) in [(r.x + r.w - rad, r.y + r.h - rad), (r.x + rad, r.y + r.h - rad), (r.x + rad, r.y + rad), (r.x + r.w - rad, r.y + rad)].into_iter().enumerate() {
            for k in 0..=steps {
                p.push(vec2(x, y) + Vec2::from_angle((i as f32 + k as f32 / steps as f32) * std::f32::consts::FRAC_PI_2) * rad);
            }
        }
        // Equal neighbours have no edge between them, and their corner would stick out.
        p.dedup_by(|a, b| a.distance_squared(*b) < 1e-3);
        while p.len() > 3 && p[0].distance_squared(p[p.len() - 1]) < 1e-3 {
            p.pop();
        }
        p
    }

    pub fn rrect(&mut self, r: Rect, rad: f32, c: u32, a: f32) {
        self.poly(&Self::rounded(r, rad), c, a);
    }

    pub fn shadow(&mut self, r: Rect, rad: f32, blur: f32, a: f32) {
        self.soft_poly(&Self::rounded(rect(r.x, r.y + blur * 0.3, r.w, r.h), rad), 0x2B1D2E, a, blur);
    }

    pub fn circle(&mut self, c: Vec2, r: f32, col: u32, a: f32) {
        self.oval(c, vec2(r, r), 0.0, col, a);
    }

    pub fn oval(&mut self, c: Vec2, r: Vec2, turn: f32, col: u32, a: f32) {
        let n = (10.0 + r.max_element() * 0.8).min(48.0) as usize;
        let t = Vec2::from_angle(turn);
        let p: Vec<_> = (0..n).map(|i| c + t.rotate(Vec2::from_angle(i as f32 / n as f32 * std::f32::consts::TAU) * r)).collect();
        self.poly(&p, col, a);
    }

    /// Line with round ends.
    pub fn line(&mut self, a: Vec2, b: Vec2, w: f32, c: u32, alpha: f32) {
        let ang = (b - a).to_angle();
        let half = |center: Vec2, from: f32| (0..=6).map(move |i| center + Vec2::from_angle(from + i as f32 / 6.0 * std::f32::consts::PI) * w * 0.5);
        let p: Vec<_> = half(b, ang - std::f32::consts::FRAC_PI_2).chain(half(a, ang + std::f32::consts::FRAC_PI_2)).collect();
        self.poly(&p, c, alpha);
    }

    pub fn arc(&mut self, c: Vec2, r: f32, from: f32, to: f32, w: f32, col: u32, a: f32) {
        let n = (((to - from).abs() * r * 0.18) as usize + 4).min(48);
        let at = |i: usize| c + Vec2::from_angle(from + (to - from) * i as f32 / n as f32) * r;
        for i in 0..n {
            self.line(at(i), at(i + 1), w, col, a);
        }
    }

    pub fn picture(&mut self, id: usize, r: Rect) {
        let c = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        for (u, v) in c {
            self.vertex(vec2(r.x + r.w * u, r.y + r.h * v), [u, 1.0 - v], 0xFFFFFF, 1.0);
        }
        self.count(Some(id), 6);
    }

    fn glyph(&mut self, face: Face, ch: char, px: u16) -> Glyph {
        if let Some(g) = self.glyphs.get(&(face, ch, px)) {
            return *g;
        }
        let font = &self.fonts[face as usize];
        let (m, data) = font.rasterize(ch, px as f32);
        let (w, h) = (m.width, m.height);
        if self.pen.0 + w + 2 > ATLAS {
            self.pen = (0, self.pen.1 + self.pen.2 + 1, 0);
        }
        if self.pen.1 + h + 2 > ATLAS {
            // Full: start over. Text of this one frame may look wrong.
            self.forget_glyphs();
        }
        let (x, y) = (self.pen.0 + 1, self.pen.1 + 1);
        self.pen.0 += w + 2;
        self.pen.2 = self.pen.2.max(h + 2);
        if w > 0 {
            // One empty pixel around, or neighbours would bleed in.
            let mut padded = vec![0; (w + 2) * (h + 2)];
            for row in 0..h {
                padded[(row + 1) * (w + 2) + 1..][..w].copy_from_slice(&data[row * w..][..w]);
            }
            self.uploads.push((x - 1, y - 1, w + 2, h + 2, padded));
        }
        let a = ATLAS as f32;
        let g = Glyph {
            uv: [x as f32 / a, y as f32 / a, (x + w) as f32 / a, (y + h) as f32 / a],
            off: vec2(m.xmin as f32, -(m.ymin as f32) - h as f32),
            size: vec2(w as f32, h as f32),
            advance: m.advance_width,
        };
        self.glyphs.insert((face, ch, px), g);
        g
    }

    pub fn width(&self, face: Face, size: f32, text: &str) -> f32 {
        let f = &self.fonts[face as usize];
        text.chars().map(|c| f.metrics(c, size).advance_width).sum()
    }

    /// One line; `y` is the baseline. `align` is 0 for left, 0.5 for centre, 1 for right.
    pub fn text(&mut self, face: Face, size: f32, x: f32, y: f32, align: f32, text: &str, c: u32, a: f32) {
        let px = (size * self.s).round().max(4.0) as u16;
        let k = 1.0 / self.s;
        let glyphs: Vec<Glyph> = text.chars().map(|ch| self.glyph(face, ch, px)).collect();
        let w: f32 = glyphs.iter().map(|g| g.advance).sum::<f32>() * k;
        // Whole pixels keep the letters sharp.
        let s = self.s;
        let snap = |v: f32| (v * s).round() * k;
        let (mut x, y) = (snap(x - w * align), snap(y));
        let mut n = 0;
        for g in glyphs {
            if g.size.x > 0.0 {
                let p = vec2(snap(x), y) + g.off * k;
                let q = p + g.size * k;
                let [u0, v0, u1, v1] = g.uv;
                for (px, py, u, v) in [(p.x, p.y, u0, v0), (q.x, p.y, u1, v0), (q.x, q.y, u1, v1), (p.x, p.y, u0, v0), (q.x, q.y, u1, v1), (p.x, q.y, u0, v1)] {
                    self.vertex(vec2(px, py), [u, v], c, a);
                }
                n += 6;
            }
            x += g.advance * k;
        }
        self.count(None, n);
    }

    pub fn wrap(&self, face: Face, size: f32, width: f32, text: &str) -> Vec<String> {
        let mut lines = vec![String::new()];
        for word in text.split(' ') {
            let last = lines.last_mut().unwrap();
            let longer = if last.is_empty() { word.to_string() } else { format!("{last} {word}") };
            if last.is_empty() || self.width(face, size, &longer) <= width {
                *last = longer;
            } else {
                lines.push(word.to_string());
            }
        }
        lines
    }

    /// Wrapped text from the top `y` downwards; returns the height.
    pub fn paragraph(&mut self, face: Face, size: f32, r: Rect, align: f32, text: &str, c: u32, a: f32) -> f32 {
        let lines = self.wrap(face, size, r.w, text);
        let step = size * 1.36;
        for (i, l) in lines.iter().enumerate() {
            self.text(face, size, r.x + r.w * align, r.y + size + i as f32 * step, align, l, c, a);
        }
        lines.len() as f32 * step
    }

    /// Largest size up to `size` at which the text fits into one line.
    pub fn fit(&self, face: Face, size: f32, width: f32, text: &str) -> f32 {
        (size * width / self.width(face, size, text).max(1.0)).min(size)
    }

    /// Makes an area pressable. Returns whether it was tapped and whether it is held.
    pub fn press(&mut self, id: u32, r: Rect) -> (bool, bool) {
        let r = Rect { x: r.x + self.shift.x, y: r.y + self.shift.y, ..r };
        let p = self.pointer;
        let inside = r.contains(p.pos);
        if p.pressed && inside && !self.claimed {
            self.hot = Some(id);
        }
        if inside && (p.down || p.pressed || p.released) {
            self.claimed = true;
        }
        let mine = self.hot == Some(id);
        if p.released && mine {
            self.hot = None;
            return (inside, true);
        }
        (false, mine && inside && p.down)
    }

    /// How far a button is pressed in, about 0 to 1. It gives way softly and springs back a little too far.
    pub fn feel(&mut self, id: u32, held: bool) -> f32 {
        if !held && !self.springs.contains_key(&id) {
            return 0.0;
        }
        let s = self.springs.entry(id).or_default();
        s[2] = f32::from(held);
        s[0]
    }

    /// Moves everything that springs. Returns whether something still does.
    pub fn tick(&mut self, dt: f32) -> bool {
        // Small steps keep it stable on slow devices.
        for _ in 0..4 {
            for [x, v, goal] in self.springs.values_mut() {
                // In quickly without a bounce, back with one.
                let (stiff, damp) = if *goal > 0.5 { (900.0, 52.0) } else { (520.0, 21.0) };
                *v += ((*goal - *x) * stiff - *v * damp) * dt * 0.25;
                *x += *v * dt * 0.25;
            }
        }
        self.springs.retain(|_, [x, v, goal]| *goal > 0.0 || x.abs() > 0.004 || v.abs() > 0.05);
        self.springs.values().any(|[x, v, goal]| (*goal - *x).abs() > 0.004 || v.abs() > 0.05)
    }

    /// Scales around a point in addition to the current zoom, which is returned.
    pub fn scale(&mut self, k: f32, at: Vec2) -> (f32, Vec2) {
        let old = self.zoom;
        let (z, pivot) = old;
        let all = z * k;
        // One zoom that does the same as both.
        self.zoom = (all, if (1.0 - all).abs() < 1e-4 { at } else { (at * z * (1.0 - k) + pivot * (1.0 - z)) / (1.0 - all) });
        old
    }

    /// Nothing reacts to a finger while this is on.
    pub fn block(&mut self, on: bool) {
        self.claimed = on;
    }

    /// Forgets the held button, for example when a list starts to scroll.
    pub fn let_go(&mut self) {
        self.hot = None;
    }

    pub fn holds(&self, id: u32) -> bool {
        self.hot == Some(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_zooms_are_like_one() {
        let mut c = Canvas { zoom: (0.8, vec2(100.0, 50.0)), ..Canvas::default() };
        let p = vec2(30.0, 70.0);
        let (at, k) = (vec2(20.0, 90.0), 0.9);
        let inner = (p - at) * k + at;
        let both = (inner - c.zoom.1) * c.zoom.0 + c.zoom.1;
        c.scale(k, at);
        assert!(both.distance((p - c.zoom.1) * c.zoom.0 + c.zoom.1) < 1e-3);
    }

    #[test]
    fn a_button_springs_back_and_rests() {
        let mut c = Canvas::default();
        for _ in 0..30 {
            c.feel(1, true);
            c.tick(0.016);
        }
        assert!((c.feel(1, true) - 1.0).abs() < 0.05);
        c.feel(1, false);
        let mut low = 0.0f32;
        for _ in 0..80 {
            c.tick(0.05);
            low = low.min(c.feel(1, false));
        }
        assert!((-0.4..-0.02).contains(&low), "{low}");
        assert!(!c.tick(0.016), "it still moves");
    }
}
