//! Renders the cart store to PNGs without opening a window: the shop front on the store's own
//! cart, then the browser once the catalog at the given address has opened.
//!
//! `cargo run -p slot --example store_shot -- <out dir> <catalog url> [rights]`

use std::path::Path;

use slot::cart_store::{jobs, paint, StoreCore};
use slot_retro::{ButtonMask, RetroCore};

const SCALE: usize = 4;

/// Saves the 128x128 picture in the middle of a frame `wide` pixels across.
fn save(path: &Path, xrgb: &[u8], wide: usize) {
    let side = 128 * SCALE;
    let (left, top) = ((wide - 128) / 2, (xrgb.len() / 4 / wide - 128) / 2);
    let mut rgb = Vec::with_capacity(side * side * 3);
    for y in 0..side {
        for x in 0..side {
            let i = ((y / SCALE + top) * wide + x / SCALE + left) * 4;
            rgb.extend_from_slice(&[xrgb[i + 2], xrgb[i + 1], xrgb[i]]);
        }
    }
    let file = std::fs::File::create(path).expect("could not create the picture");
    let mut encoder = png::Encoder::new(file, side as u32, side as u32);
    encoder.set_color(png::ColorType::Rgb);
    let mut writer = encoder.write_header().expect("could not start the picture");
    writer
        .write_image_data(&rgb)
        .expect("could not write the picture");
}

fn main() {
    let mut args = std::env::args().skip(1);
    let out = args.next().expect("an output directory");
    let url = args.next();
    let rights: u32 = args.next().and_then(|n| n.parse().ok()).unwrap_or(0);
    let out = Path::new(&out);

    let mut front = vec![0u8; 128 * 128 * 4];
    paint::shop_front().xrgb(&mut front);
    save(&out.join("store_front.png"), &front, 128);

    let root = std::env::temp_dir().join("slot-store-shot");
    let _ = std::fs::create_dir_all(&root);
    let mut core =
        StoreCore::with_fetch(&root, url, Box::new(jobs::http_fetch), Default::default());
    save(&out.join("store_opening.png"), core.video_xrgb8888(), 240);
    core.load(Path::new("Store.p8"))
        .expect("the store did not load");
    let press = |core: &mut StoreCore, button: u16| {
        core.run_frame(ButtonMask(button));
        for _ in 0..60 {
            core.run_frame(ButtonMask(0));
            core.take_audio();
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    };
    press(&mut core, 0);
    for _ in 0..rights {
        press(&mut core, ButtonMask::RIGHT);
    }
    save(&out.join("store_browse.png"), core.video_xrgb8888(), 240);
}
