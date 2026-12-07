mod common;

use common::{app_booting_at, tmp_root_with_carts, Clock, CLOCK_IS_SET};
use slot::app::{App, Phase};
use slot::screen_time::{ScreenTime, CONF};
use slot_input::{Action, Btn};
use slot_store::{write_slot_state, SlotState};
use slot_ui::{Cap, QuickRow, QuickValue};

/// A card with two games whose clock is set, on a Wednesday, with screen time as `conf` has it.
fn card(conf: &str) -> tempfile::TempDir {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    let clocked = SlotState {
        clock_set: true,
        ..SlotState::default()
    };
    write_slot_state(d.path(), &clocked).unwrap();
    if !conf.is_empty() {
        std::fs::create_dir_all(d.path().join("Config")).unwrap();
        std::fs::write(d.path().join(CONF), conf).unwrap();
    }
    d
}

fn boot(d: &tempfile::TempDir) -> (App, Clock) {
    let (a, clock) = app_booting_at(d.path(), CLOCK_IS_SET);
    assert!(matches!(a.phase(), Phase::Shelf), "{:?}", a.phase());
    (a, clock)
}

fn run(a: &mut App, secs: u32) {
    for _ in 0..secs * 4 {
        a.update(0.25);
    }
}

fn play(a: &mut App) {
    a.apply(Action::Insert);
    a.set_snapshot(common::StubSnapshot::boxed());
    a.on_core_ready();
    run(a, 3);
    assert!(
        matches!(a.phase(), Phase::Playing { .. }),
        "{:?}",
        a.phase()
    );
}

fn press(a: &mut App, btn: Btn) {
    a.apply(Action::GbaDown(btn));
    a.apply(Action::GbaUp(btn));
}

/// Types `digits` on the number pad and presses Start.
fn type_pin(a: &mut App, digits: &str) {
    for digit in digits.chars() {
        let want = Cap::Char((digit.to_digit(10).unwrap() as usize + 9) % 10);
        for _ in 0..12 {
            let kb = a.keyboard().expect("no keyboard is open");
            let rows = kb.rows();
            let (row, col) = (kb.row(), kb.col());
            if rows[row][col] == want {
                break;
            }
            let to = rows.iter().position(|r| r.contains(&want)).unwrap();
            let at = rows[to].iter().position(|c| *c == want).unwrap();
            let step = match (row.cmp(&to), col.cmp(&at)) {
                (std::cmp::Ordering::Less, _) => Btn::Down,
                (std::cmp::Ordering::Greater, _) => Btn::Up,
                (_, std::cmp::Ordering::Less) => Btn::Right,
                _ => Btn::Left,
            };
            press(a, step);
        }
        press(a, Btn::A);
    }
    press(a, Btn::Start);
}

fn open_general_row(a: &mut App, row: QuickRow) {
    a.apply(Action::QuickMenu);
    for want in [row.parent().expect("a row on a page"), row] {
        for _ in 0..QuickRow::ALL.len() {
            if matches!(a.phase(), Phase::QuickMenu { row: at } if *at == want) {
                break;
            }
            press(a, Btn::Down);
        }
        if want != row {
            press(a, Btn::A);
        }
    }
    assert!(
        matches!(a.phase(), Phase::QuickMenu { row: at } if *at == row),
        "{:?}",
        a.phase()
    );
    press(a, Btn::A);
}

const LIMITED: &str = "on = true\npin = 4071\nweekday = 15\nweekend = 30\n";

#[test]
fn only_play_counts_and_when_the_day_runs_out_the_game_is_put_away_and_stays_away() {
    let d = card(LIMITED);
    let (mut a, clock) = boot(&d);
    run(&mut a, 120);
    assert_eq!(a.screen_time().used_secs(), 0, "the shelf counted as play");
    assert_eq!(a.time_left_words().as_deref(), Some("15 min"));

    play(&mut a);
    run(&mut a, 60);
    let used = a.screen_time().used_secs();
    assert!((58..=64).contains(&used), "{used}");
    a.apply(Action::GameMenu);
    assert!(a.game_menu_open(), "{:?}", a.phase());
    run(&mut a, 60);
    assert_eq!(
        a.screen_time().used_secs(),
        used,
        "the menu counted as play"
    );
    press(&mut a, Btn::B);
    assert!(!a.game_menu_open());

    run(&mut a, 14 * 60);
    assert!(a.screen_time().spent());
    assert!(a.times_up());
    assert!(
        matches!(a.phase(), Phase::Playing { .. }),
        "{:?}",
        a.phase()
    );
    assert_eq!(a.input_context(), slot_input::Context::Menu);
    press(&mut a, Btn::A);
    run(&mut a, 5);
    assert!(!a.times_up());
    assert!(matches!(a.phase(), Phase::Shelf), "{:?}", a.phase());
    assert_eq!(a.time_left_words().as_deref(), Some("Time's up"));
    assert!(
        ScreenTime::load(d.path()).spent(),
        "today's count was not kept"
    );

    a.apply(Action::Insert);
    run(&mut a, 3);
    assert!(matches!(a.phase(), Phase::Shelf), "{:?}", a.phase());

    clock.advance(86_400);
    run(&mut a, 1);
    assert_eq!(a.time_left_words().as_deref(), Some("15 min"));
    play(&mut a);
}

#[test]
fn left_alone_the_card_puts_the_game_away_by_itself() {
    let d = card(LIMITED);
    let (mut a, _clock) = boot(&d);
    play(&mut a);
    run(&mut a, 15 * 60);
    assert!(a.times_up());
    run(&mut a, 15);
    assert!(!a.times_up());
    assert!(matches!(a.phase(), Phase::Shelf), "{:?}", a.phase());
}

#[test]
fn a_grown_up_with_the_pin_gives_more_time_and_the_game_carries_on() {
    let d = card(LIMITED);
    let (mut a, _clock) = boot(&d);
    play(&mut a);
    run(&mut a, 15 * 60);
    assert!(a.times_up());

    press(&mut a, Btn::X);
    assert!(a.keyboard().is_some_and(|k| k.is_secret()));
    run(&mut a, 30);
    assert!(
        a.times_up(),
        "the card gave up while the PIN was being typed"
    );
    type_pin(&mut a, "1234");
    let kb = a.keyboard().expect("a wrong PIN closed the keyboard");
    assert_eq!((kb.subtitle(), kb.text().as_str()), (Some("Wrong PIN"), ""));
    assert!(!a.giving_more_time());

    type_pin(&mut a, "4071");
    assert!(a.keyboard().is_none());
    assert!(a.giving_more_time());
    press(&mut a, Btn::Right);
    assert_eq!(a.more_pick(), 1);
    press(&mut a, Btn::A);
    assert!(!a.times_up());
    assert!(
        matches!(a.phase(), Phase::Playing { .. }),
        "{:?}",
        a.phase()
    );
    assert_eq!(a.screen_time().remaining(), Some(30 * 60));
    run(&mut a, 60);
    assert!(
        matches!(a.phase(), Phase::Playing { .. }),
        "{:?}",
        a.phase()
    );
    assert_eq!(ScreenTime::load(d.path()).remaining(), Some(29 * 60));
}

#[test]
fn backing_out_of_the_pin_or_of_more_time_returns_to_the_card() {
    let d = card(LIMITED);
    let (mut a, _clock) = boot(&d);
    play(&mut a);
    run(&mut a, 15 * 60);
    press(&mut a, Btn::X);
    run(&mut a, 30);
    press(&mut a, Btn::Y);
    assert!(a.keyboard().is_none());
    run(&mut a, 5);
    assert!(a.times_up(), "cancelling the PIN ejected at once");

    press(&mut a, Btn::X);
    type_pin(&mut a, "4071");
    press(&mut a, Btn::B);
    assert!(a.times_up() && !a.giving_more_time());
    press(&mut a, Btn::A);
    run(&mut a, 5);
    assert!(matches!(a.phase(), Phase::Shelf), "{:?}", a.phase());
}

#[test]
fn screen_time_is_set_up_behind_a_pin_chosen_twice() {
    let d = card("");
    let (mut a, _clock) = boot(&d);
    assert_eq!(a.time_left_words(), None);
    open_general_row(&mut a, QuickRow::ScreenTime);
    assert_eq!(a.keyboard().map(|k| k.title()), Some("Choose a PIN"));
    type_pin(&mut a, "12");
    assert_eq!(
        a.keyboard().and_then(|k| k.subtitle()),
        Some("A PIN is 4 digits")
    );
    type_pin(&mut a, "123456");
    assert_eq!(a.keyboard().map(|k| k.title()), Some("Enter it again"));
    type_pin(&mut a, "9999");
    let kb = a.keyboard().unwrap();
    assert_eq!(
        (kb.title(), kb.subtitle()),
        ("Choose a PIN", Some("Those did not match"))
    );
    type_pin(&mut a, "2580");
    type_pin(&mut a, "2580");
    assert!(a.keyboard().is_none());
    assert!(matches!(
        a.phase(),
        Phase::QuickMenu {
            row: QuickRow::StOn
        }
    ));
    assert!(a.hidden_rows().contains(&QuickRow::StMore));

    assert_eq!(a.quick_value(QuickRow::StOn), Some(QuickValue::Off));
    press(&mut a, Btn::Right);
    assert_eq!(a.quick_value(QuickRow::StOn), Some(QuickValue::On));
    assert!(!a.hidden_rows().contains(&QuickRow::StMore));
    press(&mut a, Btn::Down);
    assert_eq!(
        a.quick_value(QuickRow::StSchoolDays),
        Some(QuickValue::Hour1)
    );
    press(&mut a, Btn::Left);
    press(&mut a, Btn::Left);
    press(&mut a, Btn::Down);
    press(&mut a, Btn::Right);
    assert_eq!(a.quick_value(QuickRow::StWeekends), Some(QuickValue::Hour3));

    let kept = ScreenTime::load(d.path());
    assert!(kept.on && kept.pin_is("2580"));
    assert_eq!((kept.weekday, kept.weekend), (Some(30), Some(180)));
    assert_eq!(a.time_left_words().as_deref(), Some("30 min"));

    press(&mut a, Btn::Down);
    assert!(matches!(
        a.phase(),
        Phase::QuickMenu {
            row: QuickRow::StMore
        }
    ));
    press(&mut a, Btn::Right);
    press(&mut a, Btn::A);
    assert_eq!(a.time_left_words().as_deref(), Some("1 h 00"));
}

#[test]
fn the_page_and_the_clock_ask_for_the_pin_while_screen_time_is_on() {
    let d = card(LIMITED);
    let (mut a, _clock) = boot(&d);
    open_general_row(&mut a, QuickRow::DateTime);
    assert_eq!(a.keyboard().map(|k| k.title()), Some("Enter PIN"));
    type_pin(&mut a, "0000");
    assert!(
        matches!(a.phase(), Phase::QuickMenu { .. }),
        "{:?}",
        a.phase()
    );
    type_pin(&mut a, "4071");
    assert!(
        matches!(a.phase(), Phase::SetClock { .. }),
        "{:?}",
        a.phase()
    );

    let d = card(LIMITED);
    let (mut a, _clock) = boot(&d);
    open_general_row(&mut a, QuickRow::ScreenTime);
    type_pin(&mut a, "4071");
    assert!(matches!(
        a.phase(),
        Phase::QuickMenu {
            row: QuickRow::StOn
        }
    ));

    let d = card("on = false\npin = 4071\n");
    let (mut a, _clock) = boot(&d);
    open_general_row(&mut a, QuickRow::DateTime);
    assert!(
        matches!(a.phase(), Phase::SetClock { .. }),
        "{:?}",
        a.phase()
    );
}

fn left_by_play(root: &std::path::Path) {
    for sub in [
        "Saves/GBA",
        "States/GBA",
        "Collections",
        "Screenshots",
        "Guides/GBA",
        "Cheats/GBA",
    ] {
        std::fs::create_dir_all(root.join(sub)).unwrap();
    }
    std::fs::write(root.join("Saves/GBA/Emerald.sav"), b"save").unwrap();
    std::fs::write(root.join("States/GBA/Emerald.state"), b"state").unwrap();
    std::fs::write(root.join("Guides/GBA/Emerald.txt"), b"guide").unwrap();
    std::fs::write(root.join("Cheats/GBA/Emerald.cht"), b"cheats").unwrap();
}

#[test]
fn erasing_play_data_asks_first_and_wipes_on_the_next_start() {
    let d = card("");
    left_by_play(d.path());
    let mark = d.path().join(slot::root::ERASE_MARK);
    let (mut a, _clock) = boot(&d);
    open_general_row(&mut a, QuickRow::EraseData);
    assert!(a.reset_prompt(), "no question was asked");
    press(&mut a, Btn::B);
    assert!(!a.reset_prompt() && !mark.exists(), "B did not back out");
    press(&mut a, Btn::A);
    assert!(a.reset_prompt());
    let restarted = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        press(&mut a, Btn::A);
    }));
    assert!(restarted.is_err(), "slot did not ask the device to restart");
    assert!(mark.exists(), "nothing was left for the next start");
    assert!(d.path().join("Saves/GBA/Emerald.sav").exists());

    slot::root::ensure(d.path());
    assert!(!mark.exists());
    for gone in [
        "Saves/GBA/Emerald.sav",
        "States/GBA/Emerald.state",
        "Config/slot.state",
    ] {
        assert!(!d.path().join(gone).exists(), "{gone} survived");
    }
    assert!(!d.path().join("Collections").exists());
    for kept in [
        "Games/GBA/Emerald.gba",
        "Guides/GBA/Emerald.txt",
        "Cheats/GBA/Emerald.cht",
    ] {
        assert!(d.path().join(kept).exists(), "{kept} was lost");
    }
}

#[test]
fn erasing_play_data_wants_the_pin_while_screen_time_is_on() {
    let d = card("on = true\npin = 1234\nweekday = 60\nweekend = 120\n");
    let (mut a, _clock) = boot(&d);
    open_general_row(&mut a, QuickRow::EraseData);
    assert!(a.keyboard().is_some(), "no PIN was asked for");
    assert!(!a.reset_prompt());
    type_pin(&mut a, "1111");
    assert!(!a.reset_prompt(), "a wrong PIN got through");
    type_pin(&mut a, "1234");
    assert!(a.reset_prompt(), "the right PIN did not ask the question");
    assert!(!d.path().join(slot::root::ERASE_MARK).exists());
}
