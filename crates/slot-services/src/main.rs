//! Slot-owned home and Link networking. No commands run on the render thread.
mod bluetooth;
mod config;
mod mdns;
mod ra;
mod radio;
mod system;
mod update;
mod web;
mod wifi;

use radio::{connected, Home, Interface};
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use system::output;

const VERSION: &str = "1";
static STOP: AtomicBool = AtomicBool::new(false);
extern "C" fn stop(_: i32) {
    STOP.store(true, Ordering::Relaxed);
}

struct Link {
    interface: Interface,
    owner: String,
    ready: bool,
    reply: Option<UnixStream>,
    deadline: Instant,
    role: String,
    freq: Option<u32>,
    record: PathBuf,
}
impl Link {
    fn new(run: &Path) -> Self {
        let record = run.join("link-owner");
        let mut link = Self {
            interface: Interface::new("wlan1", run),
            owner: String::new(),
            ready: false,
            reply: None,
            deadline: Instant::now(),
            role: String::new(),
            freq: None,
            record,
        };
        if link.interface.wpa.is_some() {
            let saved = fs::read_to_string(&link.record).unwrap_or_default();
            if let Some((owner, role)) = saved.split_once(' ') {
                if system::alive(owner) && ["host", "join"].contains(&role) {
                    link.owner = owner.into();
                    link.role = role.into();
                    link.freq = link.interface.observed_frequency();
                    link.ready = connected(&link.interface.status()) && link.interface.has_ip();
                    link.interface.restore_address(if role == "host" {
                        "10.42.0.1/24"
                    } else {
                        "10.42.0.2/24"
                    });
                }
            }
            if !link.ready {
                link.clear(1, "ORPHANED");
            }
        }
        link
    }
    fn clear(&mut self, code: u8, reason: &str) {
        if let Some(mut reply) = self.reply.take() {
            respond(&mut reply, code, reason);
        }
        self.interface.stop();
        self.owner.clear();
        self.role.clear();
        self.ready = false;
        self.freq = None;
        let _ = fs::remove_file(&self.record);
    }
    fn busy(&self) -> bool {
        !self.owner.is_empty()
    }
    /// The private soft-AP flow. Only reached when Home Wi-Fi is not connected: a connected
    /// Home is served by `link lan` instead, so none of the shared-channel rules apply here.
    fn start(
        &mut self,
        role: &str,
        owner: &str,
        reply: UnixStream,
        home: &mut Home,
    ) -> Result<(), (UnixStream, &'static str)> {
        if self.busy() {
            return Err((reply, "LINK_BUSY"));
        }
        let mut ours = home.interface.pids();
        ours.extend(self.interface.pids());
        if system::external_radio_owner(&ours) {
            return Err((reply, "EXTERNAL_OWNER"));
        }
        // Home Wi-Fi that is up is what `link lan` is for. Starting an access point beside it
        // would fight it for the one channel and could take the player's network down, so
        // the caller is told rather than obliged.
        if home.enabled && connected(&home.interface.status()) {
            return Err((reply, "HOME_CONNECTED"));
        }
        let info = match radio::capabilities() {
            Ok(i) => i,
            Err(e) => return Err((reply, e)),
        };
        let routes = match output("ip", &["-4", "route", "show", "table", "all"]) {
            Ok(r) => r,
            Err(e) => return Err((reply, e)),
        };
        if radio::subnet_conflict(&routes) {
            return Err((reply, "ADDRESS_CONFLICT"));
        }
        let freq = if role == "host" {
            let Some(f) = [5745, 2412, 2437, 2462]
                .into_iter()
                .find(|f| radio::permitted(&info, *f))
            else {
                return Err((reply, "CHANNEL_NOT_ALLOWED"));
            };
            Some(f)
        } else {
            None
        };
        if !radio::net_exists("wlan1") {
            return Err((reply, "RADIO_UNAVAILABLE"));
        }
        // A home supplicant that has not associated (out of range, still scanning) is only
        // in the way: it would keep hopping channels under the access point. Stop it for the
        // session; `Home::tick` starts it again once the link is gone.
        home.pause();
        let _ = output("rfkill", &["unblock", "wifi"]);
        let network = config::Network {
            ssid: "slotlink".into(),
            password: Some("slotlink0".into()),
        };
        if let Err(e) = self.interface.start(&network, freq, role == "host") {
            return Err((reply, e));
        }
        self.owner = owner.into();
        self.role = role.into();
        self.freq = freq;
        self.deadline = Instant::now() + Duration::from_secs(if role == "host" { 15 } else { 30 });
        self.reply = Some(reply);
        Ok(())
    }
    fn tick(&mut self) {
        if !self.busy() {
            return;
        }
        if !system::alive(&self.owner) {
            self.clear(1, "OWNER_EXITED");
            return;
        }
        if let Some(s) = self.reply.as_ref() {
            let mut b = 0u8;
            let count = unsafe {
                libc::recv(
                    s.as_raw_fd(),
                    &mut b as *mut u8 as *mut libc::c_void,
                    1,
                    libc::MSG_PEEK | libc::MSG_DONTWAIT,
                )
            };
            if count == 0 {
                self.clear(1, "CANCELLED");
                return;
            }
        }
        let status = self.interface.status();
        if self.ready {
            if !connected(&status) {
                self.clear(1, "LINK_LOST");
            }
            return;
        }
        if connected(&status) {
            let actual = self.interface.observed_frequency();
            if actual.is_none() {
                self.clear(1, "CHANNEL_UNKNOWN");
                return;
            }
            if self.freq.is_some() && actual != self.freq {
                self.clear(1, "CHANNEL_CONFLICT");
                return;
            }
            self.freq = actual;
            let addr = if self.role == "host" {
                "10.42.0.1/24"
            } else {
                "10.42.0.2/24"
            };
            if let Err(e) = self.interface.address(addr) {
                self.clear(1, e);
                return;
            }
            if system::private_write(&self.record, &format!("{} {}", self.owner, self.role))
                .is_err()
            {
                self.clear(1, "RUNTIME_RECORD");
                return;
            }
            self.ready = true;
            if let Some(mut reply) = self.reply.take() {
                respond(&mut reply, 0, "READY");
            }
        } else if Instant::now() >= self.deadline {
            let code = if self.role == "join" { 3 } else { 1 };
            self.clear(code, "NO_HOST_OR_CHANNEL_CONFLICT");
        }
    }
}
/// Home Wi-Fi's address, only while it is associated and has a lease.
fn home_lan_address(home: &Home) -> Option<std::net::Ipv4Addr> {
    if !home.enabled || !connected(&home.interface.status()) {
        return None;
    }
    home.interface.ipv4()
}
fn respond(stream: &mut UnixStream, code: u8, reason: &str) {
    let _ = stream.set_write_timeout(Some(Duration::from_millis(200)));
    let _ = writeln!(stream, "{code} {reason}");
}

fn ensure_time() {
    let ctl = std::env::var("SLOT_NTP_CTL").unwrap_or_else(|_| "/usr/bin/timedatectl".into());
    let helper = std::env::var("SLOT_NTP_HELPER").unwrap_or_else(|_| "/usr/sbin/baseos-ntp".into());
    let enabled = output(&ctl, &["show", "-p", "NTP", "--value"]);
    match enabled {
        Ok(v) if v.trim() == "yes" => {
            // The BaseOS lock makes this idempotent, including its boot-launched worker.
            if let Ok(mut child) = Command::new(&helper)
                .arg("run")
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
            {
                std::thread::spawn(move || {
                    let _ = child.wait();
                });
            }
        }
        Ok(_) => {
            let _ = output(&ctl, &["set-ntp", "true"]);
        }
        Err(_) => eprintln!("slot-services: NTP_UNAVAILABLE"),
    }
}

/// Stops the network setting the clock, so a time set by hand stays.
fn stop_time() {
    let ctl = std::env::var("SLOT_NTP_CTL").unwrap_or_else(|_| "/usr/bin/timedatectl".into());
    let _ = output(&ctl, &["set-ntp", "false"]);
}

fn serve(root: &Path, run: &Path) -> std::io::Result<()> {
    fs::create_dir_all(run)?;
    fs::set_permissions(run, fs::Permissions::from_mode(0o700))?;
    let lock = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .mode(0o600)
        .open(run.join("lock"))?;
    if unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
        return Ok(());
    }
    let socket = run.join("control.sock");
    let _ = fs::remove_file(&socket);
    let listener = UnixListener::bind(&socket)?;
    listener.set_nonblocking(true)?;
    let mut home = Home::new(run);
    let mut link = Link::new(run);
    let mut bt = bluetooth::Bluetooth::new(run);
    let state = slot_store::read_slot_state(root);
    home.enable(state.home_wifi_enabled, root);
    if state.bluetooth_enabled {
        bt.enable_soon();
    }
    // Off when the player keeps the clock by hand, so the network never moves it.
    let mut auto_time = state.auto_time;
    if !auto_time {
        stop_time();
    }
    // The frontend may update the restored preference over this socket.
    let mut warm: Option<(String, Instant)> = None;
    let mut ntp_at = Instant::now();
    let mut tick_at = Instant::now();
    let mut powered_down = false;
    let mut wps: Option<wifi::Wps> = None;
    let mut web: Option<web::Web> = None;
    let mut web_try = Instant::now();
    unsafe {
        libc::signal(libc::SIGTERM, stop as *const () as libc::sighandler_t);
        libc::signal(libc::SIGINT, stop as *const () as libc::sighandler_t);
    }
    while !STOP.load(Ordering::Relaxed) {
        match listener.accept() {
            Ok((mut stream, _)) => {
                let _ = stream.set_read_timeout(Some(Duration::from_millis(100)));
                let mut request = Vec::new();
                // One short line per connection; never read credentials over this API.
                for _ in 0..2048 {
                    let mut b = [0];
                    if stream.read_exact(&mut b).is_err() {
                        break;
                    }
                    if b[0] == b'\n' {
                        break;
                    }
                    request.push(b[0]);
                }
                let text = String::from_utf8_lossy(&request);
                let parts: Vec<_> = text.split_whitespace().collect();
                if parts.len() != 5
                    || parts[0] != VERSION
                    || parts[1] != config::hex(root.to_string_lossy().as_ref())
                {
                    respond(&mut stream, 1, "PROTOCOL_OR_ROOT_MISMATCH");
                    continue;
                }
                let owner = parts[2];
                let domain = parts[3];
                let action = parts[4];
                if !system::alive(owner) {
                    respond(&mut stream, 1, "OWNER_INVALID");
                    continue;
                }
                match (domain, action) {
                    ("home", "on" | "off") => {
                        home.enable(action == "on", root);
                        respond(&mut stream, 0, "ACCEPTED");
                    }
                    ("home", "sleep" | "wake") => {
                        if action == "sleep" {
                            home.sleep();
                        } else {
                            home.wake();
                        }
                        respond(&mut stream, 0, "ACCEPTED");
                    }
                    ("time", "auto" | "manual") => {
                        auto_time = action == "auto";
                        if auto_time {
                            ntp_at = Instant::now();
                        } else {
                            stop_time();
                        }
                        respond(&mut stream, 0, "ACCEPTED");
                    }
                    ("home", "reload") => {
                        // The list changed: a password turned down before may be fixed now.
                        home.wrong_key = None;
                        if home.enabled {
                            home.reload(root);
                        }
                        respond(
                            &mut stream,
                            if home.error.is_empty() { 0 } else { 1 },
                            if home.error.is_empty() {
                                "RELOADED"
                            } else {
                                home.error
                            },
                        );
                    }
                    ("service", "status") => {
                        let status = home.interface.status();
                        let up = home.online();
                        // Hex, so a network name with spaces stays one word on the line.
                        let ssid = if up {
                            config::hex(system::field(&status, "ssid").unwrap_or(""))
                        } else {
                            String::new()
                        };
                        // How a join is going, for the menu: the supplicant's state, the
                        // network tried, and one whose password was turned down.
                        let state = system::field(&status, "wpa_state").unwrap_or("NONE");
                        let hex = |s: &Option<String>| s.as_deref().map(config::hex).unwrap_or_default();
                        respond(
                            &mut stream,
                            0,
                            &format!(
                                "home_enabled={} home_connected={} home_error={} link={} freq={:?} home_ssid={} home_state={} home_trying={} home_wrong={} web_active={}",
                                home.enabled, up, home.error, link.role, link.freq, ssid, state, hex(&home.trying), hex(&home.wrong_key), web::active()
                            ),
                        );
                    }
                    ("wifi", "scan") => match wifi::scan(&mut home) {
                        Ok(seen) => respond(&mut stream, 0, &format!("SEEN {seen}")),
                        Err(e) => respond(&mut stream, 1, e),
                    },
                    ("wifi", "wps") => {
                        if !home.enabled {
                            respond(&mut stream, 1, "HOME_OFF");
                        } else {
                            match wifi::Wps::start(&mut home) {
                                Ok(w) => {
                                    wps = Some(w);
                                    respond(&mut stream, 0, "WPS");
                                }
                                Err(e) => {
                                    wifi::stop(&mut home, root);
                                    respond(&mut stream, 1, e);
                                }
                            }
                        }
                    }
                    ("wifi", "wpsstatus") => match &wps {
                        Some(w) => respond(&mut stream, 0, &w.word()),
                        None => respond(&mut stream, 0, "NONE"),
                    },
                    ("wifi", "wpsstop") => {
                        if wps.take().is_some() && home.held {
                            wifi::stop(&mut home, root);
                        }
                        respond(&mut stream, 0, "STOPPED");
                    }
                    ("web", "on") => {
                        // The screen takes over the page that is already running.
                        if let Some(w) = web.as_mut().filter(|w| w.ip_ok(home_lan_address(&home))) {
                            w.owner = owner.into();
                            w.unlock();
                        } else {
                            web = None;
                        }
                        if web.is_none() {
                            web = match home_lan_address(&home) {
                                Some(ip) => web::Web::start(root, owner, ip)
                                    .map_err(|e| respond(&mut stream, 1, e))
                                    .ok(),
                                None => {
                                    respond(&mut stream, 1, "NO_HOME_LAN");
                                    None
                                }
                            };
                        }
                        if let Some(w) = &web {
                            respond(&mut stream, 0, &w.word());
                        }
                    }
                    ("web", "off") => {
                        // With Wi-Fi connected the page stays up (same PIN); without it, it goes.
                        match web.as_mut() {
                            Some(w) if w.ip_ok(home_lan_address(&home)) => w.owner = web::AUTO.into(),
                            _ => web = None,
                        }
                        respond(&mut stream, 0, "STOPPED");
                    }
                    ("service", "stop") => {
                        STOP.store(true, Ordering::Relaxed);
                        respond(&mut stream, 0, "STOPPING");
                    }
                    ("link", "warm") => {
                        warm = Some((owner.into(), Instant::now() + Duration::from_secs(60)));
                        let ready = radio::net_exists("wlan1");
                        if ready {
                            let _ = output("rfkill", &["unblock", "wifi"]);
                            powered_down = false;
                        }
                        respond(
                            &mut stream,
                            if ready { 0 } else { 1 },
                            if ready { "WARM" } else { "RADIO_UNAVAILABLE" },
                        );
                    }
                    ("link", "cool") => {
                        if warm.as_ref().is_some_and(|(o, _)| o == owner) {
                            warm = None;
                        }
                        respond(&mut stream, 0, "COOLED");
                    }
                    ("link", "down") => {
                        if link.busy() && link.owner != owner {
                            respond(&mut stream, 1, "NOT_OWNER");
                        } else {
                            link.clear(1, "CANCELLED");
                            warm = None;
                            respond(&mut stream, 0, "DOWN");
                        }
                    }
                    // Link over the home network needs no radio of its own, so this verb takes
                    // no lease: it only says whether Home Wi-Fi is up and on which address.
                    ("link", "lan") => match home_lan_address(&home) {
                        Some(ip) => respond(&mut stream, 0, &ip.to_string()),
                        None => respond(&mut stream, 1, "NO_HOME_LAN"),
                    },
                    ("link", "host" | "join") => {
                        if let Err((mut reply, error)) =
                            link.start(action, owner, stream, &mut home)
                        {
                            respond(&mut reply, 1, error);
                        }
                        powered_down = false;
                    }
                    ("bt", "on" | "off") => {
                        // The radio takes seconds: it answers from its own thread, the loop goes on.
                        let mut reply = stream;
                        bt.enable(action == "on", move |error| {
                            respond(
                                &mut reply,
                                if error.is_empty() { 0 } else { 1 },
                                if error.is_empty() { "ACCEPTED" } else { error },
                            );
                        });
                    }
                    ("bt", "status") => respond(&mut stream, 0, &bt.status()),
                    ("bt", "scan") => match bt.scan() {
                        Ok(()) => respond(&mut stream, 0, "SCANNING"),
                        Err(e) => respond(&mut stream, 1, e),
                    },
                    ("bt", "list") => match bt.devices() {
                        Ok(d) => respond(&mut stream, 0, &bluetooth::reply(d)),
                        Err(e) => respond(&mut stream, 1, e),
                    },
                    // pair-AA:BB:..., connect-..., disconnect-..., forget-...: one word.
                    ("bt", act) if act.contains('-') => {
                        let (verb, mac) = act.split_once('-').unwrap_or_default();
                        match bt.act(verb, mac) {
                            Ok(()) => respond(&mut stream, 0, "ACCEPTED"),
                            Err(e) => respond(&mut stream, 1, e),
                        }
                    }
                    _ => respond(&mut stream, 2, "UNKNOWN_COMMAND"),
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
            Err(e) => return Err(e),
        }
        let now = Instant::now();
        if auto_time && now >= ntp_at {
            ensure_time();
            ntp_at = now + Duration::from_secs(60);
        }
        if now >= tick_at {
            link.tick();
            bt.tick();
            if let Some(w) = &mut wps {
                w.tick(&mut home, root);
            }
            // The Manager is up as soon as Wi-Fi is connected and goes with the connection.
            // A screen that closes without saying so hands its page back.
            let lan = home_lan_address(&home);
            if web.as_ref().is_some_and(|w| !w.ip_ok(lan)) {
                web = None;
            }
            if let Some(w) = web.as_mut().filter(|w| w.owner != web::AUTO && !system::alive(&w.owner)) {
                w.owner = web::AUTO.into();
            }
            if web.is_none() && now >= web_try {
                if let Some(ip) = lan {
                    web = web::Web::start(root, web::AUTO, ip).ok();
                    web_try = now + Duration::from_secs(5);
                }
            }
            let mut ours = home.interface.pids();
            ours.extend(link.interface.pids());
            home.tick(root, link.busy(), link.freq, &ours);
            if home.interface.wpa.is_some() {
                powered_down = false;
            }
            if warm
                .as_ref()
                .is_some_and(|(o, until)| now >= *until || !system::alive(o))
            {
                warm = None;
            }
            if !home.enabled
                && !link.busy()
                && warm.is_none()
                && !powered_down
                && !system::external_radio_owner(&ours)
            {
                // rfkill leaves the driver loaded, avoiding BaseOS's SDIO initialization race.
                if output("rfkill", &["block", "wifi"]).is_ok() {
                    powered_down = true;
                }
            }
            tick_at = now + Duration::from_millis(500);
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    link.clear(1, "STOPPING");
    home.enable(false, root);
    let _ = fs::remove_file(socket);
    Ok(())
}

fn connect(root: &Path, run: &Path) -> std::io::Result<UnixStream> {
    if let Ok(s) = UnixStream::connect(run.join("control.sock")) {
        return Ok(s);
    }
    fs::create_dir_all(run)?;
    fs::set_permissions(run, fs::Permissions::from_mode(0o700))?;
    let log = OpenOptions::new()
        .create(true)
        .append(true)
        .mode(0o600)
        .open(run.join("service.log"))?;
    let binary = root.join("System/slot-services");
    let loader = Path::new("/lib/ld-linux-aarch64.so.1");
    let mut c = if loader.exists() {
        let mut c = Command::new(loader);
        c.arg(&binary);
        c
    } else {
        Command::new(&binary)
    };
    c.arg("--serve")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(log);
    use std::os::unix::process::CommandExt;
    unsafe {
        c.pre_exec(|| {
            libc::setsid();
            Ok(())
        });
    }
    let mut child = c.spawn()?;
    // Reap if it loses the startup lock; don't tie the daemon lifetime to this wrapper.
    for _ in 0..60 {
        if let Ok(s) = UnixStream::connect(run.join("control.sock")) {
            return Ok(s);
        }
        let _ = child.try_wait();
        std::thread::sleep(Duration::from_millis(50));
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::TimedOut,
        "service startup",
    ))
}
fn main() {
    let root = PathBuf::from(std::env::var_os("SLOT_ROOT").unwrap_or_else(|| "/mnt/sdcard".into()));
    let root = match fs::canonicalize(root) {
        Ok(root) => root,
        Err(_) => {
            eprintln!("slot-services: CARD_UNAVAILABLE");
            std::process::exit(1);
        }
    };
    let run = std::env::var_os("SLOT_SERVICES_RUN")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/run/slot-services"));
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args == ["--serve"] {
        if let Err(e) = serve(&root, &run) {
            eprintln!("slot-services: {e}");
            std::process::exit(1);
        }
        return;
    }
    if args.len() != 2 {
        eprintln!("usage: slot-services home on|off|reload|sleep|wake | time auto|manual | link warm|cool|host|join|down | service status|stop | wifi scan|wps|wpsstatus|wpsstop | web on|off | bt on|off|status|scan|list|pair-MAC|connect-MAC|disconnect-MAC|forget-MAC");
        std::process::exit(2);
    }
    let pid = std::env::var("SLOT_OWNER_PID")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or_else(std::process::id);
    let Some(owner) = system::identity(pid) else {
        std::process::exit(1);
    };
    let result = (|| -> std::io::Result<u8> {
        let mut s = connect(&root, &run)?;
        s.set_read_timeout(Some(Duration::from_secs(
            if args[0] == "link" && ["host", "join"].contains(&args[1].as_str()) {
                45
            } else if args[0] == "wifi" || args[0] == "bt" {
                // Bluetooth on loads the radio's firmware first: up to twelve seconds.
                20
            } else {
                8
            },
        )))?;
        s.set_write_timeout(Some(Duration::from_secs(2)))?;
        writeln!(
            s,
            "{VERSION} {} {owner} {} {}",
            config::hex(root.to_string_lossy().as_ref()),
            args[0],
            args[1]
        )?;
        let mut response = String::new();
        s.take(8192).read_to_string(&mut response)?;
        let code = response
            .split_whitespace()
            .next()
            .and_then(|s| s.parse().ok())
            .unwrap_or(1);
        if args[1] == "status"
            || args[0] == "wifi"
            || args[0] == "web"
            || args[0] == "bt"
            || (args[1] == "lan" && code == 0)
        {
            println!("{}", response.trim());
        } else if code != 0 {
            eprintln!("slot-services: {}", response.trim());
        }
        Ok(code)
    })();
    match result {
        Ok(code) => std::process::exit(code.into()),
        Err(e) => {
            eprintln!("slot-services: {e}");
            std::process::exit(1);
        }
    }
}
