//! The store's errands, run off the emulation thread: fetching the catalog, fetching a cart to
//! show its label, and putting a cart on the card.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::Duration;

use sha2::{Digest, Sha256};
use slot_store::{pico8, Platform};

use super::catalog::{self, Catalog, Entry};
use super::{Change, Fail, Inbox};

const TIMEOUT: Duration = Duration::from_secs(30);
const CATALOG_LIMIT: usize = 4 * 1024 * 1024;
const CART_LIMIT: usize = 1024 * 1024;

pub type Fetch = dyn Fn(&str) -> Result<Vec<u8>, Fail> + Send;

#[derive(Clone, Debug, PartialEq)]
pub enum Ask {
    Open,
    Peek(usize),
    Get(usize),
    Remove(usize),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Tell {
    /// The catalog, and for each of its carts whether it is already on the card.
    Opened(Result<(Catalog, Vec<bool>), Fail>),
    /// A cart's label as 128x128 PICO-8 colours, when it has one.
    Peeked(usize, Result<Option<Vec<u8>>, Fail>),
    Got(usize, Result<(), Fail>),
    Removed(usize, Result<(), Fail>),
}

pub fn http_fetch(url: &str) -> Result<Vec<u8>, Fail> {
    crate::update::fetch(url, TIMEOUT, &mut |_| {}).map_err(|_| Fail::Offline)
}

pub fn spawn(
    root: PathBuf,
    url: Option<String>,
    fetch: Box<Fetch>,
    inbox: Inbox,
) -> (Sender<Ask>, Receiver<Tell>) {
    let (ask_tx, ask_rx) = channel::<Ask>();
    let (tell_tx, tell_rx) = channel::<Tell>();
    let run = move || {
        let mut clerk = Clerk {
            root,
            url,
            fetch,
            inbox,
            catalog: Catalog::default(),
            fetched: HashMap::new(),
        };
        while let Ok(ask) = ask_rx.recv() {
            if tell_tx.send(clerk.answer(ask)).is_err() {
                return;
            }
        }
    };
    if std::thread::Builder::new()
        .name("slot-store".into())
        .spawn(run)
        .is_err()
    {
        eprintln!("slot: store: could not start");
    }
    (ask_tx, tell_rx)
}

struct Clerk {
    root: PathBuf,
    url: Option<String>,
    fetch: Box<Fetch>,
    inbox: Inbox,
    catalog: Catalog,
    fetched: HashMap<usize, Vec<u8>>,
}

impl Clerk {
    fn answer(&mut self, ask: Ask) -> Tell {
        match ask {
            Ask::Open => Tell::Opened(self.open()),
            Ask::Peek(i) => {
                Tell::Peeked(i, self.cart(i).map(|(entry, bytes)| label(&entry, &bytes)))
            }
            Ask::Get(i) => Tell::Got(i, self.get(i)),
            Ask::Remove(i) => Tell::Removed(i, self.remove(i)),
        }
    }

    fn games(&self) -> PathBuf {
        self.root.join("Games").join(Platform::Pico8.dir_name())
    }

    fn open(&mut self) -> Result<(Catalog, Vec<bool>), Fail> {
        let url = self.url.clone().ok_or(Fail::NoCatalog)?;
        let body = (self.fetch)(&url)?;
        if body.len() > CATALOG_LIMIT {
            return Err(Fail::Bad);
        }
        self.catalog = catalog::parse(&String::from_utf8_lossy(&body), &url)?;
        self.fetched.clear();
        let games = self.games();
        let have = self
            .catalog
            .carts
            .iter()
            .map(|c| on_card(&games, &c.file))
            .collect();
        Ok((self.catalog.clone(), have))
    }

    fn cart(&mut self, i: usize) -> Result<(Entry, Vec<u8>), Fail> {
        let entry = self.catalog.carts.get(i).cloned().ok_or(Fail::Bad)?;
        if let Some(bytes) = self.fetched.get(&i) {
            return Ok((entry, bytes.clone()));
        }
        let bytes = (self.fetch)(&entry.url)?;
        if bytes.is_empty() || bytes.len() > CART_LIMIT {
            return Err(Fail::Bad);
        }
        if entry
            .sha256
            .is_some_and(|want| want != <[u8; 32]>::from(Sha256::digest(&bytes)))
        {
            return Err(Fail::Checksum);
        }
        self.fetched.insert(i, bytes.clone());
        Ok((entry, bytes))
    }

    fn get(&mut self, i: usize) -> Result<(), Fail> {
        let (entry, bytes) = self.cart(i)?;
        let games = self.games();
        std::fs::create_dir_all(&games).map_err(|_| Fail::Card)?;
        let rom = games.join(&entry.file);
        if !on_card(&games, &entry.file) {
            slot_store::atomic_write(&rom, &bytes).map_err(|_| Fail::Card)?;
        }
        let carts = slot_store::scan(&self.root).map_err(|_| Fail::Card)?;
        let arrived = carts.iter().find(|c| c.rom == rom).map(|c| c.stem.clone());
        eprintln!("slot: store: {} is on the card", entry.file);
        self.tell_app(Change { carts, arrived });
        Ok(())
    }

    /// Takes a cart and its label off the card. Its saves stay, in case it comes back.
    fn remove(&mut self, i: usize) -> Result<(), Fail> {
        let entry = self.catalog.carts.get(i).cloned().ok_or(Fail::Bad)?;
        let games = self.games();
        let before = slot_store::scan(&self.root).map_err(|_| Fail::Card)?;
        let held: Vec<_> = before
            .iter()
            .filter(|c| c.rom.parent() == Some(games.as_path()))
            .filter(|c| {
                c.rom
                    .file_name()
                    .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case(&entry.file))
            })
            .collect();
        for cart in held {
            std::fs::remove_file(&cart.rom).map_err(|_| Fail::Card)?;
            let label = format!("{}.png", cart.stem);
            let _ = std::fs::remove_file(
                self.root
                    .join("Labels")
                    .join(Platform::Pico8.dir_name())
                    .join(label),
            );
        }
        let carts = slot_store::scan(&self.root).map_err(|_| Fail::Card)?;
        eprintln!("slot: store: {} is off the card", entry.file);
        self.tell_app(Change {
            carts,
            arrived: None,
        });
        Ok(())
    }

    fn tell_app(&self, change: Change) {
        if let Ok(mut inbox) = self.inbox.lock() {
            inbox.push(change);
        }
    }
}

fn on_card(games: &Path, file: &str) -> bool {
    std::fs::read_dir(games).is_ok_and(|entries| {
        entries
            .flatten()
            .any(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(file))
    })
}

fn label(entry: &Entry, bytes: &[u8]) -> Option<Vec<u8>> {
    let rgba = match pico8::is_png_cart(Path::new(&entry.file)) {
        true => pico8::png_label(bytes),
        false => pico8::text_label(&String::from_utf8_lossy(bytes)),
    }?;
    Some(
        rgba.chunks_exact(4)
            .map(|p| nearest([p[0], p[1], p[2]]))
            .collect(),
    )
}

fn nearest(rgb: [u8; 3]) -> u8 {
    let far = |c: &[u8; 3]| -> i32 {
        (0..3)
            .map(|i| (i32::from(c[i]) - i32::from(rgb[i])).pow(2))
            .sum()
    };
    (0..pico8::PALETTE.len())
        .min_by_key(|i| far(&pico8::PALETTE[*i]))
        .unwrap_or(0) as u8
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    pub const CATALOG: &str = "http://store.test/catalog.json";

    pub fn text_cart(colour: char) -> Vec<u8> {
        let row: String = std::iter::repeat_n(colour, 128).collect();
        let mut cart = String::from(
            "pico-8 cartridge // http://www.pico-8.com\nversion 41\n__lua__\n__label__\n",
        );
        for _ in 0..128 {
            cart.push_str(&row);
            cart.push('\n');
        }
        cart.into_bytes()
    }

    /// A store with two carts: `one.p8` with a label, and `two.p8` whose checksum is wrong.
    pub fn shop() -> Box<Fetch> {
        Box::new(|url: &str| match url {
            CATALOG => {
                let sha: String = Sha256::digest(text_cart('8'))
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect();
                Ok(format!(
                    r#"{{"name":"Test shop","carts":[
                        {{"name":"One","author":"me","url":"one.p8","sha256":"{sha}"}},
                        {{"name":"Two","url":"two.p8","sha256":"{}"}}]}}"#,
                    "00".repeat(32)
                )
                .into_bytes())
            }
            "http://store.test/one.p8" => Ok(text_cart('8')),
            "http://store.test/two.p8" => Ok(text_cart('3')),
            _ => Err(Fail::Offline),
        })
    }

    fn clerk(root: &Path, url: Option<&str>) -> (Sender<Ask>, Receiver<Tell>, Inbox) {
        let inbox: Inbox = Arc::new(Mutex::new(Vec::new()));
        let (ask, tell) = spawn(
            root.to_path_buf(),
            url.map(str::to_string),
            shop(),
            inbox.clone(),
        );
        (ask, tell, inbox)
    }

    #[test]
    fn getting_a_cart_puts_it_on_the_card_and_tells_the_app() {
        let root = tempfile::tempdir().unwrap();
        let (ask, tell, inbox) = clerk(root.path(), Some(CATALOG));
        ask.send(Ask::Open).unwrap();
        let Tell::Opened(Ok((catalog, have))) = tell.recv().unwrap() else {
            panic!("the catalog did not open");
        };
        assert_eq!((catalog.carts.len(), have), (2, vec![false, false]));

        ask.send(Ask::Peek(0)).unwrap();
        let Tell::Peeked(0, Ok(Some(label))) = tell.recv().unwrap() else {
            panic!("no label");
        };
        assert_eq!((label.len(), label[0]), (128 * 128, 8));

        ask.send(Ask::Get(0)).unwrap();
        assert_eq!(tell.recv().unwrap(), Tell::Got(0, Ok(())));
        assert_eq!(
            std::fs::read(root.path().join("Games/PICO8/one.p8")).unwrap(),
            text_cart('8')
        );
        let inbox = inbox.lock().unwrap();
        assert_eq!(inbox.len(), 1);
        assert_eq!(inbox[0].arrived.as_deref(), Some("one"));
        assert!(inbox[0]
            .carts
            .iter()
            .any(|c| c.stem == "one" && c.platform == Platform::Pico8));

        ask.send(Ask::Open).unwrap();
        let Tell::Opened(Ok((_, have))) = tell.recv().unwrap() else {
            panic!("the catalog did not open again");
        };
        assert_eq!(have, vec![true, false]);
    }

    #[test]
    fn removing_a_cart_takes_it_and_its_label_off_the_card_but_keeps_its_save() {
        let root = tempfile::tempdir().unwrap();
        let (ask, tell, inbox) = clerk(root.path(), Some(CATALOG));
        ask.send(Ask::Open).unwrap();
        tell.recv().unwrap();
        ask.send(Ask::Get(0)).unwrap();
        tell.recv().unwrap();
        let label = root.path().join("Labels/PICO8/one.png");
        let save = root.path().join("Saves/PICO8/one.sav");
        std::fs::create_dir_all(save.parent().unwrap()).unwrap();
        std::fs::write(&save, b"progress").unwrap();
        std::fs::write(root.path().join("Games/PICO8/mine.p8"), text_cart('2')).unwrap();
        assert!(label.exists());

        ask.send(Ask::Remove(0)).unwrap();
        assert_eq!(tell.recv().unwrap(), Tell::Removed(0, Ok(())));
        assert!(!root.path().join("Games/PICO8/one.p8").exists());
        assert!(!label.exists());
        assert!(save.exists());
        assert!(root.path().join("Games/PICO8/mine.p8").exists());
        {
            let inbox = inbox.lock().unwrap();
            assert_eq!(inbox[1].arrived, None);
            assert!(!inbox[1].carts.iter().any(|c| c.stem == "one"));
        }

        ask.send(Ask::Remove(0)).unwrap();
        assert_eq!(tell.recv().unwrap(), Tell::Removed(0, Ok(())));
    }

    #[test]
    fn a_cart_that_does_not_match_its_checksum_stays_off_the_card() {
        let root = tempfile::tempdir().unwrap();
        let (ask, tell, inbox) = clerk(root.path(), Some(CATALOG));
        ask.send(Ask::Open).unwrap();
        tell.recv().unwrap();
        ask.send(Ask::Get(1)).unwrap();
        assert_eq!(tell.recv().unwrap(), Tell::Got(1, Err(Fail::Checksum)));
        assert!(!root.path().join("Games/PICO8/two.p8").exists());
        assert!(inbox.lock().unwrap().is_empty());
    }

    #[test]
    fn a_store_with_no_catalog_or_no_network_says_so() {
        let root = tempfile::tempdir().unwrap();
        let (ask, tell, _) = clerk(root.path(), None);
        ask.send(Ask::Open).unwrap();
        assert_eq!(tell.recv().unwrap(), Tell::Opened(Err(Fail::NoCatalog)));
        let (ask, tell, _) = clerk(root.path(), Some("http://nowhere.test/c.json"));
        ask.send(Ask::Open).unwrap();
        assert_eq!(tell.recv().unwrap(), Tell::Opened(Err(Fail::Offline)));
    }
}
