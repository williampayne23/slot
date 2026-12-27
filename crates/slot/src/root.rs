use std::path::{Path, PathBuf};

use slot_store::{Core, Platform};

pub const DIRS: &[&str] = &[
    "BIOS",
    "Games",
    "Games/GBA",
    "Games/GBAV",
    "Games/GB",
    "Games/GBC",
    "Games/PICO8",
    #[cfg(feature = "nds")]
    "Games/NDS",
    "Guides",
    "Guides/GBA",
    "Guides/GBAV",
    "Guides/GB",
    "Guides/GBC",
    "Guides/PICO8",
    "Labels",
    "Labels/GBA",
    "Labels/GBAV",
    "Labels/GB",
    "Labels/GBC",
    "Labels/PICO8",
    #[cfg(feature = "nds")]
    "Labels/NDS",
    "Overlays",
    #[cfg(feature = "nds")]
    "Overlays/NDS",
    "Saves",
    "Saves/GBA",
    "Saves/GBAV",
    "Saves/GB",
    "Saves/GBC",
    "Saves/PICO8",
    #[cfg(feature = "nds")]
    "Saves/NDS",
    "System",
    "Wallpapers",
];

pub fn android_root(storage: &Path) -> PathBuf {
    let mut volumes: Vec<PathBuf> = std::fs::read_dir(storage)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter(|e| !matches!(e.file_name().to_str(), Some("emulated" | "self")))
        .map(|e| e.path())
        .filter(|p| p.join("Games").is_dir())
        .collect();
    volumes.sort();
    volumes
        .into_iter()
        .next()
        .unwrap_or_else(|| storage.join("emulated/0/slot"))
}

/// Left at the card's root to ask for the play data to be erased on the next start, before
/// anything has read it or can write it back.
pub const ERASE_MARK: &str = "erase-play-data";

const PLAY_DATA: [&str; 5] = ["Saves", "States", "Config", "Collections", "Screenshots"];

/// Removes everything play leaves behind, so a card holds only what was put on it: games,
/// labels, guides, cheats and wallpapers.
pub fn erase_play_data(root: &Path) {
    for sub in PLAY_DATA {
        let _ = std::fs::remove_dir_all(root.join(sub));
    }
    let _ = std::fs::remove_file(root.join(ERASE_MARK));
}

pub fn ensure(root: &Path) {
    if root.join(ERASE_MARK).exists() {
        erase_play_data(root);
    }
    for sub in DIRS {
        let _ = std::fs::create_dir_all(root.join(sub));
    }
    move_label_cache(root);
    crate::romm::install::sweep(root);
    if let Err(e) = slot_store::move_config(root) {
        eprintln!("slot: config: {e}");
    }
    crate::cart_store::ensure_cart(root);
    install_bundled(root);
}

/// Where a release carries the games slot comes with, laid out as `Games` is.
pub const BUNDLED: &str = "System/Games";

/// Names what a bundled game's folder held when it was last put on the card.
pub const BUNDLED_STAMP: &str = "bundled.stamp";

/// Puts the games slot comes with on the card. An update only replaces `System`, so they ride
/// there and are copied out when the copy on the card did not come from this release. Saves
/// live elsewhere and are left alone.
pub fn install_bundled(root: &Path) {
    let Ok(platforms) = std::fs::read_dir(root.join(BUNDLED)) else {
        return;
    };
    for platform in platforms.flatten() {
        let Ok(games) = std::fs::read_dir(platform.path()) else {
            continue;
        };
        for game in games.flatten() {
            let from = game.path();
            let Ok(stamp) = std::fs::read(from.join(BUNDLED_STAMP)) else {
                continue;
            };
            let to = root
                .join("Games")
                .join(platform.file_name())
                .join(game.file_name());
            if std::fs::read(to.join(BUNDLED_STAMP)).is_ok_and(|have| have == stamp) {
                continue;
            }
            if let Err(e) = copy_tree(&from, &to, Path::new(BUNDLED_STAMP)) {
                eprintln!("slot: bundled game {}: {e}", to.display());
                continue;
            }
            // The stamp goes last, so a copy cut short is made again.
            let _ = slot_store::atomic_write(&to.join(BUNDLED_STAMP), &stamp);
        }
    }
}

fn copy_tree(from: &Path, to: &Path, skip: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let (src, dst) = (entry.path(), to.join(entry.file_name()));
        if entry.file_type()?.is_dir() {
            copy_tree(&src, &dst, Path::new(""))?;
        } else if Path::new(&entry.file_name()) != skip {
            std::fs::copy(&src, &dst)?;
        }
    }
    Ok(())
}

pub fn move_label_cache(root: &Path) {
    let old = root.join("System/Cache");
    let labels = old.join("Labels");
    let new = root.join("Cache/Labels");
    if labels.is_dir() && !new.exists() {
        let _ = std::fs::create_dir_all(root.join("Cache"));
        let _ = std::fs::rename(&labels, &new);
    }
    if old.exists() {
        let _ = std::fs::remove_dir_all(&old);
    }
}

pub fn sweep_temps(root: &Path) {
    for sub in ["Config", "Saves", "States"] {
        slot_store::sweep_temps(&root.join(sub));
    }
}

pub fn bios_dir(root: &Path) -> PathBuf {
    root.join("BIOS")
}

const BIOS_FILE: &str = "gba_bios.bin";

const BIOS_BYTES: u64 = 16 * 1024;
const BIOS_FIRST_BYTE: u8 = 0x18;

pub fn has_real_bios(root: &Path) -> bool {
    let Ok(mut f) = std::fs::File::open(bios_dir(root).join(BIOS_FILE)) else {
        return false;
    };
    if !f.metadata().is_ok_and(|m| m.len() == BIOS_BYTES) {
        return false;
    }
    let mut first = [0u8; 1];
    std::io::Read::read_exact(&mut f, &mut first).is_ok() && first[0] == BIOS_FIRST_BYTE
}

const GB_BIOS: (&str, usize) = ("gb_bios.bin", 0x100);
const GBC_BIOS: (&str, usize) = ("gbc_bios.bin", 0x900);

pub fn bios_crc(root: &Path, platform: Platform, core: Core) -> u32 {
    let (name, len) = match (platform.hardware(), core) {
        (Platform::Gba, Core::Mgba | Core::Gpsp) if has_real_bios(root) => {
            (BIOS_FILE, BIOS_BYTES as usize)
        }
        (Platform::Gb, Core::Mgba | Core::Gambatte) => GB_BIOS,
        (Platform::Gbc, Core::Mgba | Core::Gambatte) => GBC_BIOS,
        _ => return 0,
    };
    match std::fs::read(bios_dir(root).join(name)) {
        Ok(bytes) if bytes.len() >= len => crc32fast::hash(&bytes[..len]),
        _ => 0,
    }
}

pub fn logs_dir(root: &Path) -> PathBuf {
    root.join("Logs")
}

pub fn saves_dir(root: &Path) -> PathBuf {
    root.join("Saves")
}
