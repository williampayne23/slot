//! The cart store: a cart on the PICO-8 shelf that, once inserted, browses a catalog of carts
//! hosted as one JSON file and puts the ones you pick on the card.
//!
//! The catalog's address is the `catalog=` line of `Config/store.conf`. While that line is there
//! slot keeps `Games/PICO8/Store.p8` on the card; that cart is the way in, and slot plays it with
//! the browser in [`core`] rather than with a PICO-8 core.

pub mod catalog;
pub mod core;
pub mod jobs;
pub mod paint;

use std::io::Read;
use std::path::Path;
use std::sync::{Arc, Mutex};

use slot_store::{Cart, Platform};

pub use self::core::StoreCore;

pub const STORE_CONF: &str = "Config/store.conf";
pub const STORE_CART: &str = "Store.p8";
const MARK: &str = "-- slot:store";

/// Something the store did to the card: the card's games as they stand after it, and the cart
/// that arrived when it was a cart being got rather than one being removed.
#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    pub carts: Vec<Cart>,
    pub arrived: Option<String>,
}

/// Where the store leaves what it changed for the app to pick up once the store is ejected.
pub type Inbox = Arc<Mutex<Vec<Change>>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fail {
    NoCatalog,
    Offline,
    Bad,
    Checksum,
    Card,
}

impl Fail {
    pub fn words(self) -> &'static str {
        match self {
            Fail::NoCatalog => "no catalog in store.conf",
            Fail::Offline => "can't reach the store",
            Fail::Bad => "the store sent nonsense",
            Fail::Checksum => "download didn't match",
            Fail::Card => "couldn't save to the card",
        }
    }
}

pub fn catalog_url(root: &Path) -> Option<String> {
    let text = std::fs::read_to_string(root.join(STORE_CONF)).ok()?;
    text.lines()
        .filter_map(|line| line.split_once('='))
        .find(|(key, _)| key.trim() == "catalog")
        .map(|(_, value)| value.trim().to_string())
        .filter(|url| !url.is_empty())
}

/// Where the Store cart looks when store.conf does not name a catalog of its own.
pub const DEFAULT_CATALOG: &str =
    "https://raw.githubusercontent.com/williampayne23/slot/store/catalog.json";

/// The catalog the Store cart opens: store.conf's, or this fork's own when the card names none.
pub fn store_url(root: &Path) -> String {
    catalog_url(root).unwrap_or_else(|| DEFAULT_CATALOG.to_string())
}

pub fn is_store_cart(rom: &Path) -> bool {
    let mut head = [0u8; 256];
    let Ok(mut file) = std::fs::File::open(rom) else {
        return false;
    };
    let n = file.read(&mut head).unwrap_or(0);
    String::from_utf8_lossy(&head[..n])
        .lines()
        .any(|line| line.trim_end() == MARK)
}

/// The store's own cart: a PICO-8 text cart whose label is the shop front, marked so slot knows
/// to open the store instead of running it.
pub fn cart_text() -> String {
    let mut text = String::from("pico-8 cartridge // http://www.pico-8.com\nversion 41\n__lua__\n");
    text.push_str(MARK);
    text.push_str("\nfunction _draw() cls(1) print(\"open me in slot\",34,61,7) end\n__label__\n");
    let front = paint::shop_front();
    for row in front.rows() {
        text.extend(
            row.iter()
                .map(|c| char::from_digit(u32::from(*c), 32).unwrap_or('0')),
        );
        text.push('\n');
    }
    text
}

/// Keeps the store's cart on the card while a catalog is set.
pub fn ensure_cart(root: &Path) {
    if catalog_url(root).is_none() {
        return;
    }
    let dir = root.join("Games").join(Platform::Pico8.dir_name());
    let cart = dir.join(STORE_CART);
    if cart.exists() || std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    if let Err(e) = slot_store::atomic_write(&cart, cart_text().as_bytes()) {
        eprintln!("slot: store: could not write {}: {e}", cart.display());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_catalog_address_is_the_catalog_line_of_store_conf() {
        let root = tempfile::tempdir().unwrap();
        assert_eq!(catalog_url(root.path()), None);
        std::fs::create_dir_all(root.path().join("Config")).unwrap();
        std::fs::write(
            root.path().join(STORE_CONF),
            "# mine\ncatalog = https://a.b/c.json\n",
        )
        .unwrap();
        assert_eq!(
            catalog_url(root.path()).as_deref(),
            Some("https://a.b/c.json")
        );
        std::fs::write(root.path().join(STORE_CONF), "catalog=\n").unwrap();
        assert_eq!(catalog_url(root.path()), None);
    }

    #[test]
    fn a_card_with_no_catalog_of_its_own_opens_this_forks_store() {
        let root = tempfile::tempdir().unwrap();
        assert_eq!(store_url(root.path()), DEFAULT_CATALOG);
        std::fs::create_dir_all(root.path().join("Config")).unwrap();
        std::fs::write(root.path().join(STORE_CONF), "catalog=http://x/y.json\n").unwrap();
        assert_eq!(store_url(root.path()), "http://x/y.json");
    }

    #[test]
    fn the_store_cart_appears_only_once_a_catalog_is_set() {
        let root = tempfile::tempdir().unwrap();
        let cart = root.path().join("Games/PICO8").join(STORE_CART);
        ensure_cart(root.path());
        assert!(!cart.exists());
        std::fs::create_dir_all(root.path().join("Config")).unwrap();
        std::fs::write(root.path().join(STORE_CONF), "catalog=http://x/y.json\n").unwrap();
        ensure_cart(root.path());
        assert!(is_store_cart(&cart));
    }

    #[test]
    fn the_store_cart_carries_a_label_and_ordinary_carts_are_not_the_store() {
        let text = cart_text();
        assert!(slot_store::pico8::text_label(&text).is_some());
        let root = tempfile::tempdir().unwrap();
        let other = root.path().join("game.p8");
        std::fs::write(&other, "pico-8 cartridge\n__lua__\nprint(1)\n").unwrap();
        assert!(!is_store_cart(&other));
        assert!(!is_store_cart(&root.path().join("missing.p8")));
    }
}
