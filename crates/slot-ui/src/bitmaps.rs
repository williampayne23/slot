use std::sync::OnceLock;

use slot_gfx::OUT_W;

use crate::art::decode_png_bytes;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Mould {
    Gba,
    Notched,
    Rounded,
    Pico,
    #[cfg(feature = "nds")]
    Ds,
}

pub const GBA_CART_W: u32 = 360;
pub const GBA_CART_H: u32 = 212;
pub const GB_CART_W: u32 = 312;
pub const GB_CART_H: u32 = 337;
pub const BOARD_W: u32 = GBA_CART_W;
pub const BOARD_H: u32 = GBA_CART_H;
pub const SOCKET_W: u32 = 64;
pub const SOCKET_H: u32 = 46;
pub const CHIP_W: u32 = 59;
pub const CHIP_H: u32 = 41;
pub const GB_CHIP_W: u32 = 59;
pub const GB_CHIP_H: u32 = 92;
pub const SLOT_W: u32 = OUT_W;
pub const SLOT_H: u32 = 58;
pub const PORT_W: u32 = OUT_W;
pub const PORT_H: u32 = SLOT_H;
pub const PLUG_W: u32 = 92;
pub const PLUG_H: u32 = 244;
pub const ADAPTER_W: u32 = 290;
pub const ADAPTER_H: u32 = 180;
pub const STICKER_W: u32 = 660;
pub const STICKER_H: u32 = 228;

const GBA_CART_PNG: &[u8] = include_bytes!("../../../assets/gba_cart.png");
const GB_CART_PNG: &[u8] = include_bytes!("../../../assets/gb_cart.png");
const GBC_CART_PNG: &[u8] = include_bytes!("../../../assets/gbc_cart.png");
const GBA_INTERIOR_PNG: &[u8] = include_bytes!("../../../assets/gba_interior.png");
const GB_INTERIOR_PNG: &[u8] = include_bytes!("../../../assets/gb_interior.png");
const GBC_INTERIOR_PNG: &[u8] = include_bytes!("../../../assets/gbc_interior.png");
const GB_BOARD_PNG: &[u8] = include_bytes!("../../../assets/gb_board.png");
const GB_BOARD_EMPTY_PNG: &[u8] = include_bytes!("../../../assets/gb_board_empty.png");
const GB_CHIP_PNG: &[u8] = include_bytes!("../../../assets/gb_chip.png");
const BOARD_PNG: &[u8] = include_bytes!("../../../assets/board.png");
const UPDATE_CART_PNG: &[u8] = include_bytes!("../../../assets/update_cart.png");
const BASEOS_CART_PNG: &[u8] = include_bytes!("../../../assets/baseos_cart.png");
const SOCKET_PNG: &[u8] = include_bytes!("../../../assets/socket.png");
const CHIP_PNG: &[u8] = include_bytes!("../../../assets/chip.png");
const SLOT_BACK_DARK_PNG: &[u8] = include_bytes!("../../../assets/slot_back_dark.png");
const SLOT_BACK_LIGHT_PNG: &[u8] = include_bytes!("../../../assets/slot_back_light.png");
const SLOT_FRONT_DARK_PNG: &[u8] = include_bytes!("../../../assets/slot_front_dark.png");
const SLOT_FRONT_LIGHT_PNG: &[u8] = include_bytes!("../../../assets/slot_front_light.png");
const SLOT_PLUGGED_DARK_PNG: &[u8] = include_bytes!("../../../assets/slot_plugged_dark.png");
const SLOT_PLUGGED_LIGHT_PNG: &[u8] = include_bytes!("../../../assets/slot_plugged_light.png");
const PORT_DARK_PNG: &[u8] = include_bytes!("../../../assets/link_port_dark.png");
const PORT_LIGHT_PNG: &[u8] = include_bytes!("../../../assets/link_port_light.png");
const PLUG_HOST_PNG: &[u8] = include_bytes!("../../../assets/link_plug_host.png");
const PLUG_JOIN_PNG: &[u8] = include_bytes!("../../../assets/link_plug_join.png");
const ADAPTER_PNG: &[u8] = include_bytes!("../../../assets/link_adapter.png");
const STICKER_PNG: &[u8] = include_bytes!("../../../assets/sticker.png");

fn load(bytes: &'static [u8], w: u32, h: u32, slot: &'static OnceLock<Vec<u8>>) -> &'static [u8] {
    slot.get_or_init(|| {
        let (mut rgba, sw, sh) = decode_png_bytes(bytes).expect("a template png decodes");
        if sh == h && sw > w {
            rgba = crop_centre(&rgba, sw, sh, w);
        } else if (sw, sh) != (w, h) {
            rgba = scale(&rgba, sw, sh, w, h);
        }
        // Transparent pixels are often stored as white. The cart is sampled with a linear
        // filter, which would pull that white in along every edge.
        bleed(&mut rgba, w, h);
        rgba
    })
}

/// Copy an opaque neighbour's colour into each transparent pixel, leaving its alpha at 0.
fn bleed(rgba: &mut [u8], w: u32, h: u32) {
    let src = rgba.to_vec();
    let (w, h) = (w as i32, h as i32);
    for y in 0..h {
        for x in 0..w {
            let i = ((y * w + x) * 4) as usize;
            if src[i + 3] != 0 {
                continue;
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x + dx, y + dy);
                if nx < 0 || ny < 0 || nx >= w || ny >= h {
                    continue;
                }
                let n = ((ny * w + nx) * 4) as usize;
                if src[n + 3] == 0 {
                    continue;
                }
                rgba[i..i + 3].copy_from_slice(&src[n..n + 3]);
                break;
            }
        }
    }
}

fn crop_centre(src: &[u8], sw: u32, sh: u32, w: u32) -> Vec<u8> {
    let left = ((sw - w) / 2) as usize;
    let mut out = Vec::with_capacity((w * sh * 4) as usize);
    for row in src.chunks_exact(sw as usize * 4) {
        out.extend_from_slice(&row[left * 4..(left + w as usize) * 4]);
    }
    out
}

fn scale(src: &[u8], sw: u32, sh: u32, w: u32, h: u32) -> Vec<u8> {
    let mut out = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        let sy = y * sh / h;
        for x in 0..w {
            let sx = x * sw / w;
            let from = ((sy * sw + sx) * 4) as usize;
            let to = ((y * w + x) * 4) as usize;
            out[to..to + 4].copy_from_slice(&src[from..from + 4]);
        }
    }
    out
}

pub fn gba_cart() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(GBA_CART_PNG, GBA_CART_W, GBA_CART_H, &P)
}

pub fn gb_cart() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(GB_CART_PNG, GB_CART_W, GB_CART_H, &P)
}

pub fn gbc_cart() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(GBC_CART_PNG, GB_CART_W, GB_CART_H, &P)
}

/// The inside of a GBA cart, from `assets/gba_interior.png`. Same size as the cart and
/// the board, so the carousel can stack the three 1:1. Its colour is set by the game, with the
/// same overlay blend the shells use.
pub fn gba_interior() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(GBA_INTERIOR_PNG, BOARD_W, BOARD_H, &P)
}

/// The back of a Game Boy pak, from `assets/gb_interior.png`.
pub fn gb_interior() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(GB_INTERIOR_PNG, GB_CART_W, GB_CART_H, &P)
}

/// The back of a Game Boy Color pak, from `assets/gbc_interior.png`.
pub fn gbc_interior() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(GBC_INTERIOR_PNG, GB_CART_W, GB_CART_H, &P)
}

/// The Game Boy PCB, from `assets/gb_board.png`, drawn between the pak's back and front plastic.
pub fn gb_board() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(GB_BOARD_PNG, GB_CART_W, GB_CART_H, &P)
}

pub fn gb_board_empty() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(GB_BOARD_EMPTY_PNG, GB_CART_W, GB_CART_H, &P)
}

pub fn gb_chip() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(GB_CHIP_PNG, GB_CHIP_W, GB_CHIP_H, &P)
}

pub fn update_cart() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(UPDATE_CART_PNG, BOARD_W, BOARD_H, &P)
}

pub fn baseos_cart() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(BASEOS_CART_PNG, BOARD_W, BOARD_H, &P)
}

pub fn board() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(BOARD_PNG, BOARD_W, BOARD_H, &P)
}

pub fn socket() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(SOCKET_PNG, SOCKET_W, SOCKET_H, &P)
}

pub fn chip() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(CHIP_PNG, CHIP_W, CHIP_H, &P)
}

#[cfg(feature = "nds")]
const MOUTH_SPAN: (usize, usize) = (232, 488);
#[cfg(feature = "nds")]
const MOUTH_CUTS: [(usize, usize); 2] = [(276, 329), (391, 445)];
#[cfg(feature = "nds")]
pub const DS_MOUTH_W: u32 = 149;

#[cfg(feature = "nds")]
fn narrowed(src: &[u8]) -> Vec<u8> {
    let w = SLOT_W as usize;
    let (left, right) = MOUTH_SPAN;
    let kept: Vec<usize> = (left..right)
        .filter(|x| !MOUTH_CUTS.iter().any(|(a, b)| (*a..*b).contains(x)))
        .collect();
    let start = (left + right - kept.len()) / 2;
    let gap = start - left;
    let mut out = src.to_vec();
    for y in 0..SLOT_H as usize {
        let px = |x: usize| (y * w + x) * 4;
        for x in left..start {
            let from = px(x - gap);
            out[px(x)..px(x) + 4].copy_from_slice(&src[from..from + 4]);
        }
        for (i, &sx) in kept.iter().enumerate() {
            let from = px(sx);
            out[px(start + i)..px(start + i) + 4].copy_from_slice(&src[from..from + 4]);
        }
        for x in start + kept.len()..right {
            let from = px(x + gap);
            out[px(x)..px(x) + 4].copy_from_slice(&src[from..from + 4]);
        }
    }
    out
}

#[cfg(feature = "nds")]
pub fn ds_slot_back() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    P.get_or_init(|| narrowed(slot_back()))
}

#[cfg(feature = "nds")]
pub fn ds_slot_front() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    P.get_or_init(|| narrowed(slot_front()))
}

#[cfg(feature = "nds")]
pub fn ds_slot_back_light() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    P.get_or_init(|| narrowed(slot_back_light()))
}

#[cfg(feature = "nds")]
pub fn ds_slot_front_light() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    P.get_or_init(|| narrowed(slot_front_light()))
}

pub fn slot_back() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(SLOT_BACK_DARK_PNG, SLOT_W, SLOT_H, &P)
}

pub fn slot_back_light() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(SLOT_BACK_LIGHT_PNG, SLOT_W, SLOT_H, &P)
}

pub fn slot_front() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(SLOT_FRONT_DARK_PNG, SLOT_W, SLOT_H, &P)
}

pub fn slot_front_light() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(SLOT_FRONT_LIGHT_PNG, SLOT_W, SLOT_H, &P)
}

pub fn slot_plugged() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(SLOT_PLUGGED_DARK_PNG, SLOT_W, SLOT_H, &P)
}

pub fn slot_plugged_light() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(SLOT_PLUGGED_LIGHT_PNG, SLOT_W, SLOT_H, &P)
}

pub fn link_port() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(PORT_DARK_PNG, PORT_W, PORT_H, &P)
}

pub fn link_port_light() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(PORT_LIGHT_PNG, PORT_W, PORT_H, &P)
}

pub fn link_plug_host() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(PLUG_HOST_PNG, PLUG_W, PLUG_H, &P)
}

pub fn link_plug_join() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(PLUG_JOIN_PNG, PLUG_W, PLUG_H, &P)
}

pub fn link_adapter() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(ADAPTER_PNG, ADAPTER_W, ADAPTER_H, &P)
}

pub fn sticker() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(STICKER_PNG, STICKER_W, STICKER_H, &P)
}

// Shells are hand drawn. There is no Game Boy clear file yet, so a clear Game Boy pak uses
// the neutral shell at 80%.
const GBA_SHELL_PNG: &[u8] = include_bytes!("../../../assets/gba_neutral.png");
const GB_SHELL_PNG: &[u8] = include_bytes!("../../../assets/gb_neutral.png");
const GBC_SHELL_PNG: &[u8] = include_bytes!("../../../assets/gbc_neutral.png");
const GBA_CLEAR_PNG: &[u8] = include_bytes!("../../../assets/gba_clear.png");
const GB_CLEAR_PNG: &[u8] = include_bytes!("../../../assets/gb_neutral.png");
const GBC_CLEAR_PNG: &[u8] = include_bytes!("../../../assets/gbc_clear.png");

/// The neutral shell asset for a mould, opaque or the separate clear one. The game's colour is
/// blended onto it by the caller.
#[cfg(feature = "nds")]
pub const DS_CART_W: u32 = 200;
#[cfg(feature = "nds")]
pub const DS_CART_H: u32 = 212;
#[cfg(feature = "nds")]
const DS_CORNER: f32 = 12.0;
#[cfg(feature = "nds")]
const DS_RIDGE_TOP: u32 = 5;
#[cfg(feature = "nds")]
const DS_RIDGE_BOTTOM: u32 = 19;

#[cfg(feature = "nds")]
pub fn ds_cart_mask() -> &'static [u8] {
    static MASK: OnceLock<Vec<u8>> = OnceLock::new();
    MASK.get_or_init(|| {
        let (w, h) = (DS_CART_W as f32, DS_CART_H as f32);
        let mut out = Vec::with_capacity((DS_CART_W * DS_CART_H) as usize);
        for y in 0..DS_CART_H {
            for x in 0..DS_CART_W {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let cx = px.clamp(DS_CORNER, w - DS_CORNER);
                let cy = py.clamp(DS_CORNER, h - DS_CORNER);
                let d = ((px - cx).powi(2) + (py - cy).powi(2)).sqrt();
                let cover = (DS_CORNER + 0.5 - d).clamp(0.0, 1.0);
                out.push((cover * 255.0).round() as u8);
            }
        }
        out
    })
}

#[cfg(feature = "nds")]
pub fn ds_cart() -> &'static [u8] {
    static PAINT: OnceLock<Vec<u8>> = OnceLock::new();
    PAINT.get_or_init(|| {
        let mask = ds_cart_mask();
        let mut out = Vec::with_capacity(mask.len() * 4);
        for (i, cover) in mask.iter().enumerate() {
            let (x, y) = (i as u32 % DS_CART_W, i as u32 / DS_CART_W);
            let ridge = (DS_RIDGE_TOP..DS_RIDGE_BOTTOM).contains(&y)
                && (16..DS_CART_W - 16).contains(&x)
                && (y - DS_RIDGE_TOP) % 4 < 2;
            let grey = if ridge { 104 } else { 128 };
            out.extend_from_slice(&[grey, grey, grey, *cover]);
        }
        out
    })
}

pub const PICO_LABEL: (u32, u32, u32, u32) = (52, 42, 208, 208);
pub const PICO_PANEL: (u32, u32, u32, u32) = (52, 266, 208, 52);
const PICO_BODY: (i32, i32) = (24, 288);
const PICO_CORNER: f32 = 6.0;
const PICO_CUT_TOP: f32 = 10.0;
const PICO_CUT_BOTTOM: f32 = 26.0;
const PICO_LOGO: (u32, u32, u32, u32) = (52, 9, 120, 26);

fn pico_cover(x: i32, y: i32) -> f32 {
    let (w, h) = ((PICO_BODY.1 - PICO_BODY.0) as f32, GB_CART_H as f32);
    let (px, py) = ((x - PICO_BODY.0) as f32 + 0.5, y as f32 + 0.5);
    if px < 0.0 || py < 0.0 || px > w || py > h {
        return 0.0;
    }
    let cx = px.clamp(PICO_CORNER, w - PICO_CORNER);
    let cy = py.clamp(PICO_CORNER, h - PICO_CORNER);
    let d = ((px - cx).powi(2) + (py - cy).powi(2)).sqrt();
    let round = (PICO_CORNER + 0.5 - d).clamp(0.0, 1.0);
    let diagonal = |room: f32| (room / std::f32::consts::SQRT_2 + 0.5).clamp(0.0, 1.0);
    let top = diagonal(w - PICO_CUT_TOP - (px - py));
    let bottom = diagonal(w + h - PICO_CUT_BOTTOM - (px + py));
    round.min(top).min(bottom)
}

const PICO_WALL: i32 = 6;
const PICO_RECESS: i32 = 4;

/// How far a pixel is from the cart's edge along `(dx, dy)`, in steps up to `reach`.
fn pico_edge(x: i32, y: i32, (dx, dy): (i32, i32), reach: i32) -> Option<i32> {
    (1..=reach).find(|d| pico_cover(x + dx * d, y + dy * d) < 0.5)
}

/// How deep a pixel is into the sunken rim around `rect`: the side it is on and its distance
/// from the rect, or `None` away from the rim.
fn pico_rim((bx, by, bw, bh): (u32, u32, u32, u32), x: i32, y: i32) -> Option<(bool, i32)> {
    let (x0, y0, x1, y1) = (bx as i32, by as i32, (bx + bw) as i32, (by + bh) as i32);
    let inside = (x0..x1).contains(&x) && (y0..y1).contains(&y);
    let d = (x0 - x).max(x - (x1 - 1)).max(y0 - y).max(y - (y1 - 1));
    let on_rim = !inside && (1..=PICO_RECESS).contains(&d);
    on_rim.then_some((x < x0 || y < y0, d))
}

/// The PICO-8 cartridge, after the one PICO-8 draws around every `.p8.png`: a tall slab with its
/// right hand corners cut, the logo top left, a square label and a dark title panel under it.
/// It is lit from the top left: the top and left edges catch the light, the bottom and right
/// show the slab's thickness, and the label and title panel sit in sunken wells. It stands in
/// the middle of a Game Boy pak's box, in neutral grey so the shell colour blends on like any
/// other cart.
pub fn pico_cart() -> &'static [u8] {
    static PAINT: OnceLock<Vec<u8>> = OnceLock::new();
    PAINT.get_or_init(|| {
        let mut out = Vec::with_capacity((GB_CART_W * GB_CART_H * 4) as usize);
        for y in 0..GB_CART_H as i32 {
            for x in 0..GB_CART_W as i32 {
                let cover = pico_cover(x, y);
                let face = 138 - 16 * y / GB_CART_H as i32 - 8 * (x - PICO_BODY.0) / 264;
                let under = pico_edge(x, y, (0, 1), PICO_WALL + 2);
                let beside = pico_edge(x, y, (1, 0), PICO_WALL / 2 + 1);
                let lit = pico_edge(x, y, (-1, -1), 4);
                let (px, py, _, ph) = PICO_PANEL;
                let in_panel = pico_rim(PICO_PANEL, x, y).is_none()
                    && (px as i32..(px + PICO_PANEL.2) as i32).contains(&x)
                    && (py as i32..(py + ph) as i32).contains(&y);
                let rim = pico_rim(PICO_LABEL, x, y).or(pico_rim(PICO_PANEL, x, y));
                let grey: i32 = if let Some(d) = under.filter(|d| *d <= PICO_WALL) {
                    64 + 4 * d
                } else if let Some(d) = beside.filter(|d| *d <= PICO_WALL / 2) {
                    78 + 6 * d
                } else if under.is_some() || beside.is_some() {
                    face + 26
                } else if let Some(d) = lit {
                    face + 44 - 9 * d
                } else if let Some((shadowed, d)) = rim {
                    match shadowed {
                        true => 34 + 14 * (PICO_RECESS - d),
                        false => 176 - 10 * (PICO_RECESS - d),
                    }
                } else if in_panel {
                    let depth = (y - py as i32).min(x - px as i32);
                    66 - 6 * (4 - depth).max(0)
                } else {
                    face
                };
                let grey = grey.clamp(0, 255) as u8;
                out.extend_from_slice(&[grey, grey, grey, (cover * 255.0).round() as u8]);
            }
        }
        pico_logo(&mut out);
        out
    })
}

fn pico_logo(rgba: &mut [u8]) {
    let Some(font) = crate::text::label_font() else {
        return;
    };
    let (lx, ly, lw, lh) = PICO_LOGO;
    let layout = crate::text::fit_box(font, "PICO-8", lw as f32, lh as f32, 1, 22.0, 9.0);
    let cov = crate::text::coverage_left(lw, lh, &layout, 0.0);
    for y in 0..lh {
        for x in 0..lw {
            let a = u32::from(cov[(y * lw + x) as usize]);
            let i = (((y + ly + 1) * GB_CART_W + x + lx + 1) * 4) as usize;
            for c in 0..3 {
                rgba[i + c] = ((70 * a + u32::from(rgba[i + c]) * (255 - a)) / 255) as u8;
            }
        }
    }
    for y in 0..lh {
        for x in 0..lw {
            let a = u32::from(cov[(y * lw + x) as usize]);
            let i = (((y + ly) * GB_CART_W + x + lx) * 4) as usize;
            for c in 0..3 {
                rgba[i + c] = ((228 * a + u32::from(rgba[i + c]) * (255 - a)) / 255) as u8;
            }
        }
    }
}

/// Darkens the top and left edges of whatever sits in the label well, so the label reads as
/// lying at the bottom of the recess the rim casts a shadow into.
pub fn pico_well_shadow(rgba: &mut [u8]) {
    const SHADE: [u32; 5] = [120, 84, 52, 28, 12];
    let (lx, ly, lw, lh) = PICO_LABEL;
    for y in 0..lh {
        for x in 0..lw {
            let Some(&shade) = SHADE.get(x.min(y) as usize) else {
                continue;
            };
            let i = (((y + ly) * GB_CART_W + x + lx) * 4) as usize;
            for c in 0..3 {
                rgba[i + c] = (u32::from(rgba[i + c]) * (255 - shade) / 255) as u8;
            }
        }
    }
}

pub fn shell_asset(mould: Mould, clear: bool) -> &'static [u8] {
    static GBA: OnceLock<Vec<u8>> = OnceLock::new();
    static GB: OnceLock<Vec<u8>> = OnceLock::new();
    static GBC: OnceLock<Vec<u8>> = OnceLock::new();
    static GBA_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    static GB_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    static GBC_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    let (bytes, w, h, slot) = match (mould, clear) {
        (Mould::Gba, false) => (GBA_SHELL_PNG, GBA_CART_W, GBA_CART_H, &GBA),
        (Mould::Notched, false) => (GB_SHELL_PNG, GB_CART_W, GB_CART_H, &GB),
        (Mould::Rounded, false) => (GBC_SHELL_PNG, GB_CART_W, GB_CART_H, &GBC),
        (Mould::Gba, true) => (GBA_CLEAR_PNG, GBA_CART_W, GBA_CART_H, &GBA_CLEAR),
        (Mould::Notched, true) => (GB_CLEAR_PNG, GB_CART_W, GB_CART_H, &GB_CLEAR),
        (Mould::Rounded, true) => (GBC_CLEAR_PNG, GB_CART_W, GB_CART_H, &GBC_CLEAR),
        (Mould::Pico, _) => return pico_cart(),
        #[cfg(feature = "nds")]
        (Mould::Ds, _) => return ds_cart(),
    };
    load(bytes, w, h, slot)
}

/// Footer buttons. Each file is already the footer height.
#[derive(Copy, Clone)]
pub(crate) enum ButtonLegend {
    A,
    B,
    Left,
    Right,
    Select,
    X,
    Y,
    L1,
    R1,
    Start,
    Menu,
}

const BUTTON_LEGEND_PNG: [&[u8]; 11] = [
    include_bytes!("../../../assets/buttonlegend_round_a.png"),
    include_bytes!("../../../assets/buttonlegend_round_b.png"),
    include_bytes!("../../../assets/buttonlegend_dpad_left.png"),
    include_bytes!("../../../assets/buttonlegend_dpad_right.png"),
    include_bytes!("../../../assets/buttonlegend_long_select.png"),
    include_bytes!("../../../assets/buttonlegend_round_x.png"),
    include_bytes!("../../../assets/buttonlegend_round_y.png"),
    include_bytes!("../../../assets/buttonlegend_square_l1.png"),
    include_bytes!("../../../assets/buttonlegend_square_r1.png"),
    include_bytes!("../../../assets/buttonlegend_long_start.png"),
    include_bytes!("../../../assets/buttonlegend_round_menu.png"),
];

pub(crate) fn button_legend(which: ButtonLegend) -> (&'static [u8], u32, u32) {
    static ALL: OnceLock<Vec<(Vec<u8>, u32, u32)>> = OnceLock::new();
    let all = ALL.get_or_init(|| {
        BUTTON_LEGEND_PNG
            .iter()
            .map(|bytes| {
                let (mut rgba, w, h) = decode_png_bytes(bytes).expect("a button legend decodes");
                bleed(&mut rgba, w, h);
                (rgba, w, h)
            })
            .collect()
    });
    let (rgba, w, h) = &all[which as usize];
    (rgba, *w, *h)
}

pub const BIN_W: u32 = 200;
pub const BIN_H: u32 = 200;
/// Where the bin's mouth starts and where it stands, in rows from the top of its picture. The
/// rows under its foot hold only the shadow it casts.
pub const BIN_TOP: u32 = 17;
pub const BIN_STANDS: u32 = 179;

const BIN_MID: f32 = 100.0;
const BIN_RIM: (f32, f32, f32) = (34.0, 74.0, 17.0);
const BIN_FOOT: (f32, f32, f32) = (166.0, 56.0, 13.0);
const BIN_LIP: f32 = 6.0;
const BIN_BAND: f32 = 11.0;

/// How far along an ellipse's half-height a point `dx` from its middle sits, or `None` outside
/// its width.
fn bin_arc(dx: f32, rx: f32) -> Option<f32> {
    let u = dx / rx;
    (u.abs() <= 1.0).then(|| (1.0 - u * u).sqrt())
}

/// A repeatable speck of noise in -1..1 for a whole-number place.
fn bin_grain(a: i32, b: i32) -> f32 {
    let mut h = (a as u32).wrapping_mul(0x9e37_79b1) ^ (b as u32).wrapping_mul(0x85eb_ca6b);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    (h & 0xffff) as f32 / 32767.5 - 1.0
}

/// How brightly brushed steel curving away at `u` (-1 at its left edge, 1 at its right) catches
/// a light up and to the left: a broad highlight, a fainter one bounced back on the far side,
/// dark edges, and the fine streaks the brushing left running down it.
fn bin_steel(u: f32, y: f32) -> f32 {
    let key = 0.46 * (-((u + 0.42) / 0.24).powi(2)).exp();
    let bounce = 0.13 * (-((u - 0.66) / 0.15).powi(2)).exp();
    let edges = 0.2 * u.powi(4) + 0.1 * (u - 0.1).max(0.0).powi(2);
    let turn = u.clamp(-1.0, 1.0).asin();
    let streak = 0.035 * bin_grain((turn * 90.0) as i32, 0)
        + 0.02 * bin_grain((turn * 260.0) as i32, 1)
        + 0.012 * bin_grain((turn * 260.0) as i32, (y / 9.0) as i32);
    0.36 + key + bounce - edges + streak
}

/// Steel of brightness `l`, warmed towards the wood it stands on as `near` goes to 1.
fn bin_tint(l: f32, near: f32) -> [f32; 4] {
    let warm = 0.1 * near;
    [
        l * (1.0 + warm),
        l * (1.0 + warm * 0.25),
        l * (1.0 - warm * 0.9),
        1.0,
    ]
}

/// One sample of the bin's back layer: the shadow it casts on the table, the far half of its
/// rolled rim, and the inside seen through its mouth, lit on the far wall and dark below.
fn bin_back(x: f32, y: f32) -> Option<[f32; 4]> {
    let (ry, rx, rh) = BIN_RIM;
    let dx = x - BIN_MID;
    let dy = y - ry;
    let mouth = bin_arc(dx, rx)
        .map(|a| a * rh)
        .filter(|reach| dy.abs() <= *reach);
    if mouth.is_none() {
        let (fy, fx, fh) = BIN_FOOT;
        let (sx, sy) = (
            (x - BIN_MID - 8.0) / (fx + 36.0),
            (y - fy - 5.0) / (fh + 14.0),
        );
        let d = (sx * sx + sy * sy).sqrt();
        let soft = (1.0 - d).clamp(0.0, 1.0);
        let dark = 0.6 * soft * soft * (3.0 - 2.0 * soft);
        return (dark > 0.004).then_some([0.0, 0.0, 0.0, dark]);
    }
    let inner = bin_arc(dx, rx - BIN_LIP).map_or(0.0, |a| a * (rh - BIN_LIP * 0.55));
    if dy.abs() > inner {
        let u = dx / rx;
        let roll = (dy.abs() - inner) / (mouth.unwrap_or(1.0) - inner).max(0.5);
        let round = (roll * std::f32::consts::PI).sin();
        return Some(bin_tint(
            bin_steel(u, 0.0) * 0.55 + 0.34 * round + 0.08,
            0.0,
        ));
    }
    let down = (dy + inner) / (2.0 * inner).max(1.0);
    let wall = 0.3 * (1.0 - down).powf(1.5) * (0.55 + 0.45 * bin_steel(dx / rx, y));
    Some(bin_tint(0.035 + wall, 0.0))
}

/// One sample of the bin's front layer: the brushed, tapering side below the near half of the
/// rim, which whatever drops into the bin passes behind, with a rolled lip and a band at its
/// foot.
fn bin_front(x: f32, y: f32) -> Option<[f32; 4]> {
    let (ry, rx, rh) = BIN_RIM;
    let (fy, fx, fh) = BIN_FOOT;
    let dx = x - BIN_MID;
    let top = ry + bin_arc(dx, rx)? * rh;
    let t = ((y - ry) / (fy - ry)).clamp(0.0, 1.0);
    let half = rx + (fx - rx) * t;
    let foot = fy + bin_arc(dx * fx / half, fx).unwrap_or(0.0) * fh;
    let inner_top = ry + bin_arc(dx, rx - BIN_LIP).map_or(0.0, |a| a * (rh - BIN_LIP * 0.55));
    if y < inner_top || y > foot || dx.abs() > half {
        return None;
    }
    let u = dx / half;
    let steel = bin_steel(u, y);
    let below = y - top;
    if below < 3.0 {
        let roll = ((y - inner_top) / (top + 3.0 - inner_top).max(0.5)).clamp(0.0, 1.0);
        let round = (roll * std::f32::consts::PI).sin();
        return Some(bin_tint(steel * 0.6 + 0.36 * round + 0.06, 0.0));
    }
    let under_lip = 0.3 * (1.0 - (below - 3.0) / 7.0).clamp(0.0, 1.0);
    let to_foot = foot - y;
    let band = match to_foot {
        d if d < BIN_BAND => 0.09 - 0.16 * (1.0 - d / BIN_BAND).powi(2),
        d if d < BIN_BAND + 1.6 => -0.2,
        _ => 0.0,
    };
    let l = (steel - 0.12 * t - under_lip + band).clamp(0.03, 1.0);
    Some(bin_tint(l, t * t))
}

fn bin_layer(sample: fn(f32, f32) -> Option<[f32; 4]>) -> Vec<u8> {
    const GRID: u32 = 4;
    let mut out = Vec::with_capacity((BIN_W * BIN_H * 4) as usize);
    for y in 0..BIN_H {
        for x in 0..BIN_W {
            let (mut sum, mut hits) = ([0.0f32; 3], 0u32);
            for s in 0..GRID * GRID {
                let at = |i: u32| (i as f32 + 0.5) / GRID as f32;
                if let Some(c) = sample(x as f32 + at(s % GRID), y as f32 + at(s / GRID)) {
                    hits += 1;
                    for (total, part) in sum.iter_mut().zip(c) {
                        *total += part;
                    }
                }
            }
            let cover = hits as f32 / (GRID * GRID) as f32;
            let colour = sum.map(|c| (c / hits.max(1) as f32 * 255.0).clamp(0.0, 255.0) as u8);
            out.extend_from_slice(&[
                colour[0],
                colour[1],
                colour[2],
                (cover * 255.0).round() as u8,
            ]);
        }
    }
    out
}

/// A little waste bin in two layers, back then front, so a cart can drop in between them.
pub fn bin() -> [Vec<u8>; 2] {
    [bin_layer(bin_back), bin_layer(bin_front)]
}
