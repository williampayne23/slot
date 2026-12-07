//! A 128x128 screen in PICO-8's colours, and the little the store draws on it.

use slot_store::pico8::PALETTE;

pub const SIDE: i32 = 128;

const GLYPHS: &[(char, [u8; 5])] = &[
    ('A', [0b111, 0b101, 0b111, 0b101, 0b101]),
    ('B', [0b110, 0b101, 0b110, 0b101, 0b110]),
    ('C', [0b011, 0b100, 0b100, 0b100, 0b011]),
    ('D', [0b110, 0b101, 0b101, 0b101, 0b110]),
    ('E', [0b111, 0b100, 0b110, 0b100, 0b111]),
    ('F', [0b111, 0b100, 0b110, 0b100, 0b100]),
    ('G', [0b011, 0b100, 0b101, 0b101, 0b011]),
    ('H', [0b101, 0b101, 0b111, 0b101, 0b101]),
    ('I', [0b111, 0b010, 0b010, 0b010, 0b111]),
    ('J', [0b001, 0b001, 0b001, 0b101, 0b010]),
    ('K', [0b101, 0b101, 0b110, 0b101, 0b101]),
    ('L', [0b100, 0b100, 0b100, 0b100, 0b111]),
    ('M', [0b101, 0b111, 0b111, 0b101, 0b101]),
    ('N', [0b110, 0b101, 0b101, 0b101, 0b101]),
    ('O', [0b010, 0b101, 0b101, 0b101, 0b010]),
    ('P', [0b110, 0b101, 0b110, 0b100, 0b100]),
    ('Q', [0b010, 0b101, 0b101, 0b110, 0b011]),
    ('R', [0b110, 0b101, 0b110, 0b101, 0b101]),
    ('S', [0b011, 0b100, 0b010, 0b001, 0b110]),
    ('T', [0b111, 0b010, 0b010, 0b010, 0b010]),
    ('U', [0b101, 0b101, 0b101, 0b101, 0b011]),
    ('V', [0b101, 0b101, 0b101, 0b101, 0b010]),
    ('W', [0b101, 0b101, 0b111, 0b111, 0b101]),
    ('X', [0b101, 0b101, 0b010, 0b101, 0b101]),
    ('Y', [0b101, 0b101, 0b010, 0b010, 0b010]),
    ('Z', [0b111, 0b001, 0b010, 0b100, 0b111]),
    ('0', [0b111, 0b101, 0b101, 0b101, 0b111]),
    ('1', [0b010, 0b110, 0b010, 0b010, 0b111]),
    ('2', [0b110, 0b001, 0b010, 0b100, 0b111]),
    ('3', [0b110, 0b001, 0b010, 0b001, 0b110]),
    ('4', [0b101, 0b101, 0b111, 0b001, 0b001]),
    ('5', [0b111, 0b100, 0b110, 0b001, 0b110]),
    ('6', [0b011, 0b100, 0b111, 0b101, 0b111]),
    ('7', [0b111, 0b001, 0b010, 0b010, 0b010]),
    ('8', [0b111, 0b101, 0b111, 0b101, 0b111]),
    ('9', [0b111, 0b101, 0b111, 0b001, 0b110]),
    ('.', [0b000, 0b000, 0b000, 0b000, 0b010]),
    (',', [0b000, 0b000, 0b000, 0b010, 0b100]),
    ('!', [0b010, 0b010, 0b010, 0b000, 0b010]),
    ('?', [0b110, 0b001, 0b010, 0b000, 0b010]),
    ('-', [0b000, 0b000, 0b111, 0b000, 0b000]),
    ('\'', [0b010, 0b010, 0b000, 0b000, 0b000]),
    (':', [0b000, 0b010, 0b000, 0b010, 0b000]),
    ('/', [0b001, 0b001, 0b010, 0b100, 0b100]),
    ('+', [0b000, 0b010, 0b111, 0b010, 0b000]),
    ('(', [0b001, 0b010, 0b010, 0b010, 0b001]),
    (')', [0b100, 0b010, 0b010, 0b010, 0b100]),
    ('&', [0b010, 0b101, 0b010, 0b101, 0b011]),
    ('_', [0b000, 0b000, 0b000, 0b000, 0b111]),
];

fn glyph(c: char) -> [u8; 5] {
    let c = c.to_ascii_uppercase();
    match GLYPHS.iter().find(|(g, _)| *g == c) {
        Some((_, rows)) => *rows,
        None if c == ' ' => [0; 5],
        None => [0b000, 0b111, 0b101, 0b111, 0b000],
    }
}

/// How wide `text` draws at `scale`, without the gap after its last letter.
pub fn text_w(text: &str, scale: i32) -> i32 {
    (text.chars().count() as i32 * 4 - 1).max(0) * scale
}

/// As much of `text` as fits in `w` pixels at scale 1, ending in `..` when it was cut.
pub fn fit(text: &str, w: i32) -> String {
    let room = ((w + 1) / 4).max(0) as usize;
    match text.chars().count() <= room {
        true => text.to_string(),
        false => text
            .chars()
            .take(room.saturating_sub(2))
            .chain("..".chars())
            .collect(),
    }
}

#[derive(Clone, PartialEq)]
pub struct Canvas {
    px: Vec<u8>,
}

impl Default for Canvas {
    fn default() -> Canvas {
        Canvas {
            px: vec![0; (SIDE * SIDE) as usize],
        }
    }
}

impl Canvas {
    pub fn rows(&self) -> impl Iterator<Item = &[u8]> {
        self.px.chunks_exact(SIDE as usize)
    }

    pub fn at(&self, x: i32, y: i32) -> u8 {
        self.px[(y * SIDE + x) as usize]
    }

    pub fn clear(&mut self, colour: u8) {
        self.px.fill(colour);
    }

    pub fn dot(&mut self, x: i32, y: i32, colour: u8) {
        if (0..SIDE).contains(&x) && (0..SIDE).contains(&y) {
            self.px[(y * SIDE + x) as usize] = colour;
        }
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, colour: u8) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.dot(xx, yy, colour);
            }
        }
    }

    pub fn frame(&mut self, x: i32, y: i32, w: i32, h: i32, colour: u8) {
        self.rect(x, y, w, 1, colour);
        self.rect(x, y + h - 1, w, 1, colour);
        self.rect(x, y, 1, h, colour);
        self.rect(x + w - 1, y, 1, h, colour);
    }

    pub fn text_scaled(&mut self, x: i32, y: i32, text: &str, colour: u8, scale: i32) {
        for (i, c) in text.chars().enumerate() {
            let rows = glyph(c);
            for (gy, row) in rows.iter().enumerate() {
                for gx in 0..3 {
                    if row & (0b100 >> gx) != 0 {
                        let at = (x + (i as i32 * 4 + gx) * scale, y + gy as i32 * scale);
                        self.rect(at.0, at.1, scale, scale, colour);
                    }
                }
            }
        }
    }

    pub fn text(&mut self, x: i32, y: i32, text: &str, colour: u8) {
        self.text_scaled(x, y, text, colour, 1);
    }

    pub fn text_mid(&mut self, y: i32, text: &str, colour: u8) {
        self.text((SIDE - text_w(text, 1)) / 2, y, text, colour);
    }

    /// A triangle five pixels tall pointing left or right, its flat side at `x`.
    pub fn arrow(&mut self, x: i32, y: i32, right: bool, colour: u8) {
        for i in 0..3 {
            let col = if right { x + i } else { x - i };
            self.rect(col, y + i, 1, 5 - 2 * i, colour);
        }
    }

    /// A round button with its letter on it, nine pixels across.
    pub fn button(&mut self, x: i32, y: i32, letter: char, colour: u8) {
        self.rect(x + 1, y, 7, 9, colour);
        self.rect(x, y + 1, 9, 7, colour);
        self.text(x + 3, y + 2, &letter.to_string(), 7);
    }

    /// Draws a 128x128 `label` shrunk by `shrink` with its corner at `(x, y)`. A `faded` label
    /// keeps only every other pixel, leaving what was under it in between.
    pub fn label(&mut self, x: i32, y: i32, label: &[u8], shrink: i32, faded: bool) {
        let side = SIDE / shrink;
        for ly in 0..side {
            for lx in 0..side {
                if faded && (lx + ly) % 2 == 1 {
                    continue;
                }
                let from = (ly * shrink + shrink / 2) * SIDE + lx * shrink + shrink / 2;
                self.dot(x + lx, y + ly, label[from as usize]);
            }
        }
    }

    pub fn xrgb(&self, out: &mut [u8]) {
        for (px, colour) in out.chunks_exact_mut(4).zip(&self.px) {
            let [r, g, b] = PALETTE[usize::from(*colour) % PALETTE.len()];
            px.copy_from_slice(&[b, g, r, 0]);
        }
    }
}

/// The picture on the store's own cart: a little shop with carts in the window.
pub fn shop_front() -> Canvas {
    let mut c = Canvas::default();
    c.clear(12);
    c.rect(0, 112, SIDE, 16, 13);
    c.rect(0, 112, SIDE, 1, 6);
    c.rect(14, 34, 100, 78, 15);
    c.rect(14, 34, 100, 2, 4);
    c.rect(20, 6, 88, 23, 0);
    c.rect(22, 8, 84, 19, 1);
    c.text_scaled(36, 10, "STORE", 10, 3);
    c.rect(30, 29, 3, 5, 5);
    c.rect(95, 29, 3, 5, 5);
    for stripe in 0..9 {
        let x = 10 + stripe * 12;
        let colour = if stripe % 2 == 0 { 8 } else { 7 };
        c.rect(x, 36, 12, 12, colour);
        c.rect(x + 1, 48, 10, 2, colour);
        c.rect(x + 3, 50, 6, 1, colour);
    }
    c.rect(20, 58, 50, 44, 5);
    c.rect(22, 60, 46, 40, 1);
    for (i, art) in [8u8, 11, 9].into_iter().enumerate() {
        let x = 25 + i as i32 * 14;
        c.rect(x, 74, 12, 18, 6);
        c.rect(x + 10, 74, 2, 2, 1);
        c.rect(x + 2, 78, 8, 8, art);
        c.rect(x + 2, 88, 8, 2, 5);
    }
    c.rect(22, 94, 46, 1, 13);
    c.rect(24, 62, 6, 1, 7);
    c.rect(24, 63, 1, 5, 7);
    c.rect(78, 60, 28, 52, 4);
    c.rect(81, 63, 22, 22, 1);
    c.rect(81, 88, 22, 21, 2);
    c.rect(100, 86, 3, 3, 10);
    c.rect(83, 65, 4, 1, 7);
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_is_three_wide_with_a_one_pixel_gap() {
        assert_eq!(
            (
                text_w("", 1),
                text_w("A", 1),
                text_w("AB", 1),
                text_w("AB", 3)
            ),
            (0, 3, 7, 21)
        );
        let mut c = Canvas::default();
        c.text(0, 0, "l", 7);
        assert_eq!(
            (c.at(0, 0), c.at(1, 0), c.at(0, 4), c.at(2, 4)),
            (7, 0, 7, 7)
        );
    }

    #[test]
    fn long_text_is_cut_to_fit() {
        assert_eq!(fit("celeste", 127), "celeste");
        assert_eq!(fit("celeste classic", 39), "celeste ..");
        assert_eq!(text_w(&fit("celeste classic", 39), 1), 39);
    }

    #[test]
    fn drawing_off_the_screen_is_clipped() {
        let mut c = Canvas::default();
        c.rect(-5, -5, 300, 300, 3);
        c.label(120, 120, &[9; 128 * 128], 2, false);
        assert_eq!((c.at(0, 0), c.at(127, 127), c.at(119, 119)), (3, 9, 3));
    }

    #[test]
    fn a_faded_label_shows_what_is_under_it() {
        let mut c = Canvas::default();
        c.label(0, 0, &[9; 128 * 128], 4, true);
        assert_eq!((c.at(0, 0), c.at(1, 0), c.at(1, 1)), (9, 0, 9));
    }
}
