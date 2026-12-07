//! The store as a cart: slot plays it like a game, on a 128x128 screen in PICO-8's colours.
//! Left and right browse the catalog's carts by their labels, A gets the one in front.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender};

use slot_retro::{AvInfo, ButtonMask, CoreError, RetroCore, GBA_H, GBA_W};

use super::catalog::Catalog;
use super::jobs::{self, Ask, Fetch, Tell};
use super::paint::{fit, text_w, Canvas, SIDE};
use super::{Fail, Inbox};

/// slot shows every core through a Game Boy Advance sized frame, with a smaller picture in its
/// middle, so the store's 128x128 screen sits centred in one.
const FRAME: (usize, usize) = (GBA_W as usize, GBA_H as usize);
const FPS: f64 = 60.0;
const SAMPLE_RATE: f64 = 48_000.0;
const FRAME_SAMPLES: usize = 800;
const VOLUME: i16 = 2200;

const MOVE: (u32, u32) = (660, 3);
const GET: (u32, u32) = (880, 5);
const GOT: (u32, u32) = (1320, 9);
const NOPE: (u32, u32) = (150, 9);

#[derive(Clone, Debug, PartialEq)]
enum Peek {
    Unasked,
    Asked,
    Label(Vec<u8>),
    Bare,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Have {
    No,
    Getting,
    Yes,
    New,
    Removing,
    Failed(Fail),
}

#[derive(Clone, Debug, PartialEq)]
enum Screen {
    Opening,
    Shut(Fail),
    Open,
}

pub struct StoreCore {
    root: PathBuf,
    url: Option<String>,
    inbox: Inbox,
    fetch: Option<Box<Fetch>>,
    desk: Option<(Sender<Ask>, Receiver<Tell>)>,
    screen: Screen,
    catalog: Catalog,
    peeks: Vec<Peek>,
    have: Vec<Have>,
    at: usize,
    /// B was pressed on a cart that is on the card; once more removes it.
    sure: bool,
    held: u16,
    frame: u32,
    beep: Option<(u32, u32)>,
    phase: u32,
    canvas: Canvas,
    video: Vec<u8>,
    audio: Vec<i16>,
}

impl StoreCore {
    pub fn new(root: &Path, inbox: Inbox) -> StoreCore {
        let url = Some(super::store_url(root));
        StoreCore::with_fetch(root, url, Box::new(jobs::http_fetch), inbox)
    }

    pub fn with_fetch(
        root: &Path,
        url: Option<String>,
        fetch: Box<Fetch>,
        inbox: Inbox,
    ) -> StoreCore {
        let mut core = StoreCore {
            root: root.to_path_buf(),
            url,
            inbox,
            fetch: Some(fetch),
            desk: None,
            screen: Screen::Opening,
            catalog: Catalog::default(),
            peeks: Vec::new(),
            have: Vec::new(),
            at: 0,
            sure: false,
            held: 0,
            frame: 0,
            beep: None,
            phase: 0,
            canvas: Canvas::default(),
            video: vec![0; FRAME.0 * FRAME.1 * 4],
            audio: Vec::new(),
        };
        core.draw();
        core
    }

    fn ask(&self, ask: Ask) {
        if let Some((desk, _)) = &self.desk {
            let _ = desk.send(ask);
        }
    }

    fn hear(&mut self) {
        let told: Vec<Tell> = match &self.desk {
            Some((_, tell)) => tell.try_iter().collect(),
            None => Vec::new(),
        };
        for tell in told {
            match tell {
                Tell::Opened(Ok((catalog, have))) => {
                    self.peeks = vec![Peek::Unasked; catalog.carts.len()];
                    self.have = have
                        .iter()
                        .map(|h| if *h { Have::Yes } else { Have::No })
                        .collect();
                    self.at = self.at.min(catalog.carts.len().saturating_sub(1));
                    self.catalog = catalog;
                    self.screen = Screen::Open;
                }
                Tell::Opened(Err(fail)) => self.screen = Screen::Shut(fail),
                Tell::Peeked(i, peek) if i < self.peeks.len() => {
                    self.peeks[i] = match peek {
                        Ok(Some(label)) => Peek::Label(label),
                        Ok(None) => Peek::Bare,
                        Err(_) => Peek::Failed,
                    };
                }
                Tell::Got(i, got) if i < self.have.len() => {
                    self.beep = Some(if got.is_ok() { GOT } else { NOPE });
                    self.have[i] = got.map_or_else(Have::Failed, |()| Have::New);
                }
                Tell::Removed(i, gone) if i < self.have.len() => {
                    self.beep = Some(if gone.is_ok() { MOVE } else { NOPE });
                    self.have[i] = gone.map_or_else(Have::Failed, |()| Have::No);
                }
                Tell::Peeked(..) | Tell::Got(..) | Tell::Removed(..) => {}
            }
        }
    }

    fn press(&mut self, pressed: u16) {
        let on = |button: u16| pressed & button != 0;
        let go = on(ButtonMask::A) || on(ButtonMask::X);
        match self.screen {
            Screen::Opening => {}
            Screen::Shut(_) if go => {
                self.screen = Screen::Opening;
                self.beep = Some(GET);
                self.ask(Ask::Open);
            }
            Screen::Shut(_) => {}
            Screen::Open => {
                let n = self.catalog.carts.len();
                if n == 0 {
                    return;
                }
                if on(ButtonMask::LEFT) || on(ButtonMask::RIGHT) {
                    let step = if on(ButtonMask::RIGHT) { 1 } else { n - 1 };
                    self.at = (self.at + step) % n;
                    self.sure = false;
                    self.beep = Some(MOVE);
                }
                let on_card = matches!(self.have[self.at], Have::Yes | Have::New);
                if on(ButtonMask::B) && on_card {
                    self.beep = Some(GET);
                    if self.sure {
                        self.have[self.at] = Have::Removing;
                        self.ask(Ask::Remove(self.at));
                    }
                    self.sure = !self.sure;
                } else if pressed != 0 {
                    self.sure = false;
                }
                if go {
                    match self.have[self.at] {
                        Have::No | Have::Failed(_) => {
                            self.have[self.at] = Have::Getting;
                            self.beep = Some(GET);
                            self.ask(Ask::Get(self.at));
                        }
                        Have::Getting | Have::Removing | Have::Yes | Have::New => {
                            self.beep = Some(NOPE)
                        }
                    }
                }
            }
        }
    }

    /// Asks for the labels of the cart in front and the ones either side of it.
    fn peek(&mut self) {
        let n = self.peeks.len();
        if self.screen != Screen::Open || n == 0 {
            return;
        }
        for i in [self.at, (self.at + 1) % n, (self.at + n - 1) % n] {
            if self.peeks[i] == Peek::Unasked {
                self.peeks[i] = Peek::Asked;
                self.ask(Ask::Peek(i));
            }
        }
    }

    fn dots(&self) -> &'static str {
        ["", ".", "..", "..."][(self.frame / 20 % 4) as usize]
    }

    fn draw(&mut self) {
        let mut c = std::mem::take(&mut self.canvas);
        c.clear(1);
        c.rect(0, 0, SIDE, 9, 8);
        c.rect(0, 9, SIDE, 1, 2);
        match &self.screen {
            Screen::Opening => {
                c.text(2, 2, "store", 7);
                let words = format!("opening{}", self.dots());
                c.text((SIDE - text_w("opening", 1)) / 2, 60, &words, 6);
            }
            Screen::Shut(fail) => {
                c.text(2, 2, "store", 7);
                c.text_mid(54, fail.words(), 7);
                let x = (SIDE - 9 - 4 - text_w("try again", 1)) / 2;
                c.button(x, 68, 'a', 13);
                c.text(x + 13, 70, "try again", 6);
            }
            Screen::Open if self.catalog.carts.is_empty() => {
                c.text(2, 2, &fit(&self.catalog.name, 124), 7);
                c.text_mid(60, "nothing on the shelves yet", 6);
            }
            Screen::Open => self.draw_open(&mut c),
        }
        let side = SIDE as usize;
        let (left, top) = ((FRAME.0 - side) / 2, (FRAME.1 - side) / 2);
        let mut screen = vec![0u8; side * side * 4];
        c.xrgb(&mut screen);
        for (y, row) in screen.chunks_exact(side * 4).enumerate() {
            let at = ((top + y) * FRAME.0 + left) * 4;
            self.video[at..at + side * 4].copy_from_slice(row);
        }
        self.canvas = c;
    }

    fn draw_slot(&self, c: &mut Canvas, i: usize, x: i32, y: i32, shrink: i32, faded: bool) {
        let side = SIDE / shrink;
        match &self.peeks[i] {
            Peek::Label(label) => c.label(x, y, label, shrink, faded),
            other => {
                c.rect(x, y, side, side, if faded { 1 } else { 0 });
                if !faded {
                    let words = match other {
                        Peek::Bare => "no label",
                        Peek::Failed => "no picture",
                        _ => self.dots(),
                    };
                    c.text(
                        x + (side - text_w(words, 1)) / 2,
                        y + side / 2 - 2,
                        words,
                        5,
                    );
                }
            }
        }
    }

    fn draw_open(&self, c: &mut Canvas) {
        let n = self.catalog.carts.len();
        let count = format!("{}/{n}", self.at + 1);
        let count_w = text_w(&count, 1);
        c.text(SIDE - 2 - count_w, 2, &count, 7);
        c.text(2, 2, &fit(&self.catalog.name, SIDE - 8 - count_w), 7);

        if n > 1 {
            let (before, after) = ((self.at + n - 1) % n, (self.at + 1) % n);
            self.draw_slot(c, before, -14, 34, 4, true);
            self.draw_slot(c, after, 110, 34, 4, true);
            let bob = (self.frame / 30 % 2) as i32;
            c.arrow(25 - bob, 47, false, 7);
            c.arrow(102 + bob, 47, true, 7);
        }
        c.rect(33, 19, 66, 66, 0);
        c.frame(31, 17, 66, 66, 7);
        self.draw_slot(c, self.at, 32, 18, 2, false);

        let cart = &self.catalog.carts[self.at];
        c.text_mid(89, &fit(&cart.name, 124), 7);
        if !cart.author.is_empty() {
            c.text_mid(97, &fit(&format!("by {}", cart.author), 124), 13);
        }
        match self.have[self.at] {
            Have::No => {
                let x = (SIDE - 9 - 4 - text_w("get", 1)) / 2;
                c.button(x, 106, 'a', 3);
                c.text(x + 13, 108, "get", 7);
            }
            Have::Getting => {
                let words = format!("getting{}", self.dots());
                c.text((SIDE - text_w("getting", 1)) / 2, 108, &words, 10);
            }
            Have::Removing => c.text_mid(108, "removing", 10),
            Have::Yes | Have::New => {
                let new = self.have[self.at] == Have::New;
                c.text_mid(105, if new { "got it!" } else { "on your shelf" }, 11);
                match self.sure {
                    true => c.text_mid(113, "b again to remove it", 8),
                    false => c.text_mid(113, "b: remove", 13),
                }
            }
            Have::Failed(fail) => c.text_mid(108, fail.words(), 14),
        }
        if self.have.contains(&Have::New) {
            c.text_mid(121, "eject to unwrap new carts", 6);
        }
    }

    fn sound(&mut self) {
        self.audio.reserve(FRAME_SAMPLES * 2);
        let tone = self.beep.map(|(hz, _)| hz);
        for _ in 0..FRAME_SAMPLES {
            let s = match tone {
                Some(hz) => {
                    self.phase = (self.phase + hz) % SAMPLE_RATE as u32;
                    if self.phase * 2 < SAMPLE_RATE as u32 {
                        VOLUME
                    } else {
                        -VOLUME
                    }
                }
                None => 0,
            };
            self.audio.extend([s, s]);
        }
        self.beep = self
            .beep
            .and_then(|(hz, frames)| (frames > 1).then_some((hz, frames - 1)));
    }
}

impl RetroCore for StoreCore {
    fn load(&mut self, _rom: &Path) -> Result<(), CoreError> {
        if let Some(fetch) = self.fetch.take() {
            self.desk = Some(jobs::spawn(
                self.root.clone(),
                self.url.clone(),
                fetch,
                self.inbox.clone(),
            ));
            self.ask(Ask::Open);
        }
        Ok(())
    }

    fn run_frame(&mut self, input: ButtonMask) {
        self.frame = self.frame.wrapping_add(1);
        self.hear();
        self.press(input.0 & !self.held);
        self.held = input.0;
        self.peek();
        self.draw();
        self.sound();
    }

    fn takes_xy(&self) -> bool {
        true
    }

    fn video_xrgb8888(&self) -> &[u8] {
        &self.video
    }

    fn take_audio(&mut self) -> Vec<i16> {
        std::mem::take(&mut self.audio)
    }

    fn serialize(&mut self) -> Result<Vec<u8>, CoreError> {
        Ok((self.at as u32).to_le_bytes().to_vec())
    }

    fn unserialize(&mut self, data: &[u8]) -> Result<(), CoreError> {
        let bytes: [u8; 4] = data
            .try_into()
            .map_err(|_| CoreError::State("not the store's".into()))?;
        self.at = u32::from_le_bytes(bytes) as usize;
        Ok(())
    }

    fn save_ram(&self) -> Option<Vec<u8>> {
        None
    }

    fn load_save_ram(&mut self, _data: &[u8]) -> Result<(), CoreError> {
        Ok(())
    }

    fn av_info(&self) -> AvInfo {
        AvInfo {
            fps: FPS,
            sample_rate: SAMPLE_RATE,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::jobs::tests::{shop, text_cart, CATALOG};
    use super::*;
    use std::sync::{Arc, Mutex};

    const NONE: ButtonMask = ButtonMask(0);
    const A: ButtonMask = ButtonMask(ButtonMask::A);
    const RIGHT: ButtonMask = ButtonMask(ButtonMask::RIGHT);

    fn open(root: &Path, url: Option<&str>) -> (StoreCore, Inbox) {
        let inbox: Inbox = Arc::new(Mutex::new(Vec::new()));
        let mut core = StoreCore::with_fetch(root, url.map(str::to_string), shop(), inbox.clone());
        core.load(Path::new("Store.p8")).unwrap();
        (core, inbox)
    }

    fn run_until(core: &mut StoreCore, what: &str, done: impl Fn(&StoreCore) -> bool) {
        for _ in 0..2000 {
            core.run_frame(NONE);
            if done(core) {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        panic!("the store never got to: {what}");
    }

    #[test]
    fn the_store_shows_the_cart_in_front_by_its_label() {
        let root = tempfile::tempdir().unwrap();
        let (mut core, _) = open(root.path(), Some(CATALOG));
        assert_eq!(core.screen, Screen::Opening);
        run_until(&mut core, "the first label", |c| {
            matches!(c.peeks.first(), Some(Peek::Label(_)))
        });
        assert_eq!(core.video_size(), (240, 160));
        assert_eq!(
            core.canvas.at(64, 50),
            8,
            "the label is not in the middle of the screen"
        );
        assert_eq!(
            core.video_xrgb8888()[((16 + 50) * 240 + 56 + 64) * 4..][..4],
            [0x4d, 0x00, 0xff, 0]
        );
        assert_eq!(core.take_audio().len() % (FRAME_SAMPLES * 2), 0);
    }

    #[test]
    fn a_gets_the_cart_in_front_once() {
        let root = tempfile::tempdir().unwrap();
        let (mut core, inbox) = open(root.path(), Some(CATALOG));
        run_until(&mut core, "open", |c| c.screen == Screen::Open);
        core.run_frame(A);
        assert_eq!(core.have[0], Have::Getting);
        run_until(&mut core, "the cart", |c| c.have[0] == Have::New);
        assert_eq!(
            std::fs::read(root.path().join("Games/PICO8/one.p8")).unwrap(),
            text_cart('8')
        );
        core.run_frame(A);
        core.run_frame(NONE);
        assert_eq!(core.have[0], Have::New);
        assert_eq!(inbox.lock().unwrap().len(), 1);
    }

    #[test]
    fn b_twice_removes_a_cart_that_is_on_the_card() {
        const B: ButtonMask = ButtonMask(ButtonMask::B);
        let root = tempfile::tempdir().unwrap();
        let (mut core, _) = open(root.path(), Some(CATALOG));
        run_until(&mut core, "open", |c| c.screen == Screen::Open);
        core.run_frame(B);
        core.run_frame(NONE);
        assert!(!core.sure, "there is nothing to remove yet");
        core.run_frame(A);
        run_until(&mut core, "the cart", |c| c.have[0] == Have::New);
        core.run_frame(B);
        core.run_frame(NONE);
        assert!(core.sure && core.have[0] == Have::New);
        core.run_frame(RIGHT);
        core.run_frame(NONE);
        core.run_frame(RIGHT);
        core.run_frame(NONE);
        assert!(!core.sure, "moving away did not take the question back");
        core.run_frame(B);
        core.run_frame(NONE);
        core.run_frame(B);
        run_until(&mut core, "the removal", |c| c.have[0] == Have::No);
        assert!(!root.path().join("Games/PICO8/one.p8").exists());
    }

    #[test]
    fn holding_a_button_does_not_repeat_it_and_browsing_wraps() {
        let root = tempfile::tempdir().unwrap();
        let (mut core, _) = open(root.path(), Some(CATALOG));
        run_until(&mut core, "open", |c| c.screen == Screen::Open);
        core.run_frame(RIGHT);
        core.run_frame(RIGHT);
        assert_eq!(core.at, 1);
        core.run_frame(NONE);
        core.run_frame(RIGHT);
        assert_eq!(core.at, 0);
    }

    #[test]
    fn a_cart_that_fails_says_why_and_can_be_tried_again() {
        let root = tempfile::tempdir().unwrap();
        let (mut core, inbox) = open(root.path(), Some(CATALOG));
        run_until(&mut core, "open", |c| c.screen == Screen::Open);
        core.run_frame(RIGHT);
        core.run_frame(NONE);
        core.run_frame(A);
        run_until(&mut core, "the refusal", |c| {
            c.have[1] == Have::Failed(Fail::Checksum)
        });
        core.run_frame(A);
        assert_eq!(core.have[1], Have::Getting);
        assert!(inbox.lock().unwrap().is_empty());
    }

    #[test]
    fn a_store_it_cannot_reach_offers_to_try_again() {
        let root = tempfile::tempdir().unwrap();
        let (mut core, _) = open(root.path(), Some("http://nowhere.test/c.json"));
        run_until(&mut core, "shut", |c| {
            c.screen == Screen::Shut(Fail::Offline)
        });
        core.run_frame(A);
        assert_eq!(core.screen, Screen::Opening);
    }
}
