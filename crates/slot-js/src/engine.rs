//! A game written in JavaScript, run by QuickJS with a screen, buttons and a save file.
//!
//! A game is a folder with a `slot.json` in it, which names the scripts to run in order:
//!
//! ```json
//! { "scripts": ["logic.js", "handheld.js"], "roms": ["BPE"], "fonts": { "px": "px.ttf" } }
//! ```
//!
//! The scripts are given a `slot` object to draw with, `localStorage`, `setTimeout` and
//! `console`. Each frame slot calls the game's global `frame(held, pressed)` with the buttons
//! as libretro numbers them, one bit each.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use rquickjs::function::Opt;
use rquickjs::{ArrayBuffer, CatchResultExt, Context, Ctx, Function, Object, Runtime, Value};

use crate::screen::{Screen, H, W};

/// The file a game's folder is started from.
pub const MANIFEST: &str = "slot.json";

const PRELUDE: &str = include_str!("prelude.js");

struct Shared {
    screen: Screen,
    /// How solid a picture is drawn, 0 to 255.
    alpha: u32,
    save: PathBuf,
    /// The cartridge the game may read, found by its header code.
    rom: Option<PathBuf>,
}

pub struct Game {
    // The context goes before the runtime it lives in.
    ctx: Context,
    _rt: Runtime,
    shared: Rc<RefCell<Shared>>,
    held: u16,
    error: Option<String>,
}

/// The game code at 0xAC of a Game Boy Advance cartridge.
fn header_code(path: &Path) -> Option<String> {
    use std::io::{Read, Seek, SeekFrom};
    let mut f = std::fs::File::open(path).ok()?;
    let mut code = [0u8; 4];
    f.seek(SeekFrom::Start(0xAC)).ok()?;
    f.read_exact(&mut code).ok()?;
    String::from_utf8(code.to_vec()).ok()
}

/// The first cartridge in `Games/GBA` beside the game's own platform folder whose header code
/// starts with one of `codes`, taking the codes in order.
fn find_rom(game_dir: &Path, codes: &[String]) -> Option<PathBuf> {
    let gba = game_dir.parent()?.parent()?.join("GBA");
    let mut carts: Vec<(String, PathBuf)> = std::fs::read_dir(gba)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("gba")))
        .filter_map(|p| Some((header_code(&p)?, p)))
        .collect();
    carts.sort();
    codes
        .iter()
        .find_map(|want| {
            carts
                .iter()
                .find(|(code, _)| code.starts_with(want.as_str()))
        })
        .map(|(_, path)| path.clone())
}

fn colour(c: f64) -> u32 {
    c as i64 as u32
}

fn install<'js>(ctx: &Ctx<'js>, shared: &Rc<RefCell<Shared>>) -> rquickjs::Result<()> {
    let slot = Object::new(ctx.clone())?;
    slot.set("width", W)?;
    slot.set("height", H)?;

    // slot.rect(x, y, w, h, colour, radius = 0, alpha = 1)
    let s = shared.clone();
    slot.set(
        "rect",
        Function::new(
            ctx.clone(),
            move |x: f64, y: f64, w: f64, h: f64, c: f64, radius: Opt<f64>, alpha: Opt<f64>| {
                s.borrow_mut().screen.rect(
                    x.round() as i32,
                    y.round() as i32,
                    w.round() as i32,
                    h.round() as i32,
                    colour(c),
                    radius.0.unwrap_or(0.0) as i32,
                    (alpha.0.unwrap_or(1.0).clamp(0.0, 1.0) * 255.0) as u32,
                );
            },
        )?,
    )?;
    // slot.stroke(x, y, w, h, colour, radius = 0, thickness = 1)
    let s = shared.clone();
    slot.set(
        "stroke",
        Function::new(
            ctx.clone(),
            move |x: f64, y: f64, w: f64, h: f64, c: f64, radius: Opt<f64>, t: Opt<f64>| {
                s.borrow_mut().screen.stroke(
                    x.round() as i32,
                    y.round() as i32,
                    w.round() as i32,
                    h.round() as i32,
                    colour(c),
                    radius.0.unwrap_or(0.0) as i32,
                    t.0.unwrap_or(1.0) as i32,
                );
            },
        )?,
    )?;
    // slot.text(text, x, y, colour, font, size, spacing = 0), which returns the width drawn
    let s = shared.clone();
    slot.set(
        "text",
        Function::new(
            ctx.clone(),
            move |text: String,
                  x: f64,
                  y: f64,
                  c: f64,
                  font: Opt<String>,
                  size: Opt<f64>,
                  sp: Opt<f64>|
                  -> i32 {
                s.borrow_mut().screen.text(
                    &text,
                    x.round() as i32,
                    y.round() as i32,
                    colour(c),
                    font.0.as_deref().unwrap_or(""),
                    size.0.unwrap_or(8.0) as i32,
                    sp.0.unwrap_or(0.0) as f32,
                )
            },
        )?,
    )?;
    let s = shared.clone();
    slot.set(
        "textWidth",
        Function::new(
            ctx.clone(),
            move |text: String, font: Opt<String>, size: Opt<f64>, sp: Opt<f64>| -> i32 {
                s.borrow_mut().screen.text_width(
                    &text,
                    font.0.as_deref().unwrap_or(""),
                    size.0.unwrap_or(8.0) as i32,
                    sp.0.unwrap_or(0.0) as f32,
                )
            },
        )?,
    )?;
    // slot.blit(rgba, w, h, x, y, dw = w, dh = h): a negative dw mirrors it; slot.fade applies
    let s = shared.clone();
    slot.set(
        "blit",
        Function::new(
            ctx.clone(),
            move |rgba: ArrayBuffer<'js>,
                  w: f64,
                  h: f64,
                  x: f64,
                  y: f64,
                  dw: Opt<f64>,
                  dh: Opt<f64>| {
                if let Some(bytes) = rgba.as_bytes() {
                    let mut sh = s.borrow_mut();
                    let alpha = sh.alpha;
                    sh.screen.blit(
                        bytes,
                        w as i32,
                        h as i32,
                        x.round() as i32,
                        y.round() as i32,
                        dw.0.unwrap_or(w).abs().round() as i32,
                        dh.0.unwrap_or(h).round() as i32,
                        dw.0.is_some_and(|d| d < 0.0),
                        alpha,
                    );
                }
            },
        )?,
    )?;
    // slot.fade(alpha) sets how solid the pictures drawn after it are, 0 to 1
    let s = shared.clone();
    slot.set(
        "fade",
        Function::new(ctx.clone(), move |alpha: f64| {
            s.borrow_mut().alpha = (alpha.clamp(0.0, 1.0) * 255.0) as u32;
        })?,
    )?;
    // slot.clip(x, y, w, h) keeps drawing inside a box; slot.clip() lifts it
    let s = shared.clone();
    slot.set(
        "clip",
        Function::new(
            ctx.clone(),
            move |x: Opt<f64>, y: Opt<f64>, w: Opt<f64>, h: Opt<f64>| {
                let to = match (x.0, y.0, w.0, h.0) {
                    (Some(x), Some(y), Some(w), Some(h)) => Some((
                        x.round() as i32,
                        y.round() as i32,
                        w.round() as i32,
                        h.round() as i32,
                    )),
                    _ => None,
                };
                s.borrow_mut().screen.set_clip(to);
            },
        )?,
    )?;
    let s = shared.clone();
    slot.set(
        "rom",
        Function::new(
            ctx.clone(),
            move |ctx: Ctx<'js>| -> rquickjs::Result<Value<'js>> {
                let bytes = s.borrow().rom.as_ref().and_then(|p| std::fs::read(p).ok());
                match bytes {
                    Some(bytes) => Ok(ArrayBuffer::new(ctx, bytes)?.into_value()),
                    None => Ok(Value::new_null(ctx)),
                }
            },
        )?,
    )?;
    let s = shared.clone();
    slot.set(
        "load",
        Function::new(ctx.clone(), move || -> String {
            std::fs::read_to_string(&s.borrow().save).unwrap_or_default()
        })?,
    )?;
    let s = shared.clone();
    slot.set(
        "save",
        Function::new(ctx.clone(), move |json: String| {
            let path = s.borrow().save.clone();
            if let Some(dir) = path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let tmp = path.with_extension("json.tmp");
            if std::fs::write(&tmp, json).is_ok() {
                let _ = std::fs::rename(&tmp, &path);
            }
        })?,
    )?;
    slot.set(
        "log",
        Function::new(ctx.clone(), move |line: String| eprintln!("jsplay: {line}"))?,
    )?;
    ctx.globals().set("slot", slot)
}

impl Game {
    /// Starts the game whose `slot.json` is at `manifest`, keeping what it saves under `saves`.
    pub fn load(manifest: &Path, saves: &Path) -> Result<Game, String> {
        let dir = manifest.parent().unwrap_or(Path::new(".")).to_path_buf();
        let text = std::fs::read_to_string(manifest).map_err(|e| format!("{MANIFEST}: {e}"))?;
        let json: serde_json::Value =
            serde_json::from_str(&text).map_err(|e| format!("{MANIFEST}: {e}"))?;
        let list = |key: &str| -> Vec<String> {
            json[key]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|v| v.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default()
        };
        let scripts = list("scripts");
        if scripts.is_empty() {
            return Err(format!("{MANIFEST} names no scripts"));
        }
        let name = dir
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "game".into());
        let shared = Rc::new(RefCell::new(Shared {
            screen: Screen::default(),
            alpha: 255,
            save: saves.join("JS").join(format!("{name}.json")),
            rom: find_rom(&dir, &list("roms")),
        }));

        if let Some(fonts) = json["fonts"].as_object() {
            for (name, file) in fonts {
                let Some(file) = file
                    .as_str()
                    .filter(|f| !f.contains("..") && !f.starts_with('/'))
                else {
                    continue;
                };
                match std::fs::read(dir.join(file)) {
                    Ok(bytes) if shared.borrow_mut().screen.add_font(name, &bytes) => {}
                    _ => eprintln!("jsplay: {file}: not a font this can read"),
                }
            }
        }
        let rt = Runtime::new().map_err(|e| e.to_string())?;
        rt.set_max_stack_size(4 * 1024 * 1024);
        let ctx = Context::full(&rt).map_err(|e| e.to_string())?;
        let mut game = Game {
            ctx,
            _rt: rt,
            shared,
            held: 0,
            error: None,
        };
        let mut sources = vec![("prelude.js".to_string(), PRELUDE.to_string())];
        for script in scripts {
            if script.contains("..") || script.starts_with('/') {
                return Err(format!("{script}: a script is a file in the game's folder"));
            }
            let source =
                std::fs::read_to_string(dir.join(&script)).map_err(|e| format!("{script}: {e}"))?;
            sources.push((script, source));
        }
        let shared = game.shared.clone();
        let failed = game.ctx.with(|ctx| {
            if let Err(e) = install(&ctx, &shared).catch(&ctx) {
                return Some(format!("slot: {e}"));
            }
            sources.into_iter().find_map(|(name, source)| {
                ctx.eval::<(), _>(source)
                    .catch(&ctx)
                    .err()
                    .map(|e| format!("{name}: {e}"))
            })
        });
        if let Some(e) = failed {
            game.fail(e);
        }
        Ok(game)
    }

    /// Stops the game and puts what went wrong on the screen.
    fn fail(&mut self, error: String) {
        eprintln!("jsplay: {error}");
        let mut shared = self.shared.borrow_mut();
        let screen = &mut shared.screen;
        screen.set_clip(None);
        screen.rect(0, 0, W, H, 0x14182b, 0, 255);
        screen.text("This game stopped", 24, 24, 0xffd166, "", 24, 0.0);
        let (mut x, mut y) = (24, 72);
        for word in error.split_whitespace() {
            let w = crate::font::width(word, 2);
            if x > 24 && x + w > W - 24 {
                x = 24;
                y += crate::font::LINE * 2;
            }
            screen.text(word, x, y, 0xffffff, "", 16, 0.0);
            x += w + 8;
        }
        drop(shared);
        self.error = Some(error);
    }

    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    /// Runs one frame with `buttons` held, as libretro numbers them.
    pub fn frame(&mut self, buttons: u16) {
        let pressed = buttons & !self.held;
        self.held = buttons;
        if self.error.is_some() {
            return;
        }
        let failed = self.ctx.with(|ctx| {
            let run = || -> rquickjs::Result<()> {
                let tick: Function = ctx.globals().get("__tick")?;
                tick.call::<_, ()>((buttons as i32, pressed as i32))?;
                while ctx.execute_pending_job() {}
                Ok(())
            };
            run().catch(&ctx).err().map(|e| e.to_string())
        });
        if let Some(e) = failed {
            self.fail(e);
        }
    }

    /// The picture, as XRGB8888.
    pub fn with_picture<R>(&self, f: impl FnOnce(&[u8]) -> R) -> R {
        f(self.shared.borrow().screen.bytes())
    }

    /// Whether anything was drawn since the last time this was asked.
    pub fn take_dirty(&mut self) -> bool {
        std::mem::take(&mut self.shared.borrow_mut().screen.dirty)
    }

    /// Runs `source` in the game, for tests.
    pub fn eval(&mut self, source: &str) -> Result<String, String> {
        self.ctx.with(|ctx| {
            ctx.eval::<Value, _>(source)
                .and_then(|v| {
                    let json = ctx.json_stringify(v)?;
                    Ok(json.map(|s| s.to_string()).transpose()?.unwrap_or_default())
                })
                .catch(&ctx)
                .map_err(|e| e.to_string())
        })
    }
}
