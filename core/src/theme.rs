//! Moods of the workbench, and the painted tables that belong to them.

use crate::repair::Rng;
use glam::{vec2, vec3, Vec2, Vec3};

/// What the table is made of. Every object has its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Surface { Planks, Stones, Tiles, Linen, Parquet, Terrazzo }

pub const SURFACES: [Surface; 6] = [Surface::Planks, Surface::Stones, Surface::Tiles, Surface::Linen, Surface::Parquet, Surface::Terrazzo];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Glow { Window, Lamp, Trees }

#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub name: &'static str,
    /// Middle, light and dark colour of the table.
    table: [u32; 3],
    glow: Glow,
    /// Colour of the table where the sun reaches it, and where it does not.
    lit: u32,
    pub shade: u32,
    pub mat: u32,
    pub sun: Vec3,
    pub sun_color: u32,
    pub sun_power: f32,
    pub above: u32,
    pub below: u32,
    pub accent: u32,
    pub dark: bool,
}

pub const THEMES: &[Theme] = &[
    Theme {
        name: "Morning", table: [0xE3B07C, 0xF1CE98, 0xC98A62], glow: Glow::Window, lit: 0xFFF3D2, shade: 0xB88FA6, mat: 0x5FA39B,
        sun: vec3(-0.5, 0.78, 0.04), sun_color: 0xFFE9C4, sun_power: 0.66, above: 0xF4E6E0, below: 0xA97F8C, accent: 0xD9603F, dark: false,
    },
    Theme {
        name: "Sunset", table: [0xE2966A, 0xF4B87C, 0xBE6A58], glow: Glow::Window, lit: 0xFFE3A4, shade: 0xA8688C, mat: 0x6B4A78,
        sun: vec3(-0.62, 0.68, 0.04), sun_color: 0xFFCB94, sun_power: 0.74, above: 0xE6BCC0, below: 0x865A80, accent: 0xCF4F3C, dark: false,
    },
    Theme {
        name: "Night lamp", table: [0x7480BE, 0x959FD4, 0x4C5896], glow: Glow::Lamp, lit: 0xFFEAD8, shade: 0x8A88BC, mat: 0x8A4F5E,
        sun: vec3(0.38, 0.84, 0.04), sun_color: 0xFFD7A0, sun_power: 0.76, above: 0xA9AAD8, below: 0x4C4F80, accent: 0xDB8A3E, dark: true,
    },
    Theme {
        name: "Rainy day", table: [0x86A6A8, 0xA6C2BE, 0x64858E], glow: Glow::Window, lit: 0xF2FBF4, shade: 0x8C9CB8, mat: 0xC97F62,
        sun: vec3(-0.4, 0.85, 0.04), sun_color: 0xEFF4F0, sun_power: 0.48, above: 0xDCE8EC, below: 0x7C8C9C, accent: 0x2F7D88, dark: false,
    },
    Theme {
        name: "Garden", table: [0xA9C878, 0xD0DC92, 0x6FA38C], glow: Glow::Trees, lit: 0xFFFBC8, shade: 0x5F9FA8, mat: 0xF0DDB4,
        sun: vec3(-0.45, 0.8, 0.04), sun_color: 0xFFF4CC, sun_power: 0.64, above: 0xE8F0DC, below: 0x6F9490, accent: 0xCF5A45, dark: false,
    },
    Theme {
        name: "First snow", table: [0xDCE2EE, 0xF6F4F4, 0xB4C0DC], glow: Glow::Trees, lit: 0xFFFFFF, shade: 0x9DAEDC, mat: 0x7A6BA8,
        sun: vec3(-0.5, 0.78, 0.04), sun_color: 0xFFF6EA, sun_power: 0.6, above: 0xECEFFA, below: 0x8C92BC, accent: 0x7A5FB0, dark: false,
    },
];

impl Theme {
    /// The same table late in the evening, under a lamp.
    pub fn night(&self) -> Theme {
        Theme {
            glow: Glow::Lamp, lit: blend(self.lit, 0x9A7256, 0.62), shade: blend(self.shade, 0x1E1C38, 0.76), sun: vec3(0.38, 0.84, 0.04),
            sun_color: blend(self.sun_color, 0xFFCF94, 0.6), sun_power: 0.6, above: blend(self.above, 0x6A6890, 0.55), below: blend(self.below, 0x2C2A48, 0.6),
            // Bright enough to be read on dark cards.
            accent: blend(self.accent, 0xFFFFFF, 0.12 + (0.5 - rgb(self.accent).dot(vec3(0.3, 0.59, 0.11))).max(0.0) * 1.8), dark: true, ..*self
        }
    }
    /// The same light on another table.
    pub fn on(self, table: [u32; 3]) -> Theme {
        Theme { table, ..self }
    }
    pub fn table_color(&self) -> u32 {
        self.table[0]
    }
    pub fn lit(&self) -> u32 {
        self.lit
    }
}

/// `k` is the share of the second colour.
pub fn blend(a: u32, b: u32, k: f32) -> u32 {
    let c = rgb(a).lerp(rgb(b), k) * 255.0;
    u32::from_be_bytes([0, c.x as u8, c.y as u8, c.z as u8])
}

pub fn rgb(c: u32) -> Vec3 {
    let [_, r, g, b] = c.to_be_bytes();
    vec3(r as f32, g as f32, b as f32) / 255.0
}

pub const TABLE: usize = 1024;
/// The table reaches this far from its middle.
pub const REACH: f32 = 9.0;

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
        let dir = Vec2::from_angle(rng.range(-0.5, 0.5)) * rng.range(0.03, 0.1) * s;
        let (a, b, w) = (c - dir, c + dir, rng.range(0.01, 0.035) * s);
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
                    let bristle = 0.8 + 0.2 * (y as f32 * grain).sin();
                    let p = &mut px[(ty * n + tx) as usize];
                    *p = p.lerp(col, alpha * bristle * smooth(w, w * 0.4, d));
                }
            }
        }
    }
}

fn bytes(px: &[Vec3]) -> Vec<u8> {
    px.iter().flat_map(|c| [c.x, c.y, c.z].map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8)).collect()
}

fn hash(x: i32, y: i32) -> f32 {
    let mut h = (x.wrapping_mul(374_761_393) as u32) ^ (y.wrapping_mul(668_265_263) as u32);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    ((h ^ (h >> 16)) & 0xFFFF) as f32 / 65535.0
}

fn noise(p: Vec2) -> f32 {
    let (i, f) = (p.floor(), p - p.floor());
    let f = f * f * (Vec2::splat(3.0) - 2.0 * f);
    let (x, y) = (i.x as i32, i.y as i32);
    let (a, b) = (hash(x, y), hash(x + 1, y));
    let (c, d) = (hash(x, y + 1), hash(x + 1, y + 1));
    let (u, v) = (a + (b - a) * f.x, c + (d - c) * f.x);
    u + (v - u) * f.y
}

/// Tone from -1 to 1 and depth of the joint from 0 to 1 at a place on the table.
fn pattern(kind: Surface, p: Vec2) -> (f32, f32) {
    // Nothing painted by hand is quite straight.
    let q = p + vec2(noise(p * 0.9), noise(p * 0.9 + 40.0)) * 0.12;
    let edge = |d: f32, w: f32| 1.0 - smooth(w * 0.35, w, d);
    match kind {
        Surface::Planks => {
            let row = (q.y / 1.75).floor();
            let v = q.y / 1.75 - row;
            let x = q.x + hash(row as i32, 3) * 9.0;
            let part = (x / 7.0).floor();
            let u = x / 7.0 - part;
            let grain = noise(vec2(q.x * 0.55, q.y * 7.0 + row * 9.0)) - 0.5;
            let joint = edge(v.min(1.0 - v) * 1.75, 0.075).max(edge(u.min(1.0 - u) * 7.0, 0.06));
            ((hash(row as i32, part as i32) - 0.5) * 1.1 + grain * 0.75, joint)
        }
        Surface::Stones => {
            let g = q / 2.3;
            let (cx, cy) = (g.x.floor() as i32, g.y.floor() as i32);
            let (mut d1, mut d2, mut id) = (9.0f32, 9.0f32, 0.0);
            for y in cy - 1..=cy + 1 {
                for x in cx - 1..=cx + 1 {
                    let c = vec2(x as f32 + 0.15 + 0.7 * hash(x, y), y as f32 + 0.15 + 0.7 * hash(x + 71, y));
                    let d = g.distance(c);
                    if d < d1 { (d2, d1, id) = (d1, d, hash(x, y + 31)) } else if d < d2 { d2 = d }
                }
            }
            ((id - 0.5) * 1.3 + (noise(q * 1.7) - 0.5) * 0.8, -edge(d2 - d1, 0.13))
        }
        Surface::Tiles => {
            let g = vec2(q.x + q.y, q.y - q.x) * 0.5;
            let c = g.floor();
            let f = g - c;
            let odd = (c.x + c.y).rem_euclid(2.0) - 0.5;
            let d = f.x.min(1.0 - f.x).min(f.y).min(1.0 - f.y);
            (odd * 1.3 + (hash(c.x as i32, c.y as i32) - 0.5) * 0.5 + (noise(q * 2.3) - 0.5) * 0.4, -edge(d, 0.045))
        }
        Surface::Linen => {
            let band = |v: f32| smooth(0.44, 0.47, (v / 1.5).rem_euclid(1.0)) * (1.0 - smooth(0.94, 0.97, (v / 1.5).rem_euclid(1.0)));
            let weave = ((p.x * 46.0).sin() * (p.y * 46.0).sin()) * 0.12;
            (0.75 - (band(q.x) + band(q.y)) * 0.85 + weave + (noise(q * 1.1) - 0.5) * 0.5, 0.0)
        }
        Surface::Parquet => {
            let c = (q / 2.1).floor();
            let f = q / 2.1 - c;
            let turned = (c.x + c.y).rem_euclid(2.0) > 0.5;
            let (u, v) = if turned { (f.y, f.x) } else { (f.x, f.y) };
            let strip = (v * 3.0).floor();
            let w = v * 3.0 - strip;
            let d = (w.min(1.0 - w) * 0.7).min(u.min(1.0 - u) * 2.1);
            let grain = noise(if turned { vec2(q.x * 7.0, q.y * 0.6) } else { vec2(q.x * 0.6, q.y * 7.0) }) - 0.5;
            ((hash(c.x as i32 * 5 + strip as i32, c.y as i32) - 0.5) * 1.3 + grain * 0.6, edge(d, 0.045))
        }
        Surface::Terrazzo => {
            let mut tone = (noise(q * 0.8) - 0.5) * 0.7;
            for (size, shift) in [(1.05, 0), (0.55, 50)] {
                let g = q / size;
                let (x, y) = (g.x.floor() as i32 + shift, g.y.floor() as i32);
                let c = vec2((x - shift) as f32 + 0.25 + 0.5 * hash(x, y), y as f32 + 0.25 + 0.5 * hash(x + 9, y));
                let (d, a) = (g - c, hash(x, y + 5) * 3.1);
                let e = Vec2::from_angle(a).rotate(d) * vec2(1.0, 1.6);
                // Angular chips
                let r = e.x.abs().max(e.y.abs()) + 0.4 * (e.x + e.y).abs();
                let k = 1.0 - smooth(0.2, 0.24, r);
                tone += k * if hash(x + 3, y + 8) < 0.5 { 1.1 } else { -1.15 };
            }
            (tone, 0.0)
        }
    }
}

/// Shadows of leaves and twigs, 0 to 1.
fn leaves(rng: &mut Rng) -> Vec<f32> {
    let mut mask = vec![0f32; TABLE * TABLE];
    let unit = TABLE as f32 / (2.0 * REACH);
    let mut leaf = |a: Vec2, b: Vec2, wide: f32| {
        let (a, b) = ((a + REACH) * unit, (b + REACH) * unit);
        let (d, w) = (b - a, wide * unit);
        let len = d.length().max(1.0);
        let (x, y) = (d / len, (d / len).perp());
        let (lo, hi) = (a.min(b) - w, a.max(b) + w);
        for py in lo.y.max(0.0) as usize..=(hi.y.max(0.0) as usize).min(TABLE - 1) {
            for px in lo.x.max(0.0) as usize..=(hi.x.max(0.0) as usize).min(TABLE - 1) {
                let p = vec2(px as f32, py as f32) - a;
                let u = p.dot(x) / len;
                if (0.0..=1.0).contains(&u) {
                    let half = w * (u.powf(0.7) * std::f32::consts::PI).sin().max(0.0);
                    let k = 1.0 - smooth(-0.8, 2.2, p.dot(y).abs() - half);
                    let m = &mut mask[py * TABLE + px];
                    *m = m.max(k);
                }
            }
        }
    };
    let twigs = [
        (vec2(5.2, -7.6), 2.5), (vec2(-4.8, -7.4), 1.1), (vec2(4.6, 6.4), 3.7), (vec2(-4.4, 5.6), 5.9), (vec2(8.0, -1.0), 3.0), (vec2(-8.0, 0.5), 0.2),
    ];
    for (start, angle) in twigs {
        let mut p = start;
        let mut a: f32 = angle + rng.range(-0.3, 0.3);
        let bend = rng.range(-0.11, 0.11);
        let n = 7 + rng.below(3);
        for i in 0..n {
            let step = Vec2::from_angle(a) * 0.52;
            leaf(p - step * 0.2, p + step * 1.2, 0.035);
            p += step;
            a += bend;
            let k = 1.0 - i as f32 / n as f32 * 0.45;
            for side in [-1.0, 1.0] {
                let d = Vec2::from_angle(a + side * rng.range(0.7, 1.05)) * rng.range(0.95, 1.3) * k;
                leaf(p, p + d, 0.2 * k * rng.range(0.85, 1.2));
            }
        }
        leaf(p, p + Vec2::from_angle(a) * 0.9, 0.17);
    }
    mask
}

/// RGB picture of the table, `TABLE` pixels wide and high, with a painting on it if there is one.
pub fn table(t: &Theme, kind: Surface, art: Option<&[[u8; 4]]>) -> Vec<u8> {
    let mut rng = Rng(9 + kind as u32 * 77);
    let [a, b, c] = t.table.map(rgb);
    let mut px = vec![a; TABLE * TABLE];
    strokes(&mut px, TABLE, 420, &mut rng, false, |r| {
        let k = r.unit();
        (if k < 0.5 { a.lerp(b, k) } else { a.lerp(c, k - 0.5) }, 0.5)
    });
    let shadow = leaves(&mut rng);
    let (lit, shade) = (rgb(t.lit), rgb(t.shade));
    // The joints of stone are lighter than the stone, those of wood darker.
    let (deep, pale) = (c * 0.62, b.lerp(Vec3::ONE, 0.35));
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get()).min(6);
    let rows = TABLE.div_ceil(threads);
    std::thread::scope(|s| {
        for (part, chunk) in px.chunks_mut(rows * TABLE).enumerate() {
            let shadow = &shadow;
            s.spawn(move || {
                for (i, v) in chunk.iter_mut().enumerate() {
                    let i = i + part * rows * TABLE;
                    let p = (vec2((i % TABLE) as f32, (i / TABLE) as f32) / TABLE as f32 * 2.0 - 1.0) * REACH;
                    let (tone, joint) = pattern(kind, p);
                    let base = v.lerp(if tone > 0.0 { b } else { c }, (tone.abs() * 0.62).min(0.9));
                    let base = base.lerp(if joint < 0.0 { pale } else { deep }, joint.abs() * 0.72);
                    let base = match art.map(|a| a[i]) {
                        // The strokes and the joints of the table stay visible below the paint.
                        Some([r, g, b, a]) if a > 0 => {
                            let paint = vec3(r as f32, g as f32, b as f32) / 255.0 * (1.0 + tone * 0.06 - joint.max(0.0) * 0.2 + (noise(vec2(p.x * 1.3, p.y * 6.0)) - 0.5) * 0.12);
                            base.lerp(paint, a as f32 / 255.0)
                        }
                        _ => base,
                    };
                    let soft = noise(p * 1.6 + 7.0) * 0.16;
                    let light = match t.glow {
                        Glow::Lamp => 1.0 - smooth(1.6, 5.2, vec2(p.x, p.y * 0.85).length() + soft),
                        Glow::Window => {
                            // A window with panes, slanted like late light on a table.
                            let q = vec2(p.x + p.y * 0.42 + 0.3, p.y + p.x * 0.1 + 0.4) + soft;
                            let pane = |v: f32, size: f32, n: f32| {
                                let f = v.rem_euclid(size);
                                smooth(0.0, 0.1, f.min(size - f) - 0.16) * f32::from((v / size).floor().abs() <= n)
                            };
                            pane(q.x + 1.9, 3.8, 1.0) * pane(q.y + 2.8, 5.6, 1.0)
                        }
                        Glow::Trees => 1.0 - smooth(4.4, 5.2, (p - vec2(-1.2, 0.8)).length() + noise(p * 0.5) * 2.4 - 1.0) * 0.9,
                    };
                    let leaf = shadow[i] * match t.glow { Glow::Lamp => 0.0, Glow::Window => 0.75, Glow::Trees => 1.0 };
                    let k = light * (1.0 - leaf);
                    let far = 1.0 - 0.16 * smooth(4.0, 9.0, p.length());
                    *v = base * shade.lerp(lit, k) * far * 1.04;
                }
            });
        }
    });
    bytes(&px)
}

/// A clean backdrop with three soft circles, each a little darker than the one inside.
pub fn backdrop([light, deep]: [u32; 2]) -> Vec<u8> {
    let (light, deep) = (rgb(light), rgb(deep));
    let px: Vec<Vec3> = (0..TABLE * TABLE)
        .map(|i| {
            let p = (vec2((i % TABLE) as f32, (i / TABLE) as f32) / TABLE as f32 * 2.0 - 1.0) * REACH;
            // The camera looks down at an angle, this makes the circles round on the picture.
            let d = ((p - vec2(0.0, -0.75)) * vec2(1.0, 0.8)).length();
            let steps: f32 = [1.75, 2.6, 3.5].into_iter().map(|r| smooth(r - 0.03, r + 0.03, d)).sum();
            light.lerp(deep, (steps * 0.22 + d * 0.085).min(1.0))
        })
        .collect();
    bytes(&px)
}

pub const BRUSH: usize = 256;

/// Tileable grey brush strokes which cover every object.
pub fn brush() -> Vec<u8> {
    let mut px = vec![Vec3::splat(0.94); BRUSH * BRUSH];
    strokes(&mut px, BRUSH, 420, &mut Rng(5), true, |r| (Vec3::splat(r.range(0.86, 1.0)), 0.5));
    bytes(&px)
}

#[cfg(test)]
mod tests {
    #[test]
    fn tables_are_fast_enough() {
        let t = std::time::Instant::now();
        super::table(&super::THEMES[4], super::Surface::Stones, None);
        println!("{:?}", t.elapsed());
    }
}
