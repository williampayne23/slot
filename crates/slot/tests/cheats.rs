mod common;

use common::{app_booting_at, tmp_root_with_carts, CLOCK_IS_SET};
use slot::app::{App, Phase};
use slot_input::{Action, Btn};
use slot_store::{write_slot_state, Core, SlotState};
use slot_ui::QuickRow;

const FILE: &str = r#"cheats = 3
cheat0_desc = "Infinite Money"
cheat0_code = "82025838+423F"
cheat1_desc = "Walk Through Walls"
cheat1_code = "509197D3+542975F4"
cheat2_desc = "Max Stats"
cheat2_code = "32000010+00FF"
"#;

fn card() -> tempfile::TempDir {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    let clocked = SlotState {
        clock_set: true,
        ..SlotState::default()
    };
    write_slot_state(d.path(), &clocked).unwrap();
    let dir = d.path().join("Cheats/GBA");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("emerald.cht"), FILE).unwrap();
    d
}

fn playing(d: &tempfile::TempDir) -> App {
    playing_on(d, Core::Mgba)
}

/// Plays Emerald as the session would, which names the core before it is ready.
fn playing_on(d: &tempfile::TempDir, core: Core) -> App {
    let (mut a, _clock) = app_booting_at(d.path(), CLOCK_IS_SET);
    assert!(matches!(a.phase(), Phase::Shelf), "{:?}", a.phase());
    a.apply(Action::Insert);
    a.set_core(core);
    a.set_snapshot(common::StubSnapshot::boxed());
    a.on_core_ready();
    for _ in 0..180 {
        a.update(1.0 / 60.0);
    }
    assert!(matches!(a.phase(), Phase::Playing { cart } if cart == "Emerald"));
    a
}

fn press(a: &mut App, btn: Btn) {
    a.apply(Action::GbaDown(btn));
    a.apply(Action::GbaUp(btn));
}

fn open_cheats(a: &mut App) {
    a.apply(Action::QuickMenu);
    for _ in 0..10 {
        if a.in_game_menu() == Some(QuickRow::Cheats) {
            break;
        }
        press(a, Btn::Down);
    }
    assert_eq!(a.in_game_menu(), Some(QuickRow::Cheats));
    press(a, Btn::A);
    assert_eq!(a.cheat_menu(), Some(0));
}

fn on(a: &App) -> Vec<&str> {
    a.cheats()
        .filter(|(_, on)| *on)
        .map(|(c, _)| c.name.as_str())
        .collect()
}

#[test]
fn a_games_cheats_are_listed_in_its_menu_and_switching_one_on_reaches_the_core_and_the_card() {
    let d = card();
    let mut a = playing(&d);
    assert_eq!(
        a.take_cheats(),
        None,
        "cheats were set with none switched on"
    );
    assert_eq!(a.cheats().count(), 3);

    open_cheats(&mut a);
    let screen = a.network_screen().expect("the cheat list has no lines");
    let lines: Vec<(&str, Option<&str>)> = screen
        .lines
        .iter()
        .map(|l| (l.label.as_str(), l.value.as_deref()))
        .collect();
    assert_eq!(
        lines,
        [
            ("Infinite Money", Some("Off")),
            ("Walk Through Walls", Some("Off")),
            ("Max Stats", Some("Off"))
        ]
    );
    assert_eq!(a.input_context(), slot_input::Context::Menu);

    press(&mut a, Btn::Up);
    assert_eq!(a.cheat_menu(), Some(2));
    press(&mut a, Btn::A);
    assert_eq!(a.take_cheats(), Some(vec!["32000010+00FF".to_string()]));
    press(&mut a, Btn::Down);
    press(&mut a, Btn::Right);
    assert_eq!(on(&a), ["Infinite Money", "Max Stats"]);
    assert_eq!(
        a.take_cheats(),
        Some(vec![
            "82025838+423F".to_string(),
            "32000010+00FF".to_string()
        ])
    );
    let kept = d.path().join("Cheats/GBA/emerald.on");
    assert_eq!(
        std::fs::read_to_string(&kept).unwrap(),
        "Infinite Money\nMax Stats\n"
    );

    press(&mut a, Btn::A);
    assert_eq!(a.take_cheats(), Some(vec!["32000010+00FF".to_string()]));
    press(&mut a, Btn::B);
    assert_eq!(a.cheat_menu(), None);
    assert_eq!(
        a.in_game_menu(),
        Some(QuickRow::Cheats),
        "B left the menu too"
    );
    assert!(matches!(a.phase(), Phase::Playing { .. }));
}

#[test]
fn cheats_left_on_come_back_on_the_next_time_the_game_is_played() {
    let d = card();
    std::fs::write(
        d.path().join("Cheats/GBA/emerald.on"),
        "Walk Through Walls\nA cheat the file no longer has\n",
    )
    .unwrap();
    let mut a = playing(&d);
    assert_eq!(a.take_cheats(), Some(vec!["509197D3+542975F4".to_string()]));
    assert_eq!(on(&a), ["Walk Through Walls"]);
}

#[test]
fn a_game_with_no_cheat_file_has_no_cheats_row() {
    let d = card();
    std::fs::remove_file(d.path().join("Cheats/GBA/emerald.cht")).unwrap();
    let a = playing(&d);
    assert!(a.in_game_hidden().contains(&QuickRow::Cheats));
}

#[test]
fn gpsp_gets_no_cheats_even_ones_left_on() {
    let d = card();
    std::fs::write(d.path().join("Cheats/GBA/emerald.on"), "Max Stats\n").unwrap();
    let mut a = playing_on(&d, Core::Gpsp);
    assert_eq!(a.core(), Core::Gpsp);
    assert_eq!(a.take_cheats(), None);
    assert!(a.in_game_hidden().contains(&QuickRow::Cheats));
}

#[test]
fn linking_takes_cheats_off_and_hides_the_row() {
    let d = card();
    std::fs::write(d.path().join("Cheats/GBA/emerald.on"), "Max Stats\n").unwrap();
    let mut a = playing(&d);
    assert_eq!(a.take_cheats(), Some(vec!["32000010+00FF".to_string()]));
    assert!(!a.in_game_hidden().contains(&QuickRow::Cheats));
    a.begin_link(1);
    assert_eq!(a.take_cheats(), Some(Vec::new()));
    assert!(a.in_game_hidden().contains(&QuickRow::Cheats));
}
