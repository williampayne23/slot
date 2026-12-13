mod common;

use slot_retro::{ButtonMask, RetroCore};
use slot_store::{Core, Platform};

/// A square on a plain ground that RIGHT pushes along.
const GAME: &str = "-- name = Square\n-- game_width = 240\n-- game_height = 160\n\
function _init()\n  X = 20\nend\n\
function _update(dt)\n  if input.held(input.RIGHT) then X = X + 2 end\nend\n\
function _draw()\n  gfx.clear(gfx.COLOR_WHITE)\n  gfx.rect_fill(X, 72, 16, 16, gfx.COLOR_BLACK)\nend\n";

fn dylib() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../vendor")
        .join(slot::core::dylib_name(Core::Usagi))
}

#[test]
fn usagi_resolves_to_its_own_dylib_and_only_runs_usagi_games() {
    assert!(slot::core::dylib_name(Core::Usagi).starts_with("usagi_libretro"));
    assert!(Core::Usagi.runs(Platform::Usagi));
    assert!(!Core::Usagi.runs(Platform::Gba));
    assert!(!Core::Mgba.runs(Platform::Usagi));
    assert!(!Core::Fake08.runs(Platform::Usagi));
    assert_eq!(Core::pair(Platform::Usagi), [Core::Usagi, Core::Usagi]);
}

#[test]
fn a_game_kept_as_a_folder_is_shelved_under_the_folders_name() {
    let root = tempfile::tempdir().unwrap();
    let games = root.path().join("Games/USAGI");
    std::fs::create_dir_all(games.join("My Game")).unwrap();
    std::fs::write(games.join("My Game/main.lua"), GAME).unwrap();
    std::fs::create_dir_all(games.join("notes")).unwrap();
    std::fs::write(games.join("stray.lua"), GAME).unwrap();
    let carts = slot_store::scan(root.path()).unwrap();
    assert_eq!(
        carts.len(),
        1,
        "a folder with no main.lua and a loose script are not games"
    );
    assert_eq!(carts[0].stem, "My Game");
    assert_eq!(carts[0].platform, Platform::Usagi);
    assert_eq!(carts[0].rom, games.join("My Game/main.lua"));
}

#[test]
fn usagi_draws_a_game_the_right_way_up_and_takes_the_dpad() {
    let path = dylib();
    if !path.exists() {
        eprintln!("no Usagi dylib on this host, skipping");
        return;
    }
    let _g = common::core_lock();
    let dir = tempfile::tempdir().unwrap();
    let rom = dir.path().join("main.lua");
    std::fs::write(&rom, GAME).unwrap();
    // Slot opens a core on one thread and loads and runs it on another.
    let mut core = slot_retro::LibretroCore::open(&path).expect("open usagi");
    let core = std::thread::spawn(move || {
        core.load(&rom).expect("load game");
        for _ in 0..10 {
            core.run_frame(ButtonMask::default());
        }
        let lit = core.video_xrgb8888().iter().any(|b| *b > 8);
        assert!(
            lit,
            "the picture reaches a frontend that set up on another thread"
        );
        core
    })
    .join()
    .expect("the game thread");
    drop(core);
    let rom = dir.path().join("main.lua");
    let mut core = slot_retro::LibretroCore::open(&path).expect("open usagi again");
    core.load(&rom).expect("load game again");
    let square = |core: &slot_retro::LibretroCore| {
        let (w, h) = core.video_size();
        let frame = core.video_xrgb8888();
        let dark = |x: u32, y: u32| frame[((y * w + x) * 4) as usize] < 64;
        let xs: Vec<u32> = (0..w).filter(|&x| dark(x, 80)).collect();
        let ys: Vec<u32> = (0..h).filter(|&y| dark(xs[0], y)).collect();
        (xs[0], xs.len(), ys[0], ys.len())
    };
    for _ in 0..10 {
        core.run_frame(ButtonMask::default());
    }
    assert_eq!(square(&core), (20, 16, 72, 16), "a 16 square at 20,72");
    for _ in 0..30 {
        core.run_frame(ButtonMask(ButtonMask::RIGHT));
    }
    assert_eq!(
        square(&core).0,
        80,
        "RIGHT moved it 2 a frame for 30 frames"
    );
}

#[test]
fn usagi_keeps_publishing_frames_on_slots_game_thread() {
    use slot::audio::{AudioSink, StubSink};
    use slot::emu::{CoreState, EmuHandle, Speed};
    use std::time::{Duration, Instant};
    let path = dylib();
    if !path.exists() {
        eprintln!("no Usagi dylib on this host, skipping");
        return;
    }
    let _g = common::core_lock();
    let dir = tempfile::tempdir().unwrap();
    let rom = dir.path().join("main.lua");
    std::fs::write(&rom, GAME).unwrap();
    let core = slot_retro::LibretroCore::open(&path).expect("open usagi");
    let mut sink = StubSink::new();
    sink.open(32_768).expect("the stub refused to open");
    let drain = sink.clone();
    std::thread::spawn(move || loop {
        drain.device_drain();
        std::thread::sleep(Duration::from_millis(2));
    });
    let emu = EmuHandle::spawn(Box::new(core), rom, sink.ring(), None, None);
    emu.set_speed(Speed::Normal);
    let until = Instant::now() + Duration::from_secs(5);
    while emu.state() == CoreState::Loading && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(emu.state(), CoreState::Ready);
    std::thread::sleep(Duration::from_millis(1500));
    let published = emu.published_count();
    assert!(
        published > 40,
        "only {published} frames in a second and a half"
    );
}

fn beep() -> Vec<u8> {
    let rate = 22_050u32;
    let samples: Vec<i16> = (0..rate / 2)
        .map(|i| ((i as f32 * 440.0 * std::f32::consts::TAU / rate as f32).sin() * 12_000.0) as i16)
        .collect();
    let data = samples.len() as u32 * 2;
    let mut wav = Vec::new();
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&rate.to_le_bytes());
    wav.extend_from_slice(&(rate * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data.to_le_bytes());
    for s in samples {
        wav.extend_from_slice(&s.to_le_bytes());
    }
    wav
}

#[test]
fn a_sound_the_game_plays_reaches_the_frontend_in_every_game_started() {
    let path = dylib();
    if !path.exists() {
        eprintln!("no Usagi dylib on this host, skipping");
        return;
    }
    let _g = common::core_lock();
    let dir = tempfile::tempdir().unwrap();
    let rom = dir.path().join("main.lua");
    std::fs::write(
        &rom,
        "-- game_width = 240\n-- game_height = 160\nlocal played = false\nfunction _update(dt)\n  if not played then sfx.play(\"beep\") played = true end\nend\nfunction _draw() gfx.clear(gfx.COLOR_BLACK) end\n",
    )
    .unwrap();
    std::fs::create_dir(dir.path().join("sfx")).unwrap();
    std::fs::write(dir.path().join("sfx/beep.wav"), beep()).unwrap();
    for round in 0..2 {
        let mut core = slot_retro::LibretroCore::open(&path).expect("open usagi");
        core.load(&rom).expect("load game");
        assert_eq!(core.av_info().sample_rate, 48_000.0);
        let mut heard = Vec::new();
        for _ in 0..30 {
            core.run_frame(ButtonMask::default());
            heard.extend(core.take_audio());
            std::thread::sleep(std::time::Duration::from_millis(16));
        }
        assert!(
            heard.len() > 20_000,
            "round {round}: {} samples",
            heard.len()
        );
        assert!(
            heard.iter().any(|s| s.unsigned_abs() > 2_000),
            "round {round}: the beep is in what the frontend was handed"
        );
    }
}

#[test]
fn what_a_game_saves_lands_in_the_frontends_save_folder_and_comes_back() {
    let path = dylib();
    if !path.exists() {
        eprintln!("no Usagi dylib on this host, skipping");
        return;
    }
    let _g = common::core_lock();
    let dir = tempfile::tempdir().unwrap();
    let saves = dir.path().join("Saves");
    let game = dir.path().join("Counter");
    std::fs::create_dir_all(&game).unwrap();
    let rom = game.join("main.lua");
    std::fs::write(
        &rom,
        "-- game_width = 240\n-- game_height = 160\nlocal n = 0\nlocal done = false\nfunction _init()\n  local saved = usagi.load()\n  n = saved and saved.n or 0\nend\nfunction _update(dt)\n  if not done then usagi.save({ n = n + 1 }) done = true end\nend\nfunction _draw()\n  gfx.clear(n > 0 and gfx.COLOR_WHITE or gfx.COLOR_BLACK)\nend\n",
    )
    .unwrap();
    for (round, lit) in [(0, false), (1, true)] {
        let mut core =
            slot_retro::LibretroCore::open_with(&path, dir.path(), &saves).expect("open usagi");
        core.load(&rom).expect("load game");
        for _ in 0..5 {
            core.run_frame(ButtonMask::default());
        }
        assert_eq!(
            core.video_xrgb8888().iter().any(|b| *b > 200),
            lit,
            "round {round}: the game sees its earlier save only the second time"
        );
    }
    let kept: Vec<_> = walk(&saves.join("Usagi"));
    assert!(
        kept.iter().any(|p| p.is_file()),
        "the save is under the frontend's folder: {kept:?}"
    );
}

fn walk(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            out.extend(walk(&p));
        }
        out.push(p);
    }
    out
}

#[test]
fn red_comes_out_red_and_blue_comes_out_blue() {
    let path = dylib();
    if !path.exists() {
        eprintln!("no Usagi dylib on this host, skipping");
        return;
    }
    let _g = common::core_lock();
    for (colour, at) in [("COLOR_RED", 2), ("COLOR_BLUE", 0)] {
        let dir = tempfile::tempdir().unwrap();
        let rom = dir.path().join("main.lua");
        std::fs::write(
            &rom,
            format!("-- game_width = 240\n-- game_height = 160\nfunction _update(dt) end\nfunction _draw() gfx.clear(gfx.{colour}) end\n"),
        )
        .unwrap();
        let mut core = slot_retro::LibretroCore::open(&path).expect("open usagi");
        core.load(&rom).expect("load game");
        for _ in 0..3 {
            core.run_frame(ButtonMask::default());
        }
        // slot keeps a pixel as blue, green, red, spare.
        let px = &core.video_xrgb8888()[..4];
        let other = 2 - at;
        assert!(
            px[at] > 200 && px[other] < 120,
            "{colour} came out as {px:?}"
        );
    }
}

#[test]
fn a_game_that_breaks_still_shows_its_error_on_screen() {
    let path = dylib();
    if !path.exists() {
        eprintln!("no Usagi dylib on this host, skipping");
        return;
    }
    let _g = common::core_lock();
    let dir = tempfile::tempdir().unwrap();
    let rom = dir.path().join("main.lua");
    std::fs::write(
        &rom,
        "-- game_width = 240\n-- game_height = 160\nfunction _update(dt) local t = nil; t.x = 1 end\nfunction _draw() gfx.clear(gfx.COLOR_BLACK) end\n",
    )
    .unwrap();
    let mut core = slot_retro::LibretroCore::open(&path).expect("open usagi");
    core.load(&rom).expect("load game");
    for _ in 0..5 {
        core.run_frame(ButtonMask::default());
    }
    let lit = core
        .video_xrgb8888()
        .chunks_exact(4)
        .filter(|p| p[..3].iter().any(|b| *b > 120))
        .count();
    assert!(
        lit > 50,
        "the error text is drawn over the picture: {lit} lit"
    );
}

#[test]
fn a_usagi_game_is_a_floppy_disk_with_its_name_on_and_not_a_pico8_cart() {
    use slot_store::{Cart, Platform};
    let cart = |platform, stem: &str| Cart {
        platform,
        stem: stem.into(),
        rom: format!("Games/X/{stem}/main.lua").into(),
        label: None,
        code: String::new(),
        shell: None,
        title: String::new(),
        tags: Vec::new(),
    };
    let disk = cart(Platform::Usagi, "Star Catcher");
    assert_eq!(slot_ui::gb_shell_of(&disk), Some(slot_ui::GbShell::Disk));
    assert_eq!(
        slot_ui::gb_shell_of(&cart(Platform::Pico8, "Celeste")),
        Some(slot_ui::GbShell::Pico)
    );
    let face = slot_ui::cart_face(&disk);
    let at = |x: u32, y: u32| {
        let i = ((y * face.w + x) * 4) as usize;
        [
            face.rgba[i],
            face.rgba[i + 1],
            face.rgba[i + 2],
            face.rgba[i + 3],
        ]
    };
    assert_eq!(at(face.w - 8, 20)[3], 0, "the top right corner is cut off");
    let metal = at(100, 60);
    assert!(
        metal[0] > 150 && metal[0].abs_diff(metal[1]) < 12,
        "the shutter stays metal whatever the plastic: {metal:?}"
    );
    let (x, y, w, h) = (
        slot_ui::DISK_LABEL_X,
        slot_ui::DISK_LABEL_Y,
        slot_ui::DISK_LABEL_W,
        slot_ui::DISK_LABEL_H,
    );
    let ink = (y + 24..y + h)
        .flat_map(|yy| (x..x + w).map(move |xx| (xx, yy)))
        .filter(|&(xx, yy)| at(xx, yy)[..3].iter().all(|c| *c < 90))
        .count();
    assert!(
        ink > 300,
        "the name is written on the label: {ink} dark pixels"
    );
    assert_ne!(
        slot_ui::cart_face(&cart(Platform::Usagi, "Critter Chase")).rgba,
        face.rgba
    );
}
