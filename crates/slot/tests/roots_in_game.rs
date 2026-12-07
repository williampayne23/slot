#![cfg(not(feature = "nds"))]

mod common;

use common::{app_playing_in, tmp_root_with_carts};
use slot::app::{App, Phase};
use slot_input::{Action, Btn};
use slot_store::{Core, Platform, StateRing};
use slot_ui::{Draw, QuickRow, TexId};
use tempfile::TempDir;

const CLOCK: usize = 4242;

fn playing(states: usize) -> (TempDir, App) {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    for core in [Core::Mgba, Core::Gpsp] {
        let ring = StateRing::new(d.path(), Platform::Gba, core, "Emerald");
        for _ in 0..states {
            ring.push(&[1; 8], b"png", "2026-10-22_17-30-05").unwrap();
        }
    }
    let mut a = app_playing_in(d.path(), "Emerald");
    assert!(matches!(a.phase(), Phase::Playing { .. }));
    a.set_shelf_clock_face(TexId::from_raw(CLOCK), 60);
    (d, a)
}

fn clock_drawn(a: &App) -> bool {
    let mut out = Vec::new();
    a.draw(&mut out);
    out.iter()
        .any(|d| matches!(d, Draw::Tex { tex, alpha, .. } if *tex == TexId::from_raw(CLOCK) && *alpha > 0.0))
}

fn frames(a: &mut App, ms: u32) {
    for _ in 0..ms / 16 {
        a.update(0.016);
    }
}

fn press(a: &mut App, btn: Btn) {
    a.apply(Action::GbaDown(btn));
    a.apply(Action::GbaUp(btn));
}

#[test]
fn the_game_menu_has_a_screen_page() {
    assert!(QuickRow::PLAY.contains(&QuickRow::Settings));
    assert_eq!(QuickRow::Settings.label(), "Screen");
}

#[test]
fn a_game_with_nothing_saved_still_opens_its_menu_and_its_shader_can_be_turned_off_there() {
    let (_d, mut a) = playing(0);
    assert_eq!(a.screen_effect(), slot_gfx::ScreenEffect::Grid);
    a.apply(Action::QuickMenu);
    frames(&mut a, 200);
    assert_eq!(a.in_game_menu(), Some(QuickRow::Resume));
    assert!(!a.peeking());
    press(&mut a, Btn::Down);
    assert_eq!(a.in_game_menu(), Some(QuickRow::LinkUp));
    press(&mut a, Btn::Down);
    assert_eq!(a.in_game_menu(), Some(QuickRow::Settings));
    press(&mut a, Btn::A);
    assert_eq!(a.in_game_menu(), Some(QuickRow::Shader));
    for _ in 0..6 {
        if a.screen_effect() == slot_gfx::ScreenEffect::None {
            break;
        }
        press(&mut a, Btn::Left);
    }
    assert_eq!(a.screen_effect(), slot_gfx::ScreenEffect::None);
    assert_eq!(
        a.quick_value(QuickRow::Shader),
        Some(slot_ui::QuickValue::Off)
    );
    press(&mut a, Btn::B);
    assert_eq!(a.in_game_menu(), Some(QuickRow::Settings));
    assert!(matches!(a.phase(), Phase::Playing { .. }));
}

#[test]
fn a_menu_with_states_opens() {
    let (_d, mut a) = playing(1);
    a.apply(Action::QuickMenu);
    frames(&mut a, 200);
    assert!(a.in_game_has_choices());
    assert_eq!(a.in_game_menu(), Some(QuickRow::Resume));
    assert!(!a.peeking());
}

#[test]
fn the_menu_draws_the_corners() {
    let (_d, mut a) = playing(0);
    assert!(
        !clock_drawn(&a),
        "the clock is over the game before the tap"
    );
    a.apply(Action::QuickMenu);
    frames(&mut a, 200);
    assert!(clock_drawn(&a), "the menu drew no clock");
}

#[test]
fn link_up_in_the_game_menu_opens_the_same_picker_as_the_shortcut() {
    let (_d, mut a) = playing(0);
    a.apply(Action::GameMenu);
    let by_shortcut = a.game_menu();
    assert!(matches!(by_shortcut, Some(slot::app::GameMenu::Pick(_))));
    press(&mut a, Btn::B);
    assert_eq!(a.game_menu(), None);

    a.apply(Action::QuickMenu);
    frames(&mut a, 200);
    press(&mut a, Btn::Down);
    assert_eq!(a.in_game_menu(), Some(QuickRow::LinkUp));
    press(&mut a, Btn::A);
    assert_eq!(a.in_game_menu(), None);
    assert_eq!(a.game_menu(), by_shortcut);
}

#[test]
fn end_link_is_only_offered_while_linked() {
    let (_d, a) = playing(0);
    assert!(a.in_game_hidden().contains(&QuickRow::EndLink));
    assert!(!a.in_game_hidden().contains(&QuickRow::LinkUp));
}
