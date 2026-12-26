//! The Genesis / Mega Drive cart's header: its title, and the region that says which cart it came in.

use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

const HEADER: u64 = 0x100;
const DOMESTIC: usize = 0x20;
const OVERSEAS: usize = 0x50;
const TITLE_LEN: usize = 48;
const REGION: usize = 0xf0;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Region {
    /// The American and European cart, which share a shape.
    West,
    /// The Japanese Mega Drive cart, with the ribbed grips.
    Japan,
}

/// The 256 byte header at 0x100: from a plain ROM, or from an interleaved .smd (a 512 byte
/// header, then 16 KB blocks holding the odd bytes in their first half, the even in the second).
fn header(rom: &Path) -> Option<[u8; 256]> {
    let mut f = std::fs::File::open(rom).ok()?;
    let mut buf = [0u8; 256];
    f.seek(SeekFrom::Start(HEADER)).ok()?;
    f.read_exact(&mut buf).ok()?;
    if buf[..4] == *b"SEGA" || buf[1..5] == *b"SEGA" {
        return Some(buf);
    }
    let mut block = vec![0u8; 0x4000];
    f.seek(SeekFrom::Start(512)).ok()?;
    f.read_exact(&mut block).ok()?;
    for (i, b) in buf.iter_mut().enumerate() {
        let at = HEADER as usize + i;
        *b = if at % 2 == 0 { block[0x2000 + at / 2] } else { block[at / 2] };
    }
    (buf[..4] == *b"SEGA" || buf[1..5] == *b"SEGA").then_some(buf)
}

fn text(bytes: &[u8]) -> Option<String> {
    let t: String = bytes
        .iter()
        .map(|&b| if b.is_ascii_graphic() || b == b' ' { b as char } else { ' ' })
        .collect();
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    (!t.is_empty()).then_some(t)
}

pub fn title(rom: &Path) -> Option<String> {
    let h = header(rom)?;
    text(&h[OVERSEAS..OVERSEAS + TITLE_LEN]).or_else(|| text(&h[DOMESTIC..DOMESTIC + TITLE_LEN]))
}

/// Sonic & Knuckles, the lock-on cart, by the name in its header; read once per file.
pub fn cached_is_sk(rom: &Path) -> bool {
    use std::collections::HashMap;
    use std::path::PathBuf;
    use std::sync::{Mutex, OnceLock};
    static SEEN: OnceLock<Mutex<HashMap<PathBuf, bool>>> = OnceLock::new();
    let seen = SEEN.get_or_init(Default::default);
    if let Some(r) = seen.lock().ok().and_then(|m| m.get(rom).copied()) {
        return r;
    }
    let r = title(rom).is_some_and(|t| {
        let t = t.to_ascii_uppercase();
        t.contains("SONIC & KNUCKLES") || t.contains("SONIC AND KNUCKLES")
    });
    if let Ok(mut m) = seen.lock() {
        m.insert(rom.to_path_buf(), r);
    }
    r
}

/// Sonic the Hedgehog 1, 2 or 3: the carts that lock on to Sonic & Knuckles. A zipped one
/// is left out, as the core cannot lock on to it.
pub fn cached_is_sonic(rom: &Path) -> bool {
    use std::collections::HashMap;
    use std::path::PathBuf;
    use std::sync::{Mutex, OnceLock};
    static SEEN: OnceLock<Mutex<HashMap<PathBuf, bool>>> = OnceLock::new();
    let seen = SEEN.get_or_init(Default::default);
    if let Some(r) = seen.lock().ok().and_then(|m| m.get(rom).copied()) {
        return r;
    }
    let zipped = rom.extension().is_some_and(|e| e.eq_ignore_ascii_case("zip") || e.eq_ignore_ascii_case("7z"));
    let r = !zipped
        && title(rom).is_some_and(|t| {
            let t = t.to_ascii_uppercase();
            t.contains("SONIC THE HEDGEHOG") && !t.contains("SPINBALL") && !t.contains("KNUCKLES")
        });
    if let Ok(mut m) = seen.lock() {
        m.insert(rom.to_path_buf(), r);
    }
    r
}

/// The cart's shape, as `region` finds it, read once per file: the shelf and the slot ask every frame.
pub fn cached_region(rom: &Path) -> Region {
    use std::collections::HashMap;
    use std::path::PathBuf;
    use std::sync::{Mutex, OnceLock};
    static SEEN: OnceLock<Mutex<HashMap<PathBuf, Region>>> = OnceLock::new();
    let seen = SEEN.get_or_init(Default::default);
    if let Some(r) = seen.lock().ok().and_then(|m| m.get(rom).copied()) {
        return r;
    }
    let r = region(rom);
    if let Ok(mut m) = seen.lock() {
        m.insert(rom.to_path_buf(), r);
    }
    r
}

/// The cart's shape, from the region in the file name, else from the header: only a game sold
/// in Japan alone comes in the Japanese cart.
pub fn region(rom: &Path) -> Region {
    let stem = rom.file_stem().and_then(|s| s.to_str()).unwrap_or_default();
    region_of_name(stem).unwrap_or_else(|| match header(rom) {
        Some(h) => region_of_codes(&h[REGION..REGION + 3]),
        None => Region::West,
    })
}

fn region_of_codes(codes: &[u8]) -> Region {
    let c: Vec<u8> = codes.iter().map(u8::to_ascii_uppercase).filter(|b| *b != b' ').collect();
    if c.iter().any(|b| matches!(b, b'U' | b'E')) {
        return Region::West;
    }
    if c.contains(&b'J') {
        return Region::Japan;
    }
    // The newer one character code is a bit field: 1 Japan, 4 Americas, 8 Europe.
    match c.first().and_then(|b| (*b as char).to_digit(16)) {
        Some(n) if n & 0xc == 0 && n & 1 != 0 => Region::Japan,
        _ => Region::West,
    }
}

/// The region a No-Intro or GoodTools name gives, the first one named winning.
pub fn region_of_name(stem: &str) -> Option<Region> {
    let tags = stem
        .split(['(', ')', '[', ']'])
        .skip(1)
        .step_by(2)
        .flat_map(|tag| tag.split(',').map(str::trim));
    for tag in tags {
        match tag.to_ascii_lowercase().as_str() {
            "japan" | "j" | "jp" | "asia" | "korea" => return Some(Region::Japan),
            "usa" | "u" | "us" | "europe" | "e" | "eu" | "world" | "w" | "ue" | "brazil" | "canada"
            | "germany" | "france" | "spain" | "italy" | "australia" | "sweden" | "netherlands" => {
                return Some(Region::West)
            }
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_says_which_cart() {
        assert_eq!(region_of_name("Sonic The Hedgehog 2 (World)"), Some(Region::West));
        assert_eq!(region_of_name("Sonic The Hedgehog 2 (Japan)"), Some(Region::Japan));
        assert_eq!(region_of_name("Streets of Rage (USA, Europe)"), Some(Region::West));
        assert_eq!(region_of_name("Homebrew"), None);
    }

    #[test]
    fn the_header_says_which_cart() {
        assert_eq!(region_of_codes(b"J  "), Region::Japan);
        assert_eq!(region_of_codes(b"JUE"), Region::West);
        assert_eq!(region_of_codes(b"1  "), Region::Japan);
        assert_eq!(region_of_codes(b"F  "), Region::West);
        assert_eq!(region_of_codes(b"   "), Region::West);
    }
}

/// The plain ROM of an interleaved .smd (what RetroAchievements hashes): the 512 byte header
/// dropped, each 16 KB block's odd bytes (first half) and even bytes (second half) woven back.
/// Any other file comes back as it is.
pub fn plain_rom(bytes: Vec<u8>) -> Vec<u8> {
    let interleaved = bytes.len() > 512
        && (bytes.len() - 512) % 0x4000 == 0
        && bytes.get(0x100..0x104) != Some(b"SEGA".as_slice())
        && bytes.get(0x101..0x105) != Some(b"SEGA".as_slice());
    if !interleaved {
        return bytes;
    }
    let mut out = Vec::with_capacity(bytes.len() - 512);
    for block in bytes[512..].chunks(0x4000) {
        for i in 0..0x2000 {
            out.push(block[0x2000 + i]);
            out.push(block[i]);
        }
    }
    out
}

#[cfg(test)]
mod plain_tests {
    use super::plain_rom;

    #[test]
    fn smd_is_woven_back_and_plain_stays() {
        let mut rom: Vec<u8> = (0..0x4000u32).map(|i| (i * 7 + i / 256) as u8).collect();
        rom[0x100..0x104].copy_from_slice(b"SEGA");
        let mut smd = vec![0u8; 512];
        let (mut odd, mut even) = (Vec::new(), Vec::new());
        for (i, b) in rom.iter().enumerate() {
            if i % 2 == 0 { even.push(*b) } else { odd.push(*b) }
        }
        smd.extend(odd);
        smd.extend(even);
        assert_eq!(plain_rom(smd), rom);
        assert_eq!(plain_rom(rom.clone()), rom);
    }
}
