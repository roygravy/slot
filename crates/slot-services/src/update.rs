//! Firmware updates from the GRAVY Manager: the newest GitHub release, or a zip sent from the
//! page, is unpacked beside System as System.new. launch_frontend.sh swaps it in on the next
//! start and keeps the old System to fall back on.

use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;

const LATEST: &str = "https://api.github.com/repos/roygravy/slot/releases/latest";
const PREFIX: &str = "slot-x-gravy-";
pub const MAX_ZIP: u64 = 256 << 20;
/// Left beside System.new once every file is out of the zip; the start script only swaps a
/// System.new that carries it and INSTALL.
const COMPLETE: &str = ".complete";

#[derive(Clone)]
pub enum Status {
    Idle,
    Checking,
    Latest(String),
    Available { version: String, url: String },
    Downloading { version: String, done: u64, total: u64 },
    Ready(String),
    Failed(String),
}

pub struct Update {
    status: Mutex<Status>,
    /// A zip from the page is coming in: a download meanwhile would write the same files.
    uploading: AtomicBool,
    /// The zip the player sent from the page, kept apart from what GitHub offers: the version
    /// that waits in System.new, or why the zip was refused. None while System.new, if there
    /// is one, came from GitHub.
    zip: Mutex<Option<Result<String, String>>>,
    /// What the newest GitHub release says about itself, shown under the update.
    notes: Mutex<Notes>,
    /// A newer BaseOS than the console runs, and the update file made for this console.
    baseos: Mutex<Option<BaseOs>>,
    /// The BaseOS update file coming in from GitHub.
    baseos_job: Mutex<BaseJob>,
    /// The newest BaseOS on GitHub and its page, from the last look, so the page can say the
    /// console is up to date.
    baseos_seen: Mutex<Option<(String, String)>>,
}

#[derive(Clone, PartialEq, Debug)]
struct BaseOs {
    installed: String,
    version: String,
    link: String,
    /// This console's BaseOS target, such as rg35xxplus.
    target: String,
    /// The one .bosupd of the release that is made for this target: file name and address.
    asset: Option<(String, String)>,
}

#[derive(Clone, PartialEq, Debug)]
enum BaseJob {
    Idle,
    Checking,
    Downloading { done: u64, total: u64 },
    Failed(String),
}

/// Big enough for a BaseOS update, which carries a whole system.
const MAX_BOSUPD: u64 = 1 << 30;
/// Left on the card by Install on the page; the console sees it and restarts so BaseOS
/// takes the update file from the card root.
pub const BASEOS_INSTALL: &str = ".baseos-install";

/// BaseOS releases, the same place slot.'s own updater looks.
const BASEOS_LATEST: &str = "https://api.github.com/repos/pvaibhav/BaseOS/releases/latest";
const BASEOS_RELEASE: &str = "/etc/baseos-release";
const BASEOS_PAGE: &str = "https://github.com/pvaibhav/BaseOS/releases";

/// A release's own notes (its Markdown body) and its page on GitHub.
#[derive(Clone, Default, PartialEq, Debug)]
struct Notes {
    version: String,
    text: String,
    link: String,
}

/// Where every release is listed, for a zip that came without notes.
const RELEASES: &str = "https://github.com/roygravy/slot/releases";

/// One for the daemon: a download carries on when the page is closed and opened again.
pub static UPDATE: Update = Update {
    status: Mutex::new(Status::Idle),
    uploading: AtomicBool::new(false),
    zip: Mutex::new(None),
    notes: Mutex::new(Notes {
        version: String::new(),
        text: String::new(),
        link: String::new(),
    }),
    baseos: Mutex::new(None),
    baseos_job: Mutex::new(BaseJob::Idle),
    baseos_seen: Mutex::new(None),
};

/// Left in System.new by Install on the page; the console sees it and restarts.
pub const INSTALL: &str = "System.new/.install";

impl Update {
    fn set(&self, s: Status) {
        *self.status.lock().unwrap() = s;
    }

    fn get(&self) -> Status {
        self.status.lock().unwrap().clone()
    }

    fn busy(&self) -> bool {
        self.uploading.load(Ordering::SeqCst)
            || matches!(self.get(), Status::Checking | Status::Downloading { .. })
    }

    pub fn json(&self, root: &Path) -> String {
        let installed = installed(root);
        let (state, version, done, total, error) = match self.get() {
            _ if ready(root).is_some() && !self.busy() && self.zip.lock().unwrap().is_none() => {
                ("ready", ready(root).unwrap_or_default(), 0, 0, String::new())
            }
            Status::Idle => ("idle", String::new(), 0, 0, String::new()),
            Status::Checking => ("checking", String::new(), 0, 0, String::new()),
            Status::Latest(v) => ("latest", v, 0, 0, String::new()),
            Status::Available { version, .. } => ("available", version, 0, 0, String::new()),
            Status::Downloading {
                version,
                done,
                total,
            } => ("downloading", version, done, total, String::new()),
            Status::Ready(v) => ("ready", v, 0, 0, String::new()),
            Status::Failed(e) => ("failed", String::new(), 0, 0, e),
        };
        let notes = self.notes.lock().unwrap().clone();
        let (text, link) = if notes.version.is_empty() || notes.version != version {
            (String::new(), RELEASES.to_string())
        } else {
            (notes.text, notes.link)
        };
        let baseos = match baseos_local() {
            Some((installed, target)) => {
                let offer = self.baseos.lock().unwrap().clone();
                let seen = self.baseos_seen.lock().unwrap().clone();
                let file = offer.as_ref().and_then(|b| b.asset.as_ref()).map(|(name, _)| name.clone());
                let on_card = file.as_ref().is_some_and(|f| root.join(f).is_file());
                let (state, done, total, error) = match self.baseos_job.lock().unwrap().clone() {
                    BaseJob::Checking => ("checking", 0, 0, String::new()),
                    BaseJob::Downloading { done, total } => ("downloading", done, total, String::new()),
                    BaseJob::Failed(e) => ("failed", 0, 0, e),
                    BaseJob::Idle if on_card => ("ready", 0, 0, String::new()),
                    BaseJob::Idle if offer.is_some() => ("available", 0, 0, String::new()),
                    BaseJob::Idle if seen.is_some() => ("latest", 0, 0, String::new()),
                    BaseJob::Idle => ("idle", 0, 0, String::new()),
                };
                let (version, link) = match (&offer, seen) {
                    (Some(b), _) => (b.version.clone(), b.link.clone()),
                    (None, Some(seen)) => seen,
                    (None, None) => (String::new(), BASEOS_PAGE.to_string()),
                };
                format!(
                    "{{\"installed\":{},\"version\":{},\"link\":{},\"target\":{},\"file\":{},\"state\":\"{state}\",\"done\":{done},\"total\":{total},\"error\":{}}}",
                    crate::web::quote(&installed),
                    crate::web::quote(&version),
                    crate::web::quote(&link),
                    crate::web::quote(&target),
                    file.as_deref().map_or("null".to_string(), crate::web::quote),
                    crate::web::quote(&error),
                )
            }
            None => "null".to_string(),
        };
        // A zip from the page: its version while it waits, or what was wrong with it.
        let zip = match self.zip.lock().unwrap().clone() {
            Some(Ok(v)) if ready(root).is_some() => format!("{{\"version\":{}}}", crate::web::quote(&v)),
            Some(Err(e)) => format!("{{\"error\":{}}}", crate::web::quote(&e)),
            _ => "null".to_string(),
        };
        format!(
            "{{\"installed\":{},\"state\":\"{state}\",\"version\":{},\"done\":{done},\"total\":{total},\"error\":{},\"notes\":{},\"link\":{},\"zip\":{zip},\"baseos\":{baseos}}}",
            crate::web::quote(&installed),
            crate::web::quote(&version),
            crate::web::quote(&error),
            crate::web::quote(&text),
            crate::web::quote(&link),
        )
    }

    /// Asks GitHub for the newest release, on its own thread.
    pub fn check(&'static self, root: &Path) -> Result<(), &'static str> {
        if self.busy() {
            return Err("Already busy with an update");
        }
        self.set(Status::Checking);
        let installed = installed(root);
        std::thread::spawn(move || {
            // A look for BaseOS that fails says nothing here: it has its own button.
            let _ = self.baseos_look();
            let found = newest();
            if let Ok((version, _, notes)) = &found {
                *self.notes.lock().unwrap() = Notes {
                    version: version.clone(),
                    ..notes.clone()
                };
            }
            self.set(match found {
                Ok((version, _, _)) if !newer(&version, &installed) => {
                    Status::Latest(installed.clone())
                }
                Ok((version, url, _)) => Status::Available { version, url },
                Err(e) => Status::Failed(e.into()),
            });
        });
        Ok(())
    }

    /// Fetches the release found by `check` and unpacks it, on its own thread.
    pub fn download(&'static self, root: &Path) -> Result<(), &'static str> {
        if self.busy() {
            return Err("Already busy with an update");
        }
        let Status::Available { version, url } = self.get() else {
            return Err("Check for an update first");
        };
        // The download writes System.new again: a zip that waited there is gone.
        *self.zip.lock().unwrap() = None;
        let root = root.to_path_buf();
        self.set(Status::Downloading {
            version: version.clone(),
            done: 0,
            total: 0,
        });
        std::thread::spawn(move || {
            let result = fetch(&url, &root, ".update.zip", MAX_ZIP, |done, total| {
                self.set(Status::Downloading {
                    version: version.clone(),
                    done,
                    total,
                })
            })
            .and_then(|zip| {
                let r = unpack(&zip, &root);
                let _ = fs::remove_file(&zip);
                r
            });
            self.set(match result {
                Ok(v) => Status::Ready(v),
                Err(e) => Status::Failed(e.into()),
            });
        });
        Ok(())
    }

    /// Asks GitHub for the newest BaseOS, on its own thread, for the BaseOS card's own button.
    pub fn baseos_check(&'static self) -> Result<(), &'static str> {
        {
            let mut job = self.baseos_job.lock().unwrap();
            if matches!(*job, BaseJob::Checking | BaseJob::Downloading { .. }) {
                return Err("Already busy with BaseOS");
            }
            *job = BaseJob::Checking;
        }
        std::thread::spawn(move || {
            let result = self.baseos_look();
            *self.baseos_job.lock().unwrap() = match result {
                Ok(()) => BaseJob::Idle,
                Err(e) => BaseJob::Failed(e.into()),
            };
        });
        Ok(())
    }

    /// Looks on GitHub and keeps what it found: the newest version, and the update when newer.
    fn baseos_look(&self) -> Result<(), &'static str> {
        let (installed, target) = baseos_local().ok_or("This console doesn't say its BaseOS version")?;
        let body = baseos_latest()?;
        let version = string(&body, "tag_name").ok_or("GitHub sent no BaseOS release")?;
        let link = string(&body, "html_url").unwrap_or_else(|| BASEOS_PAGE.to_string());
        *self.baseos_seen.lock().unwrap() = Some((version.trim_start_matches('v').to_string(), link));
        *self.baseos.lock().unwrap() = baseos_offer(&body, &installed, &target);
        Ok(())
    }

    /// Fetches this console's BaseOS update file into the card root, on its own thread.
    pub fn baseos_download(&'static self, root: &Path) -> Result<(), &'static str> {
        let Some((name, url)) = self.baseos.lock().unwrap().clone().and_then(|b| b.asset) else {
            return Err("There is no BaseOS update for this console to fetch");
        };
        {
            let mut job = self.baseos_job.lock().unwrap();
            if matches!(*job, BaseJob::Checking | BaseJob::Downloading { .. }) || self.busy() {
                return Err("Already busy with an update");
            }
            *job = BaseJob::Downloading { done: 0, total: 0 };
        }
        let root = root.to_path_buf();
        std::thread::spawn(move || {
            let part = ".baseos.part";
            let result = fetch(&url, &root, part, MAX_BOSUPD, |done, total| {
                *self.baseos_job.lock().unwrap() = BaseJob::Downloading { done, total }
            })
            .and_then(|path| fs::rename(path, root.join(&name)).map_err(|_| "The card can't be written"));
            *self.baseos_job.lock().unwrap() = match result {
                Ok(()) => BaseJob::Idle,
                Err(e) => BaseJob::Failed(e.into()),
            };
        });
        Ok(())
    }

    /// Asks the console to restart; BaseOS installs the update file in the card root at start.
    pub fn baseos_install(&self, root: &Path) -> Result<(), &'static str> {
        let file = self
            .baseos
            .lock()
            .unwrap()
            .clone()
            .and_then(|b| b.asset)
            .map(|(name, _)| name);
        match file {
            Some(f) if root.join(&f).is_file() => {
                fs::write(root.join(BASEOS_INSTALL), b"").map_err(|_| "The card can't be written")
            }
            _ => Err("The BaseOS update is not on the card yet"),
        }
    }

    pub fn install(&self, root: &Path) -> Result<(), &'static str> {
        if ready(root).is_none() {
            return Err("No update is ready");
        }
        fs::write(root.join(INSTALL), b"").map_err(|_| "The card can't be written")
    }

    /// A release zip sent from the page.
    pub fn upload(&self, root: &Path, length: u64, body: &mut impl Read) -> Result<(), &'static str> {
        if self.busy() || self.uploading.swap(true, Ordering::SeqCst) {
            return Err("Already busy with an update");
        }
        let result = self.take_zip(root, length, body);
        self.uploading.store(false, Ordering::SeqCst);
        result
    }

    fn take_zip(&self, root: &Path, length: u64, body: &mut impl Read) -> Result<(), &'static str> {
        if length == 0 || length > MAX_ZIP {
            return Err("That is not a slot. x GRAVY zip");
        }
        if length * 3 > crate::web::free(root) {
            return Err("The card is full");
        }
        let zip = root.join(".update.zip");
        let written = (|| -> std::io::Result<()> {
            let mut f = File::create(&zip)?;
            if std::io::copy(&mut body.take(length), &mut f)? != length {
                return Err(std::io::ErrorKind::UnexpectedEof.into());
            }
            f.sync_all()
        })();
        let result = match written {
            Ok(()) => unpack(&zip, root),
            Err(_) => Err("The upload stopped halfway"),
        };
        let _ = fs::remove_file(&zip);
        // What GitHub offered stays as it was; the zip has its own place beside it. A download
        // that was ready is gone: the zip took System.new.
        if matches!(self.get(), Status::Ready(_)) {
            self.set(Status::Idle);
        }
        *self.zip.lock().unwrap() = Some(match &result {
            Ok(v) => Ok(v.clone()),
            Err(e) => Err((*e).to_string()),
        });
        result.map(|_| ())
    }
}

/// v1.2 is newer than v1.1.2; any release is newer than a System that doesn't know its own.
/// A beta sits between versions: v1.5.2-beta1 is newer than v1.5.1, older than v1.5.2, and older than v1.5.2-beta2.
fn newer(release: &str, installed: &str) -> bool {
    let parts = |v: &str| -> Option<(Vec<u32>, Option<u32>)> {
        let v = v.trim_start_matches('v');
        let (num, pre) = match v.split_once('-') {
            Some((n, p)) => (n, Some(p.trim_start_matches(|c: char| c.is_ascii_alphabetic()).parse().ok()?)),
            None => (v, None),
        };
        Some((num.split('.').map(|n| n.parse().ok()).collect::<Option<Vec<u32>>>()?, pre))
    };
    // No beta number ranks above every beta of the same version.
    let key = |(n, p): (Vec<u32>, Option<u32>)| (n, p.map_or((1, 0), |b| (0, b)));
    match (parts(release), parts(installed)) {
        (Some(r), Some(i)) => key(r) > key(i),
        (Some(_), None) => true,
        _ => false,
    }
}

/// The version the running System came with, from the release zip's name.
pub fn installed(root: &Path) -> String {
    version_in(&root.join("System"))
}

fn version_in(system: &Path) -> String {
    fs::read_to_string(system.join("version.txt"))
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

/// The version waiting in System.new, once it is whole.
pub fn ready(root: &Path) -> Option<String> {
    let new = root.join("System.new");
    new.join(COMPLETE).is_file().then(|| version_in(&new))
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(15)))
        .user_agent(concat!("slot/", env!("CARGO_PKG_VERSION"), " update"))
        .build()
        .into()
}

/// The newest release's version, the address of its slot-x-gravy zip and its notes.
fn newest() -> Result<(String, String, Notes), &'static str> {
    let body = agent()
        .get(LATEST)
        .header("Accept", "application/vnd.github+json")
        .config()
        .timeout_global(Some(Duration::from_secs(20)))
        .build()
        .call()
        .map_err(|_| "GitHub can't be reached")?
        .body_mut()
        .with_config()
        .limit(1 << 20)
        .read_to_string()
        .map_err(|_| "GitHub can't be reached")?;
    let (version, url) = release_zip(&body).ok_or("The newest release has no slot. x GRAVY zip")?;
    Ok((version, url, release_notes(&body)))
}

/// The BaseOS this console runs and its target, read from the system, without GitHub.
fn baseos_local() -> Option<(String, String)> {
    let release = fs::read_to_string(BASEOS_RELEASE).unwrap_or_default();
    let installed = std::env::var("BASEOS_VERSION")
        .ok()
        .or_else(|| baseos_version(&release))
        .filter(|v| !v.is_empty())?;
    let target = std::env::var("BASEOS_TARGET")
        .ok()
        .or_else(|| baseos_value(&release, "BASEOS_TARGET"))
        .unwrap_or_default();
    Some((installed, target))
}

/// The newest BaseOS release, as GitHub tells it.
fn baseos_latest() -> Result<String, &'static str> {
    agent()
        .get(BASEOS_LATEST)
        .header("Accept", "application/vnd.github+json")
        .config()
        .timeout_global(Some(Duration::from_secs(20)))
        .build()
        .call()
        .map_err(|_| "Can't reach GitHub. Is Wi-Fi on?")?
        .body_mut()
        .with_config()
        .limit(1 << 20)
        .read_to_string()
        .map_err(|_| "GitHub's answer didn't come through")
}

fn baseos_version(release: &str) -> Option<String> {
    baseos_value(release, "BASEOS_VERSION")
}

fn baseos_value(release: &str, key: &str) -> Option<String> {
    release.lines().find_map(|line| {
        let (k, v) = line.trim().split_once('=')?;
        (k == key).then(|| v.trim_matches('"').to_string())
    })
}

/// `word` stands in `text` as a whole name part, not inside a longer one (rg35xx is not in
/// rg35xxplus).
fn has_word(text: &str, word: &str) -> bool {
    text.match_indices(word).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let after = text[at + word.len()..].chars().next();
        !before.is_some_and(|c| c.is_ascii_alphanumeric()) && !after.is_some_and(|c| c.is_ascii_alphanumeric())
    })
}

/// The release's one .bosupd made for this console: exactly one file name carrying the target,
/// otherwise nothing is offered and the page only links to the release.
fn baseos_asset(json: &str, target: &str) -> Option<(String, String)> {
    if target.is_empty() {
        return None;
    }
    let target = target.to_ascii_lowercase();
    let mut found = strings(json, "browser_download_url").into_iter().filter_map(|url| {
        let file = url.rsplit('/').next()?.to_string();
        let lower = file.to_ascii_lowercase();
        (lower.ends_with(".bosupd") && has_word(&lower, &target)).then_some((file, url))
    });
    let one = found.next()?;
    found.next().is_none().then_some(one)
}

fn baseos_offer(json: &str, installed: &str, target: &str) -> Option<BaseOs> {
    let version = string(json, "tag_name")?.trim_start_matches('v').to_string();
    if !newer(&version, installed) || installed.is_empty() {
        return None;
    }
    Some(BaseOs {
        installed: installed.to_string(),
        version,
        link: string(json, "html_url")?,
        target: target.to_string(),
        asset: baseos_asset(json, target),
    })
}

/// The release's Markdown body and its page, from the tag it was made on.
fn release_notes(json: &str) -> Notes {
    let mut text = string(json, "body").unwrap_or_default();
    if text.len() > 16 << 10 {
        let mut cut = 16 << 10;
        while !text.is_char_boundary(cut) {
            cut -= 1;
        }
        text.truncate(cut);
    }
    let link = string(json, "tag_name")
        .map(|tag| format!("{RELEASES}/tag/{tag}"))
        .unwrap_or_else(|| RELEASES.to_string());
    Notes {
        version: String::new(),
        text,
        link,
    }
}

/// The first string value of `key`, with its escapes undone (a release body has quotes and
/// line breaks in it).
fn string(json: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let (at, _) = json.match_indices(&needle).next()?;
    let rest = json[at + needle.len()..].trim_start().strip_prefix(':')?;
    let mut chars = rest.trim_start().strip_prefix('"')?.chars();
    let mut out = String::new();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next()? {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'r' => {}
                'u' => {
                    let hex: String = chars.by_ref().take(4).collect();
                    let unit = u32::from_str_radix(&hex, 16).ok()?;
                    // Emoji come as surrogate pairs; a lone half is dropped.
                    if (0xD800..0xDC00).contains(&unit) {
                        let low = chars.by_ref().skip(2).take(4).collect::<String>();
                        let low = u32::from_str_radix(&low, 16).ok()?;
                        if let Some(c) = char::from_u32(0x10000 + ((unit - 0xD800) << 10) + (low - 0xDC00)) {
                            out.push(c);
                        }
                    } else if let Some(c) = char::from_u32(unit) {
                        out.push(c);
                    }
                }
                other => out.push(other),
            },
            c => out.push(c),
        }
    }
    None
}

fn release_zip(json: &str) -> Option<(String, String)> {
    strings(json, "browser_download_url").into_iter().find_map(|url| {
        let file = url.rsplit('/').next()?;
        let version = file.strip_prefix(PREFIX)?.strip_suffix(".zip")?;
        Some((version.to_string(), url))
    })
}

/// Every string value of `key` in a JSON text, without a JSON parser for one field.
fn strings(json: &str, key: &str) -> Vec<String> {
    let needle = format!("\"{key}\"");
    json.match_indices(&needle)
        .filter_map(|(at, _)| {
            let rest = json[at + needle.len()..].trim_start().strip_prefix(':')?;
            let rest = rest.trim_start().strip_prefix('"')?;
            let end = rest.find('"')?;
            Some(rest[..end].replace("\\/", "/"))
        })
        .collect()
}

fn fetch(
    url: &str,
    root: &Path,
    dest: &str,
    max: u64,
    mut progress: impl FnMut(u64, u64),
) -> Result<PathBuf, &'static str> {
    let mut response = agent()
        .get(url)
        .call()
        .map_err(|_| "The download didn't start")?;
    let total = response
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok()?.parse().ok())
        .unwrap_or(0u64);
    if total > max {
        return Err("That release is too big");
    }
    if total * 3 > crate::web::free(root) {
        return Err("The card is full");
    }
    let zip = root.join(dest);
    let written = (|| -> std::io::Result<()> {
        let mut f = File::create(&zip)?;
        let mut body = response.body_mut().with_config().limit(max).reader();
        let mut buf = vec![0u8; 64 << 10];
        let mut done = 0u64;
        loop {
            let n = body.read(&mut buf)?;
            if n == 0 {
                break;
            }
            f.write_all(&buf[..n])?;
            done += n as u64;
            progress(done, total);
        }
        if total > 0 && done != total {
            return Err(std::io::ErrorKind::UnexpectedEof.into());
        }
        f.sync_all()
    })();
    if written.is_err() {
        let _ = fs::remove_file(&zip);
        return Err("The download stopped halfway");
    }
    Ok(zip)
}

/// Unpacks the release's System folder into System.new and marks it whole. Only System is
/// taken: games, saves and settings on the card stay as they are.
fn unpack(zip: &Path, root: &Path) -> Result<String, &'static str> {
    let bad = "That is not a slot. x GRAVY zip";
    let mut archive = zip::ZipArchive::new(File::open(zip).map_err(|_| bad)?).map_err(|_| bad)?;
    // A zip from GitHub Actions wraps the release zip in one of its own: unpack the inner one.
    if archive.len() == 1 {
        let mut entry = archive.by_index(0).map_err(|_| bad)?;
        if entry.name().is_ok_and(|n| n.to_ascii_lowercase().ends_with(".zip")) {
            let inner = root.join(".update-inner.zip");
            let copied = File::create(&inner).and_then(|mut f| std::io::copy(&mut entry, &mut f));
            let result = match copied {
                Ok(_) => unpack(&inner, root),
                Err(_) => Err("The card can't be written"),
            };
            let _ = fs::remove_file(&inner);
            return result;
        }
    }
    let new = root.join("System.new");
    let _ = fs::remove_dir_all(&new);
    let mut has_slot = false;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|_| bad)?;
        let Some(path) = entry.enclosed_name() else {
            continue;
        };
        // slot-x-gravy-v1.1.2/System/slot, or System/slot when zipped without the folder.
        let mut parts = path.components().map(|c| c.as_os_str().to_string_lossy().into_owned());
        let first = parts.next().unwrap_or_default();
        let top = if first == "System" || first == "Wallpapers" {
            first
        } else {
            parts.next().unwrap_or_default()
        };
        let rest: Vec<String> = parts.collect();
        if top == "Wallpapers" {
            // A wallpaper the release brings is put on the card when it is not there yet; one
            // the player already has (or changed) is left alone.
            if let [name] = rest.as_slice() {
                let to = root.join("Wallpapers").join(name);
                if !entry.is_dir() && !to.exists() && fs::create_dir_all(root.join("Wallpapers")).is_ok() {
                    let tmp = to.with_extension("part");
                    let copied = File::create(&tmp).and_then(|mut f| {
                        std::io::copy(&mut entry, &mut f)?;
                        f.sync_all()
                    });
                    if copied.is_ok() {
                        let _ = fs::rename(&tmp, &to);
                    } else {
                        let _ = fs::remove_file(&tmp);
                    }
                }
            }
            continue;
        }
        if top != "System" {
            continue;
        }
        if rest.is_empty() {
            continue;
        }
        let to = rest.iter().fold(new.clone(), |p, part| p.join(part));
        if entry.is_dir() {
            fs::create_dir_all(&to).map_err(|_| "The card can't be written")?;
            continue;
        }
        has_slot |= rest == ["slot"];
        if let Some(dir) = to.parent() {
            fs::create_dir_all(dir).map_err(|_| "The card can't be written")?;
        }
        let copied = File::create(&to).and_then(|mut f| {
            std::io::copy(&mut entry, &mut f)?;
            f.sync_all()
        });
        if copied.is_err() {
            let _ = fs::remove_dir_all(&new);
            return Err("The card can't be written");
        }
    }
    if !has_slot {
        let _ = fs::remove_dir_all(&new);
        return Err(bad);
    }
    fs::write(new.join(COMPLETE), b"").map_err(|_| "The card can't be written")?;
    Ok(version_in(&new))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn baseos_offers_only_the_one_file_for_this_console() {
        let json = r#"{"tag_name":"v1.6.0","html_url":"x","assets":[
            {"browser_download_url":"https://github.com/pvaibhav/BaseOS/releases/download/v1.6.0/BaseOS-rg35xxplus-1.6.0.bosupd"},
            {"browser_download_url":"https://github.com/pvaibhav/BaseOS/releases/download/v1.6.0/BaseOS-rg40xxh-1.6.0.bosupd"},
            {"browser_download_url":"https://github.com/pvaibhav/BaseOS/releases/download/v1.6.0/BaseOS-rg35xxplus-1.6.0.img.xz"}]}"#;
        let b = baseos_offer(json, "1.5.2", "rg35xxplus").unwrap();
        assert_eq!(b.asset.unwrap().0, "BaseOS-rg35xxplus-1.6.0.bosupd");
        // No target, another console's target or two matches: only the link.
        assert!(baseos_offer(json, "1.5.2", "").unwrap().asset.is_none());
        assert!(baseos_offer(json, "1.5.2", "rg28xx").unwrap().asset.is_none());
        assert!(baseos_offer(json, "1.5.2", "rg").unwrap().asset.is_none());
        // A target that is only the start of another console's name is not a match.
        assert!(baseos_offer(json, "1.5.2", "rg35xx").unwrap().asset.is_none());
        assert!(baseos_offer(json, "1.5.2", "rg40xx").unwrap().asset.is_none());
    }

    #[test]
    fn baseos_picks_one_file_for_every_real_target() {
        let targets = [
            "rg28xx", "rg34xx", "rg34xxsp", "rg35xxh", "rg35xxplus", "rg35xxpro", "rg35xxsp",
            "rg40xxh", "rg40xxv", "rgcubexx", "rgsp",
        ];
        let mut assets = String::new();
        for t in targets {
            for ext in ["bosupd", "img.zip"] {
                assets += &format!(
                    r#"{{"browser_download_url":"https://github.com/pvaibhav/BaseOS/releases/download/v1.5.4/baseos-{t}-1.5.4.{ext}"}},"#
                );
            }
        }
        let json = format!(r#"{{"tag_name":"v1.5.4","html_url":"x","assets":[{assets}{{"browser_download_url":"https://x/SHA256SUMS"}}]}}"#);
        for t in targets {
            let b = baseos_offer(&json, "1.5.2", t).unwrap();
            assert_eq!(b.asset.unwrap().0, format!("baseos-{t}-1.5.4.bosupd"));
        }
    }

    #[test]
    fn a_newer_baseos_is_only_told() {
        let json = r#"{"html_url":"https://github.com/pvaibhav/BaseOS/releases/tag/v1.6.0","tag_name":"v1.6.0"}"#;
        let b = baseos_offer(json, "1.5.2", "rg35xxplus").unwrap();
        assert!(b.asset.is_none());
        assert_eq!((b.version.as_str(), b.installed.as_str()), ("1.6.0", "1.5.2"));
        assert!(b.link.ends_with("/v1.6.0"));
        assert!(baseos_offer(json, "1.6.0", "rg35xxplus").is_none());
        assert!(baseos_offer(json, "", "rg35xxplus").is_none());
        assert_eq!(
            baseos_version("BASEOS_TARGET=rg35xxplus\nBASEOS_VERSION=\"1.5.2\"\n").as_deref(),
            Some("1.5.2")
        );
    }

    #[test]
    fn only_a_newer_release_is_offered() {
        assert!(newer("v1.2", "v1.1.2"));
        assert!(newer("v1.1.10", "v1.1.9"));
        assert!(!newer("v1.1.1", "v1.1.2"));
        assert!(!newer("v1.1.2", "v1.1.2"));
        assert!(newer("v1.1.1", ""));
        assert!(!newer("v1.5.1", "v1.5.2-beta1"));
        assert!(newer("v1.5.2", "v1.5.2-beta1"));
        assert!(newer("v1.5.2-beta2", "v1.5.2-beta1"));
        assert!(!newer("v1.5.2-beta1", "v1.5.2-beta1"));
        assert!(newer("v1.5.2-beta1", "v1.5.1"));
    }

    #[test]
    fn reads_the_release_notes_and_page() {
        let json = r###"{"html_url":"x","tag_name":"slot-x-gravy-v1.2","body":"## New\r\n\r\n- **GRAVY Manager**: \"a\" \u00e9 \ud83d\ude80"}"###;
        let n = release_notes(json);
        assert_eq!(n.text, "## New\n\n- **GRAVY Manager**: \"a\" \u{e9} \u{1f680}");
        assert_eq!(n.link, "https://github.com/roygravy/slot/releases/tag/slot-x-gravy-v1.2");
        assert_eq!(release_notes("{}").link, RELEASES);
    }

    #[test]
    fn finds_the_zip_among_the_assets() {
        let json = r#"{"tag_name":"slot-x-gravy-v1.1","assets":[{"name":"notes.txt","browser_download_url":"https://github.com/roygravy/slot/releases/download/t/notes.txt"},{"name":"z","browser_download_url": "https://github.com/roygravy/slot/releases/download/slot-x-gravy-v1.1/slot-x-gravy-v1.1.zip"}]}"#;
        assert_eq!(
            release_zip(json),
            Some((
                "v1.1".into(),
                "https://github.com/roygravy/slot/releases/download/slot-x-gravy-v1.1/slot-x-gravy-v1.1.zip".into()
            ))
        );
    }

    #[test]
    fn unpacks_only_system_and_marks_it_whole() {
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        let zip = r.join("u.zip");
        let mut w = zip::ZipWriter::new(File::create(&zip).unwrap());
        let o = zip::write::SimpleFileOptions::default();
        for (name, body) in [
            ("slot-x-gravy-v1.2/System/slot", "bin"),
            ("slot-x-gravy-v1.2/System/version.txt", "v1.2\n"),
            ("slot-x-gravy-v1.2/System/licenses/a.txt", "a"),
            ("slot-x-gravy-v1.2/Config/wifi.toml.example", "x"),
            ("slot-x-gravy-v1.2/Wallpapers/Retro Vibes.png", "new"),
            ("slot-x-gravy-v1.2/Wallpapers/Mine.png", "theirs"),
        ] {
            w.start_file(name, o).unwrap();
            w.write_all(body.as_bytes()).unwrap();
        }
        w.finish().unwrap();
        fs::create_dir_all(r.join("Wallpapers")).unwrap();
        fs::write(r.join("Wallpapers/Mine.png"), "mine").unwrap();
        assert_eq!(unpack(&zip, r).unwrap(), "v1.2");
        assert_eq!(fs::read_to_string(r.join("System.new/licenses/a.txt")).unwrap(), "a");
        // New wallpapers land on the card, the player's own stay as they are.
        assert_eq!(fs::read_to_string(r.join("Wallpapers/Retro Vibes.png")).unwrap(), "new");
        assert_eq!(fs::read_to_string(r.join("Wallpapers/Mine.png")).unwrap(), "mine");
        assert!(!r.join("System.new/wifi.toml.example").exists());
        assert!(!r.join("Config").exists());
        assert_eq!(ready(r).as_deref(), Some("v1.2"));
    }

    #[test]
    fn a_zip_inside_a_zip_is_opened() {
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        let mut inner = std::io::Cursor::new(Vec::new());
        let mut w = zip::ZipWriter::new(&mut inner);
        let o = zip::write::SimpleFileOptions::default();
        w.start_file("slot-x-gravy-v1.2/System/slot", o).unwrap();
        w.write_all(b"bin").unwrap();
        w.start_file("slot-x-gravy-v1.2/System/version.txt", o).unwrap();
        w.write_all(b"v1.2").unwrap();
        w.finish().unwrap();
        let zip = r.join("outer.zip");
        let mut w = zip::ZipWriter::new(File::create(&zip).unwrap());
        w.start_file("slot-x-gravy-v1.2.zip", o).unwrap();
        w.write_all(inner.get_ref()).unwrap();
        w.finish().unwrap();
        assert_eq!(unpack(&zip, r).unwrap(), "v1.2");
        assert!(!r.join(".update-inner.zip").exists());
    }

    #[test]
    fn a_zip_without_slot_is_refused() {
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        let zip = r.join("u.zip");
        let mut w = zip::ZipWriter::new(File::create(&zip).unwrap());
        w.start_file("game.gba", zip::write::SimpleFileOptions::default()).unwrap();
        w.finish().unwrap();
        assert!(unpack(&zip, r).is_err());
        assert!(ready(r).is_none());
        assert!(!r.join("System.new").exists());
    }

    #[test]
    fn a_zip_from_the_page_leaves_what_github_offered_alone() {
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        let mut bytes = std::io::Cursor::new(Vec::new());
        let mut w = zip::ZipWriter::new(&mut bytes);
        let o = zip::write::SimpleFileOptions::default();
        w.start_file("System/slot", o).unwrap();
        w.write_all(b"bin").unwrap();
        w.start_file("System/version.txt", o).unwrap();
        w.write_all(b"v1.2").unwrap();
        w.finish().unwrap();
        let bytes = bytes.into_inner();
        let u = Update {
            status: Mutex::new(Status::Available { version: "v1.9".into(), url: "x".into() }),
            uploading: AtomicBool::new(false),
            zip: Mutex::new(None),
            notes: Mutex::new(Notes::default()),
            baseos: Mutex::new(None),
            baseos_job: Mutex::new(BaseJob::Idle),
            baseos_seen: Mutex::new(None),
        };
        u.upload(r, bytes.len() as u64, &mut &bytes[..]).unwrap();
        let j = u.json(r);
        assert!(j.contains("\"state\":\"available\"") && j.contains("\"version\":\"v1.9\""), "{j}");
        assert!(j.contains("\"zip\":{\"version\":\"v1.2\"}"), "{j}");
        // A zip that is not ours is reported beside it, and the offer still stands.
        assert!(u.upload(r, 5, &mut &b"hello"[..]).is_err());
        let j = u.json(r);
        assert!(j.contains("\"state\":\"available\"") && j.contains("\"zip\":{\"error\":"), "{j}");
    }
}
