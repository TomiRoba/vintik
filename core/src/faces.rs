//! Portraits of the people in the story, painted with simple shapes.

use crate::canvas::Canvas;
use crate::story::Who;
use glam::{vec2, Vec2};

struct Look {
    skin: u32,
    hair: u32,
    coat: u32,
    back: u32,
}

pub fn draw(c: &mut Canvas, who: Who, m: Vec2, r: f32, woman: bool, time: f32) {
    let l = match who {
        Who::You => Look { skin: 0xE9B78F, hair: 0x5B3A34, coat: 0x3F9490, back: 0xF6D3B4 },
        Who::Otto => Look { skin: 0xF0C4A0, hair: 0xE8E3DC, coat: 0x3B4D78, back: 0xBFE0D3 },
        Who::Varga => Look { skin: 0xEBC0A4, hair: 0xC9C3CC, coat: 0x9A5470, back: 0xF6E2A6 },
        Who::Mira => Look { skin: 0xC98F68, hair: 0x33262C, coat: 0xE8AE3F, back: 0xC4DDEB },
        Who::Leon => Look { skin: 0x8E5B42, hair: 0x2B2024, coat: 0xC9603F, back: 0xD9CDE8 },
        Who::Sam => Look { skin: 0xF2C9A8, hair: 0xC4683F, coat: 0x5C9A62, back: 0xF3C5BC },
    };
    let at = |x: f32, y: f32| m + vec2(x, y) * r;
    let oval = |c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, col: u32| c.oval(at(x, y), vec2(w, h) * r, 0.0, col, 1.0);
    let line = |c: &mut Canvas, a: (f32, f32), b: (f32, f32), w: f32, col: u32| c.line(at(a.0, a.1), at(b.0, b.1), w * r, col, 1.0);
    let ink = 0x3A2F3C;
    let shade = mix(l.skin, 0x9A4B4B, 0.22);

    c.circle(m, r, l.back, 1.0);
    // Hair behind the head
    match who {
        Who::Varga => { oval(c, 0.0, -0.22, 0.47, 0.45, l.hair); oval(c, 0.05, -0.68, 0.2, 0.17, l.hair) }
        Who::Mira => { oval(c, -0.46, 0.0, 0.17, 0.3, l.hair); oval(c, 0.46, 0.0, 0.17, 0.3, l.hair); oval(c, 0.0, -0.2, 0.45, 0.42, l.hair) }
        Who::Leon => { for (x, y) in [(-0.33, -0.3), (0.33, -0.3), (-0.18, -0.52), (0.18, -0.52), (0.0, -0.56), (-0.4, -0.1), (0.4, -0.1)] { oval(c, x, y, 0.2, 0.2, l.hair) } }
        Who::You if woman => { oval(c, 0.0, -0.1, 0.47, 0.5, l.hair); oval(c, -0.36, 0.26, 0.15, 0.3, l.hair); oval(c, 0.36, 0.26, 0.15, 0.3, l.hair) }
        _ => oval(c, 0.0, -0.18, 0.42, 0.42, l.hair),
    }
    // Shoulders stay inside the circle.
    for i in 0..9 {
        let y = 0.52 + i as f32 * 0.05;
        let half = (0.96 - y * y).max(0.0).sqrt().min(0.42 + i as f32 * 0.045);
        line(c, (-half + 0.05, y), (half - 0.05, y), 0.12, l.coat);
    }
    line(c, (0.0, 0.3), (0.0, 0.48), 0.24, shade);
    oval(c, 0.0, -0.04, 0.36, 0.42, l.skin);
    oval(c, -0.36, 0.0, 0.07, 0.1, l.skin);
    oval(c, 0.36, 0.0, 0.07, 0.1, l.skin);
    // Cheeks, nose, eyes that blink now and then
    let blush = mix(l.skin, 0xE2725B, 0.35);
    oval(c, -0.21, 0.12, 0.08, 0.055, blush);
    oval(c, 0.21, 0.12, 0.08, 0.055, blush);
    oval(c, 0.0, 0.06, 0.05, 0.07, shade);
    let open = if (time * 0.31 + who as i32 as f32 * 0.17).fract() < 0.035 { 0.15 } else { 1.0 };
    oval(c, -0.15, -0.04, 0.042, 0.055 * open, ink);
    oval(c, 0.15, -0.04, 0.042, 0.055 * open, ink);
    let smile: Vec<(f32, f32)> = (-3..=3).map(|i| i as f32 / 3.0).map(|x| (x * 0.12, 0.25 - x * x * 0.05)).collect();
    if who != Who::Otto {
        smile.windows(2).for_each(|w| line(c, w[0], w[1], 0.035, mix(l.skin, 0x7A2E35, 0.75)));
    }
    let brow = mix(l.hair, ink, 0.35);
    line(c, (-0.21, -0.17), (-0.1, -0.19), 0.035, brow);
    line(c, (0.1, -0.19), (0.21, -0.17), 0.035, brow);

    match who {
        Who::Otto => {
            oval(c, -0.1, 0.2, 0.14, 0.07, l.hair);
            oval(c, 0.1, 0.2, 0.14, 0.07, l.hair);
            // Driver's cap
            oval(c, 0.0, -0.42, 0.46, 0.19, l.coat);
            line(c, (-0.33, -0.31), (0.33, -0.31), 0.13, 0x2C3A5C);
            line(c, (-0.24, -0.23), (0.24, -0.23), 0.07, ink);
            oval(c, 0.0, -0.42, 0.07, 0.07, 0xE8AE3F);
        }
        Who::Varga => {
            oval(c, -0.18, -0.36, 0.22, 0.13, l.hair);
            oval(c, 0.18, -0.36, 0.22, 0.13, l.hair);
            for x in [-0.15, 0.15] {
                c.arc(at(x, -0.03), 0.115 * r, 0.0, std::f32::consts::TAU, 0.026 * r, 0x9A5470, 1.0);
            }
            line(c, (-0.04, -0.04), (0.04, -0.04), 0.026, 0x9A5470);
            for i in -3..=3 {
                let x = i as f32 * 0.075;
                oval(c, x, 0.5 - x * x * 0.8, 0.04, 0.04, 0xFFF8EA);
            }
        }
        Who::Mira => {
            oval(c, -0.12, -0.38, 0.26, 0.13, l.hair);
            oval(c, 0.16, -0.37, 0.22, 0.12, l.hair);
            for x in [-0.45, 0.45] {
                oval(c, x, -0.24, 0.07, 0.07, 0xE2725B);
            }
        }
        Who::Leon => {
            oval(c, 0.0, -0.36, 0.33, 0.12, l.hair);
            oval(c, 0.0, 0.35, 0.13, 0.07, l.hair);
            line(c, (-0.3, 0.55), (0.3, 0.55), 0.14, 0xF2D58A);
        }
        Who::Sam => {
            // Courier's cap and strap
            oval(c, 0.0, -0.36, 0.41, 0.2, 0xE2725B);
            line(c, (0.05, -0.27), (0.5, -0.24), 0.08, 0xC4543F);
            line(c, (-0.38, 0.6), (0.2, 0.92), 0.09, 0x3A2F3C);
        }
        Who::You => {
            oval(c, -0.14, -0.38, 0.26, 0.14, l.hair);
            oval(c, 0.2, -0.36, 0.2, 0.12, l.hair);
            if !woman {
                oval(c, 0.02, -0.5, 0.3, 0.13, l.hair);
                line(c, (-0.36, -0.22), (-0.36, -0.08), 0.09, l.hair);
                line(c, (0.36, -0.22), (0.36, -0.08), 0.09, l.hair);
            }
            // Straps of the apron
            line(c, (-0.24, 0.52), (-0.2, 0.88), 0.09, 0xF2D58A);
            line(c, (0.24, 0.52), (0.2, 0.88), 0.09, 0xF2D58A);
        }
    }
}

fn mix(a: u32, b: u32, k: f32) -> u32 {
    let f = |s: u32| {
        let (x, y) = ((a >> s & 255) as f32, (b >> s & 255) as f32);
        ((x + (y - x) * k) as u32) << s
    };
    f(16) | f(8) | f(0)
}
