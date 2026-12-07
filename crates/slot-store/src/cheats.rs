//! Cheat files: RetroArch `.cht` lists kept in `Cheats/<platform>/<game>.cht`, and beside each
//! a `.on` file naming the cheats the player has switched on.

use crate::Platform;
use std::path::{Path, PathBuf};

pub const CHEATS_DIR: &str = "Cheats";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cheat {
    pub name: String,
    /// The code as the file gives it, its parts joined by `+`, which is how cores take it.
    pub code: String,
}

/// The cheat file for a game, matched without regard to case.
pub fn find_cheats(root: &Path, platform: Platform, stem: &str) -> Option<PathBuf> {
    let dir = root.join(CHEATS_DIR).join(platform.dir_name());
    let want = format!("{stem}.cht").to_lowercase();
    std::fs::read_dir(&dir)
        .ok()?
        .flatten()
        .map(|e| e.file_name())
        .find(|name| name.to_string_lossy().to_lowercase() == want)
        .map(|name| dir.join(name))
}

fn unquote(value: &str) -> &str {
    let value = value.trim();
    value
        .strip_prefix('"')
        .and_then(|v| v.strip_suffix('"'))
        .unwrap_or(value)
}

/// Reads a `.cht` file's cheats in order. Entries with no code are left out, and names that
/// repeat are numbered so each can be told apart.
pub fn parse_cheats(text: &str) -> Vec<Cheat> {
    let entries = crate::ini::parse(text);
    let count = entries
        .get("cheats")
        .and_then(|n| unquote(n).parse::<usize>().ok())
        .unwrap_or(0)
        .min(2000);
    let mut out: Vec<Cheat> = Vec::new();
    for i in 0..count {
        let code = entries
            .get(&format!("cheat{i}_code"))
            .map(|c| unquote(c).trim().to_string())
            .unwrap_or_default();
        if code.is_empty() {
            continue;
        }
        let said = entries
            .get(&format!("cheat{i}_desc"))
            .map(|d| unquote(d).trim().to_string())
            .filter(|d| !d.is_empty())
            .unwrap_or_else(|| format!("Cheat {}", i + 1));
        let mut name = said.clone();
        let mut copy = 2;
        while out.iter().any(|c| c.name == name) {
            name = format!("{said} ({copy})");
            copy += 1;
        }
        out.push(Cheat { name, code });
    }
    out
}

pub fn read_cheats(path: &Path) -> Vec<Cheat> {
    let bytes = std::fs::read(path).unwrap_or_default();
    parse_cheats(&String::from_utf8_lossy(&bytes))
}

fn on_file(cht: &Path) -> PathBuf {
    cht.with_extension("on")
}

/// The names of the cheats switched on for the game whose cheat file is `cht`.
pub fn read_cheats_on(cht: &Path) -> Vec<String> {
    std::fs::read_to_string(on_file(cht))
        .map(|text| text.lines().map(str::to_string).collect())
        .unwrap_or_default()
}

pub fn write_cheats_on(cht: &Path, names: &[String]) -> std::io::Result<()> {
    let file = on_file(cht);
    if names.is_empty() {
        return match std::fs::remove_file(&file) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        };
    }
    let text: String = names.iter().map(|n| format!("{n}\n")).collect();
    crate::atomic_write(&file, text.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = r#"cheats = 4

cheat0_desc = "Infinite Money"
cheat0_code = "82025838 423F+82025838 000F"
cheat0_enable = false

cheat1_desc = ""
cheat1_code = "01FF16D0"
cheat1_enable = false

cheat2_desc = "Infinite Money"
cheat2_code = "AAAA BBBB"
cheat2_enable = false

cheat3_desc = "Nothing"
cheat3_code = ""
"#;

    #[test]
    fn a_cht_file_gives_its_cheats_in_order_with_names_that_differ() {
        let cheats = parse_cheats(FILE);
        let names: Vec<&str> = cheats.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["Infinite Money", "Cheat 2", "Infinite Money (2)"]);
        assert_eq!(cheats[0].code, "82025838 423F+82025838 000F");
        assert_eq!(parse_cheats("not a cheat file"), []);
        assert_eq!(
            parse_cheats("cheats = 3\ncheat0_code = 1234"),
            [Cheat {
                name: "Cheat 1".into(),
                code: "1234".into()
            }]
        );
    }

    #[test]
    fn a_games_file_is_found_whatever_its_case_and_remembers_what_is_on() {
        let root = tempfile::tempdir().unwrap();
        assert_eq!(find_cheats(root.path(), Platform::Gba, "Emerald"), None);
        let dir = root.path().join("Cheats/GBA");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("EMERALD.CHT"), FILE).unwrap();
        let cht = find_cheats(root.path(), Platform::Gba, "Emerald").unwrap();
        assert_eq!(read_cheats(&cht).len(), 3);
        assert_eq!(find_cheats(root.path(), Platform::Gb, "Emerald"), None);

        assert_eq!(read_cheats_on(&cht), Vec::<String>::new());
        write_cheats_on(&cht, &["Infinite Money".into(), "Cheat 2".into()]).unwrap();
        assert_eq!(read_cheats_on(&cht), ["Infinite Money", "Cheat 2"]);
        write_cheats_on(&cht, &[]).unwrap();
        assert!(!dir.join("EMERALD.on").exists());
        write_cheats_on(&cht, &[]).unwrap();
    }
}
