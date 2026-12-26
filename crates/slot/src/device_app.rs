use std::path::PathBuf;
use std::time::{Duration, Instant};

use slot::frontend::Frontend;
use slot::input::DeviceInput;
use slot::panel_rate::{PanelRate, PANEL_DIR};
use slot::panel_turn::{panel_turn, PanelTurn};
use slot_gfx::{Compositor, FbdevSurface, Surface};
use slot_power::{trace_first_frame, DevicePlatform};

const CARD: &str = "/mnt/sdcard";

const MIN_FRAME: Duration = Duration::from_millis(12);

const STEP_TIMEOUT: Duration = Duration::from_millis(12);
/// How often the light sleep looks at the buttons and its timers, the screen off.
const DOZE_POLL: Duration = Duration::from_millis(50);

const MARGIN: Duration = Duration::from_micros(1500);

const AHEAD_AFTER: u32 = 60;

const LOG_SYNC: Duration = Duration::from_secs(1);

struct Pacer {
    last_return: Option<Instant>,
    period: Duration,
    work: Duration,
    works: [Duration; WORK_WINDOW],
    next: usize,
}

const WORK_WINDOW: usize = 32;

impl Pacer {
    fn new() -> Self {
        Pacer {
            last_return: None,
            period: Duration::from_micros(16_760),
            work: Duration::from_millis(4),
            works: [Duration::from_millis(4); WORK_WINDOW],
            next: 0,
        }
    }

    fn wait(&self) {
        let Some(last) = self.last_return else {
            return;
        };
        let delay = self.period.saturating_sub(self.work + MARGIN);
        if let Some(left) = (last + delay).checked_duration_since(Instant::now()) {
            std::thread::sleep(left);
        }
    }

    fn swapped(&mut self, work: Duration, blocked: bool) -> bool {
        let now = Instant::now();
        let mut missed = false;
        if let Some(last) = self.last_return {
            let seen = now - last;
            missed = seen > self.period.mul_f64(1.5);
            if blocked && seen > Duration::from_millis(12) && seen < Duration::from_millis(22) {
                self.period = self.period.mul_f64(0.95) + seen.mul_f64(0.05);
            }
        }
        self.works[self.next] = work;
        self.next = (self.next + 1) % WORK_WINDOW;
        self.work = self.works.iter().copied().max().unwrap_or(work);
        self.last_return = Some(now);
        missed
    }
}

pub fn run() {
    slot::boot_time::mark("start");
    let _ = std::thread::Builder::new()
        .name("slot-fonts".into())
        .spawn(slot_ui::warm_fonts);
    let audio = std::thread::Builder::new()
        .name("slot-audio-open".into())
        .spawn(slot::audio::opened_sink);
    let root = std::env::var_os("SLOT_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(CARD));
    let mut surface = match FbdevSurface::new() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("slot: {e}");
            return;
        }
    };
    slot::boot_time::mark("surface");
    let mut compositor = match Compositor::new(&surface) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("slot: {e}");
            return;
        }
    };
    slot::boot_time::mark("compositor");
    let panel = surface.window_size();
    let env = |key| std::env::var(key).ok();
    let turn = panel_turn(
        panel,
        env("BASEOS_PANEL_ROTATION_CCW").as_deref(),
        env("SLOT_ROTATE").as_deref(),
    );
    let turned = turn != PanelTurn::None;
    let window = if turned { (panel.1, panel.0) } else { panel };
    eprintln!(
        "slot: baseos target {}, model {}, rotation ccw {}",
        env("BASEOS_TARGET").unwrap_or_default(),
        env("BASEOS_MODEL").unwrap_or_default(),
        env("BASEOS_PANEL_ROTATION_CCW").unwrap_or_default()
    );
    eprintln!(
        "slot: panel {}x{}, canvas {}x{}, turn {turn:?}",
        panel.0, panel.1, window.0, window.1
    );
    if turned {
        if let Err(e) = compositor.set_panel_turn(panel, turn == PanelTurn::Ccw) {
            eprintln!("slot: {e}");
            return;
        }
    }
    let platform = DevicePlatform::new(root.clone());
    eprintln!("slot: {}", platform.report());
    eprintln!("slot: {}", bluetooth_report());
    eprintln!("slot: {}", display_report());
    platform.trace_boot();
    slot::boot_time::mark("platform");
    let sink = match audio.map(|h| h.join()) {
        Ok(Ok(sink)) => sink,
        _ => slot::audio::opened_sink(),
    };
    slot::boot_time::mark("audio");
    let mut frontend = Frontend::boot_with(Box::new(platform), sink);
    slot::boot_time::mark("frontend");
    frontend.upload_boot_faces(&mut compositor);
    slot::boot_time::mark("faces");
    frontend.upload_bezel(&mut compositor, window);
    slot::boot_time::mark("bezel");
    let mut input = DeviceInput::open(&root);
    slot::boot_time::mark("input");
    let card = root.clone();
    let _ = std::thread::Builder::new()
        .name("slot-bootlogo".into())
        .spawn(move || {
            slot::bootlogo::refresh(&card);
            slot::root::sweep_temps(&card);
        });
    let _ = std::thread::Builder::new()
        .name("slot-logsync".into())
        .spawn(sync_log_writes);
    let mut drawn = false;
    let mut cpu = CpuClock::new();
    let mut gpu = GpuClock::new();
    let mut panel_rate = PanelRate::open(std::path::Path::new(PANEL_DIR));
    frontend.drive_emulator();
    // timing.on on the card: the log line also tells the texture upload and the wait for the GPU.
    let timing = std::path::Path::new(CARD).join("timing.on").exists();
    slot_gfx::TIMING.store(timing, std::sync::atomic::Ordering::Relaxed);
    // pt.cycle on the card: while a game runs, Pixel Transparency leaves out one part after
    // another, 30 s each, and the log tells the screen's fps for each (test aid).
    let pt_cycle = std::path::Path::new(CARD).join("pt.cycle").exists();
    let (mut pt_n, mut pt_since) = (0u32, Instant::now());
    let mut pacer = Pacer::new();
    let (mut frames, mut missed, mut early) = (0u32, 0u32, 0u32);
    // Where a screen frame goes while a game runs, for the log: advance, waiting for the core,
    // drawing, the swap (waits for the screen). Every 60 s.
    let mut spent = [Duration::ZERO; 4];
    let (mut ahead, mut late) = (false, 0u32);
    // The overlap is tried, not trusted: if the screen runs no faster in the 6 s after it went
    // on than in the 2 s before, it goes off again and stays off until the game closes (a GBA
    // game at 55 fps took the overlap and ran 39: swap 5 ms became 22).
    let (mut rate, mut win_n, mut win_since) = (60.0f64, 0u32, Instant::now());
    let (mut trial, mut banned): (Option<f64>, bool) = (None, false);
    let (mut shown, mut shown_since) = (0u32, Instant::now());
    // The same for a frame with no game open (shelf, manuals, menus), for the log every
    // 60 s: frames, advance, drawing, swap, and the slowest frame (drawing plus swap).
    let (mut menu_n, mut menu_since, mut menu_spent, mut menu_worst) = (0u32, Instant::now(), [Duration::ZERO; 3], Duration::ZERO);
    loop {
        // Just in time leaves the GPU no room once its effects take longer than drawing does
        // on the CPU (all effects on: swap 10 ms, a frame missed every other time, Roy's
        // log). With the core a frame ahead, drawing starts as soon as the last frame is up.
        if !ahead {
            pacer.wait();
        }
        let began = Instant::now();
        frontend.advance(&mut input);
        spent[0] += began.elapsed();
        if frontend.restarting() {
            frontend.restart();
        }
        if frontend.powering_off() {
            frontend.poweroff();
            return;
        }
        if slot::crash::stopping() {
            eprintln!("slot: told to stop, saving first");
            frontend.stop();
            return;
        }
        // The light sleep draws nothing: the screen is dark, and the downloads go on.
        if frontend.dozing() {
            cpu.game(false);
            gpu.game(false);
            if let Some(p) = &mut panel_rate {
                p.want(0);
            }
            std::thread::sleep(DOZE_POLL);
            continue;
        }
        cpu.game(frontend.game_open());
        gpu.game(frontend.game_open());
        if let Some(p) = &mut panel_rate {
            p.want(if frontend.game_open() { frontend.native_mhz() } else { 0 });
            if let Some(period) = p.changed() {
                pacer.period = period;
                frontend.set_present(period);
                // Screen frames counted at the old rate say nothing about the overlap.
                if trial.take().is_some() {
                    ahead = false;
                }
                late = 0;
                win_n = 0;
                win_since = Instant::now();
            }
        }
        let stepped = Instant::now();
        // The core a frame ahead once the screen keeps missing frames with the game open,
        // until the game closes: core and drawing then overlap instead of adding up.
        if !frontend.game_open() {
            ahead = false;
            late = 0;
            trial = None;
            banned = false;
            win_n = 0;
            win_since = Instant::now();
        }
        frontend.step_emulator(pacer.period, STEP_TIMEOUT, ahead);
        spent[1] += stepped.elapsed();
        let drew = Instant::now();
        frontend.render(&mut compositor, window);
        if timing && frontend.game_open() {
            slot_gfx::finish_timed();
        }
        spent[2] += drew.elapsed();
        let swap = Instant::now();
        let work = swap - began;
        if let Err(e) = surface.swap() {
            eprintln!("slot: {e}");
            frontend.stop();
            return;
        }
        let swap_took = swap.elapsed();
        spent[3] += swap_took;
        if pt_cycle && frontend.game_open() {
            pt_n += 1;
            let secs = pt_since.elapsed().as_secs_f64();
            if secs >= 30.0 {
                let mode = slot_gfx::PT_MODE.load(std::sync::atomic::Ordering::Relaxed);
                let names = ["all on", "no shadow", "shadow without soft blur", "Pixel Transparency off", "all on, no smooth copy"];
                eprintln!("slot: pt test: {} — screen {:.1} fps", names[mode as usize % 5], f64::from(pt_n) / secs);
                slot_gfx::PT_MODE.store((mode + 1) % 5, std::sync::atomic::Ordering::Relaxed);
                pt_n = 0;
                pt_since = Instant::now();
            }
        } else if pt_cycle {
            pt_n = 0;
            pt_since = Instant::now();
        }
        if frontend.game_open() {
            shown += 1;
            if shown % 30 == 0 {
                gpu.sample();
            }
            if shown_since.elapsed() >= Duration::from_secs(60) {
                let n = f64::from(shown);
                let ms = |d: Duration| d.as_secs_f64() * 1e3 / n;
                eprintln!(
                    "slot: screen: {:.1} fps, a frame: advance {:.1}, core wait {:.1}, draw {:.1}, swap {:.1} ms",
                    n / shown_since.elapsed().as_secs_f64(),
                    ms(spent[0]),
                    ms(spent[1]),
                    ms(spent[2]),
                    ms(spent[3])
                );
                eprintln!("slot: {}, ahead {ahead}", gpu.report());
                if timing {
                    let take = |a: &std::sync::atomic::AtomicU64| a.swap(0, std::sync::atomic::Ordering::Relaxed) as f64 / 1e6 / n;
                    eprintln!(
                        "slot: timing: texture upload {:.2} ms, game picture on the GPU {:.2} ms, rest of the frame on the GPU {:.2} ms a frame",
                        take(&slot_gfx::UPLOAD_NS),
                        take(&slot_gfx::GAME_NS),
                        take(&slot_gfx::GPU_NS)
                    );
                }
                shown = 0;
                shown_since = Instant::now();
                spent = [Duration::ZERO; 4];
            }
        } else {
            shown = 0;
            shown_since = Instant::now();
            spent = [Duration::ZERO; 4];
            menu_n += 1;
            menu_spent[0] += stepped - began;
            menu_spent[1] += swap - drew;
            menu_spent[2] += swap_took;
            menu_worst = menu_worst.max(swap - drew + swap_took);
            if menu_since.elapsed() >= Duration::from_secs(60) {
                let ms = |d: Duration| d.as_secs_f64() * 1e3 / f64::from(menu_n);
                eprintln!(
                    "slot: menu: {} frames, a frame: advance {:.1}, draw {:.1}, swap {:.1} ms, slowest {:.0} ms",
                    menu_n,
                    ms(menu_spent[0]),
                    ms(menu_spent[1]),
                    ms(menu_spent[2]),
                    menu_worst.as_secs_f64() * 1e3
                );
                (menu_n, menu_since, menu_spent, menu_worst) = (0, Instant::now(), [Duration::ZERO; 3], Duration::ZERO);
            }
        }
        slot::latency::swapped(swap_took.as_secs_f64() * 1000.0);
        let dropped = pacer.swapped(work, swap_took > Duration::from_millis(1));
        if frontend.game_open() {
            win_n += 1;
            let span = win_since.elapsed().as_secs_f64();
            let wanted = if trial.is_some() { 6.0 } else { 2.0 };
            if span >= wanted {
                let now_rate = f64::from(win_n) / span;
                if let Some(before) = trial.take() {
                    if now_rate < before {
                        ahead = false;
                        banned = true;
                        late = 0;
                        eprintln!("slot: screen: overlap {now_rate:.1} fps, no faster than {before:.1} without it: off again");
                    } else {
                        eprintln!("slot: screen: overlap {now_rate:.1} fps against {before:.1} without it: kept");
                    }
                }
                rate = now_rate;
                win_n = 0;
                win_since = Instant::now();
            }
        }
        if frontend.game_open() && !ahead && !banned {
            // A frame that missed its latch counts up, one on time counts down: a steady
            // share of misses (a third at 40 fps) turns the overlap on, a stray one does not.
            late = if dropped { late + 3 } else { late.saturating_sub(1) };
            if late >= AHEAD_AFTER {
                ahead = true;
                trial = Some(rate);
                win_n = 0;
                win_since = Instant::now();
                eprintln!("slot: screen: core a frame ahead, core and drawing overlap (trying, {rate:.1} fps before)");
            }
        }
        if slot::latency::tracing() {
            frames += 1;
            missed += u32::from(dropped);
            early += u32::from(swap_took > pacer.period / 2);
            if frames == 600 {
                eprintln!(
                    "slot: pace: 600 frames, {missed} missed a latch, {early} drawn early, work {:.1} ms, period {:.2} ms",
                    pacer.work.as_secs_f64() * 1e3,
                    pacer.period.as_secs_f64() * 1e3
                );
                (frames, missed, early) = (0, 0, 0);
            }
        }
        if !drawn {
            drawn = true;
            slot::boot_time::mark("first frame");
            trace_first_frame();
        }
        if let Some(left) = MIN_FRAME.checked_sub(began.elapsed()) {
            std::thread::sleep(left);
        }
    }
}

/// The CPU at full speed while a game is open: the stock governor clocks it down between
/// frames, and a GBA frame in mGBA then took 12-15 ms of the 16.7, too slow with the screen
/// effects on top (Roy). Back to the governor it had once the game closes or the screen sleeps.
struct CpuClock {
    dir: Option<PathBuf>,
    stock: String,
    fast: bool,
}

impl CpuClock {
    fn new() -> Self {
        let dir = [
            "/sys/devices/system/cpu/cpufreq/policy0",
            "/sys/devices/system/cpu/cpu0/cpufreq",
        ]
        .iter()
        .map(PathBuf::from)
        .find(|d| d.join("scaling_governor").is_file());
        let read = |name: &str| {
            dir.as_ref()
                .and_then(|d| std::fs::read_to_string(d.join(name)).ok())
                .map(|s| s.trim().to_string())
                .unwrap_or_default()
        };
        let stock = read("scaling_governor");
        eprintln!(
            "slot: cpu: governor {stock} of [{}], {}-{} kHz",
            read("scaling_available_governors"),
            read("scaling_min_freq"),
            read("scaling_max_freq"),
        );
        CpuClock {
            dir,
            stock,
            fast: false,
        }
    }

    fn game(&mut self, open: bool) {
        if open == self.fast {
            return;
        }
        self.fast = open;
        let Some(dir) = &self.dir else { return };
        if self.stock.is_empty() || self.stock == "performance" {
            return;
        }
        let to = if open { "performance" } else { self.stock.as_str() };
        match std::fs::write(dir.join("scaling_governor"), to) {
            Ok(()) => eprintln!("slot: cpu: {to}"),
            Err(e) => eprintln!("slot: cpu: {to}: {e}"),
        }
    }
}

/// The GPU's own clock (devfreq) the same way: a GPU the governor clocks down between bursts
/// takes longer for the same frame. Logged at start and with each minute's speed line; at full
/// speed while a game is open, back to what it was once the game closes.
struct GpuClock {
    dirs: Vec<(PathBuf, String)>,
    fast: bool,
    /// The lowest and highest clock seen in the samples since the last log line.
    seen: Option<(u64, u64)>,
}

impl GpuClock {
    fn new() -> Self {
        let mut dirs = Vec::new();
        if let Ok(entries) = std::fs::read_dir("/sys/class/devfreq") {
            for e in entries.flatten() {
                let dir = e.path();
                let read = |name: &str| std::fs::read_to_string(dir.join(name)).map(|s| s.trim().to_string()).unwrap_or_default();
                eprintln!(
                    "slot: devfreq {}: governor {} of [{}], {}-{} Hz, now {}",
                    e.file_name().to_string_lossy(),
                    read("governor"),
                    read("available_governors"),
                    read("min_freq"),
                    read("max_freq"),
                    read("cur_freq"),
                );
                if e.file_name().to_string_lossy().contains("gpu") && dir.join("governor").is_file() {
                    dirs.push((dir.clone(), read("governor")));
                }
            }
        }
        GpuClock { dirs, fast: false, seen: None }
    }

    /// One sample of the clock (every half second or so while a game runs).
    fn sample(&mut self) {
        let Some((d, _)) = self.dirs.first() else { return };
        let Some(hz) = std::fs::read_to_string(d.join("cur_freq")).ok().and_then(|s| s.trim().parse::<u64>().ok()) else { return };
        self.seen = Some(self.seen.map_or((hz, hz), |(lo, hi)| (lo.min(hz), hi.max(hz))));
    }

    /// The clock's range since the last call, and each thermal zone's temperature now.
    fn report(&mut self) -> String {
        let range = self.seen.take().map_or("?".to_string(), |(lo, hi)| format!("{}-{} MHz", lo / 1_000_000, hi / 1_000_000));
        let mut temps = Vec::new();
        if let Ok(entries) = std::fs::read_dir("/sys/class/thermal") {
            let mut zones: Vec<_> = entries.flatten().map(|e| e.path()).filter(|p| p.join("temp").is_file()).collect();
            zones.sort();
            for z in zones {
                let read = |n: &str| std::fs::read_to_string(z.join(n)).map(|s| s.trim().to_string()).unwrap_or_default();
                temps.push(format!("{} {}", read("type"), read("temp")));
            }
        }
        format!("gpu clock {range}, temperatures [{}]", temps.join(", "))
    }

    fn now(&self) -> String {
        self.dirs
            .iter()
            .map(|(d, _)| std::fs::read_to_string(d.join("cur_freq")).unwrap_or_default().trim().to_string())
            .collect::<Vec<_>>()
            .join(", ")
    }

    fn game(&mut self, open: bool) {
        if open == self.fast {
            return;
        }
        self.fast = open;
        for (dir, stock) in &self.dirs {
            if stock == "performance" {
                continue;
            }
            let to = if open { "performance" } else { stock.as_str() };
            match std::fs::write(dir.join("governor"), to) {
                Ok(()) => eprintln!("slot: gpu: {to}"),
                Err(e) => eprintln!("slot: gpu: {to}: {e}"),
            }
        }
    }
}

impl Drop for GpuClock {
    fn drop(&mut self) {
        self.game(false);
    }
}

impl Drop for CpuClock {
    fn drop(&mut self) {
        self.game(false);
    }
}

fn sync_log_writes() {
    let mut synced = 0;
    loop {
        std::thread::sleep(LOG_SYNC);
        let mut st: libc::stat = unsafe { std::mem::zeroed() };
        if unsafe { libc::fstat(2, &mut st) } != 0 {
            return;
        }
        if st.st_size != synced {
            #[cfg(target_os = "linux")]
            unsafe {
                libc::syncfs(2);
            }
            synced = st.st_size;
        }
    }
}

/// One line in slot.log on the display engine's own picture work (Allwinner enhance and smart
/// backlight), which would bend the colours before Screen Calibration's table. Only reads.
fn display_report() -> String {
    let dir = std::path::Path::new("/sys/class/disp/disp/attr");
    let Ok(entries) = std::fs::read_dir(dir) else {
        return "display engine: no /sys/class/disp/disp/attr".to_string();
    };
    let mut names: Vec<String> = entries
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    let values: Vec<String> = names
        .iter()
        .filter(|n| ["enhance", "smbl", "color", "gamma"].iter().any(|k| n.contains(k)))
        .map(|n| {
            let v = std::fs::read_to_string(dir.join(n)).unwrap_or_else(|_| "?".into());
            let v: String = v.split_whitespace().collect::<Vec<_>>().join(" ");
            format!("{n}={}", v.chars().take(40).collect::<String>())
        })
        .collect();
    format!("display engine [{}], attr [{}]", values.join(", "), names.join(" "))
}

/// One line in slot.log on what this device offers for Bluetooth, so
/// Bluetooth audio can be planned from real devices. Only reads.
fn bluetooth_report() -> String {
    let names = |dir: &str| -> Vec<String> {
        let mut v: Vec<String> = std::fs::read_dir(dir)
            .map(|d| {
                d.flatten()
                    .map(|e| e.file_name().to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default();
        v.sort();
        v
    };
    let rfkill: Vec<String> = names("/sys/class/rfkill")
        .into_iter()
        .filter_map(|r| {
            let t = std::fs::read_to_string(format!("/sys/class/rfkill/{r}/type")).ok()?;
            let soft =
                std::fs::read_to_string(format!("/sys/class/rfkill/{r}/soft")).unwrap_or_default();
            Some(format!(
                "{}{}",
                t.trim(),
                if soft.trim() == "1" { "(off)" } else { "" }
            ))
        })
        .collect();
    let found = |paths: &[&str]| paths.iter().any(|p| std::path::Path::new(p).exists());
    let tools = [
        (
            "bluetoothd",
            found(&[
                "/usr/libexec/bluetooth/bluetoothd",
                "/usr/lib/bluetooth/bluetoothd",
                "/usr/sbin/bluetoothd",
                "/usr/bin/bluetoothd",
            ]),
        ),
        ("bluetoothctl", found(&["/usr/bin/bluetoothctl"])),
        (
            "bluealsa",
            found(&["/usr/bin/bluealsa", "/usr/bin/bluealsad"]),
        ),
        (
            "rtk_hciattach",
            found(&["/usr/bin/rtk_hciattach", "/usr/sbin/rtk_hciattach"]),
        ),
    ];
    let tools: Vec<&str> = tools.iter().filter(|t| t.1).map(|t| t.0).collect();
    let fw: Vec<String> = names("/lib/firmware/rtlbt")
        .into_iter()
        .chain(names("/lib/firmware/rtl_bt"))
        .collect();
    format!(
        "bluetooth hci [{}], rfkill [{}], tools [{}], firmware [{}]",
        names("/sys/class/bluetooth").join(" "),
        rfkill.join(" "),
        tools.join(" "),
        fw.join(" ")
    )
}
