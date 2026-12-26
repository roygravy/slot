//! The open game's manual pages for the manual's Instructions (Roy 19-nov): fetched one
//! spread at a time on a worker of its own, kept on the card, the next spread one ahead.
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use slot_store::{Cart, Platform};

/// A connection failed while fetching the manual (Instructions says so when it is pressed).
static NET_FAILED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub(crate) fn net_failed() -> bool {
    NET_FAILED.load(std::sync::atomic::Ordering::Relaxed)
}

pub(crate) enum Landed {
    /// The pdf page, how many pages the manual has, and its file.
    Page(usize, usize, PathBuf),
    /// A page that could not be had (no Wi-Fi, no such page).
    Failed(usize),
}

pub(crate) struct ManualFetch {
    ask: Sender<Vec<usize>>,
    ready: Receiver<Landed>,
}

/// What one page of a manual may take: SNES pages stand upright, two to a spread; the
/// PlayStation's are square.
pub fn fit(root: &std::path::Path, cart: &Cart) -> (u32, u32) {
    let (w, h) = (slot_ui::MANUAL_FIT_W, slot_ui::MANUAL_FIT_H);
    match cart.platform {
        Platform::Snes | Platform::Md => (w / 2, h),
        // The PlayStation's pages are square (Roy 28-nov).
        Platform::Psx => (w.min(h), h),
        // A handheld manual that is square (some Game Boy ones) gets the PlayStation's paper.
        _ if slot_labels::manual_square(root, cart) => (w.min(h), h),
        _ => (w, h),
    }
}

impl ManualFetch {
    pub fn spawn(root: PathBuf, cart: Cart, online: bool) -> Self {
        NET_FAILED.store(false, std::sync::atomic::Ordering::Relaxed);
        let (ask, wanted) = mpsc::channel::<Vec<usize>>();
        let (out, ready) = mpsc::channel();
        if let Err(e) = thread::Builder::new().name("slot-manual".into()).spawn(move || {
            let mut downloader = slot_labels::Downloader::default();
            let mut next: Option<Vec<usize>> = None;
            loop {
                let mut pages = match next.take() {
                    Some(p) => p,
                    None => match wanted.recv() {
                        Ok(p) => p,
                        Err(_) => break,
                    },
                };
                // Only the latest ask matters: the reader has turned on.
                while let Ok(newer) = wanted.try_recv() {
                    pages = newer;
                }
                crate::label_cache::yield_to_play();
                let mut got = Vec::new();
                // Offline only what is on the card can come; the rest fails on its own, not
                // taking the cached pages with it.
                if !online {
                    let (have, miss): (Vec<usize>, Vec<usize>) = pages.iter().partition(|n| slot_labels::manual_page_path(&root, &cart, **n).is_file());
                    for n in miss {
                        let _ = out.send(Landed::Failed(n));
                    }
                    pages = have;
                }
                // A shaky connection fails now and then (Roy 21-nov: many pages "not available"):
                // what did not come is asked again twice before it counts as missing.
                let mut tries = 0;
                let result = loop {
                    let left: Vec<usize> = pages.iter().copied().filter(|n| !got.contains(n)).collect();
                    let r = if left.is_empty() {
                        Ok(0)
                    } else if online || left.iter().all(|n| slot_labels::manual_page_path(&root, &cart, *n).is_file()) {
                        downloader.manual_pages(&root, &cart, &left, fit(&root, &cart), |n, count, path| {
                        got.push(n);
                        let _ = out.send(Landed::Page(n, count, path));
                        // A newer ask (the reader turned on): what it wants goes first.
                        match wanted.try_recv() {
                            Ok(newer) => {
                                next = Some(newer);
                                false
                            }
                            Err(_) => true,
                        }
                    })
                    } else {
                        Err(slot_labels::Error::Unavailable("offline".into()))
                    };
                    tries += 1;
                    match r {
                        Err(slot_labels::Error::Unavailable(_)) => break r,
                        Err(_) if tries < 3 && next.is_none() => {
                            std::thread::sleep(std::time::Duration::from_millis(600 * tries));
                        }
                        _ => break r,
                    }
                };
                // past the manual's end: no such page
                if let Ok(count) = result {
                    if next.is_none() && count > 0 {
                        for &n in pages.iter().filter(|n| **n >= count && !got.contains(n)) {
                            let _ = out.send(Landed::Failed(n));
                        }
                    }
                }
                if let Err(e) = result {
                    // anything but "this game has none" is the connection
                    if !matches!(&e, slot_labels::Error::Unavailable(m) if m.contains("no manual")) {
                        NET_FAILED.store(true, std::sync::atomic::Ordering::Relaxed);
                    }
                    eprintln!("slot: manual: {}: {e}", cart.stem);
                    for n in pages.into_iter().filter(|n| !got.contains(n)) {
                        let _ = out.send(Landed::Failed(n));
                    }
                }
            }
        }) {
            eprintln!("slot: manual: worker failed to start: {e}");
        }
        Self { ask, ready }
    }

    pub fn ask(&self, pages: Vec<usize>) {
        let _ = self.ask.send(pages);
    }

    pub fn take(&self) -> Option<Landed> {
        self.ready.try_recv().ok()
    }
}

/// How many pages are kept ahead on the card when a game starts online: the cover, its inside
/// and the first spreads, so Instructions opens and turns without waiting for the network.
const PRELOAD_PAGES: usize = 400;

/// Fetches the first pages of the game's manual to the card in the background, at the lowest
/// priority. Silent: a failure is left for Instructions to meet when it is opened.
pub(crate) fn preload(root: PathBuf, cart: Cart) -> std::sync::Arc<std::sync::atomic::AtomicBool> {
    let running = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
    let flag = running.clone();
    let spawned = thread::Builder::new().name("slot-manual-pre".into()).spawn(move || {
        crate::label_cache::yield_to_play();
        let pages: Vec<usize> = (0..PRELOAD_PAGES).collect();
        let mut downloader = slot_labels::Downloader::default();
        if let Err(e) = downloader.manual_pages(&root, &cart, &pages, fit(&root, &cart), |_, _, _| true) {
            if !matches!(&e, slot_labels::Error::Unavailable(m) if m.contains("no manual")) {
                NET_FAILED.store(true, std::sync::atomic::Ordering::Relaxed);
            }
            eprintln!("slot: manual preload: {}: {e}", cart.stem);
        }
        flag.store(false, std::sync::atomic::Ordering::Relaxed);
    });
    if spawned.is_err() {
        running.store(false, std::sync::atomic::Ordering::Relaxed);
    }
    running
}
