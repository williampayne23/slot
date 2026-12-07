//! Renders the delete bin over a mid grey so it can be looked at: `-- <out.png>`.

fn main() {
    let out = std::env::args().nth(1).expect("an output path");
    let [back, front] = slot_ui::bin_faces();
    let (w, h) = (back.w as usize, back.h as usize);
    let mut rgb: Vec<u8> = (0..w * h).flat_map(|_| [58u8, 40, 30]).collect();
    for layer in [&back, &front] {
        for (i, px) in layer.rgba.chunks_exact(4).enumerate() {
            let a = u32::from(px[3]);
            for c in 0..3 {
                let under = u32::from(rgb[i * 3 + c]);
                rgb[i * 3 + c] = ((u32::from(px[c]) * a + under * (255 - a)) / 255) as u8;
            }
        }
    }
    let file = std::fs::File::create(out).expect("could not create the picture");
    let mut encoder = png::Encoder::new(file, w as u32, h as u32);
    encoder.set_color(png::ColorType::Rgb);
    let mut writer = encoder.write_header().expect("could not start the picture");
    writer
        .write_image_data(&rgb)
        .expect("could not write the picture");
}
