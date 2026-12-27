//! Plays Gym Climb from the card in this checkout, when it is there, and keeps pictures of it.

use std::path::{Path, PathBuf};

use jsplay_libretro::engine::Game;
use jsplay_libretro::screen::{H, W};

const B: u16 = 1;
const START: u16 = 1 << 3;
const DOWN: u16 = 1 << 5;
const RIGHT: u16 = 1 << 7;
const A: u16 = 1 << 8;
const X: u16 = 1 << 9;

fn manifest() -> Option<PathBuf> {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../sdcard/Games/JS/Gym Climb/slot.json");
    path.is_file().then_some(path)
}

fn shot(game: &Game, name: &str) {
    let Some(dir) = std::env::var_os("JSPLAY_SHOTS") else {
        return;
    };
    let rgb: Vec<u8> =
        game.with_picture(|px| px.chunks(4).flat_map(|p| [p[2], p[1], p[0]]).collect());
    let file = std::fs::File::create(Path::new(&dir).join(format!("{name}.png"))).unwrap();
    let mut enc = png::Encoder::new(file, W as u32, H as u32);
    enc.set_color(png::ColorType::Rgb);
    enc.write_header().unwrap().write_image_data(&rgb).unwrap();
}

fn tap(game: &mut Game, button: u16) {
    game.frame(button);
    game.frame(0);
    assert_eq!(game.error(), None);
}

#[test]
fn a_run_starts_shops_and_fights() {
    let Some(manifest) = manifest() else {
        eprintln!("no Gym Climb on this checkout's card, skipping");
        return;
    };
    let saves = tempfile::tempdir().unwrap();
    let mut game = Game::load(&manifest, saves.path()).unwrap();
    game.frame(0);
    assert_eq!(game.error(), None);
    shot(&game, "01-title");

    // Name the gym on the letter grid.
    tap(&mut game, RIGHT);
    tap(&mut game, A);
    tap(&mut game, A);
    tap(&mut game, DOWN);
    tap(&mut game, A);
    shot(&game, "01c-name");
    tap(&mut game, START);
    assert_eq!(
        game.eval("JSON.parse(localStorage.getItem('gymclimb_prefs')).gymName")
            .unwrap(),
        "\"AH\""
    );
    for _ in 0..9 {
        tap(&mut game, DOWN);
    }
    shot(&game, "01b-title-lower");
    tap(&mut game, START);
    shot(&game, "02-signature");
    tap(&mut game, B);
    assert_eq!(game.eval("G.S.screen").unwrap(), "\"shop\"");
    shot(&game, "03-shop");
    tap(&mut game, DOWN);
    shot(&game, "04-offer-peek");
    tap(&mut game, A);
    shot(&game, "05-offer");
    tap(&mut game, B);
    for _ in 0..5 {
        tap(&mut game, DOWN);
    }
    shot(&game, "06-shop-lower");
    tap(&mut game, A);
    shot(&game, "07-member");
    tap(&mut game, B);

    tap(&mut game, START);
    assert_eq!(game.eval("G.S.screen").unwrap(), "\"challengers\"");
    tap(&mut game, DOWN);
    shot(&game, "08-challengers");
    tap(&mut game, A);
    shot(&game, "09-lead");
    tap(&mut game, A);
    assert_eq!(game.eval("G.S.screen").unwrap(), "\"battle\"");
    shot(&game, "10-battle");
    tap(&mut game, X);
    shot(&game, "11-switch");
    tap(&mut game, B);
    tap(&mut game, A);
    shot(&game, "12-turn");

    // Mash A until the battle is over one way or the other.
    for i in 0..4000 {
        if game.eval("G.S.screen").unwrap() != "\"battle\"" {
            break;
        }
        tap(&mut game, if i % 7 == 6 { DOWN } else { A });
    }
    shot(&game, "13-after");
    assert_ne!(game.eval("G.S.screen").unwrap(), "\"battle\"");
    assert!(saves.path().join("JS/Gym Climb.json").is_file());
}
