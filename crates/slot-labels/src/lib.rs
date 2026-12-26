//! Missing cartridge labels, prepared on a caller's worker thread. A ROM's checksum finds its
//! label in the artwork pack, when the card has one, then in an index of LaunchBox cart fronts
//! built into slot; only carts neither knows are searched for on LaunchBox by a cleaned
//! filename. No ROM data leaves the device.
mod artwork;
mod catalog;
mod manual;
pub mod cheats;
mod pack;
mod source;

pub use source::Game;

/// What the examples need to build the LaunchBox index and the artwork pack the way the device
/// reads them.
#[doc(hidden)]
pub mod build {
    pub use crate::artwork::cart_label_jpeg;
    pub use crate::pack::{write as write_pack, FILE as PACK};
    pub use crate::source::{normalize, platforms, rank, title, PHOTO, RENDER};
}

use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

use slot_store::{Cart, Platform};

#[derive(Debug)]
pub enum Error {
    Network(String),
    Unavailable(String),
    Image(String),
    Storage(std::io::Error),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Network(s) | Self::Unavailable(s) | Self::Image(s) => f.write_str(s),
            Self::Storage(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for Error {}
impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Self::Storage(e)
    }
}

/// The size a label is prepared at: the label well slot draws on that platform's cart.
pub fn label_size(platform: Platform) -> (u32, u32) {
    match platform {
        Platform::Gba => (264, 136),
        Platform::Gb => (220, 195),
        // The NES label is tall; the SNES one is the NTSC sticker, which the shelf crops to the
        // flatter PAL sticker when the cart takes that mould.
        Platform::Nes => (141, 228),
        Platform::Snes => (224, 102),
        Platform::Gbc => (223, 199),
        // A cd label is square, the cd's own size.
        Platform::Psx => (360, 360),
        // The Genesis sticker: its well less the margin round it.
        Platform::Md => (234, 187),
    }
}

trait Transport {
    fn get(&mut self, url: &str) -> Result<Vec<u8>, Error>;
}

struct Http(ureq::Agent);
impl Transport for Http {
    fn get(&mut self, url: &str) -> Result<Vec<u8>, Error> {
        let deadline = std::time::Instant::now() + Duration::from_secs(15);
        let mut url = url.to_owned();
        // Gallery IDs redirect to canonical titles. Follow a bounded number of redirects,
        // validating every destination and sharing one timeout across the whole transfer.
        for _ in 0..3 {
            if !source::allowed_url(&url) && !manual::allowed_url(&url) {
                return Err(Error::Unavailable("unsupported artwork URL".into()));
            }
            let remaining = deadline
                .checked_duration_since(std::time::Instant::now())
                .ok_or_else(|| Error::Network("artwork request timed out".into()))?;
            let mut response = self
                .0
                .get(&url)
                .config()
                .timeout_global(Some(remaining))
                .build()
                .call()
                .map_err(|e| match e {
                    // Only a page that is really gone counts as "not there"; any other
                    // refusal may pass, so it is tried again later.
                    ureq::Error::StatusCode(code) if code == 404 || code == 410 => {
                        Error::Unavailable(e.to_string())
                    }
                    _ => Error::Network(e.to_string()),
                })?;
            if response.status().is_redirection() {
                let location = response
                    .headers()
                    .get("location")
                    .and_then(|v| v.to_str().ok())
                    .ok_or_else(|| Error::Unavailable("artwork redirect has no location".into()))?;
                url = if location.starts_with('/') && !location.starts_with("//") {
                    let host = if url.starts_with("https://images.launchbox-app.com/") {
                        "https://images.launchbox-app.com"
                    } else {
                        "https://gamesdb.launchbox-app.com"
                    };
                    format!("{host}{location}")
                } else {
                    location.to_owned()
                };
                continue;
            }
            return response
                .body_mut()
                .with_config()
                .limit(16 * 1024 * 1024)
                .read_to_vec()
                .map_err(|e| Error::Network(e.to_string()));
        }
        Err(Error::Unavailable("too many artwork redirects".into()))
    }
}

impl Http {
    /// Part of a file: `range` as in the Range header ("bytes=0-99", "bytes=-4096"), with the
    /// whole file's size. The manuals are large; a cover is a small part of one.
    fn range(&mut self, url: &str, range: &str) -> Result<(Vec<u8>, u64), Error> {
        let mut url = url.to_owned();
        let mut response = None;
        // archive.org sends a download on to one of its file servers.
        for _ in 0..3 {
            if !manual::allowed_url(&url) {
                return Err(Error::Unavailable("unsupported manual URL".into()));
            }
            let r = self
                .0
                .get(&url)
                .header("Range", range)
                .config()
                .timeout_global(Some(Duration::from_secs(20)))
                .build()
                .call()
                .map_err(|e| match e {
                    ureq::Error::StatusCode(code) if (400..500).contains(&code) && code != 408 && code != 429 => {
                        Error::Unavailable(e.to_string())
                    }
                    _ => Error::Network(e.to_string()),
                })?;
            if r.status().is_redirection() {
                let Some(next) = r.headers().get("location").and_then(|v| v.to_str().ok()) else {
                    return Err(Error::Unavailable("manual redirect has no location".into()));
                };
                url = next.to_owned();
                continue;
            }
            response = Some(r);
            break;
        }
        let Some(mut response) = response else { return Err(Error::Unavailable("too many manual redirects".into())) };
        let total = response
            .headers()
            .get("content-range")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.rsplit('/').next())
            .and_then(|v| v.trim().parse().ok());
        let Some(total) = total else {
            return Err(Error::Unavailable("manual host sends no parts".into()));
        };
        let body = response
            .body_mut()
            .with_config()
            .limit(13 * 1024 * 1024)
            .read_to_vec()
            .map_err(|e| Error::Network(e.to_string()))?;
        Ok((body, total))
    }
}

pub struct Downloader {
    http: Http,
    // Cache resolved source URLs, not decoded images. A failed image transfer or SD write
    // should retry that image without repeating title searches and gallery downloads.
    sources: HashMap<String, Vec<String>>,
}

impl Default for Downloader {
    fn default() -> Self {
        Self {
            http: Http(
                ureq::Agent::config_builder()
                    .timeout_global(Some(Duration::from_secs(15)))
                    .max_redirects(0)
                    .user_agent(concat!(
                        "slot/",
                        env!("CARGO_PKG_VERSION"),
                        " cartridge-labels"
                    ))
                    .build()
                    .into(),
            ),
            sources: HashMap::new(),
        }
    }
}

/// One version of a cart's label: a cart front LaunchBox holds, cut to the label.
pub struct Version {
    /// A fanart render of the cart rather than a photo of one.
    pub render: bool,
    /// LaunchBox's name for the region, empty when it gives none.
    pub region: String,
    pub png: Vec<u8>,
}

/// At most this many versions are fetched for one cart.
const VERSIONS: usize = 8;

impl Downloader {
    /// Every version of the cart's label LaunchBox holds, best first. Blocking; call only on a
    /// background worker.
    pub fn versions(&mut self, cart: &Cart) -> Result<Vec<Version>, Error> {
        versions(&mut self.http, cart, 1)
    }

    /// The same, each cut `times` as large as the shelf's, for the phone: cut again from the
    /// original, never enlarged.
    pub fn versions_at(&mut self, cart: &Cart, times: u32) -> Result<Vec<Version>, Error> {
        versions(&mut self.http, cart, times)
    }

    /// The label the card has, `kept`, cut again from its cart front at `times` the shelf's size,
    /// for a sharp picture on the phone. Blocking.
    pub fn large(&mut self, cart: &Cart, kept: &[u8], times: u32) -> Result<Vec<u8>, Error> {
        if cart.platform == Platform::Psx {
            return Err(Error::Unavailable("a cd's label is large already".into()));
        }
        let known = catalog::crc32(&cart.rom).map(|crc| catalog::lookup(catalog::INDEX, crc)).unwrap_or_default();
        let mut last = Error::Unavailable("no cartridge artwork".into());
        let mut tried = Vec::new();
        for url in known {
            match self.http.get(&url).and_then(|b| artwork::prepare_large(&b, cart.platform, kept, times)) {
                Ok(png) => return Ok(png),
                Err(e @ Error::Network(_)) => return Err(e),
                Err(e) => last = e,
            }
            tried.push(url);
        }
        for (_, _, url) in source::all_fronts(&mut self.http, cart)?.into_iter().filter(|f| !tried.contains(&f.2)).take(VERSIONS) {
            match self.http.get(&url).and_then(|b| artwork::prepare_large(&b, cart.platform, kept, times)) {
                Ok(png) => return Ok(png),
                Err(e) => last = e,
            }
        }
        Err(last)
    }

    /// The games a search for the words typed finds for the cart's shelf. Blocking.
    pub fn search(&mut self, query: &str, platform: Platform) -> Result<Vec<Game>, Error> {
        source::search(&mut self.http, query, platform)
    }

    /// Every version of the label of a game picked from a search, best first. Blocking.
    pub fn versions_of(&mut self, cart: &Cart, game: u64) -> Result<Vec<Version>, Error> {
        self.versions_of_at(cart, game, 1)
    }

    /// The same, each cut `times` as large as the shelf's.
    pub fn versions_of_at(&mut self, cart: &Cart, game: u64, times: u32) -> Result<Vec<Version>, Error> {
        let fronts = source::fronts_of(&mut self.http, cart, game)?;
        cut(&mut self.http, cart, fronts, times)
    }

    /// The game's manual cover (Roy 19-nov): its clear logo from LaunchBox on the box's
    /// colour, beside the console's `band`, with `text` (INSTRUCTION MANUAL, white on clear)
    /// under it; kept in System/Cache/Manual. Blocking; call only on a worker.
    pub fn make_cover(
        &mut self,
        root: &Path,
        cart: &Cart,
        band: Option<&[u8]>,
        text: &[u8],
        size: (u32, u32),
        chosen: Option<&[u8]>,
    ) -> Result<PathBuf, Error> {
        let target = manual_path(root, cart);
        if target.try_exists()? {
            return Ok(target);
        }
        // The real manual's cover, where a scan of it is kept (Roy 19-nov).
        // The SNES manual wears the cart's label instead (Roy 19-nov): the scans stand upright.
        let found = if cart.platform == Platform::Snes { Ok(None) } else { self.manual_cover(root, cart) };
        match found {
            Ok(Some(scan)) => {
                if let Some(dir) = std::env::var_os("SLOT_DUMP_SCAN") {
                    let _ = std::fs::write(Path::new(&dir).join(format!("{}.scan", cart.stem)), &scan);
                }
                // GB, GBC and GBA covers wear our own band and corner; the Pokémon Trainer's
                // Guides (Red and Blue's leather one too) have none of their own and fill the page.
                let name = cart.stem.to_lowercase();
                let bandless = name.starts_with("pokemon - ") && cart.platform != Platform::Gba;
                // A square scan (some Game Boy manuals) is the PlayStation's square page, whole;
                // so is a manual with no strip of its own (the Pokémon ones). Roy 7-dec.
                let square = band.is_some() && artwork::scan_is_square(&scan, size);
                let size = if square { (size.1, size.1) } else { size };
                let png = match band {
                    Some(_) if square || bandless => artwork::manual_scan(&scan, size, cart.platform),
                    Some(band) => {
                        let leg = if cart.platform == Platform::Gb { 0.075 } else { 0.055 };
                        artwork::manual_scan_band(&scan, size, band, !bandless, cart.platform == Platform::Gba, cart.platform == Platform::Gbc, manual_corner(&cart.stem), leg)
                    }
                    _ => artwork::manual_scan(&scan, size, cart.platform),
                };
                if let Ok(png) = png {
                    publish(&target, &png)?;
                    return Ok(target);
                }
            }
            Ok(None) => {}
            Err(e @ Error::Network(_)) => return Err(e),
            Err(e) => {
                if std::env::var_os("SLOT_DEBUG_MANUAL").is_some() {
                    eprintln!("manual {}: {e}", cart.stem);
                }
            }
        }
        if cart.platform == Platform::Snes {
            // The SNES manual wears the cart's label (Roy 19-nov): the very version the cart
            // wears, found again in full size; with none chosen, the wide PAL one.
            let urls = source::pal_fronts(&mut self.http, cart)?;
            let mut scans = Vec::new();
            for url in urls.into_iter().take(if chosen.is_some() { VERSIONS } else { 3 }) {
                match self.http.get(&url) {
                    Ok(scan) => scans.push(scan),
                    Err(e @ Error::Network(_)) if scans.is_empty() => return Err(e),
                    Err(_) => {}
                }
                if chosen.is_none() && !scans.is_empty() {
                    break;
                }
            }
            if let Some(chosen) = chosen {
                scans.sort_by_key(|scan| artwork::unlike(scan, chosen, cart.platform).unwrap_or(u64::MAX));
            }
            let mut last = Error::Unavailable("no cartridge artwork".into());
            for scan in scans {
                match artwork::manual_label(&scan, text, size, cart.platform) {
                    Ok(png) => {
                        publish(&target, &png)?;
                        return Ok(target);
                    }
                    Err(e) => last = e,
                }
            }
            return Err(last);
        }
        let (logo, boxart) = source::manual_urls(&mut self.http, cart)?;
        let Some(logo) = logo else {
            return Err(Error::Unavailable("no clear logo".into()));
        };
        let logo = self.http.get(&logo)?;
        let boxart = match boxart {
            Some(url) => self.http.get(&url).ok(),
            None => None,
        };
        let leg = if cart.platform == Platform::Gb { 0.075 } else { 0.055 };
        let png = artwork::manual(Some(&logo), boxart.as_deref(), band, text, size, manual_corner(&cart.stem), leg, cart.platform == Platform::Nes)?;
        publish(&target, &png)?;
        Ok(target)
    }

    /// The achievements manual's cover and page art (Roy 26-nov), made from the game's clear
    /// logo and picture on LaunchBox and kept in System/Cache/Achievements. Blocking.
    pub fn achievement_art(&mut self, root: &Path, cart: &Cart, base: &[u8], band: u32, text: &[u8], page: (u32, u32)) -> Result<(Option<PathBuf>, Option<PathBuf>), Error> {
        let (cover, art) = achievement_paths(root, cart);
        let none = cover.with_extension("none");
        if cover.try_exists()? || none.try_exists()? {
            return Ok((cover.is_file().then_some(cover), art.is_file().then_some(art)));
        }
        let (logo, picture) = source::achievement_urls(&mut self.http, cart)?;
        let had_logo = logo.is_some();
        let picture = match picture {
            Some(url) => self.http.get(&url).ok(),
            None => None,
        };
        if let Some(bytes) = &picture {
            if let Ok(png) = artwork::achievement_page(bytes, page) {
                publish(&art, &png)?;
            }
        }
        if let Some(url) = logo {
            let logo = self.http.get(&url)?;
            let png = artwork::achievement_cover(base, band, &logo, picture.as_deref(), text)?;
            publish(&cover, &png)?;
        }
        // Looked for and nothing to make a cover of: remember, so it is not asked again.
        if !had_logo {
            publish(&none, b"")?;
        }
        Ok((cover.is_file().then_some(cover), art.is_file().then_some(art)))
    }

    /// Where the game's manual is kept. A Game Boy Color game that also runs on the Game Boy
    /// (Pokémon Yellow) has its manual in the Game Boy's list, and the other way round (Roy 7-dec).
    fn manual_url(&mut self, root: &Path, cart: &Cart) -> Result<Option<String>, Error> {
        let names = self.manual_names(root, cart.platform)?;
        if let Some(url) = manual::find(&names, &cart.stem).and_then(|n| manual::url(cart.platform, &n)) {
            return Ok(Some(url));
        }
        let other = match cart.platform {
            Platform::Gbc => Platform::Gb,
            Platform::Gb => Platform::Gbc,
            _ => return Ok(None),
        };
        let names = self.manual_names(root, other).unwrap_or_default();
        Ok(manual::find(&names, &cart.stem).and_then(|n| manual::url(other, &n)))
    }

    /// The scanned cover of the game's real manual, if one is kept: None when there is none.
    fn manual_cover(&mut self, root: &Path, cart: &Cart) -> Result<Option<Vec<u8>>, Error> {
        let Some(url) = self.manual_url(root, cart)? else {
            return Ok(None);
        };
        let mut pdf = manual::Pdf::open(&mut self.http, &url)?;
        let pages = pdf.pages()?;
        write_count(root, cart, views(&mut pdf, &pages, cart.platform).len());
        let first = pages.first().ok_or_else(|| Error::Unavailable("manual has no pages".into()))?;
        Ok(Some(pdf.page_image(first)?))
    }

    /// Pages of the real manual for the game manual's Instructions: each of `wanted` (0 is
    /// the cover) is kept as a PNG in the cache, one after the other, `done(page, count, file)`
    /// called as each lands, so the first can show while the next is fetched. Returns the
    /// page count. Blocking: on a worker.
    pub fn manual_pages(
        &mut self,
        root: &Path,
        cart: &Cart,
        wanted: &[usize],
        fit: (u32, u32),
        mut done: impl FnMut(usize, usize, PathBuf) -> bool,
    ) -> Result<usize, Error> {
        let Some(url) = self.manual_url(root, cart)? else {
            return Err(Error::Unavailable("no manual for this game".into()));
        };
        // A page kept in another shape than wanted now (made before the cover showed the manual
        // is square) goes: it is cut again.
        for n in 0..manual_count(root, cart).unwrap_or(0) {
            let path = manual_page_path(root, cart, n);
            if path.is_file() && png_width(&path).is_some_and(|w| w != fit.0) {
                let _ = std::fs::remove_file(&path);
            }
        }
        // Pages already on the card need no network at all.
        let kept = manual_count(root, cart);
        if let Some(count) = kept {
            if wanted.iter().all(|n| *n >= count || manual_page_path(root, cart, *n).is_file()) {
                for &n in wanted.iter().filter(|n| **n < count) {
                    if !done(n, count, manual_page_path(root, cart, n)) {
                        break;
                    }
                }
                return Ok(count);
            }
        }
        let mut pdf = manual::Pdf::open(&mut self.http, &url)?;
        let pages = pdf.pages()?;
        let seen = views(&mut pdf, &pages, cart.platform);
        let count = seen.len();
        write_count(root, cart, count);
        let mut last: Option<(usize, Vec<u8>)> = None;
        for &n in wanted {
            let Some(&(index, half)) = seen.get(n) else { continue };
            let target = manual_page_path(root, cart, n);
            if !target.is_file() {
                if last.as_ref().is_none_or(|(i, _)| *i != index) {
                    last = Some((index, pdf.page_image(&pages[index])?));
                }
                let scan = &last.as_ref().ok_or_else(|| Error::Unavailable("manual page".into()))?.1;
                publish(&target, &artwork::manual_page(scan, fit, half, cart.platform)?)?;
            }
            // (false: the reader has turned on, what it wants now comes first)
            if !done(n, count, target) {
                break;
            }
        }
        Ok(count)
    }

    /// The names of the kept manuals for a console, cached on the card for 7 days.
    fn manual_names(&mut self, root: &Path, platform: Platform) -> Result<Vec<String>, Error> {
        let cache = root.join("System/Cache/Manual").join(format!("manuals2-{}.txt", platform.dir_name()));
        let fresh = std::fs::metadata(&cache)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.elapsed().ok())
            .is_some_and(|age| age < Duration::from_secs(7 * 24 * 3600));
        if fresh {
            if let Ok(text) = std::fs::read_to_string(&cache) {
                return Ok(text.lines().map(str::to_owned).collect());
            }
        }
        let names = manual::index(&mut self.http, platform)?;
        if !names.is_empty() {
            if let Some(dir) = cache.parent() {
                std::fs::create_dir_all(dir)?;
            }
            std::fs::write(&cache, names.join("\n"))?;
        }
        Ok(names)
    }

    /// Blocking; call only on a background worker. Existing files are never replaced.
    pub fn prepare(&mut self, root: &Path, cart: &Cart) -> Result<PathBuf, Error> {
        self.prepare_identified(root, cart, None)
    }

    pub fn prepare_identified(
        &mut self,
        root: &Path,
        cart: &Cart,
        canonical_title: Option<&str>,
    ) -> Result<PathBuf, Error> {
        prepare(
            &mut self.http,
            &mut self.sources,
            catalog::INDEX,
            root,
            cart,
            canonical_title,
        )
    }
}

fn prepare(
    http: &mut impl Transport,
    sources: &mut HashMap<String, Vec<String>>,
    index: &str,
    root: &Path,
    cart: &Cart,
    canonical_title: Option<&str>,
) -> Result<PathBuf, Error> {
    // Use the actual filename, retaining every tag and punctuation mark.
    let filename = cart
        .rom
        .file_name()
        .ok_or_else(|| Error::Unavailable("missing ROM filename".into()))?;
    let target = root
        .join("Labels")
        .join(cart.platform.dir_name())
        .join(Path::new(filename).with_extension("png"));
    if target.try_exists()? {
        return Ok(target);
    }
    let key = format!("{}/{}", cart.platform.dir_name(), cart.stem);
    let urls = match sources.get(&key) {
        Some(urls) => urls.clone(),
        None => {
            // A cd image is hundreds of MB and not in the cartridge index: found by title.
            let crc = if cart.platform == Platform::Psx { None } else { catalog::crc32(&cart.rom).ok() };
            if let Some(png) = crc.and_then(|crc| from_pack(root, crc, cart.platform)) {
                publish(&target, &png)?;
                return Ok(target);
            }
            let urls = match crc.map(|crc| catalog::lookup(index, crc)) {
                Some(urls) if !urls.is_empty() => urls,
                _ => source::resolve(http, cart, canonical_title)?,
            };
            sources.insert(key, urls.clone());
            urls
        }
    };
    // Candidates come best first. One that is gone or will not crop gives way to the next.
    let mut last = Error::Unavailable("no cartridge artwork".into());
    for url in &urls {
        match http
            .get(url)
            .and_then(|bytes| artwork::prepare(&bytes, cart.platform))
        {
            Ok(png) => {
                publish(&target, &png)?;
                return Ok(target);
            }
            Err(e @ (Error::Unavailable(_) | Error::Image(_))) => last = e,
            Err(e) => return Err(e),
        }
    }
    Err(last)
}

fn versions(http: &mut impl Transport, cart: &Cart, times: u32) -> Result<Vec<Version>, Error> {
    let fronts = match source::all_fronts(http, cart) {
        Ok(fronts) => fronts,
        // A title LaunchBox does not know may still have its checksum in slot's index.
        Err(Error::Unavailable(e)) => {
            // A cd image is hundreds of MB and not in the cartridge index: found by title.
            let crc = if cart.platform == Platform::Psx { None } else { catalog::crc32(&cart.rom).ok() };
            let urls = crc.map(|crc| catalog::lookup(catalog::INDEX, crc));
            match urls.filter(|u| !u.is_empty()) {
                Some(urls) => urls
                    .into_iter()
                    .map(|u| (false, String::new(), u))
                    .collect(),
                None => return Err(Error::Unavailable(e)),
            }
        }
        Err(e) => return Err(e),
    };
    cut(http, cart, fronts, times)
}

/// The cart fronts fetched and cut to labels, at most `VERSIONS` of them.
fn cut(
    http: &mut impl Transport,
    cart: &Cart,
    fronts: Vec<(bool, String, String)>,
    times: u32,
) -> Result<Vec<Version>, Error> {
    let mut found = Vec::new();
    let mut last = Error::Unavailable("no cartridge artwork".into());
    for (render, region, url) in fronts.into_iter().take(VERSIONS) {
        match http
            .get(&url)
            .and_then(|bytes| artwork::prepare_times(&bytes, cart.platform, times))
        {
            Ok(png) => found.push(Version {
                render,
                region,
                png,
            }),
            Err(e @ Error::Network(_)) if found.is_empty() => return Err(e),
            Err(e) => last = e,
        }
    }
    if found.is_empty() {
        Err(last)
    } else {
        Ok(found)
    }
}

/// The layout of the cached covers and pages: a new one empties the cache once (Roy 21-nov), so
/// pages cut the old way are fetched again.
const MANUAL_CACHE_VERSION: &str = "6";

/// A "nothing found" note counts for a week; after that the game is looked for again. A clock
/// that reads earlier than the note keeps it.
pub fn fresh_none(path: &Path) -> bool {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .is_ok_and(|t| std::time::SystemTime::now().duration_since(t).is_ok_and(|d| d < Duration::from_secs(7 * 24 * 3600)) || t > std::time::SystemTime::now())
}

fn forget_notes(dir: &Path, suffix: &str) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            forget_notes(&p, suffix);
        } else if p.to_string_lossy().ends_with(suffix) {
            let _ = std::fs::remove_file(p);
        }
    }
}

/// Forget every kept cover, manual page and manual list (Settings > Clear Cache), and every
/// "nothing found" note for cheats, labels and achievements art.
pub fn clear_manual_cache(root: &Path) {
    let _ = std::fs::remove_file(root.join("System/Cache/Labels/none-4.txt"));
    forget_notes(&root.join("System/Cache/Cheats"), "-checked.txt");
    forget_notes(&root.join("System/Cache/Achievements"), ".none");
    let _ = std::fs::remove_dir_all(root.join("System/Cache/Labels/Large"));
    let dir = root.join("System/Cache/Manual");
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(dir.join("version"), MANUAL_CACHE_VERSION);
}

/// The kept manual files are of an older layout: they go, once.
pub fn check_manual_cache(root: &Path) {
    let dir = root.join("System/Cache/Manual");
    if !dir.is_dir() {
        return;
    }
    match std::fs::read_to_string(dir.join("version")) {
        Ok(v) if v.trim() == MANUAL_CACHE_VERSION => {}
        _ => clear_manual_cache(root),
    }
}

/// Where a game's manual cover is kept.
/// Where the achievements manual's cover and page art are kept.
pub fn achievement_paths(root: &Path, cart: &Cart) -> (PathBuf, PathBuf) {
    let dir = root.join("System/Cache/Achievements").join(cart.platform.dir_name());
    (dir.join(format!("{}.cover.png", cart.stem)), dir.join(format!("{}.page.png", cart.stem)))
}

pub fn manual_path(root: &Path, cart: &Cart) -> PathBuf {
    root.join("System/Cache/Manual")
        .join(cart.platform.dir_name())
        .join(format!("{}.png", cart.stem))
}

/// Whether a game's manual is square: the PlayStation's always, a handheld's when its cover
/// was made square (the cover PNG is as wide as it is tall).
pub fn manual_square(root: &Path, cart: &Cart) -> bool {
    if cart.platform == Platform::Psx {
        return true;
    }
    use std::io::Read;
    let mut head = [0u8; 24];
    std::fs::File::open(manual_path(root, cart))
        .and_then(|mut f| f.read_exact(&mut head))
        .map(|_| {
            head.starts_with(b"\x89PNG")
                && u32::from_be_bytes([head[16], head[17], head[18], head[19]]) == u32::from_be_bytes([head[20], head[21], head[22], head[23]])
        })
        .unwrap_or(false)
}

fn png_width(path: &Path) -> Option<u32> {
    use std::io::Read;
    let mut head = [0u8; 24];
    std::fs::File::open(path).ok()?.read_exact(&mut head).ok()?;
    head.starts_with(b"\x89PNG").then(|| u32::from_be_bytes([head[16], head[17], head[18], head[19]]))
}

/// Where one page of a game's manual is kept (0 is the cover).
pub fn manual_page_path(root: &Path, cart: &Cart, n: usize) -> PathBuf {
    root.join("System/Cache/Manual")
        .join(cart.platform.dir_name())
        .join(format!("{}.i{n}.png", cart.stem))
}

fn count_path(root: &Path, cart: &Cart) -> PathBuf {
    root.join("System/Cache/Manual")
        .join(cart.platform.dir_name())
        .join(format!("{}.pages", cart.stem))
}

fn write_count(root: &Path, cart: &Cart, count: usize) {
    let path = count_path(root, cart);
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(path, count.to_string());
}

/// How many pages the game's manual has, once the manual has looked.
pub fn manual_count(root: &Path, cart: &Cart) -> Option<usize> {
    std::fs::read_to_string(count_path(root, cart)).ok()?.trim().parse().ok().filter(|n| *n > 0)
}

/// What a manual shows, one view each: a whole page, or one half of a spread (two pages scanned
/// side by side, the NES's). The first spread is the jacket, back and front: only its front.
/// The SNES's upright pages are shown two at a time by the manual itself.
fn views(pdf: &mut manual::Pdf, pages: &[manual::Obj], platform: Platform) -> Vec<(usize, Option<bool>)> {
    let mut out = Vec::new();
    for (i, page) in pages.iter().enumerate() {
        let ratio = if platform == Platform::Md { 1.1 } else { 1.9 };
        if platform != Platform::Snes && pdf.page_wider(page, ratio) {
            if i > 0 {
                out.push((i, Some(false)));
            }
            out.push((i, Some(true)));
        } else {
            out.push((i, None));
        }
    }
    out
}

/// Whether a manual is kept for the game: its page count is known, or the cached list of
/// manuals names it. Nothing is fetched.
pub fn manual_known(root: &Path, cart: &Cart) -> bool {
    if manual_count(root, cart).is_some() {
        return true;
    }
    let listed = |platform: Platform| {
        let cache = root.join("System/Cache/Manual").join(format!("manuals2-{}.txt", platform.dir_name()));
        std::fs::read_to_string(cache)
            .map(|t| {
                let names: Vec<String> = t.lines().map(str::to_owned).collect();
                manual::find(&names, &cart.stem).is_some()
            })
            .unwrap_or(false)
    };
    listed(cart.platform)
        || match cart.platform {
            Platform::Gbc => listed(Platform::Gb),
            Platform::Gb => listed(Platform::Gbc),
            _ => false,
        }
}

/// The coloured corner at the foot of the band: green, orange or grey, as on the real
/// manuals, the same for a game every time (from its name).
pub fn manual_corner(stem: &str) -> [u8; 3] {
    const CORNERS: [[u8; 3]; 3] = [[46, 160, 90], [236, 120, 40], [150, 152, 156]];
    let h = stem.bytes().fold(2166136261u32, |h, b| (h ^ b as u32).wrapping_mul(16777619));
    CORNERS[(h % 3) as usize]
}

/// Where a cart's label is kept: the file it already wears, else one named after its ROM.
pub fn label_path(root: &Path, cart: &Cart) -> PathBuf {
    cart.label.clone().unwrap_or_else(|| {
        let file = cart
            .rom
            .file_name()
            .map(Path::new)
            .unwrap_or(Path::new(&cart.stem));
        root.join("Labels")
            .join(cart.platform.dir_name())
            .join(file.with_extension("png"))
    })
}

/// A label picked by hand: it replaces the one the cart wears.
pub fn save_label(root: &Path, cart: &Cart, png: &[u8]) -> Result<PathBuf, Error> {
    let target = label_path(root, cart);
    if let Some(dir) = target.parent() {
        std::fs::create_dir_all(dir)?;
    }
    slot_store::atomic_write(&target, png)?;
    Ok(target)
}

/// The pack's label for a ROM. A damaged pack or image is reported and passed over, so the cart
/// is still labelled online.
fn from_pack(root: &Path, crc: u32, platform: Platform) -> Option<Vec<u8>> {
    let path = root.join("Labels").join(pack::FILE);
    let label = pack::find(&path, crc)
        .map_err(Error::from)
        .and_then(|image| image.map(|i| artwork::fit(&i, platform)).transpose());
    label.unwrap_or_else(|e| {
        eprintln!("slot: labels: {}: {e}", path.display());
        None
    })
}

fn publish(target: &Path, bytes: &[u8]) -> Result<(), Error> {
    let dir = target
        .parent()
        .ok_or_else(|| Error::Unavailable("missing label directory".into()))?;
    std::fs::create_dir_all(dir)?;
    // The complete file appears in one operation. A custom label copied in during the
    // download wins, including on FAT/exFAT where hard-link based installation cannot work.
    let mut tmp = tempfile::Builder::new()
        .prefix(".slot-label-")
        .tempfile_in(dir)?;
    tmp.write_all(bytes)?;
    tmp.as_file().sync_all()?;
    match tmp.persist_noclobber(target) {
        Ok(_) => {
            if let Ok(dir) = std::fs::File::open(dir) {
                let _ = dir.sync_all();
            }
            Ok(())
        }
        Err(e) if e.error.kind() == std::io::ErrorKind::AlreadyExists => Ok(()),
        // Older vendor exFAT drivers reject RENAME_NOREPLACE and hard links. Their
        // ordinary rename is atomic; the single label worker checks again immediately
        // before publishing so an already present custom label is preserved.
        Err(e) if matches!(e.error.raw_os_error(), Some(1 | 22 | 38 | 95)) => {
            publish_legacy(e.file, target)
        }
        Err(e) => Err(Error::Storage(e.error)),
    }
}

fn publish_legacy(tmp: tempfile::NamedTempFile, target: &Path) -> Result<(), Error> {
    if target.try_exists()? {
        return Ok(());
    }
    tmp.persist(target).map_err(|e| Error::Storage(e.error))?;
    if let Some(dir) = target
        .parent()
        .and_then(|dir| std::fs::File::open(dir).ok())
    {
        let _ = dir.sync_all();
    }
    Ok(())
}

#[cfg(test)]
mod tests;
