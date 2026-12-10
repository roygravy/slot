use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Instant;

use slot_input::Millis;

pub const PREFETCH_REST_MS: Millis = 500;

const CHUNK: usize = 1 << 20;

/// A cartridge is read through in full up to this size; more is the start of a disc image, whose
/// player (CHD, PBP) reads what it needs itself. Reading hundreds of MB filled the page cache and
/// kept the card busy (Roy's log: PS at 4-39 fps with the core at 14-21 ms).
const MAX_BYTES: u64 = 32 << 20;
const MAX_DISC_BYTES: u64 = 4 << 20;

#[derive(Default)]
pub struct Prefetch {
    resting: Option<(PathBuf, Millis)>,
    read: Option<PathBuf>,
    turn: Arc<AtomicU64>,
    worker: Option<JoinHandle<u64>>,
}

impl Prefetch {
    pub fn browse(&mut self, rom: Option<&Path>, now: Millis) {
        let Some(rom) = rom else {
            self.resting = None;
            self.read = None;
            self.turn.fetch_add(1, Ordering::Relaxed);
            return;
        };
        let since = match &self.resting {
            Some((at, since)) if at == rom => *since,
            _ => {
                self.resting = Some((rom.to_path_buf(), now));
                self.read = None;
                self.turn.fetch_add(1, Ordering::Relaxed);
                return;
            }
        };
        if now.saturating_sub(since) < PREFETCH_REST_MS || self.read.as_deref() == Some(rom) {
            return;
        }
        self.read = Some(rom.to_path_buf());
        let turn = self.turn.clone();
        let mine = turn.fetch_add(1, Ordering::Relaxed) + 1;
        let path = rom.to_path_buf();
        self.worker = std::thread::Builder::new()
            .name("slot-prefetch".into())
            .spawn(move || read_through(&path, &turn, mine))
            .ok();
    }

    pub fn reading(&self) -> Option<&Path> {
        self.read.as_deref()
    }

    pub fn wait(&mut self) -> Option<u64> {
        self.worker.take().and_then(|w| w.join().ok())
    }
}

fn read_through(path: &Path, turn: &AtomicU64, mine: u64) -> u64 {
    let start = Instant::now();
    let Ok(mut file) = std::fs::File::open(path) else {
        return 0;
    };
    let mut buf = vec![0u8; CHUNK];
    let mut total = 0u64;
    let disc = path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
        ["chd", "pbp", "cue", "bin", "iso", "img", "m3u"]
            .iter()
            .any(|d| e.eq_ignore_ascii_case(d))
    });
    let cap = if disc { MAX_DISC_BYTES } else { MAX_BYTES };
    while total < cap && turn.load(Ordering::Relaxed) == mine {
        match file.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => total += n as u64,
        }
    }
    eprintln!(
        "slot: prefetch: {} bytes of {} in {:.1} ms",
        total,
        path.display(),
        start.elapsed().as_secs_f64() * 1e3
    );
    total
}
