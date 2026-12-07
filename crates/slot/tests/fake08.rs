mod common;

use slot_retro::{ButtonMask, RetroCore};
use slot_store::{Core, Platform};

const CART: &str = "pico-8 cartridge // http://www.pico-8.com\nversion 41\n__lua__\nt=0\nfunction _update()\n t+=1\nend\nfunction _draw()\n cls(1)\n circfill(64,64,20+t%8,8)\n print(\"slot\",56,4,7)\nend\n";

fn dylib() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../vendor")
        .join(slot::core::dylib_name(Core::Fake08))
}

#[test]
fn fake08_resolves_to_its_own_dylib_and_only_runs_pico8() {
    assert!(slot::core::dylib_name(Core::Fake08).starts_with("fake08_libretro"));
    assert!(Core::Fake08.runs(Platform::Pico8));
    assert!(!Core::Fake08.runs(Platform::Gba));
    assert!(!Core::Mgba.runs(Platform::Pico8));
    assert_eq!(Core::pair(Platform::Pico8), [Core::Fake08, Core::Fake08]);
}

#[test]
fn fake08_draws_a_cart_at_128_square_and_round_trips_a_state() {
    let path = dylib();
    if !path.exists() {
        eprintln!("no FAKE-08 dylib on this host, skipping");
        return;
    }
    let _g = common::core_lock();
    let dir = tempfile::tempdir().unwrap();
    let rom = dir.path().join("dot.p8");
    std::fs::write(&rom, CART).unwrap();
    let mut core = slot_retro::LibretroCore::open(&path).expect("open fake08");
    core.load(&rom).expect("load cart");
    for _ in 0..30 {
        core.run_frame(ButtonMask::default());
    }
    let (w, h) = core.video_size();
    let frame = core.video_xrgb8888().to_vec();
    assert_eq!(frame.len(), (w * h * 4) as usize);
    let (pw, ph) = Platform::Pico8.picture();
    let (ox, oy) = ((w - pw) / 2, (h - ph) / 2);
    let px = |x: u32, y: u32| {
        let at = (((y + oy) * w + x + ox) * 4) as usize;
        [frame[at], frame[at + 1], frame[at + 2]]
    };
    assert_eq!(
        px(0, 127),
        [82, 40, 24],
        "dark blue ground, BGR through RGB565"
    );
    assert_eq!(px(64, 64), [74, 0, 255], "red circle, BGR through RGB565");
    assert_eq!(frame[..3], [0, 0, 0], "outside the 128 square stays black");
    let state = core.serialize().expect("serialize");
    assert!(!state.is_empty());
    core.unserialize(&state).expect("unserialize");
    if let Ok(out) = std::env::var("SLOT_FAKE08_DUMP") {
        std::fs::write(out, &frame).unwrap();
    }
}
