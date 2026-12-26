//! Sprites, the bitmap font and the shared palette.

use macroquad::prelude::*;
use redline_sortie::game_file;
use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, TAU};

/// The internal canvas, scaled to the window by whole numbers.
pub const W: f32 = 640.0;
pub const H: f32 = 360.0;
const HEADINGS: usize = 32;

/// The palette in `tools/palette.py`, for things drawn in code.
pub mod pal {
    use macroquad::prelude::Color;
    const fn c(hex: u32) -> Color {
        Color::new((hex >> 16) as f32 / 255.0, (hex >> 8 & 255) as f32 / 255.0, (hex & 255) as f32 / 255.0, 1.0)
    }
    pub const INK: Color = c(0x160d18);
    pub const PLUM: Color = c(0x2b0f1e);
    pub const WINE: Color = c(0x5a1a2b);
    pub const SLATE: Color = c(0x2e3442);
    pub const STEEL: Color = c(0x566072);
    pub const GREY: Color = c(0x8c97a3);
    pub const SILVER: Color = c(0xc4ced4);
    pub const WHITE: Color = c(0xf8f4ea);
    pub const NAVY: Color = c(0x16305c);
    pub const SKY: Color = c(0x56a5e4);
    pub const ICE: Color = c(0xb2e2f6);
    pub const RED: Color = c(0xd2331f);
    pub const ORANGE: Color = c(0xf07a2c);
    pub const YELLOW: Color = c(0xf8cc46);
    pub const VIOLET: Color = c(0x7c3a9c);
    pub const ORCHID: Color = c(0xc878dc);
    pub const LEAF: Color = c(0x6c9648);
    pub const CRAG: Color = c(0x574d4b);
    pub const LOAM: Color = c(0x5b4030);
    pub const SAND: Color = c(0xd8c08c);
}

pub fn fade(c: Color, a: f32) -> Color {
    Color { a: c.a * a, ..c }
}

macro_rules! sprites {
    ($($name:literal),* $(,)?) => {
        fn sprite_files() -> Vec<(&'static str, Vec<u8>)> {
            vec![$(($name, game_file!(concat!("assets/sprites/", $name, ".png")))),*]
        }
    };
}

sprites! {
    "kestrel", "bulwark", "dart", "mule", "buggy", "truck", "flak_base", "flak_gun", "bay", "mast",
    "mast_dish", "pad", "pad_forward", "pad_closed", "hangar", "rubble_bay", "rubble_mast",
    "rubble_flak", "rubble_pad", "rubble_small", "missile", "bomb", "gun_base", "gun_top", "sam_base",
    "sam_top", "seeker", "fuel", "scrap", "generator", "crater_soil", "crater_rock", "crater_tarmac",
    "crater_forest", "bridge_gone", "serpent_see", "serpent_hear", "serpent_speak", "serpent_see_open",
    "serpent_hear_open", "serpent_speak_open", "serpent_body_see", "serpent_body_hear", "serpent_body_speak",
    "terra", "terra_sway", "terra_cast", "terra_sweep", "talon", "pod", "clamp", "debris_a", "debris_b", "deck",
    "shaft", "crown", "platform",
}

/// Sprites that point somewhere, drawn nose up and turned in code.
const TURNING: [&str; 21] = [
    "kestrel",
    "bulwark",
    "dart",
    "mule",
    "buggy",
    "truck",
    "flak_gun",
    "missile",
    "gun_top",
    "sam_top",
    "seeker",
    "talon",
    "serpent_see",
    "serpent_hear",
    "serpent_speak",
    "serpent_see_open",
    "serpent_hear_open",
    "serpent_speak_open",
    "serpent_body_see",
    "serpent_body_hear",
    "serpent_body_speak",
];

struct Sprite {
    tex: Texture2D,
    frame: f32,
    turns: bool,
}

pub struct Art {
    sprites: HashMap<&'static str, Sprite>,
    pub terrain: Texture2D,
    pub title: Texture2D,
    pub dusk: Texture2D,
    pub desk: Texture2D,
    font: Texture2D,
    /// Left edge and width of each glyph, for proportional spacing.
    glyphs: Vec<(f32, f32)>,
}

fn image(name: &str, bytes: &[u8]) -> Image {
    Image::from_file_with_format(bytes, Some(ImageFormat::Png)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn texture(img: &Image) -> Texture2D {
    let t = Texture2D::from_image(img);
    t.set_filter(FilterMode::Nearest);
    t
}

/// Scale2x: doubles pixel art while keeping its diagonals clean.
fn scale2x(src: &[[u8; 4]], n: usize) -> Vec<[u8; 4]> {
    let at = |x: isize, y: isize| {
        let m = n as isize - 1;
        src[(y.clamp(0, m) * n as isize + x.clamp(0, m)) as usize]
    };
    let mut out = vec![[0; 4]; n * n * 4];
    for y in 0..n as isize {
        for x in 0..n as isize {
            let e = at(x, y);
            let (b, d, f, h) = (at(x, y - 1), at(x - 1, y), at(x + 1, y), at(x, y + 1));
            let split = b != h && d != f;
            let quad = [
                if split && d == b { d } else { e },
                if split && b == f { f } else { e },
                if split && d == h { d } else { e },
                if split && h == f { f } else { e },
            ];
            let (ox, oy) = (x as usize * 2, y as usize * 2);
            for (i, p) in quad.into_iter().enumerate() {
                out[(oy + i / 2) * n * 2 + ox + i % 2] = p;
            }
        }
    }
    out
}

/// RotSprite: enlarge 8x with Scale2x, then sample the turned image back at
/// 1x. Every output pixel is an original colour, so nothing smears.
fn rotations(img: &Image) -> (Image, usize) {
    let n = img.width();
    assert_eq!(n, img.height(), "turning sprites must be square");
    let mut big: Vec<[u8; 4]> = img.get_image_data().to_vec();
    let mut size = n;
    for _ in 0..3 {
        big = scale2x(&big, size);
        size *= 2;
    }
    let frame = (n as f32 * 1.42).ceil() as usize + 2;
    let mut sheet = Image::gen_image_color((frame * HEADINGS) as u16, frame as u16, Color::new(0., 0., 0., 0.));
    let half = frame as f32 / 2.0;
    for k in 0..HEADINGS {
        let (sin, cos) = (k as f32 * TAU / HEADINGS as f32).sin_cos();
        for y in 0..frame {
            for x in 0..frame {
                let (dx, dy) = (x as f32 + 0.5 - half, y as f32 + 0.5 - half);
                let sx = (dx * cos + dy * sin + n as f32 / 2.0) * 8.0;
                let sy = (-dx * sin + dy * cos + n as f32 / 2.0) * 8.0;
                if sx >= 0.0 && sy >= 0.0 && (sx as usize) < size && (sy as usize) < size {
                    let p = big[sy as usize * size + sx as usize];
                    if p[3] > 127 {
                        sheet.set_pixel((k * frame + x) as u32, y as u32, Color::from_rgba(p[0], p[1], p[2], 255));
                    }
                }
            }
        }
    }
    (sheet, frame)
}

impl Art {
    pub fn load() -> Self {
        let mut sprites = HashMap::new();
        for (name, bytes) in sprite_files() {
            let img = image(name, &bytes);
            let turns = TURNING.contains(&name);
            let (tex, frame) = if turns {
                let (sheet, frame) = rotations(&img);
                (texture(&sheet), frame as f32)
            } else {
                (texture(&img), img.width() as f32)
            };
            sprites.insert(name, Sprite { tex, frame, turns });
        }
        let font = image("font", &game_file!("assets/font.png"));
        let glyphs = (0..font.width() / 6)
            .map(|g| {
                let inked = |x: &usize| (0..8).any(|y| font.get_pixel((g * 6 + x) as u32, y).a > 0.5);
                let cols: Vec<usize> = (0..6).filter(inked).collect();
                match (cols.first(), cols.last()) {
                    (Some(&a), Some(&b)) => (a as f32, (b - a + 1) as f32),
                    _ => (0.0, 3.0),
                }
            })
            .collect();
        Self {
            sprites,
            terrain: texture(&image("terrain", &game_file!("assets/maps/terrain.png"))),
            title: texture(&image("title", &game_file!("assets/scenes/title.png"))),
            dusk: texture(&image("dusk", &game_file!("assets/scenes/dusk.png"))),
            desk: texture(&image("desk", &game_file!("assets/scenes/desk.png"))),
            font: texture(&font),
            glyphs,
        }
    }

    /// Draws a sprite centred on a point, turned to `heading` if it can turn.
    pub fn sprite(&self, name: &str, at: Vec2, heading: f32, tint: Color, scale: f32) {
        let s = &self.sprites[name];
        let turn = ((heading + FRAC_PI_2) / TAU * HEADINGS as f32).round() as i32;
        let k = if s.turns { turn.rem_euclid(HEADINGS as i32) as f32 } else { 0.0 };
        let size = s.frame * scale;
        draw_texture_ex(
            &s.tex,
            (at.x - size / 2.0).round(),
            (at.y - size / 2.0).round(),
            tint,
            DrawTextureParams {
                dest_size: Some(vec2(size, size)),
                source: Some(Rect::new(k * s.frame, 0.0, s.frame, s.frame)),
                ..Default::default()
            },
        );
    }

    fn glyph(&self, ch: char) -> usize {
        let plain = match ch {
            '‘' | '’' => '\'',
            '“' | '”' => '"',
            '–' | '—' => '-',
            c => c,
        };
        (plain as usize).wrapping_sub(32).min(self.glyphs.len() - 1)
    }

    pub fn width(&self, s: &str, scale: f32) -> f32 {
        s.chars().map(|c| (self.glyphs[self.glyph(c)].1 + 1.0) * scale).sum::<f32>() - scale
    }

    pub fn text(&self, s: &str, x: f32, y: f32, colour: Color, scale: f32) {
        let (mut x, y) = (x.round(), y.round());
        for ch in s.chars() {
            let g = self.glyph(ch);
            let (left, w) = self.glyphs[g];
            draw_texture_ex(
                &self.font,
                x,
                y,
                colour,
                DrawTextureParams {
                    dest_size: Some(vec2(w * scale, 8.0 * scale)),
                    source: Some(Rect::new(g as f32 * 6.0 + left, 0.0, w, 8.0)),
                    ..Default::default()
                },
            );
            x += (w + 1.0) * scale;
        }
    }

    /// Text with a dark edge, readable over any terrain.
    pub fn label(&self, s: &str, x: f32, y: f32, colour: Color, scale: f32) {
        for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
            self.text(s, x + dx, y + dy, fade(pal::INK, colour.a), scale);
        }
        self.text(s, x, y, colour, scale);
    }

    pub fn centred(&self, s: &str, x: f32, y: f32, colour: Color, scale: f32) {
        self.label(s, x - self.width(s, scale) / 2.0, y, colour, scale);
    }

    pub fn right(&self, s: &str, x: f32, y: f32, colour: Color, scale: f32) {
        self.label(s, x - self.width(s, scale), y, colour, scale);
    }

    pub fn wrap(&self, s: &str, max: f32, scale: f32) -> Vec<String> {
        let mut lines = vec![String::new()];
        for word in s.split(' ') {
            let line = lines.last_mut().unwrap();
            let longer = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if self.width(&longer, scale) <= max || line.is_empty() {
                *line = longer;
            } else {
                lines.push(word.to_string());
            }
        }
        lines
    }
}
