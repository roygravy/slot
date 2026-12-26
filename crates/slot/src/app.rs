
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use slot_gfx::{Canvas, Layout, OUT_H, OUT_W};
use slot_input::{Action, Btn, MENU_DOUBLE_TAP_MS, MUTE_CHORD_MS};
use slot_power::{Battery, Charge, LedState, LidPolicy, Power, Woke};

use crate::buzz::Buzz;
use slot_retro::LinkChannel;
use slot_store::{
    format_stamp, read_slot_state, scan, write_slot_state, BezelPick, Cart, Core, FavoriteMark,
    GbPalette, NesColors, Platform, Recent, Shader, SlotState, StateEntry, StateRing, TvCable,
    WallpaperPick, WallpaperTint, AUTO_SLEEP_OPTIONS_SECS, BLUE_LIGHT_MAX, BRIGHTNESS_MAX, DIM_MAX,
    DEEP_SLEEP_OPTIONS_MINS, FF_SPEEDS, VOLUME_MAX,
};
use slot_ui::{
    board_from, board_x, board_zoom, cart_box, draw_footer, draw_ground,
    draw_slot_name, ease, foot_y, footer_ink, grown, lid_from, lift_of, on_board,
    repeat_gap, shelf_cart_at, ClockPicker, Draw, FfState, Hud, HudKind, Icon, LinkBadge, Millis,
    Mould, Placed, Polaroids, QuickMenu, QuickMenuFaces, QuickRow, QuickValue, Refusal, Shelf,
    SlotChrome, TexId, TimeZone, Toast, BOARD_W, CART_W, CHIP_H, CHIP_U, CHIP_V, CHIP_W,
    HINT_EDGE, HINT_H, HOP_LIFT, REPEAT_DELAY_MS, SHADOW_H, SHADOW_W, SOCKET_H, SOCKET_U, SOCKET_V,
    SOCKET_W, TURN_PAD,
};

use crate::audio::Sfx;
use crate::core_picker::{Chip, CorePicker, Outcome, Press};
use crate::label_search::{self, LabelSearch};
use crate::link_kind::{link_carried, link_kind, serial_option, LinkKind};
use crate::link_radio::{
    radio_jobs, BtAnswer, BtDevice, BtJob, LinkRole, RadioJob, RadioJobs, Seen, WifiAnswer, WifiJob,
};
use crate::list_page::{self, ListPage};
use crate::link_screen::LinkSprites;
use crate::link_start::{link_port, LinkFail, LinkProgress, LinkStarter, LinkStep};
use crate::loading_mark::LoadingMark;
use crate::persist::{self, Snapshot};
use crate::shell_picker::{self, ShellPicker};
use crate::video_mode::{self, VideoMode};

pub const INSERT_S: f32 = 0.73;
/// The GBA's lid, held up in the core picker, breathes as the shelf's middle cart does.
/// Extra wait after the tap threshold before the power-off bar shows.
const POWER_BAR_DELAY_MS: Millis = 300;
const LID_SWAY: f32 = 0.016;
const LID_SWAY_S: f32 = 3.4;
const LID_BOB: f32 = 2.0;
/// The open cart's own float under it: a little deeper, a beat behind (xe1).
const BOARD_BOB: f32 = 2.5;
const BOARD_LAG: f32 = 1.9;
/// How far the open cart's shadow falls on the studio ground.
const BOARD_DROP_RISE: f32 = 10.0;
/// How long the screenshot flash takes to fade, and how close a volume step must come
/// before POWER to be undone.
const SHOT_FLASH_MS: Millis = 280;
const SHOT_CHORD_MS: Millis = 400;
/// How long the full-screen picture keeps its hints before they fade.
const SHOT_HINTS_MS: Millis = 2000;
const INSERT_HOLD_S: f32 = 0.28;

pub const SEATED_AT: f32 = INSERT_S - INSERT_HOLD_S;

pub const EJECT_S: f32 = SEATED_AT;

const EJECT_HOLD_S: f32 = 0.25;
/// The power switch slides on, locking the pak, just after it is seated, well before the
/// screen comes on; it slides off again in the hold before the pak comes out.
const POWER_LOCK_AFTER_S: f32 = 0.03;
const POWER_LOCK_S: f32 = 0.2;
const POWER_UNLOCK_BEFORE_S: f32 = 0.2;

pub const IN_GAME_MENU: Layout = Layout::Native;
/// How long an achievement's unlock bar stays.
const RA_TOAST_MS: Millis = 4000;
const RATIO_NOTE_MS: Millis = 1800;
/// The in-game menu fading out behind the manual coming in.
/// The in-game menu's fade in and out.
const MENU_FADE_MS: f32 = 140.0;

const POWER_ON_S: f32 = 0.22;

const POWER_OFF_S: f32 = 0.16;

const VOLUME_STEP: u8 = 5;

const AUTOSAVE_MS: Millis = 60_000;
/// Light Sleep never comes sooner than this while a game is playing.
const GAME_SLEEP_MIN_MS: Millis = 10 * 60_000;
const SETTLED_MS: Millis = 10_000;
const RESUME_MS: Millis = 300_000;
const CARD_CHECK_MS: Millis = 2_000;

const BATTERY_CRITICAL: u8 = 5;

const BATTERY_POLL_MS: Millis = 10_000;
const MENU_REVEAL_MS: Millis = 180;
/// The explain page of a screen of its own: just long enough to be drawn once, its turn then
/// goes on while the manual drops (ms).
const CAL_GO_MS: u64 = 30;
const GAME_EXPLAIN_GO_MS: u64 = CAL_GO_MS;
/// How long the camera takes to close in on the Super Game Boy once it is in.
const SGB_ZOOM_MS: f32 = 900.0;
/// The Super Game Boy 2 takes the same camera time and then a fade of its cart into its band.
const SGB_ZOOM_MS_FADED: f32 = 1200.0;
/// The share of that longer zoom the camera moves in; the rest is the fade.
const SGB_CAMERA_PART: f32 = 0.75;
/// The camera pulling back out of the Super Game Boy: off at once, landing softly on the SNES.
const SGB_UNZOOM_MS: f32 = 700.0;
/// How much of the Super Game Boy 2's way out goes to its band fading back into the cart.
const SGB_UNZOOM_FADE: f32 = 0.25;

const CHARGE_POLL_MS: Millis = 1_000;
const HEADPHONES_POLL_MS: Millis = 500;

const BATTERY_LOW: u8 = 20;

pub const LINK_LOST_MS: Millis = 2000;

const PLAY_HOLD_MS: Millis = 500;

const SHUTDOWN_SHOW_MS: Millis = 250;

/// Asleep this long, saves on the card and Wi-Fi let go, the console sleeps deep; the
/// green light then blinks out over two more seconds.
const DEEP_SLEEP_AFTER_MS: Millis = 500;

/// Just back from the deep sleep: the press that woke it may still arrive as input.
const WAKE_QUIET_MS: Millis = 1_500;


const SLOT_NAME_IN_MS: Millis = 200;
const SLOT_NAME_HOLD_MS: Millis = 1200;
const SLOT_NAME_OUT_MS: Millis = 800;
const SLOT_NAME_ALPHA: f32 = 1.0;

/// The console name's fade (in, hold, out), unshaped: the letters and fading titles share it.
fn name_level(t: Millis) -> f32 {
    if t < SLOT_NAME_IN_MS {
        t as f32 / SLOT_NAME_IN_MS as f32
    } else if t < SLOT_NAME_IN_MS + SLOT_NAME_HOLD_MS {
        1.0
    } else {
        let out = t - SLOT_NAME_IN_MS - SLOT_NAME_HOLD_MS;
        1.0 - (out as f32 / SLOT_NAME_OUT_MS as f32).min(1.0)
    }
}
const CORE_LEGEND_Y: f32 = 386.0;
const LINK_TEXT_Y: f32 = 44.0;
pub const LINK_SCRIM: [f32; 4] = [0.0, 0.0, 0.0, 0.5];
/// How far the held-up lid's shadow falls, as a cart lifted this high on the shelf.
const LID_DROP_RISE: f32 = 26.0;
const FACES_WAIT_MS: Millis = 1500;


const CLOCK_FLOOR: i64 = 1_577_836_800;

struct LinkSession {
    client_id: u16,
    lost_at: Option<Millis>,
}

struct LinkStarting {
    starter: LinkStarter,
    client_id: u16,
}

struct Reload {
    stem: String,
    role: LinkRow,
    cancelled: bool,
    from: LinkKind,
    from_serial: &'static str,
    fallback: bool,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum GameMenu {
    Pick(LinkRow),
    Working {
        role: LinkRow,
        step: LinkStep,
        since: Millis,
    },
    Linked {
        role: LinkRow,
        worked: Millis,
        since: Millis,
        opened: bool,
    },
    Failed {
        role: LinkRow,
        fail: LinkFail,
        worked: Millis,
        since: Millis,
    },
    Unplug {
        role: LinkRow,
        since: Millis,
    },
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum LinkRow {
    Host,
    Join,
}

impl LinkRow {
    pub const ALL: [LinkRow; 2] = [LinkRow::Host, LinkRow::Join];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn text(self) -> &'static str {
        match self {
            LinkRow::Host => "Host",
            LinkRow::Join => "Join",
        }
    }

    pub fn role(self) -> LinkRole {
        match self {
            LinkRow::Host => LinkRole::Host,
            LinkRow::Join => LinkRole::Join,
        }
    }

    pub fn client_id(self) -> u16 {
        match self {
            LinkRow::Host => 0,
            LinkRow::Join => 1,
        }
    }

    pub fn other(self) -> LinkRow {
        match self {
            LinkRow::Host => LinkRow::Join,
            LinkRow::Join => LinkRow::Host,
        }
    }

    pub fn from_client_id(id: u16) -> LinkRow {
        if id == 0 {
            LinkRow::Host
        } else {
            LinkRow::Join
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum LinkLegend {
    Cancel,
    Mode,
    Swap,
    Link,
    Ok,
    Back,
    EndLink,
}

impl LinkLegend {
    pub const ALL: [LinkLegend; 7] = [
        LinkLegend::Cancel,
        LinkLegend::Mode,
        LinkLegend::Swap,
        LinkLegend::Link,
        LinkLegend::Ok,
        LinkLegend::Back,
        LinkLegend::EndLink,
    ];

    pub fn index(self) -> usize {
        self as usize
    }
}

pub const LINKED_HOLD_MS: Millis = 1000;

pub const UNPLUG_HOLD_MS: Millis = 420;

#[derive(Debug)]
pub enum Phase {
    SetClock {
        /// Night Shift's From or To, when the clock sets one of those instead of the time.
        night: Option<QuickRow>,
        picker: ClockPicker,
        seed: i64,
        from_menu: bool,
    },
    Shelf,
    QuickMenu {
        row: QuickRow,
    },
    Inserting {
        cart: String,
        t: f32,
        core_ready: bool,
        resumed: bool,
        clean: bool,
    },
    Playing {
        cart: String,
    },
    Ejecting {
        cart: String,
        t: f32,
    },
    Polaroids {
        cart: String,
    },
    About,
    /// Screen Calibration: the panel's colours set by eye with the buttons.
    ScreenColors,
    /// The manual's page before it: what the settings do, A starts the picture. Also Game
    /// Settings' page (`explain_row` says which).
    ScreenColorsPage,
    /// Game Settings from the main menu (Roy 28-nov): the console's own menu, as in a game,
    /// over the last picture of that console; L1/R1 change console.
    GameSettings {
        console: Platform,
    },
    Buttons {
        page: usize,
    },
    Doze {
        cart: Option<String>,
    },
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
enum Rack {
    Recents,
    /// Games laid out ready to play (sh2), under a spotlight (sh10).
    Deck,
    Favorites,
    Of(Platform),
    /// The Sonic carts that go into Sonic & Knuckles, while it is in.
    LockOn,
}

impl Rack {
    fn platform(self) -> Option<Platform> {
        match self {
            Rack::Of(p) => Some(p),
            Rack::Recents | Rack::Deck | Rack::Favorites => None,
            Rack::LockOn => Some(Platform::Md),
        }
    }

    fn key(self) -> String {
        match self {
            Rack::Recents => "recents".into(),
            Rack::Deck => "deck".into(),
            Rack::Favorites => "favorites".into(),
            Rack::LockOn => "md".into(),
            Rack::Of(p) => p.dir_name().to_ascii_lowercase(),
        }
    }

    fn name(self) -> &'static str {
        match self {
            Rack::Recents => "Recents",
            Rack::Deck => "Deck",
            Rack::Favorites => "Favorites",
            Rack::LockOn => Platform::Md.name(),
            Rack::Of(p) => p.name(),
        }
    }
}

/// The shelves the Start Shelf row can fix the console on.
const START_SHELVES: [(&str, QuickValue); 10] = [
    ("recents", QuickValue::StartRecents),
    ("deck", QuickValue::StartDeck),
    ("favorites", QuickValue::StartFavorites),
    ("gb", QuickValue::StartGb),
    ("gbc", QuickValue::StartGbc),
    ("gba", QuickValue::StartGba),
    ("nes", QuickValue::StartNes),
    ("snes", QuickValue::StartSnes),
    ("md", QuickValue::StartMd),
    ("psx", QuickValue::StartPsx),
];

const RECENTS_AT: usize = 0;
const DECK_AT: usize = 1;
const FAVORITES_AT: usize = 2;

pub struct App {
    phase: Phase,
    /// Calibrate Screen stands on the Calibration tab, not on the contents page.
    calib_tab: bool,
    /// On the contents: which page of General or Wi-Fi & Bluetooth is focused.
    contents_sub: usize,
    shelves: Vec<(Rack, Shelf)>,
    shelf_at: usize,
    /// The shelf just changed away from, while its carts are still going off.
    shelf_leaving: Option<usize>,
    orphaned: Vec<TexId>,
    /// Games changed from GRAVY Manager while no shelf was showing: the shelves refill when it is.
    manager_rescan: bool,
    play_held: Option<Millis>,
    held_dir: Option<(Btn, Millis, usize)>,
    refusal: Option<Refusal>,
    /// The panel's colours set by eye (General > Screen Calibration).
    calibrate: crate::calibrate::Calibrate,
    refused_from: Option<f32>,
    /// Per mould, in `Mould::ALL` order: a pak's drop shadow on a shallow slot.
    perch_shadows: Option<[TexId; Mould::ALL.len()]>,
    /// When POWER went down, while it is held towards powering off.
    power_held_since: Option<Millis>,
    core_picker: Option<CorePicker>,
    shell_picker: Option<ShellPicker>,
    shell_picker_faces: Option<slot_ui::ShellPickerFaces>,
    /// A cart whose label the shell picker asked for, for the frontend to fetch.
    label_ask: Option<Cart>,
    /// The versions look-up the disc studio makes on opening is not announced when it finds none.
    versions_auto: bool,
    /// The studio's label tab asked for this cart's versions of its label: its own, or those of
    /// the game a search picked.
    versions_ask: Option<(Cart, Option<u64>)>,
    /// The label tab's search by name, over the studio while it is open.
    label_search: Option<LabelSearch>,
    /// A search asked for: its number, the words and the shelf, for the frontend to make.
    search_ask: Option<(u64, String, Platform)>,
    search_faces: Option<slot_ui::KeyboardFaces<slot_ui::Up>>,
    /// The menu's Wi-Fi and time zone lists, over the menu while one is open.
    list_page: Option<ListPage>,
    /// Address and PIN of the GRAVY Manager as last reported: shown at once when the page opens.
    manager_seen: Option<crate::link_radio::ManagerPage>,
    /// The address and PIN were asked for in the background since Wi-Fi came up.
    manager_prefetched: bool,
    /// The Manager's web page added, renamed or deleted something while the screen was open.
    manager_changed: bool,
    /// The menu or page the light sleep came over, to come back to on waking.
    doze_return: Option<Phase>,
    /// The keyboard and legends the list pages use: "join" on the go key.
    list_faces: Option<slot_ui::KeyboardFaces<slot_ui::Up>>,
    /// A network just chosen, followed until it is joined or given up on.
    joining: Option<Join>,
    /// The networks nearby as their rows show them, in the order first heard; the joined one
    /// and the one being joined left out.
    nearby: Vec<Seen>,
    /// The saved networks under My Networks (at most four), the joined one left out.
    mine: Vec<String>,
    /// Everything the last scan heard, the joined network too: its signal and lock.
    heard: Vec<Seen>,
    /// The Network page looks around again every so often while it is open.
    nearby_scan_at: Millis,
    /// When Wi-Fi was switched on: a while of Searching before Not Connected.
    wifi_on_at: Millis,
    quick_nearby: Vec<slot_ui::NearbyRow>,
    quick_texts: Vec<(QuickRow, [(TexId, u32, u32); 2])>,
    /// Night Temperature just changed: the picture shows it, until this time, as a preview.
    night_preview: Option<(u8, u64)>,
    /// Brightness or Temperature is being moved on its menu row: no strip over the menu.
    in_menu_slider: bool,
    /// The Bluetooth rows' device names, as their rows show them.
    quick_names: Vec<(QuickRow, [(TexId, u32, u32); 2])>,
    /// Bluetooth headphones paired and nearby, as the service last listed them.
    bt_devices: Vec<BtDevice>,
    /// The device being paired, connected, disconnected or forgotten.
    bt_busy: Option<String>,
    bt_list_at: Millis,
    bt_scan_at: Millis,
    quick_title: Option<(TexId, u32, u32)>,
    /// This device's address, read when the details open.
    address: Option<String>,
    /// WPS is asked how it is going once a second.
    wps_poll_at: Millis,
    update_poll_at: Millis,
    on_trial: bool,
    /// The search's words as faces, and the search's rev they were made for.
    search_texts: Option<(u64, slot_ui::SearchTexts<slot_ui::Up>)>,
    /// The versions found: where each is kept while it is looked at, its thumbnail and its
    /// caption.
    version_paths: Vec<std::path::PathBuf>,
    version_thumbs: Vec<(TexId, u32, u32)>,
    version_captions: Vec<(TexId, u32)>,
    /// Every version found, of which those above are the ones that fit the cart's shape.
    version_all: Vec<(std::path::PathBuf, (TexId, u32, u32), (TexId, u32))>,
    /// The label the studio's cart wore when it opened, put back if a version is not kept.
    label_was: Option<std::path::PathBuf>,
    core_board_face: Option<TexId>,
    core_interior_face: Option<TexId>,
    core_lid_face: Option<TexId>,
    /// The lid shrunk to its held-up size, smooth there (xe2).
    core_lid_small_face: Option<TexId>,
    core_faces_for: Option<(Platform, String)>,
    core_socket_faces: Vec<TexId>,
    core_chip_faces: Vec<TexId>,
    core_blank_chip_face: Option<TexId>,
    core_chip_shadow_face: Option<TexId>,
    core_legend_faces: Vec<(TexId, u32, u32)>,
    game_menu: Option<GameMenu>,
    link_sprites: Option<LinkSprites>,
    link_shot: Option<TexId>,
    /// The plug coming out of a cancel goes back to the role picker, not to the game: a second
    /// B closes the Game Link (Roy 2026-11-13).
    unplug_to_pick: bool,
    link_hardware: LinkKind,
    last_role: LinkRow,
    link_choices: HashMap<String, LinkKind>,
    link_loaded: Option<&'static str>,
    link_reload: Option<(String, &'static str)>,
    reload: Option<Reload>,
    link_menu_faces: Vec<(TexId, u32, u32)>,
    link_linked_face: Option<(TexId, u32, u32)>,
    link_step_faces: Vec<(TexId, u32, u32)>,
    link_fail_faces: Vec<(TexId, u32, u32)>,
    link_legend_faces: Vec<(TexId, u32)>,
    starting: Option<LinkStarting>,
    link_transport: Option<(u16, Box<dyn LinkChannel>)>,
    /// The other Game Boy's address once linked: gambatte dials it itself.
    link_gb_peer: Option<std::net::IpAddr>,
    restarting: bool,
    act_at: Millis,
    root: Option<PathBuf>,
    state: SlotState,
    vol_before: Vec<(u8, bool, Millis)>,
    snapshot: Option<Box<dyn Snapshot>>,
    core: Core,
    lcd_ghosting_pending: Option<bool>,
    gbc_colour_pending: Option<u8>,
    /// A TV console's look changed: its core is told again.
    tv_changed: bool,
    /// The disc in the drive of the multi-disc game it was put in for, and a swap the core is
    /// still to be told of.
    disc: (String, u32),
    disc_pending: Option<u32>,
    sgb_border_changed: bool,
    palette_live: bool,
    /// A palette change for the playing game: Some(None) turns the palettes off.
    palette_pending: Option<Option<GbPalette>>,
    /// Whether the playing game can take a palette at all (a Game Boy game, not linked).
    palette_capable: bool,
    link_player: Option<u8>,
    platform: Platform,
    /// The Super Game Boy is in the SNES slot: the Game Boy shelf's games play through it.
    sgb: bool,
    /// When the Super Game Boy went in: the camera closes in on it from then.
    sgb_zoom_at: Option<Millis>,
    /// The Super Game Boy's face at the band's size, per model, for the camera (xh2).
    sgb_zoom_faces: Option<[TexId; 4]>,
    /// The camera pulling back out of the Super Game Boy, from the Game Boy shelf it showed.
    sgb_unzoom: Option<(Millis, usize)>,
    /// Sonic & Knuckles (Roy 20-dec, as the Super Game Boy): X puts it in, its top becomes the
    /// band and a shelf of the Sonic carts comes down. `sk` while it is in; `sk_entering` while
    /// it goes in; the camera's times as the SGB's.
    sk: bool,
    sk_entering: bool,
    sk_zoom_at: Option<Millis>,
    sk_unzoom: Option<(Millis, usize)>,
    /// The band's art: the lid's steps behind the cart, and the front over it.
    sk_sets: Option<Vec<(TexId, TexId)>>,
    /// The lid: from where, to where (0 shut, 1 rolled back), since when.
    sk_lid: std::cell::Cell<(f32, f32, Millis)>,
    named_core: bool,
    link: Option<LinkSession>,
    sfx: Option<Sfx>,
    polaroids: Option<Polaroids>,
    legend_faces: Vec<TexId>,
    clock_faces: Option<(TexId, TexId)>,
    quick_menu_faces: Option<QuickMenuFaces>,
    buttons_faces: Option<slot_ui::ButtonsFaces>,
    screen_cal_faces: Option<slot_ui::ScreenCalFaces>,
    /// Which row's explain page `ScreenColorsPage` shows: Calibrate Screen or Game Settings.
    explain_row: QuickRow,
    quick_clock_faces: Option<[(TexId, u32, u32); 2]>,
    quick_network_faces: Option<[(TexId, u32, u32); 2]>,
    quick_zone_faces: Option<[(TexId, u32, u32); 2]>,
    quick_wallpaper_faces: Option<[(TexId, u32, u32); 2]>,
    quick_palette_faces: Option<[(TexId, u32, u32); 2]>,
    quick_bezel_faces: [Option<[(TexId, u32, u32); 2]>; 3],
    game_bezel: Option<TexId>,
    in_game_menu: Option<QuickRow>,
    states_from_menu: bool,
    /// The explain page of a screen of its own never stays (Roy 21-nov): going, it turns in
    /// and the manual drops to the screen by itself; coming back it closes in the rise.
    /// `true` = going.
    cal_page: Option<(u64, bool)>,
    /// The menu page that Screen Calibration or Game Settings was opened from, and when: it
    /// fades out over the new screen.
    menu_leave: Option<(u64, QuickRow)>,
    /// Screenshots going back to the menu: the menu fades in over the picture.
    shots_closing: Option<u64>,
    /// The Screenshots picture's TV power: opens from a line, shuts to one.
    shot_power: f32,
    /// Game Settings was closed with B at this time: the menu fades in over it first.
    gs_closing: Option<u64>,
    /// The console's screen menu stays up while the manual comes back (Roy 21-nov): its row
    /// and until when.
    screen_linger: Option<(QuickRow, u64)>,
    /// The same explain page for the in-game screens of their own (Save States, Screen,
    /// Gameplay): which page (0, 1, 2), when it ends, going or coming back, and its row.
    game_explain: Option<(usize, u64, bool, QuickRow)>,
    /// An explain page (Calibrate's or a game screen's) has been drawn at least once: its turn
    /// has started, so the manual may go on (drop, or turn back) in the same movement.
    explain_drawn: std::cell::Cell<bool>,
    menu_tap: Option<(Millis, Option<QuickRow>)>,
    /// The in-game menu's fade: the row shown last frame and since when, and the row leaving.
    menu_fade: std::cell::Cell<(Option<QuickRow>, Millis, Option<(QuickRow, Millis)>)>,
    /// The main menu coming up over the shelf or going back: was in menu, since when, its last page, was on the shelf, animate.
    menu_scene: std::cell::Cell<(bool, u64, QuickRow, bool, bool)>,
    /// Whether About was showing at the last frame, and when that changed (a short fade each way).
    about_fade: std::cell::Cell<(bool, u64)>,
    sticker_face: Option<TexId>,
    /// The About page in the manual: its rows' names and values, then the credit lines.
    about_book: Vec<(TexId, u32, u32)>,
    /// The type sheet behind About (A on About), a test page.
    about_sheet: Vec<(TexId, u32, u32)>,
    about_sheet_open: u8,
    /// The playing game's cheats, which game they belong to, and the Cheats page's cursor
    /// (selected row, first row shown) while it is open.
    cheats: Vec<crate::cheats::Cheat>,
    cheats_for: Option<(Platform, String)>,
    cheat_page: Option<(usize, usize)>,
    /// The Instructions reader (v1.3.3): how many pages the manual has (0: none kept), the
    /// page open (0 is the manual's cover, then the manual's spreads), when it opened, the
    /// page it was put away at (hold MENU: back to the game), and the scans that are there.
    man_count: usize,
    man_busy: bool,
    /// Every page of the manual is on the card (Instructions opens only then).
    man_whole: bool,
    cheats_busy: bool,
    states_probe: std::cell::Cell<(u64, bool)>,
    /// Clear Cache was pressed: the front end empties the card's manual cache, and when.
    cache_clear: bool,
    reader: Option<usize>,
    reader_since: u64,
    reader_from_menu: bool,
    reader_away: Option<usize>,
    /// The manual put away is still dropping off the screen until then: the game waits.
    reader_drop_until: u64,
    /// When the last page was turned over to the cover (its leaf shows the manual's back).
    reader_wrap_at: u64,
    reader_wrap_rev: bool,
    /// When the reader's legend strip last came up (any key in the reader brings it back).
    reader_hint_at: u64,
    /// The manual / the cheats could not be fetched for lack of a connection.
    man_net_failed: bool,
    /// Last poll: Bluetooth headphones and home Wi-Fi were connected (a drop says so).
    was_bt: bool,
    was_wifi: bool,
    /// The first poll only learns the links; it does not announce them.
    links_seen: bool,
    cheats_net_failed: bool,
    /// The reader's page drawn last, and the higher of the two pages of the last turn.
    reader_turn: std::cell::Cell<(usize, usize)>,
    man_pages: Vec<(usize, (TexId, u32, u32), u64)>,
    /// Where each page's own staple holes put the staples (slot_ui::staple_holes).
    man_holes: Vec<(usize, (f32, f32))>,
    man_failed: Vec<usize>,
    man_faces: Option<slot_ui::ManualFaces>,
    /// The achievements screens: chosen card, and whether its detail is open.
    ra_view: Option<(usize, usize, bool)>,
    /// The achievements console window: chosen line, one achievement open, only those to earn.
    ach_page: Option<(usize, bool, bool)>,
    /// The window's lines, made again only when the list or its badges change.
    ach_cache: std::cell::RefCell<Option<((usize, u32, usize, u32), std::sync::Arc<Vec<slot_ui::AchEntry>>)>>,
    /// 0: the page, 1: the achievements manual's cover, 2: its black back.
    ra_cover: u8,
    /// Put away with MENU: the page and cover state it comes back at.
    ra_last: Option<((usize, usize, bool), u8)>,
    ra_tex: Option<(TexId, u32, u32)>,
    ra_dirty: bool,
    man_view: Option<usize>,
    /// Where the game manual was put away (row, Instructions spread): MENU opens it there
    /// again (Roy 19-nov).
    game_menu_last: Option<(QuickRow, Option<usize>)>,
    /// The in-game menu's big achievements button.
    ra_button: Option<(TexId, u32, u32)>,
    /// The unlock bar and when it came down.
    /// The title of the unlock whose tab is hanging from the top of the game picture.
    ra_unlock: Option<String>,
    ra_toast_at: Option<Millis>,
    /// The picture-shape note drawn into the game picture: its text and when it began.
    ratio_note: Option<(String, Millis)>,
    /// A buzz waiting for the session to play it.
    buzz: Option<Buzz>,
    /// The charger as last read, to buzz when it goes in.
    charge_seen: Option<Charge>,
    /// The toast last buzzed for, by when it was said.
    toast_buzzed: Option<Millis>,
    cheats_pending: Option<Vec<String>>,
    /// Bumped whenever the list of names changes, so the frontend rebuilds their faces.
    cheats_rev: u64,
    /// Counts the shelves filled afresh after the ROM Manager: new games get their labels
    /// and cheats looked for at once.
    games_rev: u64,
    cheat_faces: Option<slot_ui::CheatFaces>,
    /// The robber: in the menu corner, and in play.
    cheat_badges: Option<[(TexId, u32, u32); 2]>,
    /// Which page scrolled last, and the first row it showed, so a list stays still while
    /// the selection moves within it.
    menu_scroll: std::cell::Cell<(usize, usize)>,
    /// Shutting down in a game: draw the game alone for a frame so its picture can be kept.
    capturing: bool,
    /// A screenshot waits for the next frame, drawn without the HUD; then the flash.
    shot_pending: bool,
    shot_flash: Option<Millis>,
    last_shot: Option<PathBuf>,
    /// START+SELECT+L+R asked for the cart to be reset.
    reset_pending: bool,
    /// SELECT + B switched the Game Boy's screen effects off, until one comes back on.
    effects_off: bool,
    /// The Screenshots page, its fixed faces, and the pictures loaded for it.
    shots: Option<crate::shots::ShotView>,
    shot_faces: Option<slot_ui::ShotFaces>,
    shot_pics: Vec<(usize, TexId, f32)>,
    /// Asking before a save state goes.
    state_confirm: Option<slot_ui::ConfirmFaces>,
    boot_picture: Option<(Vec<u8>, u32, u32)>,
    /// Booted back into a game whose picture was the boot screen: show that picture until
    /// the game runs again (`picture_wanted` until the frontend has loaded it).
    picture_wanted: bool,
    resume_picture: Option<TexId>,
    ground: Option<TexId>,
    ground_light: Option<TexId>,
    wallpaper: Option<TexId>,
    /// The same, blurred, for behind a clear slot.
    wallpaper_frost: Option<TexId>,
    /// Each wallpaper face's burnt tones, for the shadows over it (ui6).
    shadow_grounds: Vec<(TexId, std::rc::Rc<slot_ui::ShadowGround>)>,
    random_wallpaper: Option<Option<String>>,
    battery_percent: slot_ui::Printed,
    bolt: Option<TexId>,
    wifi: Option<TexId>,
    hud_wifi: Option<TexId>,
    /// The Bluetooth mark beside the Wi-Fi one, and whether headphones are connected over it.
    bt_face: Option<TexId>,
    hud_bt: Option<TexId>,
    bt_connected: bool,
    hud_bolt: Option<TexId>,
    /// GBA dark, GBA light, Game Boy dark, Game Boy light.
    slot_sets: Option<Vec<(TexId, TexId)>>,
    slot_colours: Vec<[f32; 4]>,
    nes_lids: Option<[TexId; 5]>,
    /// The PlayStation band's atlases (body, lid) per case, uploaded when first shown.
    ps_atlas: [Option<[TexId; 2]>; slot_ui::PS_DARK + 1],
    /// The original Game Boy's power switch, knob and tab, in the dark and the light grey.
    power_faces: Option<[(TexId, TexId, (TexId, TexId, TexId)); 2]>,
    shelf_platform: slot_ui::Printed,
    shelf_title: slot_ui::Printed,
    name_pending: bool,
    slot_letter: Option<char>,
    shelf_named: Option<Millis>,
    /// The game the title is about (shelf, cart) and when its fade began.
    title_picked: Option<(usize, usize, Millis)>,
    shelf_clock: slot_ui::Printed,
    hud: Hud,
    screen: f32,
    lift: f32,
    eject_overlay: f32,
    /// The cart put away once the picture has shut: its save is written after the closing
    /// animation, not in the frame it starts (the write froze the first frames).
    eject_flush: Option<String>,
    panel: (u32, u32),
    game_ready: bool,
    /// Play time and dust bookkeeping (Config/wear.tsv), and the last tick it counted.
    wear: slot_store::wear::WearBook,
    play_tick: Option<Millis>,
    play_unsaved_ms: u64,
    wear_dirty: bool,
    /// A blow under way: the cart's wear-book key and when its dust is really gone.
    blow_due: Option<(String, Millis)>,
    /// A dusty cart picked to play: blown first, then it goes in (clean start or not).
    insert_after_blow: Option<bool>,
    clock: f64,
    last_activity: Millis,
    power: Option<Power>,
    dozed_at: Millis,
    deep_tried: bool,
    /// Put to sleep with POWER (or the lid): only POWER wakes it, the other buttons are
    /// locked. Asleep on the idle timer, any button wakes it (Roy 2026-11-13).
    doze_locked: bool,
    power_quiet_until: Millis,
    woke_on_press: bool,
    autosave_at: Millis,
    loading: Option<LoadingMark>,
    marked: bool,
    playing_since: Option<Millis>,
    resume_at: Millis,
    pending_save: Option<std::thread::JoinHandle<()>>,
    card_writes: Arc<crate::card_log::CardWrites>,
    resume_unread: bool,
    card_read_only: bool,
    card_check_at: Millis,
    battery_at: Millis,
    charge_at: Millis,
    headphones: bool,
    headphones_at: Millis,
    battery: Option<Battery>,
    last_led: Option<LedState>,
    powering_off: bool,
    radio: Box<dyn RadioJobs>,
    state_writer: crate::state_writer::StateWriter,
}

const FACE_AHEAD: i32 = 8;
const FACE_KEEP: i32 = 12;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct FaceWant {
    pub shelf: usize,
    pub index: usize,
    pub on_screen: bool,
}

/// The header index keeps only the games still on the card.
fn retain_headers(carts: &[Cart]) {
    let roms: Vec<std::path::PathBuf> = carts.iter().map(|c| c.rom.clone()).collect();
    slot_store::header_index::retain(&roms);
}

fn shelves_of(carts: Vec<Cart>) -> Vec<(Rack, Shelf)> {
    let mut rows: Vec<(Rack, Vec<Cart>)> = [Rack::Recents, Rack::Deck, Rack::Favorites]
        .into_iter()
        .chain(Platform::ALL.iter().map(|p| Rack::Of(*p)))
        .map(|r| (r, Vec::new()))
        .collect();
    for cart in carts {
        if let Some((_, row)) = rows.iter_mut().find(|(r, _)| *r == Rack::Of(cart.platform)) {
            row.push(cart);
        }
    }
    rows.into_iter()
        .map(|(rack, carts)| (rack, Shelf::new(carts)))
        .collect()
}

/// The GBC's Screen Light row, in its order.
const GBC_COLOURS: [QuickValue; 3] = [QuickValue::Raw, QuickValue::Soft, QuickValue::Strong];
const GBC_LIGHTS: [QuickValue; 3] = [QuickValue::Bright, QuickValue::Soft, QuickValue::Dim];

mod faces;
mod shelf_slots;
mod ra_reader;
mod display_state;
mod link_core;
mod labels;
mod misc;
mod sk;

impl App {
    pub fn new(carts: Vec<Cart>) -> Self {
        let shelves = shelves_of(carts);
        // The first shelf with carts on it: GB, then GBC, then GBA. An empty GB shelf would
        // leave a card without GB games on a bare shelf, and a single cart out of reach.
        let shelf_at = shelves
            .iter()
            .position(|(_, s)| !s.carts.is_empty())
            .unwrap_or(0);
        let state_writer = crate::state_writer::StateWriter::spawn();
        let card_writes = state_writer.card_writes();
        App {
            radio: radio_jobs(),
            state_writer,
            phase: Phase::Shelf,
            shelves,
            shelf_at,
            calib_tab: false,
            contents_sub: 0,
            shelf_leaving: None,
            orphaned: Vec::new(),
            manager_rescan: false,
            play_held: None,
            held_dir: None,
            refusal: None,
            calibrate: Default::default(),
            refused_from: None,
            perch_shadows: None,
            power_held_since: None,
            core_picker: None,
            shell_picker: None,
            shell_picker_faces: None,
            label_ask: None,
            versions_auto: false,
            versions_ask: None,
            label_search: None,
            search_ask: None,
            search_faces: None,
            list_page: None,
            manager_seen: None,
            manager_prefetched: false,
            manager_changed: false,
            doze_return: None,
            list_faces: None,
            joining: None,
            nearby: Vec::new(),
            mine: Vec::new(),
            heard: Vec::new(),
            nearby_scan_at: 0,
            wifi_on_at: 0,
            quick_nearby: Vec::new(),
            quick_texts: Vec::new(),
            night_preview: None,
            in_menu_slider: false,
            quick_names: Vec::new(),
            bt_devices: Vec::new(),
            bt_busy: None,
            bt_list_at: 0,
            bt_scan_at: 0,
            quick_title: None,
            address: None,
            wps_poll_at: 0,
            update_poll_at: 0,
            on_trial: true,
            search_texts: None,
            version_paths: Vec::new(),
            version_thumbs: Vec::new(),
            version_captions: Vec::new(),
            version_all: Vec::new(),
            label_was: None,
            core_board_face: None,
            core_interior_face: None,
            core_lid_face: None,
            core_lid_small_face: None,
            core_faces_for: None,
            core_socket_faces: Vec::new(),
            core_chip_faces: Vec::new(),
            core_blank_chip_face: None,
            core_chip_shadow_face: None,
            core_legend_faces: Vec::new(),
            game_menu: None,
            link_sprites: None,
            link_shot: None,
            unplug_to_pick: false,
            link_hardware: LinkKind::Cable,
            last_role: LinkRow::Host,
            link_choices: HashMap::new(),
            link_loaded: None,
            link_reload: None,
            reload: None,
            link_menu_faces: Vec::new(),
            link_linked_face: None,
            link_step_faces: Vec::new(),
            link_fail_faces: Vec::new(),
            link_legend_faces: Vec::new(),
            starting: None,
            link_transport: None,
            link_gb_peer: None,
            restarting: false,
            act_at: 0,
            root: None,
            state: SlotState::default(),
            vol_before: Vec::new(),
            snapshot: None,
            core: Core::default(),
            lcd_ghosting_pending: None,
            gbc_colour_pending: None,
            tv_changed: false,
            disc: (String::new(), 0),
            disc_pending: None,
            sgb_border_changed: false,
            palette_live: false,
            palette_pending: None,
            palette_capable: false,
            link_player: None,
            platform: Platform::default(),
            sgb: false,
            sgb_zoom_at: None,
            sgb_zoom_faces: None,
            sgb_unzoom: None,
            sk: false,
            sk_entering: false,
            sk_zoom_at: None,
            sk_unzoom: None,
            sk_sets: None,
            sk_lid: std::cell::Cell::new((0.0, 0.0, 0)),
            named_core: false,
            link: None,
            sfx: None,
            polaroids: None,
            legend_faces: Vec::new(),
            clock_faces: None,
            quick_menu_faces: None,
            quick_clock_faces: None,
            quick_network_faces: None,
            quick_zone_faces: None,
            quick_wallpaper_faces: None,
            buttons_faces: None,
            screen_cal_faces: None,
            explain_row: QuickRow::ScreenColors,
            quick_palette_faces: None,
            quick_bezel_faces: [None, None, None],
            game_bezel: None,
            in_game_menu: None,
            states_from_menu: false,
            cal_page: None,
            menu_leave: None,
            shots_closing: None,
            shot_power: 0.0,
            gs_closing: None,
            screen_linger: None,
            game_explain: None,
            explain_drawn: std::cell::Cell::new(false),
            menu_tap: None,
            menu_fade: std::cell::Cell::new((None, 0, None)),
            menu_scene: std::cell::Cell::new((false, 0, QuickRow::MAIN[0], true, false)),
            about_fade: std::cell::Cell::new((false, 0)),
            sticker_face: None,
            about_book: Vec::new(),
            about_sheet: Vec::new(),
            about_sheet_open: 0,
            cheats: Vec::new(),
            cheats_for: None,
            cheat_page: None,
            man_count: 0,
            man_busy: false,
            man_whole: false,
            cheats_busy: false,
            states_probe: std::cell::Cell::new((0, false)),
            cache_clear: false,
            reader: None,
            reader_since: 0,
            reader_from_menu: false,
            reader_away: None,
            reader_drop_until: 0,
            reader_wrap_at: 0,
            reader_wrap_rev: false,
            reader_hint_at: 0,
            man_net_failed: false,
            was_bt: false,
            was_wifi: false,
            links_seen: false,
            cheats_net_failed: false,
            reader_turn: std::cell::Cell::new((0, 0)),
            man_pages: Vec::new(),
            man_holes: Vec::new(),
            man_failed: Vec::new(),
            man_faces: None,
            ra_view: None,
            ach_page: None,
            ach_cache: std::cell::RefCell::new(None),
            ra_cover: 0,
            ra_last: None,
            ra_tex: None,
            ra_dirty: false,
            man_view: None,
            game_menu_last: None,
            ra_button: None,
            ra_unlock: None,
            ra_toast_at: None,
            ratio_note: None,
            buzz: None,
            charge_seen: None,
            toast_buzzed: None,
            cheats_pending: None,
            cheats_rev: 0,
            games_rev: 0,
            cheat_faces: None,
            cheat_badges: None,
            menu_scroll: std::cell::Cell::new((usize::MAX, 0)),
            capturing: false,
            shot_pending: false,
            shot_flash: None,
            last_shot: None,
            reset_pending: false,
            effects_off: false,
            shots: None,
            shot_faces: None,
            shot_pics: Vec::new(),
            state_confirm: None,
            boot_picture: None,
            picture_wanted: false,
            resume_picture: None,
            ground: None,
            ground_light: None,
            wallpaper: None,
            wallpaper_frost: None,
            shadow_grounds: Vec::new(),
            random_wallpaper: None,
            battery_percent: slot_ui::Printed::default(),
            bolt: None,
            wifi: None,
            hud_wifi: None,
            bt_face: None,
            hud_bt: None,
            bt_connected: false,
            hud_bolt: None,
            slot_sets: None,
            slot_colours: Vec::new(),
            nes_lids: None,
            ps_atlas: [None; slot_ui::PS_DARK + 1],
            power_faces: None,
            shelf_platform: slot_ui::Printed::default(),
            shelf_title: slot_ui::Printed::default(),
            name_pending: false,
            slot_letter: None,
            shelf_named: None,
            title_picked: None,
            shelf_clock: slot_ui::Printed::default(),
            hud: Hud::new(),
            screen: 0.0,
            lift: 1.0,
            eject_overlay: 0.0,
            eject_flush: None,
            panel: (0, 0),
            game_ready: false,
            wear: Default::default(),
            play_tick: None,
            play_unsaved_ms: 0,
            wear_dirty: false,
            blow_due: None,
            insert_after_blow: None,
            clock: 0.0,
            last_activity: 0,
            power: None,
            dozed_at: 0,
            deep_tried: false,
            doze_locked: false,
            power_quiet_until: 0,
            woke_on_press: false,
            autosave_at: AUTOSAVE_MS,
            loading: None,
            marked: false,
            playing_since: None,
            resume_at: RESUME_MS,
            pending_save: None,
            card_writes,
            resume_unread: false,
            card_read_only: false,
            card_check_at: 0,
            battery_at: BATTERY_POLL_MS,
            charge_at: CHARGE_POLL_MS,
            headphones: false,
            headphones_at: 0,
            battery: None,
            last_led: None,
            powering_off: false,
        }
    }

    pub fn boot(root: &Path) -> Self {
        Self::boot_marked(root, LoadingMark::from_env())
    }

    pub fn boot_marked(root: &Path, loading: Option<LoadingMark>) -> Self {
        crate::root::ensure(root);
        slot_store::header_index::load(root);
        crate::boot_time::mark("root");
        slot_store::tidy_game_names(root);
        let carts = scan(root).unwrap_or_default();
        retain_headers(&carts);
        crate::boot_time::mark("scan");
        let mut app = App::new(carts);
        app.root = Some(root.to_path_buf());
        app.loading = loading;
        app.state = read_slot_state(root);
        tell_libc_the_zone(app.time_zone());
        app.wear = slot_store::wear::WearBook::read(root);
        // Renames from a GRAVY Manager the console went off with, still open.
        app.follow_renames(root);
        app.radio.ask(RadioJob::Home(app.state.home_wifi_enabled));
        app.radio.ask(RadioJob::Time(app.auto_time_on()));
        app.restock_recents();
        app.restock_favorites();
        app.restock_deck();
        if let Some(at) = app
            .state
            .start_shelf
            .as_deref()
            .and_then(|k| app.shelves.iter().position(|(r, s)| r.key() == k && !s.carts.is_empty()))
        {
            app.shelf_at = at;
        } else if app.state.remember_position {
            if let Some((at, i)) = app.remembered_seat() {
                app.shelf_at = at;
                app.shelves[at].1.select(i);
            }
        } else if !app.shelves[DECK_AT].1.carts.is_empty() {
            app.shelf_at = DECK_AT;
        } else if !app.shelves[FAVORITES_AT].1.carts.is_empty() {
            app.shelf_at = FAVORITES_AT;
        } else if app.state.show_recents && !app.shelves[RECENTS_AT].1.carts.is_empty() {
            app.shelf_at = RECENTS_AT;
        }
        // A start shelf with no games is skipped: the first shelf that has some.
        if app.shelves[app.shelf_at].1.carts.is_empty() {
            if let Some(at) = app.shelves.iter().position(|(_, s)| !s.carts.is_empty()) {
                app.shelf_at = at;
            }
        }
        if app.state.clock_set {
            app.start();
        } else {
            app.phase = clock_screen(system_secs(), app.time_zone(), app.state.clock_24h, false);
        }
        app
    }

    /// A game's dust counts from the day it first stood on the shelf. Without a set clock there
    /// is no day to count from.
    fn note_seen(&mut self) {
        if !self.state.clock_set {
            return;
        }
        let now = self.utc_secs().max(0) as u64;
        let before = self.wear.clone();
        for (_, shelf) in &self.shelves {
            for cart in &shelf.carts {
                self.wear.see(&slot_store::wear::key(cart.platform, &cart.stem), now);
            }
        }
        if self.wear != before {
            self.save_wear();
        }
    }

    fn start(&mut self) {
        self.note_seen();
        if let Some(stem) = self.loading.as_ref().and_then(LoadingMark::left) {
            return self.start_after_a_crash(&stem);
        }
        let seated = if self.single_cart() {
            let only = self.carts().find(|c| !c.is_sgb()).map(|c| (c.stem.clone(), c.platform));
            only.and_then(|(stem, p)| self.seat_of(&stem, Some(p)))
        } else {
            let stem = self.state.cart.clone();
            let platform = self.state.cart_platform;
            stem.and_then(|stem| {
                let shelf = &self.shelf().carts;
                let here = shelf
                    .iter()
                    .position(|c| c.stem == stem && platform.is_none_or(|p| c.platform == p));
                here.map(|i| (self.shelf_at, i))
                    .or_else(|| self.seat_of(&stem, platform))
            })
        };
        self.phase = Phase::Shelf;
        if !self.state.resume_game && !self.single_cart() {
            // Start on the shelf, the last game picked out but left out of the slot.
            if let Some((at, i)) = seated {
                self.shelf_at = at;
                self.shelf_mut().select(i);
            }
            self.state.cart = None;
            self.state.cart_platform = None;
            self.name_pending = true;
            return;
        }
        match seated {
            Some((at, i)) => {
                self.shelf_at = at;
                self.shelf_mut().select(i);
                // A Game Boy game left in the Super Game Boy goes back into it.
                self.sgb = self.state.cart_sgb
                    && self
                        .shelf()
                        .carts
                        .get(i)
                        .is_some_and(|c| c.platform == Platform::Gb)
                    && self.carts().any(Cart::is_sgb);
                self.insert(false);
                if let Phase::Inserting { resumed, t, .. } = &mut self.phase {
                    *resumed = true;
                    *t = INSERT_S;
                }
                // Resuming into a game: its picture is the boot screen.
                self.picture_wanted = true;
            }
            None => {
                self.state.cart = None;
                self.state.cart_platform = None;
                self.name_pending = true;
            }
        }
    }

    fn start_after_a_crash(&mut self, stem: &str) {
        eprintln!("slot: {stem} took slot down while it was loading, starting on the shelf");
        if let Some(mark) = &self.loading {
            mark.clear();
        }
        self.phase = Phase::Shelf;
        let platform = self
            .state
            .cart_platform
            .or_else(|| self.carts().find(|c| c.stem == stem).map(|c| c.platform));
        self.state.cart = None;
        self.state.cart_platform = None;
        self.name_pending = true;
        self.persist_soon();
        let (Some(root), Some(platform)) = (&self.root, platform) else {
            return;
        };
        let core = slot_store::core_for_platform(root, stem, platform);
        let ring = StateRing::new(root, platform, core, stem);
        match ring.retire_resume(&format_stamp(self.wall_secs())) {
            Ok(Some(to)) => eprintln!("slot: resume: moved {stem}'s state to {}", to.display()),
            Ok(None) => {}
            Err(e) => eprintln!("slot: resume: could not move {stem}'s state aside: {e}"),
        }
    }

    fn settle_loading_mark(&mut self) {
        if !self.marked {
            return;
        }
        let settled = match self.phase {
            Phase::Playing { .. } => {
                let since = *self.playing_since.get_or_insert(self.now());
                self.now().saturating_sub(since) >= SETTLED_MS
            }
            Phase::Shelf => true,
            _ => false,
        };
        if settled {
            self.clear_loading_mark();
        }
    }

    pub fn clear_loading_mark(&mut self) {
        if let Some(mark) = &self.loading {
            mark.clear();
        }
        self.marked = false;
        self.playing_since = None;
    }

    fn shelf(&self) -> &Shelf {
        &self.shelves[self.shelf_at].1
    }

    fn shelf_mut(&mut self) -> &mut Shelf {
        &mut self.shelves[self.shelf_at].1
    }

    fn switch_shelf(&mut self, by: i32) {
        // With the Super Game Boy in, the Game Boy shelf is the only one; B takes it out. Like
        // the real ones, the Super Game Boy 2 plays Game Boy games only (Roy).
        let to = match self.sgb || self.sk {
            true => return self.refuse(),
            false => match self.next_shelf(by) {
                Some(to) => to,
                None => return,
            },
        };
        self.shelf_mut().release_hold();
        self.play_held = None;
        // The old carts go off one way, the new ones come in from the other.
        let side = if by < 0 { 1.0 } else { -1.0 };
        let from = self.shelf_at;
        if from != to {
            self.shelves[from].1.depart(side);
            self.shelves[to].1.arrive(-side);
            self.shelf_leaving = Some(from);
        }
        self.shelf_at = to;
        self.shelf_platform = slot_ui::Printed::default();
        self.slot_letter = None;
        self.shelf_named = None;
        self.name_pending = true;
    }

    fn track_held_dir(&mut self, action: Action) {
        match action {
            Action::GbaDown(b @ (Btn::Up | Btn::Down | Btn::Left | Btn::Right)) => {
                if self.held_dir.map(|(held, ..)| held) != Some(b) {
                    self.held_dir = Some((b, self.now() + REPEAT_DELAY_MS, 0));
                }
            }
            Action::GbaUp(b) if self.held_dir.is_some_and(|(held, ..)| held == b) => {
                self.held_dir = None;
            }
            _ => {}
        }
    }

    fn repeat_held_dir(&mut self) {
        let Some((btn, due, fired)) = self.held_dir else {
            return;
        };
        if self.now() < due {
            return;
        }
        if !self.repeats(btn) {
            self.held_dir = None;
            return;
        }
        self.held_dir = Some((btn, self.now() + repeat_gap(fired), fired + 1));
        self.apply(Action::GbaDown(btn));
    }

    fn repeats(&self, btn: Btn) -> bool {
        let vertical = matches!(btn, Btn::Up | Btn::Down);
        if self.game_menu.is_some() {
            return false;
        }
        // Held in a studio, a keyboard or a list, the arrows run on: after a pause, then quick.
        if self.label_search.as_ref().is_some_and(|s| !s.closing()) || self.shell_picker.is_some() {
            return true;
        }
        if self.list_page.as_ref().is_some_and(|p| !p.closing()) {
            return vertical;
        }
        match self.phase {
            Phase::SetClock { .. } => true,
            Phase::QuickMenu { .. } => vertical,
            Phase::Shelf => vertical && self.core_picker.is_none() && self.shell_picker.is_none(),
            Phase::Polaroids { .. } => !vertical,
            Phase::ScreenColors => true,
            Phase::Buttons { .. } => !vertical,
            Phase::GameSettings { .. } => vertical && self.in_game_menu.is_some(),
            // A manual open in a game: held arrows turn the pages on, and stop at its ends.
            Phase::Playing { .. } if self.in_game_menu.is_some() && self.reader.is_some() => {
                let page = self.reader.unwrap_or(0);
                match btn {
                    Btn::Right | Btn::Down => page + 1 < self.reader_pages(),
                    _ => page > 0,
                }
            }
            Phase::Playing { .. } => vertical && self.in_game_menu.is_some(),
            _ => false,
        }
    }

    fn jump_letter(&mut self, dir: i32) {
        let before = self.shelf().index;
        match dir > 0 {
            true => self.shelf_mut().jump_next_letter(),
            false => self.shelf_mut().jump_prev_letter(),
        }
        if self.shelf().index == before {
            return;
        }
        let Some(letter) = self.selected_stem().map(slot_store::initial) else {
            return;
        };
        if self.slot_letter != Some(letter) {
            self.shelf_platform = slot_ui::Printed::default();
        }
        self.slot_letter = Some(letter);
        self.shelf_named = None;
        self.name_pending = true;
    }

    fn slot_name_alpha(&self) -> f32 {
        // Sonic & Knuckles' top has no console name on it.
        if self.sk_band() {
            return 0.0;
        }
        let Some(at) = self.shelf_named else {
            return 0.0;
        };
        SLOT_NAME_ALPHA * ease(name_level(self.now().saturating_sub(at)))
    }

    /// Fading titles: a new pick starts the title's fade again, carrying on from how far
    /// in the old one was, so moving along a lit title keeps it lit.
    fn track_title_pick(&mut self) {
        let pick = (self.shelf_at, self.shelf().index);
        if self.title_picked.is_some_and(|(at, i, _)| (at, i) == pick) {
            return;
        }
        let lit = self.title_fade_t().map_or(0.0, name_level);
        let back = (lit * SLOT_NAME_IN_MS as f32) as Millis;
        self.title_picked = Some((pick.0, pick.1, self.now().saturating_sub(back)));
    }

    /// How far the title is into its fade: it waits for the console name to hand over.
    fn title_fade_t(&self) -> Option<Millis> {
        let (_, _, picked) = self.title_picked?;
        // Fully up as the console name is fully gone, then a whole hold of its own.
        let gone = self.shelf_named.map_or(0, |at| {
            at + SLOT_NAME_IN_MS + SLOT_NAME_HOLD_MS + SLOT_NAME_OUT_MS
        });
        let from = picked.max(gone.saturating_sub(SLOT_NAME_IN_MS));
        Some(self.now().saturating_sub(from))
    }

    fn next_shelf(&self, by: i32) -> Option<usize> {
        let n = self.shelves.len() as i32;
        (1..n)
            .map(|step| (self.shelf_at as i32 + by * step).rem_euclid(n) as usize)
            .find(|at| !self.shelves[*at].1.carts.is_empty() && self.shelves[*at].0 != Rack::LockOn)
    }

    fn remembered_seat(&self) -> Option<(usize, usize)> {
        let key = self.state.shelf.as_deref()?;
        let cart = self.state.shelf_cart.as_ref()?;
        let at = self.shelves.iter().position(|(r, _)| r.key() == key)?;
        let i = self.shelves[at]
            .1
            .carts
            .iter()
            .position(|c| c.platform == cart.platform && c.stem == cart.stem)?;
        Some((at, i))
    }

    fn remember_shelf(&mut self) {
        if !self.state.remember_position {
            return;
        }
        let Some(cart) = self.shelf().carts.get(self.shelf().index) else {
            return;
        };
        self.state.shelf_cart = Some(Recent {
            platform: cart.platform,
            stem: cart.stem.clone(),
        });
        self.state.shelf = Some(self.shelves[self.shelf_at].0.key());
        self.persist();
    }

    fn seat_of(&self, stem: &str, platform: Option<Platform>) -> Option<(usize, usize)> {
        self.shelves
            .iter()
            .enumerate()
            .filter(|(_, (r, _))| {
                platform.is_none_or(|want| r.platform().is_none_or(|p| p == want))
            })
            .find_map(|(at, (_, shelf))| {
                shelf
                    .carts
                    .iter()
                    .position(|c| c.stem == stem && platform.is_none_or(|p| c.platform == p))
                    .map(|i| (at, i))
            })
    }

    pub fn confirm_clock(&mut self) {
        let Phase::SetClock {
            picker,
            seed,
            from_menu,
            night,
        } = &self.phase
        else {
            return;
        };
        if let Some(row) = *night {
            let at = picker.minutes();
            if row == QuickRow::NightFrom {
                self.state.night_from = at;
            } else {
                self.state.night_to = at;
            }
            self.persist();
            self.phase = Phase::QuickMenu { row };
            return;
        }
        let (moved, zone, from_menu) = (picker.secs() - *seed, picker.zone(), *from_menu);
        let utc = self.utc_secs() + moved;
        if let Some(power) = &mut self.power {
            power.set_clock(utc);
        }
        if let TimeZone::Fixed(offset) = zone {
            self.state.utc_offset_min = offset as i16;
        }
        self.state.time_zone = zone.city();
        tell_libc_the_zone(zone);
        self.state.clock_set = true;
        self.persist();
        if from_menu {
            self.phase = Phase::QuickMenu {
                row: QuickRow::DateTime,
            };
        } else {
            self.start();
        }
    }

    pub fn root(&self) -> Option<&Path> {
        self.root.as_deref()
    }

    pub fn wall_secs(&self) -> i64 {
        let utc = self.utc_secs();
        utc + self.time_zone().offset_at(utc) * 60
    }

    fn time_zone(&self) -> TimeZone {
        TimeZone::from_state(self.state.time_zone, self.state.utc_offset_min)
    }

    fn utc_secs(&self) -> i64 {
        self.power.as_ref().map_or_else(system_secs, |p| p.now())
    }

    pub fn picker(&self) -> Option<&ClockPicker> {
        match &self.phase {
            Phase::SetClock { picker, .. } => Some(picker),
            _ => None,
        }
    }

    pub fn quick_menu(&self) -> Option<QuickRow> {
        match self.phase {
            Phase::QuickMenu { row } => Some(row),
            _ => None,
        }
    }

    pub fn in_game_menu(&self) -> Option<QuickRow> {
        self.in_game_menu
    }

    /// The in-game rows this game has no use for.
    pub fn in_game_hidden(&self) -> Vec<QuickRow> {
        let platform = self.playing_platform();
        let mut early = Vec::new();
        // The achievements button is always there in a build that has them; with none to count
        // it shows faded and shakes no.
        slot_ui::TOP_BUTTON.store(false, std::sync::atomic::Ordering::Relaxed);
        if !Self::ra_capable() {
            early.push(QuickRow::Achievements);
        }
        // The shelf's Game Settings row: in game, Settings opens Screen and Gameplay as rows,
        // so their pages show no tabs.
        // B resumes and the main menu has the screenshots, so the in-game menu leaves them
        // out (Roy, 2026-11-07).
        let mut hidden = vec![QuickRow::Screen, QuickRow::Resume, QuickRow::GameScreenshots, QuickRow::RaToggle];
        hidden.extend(early);
        // Game Settings from the main menu: only its two pages, no game to save or leave.
        let settings = matches!(self.phase, Phase::GameSettings { .. });
        if settings {
            hidden.extend(QuickRow::PLAY.iter().copied().filter(|r| !matches!(r, QuickRow::PlayScreen | QuickRow::PlayGameplay)));
        }
        // Instructions only for a game whose manual is kept.
        slot_ui::set_manual_spreads(self.man_spreads());
        if !self.palette_capable && !settings || settings && platform != Platform::Gb {
            hidden.push(QuickRow::Palette);
        }
        if platform == Platform::Gba && !self.framed_panel() {
            hidden.push(QuickRow::Bezel);
        }
        // The GBA fills a 3:2 panel: nothing round its picture to colour.
        if platform == Platform::Gba && self.framed_panel() {
            hidden.push(QuickRow::BlackBorder);
        }
        // A TV console has no LCD to dress up: none of the handhelds' screen rows apply, so
        // there is no Screen page to open either.
        if platform.tv() {
            hidden.extend([
                QuickRow::Shader,
                QuickRow::Palette,
                QuickRow::Bezel,
                QuickRow::PixelTransparency,
                QuickRow::LcdGhosting,
                QuickRow::BlackBorder,
            ]);
        }
        if !platform.tv() {
            hidden.extend(TV_ROWS);
        }
        // Only a game on more than one disc has a disc to swap.
        if settings || self.disc_count() < 2 {
            hidden.push(QuickRow::Disc);
        }
        if !platform.tv() {
            hidden.push(QuickRow::TvSize);
        }
        // The Game Boys and the GBA choose their shape here; a 3:2 panel draws them as they are.
        if platform.tv() || self.framed_panel() {
            hidden.push(QuickRow::ScreenShape);
        }
        if !self.sgb_playing() {
            hidden.push(QuickRow::SgbBorder);
        }
        // Only the GBC's screen has no light of its own; a Game Boy game with Color Palettes
        // off is drawn on it too (Roy).
        let gbc_screen =
            platform == Platform::Gbc || (platform == Platform::Gb && !self.gb_palette_live());
        if !gbc_screen {
            hidden.push(QuickRow::ScreenLight);
        }
        if !gbc_screen {
            hidden.push(QuickRow::ScreenColour);
        }
        // Only a TV console's picture has colours a TV made up.
        if !matches!(platform, Platform::Nes | Platform::Snes | Platform::Psx | Platform::Md) {
            hidden.push(QuickRow::Colors);
        }
        if self.single_cart() {
            hidden.push(QuickRow::ExitGame);
        }
        hidden
    }

    pub fn gb_palette_label(&self) -> &'static str {
        match self.state.gb_palettes {
            true => self.state.gb_palette.label(),
            false => "Off",
        }
    }

    pub fn set_quick_palette_faces(&mut self, dim: (TexId, u32, u32), lit: (TexId, u32, u32)) {
        self.quick_palette_faces = Some([dim, lit]);
    }

    fn playing_row(&self, row: QuickRow) -> QuickRow {
        match (row, self.playing_platform()) {
            (QuickRow::Shader, Platform::Gba) => QuickRow::GbaShader,
            (QuickRow::Shader, Platform::Gb) => QuickRow::GbShader,
            (QuickRow::Shader, Platform::Gbc) => QuickRow::GbcShader,
            (QuickRow::Bezel, Platform::Gba) => QuickRow::GbaBezel,
            (QuickRow::Bezel, Platform::Gb) => QuickRow::GbBezel,
            (QuickRow::Bezel, Platform::Gbc) => QuickRow::GbcBezel,
            (QuickRow::PixelTransparency, Platform::Gb) => QuickRow::GbTransparency,
            (QuickRow::PixelTransparency, Platform::Gbc) => QuickRow::GbcTransparency,
            (QuickRow::PixelTransparency, Platform::Gba) => QuickRow::GbaTransparency,
            (QuickRow::LcdGhosting, Platform::Gb) => QuickRow::GbGhosting,
            (QuickRow::LcdGhosting, Platform::Gbc) => QuickRow::GbcGhosting,
            (QuickRow::LcdGhosting, Platform::Gba) => QuickRow::GbaGhosting,
            (QuickRow::SharpPixels, Platform::Gb) => QuickRow::GbSharp,
            (QuickRow::SharpPixels, Platform::Gbc) => QuickRow::GbcSharp,
            (QuickRow::SharpPixels, Platform::Gba) => QuickRow::GbaSharp,
            (QuickRow::SharpPixels, Platform::Nes) => QuickRow::NesSharp,
            (QuickRow::SharpPixels, Platform::Snes | Platform::Md) => QuickRow::SnesSharp,
            (QuickRow::SharpPixels, Platform::Psx) => QuickRow::PsxSharp,
            (QuickRow::ScreenShape, Platform::Gb) => QuickRow::GbSize,
            (QuickRow::ScreenShape, Platform::Gbc) => QuickRow::GbcSize,
            (QuickRow::ScreenShape, Platform::Gba) => QuickRow::GbaShape,
            (QuickRow::TvSize, Platform::Nes) => QuickRow::NesSize,
            (QuickRow::TvSize, Platform::Snes | Platform::Md) => QuickRow::SnesSize,
            (QuickRow::TvSize, Platform::Psx) => QuickRow::PsxSize,
            (QuickRow::BlackBorder, Platform::Gb) => QuickRow::GbBlackBorder,
            (QuickRow::BlackBorder, Platform::Gbc) => QuickRow::GbcBlackBorder,
            (QuickRow::BlackBorder, Platform::Gba) => QuickRow::GbaBlackBorder,
            (QuickRow::ScreenLight, Platform::Gbc | Platform::Gb) => QuickRow::GbcLight,
            (QuickRow::ScreenColour, _) => QuickRow::GbcColour,
            (QuickRow::Cable, Platform::Nes) => QuickRow::NesCable,
            (QuickRow::Cable, Platform::Snes | Platform::Md) => QuickRow::SnesCable,
            (QuickRow::Cable, Platform::Psx) => QuickRow::PsxCable,
            (QuickRow::Colors, Platform::Nes) => QuickRow::NesColors,
            (QuickRow::Colors, Platform::Snes | Platform::Md) => QuickRow::SnesColors,
            (QuickRow::Colors, Platform::Psx) => QuickRow::PsxColors,
            (QuickRow::Scanlines, Platform::Nes) => QuickRow::NesScanlines,
            (QuickRow::Scanlines, Platform::Snes | Platform::Md) => QuickRow::SnesScanlines,
            (QuickRow::Scanlines, Platform::Psx) => QuickRow::PsxScanlines,
            (QuickRow::Mask, Platform::Nes) => QuickRow::NesMask,
            (QuickRow::Mask, Platform::Snes | Platform::Md) => QuickRow::SnesMask,
            (QuickRow::Mask, Platform::Psx) => QuickRow::PsxMask,
            (QuickRow::Afterglow, Platform::Nes) => QuickRow::NesAfterglow,
            (QuickRow::Afterglow, Platform::Snes | Platform::Md) => QuickRow::SnesAfterglow,
            (QuickRow::Afterglow, Platform::Psx) => QuickRow::PsxAfterglow,
            (row, _) => row,
        }
    }

    pub fn quick_value(&self, row: QuickRow) -> Option<QuickValue> {
        match row {
            QuickRow::Shader
            | QuickRow::ScreenLight
            | QuickRow::ScreenColour
            | QuickRow::PixelTransparency
            | QuickRow::LcdGhosting
            | QuickRow::SharpPixels
            | QuickRow::BlackBorder
            | QuickRow::Cable
            | QuickRow::Colors
            | QuickRow::Scanlines
            | QuickRow::Mask
            | QuickRow::Afterglow
            | QuickRow::ScreenShape
            | QuickRow::TvSize => match self.playing_row(row) {
                stood_in if stood_in != row => self.quick_value(stood_in),
                _ => None,
            },
            QuickRow::SgbBorder => Some(match self.state.sgb_border {
                1 => QuickValue::BorderGravy,
                2 => QuickValue::BorderOff,
                11 => QuickValue::Border1,
                n @ 12..=18 if self.sgb_two() => {
                    QuickValue::ALL[QuickValue::Border2Circuit.index() + usize::from(n - 12)]
                }
                n @ 12..=18 => QuickValue::ALL[QuickValue::Border2.index() + usize::from(n - 12)],
                _ => QuickValue::BorderAuto,
            }),
            QuickRow::NesCable => Some(cable_value(self.state.tv_cable_nes)),
            QuickRow::Disc => Some([QuickValue::Disc1, QuickValue::Disc2, QuickValue::Disc3, QuickValue::Disc4, QuickValue::Disc5][self.current_disc().min(4) as usize]),
            QuickRow::SnesCable => Some(cable_value(self.snes_screen_now().tv_cable)),
            QuickRow::PsxCable => Some(cable_value(self.state.tv_cable_psx)),
            QuickRow::NesColors => Some(colors_value(self.state.nes_colors)),
            QuickRow::SnesColors => Some(colors_value(self.snes_screen_now().colors)),
            QuickRow::PsxColors => Some(colors_value(self.state.psx_colors)),
            QuickRow::NesScanlines => Some(QuickValue::flag(
                self.state.tv_scanlines_nes || self.state.tv_mask_nes || self.state.tv_afterglow_nes,
            )),
            QuickRow::SnesScanlines => {
                let t = self.snes_screen_now();
                Some(QuickValue::flag(t.tv_scanlines || t.tv_mask || t.tv_afterglow))
            }
            QuickRow::NesMask => Some(QuickValue::flag(self.state.tv_mask_nes)),
            QuickRow::SnesMask => Some(QuickValue::flag(self.snes_screen_now().tv_mask)),
            QuickRow::PsxMask => Some(QuickValue::flag(self.state.tv_mask_psx)),
            QuickRow::PsxScanlines => Some(QuickValue::flag(
                self.state.tv_scanlines_psx || self.state.tv_mask_psx || self.state.tv_afterglow_psx,
            )),
            QuickRow::NesAfterglow => Some(QuickValue::flag(self.state.tv_afterglow_nes)),
            QuickRow::SnesAfterglow => Some(QuickValue::flag(self.snes_screen_now().tv_afterglow)),
            QuickRow::PsxAfterglow => Some(QuickValue::flag(self.state.tv_afterglow_psx)),
            QuickRow::ScreenNes | QuickRow::ScreenSnes | QuickRow::NightSchedule => None,
            QuickRow::FastForward => QuickValue::speed(self.state.ff_speed),
            QuickRow::GbTransparency => Some(QuickValue::flag(self.state.pixel_transparency_gb)),
            QuickRow::GbcTransparency => Some(QuickValue::flag(self.state.pixel_transparency_gbc)),
            QuickRow::GbaTransparency => Some(QuickValue::flag(self.state.pixel_transparency_gba)),
            QuickRow::GbGhosting => Some(QuickValue::flag(self.state.lcd_ghosting_gb)),
            QuickRow::GbcGhosting => Some(QuickValue::flag(self.state.lcd_ghosting_gbc)),
            QuickRow::GbaGhosting => Some(QuickValue::flag(self.state.lcd_ghosting_gba)),
            QuickRow::GbSharp => Some(QuickValue::flag(self.state.sharp_pixels_gb)),
            QuickRow::GbcSharp => Some(QuickValue::flag(self.state.sharp_pixels_gbc)),
            QuickRow::GbaSharp => Some(QuickValue::flag(self.state.sharp_pixels_gba)),
            QuickRow::ScreenColors => None,
            QuickRow::NesSharp => Some(QuickValue::flag(self.state.sharp_pixels_nes)),
            QuickRow::SnesSharp => Some(QuickValue::flag(self.snes_screen_now().sharp_pixels)),
            QuickRow::PsxSharp => Some(QuickValue::flag(self.state.sharp_pixels_psx)),
            // The PlayStation: the TV's 4:3, or across a 3:2 panel; no 8:7 of its own.
            QuickRow::PsxSize => Some(tv_size_value(if self.state.tv_full_psx && slot_gfx::framed(self.panel) { TvSize::Full } else { TvSize::Tv })),
            QuickRow::NesSize | QuickRow::SnesSize => {
                Some(tv_size_value(self.tv_size(row == QuickRow::SnesSize)))
            }
            QuickRow::GbSize | QuickRow::GbcSize => Some(match self.picture_mode(row == QuickRow::GbcSize) {
                VideoMode::Stretch => QuickValue::Ratio4x3,
                VideoMode::FillHeight => QuickValue::Ratio10x9,
                VideoMode::Actual => QuickValue::Integer,
            }),
            QuickRow::GbaShape => Some(if self.state.gba_shape {
                QuickValue::Ratio3x2
            } else {
                QuickValue::Ratio4x3
            }),
            QuickRow::GbaShader => Some(QuickValue::flag(self.state.shader_gba != Shader::Off)),
            QuickRow::GbShader => Some(QuickValue::flag(self.state.shader_gb != Shader::Off)),
            QuickRow::GbcShader => Some(QuickValue::flag(self.state.shader_gbc != Shader::Off)),
            QuickRow::Rumble => Some(QuickValue::flag(self.rumble_enabled())),
            QuickRow::HomeWifi => Some(QuickValue::flag(self.state.home_wifi_enabled)),
            QuickRow::Bluetooth => Some(QuickValue::flag(self.state.bluetooth_enabled)),
            QuickRow::BtMineHeading
            | QuickRow::BtOtherHeading
            | QuickRow::BtMine0
            | QuickRow::BtMine1
            | QuickRow::BtMine2
            | QuickRow::BtMine3
            | QuickRow::BtOther0
            | QuickRow::BtOther1
            | QuickRow::BtOther2
            | QuickRow::BtOther3
            | QuickRow::BtOther4
            | QuickRow::BtOther5 => None,
            QuickRow::AutoTime => Some(QuickValue::flag(self.auto_time_on())),
            QuickRow::Clock24 => Some(QuickValue::flag(self.state.clock_24h)),
            QuickRow::Brightness | QuickRow::Temperature | QuickRow::NightTemp => Some(QuickValue::Slider),
            QuickRow::NightShift => Some(QuickValue::flag(self.state.night_shift)),
            QuickRow::NightFrom | QuickRow::NightTo => Some(QuickValue::Text),
            QuickRow::RaToggle => Some(QuickValue::flag(self.state.achievements && self.ra_login())),
            QuickRow::GbcBlackBorder => Some(QuickValue::flag(self.state.gbc_black_border)),
            QuickRow::GbcLight => Some(GBC_LIGHTS[usize::from(self.state.gbc_light.min(2))]),
            QuickRow::GbcColour => Some(GBC_COLOURS[usize::from(self.state.gbc_colour.min(2))]),
            QuickRow::GbBlackBorder => Some(QuickValue::flag(self.state.gb_black_border)),
            QuickRow::GbaBlackBorder => Some(QuickValue::flag(self.state.gba_black_border)),
            QuickRow::EjectSave => Some(QuickValue::flag(self.state.eject_save)),
            QuickRow::Turbo => Some(QuickValue::flag(self.state.turbo)),
            QuickRow::FpsCounter => Some(QuickValue::flag(self.state.show_fps)),
            QuickRow::Rewind => Some(QuickValue::flag(self.state.rewind)),

            QuickRow::Recents => Some(QuickValue::flag(self.state.show_recents)),
            QuickRow::Deck => Some(QuickValue::flag(self.state.show_deck)),
            QuickRow::DustWear => Some(QuickValue::flag(self.state.dust_wear)),
            QuickRow::ShowTitles => Some(match (self.state.show_titles, self.state.fade_titles) {
                (false, _) => QuickValue::BorderOff,
                (true, false) => QuickValue::Always,
                (true, true) => QuickValue::Fade,
            }),
            QuickRow::WallpaperTint => Some(match self.state.wallpaper_tint {
                WallpaperTint::Off => QuickValue::Off,
                WallpaperTint::Low => QuickValue::Low,
                WallpaperTint::Medium => QuickValue::Medium,
                WallpaperTint::High => QuickValue::High,
            }),
            QuickRow::FavoriteGold => Some(QuickValue::flag(self.gold_slots_on())),
            QuickRow::FavoriteMark => Some(match self.state.favorite_mark {
                FavoriteMark::Highlight => QuickValue::WhiteGlow,
                FavoriteMark::Star => QuickValue::StarMark,
                FavoriteMark::Off => QuickValue::OffChoice,
            }),
            QuickRow::Theme => Some(match self.state.appearance {
                slot_store::Appearance::Dark => QuickValue::Dark,
                slot_store::Appearance::Light => QuickValue::Light,
                slot_store::Appearance::Originals => QuickValue::Originals,
            }),
            QuickRow::AddNetwork
            | QuickRow::SavedNetworks
            | QuickRow::Wps
            | QuickRow::RomManager
            | QuickRow::DateTime
            | QuickRow::Nearby0
            | QuickRow::Nearby1
            | QuickRow::Nearby2
            | QuickRow::Nearby3
            | QuickRow::Nearby4
            | QuickRow::Nearby5
            | QuickRow::Nearby6
            | QuickRow::Nearby7
            | QuickRow::NearbyHeading
            | QuickRow::OtherNetwork
            | QuickRow::MineHeading
            | QuickRow::Mine0
            | QuickRow::Mine1
            | QuickRow::Mine2
            | QuickRow::Mine3
            | QuickRow::NetStatus
            | QuickRow::NetSignal
            | QuickRow::NetSecurity
            | QuickRow::NetAddress
            | QuickRow::NetForget
            | QuickRow::TimeZone
            | QuickRow::About
            | QuickRow::Screenshots
            | QuickRow::Screen
            | QuickRow::Game
            | QuickRow::General
            | QuickRow::Network
            | QuickRow::ConnectedTo
            | QuickRow::Wallpaper
            | QuickRow::Resume
            | QuickRow::States
            | QuickRow::Instructions
            | QuickRow::Cheats
            | QuickRow::NoStates
            | QuickRow::NoCheats
            | QuickRow::NoInstructions
            | QuickRow::ClearCache
            | QuickRow::Achievements
            | QuickRow::GameScreenshots
            | QuickRow::Settings
            | QuickRow::ExitGame
            | QuickRow::PlayScreen
            | QuickRow::PlayGameplay
            | QuickRow::Palette
            | QuickRow::GbPalettes
            | QuickRow::ScreenGba
            | QuickRow::ScreenGbc
            | QuickRow::ScreenGb
            | QuickRow::GbBezel
            | QuickRow::GbcBezel
            | QuickRow::GbaBezel
            | QuickRow::Bezel
            | QuickRow::Buttons
            | QuickRow::Sleep
            | QuickRow::Restart
            | QuickRow::PowerOff => None,
            QuickRow::AutoSleep => Some(auto_sleep_value(self.state.auto_sleep_secs)),
            QuickRow::DeepSleep => Some(deep_sleep_value(self.state.deep_sleep_mins)),
            QuickRow::ResumeGame => Some(QuickValue::flag(self.state.resume_game)),
            QuickRow::Vibration => Some(QuickValue::flag(self.state.vibration)),
            QuickRow::BootPicture => Some(QuickValue::flag(self.state.boot_picture)),
            QuickRow::RememberPosition => Some(
                self.state
                    .start_shelf
                    .as_deref()
                    .and_then(|k| START_SHELVES.iter().find(|(key, _)| *key == k))
                    .map_or(
                        if self.state.remember_position { QuickValue::StartLast } else { QuickValue::Hide },
                        |(_, v)| *v,
                    ),
            ),
        }
    }

    pub fn set_screen_cal_faces(&mut self, faces: slot_ui::ScreenCalFaces) {
        self.screen_cal_faces = Some(faces);
    }

    fn open_screen_colors(&mut self) {
        let now = self.now() as u64;
        self.calibrate.open_console(self.root.as_deref(), now);
        self.phase = Phase::ScreenColors;
        // The test pictures are judged at the panel's full light; B gives the own level back.
        if let Some(power) = &mut self.power {
            power.set_backlight(BRIGHTNESS_MAX + 1);
        }
    }

    /// A on Screen Calibration: the colours kept on the card, the screen stays open.
    fn save_screen_colors(&mut self) {
        match self.calibrate.save_console(self.root.as_deref()) {
            Ok(()) => {
                // No switch any more (Roy 21-nov): a saved calibration is on; a card that
                // never saved one keeps the bare panel, as the old switch's Off default did.
                if self.state.calibration_off {
                    self.state.calibration_off = false;
                    self.persist();
                }
                self.show_toast(Toast::ScreenSaved)
            }
            Err(e) => {
                eprintln!("slot: display calibration: could not save: {e}");
                self.show_toast(Toast::CardUnwritable);
            }
        }
    }

    /// A on an explain page: what it explains opens.
    fn open_explained(&mut self) {
        if self.explain_row == QuickRow::Screen {
            self.open_game_settings();
        } else {
            self.open_screen_colors();
        }
    }

    /// The consoles Game Settings goes round, in the shelf's order.
    const GS_CONSOLES: [Platform; 7] = [Platform::Gb, Platform::Gbc, Platform::Gba, Platform::Nes, Platform::Snes, Platform::Md, Platform::Psx];

    /// Game Settings opens on the console last played, else the Game Boy.
    fn open_game_settings(&mut self) {
        let console = self.state.recents.first().map_or(Platform::Gb, |r| r.platform);
        self.phase = Phase::GameSettings { console };
        self.in_game_menu = Some(QuickRow::PlayScreen);
    }

    /// Game Settings' console, whose test card shows behind its menu (Roy 28-nov: a test card,
    /// not a game's picture, so nobody takes it for a game).
    pub fn game_settings_console(&self) -> Option<Platform> {
        match self.phase {
            Phase::GameSettings { console } => Some(console),
            _ => None,
        }
    }

    /// B on Game Settings' first list: back to the manual at its page, as Calibrate.
    fn close_game_settings(&mut self) {
        if self.gs_closing.is_none() {
            self.gs_closing = Some(self.now() as u64);
        }
    }

    fn game_settings_input(&mut self, console: Platform, action: Action) {
        if self.gs_closing.is_some() {
            return;
        }
        let Some(row) = self.in_game_menu else {
            return self.close_game_settings();
        };
        let hidden = self.in_game_hidden();
        let start = row.page() == QuickRow::PLAY.as_slice();
        match action {
            Action::GbaDown(Btn::Up) => self.in_game_menu = Some(row.up(&hidden)),
            Action::GbaDown(Btn::Down) => self.in_game_menu = Some(row.down(&hidden)),
            Action::GbaDown(Btn::Left) if !start => self.change_setting(row, false),
            Action::GbaDown(Btn::Right) if !start => self.change_setting(row, true),
            Action::GbaDown(Btn::A) if start => {
                if let Some(child) = row.child().and_then(|c| c.shown(&hidden).first().copied()) {
                    self.in_game_menu = Some(child);
                }
            }
            Action::GbaDown(Btn::A) if self.quick_value(row).is_some() => self.change_setting(row, true),
            Action::GbaDown(Btn::B) if start => self.close_game_settings(),
            Action::GbaDown(Btn::B) => {
                self.persist();
                self.in_game_menu = row.parent_in_game();
            }
            Action::GbaDown(b @ (Btn::L1 | Btn::R1)) => {
                let n = Self::GS_CONSOLES.len();
                let at = Self::GS_CONSOLES.iter().position(|c| *c == console).unwrap_or(0);
                let next = Self::GS_CONSOLES[if b == Btn::R1 { (at + 1) % n } else { (at + n - 1) % n }];
                self.phase = Phase::GameSettings { console: next };
                // The rows this console shows: the same one if it has it, else its first.
                let hidden = self.in_game_hidden();
                if hidden.contains(&row) || !row.shown(&hidden).contains(&row) {
                    self.in_game_menu = row.shown(&hidden).first().copied();
                }
            }
            Action::QuickMenu => {
                self.in_game_menu = None;
                self.persist();
                self.phase = Phase::Shelf;
            }
            _ => {}
        }
    }

    /// B closes Screen Calibration: the saved colours back, unsaved changes go.
    fn close_screen_colors(&mut self) {
        self.calibrate.close_console(self.root.as_deref(), self.now() as u64);
        self.phase = Phase::QuickMenu { row: self.explain_row };
        if let Some(power) = &mut self.power {
            power.set_backlight(self.state.brightness + 1);
        }
    }

}

fn trusted_write(
    snapshot: &dyn Snapshot,
    state: Vec<u8>,
    verb: &str,
) -> (Option<Vec<u8>>, Option<Vec<u8>>) {
    let state = if snapshot.resume_trusted() {
        Some(state)
    } else {
        eprintln!(
            "slot: {verb}: the core refused the resume it was given, not overwriting the saved one"
        );
        None
    };
    (state, trusted_sav(snapshot, verb))
}

fn trusted_sav(snapshot: &dyn Snapshot, verb: &str) -> Option<Vec<u8>> {
    let sav = snapshot.save_ram();
    if snapshot.save_ram_trusted() {
        return sav;
    }
    if sav.is_some() {
        eprintln!(
            "slot: {verb}: the core refused the save ram it was given, not overwriting the saved one"
        );
    }
    None
}

fn up(level: u8, step: u8, max: u8) -> u8 {
    level.saturating_add(step).min(max)
}

const OWN_WALLPAPER_EXTRA_WASH: f32 = 0.08;

fn tint_alpha(tint: WallpaperTint) -> f32 {
    match tint {
        WallpaperTint::Off => 0.0,
        WallpaperTint::Low => 0.25,
        WallpaperTint::Medium => 0.45,
        WallpaperTint::High => 0.65,
    }
}

fn deep_sleep_value(mins: u16) -> QuickValue {
    match mins {
        5 => QuickValue::Sleep5m,
        10 => QuickValue::Sleep10m,
        30 => QuickValue::Sleep30m,
        _ => QuickValue::Sleep5m,
    }
}

fn auto_sleep_value(secs: u16) -> QuickValue {
    match secs {
        30 => QuickValue::Sleep30s,
        60 => QuickValue::Sleep1m,
        300 => QuickValue::Sleep5m,
        _ => QuickValue::Sleep1m,
    }
}

fn ff_next(from: u8, right: bool) -> u8 {
    let n = FF_SPEEDS.len();
    let at = FF_SPEEDS.iter().position(|&v| v == from).unwrap_or(0);
    FF_SPEEDS[if right {
        (at + 1) % n
    } else {
        (at + n - 1) % n
    }]
}

fn clock_screen(utc: i64, zone: TimeZone, h24: bool, from_menu: bool) -> Phase {
    Phase::SetClock {
        picker: ClockPicker::local(utc, zone).hours24(h24),
        seed: utc - utc.rem_euclid(60),
        from_menu,
        night: None,
    }
}

/// How far into a puff the cart is drawn clean.
const BLOW_CLEAN_MS: Millis = 450;

extern "C" {
    fn tzset();
}

/// The cart clock in a core (Pokémon Ruby/Sapphire/Emerald, Boktai) reads
/// local time through libc; give it the zone of the menu clock, not UTC.
fn tell_libc_the_zone(zone: TimeZone) {
    std::env::set_var("TZ", zone.posix());
    unsafe { tzset() };
}

fn system_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn free_stamp(ring: &StateRing, now: i64) -> String {
    let taken: Vec<String> = ring
        .list()
        .map(|l| l.into_iter().map(|e| e.stamp).collect())
        .unwrap_or_default();
    // Network time may move the clock backwards. Keep a new snapshot after the newest stored
    // one so eviction cannot throw away the save just made.
    let newest = taken
        .iter()
        .filter_map(|s| slot_store::parse_stamp(s))
        .max();
    let mut secs = newest.map_or(now, |latest| now.max(latest.saturating_add(1)));
    let mut stamp = format_stamp(secs);
    while taken.contains(&stamp) {
        secs += 1;
        stamp = format_stamp(secs);
    }
    stamp
}

fn bezel_slot(platform: Platform) -> usize {
    match platform {
        Platform::Gba | Platform::Nes | Platform::Snes | Platform::Psx | Platform::Md => 0,
        Platform::Gb => 1,
        Platform::Gbc => 2,
    }
}

#[cfg(test)]
mod network_time_tests {
    use super::*;

    #[test]
    fn backward_clock_correction_does_not_evict_the_new_snapshot() {
        let d = tempfile::tempdir().unwrap();
        let ring = StateRing::new(d.path(), Platform::Gba, Core::Mgba, "Example");
        let now = 1_800_000_000;
        for n in 0..slot_store::RING_MAX {
            ring.push(&[n as u8], &[], &format_stamp(now + n as i64))
                .unwrap();
        }
        let stamp = free_stamp(&ring, now - 3600);
        ring.push(b"latest", &[], &stamp).unwrap();
        assert_eq!(ring.list().unwrap()[0].stamp, stamp);
        assert_eq!(ring.read(&stamp).unwrap().0, b"latest");
        assert_eq!(ring.list().unwrap().len(), slot_store::RING_MAX);
    }
}

/// A studio tab's name's place among the faces: colour, label, marker.
/// The slot drops this far out of view below the screen's edge.
const SLOT_RISE_PX: f32 = 80.0;
/// A new case: the slot hops this high, settling in SLOT_HOP_S.
const SLOT_HOP_PX: f32 = 7.0;
const SLOT_HOP_S: f32 = 0.42;

/// How far the cart has flown off (0 held, 1 gone), and how far the slot has risen into view
/// (0 down, 1 in place), while the studios switch: the password check's spring (Roy: playful).
fn studio_moves(picker: &ShellPicker, now: Millis) -> (f32, f32) {
    let (Some(slot), (since, _)) = (picker.slot_mode(), picker.slot_motion(now)) else {
        return (0.0, 0.0);
    };
    let Some(s) = since else {
        return (0.0, 0.0);
    };
    // Opened straight on the slot (START): the slot already stands there, it does not rise.
    let rise = |r: f32| if picker.straight() { 1.0 } else { r };
    match slot {
        // Closed from the slot's studio, the cart comes back down with the closing and glides
        // home to the shelf, as from the cart's (Roy 2026-11-06: it popped up in the middle).
        true if picker.closing() => {
            let back = slot_ui::lift_of(picker.openness(now));
            (ease((s / 0.28).min(1.0)) * back, rise(spring(s - 0.08)))
        }
        // the cart flies up quick, the slot springs up a beat behind it
        true => (ease((s / 0.28).min(1.0)), rise(spring(s - 0.08))),
        // the slot drops, the cart comes down and springs into place
        false => (1.0 - spring(s - 0.06), 1.0 - ease((s / 0.22).min(1.0))),
    }
}

/// Moves draws up or down.
fn nudge(draws: &mut [Draw], dy: f32) {
    for d in draws {
        match d {
            Draw::Rect { y, .. }
            | Draw::Tex { y, .. }
            | Draw::Part { y, .. }
            | Draw::Turned { y, .. }
            | Draw::Tint { y, .. }
            | Draw::Shade { y, .. }
            | Draw::Slice { y, .. }
            | Draw::Light { y, .. }
            | Draw::Dim { y, .. }
            | Draw::Mul { y, .. }
            | Draw::Tilt { y, .. } => *y += dy,
            Draw::Game | Draw::Shot { .. } | Draw::Blur { .. } => {}
        }
    }
}

fn tab_face(tab: shell_picker::Tab) -> usize {
    match tab {
        shell_picker::Tab::Colour => 0,
        shell_picker::Tab::Label => 1,
        shell_picker::Tab::Marker => 2,
    }
}

/// The in-game Screen rows only a TV console has.
const TV_ROWS: [QuickRow; 5] = [
    QuickRow::Cable,
    QuickRow::Colors,
    QuickRow::Scanlines,
    QuickRow::Mask,
    QuickRow::Afterglow,
];

/// A TV console's screen effects, as they are drawn.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct TvLook {
    pub cable: TvCable,
    pub colors: NesColors,
    pub scanlines: bool,
    pub mask: bool,
    pub afterglow: bool,
}

fn cable_value(cable: TvCable) -> QuickValue {
    match cable {
        TvCable::Off => QuickValue::Off,
        TvCable::Rf => QuickValue::Rf,
        TvCable::Composite => QuickValue::Composite,
        TvCable::SVideo => QuickValue::SVideo,
        TvCable::Rgb => QuickValue::Rgb,
    }
}

fn colors_value(colors: NesColors) -> QuickValue {
    match colors {
        NesColors::Standard => QuickValue::Standard,
        NesColors::Sony => QuickValue::Sony,
        NesColors::Authentic => QuickValue::Authentic,
    }
}

fn step_colors(colors: NesColors, right: bool) -> NesColors {
    let all = NesColors::ALL;
    let at = all.iter().position(|c| *c == colors).unwrap_or(0);
    let n = all.len();
    all[if right { (at + 1) % n } else { (at + n - 1) % n }]
}

/// The next cable along, an aerial's RF signal too (the NES's slot. filters itself).
/// RGB is not offered (Roy).
fn step_cable(cable: TvCable, right: bool) -> TvCable {
    let all: Vec<TvCable> = TvCable::ALL
        .into_iter()
        .filter(|c| *c != TvCable::Rgb)
        .collect();
    let at = all.iter().position(|c| *c == cable).unwrap_or(0);
    let n = all.len();
    all[if right {
        (at + 1) % n
    } else {
        (at + n - 1) % n
    }]
}

/// The label search's words, for the frontend to make faces of.
pub struct SearchWords {
    pub heading: String,
    pub typed: Option<String>,
    pub status: Option<String>,
    /// Each game found: its name and its platform.
    pub rows: Vec<(String, String)>,
    /// Under the status on a message screen.
    pub note: Option<String>,
    /// Large over the status on a message screen.
    pub big: Option<String>,
    /// A QR code over the big line.
    pub qr: Option<String>,
    /// False keeps a network's name as it is written.
    pub upper: bool,
    /// The status is the page's subject (an address, a network) and shows larger.
    pub large_status: bool,
    /// The rows in the menus' own size (26 px), as the label search lists them.
    pub menu_rows: bool,
    pub wps: bool,
    /// In the empty field instead of the purpose's own words.
    pub placeholder: Option<String>,
    /// A "do this" page laid out like an instruction manual.
    pub guide: Option<crate::list_page::GuideWords>,
}

/// A draw seen through a camera that scales by `k` and then shifts by (`dx`, `dy`), at `alpha`.
fn zoom_draw(d: &mut Draw, k: f32, dx: f32, dy: f32, alpha: f32) {
    let place = |x: &mut f32, y: &mut f32, w: &mut f32, h: &mut f32| {
        *x = *x * k + dx;
        *y = *y * k + dy;
        *w *= k;
        *h *= k;
    };
    match d {
        // The Super Game Boy's shadow (a Shade) goes with the camera too: left out, it stood
        // full-size and full-strength in the band's place while the zoom ran (Roy, xh1).
        Draw::Rect { x, y, w, h, colour }
        | Draw::Tint {
            x, y, w, h, colour, ..
        }
        | Draw::Shade {
            x, y, w, h, colour, ..
        }
        | Draw::Slice {
            x, y, w, h, colour, ..
        } => {
            place(x, y, w, h);
            colour[3] *= alpha;
        }
        Draw::Tex {
            x,
            y,
            w,
            h,
            alpha: a,
            ..
        }
        | Draw::Part {
            x,
            y,
            w,
            h,
            alpha: a,
            ..
        }
        | Draw::Turned {
            x,
            y,
            w,
            h,
            alpha: a,
            ..
        }
        | Draw::Light {
            x,
            y,
            w,
            h,
            alpha: a,
            ..
        } => {
            place(x, y, w, h);
            *a *= alpha;
        }
        _ => {}
    }
}

/// Where a console's own housing sits among the Originals slots (after the twelve themed ones).
fn orig_kind(platform: Platform) -> usize {
    match platform {
        Platform::Gba => 0,
        Platform::Gb => 1,
        Platform::Gbc => 2,
        Platform::Nes => 3,
        Platform::Snes | Platform::Psx | Platform::Md => 4,
    }
}

/// This device's address on the home network: the source a route to the internet would use.
/// Connecting a UDP socket sends nothing.
/// Night Shift walks to its temperature over this many minutes.
const NIGHT_RAMP_MIN: i32 = 60;

/// A time of day, from minutes after midnight, in the clock's own style.
fn minutes_text(m: u16, h24: bool) -> String {
    let (h, min) = (m / 60, m % 60);
    if h24 {
        return format!("{h:02}:{min:02}");
    }
    format!("{}:{min:02} {}", if h % 12 == 0 { 12 } else { h % 12 }, if h < 12 { "AM" } else { "PM" })
}

fn local_address() -> Option<String> {
    let socket = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("1.1.1.1:80").ok()?;
    let ip = socket.local_addr().ok()?.ip();
    (!ip.is_unspecified()).then(|| ip.to_string())
}

/// The spinner on the password screen, between the words and the legend.
/// How long the spinner takes to be drawn in once the password is taken, in seconds.
const SPIN_OUT_S: f32 = 0.16;
/// The check pops out this long after the spinner starts going.
const CHECK_DELAY_S: f32 = 0.08;
/// How long the check takes to draw itself, in seconds.
const CHECK_DRAW_S: f32 = 0.3;

/// A little spring from 0 to 1: up past 1 by about a fifth, back under, and settled in
/// about half a second. The playful pop of the password check.
fn spring(t: f32) -> f32 {
    if t <= 0.0 {
        return 0.0;
    }
    1.0 - (-7.0 * t).exp() * (14.0 * t).cos()
}

/// The password check's spinner and check: as large as the Wi-Fi sign they stand in for.
const CHECK_SPIN_R: f32 = 30.0;
const CHECK_SIZE: f32 = 34.0;
const CHECK_DOT: f32 = 9.0;
const CHECK_STROKE: f32 = 7.0;
/// How long the check stays on the password screen before the Network page comes back.
const TAKEN_MS: Millis = 1800;

/// How long a join is waited for before it is given up.
const JOIN_MS: Millis = 30_000;
/// After Wi-Fi comes on, Searching this long before Not Connected.
const SEARCH_MS: Millis = 25_000;
/// The Network page looks around again this often.
const SCAN_MS: Millis = 10_000;

/// A network just chosen.
#[derive(Clone, Debug)]
enum Join {
    /// Its password being tried, on its own screen.
    Checking { ssid: String, until: Millis },
    /// Taken, or a saved or open one: its row says Connecting until there is an address.
    Connecting { ssid: String, until: Millis },
}

impl Join {
    fn ssid(&self) -> &str {
        match self {
            Join::Checking { ssid, .. } | Join::Connecting { ssid, .. } => ssid,
        }
    }
}

/// A signal in dBm as one to three bars.
fn bars(dbm: i32) -> u8 {
    match dbm {
        d if d >= -55 => 3,
        d if d >= -70 => 2,
        _ => 1,
    }
}

/// The Network page's words: the joined row's label, the networks nearby, the values of the
/// moment and the details' title.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct NetworkWords {
    pub label: String,
    /// Rows named for the moment: the Bluetooth devices.
    pub names: Vec<(QuickRow, String)>,
    pub nearby: Vec<(String, bool, u8)>,
    pub texts: Vec<(QuickRow, String)>,
    pub title: Option<String>,
}

/// The finish row in the slot studio: the Pearls among the Metallic ones (Roy 2026-11-12),
/// their sheen still their own.
fn studio_finish(f: slot_ui::SlotFinish) -> slot_ui::SlotFinish {
    match f {
        slot_ui::SlotFinish::Pearl => slot_ui::SlotFinish::Metallic,
        f => f,
    }
}

/// The NES and SNES picture's size: the TV's 4:3, the console's own 8:7, or the whole screen
/// of a 3:2 panel.
#[derive(Clone, Copy, PartialEq, Eq)]
enum TvSize {
    Tv,
    Native,
    Full,
}

fn tv_size_value(size: TvSize) -> QuickValue {
    match size {
        TvSize::Tv => QuickValue::Ratio4x3,
        TvSize::Native => QuickValue::Ratio8x7,
        TvSize::Full => QuickValue::Ratio3x2,
    }
}

/// A 64x64 (any square) RGBA badge as `n` x `n` RGB, each pixel the mean of its block.
#[cfg(feature = "retroachievements")]
fn shrink_rgba(px: &[u8], n: usize) -> Vec<u8> {
    let side = ((px.len() / 4) as f64).sqrt() as usize;
    if side < n || n == 0 {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(n * n * 3);
    for j in 0..n {
        for i in 0..n {
            let (x0, x1, y0, y1) = (i * side / n, (i + 1) * side / n, j * side / n, (j + 1) * side / n);
            let mut acc = [0u32; 3];
            let mut k = 0u32;
            for y in y0..y1 {
                for x in x0..x1 {
                    let o = (y * side + x) * 4;
                    // Transparent corners read as the window's white.
                    let a = u32::from(px[o + 3]);
                    for c in 0..3 {
                        acc[c] += (u32::from(px[o + c]) * a + 255 * (255 - a)) / 255;
                    }
                    k += 1;
                }
            }
            out.extend(acc.map(|v| (v / k.max(1)) as u8));
        }
    }
    out
}
