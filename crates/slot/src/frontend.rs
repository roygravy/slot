
use std::time::{Duration, Instant};

use slot_gfx::{Compositor, Draw, ScreenEffect, TexId, OUT_H, OUT_W};

/// Labels cached quicker than this are done before the banner would show them.
/// The studio's Model row words: the SNES's, the Game Boy's, the Super Game Boy's, the Game Boy
/// slot's, then the Advance slot's.
const MODEL_WORDS: [&str; 15] = [
    "PAL", "NTSC", "GB", "GBC", "Europe", "USA", "SGB 2", "DMG", "Pocket/Light", "SP", "USA/Europe",
    "Japan", "Europe", "USA", "Japan",
];
const REBUILD_BANNER_AFTER: Duration = Duration::from_millis(600);
const PAPER: &[u8] = include_bytes!("../assets/paper.png");
const GBA_LCD_OVERLAY: &[u8] = include_bytes!("../assets/gba_lcd_overlay.png");
use slot_input::{InputSource, Millis};
use slot_power::{Platform, Power};
use slot_store::{format_stamp, BezelPick, Platform as Console};
use slot_ui::{
    arrows_hint_coloured, arrows_hint_face, badge_face, bezel_face, cart_shadow, chip_face,
    chip_shadow_face, clock_text, date_time_text_in, default_game_bezel_face, footer_ink,
    game_bezel_face, hint_coloured, hint_face, icon_face, menu_face, photo_face, quick_caret_face,
    quick_legend_faces, quick_pointer_face, quick_value_face,
    rebuild_banner_face, set_clock_hint_face, slot_back, slot_back_light, slot_front,
    slot_front_light, socket_face, toast_face, wallpaper_face, word_ink, CartFace,
    Icon, LinkBadge, Mould, QuickMenuFaces, QuickRow, QuickValue, RebuildBanner, Toast, UndoFace,
    BOLT_PX, HUD_ICON_PX, HUD_INK, LEGEND,
};

use crate::app::{App, LinkRow, Phase};
use crate::build_info::Build;
use crate::cart_faces::CartFaces;
use crate::face_builder::FaceBuilder;
use crate::label_cache::{self, Rebuild};
use crate::link_art_builder::LinkArtBuilder;
use crate::link_screen::{LinkSprites, Sprite};
use crate::link_start::{LinkFail, LinkStep};
use crate::session::Session;
use slot_ui::SgbModel;

const DOZE_TIMEOUT: Duration = Duration::from_secs(300);


pub struct Frontend {
    labels: crate::labels::Labels,
    // Started once Home Wi-Fi is connected, not at boot: the network is not up yet then.
    cheat_fetch: Option<crate::cheat_fetch::CheatFetch>,
    cheat_probe: Option<Instant>,
    /// The games on the shelves the label and cheat workers were last started for.
    games_rev: u64,
    /// The game's last frame, kept so the Screen menu can be painted into it while the game
    /// stands still behind the menu, and whether the picture now shown carries the menu.
    last_frame: Vec<u8>,
    menu_painted: bool,
    /// The game just started, its cheats asked after at once, ahead of the rest.
    /// The open game's manual cover: what it was asked for (game, online) and the worker.
    cache_checked: bool,
    /// The game picture holds a game's frames (wiped when the game ends), and how many frames
    /// the core had published at the last render.
    game_dirty: bool,
    save_shown: Option<String>,
    /// The console menu behind a manual: the last one drawn and how visible it is (0..1).
    menu_last: Option<slot_ui::ConsoleMenu>,
    /// Game Settings' test card: for which console `last_frame` holds it.
    gs_key: Option<(slot_store::Platform, Option<&'static str>)>,
    /// The FPS counter: when the count was taken, the frames then, and the number shown.
    fps_seen: Option<(Instant, u64, u32)>,
    menu_alpha: f32,
    menu_alpha_at: Option<u64>,
    save_frame: Vec<u8>,
    last_published: u64,
    cover_now: Option<((slot_store::Platform, String, bool), crate::cover_fetch::CoverFetch)>,
    #[cfg(feature = "retroachievements")]
    ra_art: Option<crate::ra_art::RaArt>,
    manual_pre: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    manual_whole_probe: Option<Instant>,
    /// The open game's manual pages: the worker, what it was last asked for, the textures the
    /// pages are in.
    manual_now: Option<(crate::manual_fetch::ManualFetch, Vec<usize>)>,
    manual_slots: Vec<(Option<TexId>, Option<usize>)>,
    manual_probe: Option<Instant>,
    cheat_now: Option<(Option<(slot_store::Platform, String)>, Option<crate::cheat_fetch::CheatFetch>)>,
    /// The label worker has run with Home Wi-Fi connected.
    was_online: bool,
    #[cfg(feature = "retroachievements")]
    ra_drawn: Option<std::time::Instant>,
    /// When kept unlocks were last looked at outside a game.
    #[cfg(feature = "retroachievements")]
    kept_at: Option<Instant>,
    /// Two textures for the achievements page, taken in turn as the page turns: the page
    /// turning away keeps its own picture (Roy 19-nov: it fell apart while turning).
    #[cfg(feature = "retroachievements")]
    ra_bufs: [Option<(slot_gfx::TexId, u32, u32)>; 2],
    #[cfg(feature = "retroachievements")]
    ra_shown: Option<(usize, usize, bool)>,
    #[cfg(feature = "retroachievements")]
    ra_button_drawn: Option<(std::time::Instant, bool, bool)>,
    session: Session,
    start: Instant,
    last: Instant,
    draws: Vec<Draw>,
    polaroid_texes: Vec<TexId>,
    title_tex: Option<TexId>,
    faces: FaceBuilder,
    cart_faces: CartFaces,
    rebuild: Option<Rebuild>,
    stale_check: Option<std::sync::mpsc::Receiver<Vec<slot_store::Cart>>>,
    label_fetch: Option<std::sync::mpsc::Receiver<(slot_store::Cart, LabelFetched)>>,
    versions_fetch:
        Option<std::sync::mpsc::Receiver<(std::path::PathBuf, Option<Vec<VersionFile>>)>>,
    search_fetch: Option<std::sync::mpsc::Receiver<(u64, Option<Vec<slot_labels::Game>>)>>,
    search_tex: SearchTextures,
    /// Each version's thumbnail and caption, reused from one cart to the next.
    version_tex: Vec<(Option<TexId>, Option<TexId>)>,
    ui_faces: Option<std::sync::mpsc::Receiver<UiFaces>>,
    rebuild_faces: RebuildFaces,
    link_art: LinkArtBuilder,
    link_art_done: bool,
    core_asked: Option<(Console, String)>,
    core_tex: CoreTextures,
    core_built: Option<(Console, String)>,
    switcher: Switcher,
    clocks: Clocks,
    about: AboutFace,
    cheats: CheatTextures,
    shot_tex: ShotTextures,
    /// A game-only frame was drawn last frame and waits to be read back.
    capture_pending: bool,
    shot_pending: bool,
    quick_clock: QuickClock,
    quick_network: NetworkTextures,
    quick_zone: QuickClock,
    quick_palette: QuickPalette,
    wallpaper: WallpaperSync,
    game_bezel: BezelSync,
    look: Option<ShelfLook>,
    link_shot: Option<TexId>,
    link_shot_size: (u32, u32),
    link_shot_shown: bool,
}

/// A version of a cart's label, kept on the card while the studio shows it.
struct VersionFile {
    path: std::path::PathBuf,
    caption: String,
    thumb: Vec<u8>,
    w: u32,
    h: u32,
}

/// Where the label tab keeps the versions it shows.
const VERSIONS_DIR: &str = "System/Cache/Labels/Versions";
/// A version's thumbnail is drawn this tall; it is made at twice that.
const THUMB_H: u32 = 84;

enum LabelFetched {
    Found(std::path::PathBuf),
    Missing,
    Failed,
}

#[derive(Default)]
struct RebuildFaces {
    line: Option<TexId>,
    shown: Option<usize>,
}

#[derive(Default)]
struct QuickClock {
    dim: Option<TexId>,
    lit: Option<TexId>,
    shown: String,
}

#[derive(Default)]
struct QuickPalette {
    dim: Option<TexId>,
    lit: Option<TexId>,
    shown: &'static str,
}

#[derive(Default)]
struct BezelSync {
    tex: Option<TexId>,
    image: Option<(Console, BezelPick)>,
    labels: [String; 3],
    faces: [(Option<TexId>, Option<TexId>); 3],
}

#[derive(Default)]
struct WallpaperSync {
    tex: Option<TexId>,
    frost: Option<TexId>,
    image: Option<String>,
    label: String,
    dim: Option<TexId>,
    lit: Option<TexId>,
}

/// The Cheats page's textures, reused from one game to the next.
#[derive(Default)]
struct CheatTextures {
    rev: Option<u64>,
    counts: Option<(usize, usize)>,
    names: Vec<Option<TexId>>,
    help: Option<TexId>,
    empty: Option<TexId>,
    empty_help: Option<TexId>,
    legend: [Option<TexId>; 3],
    switches: [Option<TexId>; 2],
    more: [Option<TexId>; 2],
    badges: [Option<TexId>; 2],
}

/// The Screenshots page's faces and a few pictures, reused texture by texture.
#[derive(Default)]
struct ShotTextures {
    built: bool,
    key: Option<(u64, usize)>,
    title: Option<TexId>,
    date: Option<TexId>,
    counter: Option<TexId>,
    fixed: [Option<TexId>; 4],
    hints: [Option<TexId>; 8],
    state_line: Option<TexId>,
    polaroid: [Option<TexId>; 3],
    /// Up to five pictures: (path, texture, width at 480 high), least recently used first.
    pics: Vec<(std::path::PathBuf, TexId, f32)>,
}

#[derive(Default)]
struct AboutFace {
    tex: Option<TexId>,
}

#[derive(Default)]
struct Clocks {
    line: Option<TexId>,
    hint: Option<TexId>,
    shelf: Option<TexId>,
    picked: Option<String>,
    shown: String,
    battery: String,
    battery_tex: Option<TexId>,
    platform: String,
    platform_tex: Option<TexId>,
    title: String,
    title_tex: Option<TexId>,
    ink: [u8; 3],
}

/// Where the Game Boy slot cases' places start among the slot sets (the app's sets[16 + case]).
const SLOT_CASE_FIRST: usize = 17;

struct ShelfLook {
    slot: Vec<(TexId, TexId)>,
    /// Which of the Game Boy slot cases are painted yet (from 1 in GB_SLOT_CASES, kept at
    /// slot[SLOT_CASE_FIRST + case - 1]): each only when first shown, there are 136.
    cases_painted: Vec<bool>,
    /// Each slot set's piece for the link screen's port (None until a case is painted).
    port_crops: Vec<Option<Vec<u8>>>,
    nes_lids: [TexId; 5],
    /// The PlayStation band's body and lid atlases.
    ps_atlas: [TexId; 2],
    bolt: [TexId; 2],
    wifi: [TexId; 2],
    bt: [TexId; 2],
    port: [Option<TexId>; 2],
    legend: [Vec<(TexId, u32)>; 2],
    applied: Option<(bool, bool, bool)>,
}

#[derive(Default)]
struct Switcher {
    open: bool,
    titled: Option<String>,
}

/// The header index goes to the card a while after it changed, off the main thread.
fn save_headers_when_changed(root: std::path::PathBuf) {
    let _ = std::thread::Builder::new()
        .name("slot-headers".into())
        .spawn(move || loop {
            std::thread::sleep(std::time::Duration::from_secs(10));
            if slot_store::header_index::dirty() {
                if let Err(e) = slot_store::header_index::save(&root) {
                    eprintln!("slot: header index: {e}");
                }
            }
        });
}

mod upload;
mod paint;
mod fetch;

impl Frontend {
    pub fn boot(platform: Box<dyn Platform>) -> Self {
        Self::boot_with(platform, crate::audio::opened_sink())
    }

    pub fn boot_with(platform: Box<dyn Platform>, sink: Box<dyn crate::audio::AudioSink>) -> Self {
        let now = Instant::now();
        let root = platform.root().to_path_buf();
        let cart_faces = CartFaces::spawn(root.clone());
        save_headers_when_changed(root.clone());
        let mut session = Session::boot_with(platform.root().to_path_buf(), sink);
        crate::boot_time::mark("session");
        // Missing labels come from the artwork pack or, with Home Wi-Fi on, from LaunchBox.
        // With neither there is nothing to fetch them from, so no ROM is read for it.
        let fetch = session.app().home_wifi_on()
            || platform
                .root()
                .join("Labels")
                .join(slot_labels::build::PACK)
                .is_file();
        let labels = crate::labels::Labels::spawn(
            platform.root().to_path_buf(),
            if fetch {
                session.app().carts().cloned().collect()
            } else {
                Vec::new()
            },
        );
        let stale_check =
            Self::check_labels(platform.root(), session.app().carts().cloned().collect());
        session
            .app_mut()
            .set_power(Power::new(platform, DOZE_TIMEOUT));
        Frontend {
            labels,
            session,
            start: now,
            last: now,
            draws: Vec::new(),
            polaroid_texes: Vec::new(),
            save_shown: None,
            save_frame: Vec::new(),
            title_tex: None,
            faces: FaceBuilder::spawn(root.clone()),
            cart_faces,
            rebuild: None,
            stale_check,
            label_fetch: None,
            versions_fetch: None,
            search_fetch: None,
            search_tex: SearchTextures::default(),
            version_tex: Vec::new(),
            cheat_fetch: None,
            cheat_probe: None,
            games_rev: 0,
            cache_checked: false,
            game_dirty: false,
            last_frame: Vec::new(),
            menu_painted: false,
            menu_last: None,
            gs_key: None,
            fps_seen: None,
            menu_alpha: 0.0,
            menu_alpha_at: None,
            last_published: 0,
            cover_now: None,
            #[cfg(feature = "retroachievements")]
            ra_art: None,
            manual_pre: None,
            manual_whole_probe: None,
            manual_now: None,
            // (room for every page kept: SNES spreads around the open one, cover and back)
            manual_slots: vec![(None, None); 14],
            manual_probe: None,
            cheat_now: None,
            was_online: false,
            #[cfg(feature = "retroachievements")]
            ra_drawn: None,
            #[cfg(feature = "retroachievements")]
            kept_at: None,
            #[cfg(feature = "retroachievements")]
            ra_bufs: [None, None],
            #[cfg(feature = "retroachievements")]
            ra_shown: None,
            #[cfg(feature = "retroachievements")]
            ra_button_drawn: None,
            ui_faces: None,
            rebuild_faces: RebuildFaces::default(),
            link_art: LinkArtBuilder::spawn(),
            link_art_done: false,
            core_asked: None,
            core_tex: CoreTextures::default(),
            core_built: None,
            switcher: Switcher::default(),
            clocks: Clocks::default(),
            about: AboutFace::default(),
            cheats: CheatTextures::default(),
            shot_tex: ShotTextures::default(),
            capture_pending: false,
            shot_pending: false,
            quick_clock: QuickClock::default(),
            quick_network: NetworkTextures::default(),
            quick_zone: QuickClock::default(),
            quick_palette: QuickPalette::default(),
            wallpaper: WallpaperSync::default(),
            game_bezel: BezelSync::default(),
            look: None,
            link_shot: None,
            link_shot_size: (0, 0),
            link_shot_shown: false,
        }
    }

}

/// The studio's Wear tab words: the two meters, their states, the button and the question.
const WEAR_WORDS: [&str; 14] = [
    "Dust",
    "Wear",
    "Clean",
    "Light",
    "Dusty",
    "Thick",
    "New",
    "Used",
    "Worn",
    "Battered",
    "Replace Cart",
    "Replace this cart?",
    // Two lines, to fit the studio's column.
    "It comes back",
    "good as new.",
];

const LINK_LEGEND_INK: [u8; 3] = [0xf4, 0xf4, 0xf4];

fn link_legend_faces(ink: [u8; 3]) -> Vec<UndoFace> {
    vec![
        hint_coloured("B", "Cancel", ink),
        hint_coloured("SELECT", "Mode", ink),
        arrows_hint_coloured("Swap", ink),
        hint_coloured("A", "Link", ink),
        hint_coloured("A", "OK", ink),
        hint_coloured("B", "Back", ink),
        hint_coloured("A", "End Link", ink),
    ]
}

fn legend_faces(compositor: &mut Compositor, legend: &[(&str, &str)]) -> Vec<TexId> {
    legend
        .iter()
        .map(|(key, label)| {
            let f = hint_face(key, label);
            compositor.create_texture(f.w, f.h, &f.rgba)
        })
        .collect()
}

struct UiFaces {
    link_badges: Vec<CartFace>,
    quick_labels: Vec<[UndoFace; 2]>,
    quick_pointer: UndoFace,
    quick_values: Vec<[UndoFace; 2]>,
    quick_carets: [UndoFace; 2],
    book: Vec<UndoFace>,
    quick_more: [UndoFace; 2],
    quick_legend: [UndoFace; 11],
    quick_wifi: UndoFace,
    quick_lock: UndoFace,
    quick_tabs: Vec<UndoFace>,
    quick_switches: [UndoFace; 2],
    quick_help: Vec<Option<UndoFace>>,
    button_tabs: Vec<UndoFace>,
    button_bodies: Vec<UndoFace>,
    button_rows: Vec<UndoFace>,
    button_arrows: [UndoFace; 2],
    button_legend: [UndoFace; 2],
    sockets: Vec<CartFace>,
    chips: Vec<CartFace>,
    blank_chip: CartFace,
    chip_shadow: CartFace,
    core_legend: Vec<UndoFace>,
    shell_shapes: [UndoFace; 3],
    shell_words: Vec<UndoFace>,
    shell_legend: Vec<UndoFace>,
    link_roles: Vec<UndoFace>,
    linked: UndoFace,
    link_legend: Vec<UndoFace>,
    link_legend_light: Vec<UndoFace>,
    link_steps: Vec<UndoFace>,
    link_fails: Vec<UndoFace>,
    toasts: Vec<CartFace>,
    screen_cal: slot_ui::ScreenCalUiFaces,
}

impl UiFaces {
    fn build() -> Self {
        UiFaces {
            screen_cal: slot_ui::screen_cal_faces(),
            link_badges: LinkBadge::FACES
                .iter()
                .map(|b| {
                    let (badge, ink) = (
                        b.badge().expect("a face has a glyph"),
                        b.colour().expect("and a colour"),
                    );
                    badge_face(badge, HUD_ICON_PX, ink)
                })
                .collect(),
            quick_labels: QuickRow::ALL
                .iter()
                .map(|r| [false, true].map(|lit| slot_ui::sys_quick_label_face(*r, lit)))
                .collect(),
            quick_pointer: quick_pointer_face(),
            quick_values: QuickValue::ALL
                .iter()
                .map(|v| [false, true].map(|lit| slot_ui::sys_quick_value_face(v.text(), lit)))
                .collect(),
            quick_carets: [false, true].map(quick_caret_face),
            quick_more: [
                quarter_turn(quick_caret_face(true), false),
                quarter_turn(quick_caret_face(true), true),
            ],
            quick_legend: quick_legend_faces(),
            quick_wifi: slot_ui::wifi_face([255, 255, 255]),
            quick_lock: slot_ui::lock_face(),
            quick_tabs: slot_ui::quick_tab_faces(),
            book: slot_ui::book_faces(),
            quick_switches: [false, true].map(slot_ui::sys_quick_switch_face),
            quick_help: QuickRow::ALL
                .iter()
                .map(|r| slot_ui::sys_quick_help_face(*r))
                .collect(),
            button_tabs: (0..slot_ui::BUTTON_PAGES.len())
                .map(slot_ui::buttons_tab_face)
                .collect(),
            // The menus' own carets, so the pages turn with the same arrows.
            button_arrows: [false, true].map(quick_caret_face),
            button_rows: slot_ui::buttons_row_faces(),
            button_bodies: (0..slot_ui::BUTTON_PAGES.len())
                .map(slot_ui::buttons_body_face)
                .collect(),
            // B first, then L1 R1 as two caps, as on every menu (Roy 2026-11-07).
            button_legend: [
                slot_ui::tint_mask(hint_face("B", "Back")),
                slot_ui::tint_mask(slot_ui::keys_hint_face(&["L1", "R1"], "Tab")),
            ],
            sockets: slot_store::Core::ALL
                .iter()
                .map(|c| socket_face(*c))
                .collect(),
            chips: slot_store::Core::ALL
                .iter()
                .map(|c| chip_face(Some(*c)))
                .collect(),
            blank_chip: chip_face(None),
            chip_shadow: chip_shadow_face(),
            // Masks, tinted with the theme's ink when drawn.
            core_legend: vec![
                slot_ui::tint_mask(hint_face("B", "Cancel")),
                slot_ui::tint_mask(arrows_hint_face("Swap")),
                slot_ui::tint_mask(hint_face("A", "Select")),
                // What the page is for, over the legend (Roy 2026-11-07); the place for the
                // achievements' notice too, later.
                slot_ui::sys_help_line_face(CORE_HELP).unwrap_or(UndoFace {
                    rgba: vec![0; 4],
                    w: 1,
                    h: 1,
                }),
            ],
            shell_shapes: slot_ui::shell_picker_shapes(),
            // The swatches' names, the finishes, the shapes, the tabs, the label tab's states, then
            // the markers' names and the slot's cases'.
            shell_words: crate::shell_picker::swatch_names()
                .into_iter()
                .chain(crate::shell_picker::FINISH_NAMES.map(|(_, name)| name))
                // the slots' Pearl (Roy 2026-11-06), after the carts' finishes
                .chain(["Pearl"])
                .chain(MODEL_WORDS)
                .map(slot_ui::shell_picker_word)
                .chain(["Color", "Label", "Marker", "Slot", "Cart", "Wear", "Disc Art"].map(slot_ui::shell_picker_tab))
                .chain(
                    ["Looking", "None Found"]
                        .into_iter()
                        .chain(crate::shell_picker::MARKERS.map(|(name, _)| name))
                        .chain(slot_ui::GB_SLOT_CASES.map(|c| c.name))
                        .chain(slot_ui::TV_SLOT_CASES.map(|c| c.name))
                        .chain(slot_ui::PS_SLOT_CASES.map(|c| c.name))
                        .chain(slot_ui::MD_SLOT_CASES.map(|c| c.name))
                        .chain(WEAR_WORDS)
                        .map(slot_ui::shell_picker_word),
                )
                .collect(),
            shell_legend: vec![
                // B goes back and keeps what was chosen; A chooses; then Tab, L1 and R1 each a
                // cap of its own as the arrows are. No hint for the arrows: they only move the
                // cursor, as nowhere else needs telling (Roy 2026-11-07).
                slot_ui::tint_mask(hint_face("B", "Back")),
                slot_ui::tint_mask(hint_face("A", "Select")),
                slot_ui::tint_mask(slot_ui::keys_hint_face(&["L1", "R1"], "Tab")),
                // Taken off as the confirm legend, then the remove hint, shown only for a cart
                // wearing a label.
                slot_ui::tint_mask(hint_face("A", "Remove Label")),
                slot_ui::tint_mask(hint_face("B", "Keep Label")),
                slot_ui::tint_mask(hint_face("Y", "Remove Label")),
                slot_ui::tint_mask(hint_face("Y", "Search")),
                // Under a worn cart: X Replace Cart, then X again to be sure (Roy, xg1).
                slot_ui::tint_mask(hint_face("X", "Replace Cart")),
                slot_ui::tint_mask(hint_face("X", "Sure?")),
                slot_ui::tint_mask(hint_face("X", "Replace Disc")),
                // The disc's own words for the same: Disc Art in place of Label.
                slot_ui::tint_mask(hint_face("Y", "Remove Disc Art")),
                slot_ui::tint_mask(hint_face("A", "Remove Disc Art")),
                slot_ui::tint_mask(hint_face("B", "Keep Disc Art")),
            ],
            link_roles: LinkRow::ALL.iter().map(|r| menu_face(r.text())).collect(),
            linked: menu_face("Linked"),
            // The link scene is always dimmed to black, whatever the slot: its legend in the
            // dark menus' white, as every other legend (Roy 2026-11-13).
            link_legend: link_legend_faces(LINK_LEGEND_INK),
            link_legend_light: link_legend_faces(LINK_LEGEND_INK),
            link_steps: LinkStep::ALL.iter().map(|s| menu_face(s.line())).collect(),
            link_fails: LinkFail::SHOWN
                .iter()
                .map(|f| menu_face(f.line()))
                .collect(),
            toasts: Toast::all().into_iter().map(toast_face).collect(),
        }
    }
}

struct Faces<'a> {
    pool: &'a mut Vec<TexId>,
    title: &'a mut Option<TexId>,
}

fn sync_switcher(app: &mut App, compositor: &mut Compositor, texes: Faces, state: &mut Switcher) {
    if !matches!(app.phase(), Phase::Polaroids { .. }) {
        state.open = false;
        return;
    }
    if !state.open {
        state.open = true;
        state.titled = None;
        let faces: Vec<_> = app.polaroid_entries().iter().map(photo_face).collect();
        let ids = faces
            .iter()
            .enumerate()
            .map(|(i, f)| match texes.pool.get(i) {
                Some(id) => {
                    compositor.update_texture(*id, f.w, f.h, &f.rgba);
                    *id
                }
                None => {
                    let id = compositor.create_texture_nearest(f.w, f.h, &f.rgba);
                    texes.pool.push(id);
                    id
                }
            })
            .collect();
        app.set_polaroid_faces(ids);
    }
    if state.titled.as_deref() != app.polaroid_stamp() {
        state.titled = app.polaroid_stamp().map(str::to_string);
        let title = app.polaroid_title(&format_stamp(app.wall_secs()));
        let face = help_line_face(&format!("Saved {title}"));
        let (w, h) = (face.w, face.h);
        let id = upload(compositor, texes.title, face);
        app.set_polaroid_title_face(id, w, h);
    }
}

fn sync_clock(app: &mut App, compositor: &mut Compositor, clocks: &mut Clocks) {
    let ink = app.status_ink();
    if clocks.ink != ink {
        clocks.ink = ink;
        clocks.shown.clear();
        clocks.battery.clear();
    }
    // The wheels show one page at a time: moving onto the other page draws them again.
    let picked = app.picker().map(|p| format!("{} {:?}", p.text(), p.cursor()));
    if picked != clocks.picked {
        clocks.picked = picked;
        if let (Some(face), Some(hint)) = (app.picker().map(|p| p.face()), clocks.hint) {
            let line = upload(compositor, &mut clocks.line, face);
            app.set_clock_faces(line, hint);
        }
    }
    let shown = clock_text(app.wall_secs(), app.clock_24h());
    if shown != clocks.shown {
        let face = slot_ui::status_clock_face(&shown, clocks.ink);
        clocks.shown = shown;
        let w = face.w;
        let id = upload(compositor, &mut clocks.shelf, face);
        app.set_shelf_clock_face(id, w);
    }
    let platform_shown = app.slot_text().unwrap_or_default();
    if platform_shown != clocks.platform {
        clocks.platform = platform_shown.clone();
        if platform_shown.is_empty() {
            app.clear_shelf_platform();
        } else {
            let face = word_ink(&platform_shown, [0xff, 0xff, 0xff]);
            let w = face.w;
            let id = upload(compositor, &mut clocks.platform_tex, face);
            app.set_shelf_platform_face(id, w);
        }
    }
    let title_shown = app.title_text().unwrap_or_default();
    if title_shown != clocks.title {
        clocks.title = title_shown.clone();
        if title_shown.is_empty() {
            app.clear_shelf_title();
        } else {
            let face = slot_ui::title_line_face(&title_shown);
            let w = face.w;
            let id = upload(compositor, &mut clocks.title_tex, face);
            app.set_shelf_title_face(id, w);
        }
    }
    let battery = app.battery();
    let battery_shown = battery
        .map(|b| format!("{}{:?}", b.percent, b.charge))
        .unwrap_or_default();
    if battery_shown != clocks.battery {
        clocks.battery = battery_shown.clone();
        if let Some(b) = battery {
            let charging = b.charge == slot_power::Charge::Charging;
            let face = slot_ui::battery_face(b.percent, charging, clocks.ink);
            let w = face.w;
            let id = upload(compositor, &mut clocks.battery_tex, face);
            app.set_battery_percent_face(id, w);
        }
    }
}

fn sync_game_bezel(app: &mut App, compositor: &mut Compositor, state: &mut BezelSync) {
    let platform = app.playing_platform();
    let pick = app.resolved_bezel(platform);
    let shown = (platform, pick);
    if state.image.as_ref() != Some(&shown) {
        let rgba = match &shown.1 {
            BezelPick::None | BezelPick::Ags102 => None,
            BezelPick::Default => default_game_bezel_face(platform == Console::Gbc),
            BezelPick::File(name) => app
                .root()
                .map(|root| {
                    root.join(crate::bezel::GAME_BEZELS)
                        .join(platform.dir_name())
                        .join(name)
                })
                .and_then(|path| game_bezel_face(&path)),
        };
        let tex = rgba.map(|rgba| match state.tex {
            Some(id) => {
                compositor.update_texture(id, OUT_W, OUT_H, &rgba);
                id
            }
            None => {
                let id = compositor.create_texture(OUT_W, OUT_H, &rgba);
                state.tex = Some(id);
                id
            }
        });
        app.set_game_bezel(tex);
        state.image = Some(shown);
    }
    if app.quick_menu().is_none() && app.in_game_menu().is_none() {
        return;
    }
    for (at, platform) in [Console::Gba, Console::Gb, Console::Gbc]
        .into_iter()
        .enumerate()
    {
        let label = app.resolved_bezel(platform).label();
        if state.labels[at] == label {
            continue;
        }
        let (dim, lit) = (
            slot_ui::sys_quick_value_face(&label, false),
            slot_ui::sys_quick_value_face(&label, true),
        );
        let (dim_size, lit_size) = ((dim.w, dim.h), (lit.w, lit.h));
        let dim = upload(compositor, &mut state.faces[at].0, dim);
        let lit = upload(compositor, &mut state.faces[at].1, lit);
        app.set_quick_bezel_faces(
            platform,
            (dim, dim_size.0, dim_size.1),
            (lit, lit_size.0, lit_size.1),
        );
        state.labels[at] = label;
    }
}

fn sync_wallpaper(app: &mut App, compositor: &mut Compositor, state: &mut WallpaperSync) {
    let shown = app.shown_wallpaper();
    if state.image != shown {
        state.image = shown.clone();
        if let Some(name) = &shown {
            if let Some(rgba) = app
                .root()
                .map(|root| root.join("Wallpapers").join(name))
                .and_then(|path| wallpaper_face(&path))
            {
                let id = match state.tex {
                    Some(id) => {
                        compositor.update_texture(id, OUT_W, OUT_H, &rgba);
                        id
                    }
                    None => {
                        let id = compositor.create_texture(OUT_W, OUT_H, &rgba);
                        state.tex = Some(id);
                        id
                    }
                };
                app.set_wallpaper(id);
                let (w, h, soft) = slot_ui::frost_face(&rgba);
                let frost = match state.frost {
                    Some(id) => {
                        compositor.update_texture(id, w, h, &soft);
                        id
                    }
                    None => compositor.create_texture(w, h, &soft),
                };
                state.frost = Some(frost);
                app.set_wallpaper_frost(frost);
                app.set_shadow_ground(id, &rgba);
            }
        }
    }
    if app.quick_menu().is_none() {
        return;
    }
    let label = app.resolved_wallpaper().label();
    if state.label == label {
        return;
    }
    let (dim, lit) = (
        slot_ui::sys_quick_value_face(&label, false),
        slot_ui::sys_quick_value_face(&label, true),
    );
    let (dim_size, lit_size) = ((dim.w, dim.h), (lit.w, lit.h));
    let dim = upload(compositor, &mut state.dim, dim);
    let lit = upload(compositor, &mut state.lit, lit);
    app.set_quick_wallpaper_faces((dim, dim_size.0, dim_size.1), (lit, lit_size.0, lit_size.1));
    state.label = label;
}

/// Connected To on the Network page: the home network's name, or that there is none.
/// How wide the network's name can be, right of "Connected To".
/// The joined network is its own row now: its name runs from the label edge up to the caret.
const NETWORK_NAME_MAX: u32 = 470;
/// Time Zone's city and Date & Time's value sit beside their labels: they keep the old room.
const ZONE_NAME_MAX: u32 = 320;

fn sync_quick_network(app: &mut App, compositor: &mut Compositor, state: &mut NetworkTextures) {
    if app.quick_menu().is_none() {
        return;
    }
    let words = app.network_words();
    if state.words.as_ref() == Some(&words) {
        return;
    }
    let mut up = |slot: &mut Option<TexId>, f: slot_ui::UndoFace| {
        let (w, h) = (f.w, f.h);
        let tex = upload(compositor, slot, f);
        [(tex, w, h); 2]
    };
    // A long name is cut with an ellipsis, leaving room for the row's icons.
    let label = up(&mut state.label, slot_ui::sys_quick_name_face(&words.label, NETWORK_NAME_MAX));
    app.set_quick_network_faces(label[0], label[1]);
    if state.nearby.len() < words.nearby.len() {
        state.nearby.resize(words.nearby.len(), None);
    }
    let nearby = words
        .nearby
        .iter()
        .zip(state.nearby.iter_mut())
        .map(|((name, secure, bars), slot)| slot_ui::NearbyRow {
            name: up(slot, slot_ui::sys_quick_name_face(name, NEARBY_NAME_MAX)),
            secure: *secure,
            bars: *bars,
        })
        .collect();
    if state.texts.len() < words.texts.len() {
        state.texts.resize(words.texts.len(), None);
    }
    let texts = words
        .texts
        .iter()
        .zip(state.texts.iter_mut())
        .map(|((row, t), slot)| {
            // Connecting is a small word beside the name; the details' values are menu size.
            let face = match row {
                QuickRow::ConnectedTo => slot_ui::sys_quick_value_face(t, false),
                _ => slot_ui::sys_quick_value_face(t, false),
            };
            (*row, up(slot, face))
        })
        .collect();
    if state.names.len() < words.names.len() {
        state.names.resize(words.names.len(), None);
    }
    let names = words
        .names
        .iter()
        .zip(state.names.iter_mut())
        .map(|((row, n), slot)| {
            // A paired device's name stops short of its Connected / Not Connected on the
            // right, cut with an ellipsis (Roy 2026-11-14: a long name ran under it).
            let max = words
                .texts
                .iter()
                .find(|(r, _)| r == row)
                .map(|(_, t)| (576 - slot_ui::sys_quick_value_face(t, false).w.min(576)).saturating_sub(24))
                .map_or(NEARBY_NAME_MAX, |room| room.min(NEARBY_NAME_MAX));
            (*row, up(slot, slot_ui::sys_quick_name_face(n, max)))
        })
        .collect();
    let title = words
        .title
        .as_ref()
        .map(|t| up(&mut state.title, slot_ui::sys_quick_name_face(t, 560))[0]);
    app.set_network_faces(nearby, texts, names, title);
    state.words = Some(words);
}

/// The Network page's faces, made again when its words change.
#[derive(Default)]
struct NetworkTextures {
    words: Option<crate::app::NetworkWords>,
    label: Option<TexId>,
    nearby: Vec<Option<TexId>>,
    texts: Vec<Option<TexId>>,
    names: Vec<Option<TexId>>,
    title: Option<TexId>,
}

/// A network nearby's name, short of the padlock and the bars.
const NEARBY_NAME_MAX: u32 = 470;

/// Time Zone on the General page: the clock's city.
fn sync_quick_zone(app: &mut App, compositor: &mut Compositor, state: &mut QuickClock) {
    if app.quick_menu().is_none() {
        return;
    }
    let text = app.zone_name();
    if text == state.shown {
        return;
    }
    // A long network name is cut with an ellipsis rather than run into "Connected To".
    let mut shown = text.clone();
    let mut chars: Vec<char> = text.chars().collect();
    while slot_ui::sys_quick_value_face(&shown, false).w > ZONE_NAME_MAX && !chars.is_empty() {
        chars.pop();
        shown = format!("{}…", chars.iter().collect::<String>().trim_end());
    }
    let (dim, lit) = (
        slot_ui::sys_quick_value_face(&shown, false),
        slot_ui::sys_quick_value_face(&shown, true),
    );
    let (dim_size, lit_size) = ((dim.w, dim.h), (lit.w, lit.h));
    let dim = upload(compositor, &mut state.dim, dim);
    let lit = upload(compositor, &mut state.lit, lit);
    app.set_quick_zone_faces((dim, dim_size.0, dim_size.1), (lit, lit_size.0, lit_size.1));
    state.shown = text;
}

fn sync_quick_clock(app: &mut App, compositor: &mut Compositor, state: &mut QuickClock) {
    if app.quick_menu().is_none() {
        return;
    }
    let text = date_time_text_in(app.wall_secs(), app.clock_24h());
    if text == state.shown {
        return;
    }
    // A long network name is cut with an ellipsis rather than run into "Connected To".
    let mut shown = text.clone();
    let mut chars: Vec<char> = text.chars().collect();
    while slot_ui::sys_quick_value_face(&shown, false).w > ZONE_NAME_MAX && !chars.is_empty() {
        chars.pop();
        shown = format!("{}…", chars.iter().collect::<String>().trim_end());
    }
    let (dim, lit) = (
        slot_ui::sys_quick_value_face(&shown, false),
        slot_ui::sys_quick_value_face(&shown, true),
    );
    let (dim_size, lit_size) = ((dim.w, dim.h), (lit.w, lit.h));
    let dim = upload(compositor, &mut state.dim, dim);
    let lit = upload(compositor, &mut state.lit, lit);
    app.set_quick_clock_faces((dim, dim_size.0, dim_size.1), (lit, lit_size.0, lit_size.1));
    state.shown = text;
}

fn sync_quick_palette(app: &mut App, compositor: &mut Compositor, state: &mut QuickPalette) {
    let text = app.gb_palette_label();
    if text == state.shown {
        return;
    }
    let (dim, lit) = (slot_ui::sys_quick_value_face(text, false), slot_ui::sys_quick_value_face(text, true));
    let (dim_size, lit_size) = ((dim.w, dim.h), (lit.w, lit.h));
    let dim = upload(compositor, &mut state.dim, dim);
    let lit = upload(compositor, &mut state.lit, lit);
    app.set_quick_palette_faces((dim, dim_size.0, dim_size.1), (lit, lit_size.0, lit_size.1));
    state.shown = text;
}

/// A help-line face: the settings pages' small centred line, in white.
fn help_line_face(line: &str) -> slot_ui::UndoFace {
    // The manual's help line (v1.4 experiment).
    if true {
        return slot_ui::book_help_face(line);
    }
    use slot_ui::text;
    let Some(font) = text::label_font() else {
        return slot_ui::UndoFace {
            rgba: Vec::new(),
            w: 0,
            h: 0,
        };
    };
    let layout = text::fit(font, line, 600.0, 1, slot_ui::HELP_PX, slot_ui::HELP_MIN_PX);
    let set = layout
        .lines
        .iter()
        .map(|l| text::line_width(font, l, layout.px, layout.tracking))
        .fold(0.0, f32::max);
    let (w, h) = ((set.ceil() as u32 + 4).min(600), 24);
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    text::draw_centred(&mut rgba, w, h, &layout, [0xff, 0xff, 0xff]);
    slot_ui::UndoFace { rgba, w, h }
}

/// A cheat's name in the menu rows' type, shrinking to leave room for its switch.
fn cheat_name_face(name: &str) -> slot_ui::UndoFace {
    // The manual: the cheat's own capitals at the row size, cut with an ellipsis.
    // Roy 18-nov: the name ran into the check box; it now stops short of the leaders' gap.
    slot_ui::quick_name_face(name, 372)
}

/// Turn a face a quarter: clockwise when `cw`.
fn quarter_turn(f: slot_ui::UndoFace, cw: bool) -> slot_ui::UndoFace {
    let (w, h) = (f.w, f.h);
    let mut rgba = vec![0u8; f.rgba.len()];
    for y in 0..h {
        for x in 0..w {
            let (nx, ny) = if cw { (h - 1 - y, x) } else { (y, w - 1 - x) };
            let from = ((y * w + x) * 4) as usize;
            let to = ((ny * h + nx) * 4) as usize;
            rgba[to..to + 4].copy_from_slice(&f.rgba[from..from + 4]);
        }
    }
    slot_ui::UndoFace { rgba, w: h, h: w }
}

/// The RetroAchievements-off mark as an upload-ready face.
fn struck_trophy(h: u32) -> slot_ui::UndoFace {
    #[cfg(feature = "retroachievements")]
    {
        let f = crate::ra_page::trophy_off_face(h);
        slot_ui::UndoFace {
            rgba: f.rgba,
            w: f.w,
            h: f.h,
        }
    }
    #[cfg(not(feature = "retroachievements"))]
    {
        slot_ui::cheat_badge_face(h)
    }
}

fn sync_cheats(app: &mut App, compositor: &mut Compositor, state: &mut CheatTextures) {
    if state.badges[0].is_none() {
        let menu = struck_trophy(slot_ui::BADGE_MENU_H);
        let game = struck_trophy(slot_ui::BADGE_GAME_H);
        let (mw, mh, gw, gh) = (menu.w, menu.h, game.w, game.h);
        let m = upload(compositor, &mut state.badges[0], menu);
        let g = upload(compositor, &mut state.badges[1], game);
        app.set_cheat_badges([(m, mw, mh), (g, gw, gh)]);
    }
    let rev = app.cheats_rev();
    let counts = app.cheat_counts();
    // The names are drawn once the in-game menu opens, not as the game starts: a long cheat
    // list would cost a frame there.
    if state.rev != Some(rev) && app.cheat_faces_wanted() {
        state.rev = Some(rev);
        state.counts = None;
        let names = app.cheat_names();
        if state.names.len() < names.len() {
            state.names.resize(names.len(), None);
        }
        let mut faces = Vec::with_capacity(names.len());
        for (i, name) in names.iter().enumerate() {
            let f = cheat_name_face(name);
            let (w, h) = (f.w, f.h);
            faces.push((upload(compositor, &mut state.names[i], f), w, h));
        }
        let mut up = |slot: &mut Option<TexId>, f: slot_ui::UndoFace| {
            let (w, h) = (f.w, f.h);
            (upload(compositor, slot, f), w, h)
        };
        let empty = up(
            &mut state.empty,
            quick_value_face("No cheats for this game", false),
        );
        let line = format!(
            "Add a .cht file named like this game to Cheats/{}.",
            app.cheat_platform().dir_name()
        );
        let empty_help = up(&mut state.empty_help, help_line_face(&line));
        let off = up(&mut state.switches[0], slot_ui::quick_switch_face(false));
        let on = up(&mut state.switches[1], slot_ui::quick_switch_face(true));
        let more_up = up(
            &mut state.more[0],
            quarter_turn(quick_caret_face(true), false),
        );
        let more_down = up(
            &mut state.more[1],
            quarter_turn(quick_caret_face(true), true),
        );
        let mut hint = |slot: &mut Option<TexId>, key: &str, label: &str| {
            let f = slot_ui::tint_mask(hint_face(key, label));
            let w = f.w;
            (upload(compositor, slot, f), w)
        };
        let [l0, l1, l2] = &mut state.legend;
        let back = hint(l0, "B", "Back");
        let toggle = hint(l1, "A", "Toggle");
        let all_off = hint(l2, "Y", "All Off");
        app.set_cheat_faces(slot_ui::CheatFaces {
            names: faces,
            help: None,
            empty,
            empty_help,
            legend: vec![toggle, all_off, back],
            legend_empty: vec![back],
            switches: [off, on],
            more: [more_up, more_down],
        });
    }
    if state.counts != Some(counts) {
        state.counts = Some(counts);
        let _ = counts;
        // Short and plain (Roy, ui4): a cheat works the moment it is on, and with
        // achievements signed in it pauses them.
        #[cfg(feature = "retroachievements")]
        let ra = crate::ra::active();
        #[cfg(not(feature = "retroachievements"))]
        let ra = false;
        let line = match ra {
            true => "Cheats work right away and pause achievements.",
            false => "Cheats work right away.",
        };
        let f = help_line_face(&line);
        let (w, h) = (f.w, f.h);
        let id = upload(compositor, &mut state.help, f);
        if let Some(faces) = app.cheat_faces_mut() {
            faces.help = Some((id, w, h));
        }
    }
}

fn read_png(path: &std::path::Path) -> Option<(Vec<u8>, u32, u32)> {
    let file = std::fs::File::open(path).ok()?;
    let mut dec = png::Decoder::new(std::io::BufReader::new(file));
    dec.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = dec.read_info().ok()?;
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    let (w, h) = (info.width, info.height);
    let px = (w * h) as usize;
    let rgba = match info.color_type {
        png::ColorType::Rgba => buf[..px * 4].to_vec(),
        png::ColorType::Rgb => buf[..px * 3]
            .chunks_exact(3)
            .flat_map(|p| [p[0], p[1], p[2], 255])
            .collect(),
        png::ColorType::Grayscale => buf[..px].iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::GrayscaleAlpha => buf[..px * 2]
            .chunks_exact(2)
            .flat_map(|p| [p[0], p[0], p[0], p[1]])
            .collect(),
        _ => return None,
    };
    Some((rgba, w, h))
}

fn build_shot_faces(app: &mut App, compositor: &mut Compositor, st: &mut ShotTextures) {
    st.built = true;
    {
        let mut up = |slot: &mut Option<TexId>, f: slot_ui::UndoFace| {
            let (w, h) = (f.w, f.h);
            (upload(compositor, slot, f), w, h)
        };
        let [f0, f1, f2, f3] = &mut st.fixed;
        let confirm = up(f0, help_line_face("Delete this screenshot?"));
        let empty = up(f1, quick_value_face("No screenshots yet", false));
        let empty_help = up(
            f2,
            help_line_face("Hold VOL+ and press POWER to take a screenshot."),
        );
        let state_confirm = up(f3, help_line_face("Delete this save state?"));
        let (card, card_shadow) = slot_ui::polaroid_faces();
        let [p0, p1, p2] = &mut st.polaroid;
        let card = up(p0, card);
        let card_shadow = up(p1, card_shadow);
        let notes = up(p2, slot_ui::search_heading_face("Notes"));
        let mut hint = |slot: &mut Option<TexId>, f: slot_ui::UndoFace| {
            let f = slot_ui::tint_mask(f);
            let w = f.w;
            (upload(compositor, slot, f), w)
        };
        let [h0, h1, h2, h3, h4, h5, h6, h7] = &mut st.hints;
        let back = hint(h0, hint_face("B", "Back"));
        let view_ = hint(h1, hint_face("A", "View"));
        let delete = hint(h2, hint_face("Y", "Delete"));
        let cancel = hint(h3, hint_face("B", "No"));
        let sure = hint(h4, hint_face("A", "Yes"));
        let close = hint(h5, hint_face("B", "Close"));
        let flick = hint(h6, slot_ui::arrows_hint_face("Navigate"));
        let load = hint(h7, hint_face("A", "Load"));
        let f = slot_ui::tint_mask(help_line_face("Delete this save state?"));
        let (lw, lh) = (f.w, f.h);
        let line = upload(compositor, &mut st.state_line, f);
        app.set_state_confirm_faces(slot_ui::ConfirmFaces {
            cancel,
            delete: sure,
            line: (line, lw, lh),
        });
        app.set_shot_faces(slot_ui::ShotFaces {
            card: Some(card),
            card_shadow: Some(card_shadow),
            notes: Some(notes),
            state_legend: vec![load, delete, back],
            state_confirm: Some(state_confirm),
            title: None,
            counter: None,
            date: None,
            confirm,
            empty,
            empty_help,
            legend: vec![view_, delete, back],
            legend_empty: vec![back],
            // A and Y first, B last; the arrows far left (Roy 2026-11-14).
            legend_confirm: vec![sure, cancel],
            full_left: vec![flick],
            full_right: vec![delete, close],
        });
    }
}

/// The Game Boy's pixels cast a stronger shadow on its pale panel than the GBA's or GBC's.
/// The Game Boy Color's unlit, reflective panel: what white becomes, and the tone light colours
/// take on. A warm grey, like the glass of a GBC held in daylight.
const GBC_PANEL: [f32; 3] = [0.79, 0.80, 0.74];
/// How much of the last picture a TV's phosphor still glows with, out of 256: brief, a
/// trace behind what moves fast.
const TV_AFTERGLOW: u32 = 108;

/// Grid lines a little darker than the panel, as the gaps between a GBC's pixels look.
/// The GBC's LCD on its own pixels: a dark line under each row at 10%, and a red, green or blue
/// line down each third of a pixel at 12% (20% shimmered on black as the device moved).
const GBC_LCD: [f32; 2] = [0.10, 0.12];

/// A GBA's colours shown a quarter less vivid than the raw ones: between the raw colours and
/// the old colour correction, as the screen showed them.
const GBA_SATURATION: f32 = 0.75;
/// A GBC's colours, a touch softer than the raw ones.
const GBC_SATURATION: f32 = 0.85;

/// The GBC's screen under some light: what white becomes, how vivid colours stay, and how
/// grey black turns.
struct GbcLight {
    panel: [f32; 3],
    saturation: f32,
    ink: f32,
    /// The bare panel round the picture: as light as white in the picture, which the LCD's
    /// stripes and see-through pixels take down a little (measured in the simulator).
    edge: [f32; 3],
}

/// Screen Light: Bright (the GBC in daylight), Soft and Dim (an ever dimmer room).
const GBC_LIGHT: [GbcLight; 3] = [
    GbcLight {
        panel: GBC_PANEL,
        saturation: GBC_SATURATION,
        ink: 0.0,
        edge: [0.685, 0.682, 0.648],
    },
    GbcLight {
        panel: [0.72, 0.73, 0.67],
        saturation: 0.80,
        ink: 0.10,
        edge: [0.643, 0.646, 0.607],
    },
    GbcLight {
        panel: [0.64, 0.66, 0.60],
        saturation: 0.72,
        ink: 0.14,
        edge: [0.590, 0.600, 0.561],
    },
];

/// How dark, how wide, and soft-edged.
/// The GBC's and GBA's pixels let less light through than the Game Boy's and cast lighter
/// shadows, so white lettering on dark ground stays white.
const COLOUR_PIXEL_SHADOW: [f32; 3] = [0.28, 1.1, 1.0];
const COLOUR_PALE_OPACITY: f32 = 0.80;
const GB_PALE_OPACITY: f32 = slot_gfx::PALE_OPACITY;

/// The grid of a Game Boy palette by its core name, for the screen and for Recents photos.
pub(crate) fn gb_grid_of(name: &str) -> Option<slot_gfx::GbGrid> {
    match name {
        "DMG Green" => Some(DMG_GRID),
        "GB Pocket" => Some(POCKET_GRID),
        "GB Light" => Some(LIGHT_GRID),
        _ => None,
    }
}

/// The GBC's vividness and panel tone under a Screen Light, and the GBA's.
pub(crate) fn lcd_tone(platform: Console, light: u8) -> (f32, [f32; 3]) {
    match platform {
        Console::Gba => (GBA_SATURATION, GBC_PANEL),
        Console::Gbc => {
            let l = &GBC_LIGHT[usize::from(light.min(2))];
            (l.saturation, l.panel)
        }
        _ => (1.0, [1.0; 3]),
    }
}

/// The bare GBC panel round the picture under a Screen Light.
pub(crate) fn gbc_edge(light: u8) -> [f32; 3] {
    GBC_LIGHT[usize::from(light.min(2))].edge
}

/// The DMG's dots, lines and panel.
const DMG_GRID: slot_gfx::GbGrid = slot_gfx::GbGrid {
    panel: [0.537, 0.537, 0.0],
    tone: [[-0.431, -0.006, 0.833], [-0.009, -0.120, -0.296], [0.031, -0.177, -0.338]],
    dark: [0.1807, 2.7210, 0.754, 0.732],
    shadow: [0.955, 0.517, 0.276, 1.000],
};
/// The Pocket's.
const POCKET_GRID: slot_gfx::GbGrid = slot_gfx::GbGrid {
    panel: [0.586, 0.607, 0.466],
    tone: [[-0.454, -0.452, -0.277], [0.230, 0.258, 0.162], [-0.189, -0.226, -0.186]],
    dark: [0.2146, 3.1419, 0.172, 0.756],
    shadow: [0.956, 0.519, 0.283, 0.689],
};
/// The Light's, in its own blue-green.
const LIGHT_GRID: slot_gfx::GbGrid = slot_gfx::GbGrid {
    panel: [0.161, 0.937, 0.906],
    tone: [[-0.293, -0.582, -0.687], [0.348, -0.063, 0.320], [-0.186, 0.051, -0.197]],
    dark: [0.2846, 1.9814, -0.033, 0.773],
    shadow: [0.983, 0.507, 0.285, 0.836],
};

const GB_PIXEL_SHADOW: [f32; 3] = [0.56, 1.1, 1.0];

fn sync_shots(app: &mut App, compositor: &mut Compositor, st: &mut ShotTextures) {
    if !st.built {
        build_shot_faces(app, compositor, st);
    }
    let Some(view) = app.shot_view() else {
        st.key = None;
        return;
    };
    let key = (view.rev, view.sel);
    let title = view.title();
    let counter = format!("{} / {}", view.sel + 1, view.shots.len());
    let date = view.selected().map(|s| crate::shots::when(s.secs));
    let view_empty = view.shots.is_empty();
    // The pictures to have: the chosen one first, then its neighbours either side.
    let mut wanted: Vec<usize> = match view.shots.is_empty() {
        true => Vec::new(),
        false => vec![view.sel],
    };
    for i in [
        view.sel.wrapping_sub(1),
        view.sel + 1,
        view.pos.floor() as usize,
        view.pos.ceil() as usize,
    ] {
        if i < view.shots.len() && !wanted.contains(&i) {
            wanted.push(i);
        }
    }
    let paths: Vec<(usize, std::path::PathBuf)> = wanted
        .iter()
        .map(|&i| (i, view.shots[i].path.clone()))
        .collect();
    if st.key != Some(key) {
        st.key = Some(key);
        let t = (!title.is_empty()).then(|| {
            // The manual: the game's name as a label in the header's corner.
            let f = slot_ui::search_heading_face(&title);
            let (w, h) = (f.w, f.h);
            (upload(compositor, &mut st.title, f), w, h)
        });
        let d = date.map(|line| {
            let f = help_line_face(&line);
            let (w, h) = (f.w, f.h);
            (upload(compositor, &mut st.date, f), w, h)
        });
        let c = (!view_empty).then(|| {
            let f = slot_ui::search_heading_face(&counter);
            let (w, h) = (f.w, f.h);
            (upload(compositor, &mut st.counter, f), w, h)
        });
        if let Some(faces) = app.shot_faces_mut() {
            faces.counter = c;
            faces.title = t;
            faces.date = d;
        }
    }
    // Load at most one new picture a frame, so flicking never stalls.
    let mut loaded = false;
    let mut pics = Vec::new();
    for (i, path) in &paths {
        if let Some(at) = st.pics.iter().position(|(p, ..)| p == path) {
            let entry = st.pics.remove(at);
            pics.push((*i, entry.1, entry.2));
            st.pics.push(entry);
            continue;
        }
        if loaded {
            continue;
        }
        loaded = true;
        let Some((rgba, w, h)) = read_png(path) else {
            continue;
        };
        let keep: Vec<&std::path::PathBuf> = paths.iter().map(|(_, p)| p).collect();
        let tex = if st.pics.len() >= 5 {
            let at = st
                .pics
                .iter()
                .position(|(p, ..)| !keep.contains(&p))
                .unwrap_or(0);
            let (_, tex, _) = st.pics.remove(at);
            compositor.update_texture(tex, w, h, &rgba);
            tex
        } else {
            compositor.create_texture(w, h, &rgba)
        };
        // Its width as drawn 480 high.
        let pw = w as f32 * OUT_H as f32 / h.max(1) as f32;
        st.pics.push((path.clone(), tex, pw));
        pics.push((*i, tex, pw));
    }
    app.set_shot_pics(pics);
}

fn sync_about(app: &mut App, compositor: &mut Compositor, state: &mut AboutFace) {
    if !matches!(app.phase(), Phase::About) {
        return;
    }
    if state.tex.is_some() {
        return;
    }
    let build = Build::current();
    let serial = format!("{} {}", build.serial(), build.dirty_digit());
    let face = slot_ui::about_face(&serial);
    let id = upload(compositor, &mut state.tex, face);
    app.set_sticker_face(id);
    let version = app
        .root()
        .and_then(|r| std::fs::read_to_string(r.join("System/version.txt")).ok())
        .map(|v| v.trim().to_string())
        .unwrap_or_default();
    let book = slot_ui::about_book_faces(&serial, &version)
        .into_iter()
        .map(|f| (compositor.create_texture(f.w, f.h, &f.rgba), f.w, f.h))
        .collect();
    app.set_about_book(book);
    let sheet = slot_ui::about_sheet_faces()
        .into_iter()
        .map(|f| (compositor.create_texture(f.w, f.h, &f.rgba), f.w, f.h))
        .collect();
    app.set_about_sheet(sheet);
}

/// The textures the core picker reuses from one cart to the next.
#[derive(Default)]
struct CoreTextures {
    interior: Option<TexId>,
    board: Option<TexId>,
    lid: Option<TexId>,
    lid_small: Option<TexId>,
}

/// The core picker's help line: which chip runs the game, and what each is good at.
const CORE_HELP: &str = "Emulator for this game. mGBA is accurate, gpSP is faster.";

fn sync_core_picker(
    app: &mut App,
    compositor: &mut Compositor,
    builder: &FaceBuilder,
    asked: &mut Option<(Console, String)>,
    tex: &mut CoreTextures,
    built: &mut Option<(Console, String)>,
) {
    let highlighted = app.selected_cart().map(|c| (c.platform, c.stem.clone()));
    if let Some(cart) = app.selected_cart().filter(|_| *asked != highlighted) {
        builder.request(cart.clone());
        *asked = highlighted.clone();
    }
    let Some(faces) = builder.take() else {
        return;
    };
    let made = Some((faces.platform, faces.stem.clone()));
    if highlighted != made || *built == highlighted {
        return;
    }
    let interior_id = upload_rgba(
        compositor,
        &mut tex.interior,
        faces.interior.w,
        faces.interior.h,
        &faces.interior.rgba,
    );
    app.set_core_interior_face(interior_id);
    let board_id = upload_rgba(
        compositor,
        &mut tex.board,
        faces.board.w,
        faces.board.h,
        &faces.board.rgba,
    );
    let lid_id = upload_rgba(
        compositor,
        &mut tex.lid,
        faces.lid.w,
        faces.lid.h,
        &faces.lid.rgba,
    );
    let small_id = upload_rgba(
        compositor,
        &mut tex.lid_small,
        faces.lid_small.w,
        faces.lid_small.h,
        &faces.lid_small.rgba,
    );
    app.set_core_board_faces(board_id, lid_id, small_id);
    *built = made;
}

/// The label search's textures: its keyboard's, made once, and its words', made again as they
/// change.
#[derive(Default)]
struct SearchTextures {
    placeholder: Option<TexId>,
    heading: Option<TexId>,
    count: Option<TexId>,
    typed: Option<TexId>,
    status: Option<TexId>,
    note: Option<TexId>,
    big: Option<TexId>,
    qr: Option<TexId>,
    icon: Option<TexId>,
    bands: Vec<Option<TexId>>,
    rows: Vec<(Option<TexId>, Option<TexId>)>,
    /// The guide page's faces in order: large lines, small print, label, list.
    guide: Vec<Option<TexId>>,
}

fn sync_label_search(app: &mut App, compositor: &mut Compositor, state: &mut SearchTextures) {
    if !app.search_screen_open() {
        return;
    }
    if !app.has_search_faces() {
        let faces = slot_ui::KeyboardFaces::build_for(app.search_purpose())
            .map(|f| (compositor.create_texture(f.w, f.h, &f.rgba), f.w, f.h));
        app.set_search_faces(faces);
    }
    let Some((rev, words)) = app.search_words() else {
        return;
    };
    let mut up = |slot: &mut Option<TexId>, f: slot_ui::UndoFace| {
        let (w, h) = (f.w, f.h);
        (upload(compositor, slot, f), w, h)
    };
    let heading = up(
        &mut state.heading,
        slot_ui::search_heading_face(&words.heading),
    );
    let typed = words
        .typed
        .map(|t| up(&mut state.typed, slot_ui::search_typed_face(&t)));
    let status = words
        .status
        .clone()
        .map(|t| match (words.wps, words.large_status) {
            // A message reads as the manual's own lines.
            (true, _) => up(&mut state.status, slot_ui::search_lead_face(&t)),
            (false, true) => up(&mut state.status, slot_ui::search_address_face(&t)),
            (false, false) => up(&mut state.status, slot_ui::search_status_face(&t)),
        });
    let note = words
        .note
        .map(|t| match words.wps {
            true => up(&mut state.note, slot_ui::search_sub_face(&t)),
            false => up(&mut state.note, slot_ui::search_heading_face(&t)),
        });
    let icon = words.wps.then(|| {
        up(
            &mut state.icon,
            slot_ui::icon_plain_face(slot_ui::Icon::Wifi, 120.0),
        )
    });
    if state.bands.len() < 4 {
        state.bands.resize(4, None);
    }
    let bands: Vec<_> = match words.wps {
        true => state.bands.iter_mut().enumerate().map(|(k, slot)| up(slot, slot_ui::wifi_band_face(76, k))).collect(),
        false => Vec::new(),
    };
    let big = words
        .big
        .map(|t| up(&mut state.big, slot_ui::search_big_face(&t)));
    let qr = words.qr.map(|t| up(&mut state.qr, slot_ui::qr_face(&t)));
    let count = words
        .status
        .as_ref()
        .map(|t| up(&mut state.count, slot_ui::search_count_face(t)));
    let placeholder = words
        .placeholder
        .map(|t| up(&mut state.placeholder, slot_ui::search_placeholder_face(&t)));
    if state.rows.len() < words.rows.len() {
        state.rows.resize(words.rows.len(), (None, None));
    }
    let rows = words
        .rows
        .iter()
        .zip(state.rows.iter_mut())
        .map(|((name, platform), (a, b))| {
            let (n, p) = if words.menu_rows { slot_ui::menu_row_faces(name, platform) } else { slot_ui::list_row_faces(name, platform, words.upper) };
            (up(a, n), up(b, p))
        })
        .collect();
    let guide = words.guide.map(|g| {
        let n = g.lines.len() + 4 + g.bullets.len() + g.caution.len();
        if state.guide.len() < n {
            state.guide.resize(n, None);
        }
        let mut slots = state.guide.iter_mut();
        // "(1) Press..." is a step: the number apart, in red; "  two minutes." its next line.
        let mut marks = Vec::new();
        let texts: Vec<&str> = g
            .lines
            .iter()
            .map(|t| {
                let t = t.as_str();
                if let Some(rest) = t.strip_prefix("  ") {
                    marks.push(255u8);
                    rest
                } else if t.starts_with('(') && t.as_bytes().get(2) == Some(&b')') {
                    marks.push(t.as_bytes()[1].wrapping_sub(b'0'));
                    &t[4..]
                } else {
                    marks.push(0);
                    t
                }
            })
            .collect();
        let lines = texts.iter().map(|t| up(slots.next().unwrap(), if g.small_print { slot_ui::manual_line(t, 16.0, false) } else { slot_ui::guide_big_face(t) })).collect();
        let small = up(slots.next().unwrap(), if g.small_print { slot_ui::manual_line(&g.small, 16.0, false) } else { slot_ui::guide_small_face(&g.small) });
        let heading = up(slots.next().unwrap(), if g.small_print { slot_ui::manual_line(&g.heading, 16.0, false) } else { slot_ui::search_heading_face(&g.heading) });
        let bullets = g.bullets.iter().map(|t| up(slots.next().unwrap(), if g.small_print { slot_ui::manual_line(t, 16.0, false) } else { slot_ui::search_note_face(t) })).collect();
        let label = up(slots.next().unwrap(), slot_ui::search_heading_face("PIN"));
        let help = (!g.help.is_empty()).then(|| up(slots.next().unwrap(), slot_ui::book_help_face(&g.help)));
        let caution = g.caution.iter().map(|t| up(slots.next().unwrap(), slot_ui::manual_line(t, 16.0, false))).collect();
        slot_ui::Guide { lines, small, heading, bullets, label, help, caution, marks }
    });
    app.set_search_texts(
        rev,
        slot_ui::SearchTexts {
            heading,
            typed,
            status,
            rows,
            note,
            big,
            qr,
            icon,
            bands,
            placeholder,
            count,
            guide,
        },
    );
}

fn upload(compositor: &mut Compositor, slot: &mut Option<TexId>, face: slot_ui::UndoFace) -> TexId {
    upload_rgba(compositor, slot, face.w, face.h, &face.rgba)
}

/// The versions written where the label tab keeps them, each with a thumbnail and a caption:
/// where it comes from, and which of how many it is.
fn version_files(
    root: &std::path::Path,
    cart: &slot_store::Cart,
    versions: Vec<slot_labels::Version>,
) -> Vec<VersionFile> {
    let dir = root.join(VERSIONS_DIR);
    let _ = std::fs::create_dir_all(&dir);
    let (lw, lh) = slot_ui::label_size(cart);
    let (w, h) = (lw * THUMB_H / lh.max(1), THUMB_H);
    // An SNES cart's label tab offers only the labels made for its shape, so each is counted
    // among those of its own shape: the wide PAL and Super Famicom ones, or the taller
    // American ones.
    let shape = |png: &[u8]| {
        let size = |at: usize| {
            png.get(at..at + 4)
                .map(|b| u32::from_be_bytes(b.try_into().unwrap()))
        };
        match (cart.platform, size(16), size(20)) {
            (slot_store::Platform::Snes, Some(w), Some(h)) => {
                Some(w as f32 / h.max(1) as f32 > 2.45)
            }
            _ => None,
        }
    };
    let shapes: Vec<_> = versions.iter().map(|v| shape(&v.png)).collect();
    versions
        .into_iter()
        .enumerate()
        .filter_map(|(i, v)| {
            let n = shapes.iter().filter(|s| **s == shapes[i]).count();
            let at = shapes[..i].iter().filter(|s| **s == shapes[i]).count();
            let path = dir.join(format!("{i}.png"));
            if let Err(e) = slot_store::atomic_write(&path, &v.png) {
                eprintln!("slot: labels: {}: {e}", path.display());
                return None;
            }
            let thumb = slot_ui::cover(&path, w, h)?;
            let region = match v.region.as_str() {
                "" => "Version",
                "North America" | "United States" => "USA",
                region => region,
            };
            let kind = if v.render { "Render" } else { "Photo" };
            Some(VersionFile {
                path,
                caption: format!("{region} · {kind} · {} of {n}", at + 1),
                thumb,
                w,
                h,
            })
        })
        .collect()
}

fn upload_rgba(
    compositor: &mut Compositor,
    slot: &mut Option<TexId>,
    w: u32,
    h: u32,
    rgba: &[u8],
) -> TexId {
    match *slot {
        Some(id) => {
            compositor.update_texture(id, w, h, rgba);
            id
        }
        None => {
            let id = compositor.create_texture(w, h, rgba);
            *slot = Some(id);
            id
        }
    }
}

/// The two corners at the spine cut round, as the manual's paper has them.
fn round_spine_corners(face: &mut slot_ui::UndoFace, r: u32, right: bool) {
    let (w, h) = (face.w, face.h);
    if w < 2 * r || h < 2 * r {
        return;
    }
    let rf = r as f32;
    for dy in 0..r {
        for dx in 0..r {
            let (ex, ey) = (rf - dx as f32 - 0.5, rf - dy as f32 - 0.5);
            let d = (ex * ex + ey * ey).sqrt();
            // Inside the quarter circle the page stays; across its edge it blends out.
            let keep = (rf - d + 0.5).clamp(0.0, 1.0);
            if keep >= 1.0 {
                continue;
            }
            let x = if right { w - 1 - dx } else { dx };
            for y in [dy, h - 1 - dy] {
                let at = ((y * w + x) * 4 + 3) as usize;
                face.rgba[at] = (face.rgba[at] as f32 * keep) as u8;
            }
        }
    }
}
