//! The games a release carries in `System/Games` reach the card's `Games`.

use slot::root::{install_bundled, BUNDLED_STAMP};

fn bundle(root: &std::path::Path, stamp: &str, script: &str) {
    let dir = root.join("System/Games/JS/Gym Climb");
    std::fs::create_dir_all(dir.join("fonts")).unwrap();
    std::fs::write(dir.join("slot.json"), "{}").unwrap();
    std::fs::write(dir.join("main.js"), script).unwrap();
    std::fs::write(dir.join("fonts/a.ttf"), "font").unwrap();
    std::fs::write(dir.join(BUNDLED_STAMP), stamp).unwrap();
}

#[test]
fn a_bundled_game_is_copied_out_once_and_again_when_the_release_changes_it() {
    let card = tempfile::tempdir().unwrap();
    let game = card.path().join("Games/JS/Gym Climb");
    bundle(card.path(), "one", "first");
    install_bundled(card.path());
    assert_eq!(
        std::fs::read_to_string(game.join("main.js")).unwrap(),
        "first"
    );
    assert_eq!(
        std::fs::read_to_string(game.join("fonts/a.ttf")).unwrap(),
        "font"
    );

    // Something newer than this release put there, an update of its own say, is kept.
    std::fs::write(game.join("main.js"), "newer").unwrap();
    install_bundled(card.path());
    assert_eq!(
        std::fs::read_to_string(game.join("main.js")).unwrap(),
        "newer"
    );

    bundle(card.path(), "two", "second");
    install_bundled(card.path());
    assert_eq!(
        std::fs::read_to_string(game.join("main.js")).unwrap(),
        "second"
    );
    assert_eq!(
        std::fs::read_to_string(game.join(BUNDLED_STAMP)).unwrap(),
        "two"
    );
}

#[test]
fn a_card_with_nothing_bundled_is_left_alone() {
    let card = tempfile::tempdir().unwrap();
    install_bundled(card.path());
    assert!(!card.path().join("Games").exists());
}
