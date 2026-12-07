mod common;

use common::{app_booting_at, tmp_root_with_carts, CLOCK_IS_SET};
use slot::app::{App, Manual, Phase, MANUAL_SPREADS};
use slot_input::{Action, Btn};
use slot_store::{write_slot_state, SlotState};
use slot_ui::{Draw, QuickRow, TexId};

fn press(a: &mut App, btn: Btn) {
    a.apply(Action::GbaDown(btn));
    a.apply(Action::GbaUp(btn));
}

fn reading() -> (tempfile::TempDir, App) {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    write_slot_state(
        d.path(),
        &SlotState {
            clock_set: true,
            ..SlotState::default()
        },
    )
    .expect("write slot.state");
    let (mut a, _clock) = app_booting_at(d.path(), CLOCK_IS_SET);
    assert!(matches!(a.phase(), Phase::Shelf), "{:?}", a.phase());
    a.apply(Action::QuickMenu);
    for _ in 0..QuickRow::Manual.position(&a.hidden_rows()) {
        press(&mut a, Btn::Down);
    }
    assert_eq!(a.quick_menu(), Some(QuickRow::Manual));
    press(&mut a, Btn::A);
    (d, a)
}

#[test]
fn the_manual_opens_on_its_cover_from_the_settings_menu() {
    let (_d, a) = reading();
    assert_eq!(a.manual(), Some(Manual::default()));
}

#[test]
fn left_and_right_turn_the_pages_and_stop_at_the_covers() {
    let (_d, mut a) = reading();
    press(&mut a, Btn::Left);
    assert_eq!(a.manual().map(|m| m.spread), Some(0));
    for _ in 0..MANUAL_SPREADS + 2 {
        press(&mut a, Btn::Right);
    }
    assert_eq!(a.manual().map(|m| m.spread), Some(MANUAL_SPREADS - 1));
    press(&mut a, Btn::Left);
    assert_eq!(a.manual().map(|m| m.spread), Some(MANUAL_SPREADS - 2));
}

#[test]
fn a_opens_the_cover_then_zooms_and_b_backs_out_one_step_at_a_time() {
    let (_d, mut a) = reading();
    press(&mut a, Btn::A);
    assert_eq!(a.manual().map(|m| (m.spread, m.zoom)), Some((1, None)));
    press(&mut a, Btn::A);
    assert_eq!(a.manual().and_then(|m| m.zoom), Some((0.0, 0.0)));
    press(&mut a, Btn::Right);
    press(&mut a, Btn::Down);
    let m = a.manual().unwrap();
    assert_eq!(m.spread, 1, "panning turned the page");
    assert_eq!(m.zoom, Some((160.0, 160.0)));
    for _ in 0..20 {
        press(&mut a, Btn::Right);
        press(&mut a, Btn::Down);
    }
    let (x, y) = a.manual().unwrap().zoom.unwrap();
    let c = a.canvas();
    assert_eq!(
        (x, y),
        (1440.0 - c.w, 960.0 - c.h),
        "the pan ran off the page"
    );
    press(&mut a, Btn::B);
    assert_eq!(a.manual().map(|m| (m.spread, m.zoom)), Some((1, None)));
    press(&mut a, Btn::B);
    assert_eq!(a.manual(), None);
    assert_eq!(a.quick_menu(), Some(QuickRow::Manual));
}

#[test]
fn the_page_in_hand_is_drawn_whole_or_at_twice_the_size() {
    let (_d, mut a) = reading();
    let tex = TexId::from_raw(777);
    a.set_manual_face(1, tex);
    press(&mut a, Btn::A);
    let page = |a: &App| {
        let mut out = Vec::new();
        a.draw(&mut out);
        out.iter().find_map(|d| match d {
            Draw::Tex { tex: t, w, h, .. } if *t == tex => Some((*w, *h)),
            _ => None,
        })
    };
    assert_eq!(page(&a), Some((720.0, 480.0)));
    press(&mut a, Btn::A);
    assert_eq!(page(&a), Some((1440.0, 960.0)));
}

#[test]
fn turning_a_page_swings_the_old_leaf_over_for_a_moment_then_rests() {
    let (_d, mut a) = reading();
    for (i, raw) in [(1, 701), (2, 702)] {
        a.set_manual_face(i, TexId::from_raw(raw));
    }
    press(&mut a, Btn::A);
    for _ in 0..40 {
        a.update(0.016);
    }
    assert_eq!(a.manual_turning(), None, "the cover never finished opening");
    press(&mut a, Btn::Right);
    a.update(0.05);
    let (from, u) = a.manual_turning().expect("no turn began");
    assert_eq!(from, 1);
    assert!(u > 0.0 && u < 0.5, "{u}");
    let mut out = Vec::new();
    a.draw(&mut out);
    let leaves = |out: &[Draw], raw| {
        out.iter()
            .filter(|d| match d {
                Draw::Part { tex, .. } | Draw::Quad { tex, .. } => *tex == TexId::from_raw(raw),
                _ => false,
            })
            .count()
    };
    assert_eq!(
        (leaves(&out, 701), leaves(&out, 702)),
        (19, 1),
        "early on the old left page rests, the old right page bends in 18 strips, and the new right page waits beneath"
    );
    for _ in 0..4 {
        a.update(0.059);
    }
    let mut out = Vec::new();
    a.draw(&mut out);
    assert!(
        leaves(&out, 701) > 1 && leaves(&out, 702) > 0,
        "halfway over, the leaf shows neither both faces: {} old, {} new",
        leaves(&out, 701),
        leaves(&out, 702)
    );
    for _ in 0..40 {
        a.update(0.016);
    }
    assert_eq!(a.manual_turning(), None);
    let mut out = Vec::new();
    a.draw(&mut out);
    assert_eq!(leaves(&out, 701) + leaves(&out, 702), 0);
}

#[test]
fn each_turn_makes_a_paper_sound_and_the_cover_has_its_own() {
    use slot::audio::Sfx;
    let (_d, mut a) = reading();
    let _ = a.take_sfx();
    press(&mut a, Btn::A);
    assert_eq!(a.take_sfx(), Some(Sfx::BookOpen));
    press(&mut a, Btn::Right);
    assert_eq!(a.take_sfx(), Some(Sfx::PageTurn));
    press(&mut a, Btn::Right);
    assert_eq!(a.take_sfx(), Some(Sfx::PageTurnAlt));
    press(&mut a, Btn::A);
    assert_eq!(a.take_sfx(), None, "zooming made a sound");
    press(&mut a, Btn::B);
    for _ in 0..3 {
        press(&mut a, Btn::Left);
    }
    assert_eq!(a.take_sfx(), Some(Sfx::BookClose));
    press(&mut a, Btn::Left);
    assert_eq!(a.take_sfx(), None, "bumping the cover made a sound");
}

#[test]
fn the_last_turn_closes_the_booklet_onto_its_back_cover() {
    use slot::audio::Sfx;
    let (_d, mut a) = reading();
    for _ in 0..MANUAL_SPREADS - 2 {
        press(&mut a, Btn::Right);
    }
    let _ = a.take_sfx();
    press(&mut a, Btn::Right);
    assert_eq!(a.manual().map(|m| m.spread), Some(MANUAL_SPREADS - 1));
    assert_eq!(a.take_sfx(), Some(Sfx::BookClose));
    press(&mut a, Btn::Left);
    assert_eq!(a.take_sfx(), Some(Sfx::BookOpen));
}
