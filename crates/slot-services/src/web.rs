//! The ROM Manager: a small web page on the home network for adding, renaming and deleting
//! games on the card. It only listens while the console shows its screen, and every change
//! asks for the PIN shown there.
use crate::update::UPDATE;
use slot_store::Platform;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const PAGE: &str = include_str!("../web/index.html");
/// The boot logo's own slot., x and GRAVY, side by side.
const LOGO: &[u8] = include_bytes!("../web/logo.png");
const ICON: &[u8] = include_bytes!("../web/apple-touch-icon.png");
/// Larger than any GBA game (32 MB), so a wrong file is turned away before it fills the card.
const MAX_UPLOAD: u64 = 64 << 20;
/// A PlayStation cd image is far bigger than a cart: 2 GiB.
const MAX_UPLOAD_CD: u64 = 2 << 30;
const MAX_HEAD: usize = 16 << 10;
const MAX_CONNECTIONS: usize = 8;
/// Wrong PINs before the page stops taking any, until the screen is opened again.
const MAX_WRONG: usize = 10;
/// The screen closed and opened again within this keeps its PIN, so the phone stays signed in.
const KEEP_PIN: Duration = Duration::from_secs(5 * 60);
/// The PIN of the page last closed, and when.
static LAST_PIN: Mutex<Option<(String, Instant)>> = Mutex::new(None);
/// Where a half-sent game waits before it gets its name.
const PART: &str = ".rom-manager.part";
/// Each upload gets its own part file, so two at once never write into the same one.
static PART_SEQ: AtomicUsize = AtomicUsize::new(0);
/// Phones ticked "Remember this phone": one secret key a line, the newest last.
const KEYS: &str = "Config/.manager-keys";
const MAX_KEYS: usize = 8;

/// Owner of a page nobody opened a screen for: it runs by itself while Wi-Fi is connected.
pub const AUTO: &str = "auto";

pub struct Web {
    pub owner: String,
    pub ip: Ipv4Addr,
    pub address: String,
    pub pin: String,
    /// The same page as `http://gravy.local`, while mDNS answers for it.
    pub named: Option<String>,
    stop: Arc<AtomicBool>,
    shared: Arc<Shared>,
    _mdns: Option<crate::mdns::Responder>,
}

struct Shared {
    root: PathBuf,
    pin: String,
    stop: Arc<AtomicBool>,
    wrong: AtomicUsize,
    open: AtomicUsize,
    /// `http://gravy.local` when mDNS answers for it: a page opened by IP moves there.
    named: Option<String>,
}

impl Web {
    pub fn start(root: &Path, owner: &str, ip: Ipv4Addr) -> Result<Web, &'static str> {
        // Port 80 so the address needs no number; another server there leaves 8080. A page
        // just closed lets go of 80 within its 50 ms accept nap: wait that out, so the
        // address stays the same (Roy).
        let mut bound = TcpListener::bind(("0.0.0.0", 80));
        for _ in 0..4 {
            if bound.is_ok() {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
            bound = TcpListener::bind(("0.0.0.0", 80));
        }
        let (listener, port) = match bound {
            Ok(l) => (l, 80),
            Err(_) => (
                TcpListener::bind(("0.0.0.0", 8080)).map_err(|_| "WEB_PORT_BUSY")?,
                8080,
            ),
        };
        listener
            .set_nonblocking(true)
            .map_err(|_| "WEB_PORT_BUSY")?;
        let at = |host: &str| match port {
            80 => format!("http://{host}"),
            p => format!("http://{host}:{p}"),
        };
        let mdns = crate::mdns::Responder::start(ip);
        let named = mdns.as_ref().map(|m| at(&m.name));
        let pin = pin();
        let stop = Arc::new(AtomicBool::new(false));
        let shared = Arc::new(Shared {
            root: root.to_path_buf(),
            pin: pin.clone(),
            stop: stop.clone(),
            wrong: AtomicUsize::new(0),
            open: AtomicUsize::new(0),
            named: named.clone(),
        });
        let kept = shared.clone();
        std::thread::spawn(move || accept(listener, shared));
        Ok(Web {
            owner: owner.into(),
            ip,
            address: at(&ip.to_string()),
            pin,
            named,
            stop,
            shared: kept,
            _mdns: mdns,
        })
    }

    /// Opening the screen on the console lets a locked-out page try again.
    pub fn unlock(&self) {
        self.shared.wrong.store(0, Ordering::SeqCst);
    }

    /// Still the address Wi-Fi has (and Wi-Fi is up).
    pub fn ip_ok(&self, lan: Option<Ipv4Addr>) -> bool {
        lan == Some(self.ip)
    }

    pub fn word(&self) -> String {
        match &self.named {
            Some(n) => format!("WEB {} {} {n}", self.address, self.pin),
            None => format!("WEB {} {}", self.address, self.pin),
        }
    }
}

impl Drop for Web {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Ok(mut last) = LAST_PIN.lock() {
            *last = Some((self.pin.clone(), Instant::now()));
        }
    }
}

fn pin() -> String {
    let kept = LAST_PIN.lock().ok().and_then(|last| {
        last.as_ref()
            .filter(|(_, at)| at.elapsed() < KEEP_PIN)
            .map(|(pin, _)| pin.clone())
    });
    if let Some(pin) = kept {
        return pin;
    }
    let mut b = [0u8; 4];
    let _ = File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut b));
    format!("{:04}", u32::from_le_bytes(b) % 10_000)
}

fn keys(root: &Path) -> Vec<String> {
    fs::read_to_string(root.join(KEYS))
        .unwrap_or_default()
        .lines()
        .map(str::trim)
        .filter(|k| k.len() == 32)
        .map(str::to_owned)
        .collect()
}

fn known_key(root: &Path, key: &str) -> bool {
    key.len() == 32 && keys(root).iter().any(|k| k == key)
}

/// A new key for this phone, kept on the card; the oldest go once there are too many.
fn remember(root: &Path) -> Option<String> {
    let mut b = [0u8; 16];
    File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut b)).ok()?;
    let key: String = b.iter().map(|x| format!("{x:02x}")).collect();
    let mut all = keys(root);
    all.push(key.clone());
    let from = all.len().saturating_sub(MAX_KEYS);
    let text: String = all[from..].iter().map(|k| format!("{k}\n")).collect();
    slot_store::atomic_write(&root.join(KEYS), text.as_bytes()).ok()?;
    Some(key)
}

fn accept(listener: TcpListener, shared: Arc<Shared>) {
    while !shared.stop.load(Ordering::SeqCst) {
        match listener.accept() {
            Ok((stream, _)) => {
                if shared.open.load(Ordering::SeqCst) >= MAX_CONNECTIONS {
                    continue;
                }
                shared.open.fetch_add(1, Ordering::SeqCst);
                let shared = shared.clone();
                std::thread::spawn(move || {
                    let _ = stream.set_nonblocking(false);
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(20)));
                    let _ = stream.set_write_timeout(Some(Duration::from_secs(20)));
                    handle(stream, &shared);
                    shared.open.fetch_sub(1, Ordering::SeqCst);
                });
            }
            Err(_) => std::thread::sleep(Duration::from_millis(50)),
        }
    }
}

struct Request {
    method: String,
    path: Vec<String>,
    pin: String,
    key: String,
    length: u64,
}

fn read_head(reader: &mut BufReader<TcpStream>) -> Option<Request> {
    let mut line = String::new();
    let mut taken = reader.read_line(&mut line).ok()?;
    let mut words = line.split_whitespace();
    let method = words.next()?.to_owned();
    let target = words.next()?.split('?').next()?.to_owned();
    let mut pin = String::new();
    let mut key = String::new();
    let mut length = 0;
    loop {
        let mut h = String::new();
        let n = reader.read_line(&mut h).ok()?;
        taken += n;
        if n == 0 || taken > MAX_HEAD {
            return None;
        }
        let h = h.trim_end();
        if h.is_empty() {
            break;
        }
        let Some((name, value)) = h.split_once(':') else {
            continue;
        };
        match name.trim().to_ascii_lowercase().as_str() {
            "x-pin" => pin = value.trim().to_owned(),
            "x-key" => key = value.trim().to_owned(),
            "content-length" => length = value.trim().parse().ok()?,
            _ => {}
        }
    }
    let path = target
        .split('/')
        .filter(|s| !s.is_empty())
        .map(decode)
        .collect::<Option<_>>()?;
    Some(Request {
        method,
        path,
        pin,
        key,
        length,
    })
}

fn decode(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            let hex = std::str::from_utf8(b.get(i + 1..i + 3)?).ok()?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

fn reply(stream: &mut TcpStream, status: &str, kind: &str, body: &[u8]) {
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(body);
}

fn fail(stream: &mut TcpStream, status: &str, why: &str) {
    reply(stream, status, "text/plain; charset=utf-8", why.as_bytes());
}

fn handle(stream: TcpStream, shared: &Shared) {
    let Ok(mut out) = stream.try_clone() else {
        return;
    };
    let mut reader = BufReader::new(stream);
    serve(&mut out, &mut reader, shared);
    // Close gently: say we're done, then swallow whatever the phone still sends (a refused
    // upload's body). Closing with bytes unread resets the connection, and Safari then loses
    // the answer and the upload never finishes on the page.
    let _ = out.flush();
    let _ = out.shutdown(std::net::Shutdown::Write);
    let _ = reader.get_ref().set_read_timeout(Some(Duration::from_secs(2)));
    let _ = std::io::copy(&mut (&mut reader).take(MAX_UPLOAD + (1 << 20)), &mut std::io::sink());
}

/// A phone has the page open while it keeps asking: the page's own heartbeat counts.
static LAST_HIT: Mutex<Option<Instant>> = Mutex::new(None);
const HIT_KEEP: Duration = Duration::from_secs(15);

/// True while a phone is using the Manager: the console stays awake for it.
pub fn active() -> bool {
    LAST_HIT.lock().ok().and_then(|t| *t).is_some_and(|t| t.elapsed() < HIT_KEEP)
}

fn serve(out: &mut TcpStream, reader: &mut BufReader<TcpStream>, shared: &Shared) {
    let Some(req) = read_head(reader) else {
        return fail(out, "400 Bad Request", "Bad request");
    };
    if let Ok(mut t) = LAST_HIT.lock() {
        *t = Some(Instant::now());
    }
    let path: Vec<&str> = req.path.iter().map(String::as_str).collect();
    match (req.method.as_str(), path.as_slice()) {
        ("GET", []) => {
            return reply(
                out,
                "200 OK",
                "text/html; charset=utf-8",
                PAGE.as_bytes(),
            )
        }
        ("GET", ["logo.png"]) => return reply(out, "200 OK", "image/png", LOGO),
        ("GET", ["apple-touch-icon.png"]) => return reply(out, "200 OK", "image/png", ICON),
        ("GET", ["api", "name"]) => {
            let name = shared.named.as_deref().unwrap_or("");
            return reply(out, "200 OK", "text/plain", name.as_bytes());
        }
        ("GET", ["favicon.ico"]) => return fail(out, "404 Not Found", ""),
        _ => {}
    }
    // A remembered phone needs no PIN; the page still only listens while the screen is open.
    let remembered = known_key(&shared.root, &req.key);
    if !remembered && shared.wrong.load(Ordering::SeqCst) >= MAX_WRONG {
        return fail(
            out,
            "403 Forbidden",
            "Too many wrong PINs. Open Gravy Manager on the console again.",
        );
    }
    if !remembered && req.pin != shared.pin {
        shared.wrong.fetch_add(1, Ordering::SeqCst);
        std::thread::sleep(Duration::from_secs(1));
        return fail(out, "401 Unauthorized", "Wrong PIN");
    }
    let root = &shared.root;
    let result = match (req.method.as_str(), path.as_slice()) {
        ("GET", ["api", "update"]) => {
            return reply(
                out,
                "200 OK",
                "application/json",
                UPDATE.json(root).as_bytes(),
            )
        }
        ("POST", ["api", "remember"]) => {
            return match remember(root) {
                Some(key) => reply(out, "200 OK", "text/plain", key.as_bytes()),
                None => fail(out, "409 Conflict", "The card can't be written"),
            };
        }
        ("GET", ["api", "ra"]) => {
            let json = match crate::ra::user(root) {
                Some(u) => format!(
                    "{{\"user\":\"{}\",\"key\":{},\"games\":[{}]}}",
                    u.replace(['\\', '"'], ""),
                    crate::ra::has_key(root),
                    ra_games(root)
                ),
                None => "{}".to_string(),
            };
            return reply(out, "200 OK", "application/json", json.as_bytes());
        }
        ("POST", ["api", "ra", "login"]) => {
            let mut body = String::new();
            if req.length > 1024 || (&mut *reader).take(req.length).read_to_string(&mut body).is_err() {
                Err("Bad login")
            } else {
                crate::ra::login(root, &body)
            }
        }
        ("POST", ["api", "ra", "key"]) => {
            let mut body = String::new();
            if req.length > 256 || (&mut *reader).take(req.length).read_to_string(&mut body).is_err() {
                Err("Bad key")
            } else {
                crate::ra::set_key(root, &body)
            }
        }
        ("DELETE", ["api", "ra"]) => crate::ra::logout(root),
        ("POST", ["api", "update", "check"]) => UPDATE.check(root),
        ("POST", ["api", "update", "download"]) => UPDATE.download(root),
        ("POST", ["api", "update", "install"]) => UPDATE.install(root),
        ("POST", ["api", "update", "baseos", "check"]) => UPDATE.baseos_check(),
        ("POST", ["api", "update", "baseos", "download"]) => UPDATE.baseos_download(root),
        ("POST", ["api", "update", "baseos", "install"]) => UPDATE.baseos_install(root),
        ("PUT", ["api", "update", "zip"]) => UPDATE.upload(root, req.length, reader),
        ("GET", ["api", "list"]) => {
            return reply(
                out,
                "200 OK",
                "application/json",
                list(root).as_bytes(),
            )
        }
        // Wallpapers and screenshots are shown on the page; nothing else on the card is
        // handed out.
        ("GET", ["api", "games", system @ ("WALLPAPERS" | "SCREENSHOTS"), name]) => {
            let picture = checked(system, name)
                .ok()
                .and_then(|(p, n)| fs::read(p.dir(root).join(n)).ok());
            return match picture {
                Some(png) => reply(out, "200 OK", "image/png", &png),
                None => fail(out, "404 Not Found", "That file isn't there"),
            };
        }
        // The hidden Logs tab (tap the logo five times): the console's own logs, to read along.
        ("GET", ["api", "logs", name]) => {
            return match log_file(root, name) {
                Some(text) => reply(out, "200 OK", "text/plain; charset=utf-8", &text),
                None => fail(out, "404 Not Found", "That log isn't there"),
            };
        }
        ("PUT", ["api", "games", system, name]) => {
            upload(root, system, name, req.length, reader)
        }
        ("DELETE", ["api", "games", system, name]) => delete(root, system, name),
        ("DELETE", ["api", "disc", system, name]) => delete_disc(root, system, name),
        ("PUT", ["api", "trylabel"]) => picture(req.length, reader)
            .and_then(|png| fs::write(std::env::temp_dir().join(TRY_LABEL), png).map_err(|_| "The picture can't be shown")),
        ("PUT", ["api", "label", system, name]) => label(root, system, name, req.length, reader),
        ("DELETE", ["api", "label", system, name]) => drop_label(root, system, name),
        ("GET", ["api", "label", system, name]) => {
            return match label_file(root, system, name).and_then(|f| fs::read(f).ok()) {
                Some(png) => reply(out, "200 OK", "image/png", &png),
                None => fail(out, "404 Not Found", "No label"),
            };
        }
        // The labels the console finds online for a game, or for a game searched by name.
        ("GET", ["api", "versions", system, name]) => {
            return match found_versions(root, system, name, None) {
                Ok(json) => reply(out, "200 OK", "application/json", json.as_bytes()),
                Err(why) => fail(out, "404 Not Found", why),
            };
        }
        ("GET", ["api", "versions", system, name, game]) => {
            return match game.parse().map_err(|_| "No such game").and_then(|g| found_versions(root, system, name, Some(g))) {
                Ok(json) => reply(out, "200 OK", "application/json", json.as_bytes()),
                Err(why) => fail(out, "404 Not Found", why),
            };
        }
        ("GET", ["api", "version", n]) => {
            return match n.parse::<usize>().ok().and_then(|n| fs::read(versions_dir().join(format!("{n}.png"))).ok()) {
                Some(png) => reply(out, "200 OK", "image/png", &png),
                None => fail(out, "404 Not Found", "No label"),
            };
        }
        ("GET", ["api", "labelsearch", system, words]) => {
            return match search_games(system, words) {
                Ok(json) => reply(out, "200 OK", "application/json", json.as_bytes()),
                Err(why) => fail(out, "404 Not Found", why),
            };
        }
        // A game's battery save and save states: listed, downloaded and added from the page.
        ("GET", ["api", "saves", system, name]) => {
            return match saves_json(root, system, name) {
                Ok(json) => reply(out, "200 OK", "application/json", json.as_bytes()),
                Err(why) => fail(out, "404 Not Found", why),
            };
        }
        // What the console knows of a game: cart shell and marker, for the page's detail sheet.
        ("GET", ["api", "info", system, name]) => {
            return match info_json(root, system, name) {
                Ok(json) => reply(out, "200 OK", "application/json", json.as_bytes()),
                Err(why) => fail(out, "404 Not Found", why),
            };
        }
        // A cart's colour, finish and shape, written where the cart studio writes them.
        ("PUT", ["api", "shell", system, name]) => {
            let mut body = String::new();
            if req.length > 64 || (&mut *reader).take(req.length).read_to_string(&mut body).is_err() {
                return fail(out, "400 Bad Request", "Not a shell");
            }
            return match set_shell(root, system, name, body.trim()) {
                Ok(()) => {
                    // These routes answer themselves, so the end of the function never tells.
                    tell_console("PUT", path.as_slice(), true);
                    reply(out, "200 OK", "text/plain", b"ok")
                }
                Err(why) => fail(out, "400 Bad Request", why),
            };
        }
        // The ink a blank cart's title is written in.
        ("PUT", ["api", "marker", system, name]) => {
            let mut body = String::new();
            if req.length > 16 || (&mut *reader).take(req.length).read_to_string(&mut body).is_err() {
                return fail(out, "400 Bad Request", "Not an ink");
            }
            let ink = ink(body.trim());
            return match (ink, cart_of(root, system, name)) {
                (Some(ink), Some(cart)) => match slot_store::write_marker(root, &cart.stem, ink) {
                    Ok(()) => {
                        tell_console("PUT", path.as_slice(), true);
                        reply(out, "200 OK", "text/plain", b"ok")
                    }
                    Err(_) => fail(out, "400 Bad Request", "The card can't be written"),
                },
                _ => fail(out, "400 Bad Request", "Not an ink"),
            };
        }
        // Laying a game on the Deck or among the favourites, or taking it off.
        ("PUT", ["api", "list", which @ ("deck" | "favorites"), system, name]) => {
            let mut body = String::new();
            if req.length > 4 || (&mut *reader).take(req.length).read_to_string(&mut body).is_err() {
                return fail(out, "400 Bad Request", "Not a choice");
            }
            return match game_of(root, system, name) {
                Ok((p, stem)) => match slot_store::set_on_list(root, *which == "deck", p, &stem, body.trim() == "1") {
                    Ok(()) => {
                        // Told to the console here: this route answers itself, so the end of
                        // the function never says it.
                        tell_console("PUT", path.as_slice(), true);
                        reply(out, "200 OK", "text/plain", b"ok")
                    }
                    Err(_) => fail(out, "400 Bad Request", "The card can't be written"),
                },
                Err(why) => fail(out, "404 Not Found", why),
            };
        }
        // The cart's picture; with a look behind it (the studio's line, the marker, the label), that
        // look is only shown, not written.
        ("GET", ["api", "cart", system, name, look @ ..]) => {
            return match cart_png(root, system, name, look) {
                Some(png) => reply(out, "200 OK", "image/png", &png),
                None => fail(out, "404 Not Found", "No cart"),
            };
        }
        // The label's own picture, fetched for the page: 200 when the cart is sharper now.
        ("PUT", ["api", "sharpen", system, name]) => {
            return match fetch_large_label(root, system, name) {
                true => reply(out, "200 OK", "text/plain", b"1"),
                false => reply(out, "200 OK", "text/plain", b"0"),
            };
        }
        ("GET", ["api", "save", system, name]) => {
            return match game_of(root, system, name)
                .ok()
                .and_then(|(p, stem)| sav_file(root, p, &stem))
                .and_then(|f| fs::read(f).ok())
            {
                Some(sav) => reply(out, "200 OK", "application/octet-stream", &sav),
                None => fail(out, "404 Not Found", "No save"),
            };
        }
        ("PUT", ["api", "save", system, name]) => {
            put_save(root, system, name, req.length, reader)
        }
        ("GET", ["api", "state", system, name, core, stamp]) => {
            return match state_file(root, system, name, core, stamp, "state")
                .and_then(|f| fs::read(f).ok())
            {
                Some(state) => reply(out, "200 OK", "application/octet-stream", &state),
                None => fail(out, "404 Not Found", "That state isn't there"),
            };
        }
        ("GET", ["api", "statepic", system, name, core, stamp]) => {
            return match state_file(root, system, name, core, stamp, "png")
                .and_then(|f| fs::read(f).ok())
            {
                Some(png) => reply(out, "200 OK", "image/png", &png),
                None => fail(out, "404 Not Found", "No picture"),
            };
        }
        ("PUT", ["api", "state", system, name, stamp]) => {
            put_state(root, system, name, stamp, req.length, reader)
        }
        ("POST", ["api", "rename", system, name]) => {
            let mut to = String::new();
            if req.length > 1024
                || (&mut *reader)
                    .take(req.length)
                    .read_to_string(&mut to)
                    .is_err()
            {
                Err("Bad name")
            } else {
                rename(root, system, name, to.trim())
            }
        }
        _ => return fail(out, "404 Not Found", "Not found"),
    };
    tell_console(req.method.as_str(), path.as_slice(), result.is_ok());
    match result {
        Ok(()) => reply(out, "200 OK", "text/plain", b"OK"),
        Err(why) => fail(out, "409 Conflict", why),
    }
}

/// What the page just did, one word a line, for the console to show as a toast (slot's
/// app.rs reads and empties it while the Manager is open).
pub const NEWS: &str = "/tmp/gravy-manager-news";

fn tell_console(method: &str, path: &[&str], ok: bool) {
    let word = match (method, path, ok) {
        ("PUT", ["api", "games", system, _], true) => match Place::named(system) {
            Some(Place::Games(_)) => "game",
            Some(Place::Bios) => "bios",
            Some(Place::Wallpapers) => "wallpaper",
            _ => return,
        },
        ("PUT" | "DELETE", ["api", "label", ..], true) => "label",
        ("PUT", ["api", "shell" | "marker", ..], true) => "cart",
        ("PUT", ["api", "list", ..], true) => "lists",
        ("PUT", ["api", "games" | "label", ..] | ["api", "update", "zip"], false) => "failed",
        // A screenshot taken away says nothing on the console; a game says so by name of kind.
        ("DELETE", ["api", "games", system, _], true) => match Place::named(system) {
            Some(Place::Screenshots | Place::Wallpapers) => return,
            Some(Place::Games(_)) => "gamedeleted",
            Some(Place::Bios) => "biosdeleted",
            None => return,
        },
        ("DELETE", ["api", "disc", ..], true) => "discdeleted",
        ("POST", ["api", "rename", ..], true) => "renamed",
        _ => return,
    };
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(NEWS) {
        let _ = writeln!(f, "{word}");
    }
}

/// A folder the page looks after: a shelf's games, the BIOS files or the wallpapers.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    Games(Platform),
    Bios,
    Wallpapers,
    /// Taken on the console: looked at, downloaded and deleted, never added or renamed.
    Screenshots,
}

impl Place {
    const ALL: [Place; 10] = [
        Place::Games(Platform::Gb),
        Place::Games(Platform::Gbc),
        Place::Games(Platform::Gba),
        Place::Games(Platform::Nes),
        Place::Games(Platform::Snes),
        Place::Games(Platform::Md),
        Place::Games(Platform::Psx),
        Place::Bios,
        Place::Wallpapers,
        Place::Screenshots,
    ];

    fn key(self) -> &'static str {
        match self {
            Place::Games(p) => p.dir_name(),
            Place::Bios => "BIOS",
            Place::Wallpapers => "WALLPAPERS",
            Place::Screenshots => "SCREENSHOTS",
        }
    }

    fn named(key: &str) -> Option<Place> {
        Place::ALL.into_iter().find(|p| p.key() == key)
    }

    fn dir(self, root: &Path) -> PathBuf {
        match self {
            Place::Games(p) => root.join("Games").join(p.dir_name()),
            Place::Bios => root.join("BIOS"),
            Place::Wallpapers => root.join("Wallpapers"),
            Place::Screenshots => root.join("Screenshots"),
        }
    }

    fn accepts(self, name: &str) -> bool {
        let ext = |list: &[&str]| {
            Path::new(name)
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| list.iter().any(|k| e.eq_ignore_ascii_case(k)))
        };
        match self {
            // A cue sheet names the .bin files that go with it.
            Place::Games(Platform::Psx) => Platform::Psx.accepts(Path::new(name)) || ext(&["bin"]),
            Place::Games(p) => p.accepts(Path::new(name)),
            // slot_ files are made by slot itself from the Super Game Boy program.
            Place::Bios => ext(&["bin", "sfc", "smc"]) && !name.starts_with("slot_") && name != "sk.bin",
            Place::Wallpapers | Place::Screenshots => ext(&["png"]),
        }
    }

    fn wrong_kind(self) -> &'static str {
        match self {
            Place::Games(Platform::Gb | Platform::Gbc) => "Only .gb and .gbc files go here",
            Place::Games(Platform::Gba) => "Only .gba files go here",
            Place::Games(Platform::Nes) => "Only .nes files go here",
            Place::Games(Platform::Snes) => "Only .sfc and .smc files go here",
            Place::Games(Platform::Md) => "Only .md, .gen, .bin and .smd files go here",
            Place::Games(Platform::Psx) => "Only .cue, .bin, .chd, .pbp, .iso, .img and .m3u files go here",
            Place::Bios => "Only .bin, .sfc and .smc files go here",
            Place::Wallpapers | Place::Screenshots => "Only .png pictures go here",
        }
    }
}

/// A packed file (.zip, .7z, ...): the cores only open bare games, so it never goes on.
fn packed(name: &str) -> bool {
    let packs = ["zip", "7z", "rar", "gz", "tar"];
    Path::new(name)
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| packs.iter().any(|k| e.eq_ignore_ascii_case(k)))
}

/// A file name as the card may hold it: one name in its folder, never a path, a hidden file
/// or a file slot would not use.
fn checked(system: &str, name: &str) -> Result<(Place, String), &'static str> {
    let place = Place::named(system).ok_or("Unknown folder")?;
    let name = name.trim();
    // A screenshot taken in a game sits in its system's folder: "GB/Tetris 2026-10-20_09-14-02.png".
    let (sub, leaf) = match (place, name.split_once('/')) {
        (Place::Screenshots, Some((sub, leaf)))
            if Platform::ALL.iter().any(|p| p.dir_name() == sub) =>
        {
            (Some(sub), leaf)
        }
        _ => (None, name),
    };
    let name = leaf;
    let bad = name.is_empty()
        || name.len() > 200
        || name.starts_with('.')
        || name.contains(['/', '\\', '\0'])
        || name.chars().any(char::is_control);
    if bad {
        return Err("That name can't be used");
    }
    if packed(name) {
        return Err("Unzip it first: the console can't open .zip or .7z files");
    }
    if !place.accepts(name) {
        return Err(place.wrong_kind());
    }
    Ok((
        place,
        match sub {
            Some(sub) => format!("{sub}/{name}"),
            None => name.to_owned(),
        },
    ))
}

/// The pictures in a folder, as names and sizes, each with when it was written.
fn pictures(dir: &Path, prefix: &str, place: Place, out: &mut Vec<(String, u64, u64)>) {
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        let Ok(name) = e.file_name().into_string() else {
            continue;
        };
        let Ok(meta) = e.metadata() else {
            continue;
        };
        if meta.is_file() && !name.starts_with('.') && place.accepts(&name) {
            let when = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map_or(0, |d| d.as_secs());
            out.push((format!("{prefix}{name}"), meta.len(), when));
        }
    }
}

/// A disc game is one row: later discs and the .bin tracks named in a cue sheet are not listed,
/// and the first disc stands for all of them, with their sizes added up.
fn psx_games(dir: &Path, found: Vec<(String, u64, u64)>) -> Vec<(String, u64, u64)> {
    let size = |p: &Path| fs::metadata(p).map_or(0, |m| m.len());
    let tracks: Vec<String> = found
        .iter()
        .filter(|(n, _, _)| n.to_ascii_lowercase().ends_with(".cue"))
        .flat_map(|(n, _, _)| slot_store::cue_files(&dir.join(n)))
        .map(|f| f.to_lowercase())
        .collect();
    found
        .into_iter()
        .filter(|(n, _, _)| !tracks.contains(&n.to_lowercase()))
        .filter_map(|(n, bytes, when)| {
            let path = dir.join(&n);
            let discs = slot_store::sibling_discs(&path);
            if discs.first().is_some_and(|first| *first != path) {
                return None;
            }
            let total = slot_store::game_files(&path).iter().map(|f| size(f)).sum::<u64>().max(bytes);
            Some((n, total, when))
        })
        .collect()
}

/// CRC-32 of a boot ROM, the same sum the console checks.
fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xEDB8_8320 & 0u32.wrapping_sub(crc & 1));
        }
    }
    !crc
}

/// MD5 of a file, as lowercase hex: the sum the PlayStation BIOS dumps are known by.
fn md5_hex(data: &[u8]) -> String {
    const S: [u32; 64] = [
        7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 5, 9, 14, 20, 5, 9, 14, 20, 5, 9, 14, 20, 5, 9, 14, 20, 4, 11, 16, 23, 4, 11, 16, 23, 4,
        11, 16, 23, 4, 11, 16, 23, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21,
    ];
    let k: Vec<u32> = (0..64).map(|i| ((i as f64 + 1.0).sin().abs() * 4294967296.0) as u32).collect();
    let (mut a0, mut b0, mut c0, mut d0) = (0x6745_2301u32, 0xefcd_ab89u32, 0x98ba_dcfeu32, 0x1032_5476u32);
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&((data.len() as u64) * 8).to_le_bytes());
    for chunk in msg.chunks(64) {
        let m: Vec<u32> = chunk.chunks(4).map(|w| u32::from_le_bytes([w[0], w[1], w[2], w[3]])).collect();
        let (mut a, mut b, mut c, mut d) = (a0, b0, c0, d0);
        for i in 0..64 {
            let (f, g) = match i / 16 {
                0 => ((b & c) | (!b & d), i),
                1 => ((d & b) | (!d & c), (5 * i + 1) % 16),
                2 => (b ^ c ^ d, (3 * i + 5) % 16),
                _ => (c ^ (b | !d), (7 * i) % 16),
            };
            let f = f.wrapping_add(a).wrapping_add(k[i]).wrapping_add(m[g]);
            a = d;
            d = c;
            c = b;
            b = b.wrapping_add(f.rotate_left(S[i]));
        }
        a0 = a0.wrapping_add(a);
        b0 = b0.wrapping_add(b);
        c0 = c0.wrapping_add(c);
        d0 = d0.wrapping_add(d);
    }
    [a0, b0, c0, d0].iter().flat_map(|w| w.to_le_bytes()).map(|b| format!("{b:02x}")).collect()
}

/// What the console makes of a BIOS file, status "ok", "no" (missing) or "bad", with what is wrong.
/// The same tests as the console: Game Boy and Game Boy Color boot ROMs on size and checksum, the
/// Game Boy Advance one on size and first byte, a Super Game Boy program on the title in its
/// header (any name), a PlayStation BIOS on its 512 KB and version text (any name).
fn bios_rows(dir: &Path) -> Vec<(&'static str, &'static str, String, &'static str, &'static str, &'static str, String)> {
    let names: Vec<String> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| !n.starts_with('.') && !n.starts_with("slot_"))
        .collect();
    let find = |want: &str| names.iter().find(|n| n.as_str() == want).cloned();
    let read = |n: &str| fs::read(dir.join(n)).unwrap_or_default();
    let mut rows = Vec::new();
    let boot = |want: &str, size: usize, crc: u32| match find(want) {
        None => ("no", "", String::new()),
        Some(n) => {
            let b = read(&n);
            if b.len() != size {
                ("bad", "Wrong size", n)
            } else if crc32(&b) != crc {
                ("bad", "Checksum mismatch", n)
            } else {
                ("ok", "", n)
            }
        }
    };
    let (s, d, f) = boot("gb_bios.bin", 0x100, 0x59C8_598E);
    rows.push(("Game Boy", "Optional", "gb_bios.bin".into(), "Boot logo", s, d, f));
    let (s, d, f) = boot("gbc_bios.bin", 0x900, 0x4188_4E46);
    rows.push(("Game Boy Color", "Optional", "gbc_bios.bin".into(), "Boot logo", s, d, f));
    let (s, d, f) = match find("gba_bios.bin") {
        None => ("no", "", String::new()),
        Some(n) => {
            let b = read(&n);
            if b.len() != 16 * 1024 {
                ("bad", "Wrong size", n)
            } else if b[0] != 0x18 {
                ("bad", "Not a Game Boy Advance BIOS", n)
            } else {
                ("ok", "", n)
            }
        }
    };
    rows.push(("Game Boy Advance", "Recommended", "gba_bios.bin".into(), "Startup", s, d, f));
    // Super Game Boy: the title in the SNES header names program 1 or 2.
    let sgb = |b: &[u8]| -> Option<u8> {
        let b = if b.len() % 0x8000 == 512 { &b[512..] } else { b };
        match b.get(0x7fc0..0x7fd5)? {
            b"Super GAMEBOY        " => Some(1),
            b"Super GAMEBOY2       " => Some(2),
            _ => None,
        }
    };
    let mut found: [Option<String>; 2] = [None, None];
    let mut notsgb: Vec<String> = Vec::new();
    for n in names.iter().filter(|n| {
        let l = n.to_ascii_lowercase();
        l.ends_with(".sfc") || l.ends_with(".smc")
    }) {
        let b = read(n);
        match if b.len() <= 0x100000 { sgb(&b) } else { None } {
            Some(w) => found[usize::from(w - 1)].get_or_insert_with(|| n.clone()),
            None => {
                notsgb.push(n.clone());
                continue;
            }
        };
    }
    for (i, want) in ["SGB1.sfc", "SGB2.sfc"].into_iter().enumerate() {
        let named = notsgb.iter().find(|n| n.as_str() == want).cloned();
        let (s, d, f) = match (&found[i], named) {
            (Some(n), _) => ("ok", "", n.clone()),
            (None, Some(n)) => ("bad", "Not a Super Game Boy program", n),
            _ => ("no", "", String::new()),
        };
        rows.push(("Super Nintendo", "Optional", want.into(), if i == 0 { "Super Game Boy borders" } else { "Super Game Boy 2 borders" }, s, d, f));
    }
    let (s, f) = match find("sk2chip.bin") {
        Some(n) if fs::metadata(dir.join(&n)).is_ok_and(|m| m.len() > 0) => ("ok", n),
        Some(n) => ("bad", n),
        None => ("no", String::new()),
    };
    rows.push(("Mega Drive", "Needed", "sk2chip.bin".into(), "Sonic & Knuckles lock-on", s, if s == "bad" { "Empty file" } else { "" }, f));
    // PlayStation: the three BIOS files the emulator lists first (scph5500, 5501, 5502, its
    // preferred files, in that order, so it takes them over any other when they are there),
    // checked on their known MD5 sums.
    for (want, sub, sum) in [
        ("scph5501.bin", "US · Compatibility", "490f666e1afb15b7362b406ed1cea246"),
        ("scph5502.bin", "Europe · Compatibility", "32736f17079d0b2b7024407c39bd3050"),
        ("scph5500.bin", "Japan · Compatibility", "8dd7d5296a650fac7319bce665a6a53c"),
    ] {
        let (s, d, f) = match find(want) {
            None => ("no", "", String::new()),
            Some(n) => {
                let b = read(&n);
                if b.len() != 512 * 1024 {
                    ("bad", "Wrong size", n)
                } else if md5_hex(&b) != sum {
                    ("bad", "Checksum mismatch", n)
                } else {
                    ("ok", "", n)
                }
            }
        };
        rows.push(("PlayStation", "Recommended", want.into(), sub, s, d, f));
    }
    rows
}

fn list(root: &Path) -> String {
    let mut json = String::from("{\"systems\":{");
    let wear = slot_store::wear::WearBook::read(root);
    for (i, p) in Place::ALL.into_iter().enumerate() {
        let mut found = Vec::new();
        pictures(&p.dir(root), "", p, &mut found);
        if p == Place::Screenshots {
            for sub in Platform::ALL.map(Platform::dir_name) {
                pictures(&p.dir(root).join(sub), &format!("{sub}/"), p, &mut found);
            }
            // Newest first, as the console's own Screenshots page shows them.
            found.sort_by(|a, b| b.2.cmp(&a.2));
        } else {
            found.sort_by_key(|(n, _, _)| slot_store::sort_key(stem(n)));
        }
        if p == Place::Games(Platform::Psx) {
            found = psx_games(&p.dir(root), found);
        }
        let games = found;
        if i > 0 {
            json.push(',');
        }
        json.push_str(&format!("\"{}\":[", p.key()));
        // A game says whether it has a label, downloaded or the user's own.
        let (decks, favs) = (slot_store::list_members(root, true), slot_store::list_members(root, false));
        let labels = match p {
            Place::Games(platform) => Some(label_names(root, platform)),
            _ => None,
        };
        for (j, (name, size, when)) in games.iter().enumerate() {
            if j > 0 {
                json.push(',');
            }
            match (&labels, p) {
                (Some(l), Place::Games(platform)) => {
                    let has = l.contains(&format!("{}.png", stem(name)).to_lowercase());
                    // For sorting on the page: when it came onto the card (the day the shelf
                    // first showed it, else the file's own date) and how long it has been played.
                    let e = wear.get(&slot_store::wear::key(platform, stem(name)));
                    let added = if e.first_seen > 0 { e.first_seen } else { *when };
                    let on = |l: &[slot_store::Recent]| u8::from(l.iter().any(|r| r.platform == platform && r.stem == stem(name)));
                    json.push_str(&format!(
                        "[{},{size},{},{added},{},{},{},{},{},{}]",
                        quote(name),
                        u8::from(has),
                        e.play_secs,
                        on(&decks),
                        on(&favs),
                        e.played_at,
                        quote(&slot_ui::clean_label(stem(name))),
                        if platform == Platform::Psx { slot_store::sibling_discs(&p.dir(root).join(name)).len() } else { 1 }
                    ))
                }
                _ => json.push_str(&format!("[{},{size}]", quote(name))),
            }
        }
        json.push(']');
    }
    // The console's logs, for the hidden Logs tab; newest change first.
    let mut logs = Vec::new();
    for e in fs::read_dir(root.join("Logs")).into_iter().flatten().flatten() {
        let (Ok(name), Ok(meta)) = (e.file_name().into_string(), e.metadata()) else {
            continue;
        };
        if meta.is_file() && !name.starts_with('.') {
            logs.push((name, meta.len(), meta.modified().ok()));
        }
    }
    logs.sort_by(|a, b| b.2.cmp(&a.2));
    let logs: Vec<String> = logs.iter().map(|(n, b, _)| format!("[{},{b}]", quote(n))).collect();
    json.push_str(&format!(",\"LOGS\":[{}]", logs.join(",")));
    // The BIOS page's checklist: group, marking, file it expects, what it is for, state, what is wrong, file found.
    let check: Vec<String> = bios_rows(&Place::Bios.dir(root))
        .iter()
        .map(|(g, r, n, p, s, d, f)| format!("[{},{},{},{},{},{},{}]", quote(g), quote(r), quote(n), quote(p), quote(s), quote(d), quote(f)))
        .collect();
    json.push_str(&format!(",\"BIOSCHECK\":[{}]", check.join(",")));
    // North America (Honolulu to Halifax) says Genesis, the rest Mega Drive, as on the console.
    let st = slot_store::read_slot_state(root);
    let america = match st.time_zone.and_then(slot_store::zone_named) {
        Some(zone) => zone.standard_min <= -240,
        None => (-600..=-240).contains(&st.utc_offset_min),
    };
    json.push_str(&format!("}},\"free\":{},\"america\":{america}}}", free(root)));
    json
}

/// One log from Logs/, only a plain name there; a long one hands out its last 4 MB.
fn log_file(root: &Path, name: &str) -> Option<Vec<u8>> {
    if name.is_empty() || name.starts_with('.') || name.contains(['/', '\\']) {
        return None;
    }
    let mut f = File::open(root.join("Logs").join(name)).ok()?;
    let len = f.metadata().ok().filter(|m| m.is_file())?.len();
    const MAX: u64 = 4 << 20;
    if len > MAX {
        use std::io::Seek;
        f.seek(std::io::SeekFrom::Start(len - MAX)).ok()?;
    }
    let mut text = Vec::new();
    f.take(MAX).read_to_end(&mut text).ok()?;
    Some(text)
}

pub(crate) fn quote(s: &str) -> String {
    let mut q = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => q.push_str("\\\""),
            '\\' => q.push_str("\\\\"),
            c if (c as u32) < 0x20 => q.push_str(&format!("\\u{:04x}", c as u32)),
            c => q.push(c),
        }
    }
    q.push('"');
    q
}

pub(crate) fn free(root: &Path) -> u64 {
    use std::os::unix::ffi::OsStrExt;
    let Ok(path) = std::ffi::CString::new(root.as_os_str().as_bytes()) else {
        return 0;
    };
    let mut s: libc::statvfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::statvfs(path.as_ptr(), &mut s) } != 0 {
        return 0;
    }
    s.f_bavail as u64 * s.f_frsize as u64
}

/// Written beside its place under a hidden name, then renamed: a game cut off halfway never
/// reaches the shelf.
fn upload(
    root: &Path,
    system: &str,
    name: &str,
    length: u64,
    body: &mut impl Read,
) -> Result<(), &'static str> {
    let (p, name) = checked(system, name)?;
    if p == Place::Screenshots {
        return Err("Screenshots are taken on the console");
    }
    let max = if p == Place::Games(Platform::Psx) { MAX_UPLOAD_CD } else { MAX_UPLOAD };
    if length == 0 || length > max {
        return Err("That file is too big to be a game");
    }
    if length + (16 << 20) > free(root) {
        return Err("The card is full");
    }
    let dir = p.dir(root);
    fs::create_dir_all(&dir).map_err(|_| "The card can't be written")?;
    let to = dir.join(&name);
    if exists_any_case(&dir, &name) {
        return Err("A file with that name is already there");
    }
    let part = dir.join(format!("{PART}{}", PART_SEQ.fetch_add(1, Ordering::SeqCst)));
    let written = (|| -> std::io::Result<()> {
        let mut f = File::create(&part)?;
        let copied = std::io::copy(&mut body.take(length), &mut f)?;
        if copied != length {
            return Err(std::io::ErrorKind::UnexpectedEof.into());
        }
        f.sync_all()?;
        fs::rename(&part, &to)
    })();
    if written.is_err() {
        let _ = fs::remove_file(&part);
        return Err("The upload stopped halfway");
    }
    Ok(())
}

const MAX_LABEL: u64 = 8 << 20;

/// Where the versions found for the studio wait until one is picked.
fn versions_dir() -> PathBuf {
    std::env::temp_dir().join("gravy-manager-versions")
}

/// The console's own lookup (its studio's label tab): every version LaunchBox holds, best first,
/// as the regions; the pictures wait in `versions_dir`.
fn found_versions(root: &Path, system: &str, name: &str, game: Option<u64>) -> Result<String, &'static str> {
    let cart = cart_of(root, system, name).ok_or("That game isn't there")?;
    let mut downloader = slot_labels::Downloader::default();
    let got = match game {
        Some(g) => downloader.versions_of_at(&cart, g, TIMES),
        None => downloader.versions_at(&cart, TIMES),
    };
    let found = match got {
        Ok(v) => v,
        Err(slot_labels::Error::Unavailable(_) | slot_labels::Error::Image(_)) => Vec::new(),
        Err(_) => return Err("The console can't reach the internet"),
    };
    let dir = versions_dir();
    let _ = fs::remove_dir_all(&dir);
    let _ = fs::create_dir_all(&dir);
    let mut regions = Vec::new();
    for (i, v) in found.iter().enumerate() {
        if slot_store::atomic_write(&dir.join(format!("{i}.png")), &v.png).is_err() {
            break;
        }
        regions.push(match v.region.as_str() {
            "" => "Version".to_owned(),
            "North America" | "United States" => "USA".to_owned(),
            r => r.to_owned(),
        });
    }
    Ok(format!("[{}]", regions.iter().map(|r| quote(r)).collect::<Vec<_>>().join(",")))
}

/// The games a search finds for a shelf: id and name.
fn search_games(system: &str, words: &str) -> Result<String, &'static str> {
    let Some(Place::Games(platform)) = Place::named(system) else {
        return Err("Only games have labels");
    };
    let games = slot_labels::Downloader::default()
        .search(words.trim(), platform)
        .map_err(|_| "The console can't reach the internet")?;
    Ok(format!(
        "[{}]",
        games.iter().map(|g| format!("[{},{}]", g.id, quote(&g.name))).collect::<Vec<_>>().join(",")
    ))
}

/// The label picked in the page's studio, shown on the cart until it is saved.
const TRY_LABEL: &str = "gravy-manager-label.png";

/// A PNG the page sends.
fn picture(length: u64, body: &mut impl Read) -> Result<Vec<u8>, &'static str> {
    if length == 0 || length > MAX_LABEL {
        return Err("That picture is too big");
    }
    let mut png = Vec::with_capacity(length as usize);
    if body.take(length).read_to_end(&mut png).is_err() || png.len() as u64 != length {
        return Err("The upload stopped halfway");
    }
    if !png.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err("That isn't a picture");
    }
    Ok(png)
}

/// A game's own label, a PNG the page made of the picture picked on the phone: it takes the
/// place of any label there was, downloaded or not, under the game's name.
fn label(
    root: &Path,
    system: &str,
    name: &str,
    length: u64,
    body: &mut impl Read,
) -> Result<(), &'static str> {
    let (p, name) = checked(system, name)?;
    let Place::Games(platform) = p else {
        return Err("Only games have labels");
    };
    if !p.dir(root).join(&name).is_file() {
        return Err("That game isn't there");
    }
    let png = picture(length, body)?;
    let dir = root.join("Labels").join(platform.dir_name());
    fs::create_dir_all(&dir).map_err(|_| "The card can't be written")?;
    let file = format!("{}.png", stem(&name));
    // The card is FAT and labels are found in any case: the old one goes, whatever its case.
    for e in fs::read_dir(&dir).into_iter().flatten().flatten() {
        if e.file_name().to_str().is_some_and(|n| n.eq_ignore_ascii_case(&file)) {
            let _ = fs::remove_file(e.path());
        }
    }
    slot_store::atomic_write(&dir.join(&file), &png).map_err(|_| "The card can't be written")
}

/// The label files of a platform's games, lower case.
fn label_names(root: &Path, platform: Platform) -> std::collections::HashSet<String> {
    fs::read_dir(root.join("Labels").join(platform.dir_name()))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .map(|n| n.to_lowercase())
        .collect()
}

/// A game's label on the card, in whatever case it was written.
fn label_file(root: &Path, system: &str, name: &str) -> Option<std::path::PathBuf> {
    let (Place::Games(platform), name) = checked(system, name).ok()? else {
        return None;
    };
    let want = format!("{}.png", stem(&name));
    fs::read_dir(root.join("Labels").join(platform.dir_name()))
        .ok()?
        .flatten()
        .find(|e| e.file_name().to_str().is_some_and(|n| n.eq_ignore_ascii_case(&want)))
        .map(|e| e.path())
}

/// The label goes: the console looks one up online again next time.
fn drop_label(root: &Path, system: &str, name: &str) -> Result<(), &'static str> {
    let file = label_file(root, system, name).ok_or("No label")?;
    fs::remove_file(file).map_err(|_| "The card can't be written")
}

/// Larger than any battery save (GBA flash 128 KB, SNES 128 KB, plus a clock).
const MAX_SAVE: u64 = 1 << 20;
/// Larger than any save state of the five cores.
const MAX_STATE: u64 = 8 << 20;

/// A game on a shelf, by its file name: its platform and the stem its saves are kept under.
fn game_of(root: &Path, system: &str, name: &str) -> Result<(Platform, String), &'static str> {
    let (p, name) = checked(system, name)?;
    let Place::Games(platform) = p else {
        return Err("Only games have saves");
    };
    if !p.dir(root).join(&name).is_file() {
        return Err("That game isn't there");
    }
    Ok((platform, stem(&name).to_owned()))
}

/// The battery save the console reads: the .sav, else a .srm.
fn sav_file(root: &Path, p: Platform, stem: &str) -> Option<PathBuf> {
    let dir = root.join("Saves").join(p.dir_name());
    ["sav", "srm"]
        .iter()
        .map(|e| dir.join(format!("{stem}.{e}")))
        .find(|f| f.is_file())
}

/// The core folders under States/<platform> that hold states of this game.
fn state_dirs(root: &Path, p: Platform, stem: &str) -> Vec<(slot_store::Core, PathBuf)> {
    slot_store::Core::ALL
        .into_iter()
        .filter(|c| c.runs(p))
        .map(|c| (c, root.join("States").join(p.dir_name()).join(c.as_str()).join(stem)))
        .filter(|(_, d)| d.is_dir())
        .collect()
}

fn secs(m: &fs::Metadata) -> u64 {
    m.modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs())
}

/// `{"sav":[size,modified]|null,"states":[[core,stamp,size,picture],...]}`, newest state first.
/// The game as the console's own scan knows it: its shell, label and marker.
fn cart_of(root: &Path, system: &str, name: &str) -> Option<slot_store::Cart> {
    let (p, stem) = game_of(root, system, name).ok()?;
    let mut cart = slot_store::scan(root).ok()?.into_iter().find(|c| c.platform == p && c.stem == stem)?;
    cart.read_header();
    Some(cart)
}

/// What the page's detail sheet shows and its cart rows need, as the studio has it: the cart's
/// pick, the shell it really shipped in, the plain cart Original stands for per shape, and the
/// shape it has when none is picked.
fn info_json(root: &Path, system: &str, name: &str) -> Result<String, &'static str> {
    use slot_store::{Outline, ShellFinish};
    use slot_ui::{Finish, Mould, Shell};
    let mut cart = cart_of(root, system, name).ok_or("That game isn't there")?;
    let word = |f: ShellFinish| match f {
        ShellFinish::Solid => "solid",
        ShellFinish::Clear => "clear",
        ShellFinish::Glitter => "glitter",
        ShellFinish::SolidGlitter => "solid-glitter",
        ShellFinish::Metallic => "metallic",
        ShellFinish::Own => "own",
    };
    let look = |c: [u8; 3], f: ShellFinish| format!("[\"{:02x}{:02x}{:02x}\",\"{}\"]", c[0], c[1], c[2], word(f));
    let plastic = |s: Shell| {
        look(
            s.colour,
            match s.finish {
                Finish::Solid => ShellFinish::Solid,
                Finish::Translucent => ShellFinish::Clear,
                Finish::Glitter => ShellFinish::Glitter,
                Finish::SolidGlitter => ShellFinish::SolidGlitter,
                Finish::Metallic => ShellFinish::Metallic,
            },
        )
    };
    let edit = editable(&cart);
    // Read before the outline below is reset: it is the pick that says which model the cart is.
    let special = special_json(&cart);
    let pick = cart.shell.map_or("null".to_owned(), |c| look(c.colour, c.finish));
    let shape = |m: Mould| match m {
        Mould::Rounded | Mould::SnesPal | Mould::MdJp => "\"rounded\"",
        _ => "\"notched\"",
    };
    let marker = cart.marker.map_or("null".to_owned(), |m| format!("\"{:02x}{:02x}{:02x}\"", m[0], m[1], m[2]));
    let real = plastic(slot_ui::original_shell(&cart));
    let model = shape(slot_ui::mould_of(&cart));
    let models = matches!(cart.platform, Platform::Gbc | Platform::Snes | Platform::Md);
    if let Some(c) = &mut cart.shell {
        c.outline = Outline::Auto;
    }
    let auto = shape(slot_ui::mould_of(&cart));
    // As the studio's own list (slot's app/link_core.rs, open_shell_picker).
    let (notched, rounded) = match cart.platform {
        Platform::Gb => (slot_ui::DMG_SHELL, slot_ui::DMG_SHELL),
        Platform::Gbc => (slot_ui::DMG_SHELL, slot_ui::GBC_CLEAR_SHELL),
        Platform::Gba => (slot_ui::DEFAULT_SHELL, slot_ui::DEFAULT_SHELL),
        Platform::Nes => (slot_ui::TV_GREY_SHELL, slot_ui::TV_GREY_SHELL),
        Platform::Md => (slot_ui::MD_SHELL, slot_ui::MD_SHELL),
        Platform::Snes | Platform::Psx => (slot_ui::TV_GREY_SHELL, slot_ui::SFC_SHELL),
    };
    let (model, auto) = if models { (model, auto) } else { ("null", "null") };
    Ok(format!(
        "{{\"title\":{},\"deck\":{},\"favorite\":{},\"edit\":{edit},\"pick\":{pick},\"real\":{real},\"plain\":{{\"notched\":{},\"rounded\":{}}},\"model\":{model},\"auto\":{auto},\"marker\":{marker},\"special\":{special},\"discs\":{},{}}}",
        quote(&slot_ui::clean_label(&cart.stem)),
        slot_store::on_list(root, true, cart.platform, &cart.stem),
        slot_store::on_list(root, false, cart.platform, &cart.stem),
        plastic(notched),
        plastic(rounded),
        discs_json(&cart),
        story_json(root, &cart),
    ))
}

/// The discs of a multi-disc game as [name, size] pairs; null for any other game.
fn discs_json(cart: &slot_store::Cart) -> String {
    if cart.platform != Platform::Psx {
        return "null".into();
    }
    let discs = slot_store::sibling_discs(&cart.rom);
    if discs.len() < 2 {
        return "null".into();
    }
    let one: Vec<String> = discs
        .iter()
        .map(|d| {
            let bytes: u64 = slot_store::disc_files(d).iter().map(|f| fs::metadata(f).map_or(0, |m| m.len())).sum();
            format!("[{},{bytes}]", quote(d.file_name().and_then(|n| n.to_str()).unwrap_or("")))
        })
        .collect();
    format!("[{}]", one.join(","))
}

/// What has been played of a game, as far as the console kept it: play time and the last day, the
/// photo it was put away with, what it earned on RetroAchievements, its saves and its manual.
fn story_json(root: &Path, cart: &slot_store::Cart) -> String {
    let (p, stem) = (cart.platform, cart.stem.as_str());
    let e = slot_store::wear::WearBook::read(root).get(&slot_store::wear::key(p, stem));
    let mut moment: Option<(String, &str)> = None;
    let mut states = 0;
    for (core, dir) in state_dirs(root, p, stem) {
        // The state the last time left behind is named in `exit`; an older card has only the newest.
        let left = fs::read_to_string(dir.join("exit")).unwrap_or_default();
        let kept = slot_store::StateRing::new(root, p, core, stem).list().unwrap_or_default();
        states += kept.len();
        let left_here = kept.iter().any(|s| s.stamp == left.trim());
        for s in kept {
            let is_it = !left_here || s.stamp == left.trim();
            if is_it && s.thumb.is_file() && moment.as_ref().is_none_or(|(at, _)| *at < s.stamp) {
                moment = Some((s.stamp, core.as_str()));
            }
        }
    }
    let moment = moment.map_or("null".to_owned(), |(stamp, core)| format!("[\"{core}\",\"{stamp}\"]"));
    let manual = fs::read_to_string(root.join("System/Cache/Manual").join(p.dir_name()).join(format!("{stem}.pages")))
        .ok()
        .and_then(|n| n.trim().parse::<u32>().ok())
        .unwrap_or(0);
    let earned = crate::ra::user(root)
        .and_then(|_| fs::read_to_string(root.join(slot_store::ACHIEVEMENTS_DIR).join(p.dir_name()).join(format!("{stem}.tsv"))).ok())
        .and_then(|t| earned_json(&t))
        .unwrap_or("null".to_owned());
    format!(
        "\"played\":{},\"last\":{},\"moment\":{moment},\"save\":{},\"states\":{states},\"manual\":{manual},\"earned\":{earned}",
        e.play_secs,
        e.played_at,
        sav_file(root, p, stem).is_some(),
    )
}

/// Where every game with achievements stands, as
/// `[system, game, unlocked, total, points, points_total, last_time, last_badge]`.
fn ra_games(root: &Path) -> String {
    let files = |dir: PathBuf| fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path());
    let mut out = Vec::new();
    for dir in files(root.join(slot_store::ACHIEVEMENTS_DIR)) {
        for file in files(dir.clone()).filter(|f| f.extension().is_some_and(|x| x == "tsv")) {
            let (Some(system), Some(game)) = (dir.file_name(), file.file_stem()) else { continue };
            let text = fs::read_to_string(&file).unwrap_or_default();
            let mut lines = text.lines();
            let n: Vec<u32> = lines.next().unwrap_or("").split('\t').filter_map(|v| v.parse().ok()).collect();
            let [got, all, points, points_all] = n[..] else { continue };
            let mut last = lines.next().unwrap_or("").split('\t');
            let badge = last.next().filter(|b| b.bytes().all(|c| c.is_ascii_alphanumeric())).unwrap_or("");
            let at = last.next().and_then(|t| t.parse::<i64>().ok()).unwrap_or(0);
            out.push(format!(
                "[{},{},{got},{all},{points},{points_all},{at},{}]",
                quote(&system.to_string_lossy()),
                quote(&game.to_string_lossy()),
                quote(badge)
            ));
        }
    }
    out.join(",")
}

/// The file slot leaves in [`slot_store::ACHIEVEMENTS_DIR`], for the page.
fn earned_json(text: &str) -> Option<String> {
    let mut lines = text.lines();
    let n: Vec<u32> = lines.next()?.split('\t').map(str::parse).collect::<Result<_, _>>().ok()?;
    let [got, all, points, points_all] = n[..] else { return None };
    let badges: Vec<String> = lines
        .filter_map(|l| {
            let mut f = l.splitn(4, '\t');
            let badge = f.next().filter(|b| b.bytes().all(|c| c.is_ascii_alphanumeric()))?;
            let (at, points) = (f.next()?.parse::<i64>().ok()?, f.next()?.parse::<u32>().ok()?);
            Some(format!("[{},{at},{points},{}]", quote(badge), quote(f.next()?)))
        })
        .collect();
    Some(format!("{{\"got\":{got},\"all\":{all},\"points\":{points},\"max\":{points_all},\"badges\":[{}]}}", badges.join(",")))
}

fn set_shell(root: &Path, system: &str, name: &str, value: &str) -> Result<(), &'static str> {
    let cart = cart_of(root, system, name).ok_or("That game isn't there")?;
    // The special carts (Pinball, Sonic & Knuckles, Super Game Boy) and discs have no colours to pick.
    if !editable(&cart) && special_json(&cart) == "null" {
        return Err("This cart can't be changed");
    }
    let choice = match value {
        "auto" => None,
        v => Some(slot_store::ShellChoice::parse(v).ok_or("Not a shell")?),
    };
    slot_store::cart_shell::write_choice(root, &cart.stem, choice).map_err(|_| "The card can't be written")
}

/// A marker's ink as the page sends it; "auto" for the one the cart is written in anyway.
fn ink(word: &str) -> Option<Option<[u8; 3]>> {
    if word == "auto" {
        return Some(None);
    }
    let n = u32::from_str_radix(word, 16).ok().filter(|_| word.len() == 6)?;
    let [_, r, g, b] = n.to_be_bytes();
    Some(Some([r, g, b]))
}

/// The Model row of the carts with a look of their own, as the console's studio offers it: the
/// names and order of the console, each with the shell line that is written down for it ("auto"
/// for the original), and the one shown now. Null for every other cart.
fn special_json(cart: &slot_store::Cart) -> String {
    use slot_ui::{PinballModel as P, SgbModel as G, SkModel as K};
    let own = |outline: &str, finish: &str| format!("{outline} 808080 {finish}");
    let (list, now): (Vec<(String, &str)>, String) = if cart.is_sgb() {
        let now = match slot_ui::sgb_model_of(cart) {
            G::Ntsc => own("notched", "own"),
            G::Sgb2 => own("rounded", "clear"),
            _ => "auto".to_owned(),
        };
        (vec![("auto".into(), "Europe"), (own("notched", "own"), "USA"), (own("rounded", "clear"), "SGB 2")], now)
    } else if slot_ui::is_sk(cart) {
        let now = match slot_ui::sk_model_of(cart) {
            K::Ntsc => own("notched", "own"),
            K::Jp => own("rounded", "own"),
            _ => "auto".to_owned(),
        };
        (vec![("auto".into(), "Europe"), (own("notched", "own"), "USA"), (own("rounded", "own"), "Japan")], now)
    } else if slot_ui::is_pinball(cart) {
        // The cart the ROM's own region gives is written down as "auto".
        let rom = slot_ui::pinball_rom_model(cart);
        let line = |m: P| if m == rom { "auto".to_owned() } else { own(if m == P::Jp { "rounded" } else { "notched" }, "own") };
        (vec![(line(P::West), "USA/Europe"), (line(P::Jp), "Japan")], line(slot_ui::pinball_model_of(cart)))
    } else {
        return "null".to_owned();
    };
    let items: Vec<String> = list.iter().map(|(l, n)| format!("[{},{}]", quote(l), quote(n))).collect();
    format!("{{\"now\":{},\"list\":[{}]}}", quote(&now), items.join(","))
}

fn editable(cart: &slot_store::Cart) -> bool {
    use slot_ui::Mould;
    !cart.is_sgb() && !matches!(slot_ui::mould_of(cart), Mould::Disc | Mould::Pinball | Mould::MdSk | Mould::SgbNtsc | Mould::SgbPal)
}

/// The cart's picture, drawn by the same code as the shelf's, with its label on it.
fn cart_png(root: &Path, system: &str, name: &str, look: &[&str]) -> Option<Vec<u8>> {
    let mut cart = cart_of(root, system, name)?;
    if let [shell, marker, label] = look {
        // "same": as the cart has it now.
        if *shell != "same" {
            cart.shell = slot_store::ShellChoice::parse(shell);
        }
        if *marker != "same" {
            cart.marker = ink(marker)?;
        }
        match *label {
            "none" => cart.label = None,
            "new" => cart.label = Some(std::env::temp_dir().join(TRY_LABEL)),
            _ => {}
        }
    }
    if let Some(large) = cart.label.as_deref().and_then(|kept| large_label(root, &cart, kept)).filter(|p| p.is_file()) {
        cart.label = Some(large);
    }
    // A clear cart is drawn over its board and the back plastic, as on the shelf: back plastic
    // first, then the board, then the front shell.
    let under = match slot_ui::shows_interior(&cart) {
        true => vec![slot_ui::cart_interior(&cart), slot_ui::cart_backing(slot_ui::mould_of(&cart))],
        false => Vec::new(),
    };
    let face = slot_ui::cart_face_large(&cart, TIMES, &under);
    let mut out = Vec::new();
    let mut enc = png::Encoder::new(&mut out, face.w, face.h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.set_compression(png::Compression::Fast);
    enc.write_header().ok()?.write_image_data(&face.rgba).ok()?;
    Some(out)
}

/// A phone has about three pixels where the console has one.
const TIMES: u32 = 3;

/// Where the card label `kept` is kept in the size the page draws it, named after what is in it:
/// another label chosen on the console never meets the old one's picture.
fn large_label(root: &Path, cart: &slot_store::Cart, kept: &Path) -> Option<PathBuf> {
    let bytes = fs::read(kept).ok()?;
    let mark = bytes.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3));
    Some(root.join("System/Cache/Labels/Large").join(cart.platform.dir_name()).join(format!("{mark:016x}.png")))
}

/// Fetches the label's own picture for a sharp cart on the page. False when the cart shows as
/// sharp as it can already.
fn fetch_large_label(root: &Path, system: &str, name: &str) -> bool {
    let Some(cart) = cart_of(root, system, name) else { return false };
    let Some(kept) = cart.label.as_deref() else { return false };
    let Some(to) = large_label(root, &cart, kept) else { return false };
    if to.exists() || slot_labels::fresh_none(&to.with_extension("none")) {
        return false;
    }
    let Ok(bytes) = fs::read(kept) else { return false };
    // One of the user's own is kept as large as it came.
    let (w, _) = slot_ui::label_size(&cart);
    if bytes.len() < 24 || u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]) > w * 2 {
        return false;
    }
    let _ = to.parent().map(fs::create_dir_all);
    match slot_labels::Downloader::default().large(&cart, &bytes, TIMES) {
        Ok(png) => slot_store::atomic_write(&to, &png).is_ok(),
        // Offline: another time.
        Err(slot_labels::Error::Network(_)) => false,
        Err(_) => {
            let _ = fs::write(to.with_extension("none"), b"");
            false
        }
    }
}

fn saves_json(root: &Path, system: &str, name: &str) -> Result<String, &'static str> {
    let (p, stem) = game_of(root, system, name)?;
    let sav = sav_file(root, p, &stem)
        .and_then(|f| fs::metadata(f).ok())
        .map_or("null".to_owned(), |m| format!("[{},{}]", m.len(), secs(&m)));
    let mut states = Vec::new();
    for (core, _) in state_dirs(root, p, &stem) {
        for e in slot_store::StateRing::new(root, p, core, &stem).list().unwrap_or_default() {
            let size = fs::metadata(&e.state).map_or(0, |m| m.len());
            states.push((e.stamp, core.as_str(), size, e.thumb.is_file()));
        }
    }
    states.sort_by(|a, b| b.0.cmp(&a.0));
    let states: Vec<String> = states
        .iter()
        .map(|(stamp, core, size, pic)| format!("[\"{core}\",\"{stamp}\",{size},{}]", u8::from(*pic)))
        .collect();
    Ok(format!("{{\"sav\":{sav},\"states\":[{}]}}", states.join(",")))
}

fn state_file(root: &Path, system: &str, name: &str, core: &str, stamp: &str, ext: &str) -> Option<PathBuf> {
    let (p, stem) = game_of(root, system, name).ok()?;
    let core = slot_store::Core::parse(core).filter(|c| c.runs(p))?;
    slot_store::parse_stamp(stamp)?;
    let f = root
        .join("States")
        .join(p.dir_name())
        .join(core.as_str())
        .join(&stem)
        .join(format!("{stamp}.{ext}"));
    f.is_file().then_some(f)
}

fn read_body(length: u64, max: u64, body: &mut impl Read) -> Result<Vec<u8>, &'static str> {
    if length == 0 {
        return Err("That file is empty");
    }
    if length > max {
        return Err("That file is too big for this");
    }
    let mut bytes = Vec::with_capacity(length as usize);
    if body.take(length).read_to_end(&mut bytes).is_err() || bytes.len() as u64 != length {
        return Err("The upload stopped halfway");
    }
    Ok(bytes)
}

/// A battery save from the phone takes the place of the game's own. The old one stays
/// beside it as .bak, and the resume states step aside: the console would otherwise start
/// from where the game was put away, with the old save inside.
fn put_save(root: &Path, system: &str, name: &str, length: u64, body: &mut impl Read) -> Result<(), &'static str> {
    let (p, stem) = game_of(root, system, name)?;
    let sav = read_body(length, MAX_SAVE, body)?;
    let dir = root.join("Saves").join(p.dir_name());
    fs::create_dir_all(&dir).map_err(|_| "The card can't be written")?;
    for ext in ["sav", "srm"] {
        let old = dir.join(format!("{stem}.{ext}"));
        if old.is_file() {
            // An earlier backup is never overwritten: the next free .bak, .bak2, ... is used.
            let bak = (1..)
                .map(|n| if n == 1 { format!("{stem}.{ext}.bak") } else { format!("{stem}.{ext}.bak{n}") })
                .map(|n| dir.join(n))
                .find(|f| !f.exists())
                .unwrap_or_default();
            fs::rename(&old, bak).map_err(|_| "The card can't be written")?;
        }
    }
    slot_store::atomic_write(&dir.join(format!("{stem}.sav")), &sav)
        .map_err(|_| "The card can't be written")?;
    for (_, d) in state_dirs(root, p, &stem) {
        let resume = d.join("resume.state");
        if resume.is_file() {
            let _ = fs::rename(&resume, d.join("resume.state.bak"));
        }
    }
    Ok(())
}

/// A save state from the phone joins the game's states for the core it runs on, stamped
/// with the phone's clock. One of another size than the states already there comes from
/// another core or game and is turned away.
fn put_state(root: &Path, system: &str, name: &str, stamp: &str, length: u64, body: &mut impl Read) -> Result<(), &'static str> {
    let (p, stem) = game_of(root, system, name)?;
    slot_store::parse_stamp(stamp).ok_or("Bad time")?;
    let state = read_body(length, MAX_STATE, body)?;
    let core = slot_store::core_for_platform(root, &stem, p);
    let ring = slot_store::StateRing::new(root, p, core, &stem);
    let sizes: Vec<u64> = ring
        .list()
        .unwrap_or_default()
        .iter()
        .filter_map(|e| fs::metadata(&e.state).ok().map(|m| m.len()))
        .collect();
    if !sizes.is_empty() && !sizes.contains(&(state.len() as u64)) {
        return Err("That state is from another game or console");
    }
    let dir = root.join("States").join(p.dir_name()).join(core.as_str()).join(&stem);
    let file = dir.join(format!("{stamp}.state"));
    if file.exists() {
        return Err("A state with that time is already there");
    }
    fs::create_dir_all(&dir).map_err(|_| "The card can't be written")?;
    // The console shows each state over its picture; one from the phone has none, so it
    // gets Screen Calibration's colour test picture, the size of the game's other pictures.
    let (w, h) = ring
        .list()
        .unwrap_or_default()
        .iter()
        .find_map(|e| png_size(&fs::read(&e.thumb).ok()?))
        .unwrap_or_else(|| p.picture());
    let _ = slot_store::atomic_write(&dir.join(format!("{stamp}.png")), &test_png(w, h));
    slot_store::atomic_write(&file, &state).map_err(|_| "The card can't be written")?;
    // The ring keeps ten; the oldest go, as on the console.
    let mut all = ring.list().unwrap_or_default();
    for old in all.drain(..).skip(slot_store::RING_MAX) {
        let _ = fs::remove_file(&old.state);
        let _ = fs::remove_file(&old.thumb);
    }
    Ok(())
}

/// A PNG's width and height, from its header.
fn png_size(png: &[u8]) -> Option<(u32, u32)> {
    if !png.starts_with(b"\x89PNG\r\n\x1a\n") || png.get(12..16)? != b"IHDR" {
        return None;
    }
    let n = |at: usize| Some(u32::from_be_bytes(png.get(at..at + 4)?.try_into().ok()?));
    Some((n(16)?, n(20)?)).filter(|&(w, h)| (1..=1024).contains(&w) && (1..=1024).contains(&h))
}

/// Screen Calibration's colour test picture (colour bars, a grey ramp, the steps near black
/// and near white) as an uncompressed PNG: 8-bit RGB, stored deflate blocks.
fn test_png(w: u32, h: u32) -> Vec<u8> {
    const BARS: [[u8; 3]; 7] = [[230, 26, 26], [242, 140, 26], [242, 217, 38], [38, 179, 64], [26, 179, 204], [38, 64, 217], [179, 51, 191]];
    const RAMP: [[u8; 3]; 6] = [[245, 204, 173], [204, 153, 122], [153, 153, 153], [102, 102, 102], [51, 51, 51], [13, 13, 13]];
    const NEAR_BLACK: [u8; 8] = [0, 3, 6, 10, 14, 19, 24, 30];
    const NEAR_WHITE: [u8; 8] = [225, 230, 235, 240, 244, 248, 252, 255];
    let pick = |x: u32, n: usize| (x as usize * n / w as usize).min(n - 1);
    let colour = |x: u32, y: u32| -> [u8; 3] {
        let f = y as f32 / h as f32;
        if f < 0.55 {
            BARS[pick(x, BARS.len())]
        } else if f < 0.7 {
            RAMP[pick(x, RAMP.len())]
        } else if f < 0.85 {
            [NEAR_BLACK[pick(x, 8)]; 3]
        } else {
            [NEAR_WHITE[pick(x, 8)]; 3]
        }
    };
    fn crc(bytes: &[u8]) -> u32 {
        let mut c = !0u32;
        for &b in bytes {
            c ^= u32::from(b);
            for _ in 0..8 {
                c = if c & 1 != 0 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 };
            }
        }
        !c
    }
    fn chunk(out: &mut Vec<u8>, kind: &[u8], data: &[u8]) {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        let start = out.len();
        out.extend_from_slice(kind);
        out.extend_from_slice(data);
        let c = crc(&out[start..]);
        out.extend_from_slice(&c.to_be_bytes());
    }
    let mut raw = Vec::with_capacity(((w * 3 + 1) * h) as usize);
    for y in 0..h {
        raw.push(0);
        for x in 0..w {
            raw.extend_from_slice(&colour(x, y));
        }
    }
    let mut z = vec![0x78, 0x01];
    let blocks: Vec<&[u8]> = raw.chunks(65_535).collect();
    for (i, b) in blocks.iter().enumerate() {
        z.push(u8::from(i + 1 == blocks.len()));
        let len = b.len() as u16;
        z.extend_from_slice(&len.to_le_bytes());
        z.extend_from_slice(&(!len).to_le_bytes());
        z.extend_from_slice(b);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &x in &raw {
        a = (a + u32::from(x)) % 65_521;
        b = (b + a) % 65_521;
    }
    z.extend_from_slice(&((b << 16) | a).to_be_bytes());
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&w.to_be_bytes());
    ihdr.extend_from_slice(&h.to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"IDAT", &z);
    chunk(&mut out, b"IEND", &[]);
    out
}

/// The card is FAT: two names that differ only in case are the same file.
fn exists_any_case(dir: &Path, name: &str) -> bool {
    fs::read_dir(dir).into_iter().flatten().flatten().any(|e| {
        e.file_name()
            .to_str()
            .is_some_and(|n| n.eq_ignore_ascii_case(name))
    })
}

/// The game goes with everything kept under its name: saves, save states, label, play time, cart
/// colour. Another file of the same name in that folder keeps them. RetroAchievements keeps the
/// account's own record.
fn delete(root: &Path, system: &str, name: &str) -> Result<(), &'static str> {
    let (p, name) = checked(system, name)?;
    let dir = p.dir(root);
    let path = dir.join(&name);
    if !path.is_file() {
        return Err("That file isn't there");
    }
    // A disc game goes whole: every disc and every track their cue sheets name.
    let mut names = vec![stem(&name).to_string()];
    let mut files = vec![path.clone()];
    if p == Place::Games(Platform::Psx) {
        files.extend(slot_store::game_files(&path).into_iter().filter(|f| *f != path));
        names = slot_store::sibling_discs(&path)
            .iter()
            .filter_map(|d| d.file_stem().and_then(|s| s.to_str()).map(str::to_owned))
            .chain(names)
            .collect();
    }
    let gone: Vec<String> = files.iter().filter_map(|f| f.file_name().and_then(|n| n.to_str()).map(str::to_lowercase)).collect();
    for f in files {
        fs::remove_file(f).map_err(|_| "The card can't be written")?;
    }
    if p == Place::Games(Platform::Psx) {
        clean_playlists(&dir, &gone);
    }
    if let Place::Games(plat) = p {
        for gone in names {
            let shared = fs::read_dir(&dir).into_iter().flatten().flatten().any(|e| {
                e.path().file_stem().and_then(|s| s.to_str()).is_some_and(|s| s.eq_ignore_ascii_case(&gone))
            });
            if !shared {
                slot_store::forget_game(root, plat, &gone);
            }
        }
    }
    Ok(())
}

/// A playlist (.m3u) loses the lines of the files that went; one left empty goes too.
fn clean_playlists(dir: &Path, gone: &[String]) {
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        let list = e.path();
        if !list.extension().and_then(|x| x.to_str()).is_some_and(|x| x.eq_ignore_ascii_case("m3u")) {
            continue;
        }
        let Ok(text) = fs::read(&list).map(|b| String::from_utf8_lossy(&b).into_owned()) else { continue };
        let keep: Vec<&str> = text
            .lines()
            .filter(|l| {
                let base = l.trim().rsplit(['/', '\\']).next().unwrap_or("").to_lowercase();
                base.is_empty() || !gone.contains(&base)
            })
            .collect();
        if keep.len() == text.lines().count() {
            continue;
        }
        if keep.iter().all(|l| l.trim().is_empty() || l.trim().starts_with('#')) {
            let _ = fs::remove_file(&list);
        } else {
            let _ = fs::write(&list, keep.join("\n") + "\n");
        }
    }
}

/// One disc of a multi-disc game goes: its file and the tracks its cue sheet names, and its line
/// in any playlist. The game stays with its saves, save states, label and play time. Those are
/// kept under disc 1's name, so when disc 1 goes they move to the next disc, which then names the
/// game. The last disc left goes like a whole game.
fn delete_disc(root: &Path, system: &str, name: &str) -> Result<(), &'static str> {
    let (p, name) = checked(system, name)?;
    let dir = p.dir(root);
    let path = dir.join(&name);
    if !path.is_file() {
        return Err("That file isn't there");
    }
    let discs = if p == Place::Games(Platform::Psx) { slot_store::sibling_discs(&path) } else { vec![path.clone()] };
    if discs.len() < 2 {
        return delete(root, system, &name);
    }
    let stem_of = |d: &Path| d.file_stem().and_then(|s| s.to_str()).unwrap_or_default().to_owned();
    // A track another disc's cue sheet names too stays.
    let others: Vec<PathBuf> = discs.iter().filter(|d| **d != path).flat_map(|d| slot_store::disc_files(d)).collect();
    let files: Vec<PathBuf> = slot_store::disc_files(&path).into_iter().filter(|f| *f == path || !others.contains(f)).collect();
    let first = discs[0] == path;
    let next = stem_of(&discs[1]);
    if first {
        slot_store::move_game(root, Platform::Psx, &stem_of(&path), &next)?;
    }
    for f in &files {
        if fs::remove_file(f).is_err() {
            if first {
                let _ = slot_store::move_game(root, Platform::Psx, &next, &stem_of(&path));
            }
            return Err("The card can't be written");
        }
    }
    let gone: Vec<String> = files.iter().filter_map(|f| f.file_name().and_then(|n| n.to_str()).map(str::to_lowercase)).collect();
    clean_playlists(&dir, &gone);
    Ok(())
}

fn stem(name: &str) -> &str {
    Path::new(name)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(name)
}

/// Renames a disc game as one: every disc takes the new name with its own disc number, the
/// tracks that start with a disc's old name follow, the cue sheets are rewritten to the new track
/// names, and saves, states, memory card and label move with disc 1.
fn rename_psx(root: &Path, dir: &Path, from: &str, to: &str) -> Result<(), &'static str> {
    let first = dir.join(from);
    let discs = slot_store::sibling_discs(&first);
    let (old_stem, new_stem) = (stem(from), stem(to));
    // The new name of each disc: the new name's text around its own disc number.
    let multi = discs.len() > 1;
    let around = slot_store::disc_marker(new_stem);
    if multi && around.is_none() {
        return Err("Keep the disc number, such as (Disc 1), in the name");
    }
    let mut plan: Vec<(String, String)> = Vec::new();
    let mut cues: Vec<PathBuf> = Vec::new();
    for d in &discs {
        let name = d.file_name().and_then(|n| n.to_str()).unwrap_or_default().to_string();
        let ds = stem(&name).to_string();
        let ext = &name[ds.len()..];
        let new_ds = match (multi, around) {
            (true, Some((end, _))) => {
                let (old_end, _) = slot_store::disc_marker(&ds).ok_or("That file isn't there")?;
                let digits = ds[old_end..].chars().take_while(char::is_ascii_digit).count();
                let new_digits = new_stem[end..].chars().take_while(char::is_ascii_digit).count();
                // A tail the typed name left as it was stays each disc's own: (Rev 1) on one disc only.
                let first_end = slot_store::disc_marker(old_stem).map_or(0, |(e, _)| e);
                let first_tail = &old_stem[first_end + old_stem[first_end..].chars().take_while(char::is_ascii_digit).count()..];
                let new_tail = &new_stem[end + new_digits..];
                let tail = if first_tail == new_tail { &ds[old_end + digits..] } else { new_tail };
                format!("{}{}{}", &new_stem[..end], &ds[old_end..old_end + digits], tail)
            }
            _ => new_stem.to_string(),
        };
        for f in slot_store::disc_files(d) {
            let fname = f.file_name().and_then(|n| n.to_str()).unwrap_or_default().to_string();
            let new_name = if f == *d {
                format!("{new_ds}{ext}")
            } else if fname.len() >= ds.len() && fname.is_char_boundary(ds.len()) && fname[..ds.len()].eq_ignore_ascii_case(&ds) {
                format!("{new_ds}{}", &fname[ds.len()..])
            } else {
                continue;
            };
            if !plan.iter().any(|(o, _)| *o == fname) {
                plan.push((fname, new_name));
            }
        }
        if name.to_ascii_lowercase().ends_with(".cue") {
            cues.push(d.clone());
        }
    }
    // Nothing may land on a file that is already there (a change of case may).
    let moving: Vec<&String> = plan.iter().map(|(o, _)| o).collect();
    for (o, n) in &plan {
        if !o.eq_ignore_ascii_case(n) && !moving.iter().any(|m| m.eq_ignore_ascii_case(n)) && exists_any_case(dir, n) {
            return Err("A file with that name is already there");
        }
    }
    let texts: Vec<(PathBuf, String)> = cues
        .iter()
        .filter_map(|c| fs::read(c).ok().map(|b| (c.clone(), String::from_utf8_lossy(&b).into_owned())))
        .collect();
    if plan.iter().all(|(o, n)| o == n) {
        return Ok(());
    }
    slot_store::move_game(root, Platform::Psx, old_stem, new_stem)?;
    let mut done: Vec<&(String, String)> = Vec::new();
    for pair in &plan {
        if fs::rename(dir.join(&pair.0), dir.join(&pair.1)).is_err() {
            for (o, n) in done.iter().rev().map(|p| (&p.0, &p.1)) {
                let _ = fs::rename(dir.join(n), dir.join(o));
            }
            let _ = slot_store::move_game(root, Platform::Psx, new_stem, old_stem);
            return Err("The card can't be written");
        }
        done.push(pair);
    }
    for (cue, text) in texts {
        let now = plan.iter().find(|(o, _)| cue.file_name().and_then(|n| n.to_str()) == Some(o.as_str())).map_or(cue.clone(), |(_, n)| dir.join(n));
        let mut out = text;
        for (o, n) in &plan {
            out = out.replace(&format!("\"{o}\""), &format!("\"{n}\""));
        }
        let _ = fs::write(now, out);
    }
    Ok(())
}

/// Renames the game and everything kept under its name: battery saves, save states and label.
fn rename(root: &Path, system: &str, name: &str, to: &str) -> Result<(), &'static str> {
    let (p, from) = checked(system, name)?;
    let (_, to) = checked(system, to)?;
    if p == Place::Screenshots {
        return Err("Screenshots keep the name the console gave them");
    }
    if from == to {
        return Ok(());
    }
    let dir = p.dir(root);
    if !dir.join(&from).is_file() {
        return Err("That file isn't there");
    }
    // Only a change of case may land on its own name.
    if !from.eq_ignore_ascii_case(&to) && exists_any_case(&dir, &to) {
        return Err("A file with that name is already there");
    }
    if p == Place::Games(Platform::Psx) {
        return rename_psx(root, &dir, &from, &to);
    }
    let (old, new) = (stem(&from), stem(&to));
    if let (Place::Games(p), true) = (p, old != new) {
        slot_store::move_game(root, p, old, new)?;
    }
    fs::rename(dir.join(&from), dir.join(&to)).map_err(|_| "The card can't be written")
}



#[cfg(test)]
mod tests {
    #[test]
    fn the_bios_checklist_tells_found_missing_and_wrong_apart() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path();
        let mut gba = vec![0u8; 16 * 1024];
        gba[0] = 0x18;
        fs::write(p.join("gba_bios.bin"), gba).unwrap();
        fs::write(p.join("gb_bios.bin"), vec![0u8; 0x100]).unwrap();
        fs::write(p.join("scph5501.bin"), vec![1u8; 512 * 1024]).unwrap();
        fs::write(p.join("scph1001.bin"), vec![2u8; 512 * 1024]).unwrap();
        let mut sgb = vec![0u8; 0x80000];
        sgb[0x7fc0..0x7fd5].copy_from_slice(b"Super GAMEBOY2       ");
        fs::write(p.join("any name.sfc"), sgb).unwrap();
        let rows = bios_rows(p);
        let at = |n: &str| rows.iter().find(|r| r.2 == n).unwrap();
        assert_eq!((at("gba_bios.bin").4, at("gb_bios.bin").4, at("gb_bios.bin").5), ("ok", "bad", "Checksum mismatch"));
        assert_eq!(at("gbc_bios.bin").4, "no");
        assert_eq!((at("scph5501.bin").4, at("scph5501.bin").5), ("bad", "Checksum mismatch"));
        assert_eq!((at("scph5500.bin").4, at("scph5502.bin").4), ("no", "no"));
        assert_eq!(md5_hex(b"abc"), "900150983cd24fb0d6963f7d28e17f72");
        assert_eq!(md5_hex(&vec![1u8; 512 * 1024]), "07702cbeceb03b16eb7dd5f8395f81a7");
        assert_eq!(md5_hex(&vec![b'a'; 1_000_000]), "7707d6ae4e027c70eea2a935c2296f21");
        assert_eq!((at("SGB1.sfc").4, at("SGB2.sfc").4, at("SGB2.sfc").6.as_str()), ("no", "ok", "any name.sfc"));
        assert_eq!(at("sk2chip.bin").4, "no");
    }

    use super::*;

    #[test]
    fn names_stay_in_their_folder() {
        assert!(checked("GB", "Tetris.gb").is_ok());
        assert!(checked("GB", "Zelda DX.gbc").is_ok());
        assert!(checked("GB", "../Tetris.gb").is_err());
        assert!(checked("GB", ".hidden.gb").is_err());
        assert!(checked("GB", "Tetris.exe").is_err());
        assert!(checked("GBA", "Tetris.gb").is_err());
        assert!(checked("PSX", "Tetris.gb").is_err());
        assert!(checked("BIOS", "gba_bios.bin").is_ok());
        assert!(checked("BIOS", "slot_sgb_ours.bin").is_err());
        assert!(checked("WALLPAPERS", "Sunset.PNG").is_ok());
        assert!(checked("WALLPAPERS", "Sunset.jpg").is_err());
        assert!(checked("SCREENSHOTS", "GB/Tetris 2026-10-20_09-14-02.png").is_ok());
        assert!(checked("SCREENSHOTS", "slot 2026-10-20_09-14-02.png").is_ok());
        assert!(checked("SCREENSHOTS", "../GB/x.png").is_err());
        assert!(checked("SCREENSHOTS", "Saves/x.png").is_err());
        assert!(checked("WALLPAPERS", "GB/x.png").is_err());
        assert_eq!(decode("Pok%C3%A9mon%20Red.gb").unwrap(), "Pokémon Red.gb");
    }

    #[test]
    fn one_disc_goes_and_the_game_stays() {
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        let mut files = vec!["Games/PSX/G.m3u".to_string(), "Saves/PSX/G (Disc 1).srm".into(), "Labels/PSX/G (Disc 1).png".into(), "States/PSX/core/G (Disc 1)/resume.state".into()];
        for n in 1..=3 {
            files.push(format!("Games/PSX/G (Disc {n}).bin"));
            files.push(format!("Games/PSX/G (Disc {n}).cue"));
        }
        for f in &files {
            let path = r.join(f);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            let body = if f.ends_with(".cue") { format!("FILE \"{}.bin\" BINARY\n", &f[10..f.len() - 4]) } else { "x".into() };
            fs::write(path, body).unwrap();
        }
        fs::write(r.join("Games/PSX/G.m3u"), "G (Disc 1).cue\nG (Disc 2).cue\nG (Disc 3).cue\n").unwrap();
        delete_disc(r, "PSX", "G (Disc 2).cue").unwrap();
        assert!(!r.join("Games/PSX/G (Disc 2).cue").exists() && !r.join("Games/PSX/G (Disc 2).bin").exists());
        assert_eq!(fs::read_to_string(r.join("Games/PSX/G.m3u")).unwrap(), "G (Disc 1).cue\nG (Disc 3).cue\n");
        assert!(r.join("Saves/PSX/G (Disc 1).srm").exists());
        delete_disc(r, "PSX", "G (Disc 1).cue").unwrap();
        assert!(!r.join("Games/PSX/G (Disc 1).bin").exists() && r.join("Games/PSX/G (Disc 3).bin").exists());
        assert!(!r.join("Saves/PSX/G (Disc 1).srm").exists() && r.join("Saves/PSX/G (Disc 3).srm").exists());
        assert!(r.join("States/PSX/core/G (Disc 3)/resume.state").exists());
        assert!(r.join("Labels/PSX/G (Disc 3).png").exists());
        // The last disc left goes like a whole game.
        delete_disc(r, "PSX", "G (Disc 3).cue").unwrap();
        assert!(!r.join("Games/PSX/G (Disc 3).cue").exists() && !r.join("Saves/PSX/G (Disc 3).srm").exists());
    }

    #[test]
    fn delete_takes_only_that_games_files() {
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        for f in [
            "Games/GB/Tetris.gb", "Games/GB/Tetris 2.gb", "Games/GBC/Tetris.gbc",
            "Saves/GB/Tetris.sav", "Saves/GB/Tetris.sav.bak", "Saves/GB/Tetris 2.sav", "Saves/GBC/Tetris.sav",
            "States/GB/gambatte/Tetris/resume.state", "States/GB/gambatte/Tetris 2/resume.state", "States/GBC/gambatte/Tetris/resume.state",
            "Labels/GB/Tetris.png", "Labels/GB/Tetris 2.png", "Labels/GBC/Tetris.png",
        ] {
            let path = r.join(f);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, b"x").unwrap();
        }
        delete(r, "GB", "Tetris.gb").unwrap();
        for gone in ["Games/GB/Tetris.gb", "Saves/GB/Tetris.sav", "Saves/GB/Tetris.sav.bak", "States/GB/gambatte/Tetris", "Labels/GB/Tetris.png"] {
            assert!(!r.join(gone).exists(), "{gone}");
        }
        assert_eq!(fs::read_to_string(r.join(slot_store::rename::RENAMED)).unwrap(), "GB\tTetris\t\n");
        for kept in ["Games/GB/Tetris 2.gb", "Games/GBC/Tetris.gbc", "Saves/GB/Tetris 2.sav", "Saves/GBC/Tetris.sav", "States/GB/gambatte/Tetris 2/resume.state", "States/GBC/gambatte/Tetris/resume.state", "Labels/GB/Tetris 2.png", "Labels/GBC/Tetris.png"] {
            assert!(r.join(kept).exists(), "{kept}");
        }
    }

    #[test]
    fn logs_only_come_from_the_logs_folder() {
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        fs::create_dir_all(r.join("Logs")).unwrap();
        fs::create_dir_all(r.join("Config")).unwrap();
        fs::write(r.join("Logs/slot.log"), b"hello").unwrap();
        fs::write(r.join("Config/slot.state"), b"secret").unwrap();
        assert_eq!(log_file(r, "slot.log").unwrap(), b"hello");
        assert!(log_file(r, "../Config/slot.state").is_none());
        assert!(log_file(r, "..").is_none());
        assert!(log_file(r, "nope.log").is_none());
        assert!(list(r).contains("\"LOGS\":[[\"slot.log\",5]]"));
    }

    #[test]
    fn a_label_upload_replaces_the_games_label_in_any_case() {
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        for (dir, file) in [("Games/GB", "Tetris.gb"), ("Labels/GB", "tetris.png")] {
            fs::create_dir_all(r.join(dir)).unwrap();
            fs::write(r.join(dir).join(file), b"x").unwrap();
        }
        let png = b"\x89PNG\r\n\x1a\nrest";
        label(r, "GB", "Tetris.gb", png.len() as u64, &mut &png[..]).unwrap();
        let names: Vec<_> = fs::read_dir(r.join("Labels/GB"))
            .unwrap()
            .flatten()
            .map(|e| e.file_name().into_string().unwrap())
            .collect();
        assert_eq!(names, ["Tetris.png"]);
        assert_eq!(fs::read(r.join("Labels/GB/Tetris.png")).unwrap(), png);
        assert!(label(r, "GB", "Tetris.gb", 4, &mut &b"GIF8"[..]).is_err());
        assert!(label(r, "GB", "Nope.gb", png.len() as u64, &mut &png[..]).is_err());
        assert!(label(r, "WALLPAPERS", "a.png", png.len() as u64, &mut &png[..]).is_err());
        assert!(list(r).contains("[\"Tetris.gb\",1,1,"));
        drop_label(r, "GB", "Tetris.gb").unwrap();
        assert!(!r.join("Labels/GB/Tetris.png").exists());
        assert!(list(r).contains("[\"Tetris.gb\",1,0,"));
        // Sorting on the page: the day the shelf first showed it, and its play time.
        fs::create_dir_all(r.join("Config")).unwrap();
        fs::write(r.join("Config/wear.tsv"), "GB/Tetris\t600\t0\t1234\t0\n").unwrap();
        assert!(list(r).contains("[\"Tetris.gb\",1,0,1234,600,0,0,0,\"Tetris\",1]"));
    }

    #[test]
    fn a_save_from_the_phone_keeps_the_old_one_and_moves_resume_aside() {
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        for (dir, file) in [
            ("Games/GB", "Tetris.gb"),
            ("Saves/GB", "Tetris.sav"),
            ("States/GB/gambatte/Tetris", "resume.state"),
            ("States/GB/gambatte/Tetris", "2026-11-28_12-00-00.state"),
        ] {
            fs::create_dir_all(r.join(dir)).unwrap();
            fs::write(r.join(dir).join(file), b"old").unwrap();
        }
        put_save(r, "GB", "Tetris.gb", 3, &mut &b"new"[..]).unwrap();
        assert_eq!(fs::read(r.join("Saves/GB/Tetris.sav")).unwrap(), b"new");
        assert_eq!(fs::read(r.join("Saves/GB/Tetris.sav.bak")).unwrap(), b"old");
        assert!(!r.join("States/GB/gambatte/Tetris/resume.state").exists());
        assert!(r.join("States/GB/gambatte/Tetris/resume.state.bak").is_file());
        let json = saves_json(r, "GB", "Tetris.gb").unwrap();
        assert!(json.starts_with("{\"sav\":[3,"), "{json}");
        assert!(json.ends_with("\"states\":[[\"gambatte\",\"2026-11-28_12-00-00\",3,0]]}"), "{json}");
        assert!(put_save(r, "GB", "Pong.gb", 3, &mut &b"new"[..]).is_err());
        assert!(put_save(r, "GB", "Tetris.gb", 0, &mut &b""[..]).is_err());
    }

    #[test]
    fn a_second_save_from_the_phone_keeps_the_first_original() {
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        for (dir, file) in [("Games/GB", "Tetris.gb"), ("Saves/GB", "Tetris.sav")] {
            fs::create_dir_all(r.join(dir)).unwrap();
            fs::write(r.join(dir).join(file), b"ORIGINAL").unwrap();
        }
        put_save(r, "GB", "Tetris.gb", 4, &mut &b"phn1"[..]).unwrap();
        put_save(r, "GB", "Tetris.gb", 4, &mut &b"phn2"[..]).unwrap();
        assert_eq!(fs::read(r.join("Saves/GB/Tetris.sav")).unwrap(), b"phn2");
        assert_eq!(fs::read(r.join("Saves/GB/Tetris.sav.bak")).unwrap(), b"ORIGINAL");
        assert_eq!(fs::read(r.join("Saves/GB/Tetris.sav.bak2")).unwrap(), b"phn1");
    }

    #[test]
    fn two_uploads_at_once_each_land_whole() {
        struct Slow(Vec<u8>, usize);
        impl Read for Slow {
            fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
                std::thread::sleep(Duration::from_millis(100));
                let n = 4.min(b.len()).min(self.0.len() - self.1);
                b[..n].copy_from_slice(&self.0[self.1..self.1 + n]);
                self.1 += n;
                Ok(n)
            }
        }
        let d = tempfile::tempdir().unwrap();
        let (r, r2) = (d.path().to_path_buf(), d.path().to_path_buf());
        let a = std::thread::spawn(move || upload(&r, "GBA", "A.gba", 16, &mut Slow(b"AAAAAAAAAAAAAAAA".to_vec(), 0)));
        std::thread::sleep(Duration::from_millis(150));
        let b = std::thread::spawn(move || upload(&r2, "GBA", "B.gba", 16, &mut Slow(b"BBBBBBBBBBBBBBBB".to_vec(), 0)));
        a.join().unwrap().unwrap();
        b.join().unwrap().unwrap();
        assert_eq!(fs::read(d.path().join("Games/GBA/A.gba")).unwrap(), b"AAAAAAAAAAAAAAAA");
        assert_eq!(fs::read(d.path().join("Games/GBA/B.gba")).unwrap(), b"BBBBBBBBBBBBBBBB");
    }

    #[test]
    fn a_state_from_the_phone_must_fit_the_states_already_there() {
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        fs::create_dir_all(r.join("Games/GB")).unwrap();
        fs::write(r.join("Games/GB/Tetris.gb"), b"rom").unwrap();
        put_state(r, "GB", "Tetris.gb", "2026-11-28_12-00-00", 4, &mut &b"abcd"[..]).unwrap();
        let dir = r.join("States/GB/gambatte/Tetris");
        assert!(dir.join("2026-11-28_12-00-00.state").is_file());
        assert_eq!(png_size(&fs::read(dir.join("2026-11-28_12-00-00.png")).unwrap()), Some((160, 144)));
        assert!(put_state(r, "GB", "Tetris.gb", "2026-11-28_12-00-01", 3, &mut &b"abc"[..]).is_err());
        assert!(put_state(r, "GB", "Tetris.gb", "2026-11-28_12-00-00", 4, &mut &b"abcd"[..]).is_err());
        assert!(put_state(r, "GB", "Tetris.gb", "../x", 4, &mut &b"abcd"[..]).is_err());
        assert!(state_file(r, "GB", "Tetris.gb", "gambatte", "2026-11-28_12-00-00", "state").is_some());
        assert!(state_file(r, "GB", "Tetris.gb", "mgba", "2026-11-28_12-00-00", "state").is_none());
        assert!(state_file(r, "GB", "Tetris.gb", "gambatte", "../../x", "state").is_none());
    }

    #[test]
    fn a_cart_changed_on_the_page_is_what_the_studio_would_write() {
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        fs::create_dir_all(r.join("Games/GBC")).unwrap();
        fs::create_dir_all(r.join("Config")).unwrap();
        fs::write(r.join("Games/GBC/Game.gbc"), vec![0u8; 0x8000]).unwrap();
        let info = || info_json(r, "GBC", "Game.gbc").unwrap();
        assert!(info().contains("\"pick\":null"), "{}", info());
        set_shell(r, "GBC", "Game.gbc", "rounded c0282c clear").unwrap();
        assert!(info().contains("\"pick\":[\"c0282c\",\"clear\"]"), "{}", info());
        assert!(info().contains("\"model\":\"rounded\",\"auto\":\"notched\""), "{}", info());
        assert!(cart_png(r, "GBC", "Game.gbc", &["rounded 2f5cc0 clear", "f2f0ea", "same"]).is_some());
        assert!(set_shell(r, "GBC", "Game.gbc", "junk").is_err());
        set_shell(r, "GBC", "Game.gbc", "auto").unwrap();
        assert!(info().contains("\"pick\":null"), "{}", info());
        slot_store::set_on_list(r, true, Platform::Gbc, "Game", true).unwrap();
        assert_eq!(fs::read_to_string(r.join("Config/deck.txt")).unwrap(), "gbc/Game\n");
        assert!(info().contains("\"deck\":true,\"favorite\":false"), "{}", info());
        slot_store::set_on_list(r, true, Platform::Gbc, "Game", false).unwrap();
        assert!(info().contains("\"deck\":false"), "{}", info());
    }

    #[test]
    fn a_games_story_is_told_and_moves_with_its_name() {
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        for (dir, file, text) in [
            ("Games/GB", "Game.gb", "x"),
            ("Config", "wear.tsv", "GB/Game\t7260\t0\t100\t0\t1766500000\n"),
            ("Config/Achievements/GB", "Game.tsv", "1\t8\t5\t60\n04311\t1766400000\t5\tFirst \"one\"\n"),
            ("System", "retroachievements.txt", "roy\ntoken\n"),
            ("System/Cache/Manual/GB", "Game.pages", "24"),
            ("States/GB/gambatte/Game", "2026-12-20_10-00-00.state", "x"),
            ("States/GB/gambatte/Game", "2026-12-20_10-00-00.png", "x"),
            ("States/GB/gambatte/Game", "2026-12-21_10-00-00.state", "x"),
            ("States/GB/gambatte/Game", "2026-12-21_10-00-00.png", "x"),
            ("States/GB/gambatte/Game", "exit", "2026-12-20_10-00-00"),
        ] {
            fs::create_dir_all(r.join(dir)).unwrap();
            fs::write(r.join(dir).join(file), text).unwrap();
        }
        let told = "\"played\":7260,\"last\":1766500000,\"moment\":[\"gambatte\",\"2026-12-20_10-00-00\"],\"save\":false,\"states\":2";
        let earned = "\"earned\":{\"got\":1,\"all\":8,\"points\":5,\"max\":60,\"badges\":[[\"04311\",1766400000,5,\"First \\\"one\\\"\"]]}";
        let info = info_json(r, "GB", "Game.gb").unwrap();
        assert!(info.contains(told) && info.contains("\"manual\":24") && info.contains(earned), "{info}");
        assert_eq!(ra_games(r), "[\"GB\",\"Game\",1,8,5,60,1766400000,\"04311\"]");
        rename(r, "GB", "Game.gb", "Other.gb").unwrap();
        let info = info_json(r, "GB", "Other.gb").unwrap();
        assert!(info.contains(told) && info.contains(earned), "{info}");
        fs::remove_file(r.join("System/retroachievements.txt")).unwrap();
        assert!(info_json(r, "GB", "Other.gb").unwrap().contains("\"earned\":null"));
    }

    #[test]
    fn a_disc_game_is_listed_renamed_and_deleted_as_one() {
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        for (dir, file, body) in [
            ("Games/PSX", "Final (Disc 1).cue", "FILE \"Final (Disc 1) (Track 1).bin\" BINARY\n"),
            ("Games/PSX", "Final (Disc 1) (Track 1).bin", "aaaa"),
            ("Games/PSX", "Final (Disc 2).cue", "FILE \"Final (Disc 2).bin\" BINARY\n"),
            ("Games/PSX", "Final (Disc 2).bin", "bb"),
            ("Games/PSX", "Other.cue", "FILE \"Other.bin\" BINARY\n"),
            ("Games/PSX", "Other.bin", "c"),
            ("Saves/PSX", "Final (Disc 1).srm", "x"),
            ("States/PSX/pcsx/Final (Disc 1)", "1.state", "x"),
            ("Labels/PSX", "Final (Disc 1).png", "x"),
        ] {
            fs::create_dir_all(r.join(dir)).unwrap();
            fs::write(r.join(dir).join(file), body).unwrap();
        }
        let shown: Vec<_> = psx_games(&r.join("Games/PSX"), {
            let mut f = Vec::new();
            pictures(&r.join("Games/PSX"), "", Place::Games(Platform::Psx), &mut f);
            f
        });
        let mut names: Vec<_> = shown.iter().map(|g| g.0.clone()).collect();
        names.sort();
        assert_eq!(names, ["Final (Disc 1).cue", "Other.cue"]);
        let games = r.join("Games/PSX");
        let all: u64 = ["Final (Disc 1).cue", "Final (Disc 1) (Track 1).bin", "Final (Disc 2).cue", "Final (Disc 2).bin"]
            .iter()
            .map(|f| fs::metadata(games.join(f)).unwrap().len())
            .sum();
        assert_eq!(shown.iter().find(|g| g.0.starts_with("Final")).unwrap().1, all);
        rename(r, "PSX", "Final (Disc 1).cue", "Final Fantasy (Disc 1).cue").unwrap();
        for f in ["Final Fantasy (Disc 1).cue", "Final Fantasy (Disc 1) (Track 1).bin", "Final Fantasy (Disc 2).cue", "Final Fantasy (Disc 2).bin"] {
            assert!(games.join(f).is_file(), "{f}");
        }
        assert!(fs::read_to_string(games.join("Final Fantasy (Disc 2).cue")).unwrap().contains("\"Final Fantasy (Disc 2).bin\""));
        assert!(fs::read_to_string(games.join("Final Fantasy (Disc 1).cue")).unwrap().contains("\"Final Fantasy (Disc 1) (Track 1).bin\""));
        assert!(r.join("Saves/PSX/Final Fantasy (Disc 1).srm").is_file());
        assert!(r.join("States/PSX/pcsx/Final Fantasy (Disc 1)/1.state").is_file());
        assert!(r.join("Labels/PSX/Final Fantasy (Disc 1).png").is_file());
        assert!(rename(r, "PSX", "Final Fantasy (Disc 1).cue", "Final Fantasy.cue").is_err());
        delete(r, "PSX", "Final Fantasy (Disc 1).cue").unwrap();
        let left: Vec<_> = fs::read_dir(&games).unwrap().flatten().map(|e| e.file_name().into_string().unwrap()).collect();
        assert_eq!(left.len(), 2, "{left:?}");
        assert!(!r.join("Saves/PSX/Final Fantasy (Disc 1).srm").exists());
        assert!(!r.join("Labels/PSX/Final Fantasy (Disc 1).png").exists());
    }

    /// Sets of disc names, each made into files with a cue and a track; says how the Manager lists them.
    fn listed(names: &[&str]) -> Vec<String> {
        let d = tempfile::tempdir().unwrap();
        let games = d.path().join("Games/PSX");
        fs::create_dir_all(&games).unwrap();
        for n in names {
            fs::write(games.join(format!("{n}.cue")), format!("FILE \"{n}.bin\" BINARY\n")).unwrap();
            fs::write(games.join(format!("{n}.bin")), "x").unwrap();
        }
        let mut f = Vec::new();
        pictures(&games, "", Place::Games(Platform::Psx), &mut f);
        let mut rows: Vec<String> = psx_games(&games, f).into_iter().map(|g| g.0).collect();
        rows.sort();
        rows
    }

    #[test]
    fn disc_notations_group_as_on_the_console() {
        // One row each: the console's own rule.
        for set in [
            &["Game (Disc 1)", "Game (Disc 2)"][..],
            &["Game (CD1)", "Game (CD2)"],
            &["Game [Disc 1 of 2]", "Game [Disc 2 of 2]"],
            &["Game Disc 1", "Game Disc 2"],
            &["Game (USA) (Disc 1)", "Game (USA) (Disc 2)"],
            &["Game (Disc 1) (USA)", "Game (Disc 2) (USA)"],
            &["Game (Disc 1) (Rev 1)", "Game (Disc 2) (Rev 1)"],
            &["Game (Disc 1) (USA)", "Game (Disc 2) (Rev 1)"],
            &["Game (Disc 1)", "Game (Disc 2)", "Game (Disc 3)"],
            &["Game (Disc 1)", "Game (Disc 2)", "Game (Disc 3)", "Game (Disc 4)"],
        ] {
            assert_eq!(listed(set).len(), 1, "{set:?}");
        }
        // Not a disc number to the console, so two games here as well.
        for set in [&["Game (Disk 1)", "Game (Disk 2)"][..], &["Game (Disc A)", "Game (Disc B)"], &["Game (Disc 1)", "Other (Disc 2)"]] {
            assert_eq!(listed(set).len(), 2, "{set:?}");
        }
    }

    #[test]
    fn disc_game_rename_keeps_each_discs_own_tail() {
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        let games = r.join("Games/PSX");
        fs::create_dir_all(&games).unwrap();
        for n in ["Game (Disc 1) (USA)", "Game (Disc 2) (Rev 1)", "Game (Disc 3) (USA)"] {
            fs::write(games.join(format!("{n}.cue")), format!("FILE \"{n}.bin\" BINARY\n")).unwrap();
            fs::write(games.join(format!("{n}.bin")), "x").unwrap();
        }
        rename(r, "PSX", "Game (Disc 1) (USA).cue", "Big Game (Disc 1) (USA).cue").unwrap();
        for n in ["Big Game (Disc 1) (USA)", "Big Game (Disc 2) (Rev 1)", "Big Game (Disc 3) (USA)"] {
            assert!(games.join(format!("{n}.cue")).is_file() && games.join(format!("{n}.bin")).is_file(), "{n}");
        }
        // Without a disc number there is nothing to number the other discs by: nothing moves.
        assert!(rename(r, "PSX", "Big Game (Disc 1) (USA).cue", "Big Game (Europe).cue").is_err());
        assert!(games.join("Big Game (Disc 2) (Rev 1).cue").is_file());
        // A new tail goes to every disc.
        rename(r, "PSX", "Big Game (Disc 1) (USA).cue", "Big Game (Disc 1) (Europe).cue").unwrap();
        for n in ["Big Game (Disc 1) (Europe)", "Big Game (Disc 2) (Europe)", "Big Game (Disc 3) (Europe)"] {
            assert!(games.join(format!("{n}.cue")).is_file() && games.join(format!("{n}.bin")).is_file(), "{n}");
        }
        assert!(fs::read_to_string(games.join("Big Game (Disc 2) (Europe).cue")).unwrap().contains("\"Big Game (Disc 2) (Europe).bin\""));
    }

    #[test]
    fn rename_takes_saves_states_and_label_along() {
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        for (dir, file) in [
            ("Games/GB", "Tetris.gb"),
            ("Saves/GB", "Tetris.sav"),
            ("States/GB/gambatte/Tetris", "1.state"),
            ("Labels/GB", "tetris.png"),
            ("Config", "cart_shell.txt"),
        ] {
            fs::create_dir_all(r.join(dir)).unwrap();
            fs::write(r.join(dir).join(file), b"x").unwrap();
        }
        fs::write(
            r.join(slot_store::CART_SHELL_FILE),
            "Tetris = round 3a7bd5 clear\n",
        )
        .unwrap();
        rename(r, "GB", "Tetris.gb", "Tetris DX.gb").unwrap();
        assert!(r.join("Games/GB/Tetris DX.gb").is_file());
        assert!(r.join("Saves/GB/Tetris DX.sav").is_file());
        assert!(r.join("States/GB/gambatte/Tetris DX/1.state").is_file());
        assert!(r.join("Labels/GB/Tetris DX.png").is_file());
        assert_eq!(
            fs::read_to_string(r.join(slot_store::CART_SHELL_FILE)).unwrap(),
            "Tetris DX = round 3a7bd5 clear\n"
        );
        assert_eq!(
            fs::read_to_string(r.join(slot_store::rename::RENAMED)).unwrap(),
            "GB\tTetris\tTetris DX\n"
        );
        assert!(rename(r, "GB", "Tetris DX.gb", "../x.gb").is_err());
    }

    #[test]
    fn a_remembered_phone_is_known() {
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        fs::create_dir_all(r.join("Config")).unwrap();
        let key = remember(r).unwrap();
        assert!(known_key(r, &key));
        assert!(!known_key(r, "0123456789abcdef0123456789abcdef"));
        assert!(!known_key(r, ""));
        for _ in 0..MAX_KEYS {
            remember(r).unwrap();
        }
        assert!(!known_key(r, &key));
        assert_eq!(keys(r).len(), MAX_KEYS);
    }

    #[test]
    fn upload_lands_whole_or_not_at_all() {
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        upload(r, "GBA", "Game.gba", 4, &mut &b"abcd"[..]).unwrap();
        assert_eq!(fs::read(r.join("Games/GBA/Game.gba")).unwrap(), b"abcd");
        assert!(upload(r, "GBA", "game.GBA", 4, &mut &b"abcd"[..]).is_err());
        assert!(upload(r, "GBA", "Short.gba", 8, &mut &b"abcd"[..]).is_err());
        assert!(!r.join("Games/GBA/Short.gba").exists());
        assert!(fs::read_dir(r.join("Games/GBA")).unwrap().flatten().all(|e| !e.file_name().to_string_lossy().starts_with(PART)));
        delete(r, "GBA", "Game.gba").unwrap();
        assert!(list(r).contains("\"GBA\":[]"));
    }

    #[test]
    fn a_special_cart_reports_the_model_it_is_picked_in() {
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        fs::create_dir_all(r.join("Games/MD")).unwrap();
        fs::create_dir_all(r.join("Config")).unwrap();
        let mut md = vec![0u8; 0x8000];
        md[0x100..0x104].copy_from_slice(b"SEGA");
        md[0x150..0x150 + 16].copy_from_slice(b"SONIC & KNUCKLES");
        fs::write(r.join("Games/MD/Sonic.md"), md).unwrap();
        let now = || info_json(r, "MD", "Sonic.md").unwrap();
        assert!(now().contains("\"now\":\"auto\""), "{}", now());
        set_shell(r, "MD", "Sonic.md", "notched 808080 own").unwrap();
        assert!(now().contains("\"now\":\"notched 808080 own\""), "{}", now());
        set_shell(r, "MD", "Sonic.md", "rounded 808080 own").unwrap();
        assert!(now().contains("\"now\":\"rounded 808080 own\""), "{}", now());
    }
}
