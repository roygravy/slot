//! The open game's manual cover (Roy 19-nov): looked for once when a game goes into the slot,
//! on a worker of its own, and kept in System/Cache/Manual on the card; found there again
//! without Wi-Fi. The real manual's cover where one is kept, else one made from the game's
//! logo; the SNES one wears the label chosen for the cart.
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::Arc;
use std::thread;

use slot_store::{Cart, Platform};

/// The page's size: the manual under the status bar.
pub const SIZE: (u32, u32) = (612, 428);

const BAND_GB: &[u8] = include_bytes!("../../../assets/manual_band_gb.png");
const BAND_GBC: &[u8] = include_bytes!("../../../assets/manual_band_gbc_alu.png");
const BAND_GBA: &[u8] = include_bytes!("../../../assets/manual_band_gba.png");
const TEXT: &[u8] = include_bytes!("../../../assets/manual_instruction.png");

pub(crate) struct CoverFetch {
    ready: Receiver<PathBuf>,
    done: Arc<AtomicBool>,
}

impl CoverFetch {
    pub fn spawn(root: PathBuf, cart: Cart, online: bool) -> Self {
        let (out, ready) = mpsc::sync_channel(1);
        let done = Arc::new(AtomicBool::new(false));
        let finished = done.clone();
        if let Err(e) = thread::Builder::new().name("slot-manual".into()).spawn(move || {
            let _end = Finish(finished);
            crate::label_cache::yield_to_play();
            let target = slot_labels::manual_path(&root, &cart);
            if target.is_file() {
                let _ = out.send(target);
                // A cover kept from before the Instructions: the manual's page count still
                // wants looking up, once.
                if online && slot_labels::manual_count(&root, &cart).is_none() {
                    let mut d = slot_labels::Downloader::default();
                    let _ = d.manual_pages(&root, &cart, &[], crate::manual_fetch::fit(&root, &cart), |_, _, _| true);
                }
                return;
            }
            if !online {
                return;
            }
            // SNES (Roy 21-nov), and the Mega Drive like it: no cover of our own, the manual's scans only.
            if matches!(cart.platform, Platform::Snes | Platform::Md) {
                if slot_labels::manual_count(&root, &cart).is_none() {
                    let mut d = slot_labels::Downloader::default();
                    let _ = d.manual_pages(&root, &cart, &[], crate::manual_fetch::fit(&root, &cart), |_, _, _| true);
                }
                return;
            }
            let band: Option<&[u8]> = match cart.platform {
                Platform::Gb => Some(BAND_GB),
                Platform::Gbc => Some(BAND_GBC),
                Platform::Gba => Some(BAND_GBA),
                _ => None,
            };
            // The label the cart wears, for the SNES cover to match it.
            let chosen = cart.label.as_ref().and_then(|p| std::fs::read(p).ok());
            let chosen = chosen.as_deref().filter(|_| cart.platform == Platform::Snes);
            let mut downloader = slot_labels::Downloader::default();
            // The PlayStation's manual is square, and its cover is the scan as it is.
            let size = if cart.platform == Platform::Psx { (SIZE.1, SIZE.1) } else { SIZE };
            match downloader.make_cover(&root, &cart, band, TEXT, size, chosen) {
                Ok(path) => {
                    let _ = out.send(path);
                    if slot_labels::manual_count(&root, &cart).is_none() {
                        let _ = downloader.manual_pages(&root, &cart, &[], crate::manual_fetch::fit(&root, &cart), |_, _, _| true);
                    }
                }
                Err(e) => eprintln!("slot: manual: {}: {e}", cart.stem),
            }
        }) {
            eprintln!("slot: manual: worker failed to start: {e}");
        }
        Self { ready, done }
    }

    /// The worker is still looking for the cover and the manual.
    pub fn working(&self) -> bool {
        !self.done.load(Ordering::Relaxed)
    }

    pub fn take(&self) -> Option<PathBuf> {
        self.ready.try_recv().ok()
    }
}

/// Marks the worker done however it leaves.
struct Finish(Arc<AtomicBool>);

impl Drop for Finish {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}
