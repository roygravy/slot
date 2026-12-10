//! The menu's list pages over the search screen: the Wi-Fi networks nearby and their
//! password, the networks saved, WPS, and the time zones.
use slot_input::Millis;
use slot_ui::{SearchScreen, WifiLegend};

use crate::label_search::{self, LabelSearch, Press};
use crate::link_radio::Seen;

const OPEN_MS: f32 = 160.0;
const CLOSE_MS: f32 = 120.0;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Kind {
    Nearby,
    Saved,
    Wps,
    Zones,
    RomManager,
    /// The joined network: its name and address, Y forgets it.
    Details,
    /// A password for a network chosen on the Network page; B goes back there.
    Password,
    /// Other...: a hidden network's name, then its password.
    Name,
    /// The password just typed being tried, or turned down.
    Checking,
}

/// The Other... row of the networks nearby.
const OTHER_KEY: &str = "\u{1}other";

pub struct Row {
    pub title: String,
    pub sub: String,
    /// What the row stands for: a network's name, a city.
    pub key: String,
    /// A network that wants a password.
    pub secure: bool,
}

enum Stage {
    Waiting,
    List(usize),
    Typing(Box<LabelSearch>, String),
    Confirm(usize),
    /// A sentence and a line under it: nothing found, or WPS waiting.
    Message(String, String),
}

pub enum Step {
    None,
    Close,
    Scan,
    Join {
        ssid: String,
        password: Option<String>,
    },
    Forget(String),
    WpsStop,
    Zone(String),
    RomManagerStop,
    /// A saved network chosen in My Networks: join it now.
    JoinSaved(String),
    /// B while a password was being tried: the network is let go.
    CancelJoin(String),
}

pub struct ListPage {
    pub kind: Kind,
    stage: Stage,
    rows: Vec<Row>,
    rev: u64,
    /// The ROM Manager's PIN, shown large.
    pin: Option<String>,
    /// The version this console runs, for the Manager page ("v1.4"); empty off a release.
    pub version: String,
    address: Option<String>,
    opened: Millis,
    closed: Option<(Millis, f32)>,
    /// The network whose password is typed or tried, and what was typed for it.
    joining: Option<(String, String)>,
    /// A hidden network, typed by name: no password means an open one.
    hidden: bool,
    /// The try failed: A types the password again.
    retry: bool,
    /// The password was taken: a check is drawn, then the page closes.
    taken: Option<Millis>,
    /// When the password went to be tried: the Wi-Fi sign turns into the spinner from then.
    checking_at: Millis,
}

const WPS_LINE: &str = "Press the WPS button on your router";

/// What the page shows, made into faces by the frontend.
pub struct Words {
    pub heading: String,
    pub typed: Option<String>,
    pub status: Option<String>,
    pub note: Option<String>,
    /// Large over the status: the ROM Manager's PIN.
    pub big: Option<String>,
    /// The ROM Manager's address with its PIN, as a QR code to scan.
    pub qr: Option<String>,
    pub rows: Vec<(String, String)>,
    /// Network names keep their own capitals.
    pub upper: bool,
    /// The status line is the page's subject, an address or a network, and shows larger.
    pub large_status: bool,
    /// WPS waiting: a Wi-Fi sign, the instruction large, the countdown under it.
    pub wps: bool,
    /// In the empty field instead of "Password".
    pub placeholder: Option<String>,
    /// A "do this" page laid out like an instruction booklet: WPS waiting, the Manager ready.
    pub guide: Option<GuideWords>,
}

/// The words of a "do this" page (see `slot_ui::Guide`).
pub struct GuideWords {
    pub lines: Vec<String>,
    pub small: String,
    pub heading: String,
    pub bullets: Vec<String>,
    /// The heading is the box's small print (the Manager), not a section label.
    pub small_print: bool,
    /// The page's help line in the foot.
    pub help: String,
    /// A red box of lines under the rest.
    pub caution: Vec<String>,
}

/// A signal in dBm, as a word.
pub fn strength(dbm: i32) -> &'static str {
    match dbm {
        d if d >= -55 => "Strong",
        d if d >= -70 => "Good",
        _ => "Weak",
    }
}

impl ListPage {
    fn new(kind: Kind, stage: Stage, rows: Vec<Row>, now: Millis) -> Self {
        ListPage {
            kind,
            stage,
            rows,
            rev: 0,
            pin: None,
            version: String::new(),
            address: None,
            opened: now,
            closed: None,
            joining: None,
            hidden: false,
            retry: false,
            taken: None,
            checking_at: 0,
        }
    }

    /// The keyboard for `ssid`'s password, from its row on the Network page.
    pub fn password(ssid: String, now: Millis) -> Self {
        let stage = Stage::Typing(Box::new(LabelSearch::password(now)), ssid.clone());
        let mut p = Self::new(Kind::Password, stage, Vec::new(), now);
        p.joining = Some((ssid, String::new()));
        p
    }

    /// Other...: the keyboard for a network's name.
    pub fn other_network(now: Millis) -> Self {
        let stage = Stage::Typing(Box::new(LabelSearch::password(now)), String::new());
        let mut p = Self::new(Kind::Name, stage, Vec::new(), now);
        p.hidden = true;
        p
    }

    /// The password is being tried: the spinner turns.
    pub fn spinning(&self) -> bool {
        self.kind == Kind::Checking && !self.retry && self.taken.is_none() && self.closed.is_none()
    }

    /// The password was right: the spinner makes way for a check, the page closes after it.
    pub fn password_taken(&mut self, now: Millis) {
        if self.kind == Kind::Checking && self.taken.is_none() {
            self.taken = Some(now);
            self.stage = Stage::Message("Password Correct".into(), "Joining the network".into());
            self.rev += 1;
        }
    }

    /// The password screen, tried or turned down: it shows no Wi-Fi sign.
    pub fn checking(&self) -> bool {
        self.kind == Kind::Checking
    }

    /// When the password went to be tried, while it still is (or was taken).
    pub fn checking_since(&self) -> Option<Millis> {
        (self.kind == Kind::Checking && !self.retry && self.closed.is_none())
            .then_some(self.checking_at)
    }

    /// When the password was taken, for the check drawn on the page.
    pub fn taken(&self) -> Option<Millis> {
        self.taken.filter(|_| self.closed.is_none())
    }

    /// The network whose password is being tried.
    pub fn trying(&self) -> Option<&str> {
        (self.kind == Kind::Checking && !self.retry)
            .then(|| self.joining.as_ref().map(|(s, _)| s.as_str()))
            .flatten()
    }

    /// The password was turned down: say so, and A types it again.
    pub fn wrong_password(&mut self) {
        self.failed("Wrong Password", "Check it and type it again");
    }

    /// Nothing came of it in time.
    pub fn could_not_connect(&mut self) {
        self.failed("Could Not Connect", "Move closer to the router");
    }

    fn failed(&mut self, line: &str, note: &str) {
        if self.kind == Kind::Checking {
            self.retry = true;
            self.stage = Stage::Message(line.into(), note.into());
            self.rev += 1;
        }
    }

    /// Scanning, until `scanned` brings what was heard.
    pub fn nearby(now: Millis) -> Self {
        Self::new(Kind::Nearby, Stage::Waiting, Vec::new(), now)
    }

    pub fn saved(names: Vec<String>, current: Option<&str>, now: Millis) -> Self {
        let rows: Vec<Row> = names
            .into_iter()
            .map(|n| Row {
                sub: if current == Some(n.as_str()) {
                    "Connected"
                } else {
                    "Saved"
                }
                .into(),
                title: n.clone(),
                key: n,
                secure: false,
            })
            .collect();
        let stage = if rows.is_empty() {
            Stage::Message(
                "No networks saved".into(),
                "Pick one on the Network page".into(),
            )
        } else {
            Stage::List(0)
        };
        Self::new(Kind::Saved, stage, rows, now)
    }

    pub fn details(name: String, address: Option<String>, now: Millis) -> Self {
        let note = match address {
            Some(a) => format!("Connected · {a}"),
            None => "Connected".into(),
        };
        let row = Row {
            title: name.clone(),
            sub: String::new(),
            key: name.clone(),
            secure: false,
        };
        Self::new(Kind::Details, Stage::Message(name, note), vec![row], now)
    }

    pub fn wps(now: Millis) -> Self {
        Self::new(Kind::Wps, Self::wps_message(120), Vec::new(), now)
    }

    /// The ROM Manager's address and PIN, once the console has them.
    pub fn rom_manager(now: Millis) -> Self {
        Self::new(
            Kind::RomManager,
            Stage::Message("Starting...".into(), "Getting the web page ready".into()),
            Vec::new(),
            now,
        )
    }

    /// The page is up at `address`, or could not be started.
    pub fn rom_manager_ready(&mut self, page: Option<crate::link_radio::ManagerPage>) {
        if self.kind != Kind::RomManager {
            return;
        }
        self.stage = match page {
            Some(page) => {
                self.pin = Some(page.pin);
                // The QR code keeps the IP: it works on every phone and router. The name is
                // what a person types; the IP is there for when it does not load.
                self.address = Some(page.address.clone());
                match page.named {
                    Some(named) => Stage::Message(
                        named.trim_start_matches("http://").to_owned(),
                        format!(
                            "Scan the code, or open the address or {}",
                            page.address.trim_start_matches("http://")
                        ),
                    ),
                    None => Stage::Message(
                        page.address,
                        "Scan the code, or open the address and enter the PIN".into(),
                    ),
                }
            }
            None => Stage::Message(
                "Not connected".into(),
                "Join a network first, then try again".into(),
            ),
        };
        self.rev += 1;
    }

    /// An update came down while the page is open: the note says so until it is installed.
    /// True the moment the note first says so.
    pub fn rom_manager_update(&mut self, version: &str) -> bool {
        let Stage::Message(address, note) = &self.stage else {
            return false;
        };
        if self.kind != Kind::RomManager || self.address.is_none() {
            return false;
        }
        let ready = format!("Update {version} ready · install it from the web page");
        if *note == ready {
            return false;
        }
        self.stage = Stage::Message(address.clone(), ready);
        self.rev += 1;
        true
    }

    fn wps_message(secs: u64) -> Stage {
        Stage::Message(
            WPS_LINE.into(),
            format!("Waiting · {}:{:02}", secs / 60, secs % 60),
        )
    }

    /// The cities, each with its offset now, the current one chosen.
    pub fn zones(rows: Vec<(String, String)>, at: usize, now: Millis) -> Self {
        let rows = rows
            .into_iter()
            .map(|(city, offset)| Row {
                title: city.clone(),
                sub: offset,
                key: city,
                secure: false,
            })
            .collect();
        Self::new(Kind::Zones, Stage::List(at), rows, now)
    }

    pub fn scanned(&mut self, seen: Option<Vec<Seen>>, current: Option<&str>) {
        if self.kind != Kind::Nearby || !matches!(self.stage, Stage::Waiting) {
            return;
        }
        self.rev += 1;
        let Some(seen) = seen.filter(|s| !s.is_empty()) else {
            self.stage = Stage::Message("No networks found".into(), "Move closer to the router.".into());
            return;
        };
        self.rows = seen
            .into_iter()
            .map(|s| {
                let sub = if current == Some(s.ssid.as_str()) {
                    "Connected".to_owned()
                } else {
                    format!(
                        "{} · {}",
                        if s.secure { "Secured" } else { "Open" },
                        strength(s.signal)
                    )
                };
                Row {
                    title: s.ssid.clone(),
                    sub,
                    key: s.ssid,
                    secure: s.secure,
                }
            })
            .collect();
        // Last, a network that does not show itself: its name typed.
        self.rows.push(Row {
            title: "Other...".into(),
            sub: "Type the name of a hidden network".into(),
            key: OTHER_KEY.into(),
            secure: false,
        });
        self.stage = Stage::List(0);
    }

    pub fn wps_waiting(&mut self, secs: u64) {
        if self.kind == Kind::Wps {
            self.stage = Self::wps_message(secs);
            self.rev += 1;
        }
    }

    pub fn rev(&self) -> u64 {
        match &self.stage {
            Stage::Typing(k, _) => self.rev.wrapping_add(k.rev() << 20),
            _ => self.rev,
        }
    }

    pub fn screen(&self, now: Millis) -> SearchScreen {
        match &self.stage {
            Stage::Waiting => SearchScreen::Searching,
            Stage::List(at) => SearchScreen::Results { at: *at },
            Stage::Typing(k, _) => k.screen(now),
            Stage::Confirm(_) | Stage::Message(..) => SearchScreen::Nothing,
        }
    }

    pub fn legend(&self) -> Option<WifiLegend> {
        Some(match (&self.stage, self.kind) {
            (Stage::Typing(..), _) => return None,
            (Stage::Confirm(_), _) => WifiLegend::Confirm,
            (_, Kind::Checking) if self.retry => WifiLegend::Retry,
            (_, Kind::Checking) => WifiLegend::Wps,
            (_, Kind::Wps) => WifiLegend::Wps,
            (_, Kind::RomManager) => WifiLegend::Back,
            (_, Kind::Details) => WifiLegend::Saved,
            (Stage::Message(..), Kind::Nearby) => WifiLegend::Nearby,
            (Stage::Message(..), _) => WifiLegend::Back,
            (_, Kind::Nearby) => WifiLegend::Nearby,
            (_, Kind::Saved) => WifiLegend::Saved,
            (_, Kind::Zones) => WifiLegend::Zones,
            (_, Kind::Password | Kind::Name) => WifiLegend::Back,
        })
    }

    pub fn words(&self) -> Words {
        let mut w = Words {
            heading: String::new(),
            typed: None,
            status: None,
            note: None,
            big: self.pin.clone(),
            qr: self
                .pin
                .as_ref()
                .zip(self.address.as_ref())
                .map(|(pin, address)| {
                    // The PIN rides along after the #, so scanning signs in at once; it never
                    // leaves the phone in a request.
                    format!("{address}/#pin={pin}")
                }),
            rows: self
                .rows
                .iter()
                .map(|r| (r.title.clone(), r.sub.clone()))
                .collect(),
            upper: self.kind == Kind::Zones,
            // Every message screen's line at one size, the Manager's "Starting..." as well as
            // its address; only a list's heading stays small.
            large_status: matches!(self.stage, Stage::Message(..) | Stage::Confirm(_)),
            wps: matches!(self.kind, Kind::Wps | Kind::Checking)
                && matches!(self.stage, Stage::Message(..)),
            placeholder: (self.kind == Kind::Name).then(|| "Network name".to_owned()),
            guide: None,
        };
        match &self.stage {
            Stage::Waiting => w.heading = "Networks Nearby".into(),
            Stage::List(_) => {
                w.heading = match self.kind {
                    Kind::Nearby => "Networks Nearby",
                    Kind::Saved => "My Networks",
                    Kind::Zones => "Time Zone",
                    _ => "",
                }
                .into();
                w.status = Some(
                    match self.kind {
                        Kind::Nearby => "Networks Nearby",
                        Kind::Saved => "My Networks",
                        Kind::Wps => "WPS",
                        Kind::Zones => "Time Zone",
                        Kind::RomManager => "GRAVY Manager",
                        Kind::Details | Kind::Password | Kind::Name | Kind::Checking => "Wi-Fi",
                    }
                    .into(),
                )
            }
            Stage::Typing(k, _) if self.kind == Kind::Name => {
                w.heading = "Other Network".into();
                w.typed = Some(k.text().to_owned()).filter(|t| !t.is_empty());
            }
            Stage::Typing(k, ssid) => {
                w.heading = format!("Password · {ssid}");
                w.typed = Some(k.text().to_owned()).filter(|t| !t.is_empty());
            }
            Stage::Confirm(at) => {
                w.heading = match self.kind {
                    Kind::Details => "Wi-Fi",
                    _ => "My Networks",
                }
                .into();
                w.status = Some(format!("Forget {}?", self.rows[*at].title));
                w.note = Some("Its password is removed from the card".into());
            }
            Stage::Message(line, note) => {
                w.heading = match self.kind {
                    Kind::Wps => "WPS",
                    Kind::RomManager => "GRAVY Manager",
                    Kind::Saved => "My Networks",
                    Kind::Checking => self.joining.as_ref().map_or("Wi-Fi", |(s, _)| s.as_str()),
                    Kind::Details => "Wi-Fi",
                    _ => "Networks Nearby",
                }
                .into();
                w.status = Some(line.clone());
                w.note = Some(note.clone()).filter(|n| !n.is_empty());
                w.guide = self.guide(line, note);
            }
        }
        w
    }

    /// WPS while it waits and the Manager once it runs read as booklet pages: what to do in a
    /// framed box, then a short list (ontwerpregels.md, Uitlegpagina's).
    fn guide(&self, line: &str, note: &str) -> Option<GuideWords> {
        match self.kind {
            // The same old booklet's front page as the Manager (Roy 17-nov).
            Kind::Wps if line == WPS_LINE => Some(GuideWords {
                lines: vec![
                    "WPS connects the console to your network without a password.".into(),
                    "".into(),
                    "(1) Press the WPS button on your router.".into(),
                    "(2) Keep this page open.".into(),
                    "(3) The console joins the network within".into(),
                    "  two minutes. This page then closes.".into(),
                ],
                small: String::new(),
                heading: "If the console does not connect:".into(),
                bullets: vec![
                    "Check that Wi-Fi is ON on the router.".into(),
                    "Move the console closer to the router.".into(),
                    "Select your network under Other Networks (page 9).".into(),
                ],
                small_print: true,
                help: "Press B to stop.".into(),
                caution: vec!["Some routers need the WPS button held for 3 seconds.".into()],
            }),
            Kind::RomManager => {
                // While the page starts it is already there, the spinner where the code
                // comes (Roy 28-nov: a dummy page); not connected says so instead.
                if self.address.is_none() && line != "Starting..." {
                    return None;
                }
                let address = self.address.as_deref().unwrap_or("");
                let ip = address.trim_start_matches("http://").trim_end_matches('/');
                // The message line is gravy.local when mDNS answers for it, else the IP.
                let shown = line.trim_start_matches("http://").trim_end_matches('/');
                // As the manual's "How to Use" page (Manager A): the steps, what it does, where
                // else to go; an update waiting takes that last line's place.
                let small = if address.is_empty() {
                    String::new()
                } else if note.starts_with("Update") {
                    note.to_owned()
                } else if shown != ip {
                    format!("Or type {shown} or {ip} in your browser.")
                } else {
                    format!("Or type {ip} in your browser.")
                };
                Some(GuideWords {
                    lines: vec![
                        "Connect to Wi-Fi first (see page 7).".into(),
                        "Scan the code with your phone's camera.".into(),
                        "The Gravy Manager opens in your browser.".into(),
                        "It is on whenever Wi-Fi is connected.".into(),
                        "The console stays awake while it is open.".into(),
                    ],
                    small,
                    heading: "With the Gravy Manager you can:".into(),
                    bullets: vec![
                        "add and remove games".into(),
                        "change cart labels".into(),
                        "save your screenshots".into(),
                        "update slot.".into(),
                    ],
                    small_print: true,
                    help: String::new(),
                    caution: Vec::new(),
                })
            }
            _ => None,
        }
    }

    pub fn openness(&self, now: Millis) -> f32 {
        match self.closed {
            Some((at, from)) => (from - now.saturating_sub(at) as f32 / CLOSE_MS).max(0.0),
            None => (now.saturating_sub(self.opened) as f32 / OPEN_MS).min(1.0),
        }
    }

    pub fn closing(&self) -> bool {
        self.closed.is_some()
    }

    pub fn finished(&self, now: Millis) -> bool {
        self.closed.is_some() && self.openness(now) <= 0.0
    }

    pub fn close(&mut self, now: Millis) -> Step {
        if self.closed.is_none() {
            self.closed = Some((now, self.openness(now)));
        }
        match self.kind {
            Kind::Wps => Step::WpsStop,
            Kind::RomManager => Step::RomManagerStop,
            _ => Step::Close,
        }
    }

    pub fn press(&mut self, press: Press, now: Millis) -> Step {
        if self.closed.is_some() {
            return Step::None;
        }
        if press == Press::Exit {
            return self.close(now);
        }
        self.rev += 1;
        let n = self.rows.len();
        match &mut self.stage {
            Stage::Typing(k, ssid) => {
                let ssid = ssid.clone();
                // A hidden network with nothing typed for its password is an open one.
                let open = press == Press::Search
                    && self.hidden
                    && self.kind == Kind::Password
                    && k.text().is_empty();
                let step = match open {
                    true => label_search::Step::Search(0, String::new()),
                    false => k.press(press, now),
                };
                match step {
                    // Other...: the name typed, now its password.
                    label_search::Step::Search(..) if self.kind == Kind::Name => {
                        let name = k.text().trim().to_owned();
                        if name.is_empty() {
                            return Step::None;
                        }
                        self.kind = Kind::Password;
                        self.joining = Some((name.clone(), String::new()));
                        self.stage = Stage::Typing(Box::new(LabelSearch::password(now)), name);
                        Step::None
                    }
                    // From the Network page: the password is tried on its own screen.
                    label_search::Step::Search(..) if self.kind == Kind::Password => {
                        let typed = k.text().to_owned();
                        let password = match (self.hidden, typed.is_empty()) {
                            (true, true) => None,
                            _ => Some(typed.clone()),
                        };
                        self.joining = Some((ssid.clone(), typed));
                        self.kind = Kind::Checking;
                        self.checking_at = now;
                        self.taken = None;
                        self.retry = false;
                        self.stage = Stage::Message(
                            "Checking Password".into(),
                            "This takes a few seconds".into(),
                        );
                        Step::Join { ssid, password }
                    }
                    label_search::Step::Search(..) => {
                        let password = k.text().to_owned();
                        self.close(now);
                        Step::Join {
                            ssid,
                            password: Some(password),
                        }
                    }
                    label_search::Step::Close if matches!(self.kind, Kind::Password | Kind::Name) => {
                        self.close(now)
                    }
                    label_search::Step::Close => {
                        let at = self.rows.iter().position(|r| r.key == ssid).unwrap_or(0);
                        self.stage = Stage::List(at);
                        Step::None
                    }
                    _ => Step::None,
                }
            }
            Stage::Confirm(at) => {
                let at = *at;
                match press {
                    Press::Choose if self.kind == Kind::Details => {
                        let ssid = self.rows.remove(at).key;
                        self.close(now);
                        Step::Forget(ssid)
                    }
                    Press::Back if self.kind == Kind::Details => {
                        let name = self.rows[at].title.clone();
                        self.stage = Stage::Message(name, "Connected".into());
                        Step::None
                    }
                    Press::Choose => {
                        let ssid = self.rows.remove(at).key;
                        self.stage = if self.rows.is_empty() {
                            Stage::Message("No networks saved".into(), "Pick one on the Network page".into())
                        } else {
                            Stage::List(at.min(self.rows.len() - 1))
                        };
                        Step::Forget(ssid)
                    }
                    Press::Back => {
                        self.stage = Stage::List(at);
                        Step::None
                    }
                    _ => Step::None,
                }
            }
            Stage::List(at) => match press {
                Press::Up => {
                    *at = if *at == 0 { n - 1 } else { *at - 1 };
                    Step::None
                }
                Press::Down => {
                    *at = (*at + 1) % n.max(1);
                    Step::None
                }
                Press::Back => self.close(now),
                Press::Space if self.kind == Kind::Nearby => self.rescan(),
                Press::Space if self.kind == Kind::Saved => {
                    self.stage = Stage::Confirm(*at);
                    Step::None
                }
                Press::Choose => {
                    if self.kind == Kind::Nearby && self.rows[*at].key == OTHER_KEY {
                        *self = ListPage::other_network(now);
                        return Step::None;
                    }
                    let row = &self.rows[*at];
                    match self.kind {
                        Kind::Nearby if row.secure => {
                            let ssid = row.key.clone();
                            self.stage = Stage::Typing(Box::new(LabelSearch::password(now)), ssid);
                            Step::None
                        }
                        Kind::Nearby => {
                            let ssid = row.key.clone();
                            self.close(now);
                            Step::Join {
                                ssid,
                                password: None,
                            }
                        }
                        Kind::Zones => {
                            let city = row.key.clone();
                            self.close(now);
                            Step::Zone(city)
                        }
                        Kind::Saved => {
                            let ssid = row.key.clone();
                            self.close(now);
                            Step::JoinSaved(ssid)
                        }
                        _ => Step::None,
                    }
                }
                _ => Step::None,
            },
            Stage::Message(..) if self.kind == Kind::Checking => match press {
                Press::Choose if self.retry => {
                    let (ssid, typed) = self.joining.clone().unwrap_or_default();
                    self.kind = Kind::Password;
                    self.stage = Stage::Typing(Box::new(LabelSearch::password_again(&typed, now)), ssid);
                    Step::None
                }
                Press::Back if self.retry => self.close(now),
                Press::Back => {
                    let ssid = self.joining.clone().map(|(s, _)| s).unwrap_or_default();
                    self.close(now);
                    Step::CancelJoin(ssid)
                }
                _ => Step::None,
            },
            Stage::Waiting | Stage::Message(..) => match press {
                Press::Back => self.close(now),
                Press::Space if self.kind == Kind::Details => {
                    self.stage = Stage::Confirm(0);
                    Step::None
                }
                Press::Space if self.kind == Kind::Nearby => self.rescan(),
                _ => Step::None,
            },
        }
    }

    fn rescan(&mut self) -> Step {
        self.stage = Stage::Waiting;
        self.rows.clear();
        Step::Scan
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seen(s: &str, secure: bool) -> Seen {
        Seen {
            ssid: s.into(),
            signal: -50,
            secure,
        }
    }

    #[test]
    fn a_secured_network_asks_its_password_and_start_joins_with_it() {
        let mut p = ListPage::nearby(0);
        p.scanned(
            Some(vec![seen("Open Cafe", false), seen("KPN", true)]),
            None,
        );
        p.press(Press::Down, 1);
        p.press(Press::Choose, 2);
        assert!(matches!(p.screen(3), SearchScreen::Keyboard { .. }));
        assert_eq!(p.words().heading, "Password · KPN");
        for _ in 0..8 {
            p.press(Press::Choose, 4);
        }
        match p.press(Press::Search, 5) {
            Step::Join { ssid, password } => {
                assert_eq!(ssid, "KPN");
                assert_eq!(password.as_deref(), Some("qqqqqqqq"));
            }
            _ => panic!("START did not join"),
        }
    }

    #[test]
    fn an_open_network_joins_at_once_and_b_on_the_keyboard_goes_back_to_the_list() {
        let mut p = ListPage::nearby(0);
        p.scanned(Some(vec![seen("KPN", true), seen("Open", false)]), None);
        p.press(Press::Choose, 1);
        p.press(Press::Back, 2);
        assert!(matches!(p.screen(3), SearchScreen::Results { at: 0 }));
        p.press(Press::Down, 4);
        assert!(matches!(
            p.press(Press::Choose, 5),
            Step::Join { password: None, .. }
        ));
    }

    #[test]
    fn y_asks_before_a_saved_network_is_forgotten() {
        let mut p = ListPage::saved(vec!["A".into(), "B".into()], Some("A"), 0);
        p.press(Press::Down, 1);
        p.press(Press::Space, 2);
        assert_eq!(p.words().status.as_deref(), Some("Forget B?"));
        assert!(matches!(p.press(Press::Choose, 3), Step::Forget(s) if s == "B"));
        assert_eq!(p.words().rows.len(), 1);
    }

    #[test]
    fn nothing_heard_says_so_and_y_scans_again() {
        let mut p = ListPage::nearby(0);
        p.scanned(Some(Vec::new()), None);
        assert_eq!(p.words().status.as_deref(), Some("No networks found"));
        assert!(matches!(p.press(Press::Space, 1), Step::Scan));
        assert!(matches!(p.screen(2), SearchScreen::Searching));
    }
}
