//! The achievements manual's cover and page art (Roy 26-nov): the game's clear logo and
//! picture from LaunchBox, looked for once when a game goes into the slot, on a worker of its
//! own, and kept in System/Cache/Achievements; found there again without Wi-Fi. Only with a
//! RetroAchievements login (or the simulator's stand-in set).
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::thread;

use slot_store::Cart;

const BASE: &[u8] = include_bytes!("../../../assets/ra_cover.png");
const TEXT: &[u8] = include_bytes!("../../../assets/ra_cover_text.png");
/// The cover's spine band, left of the picture.
const BAND: u32 = 82;
/// The paper of a page, where the art lies under it.
pub const PAGE: (u32, u32) = (612, 456);

pub(crate) struct RaArt {
    ready: Receiver<(Option<PathBuf>, Option<PathBuf>)>,
}

impl RaArt {
    pub fn spawn(root: PathBuf, cart: Cart, online: bool) -> Option<Self> {
        if crate::ra::read_login(&root).is_none() && std::env::var_os("SLOT_FAKE_RA").is_none() {
            return None;
        }
        let (out, ready) = mpsc::sync_channel(1);
        let started = thread::Builder::new().name("slot-ra-art".into()).spawn(move || {
            crate::label_cache::yield_to_play();
            let (cover, page) = slot_labels::achievement_paths(&root, &cart);
            if cover.is_file() || slot_labels::fresh_none(&cover.with_extension("none")) {
                let _ = out.send((cover.is_file().then_some(cover), page.is_file().then_some(page)));
                return;
            }
            if !online {
                return;
            }
            let mut d = slot_labels::Downloader::default();
            match d.achievement_art(&root, &cart, BASE, BAND, TEXT, PAGE) {
                Ok(found) => {
                    let _ = out.send(found);
                }
                Err(e) => eprintln!("slot: achievements art: {}: {e}", cart.stem),
            }
        });
        if let Err(e) = started {
            eprintln!("slot: achievements art: worker failed to start: {e}");
        }
        Some(Self { ready })
    }

    pub fn take(&self) -> Option<(Option<PathBuf>, Option<PathBuf>)> {
        self.ready.try_recv().ok()
    }
}
