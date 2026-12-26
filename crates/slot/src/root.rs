use std::path::{Path, PathBuf};

pub const DIRS: [&str; 37] = [
    "BIOS",
    "Config",
    "Games",
    "Games/GBA",
    "Games/GB",
    "Games/GBC",
    "Games/NES",
    "Games/SNES",
    "Games/PSX",
    "Games/MD",
    "Labels",
    "Labels/GBA",
    "Labels/GB",
    "Labels/GBC",
    "Labels/NES",
    "Labels/SNES",
    "Labels/PSX",
    "Labels/MD",
    "Logs",
    "Saves",
    "Saves/GBA",
    "Saves/GB",
    "Saves/GBC",
    "Saves/NES",
    "Saves/SNES",
    "Saves/PSX",
    "Saves/MD",
    "States",
    "States/GBA",
    "States/GB",
    "States/GBC",
    "States/NES",
    "States/SNES",
    "States/PSX",
    "States/MD",
    "System",
    "Wallpapers",
];

pub fn ensure(root: &Path) {
    // The PlayStation's folders were called PS for a short while: they move to PSX, games and all.
    for top in ["Games", "Labels", "Saves", "States"] {
        let (old, new) = (root.join(top).join("PS"), root.join(top).join("PSX"));
        if old.is_dir() && !new.exists() {
            let _ = std::fs::rename(&old, &new);
        }
    }
    // The Mega Drive's folders were spelled out for a day: they move to MD like the others' abbreviations.
    for top in ["Games", "Labels", "Saves", "States"] {
        let (old, new) = (root.join(top).join("Mega Drive"), root.join(top).join("MD"));
        if old.is_dir() && !new.exists() {
            let _ = std::fs::rename(&old, &new);
        }
    }
    for sub in DIRS {
        let _ = std::fs::create_dir_all(root.join(sub));
    }
    if let Err(e) = slot_store::move_config(root) {
        eprintln!("slot: config: {e}");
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

pub fn logs_dir(root: &Path) -> PathBuf {
    root.join("Logs")
}

pub fn saves_dir(root: &Path) -> PathBuf {
    root.join("Saves")
}
