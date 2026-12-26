//! Moods of the workbench, and the painted table that belongs to them.

use crate::repair::Rng;
use glam::{vec2, vec3, Vec2, Vec3};

#[derive(Clone, Copy, PartialEq)]
enum Glow { Window, Lamp, Dapple }

pub struct Theme {
    pub name: &'static str,
    table: [u32; 3],
    glow: (Glow, u32, f32),
    pub mat: u32,
    pub mat_edge: u32,
    pub sun: Vec3,
    pub sun_color: u32,
    pub sun_power: f32,
    pub above: u32,
    pub below: u32,
    pub accent: u32,
}

pub const THEMES: &[Theme] = &[
    Theme {
        name: "Morning", table: [0xE9BE93, 0xF2D0A6, 0xD99F78], glow: (Glow::Window, 0xFFF3CF, 0.62), mat: 0x5FA39B, mat_edge: 0xF6E7C8,
        sun: vec3(-0.45, 0.8, 0.28), sun_color: 0xFFE9C4, sun_power: 0.62, above: 0xF4E6E0, below: 0xA97F8C, accent: 0xE2725B,
    },
    Theme {
        name: "Sunset", table: [0xB9665A, 0xD98A62, 0x8F4A5C], glow: (Glow::Window, 0xFFC27A, 0.62), mat: 0x6B4A78, mat_edge: 0xF0B27A,
        sun: vec3(-0.62, 0.68, 0.22), sun_color: 0xFFC58C, sun_power: 0.72, above: 0xDDB4BC, below: 0x7E5478, accent: 0xD9573F,
    },
    Theme {
        name: "Night lamp", table: [0x3A4470, 0x4A5686, 0x2B3358], glow: (Glow::Lamp, 0xFFC98A, 0.62), mat: 0x8A4F5E, mat_edge: 0xE8AE6A,
        sun: vec3(0.35, 0.86, 0.3), sun_color: 0xFFD7A0, sun_power: 0.74, above: 0xA5A6D2, below: 0x474A78, accent: 0xE39A4E,
    },
    Theme {
        name: "Rainy day", table: [0x8FA6A6, 0xA6BCB8, 0x738C92], glow: (Glow::Window, 0xE6F2EE, 0.4), mat: 0xC97F62, mat_edge: 0xEFE3CC,
        sun: vec3(-0.3, 0.88, 0.25), sun_color: 0xEFF4F0, sun_power: 0.42, above: 0xDCE8EC, below: 0x7C8C9C, accent: 0x3F8A94,
    },
    Theme {
        name: "Garden", table: [0x9DB878, 0xB9CC8C, 0x7B9E68], glow: (Glow::Dapple, 0xFBF7C0, 0.5), mat: 0xF0DDB4, mat_edge: 0xE2725B,
        sun: vec3(-0.35, 0.84, 0.3), sun_color: 0xFFF4CC, sun_power: 0.6, above: 0xE8F0DC, below: 0x7F9A80, accent: 0xD9664F,
    },
];

impl Theme {
    pub fn table_color(&self) -> u32 {
        self.table[0]
    }
}

pub fn rgb(c: u32) -> Vec3 {
    let [_, r, g, b] = c.to_be_bytes();
    vec3(r as f32, g as f32, b as f32) / 255.0
}

pub const TABLE: usize = 512;

fn segment(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let d = b - a;
    p.distance(a + d * ((p - a).dot(d) / d.length_squared()).clamp(0.0, 1.0))
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Paints one brush stroke after the other, like gouache.
fn strokes(px: &mut [Vec3], size: usize, n: usize, rng: &mut Rng, wrap: bool, mut color: impl FnMut(&mut Rng) -> (Vec3, f32)) {
    let s = size as f32;
    for _ in 0..n {
        let c = vec2(rng.unit(), rng.unit()) * s;
        let dir = Vec2::from_angle(rng.range(-0.35, 0.35)) * rng.range(0.035, 0.12) * s;
        let (a, b, w) = (c - dir, c + dir, rng.range(0.006, 0.02) * s);
        let (col, alpha) = color(rng);
        let grain = rng.range(0.4, 1.3);
        let (lo, hi) = (a.min(b) - w, a.max(b) + w);
        for y in lo.y as i32..=hi.y as i32 {
            for x in lo.x as i32..=hi.x as i32 {
                let n = size as i32;
                let (tx, ty) = if wrap { (x.rem_euclid(n), y.rem_euclid(n)) } else { (x, y) };
                if tx < 0 || ty < 0 || tx >= n || ty >= n {
                    continue;
                }
                let d = segment(vec2(x as f32, y as f32), a, b);
                if d < w {
                    // Bristles leave thin lines along the stroke.
                    let bristle = 0.75 + 0.25 * (y as f32 * grain).sin();
                    let p = &mut px[(ty * n + tx) as usize];
                    *p = p.lerp(col, alpha * bristle * smooth(w, w * 0.6, d));
                }
            }
        }
    }
}

fn bytes(px: &[Vec3]) -> Vec<u8> {
    px.iter().flat_map(|c| [c.x, c.y, c.z].map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8)).collect()
}

/// RGB picture of the table, `TABLE` pixels wide and high.
pub fn table(t: &Theme) -> Vec<u8> {
    let mut rng = Rng(9);
    let [a, b, c] = t.table.map(rgb);
    let mut px = vec![a; TABLE * TABLE];
    strokes(&mut px, TABLE, 1500, &mut rng, false, |r| {
        let k = r.unit();
        (if k < 0.5 { a.lerp(b, k * 2.0) } else { a.lerp(c, k * 2.0 - 1.0) }, 0.42)
    });
    let (kind, color, power) = t.glow;
    let color = rgb(color);
    let spots: Vec<(Vec2, f32)> = (0..46).map(|_| (vec2(rng.range(-0.3, 0.3), rng.range(-0.3, 0.3)), rng.range(0.012, 0.045))).collect();
    for y in 0..TABLE {
        for x in 0..TABLE {
            let p = vec2(x as f32, y as f32) / TABLE as f32 - 0.5;
            let k = match kind {
                Glow::Lamp => (1.0 - smooth(0.0, 0.34, p.length())) * 0.85,
                Glow::Window => {
                    // A window with four panes, slanted like late light on a table.
                    let q = vec2(p.x + p.y * 0.55 + 0.02, p.y + p.x * 0.12);
                    let pane = |v: f32, n: f32, size: f32| {
                        let f = ((v / size + 0.5) * n).rem_euclid(1.0);
                        let inside = (v / size).abs() < 0.5;
                        if inside { smooth(0.02, 0.07, f.min(1.0 - f)) } else { 0.0 }
                    };
                    pane(q.x, 2.0, 0.42) * pane(q.y, 2.0, 0.5)
                }
                Glow::Dapple => spots.iter().map(|s| 1.0 - smooth(s.1 * 0.7, s.1, p.distance(s.0))).fold(0.0, f32::max),
            };
            let v = &mut px[y * TABLE + x];
            *v = v.lerp(color, k * power * 0.55) * (1.0 - 0.35 * smooth(0.2, 0.55, p.length()));
        }
    }
    bytes(&px)
}

pub const BRUSH: usize = 256;

/// Tileable grey brush strokes which cover every object.
pub fn brush() -> Vec<u8> {
    let mut px = vec![Vec3::splat(0.92); BRUSH * BRUSH];
    strokes(&mut px, BRUSH, 700, &mut Rng(5), true, |r| (Vec3::splat(r.range(0.80, 1.0)), 0.5));
    bytes(&px)
}
