mod common;

use common::{app_booting_at, tmp_root_with_carts, CLOCK_IS_SET};
use slot::app::Phase;
use slot::cart_store::Change;
use slot_input::{Action, Btn};
use slot_store::{write_slot_state, Platform, SlotState};

#[test]
fn a_cart_got_from_the_store_arrives_as_a_gift_once_the_store_is_ejected() {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    let clocked = SlotState {
        clock_set: true,
        ..SlotState::default()
    };
    write_slot_state(d.path(), &clocked).unwrap();
    let (mut a, _clock) = app_booting_at(d.path(), CLOCK_IS_SET);
    assert!(matches!(a.phase(), Phase::Shelf), "{:?}", a.phase());

    a.apply(Action::Insert);
    std::fs::create_dir_all(d.path().join("Games/PICO8")).unwrap();
    std::fs::write(d.path().join("Games/PICO8/Bounce.p8"), "pico-8 cartridge\n").unwrap();
    a.store_inbox().lock().unwrap().push(Change {
        carts: slot_store::scan(d.path()).unwrap(),
        arrived: Some("Bounce".into()),
    });
    for _ in 0..120 {
        a.update(1.0 / 60.0);
    }
    assert!(!d.path().join(slot::romm::GIFTS).exists());
    assert!(!a.carts().any(|c| c.stem == "Bounce"));

    a.apply(Action::Eject);
    for _ in 0..600 {
        a.update(1.0 / 60.0);
    }
    assert!(slot::romm::Gifts::load(d.path()).holds(Platform::Pico8, "Bounce"));
    assert!(a
        .carts()
        .any(|c| c.stem == "Bounce" && c.platform == Platform::Pico8));
}

#[test]
fn a_cart_the_store_removed_leaves_the_shelf_and_takes_its_gift_wrap_with_it() {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    let clocked = SlotState {
        clock_set: true,
        ..SlotState::default()
    };
    write_slot_state(d.path(), &clocked).unwrap();
    std::fs::create_dir_all(d.path().join("Games/PICO8")).unwrap();
    let rom = d.path().join("Games/PICO8/Bounce.p8");
    std::fs::write(&rom, "pico-8 cartridge\n").unwrap();
    let (mut a, _clock) = app_booting_at(d.path(), CLOCK_IS_SET);
    assert!(a.carts().any(|c| c.stem == "Bounce"));

    let got = slot_store::scan(d.path()).unwrap();
    std::fs::remove_file(&rom).unwrap();
    let inbox = a.store_inbox();
    inbox.lock().unwrap().extend([
        Change {
            carts: got,
            arrived: Some("Bounce".into()),
        },
        Change {
            carts: slot_store::scan(d.path()).unwrap(),
            arrived: None,
        },
    ]);
    for _ in 0..120 {
        a.update(1.0 / 60.0);
    }
    assert!(!a.carts().any(|c| c.stem == "Bounce"));
    assert!(!slot::romm::Gifts::load(d.path()).holds(Platform::Pico8, "Bounce"));
    assert!(matches!(a.phase(), Phase::Shelf), "{:?}", a.phase());
}

fn heading(a: &slot::app::App) -> Option<String> {
    a.edit_heading().map(|(words, _)| words)
}

#[test]
fn holding_x_on_a_cart_asks_first_and_only_a_deletes_it_keeping_its_save() {
    let d = tmp_root_with_carts(&["Emerald", "Fusion", "Zero"]);
    let clocked = SlotState {
        clock_set: true,
        ..SlotState::default()
    };
    write_slot_state(d.path(), &clocked).unwrap();
    let (mut a, _clock) = app_booting_at(d.path(), CLOCK_IS_SET);
    assert!(matches!(a.phase(), Phase::Shelf), "{:?}", a.phase());
    common::through(&mut a, Btn::R1);
    let stems: Vec<String> = a.shelf_stems().iter().map(|s| s.to_string()).collect();
    let stem = stems[0].clone();
    let rom = d.path().join(format!("Games/GBA/{stem}.gba"));
    let save = d.path().join(format!("Saves/GBA/{stem}.sav"));
    std::fs::create_dir_all(save.parent().unwrap()).unwrap();
    std::fs::write(&save, b"progress").unwrap();

    common::through(&mut a, Btn::X);
    assert_eq!(heading(&a), None, "a tap of X asked to delete");

    common::hold(&mut a, Btn::X, slot_input::LIFT_HOLD_MS);
    assert_eq!(
        heading(&a).as_deref(),
        Some("Delete this game? Saves stay.")
    );
    common::through(&mut a, Btn::B);
    assert_eq!(heading(&a), None);
    assert!(rom.exists(), "B deleted the game");
    for _ in 0..120 {
        a.update(1.0 / 60.0);
    }
    assert_eq!(
        a.carts().count(),
        3,
        "keeping the game took it off the shelf"
    );

    common::hold(&mut a, Btn::X, slot_input::LIFT_HOLD_MS);
    common::through(&mut a, Btn::A);
    assert_eq!(heading(&a), None);
    assert!(!rom.exists());
    assert!(save.exists());
    assert!(
        a.carts().any(|c| c.stem == stem),
        "the cart left the shelf before it could float away"
    );
    for _ in 0..120 {
        a.update(1.0 / 60.0);
    }
    assert!(!a.carts().any(|c| c.stem == stem));
    assert_eq!(a.carts().count(), 2, "another game went too");
    assert_eq!(
        a.shelf_stems()[0],
        stems[1],
        "the next cart did not step forward"
    );
    assert!(matches!(a.phase(), Phase::Shelf), "{:?}", a.phase());
}
