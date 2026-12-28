use std::collections::HashMap;
use std::fmt;
use std::path::{Path, PathBuf};

use crate::gba::header_title_code;
use crate::platform::Platform;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Cart {
    pub platform: Platform,
    pub stem: String,
    pub rom: PathBuf,
    pub label: Option<PathBuf>,
    pub title: String,
    pub code: String,
    pub shell: Option<crate::ShellChoice>,
    /// The ink a blank cart's title is written in, when one was picked.
    pub marker: Option<[u8; 3]>,
}

/// The Super Game Boy: a cart on the SNES shelf with no file of its own. It goes in the SNES
/// slot and plays the Game Boy shelf's games.
pub const SGB_STEM: &str = "Super Game Boy";

impl Cart {
    pub fn is_sgb(&self) -> bool {
        self.platform == Platform::Snes && self.rom.as_os_str().is_empty()
    }

    pub fn read_header(&mut self) {
        if self.is_sgb() {
            return;
        }
        match self.platform {
            Platform::Gba => {
                if let Some((title, code)) = header_title_code(&self.rom) {
                    self.title = title;
                    self.code = code;
                }
            }
            Platform::Snes => {
                if let Some(title) = crate::snes::title(&self.rom) {
                    self.title = title;
                }
            }
            Platform::Md => {
                if let Some(title) = crate::md::title(&self.rom) {
                    self.title = title;
                }
            }
            // An iNES file names nothing; the file name is the title.
            Platform::Nes | Platform::Psx => {}
            Platform::Gb | Platform::Gbc => {
                if let Some(title) = crate::gb::title(&self.rom) {
                    self.title = title;
                }
            }
        }
    }
}

#[derive(Debug)]
pub enum StoreError {
    Io(std::io::Error),
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoreError::Io(e) => write!(f, "io: {e}"),
        }
    }
}

impl std::error::Error for StoreError {}

impl From<std::io::Error> for StoreError {
    fn from(e: std::io::Error) -> Self {
        StoreError::Io(e)
    }
}

/// Where the disc number of a PlayStation file name sits: the end of the "(Disc " part and the
/// number. Accepts "(Disc 2)", "[Disc 2]", "(CD 2)", "Disc2", "CD2", the last one in the name.
pub fn disc_marker(stem: &str) -> Option<(usize, u32)> {
    let low = stem.to_ascii_lowercase();
    let mut best = None;
    for word in ["disc", "cd"] {
        for (i, _) in low.match_indices(word) {
            let before_ok = i == 0 || !low.as_bytes()[i - 1].is_ascii_alphanumeric();
            let mut j = i + word.len();
            if low[j..].starts_with(' ') {
                j += 1;
            }
            let digits: String = low[j..].chars().take_while(char::is_ascii_digit).collect();
            if !before_ok || digits.is_empty() {
                continue;
            }
            let end = j + digits.len();
            if low[end..].chars().next().is_some_and(|c| c.is_ascii_alphanumeric()) {
                continue;
            }
            if let Ok(n) = digits.parse() {
                if best.is_none_or(|(h, _)| j > h) {
                    best = Some((j, n));
                }
            }
        }
    }
    best
}

/// The disc number in a PlayStation file name, such as "(Disc 2)" or "[Disc 2]".
pub fn disc_number(stem: &str) -> Option<u32> {
    disc_marker(stem).map(|(_, n)| n)
}

/// The sibling discs of a multi-disc game, in order: every file of the same kind in the folder
/// whose name differs from the given disc's only in its disc number.
pub fn sibling_discs(rom: &Path) -> Vec<PathBuf> {
    let (Some(dir), Some(stem), Some(ext)) = (
        rom.parent(),
        rom.file_stem().and_then(|s| s.to_str()),
        rom.extension().and_then(|s| s.to_str()),
    ) else {
        return vec![rom.to_path_buf()];
    };
    let Some((head_end, _)) = disc_marker(stem) else {
        return vec![rom.to_path_buf()];
    };
    let head = &stem[..head_end];
    let mut found: Vec<(u32, PathBuf)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case(ext))
        })
        .filter_map(|p| {
            let st = p.file_stem()?.to_str()?;
            let (end, n) = disc_marker(st)?;
            let same = end == head_end && st[..end].eq_ignore_ascii_case(head);
            same.then_some((n, p))
        })
        .collect();
    found.sort();
    if found.is_empty() {
        return vec![rom.to_path_buf()];
    }
    found.into_iter().map(|(_, p)| p).collect()
}

/// The files a cue sheet names (the .bin tracks), as written in it.
pub fn cue_files(cue: &Path) -> Vec<String> {
    let text = std::fs::read(cue).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
    text.lines()
        .filter_map(|l| {
            let l = l.trim();
            let rest = l.get(..4).filter(|w| w.eq_ignore_ascii_case("file")).and(l.get(4..))?.trim_start();
            let name = match rest.strip_prefix('"') {
                Some(q) => q.split('"').next()?,
                None => rest.split_whitespace().next()?,
            };
            Some(name.to_string())
        })
        .collect()
}

/// The files of one disc: the disc itself and the tracks its cue sheet names.
pub fn disc_files(disc: &Path) -> Vec<PathBuf> {
    let dir = disc.parent().map(Path::to_path_buf).unwrap_or_default();
    let mut out = Vec::new();
    if disc.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("cue")) {
        for f in cue_files(disc) {
            let path = dir.join(&f);
            if !f.contains(['/', '\\']) && path.is_file() && !out.contains(&path) {
                out.push(path);
            }
        }
    }
    out.push(disc.to_path_buf());
    out
}

/// Every file of a PlayStation game: all its discs and the tracks their cue sheets name.
pub fn game_files(rom: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    for disc in sibling_discs(rom) {
        for f in disc_files(&disc) {
            if !out.contains(&f) {
                out.push(f);
            }
        }
    }
    out
}

/// The folders a platform's games are read from: its own, and for the Genesis / Mega Drive also
/// the other names people give it (Roy: GEN, Genesis, MegaDrive), whatever their case.
pub fn platform_dirs(root: &Path, platform: Platform) -> Vec<PathBuf> {
    let games = root.join("Games");
    let own = games.join(platform.dir_name());
    if platform != Platform::Md {
        return vec![own];
    }
    const NAMES: [&str; 5] = ["md", "gen", "genesis", "megadrive", "mega drive"];
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(&games)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_name().to_str().is_some_and(|n| NAMES.contains(&n.to_ascii_lowercase().as_str())))
        .map(|e| e.path())
        .collect();
    dirs.sort();
    if dirs.is_empty() {
        dirs.push(own);
    }
    dirs
}

pub fn scan(root: &Path) -> Result<Vec<Cart>, StoreError> {
    let read = |file: &str| std::fs::read_to_string(root.join(file)).unwrap_or_default();
    let shells = crate::cart_shell::layered(
        &read(crate::CART_SHELL_FILE),
        &read(crate::LABELS_SHELL_FILE),
    );
    let markers = crate::markers(&read(crate::CART_MARKER_FILE));
    let mut carts = Vec::new();
    for platform in Platform::ALL {
        let entries = platform_dirs(root, platform).into_iter().flat_map(|dir| match std::fs::read_dir(&dir) {
            Ok(d) => Some(d),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => {
                eprintln!("slot: scan: {}: {e}", dir.display());
                None
            }
        });
        let entries = entries.flatten();
        let labels_dir = root.join("Labels").join(platform.dir_name());
        let labels = listing(&labels_dir);
        for entry in entries {
            let Ok(entry) = entry else {
                continue;
            };
            let rom = entry.path();
            if is_hidden(&rom) || !platform.accepts(&rom) || !is_file(&entry) {
                continue;
            }
            let Some(stem) = rom.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            // A multi-disc game is one cd on the shelf: its first disc stands for it (Disc 1, or the
            // next one when Disc 1 was deleted).
            if platform == Platform::Psx && disc_number(stem).is_some_and(|n| n > 1) && sibling_discs(&rom).first().is_some_and(|first| *first != rom) {
                continue;
            }
            let label = labels
                .get(&format!("{stem}.png").to_lowercase())
                .map(|name| labels_dir.join(name));
            carts.push(Cart {
                platform,
                stem: stem.to_string(),
                title: String::new(),
                code: String::new(),
                shell: shells.get(&crate::cart_shell::key(stem)).copied(),
                marker: markers.get(&crate::cart_shell::key(stem)).copied(),
                label,
                rom,
            });
        }
    }
    // The Super Game Boy stands on the SNES shelf whenever there are Game Boy games to play in it.
    let gb = carts.iter().any(|c| c.platform == Platform::Gb);
    let taken = carts
        .iter()
        .any(|c| c.platform == Platform::Snes && c.stem.eq_ignore_ascii_case(SGB_STEM));
    if gb && !taken {
        carts.push(Cart {
            platform: Platform::Snes,
            stem: SGB_STEM.to_string(),
            title: SGB_STEM.to_string(),
            code: String::new(),
            shell: shells.get(&crate::cart_shell::key(SGB_STEM)).copied(),
            marker: None,
            label: None,
            rom: PathBuf::new(),
        });
    }
    carts.sort_by(|a, b| {
        (a.platform as u8, sort_key(&a.stem)).cmp(&(b.platform as u8, sort_key(&b.stem)))
    });
    Ok(carts)
}

pub fn listing(dir: &Path) -> HashMap<String, String> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return HashMap::new();
    };
    entries
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|name| !name.starts_with('.'))
        .map(|name| (name.to_lowercase(), name))
        .collect()
}

fn is_file(entry: &std::fs::DirEntry) -> bool {
    match entry.file_type() {
        Ok(t) if t.is_symlink() => entry.path().is_file(),
        Ok(t) => t.is_file(),
        Err(_) => false,
    }
}

/// The name a title files under: a leading "The ", "A " or "An " (whole word, something after it) does not count.
fn filed_as(stem: &str) -> &str {
    let t = stem.trim_start();
    for art in ["the", "an", "a"] {
        if let Some(head) = t.get(..art.len()) {
            let rest = &t[art.len()..];
            if head.eq_ignore_ascii_case(art) && rest.starts_with(char::is_whitespace) && !rest.trim().is_empty() {
                return rest.trim_start();
            }
        }
    }
    stem
}

pub fn sort_key(stem: &str) -> (u8, String) {
    let name = filed_as(stem);
    // Two files that file alike keep a fixed order: the plain one first.
    (group_of(name), format!("{}\0{}", name.to_uppercase(), stem.to_uppercase()))
}

fn group_of(stem: &str) -> u8 {
    match stem.chars().find(|c| !c.is_whitespace()) {
        Some(c) if c.is_ascii_digit() => 0,
        Some(c) if c.is_alphabetic() => 1,
        _ => 2,
    }
}

pub fn initial(stem: &str) -> char {
    let name = filed_as(stem);
    match group_of(name) {
        1 => name
            .chars()
            .find(|c| !c.is_whitespace())
            .and_then(|c| c.to_uppercase().next())
            .unwrap_or('#'),
        _ => '#',
    }
}

pub fn is_hidden(p: &Path) -> bool {
    p.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.starts_with('.'))
}

#[cfg(test)]
mod disc_name_tests {
    use super::disc_number;

    #[test]
    fn disc_names() {
        assert_eq!(disc_number("Game (Disc 2)"), Some(2));
        assert_eq!(disc_number("Game [Disc 1]"), Some(1));
        assert_eq!(disc_number("Game (CD2) (Rev A)"), Some(2));
        assert_eq!(disc_number("Game Disc3"), Some(3));
        assert_eq!(disc_number("Discworld"), None);
        assert_eq!(disc_number("Game"), None);
    }
}
