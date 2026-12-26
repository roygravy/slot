//! The screen at the running game's own rate: 50 Hz for a PAL game, 59.73 for a GBA one. The
//! emulator runs one game frame per screen frame, so on a 60 Hz screen a PAL game ran a fifth
//! too fast. Needs BaseOS 1.6 or newer (`/sys/kernel/baseos_panel`); without it nothing changes.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

pub const PANEL_DIR: &str = "/sys/kernel/baseos_panel";

/// How often the rate is looked at while a game has its own: BaseOS puts the stock rate back
/// around a deep sleep, and refuses a change while the screen is off.
const CHECK: Duration = Duration::from_secs(1);

/// In mHz: closer than this is the same rate.
const SAME: u32 = 20;

#[derive(Default)]
struct State {
    /// The rate asked for in mHz, 0 for the stock one.
    want: u32,
    /// The screen's new rate in mHz, not yet picked up by the main loop.
    changed: Option<u32>,
    stop: bool,
}

/// The writes wait for the screen to reach its first line, a frame or more: on a thread of
/// their own, so no picture is late for it.
pub struct PanelRate {
    range: (u32, u32),
    asked: u32,
    shared: Arc<(Mutex<State>, Condvar)>,
    worker: Option<JoinHandle<()>>,
}

impl PanelRate {
    /// None when this BaseOS cannot set the rate.
    pub fn open(dir: &Path) -> Option<Self> {
        let panel = Panel { dir: dir.to_path_buf() };
        let range = (panel.read("safe_min_mhz")?, panel.read("safe_max_mhz")?);
        let now = panel.read("refresh_mhz")?;
        eprintln!("slot: panel rate: {now} mHz, {} to {} allowed", range.0, range.1);
        let shared = Arc::new((Mutex::new(State::default()), Condvar::new()));
        let theirs = shared.clone();
        let worker = std::thread::Builder::new()
            .name("slot-panel-rate".into())
            .spawn(move || work(&panel, &theirs))
            .ok()?;
        Some(PanelRate {
            range,
            asked: 0,
            shared,
            worker: Some(worker),
        })
    }

    /// The rate the running game needs, in mHz; 0 with no game. One outside what BaseOS calls
    /// safe leaves the screen at its stock rate.
    pub fn want(&mut self, mhz: u32) {
        let mhz = if (self.range.0..=self.range.1).contains(&mhz) { mhz } else { 0 };
        if mhz == self.asked {
            return;
        }
        self.asked = mhz;
        self.shared.0.lock().unwrap_or_else(|e| e.into_inner()).want = mhz;
        self.shared.1.notify_all();
    }

    /// The time of one screen frame, once after each change.
    pub fn changed(&self) -> Option<Duration> {
        let mhz = self.shared.0.lock().unwrap_or_else(|e| e.into_inner()).changed.take()?;
        Some(Duration::from_secs_f64(1000.0 / f64::from(mhz)))
    }
}

impl Drop for PanelRate {
    /// Leaves the screen at its stock rate.
    fn drop(&mut self) {
        {
            let mut s = self.shared.0.lock().unwrap_or_else(|e| e.into_inner());
            s.want = 0;
            s.stop = true;
        }
        self.shared.1.notify_all();
        if let Some(w) = self.worker.take() {
            let _ = w.join();
        }
    }
}

struct Panel {
    dir: PathBuf,
}

impl Panel {
    fn read(&self, name: &str) -> Option<u32> {
        let mhz = std::fs::read_to_string(self.dir.join(name)).ok()?.trim().parse().ok()?;
        (mhz > 0).then_some(mhz)
    }

    fn set(&self, mhz: u32) -> std::io::Result<()> {
        match mhz {
            0 => std::fs::write(self.dir.join("reset"), "1\n"),
            mhz => std::fs::write(self.dir.join("refresh_mhz"), format!("{mhz}\n")),
        }
    }
}

fn work(panel: &Panel, shared: &(Mutex<State>, Condvar)) {
    // What was last set, and what the screen then said it runs at.
    let (mut set, mut runs) = (0u32, 0u32);
    // The rate BaseOS last refused: tried again once a second, told in the log once.
    let mut refused = None;
    loop {
        let (want, stop) = {
            let mut s = shared.0.lock().unwrap_or_else(|e| e.into_inner());
            if s.want == set && !s.stop {
                s = if set == 0 {
                    shared.1.wait(s).unwrap_or_else(|e| e.into_inner())
                } else {
                    shared.1.wait_timeout(s, CHECK).unwrap_or_else(|e| e.into_inner()).0
                };
            } else if refused == Some(s.want) && !s.stop {
                s = shared.1.wait_timeout(s, CHECK).unwrap_or_else(|e| e.into_inner()).0;
            }
            (s.want, s.stop)
        };
        let lost = set != 0 && panel.read("refresh_mhz").is_some_and(|now| now.abs_diff(runs) > SAME);
        if want != set || lost {
            match panel.set(want) {
                Ok(()) => {
                    refused = None;
                    set = want;
                    if let Some(now) = panel.read("refresh_mhz") {
                        runs = now;
                        eprintln!("slot: panel rate: {now} mHz ({})", if want == 0 { "stock" } else { "the game's" });
                        shared.0.lock().unwrap_or_else(|e| e.into_inner()).changed = Some(now);
                    }
                }
                Err(e) => {
                    if refused != Some(want) {
                        eprintln!("slot: panel rate: {want} mHz: {e}");
                    }
                    refused = Some(want);
                }
            }
        }
        if stop {
            return;
        }
    }
}
