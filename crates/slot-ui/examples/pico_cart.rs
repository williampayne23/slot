use slot_store::{Cart, Platform};

fn main() {
    let mut args = std::env::args().skip(1);
    let out = args.next().expect("usage: pico_cart OUT.png [LABEL.png]");
    let label = args.next().map(std::path::PathBuf::from);
    let cart = Cart {
        platform: Platform::Pico8,
        stem: "celeste classic".into(),
        title: String::new(),
        code: String::new(),
        shell: None,
        tags: Vec::new(),
        label,
        rom: "celeste classic.p8".into(),
    };
    let face = slot_ui::cart_face(&cart);
    let file = std::fs::File::create(out).unwrap();
    let mut enc = png::Encoder::new(file, face.w, face.h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()
        .unwrap()
        .write_image_data(&face.rgba)
        .unwrap();
}
