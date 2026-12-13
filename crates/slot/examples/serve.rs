//! Gamebit's server on its own, for working on the web page without slot running.
//!
//! usage: serve [root] [port] [pin]   (defaults: ./sdcard 2003 1234)
//!
//! Everything to do with files works. Nothing plays games here, so a game the page asks to
//! run stays "starting".

use std::path::PathBuf;
use std::sync::Arc;

use slot::server::{route_with, Desk, Handler, Server};

fn main() {
    let mut args = std::env::args().skip(1);
    let root = PathBuf::from(args.next().unwrap_or_else(|| "./sdcard".into()));
    let port = args.next().and_then(|p| p.parse().ok()).unwrap_or(2003);
    let pin = args.next().unwrap_or_else(|| "1234".into());
    let desk = Arc::new(Desk::default());
    let handler: Handler = Arc::new(move |root, req| route_with(&desk, root, req));
    let server = match Server::start_with(root.clone(), port, pin.clone(), handler) {
        Ok(server) => server,
        Err(e) => {
            eprintln!("serve: port {port}: {e}");
            std::process::exit(1);
        }
    };
    println!(
        "serving {} at http://localhost:{}/?pin={pin}",
        root.display(),
        server.port()
    );
    loop {
        std::thread::park();
    }
}
