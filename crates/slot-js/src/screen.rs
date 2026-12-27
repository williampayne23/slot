//! The picture a game draws on: the handheld's whole panel, 720 by 480.

use std::collections::HashMap;

use fontdue::{Font, FontSettings, Metrics};

use crate::font;

pub const W: i32 = 720;
pub const H: i32 = 480;

type Glyph = (Metrics, Vec<u8>);

pub struct Screen {
    /// One `0x00RRGGBB` word a pixel, row by row.
    pub px: Vec<u32>,
    clip: (i32, i32, i32, i32),
    fonts: Vec<Font>,
    names: HashMap<String, usize>,
    glyphs: HashMap<(usize, char, u32), Glyph>,
    /// Set by anything that draws, so a frame nothing drew in is not sent again.
    pub dirty: bool,
}

impl Default for Screen {
    fn default() -> Self {
        Screen {
            px: vec![0; (W * H) as usize],
            clip: (0, 0, W, H),
            fonts: Vec::new(),
            names: HashMap::new(),
            glyphs: HashMap::new(),
            dirty: true,
        }
    }
}

fn mix(under: u32, over: u32, a: u32) -> u32 {
    if a >= 255 {
        return over & 0xff_ffff;
    }
    let ch = |shift: u32| {
        let (u, o) = ((under >> shift) & 0xff, (over >> shift) & 0xff);
        ((u * (255 - a) + o * a + 127) / 255) << shift
    };
    ch(16) | ch(8) | ch(0)
}

impl Screen {
    /// Adds a font the game can name when it draws text. False when the file is not a font.
    pub fn add_font(&mut self, name: &str, bytes: &[u8]) -> bool {
        match Font::from_bytes(bytes, FontSettings::default()) {
            Ok(f) => {
                self.names.insert(name.to_string(), self.fonts.len());
                self.fonts.push(f);
                true
            }
            Err(_) => false,
        }
    }

    /// Keeps drawing inside a rectangle, or the whole picture when it is `None`.
    pub fn set_clip(&mut self, to: Option<(i32, i32, i32, i32)>) {
        self.clip = match to {
            Some((x, y, w, h)) => (
                x.clamp(0, W),
                y.clamp(0, H),
                x.saturating_add(w).clamp(0, W),
                y.saturating_add(h).clamp(0, H),
            ),
            None => (0, 0, W, H),
        };
    }

    fn span(&mut self, y: i32, x0: i32, x1: i32, colour: u32, a: u32) {
        let (cx0, cy0, cx1, cy1) = self.clip;
        if y < cy0 || y >= cy1 || a == 0 {
            return;
        }
        let (x0, x1) = (x0.max(cx0), x1.min(cx1));
        if x0 >= x1 {
            return;
        }
        let row = &mut self.px[(y * W + x0) as usize..(y * W + x1) as usize];
        if a >= 255 {
            row.fill(colour & 0xff_ffff);
        } else {
            row.iter_mut().for_each(|p| *p = mix(*p, colour, a));
        }
    }

    fn dot(&mut self, x: i32, y: i32, colour: u32, a: u32) {
        let (cx0, cy0, cx1, cy1) = self.clip;
        if x < cx0 || x >= cx1 || y < cy0 || y >= cy1 || a == 0 {
            return;
        }
        let p = &mut self.px[(y * W + x) as usize];
        *p = mix(*p, colour, a);
    }

    /// How much of the pixel at (x, y) a rounded rectangle covers, 0 to 1.
    fn cover(x: i32, y: i32, w: i32, h: i32, r: f32, px: i32, py: i32) -> f32 {
        if r <= 0.0 {
            return 1.0;
        }
        let (fx, fy) = (px as f32 + 0.5 - x as f32, py as f32 + 0.5 - y as f32);
        let dx = if fx < r {
            r - fx
        } else if fx > w as f32 - r {
            fx - (w as f32 - r)
        } else {
            0.0
        };
        let dy = if fy < r {
            r - fy
        } else if fy > h as f32 - r {
            fy - (h as f32 - r)
        } else {
            0.0
        };
        if dx == 0.0 || dy == 0.0 {
            return 1.0;
        }
        (r + 0.5 - (dx * dx + dy * dy).sqrt()).clamp(0.0, 1.0)
    }

    /// Fills a rectangle, with corners of `radius` and `alpha` from 0 to 255.
    #[allow(clippy::too_many_arguments)]
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, colour: u32, radius: i32, alpha: u32) {
        if w <= 0 || h <= 0 {
            return;
        }
        self.dirty = true;
        let r = radius.clamp(0, w.min(h) / 2);
        for row in 0..h {
            let py = y + row;
            if r == 0 || (row >= r && row < h - r) {
                self.span(py, x, x + w, colour, alpha);
                continue;
            }
            for col in 0..r {
                let a = Self::cover(x, y, w, h, r as f32, x + col, py);
                let a = (a * alpha as f32) as u32;
                self.dot(x + col, py, colour, a);
                self.dot(x + w - 1 - col, py, colour, a);
            }
            self.span(py, x + r, x + w - r, colour, alpha);
        }
    }

    /// Draws the edge of a rectangle, `t` thick, inside its bounds.
    #[allow(clippy::too_many_arguments)]
    #[allow(clippy::too_many_arguments)]
    pub fn stroke(&mut self, x: i32, y: i32, w: i32, h: i32, colour: u32, radius: i32, t: i32) {
        if w <= 0 || h <= 0 {
            return;
        }
        self.dirty = true;
        let t = t.clamp(1, w.min(h) / 2);
        let r = radius.clamp(0, w.min(h) / 2);
        let inner = (r - t).max(0) as f32;
        for row in 0..h {
            let py = y + row;
            let edge_row = row < t || row >= h - t;
            let corner_row = row < r || row >= h - r;
            if !corner_row {
                if edge_row {
                    self.span(py, x, x + w, colour, 255);
                } else {
                    self.span(py, x, x + t, colour, 255);
                    self.span(py, x + w - t, x + w, colour, 255);
                }
                continue;
            }
            for col in 0..r.max(t) {
                let out = Self::cover(x, y, w, h, r as f32, x + col, py);
                let inn = if col >= t && !edge_row {
                    Self::cover(x + t, y + t, w - 2 * t, h - 2 * t, inner, x + col, py)
                } else {
                    0.0
                };
                let a = ((out - inn).clamp(0.0, 1.0) * 255.0) as u32;
                self.dot(x + col, py, colour, a);
                self.dot(x + w - 1 - col, py, colour, a);
            }
            if edge_row {
                self.span(py, x + r.max(t), x + w - r.max(t), colour, 255);
            }
        }
    }

    fn glyph(&mut self, font: usize, c: char, size: u32) -> &Glyph {
        let fonts = &self.fonts;
        self.glyphs
            .entry((font, c, size))
            .or_insert_with(|| fonts[font].rasterize(c, size as f32))
    }

    /// The width of `text` in a named font, with `spacing` more pixels after each letter.
    pub fn text_width(&mut self, text: &str, font: &str, size: i32, spacing: f32) -> i32 {
        let Some(&f) = self.names.get(font) else {
            return font::width(text, (size / 8).max(1));
        };
        let size = size.clamp(4, 96) as u32;
        let mut w = 0.0;
        for c in text.chars() {
            w += self.glyph(f, c, size).0.advance_width + spacing;
        }
        (w - if text.is_empty() { 0.0 } else { spacing }).ceil() as i32
    }

    /// Draws `text` with the top of its line at `y` and returns how wide it came out. A font
    /// the game never added falls back to the built-in pixel letters.
    #[allow(clippy::too_many_arguments)]
    #[allow(clippy::too_many_arguments)]
    pub fn text(
        &mut self,
        text: &str,
        x: i32,
        y: i32,
        colour: u32,
        font: &str,
        size: i32,
        spacing: f32,
    ) -> i32 {
        self.dirty = true;
        let Some(&f) = self.names.get(font) else {
            return self.pixel_text(text, x, y, colour, (size / 8).max(1));
        };
        let size = size.clamp(4, 96) as u32;
        let ascent = self.fonts[f]
            .horizontal_line_metrics(size as f32)
            .map_or(size as f32 * 0.8, |m| m.ascent);
        let base = y as f32 + ascent;
        let mut pen = x as f32;
        for c in text.chars() {
            let (m, bitmap) = self.glyph(f, c, size).clone();
            let gx = (pen + m.xmin as f32).round() as i32;
            let gy = (base - m.ymin as f32 - m.height as f32).round() as i32;
            for row in 0..m.height {
                for col in 0..m.width {
                    let a = bitmap[row * m.width + col] as u32;
                    if a > 0 {
                        self.dot(gx + col as i32, gy + row as i32, colour, a);
                    }
                }
            }
            pen += m.advance_width + spacing;
        }
        (pen - x as f32 - if text.is_empty() { 0.0 } else { spacing }).ceil() as i32
    }

    fn pixel_text(&mut self, text: &str, x: i32, y: i32, colour: u32, scale: i32) -> i32 {
        let mut at = x;
        for c in text.chars() {
            for &col in font::columns(c) {
                for bit in 0..font::HEIGHT {
                    if col >> bit & 1 == 1 {
                        self.rect(at, y + bit * scale, scale, scale, colour, 0, 255);
                    }
                }
                at += scale;
            }
            at += scale;
        }
        font::width(text, scale)
    }

    /// Draws `w` by `h` pixels of RGBA into a `dw` by `dh` box at (x, y), picking the nearest
    /// pixel. `flip` mirrors the picture left to right; `alpha` fades it, 0 to 255.
    #[allow(clippy::too_many_arguments)]
    #[allow(clippy::too_many_arguments)]
    pub fn blit(
        &mut self,
        rgba: &[u8],
        w: i32,
        h: i32,
        x: i32,
        y: i32,
        dw: i32,
        dh: i32,
        flip: bool,
        alpha: u32,
    ) {
        if w <= 0 || h <= 0 || dw <= 0 || dh <= 0 || rgba.len() < (w * h * 4) as usize {
            return;
        }
        self.dirty = true;
        for row in 0..dh {
            let sy = row * h / dh;
            for col in 0..dw {
                let sx = col * w / dw;
                let p = ((sy * w + if flip { w - 1 - sx } else { sx }) * 4) as usize;
                let a = rgba[p + 3] as u32 * alpha / 255;
                if a == 0 {
                    continue;
                }
                let colour =
                    (rgba[p] as u32) << 16 | (rgba[p + 1] as u32) << 8 | rgba[p + 2] as u32;
                self.dot(x + col, y + row, colour, a);
            }
        }
    }

    /// The picture as libretro's XRGB8888: blue first in memory.
    pub fn bytes(&self) -> &[u8] {
        // SAFETY: a u32 slice read as its bytes, on a little-endian host.
        unsafe { std::slice::from_raw_parts(self.px.as_ptr() as *const u8, self.px.len() * 4) }
    }
}
