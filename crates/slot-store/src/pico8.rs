//! A PICO-8 cart carries its own label: a 128x128 picture, either drawn onto the `.p8.png`
//! cartridge image or written out as the `__label__` section of a `.p8` text cart.

use std::path::{Path, PathBuf};

pub const LABEL: u32 = 128;

const CART_W: u32 = 160;
const CART_H: u32 = 205;
const LABEL_AT: (u32, u32) = (16, 24);

pub const PALETTE: [[u8; 3]; 32] = [
    [0x00, 0x00, 0x00],
    [0x1d, 0x2b, 0x53],
    [0x7e, 0x25, 0x53],
    [0x00, 0x87, 0x51],
    [0xab, 0x52, 0x36],
    [0x5f, 0x57, 0x4f],
    [0xc2, 0xc3, 0xc7],
    [0xff, 0xf1, 0xe8],
    [0xff, 0x00, 0x4d],
    [0xff, 0xa3, 0x00],
    [0xff, 0xec, 0x27],
    [0x00, 0xe4, 0x36],
    [0x29, 0xad, 0xff],
    [0x83, 0x76, 0x9c],
    [0xff, 0x77, 0xa8],
    [0xff, 0xcc, 0xaa],
    [0x29, 0x18, 0x14],
    [0x11, 0x1d, 0x35],
    [0x42, 0x21, 0x36],
    [0x12, 0x53, 0x59],
    [0x74, 0x2f, 0x29],
    [0x49, 0x33, 0x3b],
    [0xa2, 0x88, 0x79],
    [0xf3, 0xef, 0x7d],
    [0xbe, 0x12, 0x50],
    [0xff, 0x6c, 0x24],
    [0xa8, 0xe7, 0x2e],
    [0x00, 0xb5, 0x43],
    [0x06, 0x5a, 0xb5],
    [0x75, 0x46, 0x65],
    [0xff, 0x6e, 0x59],
    [0xff, 0x9d, 0x81],
];

pub fn is_png_cart(rom: &Path) -> bool {
    rom.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.to_ascii_lowercase().ends_with(".p8.png"))
}

/// The cart's own label as 128x128 RGBA, or `None` when it has none.
pub fn label(rom: &Path) -> Option<Vec<u8>> {
    let bytes = std::fs::read(rom).ok()?;
    match is_png_cart(rom) {
        true => png_label(&bytes),
        false => text_label(&String::from_utf8_lossy(&bytes)),
    }
}

pub fn png_label(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut dec = png::Decoder::new(bytes);
    dec.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = dec.read_info().ok()?;
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    if (info.width, info.height) != (CART_W, CART_H) {
        return None;
    }
    let step = info.color_type.samples();
    if step < 3 {
        return None;
    }
    let mut out = Vec::with_capacity((LABEL * LABEL * 4) as usize);
    for y in LABEL_AT.1..LABEL_AT.1 + LABEL {
        for x in LABEL_AT.0..LABEL_AT.0 + LABEL {
            let i = (y * CART_W + x) as usize * step;
            out.extend_from_slice(&[buf[i], buf[i + 1], buf[i + 2], 255]);
        }
    }
    Some(out)
}

pub fn text_label(cart: &str) -> Option<Vec<u8>> {
    let mut lines = cart.lines().skip_while(|l| l.trim_end() != "__label__");
    lines.next()?;
    let mut out = Vec::with_capacity((LABEL * LABEL * 4) as usize);
    for line in lines.take_while(|l| !l.starts_with("__")) {
        let row = line.trim_end();
        if row.is_empty() {
            continue;
        }
        if row.len() != LABEL as usize {
            return None;
        }
        for c in row.chars() {
            let [r, g, b] = PALETTE[c.to_digit(32)? as usize];
            out.extend_from_slice(&[r, g, b, 255]);
        }
    }
    (out.len() == (LABEL * LABEL * 4) as usize).then_some(out)
}

/// Writes the cart's own label to `dest` as a PNG, so the rest of slot treats it like any other
/// label on the card. Returns `dest` when it was written.
pub fn print_label(rom: &Path, dest: &Path) -> Option<PathBuf> {
    let rgba = label(rom)?;
    let mut bytes = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut bytes, LABEL, LABEL);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header().ok()?.write_image_data(&rgba).ok()?;
    }
    std::fs::create_dir_all(dest.parent()?).ok()?;
    crate::atomic::atomic_write(dest, &bytes).ok()?;
    Some(dest.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text_cart(row: &str) -> String {
        let mut cart = String::from("pico-8 cartridge // http://www.pico-8.com\nversion 41\n");
        cart.push_str("__lua__\nprint(1)\n__label__\n");
        for _ in 0..LABEL {
            cart.push_str(row);
            cart.push('\n');
        }
        cart.push_str("\n__gfx__\n0000\n");
        cart
    }

    #[test]
    fn a_text_cart_label_reads_through_both_palettes() {
        let row = "8".repeat(64) + &"h".repeat(64);
        let rgba = text_label(&text_cart(&row)).expect("a label");
        assert_eq!(rgba.len(), 128 * 128 * 4);
        assert_eq!(rgba[..4], [0xff, 0x00, 0x4d, 255]);
        assert_eq!(rgba[64 * 4..64 * 4 + 4], [0x11, 0x1d, 0x35, 255]);
    }

    #[test]
    fn a_text_cart_with_no_label_or_a_short_one_has_none() {
        assert_eq!(text_label("pico-8 cartridge\n__lua__\nprint(1)\n"), None);
        assert_eq!(text_label(&text_cart(&"8".repeat(100))), None);
        assert_eq!(text_label(&text_cart(&"z".repeat(128))), None);
    }

    #[test]
    fn a_png_cart_gives_its_label_square_and_other_pngs_give_none() {
        let encode = |w: u32, h: u32, px: &dyn Fn(u32, u32) -> [u8; 4]| {
            let data: Vec<u8> = (0..h)
                .flat_map(|y| (0..w).flat_map(move |x| px(x, y)))
                .collect();
            let mut bytes = Vec::new();
            {
                let mut enc = png::Encoder::new(&mut bytes, w, h);
                enc.set_color(png::ColorType::Rgba);
                enc.set_depth(png::BitDepth::Eight);
                enc.write_header().unwrap().write_image_data(&data).unwrap();
            }
            bytes
        };
        let on_label = |x: u32, y: u32| (16..144).contains(&x) && (24..152).contains(&y);
        let cart = encode(160, 205, &|x, y| match on_label(x, y) {
            true => [10, 20, 30, 252],
            false => [200, 200, 200, 255],
        });
        let rgba = png_label(&cart).expect("a label");
        assert!(rgba.chunks_exact(4).all(|p| p == [10, 20, 30, 255]));
        assert_eq!(png_label(&encode(64, 64, &|_, _| [1, 2, 3, 255])), None);
    }

    #[test]
    fn printing_writes_a_png_beside_the_other_labels() {
        let dir = tempfile::tempdir().unwrap();
        let rom = dir.path().join("dot.p8");
        std::fs::write(&rom, text_cart(&"c".repeat(128))).unwrap();
        let dest = dir.path().join("Labels/PICO8/dot.png");
        assert_eq!(print_label(&rom, &dest), Some(dest.clone()));
        assert!(std::fs::read(&dest).unwrap().starts_with(b"\x89PNG"));
        std::fs::write(&rom, "pico-8 cartridge\n__lua__\n").unwrap();
        assert_eq!(print_label(&rom, &dir.path().join("none.png")), None);
    }
}
