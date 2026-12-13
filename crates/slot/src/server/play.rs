//! Running a game from the web page while the server stays up.
//!
//! The page asks; the app, which owns the shelf and the slot, does it on its next tick and
//! leaves word of what happened. The two meet at a [`Desk`].

use std::path::Path;
use std::sync::Mutex;

use serde_json::json;
use slot_store::Platform;

use super::http::{Reply, Request};
use super::paths::resolve;

/// What the page wants done.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ask {
    /// Start this game, from the top, with whatever is on the card now.
    Run(String),
    Stop,
}

#[derive(Default)]
struct Notes {
    asked: Option<Ask>,
    running: Option<String>,
    error: Option<String>,
}

#[derive(Default)]
pub struct Desk {
    notes: Mutex<Notes>,
}

impl Desk {
    fn notes(&self) -> std::sync::MutexGuard<'_, Notes> {
        self.notes.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn take(&self) -> Option<Ask> {
        self.notes().asked.take()
    }

    pub fn running(&self, game: Option<&str>) {
        let mut notes = self.notes();
        notes.running = game.map(str::to_string);
        if game.is_some() {
            notes.error = None;
        }
    }

    pub fn failed(&self, why: &str) {
        let mut notes = self.notes();
        notes.running = None;
        notes.error = Some(why.to_string());
    }

    fn report(&self) -> Reply {
        let notes = self.notes();
        Reply::json(json!({
            "running": notes.running,
            "starting": matches!(notes.asked, Some(Ask::Run(_))),
            "error": notes.error,
        }))
    }
}

/// `/api/play`: `GET` says what is running, `POST /api/play/<game>` runs a game kept as a folder,
/// `DELETE` stops it.
pub fn play(desk: &Desk, root: &Path, req: Request) -> Reply {
    match (req.method.as_str(), req.path.get(2), req.path.len()) {
        ("GET" | "HEAD", None, _) => desk.report(),
        ("DELETE", None, _) => {
            desk.notes().asked = Some(Ask::Stop);
            desk.report()
        }
        ("POST", Some(game), 3) => {
            let platform = Platform::Usagi;
            let main = [
                "Games",
                platform.dir_name(),
                game.as_str(),
                slot_store::USAGI_MAIN,
            ]
            .map(str::to_string);
            match resolve(root, &main) {
                Ok(path) if path.is_file() => {}
                Ok(_) => return Reply::error(404, "that game has no main.lua"),
                Err(r) => return Reply::error(r.status, &r.message),
            }
            let mut notes = desk.notes();
            notes.error = None;
            notes.asked = Some(Ask::Run(game.clone()));
            drop(notes);
            desk.report()
        }
        ("GET" | "HEAD" | "DELETE" | "POST", ..) => Reply::error(404, "not found"),
        _ => Reply::error(405, "method not allowed"),
    }
}
