//! Cheat files fetched for the carts that have none, with Home Wi-Fi on, on a worker of their
//! own. Each platform's list of the database's files is kept on the card for a week; a cart
//! the list holds nothing for is noted, so it is not asked after again until the list is new.
use std::collections::hash_map::Entry;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, SystemTime};

use slot_labels::cheats::{is_stand_in, matches, Cheats};
use slot_labels::Error;
use slot_store::{Cart, Platform};

const CACHE: &str = "System/Cache/Cheats";
const INDEX_DAYS: u64 = 7;
const RETRY: Duration = Duration::from_secs(30);
const PACE: Duration = Duration::from_millis(500);
/// Network failures in a row before the worker gives up until the next boot.
const TRIES: u8 = 5;

/// A connection failed while looking for cheats (the Cheats row says so when it is pressed).
static NET_FAILED: AtomicBool = AtomicBool::new(false);

pub(crate) fn net_failed() -> bool {
    NET_FAILED.load(Ordering::Relaxed)
}

pub(crate) struct CheatFetch {
    // Dropping it wakes and ends the worker; a transfer in flight ends at its timeout.
    _stop: Sender<()>,
    /// The worker is fetching (not waiting out a failed connection, not finished).
    working: Arc<AtomicBool>,
}

impl CheatFetch {
    pub fn spawn(root: PathBuf, carts: Vec<Cart>) -> Self {
        // The Super Game Boy is no game of its own: nothing to cheat in.
        let carts: Vec<Cart> = carts.into_iter().filter(|c| !c.is_sgb()).collect();
        NET_FAILED.store(false, Ordering::Relaxed);
        let (stop, stopped) = mpsc::channel();
        let working = Arc::new(AtomicBool::new(true));
        let flag = working.clone();
        if let Err(e) = thread::Builder::new()
            .name("slot-cheats".into())
            .spawn(move || {
                crate::label_cache::yield_to_play();
                run(&root, carts, &stopped, &Cheats::default(), &flag);
                flag.store(false, Ordering::Relaxed);
            })
        {
            eprintln!("slot: cheats: worker failed to start: {e}");
            working.store(false, Ordering::Relaxed);
        }
        Self { _stop: stop, working }
    }

    pub fn working(&self) -> bool {
        self.working.load(Ordering::Relaxed)
    }
}

trait Source {
    fn index(&self, platform: Platform) -> Result<Vec<String>, Error>;
    fn file(&self, platform: Platform, name: &str) -> Result<Vec<u8>, Error>;
}

impl Source for Cheats {
    fn index(&self, platform: Platform) -> Result<Vec<String>, Error> {
        Cheats::index(self, platform)
    }
    fn file(&self, platform: Platform, name: &str) -> Result<Vec<u8>, Error> {
        Cheats::file(self, platform, name)
    }
}

fn index_path(root: &Path, platform: Platform) -> PathBuf {
    root.join(CACHE)
        .join(format!("{}.txt", platform.dir_name()))
}

fn checked_path(root: &Path, platform: Platform) -> PathBuf {
    root.join(CACHE)
        .join(format!("{}-checked.txt", platform.dir_name()))
}

/// The list kept on the card while it is under a week old. A clock that reads earlier than
/// the list was written (never set, or reset) keeps it too.
fn kept_index(root: &Path, platform: Platform) -> Option<Vec<String>> {
    let path = index_path(root, platform);
    let age = std::fs::metadata(&path).ok()?.modified().ok()?;
    let old = SystemTime::now()
        .duration_since(age)
        .is_ok_and(|d| d > Duration::from_secs(INDEX_DAYS * 24 * 3600));
    if old {
        return None;
    }
    let text = std::fs::read_to_string(path).ok()?;
    Some(text.lines().map(str::to_string).collect())
}

fn now_secs() -> u64 {
    SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// The games noted as having no cheats: "name<TAB>seconds". A note older than a week (or one
/// without a date) no longer counts, so the game is looked for again.
fn noted(root: &Path, platform: Platform) -> Vec<(String, u64)> {
    std::fs::read_to_string(checked_path(root, platform))
        .map(|t| {
            t.lines()
                .map(|l| match l.split_once('\t') {
                    Some((n, s)) => (n.to_string(), s.parse().unwrap_or(0)),
                    None => (l.to_string(), 0),
                })
                .collect()
        })
        .unwrap_or_default()
}

fn checked(root: &Path, platform: Platform) -> Vec<String> {
    let now = now_secs();
    noted(root, platform)
        .into_iter()
        .filter(|(_, t)| *t <= now && now - *t < INDEX_DAYS * 24 * 3600 || *t > now)
        .map(|(n, _)| n)
        .collect()
}

fn note_checked(root: &Path, platform: Platform, stem: &str) {
    let now = now_secs();
    let mut list: Vec<(String, u64)> = noted(root, platform)
        .into_iter()
        .filter(|(n, t)| n != stem && (*t > now || now - *t < INDEX_DAYS * 24 * 3600))
        .collect();
    list.push((stem.to_string(), now));
    let text: String = list.iter().map(|(n, t)| format!("{n}\t{t}\n")).collect();
    let _ = slot_store::atomic_write(&checked_path(root, platform), text.as_bytes());
}

/// The platforms a cart's cheats may be filed under: its own first, then the other Game Boy,
/// as the database files a dual-mode game under one of them.
fn shelves(platform: Platform) -> &'static [Platform] {
    match platform {
        Platform::Gb => &[Platform::Gb, Platform::Gbc],
        Platform::Gbc => &[Platform::Gbc, Platform::Gb],
        Platform::Gba => &[Platform::Gba],
        Platform::Nes => &[Platform::Nes],
        Platform::Snes => &[Platform::Snes],
        Platform::Psx => &[Platform::Psx],
        Platform::Md => &[Platform::Md],
    }
}

/// Waits out a pause; false when the worker is told to stop meanwhile.
fn wait(stop: &Receiver<()>, d: Duration) -> bool {
    stop.recv_timeout(d) == Err(mpsc::RecvTimeoutError::Timeout)
}

/// Waits out a failed connection: no spinner meanwhile.
fn rest(stop: &Receiver<()>, d: Duration, working: &AtomicBool) -> bool {
    working.store(false, Ordering::Relaxed);
    let go = wait(stop, d);
    working.store(true, Ordering::Relaxed);
    go
}

fn run(root: &Path, carts: Vec<Cart>, stop: &Receiver<()>, source: &dyn Source, working: &AtomicBool) {
    let _ = std::fs::create_dir_all(root.join(CACHE));
    let mut indexes: HashMap<Platform, Vec<String>> = HashMap::new();
    let mut failures = 0u8;
    // Platforms whose list could not be had: their carts are not noted as having no cheats.
    let mut unlisted: Vec<Platform> = Vec::new();
    let mut done: Vec<(Platform, String)> = Vec::new();
    for cart in carts {
        // A game on two shelves (its own and Recents or Favorites) is asked after once.
        if done.contains(&(cart.platform, cart.stem.clone())) {
            continue;
        }
        if crate::cheats::has_files(root, cart.platform, &cart.stem)
            || checked(root, cart.platform).contains(&cart.stem)
        {
            continue;
        }
        let mut found = Vec::new();
        let mut offline = false;
        for &shelf in shelves(cart.platform) {
            if let Entry::Vacant(slot) = indexes.entry(shelf) {
                let index = match kept_index(root, shelf) {
                    Some(index) => index,
                    None => loop {
                        match source.index(shelf) {
                            Ok(index) => {
                                let _ = slot_store::atomic_write(
                                    &index_path(root, shelf),
                                    (index.join("\n") + "\n").as_bytes(),
                                );
                                failures = 0;
                                // A new list may hold what the old one did not.
                                let _ = std::fs::remove_file(checked_path(root, shelf));
                                break index;
                            }
                            Err(Error::Network(e)) => {
                                NET_FAILED.store(true, Ordering::Relaxed);
                                failures += 1;
                                eprintln!("slot: cheats: {e}");
                                if failures >= TRIES || !rest(stop, RETRY * failures as u32, working) {
                                    return;
                                }
                            }
                            Err(e) => {
                                eprintln!("slot: cheats: {}: {e}", shelf.dir_name());
                                unlisted.push(shelf);
                                break Vec::new();
                            }
                        }
                    },
                };
                slot.insert(index);
            }
            let names = matches(&indexes[&shelf], &cart.stem);
            if !names.is_empty() {
                found = names.into_iter().map(|n| (shelf, n)).collect();
                break;
            }
        }
        if found.is_empty() {
            if shelves(cart.platform).iter().any(|s| unlisted.contains(s)) {
                continue;
            }
            note_checked(root, cart.platform, &cart.stem);
            done.push((cart.platform, cart.stem));
            continue;
        }
        let dir = root.join("Cheats").join(cart.platform.dir_name());
        let _ = std::fs::create_dir_all(&dir);
        for (shelf, name) in found {
            let target = if is_stand_in(&name, &cart.stem) { dir.join(format!("{}.cht", cart.stem)) } else { dir.join(&name) };
            if target.exists() {
                continue;
            }
            match source.file(shelf, &name) {
                Ok(bytes) => {
                    if let Err(e) = slot_store::atomic_write(&target, &bytes) {
                        eprintln!("slot: cheats: {}: {e}", target.display());
                    }
                }
                Err(Error::Network(e)) => {
                    NET_FAILED.store(true, Ordering::Relaxed);
                    eprintln!("slot: cheats: {name}: {e}");
                    offline = true;
                    break;
                }
                Err(e) => eprintln!("slot: cheats: {name}: {e}"),
            }
            if !wait(stop, PACE) {
                return;
            }
        }
        if offline {
            failures += 1;
            if failures >= TRIES || !rest(stop, RETRY * failures as u32, working) {
                return;
            }
        } else {
            failures = 0;
        }
        done.push((cart.platform, cart.stem));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct Fake {
        index: Vec<String>,
        asked: RefCell<Vec<String>>,
        offline: bool,
        unlisted: bool,
    }

    impl Source for Fake {
        fn index(&self, _: Platform) -> Result<Vec<String>, Error> {
            self.asked.borrow_mut().push("index".into());
            if self.offline {
                return Err(Error::Network("offline".into()));
            }
            if self.unlisted {
                return Err(Error::Unavailable("no list".into()));
            }
            Ok(self.index.clone())
        }
        fn file(&self, _: Platform, name: &str) -> Result<Vec<u8>, Error> {
            self.asked.borrow_mut().push(name.into());
            Ok(b"cheats = 1\ncheat0_desc = \"Max money\"\ncheat0_code = \"x\"\n".to_vec())
        }
    }

    fn cart(root: &Path, platform: Platform, stem: &str) -> Cart {
        Cart {
            platform,
            stem: stem.into(),
            rom: root.join(format!("{stem}.gba")),
            label: None,
            title: String::new(),
            code: String::new(),
            shell: None,
            marker: None,
        }
    }

    #[test]
    fn a_new_cart_gets_its_files_once_and_a_cart_with_none_is_not_asked_again() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let fake = Fake {
            index: vec![
                "Game (USA) (Code Breaker).cht".into(),
                "Other (USA).cht".into(),
            ],
            asked: RefCell::default(),
            offline: false,
            unlisted: false,
        };
        let carts = vec![
            cart(root, Platform::Gba, "Game (USA)"),
            cart(root, Platform::Gba, "Game (USA)"),
            cart(root, Platform::Gba, "Homebrew"),
        ];
        let (_stop, stopped) = mpsc::channel();
        run(root, carts.clone(), &stopped, &fake, &AtomicBool::new(true));
        assert_eq!(
            *fake.asked.borrow(),
            ["index", "Game (USA) (Code Breaker).cht"]
        );
        assert!(crate::cheats::has_files(root, Platform::Gba, "Game (USA)"));
        assert!(!crate::cheats::load(root, Platform::Gba, "Game (USA)").is_empty());

        fake.asked.borrow_mut().clear();
        run(root, carts, &stopped, &fake, &AtomicBool::new(true));
        assert!(
            fake.asked.borrow().is_empty(),
            "nothing new to ask: {:?}",
            fake.asked.borrow()
        );
    }

    #[test]
    fn a_worker_told_to_stop_does_not_try_again() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let fake = Fake {
            index: Vec::new(),
            asked: RefCell::default(),
            offline: true,
            unlisted: false,
        };
        let (stop, stopped) = mpsc::channel();
        // A stop already sent ends the waits between tries at once.
        drop(stop);
        run(
            root,
            vec![cart(root, Platform::Gba, "Game")],
            &stopped,
            &fake,
            &AtomicBool::new(true),
        );
        assert_eq!(fake.asked.borrow().len(), 1);
    }

    #[test]
    fn a_list_that_could_not_be_had_marks_no_cart_as_without_cheats() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let fake = Fake {
            index: Vec::new(),
            asked: RefCell::default(),
            offline: false,
            unlisted: true,
        };
        let (_stop, stopped) = mpsc::channel();
        run(
            root,
            vec![cart(root, Platform::Gba, "Game")],
            &stopped,
            &fake,
            &AtomicBool::new(true),
        );
        assert!(checked(root, Platform::Gba).is_empty());
    }
}
