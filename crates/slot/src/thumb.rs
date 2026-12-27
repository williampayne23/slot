use slot_retro::{GBA_H, GBA_W};

pub fn png(xrgb8888: &[u8]) -> Option<Vec<u8>> {
    let n = (GBA_W * GBA_H) as usize;
    if xrgb8888.len() < n * 4 {
        return None;
    }
    let mut rgb = Vec::with_capacity(n * 3);
    // A core that draws the whole panel sends three times the size each way: keep every third pixel.
    let step = if xrgb8888.len() >= n * 4 * 9 { 3 } else { 1 };
    let wide = GBA_W as usize * step;
    for y in 0..GBA_H as usize {
        for x in 0..GBA_W as usize {
            let at = ((y * step + step / 2) * wide + x * step + step / 2) * 4;
            rgb.extend_from_slice(&[xrgb8888[at + 2], xrgb8888[at + 1], xrgb8888[at]]);
        }
    }

    let mut out = Vec::new();
    let mut enc = png::Encoder::new(&mut out, GBA_W, GBA_H);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc.write_header().ok()?;
    writer.write_image_data(&rgb).ok()?;
    writer.finish().ok()?;
    Some(out)
}
