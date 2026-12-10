#[cfg(unix)]
use std::ffi::{c_int, c_ulong, c_void};
use std::fs;
use std::io::Write;
#[cfg(unix)]
use std::os::unix::io::AsRawFd;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::{Battery, Charge, LedState, Platform, Woke};

const TOP_STEP: u32 = 10;

const BACKLIGHT_FLOOR: f64 = 8.0 / 255.0;

const BACKLIGHT_CURVE: f64 = 1.75;

const DEV_INPUT: &str = "/dev/input";

const RUN_DIR: &str = "/run";

const CARD_LOG: &str = "/data/slot-card.log";

const WIFI_MODULE: &str = "8821cs";

const WIFI_UNLOAD_WAIT: Duration = Duration::from_secs(5);

const KERNEL_LINES: usize = 40;

const SLEEP_LOG: &str = "deep-sleep.log";

/// Asleep, the RTC wakes the console this often to look at the battery.
const BATTERY_LOOK: Duration = Duration::from_secs(7200);

/// Just woken by the alarm: the fuel gauge still reports its reading from before the sleep.
const BATTERY_SETTLE: Duration = Duration::from_secs(2);

/// The green light going out: three slow blinks, each a little shorter on.
/// Into the light sleep: the light goes out this long, once.
const LIGHT_SLEEP_BLINK_MS: u64 = 250;

/// The light led.sh last chose, green unless the battery is low.
fn awake_led_at(psy: &Path) {
    let low = fs::read_to_string(Path::new(RUN_DIR).join("slot-led.state"))
        .is_ok_and(|s| s.trim() == "red");
    let _ = fs::write(psy.join("work_led"), if low { "0" } else { "1" });
    let _ = fs::write(psy.join("lowpwr_led"), if low { "1" } else { "0" });
}

const SLEEP_BLINKS: [(bool, u64); 6] = [
    (false, 300),
    (true, 500),
    (false, 300),
    (true, 350),
    (false, 300),
    (true, 200),
];

pub fn uptime_seconds(s: &str) -> Option<String> {
    let first = s.split_whitespace().next()?;
    if !first.chars().all(|c| c.is_ascii_digit() || c == '.') {
        return None;
    }
    if !first.chars().any(|c| c.is_ascii_digit()) {
        return None;
    }
    Some(first.to_string())
}

pub fn record_first_frame(run: &Path, uptime: &str) {
    let marker = run.join("boot-first-frame");
    let again = marker.exists();
    if !again {
        let _ = fs::write(&marker, format!("{uptime}\n"));
    }
    let label = if again {
        "first-frame-again"
    } else {
        "first-frame"
    };
    if let Ok(mut f) = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(run.join("boot-trace"))
    {
        let _ = writeln!(f, "{uptime} {label}");
    }
}

pub fn trace_first_frame() {
    let Ok(raw) = fs::read_to_string("/proc/uptime") else {
        return;
    };
    let Some(up) = uptime_seconds(&raw) else {
        return;
    };
    record_first_frame(Path::new(RUN_DIR), &up);
}

const EV_FF: u16 = 0x15;
const FF_RUMBLE: u16 = 0x50;
#[cfg(unix)]
const EVIOCSFF: c_ulong = 0x4030_4580;

const DISPDBG_MAX: u32 = 255;

enum Backlight {
    Class(PathBuf),
    Dispdbg(PathBuf),
}

enum Led {
    Multi(PathBuf),
    Mono { dir: PathBuf, max: u32 },
}

pub struct DevicePlatform {
    root: PathBuf,
    sysfs: PathBuf,
    sound_cards: PathBuf,
    backlight: Option<Backlight>,
    max_brightness: u32,
    battery: Option<PathBuf>,
    rtc: Option<PathBuf>,
    motor: Option<Motor>,
    led: Option<Led>,
}

impl DevicePlatform {
    pub fn new(root: PathBuf) -> Self {
        DevicePlatform::probe(Path::new("/sys"), root)
    }

    pub fn with_sound_cards(mut self, cards: PathBuf) -> Self {
        self.sound_cards = cards;
        self
    }

    pub fn probe(sysfs: &Path, root: PathBuf) -> Self {
        let class = first_dir(&sysfs.join("class/backlight"), |d| {
            d.join("brightness").is_file()
        });
        let max_brightness = class
            .as_ref()
            .and_then(|d| read_number(&d.join("max_brightness")))
            .unwrap_or(DISPDBG_MAX);
        let backlight = match class {
            Some(dir) => Some(Backlight::Class(dir)),
            None => {
                let dbg = sysfs.join("kernel/debug/dispdbg");
                dbg.join("param")
                    .is_file()
                    .then_some(Backlight::Dispdbg(dbg))
            }
        };
        let battery = first_dir(&sysfs.join("class/power_supply"), is_battery);
        let rtc = first_dir(&sysfs.join("class/rtc"), |_| true);
        let motor = Motor::open(sysfs);
        let led = first_dir(&sysfs.join("class/leds"), |d| {
            d.join("multi_intensity").is_file() || d.join("brightness").is_file()
        })
        .map(|dir| {
            if dir.join("multi_intensity").is_file() {
                Led::Multi(dir)
            } else {
                let max = read_number(&dir.join("max_brightness")).unwrap_or(255);
                Led::Mono { dir, max }
            }
        });
        DevicePlatform {
            root,
            sysfs: sysfs.to_path_buf(),
            sound_cards: PathBuf::from(SOUND_CARDS),
            backlight,
            max_brightness,
            battery,
            rtc,
            motor,
            led,
        }
    }

    fn breadcrumb(&self, line: &str) {
        use std::io::Write;
        let dir = self.root.join("Logs");
        let _ = fs::create_dir_all(&dir);
        if let Ok(mut f) = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(dir.join("ags-shutdown-trace.log"))
        {
            let _ = writeln!(f, "{} {line}", self.now());
            let _ = f.sync_all();
        }
    }

    fn sleep_log(&self, line: &str) {
        let dir = self.root.join("Logs");
        let _ = fs::create_dir_all(&dir);
        if let Ok(mut f) = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(dir.join(SLEEP_LOG))
        {
            let _ = writeln!(f, "{} {line}", self.now());
            let _ = f.sync_all();
        }
    }

    /// Arms the RTC to wake the console after `after`; zero clears it. Whether it is armed.
    fn set_alarm(&self, after: Duration) -> bool {
        let Some(rtc) = &self.rtc else {
            return false;
        };
        let file = rtc.join("wakealarm");
        let _ = fs::write(&file, "0");
        if after.is_zero() {
            return false;
        }
        fs::write(&file, format!("+{}", after.as_secs())).is_ok()
    }

    /// Falling asleep, the green light breathes out in slow blinks.
    fn fall_asleep_led(&self) {
        let Some(psy) = &self.battery else {
            return;
        };
        let green = psy.join("work_led");
        let _ = fs::write(psy.join("lowpwr_led"), "0");
        for (on, ms) in SLEEP_BLINKS {
            let _ = fs::write(&green, if on { "1" } else { "0" });
            std::thread::sleep(Duration::from_millis(ms));
        }
    }

    /// Awake again: the light led.sh last chose, green unless the battery is low.
    fn awake_led(&self) {
        if let Some(psy) = &self.battery {
            awake_led_at(psy);
        }
    }

    /// Percent and voltage, for the sleep log: a percent alone hides an overnight drain.
    fn battery_line(&self) -> String {
        let Some(dir) = &self.battery else {
            return "?".into();
        };
        let percent = read_number(&dir.join("capacity")).map_or("?".into(), |p| p.to_string());
        let mv =
            read_number(&dir.join("voltage_now")).map_or("?".into(), |v| (v / 1000).to_string());
        format!("{percent}% {mv}mV")
    }

    pub fn trace_boot(&self) {
        self.breadcrumb("boot: platform up, trace working");
    }

    pub fn report(&self) -> String {
        let leaf = |p: &Path| {
            p.file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| p.display().to_string())
        };
        let name = |p: &Option<PathBuf>, absent: &str| match p {
            Some(p) => leaf(p),
            None => absent.to_string(),
        };
        let backlight = match &self.backlight {
            Some(Backlight::Class(dir)) => leaf(dir),
            Some(Backlight::Dispdbg(_)) => "dispdbg".to_string(),
            None => "no backlight".to_string(),
        };
        let motor = match &self.motor {
            Some(m) => format!("motor {}", m.name),
            None => "no motor".to_string(),
        };
        format!(
            "backlight {} (0 to {}), battery {}, {}, {motor}",
            backlight,
            self.max_brightness,
            name(&self.battery, "no battery"),
            name(&self.rtc, "no rtc"),
        )
    }
}

fn ran(what: &str, result: std::io::Result<std::process::ExitStatus>) {
    match result {
        Ok(status) if status.success() => eprintln!("slot: {what} ok"),
        Ok(status) => eprintln!("slot: {what} {status}"),
        Err(e) => eprintln!("slot: {what}: {e}"),
    }
}

pub fn has_bit(mask: &str, bit: u16) -> bool {
    let words: Vec<&str> = mask.split_whitespace().collect();
    let from_end = usize::from(bit) / 64;
    let Some(word) = words.len().checked_sub(from_end + 1).map(|i| words[i]) else {
        return false;
    };
    u64::from_str_radix(word, 16).is_ok_and(|w| w >> (bit % 64) & 1 == 1)
}

pub fn rumble_node(sysfs: &Path) -> Option<String> {
    let dir = first_dir(&sysfs.join("class/input"), |node| {
        fs::read_to_string(node.join("device/capabilities/ff"))
            .is_ok_and(|ff| has_bit(&ff, FF_RUMBLE))
    })?;
    Some(dir.file_name()?.to_string_lossy().into_owned())
}

pub fn motor_change(strength: u16, running: bool) -> Option<bool> {
    match (strength > 0, running) {
        (true, false) => Some(true),
        (false, true) => Some(false),
        _ => None,
    }
}

struct Motor {
    node: fs::File,
    name: String,
    id: i16,
    running: bool,
}

#[cfg(unix)]
#[repr(C)]
#[derive(Default)]
struct FfTrigger {
    button: u16,
    interval: u16,
}

#[cfg(unix)]
#[repr(C)]
#[derive(Default)]
struct FfReplay {
    length: u16,
    delay: u16,
}

#[cfg(unix)]
#[repr(C)]
#[derive(Default)]
struct FfRumble {
    strong: u16,
    weak: u16,
}

#[cfg(unix)]
#[repr(C)]
struct FfEffect {
    kind: u16,
    id: i16,
    direction: u16,
    trigger: FfTrigger,
    replay: FfReplay,
    _align: u16,
    rumble: FfRumble,
    _tail: [u8; 28],
}

#[repr(C)]
struct FfEvent {
    sec: i64,
    usec: i64,
    kind: u16,
    code: u16,
    value: i32,
}

#[cfg(unix)]
extern "C" {
    fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
    fn dup2(old: c_int, new: c_int) -> c_int;
}

fn unload_wifi() {
    let Ok(mut rmmod) = Command::new("rmmod").arg(WIFI_MODULE).spawn() else {
        return;
    };
    let until = Instant::now() + WIFI_UNLOAD_WAIT;
    while Instant::now() < until {
        if !matches!(rmmod.try_wait(), Ok(None)) {
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// The Wi-Fi radios and their soft block, to block for the sleep and put back after it.
fn wlan_rfkills(sysfs: &Path) -> Vec<(PathBuf, String)> {
    let Ok(dirs) = fs::read_dir(sysfs.join("class/rfkill")) else {
        return Vec::new();
    };
    dirs.filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|d| fs::read_to_string(d.join("type")).is_ok_and(|t| t.trim() == "wlan"))
        .filter_map(|d| {
            let soft = fs::read_to_string(d.join("soft")).ok()?;
            Some((d, soft.trim().to_string()))
        })
        .collect()
}

/// The card read-only before the power goes: FAT marks it cleanly unmounted, so the
/// kernel's "not properly unmounted" means a real power cut again, and nothing still
/// running can write to it after the last sync. A busy card just stays as it was.
fn remount_read_only(root: &Path) {
    let _ = Command::new("mount")
        .args(["-o", "remount,ro"])
        .arg(root)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
}

fn release_logs() {
    #[cfg(unix)]
    if let Ok(null) = fs::OpenOptions::new().write(true).open("/dev/null") {
        unsafe {
            dup2(null.as_raw_fd(), 1);
            dup2(null.as_raw_fd(), 2);
        }
    }
}

fn upload(node: &fs::File, id: i16) -> Option<i16> {
    #[cfg(not(unix))]
    {
        let _ = (node, id);
        None
    }
    #[cfg(unix)]
    {
        let mut effect = FfEffect {
            kind: FF_RUMBLE,
            id,
            direction: 0,
            trigger: FfTrigger::default(),
            replay: FfReplay::default(),
            _align: 0,
            rumble: FfRumble {
                strong: u16::MAX,
                weak: u16::MAX,
            },
            _tail: [0; 28],
        };
        let rc = unsafe {
            ioctl(
                node.as_raw_fd(),
                EVIOCSFF,
                &mut effect as *mut FfEffect as *mut c_void,
            )
        };
        (rc >= 0).then_some(effect.id)
    }
}

impl Motor {
    fn open(sysfs: &Path) -> Option<Motor> {
        let name = rumble_node(sysfs)?;
        let node = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(Path::new(DEV_INPUT).join(&name))
            .map_err(|e| eprintln!("slot: rumble {name}: {e}"))
            .ok()?;
        let Some(id) = upload(&node, -1) else {
            eprintln!("slot: rumble {name}: {}", std::io::Error::last_os_error());
            return None;
        };
        Some(Motor {
            node,
            name,
            id,
            running: false,
        })
    }

    fn play(&mut self, on: bool) {
        if on {
            match upload(&self.node, self.id).or_else(|| upload(&self.node, -1)) {
                Some(id) => self.id = id,
                None => eprintln!(
                    "slot: rumble {}: {}",
                    self.name,
                    std::io::Error::last_os_error()
                ),
            }
        }
        let ev = FfEvent {
            sec: 0,
            usec: 0,
            kind: EV_FF,
            code: self.id as u16,
            value: i32::from(on),
        };
        let bytes = unsafe {
            std::slice::from_raw_parts(&ev as *const FfEvent as *const u8, size_of::<FfEvent>())
        };
        match (&self.node).write_all(bytes) {
            Ok(()) => self.running = on,
            Err(e) => eprintln!("slot: rumble: {e}"),
        }
    }
}

impl Drop for Motor {
    fn drop(&mut self) {
        if self.running {
            self.play(false);
        }
    }
}

fn first_dir(parent: &Path, keep: impl Fn(&Path) -> bool) -> Option<PathBuf> {
    let mut names: Vec<PathBuf> = fs::read_dir(parent)
        .ok()?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .collect();
    names.sort();
    names.into_iter().find(|p| keep(p))
}

fn is_battery(dir: &Path) -> bool {
    fs::read_to_string(dir.join("type")).is_ok_and(|t| t.trim() == "Battery")
        && dir.join("capacity").is_file()
}

fn read_number(path: &Path) -> Option<u32> {
    fs::read_to_string(path).ok()?.trim().parse().ok()
}

fn charge_at(dir: &Path) -> Charge {
    let Ok(text) = fs::read_to_string(dir.join("status")) else {
        return Charge::Unknown;
    };
    match text.trim() {
        "Charging" => Charge::Charging,
        "Discharging" => Charge::Discharging,
        "Full" => Charge::Full,
        _ => Charge::Unknown,
    }
}

pub const SOUND_CARDS: &str = "/proc/asound/cards";

pub fn usb_card(cards: &str) -> Option<u32> {
    cards.lines().find_map(|line| {
        let (index, rest) = line.trim_start().split_once(' ')?;
        let index = index.parse().ok()?;
        rest.contains("USB-Audio").then_some(index)
    })
}

fn headphones_in(gpio: &str) -> bool {
    gpio.lines()
        .find(|l| l.contains("|Headphone detection"))
        .and_then(|l| l.rsplit_once(')'))
        .is_some_and(|(_, state)| state.split_whitespace().nth(1) == Some("hi"))
}

fn backlight_value(step: u8, max: u32) -> u32 {
    let step = u32::from(step).min(TOP_STEP);
    if step == 0 {
        return 0;
    }
    let t = f64::from(step - 1) / f64::from(TOP_STEP - 1);
    let floor = (f64::from(max) * BACKLIGHT_FLOOR).round().max(1.0);
    let span = f64::from(max) - floor;
    (floor + span * t.powf(BACKLIGHT_CURVE)).round() as u32
}

fn run_shutdown_command(action: &str) -> bool {
    let candidates = [
        format!("/sbin/{action}"),
        format!("/usr/sbin/{action}"),
        format!("/bin/{action}"),
        format!("/usr/bin/{action}"),
        action.to_string(),
    ];
    for program in candidates {
        match Command::new(&program).status() {
            Ok(status) if status.success() => return true,
            Ok(status) => eprintln!("slot: {action}: {program} exited with {status}"),
            Err(error) => eprintln!("slot: {action}: {program}: {error}"),
        }
    }
    for busybox in [
        "/bin/busybox",
        "/sbin/busybox",
        "/usr/bin/busybox",
        "busybox",
    ] {
        match Command::new(busybox).arg(action).status() {
            Ok(status) if status.success() => return true,
            Ok(status) => eprintln!("slot: {action}: {busybox} exited with {status}"),
            Err(error) => eprintln!("slot: {action}: {busybox}: {error}"),
        }
    }
    false
}

fn sync_filesystems() {
    #[cfg(target_os = "linux")]
    unsafe {
        libc::sync();
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = run_shutdown_command("sync");
    }
}

fn request_kernel_shutdown(action: &str) {
    #[cfg(target_os = "linux")]
    {
        const RB_AUTOBOOT: libc::c_int = 0x0123_4567;
        const RB_POWER_OFF: libc::c_int = 0x4321_fedc_u32 as libc::c_int;
        let command = if action == "reboot" {
            RB_AUTOBOOT
        } else {
            RB_POWER_OFF
        };
        let result = unsafe { libc::reboot(command) };
        eprintln!(
            "slot: {action}: kernel reboot request returned {result}: {}",
            std::io::Error::last_os_error()
        );
    }
    #[cfg(not(target_os = "linux"))]
    let _ = action;
}

fn shutdown_until_system_acts(action: &str) -> ! {
    loop {
        sync_filesystems();
        request_kernel_shutdown(action);
        if run_shutdown_command(action) {
            eprintln!("slot: {action}: helper returned; waiting for system action");
        }
        std::thread::sleep(Duration::from_secs(5));
    }
}

impl Platform for DevicePlatform {
    fn headphones(&self) -> bool {
        let jack = fs::read_to_string(self.sysfs.join("kernel/debug/gpio"))
            .is_ok_and(|g| headphones_in(&g));
        jack || fs::read_to_string(&self.sound_cards).is_ok_and(|c| usb_card(&c).is_some())
    }

    fn card_read_only(&self) -> bool {
        read_only(&self.root)
    }

    fn card_log(&self) -> Option<PathBuf> {
        Some(PathBuf::from(CARD_LOG))
    }

    fn card_kernel_lines(&self) -> Vec<String> {
        Command::new("dmesg")
            .output()
            .map(|o| card_kernel_lines(&String::from_utf8_lossy(&o.stdout)))
            .unwrap_or_default()
    }

    fn set_backlight(&mut self, step: u8) {
        let Some(backlight) = &self.backlight else {
            return;
        };
        let value = backlight_value(step, self.max_brightness);
        let write = |file: PathBuf, body: String| {
            if let Err(e) = fs::write(&file, body) {
                eprintln!("slot: {}: {e}", file.display());
            }
        };
        match backlight {
            Backlight::Class(dir) => write(dir.join("brightness"), value.to_string()),
            Backlight::Dispdbg(dir) => {
                write(dir.join("name"), "lcd0".to_string());
                write(dir.join("command"), "setbl".to_string());
                write(dir.join("param"), value.to_string());
                write(dir.join("start"), "1".to_string());
            }
        }
    }

    fn battery(&self) -> Option<Battery> {
        let dir = self.battery.as_ref()?;
        let percent = read_number(&dir.join("capacity"))?;
        Some(Battery {
            percent: percent.min(100) as u8,
            charge: charge_at(dir),
        })
    }

    fn charge(&self) -> Charge {
        self.battery
            .as_ref()
            .map_or(Charge::Unknown, |dir| charge_at(dir))
    }

    fn set_led(&mut self, state: LedState) {
        let Some(led) = &self.led else {
            return;
        };
        match led {
            Led::Multi(dir) => {
                let (r, g, b) = match state {
                    LedState::Off => (0, 0, 0),
                    LedState::Running | LedState::Charged => (0, 255, 0),
                    LedState::Low => (255, 0, 0),
                    LedState::Charging => (255, 140, 0),
                };
                let _ = fs::write(dir.join("multi_intensity"), format!("{r} {g} {b}\n"));
                let _ = fs::write(dir.join("brightness"), "255\n");
            }
            Led::Mono { dir, max } => {
                let on = !matches!(state, LedState::Off | LedState::Low);
                let value = if on { *max } else { 0 };
                let _ = fs::write(dir.join("brightness"), format!("{value}\n"));
            }
        }
    }

    fn blink_led(&mut self) {
        let Some(psy) = self.battery.clone() else {
            return;
        };
        // On its own thread: the menu loop goes on meanwhile.
        let _ = std::thread::Builder::new()
            .name("slot-blink".into())
            .spawn(move || {
                let _ = fs::write(psy.join("work_led"), "0");
                let _ = fs::write(psy.join("lowpwr_led"), "0");
                std::thread::sleep(Duration::from_millis(LIGHT_SLEEP_BLINK_MS));
                awake_led_at(&psy);
            });
    }

    fn deep_sleep(&mut self, low: u8) -> Option<Woke> {
        let power = self.sysfs.join("power");
        let states = fs::read_to_string(power.join("state")).unwrap_or_default();
        let modes = fs::read_to_string(power.join("mem_sleep")).unwrap_or_default();
        self.sleep_log(&format!(
            "states [{}] mem_sleep [{}]",
            states.trim(),
            modes.trim()
        ));
        if !states.split_whitespace().any(|s| s == "mem") {
            self.sleep_log("no mem: staying in the light sleep");
            return None;
        }
        if modes.split_whitespace().any(|m| m == "deep") {
            let _ = fs::write(power.join("mem_sleep"), "deep");
        }
        let radios = wlan_rfkills(&self.sysfs);
        for (dir, _) in &radios {
            let _ = fs::write(dir.join("soft"), "1");
        }
        let _ = Command::new("sync").status();
        self.fall_asleep_led();
        let mut refused = 0;
        let woke = loop {
            let before = self.battery_line();
            let alarm = self.set_alarm(BATTERY_LOOK);
            // A whole night once went by without the alarm: note what the RTC was told.
            if let Some(rtc) = &self.rtc {
                let read = |f: &str| fs::read_to_string(rtc.join(f)).unwrap_or_default();
                self.sleep_log(&format!(
                    "alarm {} at {} (rtc now {})",
                    if alarm { "set" } else { "not set" },
                    read("wakealarm").trim(),
                    read("since_epoch").trim()
                ));
            }
            let (wall, mono) = (SystemTime::now(), Instant::now());
            let wrote = fs::write(power.join("state"), "mem");
            let awake = mono.elapsed();
            let slept = SystemTime::now()
                .duration_since(wall)
                .unwrap_or_default()
                .saturating_sub(awake);
            self.set_alarm(Duration::ZERO);
            if let Err(e) = wrote {
                self.sleep_log(&format!("mem refused: {e}"));
                // A driver busy for a moment (seen once in a night's log): try again shortly.
                refused += 1;
                if refused < 3 && e.raw_os_error() == Some(16) {
                    std::thread::sleep(Duration::from_secs(1));
                    continue;
                }
                break None;
            }
            let by_alarm = alarm && slept + Duration::from_secs(5) >= BATTERY_LOOK;
            if by_alarm {
                std::thread::sleep(BATTERY_SETTLE);
            }
            let irq = fs::read_to_string(power.join("pm_wakeup_irq")).unwrap_or_default();
            self.sleep_log(&format!(
                "slept {}s, battery {before} -> {}, wake irq [{}]",
                slept.as_secs(),
                self.battery_line(),
                irq.trim()
            ));
            // Woken by the alarm, not by POWER: low on battery it powers off, else back to
            // sleep with the screen dark.
            if !by_alarm {
                break Some(Woke::Button);
            }
            let battery = self.battery();
            let charging = matches!(self.charge(), Charge::Charging | Charge::Full);
            if battery.is_some_and(|b| b.percent <= low) && !charging {
                self.sleep_log("battery low: powering off");
                break Some(Woke::LowBattery);
            }
            if let Some(psy) = &self.battery {
                let _ = fs::write(psy.join("work_led"), "0");
            }
        };
        for (dir, soft) in &radios {
            let _ = fs::write(dir.join("soft"), soft);
        }
        self.awake_led();
        woke
    }

    fn restart(&mut self) -> ! {
        self.breadcrumb("restart: reached slot, syncing before the WiFi driver unloads");
        let _ = Command::new("sync").status();
        unload_wifi();
        self.breadcrumb("restart: WiFi driver unloaded or given up on, about to sync");
        let _ = Command::new("sync").status();
        self.breadcrumb("restart: sync returned, about to signal init");
        release_logs();
        remount_read_only(&self.root);
        shutdown_until_system_acts("reboot")
    }

    fn poweroff(&mut self) -> ! {
        self.breadcrumb("poweroff: reached slot, syncing before the WiFi driver unloads");
        let _ = Command::new("sync").status();
        unload_wifi();
        self.breadcrumb("poweroff: WiFi driver unloaded or given up on, about to sync");
        let _ = Command::new("sync").status();
        self.breadcrumb("poweroff: sync returned, about to signal init");
        release_logs();
        remount_read_only(&self.root);
        shutdown_until_system_acts("poweroff")
    }

    fn root(&self) -> &Path {
        &self.root
    }

    fn now(&self) -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0)
    }

    fn set_clock(&mut self, secs: i64) {
        ran(
            "date",
            Command::new("date").arg(format!("-s@{secs}")).status(),
        );
        ran(
            "hwclock",
            Command::new("hwclock").args(["-w", "-u"]).status(),
        );
    }

    fn relink_adb(&mut self) -> bool {
        let gadget = self.sysfs.join("kernel/config/usb_gadget/g1/UDC");
        if !gadget.is_file() {
            return false;
        }
        let Some(udc) = first_dir(&self.sysfs.join("class/udc"), |_| true) else {
            return false;
        };
        let Some(name) = udc.file_name().map(|n| n.to_string_lossy().into_owned()) else {
            return false;
        };
        let _ = fs::write(&gadget, "\n");
        match fs::write(&gadget, &name) {
            Ok(()) => true,
            Err(e) => {
                eprintln!("slot: adb {}: {e}", gadget.display());
                false
            }
        }
    }

    fn set_rumble(&mut self, strength: u16) {
        let Some(motor) = &mut self.motor else {
            return;
        };
        if let Some(on) = motor_change(strength, motor.running) {
            motor.play(on);
        }
    }
}

pub fn read_only(path: &Path) -> bool {
    fs::read_to_string("/proc/mounts").is_ok_and(|m| read_only_in(&m, path))
}

pub fn card_kernel_lines(dmesg: &str) -> Vec<String> {
    let lines: Vec<String> = dmesg
        .lines()
        .filter(|l| {
            let l = l.to_ascii_lowercase();
            l.contains("fat-fs")
                || l.contains("exfat")
                || l.contains("remount")
                || l.contains("i/o error")
                || (l.contains("mmcblk") && (l.contains("error") || l.contains("fail")))
        })
        .map(str::to_owned)
        .collect();
    let skip = lines.len().saturating_sub(KERNEL_LINES);
    lines.into_iter().skip(skip).collect()
}

pub fn read_only_in(mounts: &str, path: &Path) -> bool {
    mounts
        .lines()
        .filter_map(|l| {
            let mut f = l.split_whitespace();
            let point = Path::new(f.nth(1)?);
            let options = f.nth(1)?;
            path.starts_with(point).then_some((point, options))
        })
        .max_by_key(|(point, _)| point.as_os_str().len())
        .is_some_and(|(_, options)| options.split(',').any(|o| o == "ro"))
}
