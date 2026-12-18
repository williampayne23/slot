mod common;

use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::time::{Duration, Instant};

use common::{app_booting_at, tmp_root_with_carts, CLOCK_IS_SET};
use slot::app::{App, Phase};
use slot::server::{Responder, ServerNet, ServerPaper};
use slot_input::{Action, Btn};
use slot_store::{write_slot_state, SlotState};
use slot_ui::QuickRow;
use tempfile::TempDir;

fn lan() -> Option<Ipv4Addr> {
    Some(Ipv4Addr::LOCALHOST)
}

fn no_mdns(_: Ipv4Addr) -> Option<Responder> {
    None
}

fn press(a: &mut App, btn: Btn) {
    a.apply(Action::GbaDown(btn));
    a.apply(Action::GbaUp(btn));
}

fn until(a: &mut App, mut done: impl FnMut(&mut App) -> bool) {
    let by = Instant::now() + Duration::from_secs(10);
    while !done(a) {
        assert!(Instant::now() < by, "timed out in {:?}", a.phase());
        step(a);
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// One frame, with the core answering as soon as a cart goes in.
fn step(a: &mut App) {
    if matches!(a.phase(), Phase::Inserting { .. }) {
        a.on_core_ready();
    }
    let t = a.now();
    a.tick_ms(t + 16);
    a.update(1.0 / 60.0);
}

fn b64(input: &str) -> String {
    const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in input.as_bytes().chunks(3) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0u32, |a, (i, b)| a | (*b as u32) << (16 - 8 * i));
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(T[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

struct Page {
    port: u16,
    auth: String,
}

impl Page {
    fn ask(&self, method: &str, path: &str) -> String {
        let mut s = TcpStream::connect(("127.0.0.1", self.port)).unwrap();
        s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let raw = format!(
            "{method} {path} HTTP/1.1\r\nHost: x\r\nAuthorization: Basic {}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            self.auth
        );
        s.write_all(raw.as_bytes()).unwrap();
        let mut out = String::new();
        let _ = s.read_to_string(&mut out);
        out
    }
}

fn game(d: &TempDir, name: &str) {
    let dir = d.path().join("Games/USAGI").join(name);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("main.lua"), "function _draw() end\n").unwrap();
}

/// The app on its shelf with Gamebit open, and the page signed in to it.
fn serving(games: &[&str]) -> (TempDir, App, Page) {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    for name in games {
        game(&d, name);
    }
    write_slot_state(
        d.path(),
        &SlotState {
            clock_set: true,
            ..SlotState::default()
        },
    )
    .unwrap();
    let (mut a, _clock) = app_booting_at(d.path(), CLOCK_IS_SET);
    common::connect(&mut a);
    let port = TcpListener::bind(("0.0.0.0", 0))
        .and_then(|l| l.local_addr())
        .unwrap()
        .port();
    a.set_server_net(ServerNet {
        ip: lan,
        ports: vec![port],
        responder: no_mdns,
    });
    a.apply(Action::QuickMenu);
    for _ in 0..QuickRow::Network.position(&a.hidden_rows()) {
        press(&mut a, Btn::Down);
    }
    press(&mut a, Btn::A);
    for _ in 0..QuickRow::Server.position(&a.hidden_rows()) {
        press(&mut a, Btn::Down);
    }
    press(&mut a, Btn::A);
    assert!(a.server_open());
    until(&mut a, |a| a.server_paper().is_some());
    let pin = match a.server_paper().unwrap() {
        ServerPaper::Code { url, .. } => url.rsplit("pin=").next().unwrap().to_string(),
        ServerPaper::Plain(text) => panic!("plain paper: {text}"),
    };
    let page = Page {
        port,
        auth: b64(&format!("slot:{pin}")),
    };
    (d, a, page)
}

fn seated(a: &App) -> Option<String> {
    a.seated_cart().map(|c| c.stem.clone())
}

#[test]
fn the_page_runs_a_game_made_after_gamebit_opened_and_gamebit_stays_up() {
    let (d, mut a, page) = serving(&[]);
    game(&d, "Star Catcher");
    let r = page.ask("POST", "/api/play/Star%20Catcher");
    assert!(r.starts_with("HTTP/1.1 200"), "{r}");
    until(&mut a, |a| matches!(a.phase(), Phase::Playing { .. }));
    assert_eq!(seated(&a).as_deref(), Some("Star Catcher"));
    assert!(a.server_open(), "the page can still reach slot");
    let r = page.ask("GET", "/api/play");
    assert!(r.contains("\"running\":\"Star Catcher\""), "{r}");
}

#[test]
fn b_in_a_game_the_page_started_goes_to_the_game_and_not_to_gamebit() {
    let (_d, mut a, page) = serving(&["Star Catcher"]);
    page.ask("POST", "/api/play/Star%20Catcher");
    until(&mut a, |a| matches!(a.phase(), Phase::Playing { .. }));
    press(&mut a, Btn::B);
    for _ in 0..30 {
        step(&mut a);
    }
    assert!(a.server_open());
    assert!(matches!(a.phase(), Phase::Playing { .. }));
}

#[test]
fn running_again_restarts_the_game_and_stopping_brings_gamebit_back() {
    let (_d, mut a, page) = serving(&["Star Catcher", "Other"]);
    page.ask("POST", "/api/play/Star%20Catcher");
    until(&mut a, |a| matches!(a.phase(), Phase::Playing { .. }));
    page.ask("POST", "/api/play/Other");
    until(&mut a, |a| seated(a).as_deref() == Some("Other"));
    until(&mut a, |a| matches!(a.phase(), Phase::Playing { .. }));
    let r = page.ask("DELETE", "/api/play");
    assert!(r.starts_with("HTTP/1.1 200"), "{r}");
    until(&mut a, |a| a.seated_cart().is_none());
    until(&mut a, |a| {
        page.ask("GET", "/api/play").contains("\"running\":null") && a.server_open()
    });
    press(&mut a, Btn::B);
    until(&mut a, |a| !a.server_open());
}

#[test]
fn a_game_with_no_main_lua_is_refused_and_so_is_a_path_out_of_the_games() {
    let (d, mut a, page) = serving(&[]);
    std::fs::create_dir_all(d.path().join("Games/USAGI/Empty")).unwrap();
    let r = page.ask("POST", "/api/play/Empty");
    assert!(r.starts_with("HTTP/1.1 404"), "{r}");
    let r = page.ask("POST", "/api/play/..");
    assert!(r.starts_with("HTTP/1.1 403"), "{r}");
    for _ in 0..10 {
        step(&mut a);
    }
    assert!(a.seated_cart().is_none(), "{:?}", a.phase());
}

#[test]
fn a_game_the_page_started_leaves_the_radio_to_gamebit() {
    use slot::ble::{BleWant, FakeBle};
    let (_d, mut a, page) = serving(&["Star Catcher"]);
    let (ble, remote) = FakeBle::new();
    a.set_ble(Box::new(ble));
    page.ask("POST", "/api/play/Star%20Catcher");
    until(&mut a, |a| matches!(a.phase(), Phase::Playing { .. }));
    for _ in 0..600 {
        step(&mut a);
    }
    assert!(
        !remote.wants().contains(&BleWant::Listen),
        "listening for invites shares the Wi-Fi chip the page is talking over: {:?}",
        remote.wants()
    );
    let r = page.ask("GET", "/api/play");
    assert!(r.contains("\"running\":\"Star Catcher\""), "{r}");
}

#[test]
fn a_game_the_page_started_keeps_wifi_up_for_the_page() {
    let (_d, mut a, page) = serving(&["Star Catcher"]);
    assert!(a.wifi_up());
    page.ask("POST", "/api/play/Star%20Catcher");
    until(&mut a, |a| matches!(a.phase(), Phase::Playing { .. }));
    for _ in 0..600 {
        step(&mut a);
    }
    assert!(a.wifi().held, "slot let go of the radio under the page");
    assert!(a.wifi_up(), "Wi-Fi went down when the game started");
}
