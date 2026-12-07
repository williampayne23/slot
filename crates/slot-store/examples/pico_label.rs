fn main() {
    let mut args = std::env::args().skip(1);
    let rom = std::path::PathBuf::from(args.next().expect("usage: pico_label CART OUT.png"));
    let out = std::path::PathBuf::from(args.next().expect("usage: pico_label CART OUT.png"));
    match slot_store::pico8::print_label(&rom, &out) {
        Some(p) => println!("{}", p.display()),
        None => {
            eprintln!("{} has no label", rom.display());
            std::process::exit(1);
        }
    }
}
