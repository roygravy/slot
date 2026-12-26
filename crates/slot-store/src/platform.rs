use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

/// Set when the clock's zone is in North America: the Mega Drive is then called Genesis.
static AMERICA: AtomicBool = AtomicBool::new(false);

pub fn set_america(on: bool) {
    AMERICA.store(on, Ordering::Relaxed);
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Platform {
    #[default]
    Gba,
    Gb,
    Gbc,
    Nes,
    Snes,
    Psx,
    /// Sega Genesis / Mega Drive: one console, the name follows the device's region.
    Md,
}

/// A TV console's frame: its 256 columns as the composite signal smears them, which the
/// core's NTSC filter draws 602 wide.
pub const TV_CANVAS: (u32, u32) = (602, 224);

/// The PlayStation's frame: 4:3 across the whole screen; the core's 256 to 640 columns are stretched to it.
pub const PSX_CANVAS: (u32, u32) = (640, 480);

/// The Genesis' frame: its widest mode, 320 by 224; the 256 column games are centred in it.
pub const MD_CANVAS: (u32, u32) = (320, 224);

impl Platform {
    pub const ALL: [Platform; 7] = [
        Platform::Gb,
        Platform::Gbc,
        Platform::Gba,
        Platform::Nes,
        Platform::Snes,
        Platform::Md,
        Platform::Psx,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Platform::Gba => "Game Boy Advance",
            Platform::Gb => "Game Boy",
            Platform::Gbc => "Game Boy Color",
            Platform::Nes => "NES",
            Platform::Snes => "Super Nintendo",
            Platform::Psx => "PlayStation",
            Platform::Md if AMERICA.load(Ordering::Relaxed) => "Genesis",
            Platform::Md => "Mega Drive",
        }
    }

    pub fn dir_name(self) -> &'static str {
        match self {
            Platform::Gba => "GBA",
            Platform::Gb => "GB",
            Platform::Gbc => "GBC",
            Platform::Nes => "NES",
            Platform::Snes => "SNES",
            Platform::Psx => "PSX",
            Platform::Md => "MD",
        }
    }

    pub fn extensions(self) -> &'static [&'static str] {
        match self {
            Platform::Gba => &["gba"],
            Platform::Gb | Platform::Gbc => &["gb", "gbc"],
            Platform::Nes => &["nes"],
            Platform::Snes => &["sfc", "smc"],
            Platform::Psx => &["cue", "chd", "pbp", "iso", "img", "m3u"],
            Platform::Md => &["md", "gen", "bin", "smd"],
        }
    }

    pub fn picture(self) -> (u32, u32) {
        match self {
            Platform::Gba => (240, 160),
            Platform::Gb | Platform::Gbc => (160, 144),
            Platform::Nes | Platform::Snes => TV_CANVAS,
            Platform::Psx => PSX_CANVAS,
            Platform::Md => MD_CANVAS,
        }
    }

    /// The frame every picture is drawn into: the Game Boys share the GBA's, centred in it;
    /// the TV consoles have their own, a 4:3 picture that fills the screen.
    pub fn canvas(self) -> (u32, u32) {
        match self {
            Platform::Gba | Platform::Gb | Platform::Gbc => (240, 160),
            Platform::Nes | Platform::Snes => TV_CANVAS,
            Platform::Psx => PSX_CANVAS,
            Platform::Md => MD_CANVAS,
        }
    }

    /// A TV console: its picture fills the screen, with no handheld's LCD around it.
    pub fn tv(self) -> bool {
        matches!(self, Platform::Nes | Platform::Snes | Platform::Psx | Platform::Md)
    }

    pub fn accepts(self, path: &Path) -> bool {
        path.extension()
            .and_then(|e| e.to_str())
            .is_some_and(|ext| {
                self.extensions()
                    .iter()
                    .any(|k| ext.eq_ignore_ascii_case(k))
            })
    }
}
