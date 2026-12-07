use slot_gfx::{Canvas, Draw, TexId, OUT_H};

use crate::battery::{draw_gauge, Gauge, GAUGE_H};
use crate::hud::{HUD_INK, PLATE_H};
use crate::plate::{word_ink, UndoFace, HINT_H};
use crate::slot_chrome::MOUTH_H;

pub const FOOTER_Y: f32 = OUT_H as f32 - MOUTH_H + (MOUTH_H - HINT_H as f32) / 2.0;
const FOOTER_MARGIN: f32 = 24.0;

pub fn footer_y(canvas: Canvas) -> f32 {
    FOOTER_Y + canvas.h - OUT_H as f32
}
const CORNER_MARGIN: f32 = 16.0;

#[derive(Copy, Clone, Default, PartialEq, Eq, Debug)]
pub struct Printed {
    pub face: Option<TexId>,
    pub w: u32,
}

impl Printed {
    pub fn new(face: TexId, w: u32) -> Self {
        Printed {
            face: Some(face),
            w,
        }
    }
}

pub fn draw_footer(
    canvas: Canvas,
    gauge: Gauge,
    bolt: Option<TexId>,
    clock: Printed,
    ink: [u8; 3],
    out: &mut Vec<Draw>,
) {
    let y = footer_y(canvas) + (HINT_H as f32 - GAUGE_H) / 2.0;
    draw_gauge(FOOTER_MARGIN, y, gauge, bolt, ink, out);
    let x = canvas.w - FOOTER_MARGIN - clock.w as f32;
    draw_printed(x, footer_y(canvas), clock, out);
}

const WIFI_GAP: f32 = 12.0;
const TIME_LEFT_GAP: f32 = 22.0;
const GLASS_W: u32 = 13;
const GLASS_H: u32 = 18;
const GLASS_GAP: u32 = 7;

/// How much of the pixel at (`x`, `y`) an hourglass covers: two caps, and between them glass
/// that narrows to a waist, with sand lying in the bottom and a little still to fall.
fn hourglass(x: f32, y: f32) -> f32 {
    let (mid, half, tall) = (GLASS_W as f32 / 2.0, GLASS_W as f32 / 2.0, GLASS_H as f32);
    let dx = (x - mid).abs();
    if y < 2.0 || y >= tall - 2.0 {
        return 1.0;
    }
    let from_waist = (y - tall / 2.0).abs() / (tall / 2.0 - 2.0);
    let wall = 1.2 + (half - 1.5) * from_waist;
    let glass = dx <= wall && dx > wall - 1.3;
    let lying = y > tall * 0.72 && dx <= wall;
    let falling = y < tall * 0.4 && y > tall * 0.27 && dx <= wall - 1.3;
    match glass || lying || falling {
        true => 1.0,
        false => 0.0,
    }
}

/// The shelf's note of how much play is left today: a small hourglass and `words`.
pub fn time_left_face(words: &str, ink: [u8; 3]) -> UndoFace {
    const SUB: u32 = 4;
    let said = word_ink(words, ink);
    let lead = GLASS_W + GLASS_GAP;
    let (w, h) = (lead + said.w, HINT_H);
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    for (row, line) in said.rgba.chunks_exact((said.w * 4) as usize).enumerate() {
        let at = ((row as u32 * w + lead) * 4) as usize;
        rgba[at..at + line.len()].copy_from_slice(line);
    }
    let top = (h.saturating_sub(GLASS_H)) / 2;
    for y in 0..GLASS_H.min(h) {
        for x in 0..GLASS_W {
            let mut cover = 0.0;
            for s in 0..SUB * SUB {
                let (sx, sy) = ((s % SUB) as f32 + 0.5, (s / SUB) as f32 + 0.5);
                cover += hourglass(x as f32 + sx / SUB as f32, y as f32 + sy / SUB as f32);
            }
            let at = (((top + y) * w + x) * 4) as usize;
            let alpha = (cover / (SUB * SUB) as f32 * 255.0).round() as u8;
            rgba[at..at + 4].copy_from_slice(&[ink[0], ink[1], ink[2], alpha]);
        }
    }
    UndoFace { rgba, w, h }
}

/// Draws the time-left note in the footer, to the left of the `clock` printed at its right end.
pub fn draw_time_left(canvas: Canvas, clock: Printed, left: Printed, out: &mut Vec<Draw>) {
    let x = canvas.w - FOOTER_MARGIN - clock.w as f32 - TIME_LEFT_GAP - left.w as f32;
    draw_printed(x.round(), footer_y(canvas), left, out);
}

pub fn draw_wifi_icon(
    canvas: Canvas,
    gauge: Gauge,
    face: Option<(TexId, u32, u32)>,
    out: &mut Vec<Draw>,
) {
    let Some((tex, w, h)) = face else {
        return;
    };
    let x = FOOTER_MARGIN + gauge.row_w() + WIFI_GAP;
    let y = footer_y(canvas) + (HINT_H as f32 - h as f32) / 2.0;
    out.push(Draw::Tex {
        x: x.round(),
        y: y.round(),
        w: w as f32,
        h: h as f32,
        tex,
        alpha: 1.0,
    });
}

pub fn draw_corners(
    canvas: Canvas,
    gauge: Gauge,
    bolt: Option<TexId>,
    clock: Printed,
    out: &mut Vec<Draw>,
) {
    let y = (PLATE_H - GAUGE_H) / 2.0;
    draw_gauge(CORNER_MARGIN, y, gauge, bolt, HUD_INK, out);
    let x = canvas.w - CORNER_MARGIN - clock.w as f32;
    draw_printed(x, (PLATE_H - HINT_H as f32) / 2.0, clock, out);
}

pub(crate) fn draw_printed(x: f32, y: f32, p: Printed, out: &mut Vec<Draw>) {
    if p.w == 0 {
        return;
    }
    let (w, h) = (p.w as f32, HINT_H as f32);
    out.push(match p.face {
        Some(tex) => Draw::Tex {
            x,
            y,
            w,
            h,
            tex,
            alpha: 1.0,
        },
        None => Draw::Rect {
            x,
            y,
            w,
            h,
            colour: [1.0, 1.0, 1.0, 0.08],
        },
    });
}
