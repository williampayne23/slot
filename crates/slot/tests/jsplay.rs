mod common;

use slot_retro::{ButtonMask, RetroCore};
use slot_store::{Core, Platform};

/// A game of one script: a white square on black that RIGHT pushes along, and a count it saves.
const SCRIPT: &str = "let x = 20, n = +(localStorage.getItem('n') || 0);\n\
globalThis.frame = (held, pressed) => {\n\
  if (held & 128) x += 2;\n\
  if (pressed & 256) localStorage.setItem('n', String(++n));\n\
  slot.rect(0, 0, slot.width, slot.height, 0);\n\
  slot.rect(x, 72, 16, 16, 0xffffff);\n\
};\n";

fn dylib() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../vendor")
        .join(slot::core::dylib_name(Core::Jsplay))
}

fn game(root: &std::path::Path) -> std::path::PathBuf {
    let dir = root.join("Games/JS/Square");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("main.js"), SCRIPT).unwrap();
    std::fs::write(dir.join("slot.json"), r#"{"scripts":["main.js"]}"#).unwrap();
    dir.join("slot.json")
}

/// The column the square's left edge is in, on its middle row.
fn square_at(core: &dyn RetroCore) -> Option<usize> {
    let row = &core.video_xrgb8888()[80 * 720 * 4..81 * 720 * 4];
    row.chunks(4).position(|p| p[0] > 200)
}

#[test]
fn jsplay_resolves_to_its_own_dylib_and_only_runs_javascript_games() {
    assert!(slot::core::dylib_name(Core::Jsplay).starts_with("jsplay_libretro"));
    assert!(Core::Jsplay.runs(Platform::Js));
    assert!(!Core::Jsplay.runs(Platform::Gba));
    assert!(!Core::Jsplay.runs(Platform::Usagi));
    assert!(!Core::Mgba.runs(Platform::Js));
    assert!(!Core::Usagi.runs(Platform::Js));
    assert_eq!(Core::pair(Platform::Js), [Core::Jsplay, Core::Jsplay]);
}

#[test]
fn a_folder_with_a_slot_json_is_shelved_under_the_folders_name() {
    let root = tempfile::tempdir().unwrap();
    let rom = game(root.path());
    std::fs::create_dir_all(root.path().join("Games/JS/notes")).unwrap();
    let carts = slot_store::scan(root.path()).unwrap();
    assert_eq!(carts.len(), 1, "a folder with no slot.json is not a game");
    assert_eq!(carts[0].stem, "Square");
    assert_eq!(carts[0].platform, Platform::Js);
    assert_eq!(carts[0].rom, rom);
}

#[test]
fn jsplay_draws_takes_the_dpad_and_keeps_what_the_game_saves() {
    let path = dylib();
    if !path.exists() {
        eprintln!("no jsplay dylib on this host, skipping");
        return;
    }
    let _g = common::core_lock();
    let root = tempfile::tempdir().unwrap();
    let rom = game(root.path());
    let saves = root.path().join("Saves");
    std::fs::create_dir_all(&saves).unwrap();
    // Slot opens a core on one thread and loads and runs it on another.
    let mut core = slot_retro::LibretroCore::open_with(&path, root.path(), &saves).expect("open");
    assert!(core.takes_xy(), "a JavaScript game reads X and Y itself");
    let core = std::thread::spawn(move || {
        core.load(&rom).expect("load game");
        core.run_frame(ButtonMask::default());
        assert_eq!(square_at(&core), Some(20));
        for _ in 0..10 {
            core.run_frame(ButtonMask(1 << 7));
        }
        assert_eq!(square_at(&core), Some(40), "RIGHT pushes the square along");
        core.run_frame(ButtonMask(1 << 8));
        core
    })
    .join()
    .expect("the game thread");
    drop(core);
    let kept = std::fs::read_to_string(saves.join("JS/Square.json")).expect("a save file");
    assert_eq!(kept, r#"{"n":"1"}"#);
}
