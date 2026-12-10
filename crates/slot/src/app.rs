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
/// Room between the battery's percentage and the cheats robber in the menu corner.
const MENU_BADGE_GAP: f32 = 4.0;
/// How long an achievement's unlock bar stays.
const RA_TOAST_MS: Millis = 4000;
const RATIO_NOTE_MS: Millis = 1800;
/// The in-game menu fading out behind the booklet coming in.
/// The in-game menu's fade in and out.
const MENU_FADE_MS: f32 = 140.0;
/// Softness laid over the booklets like a print (0 sharp, 1 = 9 px): about 0.6 px; negative to the
/// compositor = with the ink spread.
#[allow(dead_code)]
const BOOKLET_PRINT_SOFT: f32 = 0.07;
const READER_MENU_HOLD_MS: f32 = 120.0;
const READER_MENU_FADE_MS: f32 = MENU_FADE_MS;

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
/// goes on while the booklet drops (ms).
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
    /// The booklet's page before it: what the settings do, A starts the picture. Also Game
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
}

impl Rack {
    fn platform(self) -> Option<Platform> {
        match self {
            Rack::Of(p) => Some(p),
            Rack::Recents | Rack::Deck | Rack::Favorites => None,
        }
    }

    fn key(self) -> String {
        match self {
            Rack::Recents => "recents".into(),
            Rack::Deck => "deck".into(),
            Rack::Favorites => "favorites".into(),
            Rack::Of(p) => p.dir_name().to_ascii_lowercase(),
        }
    }

    fn name(self) -> &'static str {
        match self {
            Rack::Recents => "Recents",
            Rack::Deck => "Deck",
            Rack::Favorites => "Favorites",
            Rack::Of(p) => p.name(),
        }
    }
}

/// The shelves the Start Shelf row can fix the console on.
const START_SHELVES: [(&str, QuickValue); 9] = [
    ("recents", QuickValue::StartRecents),
    ("deck", QuickValue::StartDeck),
    ("favorites", QuickValue::StartFavorites),
    ("gb", QuickValue::StartGb),
    ("gbc", QuickValue::StartGbc),
    ("gba", QuickValue::StartGba),
    ("nes", QuickValue::StartNes),
    ("snes", QuickValue::StartSnes),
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
    /// and the booklet drops to the screen by itself; coming back it closes in the rise.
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
    /// The console's screen menu stays up while the booklet comes back (Roy 21-nov): its row
    /// and until when.
    screen_linger: Option<(QuickRow, u64)>,
    /// The same explain page for the in-game screens of their own (Save States, Screen,
    /// Gameplay): which page (0, 1, 2), when it ends, going or coming back, and its row.
    game_explain: Option<(usize, u64, bool, QuickRow)>,
    /// An explain page (Calibrate's or a game screen's) has been drawn at least once: its turn
    /// has started, so the booklet may go on (drop, or turn back) in the same movement.
    explain_drawn: std::cell::Cell<bool>,
    menu_tap: Option<(Millis, Option<QuickRow>)>,
    /// The in-game menu's fade: the row shown last frame and since when, and the row leaving.
    menu_fade: std::cell::Cell<(Option<QuickRow>, Millis, Option<(QuickRow, Millis)>)>,
    /// The main menu coming up over the shelf or going back: was in menu, since when, its last page, was on the shelf, animate.
    menu_scene: std::cell::Cell<(bool, u64, QuickRow, bool, bool)>,
    /// Whether About was showing at the last frame, and when that changed (a short fade each way).
    about_fade: std::cell::Cell<(bool, u64)>,
    sticker_face: Option<TexId>,
    /// The About page in the booklet: its rows' names and values, then the credit lines.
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
    /// page open (0 is the booklet's cover, then the manual's spreads), when it opened, the
    /// page it was put away at (hold MENU: back to the game), and the scans that are there.
    man_count: usize,
    man_busy: bool,
    /// Every page of the manual is on the card (Instructions opens only then).
    man_whole: bool,
    cheats_busy: bool,
    states_probe: std::cell::Cell<(u64, bool)>,
    /// Clear Cache was pressed: the front end empties the card's booklet cache, and when.
    cache_clear: bool,
    reader: Option<usize>,
    reader_since: u64,
    reader_from_menu: bool,
    reader_away: Option<usize>,
    /// The booklet put away is still dropping off the screen until then: the game waits.
    reader_drop_until: u64,
    /// When the last page was turned over to the cover (its leaf shows the booklet's back).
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
    /// 0: the page, 1: the achievements booklet's cover, 2: its black back.
    ra_cover: u8,
    /// Put away with MENU: the page and cover state it comes back at.
    ra_last: Option<((usize, usize, bool), u8)>,
    ra_tex: Option<(TexId, u32, u32)>,
    ra_dirty: bool,
    man_view: Option<usize>,
    /// Where the game booklet was put away (row, Instructions spread): MENU opens it there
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
    ps_atlas: [Option<[TexId; 2]>; slot_ui::PS_GOLD + 1],
    /// The original Game Boy's power switch, knob and tab, in the dark and the light grey.
    power_faces: Option<[(TexId, TexId); 2]>,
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
            ps_atlas: [None; slot_ui::PS_GOLD + 1],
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
        let to = match self.sgb {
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
            // A booklet open in a game: held arrows turn the pages on, and stop at its ends.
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
            .find(|at| !self.shelves[*at].1.carts.is_empty())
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
        if !matches!(platform, Platform::Nes | Platform::Snes | Platform::Psx) {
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
            (QuickRow::SharpPixels, Platform::Snes) => QuickRow::SnesSharp,
            (QuickRow::SharpPixels, Platform::Psx) => QuickRow::PsxSharp,
            (QuickRow::ScreenShape, Platform::Gb) => QuickRow::GbSize,
            (QuickRow::ScreenShape, Platform::Gbc) => QuickRow::GbcSize,
            (QuickRow::ScreenShape, Platform::Gba) => QuickRow::GbaShape,
            (QuickRow::TvSize, Platform::Nes) => QuickRow::NesSize,
            (QuickRow::TvSize, Platform::Snes) => QuickRow::SnesSize,
            (QuickRow::TvSize, Platform::Psx) => QuickRow::PsxSize,
            (QuickRow::BlackBorder, Platform::Gb) => QuickRow::GbBlackBorder,
            (QuickRow::BlackBorder, Platform::Gbc) => QuickRow::GbcBlackBorder,
            (QuickRow::BlackBorder, Platform::Gba) => QuickRow::GbaBlackBorder,
            (QuickRow::ScreenLight, Platform::Gbc | Platform::Gb) => QuickRow::GbcLight,
            (QuickRow::ScreenColour, _) => QuickRow::GbcColour,
            (QuickRow::Cable, Platform::Nes) => QuickRow::NesCable,
            (QuickRow::Cable, Platform::Snes) => QuickRow::SnesCable,
            (QuickRow::Cable, Platform::Psx) => QuickRow::PsxCable,
            (QuickRow::Colors, Platform::Nes) => QuickRow::NesColors,
            (QuickRow::Colors, Platform::Snes) => QuickRow::SnesColors,
            (QuickRow::Colors, Platform::Psx) => QuickRow::PsxColors,
            (QuickRow::Scanlines, Platform::Nes) => QuickRow::NesScanlines,
            (QuickRow::Scanlines, Platform::Snes) => QuickRow::SnesScanlines,
            (QuickRow::Scanlines, Platform::Psx) => QuickRow::PsxScanlines,
            (QuickRow::Mask, Platform::Nes) => QuickRow::NesMask,
            (QuickRow::Mask, Platform::Snes) => QuickRow::SnesMask,
            (QuickRow::Mask, Platform::Psx) => QuickRow::PsxMask,
            (QuickRow::Afterglow, Platform::Nes) => QuickRow::NesAfterglow,
            (QuickRow::Afterglow, Platform::Snes) => QuickRow::SnesAfterglow,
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
            QuickRow::SnesCable => Some(cable_value(self.state.tv_cable_snes)),
            QuickRow::PsxCable => Some(cable_value(self.state.tv_cable_psx)),
            QuickRow::NesColors => Some(colors_value(self.state.nes_colors)),
            QuickRow::SnesColors => Some(colors_value(self.state.snes_colors)),
            QuickRow::PsxColors => Some(colors_value(self.state.psx_colors)),
            QuickRow::NesScanlines => Some(QuickValue::flag(
                self.state.tv_scanlines_nes || self.state.tv_mask_nes || self.state.tv_afterglow_nes,
            )),
            QuickRow::SnesScanlines => Some(QuickValue::flag(
                self.state.tv_scanlines_snes || self.state.tv_mask_snes || self.state.tv_afterglow_snes,
            )),
            QuickRow::NesMask => Some(QuickValue::flag(self.state.tv_mask_nes)),
            QuickRow::SnesMask => Some(QuickValue::flag(self.state.tv_mask_snes)),
            QuickRow::PsxMask => Some(QuickValue::flag(self.state.tv_mask_psx)),
            QuickRow::PsxScanlines => Some(QuickValue::flag(
                self.state.tv_scanlines_psx || self.state.tv_mask_psx || self.state.tv_afterglow_psx,
            )),
            QuickRow::NesAfterglow => Some(QuickValue::flag(self.state.tv_afterglow_nes)),
            QuickRow::SnesAfterglow => Some(QuickValue::flag(self.state.tv_afterglow_snes)),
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
            QuickRow::SnesSharp => Some(QuickValue::flag(self.state.sharp_pixels_snes)),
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
            QuickRow::Booklet => Some(match self.state.book_light {
                true => QuickValue::Light,
                false => QuickValue::Dark,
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
    const GS_CONSOLES: [Platform; 6] = [Platform::Gb, Platform::Gbc, Platform::Gba, Platform::Nes, Platform::Snes, Platform::Psx];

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

    /// B on Game Settings' first list: back to the booklet at its page, as Calibrate.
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

    pub fn set_buttons_faces(&mut self, faces: slot_ui::ButtonsFaces) {
        self.buttons_faces = Some(faces);
    }

    pub fn set_quick_menu_faces(&mut self, faces: QuickMenuFaces) {
        self.quick_menu_faces = Some(faces);
    }

    pub fn set_quick_zone_faces(&mut self, dim: (TexId, u32, u32), lit: (TexId, u32, u32)) {
        self.quick_zone_faces = Some([dim, lit]);
    }

    /// The clock's city for Time Zone, or its bare offset from before cities.
    pub fn zone_name(&self) -> String {
        match self.time_zone() {
            TimeZone::City(zone) => zone.name.to_string(),
            TimeZone::Fixed(min) => {
                let sign = if min < 0 { '-' } else { '+' };
                format!("UTC{sign}{:02}:{:02}", min.abs() / 60, min.abs() % 60)
            }
        }
    }

    pub fn clock_24h(&self) -> bool {
        self.state.clock_24h
    }

    pub fn set_quick_network_faces(&mut self, dim: (TexId, u32, u32), lit: (TexId, u32, u32)) {
        self.quick_network_faces = Some([dim, lit]);
    }

    /// The home network's name while Home Wi-Fi is on and connected.
    pub fn home_network(&self) -> Option<String> {
        self.state
            .home_wifi_enabled
            .then(|| self.radio.home_ssid())
            .flatten()
    }

    pub fn set_quick_clock_faces(&mut self, dim: (TexId, u32, u32), lit: (TexId, u32, u32)) {
        self.quick_clock_faces = Some([dim, lit]);
    }

    pub fn set_quick_wallpaper_faces(&mut self, dim: (TexId, u32, u32), lit: (TexId, u32, u32)) {
        self.quick_wallpaper_faces = Some([dim, lit]);
    }

    pub fn set_quick_bezel_faces(
        &mut self,
        platform: Platform,
        dim: (TexId, u32, u32),
        lit: (TexId, u32, u32),
    ) {
        self.quick_bezel_faces[bezel_slot(platform)] = Some([dim, lit]);
    }

    pub fn bezel_files(&self, platform: Platform) -> Vec<String> {
        match platform {
            Platform::Gba => Vec::new(),
            _ => self
                .root()
                .map(|root| crate::bezel::list(root, platform))
                .unwrap_or_default(),
        }
    }

    fn bezel_choices(&self, _platform: Platform) -> Vec<BezelPick> {
        vec![BezelPick::None]
    }

    fn bezel_pick(&mut self, platform: Platform) -> &mut BezelPick {
        match platform {
            Platform::Gba | Platform::Nes | Platform::Snes | Platform::Psx => &mut self.state.bezel_gba,
            Platform::Gb => &mut self.state.bezel_gb,
            Platform::Gbc => &mut self.state.bezel_gbc,
        }
    }

    pub fn resolved_bezel(&self, platform: Platform) -> BezelPick {
        let pick = match platform {
            Platform::Gba | Platform::Nes | Platform::Snes | Platform::Psx => &self.state.bezel_gba,
            Platform::Gb => &self.state.bezel_gb,
            Platform::Gbc => &self.state.bezel_gbc,
        };
        match self.bezel_choices(platform).contains(pick) {
            true => pick.clone(),
            false => BezelPick::None,
        }
    }

    fn cycle_bezel(&mut self, platform: Platform, right: bool) {
        let choices = self.bezel_choices(platform);
        let key = self.resolved_bezel(platform).key();
        let at = choices.iter().position(|c| c.key() == key).unwrap_or(0);
        let n = choices.len();
        *self.bezel_pick(platform) = choices[if right {
            (at + 1) % n
        } else {
            (at + n - 1) % n
        }]
        .clone();
    }

    pub fn sp_frame(&self) -> bool {
        !self.game_fills() && self.resolved_bezel(self.playing_platform()) == BezelPick::Ags102
    }

    pub fn set_game_bezel(&mut self, tex: Option<TexId>) {
        self.game_bezel = tex;
    }

    pub fn shown_game_bezel(&self) -> Option<TexId> {
        if self.video_mode() != VideoMode::Actual || self.game_fills() {
            return None;
        }
        self.game_bezel
    }

    pub fn wallpaper_files(&self) -> Vec<String> {
        self.root().map(crate::wallpaper::list).unwrap_or_default()
    }

    pub fn wallpaper(&self) -> WallpaperPick {
        self.state.wallpaper.clone()
    }

    /// What Wallpaper shows: Dark, Light or one of your own. A card still on Default (or the
    /// old blur, or the Off there once was) shows the theme's own wallpaper, and so does your
    /// own file while it cannot be loaded.
    pub fn resolved_wallpaper(&self) -> WallpaperPick {
        let theme = if self.light() {
            WallpaperPick::Light
        } else {
            WallpaperPick::Dark
        };
        match &self.state.wallpaper {
            WallpaperPick::Dark => WallpaperPick::Dark,
            WallpaperPick::Light => WallpaperPick::Light,
            WallpaperPick::File(name) => WallpaperPick::File(name.clone()),
            WallpaperPick::Random => WallpaperPick::Random,
            _ => theme,
        }
    }

    pub fn shown_wallpaper(&mut self) -> Option<String> {
        match self.resolved_wallpaper() {
            WallpaperPick::File(name) => Some(name),
            WallpaperPick::Random => self.random_wallpaper(),
            _ => None,
        }
    }

    fn random_wallpaper(&mut self) -> Option<String> {
        if self.random_wallpaper.is_none() {
            let seed = self.wall_secs().unsigned_abs();
            let pick = self
                .root()
                .and_then(|root| crate::wallpaper::pick(root, seed))
                .and_then(|path| Some(path.file_name()?.to_str()?.to_owned()));
            self.random_wallpaper = Some(pick);
        }
        self.random_wallpaper.clone().flatten()
    }

    fn cycle_wallpaper(&mut self, right: bool) {
        let mut choices = vec![WallpaperPick::Dark, WallpaperPick::Light];
        choices.extend(self.wallpaper_files().into_iter().map(WallpaperPick::File));
        let key = self.resolved_wallpaper().key();
        let at = choices.iter().position(|c| c.key() == key).unwrap_or(0);
        let n = choices.len();
        let next = if right {
            (at + 1) % n
        } else {
            (at + n - 1) % n
        };
        self.state.wallpaper = choices[next].clone();
        self.mark_stars();
    }

    /// The wallpaper behind the shelf and menus: the theme's own default, or none (black) when
    /// Wallpaper is Off.
    fn ground_face(&self) -> Option<TexId> {
        match self.resolved_wallpaper() {
            WallpaperPick::None => None,
            WallpaperPick::Light => self.ground_light.or(self.ground),
            WallpaperPick::File(_) | WallpaperPick::Random if self.wallpaper.is_some() => {
                self.wallpaper
            }
            WallpaperPick::File(_) | WallpaperPick::Random if self.light() => {
                self.ground_light.or(self.ground)
            }
            _ => self.ground,
        }
    }

    /// Which About back to show: the one matching the wallpaper, Dark or Light; with your own
    /// wallpaper the dark one, like its menus.
    pub fn about_light(&self) -> bool {
        self.light_ground()
    }

    /// Whether the wallpaper behind the shelf and menus is a light one, so text and shadows on
    /// it go dark. Over your own wallpaper the menus are always the black ones, whatever the
    /// Slot Color (Roy).
    fn light_ground(&self) -> bool {
        match self.resolved_wallpaper() {
            WallpaperPick::Light => true,
            WallpaperPick::File(_) | WallpaperPick::Random => {
                !self.own_wallpaper_shown() && self.light()
            }
            _ => false,
        }
    }

    /// The shelf's console name and game title: on your own wallpaper black over a light one
    /// and white over a dark one, not tied to the menus (Roy 2026-11-17); on Dark and Light as
    /// the menus are.
    fn shelf_ink(&self) -> slot_ui::theme::Ink {
        let face = self.ground_face();
        match self.shadow_grounds.iter().find(|(f, _)| Some(*f) == face) {
            Some((_, ground)) if self.own_wallpaper_shown() => {
                slot_ui::theme::ink(ground.light(tint_alpha(self.state.wallpaper_tint)))
            }
            _ => self.menu_ink(),
        }
    }

    fn menu_ground(&self) -> Option<TexId> {
        self.ground_face()
    }

    /// Dark ink on a light wallpaper, light ink on a dark one or on black (Wallpaper Off).
    /// The light booklet (dark ink on light paper) or the dark one.
    pub fn book_light(&self) -> bool {
        self.state.book_light
    }

    pub fn menu_ink(&self) -> slot_ui::theme::Ink {
        // One menu for every wallpaper: the Dark and Light ones get the same wash, shadow and
        // see-through as your own wallpapers (Roy 2026-11-12, ui9).
        // The system menu follows the wallpaper again, as in v1.3.2 (Roy 5-dec).
        let mut ink = slot_ui::theme::ink(self.light_ground());
        // Over your own wallpaper the wash is a touch darker (Roy 6-dec).
        if self.own_wallpaper_shown() && !self.light_ground() {
            ink.wash[3] = (ink.wash[3] + OWN_WALLPAPER_EXTRA_WASH).min(1.0);
        }
        ink
    }

    /// The booklet picks its own paper, apart from the wallpaper (Roy 2026-11-16).
    pub fn book_ink(&self) -> slot_ui::theme::Ink {
        slot_ui::theme::ink(self.state.book_light)
    }

    /// Words that stand on the wallpaper itself (the slot's name, the game's title, the core
    /// picker's keys): dark on a light wallpaper, light on a dark one, whatever paper the
    /// booklet has (Roy 2026-11-16).
    pub fn wall_ink(&self) -> slot_ui::theme::Ink {
        slot_ui::theme::ink(self.light_ground())
    }

    /// What the held booklet lies over (Roy 16-nov): the shelf as it is, carts and slot.
    fn draw_under_book(&self, out: &mut Vec<Draw>) {
        self.draw_background(out);
        self.shelf().draw_row(self.canvas(), None, 0.0, 0.0, 1.0, out);
        self.draw_idle_slot(out);
        // The clock and battery go as the veil comes, not at once (Roy 22-nov).
        let left = 1.0 - slot_ui::shelf_veil(self.now() as u64);
        if left > 0.01 {
            let from = out.len();
            self.draw_shelf_footer(out);
            for d in &mut out[from..] {
                match d {
                    Draw::Rect { colour, .. } | Draw::Tint { colour, .. } | Draw::Shade { colour, .. } | Draw::Slice { colour, .. } => colour[3] *= left,
                    Draw::Tex { alpha, .. } | Draw::Part { alpha, .. } => *alpha *= left,
                    _ => {}
                }
            }
        }
        // Back from Screen Calibration: its picture lies under the booklet and fades.
        let now = self.now() as u64;
        let _ = now;
    }

    fn draw_about_page(&self, out: &mut Vec<Draw>) {
        slot_ui::draw_about(self.canvas(), self.sticker_face, out);
        if let Some(back) = self.buttons_faces.as_ref().map(|f| [f.legend[0]]) {
            // The About back is always the DMG grey, so always the dark Back (Roy).
            let ink = slot_ui::theme::ink(true);
            for (tex, w, x) in
                slot_ui::centred_hints(self.canvas(), &back, slot_ui::LEGEND_GAP)
            {
                out.push(Draw::Tint {
                    x,
                    y: slot_ui::MENU_LEGEND_Y,
                    w: w as f32,
                    h: slot_ui::HINT_H as f32,
                    tex,
                    colour: ink.text,
                });
            }
        }
    }

    fn draw_background(&self, out: &mut Vec<Draw>) {
        let face = self.ground_face();
        out.push(Draw::Rect {
            x: 0.0,
            y: 0.0,
            w: self.canvas().w,
            h: OUT_H as f32,
            colour: [0.0, 0.0, 0.0, 1.0],
        });
        draw_ground(self.canvas(), face, out);
        let alpha = tint_alpha(self.state.wallpaper_tint);
        if alpha > 0.0 && self.own_wallpaper_shown() {
            out.push(Draw::Rect {
                x: 0.0,
                y: 0.0,
                w: self.canvas().w,
                h: OUT_H as f32,
                colour: [0.0, 0.0, 0.0, alpha],
            });
        }
    }

    fn own_wallpaper_shown(&self) -> bool {
        match self.state.wallpaper {
            WallpaperPick::File(_) => self.wallpaper.is_some(),
            WallpaperPick::Random => self.random_drawn() && self.wallpaper.is_some(),
            _ => false,
        }
    }

    pub fn hidden_rows(&self) -> Vec<QuickRow> {
        let own = matches!(
            self.state.wallpaper,
            WallpaperPick::File(_) | WallpaperPick::Random
        );
        let mut hidden = Vec::new();
        if !own {
            hidden.push(QuickRow::WallpaperTint);
        }
        if !slot_ui::theme::DARK_BOOK {
            hidden.push(QuickRow::Booklet);
        }
        if cfg!(not(feature = "retroachievements")) {
            hidden.push(QuickRow::RaToggle);
        }
        if !self.framed_panel() {
            hidden.push(QuickRow::GbaBezel);
        } else {
            // A 3:2 panel draws the GBA and the Game Boys as they are, always.
            hidden.extend([QuickRow::GbaShape, QuickRow::GbSize, QuickRow::GbcSize]);
        }
        // With Wi-Fi on the joined network's row is always there, saying how it is going; the
        // networks nearby show as many rows as were heard.
        if self.state.home_wifi_enabled {
            hidden.extend_from_slice(&QuickRow::NEARBY[self.nearby.len().min(8)..]);
            hidden.extend_from_slice(&QuickRow::MINE[self.mine.len().min(4)..]);
            if self.mine.is_empty() {
                hidden.push(QuickRow::MineHeading);
            }
        } else {
            hidden.extend_from_slice(&QuickRow::MINE);
            hidden.extend_from_slice(&[
                QuickRow::MineHeading,
                QuickRow::ConnectedTo,
                QuickRow::NearbyHeading,
                QuickRow::OtherNetwork,
            ]);
            hidden.extend_from_slice(&QuickRow::NEARBY);
        }
        // Bluetooth on: the headphones paired, then those nearby, as many rows as there are.
        if self.state.bluetooth_enabled {
            let (mine, other) = self.bt_split();
            hidden.extend_from_slice(&QuickRow::BT_MINE[mine.len()..]);
            hidden.extend_from_slice(&QuickRow::BT_OTHER[other.len()..]);
            if mine.is_empty() {
                hidden.push(QuickRow::BtMineHeading);
            }
        } else {
            hidden.extend_from_slice(&QuickRow::BLUETOOTH[1..]);
        }
        hidden
    }

    /// The paired devices (at most four) and the others nearby (at most six), in list order.
    fn bt_split(&self) -> (Vec<&BtDevice>, Vec<&BtDevice>) {
        let mut mine: Vec<&BtDevice> = self.bt_devices.iter().filter(|d| d.paired).collect();
        let mut other: Vec<&BtDevice> = self.bt_devices.iter().filter(|d| !d.paired).collect();
        mine.truncate(QuickRow::BT_MINE.len());
        other.truncate(QuickRow::BT_OTHER.len());
        (mine, other)
    }

    fn bt_device(&self, row: QuickRow) -> Option<BtDevice> {
        let (mine, other) = self.bt_split();
        match (row.bt_mine(), row.bt_other()) {
            (Some(k), _) => mine.get(k).map(|d| (*d).clone()),
            (_, Some(k)) => other.get(k).map(|d| (*d).clone()),
            _ => None,
        }
    }

    /// A on a device: one nearby pairs and connects, a paired one connects or disconnects.
    fn choose_bt(&mut self, row: QuickRow) {
        let Some(d) = self.bt_device(row) else { return };
        if self.bt_busy.is_some() {
            return;
        }
        let verb = match (d.paired, d.connected) {
            (false, _) => "pair",
            (true, true) => "disconnect",
            (true, false) => "connect",
        };
        self.bt_busy = Some(d.mac.clone());
        self.radio.bt(BtJob::Act(verb, d.mac));
    }

    /// X on a paired device: forgotten, pairing again needs its pairing mode.
    /// X on a saved network: off the card; the cursor moves to the row above.
    fn forget_mine(&mut self, row: QuickRow) {
        let Some(ssid) = row.mine_slot().and_then(|k| self.mine.get(k)).cloned() else {
            return;
        };
        self.drop_network(&ssid);
        self.hud.toast(Toast::WifiForgotten, self.now());
        self.refresh_mine();
        let k = row.mine_slot().unwrap_or(0).min(self.mine.len().saturating_sub(1));
        self.phase = Phase::QuickMenu {
            row: if self.mine.is_empty() { QuickRow::ConnectedTo } else { QuickRow::MINE[k] },
        };
    }

    /// The saved networks under My Networks, read from the card.
    fn refresh_mine(&mut self) {
        let away = [self.home_network(), self.joining.as_ref().map(|j| j.ssid().to_owned())];
        self.mine = self
            .root
            .as_deref()
            .map(slot_store::wifi::read)
            .unwrap_or_default()
            .into_iter()
            .map(|n| n.ssid)
            .filter(|n| !away.iter().flatten().any(|a| a == n))
            .take(QuickRow::MINE.len())
            .collect();
        self.nearby.retain(|s| !self.mine.contains(&s.ssid));
    }

    fn forget_bt(&mut self, row: QuickRow) {
        let Some(d) = self.bt_device(row) else { return };
        if self.bt_busy.is_some() {
            return;
        }
        self.bt_busy = Some(d.mac.clone());
        self.radio.bt(BtJob::Act("forget", d.mac));
    }

    /// While the Bluetooth page is open: the list every second, a new search every 15 s,
    /// and how a pair or connect is going.
    fn follow_bt(&mut self, now: Millis) {
        while let Some(answer) = self.radio.bt_answer() {
            match answer {
                BtAnswer::Listed(Some(devices)) => {
                    // The cursor stays on the device it was on, as far as it can.
                    let was = match self.phase {
                        Phase::QuickMenu { row } => self.bt_device(row).map(|d| d.mac),
                        _ => None,
                    };
                    self.bt_devices = devices;
                    if let Some(mac) = was {
                        let (mine, other) = self.bt_split();
                        let row = mine
                            .iter()
                            .position(|d| d.mac == mac)
                            .map(|k| QuickRow::BT_MINE[k])
                            .or_else(|| other.iter().position(|d| d.mac == mac).map(|k| QuickRow::BT_OTHER[k]));
                        if let Some(row) = row {
                            self.phase = Phase::QuickMenu { row };
                        }
                    }
                }
                BtAnswer::Listed(None) => {}
                BtAnswer::Job(j) if j == "FAILED" => {
                    if self.bt_busy.take().is_some() {
                        self.hud.toast(Toast::BtFailed, now);
                    }
                }
                BtAnswer::Job(j) if j == "DONE" || j == "NONE" => {
                    self.bt_busy = None;
                    self.bt_list_at = 0;
                }
                BtAnswer::Job(_) => {}
                BtAnswer::PowerFailed(_) => {
                    // The switch stays on, as on a phone: the service keeps trying.
                    self.hud.toast(Toast::BtNotReady, now);
                }
            }
        }
        let open = matches!(self.phase, Phase::QuickMenu { row } if row.page() == QuickRow::BLUETOOTH);
        if !open || !self.state.bluetooth_enabled {
            self.bt_scan_at = 0;
            return;
        }
        if now >= self.bt_list_at {
            self.bt_list_at = now + 1000;
            if self.bt_busy.is_some() {
                // While connecting: only how it goes, no search and no list in its way.
                self.radio.bt(BtJob::Status);
                return;
            }
            self.radio.bt(BtJob::List);
        }
        if self.bt_busy.is_none() && now >= self.bt_scan_at {
            self.bt_scan_at = now + 15_000;
            self.radio.bt(BtJob::Scan);
        }
    }

    fn random_drawn(&self) -> bool {
        matches!(self.random_wallpaper, Some(Some(_)))
    }

    pub fn set_about_sheet(&mut self, faces: Vec<(TexId, u32, u32)>) {
        self.about_sheet = faces;
    }

    pub fn set_about_book(&mut self, faces: Vec<(TexId, u32, u32)>) {
        self.about_book = faces;
    }

    pub fn set_sticker_face(&mut self, face: TexId) {
        self.sticker_face = Some(face);
    }

    pub fn set_clock_faces(&mut self, line: TexId, hint: TexId) {
        self.clock_faces = Some((line, hint));
    }

    /// The spotlight's beam, and its light on a cart's top per mould in `Mould::ALL` order.
    pub fn set_spot_faces(
        &mut self,
        beam: TexId,
        pool: [TexId; 3],
        rays: [TexId; 3],
        room: TexId,
        under: (TexId, TexId),
        edges: [TexId; Mould::ALL.len()],
    ) {
        for (_, shelf) in &mut self.shelves {
            shelf.set_spot_faces(beam, pool, rays, room, under, edges);
        }
    }

    /// Per mould, in `Mould::ALL` order.
    pub fn set_mark_faces(
        &mut self,
        halo: [TexId; Mould::ALL.len()],
        rims: [TexId; Mould::ALL.len()],
        star: (TexId, u32, u32),
        puff_dot: TexId,
        sparkle: TexId,
    ) {
        for (_, shelf) in &mut self.shelves {
            for (mould, face) in Mould::ALL.into_iter().zip(halo) {
                shelf.set_glow(mould, face);
            }
            for (mould, face) in Mould::ALL.into_iter().zip(rims) {
                shelf.set_rim(mould, face);
            }
            shelf.set_sparkle(sparkle);
            shelf.set_star(star.0, star.1, star.2);
            shelf.set_puff_dot(puff_dot);
        }
    }

    fn mark_stars(&mut self) {
        let light_ground = self.light_ground();
        let own_ground = self.own_wallpaper_shown();
        slot_ui::set_light_ground(light_ground);
        let state = &self.state;
        for (rack, shelf) in &mut self.shelves {
            shelf.set_mark(state.favorite_mark);
            // Every cart on the Favorites shelf is a favourite and carries its own mark (Roy).
            let on_favorites = *rack == Rack::Favorites;
            shelf.mark_starred(|c| on_favorites || state.is_favorite(c.platform, &c.stem));
            shelf.set_spotlight(*rack == Rack::Deck);
            shelf.set_light_ground(light_ground);
            shelf.set_own_ground(own_ground);
        }
    }

    /// Per mould, in `Mould::ALL` order.
    pub fn set_drop_shadows(&mut self, faces: [TexId; Mould::ALL.len()]) {
        for (_, shelf) in &mut self.shelves {
            for (mould, face) in Mould::ALL.into_iter().zip(faces) {
                shelf.set_drop(mould, face);
            }
        }
    }

    /// Per mould, in `Mould::ALL` order.
    pub fn set_cart_shadows(&mut self, faces: [TexId; Mould::ALL.len()]) {
        for (_, shelf) in &mut self.shelves {
            for (mould, face) in Mould::ALL.into_iter().zip(faces) {
                shelf.set_shadow(mould, face);
            }
        }
    }

    /// The board behind a clear cart, per mould, in `Mould::ALL` order.
    pub fn set_cart_backings(&mut self, faces: [TexId; Mould::ALL.len()]) {
        for (_, shelf) in &mut self.shelves {
            for (mould, face) in Mould::ALL.into_iter().zip(faces) {
                shelf.set_backing(mould, face);
            }
        }
    }

    pub fn set_ground(&mut self, face: TexId) {
        self.ground = Some(face);
    }

    pub fn set_ground_light(&mut self, face: TexId) {
        self.ground_light = Some(face);
    }

    pub fn set_wallpaper(&mut self, face: TexId) {
        self.wallpaper = Some(face);
        // The shelves learn it is your own wallpaper now it is there (the Deck's beam).
        self.mark_stars();
    }

    /// The colours of a wallpaper face (`rgba`, OUT_W x OUT_H), so shadows over it take them.
    pub fn set_shadow_ground(&mut self, face: TexId, rgba: &[u8]) {
        let ground = std::rc::Rc::new(slot_ui::ShadowGround::new(rgba, OUT_W, OUT_H));
        self.shadow_grounds.retain(|(f, _)| *f != face);
        self.shadow_grounds.push((face, ground));
    }

    pub fn set_wifi_face(&mut self, face: TexId, hud: TexId) {
        self.hud_wifi = Some(hud);
        self.wifi = Some(face);
    }

    pub fn set_bt_face(&mut self, face: TexId, hud: TexId) {
        self.hud_bt = Some(hud);
        self.bt_face = Some(face);
    }

    /// The menu's Home Wi-Fi setting, whether or not a network is up yet.
    pub fn home_wifi_on(&self) -> bool {
        self.state.home_wifi_enabled
    }

    pub fn home_connected(&self) -> bool {
        self.radio.home_connected()
    }

    pub fn set_bolt_face(&mut self, bolt: TexId) {
        self.bolt = Some(bolt);
    }

    /// The Wi-Fi mark, only while home Wi-Fi is on and connected.
    /// Wi-Fi off: no fan. On and joined: solid; on but not joined: see-through (Roy, ui11).
    fn wifi_shown(&self, face: Option<TexId>) -> slot_ui::Marks {
        let wifi = face
            .filter(|_| self.state.home_wifi_enabled)
            .map(|face| (face, if self.radio.home_connected() { 1.0 } else { 0.35 }));
        // The Bluetooth mark in the same ink as the Wi-Fi mark beside it.
        let bt_face = if face == self.hud_wifi { self.hud_bt } else { self.bt_face };
        let bt = bt_face
            .filter(|_| self.state.bluetooth_enabled)
            .map(|face| (face, if self.bt_connected { 1.0 } else { 0.35 }));
        slot_ui::Marks { wifi, bt }
    }

    pub fn set_hud_bolt_face(&mut self, bolt: TexId) {
        self.hud_bolt = Some(bolt);
    }

    pub fn set_power_faces(&mut self, faces: [(TexId, TexId); 2]) {
        self.power_faces = Some(faces);
    }

    /// The original Game Boy's power switch, on the Game Boy slot only (not the Color's, not
    /// the Super Game Boy's): off on the shelf, slid on once the pak is in, which locks it, and
    /// off again before it comes out (Roy).
    fn power_switch(&self) -> Option<slot_ui::PowerSwitch> {
        let faces = self.power_faces?;
        if self.slot_platform() != Platform::Gb || self.sgb_band() || self.sgb {
            return None;
        }
        let light = self.slot_light();
        let clear = self.gb_case_clear();
        // In Originals the switch is dark grey on every case; on the clear one knob, tab and
        // slider are one dark grey part (Roy).
        let (knob, tab) = faces[usize::from(light && !self.originals())];
        Some(slot_ui::PowerSwitch {
            knob,
            tab,
            on: self.power_on(),
            light: light || clear,
            clear,
            lock: !self.originals() || slot_ui::GB_SLOT_CASES[self.gb_slot_case()].lock,
        })
    }

    /// The empty slot of the shelf with its switch, off, its tab in the wall.
    fn draw_idle_slot(&self, out: &mut Vec<Draw>) {
        let case = self.ps_case();
        if let (true, Some(atlas)) = (case != 0, self.ps_atlas[case]) {
            slot_ui::draw_ps_rest(self.canvas(), atlas[0], out);
            return;
        }
        slot_ui::draw_empty_slot_power(self.canvas(), self.slot_faces(), self.power_switch(), out);
    }

    fn power_on(&self) -> f32 {
        match &self.phase {
            Phase::Shelf => 0.0,
            Phase::Inserting { t, resumed, .. } => match resumed {
                true => 1.0,
                false => {
                    ease(((t - SEATED_AT - POWER_LOCK_AFTER_S) / POWER_LOCK_S).clamp(0.0, 1.0))
                }
            },
            // Off first, the tab out of the notch, then the pak comes out.
            Phase::Ejecting { t, .. } => {
                1.0 - ease(((t + POWER_UNLOCK_BEFORE_S) / POWER_LOCK_S).clamp(0.0, 1.0))
            }
            _ => 1.0,
        }
    }

    pub fn set_slot_colours(&mut self, colours: Vec<[f32; 4]>) {
        self.slot_colours = colours;
    }

    /// The colour of the slot on the shelf: a studio case's own colour code, else the panel of
    /// the slot showing. The link screen's port wears it (Roy 2026-11-12).
    pub fn slot_colour(&self) -> [f32; 4] {
        let rgb = |c: [u8; 3]| [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0, 1.0];
        if self.originals()
            && matches!(self.slot_platform(), Platform::Gb | Platform::Gbc | Platform::Gba)
        {
            let case = self.gb_slot_case();
            if (1..slot_ui::GB_SLOT_CASES.len()).contains(&case) {
                return rgb(slot_ui::GB_SLOT_CASES[case].swatch);
            }
        }
        self.slot_colours
            .get(self.slot_index())
            .copied()
            .unwrap_or([0.16, 0.16, 0.17, 1.0])
    }

    pub fn set_sgb_zoom_faces(&mut self, faces: [TexId; 4]) {
        self.sgb_zoom_faces = Some(faces);
    }

    pub fn set_slot_sets(&mut self, sets: Vec<(TexId, TexId)>, nes_lids: [TexId; 5], ps_atlas: [TexId; 2]) {
        self.slot_sets = Some(sets);
        self.ps_atlas[0] = Some(ps_atlas);
        self.nes_lids = Some(nes_lids);
    }

    /// The PlayStation case whose band the shelf shows: its gold on the Favorites shelf, else with
    /// Originals the one kept (or the studio's), else the Original grey.
    fn ps_case(&self) -> usize {
        if self.slot_platform() != Platform::Psx {
            return 0;
        }
        if self.fav_gold().is_some() {
            return slot_ui::PS_GOLD;
        }
        if self.originals() { self.tv_slot_case() } else { 0 }
    }

    /// The PlayStation case the frontend has to upload before it can be drawn.
    pub fn ps_case_wanted(&self) -> Option<usize> {
        let case = self.ps_case();
        (case > 0 && self.ps_atlas[case].is_none()).then_some(case)
    }

    pub fn set_ps_atlas(&mut self, case: usize, atlas: [TexId; 2]) {
        self.ps_atlas[case] = Some(atlas);
    }

    pub fn set_shelf_platform_face(&mut self, face: TexId, w: u32) {
        self.shelf_platform = slot_ui::Printed::new(face, w);
    }

    pub fn clear_shelf_platform(&mut self) {
        self.shelf_platform = slot_ui::Printed::default();
    }

    pub fn slot_text(&self) -> Option<String> {
        match self.slot_letter {
            Some(letter) => Some(letter.to_string()),
            None => self.shelf_platform_name().map(str::to_string),
        }
    }

    pub fn title_text(&self) -> Option<String> {
        if !self.state.show_titles {
            return None;
        }
        let shelf = self.shelf();
        shelf.carts.get(shelf.index).map(slot_ui::label_text)
    }

    pub fn set_shelf_title_face(&mut self, face: TexId, w: u32) {
        self.shelf_title = slot_ui::Printed::new(face, w);
    }

    pub fn clear_shelf_title(&mut self) {
        self.shelf_title = slot_ui::Printed::default();
    }

    fn title_alpha(&self) -> f32 {
        if !self.state.show_titles || (self.name_pending && self.slot_text().is_some()) {
            return 0.0;
        }
        let named = self.shelf_named.map(|at| self.now().saturating_sub(at));
        if named.is_some_and(|t| t < SLOT_NAME_IN_MS + SLOT_NAME_HOLD_MS) {
            return 0.0;
        }
        let shown = 1.0 - self.slot_name_alpha() / SLOT_NAME_ALPHA;
        if !self.state.fade_titles {
            return shown;
        }
        shown * self.title_fade_t().map_or(0.0, |t| ease(name_level(t)))
    }

    pub fn shelf_platform_name(&self) -> Option<&'static str> {
        // In the Super Game Boy the shelf is its, whichever Game Boy shelf it shows (Roy).
        if self.sgb_band() {
            return Some(match self.sgb_two() {
                true => "Super Game Boy 2",
                false => "Super Game Boy",
            });
        }
        self.next_shelf(1)?;
        Some(self.shelves[self.shelf_at].0.name())
    }

    pub fn set_battery_percent_face(&mut self, face: TexId, w: u32) {
        self.battery_percent = slot_ui::Printed::new(face, w);
    }

    pub fn set_shelf_clock_face(&mut self, face: TexId, w: u32) {
        self.shelf_clock = slot_ui::Printed::new(face, w);
    }

    pub fn phase(&self) -> &Phase {
        &self.phase
    }

    pub fn carts(&self) -> impl Iterator<Item = &Cart> {
        self.shelves
            .iter()
            .filter(|(r, _)| r.platform().is_some())
            .flat_map(|(_, shelf)| shelf.carts.iter())
    }

    pub fn seated_cart(&self) -> Option<&Cart> {
        let stem = match &self.phase {
            Phase::Inserting { cart, .. }
            | Phase::Playing { cart }
            | Phase::Ejecting { cart, .. }
            | Phase::Polaroids { cart } => cart,
            Phase::Doze { cart: Some(cart) } => cart,
            _ => return None,
        };
        self.shelf().carts.iter().find(|c| c.stem == *stem)
    }

    /// One game on the card: it plays at once and stays in. The Super Game Boy that stands
    /// beside a lone Game Boy game is no game of its own, so it does not count.
    pub fn single_cart(&self) -> bool {
        self.carts().filter(|c| !c.is_sgb()).count() == 1
    }

    pub fn set_faces(&mut self, faces: Vec<TexId>) {
        let mut faces = faces.into_iter();
        for (_, shelf) in &mut self.shelves {
            let n = shelf.carts.len();
            shelf.set_faces(faces.by_ref().take(n).collect());
        }
    }

    /// Attach a label fetched in the background to every shelf's copy of its cart, and let
    /// those faces go so they are drawn again with it. The shelf, selection and phase stay put.
    /// A cart that already has a label, its own or an earlier download, keeps it.
    pub fn attach_label(&mut self, rom: &Path, label: std::path::PathBuf) -> Vec<TexId> {
        let mut faces = Vec::new();
        for (_, shelf) in &mut self.shelves {
            for index in 0..shelf.carts.len() {
                if shelf.carts[index].rom != rom || shelf.carts[index].label.is_some() {
                    continue;
                }
                shelf.carts[index].label = Some(label.clone());
                faces.extend(shelf.take_face(index));
                self.orphaned.extend(shelf.take_interior(index));
            }
        }
        self.orphaned.extend(faces.iter().copied());
        faces
    }

    pub fn face_wants(&self) -> Vec<FaceWant> {
        let here = self.shelf();
        let screen = here.on_screen();
        let mut wants: Vec<(usize, usize)> = screen.iter().map(|i| (self.shelf_at, *i)).collect();
        for at in self.neighbour_shelves() {
            wants.extend(self.shelves[at].1.on_screen().into_iter().map(|i| (at, i)));
        }
        wants.extend(
            here.around(FACE_AHEAD)
                .into_iter()
                .filter(|i| !screen.contains(i))
                .map(|i| (self.shelf_at, i)),
        );
        wants
            .into_iter()
            .filter(|(at, i)| self.shelves[*at].1.face(*i).is_none())
            .map(|(shelf, index)| FaceWant {
                shelf,
                index,
                on_screen: shelf == self.shelf_at && screen.contains(&index),
            })
            .collect()
    }

    pub fn face_cart(&self, shelf: usize, index: usize) -> Option<&Cart> {
        self.shelves.get(shelf)?.1.carts.get(index)
    }

    pub fn set_cart_face(&mut self, shelf: usize, index: usize, tex: TexId) -> Option<TexId> {
        self.shelves.get_mut(shelf)?.1.set_face(index, tex)
    }

    /// Carts on the Recents shelf whose last-moment photo is still to find.
    pub fn recents_photo_wants(&mut self) -> Vec<(usize, Platform, String)> {
        let shelf = &mut self.shelves[RECENTS_AT].1;
        shelf.recents_look = true;
        shelf
            .photo_wants()
            .into_iter()
            .filter_map(|i| shelf.carts.get(i).map(|c| (i, c.platform, c.stem.clone())))
            .collect()
    }

    pub fn set_recents_photo(&mut self, i: usize, photo: Option<(TexId, f32)>) {
        self.shelves[RECENTS_AT].1.set_photo(i, photo);
    }

    pub fn set_cart_interior(&mut self, shelf: usize, index: usize, tex: TexId) -> Option<TexId> {
        self.shelves.get_mut(shelf)?.1.set_interior(index, tex)
    }

    pub fn shed_faces(&mut self) -> Vec<TexId> {
        let neighbours = self.neighbour_shelves();
        let mut shed = std::mem::take(&mut self.orphaned);
        for (at, (_, shelf)) in self.shelves.iter_mut().enumerate() {
            let keep = if at == self.shelf_at {
                shelf.around(FACE_KEEP)
            } else if neighbours.contains(&at) {
                shelf.on_screen()
            } else {
                Vec::new()
            };
            for i in 0..shelf.carts.len() {
                if !keep.contains(&i) {
                    shed.extend(shelf.take_face(i));
                    shed.extend(shelf.take_interior(i));
                }
            }
        }
        shed
    }

    fn neighbour_shelves(&self) -> Vec<usize> {
        let mut out = Vec::new();
        for by in [1, -1] {
            if let Some(at) = self.next_shelf(by) {
                if !out.contains(&at) {
                    out.push(at);
                }
            }
        }
        // The Super Game Boy's camera shows another shelf than the one chosen: the SNES one
        // (the SGB itself) while it is in, the Game Boy one it leaves while it comes out.
        // Their faces stay, or the SGB went missing in the zoom and the Game Boy carts turned
        // to bare silhouettes on their way up (Roy).
        let sgb_shelf = self.sgb.then(|| {
            self.shelves
                .iter()
                .position(|(r, _)| *r == Rack::Of(Platform::Snes))
        });
        let leaving = self.sgb_unzoom().map(|(_, shelf)| shelf);
        for at in [sgb_shelf.flatten(), leaving].into_iter().flatten() {
            if at != self.shelf_at && !out.contains(&at) {
                out.push(at);
            }
        }
        out
    }

    pub fn set_snapshot(&mut self, snapshot: Box<dyn Snapshot>) {
        self.snapshot = Some(snapshot);
    }

    pub fn set_core(&mut self, core: Core) {
        self.core = core;
    }

    pub fn set_platform(&mut self, platform: Platform) {
        self.platform = platform;
    }

    pub fn set_named_core(&mut self, named: bool) {
        self.named_core = named;
    }

    /// Full screen, as tall as the screen, or the game's own size: one setting for the Game Boy and the Game Boy
    /// Color, kept between games. A game in the Super Game Boy is on the SNES's screen, which
    /// has its border round it: never cut to the Game Boy's picture (Roy: a full-screen game
    /// came out wrong in the SGB).
    fn video_mode(&self) -> VideoMode {
        match self.screen_platform() {
            Platform::Gb => self.picture_mode(false),
            Platform::Gbc => self.picture_mode(true),
            _ => VideoMode::Actual,
        }
    }

    /// The Game Boy's or the Game Boy Color's picture size, each kept on its own.
    fn picture_mode(&self, gbc: bool) -> VideoMode {
        let (full, tall) = match gbc {
            true => (self.state.gbc_fullscreen, self.state.gbc_fill_height),
            false => (self.state.gb_fullscreen, self.state.gb_fill_height),
        };
        match (full, tall) {
            (true, _) => VideoMode::Stretch,
            (_, true) => VideoMode::FillHeight,
            _ => VideoMode::Actual,
        }
    }

    /// How the NES or SNES picture is drawn: the TV's 4:3, the console's own 8:7, or (on a
    /// 3:2 panel) across the whole screen.
    fn tv_size(&self, snes: bool) -> TvSize {
        let (full, narrow) = match snes {
            true => (self.state.tv_full_snes, self.state.tv_8x7_snes),
            false => (self.state.tv_full_nes, self.state.tv_8x7_nes),
        };
        match (full && slot_gfx::framed(self.panel), narrow) {
            (true, _) => TvSize::Full,
            (_, true) => TvSize::Native,
            _ => TvSize::Tv,
        }
    }

    /// The playing NES or SNES picture is narrowed to 8:7.
    pub fn tv_native(&self) -> bool {
        match self.playing_platform() {
            Platform::Nes => self.tv_size(false) == TvSize::Native,
            Platform::Snes => self.tv_size(true) == TvSize::Native,
            _ => false,
        }
    }

    pub fn fills_height(&self) -> bool {
        self.video_mode() == VideoMode::FillHeight
    }

    pub fn source_rect(&self) -> [f32; 4] {
        video_mode::source_rect(self.screen_platform(), self.video_mode())
    }

    fn slot_owns_the_shoulders(&self) -> bool {
        matches!(self.phase, Phase::Playing { .. })
            && matches!(self.screen_platform(), Platform::Gb | Platform::Gbc)
    }

    pub fn taken_buttons(&self) -> &'static [Btn] {
        if self.slot_owns_the_shoulders() {
            &[Btn::L1, Btn::R1]
        } else {
            &[]
        }
    }

    pub fn takes_from_the_game(&self, action: Action) -> bool {
        match action {
            Action::GbaDown(btn) | Action::GbaUp(btn) => self.taken_buttons().contains(&btn),
            _ => false,
        }
    }

    /// L1 / R1 resize the Game Boy picture, also over the in-game menu pages and Save States
    /// (they have no tabs there). Returns whether the button was taken.
    fn picture_shoulder(&mut self, action: Action) -> bool {
        if !matches!(self.screen_platform(), Platform::Gb | Platform::Gbc) {
            return false;
        }
        match action {
            Action::GbaDown(Btn::L1) => self.set_picture(self.video_mode().bigger()),
            Action::GbaDown(Btn::R1) => self.set_picture(self.video_mode().smaller()),
            _ => return false,
        }
        true
    }

    fn set_picture(&mut self, mode: VideoMode) {
        let full = mode == VideoMode::Stretch;
        let tall = mode == VideoMode::FillHeight;
        let gbc = self.screen_platform() == Platform::Gbc;
        let (now_full, now_tall) = match gbc {
            true => (&mut self.state.gbc_fullscreen, &mut self.state.gbc_fill_height),
            false => (&mut self.state.gb_fullscreen, &mut self.state.gb_fill_height),
        };
        if (*now_full, *now_tall) == (full, tall) {
            return;
        }
        *now_full = full;
        *now_tall = tall;
        self.persist_soon();
    }

    pub fn set_link_loaded(&mut self, serial: &'static str) {
        self.link_loaded = Some(serial);
    }

    pub fn link_mode(&self, stem: &str) -> (LinkKind, &'static str) {
        let Some((cart, auto)) = self.auto_link(stem) else {
            return (LinkKind::Cable, "auto");
        };
        let chosen = self.link_choices.get(stem).copied().unwrap_or(auto);
        (chosen, serial_option(chosen, auto, &cart.code, &cart.title))
    }

    pub fn link_active(&self) -> bool {
        self.link.is_some()
    }

    pub fn begin_link(&mut self, client_id: u16) {
        self.link = Some(LinkSession {
            client_id,
            lost_at: None,
        });
        self.sync_link_badge();
    }

    pub fn link_client_id(&self) -> Option<u16> {
        self.link.as_ref().map(|s| s.client_id)
    }

    pub fn may_rewind(&self) -> bool {
        self.state.rewind && !self.link_active()
    }

    pub fn turbo(&self) -> bool {
        self.state.turbo
    }

    pub fn records_rewind(&self) -> bool {
        self.state.rewind
    }

    pub fn picture_rect(&self) -> [f32; 4] {
        let (w, h) = self.screen_platform().picture();
        let (sw, sh) = self.screen_platform().canvas();
        let (sw, sh) = (sw as f32, sh as f32);
        let (x, y) = ((sw - w as f32) / 2.0, (sh - h as f32) / 2.0);
        [x / sw, y / sh, (x + w as f32) / sw, (y + h as f32) / sh]
    }

    /// The console whose screen the game is on: the SNES's for a Game Boy game played through
    /// the Super Game Boy, else the game's own.
    pub fn platform(&self) -> Platform {
        self.screen_platform()
    }

    fn screen_platform(&self) -> Platform {
        if let Phase::GameSettings { console } = self.phase {
            console
        } else if self.sgb_playing() {
            Platform::Snes
        } else {
            self.platform
        }
    }

    /// Whether a Game Boy game sits in the Super Game Boy.
    pub fn sgb_playing(&self) -> bool {
        self.sgb
            && self.seated_cart().is_some_and(|c| {
                c.platform == Platform::Gb
            })
    }

    /// How far the camera has closed in on the Super Game Boy, 0 to 1; None once it has.
    fn sgb_zoom(&self) -> Option<f32> {
        let at = self.sgb_zoom_at?;
        let ms = if self.sgb_two() { SGB_ZOOM_MS_FADED } else { SGB_ZOOM_MS };
        let u = self.now().saturating_sub(at) as f32 / ms;
        (u < 1.0).then_some(u)
    }

    /// The Super Game Boy coming out: the zoom in reverse, 1 down to 0, and the Game Boy shelf
    /// it leaves; None once the camera is back on the SNES.
    fn sgb_unzoom(&self) -> Option<(f32, usize)> {
        let (at, shelf) = self.sgb_unzoom?;
        let s = self.now().saturating_sub(at) as f32 / self.sgb_unzoom_ms();
        (s < 1.0).then_some((s, shelf))
    }

    /// The way out takes as long for the camera every time; the SGB2's fade comes on top.
    fn sgb_unzoom_ms(&self) -> f32 {
        match self.sgb_two() {
            true => SGB_UNZOOM_MS / (1.0 - SGB_UNZOOM_FADE),
            false => SGB_UNZOOM_MS,
        }
    }

    fn draw_shelf_footer(&self, out: &mut Vec<Draw>) {
        draw_footer(
            self.canvas(),
            self.battery,
            self.battery_percent,
            self.bolt,
            self.shelf_clock,
            self.wifi_shown(self.wifi),
            footer_ink(self.slot_light()),
            out,
        );
    }

    /// The Super Game Boy just went in: the camera closes in on it until its top is the slot
    /// band, the SNES and the clock passing out of the picture under it, and the Game Boy shelf
    /// comes down into place. No fades: the camera only moves (Roy).
    fn draw_sgb_zoom(&self, u: f32, gb_shelf: usize, out: &mut Vec<Draw>) {
        // The camera takes the first three quarters, as it always did; the Super Game Boy 2's
        // cart fades into its band only once the band stands in place, over the last quarter.
        let clear = self.sgb_two();
        let v = if clear { (u / SGB_CAMERA_PART).min(1.0) } else { u };
        let come = ease(((v - 0.4) / 0.6).clamp(0.0, 1.0));
        let fade = if clear { u } else { v };
        self.draw_sgb_camera(ease(v), come, fade, gb_shelf, out)
    }

    /// The camera `e` of the way from the SNES to the Super Game Boy's top, the Game Boy shelf
    /// `come` of the way down into place, the sharp band showing from `u` 0.55 on.
    fn draw_sgb_camera(&self, e: f32, come: f32, u: f32, gb_shelf: usize, out: &mut Vec<Draw>) {
        self.draw_background(out);
        let (Some(model), Some(sets)) = (self.sgb_model(), self.slot_sets.as_ref()) else {
            return;
        };
        let canvas = self.canvas();
        let a = slot_ui::sgb_seated_rect(model.mould(), canvas);
        let b = slot_ui::sgb_band_rect(model, canvas);
        // The SGB grows evenly on the way, and the camera follows it there.
        let k = (b.2 / a.2).powf(e);
        let (x, y) = (a.0 + (b.0 - a.0) * e, a.1 + (b.1 - a.1) * e);
        let (dx, dy) = (x - k * a.0, y - k * a.1);
        // The Game Boy shelf comes down from above over the second half.
        if come > 0.0 {
            slot_ui::set_sgb_band(true);
            // Cart by cart, the outer ones first, as on a shelf change (Roy).
            self.shelves[gb_shelf]
                .1
                .draw_row_coming_down(canvas, come, out);
        }
        // The SNES around it, the SGB standing in its slot, the clock: all under the camera.
        slot_ui::set_sgb_band(false);
        let snes = Some(match self.originals() {
            true => sets[12 + orig_kind(Platform::Snes)],
            false => sets[3 * 2 + usize::from(self.light())],
        });
        let snes_from = out.len();
        slot_ui::draw_slot_part(canvas, snes, false, out);
        let face = self
            .shelves
            .iter()
            .filter(|(r, _)| *r == Rack::Of(Platform::Snes))
            .find_map(|(_, s)| s.find(slot_store::SGB_STEM))
            .and_then(|(_, face)| face);
        // The clear Super Game Boy 2 zooms in as its cart, whole, and only over the last frames
        // does the sharp band fade in on top of it (Roy). Its face goes in the very last ones,
        // once the band covers it, so the two clear plastics never show through each other.
        let clear = model == slot_ui::SgbModel::Sgb2;
        let sharp = match clear {
            true => ((u - SGB_CAMERA_PART) / (1.0 - SGB_CAMERA_PART)).clamp(0.0, 1.0),
            false => ease(((u - 0.35) / 0.55).clamp(0.0, 1.0)),
        };
        // The face goes out exactly as the band comes in: while the band is not yet whole, the
        // two clear plastics would add up to a flash if the face stayed (Roy).
        // Drawn under a band at `sharp`, the face fades so that the two together keep the clear
        // plastic's own cover all the way: a plain crossfade lets it thin out halfway, a blink
        // to more see-through just as the band lands (Roy). COVER is about what both let through.
        const COVER: f32 = 0.7;
        let face_alpha = match clear {
            true => ((1.0 - (1.0 - COVER) / (1.0 - COVER * sharp)) / COVER).clamp(0.0, 1.0),
            false => 1.0,
        };
        // As the camera closes in, the shelf face gives way to the same face drawn at the band's
        // size, its top the band's own art: the zoom stays as sharp as the slots instead of
        // growing soft, and the band lands on what is already there (Roy, xh2). Same place,
        // same shape, so the two never show double; the clear one keeps its plastic's cover
        // while they cross, as with the band.
        let hd = ease((e / 0.45).clamp(0.0, 1.0));
        let cover = if clear { COVER } else { 1.0 };
        let under = ((1.0 - (1.0 - cover) / (1.0 - cover * hd)) / cover).clamp(0.0, 1.0);
        let big = self.sgb_zoom_faces.map(|t| t[model as usize]);
        let layers = [(face, if big.is_some() { under } else { 1.0 }), (big, hd)];
        for (tex, k) in layers {
            if let (Some(tex), true) = (tex, k * face_alpha > 0.0) {
                out.push(Draw::Tex {
                    x: a.0,
                    y: a.1,
                    w: a.2,
                    h: a.3,
                    tex,
                    alpha: face_alpha * k,
                });
            }
        }
        slot_ui::draw_slot_part(canvas, snes, true, out);
        self.draw_shelf_footer(out);
        for d in &mut out[snes_from..] {
            zoom_draw(d, k, dx, dy, 1.0);
        }
        // Over the second half the band's own sharp art fades in over the enlarged face, under
        // the same camera, so the zoom lands on it without a jump (Roy: the enlarged face went
        // soft). The band art is matched to the face's colours (tools/sgb/sgb_band_match.py),
        // so only the sharpness changes, and slowly.
        slot_ui::set_sgb_band(true);
        if sharp > 0.0 {
            let band = Some(sets[8 + model as usize]);
            let k1 = b.2 / a.2;
            let (dx1, dy1) = (b.0 - k1 * a.0, b.1 - k1 * a.1);
            let r = k / k1;
            let from = out.len();
            slot_ui::draw_slot_part(canvas, band, false, out);
            slot_ui::draw_slot_part(canvas, band, true, out);
            for d in &mut out[from..] {
                zoom_draw(d, r, dx - dx1 * r, dy - dy1 * r, sharp);
            }
            // The band's shadow goes under the SNES and the face, on the wallpaper only: over
            // them it showed through the band while that faded in, a dark veil on the
            // Super Game Boy (Roy, xh1).
            let (shades, band): (Vec<Draw>, Vec<Draw>) = out
                .split_off(from)
                .into_iter()
                .partition(|d| matches!(d, Draw::Shade { .. }));
            out.extend(band);
            out.splice(snes_from..snes_from, shades);
        }
        slot_ui::set_sgb_band(self.sgb_band());
        slot_ui::set_ps_band(self.slot_platform() == Platform::Psx);
    }

    /// Whether the slot is the Super Game Boy's top: the Game Boy carts go into it.
    fn sgb_band(&self) -> bool {
        self.sgb
            && matches!(self.slot_platform(), Platform::Gb | Platform::Gbc)
            && self.sgb_model().is_some()
    }

    /// Whether the Super Game Boy in is the Super Game Boy 2, with its secret: it takes Game Boy
    /// Color games too, and plays them in colour.
    pub fn sgb_two(&self) -> bool {
        self.sgb_model() == Some(slot_ui::SgbModel::Sgb2)
    }

    /// Which Super Game Boy is on the SNES shelf.
    pub fn sgb_model(&self) -> Option<slot_ui::SgbModel> {
        self.shelves
            .iter()
            .filter(|(r, _)| *r == Rack::Of(Platform::Snes))
            .flat_map(|(_, s)| s.carts.iter())
            .find(|c| c.is_sgb())
            .map(slot_ui::sgb_model_of)
    }

    /// Whether the cart going in or seated is the Super Game Boy itself.
    pub fn sgb_seated(&self) -> bool {
        self.seated_cart().is_some_and(Cart::is_sgb)
    }

    /// Take the Super Game Boy out: back to the SNES shelf, the SGB coming out of its slot.
    fn eject_sgb(&mut self) {
        let Some(at) = self
            .shelves
            .iter()
            .position(|(r, _)| *r == Rack::Of(Platform::Snes))
        else {
            self.sgb = false;
            return;
        };
        let Some(i) = self.shelves[at].1.carts.iter().position(Cart::is_sgb) else {
            self.sgb = false;
            return;
        };
        self.shelf_mut().release_hold();
        // The camera pulls back out first, the Game Boy shelf going up out of the picture.
        self.sgb_unzoom = Some((self.now(), self.shelf_at));
        self.sgb_zoom_at = None;
        self.sgb = false;
        self.shelf_at = at;
        self.shelf_mut().select(i);
        self.shelf_platform = slot_ui::Printed::default();
        self.slot_letter = None;
        self.shelf_named = None;
        self.name_pending = true;
        self.phase = Phase::Ejecting {
            cart: slot_store::SGB_STEM.to_string(),
            t: -(self.sgb_unzoom_ms() / 1000.0 + 0.05),
        };
    }

    /// The Super Game Boy is in: on to the Game Boy shelf, to pick the game that goes in it.
    fn seat_sgb(&mut self) {
        let Some(at) = self
            .shelves
            .iter()
            .position(|(r, _)| *r == Rack::Of(Platform::Gb))
        else {
            return;
        };
        self.sgb = true;
        self.sgb_zoom_at = Some(self.now());
        self.shelf_at = at;
        self.shelf_platform = slot_ui::Printed::default();
        self.slot_letter = None;
        self.shelf_named = None;
        self.name_pending = true;
    }

    pub fn may_load_state(&self) -> bool {
        !self.link_active()
    }

    pub fn may_fast_forward(&self) -> bool {
        !self.link_active()
    }

    pub fn end_link(&mut self) {
        self.link = None;
        self.link_player = None;
        self.sync_link_badge();
        self.radio.ask(RadioJob::Down);
        self.radio.ask(RadioJob::Cool);
    }

    pub fn peer_lost(&mut self) {
        if matches!(self.game_menu, Some(GameMenu::Linked { .. })) {
            self.game_menu = None;
        }
        let now = self.now();
        if let Some(session) = &mut self.link {
            session.lost_at.get_or_insert(now);
        }
        self.sync_link_badge();
    }

    pub fn bios_mismatch(&mut self) {
        if !self.link_active() {
            return;
        }
        let role = self
            .link_client_id()
            .map_or(self.last_role, LinkRow::from_client_id);
        self.end_link();
        self.hud.toast(Toast::BiosMismatch, self.now());
        self.unplug(role);
    }

    pub fn peer_ended(&mut self) {
        if !self.link_active() {
            return;
        }
        let role = self
            .link_client_id()
            .map_or(self.last_role, LinkRow::from_client_id);
        self.end_link();
        self.hud.toast(Toast::PeerEnded, self.now());
        self.unplug(role);
    }

    pub fn link_badge(&self) -> LinkBadge {
        self.hud.link()
    }

    pub fn set_link_badge_faces(&mut self, faces: Vec<TexId>) {
        self.hud.set_link_faces(faces);
    }

    fn sync_link_badge(&mut self) {
        let badge = match &self.link {
            None => LinkBadge::Off,
            Some(s) => match (s.client_id == 0, s.lost_at.is_some()) {
                (true, false) => LinkBadge::Hosting,
                (false, false) => LinkBadge::Joined,
                (true, true) => LinkBadge::HostingLost,
                (false, true) => LinkBadge::JoinedLost,
            },
        };
        self.hud.set_link(badge);
    }

    pub fn take_sfx(&mut self) -> Option<Sfx> {
        self.sfx.take()
    }

    pub fn set_power(&mut self, mut power: Power) {
        power.set_backlight(self.state.brightness + 1);
        // Bluetooth headphones count as headphones: their own volume and the headphone icon.
        self.bt_connected = crate::audio::bt_route().is_some();
        self.headphones = power.headphones() || self.bt_connected;
        self.hud.set_headphones(self.headphones);
        let secs = power.now();
        if matches!(self.phase, Phase::SetClock { .. }) || secs < CLOCK_FLOOR {
            self.phase = clock_screen(secs, self.time_zone(), self.state.clock_24h, false);
        }
        self.copy_card_log(&power);
        self.power = Some(power);
        self.battery_at = self.now();
        self.charge_at = self.now();
        self.last_led = None;
    }

    fn copy_card_log(&self, power: &Power) {
        let (Some(log), Some(root)) = (power.card_log(), &self.root) else {
            return;
        };
        if let Err(e) = crate::card_log::copy_to_card(&log, root) {
            eprintln!("slot: card log: {e}");
        }
    }

    fn log_card(&self, alarm: bool) {
        let Some(power) = &self.power else {
            return;
        };
        let Some(log) = power.card_log() else {
            return;
        };
        let kernel = if alarm {
            power.card_kernel_lines()
        } else {
            Vec::new()
        };
        let write_error = self.card_writes.last_error();
        let entry = crate::card_log::entry(&crate::card_log::CardEvent {
            secs: power.now(),
            alarm,
            read_only: self.card_read_only,
            write_error: write_error.as_deref(),
            cart: self.seated(),
            kernel: &kernel,
        });
        if let Err(e) = crate::card_log::append(&log, &entry) {
            eprintln!("slot: card log: {e}");
        }
    }

    pub fn set_rumble(&mut self, strength: u16) {
        if let Some(power) = &mut self.power {
            power.set_rumble(strength);
        }
    }

    pub fn rumble_enabled(&self) -> bool {
        self.state.rumble && self.state.vibration
    }

    /// Ask for a buzz; the session plays it. Nothing with Vibration off or while asleep.
    pub fn buzz(&mut self, buzz: Buzz) {
        // Asleep the console stays still, except for the charger: plugging it in for the night
        // is when the tap is wanted most.
        let asleep = matches!(self.phase, Phase::Doze { .. }) && buzz != Buzz::Charger;
        if self.state.vibration && !asleep {
            self.buzz = Some(buzz);
        }
    }

    /// The charger going in: one tap. Looked at every second with the charge light, so the
    /// tap comes as the plug goes in, not up to ten seconds later with the percentage. A read
    /// that failed (Unknown) is skipped, so it never counts as the plug coming out.
    fn buzz_on_charger(&mut self) {
        let Some(charge) = self.battery.map(|b| b.charge) else {
            return;
        };
        if charge == Charge::Unknown {
            return;
        }
        let plugged = |c: Charge| matches!(c, Charge::Charging | Charge::Full);
        if self.charge_seen.is_some_and(|c| !plugged(c)) && plugged(charge) {
            self.buzz(Buzz::Charger);
        }
        self.charge_seen = Some(charge);
    }

    pub fn take_buzz(&mut self) -> Option<Buzz> {
        self.buzz.take()
    }

    pub fn ff_speed(&self) -> u8 {
        self.state.ff_speed
    }

    pub fn screen_shader(&self) -> Shader {
        match self.playing_platform() {
            Platform::Gba => self.state.shader_gba,
            Platform::Gb => self.state.shader_gb,
            Platform::Gbc => self.state.shader_gbc,
            Platform::Nes | Platform::Snes | Platform::Psx => Shader::Off,
        }
    }

    /// SELECT + B switched every screen effect of a Game Boy off: the emulator's own picture,
    /// without slot.'s dimming, saturation, panel tone or palette either. Switching them off
    /// one by one in the menu leaves the rest as it is: Ghosting off keeps the palette (Roy).
    /// The GBA has no palette to keep: every effect off in the menu is bare too, as SELECT + B.
    pub fn screen_bare(&self) -> bool {
        self.effects_all_off() && (self.effects_off || self.playing_platform() == Platform::Gba)
    }

    /// Every screen effect of the playing Game Boy is off, however that came to be.
    fn effects_all_off(&self) -> bool {
        let platform = self.playing_platform();
        !platform.tv()
            && self.screen_shader() == Shader::Off
            && !self.pixel_transparency()
            && !self.lcd_ghosting_for(platform)
    }

    /// The console the game plays on, for its screen and menus: the SNES for a Game Boy game in
    /// the Super Game Boy.
    /// The console the game manual belongs to: the game's own, so a Game Boy game in the Super
    /// Game Boy keeps the Game Boy booklet while its menu looks like the SNES's.
    pub fn manual_platform(&self) -> Platform {
        self.seated_cart().map_or(self.platform, |c| c.platform)
    }

    pub fn playing_platform(&self) -> Platform {
        if let Phase::GameSettings { console } = self.phase {
            return console;
        }
        if self.sgb_playing() {
            return Platform::Snes;
        }
        self.seated_cart().map_or(self.platform, |c| c.platform)
    }

    /// How much light falls on the GBC's screen: 0 bright, 1 soft, 2 dim.
    pub fn gbc_light(&self) -> u8 {
        self.state.gbc_light.min(2)
    }

    /// Whether the playing GB or GBC picture is framed in black rather than the screen's glass.
    pub fn black_border(&self) -> bool {
        match self.playing_platform() {
            Platform::Gb => self.state.gb_black_border,
            Platform::Gbc => self.state.gbc_black_border,
            Platform::Gba => self.state.gba_black_border,
            Platform::Nes | Platform::Snes | Platform::Psx => false,
        }
    }

    pub fn light(&self) -> bool {
        self.state.appearance.light()
    }

    /// The platform whose slot is showing: the cart in it, else the one picked on the shelf.
    fn slot_platform(&self) -> Platform {
        if let Some(cart) = self.seated_cart() {
            return cart.platform;
        }
        let shelf = self.shelf();
        match shelf.carts.get(shelf.index) {
            Some(cart) => cart.platform,
            None => self.shelves[self.shelf_at]
                .0
                .platform()
                .unwrap_or(self.platform),
        }
    }

    /// The slot art for the platform showing: the GBA slot, the Game Boy's for GB and GBC
    /// carts, the NES band with its lid or the SNES band, in the theme's housing.
    fn slot_faces(&self) -> Option<(TexId, TexId)> {
        let sets = self.slot_sets.as_ref()?;
        sets.get(self.slot_index()).copied()
    }

    fn slot_index(&self) -> usize {
        // The PlayStation's band, the last set.
        if self.slot_platform() == Platform::Psx {
            return self.slot_sets.as_ref().map_or(0, |s| s.len().saturating_sub(1));
        }
        // With the Super Game Boy in, the Game Boy carts go into its top: its own colours,
        // whatever the theme.
        if let (true, Platform::Gb | Platform::Gbc) = (self.sgb, self.slot_platform()) {
            if let Some(model) = self.sgb_model() {
                return 8 + model as usize;
            }
        }
        if let Some(kind) = self.fav_gold() {
            return 16 + slot_ui::GB_SLOT_CASES.len() + 4 + kind;
        }
        if self.originals() {
            if let (Platform::Gb | Platform::Gbc | Platform::Gba, case @ 1..) = (self.slot_platform(), self.gb_slot_case()) {
                return 16 + case;
            }
            // the NES's and SNES's Dark, or DMG Grey (after the GBC's theme slots)
            let snes = usize::from(self.slot_platform() == Platform::Snes);
            match (self.slot_platform(), self.tv_slot_case()) {
                (Platform::Nes | Platform::Snes, 1) => return (2 + snes) * 2,
                (Platform::Nes | Platform::Snes, 2) => {
                    return 16 + slot_ui::GB_SLOT_CASES.len() + 2 + snes
                }
                _ => {}
            }
            return 12 + orig_kind(self.slot_platform());
        }
        if self.slot_platform() == Platform::Gbc {
            return 16 + slot_ui::GB_SLOT_CASES.len() + usize::from(self.light());
        }
        let kind = match self.slot_platform() {
            Platform::Gba => 0,
            Platform::Gb | Platform::Gbc => 1,
            Platform::Nes => 2,
            Platform::Snes | Platform::Psx => 3,
        };
        kind * 2 + usize::from(self.light())
    }

    /// The Game Boy slot's case in Originals, as an index into slot_ui::GB_SLOT_CASES: the
    /// studio's while it is open on the Slot tab, else the one kept.
    /// On the Game Boy Color shelf it is one of the Color's own (from GBC_SLOT_FIRST), on the
    /// Advance's one of its own (from GBA_SLOT_FIRST).
    /// The NES's or SNES's slot case kept, in slot_ui::TV_SLOT_CASES.
    fn tv_slot_kept(&self) -> u8 {
        match self.slot_platform() {
            Platform::Snes => self.state.slot_case_snes,
            Platform::Psx => self.state.slot_case_psx,
            _ => self.state.slot_case_nes,
        }
    }

    /// The NES's or SNES's slot case shown: the studio's while it is open, else the one kept.
    fn tv_slot_case(&self) -> usize {
        let case = self
            .shell_picker
            .as_ref()
            .and_then(|p| p.slot_case())
            .unwrap_or(usize::from(self.tv_slot_kept()));
        let cases = if self.slot_platform() == Platform::Psx { slot_ui::PS_SLOT_CASES.len() } else { slot_ui::TV_SLOT_CASES.len() };
        if case < cases { case } else { 0 }
    }

    /// The Game Boy slot case the shelf shows (1.. in slot_ui::GB_SLOT_CASES), for the
    /// frontend to paint when it is first shown.
    pub fn slot_case_wanted(&self) -> Option<usize> {
        let gb = matches!(self.slot_platform(), Platform::Gb | Platform::Gbc | Platform::Gba);
        (gb && self.originals()).then(|| self.gb_slot_case()).filter(|c| *c > 0)
    }

    fn gb_slot_case(&self) -> usize {
        let platform = self.slot_platform();
        if matches!(platform, Platform::Nes | Platform::Snes) {
            return 0;
        }
        let kept = match platform {
            Platform::Gbc => self.state.slot_case_gbc,
            Platform::Gba => self.state.slot_case_gba,
            _ => self.state.slot_case_gb,
        };
        let case = self
            .shell_picker
            .as_ref()
            .and_then(|p| p.slot_case())
            .unwrap_or(usize::from(kept));
        let gba_count: usize = slot_ui::GBA_SLOT_MODELS.iter().sum();
        match platform {
            Platform::Gbc if case < slot_ui::GBC_SLOT_MODELS[0] => slot_ui::GBC_SLOT_FIRST + case,
            Platform::Gbc => slot_ui::GBC_SLOT_FIRST,
            Platform::Gba if case < gba_count => slot_ui::GBA_SLOT_FIRST + case,
            Platform::Gba => slot_ui::GBA_SLOT_FIRST,
            _ if case < slot_ui::GBC_SLOT_FIRST => case,
            _ => 0,
        }
    }

    /// Whether the slot's mouth is the shallow one (Pocket, Light, Game Boy Color in
    /// Originals; the Game Boy Color in the dark and light themes too), so the pak lies on it
    /// and casts a shadow.
    fn slot_perched(&self) -> bool {
        if self.sgb {
            return false;
        }
        match (self.originals(), self.slot_platform()) {
            (true, Platform::Gb | Platform::Gbc) => !slot_ui::GB_SLOT_CASES[self.gb_slot_case()].lock,
            (false, Platform::Gbc) => true,
            _ => false,
        }
    }

    /// On the Favorites shelf the slots are gold (Roy, sh11), unless switched off or the studio
    /// is showing its own: which gold slot, in slot_ui::slot_fav_gold's kinds.
    /// Gold Slots, unless favourites are marked Off: then no gold either.
    fn gold_slots_on(&self) -> bool {
        self.state.favorite_gold && self.state.favorite_mark != FavoriteMark::Off
    }

    fn fav_gold(&self) -> Option<usize> {
        if !self.gold_slots_on()
            || self.shelves[self.shelf_at].0 != Rack::Favorites
            || self.shell_picker.is_some()
        {
            return None;
        }
        Some(match self.slot_platform() {
            Platform::Gb if self.originals() => slot_ui::slot_model(self.gb_slot_case()).min(1),
            Platform::Gb => 0,
            Platform::Gbc => 2,
            Platform::Gba => 3,
            Platform::Nes => 4,
            Platform::Snes | Platform::Psx => 5,
        })
    }

    fn gb_case_clear(&self) -> bool {
        self.fav_gold().is_none() && self.originals() && (slot_ui::GB_SLOT_CASES[self.gb_slot_case()].finish == slot_ui::SlotFinish::Clear)
    }

    fn originals(&self) -> bool {
        self.state.appearance == slot_store::Appearance::Originals
    }

    /// Whether the housing round the slot showing is a light one, so the footer on it inks
    /// dark: the theme's, or with Originals the console's own (the GBC's and GBA's purples
    /// are dark).
    pub fn slot_light(&self) -> bool {
        if self.fav_gold().is_some() {
            return true;
        }
        // the PlayStation's band is its grey whatever the theme: dark ink on it
        if self.slot_platform() == Platform::Psx && !self.originals() {
            return true;
        }
        match self.originals() {
            true => match self.slot_platform() {
                Platform::Gb | Platform::Gbc | Platform::Gba => slot_ui::GB_SLOT_CASES[self.gb_slot_case()].light,
                Platform::Nes | Platform::Snes => slot_ui::TV_SLOT_CASES[self.tv_slot_case()].light,
                Platform::Psx => slot_ui::PS_SLOT_CASES[self.tv_slot_case()].light,
            },
            false => self.light(),
        }
    }

    /// How many seconds an NES or SNES insert takes for each second of the slot's own: they go
    /// in at their own pace. 1 for the handhelds.
    fn insert_pace(&self, stem: &str) -> f32 {
        self.shelf()
            .find(stem)
            .and_then(|(cart, _)| slot_ui::insert_seconds(slot_ui::mould_of(cart)))
            .map_or(1.0, |s| s / SEATED_AT)
    }

    /// How far the carts beside the one going in have faded off the shelf: as quickly as they
    /// do for a Game Boy pak, however long an NES or SNES cart takes, so they stay put.
    fn recede(&self, stem: &str) -> f32 {
        (self.seat() * self.insert_pace(stem)).min(1.0)
    }

    fn click_at(&self, stem: &str) -> f32 {
        self.shelf()
            .find(stem)
            .map_or(1.0, |(cart, _)| slot_ui::click_at(slot_ui::mould_of(cart)))
    }

    pub fn status_ink(&self) -> [u8; 3] {
        match self.phase {
            Phase::Playing { .. } | Phase::Polaroids { .. } => footer_ink(false),
            _ => footer_ink(self.slot_light()),
        }
    }

    /// The playing system's Pixel Transparency.
    pub fn pixel_transparency(&self) -> bool {
        match self.playing_platform() {
            Platform::Gb => self.state.pixel_transparency_gb,
            Platform::Gbc => self.state.pixel_transparency_gbc,
            Platform::Gba => self.state.pixel_transparency_gba,
            Platform::Nes | Platform::Snes | Platform::Psx => false,
        }
    }

    /// The GBA in its own 3:2 shape instead of stretched to the screen (row or SELECT + L2/R2);
    /// only a 4:3 panel has the choice, a 3:2 one shows the GBA as it is.
    pub fn gba_shape(&self) -> bool {
        self.playing_platform() == Platform::Gba && self.state.gba_shape && !self.framed_panel()
    }

    /// Whether the playing picture is drawn with every pixel the same size when it is not
    /// scaled a whole number of times; on a TV console before its CRT.
    pub fn sharp_pixels(&self) -> bool {
        match self.playing_platform() {
            Platform::Gb => self.state.sharp_pixels_gb,
            Platform::Gbc => self.state.sharp_pixels_gbc,
            Platform::Gba => self.state.sharp_pixels_gba,
            Platform::Nes => self.state.sharp_pixels_nes,
            Platform::Snes => self.state.sharp_pixels_snes,
            Platform::Psx => self.state.sharp_pixels_psx,
        }
    }

    pub fn lcd_ghosting(&self) -> bool {
        self.lcd_ghosting_for(self.playing_platform())
    }

    pub fn lcd_ghosting_for(&self, platform: Platform) -> bool {
        match platform {
            Platform::Gb => self.state.lcd_ghosting_gb,
            Platform::Gbc => self.state.lcd_ghosting_gbc,
            Platform::Gba => self.state.lcd_ghosting_gba,
            Platform::Nes | Platform::Snes | Platform::Psx => false,
        }
    }

    /// A TV console's screen effects as chosen, or none while SELECT + B has them off; the
    /// Game Boys have none of them.
    pub fn tv_look(&self, platform: Platform) -> Option<TvLook> {
        let s = &self.state;
        let look = match platform {
            Platform::Nes if s.tv_filter_nes => TvLook {
                cable: s.tv_cable_nes,
                colors: s.nes_colors,
                scanlines: s.tv_scanlines_nes,
                mask: s.tv_mask_nes,
                afterglow: s.tv_afterglow_nes,
            },
            Platform::Snes if s.tv_filter_snes => TvLook {
                cable: s.tv_cable_snes,
                colors: s.snes_colors,
                scanlines: s.tv_scanlines_snes,
                mask: s.tv_mask_snes,
                afterglow: s.tv_afterglow_snes,
            },
            Platform::Psx if s.tv_filter_psx => TvLook {
                cable: s.tv_cable_psx,
                colors: s.psx_colors,
                scanlines: s.tv_scanlines_psx,
                mask: s.tv_mask_psx,
                afterglow: s.tv_afterglow_psx,
            },
            _ => return None,
        };
        Some(look)
    }

    /// Left / Right on one of a TV console's screen rows; false for any other row.
    fn change_tv_setting(&mut self, row: QuickRow, right: bool) -> bool {
        let s = &mut self.state;
        match row {
            QuickRow::NesCable => s.tv_cable_nes = step_cable(s.tv_cable_nes, right),
            QuickRow::SnesCable => s.tv_cable_snes = step_cable(s.tv_cable_snes, right),
            QuickRow::PsxCable => s.tv_cable_psx = step_cable(s.tv_cable_psx, right),
            QuickRow::NesColors => s.nes_colors = step_colors(s.nes_colors, right),
            QuickRow::SnesColors => s.snes_colors = step_colors(s.snes_colors, right),
            QuickRow::PsxColors => s.psx_colors = step_colors(s.psx_colors, right),
            // CRT Filter is the old Scanlines, Mask and Afterglow in one switch: any of them
            // on shows as on, a press sets all three.
            QuickRow::NesScanlines => {
                let on = !(s.tv_scanlines_nes || s.tv_mask_nes || s.tv_afterglow_nes);
                (s.tv_scanlines_nes, s.tv_mask_nes, s.tv_afterglow_nes) = (on, on, on);
            }
            QuickRow::SnesScanlines => {
                let on = !(s.tv_scanlines_snes || s.tv_mask_snes || s.tv_afterglow_snes);
                (s.tv_scanlines_snes, s.tv_mask_snes, s.tv_afterglow_snes) = (on, on, on);
            }
            QuickRow::PsxScanlines => {
                let on = !(s.tv_scanlines_psx || s.tv_mask_psx || s.tv_afterglow_psx);
                (s.tv_scanlines_psx, s.tv_mask_psx, s.tv_afterglow_psx) = (on, on, on);
            }
            QuickRow::NesMask => s.tv_mask_nes = !s.tv_mask_nes,
            QuickRow::SnesMask => s.tv_mask_snes = !s.tv_mask_snes,
            QuickRow::PsxMask => s.tv_mask_psx = !s.tv_mask_psx,
            QuickRow::NesAfterglow => s.tv_afterglow_nes = !s.tv_afterglow_nes,
            QuickRow::SnesAfterglow => s.tv_afterglow_snes = !s.tv_afterglow_snes,
            QuickRow::PsxAfterglow => s.tv_afterglow_psx = !s.tv_afterglow_psx,
            _ => return false,
        }
        // A choice made in the menu shows: the effects come back on with it.
        match row {
            QuickRow::NesCable
            | QuickRow::NesColors
            | QuickRow::NesScanlines
            | QuickRow::NesMask
            | QuickRow::NesAfterglow => s.tv_filter_nes = true,
            QuickRow::PsxCable
            | QuickRow::PsxColors
            | QuickRow::PsxScanlines
            | QuickRow::PsxMask
            | QuickRow::PsxAfterglow => s.tv_filter_psx = true,
            _ => s.tv_filter_snes = true,
        }
        true
    }

    /// Whether this game shows in one of the Game Boy palettes, rather than in its own GBC
    /// colours (Color Palettes off), which take the GBC's screen.
    pub fn gb_palette_live(&self) -> bool {
        if let Phase::GameSettings { console } = self.phase {
            return console == Platform::Gb && self.state.gb_palettes;
        }
        self.palette_live
    }

    pub fn powering_off(&self) -> bool {
        self.powering_off
    }

    pub fn ready_to_power_off(&self) -> bool {
        self.powering_off && self.now() >= self.act_at
    }

    pub fn ready_to_restart(&self) -> bool {
        self.restarting && self.now() >= self.act_at
    }

    pub fn shutting_down(&self) -> bool {
        self.powering_off || self.restarting
    }

    pub fn restarting(&self) -> bool {
        self.restarting
    }

    pub fn restart(&mut self) {
        self.settle_saves();
        if let Some(power) = &mut self.power {
            power.restart();
        }
    }

    pub fn core_picker(&self) -> Option<Core> {
        self.core_picker.map(|p| p.seat())
    }

    pub fn core_picker_chip(&self) -> Option<Chip> {
        self.core_picker.map(|p| p.chip(self.now()))
    }

    pub fn game_menu_open(&self) -> bool {
        self.game_menu.is_some()
    }

    pub fn game_menu(&self) -> Option<GameMenu> {
        self.game_menu
    }

    pub fn take_link_gb_peer(&mut self) -> Option<std::net::IpAddr> {
        self.link_gb_peer.take()
    }

    pub fn take_link_transport(&mut self) -> Option<(u16, Box<dyn LinkChannel>)> {
        self.link_transport.take()
    }

    pub fn take_link_reload(&mut self) -> Option<(String, &'static str)> {
        self.link_reload.take()
    }

    pub fn link_player(&self) -> Option<u8> {
        self.link_player
    }

    pub fn gbc_colour(&self) -> u8 {
        self.state.gbc_colour.min(2)
    }

    pub fn take_gbc_colour(&mut self) -> Option<u8> {
        self.gbc_colour_pending.take()
    }

    pub fn take_lcd_ghosting(&mut self) -> Option<bool> {
        self.lcd_ghosting_pending.take()
    }

    pub fn take_sgb_border_changed(&mut self) -> bool {
        std::mem::take(&mut self.sgb_border_changed)
    }

    pub fn sgb_border(&self) -> u8 {
        self.state.sgb_border
    }

    pub fn take_disc(&mut self) -> Option<u32> {
        self.disc_pending.take()
    }

    /// How many discs the PlayStation game in the slot has (1 for a single disc).
    fn disc_count(&self) -> u32 {
        match self.seated_cart() {
            Some(c) if c.platform == Platform::Psx && c.rom.file_stem().and_then(|s| s.to_str()).and_then(slot_store::disc_number).is_some() => {
                slot_store::sibling_discs(&c.rom).len() as u32
            }
            _ => 1,
        }
    }

    /// The disc in the drive, from 0: the first for a game just put in.
    fn current_disc(&self) -> u32 {
        match self.seated_cart() {
            Some(c) if c.stem == self.disc.0 => self.disc.1,
            _ => 0,
        }
    }

    pub fn take_tv_changed(&mut self) -> bool {
        std::mem::take(&mut self.tv_changed)
    }

    pub fn gb_palette(&self) -> Option<GbPalette> {
        self.state.gb_palettes.then_some(self.state.gb_palette)
    }

    /// A card read as `Some` file contents (or none on the card), or `None` when the card failed it.
    pub fn card_read(
        &self,
        what: &str,
        read: std::io::Result<Option<Vec<u8>>>,
    ) -> Option<Option<Vec<u8>>> {
        match read {
            Ok(bytes) => Some(bytes),
            Err(e) => {
                eprintln!("slot: {what} read: {e}");
                self.card_writes.failed(what, &e);
                None
            }
        }
    }

    pub fn set_resume_unread(&mut self, unread: bool) {
        self.resume_unread = unread;
    }

    pub fn set_palette_live(&mut self, live: bool) {
        self.palette_live = live;
    }

    pub fn palette_live(&self) -> bool {
        self.palette_live
    }

    pub fn set_palette_capable(&mut self, capable: bool) {
        self.palette_capable = capable;
    }

    pub fn take_gb_palette(&mut self) -> Option<Option<GbPalette>> {
        self.palette_pending.take()
    }

    pub fn core(&self) -> Core {
        self.core
    }

    pub fn link_reload_done(&mut self) {
        let Some(reload) = self.reload.take() else {
            return;
        };
        if reload.fallback {
            self.link_choices.insert(reload.stem, reload.from);
            self.close_game_menu();
            return self.refuse();
        }
        if reload.cancelled {
            // cancelled with B while it loaded: the plug comes back out first (Roy 2026-11-13)
            let working = match self.game_menu {
                Some(GameMenu::Working { role, .. }) => Some(role),
                _ => None,
            };
            self.close_game_menu();
            if let Some(role) = working {
                self.unplug(role);
                self.unplug_to_pick = true;
            }
            return;
        }
        let since = match self.game_menu {
            Some(GameMenu::Working { since, .. }) => since,
            _ => self.now(),
        };
        self.start_link_from(self.spawn_link(reload.role), reload.role.client_id(), since);
    }

    pub fn link_reload_failed(&mut self) {
        let Some(mut reload) = self.reload.take() else {
            return;
        };
        if !reload.fallback {
            self.link_reload = Some((reload.stem.clone(), reload.from_serial));
            reload.fallback = true;
            self.reload = Some(reload);
            return;
        }
        self.link_choices.insert(reload.stem, reload.from);
        self.refuse_seated();
    }

    pub fn selected_cart(&self) -> Option<&Cart> {
        self.shelf().carts.get(self.shelf().index)
    }

    pub fn selected_stem(&self) -> Option<&str> {
        self.shelf()
            .carts
            .get(self.shelf().index)
            .map(|c| c.stem.as_str())
    }

    pub fn battery(&self) -> Option<Battery> {
        self.battery
    }

    pub fn poweroff(&mut self) {
        if let Some(stem) = self.eject_flush.take() {
            self.flush_eject(&stem);
        }
        self.settle_saves();
        if let Some(power) = &mut self.power {
            power.poweroff();
        }
    }

    pub fn apply(&mut self, action: Action) {
        if matches!(action, Action::PowerPress | Action::PowerTap | Action::PowerHold | Action::PowerCancel | Action::PowerOff) {
            eprintln!("slot: power: {action:?} at {} ms, {}", self.now(), if matches!(self.phase, Phase::Doze { .. }) { "asleep" } else { "awake" });
        }
        // Asleep by POWER: the buttons are locked, only POWER (or the lid) wakes it.
        if self.doze_locked
            && matches!(self.phase, Phase::Doze { .. })
            && !matches!(
                action,
                Action::PowerPress
                    | Action::PowerTap
                    | Action::PowerHold
                    | Action::PowerCancel
                    | Action::PowerOff
                    | Action::LidOpen
                    | Action::LidClose
            )
        {
            return;
        }
        self.track_held_dir(action);
        self.last_activity = self.now();
        match action {
            Action::Screenshot => {
                self.end_power_hold();
                return self.screenshot();
            }
            Action::ResetGame => return self.reset_game(),
            _ => {}
        }
        if self.now() < self.power_quiet_until
            && matches!(
                action,
                Action::PowerPress | Action::PowerTap | Action::PowerHold | Action::PowerCancel
            )
        {
            return;
        }
        match action {
            Action::LidClose => return self.doze(),
            Action::LidOpen => return self.wake(),
            Action::PowerPress => {
                if self.link_active() {
                    self.end_link();
                    return;
                }
                self.woke_on_press = matches!(self.phase, Phase::Doze { .. });
                if self.woke_on_press {
                    self.wake();
                } else if !self.shutting_down() {
                    self.power_held_since = Some(self.now());
                }
                return self.flush_resume();
            }
            Action::PowerTap => {
                self.end_power_hold();
                return self.power_press();
            }
            Action::PowerCancel => return self.end_power_hold(),
            Action::PowerHold => {
                if self.power_held_since.is_some() {
                    self.end_power_hold();
                    self.close_game_menu();
                    self.begin_power_off();
                }
                return;
            }
            Action::PowerOff => return,
            _ => {}
        }
        // Any button wakes the light sleep, and is spent on waking: letting go does nothing.
        if matches!(self.phase, Phase::Doze { .. }) {
            if !matches!(
                action,
                Action::GbaUp(_) | Action::RewindStop | Action::FfStop | Action::LidClose
            ) {
                self.wake();
            }
            return;
        }
        // MENU outside a game goes straight back to the shelf, from any menu page (Roy 2026-11-17).
        if action == Action::QuickMenu && self.menu_home() {
            return;
        }
        if self.shots.is_some() {
            return self.shots_input(action);
        }
        if let Phase::SetClock {
            picker, from_menu, night, ..
        } = &mut self.phase
        {
            match action {
                Action::GbaDown(Btn::Left) | Action::ShelfLeft => picker.left(),
                Action::GbaDown(Btn::Right) | Action::ShelfRight => picker.right(),
                Action::GbaDown(Btn::Up) => picker.up(),
                Action::GbaDown(Btn::Down) => picker.down(),
                Action::GbaDown(Btn::A) | Action::Insert => self.confirm_clock(),
                Action::GbaDown(Btn::B) if *from_menu => {
                    self.phase = Phase::QuickMenu {
                        row: night.unwrap_or(QuickRow::DateTime),
                    }
                }
                _ => {}
            }
            return;
        }
        if self.adjust(action) {
            return;
        }
        match action {
            Action::GbaUp(Btn::Left) => self.shelf_mut().release_left(),
            Action::GbaUp(Btn::Right) => self.shelf_mut().release_right(),
            _ => {}
        }
        if self.game_menu.is_some() {
            return self.game_menu_input(action);
        }
        if self.in_game_menu.is_none() {
            self.cheat_page = None;
            self.ach_page = None;
            self.ra_view = None;
            self.reader = None;
        }
        if let (Some(_), Some(_), Phase::Playing { .. }) =
            (self.in_game_menu, self.ach_page, &self.phase)
        {
            if action != Action::Eject {
                return self.ach_input(action);
            }
        }
        if let (Some(_), Some(_), Phase::Playing { .. }) =
            (self.in_game_menu, self.ra_view, &self.phase)
        {
            return self.ra_input(action);
        }
        if let (Some(_), Some(_), Phase::Playing { .. }) =
            (self.in_game_menu, self.reader, &self.phase)
        {
            return self.reader_input(action);
        }
        if let (Some(_), Some(_), Phase::Playing { .. }) =
            (self.in_game_menu, self.cheat_page, &self.phase)
        {
            if action != Action::Eject {
                return self.cheat_page_input(action);
            }
        }
        if let (Some(row), Phase::Playing { .. }) = (self.in_game_menu, &self.phase) {
            if action != Action::Eject {
                return self.in_game_menu_input(row, action);
            }
        }
        if self.list_page.as_ref().is_some_and(|p| !p.closing()) {
            return self.list_page_input(action);
        }
        let now = self.now();
        match self.phase {
            Phase::Shelf => match action {
                _ if self.label_search.as_ref().is_some_and(|s| !s.closing()) => {
                    self.label_search_input(action)
                }
                _ if self.shell_picker.is_some() => self.shell_picker_input(action),
                // START: the slot studio straight away; X: a GBA game's emulator, but on Recents
                // X takes the game off the list (Roy 2026-11-17).
                Action::GbaDown(Btn::Start) if self.core_picker.is_none() => {
                    self.open_slot_studio()
                }
                Action::GbaDown(Btn::X) if self.core_picker.is_none() && self.shelf_at != RECENTS_AT => {
                    self.open_core_picker()
                }
                Action::GbaDown(Btn::Select) if self.core_picker.is_none() => {
                    self.open_shell_picker()
                }
                _ if self.core_picker.is_some() => self.core_picker_input(action),
                Action::GbaDown(Btn::Up) => self.jump_letter(-1),
                Action::GbaDown(Btn::Down) => self.jump_letter(1),
                Action::ShelfLeft | Action::GbaDown(Btn::Left) => self.shelf_mut().hold_left(now),
                Action::ShelfRight | Action::GbaDown(Btn::Right) => {
                    self.shelf_mut().hold_right(now)
                }
                Action::QuickMenu => self.open_quick_menu(),
                Action::GbaDown(Btn::A) => self.play_held = Some(now),
                Action::GbaUp(Btn::A) => {
                    if self.play_held.take().is_some() {
                        self.blow_then_insert(!self.state.eject_save);
                    }
                }
                Action::Insert => self.insert(!self.state.eject_save),
                Action::GbaDown(Btn::L1) => self.switch_shelf(-1),
                Action::GbaDown(Btn::R1) => self.switch_shelf(1),
                Action::GbaDown(Btn::Y) => self.toggle_favorite(),
                Action::GbaDown(Btn::X) if self.shelf_at == RECENTS_AT => self.forget_recent(),
                Action::GbaDown(Btn::B) | Action::Eject if self.sgb => self.eject_sgb(),
                // B lays the cart on the Deck or takes it off (Roy); in the Super Game Boy it
                // still takes the SGB out.
                Action::GbaDown(Btn::B) if self.state.show_deck => self.toggle_deck(),
                _ => {}
            },
            Phase::Inserting { .. } if action == Action::Eject => self.eject(),
            Phase::Playing { .. } => match action {
                Action::GbaDown(Btn::L1) if self.slot_owns_the_shoulders() => {
                    self.set_picture(self.video_mode().bigger())
                }
                Action::GbaDown(Btn::R1) if self.slot_owns_the_shoulders() => {
                    self.set_picture(self.video_mode().smaller())
                }
                Action::Eject => self.eject(),
                Action::GameMenu => self.game_menu_shortcut(),
                Action::QuickMenu if self.reader_back() => {}
                Action::QuickMenu if self.ra_back() => {}
                Action::QuickMenu => {
                    // The menu opens on its first row: the achievements button when it shows.
                    let hidden = self.in_game_hidden();
                    let first = QuickRow::Achievements.shown(&hidden).first().copied();
                    // ... or, put away while reading the manual, at that page again (Roy
                    // 20-nov: only there; anywhere else it opens at the cover).
                    let last = self
                        .game_menu_last
                        .take()
                        .filter(|(r, spread)| {
                            (*r == QuickRow::Instructions && spread.is_some() && self.man_ready() || *r == QuickRow::Achievements && self.ra_last.is_some())
                                && !hidden.contains(r)
                        });
                    match last {
                        Some((row, spread)) => {
                            self.tap_in_game_menu(Some(row));
                            self.man_view = spread;
                            if row == QuickRow::Achievements {
                                if let Some((view, cover)) = self.ra_last.take() {
                                    self.ra_view = Some(view);
                                    self.ra_cover = cover;
                                    self.ra_dirty = true;
                                }
                            }
                            // Straight back up at the page: no cover in between.
                            slot_ui::book_skip_cover();
                        }
                        None => self.tap_in_game_menu(Some(first.unwrap_or(QuickRow::States))),
                    }
                }
                Action::Polaroids => self.double_tap_states(),
                Action::SaveState => self.save_state(),
                Action::LoadState => self.load_newest(),
                Action::RewindStart if !self.may_rewind() => self.refuse(),
                Action::FfStart if !self.may_fast_forward() => self.refuse(),
                _ => {}
            },
            Phase::Polaroids { .. }
                if self.polaroids.as_ref().is_some_and(|p| p.confirm.is_some()) =>
            {
                match action {
                    Action::GbaDown(Btn::A) | Action::Insert => {
                        self.end_state_confirm();
                        self.delete_selected();
                    }
                    Action::GbaDown(Btn::B) | Action::Polaroids => self.end_state_confirm(),
                    _ => {}
                }
            }
            Phase::Polaroids { .. } => match action {
                _ if self.picture_shoulder(action) => {}
                Action::ShelfLeft | Action::GbaDown(Btn::Left) => self.flick(Polaroids::left),
                Action::ShelfRight | Action::GbaDown(Btn::Right) => self.flick(Polaroids::right),
                Action::GbaDown(Btn::A) => self.load_selected(),
                Action::GbaDown(Btn::B) | Action::Polaroids => self.close_polaroids(),
                Action::GbaDown(Btn::Y) => self.ask_state_delete(),
                _ => {}
            },
            Phase::About if action == Action::QuickMenu => {
                self.about_sheet_open = 0;
                self.phase = Phase::Shelf
            }
            Phase::About if action == Action::GbaDown(Btn::A) && !self.about_sheet.is_empty() => {
                self.about_sheet_open = (self.about_sheet_open + 1) % (slot_ui::SHEET_PAGES + 1);
            }
            Phase::About if action == Action::GbaDown(Btn::B) && self.about_sheet_open > 0 => {
                self.about_sheet_open = 0;
            }
            Phase::About if action == Action::GbaDown(Btn::B) => {
                self.phase = Phase::QuickMenu {
                    row: QuickRow::About,
                }
            }
            Phase::GameSettings { console } => self.game_settings_input(console, action),
            Phase::ScreenColorsPage => match action {
                Action::GbaDown(Btn::A) => self.open_explained(),
                Action::GbaDown(Btn::B) => {
                    self.phase = Phase::QuickMenu {
                        row: self.explain_row,
                    }
                }
                Action::QuickMenu => {
                    self.menu_home();
                }
                _ => {}
            },
            Phase::ScreenColors => {
                let now = self.now() as u64;
                let cal = &mut self.calibrate;
                match action {
                    Action::GbaDown(Btn::Left) | Action::ShelfLeft => cal.console_input(now, |c| c.nudge(-1)),
                    Action::GbaDown(Btn::Right) | Action::ShelfRight => cal.console_input(now, |c| c.nudge(1)),
                    Action::GbaDown(Btn::Up) => cal.console_input(now, |c| c.row_by(-1)),
                    Action::GbaDown(Btn::Down) => cal.console_input(now, |c| c.row_by(1)),
                    Action::GbaDown(Btn::L1) => cal.console_input(now, |c| c.step_by(-1)),
                    Action::GbaDown(Btn::R1) => cal.console_input(now, |c| c.step_by(1)),
                    Action::GbaDown(Btn::Y) => cal.console_input(now, |c| c.reset()),
                    Action::GbaDown(Btn::A) => {
                        cal.console_input(now, |_| {});
                        self.save_screen_colors();
                    }
                    Action::GbaDown(Btn::B) => self.close_screen_colors(),
                    Action::QuickMenu => {}
                    // Any other button only brings the bars back.
                    Action::GbaDown(_) => cal.console_input(now, |_| {}),
                    _ => {}
                }
            }
            Phase::Buttons { page } => {
                let n = slot_ui::BUTTON_SHEETS;
                match action {
                    Action::ShelfLeft | Action::GbaDown(Btn::Left) | Action::GbaDown(Btn::L1) => {
                        self.phase = Phase::Buttons {
                            page: (page + n - 1) % n,
                        }
                    }
                    Action::ShelfRight | Action::GbaDown(Btn::Right) | Action::GbaDown(Btn::R1) => {
                        self.phase = Phase::Buttons {
                            page: (page + 1) % n,
                        }
                    }
                    Action::GbaDown(Btn::B) => {
                        self.set_contents_sub(page.min(n - 1));
                        self.phase = Phase::QuickMenu {
                            row: QuickRow::Buttons,
                        }
                    }
                    Action::QuickMenu => self.phase = Phase::Shelf,
                    _ => {}
                }
            }
            Phase::QuickMenu { row } => self.quick_menu_input(row, action),
            _ => {}
        }
    }

    /// MENU on a main-menu page (General, Wi-Fi, Manager, Achievements, About, Buttons, Screen
    /// Calibration (back to the booklet), the clock, a list or keyboard page): everything closes and the shelf shows.
    /// In a game, and on the shelf itself, MENU keeps its own job.
    fn menu_home(&mut self) -> bool {
        let in_menu = match &self.phase {
            Phase::QuickMenu { .. } | Phase::About | Phase::Buttons { .. } | Phase::ScreenColors | Phase::ScreenColorsPage => true,
            Phase::SetClock { from_menu, .. } => *from_menu,
            _ => false,
        };
        if !in_menu || self.game_menu.is_some() || self.in_game_menu.is_some() {
            return false;
        }
        // Screen Calibration: MENU saves and closes the menu, B goes one page back (Roy 6-dec).
        if matches!(self.phase, Phase::ScreenColors) {
            self.close_screen_colors();
            self.phase = Phase::Shelf;
            return true;
        }
        // A list page stops what it runs (Manager, WPS) as on B.
        if self.list_page.as_ref().is_some_and(|p| !p.closing()) {
            self.list_page_input(Action::QuickMenu);
        }
        self.shots = None;
        self.shot_pics.clear();
        self.phase = Phase::Shelf;
        true
    }

    fn open_quick_menu(&mut self) {
        self.calib_tab = false;
        slot_ui::set_calib_tab(false);
        self.set_contents_sub(0);
        self.phase = Phase::QuickMenu {
            row: QuickRow::MAIN[0],
        };
    }

    /// The pages of a contents chapter that has its own entries (General, Wi-Fi & Bluetooth).
    fn contents_pages(&self, row: QuickRow) -> Vec<QuickRow> {
        let g = match row {
            QuickRow::General => 1,
            QuickRow::Network => 2,
            // The Buttons sheets: three entries, each opens its sheet.
            QuickRow::Buttons => return vec![QuickRow::Buttons; slot_ui::BUTTON_SHEETS],
            _ => return Vec::new(),
        };
        let hidden = self.hidden_rows();
        QuickRow::TAB_GROUPS[g].iter().filter_map(|(page, _)| page[0].shown(&hidden).first().copied()).collect()
    }

    fn set_contents_sub(&mut self, n: usize) {
        self.contents_sub = n;
        slot_ui::set_contents_sub(n);
    }

    /// The contents lists Shelf, Clock, Device, Wi-Fi and Bluetooth as entries of their own:
    /// the focus steps over them and A opens that page (Roy 28-nov).
    fn quick_menu_input(&mut self, row: QuickRow, action: Action) {
        // The main menu is the v1.3.2 list again: Up and Down step over its rows.
        let contents = false && row.page() == QuickRow::MAIN.as_slice();
        if contents {
            let pages = self.contents_pages(row);
            match action {
                Action::GbaDown(Btn::Down) if self.contents_sub + 1 < pages.len() => {
                    return self.set_contents_sub(self.contents_sub + 1);
                }
                Action::GbaDown(Btn::Up) if self.contents_sub > 0 => {
                    return self.set_contents_sub(self.contents_sub - 1);
                }
                Action::GbaDown(Btn::A) if !pages.is_empty() => {
                    let page = pages[self.contents_sub.min(pages.len() - 1)];
                    if row == QuickRow::Buttons {
                        self.phase = Phase::Buttons { page: self.contents_sub };
                        return;
                    }
                    self.phase = Phase::QuickMenu { row: page };
                    return;
                }
                _ => {}
            }
        }
        let tab = row.tabs(&self.hidden_rows());
        self.quick_menu_rows(row, action);
        if let Phase::QuickMenu { row: new } = self.phase {
            if contents && new != row && new.page() == QuickRow::MAIN.as_slice() {
                let n = if action == Action::GbaDown(Btn::Up) { self.contents_pages(new).len().saturating_sub(1) } else { 0 };
                self.set_contents_sub(n);
            } else if !contents && new.page() == QuickRow::MAIN.as_slice() {
                // Back on the contents from a page: the focus on that page's entry.
                let n = match tab {
                    Some((1 | 2, t)) => t,
                    _ => 0,
                };
                self.set_contents_sub(n);
            }
        }
    }

    fn quick_menu_rows(&mut self, row: QuickRow, action: Action) {
        let row = match action {
            Action::GbaDown(Btn::Up | Btn::Down) if row == QuickRow::ScreenColors && !self.calib_tab => {
                row.step_on(&QuickRow::MAIN, &self.hidden_rows(), action == Action::GbaDown(Btn::Down))
            }
            Action::GbaDown(Btn::Up) => row.up(&self.hidden_rows()),
            Action::GbaDown(Btn::Down) => row.down(&self.hidden_rows()),
            Action::GbaDown(Btn::Left) => return self.change_setting(row, false),
            Action::GbaDown(Btn::Right) => return self.change_setting(row, true),
            Action::GbaDown(b @ (Btn::L1 | Btn::R1)) => match row.other_tab(&self.hidden_rows(), b == Btn::R1) {
                Some(row) => row,
                None => return,
            },
            Action::GbaDown(Btn::A) => return self.open_quick_row(row),
            Action::GbaDown(Btn::X) if row.bt_mine().is_some() => return self.forget_bt(row),
            Action::GbaDown(Btn::X) if row.mine_slot().is_some() => return self.forget_mine(row),
            Action::GbaDown(Btn::B) => {
                self.calib_tab = false;
                slot_ui::set_calib_tab(false);
                self.phase = match row.parent() {
                    Some(row) => Phase::QuickMenu { row },
                    None => Phase::Shelf,
                };
                return;
            }
            // MENU closes the booklet from any page (Roy 16-nov).
            Action::QuickMenu => {
                self.phase = Phase::Shelf;
                return;
            }
            _ => return,
        };
        self.phase = Phase::QuickMenu { row };
    }

    fn in_game_menu_input(&mut self, row: QuickRow, action: Action) {
        if self.picture_shoulder(action) {
            return;
        }
        // The explain page only shows while the booklet moves: no buttons then.
        if self.game_explain.is_some() {
            return;
        }
        let hidden = self.in_game_hidden();
        self.in_game_menu = match action {
            Action::GbaDown(Btn::Up) => Some(row.up(&hidden)),
            Action::GbaDown(Btn::Down) => Some(row.down(&hidden)),
            Action::GbaDown(Btn::Left) => return self.change_setting(row, false),
            Action::GbaDown(Btn::Right) => return self.change_setting(row, true),
            Action::GbaDown(Btn::A) => return self.open_in_game_row(row),
            // The Screen page is the console's own menu: B saves and closes it, and the booklet
            // comes back at the page it dropped from (Roy 21-nov: always back to the booklet).
            Action::GbaDown(Btn::B) if Self::console_page(row) && row.page() != QuickRow::PLAY.as_slice() => {
                let up = row.parent_in_game();
                self.screen_linger = Some((row, self.now() as u64 + slot_ui::SLOW_LEAD + 400));
                return self.tap_in_game_menu(up);
            }
            Action::GbaDown(Btn::B) => {
                let up = row.parent_in_game();
                if up.is_none() {
                    self.game_menu_last = Some((row, None));
                }
                up
            }
            Action::QuickMenu => return self.tap_in_game_menu(None),
            Action::Polaroids => return self.double_tap_states(),
            _ => return,
        };
    }

    /// A on a row that leaves the booklet for a screen of its own: its explain page turns in
    /// first, then the booklet drops (Roy 21-nov).
    fn open_in_game_row(&mut self, row: QuickRow) {
        // The main menu is the console's own now: no booklet explain page in between.
        let kind: Option<usize> = None;
        match kind {
            Some(kind) => {
                self.explain_drawn.set(false);
                self.game_explain = Some((kind, self.now() as u64 + GAME_EXPLAIN_GO_MS, true, row));
            }
            None => self.open_in_game_now(row),
        }
    }

    fn open_in_game_now(&mut self, row: QuickRow) {
        match row {
            QuickRow::Resume => self.in_game_menu = None,
            QuickRow::States if self.no_states() => self.refuse(),
            QuickRow::States => self.open_states(),
            QuickRow::Instructions if !self.man_ready() && self.man_net_failed && !self.man_busy => self.hud.toast(Toast::ConnectionFailed, self.now()),
            QuickRow::Instructions if !self.man_ready() => self.refuse(),
            QuickRow::Instructions => self.open_reader(),
            QuickRow::Cheats => self.open_cheats(),
            // Cheats on: achievements wait, so the button is off and shakes no, like States
            // with nothing saved (Roy 2026-11-12).
            QuickRow::Achievements if Self::ra_paused() || !Self::ra_on() => self.refuse(),
            // The console window (Roy 27-nov); the Panini booklet stays behind it, unused.
            QuickRow::Achievements if self.screen_menu_on() => self.ach_page = Some((0, false, false)),
            QuickRow::Achievements => {
                self.ra_view = Some((0, 0, false));
                self.ra_cover = 1;
                self.ra_dirty = true;
                self.reader_since = self.now();
                self.reader_hint_at = self.now();
                self.reader_from_menu = true;
                self.reader_drop_until = 0;
            }
            QuickRow::GameScreenshots => self.open_shots(true),
            QuickRow::ExitGame => self.eject(),
            _ => {
                // The page opens on its first row this game shows; a page it shows none of
                // does not open.
                let hidden = self.in_game_hidden();
                if let Some(child) = row.child().and_then(|c| c.shown(&hidden).first().copied()) {
                    self.in_game_menu = Some(child);
                } else if self.quick_value(row).is_some() {
                    // A steps a setting on, as Right does, like the main menu.
                    self.change_setting(row, true);
                }
            }
        }
    }

    /// The seated or playing cart, and its platform.
    /// The game is up and its screen fully lit: only then the booklet's cover and manual are
    /// fetched, decoded and uploaded, so none of that work lands in the opening animation.
    pub fn booklet_settled(&self) -> bool {
        matches!(self.phase, Phase::Playing { .. } | Phase::Polaroids { .. }) && self.screen >= 1.0
    }

    pub fn cart_in_slot(&self) -> Option<(Platform, String)> {
        let stem = match &self.phase {
            Phase::Playing { cart } | Phase::Inserting { cart, .. } => cart.clone(),
            Phase::Polaroids { cart } => cart.clone(),
            _ => return None,
        };
        let platform = self.seated_cart().map_or(self.platform, |c| c.platform);
        Some((platform, stem))
    }

    /// Read the cheats of the game in the slot, unless they are read already. A game that had
    /// none is read again, as its files may have been fetched while it ran.
    fn load_cheats(&mut self) {
        let Some(key) = self.cart_in_slot() else {
            return;
        };
        if self.cheats_for.as_ref() == Some(&key) && !self.cheats.is_empty() {
            return;
        }
        self.cheats = match self.root() {
            Some(root) => crate::cheats::load(root, key.0, &key.1),
            None => Vec::new(),
        };
        self.cheats_for = Some(key);
        self.cheats_rev += 1;
    }

    /// The codes to hand a freshly loaded core: the cheats this game left on.
    pub fn start_cheats(&mut self) -> Vec<String> {
        self.load_cheats();
        crate::cheats::codes(&self.cheats)
    }

    pub fn take_cheats(&mut self) -> Option<Vec<String>> {
        self.cheats_pending.take()
    }

    /// Whether the struck-out trophy shows: a cheat is on while RetroAchievements would count
    /// for this game (nothing when RetroAchievements is off).
    pub fn cheat_icon_shown(&self) -> bool {
        Self::ra_on() && self.cheats_on()
    }

    pub fn cheats_on(&self) -> bool {
        self.cheats_for.is_some()
            && self.cart_in_slot() == self.cheats_for
            && self.cheats.iter().any(|c| c.on)
    }

    pub fn cheats_rev(&self) -> u64 {
        self.cheats_rev
    }

    pub fn cheat_names(&self) -> Vec<String> {
        self.cheats.iter().map(|c| c.name.clone()).collect()
    }

    pub fn cheat_counts(&self) -> (usize, usize) {
        (
            self.cheats.iter().filter(|c| c.on).count(),
            self.cheats.len(),
        )
    }

    pub fn cheat_platform(&self) -> Platform {
        self.cheats_for
            .as_ref()
            .map_or(self.playing_platform(), |k| k.0)
    }

    pub fn set_cheat_faces(&mut self, faces: slot_ui::CheatFaces) {
        self.cheat_faces = Some(faces);
    }

    /// Whether the cheat page's faces are wanted yet: only with the in-game menu open.
    pub fn cheat_faces_wanted(&self) -> bool {
        self.in_game_menu_shown().is_some()
    }

    pub fn cheat_faces_mut(&mut self) -> Option<&mut slot_ui::CheatFaces> {
        self.cheat_faces.as_mut()
    }

    pub fn set_cheat_badges(&mut self, badges: [(TexId, u32, u32); 2]) {
        self.cheat_badges = Some(badges);
    }

    /// Achievements switched on in Game Settings (the login is checked when a game starts).
    pub fn achievements_on(&self) -> bool {
        self.state.achievements
    }

    /// GRAVY Manager left a RetroAchievements login on the card.
    fn ra_login(&self) -> bool {
        #[cfg(feature = "retroachievements")]
        {
            self.root.as_deref().is_some_and(|r| crate::ra::read_login(r).is_some())
        }
        #[cfg(not(feature = "retroachievements"))]
        {
            false
        }
    }

    /// This build has RetroAchievements at all.
    fn ra_capable() -> bool {
        cfg!(feature = "retroachievements")
    }

    /// RetroAchievements counts for the playing game.
    fn ra_on() -> bool {
        #[cfg(feature = "retroachievements")]
        {
            crate::ra::active()
        }
        #[cfg(not(feature = "retroachievements"))]
        {
            false
        }
    }

    /// The chosen card, whether its detail shows, and whether the picture needs drawing again.
    pub fn ra_view(&self) -> Option<(usize, usize, bool)> {
        self.ra_view
    }

    pub fn ra_playing_on(&self) -> bool {
        Self::ra_on()
    }

    pub fn ra_button_chosen(&self) -> bool {
        self.in_game_menu == Some(QuickRow::Achievements)
    }

    pub fn ra_button(&self) -> Option<(TexId, u32, u32)> {
        self.ra_button
    }

    pub fn set_ra_button(&mut self, t: (TexId, u32, u32)) {
        self.ra_button = Some(t);
    }

    /// The achievements of this game are still being fetched (login, set): the button shows
    /// a spinner until the list is there or RetroAchievements has answered no.
    fn ach_loading(&self) -> bool {
        #[cfg(feature = "retroachievements")]
        {
            use slot_achievements::State;
            if Self::ra_paused() {
                return false;
            }
            let st = crate::ra::STATUS.lock().unwrap();
            st.list.is_empty() && st.info.as_ref().is_some_and(|i| matches!(i.state, State::LoggingIn | State::LoggedIn | State::Loading))
        }
        #[cfg(not(feature = "retroachievements"))]
        {
            false
        }
    }

    /// Achievements wait while cheats are on.
    pub fn ra_paused() -> bool {
        #[cfg(feature = "retroachievements")]
        {
            crate::ra::CHEATS.load(std::sync::atomic::Ordering::Relaxed)
        }
        #[cfg(not(feature = "retroachievements"))]
        {
            false
        }
    }

    /// An unlock bar is still on screen.
    pub fn ra_toast_busy(&self) -> bool {
        self.ra_toast_at.is_some_and(|at| self.now().saturating_sub(at) < RA_TOAST_MS)
    }

    /// Show an unlock: a tab drawn into the game picture at the console's own pixels.
    pub fn show_ra_unlock(&mut self, title: String) {
        self.ra_unlock = Some(title);
        self.ra_toast_at = Some(self.now());
        self.buzz(Buzz::Achievement);
    }

    /// The tab drops in with a little overshoot, waits, and slides back up: how far down it is.
    fn ra_unlock_down(&self) -> Option<f32> {
        Self::tab_down(self.now().saturating_sub(self.ra_toast_at?), RA_TOAST_MS)
    }

    fn tab_down(t: Millis, total: Millis) -> Option<f32> {
        if t >= total {
            return None;
        }
        let ease_back = |x: f32| {
            let (c1, c3) = (1.70158, 2.70158);
            1.0 + c3 * (x - 1.0).powi(3) + c1 * (x - 1.0).powi(2)
        };
        Some(match t {
            t if t < 320 => ease_back(t as f32 / 320.0),
            t if t > total - 260 => 1.0 - ((t - (total - 260)) as f32 / 260.0).powi(2),
            _ => 1.0,
        })
    }

    /// The picture shape was switched in play: a tab with its name drops into the picture.
    fn show_ratio_note(&mut self, text: &str) {
        self.ratio_note = Some((text.to_string(), self.now()));
    }

    /// What the console draws over its own picture while playing: the unlock's tab and the
    /// struck trophy while cheats keep RetroAchievements waiting. None with a menu over it.
    pub fn show_fps(&self) -> bool {
        self.state.show_fps
    }

    /// The tab for a toast or a switched picture shape, and how far it is down.
    pub fn console_note(&self) -> Option<(String, f32)> {
        let said = self.hud.said_at().filter(|(t, _)| *t != Toast::Achievement).map(|(t, at)| (t.text().to_uppercase(), at));
        self.ratio_note.iter().cloned().chain(said).max_by_key(|(_, at)| *at).and_then(|(t, at)| {
            Self::tab_down(self.now().saturating_sub(at), RATIO_NOTE_MS).map(|d| (t, d))
        })
    }

    /// Whether the console paints toasts into the picture (also over its own menu).
    pub fn toast_in_picture(&self) -> bool {
        matches!(self.phase, Phase::Playing { .. })
            && self.screen >= 1.0
            && !self.shot_pending
            && (self.console_marks().is_some() || self.screen_menu().is_some())
    }

    pub fn console_marks(&self) -> Option<(slot_ui::ConsoleLook, Option<(String, f32)>, bool, Option<(String, f32)>)> {
        if !matches!(self.phase, Phase::Playing { .. })
            || self.screen < 1.0
            || self.in_game_menu_shown().is_some()
            || self.game_menu.is_some()
            || self.shot_pending
        {
            return None;
        }
        let unlock = self.ra_unlock_down().and_then(|d| self.ra_unlock.clone().map(|t| (t, d)));
        let off = self.cheat_icon_shown();
        let note = self.console_note();
        (unlock.is_some() || off || note.is_some() || self.state.show_fps || self.console_speed().is_some())
            .then(|| (self.console_look(), unlock, off, note))
    }

    /// Fast-forward (0 off, 1 held, 2 latched) and the rewind fill, drawn as the console's marks.
    pub fn console_speed(&self) -> Option<(u8, Option<u8>)> {
        let ff = match self.hud.ff() {
            FfState::Off => 0,
            FfState::Held => 1,
            FfState::Latched => 2,
        };
        let rw = self.hud.rewind_fill();
        (ff > 0 || rw.is_some()).then_some((ff, rw))
    }

    pub fn ra_take_dirty(&mut self) -> bool {
        std::mem::take(&mut self.ra_dirty)
    }

    pub fn set_ra_tex(&mut self, tex: (TexId, u32, u32)) {
        self.ra_tex = Some(tex);
    }

    pub fn ra_tex(&self) -> Option<(TexId, u32, u32)> {
        self.ra_tex
    }

    fn ra_input(&mut self, action: Action) {
        let Some((page, sel, detail)) = self.ra_view else {
            return;
        };
        // The cover and the black back: the booklet opens on its cover; arrows and A turn on,
        // and past the last page comes the back, then round to the cover again (Roy 22-nov).
        if self.ra_cover > 0 {
            let total: usize = {
                #[cfg(feature = "retroachievements")]
                {
                    crate::ra_page::pages(&crate::ra::STATUS.lock().unwrap().list)
                }
                #[cfg(not(feature = "retroachievements"))]
                {
                    1
                }
            };
            match (action, self.ra_cover) {
                (Action::GbaDown(Btn::B), _) => self.ra_view = None,
                (Action::QuickMenu, _) => self.ra_put_away(),
                (Action::GbaDown(Btn::Right | Btn::R1 | Btn::Down), 1) => {
                    self.ra_cover = 0;
                    self.ra_view = Some((0, 0, false));
                }
                (Action::GbaDown(Btn::Left | Btn::L1 | Btn::Up), 1) => {
                    slot_ui::book_force_back();
                    self.ra_cover = 2;
                }
                (Action::GbaDown(Btn::Right | Btn::R1 | Btn::Down), _) => {
                    slot_ui::book_force_forward();
                    self.ra_cover = 1;
                }
                (Action::GbaDown(Btn::Left | Btn::L1 | Btn::Up), _) => {
                    self.ra_cover = 0;
                    self.ra_view = Some((total.saturating_sub(1), 0, false));
                }
                _ => {}
            }
            self.ra_dirty = true;
            return;
        }
        let dir = match (action, detail) {
            // Pages one after another (Roy 19-nov): the arrows move over the grid and turn the
            // page only past its outermost card left or right; L1 / R1 a page at a time.
            (Action::GbaDown(Btn::Left), false) => 'L',
            (Action::GbaDown(Btn::Right), false) => 'R',
            (Action::GbaDown(Btn::Up), false) => 'U',
            (Action::GbaDown(Btn::Down), false) => 'D',
            (Action::GbaDown(Btn::L1), false) => '<',
            (Action::GbaDown(Btn::R1), false) => '>',
            (Action::GbaDown(Btn::Left | Btn::L1), true) => 'p',
            (Action::GbaDown(Btn::Right | Btn::R1), true) => 'n',
            (Action::GbaDown(Btn::A), false) => 'a',
            (Action::GbaDown(Btn::B), true) => 'b',
            (Action::GbaDown(Btn::B), false) => {
                self.ra_view = None;
                return;
            }
            (Action::Eject, _) => return,
            (Action::QuickMenu, _) => {
                self.ra_put_away();
                return;
            }
            _ => return,
        };
        let (cur_page, cur_sel) = (page, sel);
        let (page, sel, detail) = match dir {
            'a' => (page, sel, Self::ra_step(page, sel, 'x') != (usize::MAX, 0)),
            'b' => (page, sel, false),
            d => {
                let (p, s) = Self::ra_step(page, sel, d);
                (p, s, detail)
            }
        };
        // Past the outermost card of the first page: the cover; past the last page: the back.
        if !detail && (page, sel) == (cur_page, cur_sel) {
            let total = {
                #[cfg(feature = "retroachievements")]
                {
                    crate::ra_page::pages(&crate::ra::STATUS.lock().unwrap().list)
                }
                #[cfg(not(feature = "retroachievements"))]
                {
                    1
                }
            };
            match dir {
                'L' | '<' if page == 0 => self.ra_cover = 1,
                'R' | '>' if page + 1 >= total => self.ra_cover = 2,
                _ => {}
            }
        }
        self.ra_view = Some((page, sel, detail));
        self.ra_dirty = true;
    }

    /// MENU tap in the booklet: it goes away to the game as the manual does, and a MENU tap in
    /// the game brings it back at the same page (Roy 22-nov).
    fn ra_put_away(&mut self) {
        self.ra_last = self.ra_view.map(|v| (v, self.ra_cover));
        self.reader_drop_until = self.now() + 720;
        self.ra_view = None;
        self.tap_in_game_menu(None);
    }

    /// MENU tapped in the game after the achievements booklet was put away: back at its page.
    fn ra_back(&mut self) -> bool {
        let Some((view, cover)) = self.ra_last.take() else { return false };
        if !Self::ra_on() || Self::ra_paused() {
            return false;
        }
        self.tap_in_game_menu(Some(QuickRow::Achievements));
        self.ra_view = Some(view);
        self.ra_cover = cover;
        self.ra_dirty = true;
        self.reader_since = self.now();
        self.reader_hint_at = self.now();
        self.reader_from_menu = false;
        self.reader_drop_until = 0;
        slot_ui::book_skip_cover();
        true
    }

    /// One step on the achievements pages; 'x' only asks whether there is any.
    fn ra_step(page: usize, sel: usize, dir: char) -> (usize, usize) {
        #[cfg(feature = "retroachievements")]
        {
            let st = crate::ra::STATUS.lock().unwrap();
            if dir == 'x' {
                return if st.list.is_empty() { (usize::MAX, 0) } else { (page, sel) };
            }
            crate::ra_page::step(&st.list, page, sel, dir)
        }
        #[cfg(not(feature = "retroachievements"))]
        {
            let _ = dir;
            (page, sel)
        }
    }


    /// The manual is being looked for or fetched: Instructions shows a spinner.
    /// The game's cheats are being fetched (a spinner on Cheats while it has none).
    pub fn set_cheats_busy(&mut self, busy: bool) {
        self.cheats_busy = busy;
    }

    /// Looks again for the cheat file of the game in the slot while the list is empty.
    pub fn reload_cheats(&mut self) {
        if self.cheats.is_empty() {
            self.load_cheats();
        }
    }

    pub fn set_net_failed(&mut self, manual: bool, cheats: bool) {
        self.man_net_failed = manual;
        self.cheats_net_failed = cheats;
    }

    pub fn set_man_busy(&mut self, busy: bool) {
        self.man_busy = busy;
    }

    /// The manual's page count (0: none), as the card's note on it says.
    pub fn set_man_count(&mut self, n: usize) {
        self.man_count = n;
    }

    pub fn man_count(&self) -> usize {
        self.man_count
    }

    pub fn set_man_whole(&mut self, whole: bool) {
        self.man_whole = whole;
    }

    /// The manual can be opened: its page count is known and all its pages are on the card.
    pub fn man_ready_now(&self) -> bool {
        self.man_ready()
    }

    fn man_ready(&self) -> bool {
        self.man_count > 0 && self.man_whole
    }

    /// The manual a different game brought: nothing of the last one stays.
    pub fn man_reset(&mut self) {
        self.man_count = 0;
        self.man_whole = false;
        self.reader = None;
        self.reader_away = None;
        self.man_pages.clear();
        self.man_failed.clear();
    }

    /// Spreads in the manual: a page of the booklet each. The cover is not one (the booklet has
    /// its own); SNES pages stand two to a spread.
    pub fn man_spreads(&self) -> usize {
        // SNES (Roy 21-nov): the first scan is the cover, the last the back, both on their own
        if self.manual_platform() == Platform::Snes { self.man_count.saturating_sub(2).div_ceil(2) } else { self.man_count.saturating_sub(2) }
    }

    /// The manual's pages (counted from the cover as 0) a spread shows.
    fn man_pages_of(&self, spread: usize) -> Vec<usize> {
        if self.manual_platform() == Platform::Snes {
            [1 + 2 * spread, 2 + 2 * spread].into_iter().filter(|p| *p + 1 < self.man_count).collect()
        } else {
            // (the first page is the cover's inside, Roy 22-nov: the booklet opens on page 2)
            vec![2 + spread]
        }
    }

    /// Pages the open spread and the next one still need, the open one first.
    pub fn man_wanted(&self) -> Vec<usize> {
        let Some(r) = self.reader else { return Vec::new() };
        let s = r.saturating_sub(1);
        let missing = |p: &usize| !self.man_failed.contains(p) && !self.man_pages.iter().any(|m| m.0 == *p);
        let snes = self.manual_platform() == Platform::Snes;
        let back = self.man_back_page();
        let mut out = Vec::new();
        // The page open first (Roy 21-nov: pages stayed away while the back came), then the
        // ones ahead, then the cover and the back.
        if snes && r == 0 {
            out.push(0);
        }
        // the cover's inside, as it turns
        if !snes && r <= 1 {
            out.push(1);
        }
        if r > 0 && r > self.man_spreads() {
            out.extend(back);
        }
        for spread in [s, s + 1, s + 2] {
            if spread >= self.man_spreads() {
                break;
            }
            out.extend(self.man_pages_of(spread));
        }
        if snes {
            out.push(0);
            // (the back too, from the cover on: turned round to before it had come, the leaf
            // went blank and the scan faded in after, Roy 5-dec)
            out.extend(back);
        }
        // The spread before the open one, last of all, so turning back finds its pages ready
        // as turning on does (Roy 26-nov: back was slower than forward).
        if s >= 1 {
            out.extend(self.man_pages_of(s - 1));
        }
        // The backs of the leaves near the open one: a leaf's back is a page far off in the
        // manual (Roy 7-dec: past a few pages the back stayed empty when turning back).
        if !snes {
            for spread in [Some(s), s.checked_sub(1), Some(s + 1)].into_iter().flatten() {
                if spread < self.man_spreads() {
                    out.extend(self.man_pages_of(spread).into_iter().map(|p| self.man_leaf_back(p)));
                }
            }
        }
        // The booklet's back is wanted once the last pages are near.
        if r + 2 >= self.reader_pages() {
            out.extend(back);
        }
        let mut seen = Vec::new();
        out.retain(|p| missing(p) && !seen.contains(p) && {
            seen.push(*p);
            true
        });
        out
    }

    /// Pages worth keeping a texture for: the spread open, its neighbours.
    pub fn man_keep(&self) -> Vec<usize> {
        let Some(s) = self.reader.map(|r| r.saturating_sub(1)) else { return Vec::new() };
        let mut out: Vec<usize> = self.man_back_page().into_iter().collect();
        if self.manual_platform() == Platform::Snes {
            out.push(0);
        } else if s <= 1 {
            out.push(1);
        }
        for spread in [s.saturating_sub(1), s, s + 1, s + 2] {
            out.extend(self.man_pages_of(spread));
        }
        if self.manual_platform() != Platform::Snes {
            for spread in [s.saturating_sub(1), s, s + 1, s + 2] {
                if spread < self.man_spreads() {
                    out.extend(self.man_pages_of(spread).into_iter().map(|p| self.man_leaf_back(p)));
                }
            }
        }
        out
    }

    pub fn man_has(&self, page: usize) -> Option<(TexId, u32, u32)> {
        self.man_pages.iter().find(|m| m.0 == page).map(|m| m.1)
    }

    pub fn man_land(&mut self, page: usize, tex: (TexId, u32, u32)) {
        let now = self.now();
        self.man_pages.retain(|m| m.0 != page);
        self.man_pages.push((page, tex, now));
    }

    pub fn man_set_holes(&mut self, page: usize, shift: Option<(f32, f32)>) {
        self.man_holes.retain(|m| m.0 != page);
        if let Some(s) = shift {
            self.man_holes.push((page, s));
        }
    }

    pub fn man_drop(&mut self, page: usize) {
        self.man_pages.retain(|m| m.0 != page);
    }

    pub fn man_fail(&mut self, page: usize) {
        if !self.man_failed.contains(&page) {
            self.man_failed.push(page);
        }
    }

    pub fn man_set_faces(&mut self, faces: slot_ui::ManualFaces) {
        self.man_faces = Some(faces);
    }

    pub fn man_faces_wanted(&self) -> bool {
        self.man_faces.is_none()
    }


    /// A on Instructions: the booklet comes in on its cover.
    fn open_reader(&mut self) {
        self.man_failed.clear();
        self.reader = Some(0);
        self.reader_since = self.now();
        self.reader_hint_at = self.now();
        self.reader_from_menu = true;
        self.reader_away = None;
    }

    /// Clear Cache: asked for here, done by the front end (which owns the workers).
    fn clear_cache(&mut self) {
        self.cache_clear = true;
        self.man_reset();
        self.show_toast(Toast::CacheCleared);
    }

    /// The front end takes the ask to empty the booklet cache.
    pub fn take_cache_clear(&mut self) -> bool {
        std::mem::take(&mut self.cache_clear)
    }

    /// The booklet put away is still on its way off the screen.
    pub fn booklet_leaving(&self) -> bool {
        self.now() < self.reader_drop_until
    }

    /// The console menu behind a booklet fades with it: out as the booklet is put away, in as it
    /// comes back from the game; every other opening and closing is at once.
    pub fn menu_fades(&self) -> bool {
        self.booklet_leaving() || ((self.reader.is_some() || self.ra_view.is_some()) && !self.reader_from_menu) || self.snes_reader_open()
    }

    /// The SNES booklet slides over the screen and leaves the picture beside it open: the
    /// console menu left behind it, blurred, read as a light glow beside the spine (Roy 28-nov).
    /// It fades out as the booklet opens.
    fn snes_reader_open(&self) -> bool {
        self.reader.is_some() && self.manual_platform() == Platform::Snes
    }

    pub fn reader_open(&self) -> bool {
        self.reader.is_some()
    }

    /// The reader's pages: the cover, then the manual's spreads.
    /// The cover and the manual's spreads. The last scan of a handheld's manual is the booklet's
    /// back: it is no page, but the back of the last leaf (Roy 21-nov).
    fn reader_pages(&self) -> usize {
        if self.manual_platform() == Platform::Snes { 1 + self.man_spreads() + usize::from(self.man_back_page().is_some()) } else { self.man_spreads().max(1) }
    }

    /// The pdf page that is the booklet's back, where there is one.
    /// The scan on the back of a leaf whose front is scan `p` (Roy 27-nov): every 4th page, so
    /// page 1 has page 4 behind it, counting on round to the first pages at the end; the cover's
    /// inside (scan 1) and the SNES's two-page spreads keep their own.
    fn man_leaf_back(&self, p: usize) -> usize {
        // (not the cover nor the back page: they are no leaf's back, Roy 7-dec)
        let n = self.man_spreads() - usize::from(self.man_back_page().is_some() && self.man_spreads() > 0);
        if self.manual_platform() == Platform::Snes || p < 2 || n < 4 || p - 2 >= n {
            return p;
        }
        2 + (p - 2 + 3) % n
    }

    pub(crate) fn man_back_page(&self) -> Option<usize> {
        let least = if self.manual_platform() == Platform::Snes { 3 } else { 2 };
        (self.man_count > least).then(|| self.man_count - 1)
    }

    fn reader_input(&mut self, action: Action) {
        let before = self.reader;
        // The legend comes up with the booklet, and again on Y only (Roy 22-nov).
        if matches!(action, Action::GbaDown(Btn::Y)) {
            self.reader_hint_at = self.now();
        }
        self.reader_turn_input(action);
        // A page that could not be had is tried again each time it is turned to.
        if self.reader != before {
            if let Some(r) = self.reader {
                let mut again: Vec<usize> = self.man_pages_of(r.saturating_sub(1));
                again.push(0);
                again.extend(self.man_back_page());
                self.man_failed.retain(|p| !again.contains(p));
            }
        }
    }

    fn reader_turn_input(&mut self, action: Action) {
        let Some(page) = self.reader else { return };
        let last = self.reader_pages() - 1;
        match action {
            // The last page turns over to the cover: its back is the booklet's back.
            Action::GbaDown(Btn::Right | Btn::Down | Btn::R1) if page == last && (self.man_back_page().is_some() || self.manual_platform() == Platform::Snes) => {
                self.reader_wrap_at = self.now();
                self.reader_wrap_rev = false;
                slot_ui::book_force_forward();
                self.reader = Some(0);
            }
            Action::GbaDown(Btn::Right | Btn::Down | Btn::R1) if page < last => self.reader = Some(page + 1),
            Action::GbaDown(Btn::Left | Btn::Up | Btn::L1) if page > 0 => self.reader = Some(page - 1),
            // Back from the cover goes round to the back: the same turn as the one from the back
            // to the cover, run the other way (Roy 22-nov). B and the arrows alike.
            Action::GbaDown(Btn::Left | Btn::Up | Btn::L1) => {
                if self.man_back_page().is_some() || self.manual_platform() == Platform::Snes {
                    self.reader_wrap_at = self.now();
                    self.reader_wrap_rev = true;
                }
                slot_ui::book_force_back();
                self.reader = Some(last);
            }
            // B closes the booklet: the menu is back (Roy 22-nov). A and MENU hold do nothing.
            Action::GbaDown(Btn::B) => self.reader = None,
            // MENU tapped: back to the game, the booklet put away at this page; MENU tapped in
            // the game brings it back there.
            Action::QuickMenu => {
                self.reader_away = Some(page);
                self.reader_drop_until = self.now() + 720;
                self.reader = None;
                self.tap_in_game_menu(None);
            }
            _ => {}
        }
    }

    /// MENU tapped in the game after the booklet was put away: it comes back at its page.
    fn reader_back(&mut self) -> bool {
        let Some(page) = self.reader_away.take() else { return false };
        if self.man_count == 0 {
            return false;
        }
        self.tap_in_game_menu(Some(QuickRow::Instructions));
        self.reader = Some(page.min(self.reader_pages() - 1));
        self.reader_since = self.now();
        self.reader_hint_at = self.now();
        self.reader_from_menu = false;
        self.reader_drop_until = 0;
        slot_ui::book_skip_cover();
        true
    }

    /// The booklet's scan blur over the game while it is read.
    fn reader_blur(&self) -> f32 {
        let now = self.now();
        let since = now.saturating_sub(self.reader_since) as f32;
        if !self.reader_from_menu {
            // Back from the game: the screen goes soft at once and stays soft for as long as
            // the booklet is up (the booklet itself comes in from soft to sharp).
            let t = (since / 200.0).clamp(0.0, 1.0);
            return t * t * (3.0 - 2.0 * t);
        }
        // From the menu: the focus moves to the booklet as it comes in, and stays there.
        let t = ((since - 220.0) / 300.0).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    /// Sim only (SLOT_SIM_ZOOM=0.5): the reader drawn smaller and moved right, so a leaf that
    /// opens out past the screen's left edge can be watched whole.
    fn sim_zoom(draws: &mut [Draw]) {
        static Z: std::sync::OnceLock<Option<f32>> = std::sync::OnceLock::new();
        let Some(k) = *Z.get_or_init(|| std::env::var("SLOT_SIM_ZOOM").ok().and_then(|v| v.parse().ok())) else { return };
        let (ox, oy) = (640.0 - 626.0 * k - 8.0, 240.0 * (1.0 - k));
        for d in draws.iter_mut() {
            match d {
                Draw::Rect { x, y, w, h, .. }
                | Draw::Tex { x, y, w, h, .. }
                | Draw::Part { x, y, w, h, .. }
                | Draw::Turned { x, y, w, h, .. }
                | Draw::Tint { x, y, w, h, .. }
                | Draw::Shade { x, y, w, h, .. }
                | Draw::Light { x, y, w, h, .. } => {
                    *x = ox + *x * k;
                    *y = oy + *y * k;
                    *w *= k;
                    *h *= k;
                }
                Draw::Slice { x, y, w, h, slant, .. } => {
                    *x = ox + *x * k;
                    *y = oy + *y * k;
                    *w *= k;
                    *h *= k;
                    slant[0] *= k;
                    slant[1] *= k;
                }
                Draw::Tilt { x, y, .. } => {
                    *x = ox + *x * k;
                    *y = oy + *y * k;
                }
                _ => {}
            }
        }
    }

    fn draw_reader(&self, page: usize, out: &mut Vec<Draw>) {
        slot_ui::set_manual_spreads(self.man_spreads());
        slot_ui::set_reader_flat(self.manual_platform() == Platform::Snes, self.reader_wrap_at > 0 && self.now() < self.reader_wrap_at + 800);
        slot_ui::set_reader_wrap_rev(self.reader_wrap_rev);
        // The leaf that turned from the last page shows the booklet's back.
        let back = self.man_back_page().filter(|_| self.now() < self.reader_wrap_at + 800 && self.reader_wrap_at > 0);
        // Otherwise the turning leaf's back is the next page, mirrored (Roy 21-nov), as its
        // print shows through; not off the cover, whose inside is blank.
        let (seen, hi) = self.reader_turn.get();
        let hi = if seen != page { page.max(seen) } else { hi };
        self.reader_turn.set((page, hi));
        // (Roy 21-nov, later: the leaf's back carries the leaf's own page, the same as its front)
        // (and the cover's inside carries the first page, Roy 22-nov: not a white inside)
        let next = (hi >= 1 && self.manual_platform() != Platform::Snes).then(|| self.man_leaf_back(hi));
        slot_ui::set_leaf_back(back.or(next).and_then(|b| self.man_pages.iter().find(|m| m.0 == b)).map(|m| m.1 .0));
        slot_ui::set_reader(true);
        // The PlayStation's manual is square: the Game Boy's booklet, less wide (Roy 28-nov).
        let square = self.manual_platform() == Platform::Psx
            || self.seated_cart().zip(self.root.as_deref()).is_some_and(|(c, r)| slot_labels::booklet_square(r, c));
        slot_ui::set_book_inset(if square { slot_ui::SQUARE_INSET } else { 0.0 });
        let snes = self.manual_platform() == Platform::Snes;
        // Two staples on the SNES and the PlayStation booklets (Roy 28-nov).
        slot_ui::set_staples(if snes || self.manual_platform() == Platform::Psx { 2 } else { 1 });
        // The staples show on the cover and the middle page only, and on the SNES back (Roy 5-dec).
        let middle = if snes { (self.man_count.saturating_sub(2) / 2).saturating_sub(1) / 2 + 1 } else { (self.man_count / 2).saturating_sub(1).max(1) };
        slot_ui::set_staples_on(page == 0 || page == middle || (snes && page > self.man_spreads()));
        slot_ui::set_staples_outside(page == 0 && !snes);
        // (in the scan's own holes, not the SNES's: Roy 5-dec)
        let open = if page >= 1 && !snes { self.man_pages_of(page - 1).first().copied() } else { None };
        let (dx, dy) = open.and_then(|p| self.man_holes.iter().find(|m| m.0 == p)).map_or((0.0, 0.0), |m| m.1);
        slot_ui::set_staple_shift(dx, dy);
        // SNES: the cover and the back are the real scans, one page wide (Roy 21-nov).
        // (never the label cover: the scan's page stands there, plain until it has come)
        let got = |p: usize| self.man_pages.iter().find(|m| m.0 == p).map(|m| (m.1, ((self.now().saturating_sub(m.2)) as f32 / 320.0).min(1.0)));
        let narrow = if !snes || self.man_count == 0 {
            None
        } else if page == 0 {
            Some((got(0), false))
        } else if page > self.man_spreads() {
            self.man_back_page().map(|b| (got(b), true))
        } else {
            None
        };
        slot_ui::set_reader_narrow(narrow.map_or(0, |(_, back)| if back { 2 } else { 1 }));
        if let Some((scan, back)) = narrow {
            slot_ui::BookPage {
                canvas: self.canvas(),
                ink: self.book_ink(),
                chapter: None,
                head: slot_ui::BookHead::None,
                over_game: true,
                now: self.now(),
                key: 0xb00b_fff0 + usize::from(back),
                depth: if back { page } else { 0 },
                tabbed: false,
                sheet: page,
            }
            .reader_narrow(out, scan.map(|s| s.0), scan.map_or(0.0, |s| s.1), back);
        } else if page == 0 {
            slot_ui::BookPage {
                canvas: self.canvas(),
                ink: self.book_ink(),
                chapter: None,
                head: slot_ui::BookHead::None,
                over_game: true,
                now: self.now(),
                key: 0xb00b_ffff,
                depth: 0,
                tabbed: false,
                sheet: 0,
            }
            .reader_cover(out);
        } else {
            let spread = page - 1;
            let sides: Vec<slot_ui::ManualSide> = self
                .man_pages_of(spread)
                .into_iter()
                .map(|p| {
                    let got = self.man_pages.iter().find(|m| m.0 == p);
                    slot_ui::ManualSide { tex: got.map(|m| m.1), since: got.map_or(0, |m| m.2), failed: self.man_failed.contains(&p) }
                })
                .collect();
            // What shows through from the other side of each leaf (Roy 21-nov: subtle).
            let two = self.manual_platform() == Platform::Snes;
            let through: Vec<Option<(slot_ui::TexId, u32, u32)>> = self
                .man_pages_of(spread)
                .into_iter()
                .enumerate()
                .map(|(i, p)| {
                    // (the cover's and the back's insides are blank: nothing of theirs shows)
                    let q = if two && i == 0 { p.checked_sub(1).filter(|q| *q > 0) } else { Some(self.man_leaf_back(p)).filter(|q| Some(*q) != self.man_back_page()) };
                    q.and_then(|q| self.man_pages.iter().find(|m| m.0 == q)).map(|m| m.1)
                })
                .collect();
            slot_ui::ManualPage { spread, through: &through, two, sides: &sides, faces: self.man_faces.as_ref(), canvas: self.canvas(), ink: self.book_ink(), now: self.now() }.draw(out);
        }
        slot_ui::set_reader(false);
        slot_ui::set_book_inset(0.0);
        slot_ui::set_staples(1);
        slot_ui::set_staples_on(true);
        slot_ui::set_staples_outside(false);
        slot_ui::set_staple_shift(0.0, 0.0);
        slot_ui::set_reader_narrow(0);
        self.draw_reader_legend(out);
    }

    /// A dim black strip along the foot with what the keys do; it fades in as the booklet
    /// comes up (or a key is pressed) and out again after a few seconds.
    /// The achievements booklet: its cover, the pages on white paper, the black back; turned
    /// like the instructions reader (the same leaf), no thumb tabs, plain page numbers.
    fn draw_ra_booklet(&self, out: &mut Vec<Draw>) {
        slot_ui::set_reader_flat(false, false);
        slot_ui::set_reader_wrap_rev(false);
        slot_ui::set_reader_narrow(0);
        slot_ui::set_reader(true);
        let (page, sel, detail) = self.ra_view.unwrap_or((0, 0, false));
        // The leaf that turns from the last page has the booklet's black back on its reverse.
        #[cfg(feature = "retroachievements")]
        let total = crate::ra_page::pages(&crate::ra::STATUS.lock().unwrap().list);
        #[cfg(not(feature = "retroachievements"))]
        let total = 1;
        let last = self.ra_cover == 2 || (self.ra_cover == 0 && page + 1 >= total);
        slot_ui::set_leaf_back(if last { slot_ui::ra_back_tex() } else { None });
        let back = self.ra_cover == 2;
        let mk = |key: usize, depth: usize, sheet: usize| slot_ui::BookPage {
            canvas: self.canvas(),
            ink: self.book_ink(),
            chapter: None,
            head: slot_ui::BookHead::Row(slot_ui::BookRow::Achievements),
            over_game: true,
            now: self.now(),
            key,
            depth,
            tabbed: false,
            sheet,
        };
        if self.ra_cover > 0 {
            let book = mk(if back { 0x9ffe } else { 0x9fff }, if back { 1000 } else { 0 }, 0);
            if back {
                book.reader_ra_back(out);
            } else {
                book.reader_ra_cover(out);
            }
        } else if let Some((tex, w, h)) = self.ra_tex {
            let book = mk(0xa000 + page * 64 + if detail { sel + 1 } else { 0 }, page * 2 + 1 + usize::from(detail), page);
            slot_ui::book_no_wear(true);
            let cx = book.begin(out);
            slot_ui::book_no_wear(false);
            if let Some(f) = &self.quick_menu_faces {
                let (back, on) = if detail { ('p', 'n') } else { ('<', '>') };
                let can = |d| Self::ra_step(page, sel, d) != (page, sel);
                slot_ui::book_page_marks(f.carets[0], f.carets[1], can(back), can(on));
            }
            let x = self.canvas().centred(w as f32);
            let cut = slot_ui::BookPage::LEGEND_TOP - 4.0;
            let v = cut / h as f32;
            out.push(Draw::Part { x, y: 0.0, w: w as f32, h: cut, tex, alpha: 1.0, uv: [0.0, 0.0, 1.0, v] });
            book.finish(out, cx, None, &[]);
            out.push(Draw::Part { x, y: cut, w: w as f32, h: h as f32 - cut, tex, alpha: 1.0, uv: [0.0, v, 1.0, 1.0 - v] });
        }
        self.draw_reader_legend(out);
    }

    fn draw_reader_legend(&self, out: &mut Vec<Draw>) {
        let Some(faces) = self.man_faces.as_ref().filter(|f| !f.legend.is_empty()) else { return };
        let t = self.now().saturating_sub(self.reader_hint_at) as f32;
        let a = (t / 250.0).min(1.0) * (1.0 - ((t - 2800.0) / 400.0).clamp(0.0, 1.0));
        if a <= 0.0 {
            return;
        }
        out.push(Draw::Rect { x: 0.0, y: 408.0, w: 640.0, h: 72.0, colour: [0.0, 0.0, 0.0, 0.62 * a] });
        for (tex, w, x) in slot_ui::centred_hints(self.canvas(), &faces.legend, 28.0) {
            out.push(Draw::Tex { x, y: 431.0, w: w as f32, h: slot_ui::HINT_H as f32, tex, alpha: a });
        }
    }

    pub fn cheat_page_open(&self) -> bool {
        self.cheat_page.is_some()
    }

    fn open_cheats(&mut self) {
        self.load_cheats();
        // No cheats for this game (yet): shake no, like States with nothing saved (Roy).
        if self.cheats.is_empty() {
            if self.cheats_net_failed && !self.cheats_busy {
                return self.hud.toast(Toast::ConnectionFailed, self.now());
            }
            return self.refuse();
        }
        self.cheat_page = Some((0, 0));
    }

    fn cheats_changed(&mut self) {
        if let Some((platform, stem)) = self.cheats_for.clone() {
            if let Some(root) = self.root() {
                crate::cheats::save(root, platform, &stem, &self.cheats);
            }
        }
        self.cheats_pending = Some(crate::cheats::codes(&self.cheats));
    }

    fn cheat_page_input(&mut self, action: Action) {
        let Some((sel, first)) = self.cheat_page else {
            return;
        };
        let n = self.cheats.len();
        match action {
            Action::GbaDown(Btn::Up) if n > 0 => {
                let sel = if sel == 0 { n - 1 } else { sel - 1 };
                self.cheat_page = Some((sel, slot_ui::first_shown(sel, n, first)));
            }
            Action::GbaDown(Btn::Down) if n > 0 => {
                let sel = if sel + 1 >= n { 0 } else { sel + 1 };
                self.cheat_page = Some((sel, slot_ui::first_shown(sel, n, first)));
            }
            Action::GbaDown(Btn::A | Btn::Left | Btn::Right) if sel < n => {
                self.cheats[sel].on = !self.cheats[sel].on;
                self.cheats_changed();
            }
            Action::GbaDown(Btn::Y) if self.cheats.iter().any(|c| c.on) => {
                for c in &mut self.cheats {
                    c.on = false;
                }
                self.cheats_changed();
            }
            Action::GbaDown(Btn::B) => self.cheat_page = None,
            Action::QuickMenu => {
                self.cheat_page = None;
                self.tap_in_game_menu(None);
            }
            _ => {}
        }
    }

    /// The in-game Screen page is up: the console's own menu, painted into the game's frame.
    pub fn screen_menu_on(&self) -> bool {
        if matches!(self.phase, Phase::GameSettings { .. }) {
            return self.in_game_menu.is_some();
        }
        matches!(self.phase, Phase::Playing { .. })
            && self.screen >= 1.0
            && self.in_game_menu_shown().is_some_and(Self::console_page)
    }

    /// The in-game Screen and Gameplay pages are the console's own menu, painted into the game.
    fn console_page(row: QuickRow) -> bool {
        row.page() == QuickRow::PLAY.as_slice()
            || row.page() == QuickRow::PLAY_SCREEN.as_slice()
            || row.page() == QuickRow::GAME.as_slice()
    }

    /// The picture behind the console menu goes dark, but not behind a booklet: there the focus
    /// blur alone shows what is behind (Roy 26-nov).
    fn menu_dim(&self) -> u8 {
        if self.reader.is_some() || self.ra_view.is_some() { (45.0 * (1.0 - self.reader_blur())) as u8 } else { 45 }
    }

    /// The lines and look of that menu.
    pub fn screen_menu(&self) -> Option<slot_ui::ConsoleMenu> {
        if !self.screen_menu_on() || self.snes_reader_open() {
            return None;
        }
        let row = self.in_game_menu_shown()?;
        if let (Some((sel, _)), true) = (self.cheat_page, self.screen_menu_on()) {
            let rows = self
                .cheats
                .iter()
                .map(|c| slot_ui::MenuRow { label: c.name.clone(), value: if c.on { "ON" } else { "OFF" }.to_string(), choice: false, dim: false, busy: false, book: false })
                .collect();
            let look = match self.playing_platform() {
                Platform::Gb => slot_ui::ConsoleLook::Gb,
                Platform::Gbc => slot_ui::ConsoleLook::Gbc,
                Platform::Gba => slot_ui::ConsoleLook::Gba,
                Platform::Nes => slot_ui::ConsoleLook::Nes,
                Platform::Snes => slot_ui::ConsoleLook::Snes,
            Platform::Psx => slot_ui::ConsoleLook::Psx,
            };
            return Some(slot_ui::ConsoleMenu { look, rows, sel, tab: slot_ui::TAB_CHEATS, head: "", centred: true, now: self.now() as u64, dim: self.menu_dim(), big: None, ach: None });
        }
        if let Some((sel, detail, todo)) = self.ach_page {
            let (entries, sum) = self.ach_entries();
            let shown: Vec<usize> = (0..entries.len()).filter(|i| !todo || !entries[*i].got).collect();
            let sel = sel.min(shown.len().saturating_sub(1));
            let ach = slot_ui::AchMenu { entries, sum, shown, sel, detail, todo };
            return Some(slot_ui::ConsoleMenu { look: self.console_look(), rows: vec![], sel: 0, tab: "", head: "", centred: true, now: self.now() as u64, dim: self.menu_dim(), big: None, ach: Some(ach) });
        }
        let hidden = self.in_game_hidden();
        let shown = row.shown(&hidden);
        let sel = shown.iter().position(|r| *r == row)?;
        let rows = shown
            .iter()
            .map(|r| {
                let stood = self.playing_row(*r);
                let value = self.quick_value(*r);
                let (text, choice) = match (stood, value) {
                    // The Game Boy palettes: off, or the one chosen.
                    (QuickRow::Palette | QuickRow::GbPalettes, _) => (
                        if self.state.gb_palettes { self.state.gb_palette.label().to_string() } else { "Off".to_string() },
                        true,
                    ),
                    (_, Some(v)) => (v.text().to_string(), v.switch().is_none()),
                    _ => (String::new(), false),
                };
                // The main menu's rows that have nothing to open say so and are drawn faded,
                // as before: no saves, no cheats, no manual, achievements off or waiting.
                let (label, dim) = match stood {
                    QuickRow::States if self.link_active() || self.entries().is_empty() => ("No Save States", true),
                    QuickRow::Cheats if self.cheats.is_empty() => ("No Cheats", true),
                    QuickRow::Instructions if !self.man_ready() => ("No Game Manual", true),
                    QuickRow::Achievements if Self::ra_paused() || !Self::ra_on() => ("Achievements", true),
                    other => (other.label(), false),
                };
                let busy = match stood {
                    QuickRow::Cheats => self.cheats.is_empty() && self.cheats_busy,
                    QuickRow::Instructions => !self.man_ready() && self.man_busy,
                    QuickRow::Achievements => self.ach_loading(),
                    _ => false,
                };
                let (label, dim, busy) = if busy { (stood.label(), true, true) } else { (label, dim, busy) };
                let book = stood == QuickRow::Instructions && !label.starts_with("No ");
                slot_ui::MenuRow { label: label.to_string(), value: text.to_uppercase(), choice, dim, busy, book }
            })
            .collect();
        let look = match self.playing_platform() {
            Platform::Gb => slot_ui::ConsoleLook::Gb,
            Platform::Gbc => slot_ui::ConsoleLook::Gbc,
            Platform::Gba => slot_ui::ConsoleLook::Gba,
            Platform::Nes => slot_ui::ConsoleLook::Nes,
            Platform::Snes => slot_ui::ConsoleLook::Snes,
            Platform::Psx => slot_ui::ConsoleLook::Psx,
        };
        let tab = if row.page() == QuickRow::PLAY.as_slice() {
            slot_ui::TAB_RESUME
        } else {
            slot_ui::TAB_CLOSE
        };
        let head = if row.page() == QuickRow::PLAY.as_slice() { "PAUSED" } else { "" };
        // Game Settings from the main menu: the console's name on top between L1 and R1, which go round them.
        let (head, tab) = match self.phase {
            Phase::GameSettings { .. } if row.page() == QuickRow::GAME.as_slice() => ("GAMEPLAY  ALL CONSOLES", tab),
            Phase::GameSettings { console } => (
                match console {
                    Platform::Gb => "L1 < GAME BOY > R1",
                    Platform::Gbc => "L1 < GAME BOY COLOR > R1",
                    Platform::Gba => "L1 < GAME BOY ADVANCE > R1",
                    Platform::Nes => "L1 < NES > R1",
                    Platform::Snes => "L1 < SUPER NINTENDO > R1",
                    Platform::Psx => "L1 < PLAYSTATION > R1",
                },
                if row.page() == QuickRow::PLAY.as_slice() { "A SELECT   B CLOSE" } else { tab },
            ),
            _ => (head, tab),
        };
        // The big Achievements button on top of the main page (Roy 27-nov).
        let big = (row.page() == QuickRow::PLAY.as_slice() && shown.first() == Some(&QuickRow::Achievements)).then(|| self.ach_entries().1);
        Some(slot_ui::ConsoleMenu { look, rows, sel, tab, head, centred: true, now: self.now() as u64, dim: self.menu_dim(), big, ach: None })
    }

    fn console_look(&self) -> slot_ui::ConsoleLook {
        match self.playing_platform() {
            Platform::Gb => slot_ui::ConsoleLook::Gb,
            Platform::Gbc => slot_ui::ConsoleLook::Gbc,
            Platform::Gba => slot_ui::ConsoleLook::Gba,
            Platform::Nes => slot_ui::ConsoleLook::Nes,
            Platform::Snes => slot_ui::ConsoleLook::Snes,
            Platform::Psx => slot_ui::ConsoleLook::Psx,
        }
    }

    /// The game's achievements for the console window, with their badges made small, and the
    /// progress over them. Made again only when the list, the unlocks or the badges change.
    fn ach_entries(&self) -> (std::sync::Arc<Vec<slot_ui::AchEntry>>, slot_ui::AchSum) {
        #[cfg(feature = "retroachievements")]
        {
            let st = crate::ra::STATUS.lock().unwrap();
            let list = &st.list;
            let sum = slot_ui::AchSum {
                got: list.iter().filter(|a| a.unlocked).count() as u32,
                total: list.len() as u32,
                points: list.iter().filter(|a| a.unlocked).map(|a| a.points).sum(),
                points_total: list.iter().map(|a| a.points).sum(),
                beaten: st.info.as_ref().is_some_and(|i| i.beaten_time > 0),
            };
            let badges = crate::ra_page::BADGES.lock().ok();
            let nb = badges.as_ref().and_then(|b| b.as_ref().map(|b| b.len())).unwrap_or(0);
            let key = (list.len(), sum.got, nb, list.iter().map(|a| a.progress_pct as u32).sum::<u32>());
            if let Some((k, e)) = self.ach_cache.borrow().as_ref() {
                if *k == key {
                    return (e.clone(), sum);
                }
            }
            let offset = i64::from(self.state.utc_offset_min) * 60;
            let entries: Vec<slot_ui::AchEntry> = list
                .iter()
                .map(|a| {
                    let name = if a.unlocked { a.badge.clone() } else { format!("{}_lock", a.badge) };
                    let px = badges.as_ref().and_then(|b| b.as_ref()?.get(&name).or_else(|| b.as_ref()?.get(&a.badge)).cloned());
                    let small = |n: usize| px.as_deref().map(|p| shrink_rgba(p, n)).unwrap_or_default();
                    let date = if a.unlocked && a.unlock_time > 0 {
                        let (_, m, d) = slot_store::civil_from_days((a.unlock_time + offset).div_euclid(86400));
                        let month = ["JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC"][((m - 1).clamp(0, 11)) as usize];
                        format!("{d} {month}")
                    } else {
                        String::new()
                    };
                    slot_ui::AchEntry { title: a.title.clone(), description: a.description.clone(), points: a.points, got: a.unlocked, rarity: a.rarity, date, badge16: small(16), badge32: small(32), progress: a.progress.clone(), progress_pct: a.progress_pct }
                })
                .collect();
            let entries = std::sync::Arc::new(entries);
            *self.ach_cache.borrow_mut() = Some((key, entries.clone()));
            (entries, sum)
        }
        #[cfg(not(feature = "retroachievements"))]
        {
            (std::sync::Arc::new(Vec::new()), slot_ui::AchSum::default())
        }
    }

    /// Keys in the achievements window: up/down over the list, A one open, left/right from
    /// one to the next, Y all or only those to earn, B back.
    fn ach_input(&mut self, action: Action) {
        let Some((sel, detail, todo)) = self.ach_page else { return };
        let (entries, _) = self.ach_entries();
        let n = (0..entries.len()).filter(|i| !todo || !entries[*i].got).count();
        let next = |s: usize| if n == 0 { 0 } else if s + 1 >= n { 0 } else { s + 1 };
        let prev = |s: usize| if n == 0 { 0 } else if s == 0 { n - 1 } else { s - 1 };
        self.ach_page = match (action, detail) {
            (Action::GbaDown(Btn::Up), false) => Some((prev(sel), false, todo)),
            (Action::GbaDown(Btn::Down), false) => Some((next(sel), false, todo)),
            (Action::GbaDown(Btn::L1), false) => Some((sel.saturating_sub(4), false, todo)),
            (Action::GbaDown(Btn::R1), false) => Some(((sel + 4).min(n.saturating_sub(1)), false, todo)),
            (Action::GbaDown(Btn::A), false) if n > 0 => Some((sel, true, todo)),
            (Action::GbaDown(Btn::Y), false) => Some((0, false, !todo)),
            (Action::GbaDown(Btn::Left | Btn::Up | Btn::L1), true) => Some((prev(sel), true, todo)),
            (Action::GbaDown(Btn::Right | Btn::Down | Btn::R1), true) => Some((next(sel), true, todo)),
            (Action::GbaDown(Btn::B), true) => Some((sel, false, todo)),
            (Action::GbaDown(Btn::B), false) => None,
            (Action::QuickMenu, _) => {
                self.ach_page = None;
                return self.tap_in_game_menu(None);
            }
            _ => return,
        };
    }

    fn tap_in_game_menu(&mut self, to: Option<QuickRow>) {
        if let (None, Some(row)) = (to, self.in_game_menu) {
            self.game_menu_last = Some((row, self.man_view));
        }
        self.menu_tap = Some((self.now(), self.in_game_menu));
        self.in_game_menu = to;
    }

    fn in_game_menu_shown(&self) -> Option<QuickRow> {
        match self.menu_tap {
            Some((at, None)) if self.now().saturating_sub(at) < MENU_REVEAL_MS => None,
            _ => self.in_game_menu,
        }
    }

    fn double_tap_states(&mut self) {
        if let Some((at, before)) = self.menu_tap.take() {
            if self.now().saturating_sub(at) <= MENU_DOUBLE_TAP_MS {
                self.in_game_menu = before;
            }
        }
        match self.in_game_menu {
            Some(_) => self.open_states(),
            None => self.open_polaroids(),
        }
    }

    fn open_states(&mut self) {
        self.in_game_menu = None;
        self.open_polaroids();
        match self.phase {
            Phase::Polaroids { .. } => self.states_from_menu = true,
            _ => self.in_game_menu = Some(QuickRow::States),
        }
    }

    /// Auto Time only sets the clock while Home Wi-Fi is on; without it the
    /// clock is set by hand.
    fn auto_time_on(&self) -> bool {
        self.state.auto_time && self.state.home_wifi_enabled
    }

    fn open_quick_row(&mut self, row: QuickRow) {
        match row {
            // Auto Time keeps the clock; Date & Time only opens when it is off.
            QuickRow::DateTime if self.auto_time_on() => {}
            QuickRow::DateTime => {
                self.phase = clock_screen(
                    self.utc_secs(),
                    self.time_zone(),
                    self.state.clock_24h,
                    true,
                );
            }
            // The sliders move with the arrows only (Roy 6-dec).
            QuickRow::Brightness | QuickRow::Temperature | QuickRow::NightTemp => {}
            QuickRow::NightFrom | QuickRow::NightTo => {
                let at = if row == QuickRow::NightFrom { self.state.night_from } else { self.state.night_to };
                self.phase = Phase::SetClock {
                    picker: ClockPicker::of_minutes(at, self.state.clock_24h),
                    seed: 0,
                    from_menu: true,
                    night: Some(row),
                };
            }
            QuickRow::AddNetwork | QuickRow::SavedNetworks | QuickRow::Wps => self.wifi_page(row),
            QuickRow::Nearby0
            | QuickRow::Nearby1
            | QuickRow::Nearby2
            | QuickRow::Nearby3
            | QuickRow::Nearby4
            | QuickRow::Nearby5
            | QuickRow::Nearby6
            | QuickRow::Nearby7 => self.choose_nearby(row),
            QuickRow::OtherNetwork => {
                let now = self.now();
                self.open_list_page(ListPage::other_network(now));
            }
            QuickRow::Mine0 | QuickRow::Mine1 | QuickRow::Mine2 | QuickRow::Mine3 => {
                if let Some(ssid) = row.mine_slot().and_then(|k| self.mine.get(k)).cloned() {
                    let password = self
                        .root
                        .as_deref()
                        .map(slot_store::wifi::read)
                        .unwrap_or_default()
                        .into_iter()
                        .find(|n| n.ssid == ssid)
                        .and_then(|n| n.password);
                    self.join_now(ssid, password);
                }
            }
            QuickRow::MineHeading => {}
            QuickRow::BtMine0
            | QuickRow::BtMine1
            | QuickRow::BtMine2
            | QuickRow::BtMine3
            | QuickRow::BtOther0
            | QuickRow::BtOther1
            | QuickRow::BtOther2
            | QuickRow::BtOther3
            | QuickRow::BtOther4
            | QuickRow::BtOther5 => self.choose_bt(row),
            QuickRow::BtMineHeading | QuickRow::BtOtherHeading => {}
            QuickRow::NetForget => self.forget_joined(),
            QuickRow::NearbyHeading
            | QuickRow::NetStatus
            | QuickRow::NetSignal
            | QuickRow::NetSecurity
            | QuickRow::NetAddress => {}
            QuickRow::RomManager => self.open_rom_manager(),
            QuickRow::ConnectedTo => self.open_network_details(),
            QuickRow::TimeZone => self.open_zones(),
            QuickRow::About => self.phase = Phase::About,
            QuickRow::ClearCache => self.clear_cache(),
            // Straight to the screen; the menu fades out over it (Roy 3-dec).
            QuickRow::ScreenColors => {
                self.explain_row = row;
                self.menu_leave = Some((self.now() as u64, row));
                self.open_explained();
            }
            QuickRow::Screen if row.page() == QuickRow::MAIN.as_slice() => {
                self.explain_row = row;
                self.menu_leave = Some((self.now() as u64, row));
                self.open_explained();
            }
            QuickRow::Screenshots => self.open_shots(false),
            QuickRow::Buttons => self.phase = Phase::Buttons { page: 0 },
            QuickRow::Screen
            | QuickRow::Game
            | QuickRow::General
            | QuickRow::Network
            | QuickRow::ScreenGba
            | QuickRow::ScreenGbc
            | QuickRow::ScreenGb
            | QuickRow::ScreenNes
            | QuickRow::NightSchedule
            | QuickRow::ScreenSnes => {
                if let Some(row) = row.child() {
                    let row = row.shown(&self.hidden_rows())[0];
                    self.phase = Phase::QuickMenu { row };
                }
            }
            QuickRow::EjectSave
            | QuickRow::SgbBorder
            | QuickRow::Turbo
            | QuickRow::FpsCounter
            | QuickRow::Rewind
            | QuickRow::FastForward
            | QuickRow::GbaShader
            | QuickRow::GbShader
            | QuickRow::GbcShader
            | QuickRow::GbPalettes
            | QuickRow::Rumble
            | QuickRow::HomeWifi
            | QuickRow::Bluetooth
            | QuickRow::AutoTime
            | QuickRow::Clock24
            | QuickRow::NightShift
            | QuickRow::RaToggle
            | QuickRow::GbcBlackBorder
            | QuickRow::GbBlackBorder
            | QuickRow::GbaBlackBorder
            | QuickRow::Theme
            | QuickRow::Recents
            | QuickRow::Deck
            | QuickRow::FavoriteMark
            | QuickRow::FavoriteGold
            | QuickRow::ShowTitles
            | QuickRow::DustWear
            | QuickRow::Wallpaper
            | QuickRow::WallpaperTint
            | QuickRow::Booklet
            | QuickRow::Resume
            | QuickRow::States
            | QuickRow::Instructions
            | QuickRow::Cheats
            | QuickRow::NoStates
            | QuickRow::NoCheats
            | QuickRow::NoInstructions
            | QuickRow::Achievements
            | QuickRow::GameScreenshots
            | QuickRow::Settings
            | QuickRow::ExitGame
            | QuickRow::PlayScreen
            | QuickRow::PlayGameplay
            | QuickRow::Shader
            | QuickRow::Palette
            | QuickRow::GbBezel
            | QuickRow::GbcBezel
            | QuickRow::GbaBezel
            | QuickRow::Bezel
            | QuickRow::ScreenLight
            | QuickRow::GbcLight
            | QuickRow::ScreenColour
            | QuickRow::GbcColour
            | QuickRow::PixelTransparency
            | QuickRow::LcdGhosting
            | QuickRow::SharpPixels
            | QuickRow::BlackBorder
            | QuickRow::GbTransparency
            | QuickRow::GbcTransparency
            | QuickRow::GbaTransparency
            | QuickRow::GbGhosting
            | QuickRow::GbcGhosting
            | QuickRow::GbaGhosting
            | QuickRow::GbSharp
            | QuickRow::GbcSharp
            | QuickRow::GbaSharp
            | QuickRow::GbaShape
            | QuickRow::GbSize
            | QuickRow::GbcSize
            | QuickRow::ScreenShape
            | QuickRow::NesSharp
            | QuickRow::SnesSharp
            | QuickRow::PsxSharp
            | QuickRow::Disc
            | QuickRow::NesSize
            | QuickRow::SnesSize
            | QuickRow::PsxSize
            | QuickRow::TvSize
            | QuickRow::AutoSleep
            | QuickRow::DeepSleep
            | QuickRow::RememberPosition
            | QuickRow::ResumeGame
            | QuickRow::Vibration
            | QuickRow::BootPicture
            | QuickRow::Sleep
            | QuickRow::Restart
            | QuickRow::PowerOff
            | QuickRow::NesCable
            | QuickRow::SnesCable
            | QuickRow::PsxCable
            | QuickRow::NesColors
            | QuickRow::SnesColors
            | QuickRow::PsxColors
            | QuickRow::NesScanlines
            | QuickRow::SnesScanlines
            | QuickRow::PsxScanlines
            | QuickRow::NesMask
            | QuickRow::SnesMask
            | QuickRow::PsxMask
            | QuickRow::NesAfterglow
            | QuickRow::SnesAfterglow
            | QuickRow::PsxAfterglow
            | QuickRow::Cable
            | QuickRow::Colors
            | QuickRow::Scanlines
            | QuickRow::Mask
            | QuickRow::Afterglow => {
                // A steps a setting on, as Right does: a switch flips, a choice goes round
                // (Roy 19-nov).
                if self.quick_value(row).is_some() {
                    self.change_setting(row, true);
                }
            }
        }
    }

    fn change_setting(&mut self, row: QuickRow, right: bool) {
        let row = self.playing_row(row);
        if row == QuickRow::Disc {
            let n = self.disc_count().clamp(1, 5);
            let at = self.current_disc();
            let to = if right { (at + 1) % n } else { (at + n - 1) % n };
            if let Some(c) = self.seated_cart() {
                self.disc = (c.stem.clone(), to);
                self.disc_pending = Some(to);
            }
            return;
        }
        let now_ms = self.now();
        if row == QuickRow::SgbBorder {
            // Auto, the SGB's own that are in BIOS, slot.'s, none, and round again.
            let mut all = vec![0u8];
            if let Some(root) = &self.root {
                all.extend(
                    crate::core::sgb_borders_on_card(root, self.sgb_two())
                        .into_iter()
                        .map(|n| 10 + n),
                );
            }
            all.extend([1, 2]);
            let at = all
                .iter()
                .position(|b| *b == self.state.sgb_border)
                .unwrap_or(0);
            let n = all.len();
            self.state.sgb_border = all[if right {
                (at + 1) % n
            } else {
                (at + n - 1) % n
            }];
            self.sgb_border_changed = true;
            self.persist();
            return;
        }
        if row == QuickRow::GbcColour {
            let s = &mut self.state;
            s.gbc_colour = if right {
                (s.gbc_colour.min(2) + 1) % 3
            } else {
                (s.gbc_colour.min(2) + 2) % 3
            };
            self.gbc_colour_pending = Some(s.gbc_colour);
            self.persist();
            return;
        }
        if row == QuickRow::GbcLight {
            let s = &mut self.state;
            s.gbc_light = if right {
                (s.gbc_light.min(2) + 1) % 3
            } else {
                (s.gbc_light.min(2) + 2) % 3
            };
            self.persist();
            return;
        }
        if self.change_tv_setting(row, right) {
            self.tv_changed = true;
            self.persist();
            return;
        }
        if let QuickRow::Palette | QuickRow::GbPalettes = row {
            // Off, then each palette in turn, and round again.
            let s = &mut self.state;
            let at = if s.gb_palettes {
                s.gb_palette.index() + 1
            } else {
                0
            };
            let n = GbPalette::COUNT + 1;
            let to = if right {
                (at + 1) % n
            } else {
                (at + n - 1) % n
            };
            s.gb_palettes = to > 0;
            if to > 0 {
                s.gb_palette = GbPalette::all().nth(to - 1).unwrap_or(GbPalette::DEFAULT);
            }
            if self.palette_capable && row == QuickRow::Palette {
                self.palette_live = self.state.gb_palettes;
                self.palette_pending = Some(self.gb_palette());
            }
            self.persist();
            return;
        }
        if let QuickRow::GbaBezel | QuickRow::GbBezel | QuickRow::GbcBezel = row {
            let platform = match row {
                QuickRow::GbaBezel => Platform::Gba,
                QuickRow::GbBezel => Platform::Gb,
                _ => Platform::Gbc,
            };
            self.cycle_bezel(platform, right);
            self.persist();
            return;
        }
        if row == QuickRow::Wallpaper {
            self.cycle_wallpaper(right);
            self.persist();
            return;
        }
        if row == QuickRow::Recents {
            // On or off (Roy 2026-11-27: the memory and colour looks are gone).
            let _ = right;
            self.state.show_recents = !self.state.show_recents;
            self.restock_recents();
            self.persist();
            return;
        }
        if row == QuickRow::Deck {
            // On or off (Roy 29-nov); the Deck always has its spotlight.
            let _ = right;
            self.state.show_deck = !self.state.show_deck;
            self.state.deck_spotlight = true;
            self.restock_deck();
            self.persist();
            return;
        }
        if row == QuickRow::FavoriteGold && self.state.favorite_mark == FavoriteMark::Off {
            return;
        }
        if QuickRow::NIGHT_ROWS.contains(&row) && !self.state.night_shift {
            return;
        }
        if row == QuickRow::FavoriteGold {
            self.state.favorite_gold = !self.state.favorite_gold;
            self.persist();
            return;
        }
        if row == QuickRow::FavoriteMark {
            self.state.favorite_mark = self.state.favorite_mark.step(right);
            // Favourites off: the Favorites shelf goes too (Roy 2026-11-13).
            self.restock_favorites();
            self.persist();
            return;
        }
        if row == QuickRow::DustWear {
            self.state.dust_wear = !self.state.dust_wear;
            self.reface_all();
            self.persist();
            return;
        }
        if row == QuickRow::ShowTitles {
            // Fade, Always, Off, round either way: Fade first (Roy 2026-11-13).
            let at = match (self.state.show_titles, self.state.fade_titles) {
                (true, true) => 0,
                (true, false) => 1,
                (false, _) => 2,
            };
            let to = (at + if right { 1 } else { 2 }) % 3;
            self.state.show_titles = to != 2;
            self.state.fade_titles = to == 0;
            self.title_picked = None;
            self.persist();
            return;
        }
        if row == QuickRow::TimeZone {
            self.state.time_zone = self.time_zone().next(right).city();
            tell_libc_the_zone(self.time_zone());
            self.persist();
            return;
        }
        // No login from GRAVY Manager: nothing to switch on, the row shakes no.
        if row == QuickRow::RaToggle && !self.ra_login() {
            return self.refuse();
        }
        let gb_now = [self.picture_mode(false), self.picture_mode(true)];
        let tv_now = [self.tv_size(false), self.tv_size(true)];
        let framed = slot_gfx::framed(self.panel);
        let s = &mut self.state;
        match row {
            QuickRow::FastForward => {
                let to = ff_next(s.ff_speed, right);
                if to == s.ff_speed {
                    return;
                }
                s.ff_speed = to;
            }
            QuickRow::GbaShader => {
                let to = s.shader_gba.step(&Shader::GBA, right);
                if to == s.shader_gba {
                    return;
                }
                s.shader_gba = to;
            }
            QuickRow::GbShader => {
                let to = s.shader_gb.step(&Shader::GB, right);
                if to == s.shader_gb {
                    return;
                }
                s.shader_gb = to;
            }
            QuickRow::GbcShader => {
                let to = s.shader_gbc.step(&Shader::GBC, right);
                if to == s.shader_gbc {
                    return;
                }
                s.shader_gbc = to;
            }
            // Vibration off is off for the games too: Rumble stays off and locked.
            QuickRow::Rumble if !s.vibration => return,
            QuickRow::Rumble => s.rumble = !s.rumble,
            QuickRow::HomeWifi => {
                s.home_wifi_enabled = !s.home_wifi_enabled;
                self.wifi_on_at = now_ms;
                // Off: nothing is being joined any more, and what was heard is stale.
                if !s.home_wifi_enabled {
                    self.joining = None;
                    self.nearby.clear();
                    self.radio.fast_status(false);
                }
                self.radio.ask(RadioJob::Home(s.home_wifi_enabled));
                self.radio.ask(RadioJob::Time(s.auto_time && s.home_wifi_enabled));
            }
            QuickRow::Bluetooth => {
                s.bluetooth_enabled = !s.bluetooth_enabled;
                self.bt_devices.clear();
                self.bt_busy = None;
                self.bt_list_at = 0;
                self.bt_scan_at = 0;
                self.radio.bt(BtJob::Power(s.bluetooth_enabled));
            }
            // Without Wi-Fi there is no time to fetch: Auto Time stays off.
            QuickRow::AutoTime if !s.home_wifi_enabled => return,
            QuickRow::AutoTime => {
                s.auto_time = !s.auto_time;
                self.radio.ask(RadioJob::Time(s.auto_time));
            }
            QuickRow::Clock24 => s.clock_24h = !s.clock_24h,
            QuickRow::Brightness => {
                self.in_menu_slider = true;
                self.step_brightness(right);
                self.in_menu_slider = false;
                return;
            }
            QuickRow::NightShift => s.night_shift = !s.night_shift,
            // From and To are set with A, on the clock page (Roy 6-dec).
            QuickRow::NightFrom | QuickRow::NightTo => return,
            QuickRow::NightTemp => {
                s.night_temp = if right { up(s.night_temp, 1, BLUE_LIGHT_MAX) } else { s.night_temp.saturating_sub(1) };
                self.night_preview = Some((s.night_temp, self.now() + 1500));
            }
            QuickRow::Temperature => {
                self.in_menu_slider = true;
                self.adjust(if right { Action::BlueLightUp } else { Action::BlueLightDown });
                self.in_menu_slider = false;
                return;
            }
            QuickRow::RaToggle => s.achievements = !s.achievements,
            QuickRow::GbcBlackBorder => s.gbc_black_border = !s.gbc_black_border,
            QuickRow::GbBlackBorder => s.gb_black_border = !s.gb_black_border,
            QuickRow::GbaBlackBorder => s.gba_black_border = !s.gba_black_border,
            QuickRow::EjectSave => s.eject_save = !s.eject_save,
            QuickRow::Turbo => s.turbo = !s.turbo,
            QuickRow::FpsCounter => s.show_fps = !s.show_fps,
            QuickRow::Rewind => s.rewind = !s.rewind,

            QuickRow::Theme => s.appearance = s.appearance.step(right),
            QuickRow::WallpaperTint => s.wallpaper_tint = s.wallpaper_tint.step(right),
            QuickRow::Booklet => s.book_light = !s.book_light,
            QuickRow::Wallpaper
            | QuickRow::Recents
            | QuickRow::Deck
            | QuickRow::FavoriteMark
            | QuickRow::FavoriteGold
            | QuickRow::ShowTitles
            | QuickRow::DustWear
            | QuickRow::DateTime
            | QuickRow::TimeZone
            | QuickRow::AddNetwork
            | QuickRow::SavedNetworks
            | QuickRow::Wps
            | QuickRow::RomManager
            | QuickRow::About
            | QuickRow::TvSize
            | QuickRow::ScreenColors
            | QuickRow::SgbBorder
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
            | QuickRow::BtMineHeading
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
            | QuickRow::BtOther5
            | QuickRow::Screenshots
            | QuickRow::Screen
            | QuickRow::Game
            | QuickRow::General
            | QuickRow::Network
            | QuickRow::ConnectedTo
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
            | QuickRow::Disc
            | QuickRow::Shader
            | QuickRow::Palette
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
            | QuickRow::PowerOff
            | QuickRow::GbPalettes
            // Mapped to this system's own row above.
            | QuickRow::ScreenLight
            | QuickRow::GbcLight
            | QuickRow::ScreenColour
            | QuickRow::GbcColour
            | QuickRow::PixelTransparency
            | QuickRow::LcdGhosting
            | QuickRow::SharpPixels
            | QuickRow::BlackBorder
            | QuickRow::ScreenNes
            | QuickRow::NightSchedule
            | QuickRow::ScreenSnes
            | QuickRow::NesCable
            | QuickRow::SnesCable
            | QuickRow::PsxCable
            | QuickRow::NesColors
            | QuickRow::SnesColors
            | QuickRow::PsxColors
            | QuickRow::NesScanlines
            | QuickRow::SnesScanlines
            | QuickRow::PsxScanlines
            | QuickRow::NesMask
            | QuickRow::SnesMask
            | QuickRow::PsxMask
            | QuickRow::NesAfterglow
            | QuickRow::SnesAfterglow
            | QuickRow::PsxAfterglow
            | QuickRow::Cable
            | QuickRow::Colors
            | QuickRow::Scanlines
            | QuickRow::Mask
            | QuickRow::Afterglow => return,

            QuickRow::GbTransparency => s.pixel_transparency_gb = !s.pixel_transparency_gb,
            QuickRow::GbcTransparency => s.pixel_transparency_gbc = !s.pixel_transparency_gbc,
            QuickRow::GbaTransparency => s.pixel_transparency_gba = !s.pixel_transparency_gba,
            QuickRow::GbSharp => s.sharp_pixels_gb = !s.sharp_pixels_gb,
            QuickRow::GbcSharp => s.sharp_pixels_gbc = !s.sharp_pixels_gbc,
            QuickRow::GbaSharp => s.sharp_pixels_gba = !s.sharp_pixels_gba,
            QuickRow::GbaShape | QuickRow::ScreenShape => s.gba_shape = !s.gba_shape,
            QuickRow::GbSize | QuickRow::GbcSize => {
                let gbc = row == QuickRow::GbcSize;
                let order = [VideoMode::Stretch, VideoMode::FillHeight, VideoMode::Actual];
                let at = order.iter().position(|m| *m == gb_now[usize::from(gbc)]).unwrap_or(2);
                let to = order[if right { (at + 1) % 3 } else { (at + 2) % 3 }];
                let (full, tall) = (to == VideoMode::Stretch, to == VideoMode::FillHeight);
                if gbc {
                    s.gbc_fullscreen = full;
                    s.gbc_fill_height = tall;
                } else {
                    s.gb_fullscreen = full;
                    s.gb_fill_height = tall;
                }
            }
            QuickRow::NesSharp => s.sharp_pixels_nes = !s.sharp_pixels_nes,
            QuickRow::SnesSharp => s.sharp_pixels_snes = !s.sharp_pixels_snes,
            QuickRow::PsxSharp => s.sharp_pixels_psx = !s.sharp_pixels_psx,
            // 4:3, or on a 3:2 panel the whole screen too.
            QuickRow::PsxSize => s.tv_full_psx = framed && !s.tv_full_psx,
            QuickRow::NesSize | QuickRow::SnesSize => {
                let snes = row == QuickRow::SnesSize;
                // 4:3, 8:7, and on a 3:2 panel the whole screen too.
                let order: &[TvSize] = if framed {
                    &[TvSize::Tv, TvSize::Native, TvSize::Full]
                } else {
                    &[TvSize::Tv, TvSize::Native]
                };
                let at = order.iter().position(|v| *v == tv_now[usize::from(snes)]).unwrap_or(0);
                let n = order.len();
                let to = order[if right { (at + 1) % n } else { (at + n - 1) % n }];
                let (full, narrow) = (to == TvSize::Full, to == TvSize::Native);
                if snes {
                    s.tv_full_snes = full;
                    s.tv_8x7_snes = narrow;
                } else {
                    s.tv_full_nes = full;
                    s.tv_8x7_nes = narrow;
                }
            }
            QuickRow::GbGhosting | QuickRow::GbcGhosting | QuickRow::GbaGhosting => {
                let on = match row {
                    QuickRow::GbGhosting => &mut s.lcd_ghosting_gb,
                    QuickRow::GbcGhosting => &mut s.lcd_ghosting_gbc,
                    _ => &mut s.lcd_ghosting_gba,
                };
                *on = !*on;
                self.lcd_ghosting_pending = Some(self.lcd_ghosting());
            }
            QuickRow::AutoSleep => {
                let at = AUTO_SLEEP_OPTIONS_SECS
                    .iter()
                    .position(|secs| *secs == s.auto_sleep_secs)
                    .unwrap_or(0);
                let next = if right {
                    (at + 1) % AUTO_SLEEP_OPTIONS_SECS.len()
                } else {
                    (at + AUTO_SLEEP_OPTIONS_SECS.len() - 1) % AUTO_SLEEP_OPTIONS_SECS.len()
                };
                s.auto_sleep_secs = AUTO_SLEEP_OPTIONS_SECS[next];
            }
            QuickRow::DeepSleep => {
                let n = DEEP_SLEEP_OPTIONS_MINS.len();
                let at = DEEP_SLEEP_OPTIONS_MINS
                    .iter()
                    .position(|mins| *mins == s.deep_sleep_mins)
                    .unwrap_or(0);
                let next = if right { (at + 1) % n } else { (at + n - 1) % n };
                s.deep_sleep_mins = DEEP_SLEEP_OPTIONS_MINS[next];
            }
            QuickRow::RememberPosition => {
                // Last Position, then the fixed shelves (GB by default).
                let n = START_SHELVES.len() + 1;
                let at = match s.start_shelf.as_deref().and_then(|k| START_SHELVES.iter().position(|(key, _)| *key == k)) {
                    Some(i) => i + 1,
                    None => 0,
                };
                let next = if right { (at + 1) % n } else { (at + n - 1) % n };
                s.remember_position = next == 0;
                s.start_shelf = next.checked_sub(1).map(|i| START_SHELVES[i].0.to_string());
            }
            QuickRow::Vibration => s.vibration = !s.vibration,
            QuickRow::ResumeGame => s.resume_game = !s.resume_game,
            QuickRow::BootPicture => s.boot_picture = !s.boot_picture,
        }
        if matches!(row, QuickRow::Theme) {
            self.mark_stars();
        }
        self.persist();
    }

    pub fn apply_at(&mut self, action: Action, now: Millis) {
        self.clock = now as f64;
        self.apply(action);
    }

    /// SELECT + B: the screen effects chosen for this system off, or those same ones back on.
    /// With none chosen, on brings the standard look: Dot Matrix in the DMG palette for the GB,
    /// the LCD filter for the GBC and GBA. The NES and SNES switch their TV look.
    fn toggle_effects(&mut self) {
        if !matches!(self.phase, Phase::Inserting { .. } | Phase::Playing { .. }) {
            return;
        }
        const SHADER: u8 = 1;
        const TRANSPARENCY: u8 = 2;
        const GHOSTING: u8 = 4;
        const BORDER: u8 = 8;
        let platform = self.playing_platform();
        if platform == Platform::Psx {
            // The PlayStation's TV look, the same way as the SNES's below.
            let s = &mut self.state;
            s.tv_filter_psx = !s.tv_filter_psx;
            let chosen = s.tv_cable_psx != TvCable::Off
                || s.psx_colors != NesColors::Authentic
                || s.tv_scanlines_psx
                || s.tv_mask_psx
                || s.tv_afterglow_psx;
            let on = if !s.tv_filter_psx && !chosen {
                let d = SlotState::default();
                s.tv_filter_psx = true;
                s.tv_cable_psx = d.tv_cable_psx;
                s.psx_colors = d.psx_colors;
                s.tv_scanlines_psx = d.tv_scanlines_psx;
                s.tv_mask_psx = d.tv_mask_psx;
                s.tv_afterglow_psx = d.tv_afterglow_psx;
                true
            } else {
                s.tv_filter_psx
            };
            self.tv_changed = true;
            self.persist();
            self.hud.toast(if on { Toast::EffectsOn } else { Toast::EffectsOff }, self.now());
            return;
        }
        if platform.tv() {
            // A TV console's chosen screen effects go off and back on together; with none
            // chosen, on brings the standard TV look.
            let s = &mut self.state;
            let nes = platform == Platform::Nes;
            let on = match nes {
                true => &mut s.tv_filter_nes,
                false => &mut s.tv_filter_snes,
            };
            *on = !*on;
            let on = *on;
            let chosen = match nes {
                true => {
                    s.tv_cable_nes != TvCable::Off
                        || s.nes_colors != NesColors::Standard
                        || s.tv_scanlines_nes
                        || s.tv_mask_nes
                        || s.tv_afterglow_nes
                }
                false => {
                    s.tv_cable_snes != TvCable::Off
                        || s.snes_colors != NesColors::Authentic
                        || s.tv_scanlines_snes
                        || s.tv_mask_snes
                        || s.tv_afterglow_snes
                }
            };
            let on = if !on && !chosen {
                // Nothing was chosen to switch off: switch the standard look on instead.
                let d = SlotState::default();
                match nes {
                    true => {
                        s.tv_filter_nes = true;
                        s.tv_cable_nes = d.tv_cable_nes;
                        s.nes_colors = d.nes_colors;
                        s.tv_scanlines_nes = d.tv_scanlines_nes;
                        s.tv_mask_nes = d.tv_mask_nes;
                        s.tv_afterglow_nes = d.tv_afterglow_nes;
                    }
                    false => {
                        s.tv_filter_snes = true;
                        s.tv_cable_snes = d.tv_cable_snes;
                        s.snes_colors = d.snes_colors;
                        s.tv_scanlines_snes = d.tv_scanlines_snes;
                        s.tv_mask_snes = d.tv_mask_snes;
                        s.tv_afterglow_snes = d.tv_afterglow_snes;
                    }
                }
                true
            } else {
                on
            };
            self.tv_changed = true;
            self.persist();
            let said = if on {
                Toast::EffectsOn
            } else {
                Toast::EffectsOff
            };
            self.hud.toast(said, self.now());
            return;
        }
        let s = &mut self.state;
        let mut no_border = false;
        let (shader, transparency, ghosting, border, saved, filter) = match platform {
            Platform::Gb => (
                &mut s.shader_gb,
                &mut s.pixel_transparency_gb,
                &mut s.lcd_ghosting_gb,
                &mut s.gb_black_border,
                &mut s.effects_saved_gb,
                Shader::Grid,
            ),
            Platform::Gbc => (
                &mut s.shader_gbc,
                &mut s.pixel_transparency_gbc,
                &mut s.lcd_ghosting_gbc,
                &mut s.gbc_black_border,
                &mut s.effects_saved_gbc,
                Shader::GbcLcd,
            ),
            Platform::Gba => (
                &mut s.shader_gba,
                &mut s.pixel_transparency_gba,
                &mut s.lcd_ghosting_gba,
                &mut s.gba_black_border,
                &mut s.effects_saved_gba,
                Shader::GbaLcd,
            ),
            Platform::Nes | Platform::Snes | Platform::Psx => (
                &mut s.shader_gba,
                &mut s.pixel_transparency_gba,
                &mut s.lcd_ghosting_gba,
                &mut no_border,
                &mut s.effects_saved_gba,
                Shader::GbaLcd,
            ),
        };
        let shown = (*shader != Shader::Off) as u8 * SHADER
            | *transparency as u8 * TRANSPARENCY
            | *ghosting as u8 * GHOSTING
            | *border as u8 * BORDER;
        let mut standard = false;
        let (to, on) = match shown {
            0 => match *saved {
                0 => {
                    standard = true;
                    (SHADER, true)
                }
                kept => (kept, true),
            },
            chosen => {
                *saved = chosen;
                (0, false)
            }
        };
        *shader = if to & SHADER != 0 {
            filter
        } else {
            Shader::Off
        };
        *transparency = to & TRANSPARENCY != 0;
        *ghosting = to & GHOSTING != 0;
        *border = to & BORDER != 0 && !platform.tv();
        self.lcd_ghosting_pending = Some(*ghosting);
        self.effects_off = !on;
        if standard && platform == Platform::Gb && !self.state.gb_palettes {
            self.state.gb_palettes = true;
            self.state.gb_palette = GbPalette::DEFAULT;
            if self.palette_capable {
                self.palette_live = true;
                self.palette_pending = Some(Some(GbPalette::DEFAULT));
            }
        }
        self.persist();
        let said = if on {
            Toast::EffectsOn
        } else {
            Toast::EffectsOff
        };
        self.hud.toast(said, self.now());
    }

    fn adjust(&mut self, action: Action) -> bool {
        if action == Action::MuteToggle {
            self.mute_toggle();
            return true;
        }
        if self.in_game_menu.is_some()
            && matches!(
                action,
                Action::ShaderNext | Action::ShaderPrev | Action::PaletteNext | Action::PalettePrev
            )
        {
            return true;
        }
        // On the GBA there are no palettes: SELECT + L2 / R2 switches its screen size instead.
        let action = match action {
            Action::PaletteNext | Action::PalettePrev if self.playing_platform() == Platform::Gba => {
                Action::ScreenShape
            }
            _ => action,
        };
        // NES and SNES have no palettes either: SELECT + L2 / R2 steps the picture size.
        if let Action::PaletteNext | Action::PalettePrev = action {
            if matches!(self.playing_platform(), Platform::Nes | Platform::Snes) {
                if matches!(self.phase, Phase::Playing { .. }) {
                    self.change_setting(QuickRow::TvSize, action == Action::PaletteNext);
                    let ratio = match self.tv_size(self.playing_platform() == Platform::Snes) {
                        TvSize::Tv => "4:3",
                        TvSize::Native => "8:7",
                        TvSize::Full => "3:2",
                    };
                    self.show_ratio_note(&format!("SCREEN SIZE {ratio}"));
                }
                return true;
            }
        }
        if action == Action::ShaderPrev {
            self.toggle_effects();
            return true;
        }
        if let Action::PaletteNext | Action::PalettePrev = action {
            if self.palette_live && matches!(self.phase, Phase::Playing { .. }) {
                let to = match action {
                    Action::PalettePrev => self.state.gb_palette.prev(),
                    _ => self.state.gb_palette.next(),
                };
                self.state.gb_palette = to;
                self.palette_pending = Some(Some(to));
                self.persist();
                self.hud.toast(Toast::Palette(to), self.now());
            }
            return true;
        }
        if action == Action::ScreenShape {
            if self.playing_platform() == Platform::Gba
                && !self.framed_panel()
                && matches!(self.phase, Phase::Playing { .. })
            {
                self.state.gba_shape = !self.state.gba_shape;
                self.persist_soon();
                let ratio = if self.state.gba_shape { "3:2" } else { "4:3" };
                self.show_ratio_note(&format!("SCREEN SIZE {ratio}"));
            }
            return true;
        }
        if let Action::BrightnessUp | Action::BrightnessDown = action {
            self.step_brightness(action == Action::BrightnessUp);
            return true;
        }
        let s = &self.state;
        let (kind, value) = match action {
            Action::BlueLightUp => (HudKind::BlueLight, up(s.blue_light, 1, BLUE_LIGHT_MAX)),
            Action::BlueLightDown => (HudKind::BlueLight, s.blue_light.saturating_sub(1)),
            Action::VolumeUp => (HudKind::Volume, up(self.level(), VOLUME_STEP, VOLUME_MAX)),
            Action::VolumeDown => (HudKind::Volume, self.level().saturating_sub(VOLUME_STEP)),
            _ => return false,
        };
        if kind == HudKind::Volume {
            self.remember_volume();
        }
        let level = match kind {
            HudKind::Brightness => &mut self.state.brightness,
            HudKind::BlueLight => &mut self.state.blue_light,
            HudKind::Volume if self.headphones => &mut self.state.volume_hp,
            HudKind::Volume => &mut self.state.volume,
            HudKind::Rewind | HudKind::Power => return false,
        };
        let moved = *level != value;
        *level = value;
        let unmuted = kind == HudKind::Volume && std::mem::take(self.muted_mut());
        let (shown, now) = (self.hud_value(kind, value), self.now());
        if !self.in_menu_slider {
            self.hud.show(kind, shown, self.muted(), now);
        }
        if let (HudKind::Brightness, Some(power)) = (kind, &mut self.power) {
            power.set_backlight(value + 1);
        }
        if moved || unmuted {
            self.persist_soon();
        }
        true
    }

    fn remember_volume(&mut self) {
        if self.vol_before.len() == 2 {
            self.vol_before.remove(0);
        }
        self.vol_before
            .push((self.level(), self.muted(), self.now()));
    }

    fn mute_toggle(&mut self) {
        let now = self.now();
        if let Some((volume, muted, _)) = self
            .vol_before
            .iter()
            .find(|(_, _, at)| now.saturating_sub(*at) <= MUTE_CHORD_MS)
            .copied()
        {
            *self.level_mut() = volume;
            *self.muted_mut() = muted;
        }
        self.vol_before.clear();
        let muted = !self.muted();
        *self.muted_mut() = muted;
        self.hud
            .show(HudKind::Volume, self.output_volume(), muted, now);
        self.persist_soon();
    }

    /// Below the lowest backlight step the picture dims in software, six steps down. The
    /// HUD shows both as one bar: dim steps first, then the backlight.
    fn step_brightness(&mut self, brighter: bool) {
        let s = &self.state;
        let dim = match brighter {
            true => s.dim.saturating_sub(1),
            false if s.brightness == 0 => up(s.dim, 1, DIM_MAX),
            false => s.dim,
        };
        let brightness = match (brighter, dim != s.dim) {
            (_, true) => s.brightness,
            (true, false) => up(s.brightness, 1, BRIGHTNESS_MAX),
            (false, false) => s.brightness.saturating_sub(1),
        };
        let moved = (dim, brightness) != (s.dim, s.brightness);
        self.state.dim = dim;
        self.state.brightness = brightness;
        let now = self.now();
        if !self.in_menu_slider {
            self.hud
                .show(HudKind::Brightness, self.brightness_level(), self.muted(), now);
        }
        if let Some(power) = &mut self.power {
            power.set_backlight(brightness + 1);
        }
        if moved {
            self.persist_soon();
        }
    }

    /// The whole screen's colour, set in Screen Calibration.
    /// Screen Calibration's white point, curves and contrast, for the final blit.
    pub fn screen_calibration(&self) -> &slot_gfx::Calibration {
        self.calibrate.shown()
    }

    pub fn screen_saturation(&self) -> f32 {
        self.calibrate.saturation()
    }

    pub fn dim(&self) -> u8 {
        // The test pictures are judged without software dimming or warming.
        if self.calibrate.picture().is_some() {
            return 0;
        }
        self.state.dim
    }

    fn set_slider_levels(&self) {
        slot_ui::set_sliders(
            (self.brightness_level(), DIM_MAX + BRIGHTNESS_MAX),
            (self.state.blue_light, BLUE_LIGHT_MAX),
            (self.state.night_temp, BLUE_LIGHT_MAX),
        );
    }

    fn brightness_level(&self) -> u8 {
        DIM_MAX - self.state.dim.min(DIM_MAX) + self.state.brightness
    }

    fn hud_value(&self, kind: HudKind, value: u8) -> u8 {
        match kind {
            HudKind::Volume => self.output_volume(),
            _ => value,
        }
    }

    pub fn show_rewind(&mut self, fill: u8) {
        let now = self.now();
        self.hud.show(HudKind::Rewind, fill, false, now);
    }

    pub fn hide_rewind(&mut self) {
        self.hud.release_rewind();
    }

    pub fn set_ff(&mut self, ff: FfState) {
        self.hud.set_ff(ff);
    }

    pub fn ff_badge(&self) -> Option<Icon> {
        self.hud.badge()
    }

    pub fn blue_light(&self) -> u8 {
        if self.calibrate.picture().is_some() {
            return 0;
        }
        match self.night_preview {
            Some((level, until)) if self.now() < until => level,
            _ => self.night_level(),
        }
    }

    /// The Temperature in force: the set one by day; with Night Shift on it walks to the night
    /// one over the hour before From, holds until To, and walks back over the hour after.
    fn night_level(&self) -> u8 {
        let s = &self.state;
        if !s.night_shift {
            return s.blue_light;
        }
        let now = (self.wall_secs().div_euclid(60)).rem_euclid(1440) as i32;
        let (from, to) = (i32::from(s.night_from), i32::from(s.night_to));
        let span = (to - from).rem_euclid(1440);
        let (before, after) = ((from - now).rem_euclid(1440), (now - to).rem_euclid(1440));
        let into = (now - from).rem_euclid(1440);
        let progress = if span == 0 {
            0.0
        } else if into < span {
            1.0
        } else if before < NIGHT_RAMP_MIN {
            1.0 - before as f32 / NIGHT_RAMP_MIN as f32
        } else if after < NIGHT_RAMP_MIN {
            1.0 - after as f32 / NIGHT_RAMP_MIN as f32
        } else {
            0.0
        };
        let (day, night) = (f32::from(s.blue_light), f32::from(s.night_temp));
        (day + (night - day) * progress).round().clamp(0.0, f32::from(BLUE_LIGHT_MAX)) as u8
    }

    pub fn brightness(&self) -> u8 {
        self.state.brightness
    }

    pub fn volume(&self) -> u8 {
        self.level()
    }

    fn level(&self) -> u8 {
        if self.headphones {
            self.state.volume_hp
        } else {
            self.state.volume
        }
    }

    fn level_mut(&mut self) -> &mut u8 {
        if self.headphones {
            &mut self.state.volume_hp
        } else {
            &mut self.state.volume
        }
    }

    pub fn muted(&self) -> bool {
        if self.headphones {
            self.state.muted_hp
        } else {
            self.state.muted
        }
    }

    fn muted_mut(&mut self) -> &mut bool {
        if self.headphones {
            &mut self.state.muted_hp
        } else {
            &mut self.state.muted
        }
    }

    pub fn output_volume(&self) -> u8 {
        if self.muted() {
            0
        } else {
            self.level()
        }
    }

    pub fn hud_icon(&self) -> Icon {
        self.hud.glyph()
    }

    pub fn now(&self) -> Millis {
        self.clock as Millis
    }

    fn flick(&mut self, step: fn(&mut Polaroids)) {
        if let Some(p) = &mut self.polaroids {
            step(p);
        }
    }

    pub fn update(&mut self, dt: f32) {
        // Putting a game in or out: a frame the card or the core kept long (a save read or
        // written) holds the motion back rather than skipping it, so the picture's opening
        // and closing are seen every time.
        let moving = matches!(self.phase, Phase::Inserting { .. } | Phase::Ejecting { .. })
            || (matches!(self.phase, Phase::Playing { .. }) && self.screen < 1.0);
        let dt = if moving { dt.min(1.0 / 30.0) } else { dt };
        self.clock += dt as f64 * 1000.0;
        if self.effects_off && !self.effects_all_off() {
            self.effects_off = false;
        }
        self.keep_shots(dt);
        if let (Some((at, going)), Phase::ScreenColorsPage) = (self.cal_page, &self.phase) {
            if self.now() as u64 >= at && self.explain_drawn.get() {
                self.cal_page = None;
                if going {
                    self.open_explained();
                } else {
                    self.phase = Phase::QuickMenu { row: self.explain_row };
                }
            }
        } else if !matches!(self.phase, Phase::ScreenColorsPage) {
            self.cal_page = None;
        }
        if let Some(at) = self.gs_closing {
            if !matches!(self.phase, Phase::GameSettings { .. }) {
                self.gs_closing = None;
            } else if self.now() as u64 >= at + (POWER_OFF_S * 1000.0) as u64 {
                self.gs_closing = None;
                self.in_game_menu = None;
                self.persist();
                self.phase = Phase::QuickMenu { row: self.explain_row };
            }
        }
        if let Some((_, at, going, row)) = self.game_explain {
            if !matches!(self.phase, Phase::Playing { .. }) || self.in_game_menu.is_none() && !going {
                self.game_explain = None;
            } else if self.now() as u64 >= at && self.explain_drawn.get() {
                self.game_explain = None;
                if going {
                    self.open_in_game_now(row);
                }
            }
        }
        if self.name_pending && self.shelf_platform.face.is_some() {
            self.name_pending = false;
            self.shelf_named = Some(self.now());
        }
        if matches!(self.phase, Phase::Shelf) {
            self.track_title_pick();
        }
        self.timers();
        // The saved screen calibration onto the panel at start, unless switched off.
        self.calibrate.set_off(self.state.calibration_off, self.root.as_deref());
        self.calibrate.tick(self.root.as_deref());
        if self.calibrate.picture().is_some() {
            self.keep_awake();
        }
        self.poll_link();
        let now = self.now();
        let ready = self.core_faces_ready();
        if let Some(picker) = &mut self.core_picker {
            if picker.waiting() && (ready || picker.waited(now) >= FACES_WAIT_MS) {
                picker.start(now);
            }
        }
        if self.core_picker.is_some_and(|p| p.finished(now)) {
            self.core_picker = None;
        }
        if self.shell_picker.as_ref().is_some_and(|p| p.finished(now)) {
            self.shell_picker = None;
        }
        if self.label_search.as_ref().is_some_and(|s| s.finished(now)) {
            self.label_search = None;
        }
        if self.list_page.as_ref().is_some_and(|p| p.finished(now)) {
            self.list_page = None;
            self.search_texts = None;
        }
        self.wifi_timers(now);
        if !self.on_shelf() {
            self.shelf_mut().release_hold();
        }
        let mut touched = false;
        let at = self.shelf_at;
        let (pace, click) = match &self.phase {
            Phase::Inserting { cart, .. } | Phase::Ejecting { cart, .. } => {
                (self.insert_pace(cart), self.click_at(cart))
            }
            _ => (1.0, 1.0),
        };
        // The Super Game Boy runs nothing of its own: once it is in, the Game Boy shelf.
        let sgb_going_in = self.sgb_seated() && matches!(self.phase, Phase::Inserting { .. });
        let mut sgb_in = false;
        // The picture is shut: the save is written now, behind the black, and the pak waits
        // for the next frame so the write does not eat its motion.
        let mut flushing = false;
        if matches!(self.phase, Phase::Ejecting { .. }) && self.screen <= 0.0 {
            if let Some(stem) = self.eject_flush.take() {
                self.flush_eject(&stem);
                flushing = true;
            }
        }
        let next = match &mut self.phase {
            Phase::Shelf => {
                if let Some(i) = self.shelf_leaving {
                    match self.shelves.get_mut(i) {
                        Some((_, old)) => {
                            old.run_swap(dt);
                            if !old.departing() {
                                self.shelf_leaving = None;
                            }
                        }
                        None => self.shelf_leaving = None,
                    }
                }
                let shelf = &mut self.shelves[at].1;
                shelf.tick(now);
                shelf.update(dt);
                None
            }
            Phase::Inserting {
                cart,
                t,
                core_ready,
                resumed,
                ..
            } => {
                let was = *t;
                // Up to seated the cart moves at its own console's pace; the hold after is the same.
                *t += if was < SEATED_AT { dt / pace } else { dt };
                let at = SEATED_AT * click - Sfx::Insert.lead() / pace;
                touched = !*resumed && was < at && *t >= at;
                if sgb_going_in {
                    // No core to wait for: the camera moves in just after the click (Roy: snappier).
                    sgb_in = *t >= SEATED_AT + 0.08;
                    sgb_in.then_some(Phase::Shelf)
                } else {
                    (*t >= INSERT_S && *core_ready).then(|| Phase::Playing {
                        cart: std::mem::take(cart),
                    })
                }
            }
            Phase::Ejecting { t, .. } => {
                if self.screen <= 0.0 && !flushing {
                    let was = *t;
                    // Every cart comes out as quickly as a Game Boy pak, an NES or SNES one the
                    // way it went in (Roy).
                    *t += dt;
                    touched = was < 0.0 && *t >= 0.0;
                }
                (*t >= EJECT_S).then_some(Phase::Shelf)
            }
            _ => None,
        };
        if touched {
            self.sfx = Some(match self.phase {
                Phase::Ejecting { .. } => Sfx::Eject,
                _ => Sfx::Insert,
            });
        }
        if sgb_in {
            self.phase = Phase::Shelf;
            self.seat_sgb();
        } else if let Some(phase) = next {
            self.phase = phase;
            self.refused_from = None;
            let seated = match &self.phase {
                Phase::Playing { cart } => Some(cart.clone()),
                _ => None,
            };
            if seated.is_none() {
                self.link_loaded = None;
            }
            self.record_cart(seated);
        }
        self.step_screen(dt);
    }

    fn step_screen(&mut self, dt: f32) {
        // Leaving Game Settings, the picture shuts like a TV going off (Roy 6-dec).
        let lit = matches!(self.phase, Phase::Playing { .. } | Phase::Polaroids { .. })
            || (matches!(self.phase, Phase::GameSettings { .. }) && self.gs_closing.is_none());
        // Coming back from the boot screen's picture, the game is simply there: no fade.
        if self.resume_picture.is_some() || self.picture_wanted {
            self.screen = if lit { 1.0 } else { 0.0 };
        }
        let step = if lit {
            dt / POWER_ON_S
        } else {
            -dt / POWER_OFF_S
        };
        self.screen = (self.screen + step).clamp(0.0, 1.0);
        let docked = matches!(
            self.phase,
            Phase::Shelf | Phase::Inserting { .. } | Phase::Ejecting { .. }
        );
        let sliding = matches!(
            self.phase,
            Phase::Inserting { .. }
                | Phase::Playing { .. }
                | Phase::Polaroids { .. }
                | Phase::Ejecting { .. }
        );
        let reach = if sliding { dt / POWER_ON_S } else { 1.0 };
        self.lift = match docked {
            true => (self.lift - reach).max(0.0),
            false => (self.lift + reach).min(1.0),
        };
    }

    pub fn set_panel(&mut self, panel: (u32, u32)) {
        self.panel = panel;
    }

    /// Whether a game's picture fills the panel on a 3:2 panel, drawn on the full-width canvas
    /// with no bezel: a GBA game (720x480 is its picture at 3x), and a Game Boy or Game Boy
    /// Color game, full screen or with its ground run to the edges (Roy: no black bars).
    pub fn game_fills(&self) -> bool {
        slot_gfx::framed(self.panel)
            && match self.playing_platform() {
                Platform::Gba | Platform::Gb | Platform::Gbc => true,
                // The TV's 4:3 picture, unless chosen across the whole screen.
                Platform::Nes => self.state.tv_full_nes,
                Platform::Snes => self.state.tv_full_snes,
                Platform::Psx => false,
            }
    }

    pub fn layout(&self) -> Layout {
        if self.game_fills() {
            return Layout::Native;
        }
        if matches!(self.phase, Phase::Playing { .. }) && self.in_game_menu_shown().is_some() && self.reader.is_none() {
            return IN_GAME_MENU;
        }
        if matches!(self.phase, Phase::GameSettings { .. }) {
            return IN_GAME_MENU;
        }
        match &self.phase {
            Phase::Playing { .. } | Phase::Polaroids { .. } => Layout::Framed,
            Phase::Ejecting { .. } if self.overlay_slide() > 0.0 => Layout::Framed,
            Phase::Doze { cart: Some(_) } => Layout::Framed,
            _ => Layout::Native,
        }
    }

    pub fn canvas(&self) -> Canvas {
        Canvas::of(self.layout(), self.panel)
    }

    pub fn overlay_slide(&self) -> f32 {
        match &self.phase {
            Phase::Ejecting { t, .. } => ((-t - (EJECT_HOLD_S - POWER_ON_S)) / POWER_ON_S)
                .clamp(0.0, 1.0)
                .min(self.eject_overlay),
            Phase::Playing { .. } | Phase::Polaroids { .. } | Phase::Doze { cart: Some(_) } => {
                self.lift
            }
            _ => 0.0,
        }
    }

    fn framed_panel(&self) -> bool {
        slot_gfx::framed(self.panel)
    }

    fn draw_powering(&self, out: &mut Vec<Draw>) {
        out.push(Draw::Rect {
            x: 0.0,
            y: 0.0,
            w: self.canvas().w,
            h: OUT_H as f32,
            colour: [0.0, 0.0, 0.0, 1.0],
        });
        if self.game_ready && self.screen > 0.0 {
            out.push(Draw::Game);
        }
    }

    pub fn screen_power(&self) -> f32 {
        self.screen
    }

    pub fn set_game_ready(&mut self, ready: bool) {
        self.game_ready = ready;
    }

    pub fn game_ready(&self) -> bool {
        self.game_ready
    }

    pub fn game_visible(&self) -> bool {
        self.game_ready && self.screen > 0.0
    }

    pub fn tick_ms(&mut self, now: Millis) {
        self.clock = self.clock.max(now as f64);
        self.timers();
    }

    /// Count the seconds a game is really running towards its wear, and save them now and then
    /// (every minute while playing, and at once when play stops: eject, doze, power off).
    fn track_play(&mut self) {
        let now = self.now();
        let playing = matches!(self.phase, Phase::Playing { .. }) && self.game_ready;
        let last = self.play_tick.replace(now);
        if playing {
            if let (Some(last), Some((platform, stem))) = (last, self.cart_in_slot()) {
                // A long gap (sleep, a stalled frame) is not play time.
                let dt = now.saturating_sub(last).min(1000) as u64;
                let key = slot_store::wear::key(platform, &stem);
                // A game that is played had its dust blown off first: it comes back clean (Roy).
                if self.wear.dust_level(&key, self.utc_secs().max(0) as u64) > 0 {
                    self.clear_dust(&key);
                }
                let before = self.wear.get(&key).play_secs;
                self.play_unsaved_ms += dt;
                let whole = self.play_unsaved_ms / 1000;
                if whole > 0 {
                    self.play_unsaved_ms -= whole * 1000;
                    self.wear.add_play(&key, whole);
                    self.wear_dirty = true;
                }
                if self.wear.get(&key).play_secs / 60 != before / 60 {
                    self.save_wear();
                }
            }
        } else if self.wear_dirty {
            self.save_wear();
        }
    }

    fn save_wear(&mut self) {
        self.wear_dirty = false;
        if let Some(root) = &self.root {
            if let Err(e) = self.wear.write(root) {
                eprintln!("slot: wear: could not save: {e}");
            }
        }
    }

    fn timers(&mut self) {
        if let Some(since) = self.power_held_since {
            // A tap sleeps; held past it, the bar counts down to powering off.
            let held = self.now().saturating_sub(since);
            // The bar waits a beat past the tap, so a tap never flashes it.
            let start = slot_input::POWER_TAP_MS + POWER_BAR_DELAY_MS;
            if held >= start {
                let span = slot_input::POWER_HOLD_MS - start;
                let done = (held - start).min(span) * 100 / span;
                self.hud.show(HudKind::Power, done as u8, false, self.now());
            }
        }
        self.play_hold();
        self.track_play();
        self.finish_blow();
        self.repeat_held_dir();
        if self.auto_sleep_expired() {
            self.doze();
            self.doze_locked = false;
        }
        if self.deep_sleep_due() {
            self.deep_sleep();
        }
        if self.doze_expired() {
            self.on_doze_timeout();
        }
        self.settle_loading_mark();
        if self.now() >= self.autosave_at.min(self.resume_at) {
            self.autosave();
        }
        if self.now() >= self.card_check_at {
            self.card_check_at = self.now() + CARD_CHECK_MS;
            self.card_read_only = self.power.as_ref().is_some_and(|p| p.card_read_only());
        }
        let failing = self.card_writes.failing() || self.card_read_only;
        if failing != self.hud.alarmed() {
            eprintln!(
                "slot: card: alarm {} (read-only {})",
                if failing { "on" } else { "off" },
                self.card_read_only
            );
            self.log_card(failing);
        }
        self.hud.set_alarm(failing, self.now());
        if self.now() >= self.battery_at {
            self.battery_at = self.now() + BATTERY_POLL_MS;
            self.battery = self.power.as_ref().and_then(|p| p.battery());
            self.buzz_on_charger();
            if let Some(b) = self.battery {
                self.on_battery(b);
            }
        }
        if let Some((toast, at)) = self.hud.said_at() {
            if self.toast_buzzed != Some(at) {
                self.toast_buzzed = Some(at);
                if let Some(b) = Buzz::for_toast(toast) {
                    self.buzz(b);
                }
            }
        }
        if self.now() >= self.headphones_at {
            self.headphones_at = self.now() + HEADPHONES_POLL_MS;
            self.bt_connected = crate::audio::bt_route().is_some();
            // Connected devices that drop say so (Roy 22-nov).
            let wifi = self.home_wifi_on() && self.radio.home_connected();
            if self.was_bt && !self.bt_connected {
                self.hud.toast(Toast::BtDisconnected, self.now());
            }
            if self.was_wifi && !wifi && self.home_wifi_on() {
                self.hud.toast(Toast::WifiDisconnected, self.now());
            }
            if self.links_seen {
                if !self.was_bt && self.bt_connected {
                    self.hud.toast(Toast::BtConnected, self.now());
                }
                // A join in progress says so itself when it is through.
                if !self.was_wifi && wifi && self.joining.is_none() {
                    self.hud.toast(Toast::ManagerOn, self.now());
                }
            }
            self.links_seen = true;
            self.was_bt = self.bt_connected;
            self.was_wifi = wifi;
            let on = self.power.as_ref().is_some_and(|p| p.headphones()) || self.bt_connected;
            if on != self.headphones {
                self.headphones = on;
                self.hud.set_headphones(on);
                let now = self.now();
                self.hud
                    .show(HudKind::Volume, self.output_volume(), self.muted(), now);
            }
        }
        if self.now() >= self.charge_at {
            self.charge_at = self.now() + CHARGE_POLL_MS;
            if let (Some(power), Some(b)) = (self.power.as_ref(), self.battery.as_mut()) {
                b.charge = power.charge();
            }
            self.buzz_on_charger();
            let state = self.led_state();
            self.set_led(state);
        }
        if let Some(GameMenu::Linked {
            since,
            opened: false,
            ..
        }) = self.game_menu
        {
            if self.now().saturating_sub(since) >= LINKED_HOLD_MS {
                self.game_menu = None;
            }
        }
        if let Some(GameMenu::Unplug { role, since }) = self.game_menu {
            if self.now().saturating_sub(since) >= UNPLUG_HOLD_MS {
                self.game_menu = match std::mem::take(&mut self.unplug_to_pick) {
                    true => Some(GameMenu::Pick(role)),
                    false => None,
                };
            }
        }
        if let Some(at) = self.link.as_ref().and_then(|s| s.lost_at) {
            if self.now().saturating_sub(at) >= LINK_LOST_MS {
                self.end_link();
            }
        }
    }

    pub fn led_state(&self) -> LedState {
        let Some(b) = self.battery else {
            return LedState::Running;
        };
        match b.charge {
            Charge::Charging => LedState::Charging,
            Charge::Full => LedState::Charged,
            _ if b.percent <= BATTERY_LOW => LedState::Low,
            _ => LedState::Running,
        }
    }

    fn set_led(&mut self, state: LedState) {
        if self.shutting_down() && state != LedState::Off {
            return;
        }
        if self.last_led == Some(state) {
            return;
        }
        self.last_led = Some(state);
        if let Some(power) = self.power.as_mut() {
            power.set_led(state);
        }
    }

    fn restock_recents(&mut self) {
        let carts: Vec<Cart> = match self.state.show_recents {
            true => self
                .state
                .recents
                .iter()
                .filter_map(|r| {
                    self.carts()
                        .find(|c| c.platform == r.platform && c.stem == r.stem)
                })
                .cloned()
                .collect(),
            false => Vec::new(),
        };
        self.restock(RECENTS_AT, carts);
        // A game just put away has a new last moment: look its photos up again.
        let old = self.shelves[RECENTS_AT].1.forget_photos();
        self.orphaned.extend(old);
        self.mark_stars();
    }

    fn restock_favorites(&mut self) {
        let favorites_on = self.state.favorite_mark != FavoriteMark::Off;
        let mut carts: Vec<Cart> = self
            .carts()
            .filter(|c| favorites_on && self.state.is_favorite(c.platform, &c.stem))
            .cloned()
            .collect();
        carts.sort_by(|a, b| {
            (slot_store::sort_key(&a.stem), a.platform as u8)
                .cmp(&(slot_store::sort_key(&b.stem), b.platform as u8))
        });
        let index = self.shelves[FAVORITES_AT].1.index;
        self.restock(FAVORITES_AT, carts);
        let shelf = &mut self.shelves[FAVORITES_AT].1;
        if self.shelf_at == FAVORITES_AT && !shelf.carts.is_empty() {
            shelf.select(index.min(shelf.carts.len() - 1));
        }
        self.mark_stars();
    }

    /// The Deck in the order the games were laid on it; empty, and so passed by, when hidden.
    fn restock_deck(&mut self) {
        let carts: Vec<Cart> = match self.state.show_deck {
            true => self
                .state
                .deck
                .iter()
                .filter_map(|d| {
                    self.carts()
                        .find(|c| c.platform == d.platform && c.stem == d.stem)
                })
                .cloned()
                .collect(),
            false => Vec::new(),
        };
        let index = self.shelves[DECK_AT].1.index;
        self.restock(DECK_AT, carts);
        let shelf = &mut self.shelves[DECK_AT].1;
        if self.shelf_at == DECK_AT && !shelf.carts.is_empty() {
            shelf.select(index.min(shelf.carts.len() - 1));
        }
        self.mark_stars();
    }

    /// X on a cart: lay it on the Deck, or take it off; a bar says which.
    fn toggle_deck(&mut self) {
        let Some(cart) = self.shelf().carts.get(self.shelf().index) else {
            return;
        };
        let (platform, stem) = (cart.platform, cart.stem.clone());
        let on = self.state.toggle_deck(platform, &stem);
        let shelf_at = self.shelf_at;
        self.restock_deck();
        self.shelf_emptied(shelf_at);
        self.say_deck(on);
        self.persist();
    }

    fn say_deck(&mut self, on: bool) {
        let toast = if on { Toast::DeckOn } else { Toast::DeckOff };
        self.hud.toast(toast, self.now());
    }

    fn restock(&mut self, at: usize, carts: Vec<Cart>) {
        let stocked = &self.shelves[at].1.carts;
        if stocked.len() == carts.len()
            && stocked
                .iter()
                .zip(&carts)
                .all(|(a, b)| a.platform == b.platform && a.stem == b.stem)
        {
            return;
        }
        let old = self.shelves[at].1.restock(carts);
        self.orphaned.extend(old);
        let empty = self.shelves[at].1.carts.is_empty();
        if self.shelf_at == at && empty {
            self.shelf_at = self.next_shelf(1).unwrap_or(0);
        }
    }

    fn toggle_favorite(&mut self) {
        let Some(cart) = self.shelf().carts.get(self.shelf().index) else {
            return;
        };
        let (platform, stem) = (cart.platform, cart.stem.clone());
        self.state.toggle_favorite(platform, &stem);
        let shelf_at = self.shelf_at;
        self.restock_favorites();
        self.shelf_emptied(shelf_at);
        self.persist();
    }

    /// B on the shelf: blow the dust off the cart in the middle. The cart takes a small shove
    /// and the grains fly; halfway through the puff the cart is drawn again clean. Without dust
    /// it only rocks a little.
    fn blow(&mut self) {
        if self.blow_due.is_some() {
            return;
        }
        let shelf = self.shelf();
        let Some(cart) = shelf.carts.get(shelf.index) else {
            return;
        };
        let key = slot_store::wear::key(cart.platform, &cart.stem);
        let dusty = self.wear.dust_level(&key, self.utc_secs().max(0) as u64) > 0;
        self.shelf_mut().start_puff(dusty);
        if dusty {
            self.blow_due = Some((key, self.now() + BLOW_CLEAN_MS));
        }
    }

    /// The moment in a puff that the dust is really gone: written to the wear book, and every
    /// copy of the cart on the shelves drawn again.
    fn finish_blow(&mut self) {
        let Some((key, due)) = &self.blow_due else {
            return;
        };
        if self.now() < *due {
            return;
        }
        let key = key.clone();
        self.blow_due = None;
        self.clear_dust(&key);
        // in, unless the shelf moved on to another cart meanwhile
        if let Some(clean) = self.insert_after_blow.take() {
            let shelf = self.shelf();
            let same = shelf
                .carts
                .get(shelf.index)
                .is_some_and(|c| slot_store::wear::key(c.platform, &c.stem) == key);
            if same {
                self.insert(clean);
            }
        }
    }

    /// The cart's dust gone: written to the wear book, and every copy of the cart on the
    /// shelves drawn again.
    fn clear_dust(&mut self, key: &str) {
        self.wear.blow(key, self.utc_secs().max(0) as u64);
        self.save_wear();
        for (_, shelf) in &mut self.shelves {
            for index in 0..shelf.carts.len() {
                let cart = &shelf.carts[index];
                if slot_store::wear::key(cart.platform, &cart.stem) == *key {
                    self.orphaned.extend(shelf.take_face(index));
                    self.orphaned.extend(shelf.take_interior(index));
                }
            }
        }
    }

    /// Every cart drawn again (dust and wear switched on or off).
    fn reface_all(&mut self) {
        for (_, shelf) in &mut self.shelves {
            for index in 0..shelf.carts.len() {
                self.orphaned.extend(shelf.take_face(index));
                self.orphaned.extend(shelf.take_interior(index));
            }
        }
    }

    /// X on the Recents shelf takes the selected game off it (Roy, for kids who try many
    /// games); the cursor stays on the same spot, and an emptied shelf hands over to the next.
    fn forget_recent(&mut self) {
        let shelf = &self.shelves[RECENTS_AT].1;
        let Some(cart) = shelf.carts.get(shelf.index) else {
            return;
        };
        let (platform, stem, index) = (cart.platform, cart.stem.clone(), shelf.index);
        self.state.forget_recent(platform, &stem);
        self.restock_recents();
        let shelf = &mut self.shelves[RECENTS_AT].1;
        if self.shelf_at == RECENTS_AT && !shelf.carts.is_empty() {
            shelf.select(index.min(shelf.carts.len() - 1));
        }
        self.shelf_emptied(RECENTS_AT);
        self.persist();
    }

    /// Renames the shelf on screen when a restock moved the cursor off `shelf_at`.
    fn shelf_emptied(&mut self, shelf_at: usize) {
        if self.shelf_at != shelf_at {
            self.shelf_platform = slot_ui::Printed::default();
            self.slot_letter = None;
            self.shelf_named = None;
            self.name_pending = true;
        }
    }

    fn record_cart(&mut self, cart: Option<String>) {
        let platform = self.seated_cart().map(|c| c.platform);
        if let (Some(stem), Some(platform)) = (&cart, platform) {
            let first = self.state.recents.first();
            if first.is_none_or(|r| r.platform != platform || r.stem != *stem) {
                let stem = stem.clone();
                self.state.played(platform, &stem);
                self.restock_recents();
                self.persist();
            }
        }
        let sgb = cart.is_some() && self.sgb;
        if self.state.cart == cart
            && self.state.cart_platform == platform
            && self.state.cart_sgb == sgb
        {
            return;
        }
        self.state.cart = cart;
        self.state.cart_platform = platform;
        self.state.cart_sgb = sgb;
        self.persist();
    }

    fn persist(&self) {
        let Some(root) = &self.root else {
            return;
        };
        self.state_writer.flush();
        let written = write_slot_state(root, &self.state);
        if let Err(e) = &written {
            eprintln!("slot: slot.state: {e}");
        }
        self.card_writes.wrote("slot.state", &written);
    }

    fn persist_soon(&self) {
        if let Some(root) = &self.root {
            self.state_writer.save(root, &self.state);
        }
    }

    pub fn flush_state(&self) {
        self.state_writer.flush();
    }

    pub fn on_core_ready(&mut self) {
        let Phase::Inserting {
            cart, core_ready, ..
        } = &mut self.phase
        else {
            return;
        };
        *core_ready = true;
        let cart = cart.clone();
        self.retire_refused_resume(&cart);
    }

    fn retire_refused_resume(&mut self, stem: &str) {
        let Some(snapshot) = &self.snapshot else {
            return;
        };
        if snapshot.resume_trusted() || self.resume_unread {
            return;
        }
        if !self.named_core {
            return;
        }
        let Some(root) = &self.root else {
            return;
        };
        if let Some(h) = self.pending_save.take() {
            let _ = h.join();
        }
        let ring = StateRing::new(root, self.platform, self.core, stem);
        match ring.retire_resume(&format_stamp(self.wall_secs())) {
            Ok(Some(to)) => eprintln!(
                "slot: resume: {} refused this state, moved it to {}",
                self.core.as_str(),
                to.display()
            ),
            Ok(None) => {}
            Err(e) => eprintln!("slot: resume: could not move the refused state aside: {e}"),
        }
    }

    pub fn on_core_failed(&mut self) {
        let caught = self.seat();
        let Phase::Inserting { cart, .. } = &mut self.phase else {
            return;
        };
        let cart = std::mem::take(cart);
        self.refuse_out(cart, caught);
    }

    fn refuse_out(&mut self, cart: String, caught: f32) {
        let t = (1.0 - caught) * EJECT_S;
        self.phase = Phase::Ejecting { cart, t };
        self.refused_from = Some(t);
        self.hud.toast(Toast::GameFailed, self.now());
    }

    pub fn refuse(&mut self) {
        self.refusal = Some(Refusal::started(self.now()));
    }

    pub fn refusal_active(&self, now: Millis) -> bool {
        self.refusal.is_some_and(|r| r.active(now))
    }

    pub fn seat(&self) -> f32 {
        match &self.phase {
            Phase::Shelf => 0.0,
            Phase::Inserting { t, resumed, .. } => {
                if *resumed {
                    1.0
                } else {
                    (t / SEATED_AT).clamp(0.0, 1.0)
                }
            }
            Phase::Ejecting { t, .. } => 1.0 - (t / EJECT_S).clamp(0.0, 1.0),
            _ => 1.0,
        }
    }

    /// Screen Calibration's bars over its test picture, while buttons are being pressed.
    fn draw_screen_colors(&self, out: &mut Vec<Draw>) {
        if let Some(console) = self.calibrate.console() {
            self.draw_cal_bars(console, out);
        }
    }

    fn draw_cal_bars(&self, console: &crate::calibrate::Console, out: &mut Vec<Draw>) {
        let Some(faces) = &self.screen_cal_faces else {
            return;
        };
        let sliders = crate::calibrate::sliders(console.step)
            .iter()
            .map(|&label| {
                let (at, from, value) = console.shown(label);
                slot_ui::CalSlider { label, at, from, value }
            })
            .collect();
        slot_ui::ScreenCalView {
            canvas: self.canvas(),
            step: console.step,
            row: console.row,
            sliders,
            shown: console.bars(self.now() as u64),
            opening: console.opening(self.now() as u64),
            faces,
        }
        .draw(out);
    }

    pub fn draw(&self, out: &mut Vec<Draw>) {
        slot_ui::book_frame();
        slot_ui::set_clear_ground(false);
        slot_ui::theme::set_book_light(self.state.book_light);
        slot_ui::set_sgb_band(self.sgb_band());
        slot_ui::set_ps_band(self.slot_platform() == Platform::Psx);
        let face = self.ground_face();
        let ground = self.shadow_grounds.iter().find(|(f, _)| Some(*f) == face);
        slot_ui::set_shadow_ground(ground.map(|(_, g)| g.clone()), self.canvas().w);
        // Screen Calibration's test picture covers everything.
        if self.calibrate.picture().is_some() {
            // The picture opens from a line like a game's screen turning on.
            let fade = self.calibrate.console().map_or(1.0, |c| (c.opening(self.now() as u64) * 680.0 / 1000.0 / POWER_ON_S).min(1.0));
            if fade < 1.0 {
                // The menu it came from stays under the picture as that fades in.
                match self.menu_leave {
                    Some((_, row)) => self.draw_quick_page(&row, true, out),
                    None => self.draw_under_book(out),
                }
            }
            let pic = out.len();
            self.calibrate.draw(out, self.now() as u64);
            // The booklet drops off the picture as when the menu closes, the picture coming
            // into focus (Roy 19-nov).
            // The screen, bars and all, lies under the booklet: it never shows through it.
            let bars = out.len();
            self.draw_screen_colors(out);
            let _ = bars;
            crate::calibrate::squash(&mut out[pic..], fade);
            slot_ui::book_closing(out, self.now(), self.canvas().w, true, true, true);
            // The black top bar over it: "saved" after A, the volume bar.
            self.hud.draw(self.canvas(), self.now(), out);
            return;
        }
        let start = out.len();
        // Game Settings: the menu stays put under the turning-on and turning-off picture.
        if matches!(self.phase, Phase::GameSettings { .. }) && (self.screen < 1.0 || self.gs_closing.is_some()) {
            self.draw_quick_page(&self.explain_row, false, out);
        }
        if !self.draw_menu_scene(out) {
            self.draw_every(out);
        }
        // To About and back: the menu stays put, the page fades in and out over it.
        {
            let now = self.now() as u64;
            let is_about = matches!(self.phase, Phase::About);
            let (was, at) = self.about_fade.get();
            let at = if is_about != was { now } else { at };
            self.about_fade.set((is_about, at));
            let t = now.saturating_sub(at) as f32 / 150.0;
            if at != 0 && t < 1.0 {
                let k = t * t * (3.0 - 2.0 * t);
                if is_about {
                    let page: Vec<Draw> = out.drain(start..).collect();
                    self.draw_quick_page(&QuickRow::About, false, out);
                    let from = out.len();
                    out.extend(page);
                    Self::fade_draws(&mut out[from..], k);
                } else {
                    let from = out.len();
                    self.draw_about_page(out);
                    Self::fade_draws(&mut out[from..], 1.0 - k);
                }
            }
        }
        // The other menu screens (lists, keyboard, clock, Buttons) come in as one soft whole.
        let page_key = match (&self.phase, &self.list_page) {
            (Phase::QuickMenu { .. }, Some(p)) => Some(0x100 + p.kind as usize),
            (Phase::Buttons { .. }, _) => Some(0x200),
            (Phase::SetClock { .. }, _) => Some(0x300),
            _ => None,
        };
        if let Some(key) = page_key {
            let k = slot_ui::page_in(key, self.now() as u64, 1);
            if k < 1.0 {
                let w = self.canvas().w;
                for d in &mut out[start..] {
                    if matches!(d, Draw::Rect { w: rw, h, .. } if *rw >= w && *h >= OUT_H as f32) || matches!(d, Draw::Part { w: rw, h, .. } if *rw >= w && *h >= OUT_H as f32) {
                        continue;
                    }
                    Self::fade_draws(std::slice::from_mut(d), k);
                }
            }
        }
        // Back from Screen Calibration: the picture fades out over the menu.
        if matches!(self.phase, Phase::QuickMenu { .. }) {
            let now = self.now() as u64;
            let from = out.len();
            self.calibrate.draw_fade_out(out, now, POWER_OFF_S * 1000.0, |o| {
                if let Some(console) = self.calibrate.left_console(now) {
                    self.draw_cal_bars(console, o);
                }
            });
            let _ = from;
        }
        // The booklet coming back from a screen of its own is soft, and comes sharp.
        slot_ui::book_slow_blur_draw(out, self.now());
        // The booklet put away falls off the screen: to the game the slow way (soft while it
        // drops, then the game sharp), to the menu it shuts as it goes.
        if !self.shutting_down() { slot_ui::book_closing(out, self.now(), self.canvas().w, false, self.reader_away.is_some() || self.screen_menu_on() || matches!(self.phase, Phase::Polaroids { .. }), self.reader_away.is_some()); }
        // A refusal in a menu (States or Screenshots with nothing in them): its words shake no.
        let in_menu = matches!(self.phase, Phase::QuickMenu { .. }) || self.in_game_menu.is_some();
        let dx = self.refusal.map_or(0.0, |r| r.offset(self.now()));
        if in_menu && dx != 0.0 {
            let button = self.ra_button.map(|(t, _, _)| t);
            for d in &mut out[start..] {
                match d {
                    Draw::Tint { x, .. } | Draw::Slice { x, .. } => *x += dx,
                    // The achievements button shakes with its words.
                    Draw::Tex { x, tex, .. } if Some(*tex) == button => *x += dx,
                    _ => {}
                }
            }
        }
    }

    /// The main menu's page for `row` (also drawn fading out as Screen Calibration or Game
    /// Settings comes in).
    /// The menu opening from the shelf and closing back (Roy 7-dec): the slot sinks, the carts
    /// move aside and up, the picture dims and the menu grows out of the middle. True when it
    /// drew the frame.
    fn draw_menu_scene(&self, out: &mut Vec<Draw>) -> bool {
        let now = self.now() as u64;
        let is_menu = matches!(self.phase, Phase::QuickMenu { .. }) && !self.rom_manager_open();
        // Opening 360 ms, closing 300 ms (was 600 both ways, Roy 9-dec: snappier).
        let ms: f32 = if is_menu { 360.0 } else { 300.0 };
        let (was, at, last, was_shelf, animate) = self.menu_scene.get();
        let row = if let Phase::QuickMenu { row } = &self.phase { *row } else { last };
        let on_shelf = matches!(self.phase, Phase::Shelf) && self.core_picker.is_none() && self.shell_picker.is_none() && self.shots.is_none();
        let (at, animate) = if is_menu != was {
            (now, if is_menu { was_shelf } else { on_shelf })
        } else {
            (at, animate)
        };
        self.menu_scene.set((is_menu, at, row, matches!(self.phase, Phase::Shelf), animate));
        let t = now.saturating_sub(at) as f32 / ms;
        if !animate || t >= 1.0 || self.calibrate.picture().is_some() {
            return false;
        }
        // one steady glide over the whole time, so it never stops while the picture still dims
        // One run u from 0 (shelf) to 1 (menu); closing runs it backwards. The shelf goes away
        // and the picture darkens first, then the menu's words come in row by row.
        let u = if is_menu { t } else { 1.0 - t }.clamp(0.0, 1.0);
        let sm = |x: f32| {
            let x = x.clamp(0.0, 1.0);
            x * x * (3.0 - 2.0 * x)
        };
        let away = sm(u / 0.6);
        // The move itself is one plain ease-out that ends together with the words coming in, so the
        // shelf never stands still while the menu is still arriving.
        let x = (u / 0.75).clamp(0.0, 1.0);
        let e = 1.0 - (1.0 - x) * (1.0 - x);
        let fadeamt = away;
        let c = self.canvas();
        self.draw_background(out);
        let from = out.len();
        self.shelf().draw_row(c, None, 0.0, 0.0, 1.0, out);
        for d in &mut out[from..] {
            // The dark/light room behind the carts stays put and fades away, it does not slide.
            if let Draw::Mul { w, h, colour, .. } | Draw::Dim { w, h, colour, .. } | Draw::Shade { w, h, colour, .. } = d {
                if *w >= c.w && *h >= c.h {
                    let k = 1.0 - fadeamt;
                    colour[0] *= k;
                    colour[1] *= k;
                    colour[2] *= k;
                    colour[3] *= k;
                    continue;
                }
            }
            // The spotlight's light (floor pool, halos) fades out with the room, so no glow
            // stays behind at the top when the carts have gone.
            if let Draw::Light { alpha, .. } = d {
                *alpha *= 1.0 - fadeamt;
            }
            let (x, w) = match d {
                Draw::Rect { x, w, .. } | Draw::Tex { x, w, .. } | Draw::Part { x, w, .. } | Draw::Turned { x, w, .. } | Draw::Tint { x, w, .. } | Draw::Shade { x, w, .. } | Draw::Light { x, w, .. } | Draw::Dim { x, w, .. } | Draw::Mul { x, w, .. } | Draw::Slice { x, w, .. } => (*x, *w),
                _ => continue,
            };
            let side = x + w / 2.0 - c.w / 2.0;
            // a whole cart moves by the same amount, whichever of its parts this is
            let dx = if side.abs() > 125.0 { side.signum() * 170.0 * e } else { 0.0 };
            Self::shift_draw(d, dx, -380.0 * e);
        }
        let from = out.len();
        self.draw_idle_slot(out);
        for d in &mut out[from..] {
            Self::shift_draw(d, 0.0, 150.0 * e);
        }
        let from = out.len();
        slot_ui::set_clear_ground(true);
        self.draw_quick_page(&row, false, out);
        let m = ((u - 0.5) / 0.5).clamp(0.0, 1.0) * 1.5;
        for d in &mut out[from..] {
            let (y, h, wide) = match d {
                Draw::Rect { y, h, w, .. } => (*y, *h, *w >= c.w && *h >= OUT_H as f32),
                Draw::Tex { y, h, .. } | Draw::Part { y, h, .. } | Draw::Tint { y, h, .. } | Draw::Shade { y, h, .. } | Draw::Slice { y, h, .. } => (*y, *h, false),
                _ => continue,
            };
            if wide {
                // the dark see-through layer follows the shelf going away
                Self::fade_draws(std::slice::from_mut(d), fadeamt);
                continue;
            }
            // later rows start later
            let p = sm(m - 0.5 * (y + h / 2.0) / OUT_H as f32);
            Self::shift_draw(d, 0.0, 14.0 * (1.0 - p));
            Self::fade_draws(std::slice::from_mut(d), p);
        }
        true
    }

    fn shift_draw(d: &mut Draw, dx: f32, dy: f32) {
        match d {
            Draw::Rect { x, y, .. } | Draw::Tex { x, y, .. } | Draw::Part { x, y, .. } | Draw::Turned { x, y, .. } | Draw::Tint { x, y, .. } | Draw::Shade { x, y, .. } | Draw::Light { x, y, .. } | Draw::Dim { x, y, .. } | Draw::Mul { x, y, .. } | Draw::Slice { x, y, .. } | Draw::Tilt { x, y, .. } => {
                *x += dx;
                *y += dy;
            }
            _ => {}
        }
    }

    fn draw_quick_page(&self, row: &QuickRow, under: bool, out: &mut Vec<Draw>) {
        if under {
            slot_ui::set_clear_ground(!self.rom_manager_open());
            // The shelf's carts and slot have moved away: only its wallpaper stays under the menu.
            if self.rom_manager_open() {
                self.draw_under_book(out);
            } else {
                self.draw_background(out);
            }
        }
                QuickMenu {
                row: *row,
                hidden: &self.hidden_rows(),
                nearby: &self.quick_nearby,
                joined: self.joined().1,
                signal: self.joined_seen().map_or(0, |s| bars(s.signal)),
                texts: &self.quick_texts,
                names: &self.quick_names,
                busy: self.bt_busy.as_ref().and_then(|mac| {
                    let (mine, other) = self.bt_split();
                    mine.iter()
                        .position(|d| &d.mac == mac)
                        .map(|k| QuickRow::BT_MINE[k])
                        .or_else(|| other.iter().position(|d| &d.mac == mac).map(|k| QuickRow::BT_OTHER[k]))
                }),
                busy_too: None,
                bt_connected: self.bt_device(*row).is_some_and(|d| d.connected),
                title: self.quick_title.filter(|_| row.page() == QuickRow::NET_DETAILS),
                now: self.now(),
                values: {
                    self.set_slider_levels();
                    QuickRow::ALL.map(|r| self.quick_value(r))
                },
                clock: self.quick_clock_faces,
                network: self.quick_network_faces,
                zone: self.quick_zone_faces,
                // Each page has at most one locked row: Gameplay's Achievements without a login.
                locked: if row.page() == QuickRow::SLEEP {
                    (!self.ra_login()).then_some(QuickRow::RaToggle)
                } else if row.page() == QuickRow::GAME {
                    (!self.state.vibration).then_some(QuickRow::Rumble)
                } else if row.page() == QuickRow::GENERAL {
                    (self.state.favorite_mark == FavoriteMark::Off).then_some(QuickRow::FavoriteGold)
                } else if !self.state.home_wifi_enabled {
                    Some(QuickRow::AutoTime)
                } else if self.joined().1 == slot_ui::Joined::NotConnected {
                    Some(QuickRow::ConnectedTo)
                } else {
                    self.state.auto_time.then_some(QuickRow::DateTime)
                },
                locked_too: None,
                locked_rows: if row.page() == QuickRow::GENERAL_SCREEN && !self.state.night_shift {
                    &QuickRow::NIGHT_ROWS
                } else {
                    &[]
                },
                wallpaper: self.quick_wallpaper_faces,
                faces: self.quick_menu_faces.as_ref(),
                ground: self.menu_ground(),
                palette: self.quick_palette_faces,
                gba_bezel: self.quick_bezel_faces[bezel_slot(Platform::Gba)],
                gb_bezel: self.quick_bezel_faces[bezel_slot(Platform::Gb)],
                gbc_bezel: self.quick_bezel_faces[bezel_slot(Platform::Gbc)],
                bezel: None,
                over_game: false,
                canvas: self.canvas(),
                ink: self.menu_ink(),
                first: self.menu_first(*row, &self.hidden_rows()),
                named_as: if self.state.gb_palettes {
                    &[]
                } else {
                    &[(QuickRow::GbShader, QuickRow::GbcShader)]
                },
            }
            .draw(out)
    }

    fn draw_every(&self, out: &mut Vec<Draw>) {
        match &self.shots {
            Some(view) if !self.capturing && !self.shutting_down() => {
                self.draw_shots(view, out);
                if !self.shot_pending {
                    self.hud.draw(self.canvas(), self.now(), out);
                }
            }
            _ => self.draw_screen(out),
        }
        if let (false, Some(at)) = (self.capturing, self.shot_flash) {
            let t = self.now().saturating_sub(at) as f32 / SHOT_FLASH_MS as f32;
            if t < 1.0 {
                let alpha = 0.9 * (1.0 - t) * (1.0 - t);
                out.push(Draw::Rect {
                    x: 0.0,
                    y: 0.0,
                    w: self.canvas().w,
                    h: OUT_H as f32,
                    colour: [1.0, 1.0, 1.0, alpha],
                });
            }
        }
    }

    fn draw_screen(&self, out: &mut Vec<Draw>) {
        if self.capturing {
            out.push(Draw::Game);
            return;
        }
        if let Some(tex) = self.resume_picture {
            if !(matches!(self.phase, Phase::Playing { .. }) && self.game_ready) {
                out.push(Draw::Tex {
                    x: 0.0,
                    y: 0.0,
                    w: self.canvas().w,
                    h: OUT_H as f32,
                    tex,
                    alpha: 1.0,
                });
                return;
            }
        }
        // An open booklet stays as it is while it powers down (Roy 22-nov, as the reader).
        let book_up = self.reader.is_some() || self.in_game_menu.is_some() || matches!(self.phase, Phase::QuickMenu { .. });
        if self.shutting_down() && !book_up {
            out.push(Draw::Rect {
                x: 0.0,
                y: 0.0,
                w: self.canvas().w,
                h: OUT_H as f32,
                colour: [0.0, 0.0, 0.0, 1.0],
            });
            // Straight to black: no words while it powers down.
            return;
        }
        match &self.phase {
            Phase::SetClock {
                picker, from_menu, ..
            } => {
                self.draw_under_book(out);
                let (line, hint) = match self.clock_faces {
                    Some((line, hint)) => (Some(line), Some(hint)),
                    None => (None, None),
                };
                let back = self
                    .quick_menu_faces
                    .as_ref()
                    .filter(|_| *from_menu)
                    .map(|f| f.legend[0]);
                picker.draw(
                    self.canvas(),
                    self.menu_ground(),
                    self.menu_ink(),
                    line,
                    hint,
                    back,
                    out,
                );
                return;
            }
            Phase::QuickMenu { .. } if self.rom_manager_open() => {
                // GRAVY Manager lies on the menu ground like the other menu pages (Roy 6-dec).
                slot_ui::draw_menu_ground(self.canvas(), self.menu_ground(), self.menu_ink(), out)
            }
            Phase::QuickMenu { row } => self.draw_quick_page(row, true, out),
            Phase::Shelf if self.sgb_zoom().is_some() => {
                self.draw_sgb_zoom(self.sgb_zoom().unwrap_or(1.0), self.shelf_at, out)
            }
            Phase::Ejecting { .. } if self.sgb_unzoom().is_some() => {
                if let Some((s, shelf)) = self.sgb_unzoom() {
                    // The zoom in reverse: the clear Super Game Boy 2's band first fades back
                    // into its cart with the camera still, as it came (Roy: fading while the
                    // camera already moved glitched). Then off, the shelf going up first; a soft
                    // landing on the SNES.
                    let hold = if self.sgb_model() == Some(slot_ui::SgbModel::Sgb2) {
                        SGB_UNZOOM_FADE
                    } else {
                        0.0
                    };
                    let c = ((s - hold) / (1.0 - hold)).clamp(0.0, 1.0);
                    let e = (1.0 - c) * (1.0 - c);
                    let come = (1.0 - c / 0.6).clamp(0.0, 1.0).powi(2);
                    let u = match hold > 0.0 {
                        true => 1.0 - (1.0 - SGB_CAMERA_PART) * (s / hold).min(1.0),
                        false => 1.0 - s,
                    };
                    self.draw_sgb_camera(e, come, u, shelf, out)
                }
            }
            Phase::Shelf => {
                self.draw_background(out);
                match (self.core_picker_shown(), self.selected_stem()) {
                    _ if self.shell_picker.is_some() => {
                        // The studio: the shelf parts around the cart and fades as it lifts.
                        let picker = self.shell_picker.as_ref().unwrap();
                        let open = ease(picker.openness(self.now()));
                        self.shelf().draw_row(
                            self.canvas(),
                            Some(&picker.stem),
                            0.0,
                            open,
                            1.0 - open,
                            out,
                        );
                        self.draw_idle_slot(out);
                        draw_slot_name(
                            self.canvas(),
                            self.shelf_platform,
                            self.slot_name_alpha() * (1.0 - open),
                            self.shelf_ink().text,
                            out,
                        );
                        slot_ui::draw_slot_title(
                            self.canvas(),
                            self.shelf_title,
                            self.title_alpha() * (1.0 - open),
                            self.shelf_ink().text,
                            out,
                        );
                    }
                    (Some(picker), Some(stem)) => {
                        // As the studio: the shelf parts and fades whole under the page's
                        // ground, no carts left see-through at the sides (Roy 2026-11-07).
                        let open = ease(picker.openness(self.now()));
                        self.shelf().draw_row(
                            self.canvas(),
                            Some(stem),
                            0.0,
                            open,
                            1.0 - open,
                            out,
                        );
                        self.draw_idle_slot(out);
                    }
                    _ => {
                        let leaving = self.shelf_leaving.filter(|i| *i != self.shelf_at);
                        if let Some((_, old)) = leaving.and_then(|i| self.shelves.get(i)) {
                            old.draw_row(self.canvas(), None, 0.0, 0.0, 1.0, out);
                        }
                        self.shelf()
                            .draw_row(self.canvas(), None, self.shelf_shake(), 0.0, 1.0, out);
                        self.draw_idle_slot(out);
                        draw_slot_name(
                            self.canvas(),
                            self.shelf_platform,
                            self.slot_name_alpha(),
                            self.shelf_ink().text,
                            out,
                        );
                        slot_ui::draw_slot_title(
                            self.canvas(),
                            self.shelf_title,
                            self.title_alpha(),
                            self.shelf_ink().text,
                            out,
                        );
                    }
                }
                // Over the Super Game Boy the shelf is all SGB: no console band, no clock.
                if !self.sgb_band() {
                    draw_footer(
                        self.canvas(),
                        self.battery,
                        self.battery_percent,
                        self.bolt,
                        self.shelf_clock,
                        self.wifi_shown(self.wifi),
                        footer_ink(self.slot_light()),
                        out,
                    );
                }
            }
            Phase::Buttons { page } => {
                self.draw_under_book(out);
                slot_ui::ButtonsHelp {
                    page: *page,
                    faces: self.buttons_faces.as_ref(),
                    ground: self.menu_ground(),
                    canvas: self.canvas(),
                    ink: self.book_ink(),
                    now: self.now(),
                }
                .draw(out);
                return;
            }
            // Its test picture covers everything; see `draw`.
            Phase::ScreenColors => {}
            // The console's own menu is painted into its picture; nothing over it.
            Phase::GameSettings { .. } => {
                if self.screen > 0.0 {
                    out.push(Draw::Game);
                }
                return;
            }
            Phase::ScreenColorsPage => {
                self.draw_under_book(out);
                let Some(faces) = &self.screen_cal_faces else { return };
                self.explain_drawn.set(true);
                let row = self.explain_row;
                let page = slot_ui::BookPage {
                    canvas: self.canvas(),
                    ink: self.book_ink(),
                    chapter: slot_ui::book_chapter(row, false),
                    head: slot_ui::BookHead::None,
                    over_game: false,
                    now: self.now(),
                    key: 0xca1,
                    depth: 2,
                    tabbed: false,
                    sheet: 0,
                };
                let cx = page.begin(out);
                // As the manual's "How to" pages (Game Settings A, Calibration A).
                let (howto, book) = match row {
                    QuickRow::Screen => (&slot_ui::GAME_HOWTO, faces.explain.get(1).unwrap_or(&faces.book)),
                    _ => (&slot_ui::CAL_HOWTO, &faces.book),
                };
                slot_ui::draw_howto(out, self.canvas().centred(640.0).round(), howto, book, page.ink());
                page.finish(out, cx, None, &[]);
                return;
            }
            Phase::About if false && !self.about_book.is_empty() => {
                self.draw_under_book(out);
                // The booklet's colophon (v1.4 experiment): no picture, the credits as text.
                let page = slot_ui::BookPage {
                    canvas: self.canvas(),
                    ink: self.book_ink(),
                    chapter: slot_ui::book_chapter(QuickRow::About, false),
                    head: slot_ui::BookHead::Row(QuickRow::About),
                    over_game: false,
                    now: self.now(),
                    key: 0xab0,
                    depth: 1,
                    tabbed: false,
                    sheet: 0,
                };
                let cx = page.begin(out);
                if self.about_sheet_open > 0 {
                    // The type sheet: grey tag on the left, the sample beside it.
                    let (m, _) = page.margins();
                    let x0 = m + slot_ui::BookPage::INSET - 1.0;
                    let mut y = page.row_top(0) + 2.0;
                    for (pair, line) in self.about_sheet.chunks(2).zip(slot_ui::SHEET_LINES) {
                        let [tag, sample] = pair else { continue };
                        if line.0 != self.about_sheet_open {
                            continue;
                        }
                        page.text(out, *sample, x0 + 104.0, y, false);
                        page.text(out, *tag, x0, y + sample.2 as f32 * 0.79 - tag.2 as f32 * 0.79, true);
                        y += (sample.2 as f32 / 1.4 * 1.14).round() + 1.0;
                    }
                    let back: Vec<(TexId, u32)> = self.buttons_faces.as_ref().map(|f| vec![f.legend[0]]).unwrap_or_default();
                    page.finish(out, cx, None, &back);
                    return;
                }
                // As the manual (About B): SPECIFICATIONS, a rule, the rows with a grey line
                // under each; CREDITS, a rule, the credits.
                let book = &self.about_book;
                let n = slot_ui::ABOUT_ROWS;
                let ink = page.ink();
                let ox = self.canvas().centred(640.0).round();
                let (l, r) = (ox + slot_ui::MANUAL_LEFT, ox + slot_ui::MANUAL_RIGHT);
                let put = |out: &mut Vec<Draw>, f: (TexId, u32, u32), x: f32, base: f32, c: [f32; 4]| {
                    let px = f.2 as f32 / 1.5;
                    out.push(Draw::Tint { x: x - 1.0, y: base - (px * 1.1).round(), w: f.1 as f32, h: f.2 as f32, tex: f.0, colour: c });
                };
                let red = slot_ui::MANUAL_RED;
                if let Some(&f) = book.get(2 * n) {
                    put(out, f, l, 92.0, red);
                }
                out.push(Draw::Rect { x: l, y: 100.0, w: r - l, h: 1.0, colour: ink.text });
                let mut y = 126.0;
                for i in 0..n {
                    let (Some(&name), Some(&value)) = (book.get(2 * i), book.get(2 * i + 1)) else { continue };
                    if value.1 <= 10 {
                        continue;
                    }
                    put(out, name, l, y, ink.text);
                    put(out, value, ox + 220.0, y, ink.text);
                    out.push(Draw::Rect { x: l, y: y + 10.0, w: r - l, h: 1.0, colour: [190.0 / 255.0, 190.0 / 255.0, 186.0 / 255.0, 1.0] });
                    y += 30.0;
                }
                if let Some(&f) = book.get(2 * n + 1) {
                    put(out, f, l, y + 14.0, red);
                }
                out.push(Draw::Rect { x: l, y: y + 22.0, w: r - l, h: 1.0, colour: ink.text });
                for (k, &line) in book[2 * n + 2..].iter().enumerate() {
                    put(out, line, l, y + 44.0 + 17.0 * k as f32, ink.text);
                }
                slot_ui::manual_page_no(18);
                let back: Vec<(TexId, u32)> = self.buttons_faces.as_ref().map(|f| vec![f.legend[0]]).unwrap_or_default();
                page.finish(out, cx, None, &back);
                return;
            }
            Phase::About => {
                self.draw_about_page(out);
                return;
            }
            Phase::Inserting { cart, resumed, .. } => {
                if !resumed {
                    self.draw_background(out);
                    self.shelf().draw_row(
                        self.canvas(),
                        Some(cart),
                        0.0,
                        self.recede(cart),
                        1.0,
                        out,
                    );
                }
                self.chrome(cart, 0.0, out);
                // The Super Game Boy goes in with the clock still showing: it goes as the camera
                // closes in.
                if self.sgb_seated() {
                    self.draw_shelf_footer(out);
                }
            }
            Phase::Ejecting { .. }
                if self.framed_panel()
                    && (self.layout() == Layout::Framed || self.screen > 0.0) =>
            {
                self.draw_powering(out)
            }
            Phase::Playing { .. } if self.framed_panel() && self.screen < 1.0 => {
                self.draw_powering(out)
            }
            Phase::Ejecting { cart, .. } => {
                self.draw_background(out);
                self.shelf()
                    .draw_row(self.canvas(), Some(cart), 0.0, self.recede(cart), 1.0, out);
                self.chrome(cart, 0.0, out);
                // The Super Game Boy comes out under the clock the camera pulled back to.
                if cart == slot_store::SGB_STEM {
                    self.draw_shelf_footer(out);
                }
            }
            Phase::Playing { cart } if self.screen < 1.0 => {
                self.draw_background(out);
                self.chrome(cart, 0.0, out);
            }
            Phase::Playing { .. } => self.push_game(out),
            // Save States on the console itself: the saved picture is the game's frame, its
            // window drawn into it (save_window), so the screen's look goes over both.
            Phase::Polaroids { .. } => self.push_game(out),
            Phase::Doze { .. } => {
                out.push(Draw::Rect {
                    x: 0.0,
                    y: 0.0,
                    w: self.canvas().w,
                    h: OUT_H as f32,
                    colour: [0.0, 0.0, 0.0, 1.0],
                });
                return;
            }
        }
        if let (Some(page), Phase::Playing { .. }, true) = (self.reader, &self.phase, self.screen >= 1.0) {
            self.menu_fade.set((None, 0, None));
            self.push_game(out);
            out.push(Draw::Blur { amount: self.reader_blur() });
            // The menu fades out behind the booklet as that comes in.
            let age = self.now().saturating_sub(self.reader_since) as f32;
            if let (true, Some(row)) = (false && self.reader_from_menu && age < READER_MENU_HOLD_MS + READER_MENU_FADE_MS, self.in_game_menu) {
                let from = out.len();
                self.draw_in_game_menu(row, out);
                let a = 1.0 - ((age - READER_MENU_HOLD_MS) / READER_MENU_FADE_MS).clamp(0.0, 1.0);
                Self::fade_draws(&mut out[from..], a);
            }
            let from = out.len();
            self.draw_reader(page, out);
            Self::sim_zoom(&mut out[from..]);
            // Print look: a hair of softness over the paper, covers included (Roy 26-nov).
            // (print-look pass off: a second full-screen blur per frame made the booklets slow on the console)
            return;
        }
        if let (Some(_), Phase::Playing { .. }, true) = (self.ra_view, &self.phase, self.screen >= 1.0) {
            if self.in_game_menu_shown().is_some() && (self.ra_cover > 0 || self.ra_tex.is_some()) {
                self.menu_fade.set((None, 0, None));
                self.push_game(out);
                out.push(Draw::Blur { amount: self.reader_blur() });
                let from = out.len();
                self.draw_ra_booklet(out);
                Self::sim_zoom(&mut out[from..]);
                // (print-look pass off: a second full-screen blur per frame made the booklets slow on the console)
                return;
            }
        }
        // (the cheats are the console's own menu now, see screen_menu)
        let page: Option<(usize, usize)> = None;
        if let (Some((sel, first)), Phase::Playing { .. }, true) =
            (page, &self.phase, self.screen >= 1.0)
        {
            let on: Vec<bool> = self.cheats.iter().map(|c| c.on).collect();
            slot_ui::CheatPage {
                sel,
                first,
                on: &on,
                faces: self.cheat_faces.as_ref(),
                canvas: self.canvas(),
                ink: self.menu_ink(),
                now: self.now(),
            }
            .draw(out);
        } else if let (Some(row), Phase::Playing { .. }, true, false) =
            (self.in_game_menu_shown(), &self.phase, self.screen >= 1.0, self.screen_menu_on())
        {
            let a = self.menu_fade_in(Some(row));
            let from = out.len();
            self.draw_in_game_menu(row, out);
            if a < 1.0 {
                Self::fade_draws(&mut out[from..], a);
            }
        } else if let (Some((row, a)), Phase::Playing { .. }, true) =
            (self.menu_fade_out(), &self.phase, self.screen >= 1.0)
        {
            let from = out.len();
            self.draw_in_game_menu(row, out);
            Self::fade_draws(&mut out[from..], a);
        }
        // The struck trophy over the game is the console's own now (console_marks).
        if let Some(picker) = self.core_picker_shown() {
            self.draw_core_picker(&picker, out);
        }
        if let Some(picker) = &self.shell_picker {
            self.draw_shell_picker(picker, out);
        }
        if let Some(search) = &self.label_search {
            self.draw_label_search(search, out);
        }
        if let Some(page) = &self.list_page {
            self.draw_list_page(page, out);
        }
        if let Some(menu) = self.game_menu {
            self.draw_game_menu(menu, out);
        }
        if !self.shot_pending {
            // Over the game, a toast is the console's own tab in the picture (console_marks).
            let in_picture = self.toast_in_picture();
            self.hud.draw_over_game(self.canvas(), self.now(), out, !in_picture);
        }
    }

    /// The in-game menu's page for `row`, over the game.
    /// Fades what was drawn from `from` on to `a`.
    fn fade_draws(draws: &mut [Draw], a: f32) {
        for d in draws {
            match d {
                Draw::Rect { colour, .. } | Draw::Tint { colour, .. } | Draw::Shade { colour, .. } | Draw::Slice { colour, .. } => colour[3] *= a,
                Draw::Tex { alpha, .. } | Draw::Part { alpha, .. } => *alpha *= a,
                _ => {}
            }
        }
    }

    /// The in-game menu as it comes in: 0 to 1 over MENU_FADE_MS from when it appeared (it
    /// also notes a menu that just went, to fade it out).
    fn menu_fade_in(&self, shown: Option<QuickRow>) -> f32 {
        let now = self.now();
        let (last, since, leaving) = self.menu_fade.get();
        let (since, leaving) = match (last, shown) {
            (None, Some(_)) => (now, None),
            _ => (since, leaving),
        };
        self.menu_fade.set((shown, since, leaving));
        let t = (now.saturating_sub(since) as f32 / MENU_FADE_MS).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    /// The menu that just went, fading out.
    fn menu_fade_out(&self) -> Option<(QuickRow, f32)> {
        let now = self.now();
        let (last, since, leaving) = self.menu_fade.get();
        let mut leaving = leaving;
        if let (Some(row), true) = (last, self.reader.is_none()) {
            leaving = Some((row, now));
        }
        self.menu_fade.set((None, since, leaving));
        let (row, at) = leaving?;
        let t = now.saturating_sub(at) as f32 / MENU_FADE_MS;
        (t < 1.0).then(|| (row, (1.0 - t) * (1.0 - t)))
    }

    fn draw_in_game_menu(&self, row: QuickRow, out: &mut Vec<Draw>) {
            let hidden = self.in_game_hidden();
            // A Game Boy game in its own colors has the GBC's LCD Filter, not the Dot Matrix.
            let shader = match self.playing_row(QuickRow::Shader) {
                QuickRow::GbShader if !self.palette_live => QuickRow::GbcShader,
                row => row,
            };
            let mut named_as = vec![(QuickRow::Shader, shader)];
            // One rule: a row with nothing to open is faded and A shakes no, and says so
            // (not while it is still being looked for: the spinner shows then).
            let mut empty_rows = Vec::new();
            if !self.man_ready() {
                empty_rows.push(QuickRow::Instructions);
                if !self.man_busy {
                    named_as.push((QuickRow::Instructions, QuickRow::NoInstructions));
                }
            }
            if self.cheats.is_empty() {
                empty_rows.push(QuickRow::Cheats);
                if !self.cheats_busy {
                    named_as.push((QuickRow::Cheats, QuickRow::NoCheats));
                }
            }
            if self.no_states() {
                empty_rows.push(QuickRow::States);
                named_as.push((QuickRow::States, QuickRow::NoStates));
            }
            QuickMenu {
                row,
                hidden: &hidden,
                nearby: &[],
                joined: slot_ui::Joined::NotConnected,
                signal: 0,
                texts: &[],
                names: &[],
                busy: (!self.man_ready() && self.man_busy).then_some(QuickRow::Instructions),
                busy_too: (self.cheats.is_empty() && self.cheats_busy).then_some(QuickRow::Cheats),
                bt_connected: false,
                title: None,
                now: self.now(),
                named_as: &named_as,
                values: {
                    self.set_slider_levels();
                    QuickRow::ALL.map(|r| self.quick_value(r))
                },
                clock: None,
                network: None,
                zone: None,
                locked: None,
                locked_too: None,
                locked_rows: &empty_rows,
                wallpaper: None,
                faces: self.quick_menu_faces.as_ref(),
                ground: None,
                palette: self.quick_palette_faces,
                gba_bezel: None,
                gb_bezel: None,
                gbc_bezel: None,
                bezel: self.quick_bezel_faces[bezel_slot(self.playing_platform())],
                over_game: true,
                canvas: self.canvas(),
                ink: slot_ui::theme::DARK,
                first: self.menu_first(row, &hidden),
            }
            .draw(out);
            if let (true, Some((tex, w, h))) = (Self::ra_capable() && row.page() == QuickRow::PLAY.as_slice(), self.ra_button) {
                let y = slot_ui::BUTTON_TOP;
                // Cheats on: achievements wait, and the button is off: see-through at rest
                // (its chosen look is drawn faint in the face itself), Roy 2026-11-12.
                let alpha = if (Self::ra_paused() || !Self::ra_on()) && !self.ra_button_chosen() { 0.45 } else { 1.0 };
                out.push(Draw::Tex { x: self.canvas().centred(w as f32), y, w: w as f32, h: h as f32, tex, alpha });
            }
            // The settings pages fill the screen; only the centred menu leaves room for the
            // battery and clock.
            if row.centred() {
                slot_ui::draw_corners(
                    self.canvas(),
                    self.battery,
                    self.battery_percent,
                    self.hud_bolt,
                    self.shelf_clock,
                    self.wifi_shown(self.hud_wifi),
                    out,
                );
                if let (true, Some([menu, _])) = (self.cheat_icon_shown(), self.cheat_badges) {
                    let x = slot_ui::corner_clock_end(self.shelf_clock) + MENU_BADGE_GAP;
                    slot_ui::draw_cheat_badge_in_menu(x, menu, out);
                }
            }
    }

    pub fn screen_shake(&self) -> f32 {
        self.shake_at(self.now())
    }

    pub fn shake_at(&self, now: Millis) -> f32 {
        self.shake_when(matches!(self.phase, Phase::Playing { .. }), now)
    }

    pub fn shelf_shake(&self) -> f32 {
        self.shake_when(
            self.on_shelf() && self.core_picker.is_none() && self.shell_picker.is_none(),
            self.now(),
        )
    }

    fn shake_when(&self, mine: bool, now: Millis) -> f32 {
        if !mine {
            return 0.0;
        }
        self.refusal.map_or(0.0, |r| r.offset(now))
    }

    fn push_game(&self, out: &mut Vec<Draw>) {
        if self.game_visible() {
            out.push(Draw::Game);
        }
    }

    fn chrome(&self, stem: &str, dim: f32, out: &mut Vec<Draw>) {
        let Some((cart, face)) = self.shelf().find(stem) else {
            return;
        };
        let (rest, scale) = self.shelf().selected_at(self.canvas());
        let (lift, turn) = self.shelf().selected_play();
        slot_ui::set_rest_pose(lift, turn);
        SlotChrome {
            cart,
            face,
            rest,
            scale,
            seat: self.seat(),
            alert: None,
            dim,
            screen: self.screen,
            game: self.game_ready,
            over: !matches!(
                &self.phase,
                Phase::Inserting { resumed: true, .. }
                    | Phase::Playing { .. }
                    | Phase::Ejecting { .. }
            ),
            behind: self.shelf().behind(stem),
            slot: self.slot_faces(),
            canvas: self.canvas(),
            // Every cart seats with its top level with the slot's top edge, a Game Boy or
            // Game Boy Color pak a little deeper in its slot (Roy).
            lift: match cart.platform {
                Platform::Gb | Platform::Gbc if self.slot_perched() => {
                    slot_ui::GB_SEAT_LIFT - slot_ui::GB_SINK_SHALLOW
                }
                Platform::Gb | Platform::Gbc => slot_ui::GB_SEAT_LIFT - slot_ui::GB_SINK,
                _ => slot_ui::GB_SEAT_LIFT,
            },
            lid: self
                .nes_lids
                .filter(|_| cart.platform == Platform::Nes)
                .map(|l| {
                    l[match (self.originals(), self.tv_slot_case()) {
                        _ if self.fav_gold().is_some() => 4,
                        (true, 1) => 0,
                        (true, 2) => 3,
                        (true, _) => 2,
                        (false, _) => usize::from(self.light()),
                    }]
                }),
            light: self.slot_light(),
            ejecting: matches!(self.phase, Phase::Ejecting { .. }) && self.refused_from.is_none(),
            power: self.power_switch(),
            perched: self
                .perch_shadows
                .filter(|_| self.slot_perched())
                .map(|t| t[slot_ui::mould_of(cart).index()]),
            drop: self.shelf().drop_face(slot_ui::mould_of(cart)),
            ps: self.ps_atlas[self.ps_case()].or(self.ps_atlas[0]).filter(|_| cart.platform == Platform::Psx),
            ps_rest: self.ps_case() != 0 && self.ps_atlas[self.ps_case()].is_some(),
        }
        .draw(out);
    }

    /// A cart the console would not play says so in the black bar on top, long enough to read.
    pub fn alert_visible(&self) -> bool {
        self.hud.said(self.now()) == Some(Toast::GameFailed)
    }

    pub fn set_perch_shadows(&mut self, faces: [TexId; Mould::ALL.len()]) {
        self.perch_shadows = Some(faces);
    }

    pub fn set_core_interior_face(&mut self, interior: TexId) {
        self.core_interior_face = Some(interior);
    }

    pub fn set_core_board_faces(&mut self, board: TexId, lid: TexId, lid_small: TexId) {
        self.core_board_face = Some(board);
        self.core_lid_face = Some(lid);
        self.core_lid_small_face = Some(lid_small);
        self.core_faces_for = self.selected_cart().map(|c| (c.platform, c.stem.clone()));
    }

    pub fn set_core_part_faces(
        &mut self,
        sockets: Vec<TexId>,
        chips: Vec<TexId>,
        blank: TexId,
        shadow: TexId,
    ) {
        self.core_socket_faces = sockets;
        self.core_chip_faces = chips;
        self.core_blank_chip_face = Some(blank);
        self.core_chip_shadow_face = Some(shadow);
    }

    pub fn set_core_legend_faces(&mut self, faces: Vec<(TexId, u32, u32)>) {
        self.core_legend_faces = faces;
    }

    pub fn set_link_menu_faces(&mut self, faces: Vec<(TexId, u32, u32)>) {
        self.link_menu_faces = faces;
    }

    pub fn set_link_linked_face(&mut self, face: (TexId, u32, u32)) {
        self.link_linked_face = Some(face);
    }

    pub fn set_link_step_faces(&mut self, faces: Vec<(TexId, u32, u32)>) {
        self.link_step_faces = faces;
    }

    pub fn set_link_fail_faces(&mut self, faces: Vec<(TexId, u32, u32)>) {
        self.link_fail_faces = faces;
    }

    pub fn set_link_legend_faces(&mut self, faces: Vec<(TexId, u32)>) {
        self.link_legend_faces = faces;
    }

    pub fn set_link_sprites(&mut self, sprites: LinkSprites) {
        self.link_sprites = Some(sprites);
    }

    pub fn set_link_shot(&mut self, tex: Option<TexId>) {
        self.link_shot = tex;
    }

    /// Which of the slot sets is on the shelf now, for the link screen's port.
    pub fn slot_set(&self) -> usize {
        self.slot_index()
    }

    pub fn link_port_tex(&self) -> Option<TexId> {
        self.link_sprites.as_ref().map(|s| s.port.tex)
    }

    pub fn set_link_port(&mut self, tex: TexId) {
        if let Some(sprites) = &mut self.link_sprites {
            sprites.port.tex = tex;
        }
    }

    pub fn link_sprites_ready(&self) -> bool {
        self.link_sprites.is_some()
    }

    /// The first row to show for `row`'s page, remembering it for the next frame.
    fn menu_first(&self, row: QuickRow, hidden: &[QuickRow]) -> usize {
        let page = row.page()[0].index();
        let (last_page, prev) = self.menu_scroll.get();
        let prev = if last_page == page { prev } else { 0 };
        let first = slot_ui::quick_first(row, hidden, prev);
        self.menu_scroll.set((page, first));
        first
    }

    fn core_picker_shown(&self) -> Option<CorePicker> {
        self.core_picker.filter(|p| !p.waiting())
    }

    fn draw_core_picker(&self, picker: &CorePicker, out: &mut Vec<Draw>) {
        let now = self.now();
        if let Some(stem) = self.selected_stem() {
            if let Some((cart, face)) = self.shelf().find(stem) {
                if matches!(cart.platform, Platform::Gb | Platform::Gbc) {
                    self.draw_handheld_core_picker(picker, slot_ui::mould_of(cart), face, now, out);
                    return;
                }
            }
        }
        let progress = picker.openness(now);
        let lift = lift_of(progress);
        let (rest, scale) = self.shelf().selected_at(self.canvas());
        let (rest_lift, rest_turn) = self.shelf().selected_play();
        let shelf = shelf_cart_at(rest, scale);
        let board = board_from(self.canvas(), shelf, progress);
        // The lid leaves the shelf from where the cart stood (popped up, turned as it breathed)
        // and, held up, breathes the same way.
        let shelf = Placed {
            y: shelf.y - rest_lift * (1.0 - lift),
            ..shelf
        };
        let held = picker.held_for(now);
        let calm = (held / 0.6).clamp(0.0, 1.0);
        let phase = std::f32::consts::TAU * held / LID_SWAY_S;
        // The open cart floats too, a beat behind the lid, as if both hang in water (Roy, xe1).
        // Smooth, not in whole pixels: stepping a pixel at a time it looked stiff next to the
        // shelf's and the studio's cart (Roy 2026-11-13). Sockets and chip ride along with it.
        let float = BOARD_BOB * (1.0 - (2.0 * phase - BOARD_LAG).cos()) * 0.5 * calm;
        let board = Placed {
            y: board.y - float,
            ..board
        };
        let lid_pose = || {
            let (lid, turn) = lid_from(self.canvas(), shelf, progress);
            let lid = Placed {
                y: lid.y - LID_BOB * (1.0 - (2.0 * phase).cos()) * 0.5 * calm,
                ..lid
            };
            (lid, turn + rest_turn * (1.0 - lift) + LID_SWAY * phase.sin() * calm)
        };
        let zoom = board_zoom(board);
        let ready = self.core_faces_ready();
        // The studios' flat ground, coming up as the lid lifts.
        let light = self.light_ground();
        let ground = slot_ui::theme::menu_flat(light);
        out.push(Draw::Rect {
            x: 0.0,
            y: 0.0,
            w: self.canvas().w,
            h: OUT_H as f32,
            colour: [ground[0], ground[1], ground[2], ground[3] * lift],
        });

        if let (Some(stem), true) = (self.selected_stem(), ready) {
            // Its shadow on the studio ground, further and softer the higher it floats.
            self.shelf().draw_drop(
                stem,
                board,
                board.w / CART_W as f32,
                (BOARD_DROP_RISE + float * 3.0) * lift,
                lift,
                out,
            );
        }
        if ready {
            if let Some(tex) = self.core_interior_face {
                out.push(Draw::Tex {
                    x: board.x,
                    y: board.y,
                    w: board.w,
                    h: board.h,
                    tex,
                    alpha: 1.0,
                });
            }
            if let Some(tex) = self.core_board_face {
                out.push(Draw::Tex {
                    x: board.x,
                    y: board.y,
                    w: board.w,
                    h: board.h,
                    tex,
                    alpha: 1.0,
                });
            }
            for (side, core) in picker.choices().iter().copied().enumerate() {
                let Some(tex) = self.core_socket_faces.get(core.index()).copied() else {
                    continue;
                };
                let (x, y) = on_board(board, SOCKET_U[side], SOCKET_V);
                out.push(Draw::Tex {
                    x,
                    y,
                    w: SOCKET_W as f32 * zoom,
                    h: SOCKET_H as f32 * zoom,
                    tex,
                    alpha: 1.0,
                });
            }

            let chip = picker.chip(now);
            let u = CHIP_U[0] + (CHIP_U[1] - CHIP_U[0]) * chip.across;
            if chip.lift > 0.0 {
                if let Some(tex) = self.core_chip_shadow_face {
                    let (cx, cy) = on_board(board, u + 19.0, CHIP_V + 29.4);
                    let (w, h) = (SHADOW_W as f32 * zoom, SHADOW_H as f32 * zoom);
                    out.push(Draw::Tex {
                        x: cx - w / 2.0,
                        y: cy - h / 2.0,
                        w,
                        h,
                        tex,
                        alpha: 0.6 * chip.lift * lift,
                    });
                }
            }
            let face = match chip.seated {
                Some(core) => self.core_chip_faces.get(core.index()).copied(),
                None => self.core_blank_chip_face,
            };
            if let Some(tex) = face {
                let (x, y) = on_board(board, u, CHIP_V - HOP_LIFT * chip.lift);
                let body = Placed {
                    x: x + chip.shake,
                    y,
                    w: CHIP_W as f32 * zoom,
                    h: CHIP_H as f32 * zoom,
                };
                let at = grown(body, TURN_PAD as f32 * zoom);
                out.push(Draw::Turned {
                    x: at.x,
                    y: at.y,
                    w: at.w,
                    h: at.h,
                    tex,
                    alpha: 1.0,
                    turn: chip.tip,
                });
            }
        }

        if let Some(stem) = self.selected_stem() {
            // The lid casts its shadow on the wallpaper behind it, falling further the higher
            // it is held, as a cart's does on the shelf (Roy).
            let (lid, _) = lid_pose();
            self.shelf()
                .draw_drop(stem, lid, lid.w / CART_W as f32, LID_DROP_RISE * lift, 1.0, out);
        }

        if ready {
            // Full size while it slides off the shelf; held up, the copy shrunk to that size
            // takes over, smooth instead of pixelated (Roy, xe2). Same place and shape.
            let small = ease(((lift - 0.55) / 0.45).clamp(0.0, 1.0));
            let (lid, turn) = lid_pose();
            let at = grown(lid, TURN_PAD as f32 * lid.w / CART_W as f32);
            let layers = [(self.core_lid_face, 1.0), (self.core_lid_small_face, small)];
            for (tex, alpha) in layers {
                if let (Some(tex), true) = (tex, alpha > 0.0) {
                    out.push(Draw::Turned {
                        x: at.x,
                        y: at.y,
                        w: at.w,
                        h: at.h,
                        tex,
                        alpha,
                        turn,
                    });
                }
            }
        } else if let Some((_, Some(tex))) = self
            .selected_stem()
            .and_then(|stem| self.shelf().find(stem))
        {
            let (lid, turn) = lid_pose();
            out.push(Draw::Turned {
                x: lid.x,
                y: lid.y,
                w: lid.w,
                h: lid.h,
                tex,
                alpha: 1.0,
                turn,
            });
        }

        if let [cancel, swap, choose, help] = self.core_legend_faces.as_slice() {
            // As the studio's: the legend where every menu has it, the help line over it, in the
            // studio's ink.
            let ink = slot_ui::theme::ink(light);
            let tint = |c: [f32; 4]| [c[0], c[1], c[2], c[3] * lift];
            out.push(Draw::Tint {
                x: self.canvas().centred(help.1 as f32).round(),
                y: slot_ui::HELP_Y,
                w: help.1 as f32,
                h: help.2 as f32,
                tex: help.0,
                colour: tint(ink.dim),
            });
            // Arrows first, Select, Cancel last (Roy 2026-11-14).
            let legend = [(swap.0, swap.1), (choose.0, choose.1), (cancel.0, cancel.1)];
            for (tex, w, x) in slot_ui::centred_hints(self.canvas(), &legend, slot_ui::LEGEND_GAP) {
                out.push(Draw::Tint {
                    x,
                    y: slot_ui::MENU_LEGEND_Y,
                    w: w as f32,
                    h: HINT_H as f32,
                    tex,
                    colour: tint(ink.text),
                });
            }
        }
    }

    fn draw_handheld_core_picker(
        &self,
        picker: &CorePicker,
        mould: Mould,
        face: Option<TexId>,
        now: Millis,
        out: &mut Vec<Draw>,
    ) {
        let progress = picker.openness(now);
        let movement = ease(progress);
        let reveal = lift_of(progress);
        let (rest_x, rest_scale) = self.shelf().selected_at(self.canvas());
        let (cart_w, cart_h) = cart_box(mould);
        let source = Placed {
            x: rest_x,
            y: foot_y(cart_h as f32) - cart_h as f32 * rest_scale,
            w: cart_w as f32 * rest_scale,
            h: cart_h as f32 * rest_scale,
        };
        let scale = 0.56;
        let target = Placed {
            x: self.canvas().centred(cart_w as f32 * scale),
            y: 30.0,
            w: cart_w as f32 * scale,
            h: cart_h as f32 * scale,
        };
        let cart = Placed {
            x: source.x + (target.x - source.x) * movement,
            y: source.y + (target.y - source.y) * movement,
            w: source.w + (target.w - source.w) * movement,
            h: source.h + (target.h - source.h) * movement,
        };

        out.push(Draw::Rect {
            x: 0.0,
            y: 0.0,
            w: self.canvas().w,
            h: OUT_H as f32,
            colour: [0.0, 0.0, 0.0, 0.32 * movement],
        });
        if let Some(tex) = face {
            out.push(Draw::Tex {
                x: cart.x,
                y: cart.y,
                w: cart.w,
                h: cart.h,
                tex,
                alpha: 1.0,
            });
        }

        if reveal > 0.0 {
            let scale = 2.1;
            let centres = [215.0_f32, 425.0_f32];
            let socket_w = SOCKET_W as f32 * scale;
            let socket_h = SOCKET_H as f32 * scale;
            let socket_y = 267.0;
            for (side, core) in picker.choices().iter().copied().enumerate() {
                let Some(tex) = self.core_socket_faces.get(core.index()).copied() else {
                    continue;
                };
                out.push(Draw::Tex {
                    x: centres[side] - socket_w / 2.0,
                    y: socket_y,
                    w: socket_w,
                    h: socket_h,
                    tex,
                    alpha: reveal,
                });
            }

            let chip = picker.chip(now);
            let centre_x = centres[0] + (centres[1] - centres[0]) * chip.across;
            let body = Placed {
                x: centre_x - CHIP_W as f32 * scale / 2.0 + chip.shake,
                y: socket_y + (socket_h - CHIP_H as f32 * scale) / 2.0
                    - HOP_LIFT * scale * chip.lift,
                w: CHIP_W as f32 * scale,
                h: CHIP_H as f32 * scale,
            };
            if chip.lift > 0.0 {
                if let Some(tex) = self.core_chip_shadow_face {
                    let w = SHADOW_W as f32 * scale;
                    let h = SHADOW_H as f32 * scale;
                    out.push(Draw::Tex {
                        x: centre_x - w / 2.0,
                        y: socket_y + socket_h + 8.0 - h / 2.0,
                        w,
                        h,
                        tex,
                        alpha: 0.6 * chip.lift * reveal,
                    });
                }
            }
            let face = match chip.seated {
                Some(core) => self.core_chip_faces.get(core.index()).copied(),
                None => self.core_blank_chip_face,
            };
            if let Some(tex) = face {
                let at = grown(body, TURN_PAD as f32 * scale);
                out.push(Draw::Turned {
                    x: at.x,
                    y: at.y,
                    w: at.w,
                    h: at.h,
                    tex,
                    alpha: reveal,
                    turn: chip.tip,
                });
            }
        }

        if let [cancel, swap, choose, ..] = self.core_legend_faces.as_slice() {
            // Dark keys on a light wallpaper, light ones on a dark one, like the menus' legends.
            let ink = self.wall_ink().text;
            let board_x = board_x(self.canvas());
            let right = board_x + BOARD_W as f32;
            let seen = |w: u32| w.saturating_sub(HINT_EDGE) as f32;
            for (tex, w, x) in [
                // Arrows left, Select in the middle, Cancel right (Roy 2026-11-14).
                (swap.0, swap.1, board_x),
                (choose.0, choose.1, self.canvas().centred(seen(choose.1))),
                (cancel.0, cancel.1, right - seen(cancel.1)),
            ] {
                out.push(Draw::Tint {
                    x: x.round(),
                    y: CORE_LEGEND_Y,
                    w: w as f32,
                    h: HINT_H as f32,
                    tex,
                    colour: [ink[0], ink[1], ink[2], reveal],
                });
            }
        }
    }

    fn draw_game_menu(&self, menu: GameMenu, out: &mut Vec<Draw>) {
        if let Some(tex) = self.link_shot {
            out.push(Draw::Tex {
                x: 0.0,
                y: 0.0,
                w: OUT_W as f32,
                h: OUT_H as f32,
                tex,
                alpha: 1.0,
            });
        }
        out.push(Draw::Rect {
            x: 0.0,
            y: 0.0,
            w: self.canvas().w,
            h: OUT_H as f32,
            colour: LINK_SCRIM,
        });
        if let Some(sprites) = &self.link_sprites {
            crate::link_screen::draw_link_art(menu, self.link_hardware, matches!(self.slot_platform(), Platform::Gb | Platform::Gbc), self.now(), sprites, out);
            // Which network a link started now would use, read the way the service will decide
            // it: a device on the home network links over it.
            crate::link_screen::draw_network_label(menu, self.radio.home_connected(), sprites, out);
        }
        let line = match menu {
            GameMenu::Pick(role) => self.link_menu_faces.get(role.index()).copied(),
            GameMenu::Working { step, .. } => self
                .link_step_faces
                .get(step.shown(self.radio.warmed()).index())
                .copied(),
            GameMenu::Linked { .. } => self.link_linked_face,
            GameMenu::Failed { fail, .. } => fail
                .shown()
                .and_then(|i| self.link_fail_faces.get(i).copied()),
            GameMenu::Unplug { .. } => None,
        };
        if let Some((tex, w, h)) = line {
            out.push(Draw::Tex {
                x: ((OUT_W as f32 - w as f32) / 2.0).round(),
                y: LINK_TEXT_Y,
                w: w as f32,
                h: h as f32,
                tex,
                alpha: 1.0,
            });
        }
        let switchable = self.seated().is_some_and(|stem| self.link_switchable(stem));
        // One legend, centred where every menu has it: the arrows first, then A and SELECT,
        // B last (Roy 2026-11-14).
        let keys: &[LinkLegend] = match menu {
            GameMenu::Pick(_) if switchable => &[
                LinkLegend::Swap,
                LinkLegend::Link,
                LinkLegend::Mode,
                LinkLegend::Cancel,
            ],
            GameMenu::Pick(_) => &[LinkLegend::Swap, LinkLegend::Link, LinkLegend::Cancel],
            GameMenu::Working { .. } => &[LinkLegend::Cancel],
            GameMenu::Linked { opened: true, .. } => &[LinkLegend::EndLink, LinkLegend::Back],
            GameMenu::Linked { .. } => &[],
            GameMenu::Failed { .. } => &[LinkLegend::Ok],
            GameMenu::Unplug { .. } => &[],
        };
        self.draw_link_keys(keys, out);
    }

    fn draw_link_keys(&self, keys: &[LinkLegend], out: &mut Vec<Draw>) {
        let faces: Vec<(TexId, u32)> = keys
            .iter()
            .filter_map(|k| self.link_legend_faces.get(k.index()).copied())
            .collect();
        for (tex, w, x) in slot_ui::centred_hints(self.canvas(), &faces, slot_ui::LEGEND_GAP) {
            out.push(Draw::Tex {
                x,
                y: slot_ui::MENU_LEGEND_Y,
                w: w as f32,
                h: HINT_H as f32,
                tex,
                alpha: 1.0,
            });
        }
    }

    fn auto_link(&self, stem: &str) -> Option<(&Cart, LinkKind)> {
        let cart = self.shelf().carts.iter().find(|c| c.stem == stem)?;
        let auto = link_kind(&cart.code, &cart.title, slot_store::header_clean(&cart.rom));
        Some((cart, auto))
    }

    fn on_shelf(&self) -> bool {
        matches!(self.phase, Phase::Shelf)
    }

    pub fn browsed_rom(&self) -> Option<&std::path::Path> {
        if !self.on_shelf() {
            return None;
        }
        let shelf = self.shelf();
        shelf.carts.get(shelf.index).map(|c| c.rom.as_path())
    }

    /// A dusty cart is blown clean first, the way one is before it goes in (Roy 2026-11-06):
    /// the puff starts, and the cart goes in once its dust is gone.
    fn blow_then_insert(&mut self, clean: bool) {
        if self.insert_after_blow.is_some() || !self.on_shelf() {
            return;
        }
        // No dust any more (Roy, xg2): only a forced preview still blows first.
        if crate::aging::forced().is_some_and(|(d, _)| d > 0) && self.blow_due.is_none() {
            self.blow();
            if self.blow_due.is_some() {
                self.insert_after_blow = Some(clean);
                return;
            }
            // nothing to blow off: no shove either, straight in
            self.shelf_mut().stop_puff();
        }
        self.insert(clean);
    }

    fn insert(&mut self, clean: bool) {
        if !self.on_shelf() {
            return;
        }
        let at = self.shelf().index;
        let Some(cart) = self.shelf_mut().carts.get_mut(at).map(|c| {
            c.read_header();
            c.stem.clone()
        }) else {
            return;
        };
        eprintln!(
            "slot: launch: insert {cart} at {:.1} ms",
            crate::boot_time::ms()
        );
        self.play_held = None;
        self.refusal = None;
        self.refused_from = None;
        if let Some(mark) = &self.loading {
            mark.set(&cart);
            self.marked = true;
            self.playing_since = None;
        }
        self.phase = Phase::Inserting {
            cart,
            t: 0.0,
            core_ready: false,
            resumed: false,
            clean,
        };
    }

    pub fn starting_clean(&self) -> bool {
        matches!(self.phase, Phase::Inserting { clean: true, .. })
    }

    fn play_hold(&mut self) {
        let Some(at) = self.play_held else {
            return;
        };
        if !self.on_shelf() {
            self.play_held = None;
            return;
        }
        if self.now().saturating_sub(at) >= PLAY_HOLD_MS {
            self.blow_then_insert(true);
        }
    }

    fn eject(&mut self) {
        if self.single_cart() {
            return self.refuse();
        }
        self.eject_overlay = match self.layout() {
            Layout::Framed => self.overlay_slide(),
            Layout::Native => 0.0,
        };
        self.in_game_menu = None;
        let cart = match &mut self.phase {
            Phase::Playing { cart } | Phase::Inserting { cart, .. } => std::mem::take(cart),
            _ => return,
        };
        self.end_link();
        self.close_game_menu();
        self.eject_flush = Some(cart.clone());
        self.refusal = None;
        self.refused_from = None;
        self.phase = Phase::Ejecting {
            cart,
            t: -EJECT_HOLD_S,
        };
    }

    fn flush_eject(&mut self, stem: &str) {
        self.settle_saves();
        let (Some(root), Some(snapshot)) = (&self.root, &self.snapshot) else {
            return;
        };
        let (state, sav) = match snapshot.state() {
            Some(state) => trusted_write(snapshot.as_ref(), state, "eject"),
            None => {
                eprintln!("slot: eject: the core gave up no state");
                (None, None)
            }
        };
        // Put away, a game leaves a state with its photo among the saved ones.
        if let Some(state) = &state {
            let ring = StateRing::new(root, self.platform, self.core, stem);
            let thumb = snapshot.thumb().unwrap_or_default();
            let stamp = free_stamp(&ring, self.wall_secs());
            let pushed = ring.push_exit(state, &thumb, &stamp);
            self.card_writes.wrote("exit state", &pushed);
            if let Err(e) = pushed {
                eprintln!("slot: eject: exit state: {e}");
            }
        }
        let state = state.filter(|_| self.state.eject_save);
        self.state_writer.flush();
        match persist::eject(
            root,
            self.platform,
            self.core,
            stem,
            state.as_deref(),
            sav.as_deref(),
            &self.state,
        ) {
            Ok(()) => {
                self.state.cart = None;
                self.state.cart_platform = None;
                self.card_writes.ok("eject");
            }
            Err(e) => {
                eprintln!("slot: eject: {e}");
                self.card_writes.failed("eject", &e);
            }
        }
    }

    fn doze(&mut self) {
        if self.link_active() {
            self.end_link();
        }
        self.close_game_menu();
        self.end_power_hold();
        self.core_picker = None;
        if matches!(self.phase, Phase::Doze { .. }) {
            return;
        }
        self.state_writer.flush();
        self.flush_resume();
        let cart = match &mut self.phase {
            Phase::Playing { cart } | Phase::Polaroids { cart } => Some(std::mem::take(cart)),
            _ => None,
        };
        if std::mem::take(&mut self.states_from_menu) {
            self.in_game_menu = Some(QuickRow::States);
        }
        self.polaroids = None;
        // A menu or page off the shelf comes back on waking, as a game does.
        let before = std::mem::replace(&mut self.phase, Phase::Shelf);
        self.doze_return = Some(before).filter(|p| cart.is_none() && !matches!(p, Phase::Shelf));
        self.phase = Phase::Doze { cart };
        self.dozed_at = self.now();
        self.deep_tried = false;
        self.doze_locked = true;
        self.radio.ask(RadioJob::Cool);
        if let Some(power) = &mut self.power {
            power.on_close();
            power.blink_led();
        }
    }

    fn wake(&mut self) {
        let Phase::Doze { cart } = &mut self.phase else {
            return;
        };
        self.phase = match cart.take() {
            Some(cart) => {
                // Waking straight back into the game: no power-on animation, the screen is
                // simply on again.
                self.screen = 1.0;
                Phase::Playing { cart }
            }
            None => self.doze_return.take().unwrap_or(Phase::Shelf),
        };
        // An open booklet stays as it was: it does not come in again (Roy 26-nov).
        slot_ui::book_keep_awake();
        if let Some(power) = &mut self.power {
            power.on_open();
        }
    }

    /// How long the light sleep lasts before the deep one: Wi-Fi stays on meanwhile, so
    /// downloads go on.
    fn deep_sleep_after(&self) -> Millis {
        (Millis::from(self.state.deep_sleep_mins) * 60_000).max(DEEP_SLEEP_AFTER_MS)
    }

    fn deep_sleep_due(&self) -> bool {
        matches!(self.phase, Phase::Doze { .. })
            && !self.deep_tried
            && !self.link_active()
            && self.now().saturating_sub(self.dozed_at) >= self.deep_sleep_after()
    }

    /// Suspend to RAM; back from it, the console wakes straight up, or powers off when the
    /// battery ran down. Where the kernel cannot, the light sleep goes on and still powers
    /// off after its timeout.
    fn deep_sleep(&mut self) {
        self.deep_tried = true;
        let Some(power) = &mut self.power else {
            return;
        };
        self.radio.deep_sleep(true);
        let woke = power.deep_sleep(BATTERY_CRITICAL);
        self.radio.deep_sleep(false);
        match woke {
            None => {}
            Some(Woke::LowBattery) => self.begin_power_off(),
            Some(Woke::Button) => {
                self.power_quiet_until = self.now() + WAKE_QUIET_MS;
                self.wake();
            }
        }
    }

    pub fn on_doze_timeout(&mut self) {
        if !matches!(self.phase, Phase::Doze { .. }) {
            return;
        }
        self.begin_power_off();
    }

    /// POWER let go, or done with: the countdown bar goes.
    fn end_power_hold(&mut self) {
        if self.power_held_since.take().is_some() {
            self.hud.release_power();
        }
    }

    fn power_press(&mut self) {
        if std::mem::take(&mut self.woke_on_press) {
            return;
        }
        match self.phase {
            Phase::Doze { .. } => self.wake(),
            _ => self.doze(),
        }
    }

    fn open_core_picker(&mut self) {
        let Some(root) = self.root.clone() else {
            return;
        };
        let Some(cart) = self.shelf().carts.get(self.shelf().index) else {
            return;
        };
        if cart.platform != Platform::Gba {
            return;
        }
        let choices = [Core::Mgba, Core::Gpsp];
        let seat = slot_store::core_for_platform(&root, &cart.stem, cart.platform);
        let now = self.now();
        let mut picker = CorePicker::open_for(seat, choices, now);
        if self.core_faces_ready() {
            picker.start(now);
        }
        self.core_picker = Some(picker);
        self.shelf_mut().release_hold();
        self.play_held = None;
    }

    pub fn set_shell_picker_faces(&mut self, faces: slot_ui::ShellPickerFaces) {
        self.shell_picker_faces = Some(faces);
    }

    fn open_shell_picker(&mut self) {
        // The Game Boy shelf over the Super Game Boy has no studio: its slot is the SGB's top
        // (Roy 2026-11-07). The GB carts get their studio on the Game Boy shelf itself.
        if self.shell_picker_faces.is_none() || self.sgb_band() {
            return;
        }
        let Some(cart) = self.shelf().carts.get(self.shelf().index) else {
            return;
        };
        let no_label = cart.label.is_none()
            && self
                .root
                .as_ref()
                .is_some_and(|root| slot_store::has_no_label(root, cart.platform, &cart.stem));
        let picker = ShellPicker::open(
            cart.rom.clone(),
            cart.stem.clone(),
            cart.shell,
            cart.label.is_some(),
            no_label,
            cart.marker,
            cart.platform == Platform::Gba,
            self.now(),
        );
        let label_was = cart.label.clone();
        let disc_rom = (cart.platform == Platform::Psx).then(|| cart.rom.clone());
        let wear_key = slot_store::wear::key(cart.platform, &cart.stem);
        let mut picker = picker;
        if let Some((dust, wear)) = crate::aging::forced() {
            picker.set_wear(dust, wear);
        } else {
            // Wear always counts, an easter egg; no dust (Roy, xg1 xg2).
            picker.set_wear(0, self.wear.wear_level(&wear_key));
        }
        let picker = match cart.platform {
            Platform::Snes if cart.is_sgb() => picker.with_sgb(slot_ui::sgb_model_of(cart)),
            Platform::Snes => {
                // The shape the cart shows when none is picked: its label's, else its
                // region's. Picking the other one writes it down, so a label never holds
                // the cart in its shape.
                let pal = cart
                    .label
                    .as_deref()
                    .and_then(slot_ui::is_wide_snes_label)
                    .unwrap_or(
                        slot_store::snes::cached_region(&cart.rom) == slot_store::snes::Region::Pal,
                    );
                picker.with_snes_model(if pal { 0 } else { 1 })
            }
            // GB games get no Model row: only the Game Boy cart (Roy 2026-11-06).
            Platform::Gb => picker.without_model(),
            // A dual-mode or Game Boy game in the Color folder came in the Game Boy's cart.
            Platform::Gbc => picker.with_model(match slot_ui::gbc_folder_mould(cart) {
                slot_ui::Mould::Notched => 0,
                _ => 1,
            }),
            Platform::Nes => picker.with_metallic(),
            // A cd has no cart colour: the studio opens on its Color tab.
            Platform::Psx => picker.with_disc(cart.label.is_some()),
            _ => picker,
        };
        // The studio opens on the cart's own shell; Original is the console's plain cart.
        let picker = {
            let plastic = |s: slot_ui::Shell| {
                let finish = match s.finish {
                    slot_ui::Finish::Solid => slot_store::ShellFinish::Solid,
                    slot_ui::Finish::Translucent => slot_store::ShellFinish::Clear,
                    slot_ui::Finish::Glitter => slot_store::ShellFinish::Glitter,
                    slot_ui::Finish::SolidGlitter => slot_store::ShellFinish::SolidGlitter,
                    slot_ui::Finish::Metallic => slot_store::ShellFinish::Metallic,
                };
                (s.colour, finish)
            };
            let standards = match cart.platform {
                Platform::Gb | Platform::Gbc => {
                    vec![plastic(slot_ui::DMG_SHELL), plastic(slot_ui::GBC_CLEAR_SHELL)]
                }
                Platform::Gba => vec![plastic(slot_ui::DEFAULT_SHELL)],
                Platform::Nes => vec![plastic(slot_ui::TV_GREY_SHELL)],
                Platform::Snes | Platform::Psx => {
                    vec![plastic(slot_ui::SFC_SHELL), plastic(slot_ui::TV_GREY_SHELL)]
                }
            };
            picker.with_original(plastic(slot_ui::original_shell(cart)), standards)
        };
        // In Originals the Game Boy slot's case is picked on the studio's Slot tab (Roy).
        let picker = match (self.originals(), self.slot_platform()) {
            (true, Platform::Gb) => picker.with_slot_case(
                usize::from(self.state.slot_case_gb),
                &slot_ui::GB_SLOT_MODELS,
                &slot_ui::GB_SLOT_CASES[..slot_ui::GBC_SLOT_FIRST].iter().map(|c| studio_finish(c.finish)).collect::<Vec<_>>(),
            ),
            (true, Platform::Gbc) => picker.with_slot_case(
                usize::from(self.state.slot_case_gbc),
                &slot_ui::GBC_SLOT_MODELS,
                &slot_ui::GB_SLOT_CASES[slot_ui::GBC_SLOT_FIRST..slot_ui::GBA_SLOT_FIRST].iter().map(|c| studio_finish(c.finish)).collect::<Vec<_>>(),
            ),
            (true, Platform::Gba) => picker.with_slot_case(
                usize::from(self.state.slot_case_gba),
                &slot_ui::GBA_SLOT_MODELS,
                &slot_ui::GB_SLOT_CASES[slot_ui::GBA_SLOT_FIRST..].iter().map(|c| studio_finish(c.finish)).collect::<Vec<_>>(),
            ),
            // the PlayStation's: its original colours (Roy 2026-11-29)
            (true, Platform::Psx) => picker.with_slot_case(
                usize::from(self.tv_slot_kept()),
                &[slot_ui::PS_SLOT_CASES.len()],
                &slot_ui::PS_SLOT_CASES.map(|c| c.finish),
            ),
            // the NES and SNES their own, Dark or DMG Grey (Roy 2026-11-12, st5)
            (true, Platform::Nes | Platform::Snes) => picker.with_slot_case(
                usize::from(self.tv_slot_kept()),
                &[slot_ui::TV_SLOT_CASES.len()],
                &slot_ui::TV_SLOT_CASES.map(|c| c.finish),
            ),
            _ => picker,
        };
        self.label_was = label_was;
        self.version_paths.clear();
        self.version_thumbs.clear();
        self.version_captions.clear();
        self.version_all.clear();
        self.shell_picker = Some(picker);
        // A disc's studio opens on its label tab: the versions are looked for at once.
        if let Some(rom) = disc_rom {
            if self.home_wifi_on() {
                if let Some(p) = &mut self.shell_picker {
                    p.look_up_versions();
                }
                self.versions_auto = true;
                self.ask_versions(&rom);
            }
        }
        self.shelf_mut().release_hold();
        self.play_held = None;
    }

    /// START on the shelf: the studio opened on its Slot tab. Only Originals has a slot studio;
    /// elsewhere the shelf shakes no.
    fn open_slot_studio(&mut self) {
        self.open_shell_picker();
        let now = self.now();
        let on_slot = self.shell_picker.as_mut().is_some_and(|p| p.open_on_slot(now));
        if !on_slot {
            self.shell_picker = None;
            self.refuse();
        }
    }

    fn shell_picker_input(&mut self, action: Action) {
        use shell_picker::{Outcome, Press};
        let press = match action {
            Action::GbaDown(Btn::Left) | Action::ShelfLeft => Press::Left,
            Action::GbaDown(Btn::Right) | Action::ShelfRight => Press::Right,
            Action::GbaDown(Btn::Up) => Press::Up,
            Action::GbaDown(Btn::Down) => Press::Down,
            Action::GbaDown(Btn::L1) => Press::TabLeft,
            Action::GbaDown(Btn::R1) => Press::TabRight,
            Action::GbaDown(Btn::A) => Press::Keep,
            Action::GbaDown(Btn::Y) => Press::Remove,
            Action::GbaDown(Btn::X) => Press::NewCart,
            // START from the cart studio goes to the slot studio, SELECT from the slot studio to
            // the cart studio, as on the shelf (Roy 2026-11-17); the same button again closes it.
            Action::GbaDown(Btn::Start)
                if self.shell_picker.as_ref().and_then(|p| p.slot_mode()) == Some(false) =>
            {
                Press::TabRight
            }
            Action::GbaDown(Btn::Select)
                if self.shell_picker.as_ref().and_then(|p| p.slot_mode()) == Some(true) =>
            {
                Press::TabLeft
            }
            Action::GbaDown(Btn::B) | Action::GbaDown(Btn::Select) | Action::GbaDown(Btn::Start) => {
                Press::Back
            }
            _ => return,
        };
        let now = self.now();
        let Some(picker) = &mut self.shell_picker else {
            return;
        };
        let (rom, stem) = (picker.rom.clone(), picker.stem.clone());
        let was_marker = picker.was_marker();
        let marker = picker.marker_choice();
        let pal_was = picker.snes_pal();
        let outcome = picker.press(press, now);
        let version = picker.version();
        let slot_case = picker.slot_case();
        let reshaped = picker.snes_pal() != pal_was;
        match outcome {
            Outcome::None => {}
            Outcome::Preview(choice) => {
                self.restyle(&rom, choice, marker);
                if reshaped {
                    self.fit_versions(&rom);
                }
            }
            Outcome::Marker(ink) => {
                let choice = self.shell_picker.as_ref().and_then(|p| p.choice());
                self.restyle(&rom, choice, ink);
            }
            Outcome::Revert(choice, ink) => {
                self.restyle(&rom, choice, ink);
                if version.is_some() {
                    self.relabel(&rom, self.label_was.clone());
                }
            }
            Outcome::Save(choice, ink) => {
                if let Some(case) = slot_case.and_then(|c| u8::try_from(c).ok()) {
                    let kept = match self.slot_platform() {
                        Platform::Gbc => &mut self.state.slot_case_gbc,
                        Platform::Gba => &mut self.state.slot_case_gba,
                        Platform::Nes => &mut self.state.slot_case_nes,
                        Platform::Snes => &mut self.state.slot_case_snes,
                        Platform::Psx => &mut self.state.slot_case_psx,
                        _ => &mut self.state.slot_case_gb,
                    };
                    if case != *kept {
                        *kept = case;
                        self.persist_soon();
                    }
                }
                self.restyle(&rom, choice, ink);
                if let Some(i) = version {
                    self.keep_version(&rom, i);
                }
                if let Some(root) = &self.root {
                    if let Err(e) = slot_store::write_shell_choice(root, &stem, choice) {
                        eprintln!(
                            "slot: shell: could not write {}: {e}",
                            slot_store::LABELS_SHELL_FILE
                        );
                    }
                    if ink != was_marker {
                        if let Err(e) = slot_store::write_marker(root, &stem, ink) {
                            eprintln!(
                                "slot: shell: could not write {}: {e}",
                                slot_store::CART_MARKER_FILE
                            );
                        }
                    }
                }
            }
            Outcome::NewCart => self.new_cart(&rom),
            Outcome::RemoveLabel => self.remove_label(&rom),
            Outcome::Versions => self.ask_versions(&rom),
            Outcome::Search => self.open_label_search(&rom, &stem),
            Outcome::Version(i) => {
                if let Some(path) = self.version_paths.get(i).cloned() {
                    self.relabel(&rom, Some(path));
                }
            }
        }
    }

    /// New Cart: the wear (scratches, yellowing, label damage) and the dust start over, the
    /// play time stays. Every copy of the cart is drawn again.
    fn new_cart(&mut self, rom: &Path) {
        let Some(cart) = self.shelf().carts.iter().find(|c| c.rom == rom) else {
            return;
        };
        let key = slot_store::wear::key(cart.platform, &cart.stem);
        let now_secs = self.utc_secs().max(0) as u64;
        self.wear.new_cart(&key, now_secs);
        self.save_wear();
        let now = self.now();
        if let Some(picker) = &mut self.shell_picker {
            picker.hop(now);
        }
        for (_, shelf) in &mut self.shelves {
            for index in 0..shelf.carts.len() {
                if shelf.carts[index].rom == rom {
                    self.orphaned.extend(shelf.take_face(index));
                    self.orphaned.extend(shelf.take_interior(index));
                }
            }
        }
    }

    /// Show every shelf's copy of a cart in another label, or none.
    fn relabel(&mut self, rom: &Path, label: Option<std::path::PathBuf>) {
        for (_, shelf) in &mut self.shelves {
            for index in 0..shelf.carts.len() {
                if shelf.carts[index].rom != rom || shelf.carts[index].label == label {
                    continue;
                }
                shelf.carts[index].label = label.clone();
                self.orphaned.extend(shelf.take_face(index));
                self.orphaned.extend(shelf.take_interior(index));
            }
        }
    }

    /// The version picked becomes the cart's label, in the file the old one was kept in.
    fn keep_version(&mut self, rom: &Path, i: usize) {
        let (Some(root), Some(path)) = (self.root.clone(), self.version_paths.get(i).cloned())
        else {
            return;
        };
        let Some(mut cart) = self.shelf().carts.iter().find(|c| c.rom == rom).cloned() else {
            return;
        };
        cart.label = self.label_was.clone();
        let saved = std::fs::read(&path)
            .map_err(slot_labels::Error::from)
            .and_then(|png| slot_labels::save_label(&root, &cart, &png));
        match saved {
            Ok(saved) => {
                slot_store::forget_no_label(&root, cart.platform, &cart.stem);
                slot_store::forget_label_removed(&root, cart.platform, &cart.stem);
                self.relabel(rom, Some(saved));
            }
            Err(e) => {
                eprintln!("slot: labels: {}: {e}", cart.stem);
                self.relabel(rom, self.label_was.clone());
            }
        }
    }

    /// Home Wi-Fi on and a network joined: labels can be looked up.
    fn online(&self) -> bool {
        self.home_wifi_on() && self.home_connected()
    }

    /// Why a label can't be looked up: Wi-Fi is off, or on but not connected yet.
    fn offline_toast(&self) -> Toast {
        if self.home_wifi_on() {
            Toast::NoConnection
        } else {
            Toast::TurnOnWifi
        }
    }

    /// A lookup that failed: for want of a connection when it dropped meanwhile.
    fn failed_toast(&self) -> Toast {
        if self.online() {
            Toast::LabelFailed
        } else {
            self.offline_toast()
        }
    }

    /// The label tab's versions are looked up online, off the frame loop.
    fn ask_versions(&mut self, rom: &Path) {
        let cart = self.shelf().carts.iter().find(|c| c.rom == rom).cloned();
        match cart {
            Some(mut cart) if self.online() => {
                cart.label = self.label_was.clone();
                self.versions_ask = Some((cart, None));
            }
            _ => {
                self.hud.toast(self.offline_toast(), self.now());
                if let Some(picker) = &mut self.shell_picker {
                    picker.found(None);
                }
            }
        }
    }

    pub fn take_versions_ask(&mut self) -> Option<(Cart, Option<u64>)> {
        self.versions_ask.take()
    }

    /// Y on the studio's label tab: the keyboard opens with the cart's name typed.
    fn open_label_search(&mut self, rom: &Path, stem: &str) {
        let Some(platform) = self
            .shelf()
            .carts
            .iter()
            .find(|c| c.rom == rom)
            .map(|c| c.platform)
        else {
            return;
        };
        if !self.online() {
            self.hud.toast(self.offline_toast(), self.now());
            return;
        }
        self.label_search = Some(LabelSearch::open(
            rom.to_path_buf(),
            platform,
            stem,
            self.now(),
        ));
    }

    fn label_search_input(&mut self, action: Action) {
        use label_search::{Press, Step};
        let press = match action {
            Action::GbaDown(Btn::Left) | Action::ShelfLeft => Press::Left,
            Action::GbaDown(Btn::Right) | Action::ShelfRight => Press::Right,
            Action::GbaDown(Btn::Up) => Press::Up,
            Action::GbaDown(Btn::Down) => Press::Down,
            Action::GbaDown(Btn::A) => Press::Choose,
            Action::GbaDown(Btn::B) => Press::Back,
            Action::GbaDown(Btn::X) => Press::Clear,
            Action::GbaDown(Btn::Y) => Press::Space,
            Action::GbaDown(Btn::Select) => Press::Shift,
            Action::GbaDown(Btn::L1) => Press::CaretLeft,
            Action::GbaDown(Btn::R1) => Press::CaretRight,
            Action::GbaDown(Btn::Start) => Press::Search,
            Action::QuickMenu => Press::Exit,
            _ => return,
        };
        let now = self.now();
        let Some(search) = &mut self.label_search else {
            return;
        };
        let (rom, platform) = (search.rom.clone(), search.platform);
        match search.press(press, now) {
            Step::None | Step::Close => {}
            Step::Search(asked, words) => self.search_ask = Some((asked, words, platform)),
            Step::Pick(game) => {
                let cart = self.shelf().carts.iter().find(|c| c.rom == rom).cloned();
                if let (Some(mut cart), Some(picker)) = (cart, &mut self.shell_picker) {
                    picker.searched();
                    cart.label = self.label_was.clone();
                    self.versions_ask = Some((cart, Some(game.id)));
                    // The versions are kept in the files the last ones were, so the cart
                    // wears its own label until they come, to be drawn again with them.
                    self.relabel(&rom, self.label_was.clone());
                }
            }
        }
    }

    pub fn take_search_ask(&mut self) -> Option<(u64, String, Platform)> {
        self.search_ask.take()
    }

    /// The games a search found, or None when it could not be made.
    pub fn search_found(&mut self, asked: u64, games: Option<Vec<slot_labels::Game>>) {
        if let Some(search) = &mut self.label_search {
            if !search.found(asked, games) {
                self.hud.toast(self.failed_toast(), self.now());
            }
        }
    }

    pub fn label_search_open(&self) -> bool {
        self.label_search.is_some()
    }

    pub fn has_search_faces(&self) -> bool {
        match self.search_purpose() {
            slot_ui::Purpose::Search => self.search_faces.is_some(),
            slot_ui::Purpose::Password => self.list_faces.is_some(),
        }
    }

    /// The keyboard's faces for the screen that is open: the label search's, or the lists'.
    pub fn search_purpose(&self) -> slot_ui::Purpose {
        match self.list_page {
            Some(_) => slot_ui::Purpose::Password,
            None => slot_ui::Purpose::Search,
        }
    }

    /// A screen on the search's keyboard and list is open.
    pub fn search_screen_open(&self) -> bool {
        self.label_search.is_some() || self.list_page.is_some()
    }

    pub fn set_search_faces(&mut self, faces: slot_ui::KeyboardFaces<slot_ui::Up>) {
        match self.search_purpose() {
            slot_ui::Purpose::Search => self.search_faces = Some(faces),
            slot_ui::Purpose::Password => self.list_faces = Some(faces),
        }
    }

    /// The search's words, and the rev they belong to, when its faces were made for another.
    pub fn search_words(&self) -> Option<(u64, SearchWords)> {
        if let Some(page) = &self.list_page {
            if self
                .search_texts
                .as_ref()
                .is_some_and(|(rev, _)| *rev == page.rev())
            {
                return None;
            }
            let w = page.words();
            return Some((
                page.rev(),
                SearchWords {
                    heading: w.heading,
                    typed: w.typed,
                    status: w.status,
                    rows: w.rows,
                    note: w.note,
                    big: w.big,
                    qr: w.qr,
                    upper: w.upper,
                    large_status: w.large_status,
                    wps: w.wps,
                    placeholder: w.placeholder,
                    guide: w.guide,
                },
            ));
        }
        let search = self.label_search.as_ref()?;
        if self
            .search_texts
            .as_ref()
            .is_some_and(|(rev, _)| *rev == search.rev())
        {
            return None;
        }
        let games = search.games();
        let status = if search.found_none() {
            Some("Nothing Found".to_owned())
        } else if games.len() == 1 {
            Some("1 Game Found".to_owned())
        } else if !games.is_empty() {
            Some(format!("{} Games Found", games.len()))
        } else {
            None
        };
        Some((
            search.rev(),
            SearchWords {
                heading: format!("Search for a label · {}", search.platform.name()),
                typed: Some(search.text().to_owned()).filter(|t| !t.is_empty()),
                status,
                rows: games
                    .iter()
                    .map(|g| (g.name.clone(), g.platform.clone()))
                    .collect(),
                note: None,
                big: None,
                qr: None,
                upper: true,
                large_status: search.found_none(),
                wps: false,
                placeholder: None,
                guide: None,
            },
        ))
    }

    pub fn set_search_texts(&mut self, rev: u64, texts: slot_ui::SearchTexts<slot_ui::Up>) {
        self.search_texts = Some((rev, texts));
    }

    fn draw_label_search(&self, search: &LabelSearch, out: &mut Vec<Draw>) {
        let (Some(faces), Some((_, texts))) = (&self.search_faces, &self.search_texts) else {
            return;
        };
        let light = self.state.book_light;
        let now = self.now();
        let view = slot_ui::SearchView {
            faces,
            texts,
            ink: slot_ui::theme::ink(light),
            ground: slot_ui::theme::menu_flat(light),
            light,
            chapter: None,
            path: None,
            now,
            screen: search.screen(now),
            openness: search.openness(now),
            legend: None,
            icon_alpha: 1.0,
        };
        slot_ui::draw_label_search(self.canvas(), &view, out);
    }

    fn draw_list_page(&self, page: &ListPage, out: &mut Vec<Draw>) {
        let (Some(faces), Some((_, texts))) = (&self.list_faces, &self.search_texts) else {
            return;
        };
        let light = self.state.book_light;
        let now = self.now();
        let view = slot_ui::SearchView {
            faces,
            texts,
            ink: slot_ui::theme::ink(light),
            ground: if page.kind == crate::list_page::Kind::RomManager {
                [0.0; 4]
            } else {
                slot_ui::theme::menu_flat(light)
            },
            light,
            // The chapter of the row that opened it: the numbers move when chapters do.
            chapter: slot_ui::book_chapter(
                match page.kind {
                    crate::list_page::Kind::Zones => QuickRow::TimeZone,
                    crate::list_page::Kind::RomManager => QuickRow::RomManager,
                    _ => QuickRow::Network,
                },
                false,
            )
            .or(Some(0)),
            // The section number of the row that opened it (Roy 16-nov numbering).
            path: {
                use crate::list_page::Kind;
                let row = match page.kind {
                    Kind::Zones => Some(QuickRow::TimeZone),
                    Kind::RomManager => Some(QuickRow::RomManager),
                    Kind::Wps => Some(QuickRow::Wps),
                    Kind::Saved => Some(QuickRow::SavedNetworks),
                    Kind::Details => Some(QuickRow::ConnectedTo),
                    Kind::Name => Some(QuickRow::OtherNetwork),
                    _ => None,
                };
                row.and_then(slot_ui::book_row_number)
            },
            now,
            screen: page.screen(now),
            openness: page.openness(now),
            legend: page
                .legend()
                .and_then(|l| faces.extra.get(l as usize))
                .map(Vec::as_slice),
            icon_alpha: 1.0,
        };
        // The password being tried: a spinner where the WPS screen has its Wi-Fi sign, and a
        // check in its place once the password is taken. Both pop in on a spring.
        let since = page.checking_since();
        let view = slot_ui::SearchView {
            icon_alpha: if page.checking() { 0.0 } else { 1.0 },
            ..view
        };
        slot_ui::draw_label_search(self.canvas(), &view, out);
        let Some(at) = since else {
            return;
        };
        let a = page.openness(now);
        let (cx, cy) = (self.canvas().w / 2.0, slot_ui::SEARCH_ICON_MID);
        // The ink of the page round it: dark on a light wallpaper.
        let ink = view.ink.text;
        let secs = |from: Millis| now.saturating_sub(from) as f32 / 1000.0;
        let taken = page.taken().map(secs);
        // The spinner pops in, overshoots a touch and settles; taken, it is drawn in to its
        // middle as the check pops out of it.
        let grow = spring(secs(at));
        let gone = taken.map_or(0.0, |t| (t / SPIN_OUT_S).min(1.0));
        let scale = grow * (1.0 - 0.8 * gone);
        if gone < 1.0 && scale > 0.0 {
            slot_ui::draw_round_spinner(
                out,
                faces.disc,
                cx,
                cy,
                CHECK_SPIN_R * scale,
                CHECK_DOT * scale.clamp(0.5, 1.0),
                now,
                [ink[0], ink[1], ink[2], a * (secs(at) * 5.0).min(1.0) * (1.0 - gone)],
            );
        }
        if let Some(t) = taken {
            let t = t - CHECK_DELAY_S;
            if t > 0.0 {
                let pop = spring(t);
                slot_ui::draw_round_check(
                    out,
                    faces.disc,
                    cx,
                    cy,
                    CHECK_SIZE * pop,
                    CHECK_STROKE * pop.clamp(0.6, 1.1),
                    (t / CHECK_DRAW_S).min(1.0),
                    [ink[0], ink[1], ink[2], a],
                );
            }
        }
    }

    fn open_list_page(&mut self, page: ListPage) {
        self.search_texts = None;
        self.list_page = Some(page);
    }

    /// The ROM Manager runs by itself while Wi-Fi is connected; this screen shows its PIN and address.
    fn open_rom_manager(&mut self) {
        let _ = std::fs::remove_file("/tmp/gravy-manager-news");
        self.radio.wifi(WifiJob::RomManagerOn);
        let mut page = ListPage::rom_manager(self.now());
        // Already known while Wi-Fi stays connected: shown now, the real answer follows.
        if self.radio.home_connected() {
            if let Some(seen) = self.manager_seen.clone() {
                page.rom_manager_ready(Some(seen));
            }
        }
        page.version = self
            .root()
            .and_then(|r| std::fs::read_to_string(r.join("System/version.txt")).ok())
            .map(|v| v.trim().to_string())
            .unwrap_or_default();
        self.open_list_page(page);
    }

    /// Games added, renamed or deleted from the ROM Manager: the shelves are filled afresh,
    /// keeping recents and favorites that are still there.
    fn rescan_games(&mut self) {
        let Some(root) = self.root.clone() else {
            return;
        };
        slot_store::tidy_game_names(&root);
        self.follow_renames(&root);
        let carts = scan(&root).unwrap_or_default();
        retain_headers(&carts);
        // A label sent from the ROM Manager: the cart on the shelf wears it now, not after a
        // restart. One whose file was written over is drawn again too.
        let labels: Vec<_> = carts
            .iter()
            .map(|c| {
                let rewritten = !crate::label_cache::fresh(&root, c);
                (c.rom.clone(), c.label.clone(), rewritten)
            })
            .collect();
        for (at, (_, carts)) in shelves_of(carts).into_iter().enumerate() {
            if self.shelves[at].0.platform().is_some() {
                self.restock(at, carts.carts);
            }
        }
        for (rom, label, rewritten) in labels {
            for (_, shelf) in &mut self.shelves {
                for index in 0..shelf.carts.len() {
                    let cart = &mut shelf.carts[index];
                    if cart.rom != rom || (cart.label == label && !rewritten) {
                        continue;
                    }
                    cart.label = label.clone();
                    self.orphaned.extend(shelf.take_face(index));
                    self.orphaned.extend(shelf.take_interior(index));
                }
            }
        }
        self.restock_recents();
        self.restock_favorites();
        self.restock_deck();
        self.note_seen();
        self.games_rev += 1;
    }

    pub fn games_rev(&self) -> u64 {
        self.games_rev
    }

    /// The GRAVY Manager journals each rename as "PLATFORM\told\tnew"; recents,
    /// favorites and the cart in the slot follow the game to its new name.
    fn follow_renames(&mut self, root: &Path) {
        let journal = root.join("Config/.renamed");
        let Ok(text) = std::fs::read_to_string(&journal) else {
            return;
        };
        for line in text.lines() {
            let mut parts = line.split('\t');
            let (Some(dir), Some(old), Some(new)) = (parts.next(), parts.next(), parts.next())
            else {
                continue;
            };
            let Some(platform) = Platform::ALL.into_iter().find(|p| p.dir_name() == dir) else {
                continue;
            };
            let state = &mut self.state;
            for r in state
                .recents
                .iter_mut()
                .chain(state.favorites.iter_mut())
                .chain(state.deck.iter_mut())
                .chain(state.shelf_cart.iter_mut())
            {
                if r.platform == platform && r.stem == old {
                    r.stem = new.to_string();
                }
            }
            if state.cart_platform == Some(platform) && state.cart.as_deref() == Some(old) {
                state.cart = Some(new.to_string());
            }
        }
        self.persist();
        let _ = std::fs::remove_file(&journal);
    }

    /// A GRAVY Manager update: the start script swaps System.new in on a restart, and keeps
    /// the old System until this one reaches the shelf and clears its .trial.
    fn update_timers(&mut self) {
        let Some(root) = self.root.clone() else {
            return;
        };
        // Started well once the shelf shows, or a game resumed straight from boot (Roy).
        if self.on_trial && matches!(self.phase, Phase::Shelf | Phase::Playing { .. }) {
            self.on_trial = false;
            let _ = std::fs::remove_file(root.join("System/.trial"));
        }
        if !self.rom_manager_open() {
            return;
        }
        self.manager_news();
        // A BaseOS update file is on the card root: BaseOS installs it as the console starts.
        if root.join(".baseos-install").is_file() {
            let _ = std::fs::remove_file(root.join(".baseos-install"));
            self.begin_restart();
            return;
        }
        let new = root.join("System.new");
        if !new.join(".complete").is_file() {
            return;
        }
        // The start script swaps it in only while .install is there, so it stays.
        if new.join(".install").is_file() {
            self.begin_restart();
            return;
        }
        let version = std::fs::read_to_string(new.join("version.txt")).unwrap_or_default();
        let fresh = self.list_page.as_mut().is_some_and(|p| p.rom_manager_update(version.trim()));
        if fresh {
            self.hud.toast(Toast::UpdateReady, self.now());
        }
    }

    /// What GRAVY Manager's web page just did, said on the console as a toast (Roy). The
    /// web server (slot-services web.rs NEWS) writes one word a line.
    fn manager_news(&mut self) {
        const NEWS: &str = "/tmp/gravy-manager-news";
        let Ok(text) = std::fs::read_to_string(NEWS) else {
            return;
        };
        let _ = std::fs::remove_file(NEWS);
        let words: Vec<&str> = text.lines().map(str::trim).filter(|w| !w.is_empty()).collect();
        let games = words.iter().filter(|w| **w == "game").count();
        // A failure outranks the rest; several games in one go read as one toast.
        let toast = if words.contains(&"failed") {
            Toast::UploadFailed
        } else if games > 1 {
            Toast::GamesAdded
        } else {
            match words.last().copied() {
                Some("game") => Toast::GameAdded,
                Some("bios") => Toast::BiosAdded,
                Some("wallpaper") => Toast::WallpaperAdded,
                Some("label") => Toast::LabelAdded,
                Some("deleted") => Toast::FileDeleted,
                Some("renamed") => Toast::FileRenamed,
                _ => return,
            }
        };
        self.hud.toast(toast, self.now());
    }

    /// Add Network, My Networks and WPS want Home Wi-Fi on: it is switched on for them.
    fn wifi_page(&mut self, row: QuickRow) {
        if !self.state.home_wifi_enabled {
            self.wifi_on_at = self.now();
            self.state.home_wifi_enabled = true;
            self.radio.ask(RadioJob::Home(true));
            self.radio.ask(RadioJob::Time(self.state.auto_time));
            self.persist();
        }
        let now = self.now();
        match row {
            QuickRow::AddNetwork => {
                self.radio.wifi(WifiJob::Scan);
                self.open_list_page(ListPage::nearby(now));
            }
            QuickRow::SavedNetworks => {
                let names = self
                    .root
                    .as_deref()
                    .map(slot_store::wifi::read)
                    .unwrap_or_default()
                    .into_iter()
                    .map(|n| n.ssid)
                    .collect();
                let current = self.radio.home_ssid();
                self.open_list_page(ListPage::saved(names, current.as_deref(), now));
            }
            _ => {
                self.radio.wifi(WifiJob::WpsStart);
                self.wps_poll_at = now + 1000;
                self.open_list_page(ListPage::wps(now));
            }
        }
    }

    /// The joined network's details, the cursor on Forget, its one row that does something.
    fn open_network_details(&mut self) {
        if self.home_network().is_some() && self.joining.is_none() {
            self.address = local_address();
            self.phase = Phase::QuickMenu {
                row: QuickRow::NetForget,
            };
        }
    }

    /// A network nearby chosen: a saved or open one joins at once, any other asks its password.
    fn choose_nearby(&mut self, row: QuickRow) {
        let Some(seen) = row.nearby_slot().and_then(|k| self.nearby.get(k)).cloned() else {
            return;
        };
        let saved = self
            .root
            .as_deref()
            .map(slot_store::wifi::read)
            .unwrap_or_default()
            .into_iter()
            .find(|n| n.ssid == seen.ssid);
        match (saved, seen.secure) {
            (Some(n), _) => self.join_now(n.ssid, n.password),
            (None, false) => self.join_now(seen.ssid, None),
            (None, true) => {
                let now = self.now();
                self.open_list_page(ListPage::password(seen.ssid, now));
            }
        }
    }

    /// Put `ssid` first on the card and join it; its row on the Network page says Connecting.
    fn join_now(&mut self, ssid: String, password: Option<String>) {
        let now = self.now();
        if !self.save_network(&ssid, password) {
            return;
        }
        self.nearby.retain(|n| n.ssid != ssid);
        self.joining = Some(Join::Connecting {
            ssid,
            until: now + JOIN_MS,
        });
        self.phase = Phase::QuickMenu {
            row: QuickRow::ConnectedTo,
        };
    }

    /// Writes `ssid` first in the card's networks and has the service join afresh.
    fn save_network(&mut self, ssid: &str, password: Option<String>) -> bool {
        let now = self.now();
        let Some(root) = self.root.clone() else {
            return false;
        };
        let saved = slot_store::wifi::Saved {
            ssid: ssid.to_owned(),
            password,
        };
        match slot_store::wifi::add(&root, saved) {
            Ok(()) => {
                self.radio.wifi(WifiJob::Reload);
                self.radio.fast_status(true);
                true
            }
            Err(e) => {
                eprintln!("slot: wifi add: {e}");
                self.hud.toast(Toast::CardUnwritable, now);
                false
            }
        }
    }

    /// Forget This Network: off the card, and back to the Network page.
    fn forget_joined(&mut self) {
        let now = self.now();
        if let (Some(ssid), Some(root)) = (self.home_network(), self.root.clone()) {
            match slot_store::wifi::forget(&root, &ssid) {
                Ok(()) => {
                    self.radio.wifi(WifiJob::Reload);
                    self.hud.toast(Toast::WifiForgotten, now);
                    self.wifi_on_at = now;
                }
                Err(e) => eprintln!("slot: wifi forget: {e}"),
            }
        }
        self.phase = Phase::QuickMenu {
            row: QuickRow::ConnectedTo,
        };
    }

    /// What the joined network's row says, and the name it shows when there is one.
    pub fn joined(&self) -> (Option<String>, slot_ui::Joined) {
        use slot_ui::Joined;
        if let Some(j) = &self.joining {
            return (Some(j.ssid().to_owned()), Joined::Connecting);
        }
        if let Some(name) = self.home_network() {
            return (Some(name), Joined::Connected);
        }
        let p = self.radio.home_progress();
        let busy = matches!(
            p.state.as_str(),
            "AUTHENTICATING" | "ASSOCIATING" | "ASSOCIATED" | "4WAY_HANDSHAKE" | "GROUP_HANDSHAKE"
                | "COMPLETED"
        );
        if busy || self.now().saturating_sub(self.wifi_on_at) < SEARCH_MS {
            (None, Joined::Searching)
        } else {
            (None, Joined::NotConnected)
        }
    }

    /// The joined network as the last scan heard it.
    fn joined_seen(&self) -> Option<&Seen> {
        let name = self.home_network()?;
        self.heard.iter().find(|s| s.ssid == name)
    }

    /// The words the Network page and the details need made into faces.
    pub fn network_words(&self) -> NetworkWords {
        let (name, joined) = self.joined();
        let label = match (name, joined) {
            (Some(n), _) => n,
            (None, slot_ui::Joined::Searching) => "SEARCHING".into(),
            (None, _) => "NOT CONNECTED".into(),
        };
        let mut texts = Vec::new();
        if joined == slot_ui::Joined::Connecting {
            texts.push((QuickRow::ConnectedTo, "Connecting".to_owned()));
        }
        texts.push((QuickRow::NightFrom, minutes_text(self.state.night_from, self.state.clock_24h)));
        texts.push((QuickRow::NightTo, minutes_text(self.state.night_to, self.state.clock_24h)));
        let mut title = None;
        if joined == slot_ui::Joined::Connected {
            let seen = self.joined_seen();
            texts.push((QuickRow::NetStatus, label.clone()));
            texts.push((
                QuickRow::NetSignal,
                seen.map_or("—", |s| crate::list_page::strength(s.signal)).to_owned(),
            ));
            texts.push((
                QuickRow::NetSecurity,
                seen.map_or("—", |s| if s.secure { "Secured" } else { "Open" })
                    .to_owned(),
            ));
            texts.push((
                QuickRow::NetAddress,
                self.address.clone().unwrap_or_else(|| "—".to_owned()),
            ));
            title = Some(label.clone());
        }
        // Bluetooth: each device's own name, and whether it is connected.
        let (mine, other) = self.bt_split();
        let mut names = Vec::new();
        for (k, d) in mine.iter().enumerate() {
            names.push((QuickRow::BT_MINE[k], d.name.clone()));
            texts.push((
                QuickRow::BT_MINE[k],
                if d.connected { "Connected" } else { "Not Connected" }.to_owned(),
            ));
        }
        for (k, d) in other.iter().enumerate() {
            names.push((QuickRow::BT_OTHER[k], d.name.clone()));
        }
        for (k, n) in self.mine.iter().enumerate() {
            names.push((QuickRow::MINE[k], n.clone()));
        }
        NetworkWords {
            label,
            names,
            nearby: self
                .nearby
                .iter()
                .map(|n| (n.ssid.clone(), n.secure, bars(n.signal)))
                .collect(),
            texts,
            title,
        }
    }

    pub fn set_network_faces(
        &mut self,
        nearby: Vec<slot_ui::NearbyRow>,
        texts: Vec<(QuickRow, [(TexId, u32, u32); 2])>,
        names: Vec<(QuickRow, [(TexId, u32, u32); 2])>,
        title: Option<(TexId, u32, u32)>,
    ) {
        self.quick_names = names;
        self.quick_nearby = nearby;
        self.quick_texts = texts;
        self.quick_title = title;
    }

    /// A scan heard `seen`: the rows keep their order, gone ones leave, new ones join the end,
    /// and the cursor stays on the network it was on.
    fn heard_nearby(&mut self, seen: Vec<Seen>) {
        let skip = [self.home_network(), self.joining.as_ref().map(|j| j.ssid().to_owned())];
        let skipped = |s: &Seen| skip.iter().flatten().any(|n| *n == s.ssid) || self.mine.contains(&s.ssid);
        let mut rows: Vec<Seen> = self
            .nearby
            .iter()
            .filter_map(|old| seen.iter().find(|s| s.ssid == old.ssid).cloned())
            .filter(|s| !skipped(s))
            .collect();
        for s in &seen {
            if !skipped(s) && !rows.iter().any(|r| r.ssid == s.ssid) {
                rows.push(s.clone());
            }
        }
        rows.truncate(QuickRow::NEARBY.len());
        if let Phase::QuickMenu { row } = self.phase {
            if let Some(k) = row.nearby_slot() {
                let was = self.nearby.get(k).map(|s| s.ssid.clone());
                let row = was
                    .and_then(|n| rows.iter().position(|r| r.ssid == n))
                    .map_or(QuickRow::OtherNetwork, |k| QuickRow::NEARBY[k]);
                self.phase = Phase::QuickMenu { row };
            }
        }
        self.nearby = rows;
        self.heard = seen;
    }

    fn open_zones(&mut self) {
        let utc = self.utc_secs();
        let here = self.time_zone().city();
        let rows: Vec<(String, String)> = slot_store::ZONES
            .iter()
            .map(|z| {
                let off = slot_ui::TimeZone::City(z).offset_at(utc);
                let sign = if off < 0 { "−" } else { "+" };
                let text = match off {
                    0 => "UTC".to_owned(),
                    m if m % 60 == 0 => format!("UTC{sign}{}", m.abs() / 60),
                    m => format!("UTC{sign}{}:{:02}", m.abs() / 60, m.abs() % 60),
                };
                (z.name.to_owned(), text)
            })
            .collect();
        let at = slot_store::ZONES
            .iter()
            .position(|z| Some(z.name) == here)
            .unwrap_or(9);
        let now = self.now();
        self.open_list_page(ListPage::zones(rows, at, now));
    }

    fn list_page_input(&mut self, action: Action) {
        use label_search::Press;
        let press = match action {
            Action::GbaDown(Btn::Left) | Action::ShelfLeft => Press::Left,
            Action::GbaDown(Btn::Right) | Action::ShelfRight => Press::Right,
            Action::GbaDown(Btn::Up) => Press::Up,
            Action::GbaDown(Btn::Down) => Press::Down,
            Action::GbaDown(Btn::A) => Press::Choose,
            Action::GbaDown(Btn::B) => Press::Back,
            Action::GbaDown(Btn::X) => Press::Clear,
            Action::GbaDown(Btn::Y) => Press::Space,
            Action::GbaDown(Btn::Select) => Press::Shift,
            Action::GbaDown(Btn::L1) => Press::CaretLeft,
            Action::GbaDown(Btn::R1) => Press::CaretRight,
            Action::GbaDown(Btn::Start) => Press::Search,
            Action::QuickMenu => Press::Exit,
            _ => return,
        };
        let now = self.now();
        // MENU closes the booklet itself, not only this page (Roy 16-nov).
        if action == Action::QuickMenu && matches!(self.phase, Phase::QuickMenu { .. }) {
            self.phase = Phase::Shelf;
        }
        let Some(page) = &mut self.list_page else {
            return;
        };
        match page.press(press, now) {
            list_page::Step::None | list_page::Step::Close => {}
            list_page::Step::Scan => self.radio.wifi(WifiJob::Scan),
            list_page::Step::WpsStop => self.radio.wifi(WifiJob::WpsStop),
            list_page::Step::RomManagerStop => {
                self.radio.wifi(WifiJob::RomManagerOff);
                self.rescan_games();
                // Filling the shelves can take a while: the booklet stays open as it was, it
                // does not open again on its cover (Roy 22-nov).
                slot_ui::book_keep_open();
            }
            list_page::Step::Zone(city) => {
                self.state.time_zone = slot_store::zone_named(&city).map(|z| z.name);
                tell_libc_the_zone(self.time_zone());
                self.persist();
            }
            list_page::Step::Forget(ssid) => {
                if let Some(root) = self.root.clone() {
                    match slot_store::wifi::forget(&root, &ssid) {
                        Ok(()) => {
                            self.radio.wifi(WifiJob::Reload);
                            self.hud.toast(Toast::WifiForgotten, now);
                        }
                        Err(e) => eprintln!("slot: wifi forget: {e}"),
                    }
                }
            }
            list_page::Step::Join { ssid, password } => {
                if password
                    .as_deref()
                    .is_some_and(|p| !slot_store::wifi::password_ok(p))
                {
                    let ascii = password.as_deref().is_some_and(|p| p.is_ascii());
                    let why = if ascii { Toast::PasswordLength } else { Toast::PasswordMarks };
                    self.hud.toast(why, now);
                    if let Some(p) = &mut self.list_page {
                        p.wrong_password();
                    }
                    return;
                }
                if self.save_network(&ssid, password) {
                    self.nearby.retain(|n| n.ssid != ssid);
                    self.joining = Some(Join::Checking {
                        ssid,
                        until: now + JOIN_MS,
                    });
                }
            }
            list_page::Step::JoinSaved(ssid) => {
                let password = self
                    .root
                    .as_deref()
                    .map(slot_store::wifi::read)
                    .unwrap_or_default()
                    .into_iter()
                    .find(|n| n.ssid == ssid)
                    .and_then(|n| n.password);
                self.join_now(ssid, password);
            }
            list_page::Step::CancelJoin(ssid) => {
                self.joining = None;
                self.radio.fast_status(false);
                self.drop_network(&ssid);
            }
        }
    }

    /// The service's answers, WPS asked after, and a network just added watched until it is
    /// joined or given up on.
    fn wifi_timers(&mut self, now: Millis) {
        // Wi-Fi gone: the remembered address may be stale on return.
        if self.manager_seen.is_some() && !self.radio.home_connected() {
            self.manager_seen = None;
        }
        while let Some(answer) = self.radio.wifi_answer() {
            let current = self.radio.home_ssid();
            match answer {
                WifiAnswer::Scanned(seen) => match &mut self.list_page {
                    Some(p) if p.kind == list_page::Kind::Nearby => {
                        p.scanned(seen, current.as_deref())
                    }
                    _ => {
                        if let Some(seen) = seen {
                            self.heard_nearby(seen);
                        }
                    }
                },
                WifiAnswer::WpsWaiting(secs) => {
                    if let Some(p) = &mut self.list_page {
                        p.wps_waiting(secs);
                    }
                }
                WifiAnswer::WpsDone(ssid) => {
                    if let Some(p) = &mut self.list_page {
                        p.close(now);
                    }
                    self.joining = Some(Join::Connecting {
                        ssid,
                        until: now + JOIN_MS,
                    });
                    self.radio.fast_status(true);
                }
                WifiAnswer::RomManager(page) => {
                    self.manager_seen = page.clone();
                    if let Some(p) = &mut self.list_page {
                        p.rom_manager_ready(page);
                    }
                }
                WifiAnswer::WpsFailed => {
                    if let Some(p) = &mut self.list_page {
                        p.close(now);
                    }
                    self.hud.toast(Toast::WpsFailed, now);
                }
            }
        }
        let wps_open = self
            .list_page
            .as_ref()
            .is_some_and(|p| p.kind == list_page::Kind::Wps && !p.closing());
        if wps_open && now >= self.wps_poll_at {
            self.wps_poll_at = now + 1000;
            self.radio.wifi(WifiJob::WpsPoll);
        }
        if now >= self.update_poll_at {
            self.update_poll_at = now + 1000;
            self.update_timers();
        }
        self.follow_join(now);
        self.follow_bt(now);
        if matches!(self.phase, Phase::QuickMenu { row } if row.page() == QuickRow::NETWORK) {
            self.refresh_mine();
        }
        // The Network page looks around while it is open.
        let on_network = matches!(self.phase, Phase::QuickMenu { row } if row.page() == QuickRow::NETWORK);
        if !on_network {
            self.nearby_scan_at = 0;
        } else if self.state.home_wifi_enabled
            && self.list_page.is_none()
            && now >= self.nearby_scan_at
        {
            self.nearby_scan_at = now + SCAN_MS;
            self.radio.wifi(WifiJob::Scan);
        }
    }

    /// A network chosen, followed: its password tried, then an address waited for.
    fn follow_join(&mut self, now: Millis) {
        let Some(join) = self.joining.clone() else {
            return;
        };
        let p = self.radio.home_progress();
        let ssid = join.ssid().to_owned();
        let on = self.radio.home_ssid().as_deref() == Some(ssid.as_str());
        let wrong = p.wrong.as_deref() == Some(ssid.as_str());
        let checking = self
            .list_page
            .as_mut()
            .filter(|l| l.trying() == Some(ssid.as_str()));
        match join {
            Join::Checking { until, .. } => {
                let taken = on || (p.trying.as_deref() == Some(ssid.as_str()) && p.state == "COMPLETED");
                if wrong {
                    // Turned down: off the card again, and the page asks for it once more.
                    match checking {
                        Some(page) => page.wrong_password(),
                        None => self.hud.toast(Toast::WrongPassword, now),
                    }
                    self.joining = None;
                    self.radio.fast_status(false);
                    self.drop_network(&ssid);
                } else if taken {
                    // The password was right: a check on the page first, then back to the
                    // Network page, where the row says the rest.
                    match checking {
                        Some(page) => match page.taken() {
                            None => {
                                page.password_taken(now);
                                return;
                            }
                            Some(at) if now < at + TAKEN_MS => return,
                            Some(_) => {
                                page.close(now);
                            }
                        },
                        None => {}
                    }
                    self.joining = Some(Join::Connecting {
                        ssid,
                        until: now + JOIN_MS,
                    });
                    self.phase = Phase::QuickMenu {
                        row: QuickRow::ConnectedTo,
                    };
                } else if now >= until {
                    match checking {
                        Some(page) => page.could_not_connect(),
                        None => self.hud.toast(Toast::WifiFailed, now),
                    }
                    self.joining = None;
                    self.radio.fast_status(false);
                }
            }
            Join::Connecting { until, .. } => {
                let on_page = matches!(self.phase, Phase::QuickMenu { row } if row.page() == QuickRow::NETWORK);
                if on {
                    self.joining = None;
                    self.radio.fast_status(false);
                    // On the Network page its row says so; elsewhere the bar does.
                    if !on_page {
                        self.hud.toast(Toast::ManagerOn, now);
                    }
                } else if wrong {
                    self.joining = None;
                    self.radio.fast_status(false);
                    self.hud.toast(Toast::WrongPassword, now);
                } else if now >= until {
                    self.joining = None;
                    self.radio.fast_status(false);
                    self.hud.toast(Toast::WifiFailed, now);
                }
            }
        }
    }

    /// Takes a network off the card again, a password turned down or a try called off.
    fn drop_network(&mut self, ssid: &str) {
        if let Some(root) = self.root.clone() {
            if slot_store::wifi::forget(&root, ssid).is_ok() {
                self.radio.wifi(WifiJob::Reload);
            }
        }
    }

    /// The versions the label tab asked for came back, each with its thumbnail and caption
    /// uploaded; None when they could not be looked for. The first is shown at once.
    #[allow(clippy::type_complexity)]
    pub fn versions_found(
        &mut self,
        rom: &Path,
        found: Option<Vec<(std::path::PathBuf, (TexId, u32, u32), (TexId, u32))>>,
    ) {
        let Some(picker) = self.shell_picker.as_mut().filter(|p| p.rom == rom) else {
            return;
        };
        let count = found.as_ref().map(Vec::len);
        picker.found(count);
        let auto = std::mem::take(&mut self.versions_auto);
        match count {
            Some(0) if auto => {}
            Some(0) => self.hud.toast(Toast::NoLabelFound, self.now()),
            None => self.hud.toast(self.failed_toast(), self.now()),
            _ => {}
        }
        self.version_all = found.unwrap_or_default();
        self.offer_versions(rom);
    }

    /// An SNES cart's label is made for one shape: the wide PAL and Super Famicom sticker,
    /// or the taller American one. Whether this one fits the shape picked; any other cart's
    /// label fits.
    fn label_fits(&self, label: &Path) -> bool {
        let pal = self.shell_picker.as_ref().and_then(|p| p.snes_pal());
        match (pal, slot_ui::is_wide_snes_label(label)) {
            (Some(pal), Some(wide)) => pal == wide,
            _ => true,
        }
    }

    /// The versions found that fit the cart's shape are the ones the label tab offers, and
    /// when the label the cart wears does not fit, the first of them is shown on it.
    fn offer_versions(&mut self, rom: &Path) {
        let fits: Vec<_> = self
            .version_all
            .iter()
            .filter(|v| self.label_fits(&v.0))
            .cloned()
            .collect();
        let worn_fits = self.label_was.as_deref().is_none_or(|l| self.label_fits(l));
        self.version_paths = fits.iter().map(|v| v.0.clone()).collect();
        self.version_thumbs = fits.iter().map(|v| v.1).collect();
        self.version_captions = fits.iter().map(|v| v.2).collect();
        let Some(picker) = self.shell_picker.as_mut().filter(|p| p.rom == rom) else {
            return;
        };
        let sizes: Vec<(u32, u32)> = self.version_thumbs.iter().map(|t| (t.1, t.2)).collect();
        picker.set_label_lines(slot_ui::label_lines(&sizes));
        let was = picker.version();
        let shown = picker.refound(fits.len(), !worn_fits);
        match shown.and_then(|i| self.version_paths.get(i).cloned()) {
            Some(path) => self.relabel(rom, Some(path)),
            None if was.is_some() => self.relabel(rom, self.label_was.clone()),
            None => {}
        }
    }

    /// An SNES cart's shape was picked anew: the label's versions are offered again for it,
    /// looked up first when they were not yet and the label worn does not fit.
    fn fit_versions(&mut self, rom: &Path) {
        let Some(picker) = &self.shell_picker else {
            return;
        };
        if picker.snes_pal().is_none() {
            return;
        }
        let worn_fits = self.label_was.as_deref().is_none_or(|l| self.label_fits(l));
        match picker.versions() {
            shell_picker::Versions::Unasked if !worn_fits && self.home_wifi_on() => {
                if let Some(picker) = &mut self.shell_picker {
                    picker.look_up_versions();
                }
                self.ask_versions(rom);
            }
            shell_picker::Versions::Found(_) | shell_picker::Versions::Missing => {
                self.offer_versions(rom)
            }
            _ => {}
        }
    }

    /// Draw every shelf's copy of a cart again in another shell or marker.
    fn restyle(
        &mut self,
        rom: &Path,
        choice: Option<slot_store::ShellChoice>,
        marker: Option<[u8; 3]>,
    ) {
        for (_, shelf) in &mut self.shelves {
            for index in 0..shelf.carts.len() {
                let cart = &mut shelf.carts[index];
                if cart.rom != rom || (cart.shell == choice && cart.marker == marker) {
                    continue;
                }
                cart.shell = choice;
                cart.marker = marker;
                shelf.restyled(index);
                self.orphaned.extend(shelf.take_face(index));
                self.orphaned.extend(shelf.take_interior(index));
            }
        }
    }

    /// Y, then A, in the studio: the cart's label file goes, its title is written in marker,
    /// and no label is fetched for it again until one is picked from the label's tab.
    fn remove_label(&mut self, rom: &Path) {
        let (Some(root), Some(path)) = (self.root.clone(), self.label_was.clone()) else {
            return;
        };
        let Some(cart) = self.shelf().carts.iter().find(|c| c.rom == rom).cloned() else {
            return;
        };
        if let Err(e) = std::fs::remove_file(&path) {
            eprintln!("slot: labels: could not remove {}: {e}", path.display());
            return;
        }
        slot_store::note_label_removed(&root, cart.platform, &cart.stem);
        self.label_was = None;
        self.relabel(rom, None);
    }

    pub fn take_label_ask(&mut self) -> Option<Cart> {
        self.label_ask.take()
    }

    /// The fetch the shell picker asked for came back: Some(found) or None when it failed
    /// for want of a connection.
    pub fn label_fetched(&mut self, rom: &Path, found: Option<bool>) {
        let toast = match found {
            Some(true) => Toast::LabelDownloaded,
            Some(false) => Toast::NoLabelFound,
            None => self.failed_toast(),
        };
        self.hud.toast(toast, self.now());
        if let Some(picker) = &mut self.shell_picker {
            if picker.rom == rom {
                picker.fetched(found);
            }
        }
    }

    fn draw_shell_picker(&self, picker: &ShellPicker, out: &mut Vec<Draw>) {
        let Some(faces) = &self.shell_picker_faces else {
            return;
        };
        let Some((cart, face)) = self.shelf().find(&picker.stem) else {
            return;
        };
        let (w, h) = slot_ui::cart_box(slot_ui::mould_of(cart));
        let (rest, scale) = self.shelf().selected_at(self.canvas());
        let from = slot_ui::Placed {
            x: rest,
            // From where it stands, popped up as the shelf's middle cart is.
            y: slot_ui::foot_y(h as f32) - h as f32 * scale - self.shelf().selected_play().0,
            w: w as f32 * scale,
            h: h as f32 * scale,
        };
        let openness = picker.openness(self.now());
        // Its shadow fades as the cart rises off the shelf, gone before it flies to the studio
        // (Roy 2026-11-06: it stayed too long),
        self.shelf().draw_drop(
            &picker.stem,
            from,
            scale,
            slot_ui::shell_picker_hop(openness),
            // and while the slot studio has sent the cart up out of sight, it is not there
            // either: it comes back with the cart, not before it (Roy)
            (1.0 - slot_ui::slide_of(openness)) * (1.0 - studio_moves(picker, self.now()).0).clamp(0.0, 1.0),
            out,
        );
        let on_slot = picker.slot_mode() == Some(true);
        let swatches: Vec<(Option<[u8; 3]>, usize)> = match on_slot {
            // The slot's cases, their names after the cart's colours' in the faces.
            true => {
                let off = match self.slot_platform() {
                    Platform::Gbc => slot_ui::GBC_SLOT_FIRST,
                    Platform::Gba => slot_ui::GBA_SLOT_FIRST,
                    _ => 0,
                };
                let tv = matches!(self.slot_platform(), Platform::Nes | Platform::Snes);
                let ps = self.slot_platform() == Platform::Psx;
                picker
                    .slot_shown()
                    .into_iter()
                    .map(|c| match tv || ps {
                        // the PlayStation's after the TV cases' (frontend)
                        true if ps => (
                            Some(slot_ui::PS_SLOT_CASES[c].swatch),
                            shell_picker::swatch_names().len() + slot_ui::GB_SLOT_CASES.len() + slot_ui::TV_SLOT_CASES.len() + c,
                        ),
                        // the TV cases' names after the Game Boys' (frontend)
                        true => (
                            Some(slot_ui::TV_SLOT_CASES[c].swatch),
                            shell_picker::swatch_names().len() + slot_ui::GB_SLOT_CASES.len() + c,
                        ),
                        false => (Some(slot_ui::GB_SLOT_CASES[off + c].swatch), shell_picker::swatch_names().len() + off + c),
                    })
                    .collect()
            }
            false => picker
                .swatches()
                .iter()
                .filter(|_| !picker.sgb())
                .map(|s| (s.colour(), s.name_index()))
                .collect(),
        };
        let light = self.light_ground();
        let view = slot_ui::ShellPickerView {
            faces,
            ink: slot_ui::theme::ink(light),
            ground: slot_ui::theme::menu_flat(light),
            cart: face,
            behind: self.shelf().behind(&picker.stem),
            studio: picker.slot_mode(),
            away: studio_moves(picker, self.now()).0,
            drop: self.shelf().drop_face(slot_ui::mould_of(cart)),
            light,
            gba: cart.platform == Platform::Gba,
            cart_box: (w, h),
            from,
            openness,
            swatches: &swatches,
            swatch: match on_slot {
                true => {
                    let picked = picker.slot_case().unwrap_or(0);
                    picker.slot_shown().iter().position(|&c| c == picked).unwrap_or(0)
                }
                false => picker.swatch(),
            },
            // the slot's finishes, as the carts' (Roy 2026-11-05, Pearl and Metallic 2026-11-06)
            finish: match on_slot {
                true => picker.slot_finish().map_or(0, |f| picker.slot_finishes().iter().position(|k| *k == f).unwrap_or(0)),
                false => picker.finish(),
            },
            finishes: match (on_slot, picker.slot_finish()) {
                (true, Some(_)) => picker.slot_finishes().iter().map(|f| shell_picker::slot_finish_face(*f)).collect(),
                (true, None) => Vec::new(),
                (false, _) if picker.is_disc() => Vec::new(),
                (false, _) => picker.finish_faces(),
            },
            finish_on: if on_slot { picker.slot_finish().is_some() } else { picker.finish_on() },
            model: match on_slot {
                // The slot's models, after the carts' shapes in the faces.
                // a model row of one model is not shown (Roy)
                true => picker.slot_group().filter(|_| picker.slot_models() > 1).map(|(g, _, _)| match self.slot_platform() {
                    Platform::Gbc => (3, 1, g),
                    Platform::Gba => (9, 1, g),
                    _ => (7, 2, g),
                }),
                false => picker.model().map(|m| match (picker.sgb(), cart.platform) {
                (true, _) => (4, shell_picker::SGB_MODELS.len(), m),
                (false, Platform::Snes) => (0, 2, m),
                (false, _) => (2, 2, m),
            }),
            },
            cursor: picker.cursor(),
            row: match picker.row() {
                shell_picker::Row::Tabs => slot_ui::PickerRow::Tabs,
                shell_picker::Row::Colour => slot_ui::PickerRow::Colour,
                shell_picker::Row::Finish => slot_ui::PickerRow::Finish,
                shell_picker::Row::Model => slot_ui::PickerRow::Model,
                shell_picker::Row::Label => slot_ui::PickerRow::Label,
                shell_picker::Row::Marker => slot_ui::PickerRow::Marker,
                shell_picker::Row::Slot => slot_ui::PickerRow::Colour,
                shell_picker::Row::SlotModel => slot_ui::PickerRow::Model,
                shell_picker::Row::SlotFinish => slot_ui::PickerRow::Finish,
            },
            tabs: picker.tabs().into_iter().map(tab_face).collect(),
            tab: tab_face(picker.tab()),
            disc: picker.is_disc(),
            label: match picker.versions() {
                shell_picker::Versions::Unasked | shell_picker::Versions::Looking => {
                    slot_ui::LabelTab::Looking
                }
                shell_picker::Versions::Missing => slot_ui::LabelTab::Missing,
                shell_picker::Versions::Found(_) => slot_ui::LabelTab::Found {
                    thumbs: &self.version_thumbs,
                    captions: &self.version_captions,
                    at: picker.version(),
                },
            },
            marker: picker.marker(),
            inks: shell_picker::MARKERS.map(|(_, ink)| ink),
            remove: picker.offers_remove(),
            search: picker.offers_search(),
            wear: (picker.offers_new_cart() || picker.swapping()).then(|| slot_ui::WearView {
                dust: picker.wear().0,
                wear: picker.wear().1,
                new_cart: picker.offers_new_cart(),
                disc: picker.is_disc(),
                asking: picker.swapping(),
            }),
            confirming: picker.confirming(),
            sgb: picker.sgb(),
            poke: picker.motion(self.now()).0,
            clock: picker.motion(self.now()).1,
            rest_turn: self.shelf().selected_play().1,
        };
        slot_ui::draw_shell_picker(self.canvas(), &view, out);
        // The slot itself, live in the case picked, where it stands on the shelf: it springs up
        // into view for the slot's studio, hops at each new case and drops away again (Roy).
        let (_, rise) = studio_moves(picker, self.now());
        if rise > 0.01 {
            let from = out.len();
            self.draw_idle_slot(out);
            let mut dy = (1.0 - rise) * SLOT_RISE_PX;
            if let (_, Some((s, k))) = picker.slot_motion(self.now()) {
                if s < SLOT_HOP_S {
                    let u = s / SLOT_HOP_S;
                    dy -= k * SLOT_HOP_PX * (std::f32::consts::PI * u).sin() * (1.0 - u);
                }
            }
            nudge(&mut out[from..], dy.round());
            // Hopping up it bares the ground under it: that stays black on every
            // wallpaper, not the light menu ground (Roy).
            if dy.round() < 0.0 {
                let c = self.canvas();
                out.push(Draw::Rect { x: 0.0, y: c.h + dy.round(), w: c.w, h: -dy.round(), colour: [0.0, 0.0, 0.0, 1.0] });
            }
        }
    }

    fn core_faces_ready(&self) -> bool {
        let (Some((platform, stem)), Some(cart)) = (&self.core_faces_for, self.selected_cart())
        else {
            return false;
        };
        cart.platform == *platform && cart.stem == *stem
    }

    fn core_picker_input(&mut self, action: Action) {
        let press = match action {
            Action::GbaDown(Btn::Left) | Action::ShelfLeft => Press::Left,
            Action::GbaDown(Btn::Right) | Action::ShelfRight => Press::Right,
            Action::GbaDown(Btn::A) => Press::Keep,
            Action::GbaDown(Btn::B) | Action::GbaDown(Btn::X) => Press::Back,
            _ => return,
        };
        let now = self.now();
        let Some(picker) = &mut self.core_picker else {
            return;
        };
        let outcome = picker.press(press, now);
        if let Outcome::Write(core) = outcome {
            self.write_core(core);
        }
    }

    fn open_game_menu(&mut self) {
        if self.game_menu.is_some() {
            return;
        }
        if self.link_active() {
            return self.refuse();
        }
        // Game Boy and Color: gambatte's own network link, over the same screens (Roy 2026-11-12).
        if self.core == Core::Gambatte {
            self.link_hardware = LinkKind::Cable;
            self.radio.ask(RadioJob::Warm);
            self.game_menu = Some(GameMenu::Pick(self.last_role));
            return;
        }
        if self.core == Core::Mgba {
            let wireless = self
                .seated()
                .is_some_and(|stem| self.link_mode(stem).0 == LinkKind::Wireless);
            if wireless {
                self.hud.toast(Toast::NeedsGpsp, self.now());
                return;
            }
            self.link_hardware = LinkKind::Cable;
            self.radio.ask(RadioJob::Warm);
            self.game_menu = Some(GameMenu::Pick(self.last_role));
            return;
        }
        if self.platform != Platform::Gba {
            self.hud.toast(Toast::NoLink, self.now());
            return;
        }
        let carried = self
            .seated()
            .and_then(|stem| self.auto_link(stem))
            .is_some_and(|(cart, _)| link_carried(&cart.code, &cart.title));
        if !carried {
            self.hud.toast(Toast::NoLink, self.now());
            return;
        }
        if self.core != Core::Gpsp {
            self.hud.toast(Toast::NeedsGpsp, self.now());
            return;
        }
        let hardware = self
            .seated()
            .map_or(LinkKind::Cable, |stem| self.link_mode(stem).0);
        self.link_hardware = hardware;
        self.radio.ask(RadioJob::Warm);
        self.game_menu = Some(GameMenu::Pick(self.last_role));
    }

    fn game_menu_shortcut(&mut self) {
        let Some(client_id) = self.link_client_id() else {
            return self.open_game_menu();
        };
        let now = self.now();
        self.game_menu = Some(GameMenu::Linked {
            role: LinkRow::from_client_id(client_id),
            worked: now,
            since: now,
            opened: true,
        });
    }

    fn end_link_from_menu(&mut self) {
        let role = self
            .link_client_id()
            .map_or(self.last_role, LinkRow::from_client_id);
        self.end_link();
        self.hud.toast(Toast::LinkEnded, self.now());
        self.unplug(role);
    }

    fn unplug(&mut self, role: LinkRow) {
        self.unplug_to_pick = false;
        self.game_menu = Some(GameMenu::Unplug {
            role,
            since: self.now(),
        });
    }

    pub fn set_radio_jobs(&mut self, jobs: Box<dyn RadioJobs>) {
        self.radio = jobs;
    }

    fn game_menu_input(&mut self, action: Action) {
        let Some(menu) = self.game_menu else {
            return;
        };
        match menu {
            GameMenu::Pick(role) => match action {
                Action::GbaDown(Btn::Left) | Action::GbaDown(Btn::Right) => {
                    self.last_role = role.other();
                    self.game_menu = Some(GameMenu::Pick(role.other()));
                }
                Action::GbaDown(Btn::Select) => self.switch_hardware(),
                Action::GbaDown(Btn::A) => self.pick_link(role),
                Action::GbaDown(Btn::B) | Action::GameMenu => self.close_game_menu(),
                _ => {}
            },
            GameMenu::Working { .. } => {
                if action == Action::GbaDown(Btn::B) {
                    if let Some(starting) = &mut self.starting {
                        starting.starter.cancel();
                    }
                    if let Some(reload) = &mut self.reload {
                        reload.cancelled = true;
                    }
                }
            }
            GameMenu::Linked { opened: true, .. } => match action {
                Action::GbaDown(Btn::A) => self.end_link_from_menu(),
                Action::GbaDown(Btn::B) | Action::GameMenu => self.close_game_menu(),
                _ => {}
            },
            GameMenu::Linked { .. } => {}
            GameMenu::Failed { .. } => {
                if matches!(
                    action,
                    Action::GbaDown(Btn::A) | Action::GbaDown(Btn::B) | Action::GameMenu
                ) {
                    self.close_game_menu();
                }
            }
            GameMenu::Unplug { .. } => {}
        }
    }

    pub fn start_link(&mut self, starter: LinkStarter, client_id: u16) {
        self.start_link_from(starter, client_id, self.now());
    }

    fn start_link_from(&mut self, starter: LinkStarter, client_id: u16, since: Millis) {
        if let Some(mut old) = self.starting.replace(LinkStarting { starter, client_id }) {
            old.starter.cancel();
        }
        self.game_menu = Some(GameMenu::Working {
            role: LinkRow::from_client_id(client_id),
            step: LinkStep::Radio,
            since,
        });
    }

    fn switch_hardware(&mut self) {
        let Some(stem) = self.seated().map(str::to_string) else {
            return;
        };
        if !self.link_switchable(&stem) {
            return self.refuse();
        }
        let other = self.link_hardware.other();
        self.link_hardware = other;
        self.link_choices.insert(stem, other);
    }

    fn link_switchable(&self, stem: &str) -> bool {
        self.platform == Platform::Gba && self.auto_link(stem).is_some_and(|(cart, auto)| {
            serial_option(self.link_hardware.other(), auto, &cart.code, &cart.title)
                != serial_option(self.link_hardware, auto, &cart.code, &cart.title)
        })
    }

    /// The real starter for this cart, which names its game to the other handheld by header code.
    fn spawn_link(&self, role: LinkRow) -> LinkStarter {
        let game = self.seated_cart().map_or("", |c| c.code.as_str());
        LinkStarter::spawn(role.role(), link_port(), game)
    }

    fn pick_link(&mut self, role: LinkRow) {
        let Some(stem) = self.seated().map(str::to_string) else {
            return;
        };
        let loaded = self.link_loaded.unwrap_or("auto");
        if self.core == Core::Mgba {
            let player = role.client_id() as u8;
            if self.link_player == Some(player) {
                return self.start_link(self.spawn_link(role), role.client_id());
            }
            if self.snapshot.as_ref().is_some_and(|s| !s.resume_trusted()) {
                return self.refuse();
            }
            self.link_player = Some(player);
            self.link_reload = Some((stem.clone(), loaded));
            self.reload = Some(Reload {
                stem,
                role,
                cancelled: false,
                from: self.link_hardware,
                from_serial: loaded,
                fallback: false,
            });
            self.game_menu = Some(GameMenu::Working {
                role,
                step: LinkStep::Radio,
                since: self.now(),
            });
            return;
        }
        let (_, serial) = self.link_mode(&stem);
        if serial == loaded {
            return self.start_link(self.spawn_link(role), role.client_id());
        }
        if self.snapshot.as_ref().is_some_and(|s| !s.resume_trusted()) {
            return self.refuse();
        }
        self.link_reload = Some((stem.clone(), serial));
        self.reload = Some(Reload {
            stem,
            role,
            cancelled: false,
            from: self.link_hardware.other(),
            from_serial: loaded,
            fallback: false,
        });
        self.game_menu = Some(GameMenu::Working {
            role,
            step: LinkStep::Radio,
            since: self.now(),
        });
    }

    fn refuse_seated(&mut self) {
        self.close_game_menu();
        let caught = self.seat();
        let cart = match &mut self.phase {
            Phase::Playing { cart } => Some(std::mem::take(cart)),
            Phase::Doze { cart } => {
                *cart = None;
                None
            }
            _ => None,
        };
        if let Some(cart) = cart {
            self.refuse_out(cart, caught);
        }
    }

    fn close_game_menu(&mut self) {
        self.game_menu = None;
        if let Some(mut starting) = self.starting.take() {
            starting.starter.cancel();
        }
        if !self.link_active() {
            self.radio.ask(RadioJob::Cool);
        }
        let uncollected =
            self.link_reload.is_some() && self.reload.as_ref().is_some_and(|r| !r.fallback);
        if uncollected {
            self.link_reload = None;
            self.reload = None;
        } else if let Some(reload) = &mut self.reload {
            reload.cancelled = true;
        }
    }

    fn working_role(&self, client_id: u16) -> (LinkRow, Millis) {
        match self.game_menu {
            Some(GameMenu::Working { role, since, .. }) => (role, since),
            _ => (LinkRow::from_client_id(client_id), self.now()),
        }
    }

    fn poll_link(&mut self) {
        let Some(mut starting) = self.starting.take() else {
            return;
        };
        match starting.starter.poll() {
            None => self.starting = Some(starting),
            Some(LinkProgress::At(step)) => {
                if let Some(GameMenu::Working { role, since, .. }) = self.game_menu {
                    self.game_menu = Some(GameMenu::Working { role, step, since });
                }
                self.starting = Some(starting);
            }
            Some(LinkProgress::Ready(link)) => {
                let (role, worked) = self.working_role(starting.client_id);
                self.game_menu = Some(GameMenu::Linked {
                    role,
                    worked,
                    since: self.now(),
                    opened: false,
                });
                self.begin_link(starting.client_id);
                if self.core == Core::Gambatte {
                    self.link_gb_peer = link.peer_ip();
                }
                self.link_transport = Some((starting.client_id, Box::new(link)));
            }
            // Cancel is not Close (Roy 2026-11-13): once the cancel lands, the plug comes back
            // out and the role picker stays up; a second B closes it.
            Some(LinkProgress::Failed(LinkFail::Cancelled)) => {
                let (role, _) = self.working_role(starting.client_id);
                self.unplug(role);
                self.unplug_to_pick = true;
            }
            Some(LinkProgress::Failed(fail)) => {
                let (role, worked) = self.working_role(starting.client_id);
                self.game_menu = Some(GameMenu::Failed {
                    role,
                    fail,
                    worked,
                    since: self.now(),
                });
            }
        }
    }

    fn write_core(&self, core: Core) {
        let (Some(root), Some(cart)) = (
            self.root.clone(),
            self.shelf().carts.get(self.shelf().index),
        ) else {
            return;
        };
        if let Err(e) = slot_store::write_selected_core(&root, &cart.stem, core) {
            eprintln!("slot: core: could not write selected_core.txt: {e}");
        }
    }

    /// VOL+ and POWER: keep the next frame as it shows, HUD aside. A volume step the
    /// chord began with is taken back.
    fn screenshot(&mut self) {
        if matches!(self.phase, Phase::Doze { .. })
            || self.shutting_down()
            || self.capturing
            || self.root().is_none()
        {
            return;
        }
        let now = self.now();
        if let Some(&(volume, muted, at)) = self.vol_before.last() {
            if now.saturating_sub(at) <= SHOT_CHORD_MS {
                *self.level_mut() = volume;
                *self.muted_mut() = muted;
                self.vol_before.clear();
                self.persist_soon();
            }
        }
        if self.hud.kind == HudKind::Volume {
            self.hud.shown_at = None;
        }
        self.shot_pending = true;
    }

    /// Two shots in one second keep apart: "… 2.png", "… 3.png".
    fn free_shot_path(&self, path: PathBuf) -> PathBuf {
        let taken = |p: &PathBuf| p.exists() || self.last_shot.as_ref() == Some(p);
        if !taken(&path) {
            return path;
        }
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("slot")
            .to_string();
        (2..)
            .map(|n| path.with_file_name(format!("{stem} {n}.png")))
            .find(|p| !taken(p))
            .unwrap_or(path)
    }

    pub fn shot_pending(&self) -> bool {
        self.shot_pending
    }

    /// The frame the screenshot asked for, read back: written to the card, then the flash.
    pub fn save_screenshot(&mut self, rgba: Vec<u8>, w: u32, h: u32) {
        self.shot_pending = false;
        let Some(root) = self.root().map(Path::to_path_buf) else {
            return;
        };
        let stamp = slot_store::format_stamp(self.wall_secs());
        let path = match (
            matches!(self.phase, Phase::Playing { .. }),
            self.cart_in_slot(),
        ) {
            (true, Some((platform, stem))) => root
                .join("Screenshots")
                .join(platform.dir_name())
                .join(format!("{stem} {stamp}.png")),
            _ => root.join("Screenshots").join(format!("slot {stamp}.png")),
        };
        let path = self.free_shot_path(path);
        self.last_shot = Some(path.clone());
        crate::screenshot::save(path, rgba, w, h);
        let now = self.now();
        self.shot_flash = Some(now);
        self.hud.toast(Toast::ScreenshotSaved, now);
    }

    /// The Screenshots page: this game's from the in-game menu, every one from the main menu.
    fn open_shots(&mut self, in_game: bool) {
        let Some(root) = self.root().map(Path::to_path_buf) else {
            return;
        };
        let list = match (in_game, self.cart_in_slot()) {
            (true, Some((platform, stem))) => crate::shots::for_game(&root, platform, &stem),
            (true, None) => return,
            (false, _) => crate::shots::all(&root),
        };
        // Nothing taken yet: shake no, like States with nothing saved, and stay in the menu.
        if list.is_empty() {
            return self.refuse();
        }
        self.shot_pics.clear();
        // It opens straight on the full-screen picture, with its hints showing.
        self.shots_closing = None;
        self.shot_power = 0.0;
        if !in_game {
            self.menu_leave = Some((self.now() as u64, QuickRow::Screenshots));
        }
        let mut view = crate::shots::ShotView::new(list, in_game, self.now());
        view.hint_hold = SHOT_HINTS_MS as f32 / 1000.0;
        self.shots = Some(view);
    }

    /// Close the page when what it was opened from has gone (the game ended, the menu closed).
    fn keep_shots(&mut self, dt: f32) {
        let step = match self.shots_closing {
            Some(_) => -dt / POWER_OFF_S,
            None => dt / POWER_ON_S,
        };
        self.shot_power = (self.shot_power + step).clamp(0.0, 1.0);
        if self.shots_closing.is_some_and(|at| self.now() as u64 >= at + (POWER_OFF_S * 1000.0) as u64) {
            self.shots_closing = None;
            self.shots = None;
            self.shot_pics.clear();
        }
        let Some(view) = &mut self.shots else {
            return;
        };
        view.ease(dt);
        let home = match view.in_game {
            true => matches!(self.phase, Phase::Playing { .. }) && self.in_game_menu.is_some(),
            false => matches!(self.phase, Phase::QuickMenu { .. }),
        };
        if !home {
            self.shots = None;
            self.shot_pics.clear();
        }
    }

    fn shots_input(&mut self, action: Action) {
        if self.shots_closing.is_some() {
            return;
        }
        let Some(view) = &mut self.shots else {
            return;
        };
        // Any key brings the full-screen hints back for a while.
        view.hint_hold = SHOT_HINTS_MS as f32 / 1000.0;
        if view.confirm {
            match action {
                Action::GbaDown(Btn::A) | Action::Insert => {
                    view.confirm = false;
                    view.delete_selected();
                }
                Action::GbaDown(Btn::B) | Action::QuickMenu => view.confirm = false,
                _ => {}
            }
            return;
        }
        match action {
            Action::GbaDown(Btn::Left) | Action::ShelfLeft => {
                view.step(false);
            }
            Action::GbaDown(Btn::Right) | Action::ShelfRight => {
                view.step(true);
            }
            Action::GbaDown(Btn::Y) if !view.shots.is_empty() => view.confirm = true,
            Action::GbaDown(Btn::B) if !view.in_game => self.shots_closing = Some(self.now() as u64),
            Action::GbaDown(Btn::B) => {
                self.shots = None;
                self.shot_pics.clear();
            }
            Action::QuickMenu => {
                let in_game = view.in_game;
                self.shots = None;
                self.shot_pics.clear();
                if in_game {
                    self.in_game_menu = None;
                } else if matches!(self.phase, Phase::QuickMenu { .. }) {
                    self.phase = Phase::Shelf;
                }
            }
            _ => {}
        }
    }

    fn draw_shots(&self, view: &crate::shots::ShotView, out: &mut Vec<Draw>) {
        if view.zoom < 1.0 {
            self.draw_under_book(out);
        } else if view.full {
            // The picture fills the screen and the booklet is not drawn: it stays open.
            slot_ui::book_hold(self.now() as u64);
        }
        let light = self.about_light();
        let full_hints = view.hints;
        // Like Game Settings: the menu fades out over the picture, and back in when it closes.
        let smooth = |t: f32| t * t * (3.0 - 2.0 * t);
        let opening = match (self.menu_leave, view.in_game) {
            (Some((_, row)), false) => (self.shot_power < 1.0 && self.shots_closing.is_none()).then_some((0.0, row)),
            _ => None,
        };
        // The menu stays put under the turning-on and turning-off picture.
        if let Some((_, row)) = opening {
            self.draw_quick_page(&row, true, out);
        } else if self.shots_closing.is_some() {
            self.draw_quick_page(&QuickRow::Screenshots, false, out);
        }
        slot_ui::ShotPage {
            count: view.shots.len(),
            sel: view.sel,
            pos: view.pos,
            pics: &self.shot_pics,
            full: view.full,
            zoom: view.zoom,
            hints: full_hints,
            confirm: view.confirm,
            faces: self.shot_faces.as_ref(),
            ink: self.menu_ink(),
            ground: slot_ui::theme::menu_flat(light),
            canvas: self.canvas(),
            now: self.now(),
            power: self.shot_power,
        }
        .draw(out);
        // A full page like the settings pages: no clock, battery or Wi-Fi in the corners.
    }

    pub fn shot_view(&self) -> Option<&crate::shots::ShotView> {
        self.shots.as_ref()
    }

    pub fn set_shot_faces(&mut self, faces: slot_ui::ShotFaces) {
        self.shot_faces = Some(faces);
    }

    pub fn shot_faces_mut(&mut self) -> Option<&mut slot_ui::ShotFaces> {
        self.shot_faces.as_mut()
    }

    pub fn set_shot_pics(&mut self, pics: Vec<(usize, TexId, f32)>) {
        self.shot_pics = pics;
    }

    /// START+SELECT+L+R: the cart starts over, as from power on.
    fn reset_game(&mut self) {
        if !(matches!(self.phase, Phase::Playing { .. }) && self.game_ready) || self.link_active() {
            return;
        }
        self.reset_pending = true;
        self.in_game_menu = None;
        self.cheat_page = None;
        self.ach_page = None;
        self.hud.toast(Toast::GameReset, self.now());
    }

    pub fn take_reset(&mut self) -> bool {
        std::mem::take(&mut self.reset_pending)
    }

    /// Shutting down with a game playing and Resume Game on: keep its picture for the boot
    /// screen, as the device will start back into that game.
    fn begin_capture(&mut self) {
        let playing = matches!(self.phase, Phase::Playing { .. }) && self.game_ready;
        self.capturing = playing && self.state.resume_game && !self.link_active();
    }

    pub fn capturing(&self) -> bool {
        self.capturing
    }

    pub fn set_boot_picture(&mut self, rgba: Vec<u8>, w: u32, h: u32) {
        self.capturing = false;
        self.boot_picture = Some((rgba, w, h));
    }

    pub fn take_boot_picture(&mut self) -> Option<(Vec<u8>, u32, u32)> {
        self.boot_picture.take()
    }

    pub fn picture_wanted(&self) -> bool {
        self.picture_wanted && self.resume_picture.is_none()
    }

    pub fn set_resume_picture(&mut self, tex: Option<TexId>) {
        self.picture_wanted = false;
        self.resume_picture = tex;
    }

    pub fn resume_picture_done(&self) -> bool {
        self.resume_picture.is_some()
            && matches!(self.phase, Phase::Playing { .. })
            && self.game_ready
    }

    pub fn clear_resume_picture(&mut self) -> Option<TexId> {
        self.resume_picture.take()
    }

    fn begin_restart(&mut self) {
        if self.shutting_down() {
            return;
        }
        self.radio.wifi(WifiJob::RomManagerOff);
        if self.link_active() {
            self.end_link();
        }
        self.begin_capture();
        self.close_game_menu();
        self.remember_shelf();
        self.restarting = true;
        self.act_at = self.now() + SHUTDOWN_SHOW_MS;
        self.set_led(LedState::Off);
    }

    fn begin_power_off(&mut self) {
        if self.powering_off {
            return;
        }
        if self.link_active() {
            self.end_link();
        }
        self.begin_capture();
        self.close_game_menu();
        self.remember_shelf();
        self.powering_off = true;
        self.act_at = self.now() + SHUTDOWN_SHOW_MS;
        self.set_led(LedState::Off);
    }

    pub fn on_battery(&mut self, b: Battery) {
        if b.percent > BATTERY_CRITICAL || self.powering_off {
            return;
        }
        if matches!(b.charge, Charge::Charging | Charge::Full) {
            return;
        }
        self.flush_resume();
        self.begin_power_off();
    }

    fn doze_expired(&self) -> bool {
        if self.link_active() {
            return false;
        }
        let (Phase::Doze { .. }, Some(power)) = (&self.phase, &self.power) else {
            return false;
        };
        // Powered off only where the deep sleep could not be had, and never before it was due.
        let timeout = (power.timeout().as_millis() as Millis).max(self.deep_sleep_after());
        self.deep_tried && self.now().saturating_sub(self.dozed_at) >= timeout
    }

    /// Something is going on that is not a press: Auto Sleep starts counting again.
    pub fn keep_awake(&mut self) {
        self.last_activity = self.now();
    }

    /// Files go over the network with no button pressed: the console stays awake for them.
    fn rom_manager_open(&self) -> bool {
        self.list_page
            .as_ref()
            .is_some_and(|p| p.kind == list_page::Kind::RomManager && !p.closing())
            || crate::link_radio::web_active()
    }

    fn auto_sleep_expired(&self) -> bool {
        let mut timeout = Millis::from(self.state.auto_sleep_secs) * 1_000;
        // Intros and cutscenes play with no press: in a game the screen waits far longer.
        if timeout > 0 && matches!(self.phase, Phase::Playing { .. }) {
            timeout = timeout.max(GAME_SLEEP_MIN_MS);
        }
        timeout > 0
            && !self.powering_off
            && !self.link_active()
            && !self.rom_manager_open()
            && !matches!(self.phase, Phase::Doze { .. })
            && self.now().saturating_sub(self.last_activity) >= timeout
    }

    pub fn settle_saves(&mut self) {
        self.state_writer.flush();
        if let Some(h) = self.pending_save.take() {
            let _ = h.join();
        }
    }

    fn autosave(&mut self) {
        self.autosave_at = self.now() + AUTOSAVE_MS;
        self.settle_saves();
        let resume = self.now() >= self.resume_at;
        if resume {
            self.resume_at = self.now() + RESUME_MS;
        }
        let (Some(root), Some(snapshot), Some(cart)) = (&self.root, &self.snapshot, self.seated())
        else {
            return;
        };
        let (state, sav, what) = if resume {
            let Some(state) = snapshot.state() else {
                eprintln!("slot: autosave: the core gave up no state");
                return;
            };
            let (state, sav) = trusted_write(snapshot.as_ref(), state, "autosave");
            (state, sav, "autosave")
        } else {
            match trusted_sav(snapshot.as_ref(), "autosave") {
                Some(sav) => (None, Some(sav), "in-game save"),
                None => return,
            }
        };
        let (root, platform, core, cart) =
            (root.clone(), self.platform, self.core, cart.to_owned());
        let failing = self.card_writes.clone();
        let write = move || {
            let written = persist::flush(
                &root,
                platform,
                core,
                &cart,
                state.as_deref(),
                sav.as_deref(),
            );
            if let Err(e) = &written {
                eprintln!("slot: {what}: {e}");
            }
            failing.wrote(what, &written);
        };
        match std::thread::Builder::new()
            .name("slot-autosave".into())
            .spawn(write)
        {
            Ok(h) => self.pending_save = Some(h),
            Err(e) => eprintln!("slot: autosave: no writer thread: {e}"),
        }
    }

    pub fn flush_resume(&mut self) {
        self.settle_saves();
        self.autosave_at = self.now() + AUTOSAVE_MS;
        self.resume_at = self.now() + RESUME_MS;
        let (Some(root), Some(snapshot), Some(cart)) = (&self.root, &self.snapshot, self.seated())
        else {
            return;
        };
        let Some(state) = snapshot.state() else {
            eprintln!("slot: flush: the core gave up no state");
            return;
        };
        let (state, sav) = trusted_write(snapshot.as_ref(), state, "flush");
        let written = persist::flush(
            root,
            self.platform,
            self.core,
            cart,
            state.as_deref(),
            sav.as_deref(),
        );
        if let Err(e) = &written {
            eprintln!("slot: flush: {e}");
        }
        self.card_writes.wrote("flush", &written);
    }

    fn ring(&self) -> Option<StateRing> {
        let (Some(root), Some(cart)) = (&self.root, self.seated()) else {
            return None;
        };
        Some(StateRing::new(root, self.platform, self.core, cart))
    }

    fn seated(&self) -> Option<&str> {
        match &self.phase {
            Phase::Playing { cart } | Phase::Polaroids { cart } => Some(cart),
            _ => None,
        }
    }

    /// The saves on the card once a save being written is in: waits for it, at most 3 s.
    fn entries_settled(&self) -> Vec<StateEntry> {
        if let Some(h) = &self.pending_save {
            let until = std::time::Instant::now() + std::time::Duration::from_secs(3);
            while !h.is_finished() && std::time::Instant::now() < until {
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
        }
        self.entries()
    }

    fn entries(&self) -> Vec<StateEntry> {
        self.ring().and_then(|r| r.list().ok()).unwrap_or_default()
    }

    /// Nothing saved for this game yet (looked at once a second, not every frame).
    fn no_states(&self) -> bool {
        let (at, none) = self.states_probe.get();
        if self.now().saturating_sub(at) < 1000 && at != 0 {
            return none;
        }
        let none = self.entries_settled().is_empty();
        self.states_probe.set((self.now().max(1), none));
        none
    }

    fn open_polaroids(&mut self) {
        if self.link_active() {
            return self.refuse();
        }
        let entries = self.entries_settled();
        if entries.is_empty() {
            return self.refuse();
        }
        let Phase::Playing { cart } = &mut self.phase else {
            return;
        };
        let cart = std::mem::take(cart);
        self.polaroids = Some(Polaroids::new(entries));
        self.phase = Phase::Polaroids { cart };
        self.push_hint_faces();
    }

    fn close_polaroids(&mut self) {
        let Phase::Polaroids { cart } = &mut self.phase else {
            return;
        };
        let cart = std::mem::take(cart);
        self.polaroids = None;
        self.phase = Phase::Playing { cart };
        if std::mem::take(&mut self.states_from_menu) {
            self.in_game_menu = Some(QuickRow::States);
        }
    }

    fn load_selected(&mut self) {
        let state = self
            .polaroids
            .as_ref()
            .and_then(|p| p.selected())
            .map(|e| e.state.clone());
        let refused = state.map(|state| self.load_file(&state)) == Some(false);
        if !refused {
            self.states_from_menu = false;
            self.close_polaroids();
        }
    }

    /// Y on a state asks first: A deletes it, B keeps it.
    fn ask_state_delete(&mut self) {
        let faces = self.state_confirm;
        if let (Some(p), Some(faces)) = (&mut self.polaroids, faces) {
            if !p.is_empty() {
                p.confirm = Some(faces);
            }
        }
    }

    fn end_state_confirm(&mut self) {
        if let Some(p) = &mut self.polaroids {
            p.confirm = None;
        }
    }

    pub fn set_state_confirm_faces(&mut self, faces: slot_ui::ConfirmFaces) {
        self.state_confirm = Some(faces);
    }

    fn delete_selected(&mut self) {
        self.settle_saves();
        let stamp = self
            .polaroids
            .as_ref()
            .and_then(|p| p.selected())
            .map(|e| e.stamp.clone());
        let (Some(stamp), Some(ring)) = (stamp, self.ring()) else {
            return;
        };
        if let Err(e) = ring.remove(&stamp) {
            eprintln!("slot: delete: {e}");
            return;
        }
        let Some(p) = &mut self.polaroids else {
            return;
        };
        p.remove_selected();
        if p.is_empty() {
            self.close_polaroids();
        }
    }

    fn load_newest(&mut self) {
        let Some(newest) = self.entries_settled().first().map(|e| e.state.clone()) else {
            return self.refuse();
        };
        self.load_file(&newest);
    }

    fn load_file(&mut self, state: &Path) -> bool {
        if !self.may_load_state() {
            self.refuse();
            return false;
        }
        let Some(snapshot) = &self.snapshot else {
            return false;
        };
        let bytes = match std::fs::read(state) {
            Ok(bytes) => bytes,
            Err(e) => {
                eprintln!("slot: load: {e}");
                return false;
            }
        };
        snapshot.load(bytes);
        self.hud.toast(Toast::StateLoaded, self.now());
        true
    }

    fn save_state(&mut self) {
        let (Some(ring), Some(snapshot)) = (self.ring(), &self.snapshot) else {
            return;
        };
        if !snapshot.resume_trusted() {
            eprintln!("slot: save: the core refused the resume it was given, not pushing a state");
            return self.refuse();
        }
        let Some(state) = snapshot.state() else {
            eprintln!("slot: save: the core gave up no state");
            return;
        };
        let thumb = snapshot.thumb().unwrap_or_default();
        let stamp = free_stamp(&ring, self.wall_secs());
        // A PlayStation state is 4 MB: written with fsync on a slow card it holds the screen
        // for seconds. The card is written on its own thread (temp file, then rename), and a
        // save asked for while the last is still being written is declined, never waited on.
        let writing = self.pending_save.as_ref().is_some_and(|h| !h.is_finished());
        if writing {
            eprintln!("slot: save: the last save is still being written, not starting another");
            return;
        }
        self.settle_saves();
        let failing = self.card_writes.clone();
        let write = move || {
            let pushed = ring.push(&state, &thumb, &stamp);
            if let Err(e) = &pushed {
                eprintln!("slot: save: {e}");
            }
            failing.wrote("save state", &pushed);
        };
        match std::thread::Builder::new().name("slot-save".into()).spawn(write) {
            Ok(h) => self.pending_save = Some(h),
            Err(e) => {
                eprintln!("slot: save: no writer thread: {e}");
                return;
            }
        }
        self.hud.toast(Toast::StateSaved, self.now());
    }

    pub fn set_legend_faces(&mut self, faces: Vec<TexId>) {
        self.legend_faces = faces;
        self.push_hint_faces();
    }

    fn push_hint_faces(&mut self) {
        let faces = self.legend_faces.clone();
        if let Some(p) = &mut self.polaroids {
            p.set_hint_faces(faces);
        }
    }

    pub fn set_icon_faces(&mut self, faces: Vec<TexId>) {
        self.hud.set_icons(faces);
    }

    pub fn set_toast_faces(&mut self, faces: Vec<TexId>) {
        self.hud.set_toasts(faces);
    }

    pub fn set_toast_sizes(&mut self, sizes: Vec<(u32, u32)>) {
        self.hud.set_toast_sizes(sizes);
    }

    pub fn show_toast(&mut self, toast: Toast) {
        let now = self.now();
        self.hud.toast(toast, now);
    }

    pub fn toast_tex(&self, toast: Toast) -> Option<TexId> {
        self.hud.toast_tex(toast)
    }

    pub fn toast(&self) -> Option<Toast> {
        self.hud.said(self.now())
    }

    /// New labels are cached in the background while no game is running.
    pub fn labels_may_cache(&self) -> bool {
        matches!(
            self.phase,
            Phase::SetClock { .. }
                | Phase::Shelf
                | Phase::QuickMenu { .. }
                | Phase::About
                | Phase::ScreenColors
                | Phase::ScreenColorsPage
                | Phase::Buttons { .. }
        )
    }

    /// The caching banner takes the top bar on the shelf while nothing else is in it.
    pub fn labels_banner_shown(&self) -> bool {
        let now = self.now();
        self.on_shelf()
            && self.core_picker.is_none()
            && self.shell_picker.is_none()
            && !self.hud.visible(now)
            && self.hud.said(now).is_none()
    }

    pub fn say_labels_ready(&mut self) {
        self.hud.toast(Toast::LabelsReady, self.now());
    }

    pub fn card_alarm(&self) -> bool {
        self.hud.alarmed()
    }

    pub fn polaroid_entries(&self) -> &[StateEntry] {
        match &self.polaroids {
            Some(p) => &p.entries,
            None => &[],
        }
    }

    pub fn set_polaroid_faces(&mut self, faces: Vec<TexId>) {
        if let Some(p) = &mut self.polaroids {
            p.set_faces(faces);
        }
    }

    /// The save the console shows now: its picture, which of how many, and whether Y asked
    /// to delete it.
    pub fn save_window_of(&self) -> Option<(std::path::PathBuf, usize, usize, bool)> {
        let p = self.polaroids.as_ref()?;
        let e = p.selected()?;
        Some((e.thumb.clone(), p.index, p.entries.len(), p.confirm.is_some()))
    }

    pub fn polaroid_stamp(&self) -> Option<&str> {
        self.polaroids
            .as_ref()
            .and_then(|p| p.selected())
            .map(|e| e.stamp.as_str())
    }

    pub fn polaroid_title(&self, now: &str) -> String {
        self.polaroids
            .as_ref()
            .map_or_else(String::new, |p| p.title(now))
    }

    pub fn set_polaroid_title_face(&mut self, face: TexId, w: u32, h: u32) {
        if let Some(p) = &mut self.polaroids {
            p.set_title_face(Some((face, w, h)));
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
        Platform::Gba | Platform::Nes | Platform::Snes | Platform::Psx => 0,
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
    pub wps: bool,
    /// In the empty field instead of the purpose's own words.
    pub placeholder: Option<String>,
    /// A "do this" page laid out like an instruction booklet.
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
        Platform::Snes | Platform::Psx => 4,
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
