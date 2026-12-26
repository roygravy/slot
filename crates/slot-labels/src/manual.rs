//! The real instruction manuals (Roy 19-nov): videogamemanual.com keeps scans of the US
//! manuals as PDFs named like the games. The first page is the manual's cover; only the parts
//! of the PDF that lead to it are fetched, a few hundred kB of a file of 10 to 20 MB.

use crate::{source, Error, Http, Transport};
use slot_store::Platform;
use std::collections::HashMap;
use std::io::Read;

const BASE: &str = "https://www.videogamemanual.com";
const ARCHIVE: &str = "https://archive.org";
/// Names from archive.org are kept in the list with this in front.
/// Up to this size an archive.org manual is fetched whole, in one request.
const WHOLE_MAX: u64 = 12 * 1024 * 1024;
const FROM_ARCHIVE: &str = "archive:";

/// Only the two sources, and archive.org's file servers it sends the downloads on to.
pub(crate) fn allowed_url(url: &str) -> bool {
    if url.starts_with(&format!("{BASE}/")) {
        return true;
    }
    let Some(rest) = url.strip_prefix("https://") else { return false };
    let host = rest.split('/').next().unwrap_or("");
    !host.is_empty()
        && host.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'.' || b == b'-')
        && (host == "archive.org" || host.ends_with(".archive.org"))
}

fn folder(platform: Platform) -> Option<&'static str> {
    match platform {
        Platform::Gb => Some("gameboy"),
        Platform::Gbc => Some("gbc"),
        Platform::Gba => Some("gba"),
        Platform::Snes => Some("snes"),
        Platform::Psx => Some("ps1"),
        Platform::Nes | Platform::Md => None,
    }
}

/// archive.org's complete sets of the manuals, one item per console, named like the ROMs.
fn archive_item(platform: Platform) -> &'static str {
    match platform {
        Platform::Gb => "NintendoGameBoyManuals",
        Platform::Gbc => "NintendoGameBoyColorManuals",
        Platform::Gba => "NintendoGameBoyAdvanceManuals",
        Platform::Snes => "SNESManuals",
        Platform::Nes => "NESManuals",
        Platform::Md => "SEGAGenesisMegaDriveManuals",
        Platform::Psx => "",
    }
}

/// The names of the manuals kept for a console: videogamemanual.com's first, then the ones
/// archive.org adds (marked). One of the two being down leaves the other.
pub(crate) fn index(http: &mut Http, platform: Platform) -> Result<Vec<String>, Error> {
    let mut names = Vec::new();
    let mut first = None;
    if let Some(dir) = folder(platform) {
        match http.get(&format!("{BASE}/{dir}/index.html")) {
            Ok(page) => {
                let page = String::from_utf8_lossy(&page);
                // Links are in double quotes; names have apostrophes (Kirby's).
                for part in page.split('"') {
                    let Some(rest) = part.strip_prefix(&format!("{BASE}/{dir}/")) else { continue };
                    if let Some(name) = rest.strip_suffix(".pdf").or_else(|| rest.strip_suffix(".PDF")) {
                        let name = name.replace("%20", " ").replace("&amp;", "&").replace("&#39;", "'");
                        if !name.contains('/') && !names.contains(&name) {
                            names.push(name);
                        }
                    }
                }
            }
            Err(e) => first = Some(e),
        }
    }
    // No archive.org set for the PlayStation: videogamemanual.com has every game.
    if archive_item(platform).is_empty() {
        return match first {
            Some(e) if names.is_empty() => Err(e),
            _ => Ok(names),
        };
    }
    match http.get(&format!("{ARCHIVE}/metadata/{}", archive_item(platform))) {
        Ok(json) => {
            for name in archive_names(&String::from_utf8_lossy(&json)) {
                names.push(format!("{FROM_ARCHIVE}{name}"));
            }
        }
        Err(e) if names.is_empty() => return Err(first.unwrap_or(e)),
        Err(_) => {}
    }
    Ok(names)
}

/// The manuals (PDF without the searchable `_text` copies, no folders) in an item's metadata.
fn archive_names(json: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = json;
    while let Some(at) = rest.find("\"name\":\"") {
        rest = &rest[at + 8..];
        let mut name = String::new();
        let mut chars = rest.char_indices();
        let mut end = rest.len();
        while let Some((i, c)) = chars.next() {
            match c {
                '"' => {
                    end = i;
                    break;
                }
                '\\' => match chars.next().map(|(_, c)| c) {
                    Some('u') => {
                        let code: String = chars.by_ref().take(4).map(|(_, c)| c).collect();
                        if let Some(c) = u32::from_str_radix(&code, 16).ok().and_then(char::from_u32) {
                            name.push(c);
                        }
                    }
                    Some('n') | Some('t') | Some('r') => name.push(' '),
                    Some(c) => name.push(c),
                    None => break,
                },
                c => name.push(c),
            }
        }
        rest = &rest[end..];
        if let Some(stem) = name.strip_suffix(".pdf") {
            if !stem.ends_with("_text") && !stem.contains('/') && !stem.is_empty() {
                out.push(stem.to_owned());
            }
        }
    }
    out
}

/// The manual for a game: the same name, else the same title in a release that has USA in it;
/// videogamemanual.com's before archive.org's.
pub(crate) fn find(names: &[String], stem: &str) -> Option<String> {
    let (archive, own): (Vec<&String>, Vec<&String>) = names.iter().partition(|n| n.starts_with(FROM_ARCHIVE));
    find_in(&own, "", stem).or_else(|| find_in(&archive, FROM_ARCHIVE, stem))
}

fn find_in(names: &[&String], prefix: &str, stem: &str) -> Option<String> {
    let bare = |n: &str| n.strip_prefix(prefix).unwrap_or(n).to_owned();
    if let Some(n) = names.iter().find(|n| bare(n) == stem) {
        return Some((*n).clone());
    }
    let want = source::title(stem);
    // The American manual; else the one sold the world over (Sonic 2 is "(World)"), which the
    // American box held too.
    ["USA", "World"].iter().find_map(|region| {
        names
            .iter()
            .filter(|n| {
                let n = bare(n);
                n.contains(region) && !n.contains("(Beta") && !n.contains("(Proto")
            })
            .find(|n| source::title(&bare(n)) == want)
            .map(|n| (*n).clone())
    })
}

fn escape(name: &str, keep: &[char]) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() || keep.contains(&c) {
            out.push(c);
        } else {
            let mut b = [0u8; 4];
            for byte in c.encode_utf8(&mut b).bytes() {
                out.push_str(&format!("%{byte:02X}"));
            }
        }
    }
    out
}

pub(crate) fn url(platform: Platform, name: &str) -> Option<String> {
    if let Some(name) = name.strip_prefix(FROM_ARCHIVE) {
        return Some(format!("{ARCHIVE}/download/{}/{}.pdf", archive_item(platform), escape(name, &['-', '_', '.', '~'])));
    }
    let name: String = name
        .chars()
        .map(|c| match c {
            ' ' => "%20".to_string(),
            '#' => "%23".to_string(),
            '&' => "%26".to_string(),
            '\'' => "%27".to_string(),
            c => c.to_string(),
        })
        .collect();
    Some(format!("{BASE}/{}/{name}.pdf", folder(platform)?))
}

// ---- just enough PDF to find the first page's picture ----

#[derive(Clone, Debug)]
pub(crate) enum Obj {
    Null,
    Num(f64),
    Name(String),
    Str,
    Array(Vec<Obj>),
    Dict(HashMap<String, Obj>),
    Ref(u32),
    Bool,
}

impl Obj {
    fn get(&self, key: &str) -> Option<&Obj> {
        match self {
            Obj::Dict(d) => d.get(key),
            _ => None,
        }
    }
    fn num(&self) -> Option<f64> {
        if let Obj::Num(n) = self { Some(*n) } else { None }
    }
}

struct Lexer<'a> {
    s: &'a [u8],
    i: usize,
}

impl Lexer<'_> {
    fn skip(&mut self) {
        while self.i < self.s.len() {
            match self.s[self.i] {
                b' ' | b'\n' | b'\r' | b'\t' | 0 | 12 => self.i += 1,
                b'%' => {
                    while self.i < self.s.len() && self.s[self.i] != b'\n' && self.s[self.i] != b'\r' {
                        self.i += 1;
                    }
                }
                _ => break,
            }
        }
    }
    fn word(&mut self) -> &[u8] {
        let from = self.i;
        while self.i < self.s.len() && !b" \n\r\t\0/<>[]()%{}".contains(&self.s[self.i]) {
            self.i += 1;
        }
        &self.s[from..self.i]
    }
    fn obj(&mut self) -> Option<Obj> {
        self.skip();
        let c = *self.s.get(self.i)?;
        match c {
            b'/' => {
                self.i += 1;
                Some(Obj::Name(String::from_utf8_lossy(self.word()).into_owned()))
            }
            b'<' if self.s.get(self.i + 1) == Some(&b'<') => {
                self.i += 2;
                let mut d = HashMap::new();
                loop {
                    self.skip();
                    if self.s.get(self.i..self.i + 2)? == b">>" {
                        self.i += 2;
                        return Some(Obj::Dict(d));
                    }
                    let Obj::Name(k) = self.obj()? else { return None };
                    let v = self.obj()?;
                    d.insert(k, v);
                }
            }
            b'<' => {
                while *self.s.get(self.i)? != b'>' {
                    self.i += 1;
                }
                self.i += 1;
                Some(Obj::Str)
            }
            b'(' => {
                let mut depth = 0;
                loop {
                    match *self.s.get(self.i)? {
                        b'\\' => self.i += 1,
                        b'(' => depth += 1,
                        b')' => {
                            depth -= 1;
                            if depth == 0 {
                                self.i += 1;
                                return Some(Obj::Str);
                            }
                        }
                        _ => {}
                    }
                    self.i += 1;
                }
            }
            b'[' => {
                self.i += 1;
                let mut v = Vec::new();
                loop {
                    self.skip();
                    if *self.s.get(self.i)? == b']' {
                        self.i += 1;
                        return Some(Obj::Array(v));
                    }
                    v.push(self.obj()?);
                }
            }
            _ => {
                let w = self.word().to_vec();
                if w.is_empty() {
                    return None;
                }
                match &w[..] {
                    b"null" => return Some(Obj::Null),
                    b"true" | b"false" => return Some(Obj::Bool),
                    _ => {}
                }
                let n: f64 = std::str::from_utf8(&w).ok()?.parse().ok()?;
                // "12 0 R" is a reference.
                let back = self.i;
                self.skip();
                let gen = self.word().to_vec();
                if !gen.is_empty() && gen.iter().all(u8::is_ascii_digit) {
                    self.skip();
                    if self.s.get(self.i) == Some(&b'R') && !self.s.get(self.i + 1).is_some_and(|c| c.is_ascii_alphanumeric()) {
                        self.i += 1;
                        return Some(Obj::Ref(n as u32));
                    }
                }
                self.i = back;
                Some(Obj::Num(n))
            }
        }
    }
}

fn inflate(data: &[u8]) -> Result<Vec<u8>, Error> {
    let mut out = Vec::new();
    flate2::read::ZlibDecoder::new(data)
        .read_to_end(&mut out)
        .map_err(|e| Error::Unavailable(format!("manual: {e}")))?;
    Ok(out)
}

/// Undo the PNG "Up" style row predictors of a compressed xref stream.
fn unpredict(data: Vec<u8>, columns: usize) -> Vec<u8> {
    let row = columns + 1;
    let mut out = Vec::with_capacity(data.len());
    let mut prev = vec![0u8; columns];
    for chunk in data.chunks(row) {
        if chunk.len() < row {
            break;
        }
        let kind = chunk[0];
        let mut cur = chunk[1..].to_vec();
        for i in 0..columns {
            let left = if i > 0 { cur[i - 1] } else { 0 };
            let up = prev[i];
            let ul = if i > 0 { prev[i - 1] } else { 0 };
            cur[i] = cur[i].wrapping_add(match kind {
                1 => left,
                2 => up,
                3 => ((left as u16 + up as u16) / 2) as u8,
                4 => {
                    let p = left as i16 + up as i16 - ul as i16;
                    let (pa, pb, pc) = ((p - left as i16).abs(), (p - up as i16).abs(), (p - ul as i16).abs());
                    if pa <= pb && pa <= pc { left } else if pb <= pc { up } else { ul }
                }
                _ => 0,
            });
        }
        out.extend_from_slice(&cur);
        prev = cur;
    }
    out
}

enum Place {
    At(u64),
    InStream(u32, usize),
}

fn unreadable() -> Error {
    Error::Unavailable("manual: unreadable PDF".into())
}

/// A manual far away: objects are fetched one by one as they are needed.
pub(crate) struct Pdf<'a> {
    http: &'a mut Http,
    url: String,
    total: u64,
    // The whole file when it was small enough to come in one go (archive.org's): then nothing
    // is fetched piece by piece, each piece costing two round trips there.
    whole: Option<Vec<u8>>,
    places: HashMap<u32, Place>,
    root: Option<Obj>,
    // Object streams, unpacked: (where objects begin, bytes).
    streams: HashMap<u32, (usize, Vec<u8>)>,
}

impl<'a> Pdf<'a> {
    pub(crate) fn open(http: &'a mut Http, url: &str) -> Result<Self, Error> {
        let mut whole = None;
        let mut first = None;
        if url.starts_with(ARCHIVE) {
            let (body, total) = http.range(url, &format!("bytes=0-{}", WHOLE_MAX - 1))?;
            if body.len() as u64 == total {
                whole = Some(body);
            }
            first = Some(total);
        }
        let (tail, total) = match (&whole, first) {
            (Some(w), Some(total)) => (w[w.len().saturating_sub(2048)..].to_vec(), total),
            _ => http.range(url, "bytes=-2048")?,
        };
        let mut pdf = Pdf { http, url: url.to_owned(), total, whole, places: HashMap::new(), root: None, streams: HashMap::new() };
        let text = String::from_utf8_lossy(&tail);
        let at = text.rfind("startxref").ok_or_else(unreadable)?;
        let mut next: Option<u64> = text[at + 9..].split_ascii_whitespace().next().and_then(|w| w.parse().ok());
        let mut seen = 0;
        while let Some(at) = next.take() {
            seen += 1;
            if seen > 8 {
                break;
            }
            next = pdf.read_xref(at)?;
        }
        if pdf.root.is_none() {
            return Err(unreadable());
        }
        Ok(pdf)
    }

    fn fetch(&mut self, from: u64, len: u64) -> Result<Vec<u8>, Error> {
        let to = (from + len).min(self.total).saturating_sub(1);
        if let Some(all) = &self.whole {
            let (a, b) = (from as usize, (to as usize + 1).min(all.len()));
            return Ok(all.get(a..b.max(a)).unwrap_or_default().to_vec());
        }
        Ok(self.http.range(&self.url, &format!("bytes={from}-{to}"))?.0)
    }

    /// One cross-reference section (a classic table or a stream); returns the one before it.
    fn read_xref(&mut self, at: u64) -> Result<Option<u64>, Error> {
        let head = self.fetch(at, 16)?;
        if head.starts_with(b"xref") {
            let buf = self.fetch(at, 512 * 1024)?;
            let mut lx = Lexer { s: &buf, i: 4 };
            loop {
                lx.skip();
                let w = lx.word().to_vec();
                if w == b"trailer" {
                    let trailer = lx.obj().ok_or_else(unreadable)?;
                    return Ok(self.take_trailer(&trailer));
                }
                let first: u32 = std::str::from_utf8(&w).ok().and_then(|w| w.parse().ok()).ok_or_else(unreadable)?;
                lx.skip();
                let count: u32 = std::str::from_utf8(lx.word()).ok().and_then(|w| w.parse().ok()).ok_or_else(unreadable)?;
                for k in 0..count {
                    lx.skip();
                    let off: u64 = std::str::from_utf8(lx.word()).ok().and_then(|w| w.parse().ok()).ok_or_else(unreadable)?;
                    lx.skip();
                    lx.word();
                    lx.skip();
                    let kind = lx.word().to_vec();
                    if kind == b"n" {
                        self.places.entry(first + k).or_insert(Place::At(off));
                    }
                }
            }
        }
        let (dict, data) = self.read_at(at, true)?;
        let data = data.ok_or_else(unreadable)?;
        let mut data = inflate(&data)?;
        let widths: Vec<usize> = match dict.get("W") {
            Some(Obj::Array(a)) => a.iter().filter_map(Obj::num).map(|n| n as usize).collect(),
            _ => return Err(unreadable()),
        };
        let row: usize = widths.iter().sum();
        if let Some(cols) = dict.get("DecodeParms").and_then(|d| d.get("Columns")).and_then(Obj::num) {
            data = unpredict(data, cols as usize);
        }
        let size = dict.get("Size").and_then(Obj::num).unwrap_or(0.0) as u32;
        let index: Vec<u32> = match dict.get("Index") {
            Some(Obj::Array(a)) => a.iter().filter_map(Obj::num).map(|n| n as u32).collect(),
            _ => vec![0, size],
        };
        let field = |r: &[u8], k: usize| -> u64 {
            let from: usize = widths[..k].iter().sum();
            r[from..from + widths[k]].iter().fold(0u64, |a, &b| a << 8 | b as u64)
        };
        let mut rows = data.chunks(row.max(1));
        for pair in index.chunks(2) {
            for n in pair[0]..pair[0] + pair.get(1).copied().unwrap_or(0) {
                let Some(r) = rows.next() else { break };
                if r.len() < row {
                    break;
                }
                let kind = if widths[0] == 0 { 1 } else { field(r, 0) };
                match kind {
                    1 => {
                        self.places.entry(n).or_insert(Place::At(field(r, 1)));
                    }
                    2 => {
                        self.places.entry(n).or_insert(Place::InStream(field(r, 1) as u32, field(r, 2) as usize));
                    }
                    _ => {}
                }
            }
        }
        Ok(self.take_trailer(&dict))
    }

    fn take_trailer(&mut self, trailer: &Obj) -> Option<u64> {
        if self.root.is_none() {
            self.root = trailer.get("Root").cloned();
        }
        trailer.get("Prev").and_then(Obj::num).map(|n| n as u64)
    }

    /// "N 0 obj <dict> [stream ... ]" at an offset: the dict and, when asked, the stream.
    fn read_at(&mut self, at: u64, want_stream: bool) -> Result<(Obj, Option<Vec<u8>>), Error> {
        let mut len = 4096u64;
        loop {
            let buf = self.fetch(at, len)?;
            let mut lx = Lexer { s: &buf, i: 0 };
            lx.obj();
            lx.obj();
            lx.skip();
            if lx.word() != b"obj" {
                return Err(unreadable());
            }
            let Some(obj) = lx.obj() else {
                if len >= 256 * 1024 || at + len >= self.total {
                    return Err(unreadable());
                }
                len *= 4;
                continue;
            };
            lx.skip();
            if !want_stream || lx.word() != b"stream" {
                return Ok((obj, None));
            }
            if buf.get(lx.i) == Some(&b'\r') {
                lx.i += 1;
            }
            if buf.get(lx.i) == Some(&b'\n') {
                lx.i += 1;
            }
            let length = match obj.get("Length").cloned() {
                Some(o) => self.resolve(&o)?.num().ok_or_else(unreadable)? as usize,
                None => return Err(unreadable()),
            };
            let data = if lx.i + length <= buf.len() {
                buf[lx.i..lx.i + length].to_vec()
            } else {
                self.fetch(at + lx.i as u64, length as u64)?
            };
            return Ok((obj, Some(data)));
        }
    }

    fn resolve(&mut self, o: &Obj) -> Result<Obj, Error> {
        let Obj::Ref(n) = o else { return Ok(o.clone()) };
        match self.places.get(n).ok_or_else(unreadable)? {
            Place::At(at) => Ok(self.read_at(*at, false)?.0),
            Place::InStream(s, idx) => {
                let (s, idx) = (*s, *idx);
                if !self.streams.contains_key(&s) {
                    let Some(Place::At(at)) = self.places.get(&s) else { return Err(unreadable()) };
                    let (dict, data) = self.read_at(*at, true)?;
                    let first = dict.get("First").and_then(Obj::num).ok_or_else(unreadable)? as usize;
                    self.streams.insert(s, (first, inflate(&data.ok_or_else(unreadable)?)?));
                }
                let (first, data) = &self.streams[&s];
                // The head is pairs of "number offset"; /First is where the objects start.
                let head = String::from_utf8_lossy(&data[..(*first).min(data.len())]);
                let nums: Vec<usize> = head.split_ascii_whitespace().filter_map(|w| w.parse().ok()).collect();
                let offset = *nums.get(idx * 2 + 1).ok_or_else(unreadable)?;
                let mut lx = Lexer { s: data.get(first + offset..).ok_or_else(unreadable)?, i: 0 };
                lx.obj().ok_or_else(unreadable)
            }
        }
    }

    /// The pages in order, each with the resources it inherits.
    pub(crate) fn pages(&mut self) -> Result<Vec<Obj>, Error> {
        let root = self.root.clone().ok_or_else(unreadable)?;
        let catalog = self.resolve(&root)?;
        let top = self.resolve(catalog.get("Pages").ok_or_else(unreadable)?)?;
        let mut out = Vec::new();
        self.walk(top, None, &mut out, 0)?;
        Ok(out)
    }

    fn walk(&mut self, node: Obj, res: Option<Obj>, out: &mut Vec<Obj>, depth: u32) -> Result<(), Error> {
        if depth > 16 {
            return Err(unreadable());
        }
        let res = node.get("Resources").cloned().or(res);
        if let Some(Obj::Array(kids)) = node.get("Kids").cloned().map(|k| self.resolve(&k)).transpose()? {
            for kid in kids {
                let kid = self.resolve(&kid)?;
                self.walk(kid, res.clone(), out, depth + 1)?;
            }
        } else {
            let mut page = node;
            if let (Obj::Dict(d), Some(r)) = (&mut page, res) {
                d.insert("Resources".into(), r);
            }
            out.push(page);
        }
        Ok(())
    }

    /// Whether a page is a spread, two pages side by side (from its box, else from its scan's
    /// shape: some manuals sit a whole open spread on an ordinary page box). No fetching.
    /// A page wider than `ratio` times its height: the Mega Drive's spreads of two upright
    /// pages stand only a little wider than high.
    pub(crate) fn page_wider(&mut self, page: &Obj, ratio: f64) -> bool {
        if let Some(Obj::Array(b)) = page.get("MediaBox").cloned().and_then(|b| self.resolve(&b).ok()) {
            let n: Vec<f64> = b.iter().filter_map(Obj::num).collect();
            if n.len() == 4 && (n[3] - n[1]).abs() > 1.0 && (n[2] - n[0]).abs() / (n[3] - n[1]).abs() > ratio {
                return true;
            }
        }
        self.page_scan_shape(page).is_some_and(|(w, h)| h > 0.0 && w / h > ratio)
    }

    /// Width and height of a page's largest picture.
    fn page_scan_shape(&mut self, page: &Obj) -> Option<(f64, f64)> {
        let res = self.resolve(page.get("Resources")?).ok()?;
        let Obj::Dict(xobjects) = self.resolve(res.get("XObject")?).ok()? else { return None };
        let mut best: Option<(f64, f64)> = None;
        for r in xobjects.values() {
            let Obj::Ref(n) = r else { continue };
            let Some(Place::At(at)) = self.places.get(n) else { continue };
            let at = *at;
            let (dict, _) = self.read_at(at, false).ok()?;
            if !matches!(dict.get("Subtype"), Some(Obj::Name(s)) if s == "Image") {
                continue;
            }
            let (w, h) = (dict.get("Width").and_then(Obj::num)?, dict.get("Height").and_then(Obj::num)?);
            if best.is_none_or(|(bw, bh)| w * h > bw * bh) {
                best = Some((w, h));
            }
        }
        best
    }

    /// A page's largest picture (JPEG or JPEG 2000): the scan of that page.
    pub(crate) fn page_image(&mut self, page: &Obj) -> Result<Vec<u8>, Error> {
        let res = self.resolve(page.get("Resources").ok_or_else(unreadable)?)?;
        let Obj::Dict(xobjects) = self.resolve(res.get("XObject").ok_or_else(unreadable)?)? else { return Err(unreadable()) };
        let mut best: Option<(f64, u64)> = None;
        for r in xobjects.values() {
            let Obj::Ref(n) = r else { continue };
            let Some(Place::At(at)) = self.places.get(n) else { continue };
            let at = *at;
            let (dict, _) = self.read_at(at, false)?;
            let jpeg = match dict.get("Filter") {
                Some(Obj::Name(f)) => f == "DCTDecode" || f == "JPXDecode",
                Some(Obj::Array(a)) => a.len() == 1 && matches!(&a[0], Obj::Name(f) if f == "DCTDecode" || f == "JPXDecode"),
                _ => false,
            };
            let area = dict.get("Width").and_then(Obj::num).unwrap_or(0.0) * dict.get("Height").and_then(Obj::num).unwrap_or(0.0);
            if matches!(dict.get("Subtype"), Some(Obj::Name(s)) if s == "Image") && jpeg && best.is_none_or(|(a, _)| area > a) {
                best = Some((area, at));
            }
        }
        let (_, at) = best.ok_or_else(|| Error::Unavailable("manual: page has no scan".into()))?;
        self.read_at(at, true)?.1.ok_or_else(unreadable)
    }
}

#[cfg(test)]
mod archive_tests {
    use super::*;

    #[test]
    fn archive_list_and_find() {
        let json = r#"{"files":[{"name":"Legend of Zelda, The (USA).pdf","size":"1"},{"name":"Legend of Zelda, The (USA)_text.pdf"},{"name":"x/y.pdf"},{"name":"Kirby's Adventure (USA).pdf"},{"name":"a.xml"}]}"#;
        let names: Vec<String> = archive_names(json).into_iter().map(|n| format!("{FROM_ARCHIVE}{n}")).collect();
        assert_eq!(names.len(), 2);
        assert_eq!(find(&names, "Legend of Zelda, The (USA)").as_deref(), Some("archive:Legend of Zelda, The (USA)"));
        assert!(find(&names, "Kirby's Adventure (USA) (Rev 1)").is_some());
        // videogamemanual.com's wins over archive.org's.
        let mut both = vec!["Legend of Zelda, The (USA)".to_string()];
        both.extend(names);
        assert_eq!(find(&both, "Legend of Zelda, The (USA)").as_deref(), Some("Legend of Zelda, The (USA)"));
        assert_eq!(
            url(Platform::Nes, "archive:Legend of Zelda, The (USA)").as_deref(),
            Some("https://archive.org/download/NESManuals/Legend%20of%20Zelda%2C%20The%20%28USA%29.pdf")
        );
    }

    #[test]
    fn only_the_two_sources() {
        assert!(allowed_url("https://dn790008.ca.archive.org/0/items/NESManuals/a.pdf"));
        assert!(allowed_url("https://archive.org/metadata/NESManuals"));
        assert!(!allowed_url("http://archive.org/x"));
        assert!(!allowed_url("https://archive.org.evil.com/x"));
        assert!(!allowed_url("https://evilarchive.org/x"));
        assert!(!allowed_url("https://archive.org@evil.com/x"));
    }
}
