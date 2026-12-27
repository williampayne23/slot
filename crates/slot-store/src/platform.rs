use std::path::Path;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Platform {
    #[default]
    Gba,
    Gb,
    Gbc,
    Gbav,
    Pico8,
    /// Games written in Lua for the Usagi engine: a folder with a `main.lua`.
    Usagi,
    /// Games written in JavaScript, run with no browser: a folder with a `slot.json`.
    Js,
    #[cfg(feature = "nds")]
    Nds,
}

impl Platform {
    #[cfg(not(feature = "nds"))]
    pub const ALL: [Platform; 7] = [
        Platform::Gba,
        Platform::Gbav,
        Platform::Gbc,
        Platform::Gb,
        Platform::Pico8,
        Platform::Usagi,
        Platform::Js,
    ];
    #[cfg(feature = "nds")]
    pub const ALL: [Platform; 8] = [
        Platform::Nds,
        Platform::Gba,
        Platform::Gbav,
        Platform::Gbc,
        Platform::Gb,
        Platform::Pico8,
        Platform::Usagi,
        Platform::Js,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Platform::Gba => "Game Boy Advance",
            Platform::Gb => "Game Boy",
            Platform::Gbc => "Game Boy Color",
            Platform::Gbav => "Game Boy Advance Video",
            Platform::Pico8 => "PICO-8",
            Platform::Usagi => "Usagi",
            Platform::Js => "JavaScript",
            #[cfg(feature = "nds")]
            Platform::Nds => "Nintendo DS",
        }
    }

    pub fn dir_name(self) -> &'static str {
        match self {
            Platform::Gba => "GBA",
            Platform::Gb => "GB",
            Platform::Gbc => "GBC",
            Platform::Gbav => "GBAV",
            Platform::Pico8 => "PICO8",
            Platform::Usagi => "USAGI",
            Platform::Js => "JS",
            #[cfg(feature = "nds")]
            Platform::Nds => "NDS",
        }
    }

    pub fn hardware(self) -> Platform {
        match self {
            Platform::Gbav => Platform::Gba,
            p => p,
        }
    }

    pub fn extensions(self) -> &'static [&'static str] {
        match self {
            Platform::Gba | Platform::Gbav => &["gba"],
            Platform::Gb | Platform::Gbc => &["gb", "gbc"],
            Platform::Pico8 => &["p8", "png"],
            Platform::Usagi => &["usagi"],
            Platform::Js => &["jsgame"],
            #[cfg(feature = "nds")]
            Platform::Nds => &["nds"],
        }
    }

    pub fn picture(self) -> (u32, u32) {
        match self {
            Platform::Gba | Platform::Gbav => (240, 160),
            Platform::Gb | Platform::Gbc => (160, 144),
            Platform::Pico8 => (128, 128),
            Platform::Usagi | Platform::Js => (240, 160),
            #[cfg(feature = "nds")]
            Platform::Nds => (256, 192),
        }
    }

    pub fn accepts(self, path: &Path) -> bool {
        if self == Platform::Pico8 {
            return path
                .file_name()
                .and_then(|n| n.to_str())
                .map(str::to_ascii_lowercase)
                .is_some_and(|n| n.ends_with(".p8") || n.ends_with(".p8.png"));
        }
        path.extension()
            .and_then(|e| e.to_str())
            .is_some_and(|ext| {
                self.extensions()
                    .iter()
                    .any(|k| ext.eq_ignore_ascii_case(k))
            })
    }

    /// The file a game kept as a folder is started from, if `dir` is one.
    pub fn folder_game(self, dir: &Path) -> Option<std::path::PathBuf> {
        let main = dir.join(match self {
            Platform::Usagi => USAGI_MAIN,
            Platform::Js => JS_MAIN,
            _ => return None,
        });
        main.is_file().then_some(main)
    }
}

/// The script an Usagi game's folder is started from.
pub const USAGI_MAIN: &str = "main.lua";

/// The file a JavaScript game's folder is started from: it names the scripts to run.
pub const JS_MAIN: &str = "slot.json";
