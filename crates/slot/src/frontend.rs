use std::time::{Duration, Instant};

use slot_gfx::{Compositor, Draw, ScreenEffect, TexId, OUT_H, OUT_W};

/// Labels cached quicker than this are done before the banner would show them.
/// The studio's Model row words: the SNES's, the Game Boy's, the Super Game Boy's, the Game Boy
/// slot's, then the Advance slot's.
const MODEL_WORDS: [&str; 10] =
    ["PAL", "NTSC", "GB", "GBC", "Europe", "USA", "SGB 2", "DMG", "Pocket/Light", "SP"];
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
    /// The open game's booklet cover: what it was asked for (game, online) and the worker.
    cache_checked: bool,
    /// The game picture holds a game's frames (wiped when the game ends), and how many frames
    /// the core had published at the last render.
    game_dirty: bool,
    save_shown: Option<String>,
    /// The console menu behind a booklet: the last one drawn and how visible it is (0..1).
    menu_last: Option<slot_ui::ConsoleMenu>,
    /// Game Settings' test card: for which console `last_frame` holds it.
    gs_key: Option<(slot_store::Platform, Option<&'static str>)>,
    /// The FPS counter: when the count was taken, the frames then, and the number shown.
    fps_seen: Option<(Instant, u64, u32)>,
    menu_alpha: f32,
    menu_alpha_at: Option<u64>,
    save_frame: Vec<u8>,
    last_published: u64,
    booklet_now: Option<((slot_store::Platform, String, bool), crate::booklet_fetch::BookletFetch)>,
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
            booklet_now: None,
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

    fn upload_paper(compositor: &mut Compositor) {
        let mut dec = png::Decoder::new(std::io::Cursor::new(PAPER));
        dec.set_transformations(png::Transformations::normalize_to_color8());
        let Ok(mut reader) = dec.read_info() else {
            return;
        };
        let mut buf = vec![0u8; reader.output_buffer_size()];
        let Ok(info) = reader.next_frame(&mut buf) else {
            return;
        };
        if info.color_type != png::ColorType::Grayscale || info.width != info.height {
            return;
        }
        compositor.set_paper(info.width, &buf[..info.buffer_size()]);
    }

    fn upload_gba_lcd_overlay(compositor: &mut Compositor) {
        let mut dec = png::Decoder::new(std::io::Cursor::new(GBA_LCD_OVERLAY));
        dec.set_transformations(png::Transformations::normalize_to_color8());
        let Ok(mut reader) = dec.read_info() else {
            return;
        };
        let mut buf = vec![0u8; reader.output_buffer_size()];
        let Ok(info) = reader.next_frame(&mut buf) else {
            return;
        };
        if info.color_type != png::ColorType::Rgba || (info.width, info.height) != (OUT_W, OUT_H) {
            return;
        }
        compositor.set_lcd_overlay(info.width, info.height, &buf[..info.buffer_size()]);
    }

    pub fn upload_faces(&mut self, compositor: &mut Compositor) {
        self.upload_boot_faces(compositor);
        if let Some(faces) = self.ui_faces.take().and_then(|rx| rx.recv().ok()) {
            self.place_ui_faces(compositor, faces);
        }
    }

    pub fn upload_boot_faces(&mut self, compositor: &mut Compositor) {
        Self::upload_paper(compositor);
        Self::upload_gba_lcd_overlay(compositor);
        crate::boot_time::mark("paper");
        if self.rebuild.is_none() {
            self.cart_faces.sync(self.session.app_mut(), compositor);
        }
        crate::boot_time::mark("cart faces");
        let (tx, rx) = std::sync::mpsc::channel();
        let spawned = std::thread::Builder::new()
            .name("slot-ui-faces".into())
            .spawn(move || {
                let _ = tx.send(UiFaces::build());
            });
        match spawned {
            Ok(_) => self.ui_faces = Some(rx),
            Err(_) => self.place_ui_faces(compositor, UiFaces::build()),
        }
        let icons = Icon::ALL
            .iter()
            .map(|i| icon_face(*i, HUD_ICON_PX, HUD_INK))
            .chain((0..slot_ui::SUN_STEPS).map(|k| slot_ui::sun_face(k, HUD_ICON_PX, HUD_INK)))
            .chain((0..slot_ui::SUN_STEPS).map(|k| slot_ui::moon_face(k, HUD_ICON_PX, HUD_INK)))
            .map(|f| compositor.create_texture(f.w, f.h, &f.rgba))
            .collect();
        self.session.app_mut().set_icon_faces(icons);
        let legend = legend_faces(compositor, &LEGEND);
        self.session.app_mut().set_legend_faces(legend);
        let hint = set_clock_hint_face();
        self.clocks.hint = Some(compositor.create_texture(hint.w, hint.h, &hint.rgba));
        let drops = Mould::ALL.map(|m| {
            let (cw, ch) = slot_ui::cart_box(m);
            let f = match m {
                Mould::Disc => slot_ui::drop_shadow_disc(cw, slot_ui::DROP_MARGIN),
                _ => slot_ui::drop_shadow_face(cw, ch, slot_ui::DROP_MARGIN),
            };
            compositor.create_texture(f.w, f.h, &f.rgba)
        });
        self.session.app_mut().set_drop_shadows(drops);
        let perch = Mould::ALL.map(|m| {
            let f = slot_ui::perch_shadow_face(m);
            compositor.create_texture(f.w, f.h, &f.rgba)
        });
        self.session.app_mut().set_perch_shadows(perch);
        let (w, h, rgba) = slot_ui::ps_shadow_face();
        slot_ui::set_ps_shadow(compositor.create_texture(w, h, &rgba));
        let white = Mould::ALL.map(|m| {
            let glow = slot_ui::fav_glow_face(m);
            compositor.create_texture(glow.w, glow.h, &glow.rgba)
        });
        let rims = Mould::ALL.map(|m| {
            let edge = slot_ui::fav_edge_face(m);
            compositor.create_texture(edge.w, edge.h, &edge.rgba)
        });
        let star = slot_ui::sticker_star_face(slot_ui::STAR_PX);
        let star_id = compositor.create_texture(star.w, star.h, &star.rgba);
        let dot = slot_ui::puff_dot_face();
        let dot_id = compositor.create_texture(dot.w, dot.h, &dot.rgba);
        let beam = slot_ui::spot_beam_face();
        let beam_id = compositor.create_texture(beam.w, beam.h, &beam.rgba);
        let edges = Mould::ALL.map(|m| {
            let edge = slot_ui::spot_edge_face(m);
            compositor.create_texture(edge.w, edge.h, &edge.rgba)
        });
        let pool_id = [0, 1, 2].map(|k| {
            let f = match k {
                2 => slot_ui::spot_room_classic_face(),
                _ => slot_ui::spot_pool_face(k == 1),
            };
            compositor.create_texture(f.w, f.h, &f.rgba)
        });
        let rays = [0u32, 1, 2].map(|seed| {
            let f = slot_ui::spot_rays_face(seed);
            compositor.create_texture(f.w, f.h, &f.rgba)
        });
        let room = slot_ui::spot_room_face();
        let room_id = compositor.create_texture(room.w, room.h, &room.rgba);
        let under = slot_ui::spot_shadow_face();
        let under_id = compositor.create_texture(under.w, under.h, &under.rgba);
        let oval = slot_ui::spot_shadow_oval_face();
        let oval_id = compositor.create_texture(oval.w, oval.h, &oval.rgba);
        self.session.app_mut().set_spot_faces(beam_id, pool_id, rays, room_id, (under_id, oval_id), edges);
        let spark = slot_ui::sparkle_face(64);
        let spark_id = compositor.create_texture(spark.w, spark.h, &spark.rgba);
        self.session
            .app_mut()
            .set_mark_faces(white, rims, (star_id, star.w, star.h), dot_id, spark_id);
        let shadows = Mould::ALL.map(|m| {
            let shadow = cart_shadow(m);
            compositor.create_texture(shadow.w, shadow.h, &shadow.rgba)
        });
        self.session.app_mut().set_cart_shadows(shadows);
        let boards = Mould::ALL.map(|m| {
            let board = slot_ui::cart_backing(m);
            compositor.create_texture(board.w, board.h, &board.rgba)
        });
        self.session.app_mut().set_cart_backings(boards);
        let zoom = SgbModel::ALL.map(|m| {
            let (rgba, w, h) = slot_ui::sgb_zoom_face(m);
            compositor.create_texture(w, h, rgba)
        });
        self.session.app_mut().set_sgb_zoom_faces(zoom);
        // The colour of each slot's panel, read off its front: the link screen's port wears it.
        let mut slot_colours: Vec<[f32; 4]> = Vec::new();
        let mut port_crops: Vec<Option<Vec<u8>>> = Vec::new();
        let slot = {
            let mut upload = |bytes: &[u8]| {
                // a slot case's place, painted when first shown; its colour is its swatch
                if bytes.len() == 4 {
                    slot_colours.push([0.0; 4]);
                    port_crops.push(None);
                    return compositor.create_texture(1, 1, bytes);
                }
                port_crops.push(Some(slot_ui::port_from_slot(bytes)));
                let at = ((40 * slot_ui::SLOT_W + 40) * 4) as usize;
                if let Some(px) = bytes.get(at..at + 4) {
                    slot_colours.push([px[0] as f32 / 255.0, px[1] as f32 / 255.0, px[2] as f32 / 255.0, 1.0]);
                }
                // The Super Game Boy's band stands taller than the console's.
                let h = bytes.len() as u32 / (slot_ui::SLOT_W * 4);
                debug_assert!(h == slot_ui::SLOT_H || h == slot_ui::SGB_BAND_H);
                compositor.create_texture(slot_ui::SLOT_W, h, bytes)
            };
            let mut sets = vec![
                (upload(slot_back()), upload(slot_front())),
                (upload(slot_back_light()), upload(slot_front_light())),
                (
                    upload(slot_ui::slot_back_gb(false)),
                    upload(slot_ui::slot_front_gb(false)),
                ),
                (
                    upload(slot_ui::slot_back_gb(true)),
                    upload(slot_ui::slot_front_gb(true)),
                ),
                (
                    upload(slot_ui::slot_tv(true, false, false)),
                    upload(slot_ui::slot_tv(true, true, false)),
                ),
                (
                    upload(slot_ui::slot_tv(true, false, true)),
                    upload(slot_ui::slot_tv(true, true, true)),
                ),
                (
                    upload(slot_ui::slot_tv(false, false, false)),
                    upload(slot_ui::slot_tv(false, true, false)),
                ),
                (
                    upload(slot_ui::slot_tv(false, false, true)),
                    upload(slot_ui::slot_tv(false, true, true)),
                ),
                (
                    upload(slot_ui::sgb_band(SgbModel::Ntsc, false)),
                    upload(slot_ui::sgb_band(SgbModel::Ntsc, true)),
                ),
                (
                    upload(slot_ui::sgb_band(SgbModel::Pal, false)),
                    upload(slot_ui::sgb_band(SgbModel::Pal, true)),
                ),
                (
                    upload(slot_ui::sgb_band(SgbModel::Sfc, false)),
                    upload(slot_ui::sgb_band(SgbModel::Sfc, true)),
                ),
                (
                    upload(slot_ui::sgb_band(SgbModel::Sgb2, false)),
                    upload(slot_ui::sgb_band(SgbModel::Sgb2, true)),
                ),
                (upload(slot_ui::slot_orig(0, false)), upload(slot_ui::slot_orig(0, true))),
                (upload(slot_ui::slot_orig(1, false)), upload(slot_ui::slot_orig(1, true))),
                (upload(slot_ui::slot_orig(2, false)), upload(slot_ui::slot_orig(2, true))),
                (upload(slot_ui::slot_orig(3, false)), upload(slot_ui::slot_orig(3, true))),
                (upload(slot_ui::slot_orig(4, false)), upload(slot_ui::slot_orig(4, true))),
                // the slot cases, coloured from their models' neutral images (Roy 2026-11-06)
            ];
            // their places only: each is painted when first shown (paint_slot_case)
            debug_assert_eq!(sets.len(), SLOT_CASE_FIRST);
            sets.extend((1..slot_ui::GB_SLOT_CASES.len()).map(|_| {
                (upload(&[0; 4]), upload(&[0; 4]))
            }));
            // the Game Boy Color's shallow slot in the dark and the light theme
            sets.extend([false, true].map(|light| {
                (upload(slot_ui::slot_gbc_theme(light, false)), upload(slot_ui::slot_gbc_theme(light, true)))
            }));
            // the NES's and the SNES's in the DMG's grey (slot studio, Roy 2026-11-12)
            sets.extend([true, false].map(|nes| {
                (upload(slot_ui::slot_tv_grey(nes, false)), upload(slot_ui::slot_tv_grey(nes, true)))
            }));
            // the Favorites shelf's gold slots (sh11)
            sets.extend((0..slot_ui::FAV_GOLD_KINDS).map(|k| {
                (upload(slot_ui::slot_fav_gold(k, false)), upload(slot_ui::slot_fav_gold(k, true)))
            }));
            // the PlayStation's band, lid shut (its lid and body atlases come with `ps_atlas`)
            sets.push((upload(slot_ui::slot_ps(false)), upload(slot_ui::slot_ps(true))));
            sets
        };
        let slot_colours: Vec<[f32; 4]> = slot_colours.chunks(2).map(|p| p[p.len() - 1]).collect();
        // the back of each set (uploaded first of its pair)
        let port_crops: Vec<Option<Vec<u8>>> = port_crops.chunks_mut(2).map(|p| p[0].take()).collect();
        self.session.app_mut().set_slot_colours(slot_colours);
        let nes_lids = [
            slot_ui::nes_lid(false),
            slot_ui::nes_lid(true),
            slot_ui::nes_lid_orig(),
            slot_ui::nes_lid_grey(),
            slot_ui::nes_lid_gold(),
        ]
        .map(|lid| compositor.create_texture(slot_ui::NES_LID_W, slot_ui::SLOT_H, lid));
        let ps_atlas = [false, true]
            .map(|lid| compositor.create_texture(slot_ui::PS_ATLAS_W, slot_ui::PS_ATLAS_H, slot_ui::ps_atlas(lid)));
        let power = [false, true].map(|light| {
            let knob = slot_ui::power_knob(light);
            let tab = slot_ui::power_tab(light);
            (
                compositor.create_texture(slot_ui::POWER_KNOB_W, slot_ui::POWER_KNOB_H, knob),
                compositor.create_texture(slot_ui::POWER_TAB_W, slot_ui::POWER_TAB_H, tab),
            )
        });
        self.session.app_mut().set_power_faces(power);
        let dark_bolt = icon_face(Icon::Charging, BOLT_PX, footer_ink(false));
        let light_bolt = icon_face(Icon::Charging, BOLT_PX, footer_ink(true));
        let bolt = [
            compositor.create_texture(dark_bolt.w, dark_bolt.h, &dark_bolt.rgba),
            compositor.create_texture(light_bolt.w, light_bolt.h, &light_bolt.rgba),
        ];
        let wifi = [false, true].map(|light| {
            let f = slot_ui::wifi_face(footer_ink(light));
            compositor.create_texture(f.w, f.h, &f.rgba)
        });
        let bt = [false, true].map(|light| {
            let f = slot_ui::bt_face(footer_ink(light));
            compositor.create_texture(f.w, f.h, &f.rgba)
        });
        self.look = Some(ShelfLook {
            cases_painted: vec![false; slot_ui::GB_SLOT_CASES.len()],
            port_crops,
            slot,
            nes_lids,
            ps_atlas,
            bolt,
            wifi,
            bt,
            port: [None, None],
            legend: [Vec::new(), Vec::new()],
            applied: None,
        });
        self.apply_look();
        crate::boot_time::mark("shelf faces");
        self.upload_ground(compositor);
    }

    fn upload_ground(&mut self, compositor: &mut Compositor) {
        let Some(rgba) = slot_ui::default_background() else {
            return;
        };
        let id = compositor.create_texture(OUT_W, OUT_H, rgba);
        self.session.app_mut().set_ground(id);
        self.session.app_mut().set_shadow_ground(id, rgba);
        if let Some(rgba) = slot_ui::light_background() {
            let id = compositor.create_texture(OUT_W, OUT_H, rgba);
            self.session.app_mut().set_ground_light(id);
            self.session.app_mut().set_shadow_ground(id, rgba);
        }
    }

    fn apply_look(&mut self) {
        // The footer's icons sit on the slot: their ink follows its housing.
        let light = self.session.app().slot_light();
        let ready = self.look.as_ref().map(|look| {
            let i = usize::from(light);
            let legend_ready = !look.legend[i].is_empty();
            let port_ready = look.port[i].is_some();
            (
                look.applied == Some((light, legend_ready, port_ready)),
                (look.slot.clone(), look.nes_lids, look.ps_atlas),
                look.bolt[i],
                (look.wifi[i], look.wifi[0], look.bt[i], look.bt[0]),
                look.bolt[0],
                look.port[i],
                look.legend[i].clone(),
                legend_ready,
                port_ready,
            )
        });
        let Some((done, slot, bolt, wifi, hud_bolt, port, legend, legend_ready, port_ready)) =
            ready
        else {
            return;
        };
        if done {
            return;
        }
        self.session.app_mut().set_slot_sets(slot.0, slot.1, slot.2);
        self.session.app_mut().set_bolt_face(bolt);
        self.session.app_mut().set_wifi_face(wifi.0, wifi.1);
        self.session.app_mut().set_bt_face(wifi.2, wifi.3);
        self.session.app_mut().set_hud_bolt_face(hud_bolt);
        if let Some(tex) = port {
            self.session.app_mut().set_link_port(tex);
        }
        if legend_ready {
            self.session.app_mut().set_link_legend_faces(legend);
        }
        if let Some(look) = &mut self.look {
            look.applied = Some((light, legend_ready, port_ready));
        }
    }

    fn poll_ui_faces(&mut self, compositor: &mut Compositor) {
        let Some(rx) = &self.ui_faces else {
            return;
        };
        match rx.try_recv() {
            Ok(faces) => {
                self.ui_faces = None;
                self.place_ui_faces(compositor, faces);
                crate::boot_time::mark("ui faces");
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
            Err(std::sync::mpsc::TryRecvError::Disconnected) => self.ui_faces = None,
        }
    }

    fn place_ui_faces(&mut self, compositor: &mut Compositor, faces: UiFaces) {
        let mut cart = |f: CartFace| compositor.create_texture(f.w, f.h, &f.rgba);
        let link_badges = faces.link_badges.into_iter().map(&mut cart).collect();
        let toast_sizes: Vec<(u32, u32)> = faces.toasts.iter().map(|f| (f.w, f.h)).collect();
        let toasts = faces.toasts.into_iter().map(&mut cart).collect();
        let sockets = faces.sockets.into_iter().map(&mut cart).collect();
        let chips = faces.chips.into_iter().map(&mut cart).collect();
        let blank = cart(faces.blank_chip);
        let shadow = cart(faces.chip_shadow);
        let mut up = |f: UndoFace| (compositor.create_texture(f.w, f.h, &f.rgba), f.w, f.h);
        let labels = faces
            .quick_labels
            .into_iter()
            .map(|l| l.map(&mut up))
            .collect();
        let pointer = up(faces.quick_pointer);
        let values = faces
            .quick_values
            .into_iter()
            .map(|v| v.map(&mut up))
            .collect();
        let carets = faces.quick_carets.map(&mut up);
        let more = faces.quick_more.map(&mut up);
        let quick_tabs = faces.quick_tabs.into_iter().map(&mut up).collect();
        let book: Vec<_> = faces.book.into_iter().map(&mut up).collect();
        slot_ui::set_book_faces(book.clone());
        let switches = faces.quick_switches.map(&mut up);
        let quick_wifi = up(faces.quick_wifi);
        let quick_lock = up(faces.quick_lock);
        let button_tabs = faces.button_tabs.into_iter().map(&mut up).collect();
        let button_bodies = faces.button_bodies.into_iter().map(&mut up).collect();
        let button_rows = faces.button_rows.into_iter().map(&mut up).collect();
        let [left, right] = faces.button_arrows;
        let button_arrows = [up(left), up(right)];
        let cal = faces.screen_cal;
        let screen_cal = slot_ui::ScreenCalFaces {
            book: cal.book.into_iter().map(&mut up).collect(),
            explain: cal.explain.into_iter().map(|p| p.into_iter().map(&mut up).collect()).collect(),
            tabs: cal.tabs.into_iter().map(&mut up).collect(),
            labels: cal.labels.into_iter().map(&mut up).collect(),
            glyphs: cal.glyphs.into_iter().map(&mut up).collect(),
            hints: cal.hints.into_iter().map(&mut up).collect(),
            legend: cal
                .legend
                .into_iter()
                .map(|f| {
                    let (tex, w, _) = up(f);
                    (tex, w)
                })
                .collect(),
        };
        let button_legend = faces.button_legend.map(|f| {
            let (tex, w, _) = up(f);
            (tex, w)
        });
        let help = faces
            .quick_help
            .into_iter()
            .map(|f| f.map(&mut up))
            .collect();
        let legend = faces.quick_legend.map(|f| {
            let (tex, w, _) = up(f);
            (tex, w)
        });
        let core_legend = faces.core_legend.into_iter().map(&mut up).collect();
        let [disc, ring, original] = faces.shell_shapes.map(|f| up(f).0);
        let mut words: Vec<(TexId, u32)> = faces
            .shell_words
            .into_iter()
            .map(|f| {
                let (tex, w, _) = up(f);
                (tex, w)
            })
            .collect();
        let wear_words = words.split_off(words.len() - WEAR_WORDS.len());
        let slot_names = words.split_off(words.len() - slot_ui::GB_SLOT_CASES.len() - slot_ui::TV_SLOT_CASES.len() - slot_ui::PS_SLOT_CASES.len());
        let inks = words.split_off(words.len() - crate::shell_picker::MARKERS.len());
        let found = words.split_off(words.len() - 2);
        let tabs = words.split_off(words.len() - 7);
        let models = words.split_off(words.len() - MODEL_WORDS.len());
        let finishes = words.split_off(words.len() - crate::shell_picker::FINISH_NAMES.len() - 1);
        // The slot's cases' names go after the cart's colours' (see App::draw_shell_picker).
        words.extend(slot_names);
        let mut shell_legend: Vec<(TexId, u32)> = faces
            .shell_legend
            .into_iter()
            .map(|f| {
                let (tex, w, _) = up(f);
                (tex, w)
            })
            .collect();
        let mut disc_words = shell_legend.split_off(shell_legend.len() - 3);
        let wear_legend = shell_legend.split_off(shell_legend.len() - 3);
        let search_hint = shell_legend.pop().expect("the search hint");
        let remove_hint = shell_legend.pop().expect("the remove hint");
        let confirm = shell_legend.split_off(shell_legend.len() - 2);
        let shell_faces = slot_ui::ShellPickerFaces {
            disc,
            ring,
            original,
            names: words,
            finishes,
            models,
            tabs: [tabs[0], tabs[1], tabs[2], tabs[3], tabs[4], tabs[5]],
            disc_art: tabs[6],
            looking: found[0],
            none_found: found[1],
            inks,
            legend: shell_legend,
            remove: remove_hint,
            confirm_disc: disc_words.split_off(1),
            remove_disc: disc_words.pop().expect("the disc remove hint"),
            confirm,
            search: search_hint,
            wear: wear_words,
            wear_legend,
        };
        let roles = faces.link_roles.into_iter().map(&mut up).collect();
        let linked = up(faces.linked);
        let mut pack = |faces: Vec<UndoFace>| -> Vec<(TexId, u32)> {
            faces
                .into_iter()
                .map(|f| {
                    let (tex, w, _) = up(f);
                    (tex, w)
                })
                .collect()
        };
        let link_legend = pack(faces.link_legend);
        let link_legend_light = pack(faces.link_legend_light);
        let steps = faces.link_steps.into_iter().map(&mut up).collect();
        let fails = faces.link_fails.into_iter().map(&mut up).collect();
        if let Some(look) = &mut self.look {
            look.legend = [link_legend.clone(), link_legend_light];
            look.applied = None;
        }
        let app = self.session.app_mut();
        app.set_link_badge_faces(link_badges);
        app.set_quick_menu_faces(QuickMenuFaces {
            labels,
            pointer,
            values,
            carets,
            legend,
            switches,
            help,
            more,
            tabs: quick_tabs,
            book,
            wifi: quick_wifi,
            lock: quick_lock,
        });
        app.set_screen_cal_faces(screen_cal);
        app.set_buttons_faces(slot_ui::ButtonsFaces {
            tabs: button_tabs,
            bodies: button_bodies,
            rows: button_rows,
            legend: button_legend,
            arrows: button_arrows,
        });
        app.set_core_part_faces(sockets, chips, blank, shadow);
        app.set_core_legend_faces(core_legend);
        app.set_shell_picker_faces(shell_faces);
        app.set_link_menu_faces(roles);
        app.set_link_linked_face(linked);
        app.set_link_legend_faces(link_legend);
        app.set_link_step_faces(steps);
        app.set_link_fail_faces(fails);
        app.set_toast_faces(toasts);
        app.set_toast_sizes(toast_sizes);
    }

    pub fn upload_bezel(&mut self, compositor: &mut Compositor, panel: (u32, u32)) {
        self.session.app_mut().set_panel(panel);
        if !slot_gfx::framed(panel) {
            return;
        }
        let Some(path) = self
            .session
            .app()
            .root()
            .and_then(|root| crate::bezel::pick(root, panel))
        else {
            return;
        };
        if let Some(rgba) = bezel_face(&path, panel.0, panel.1) {
            compositor.set_bezel(panel.0, panel.1, &rgba);
            eprintln!("slot: bezel {}", path.display());
        }
    }

    pub fn render(&mut self, compositor: &mut Compositor, window: (u32, u32)) {
        self.session.app_mut().set_panel(window);
        self.paint_slot_case(compositor);
        self.upload_ps_case(compositor);
        self.sync_booklet_cover(compositor);
        self.sync_manual(compositor);
        compositor.fit(window);
        self.compose(compositor);
        compositor.end_frame(window);
    }

    /// Paint the Game Boy slot case the shelf shows into its place, the first time it is
    /// shown (Roy 2026-11-12: 136 of them, too many to paint and keep at start).
    fn paint_slot_case(&mut self, compositor: &mut Compositor) {
        let Some(case) = self.session.app().slot_case_wanted() else {
            return;
        };
        let Some(look) = self.look.as_mut() else {
            return;
        };
        if look.cases_painted.get(case).copied().unwrap_or(true) {
            return;
        }
        let Some(&(back, front)) = look.slot.get(SLOT_CASE_FIRST + case - 1) else {
            return;
        };
        let back_rgba = slot_ui::slot_gb_case(case - 1, false);
        compositor.update_texture(back, slot_ui::SLOT_W, slot_ui::SLOT_H, &back_rgba);
        if let Some(crop) = look.port_crops.get_mut(SLOT_CASE_FIRST + case - 1) {
            *crop = Some(slot_ui::port_from_slot(&back_rgba));
        }
        compositor.update_texture(front, slot_ui::SLOT_W, slot_ui::SLOT_H, &slot_ui::slot_gb_case(case - 1, true));
        look.cases_painted[case] = true;
    }

    /// Upload the PlayStation case the shelf shows, the first time it is shown (an atlas pair
    /// is 14 MB, so only the ones used are kept).
    fn upload_ps_case(&mut self, compositor: &mut Compositor) {
        let Some(case) = self.session.app().ps_case_wanted() else {
            return;
        };
        let atlas = [false, true]
            .map(|lid| compositor.create_texture(slot_ui::PS_ATLAS_W, slot_ui::PS_ATLAS_H, &slot_ui::ps_atlas_case(lid, case)));
        self.session.app_mut().set_ps_atlas(case, atlas);
    }

    fn grab_link_shot(&mut self, compositor: &mut Compositor) {
        let open = self.session.app().game_menu_open();
        if !open {
            if self.link_shot_shown {
                self.link_shot_shown = false;
                self.session.app_mut().set_link_shot(None);
            }
            return;
        }
        if self.link_shot_shown {
            return;
        }
        let (w, h) = compositor.frame_size();
        if w == 0 || h == 0 {
            return;
        }
        let rgba = compositor.read_frame();
        if rgba.len() < (w * h * 4) as usize {
            return;
        }
        let tex = match self.link_shot {
            Some(id) if self.link_shot_size == (w, h) => {
                compositor.update_texture(id, w, h, &rgba);
                id
            }
            _ => {
                let id = compositor.create_texture_nearest(w, h, &rgba);
                self.link_shot = Some(id);
                self.link_shot_size = (w, h);
                id
            }
        };
        self.session.app_mut().set_link_shot(Some(tex));
        self.link_shot_shown = true;
        // the port: a piece of the slot on the shelf now, in its colour (Roy 2026-11-13)
        let set = self.session.app().slot_set();
        let crop = self.look.as_ref().and_then(|l| l.port_crops.get(set)).and_then(Option::as_ref);
        if let (Some(port), Some(crop)) = (self.session.app().link_port_tex(), crop) {
            compositor.update_texture(port, slot_ui::PORT_W, slot_ui::PORT_H, crop);
        }
    }

    /// Read back the game-only frame drawn for the boot screen, the frame after it was drawn.
    fn grab_boot_picture(&mut self, compositor: &mut Compositor) {
        if std::mem::take(&mut self.capture_pending) {
            let (w, h) = compositor.frame_size();
            let rgba = compositor.read_frame();
            if w > 0 && h > 0 && rgba.len() >= (w * h * 4) as usize {
                self.session.app_mut().set_boot_picture(rgba, w, h);
            }
        }
        if self.session.app().capturing() {
            self.capture_pending = true;
        }
    }

    /// Read back the frame drawn for a screenshot, the frame after it was asked for.
    /// Hand the game's newest frame to the screen. While the Screen menu is up it is painted into
    /// a copy of the frame, at the console's own pixels, so the console's shader goes over it.
    fn upload_game_frame(&mut self, compositor: &mut Compositor) {
        let fresh = self.session.frame();
        if let Some(frame) = &fresh {
            self.last_frame.clear();
            self.last_frame.extend_from_slice(frame);
        }
        // Game Settings from the main menu: no game runs; its console's test card is the frame.
        let still = self.session.app().game_settings_console();
        // The card is redrawn when the console or the Game Boy palette changes.
        let key = still.map(|c| {
            let a = self.session.app();
            (c, if c == slot_store::Platform::Gb && a.gb_palette_live() { a.gb_palette().map(|p| p.core_name()) } else { None })
        });
        if key != self.gs_key {
            if let Some(console) = still {
                // The Game Boy's card in the chosen palette's shades (the core colours a game).
                let app = self.session.app();
                let shades = (console == slot_store::Platform::Gb && app.gb_palette_live())
                    .then(|| app.gb_palette())
                    .flatten()
                    .map(|p| match p.core_name() {
                        "GB Pocket" => [0x778D78, 0x627463, 0x4B574A, 0x313931],
                        "GB Light" => [0x2AEEE3, 0x1FBAB3, 0x178281, 0x085A5C],
                        _ => crate::core::DMG_GREEN,
                    });
                self.last_frame = crate::save_window::still(console, shades);
            } else if self.gs_key.is_some() {
                self.last_frame.clear();
                compositor.clear_game();
            }
            self.gs_key = key;
        }
        // Save States: the chosen save's picture with its window in it is the game's frame,
        // uploaded every frame as the game's own so the afterglow and ghosting settle on it.
        if let Some((thumb, index, count, confirm)) = self.session.app().save_window_of() {
            if fresh.is_some() {
                crate::latency::taken();
            }
            let app = self.session.app();
            let when = app.polaroid_title(&format_stamp(app.wall_secs()));
            let key = format!("{}|{index}|{count}|{confirm}|{when}", thumb.display());
            if self.save_shown.as_deref() != Some(key.as_str()) {
                let win = crate::save_window::SaveWindow { platform: app.platform(), index, count, when: &when, confirm };
                let composed = std::fs::read(&thumb).ok().and_then(|png| crate::save_window::compose(&png, &win));
                self.save_frame = composed.map(|(px, _, _)| px).unwrap_or_default();
                self.save_shown = Some(key);
            }
            // A picture of another size than the game's frame (a state saved by an older
            // build) is never uploaded: the texture would be read past its end.
            let fits = self.last_frame.is_empty() || self.last_frame.len() == self.save_frame.len();
            if !self.save_frame.is_empty() && fits {
                compositor.upload_game(&self.save_frame);
                // Back to the game: its own last frame again until the next one comes.
                self.menu_painted = true;
            }
            return;
        }
        self.save_shown = None;
        let menu = self.session.app().screen_menu();
        // Fade the menu in and out behind a booklet; otherwise it is there or not at once.
        let now = self.session.app().now() as u64;
        let dt = self.menu_alpha_at.map_or(0.0, |t| now.saturating_sub(t) as f32 / 1000.0);
        self.menu_alpha_at = Some(now);
        let target = if menu.is_some() { 1.0 } else { 0.0 };
        if self.session.app().menu_fades() {
            let step = dt / 0.22;
            self.menu_alpha = if target > self.menu_alpha {
                (self.menu_alpha + step).min(target)
            } else {
                (self.menu_alpha - step).max(target)
            };
        } else {
            self.menu_alpha = target;
        }
        if let Some(m) = &menu {
            self.menu_last = Some(m.clone());
        }
        let menu = menu.or_else(|| self.menu_last.clone().filter(|_| self.menu_alpha > 0.0));
        let alpha = self.menu_alpha;
        match (menu, fresh) {
            (Some(menu), fresh) => {
                if fresh.is_some() {
                    crate::latency::taken();
                }
                if self.last_frame.is_empty() {
                    return;
                }
                let platform = self.session.app().platform();
                let mut shown = self.last_frame.clone();
                // A TV console's canvas is wider than its pixels: two canvas pixels to one.
                let sx = if platform.tv() && platform != slot_store::Platform::Psx { 2 } else { 1 };
                // The struck trophy sits in the game picture, the menu over it (Roy 6-dec, 8-dec).
                if self.session.app().cheat_icon_shown() {
                    let m = slot_ui::ConsoleMarks { look: menu.look, unlock: None, ra_off: true, note: None, fps: None, ff: 0, rewind: None };
                    slot_ui::paint_console_marks(&mut shown, platform.canvas(), platform.picture(), sx, &m);
                }
                slot_ui::paint_console_menu(&mut shown, platform.canvas(), platform.picture(), sx, &menu);
                if let Some((text, down)) = self.session.app().console_note() {
                    let m = slot_ui::ConsoleMarks { look: menu.look, unlock: None, ra_off: false, note: Some((text.as_str(), down)), fps: None, ff: 0, rewind: None };
                    slot_ui::paint_console_marks(&mut shown, platform.canvas(), platform.picture(), sx, &m);
                }
                if alpha < 1.0 {
                    for (o, base) in shown.iter_mut().zip(self.last_frame.iter()) {
                        *o = (f32::from(*base) * (1.0 - alpha) + f32::from(*o) * alpha) as u8;
                    }
                }
                compositor.upload_game(&shown);
                self.menu_painted = true;
            }
            (None, Some(frame)) => {
                match self.session.app().console_marks() {
                    Some(marks) => self.upload_with_marks(compositor, &frame, marks),
                    None => {
                        compositor.upload_game(&frame);
                        self.menu_painted = false;
                    }
                }
                crate::latency::taken();
            }
            // No new frame (paused): the marks still move, or go, on the last one.
            (None, None) if self.session.app().console_marks().is_some() && !self.last_frame.is_empty() => {
                let marks = self.session.app().console_marks().unwrap();
                let frame = self.last_frame.clone();
                self.upload_with_marks(compositor, &frame, marks);
            }
            (None, None) if self.menu_painted && !self.last_frame.is_empty() => {
                compositor.upload_game(&self.last_frame);
                self.menu_painted = false;
            }
            (None, None) => {}
        }
    }

    /// The game's frame with the console's own marks painted in at its pixels (Roy 28-nov).
    fn upload_with_marks(&mut self, compositor: &mut Compositor, frame: &[u8], marks: (slot_ui::ConsoleLook, Option<(String, f32)>, bool, Option<(String, f32)>)) {
        let platform = self.session.app().platform();
        let sx = if platform.tv() && platform != slot_store::Platform::Psx { 2 } else { 1 };
        let mut shown = frame.to_vec();
        let (look, unlock, ra_off, note) = marks;
        let fps = self.session.app().show_fps().then(|| {
            let (now, frames) = (Instant::now(), self.session.frames_published());
            let (at, was, shown) = self.fps_seen.unwrap_or((now, frames, 0));
            let secs = now.duration_since(at).as_secs_f64();
            if secs >= 1.0 {
                self.fps_seen = Some((now, frames, (frames.saturating_sub(was) as f64 / secs).round() as u32));
            } else {
                self.fps_seen = Some((at, was, shown));
            }
            self.fps_seen.map_or(0, |s| s.2)
        });
        let speed = self.session.app().console_speed().unwrap_or((0, None));
        let m = slot_ui::ConsoleMarks { look, unlock: unlock.as_ref().map(|(t, d)| (t.as_str(), *d)), ra_off, note: note.as_ref().map(|(t, d)| (t.as_str(), *d)), fps, ff: speed.0, rewind: speed.1 };
        slot_ui::paint_console_marks(&mut shown, platform.canvas(), platform.picture(), sx, &m);
        compositor.upload_game(&shown);
        // Back to the bare frame once the marks are gone.
        self.menu_painted = true;
    }

    fn grab_screenshot(&mut self, compositor: &mut Compositor) {
        if std::mem::take(&mut self.shot_pending) {
            let (w, h) = compositor.frame_size();
            let rgba = compositor.read_frame();
            if w > 0 && h > 0 && rgba.len() >= (w * h * 4) as usize {
                self.session.app_mut().save_screenshot(rgba, w, h);
            }
        }
        if self.session.app().shot_pending() {
            self.shot_pending = true;
        }
    }

    /// Booting back into a game: the picture it left as the boot screen, until it runs again.
    fn load_resume_picture(&mut self, compositor: &mut Compositor) {
        let app = self.session.app_mut();
        if app.resume_picture_done() {
            if let Some(tex) = app.clear_resume_picture() {
                // Shrink the picture's texture away; it shows once a boot.
                compositor.update_texture(tex, 1, 1, &[0, 0, 0, 0]);
            }
            return;
        }
        if !app.picture_wanted() {
            return;
        }
        let tex = app
            .root()
            .map(|r| r.to_path_buf())
            .and_then(|root| crate::bootlogo::take_picture(&root))
            .map(|bmp| {
                let rgba: Vec<u8> = bmp
                    .rgb
                    .iter()
                    .flat_map(|p| [p[0], p[1], p[2], 255])
                    .collect();
                compositor.create_texture(bmp.width as u32, bmp.height as u32, &rgba)
            });
        app.set_resume_picture(tex);
    }

    pub fn compose(&mut self, compositor: &mut Compositor) {
        #[cfg(feature = "retroachievements")]
        {
            self.achievement_toast(compositor);
            self.achievement_page(compositor);
        }
        compositor.set_blue_light(self.session.app().blue_light());
        compositor.set_dim(self.session.app().dim());
        compositor.set_screen_saturation(self.session.app().screen_saturation());
        compositor.set_screen_calibration(self.session.app().screen_calibration());
        compositor.set_picture(self.session.app().picture_rect());
        let (cw, ch) = self.session.app().platform().canvas();
        compositor.set_game_canvas(cw, ch);
        let platform = self.session.app().playing_platform();
        // A Game Boy game in its own Game Boy Color colors (Color Palettes off) is drawn as
        // the GBC draws it: the GBC's panel, LCD lines and saturation.
        let colour = !self.session.app().gb_palette_live();
        let gb = platform == slot_store::Platform::Gb && !colour;
        let gbc = platform == slot_store::Platform::Gbc
            || (platform == slot_store::Platform::Gb && colour);
        // Effects off is the emulator's own picture: no dimming, saturation or panel tone.
        let bare = self.session.app().screen_bare();
        compositor.set_picture_appearance(gb, if gb && !bare { 0.03 } else { 0.0 });
        compositor.set_gb_palette(self.session.app().gb_palette().map(|p| p.core_name()));
        // The Light's backlight glows through its whole screen; the DMG's and the Pocket's
        // bare LCD round the picture is the picture's ground (Roy).
        let light = self.session.app().gb_palette().map(|p| p.core_name()) == Some("GB Light");
        compositor.set_backlight(gb && !bare && light);
        let gba = platform == slot_store::Platform::Gba;
        // The colour screens, GBC and GBA, cast lighter shadows than the Game Boy's.
        let light = &GBC_LIGHT[usize::from(self.session.app().gbc_light())];
        compositor.set_pixel_shadow(match (gba || gbc, gb) {
            (true, _) => COLOUR_PIXEL_SHADOW,
            (_, true) => GB_PIXEL_SHADOW,
            _ => slot_gfx::PIXEL_SHADOW,
        });
        compositor.set_pale_opacity(match gba || gbc {
            true => COLOUR_PALE_OPACITY,
            false => GB_PALE_OPACITY,
        });
        compositor.set_lcd_mix(GBC_LCD[0], GBC_LCD[1], gba, light.ink);
        // Effects off: black around the picture too, nothing of slot.'s screen left.
        compositor.set_black_edge(self.session.app().black_border() || bare);
        compositor.set_sharp_pixels(self.session.app().sharp_pixels());
        compositor.set_gba_shape(self.session.app().gba_shape());
        compositor.set_saturation(match (gba, gbc) {
            _ if bare => 1.0,
            (true, _) => GBA_SATURATION,
            (_, true) => light.saturation,
            _ => 1.0,
        });
        match gbc || gba {
            true if bare => compositor.set_panel(Some(GBC_PANEL), [1.0; 3]),
            true if gbc => compositor.set_panel(Some(light.edge), light.panel),
            true => compositor.set_panel(Some(GBC_PANEL), GBC_PANEL),
            false => compositor.set_panel(None, [1.0; 3]),
        }
        // The Game Boy's grid softer: a hard one shimmers as the screen moves in the hand
        // (Roy 2026-11-07: 0.35).
        compositor.set_grid_opacity(if gb {
            0.35
        } else if gbc {
            0.20
        } else {
            0.30
        });
        // A TV console's picture is a tube's, not an LCD's: no see-through pixels.
        let tv = platform.tv();
        // A TV console's screen effects go on and off together: the filter and colours in
        // its core, the scanlines and the phosphor's afterglow here.
        let tv_look = self.session.app().tv_look(platform);
        let afterglow = tv_look.is_some_and(|l| l.afterglow);
        compositor.set_afterglow(if afterglow { TV_AFTERGLOW } else { 0 });
        let lines = tv_look.map_or((false, false), |l| (l.scanlines, l.mask));
        compositor.set_tv_lines(lines.0, lines.1);
        // The NES's colours come from its core's palette; the SNES's RGB takes the decoder here.
        compositor.set_tv_colors(
            platform == Console::Snes
                && tv_look.is_some_and(|l| l.colors == slot_store::NesColors::Sony),
        );
        compositor.set_pixel_transparency(self.session.app().pixel_transparency() && !tv);
        compositor.set_screen_effect(match self.session.app().screen_shader() {
            _ if tv && (lines.0 || lines.1) => ScreenEffect::Crt,
            _ if tv => ScreenEffect::None,
            slot_store::Shader::Off => ScreenEffect::None,
            slot_store::Shader::Grid if gbc => ScreenEffect::GbaLcd,
            slot_store::Shader::Lcd3x => ScreenEffect::Lcd3x,
            slot_store::Shader::Grid => ScreenEffect::Grid,
            slot_store::Shader::Dot => ScreenEffect::Dot,
            slot_store::Shader::Simpletex => ScreenEffect::Simpletex,
            // The GBC's LCD is the GBA's mode, drawn on the GBC's own pixels over its panel.
            slot_store::Shader::GbaLcd | slot_store::Shader::GbcLcd => ScreenEffect::GbaLcd,
        });
        compositor.set_shake(self.session.app().screen_shake());
        compositor.set_screen_power(self.session.app().screen_power());
        compositor.set_overlay_slide(self.session.app().overlay_slide());
        compositor.set_game_source_rect(self.session.app().source_rect());
        compositor.set_game_fills_height(self.session.app().fills_height());
        compositor.set_game_tv_native(self.session.app().tv_native());
        self.grab_link_shot(compositor);
        self.grab_boot_picture(compositor);
        self.grab_screenshot(compositor);
        self.load_resume_picture(compositor);
        compositor.set_game_fills(self.session.app().game_fills());
        compositor.begin_frame(self.session.app().layout());
        self.poll_ui_faces(compositor);
        self.poll_rebuild();
        // A game ending or a new one starting wipes the last picture: no frame of the previous
        // game shows while the next one opens.
        let published = self.session.frames_published();
        let live = self.session.has_core();
        if (self.game_dirty && !live) || published < self.last_published {
            compositor.clear_game();
            self.game_dirty = false;
        }
        self.game_dirty |= live;
        self.last_published = published;
        self.upload_game_frame(compositor);
        self.sync_labels();
        if self.session.app_mut().take_cache_clear() {
            if let Some(root) = self.session.app().root().map(|r| r.to_path_buf()) {
                slot_labels::clear_booklet_cache(&root);
            }
            slot_ui::set_game_cover(None);
            self.booklet_now = None;
            self.manual_now = None;
            self.manual_probe = None;
            for slot in &mut self.manual_slots {
                slot.1 = None;
            }
        }
        self.sync_booklet_cover(compositor);
        self.sync_manual(compositor);
        self.fetch_asked_label();
        self.fetch_versions(compositor);
        self.search_labels();
        sync_label_search(self.session.app_mut(), compositor, &mut self.search_tex);
        self.cart_faces.sync(self.session.app_mut(), compositor);
        sync_clock(self.session.app_mut(), compositor, &mut self.clocks);
        sync_about(self.session.app_mut(), compositor, &mut self.about);
        sync_cheats(self.session.app_mut(), compositor, &mut self.cheats);
        sync_shots(self.session.app_mut(), compositor, &mut self.shot_tex);
        sync_quick_clock(self.session.app_mut(), compositor, &mut self.quick_clock);
        sync_quick_network(self.session.app_mut(), compositor, &mut self.quick_network);
        sync_quick_zone(self.session.app_mut(), compositor, &mut self.quick_zone);
        sync_quick_palette(self.session.app_mut(), compositor, &mut self.quick_palette);
        sync_wallpaper(self.session.app_mut(), compositor, &mut self.wallpaper);
        sync_game_bezel(self.session.app_mut(), compositor, &mut self.game_bezel);
        compositor.set_game_bezel(self.session.app().shown_game_bezel());
        compositor.set_sp_frame(self.session.app().sp_frame());
        sync_core_picker(
            self.session.app_mut(),
            compositor,
            &self.faces,
            &mut self.core_asked,
            &mut self.core_tex,
            &mut self.core_built,
        );
        if !self.link_art_done {
            if let Some(art) = self.link_art.take() {
                let mut up = |f: &slot_ui::CartFace| Sprite {
                    tex: compositor.create_texture(f.w, f.h, &f.rgba),
                    w: f.w,
                    h: f.h,
                };
                let port_dark = up(&art.port);
                let port_light = up(&art.port_light);
                if let Some(look) = &mut self.look {
                    look.port = [Some(port_dark.tex), Some(port_light.tex)];
                    look.applied = None;
                }
                let sprites = LinkSprites {
                    port: port_dark,
                    port_shade: up(&art.port_shade),
                    plug_host: up(&art.plug_host),
                    plug_join: up(&art.plug_join),
                    plug_gb: up(&art.plug_gb),
                    plug_gb_join: up(&art.plug_gb_join),
                    adapter: up(&art.adapter),
                    arcs_right: [
                        up(&art.arcs_right[0]),
                        up(&art.arcs_right[1]),
                        up(&art.arcs_right[2]),
                    ],
                    arcs_left: [
                        up(&art.arcs_left[0]),
                        up(&art.arcs_left[1]),
                        up(&art.arcs_left[2]),
                    ],
                    clicks: up(&art.clicks),
                    arrow_left: up(&art.arrow_left),
                    arrow_right: up(&art.arrow_right),
                    net_home: up(&art.net_home),
                    net_direct: up(&art.net_direct),
                };
                self.session.app_mut().set_link_sprites(sprites);
                self.link_art_done = true;
            }
        }
        self.apply_look();
        sync_switcher(
            self.session.app_mut(),
            compositor,
            Faces {
                pool: &mut self.polaroid_texes,
                title: &mut self.title_tex,
            },
            &mut self.switcher,
        );
        self.draws.clear();
        self.session.app().draw(&mut self.draws);
        compositor.draw_list(&self.draws);
        self.draw_rebuild(compositor);
    }

    pub fn drive_emulator(&mut self) {
        self.session.set_driven(true);
    }

    pub fn step_emulator(&self, present: Duration, timeout: Duration, ahead: bool) -> bool {
        self.session.step_emulator(present, timeout, ahead)
    }

    /// A label the background worker fetched: the cart takes it and its face is drawn again.
    fn sync_labels(&mut self) {
        let Some(ready) = self.labels.take() else {
            return;
        };
        let Some(path) = ready.cart.label else {
            return;
        };
        self.session.app_mut().attach_label(&ready.cart.rom, path);
        let ready_key = Some((ready.cart.platform, ready.cart.stem.clone()));
        if self.core_asked == ready_key || self.core_built == ready_key {
            self.core_asked = None;
            self.core_built = None;
        }
    }

    /// The label search asked for the games some words find: looked for on a thread of its own.
    fn search_labels(&mut self) {
        if let Some(rx) = &self.search_fetch {
            match rx.try_recv() {
                Ok((asked, games)) => {
                    self.search_fetch = None;
                    self.session.app_mut().search_found(asked, games);
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => return,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => self.search_fetch = None,
            }
        }
        let Some((asked, words, platform)) = self.session.app_mut().take_search_ask() else {
            return;
        };
        let (tx, rx) = std::sync::mpsc::channel();
        let spawned = std::thread::Builder::new()
            .name("slot-label-search".into())
            .spawn(move || {
                let games = match slot_labels::Downloader::default().search(&words, platform) {
                    Ok(games) => Some(games),
                    Err(slot_labels::Error::Unavailable(_)) => Some(Vec::new()),
                    Err(e) => {
                        eprintln!("slot: labels: search {words:?}: {e}");
                        None
                    }
                };
                let _ = tx.send((asked, games));
            });
        match spawned {
            Ok(_) => self.search_fetch = Some(rx),
            Err(e) => eprintln!("slot: labels: search thread failed to start: {e}"),
        }
    }

    /// The studio's label tab asked for the versions of a cart's label: fetched and cut on a
    /// thread of its own, then each one's thumbnail and caption uploaded.
    /// The in-game menu's big achievements button.
    #[cfg(feature = "retroachievements")]
    fn achievement_chrome(&mut self, compositor: &mut Compositor) {
        let chosen = self.session.app().ra_button_chosen();
        let off = App::ra_paused() || !self.session.app().ra_playing_on();
        let due = self
            .ra_button_drawn
            .is_none_or(|(t, c, o)| c != chosen || o != off || t.elapsed() >= std::time::Duration::from_secs(2));
        if self.session.app().in_game_menu().is_none() || !due {
            return;
        }
        self.ra_button_drawn = Some((std::time::Instant::now(), chosen, off));
        // (a game with no achievements, or none loaded, still gets its button)
        let info = crate::ra::STATUS.lock().unwrap().info.clone().unwrap_or_else(|| slot_achievements::Info {
            state: slot_achievements::State::Idle,
            game_id: 0,
            game_title: String::new(),
            game_badge: String::new(),
            user: String::new(),
            error: String::new(),
            total: 0,
            unlocked: 0,
            points_total: 0,
            points_unlocked: 0,
            beaten_time: 0,
        });
        let f = crate::ra_page::button_face(&info, chosen, off);
        match self.session.app().ra_button() {
            Some((id, _, _)) => compositor.update_texture(id, f.w, f.h, &f.rgba),
            None => {
                let id = compositor.create_texture(f.w, f.h, &f.rgba);
                self.session.app_mut().set_ra_button((id, f.w, f.h));
            }
        }
    }

    /// The achievements screens: drawn again when something changed, and every second while
    /// open (badges arrive, time runs).
    #[cfg(feature = "retroachievements")]
    fn achievement_page(&mut self, compositor: &mut Compositor) {
        self.achievement_chrome(compositor);
        let Some((page, sel, detail)) = self.session.app().ra_view() else {
            return;
        };
        // The once-a-second redraw waits while a page is turning: no hitch half way.
        let due = self.ra_drawn.is_none_or(|t| t.elapsed() >= std::time::Duration::from_secs(1));
        if !self.session.app_mut().ra_take_dirty() && !due {
            return;
        }
        self.ra_drawn = Some(std::time::Instant::now());
        let face = {
            let st = crate::ra::STATUS.lock().unwrap();
            let Some(info) = st.info.clone() else { return };
            let view = crate::ra_page::View { page, sel, detail };
            crate::ra_page::render_book(&info, &st.list, &view, st.played, st.paused, true)
        };
        let key = (page, if detail { sel } else { usize::MAX }, detail);
        let at = self.session.app().ra_tex();
        let mut slot = self.ra_bufs.iter().position(|b| b.map(|b| b.0) == at.map(|b| b.0)).unwrap_or(0);
        if self.ra_shown.is_some_and(|k| k != key) {
            slot ^= 1;
        }
        self.ra_shown = Some(key);
        let tex = match self.ra_bufs[slot] {
            Some((id, _, _)) => {
                compositor.update_texture(id, face.w, face.h, &face.rgba);
                (id, face.w, face.h)
            }
            None => (compositor.create_texture(face.w, face.h, &face.rgba), face.w, face.h),
        };
        self.ra_bufs[slot] = Some(tex);
        self.session.app_mut().set_ra_tex(tex);
    }

    /// An unlock the emulator thread left shows as a toast, one at a time.
    #[cfg(feature = "retroachievements")]
    fn achievement_toast(&mut self, compositor: &mut Compositor) {
        if self.session.app().ra_toast_busy() {
            return;
        }
        let achievement = {
            let mut st = crate::ra::STATUS.lock().unwrap();
            if st.toasts.is_empty() {
                return;
            }
            let Some(slot_achievements::Event::Unlocked { id, points, title, description, badge }) = Some(st.toasts.remove(0)) else {
                return;
            };
            st.list.iter().find(|a| a.id == id).cloned().unwrap_or(slot_achievements::Achievement {
                id, points, unlocked: true, unlock_time: 0, rarity: 50.0, title, description, badge,
                progress: String::new(), progress_pct: 0.0,
            })
        };
        let _ = compositor;
        self.session.app_mut().show_ra_unlock(achievement.title);
    }

    fn fetch_versions(&mut self, compositor: &mut Compositor) {
        if let Some(rx) = &self.versions_fetch {
            let (rom, got) = match rx.try_recv() {
                Ok(got) => got,
                Err(std::sync::mpsc::TryRecvError::Empty) => return,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.versions_fetch = None;
                    return;
                }
            };
            self.versions_fetch = None;
            let found = got.map(|versions| {
                versions
                    .into_iter()
                    .enumerate()
                    .map(|(i, v)| {
                        if self.version_tex.len() <= i {
                            self.version_tex.resize(i + 1, (None, None));
                        }
                        let thumb =
                            upload_rgba(compositor, &mut self.version_tex[i].0, v.w, v.h, &v.thumb);
                        let word = slot_ui::shell_picker_word(&v.caption);
                        let caption = upload_rgba(
                            compositor,
                            &mut self.version_tex[i].1,
                            word.w,
                            word.h,
                            &word.rgba,
                        );
                        (v.path, (thumb, v.w, v.h), (caption, word.w))
                    })
                    .collect()
            });
            self.session.app_mut().versions_found(&rom, found);
            return;
        }
        let Some((cart, picked)) = self.session.app_mut().take_versions_ask() else {
            return;
        };
        let Some(root) = self.session.app().root().map(|r| r.to_path_buf()) else {
            return;
        };
        let (tx, rx) = std::sync::mpsc::channel();
        let spawned = std::thread::Builder::new()
            .name("slot-label-versions".into())
            .spawn(move || {
                let mut downloader = slot_labels::Downloader::default();
                let versions = match picked {
                    Some(game) => downloader.versions_of(&cart, game),
                    None => downloader.versions(&cart),
                };
                let got = match versions {
                    Ok(versions) => Some(version_files(&root, &cart, versions)),
                    Err(slot_labels::Error::Unavailable(_) | slot_labels::Error::Image(_)) => {
                        Some(Vec::new())
                    }
                    Err(e) => {
                        eprintln!("slot: labels: {}: {e}", cart.stem);
                        None
                    }
                };
                let _ = tx.send((cart.rom, got));
            });
        match spawned {
            Ok(_) => self.versions_fetch = Some(rx),
            Err(e) => eprintln!("slot: labels: versions thread failed to start: {e}"),
        }
    }

    /// The shell picker asked for one cart's label: fetched on a thread of its own, as the
    /// background worker fetches them, and attached when it comes.
    fn fetch_asked_label(&mut self) {
        if let Some(rx) = &self.label_fetch {
            let (cart, got) = match rx.try_recv() {
                Ok(got) => got,
                Err(std::sync::mpsc::TryRecvError::Empty) => return,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.label_fetch = None;
                    return;
                }
            };
            self.label_fetch = None;
            let app = self.session.app_mut();
            let found = match got {
                LabelFetched::Found(path) => {
                    app.attach_label(&cart.rom, path);
                    Some(true)
                }
                LabelFetched::Missing => Some(false),
                LabelFetched::Failed => None,
            };
            app.label_fetched(&cart.rom, found);
            return;
        }
        let Some(cart) = self.session.app_mut().take_label_ask() else {
            return;
        };
        let Some(root) = self.session.app().root().map(|r| r.to_path_buf()) else {
            return;
        };
        let (tx, rx) = std::sync::mpsc::channel();
        let spawned = std::thread::Builder::new()
            .name("slot-label-ask".into())
            .spawn(move || {
                let got = match slot_labels::Downloader::default().prepare(&root, &cart) {
                    Ok(path) => {
                        slot_store::forget_no_label(&root, cart.platform, &cart.stem);
                        LabelFetched::Found(path)
                    }
                    Err(slot_labels::Error::Unavailable(_) | slot_labels::Error::Image(_)) => {
                        slot_store::note_no_label(&root, cart.platform, &cart.stem);
                        LabelFetched::Missing
                    }
                    Err(e) => {
                        eprintln!("slot: labels: {}: {e}", cart.stem);
                        LabelFetched::Failed
                    }
                };
                let _ = tx.send((cart, got));
            });
        match spawned {
            Ok(_) => self.label_fetch = Some(rx),
            Err(e) => eprintln!("slot: labels: fetch thread failed to start: {e}"),
        }
    }

    fn check_labels(
        root: &std::path::Path,
        carts: Vec<slot_store::Cart>,
    ) -> Option<std::sync::mpsc::Receiver<Vec<slot_store::Cart>>> {
        let (tx, rx) = std::sync::mpsc::channel();
        let root = root.to_path_buf();
        std::thread::Builder::new()
            .name("slot-label-check".into())
            .spawn(move || {
                let _ = tx.send(label_cache::stale(&root, carts.iter()));
            })
            .ok()
            .map(|_| rx)
    }

    fn poll_label_check(&mut self) {
        let Some(rx) = &self.stale_check else {
            return;
        };
        let stale = match rx.try_recv() {
            Ok(stale) => stale,
            Err(std::sync::mpsc::TryRecvError::Empty) => return,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => Vec::new(),
        };
        self.stale_check = None;
        let Some(root) = self.session.app().root().map(|r| r.to_path_buf()) else {
            return;
        };
        if !stale.is_empty() {
            eprintln!("slot: label cache: {} new labels", stale.len());
            self.rebuild = Some(Rebuild::start(&root, stale));
        }
    }

    /// New labels are cached on worker threads while the shelf is in use; they wait
    /// while a game runs. On the shelf a banner along the top counts them.
    fn poll_rebuild(&mut self) {
        self.poll_label_check();
        let Some(rebuild) = &self.rebuild else {
            return;
        };
        if rebuild.finished() {
            // A handful done before the banner ever showed needs no word that they are.
            if self.rebuild_faces.shown.is_some() {
                self.session.app_mut().say_labels_ready();
            }
            self.rebuild = None;
            self.rebuild_faces.shown = None;
            return;
        }
        rebuild.set_paused(!self.session.app().labels_may_cache());
    }

    fn draw_rebuild(&mut self, compositor: &mut Compositor) {
        let Some(rebuild) = &self.rebuild else {
            return;
        };
        if !self.session.app().labels_banner_shown()
            || rebuild.started().elapsed() < REBUILD_BANNER_AFTER
        {
            return;
        }
        let done = rebuild.done();
        let faces = &mut self.rebuild_faces;
        if faces.shown != Some(done) {
            let f = rebuild_banner_face(&format!("Caching Labels  {done} / {}", rebuild.total()));
            upload_rgba(compositor, &mut faces.line, f.w, f.h, &f.rgba);
            faces.shown = Some(done);
        }
        let banner = RebuildBanner {
            line: faces.line,
            fraction: done as f32 / rebuild.total().max(1) as f32,
        };
        self.draws.clear();
        banner.draw(self.session.app().canvas(), &mut self.draws);
        compositor.draw_list(&self.draws);
    }

    pub fn advance(&mut self, input: &mut dyn InputSource) {
        let now = self.now();
        let events = input.poll(now);
        self.session
            .set_menu_dpad_display(input.menu_dpad_display());
        self.session.feed(events, now);
        let dt = self.last.elapsed().as_secs_f32();
        self.last = Instant::now();
        self.session.update(dt);
        self.fetch_once_online();
    }

    /// Cheat files and labels come only from online: their workers start the first time Home
    /// Wi-Fi is connected, whether that is shortly after boot or after it is switched on in
    /// the menu. They give up on a network that keeps failing, so every time the connection
    /// comes back (after the deep sleep, or Wi-Fi off and on) fresh ones start for the carts
    /// still without a label or a cheat look-up.
    fn fetch_once_online(&mut self) {
        #[cfg(feature = "retroachievements")]
        if self.session.app().in_game_menu().is_some() {
            crate::ra::menu_opened();
        }
        self.fetch_cheats_of_game();
        self.sync_cheats_row();
        self.fetch_booklet_of_game();
        let app = self.session.app();
        let online = app.home_wifi_on() && app.home_connected();
        let back = online && !self.was_online;
        self.was_online = online;
        // Games added from the ROM Manager: their labels and cheats are looked for at once,
        // not at the next start (Roy).
        let added = online && app.games_rev() != self.games_rev;
        if !back && !added {
            return;
        }
        self.games_rev = app.games_rev();
        let Some(root) = app.root().map(|r| r.to_path_buf()) else {
            return;
        };
        let carts: Vec<_> = app.carts().cloned().collect();
        self.labels = crate::labels::Labels::spawn(root.clone(), carts.clone());
        self.cheat_fetch = Some(crate::cheat_fetch::CheatFetch::spawn(root, carts));
    }

    /// A game in the slot gets its booklet cover looked for: found on the card at once, fetched
    /// when Home Wi-Fi is connected. A game gone from the slot takes its cover with it.
    fn fetch_booklet_of_game(&mut self) {
        if let Some(root) = self.session.app().root() {
            if !self.cache_checked {
                self.cache_checked = true;
                slot_labels::check_booklet_cache(root);
            }
        }
        let app = self.session.app();
        let online = app.home_wifi_on() && app.home_connected();
        let key = app.cart_in_slot().map(|(p, s)| (p, s, online));
        // A game still going in waits: no disk, decoding or thread start in the opening animation.
        // (and until the in-game menu is opened: cover and achievement art come then, Roy 5-dec)
        if key.is_some() && (!app.booklet_settled() || app.in_game_menu().is_none()) {
            return;
        }
        if self.booklet_now.as_ref().map(|(k, _)| k) == key.as_ref() {
            return;
        }
        let same_game = |a: &(slot_store::Platform, String, bool), b: &(slot_store::Platform, String, bool)| a.0 == b.0 && a.1 == b.1;
        let kept = matches!((&self.booklet_now, &key), (Some((a, _)), Some(b)) if same_game(a, b));
        let mut reset = false;
        if !kept {
            slot_ui::set_game_cover(None);
            reset = true;
            self.manual_now = None;
            self.manual_probe = None;
            for slot in &mut self.manual_slots {
                slot.1 = None;
            }
        }
        #[cfg(feature = "retroachievements")]
        {
            if !kept {
                slot_ui::set_ra_cover(None);
                if let Ok(mut a) = crate::ra_page::panini::ART.lock() {
                    *a = None;
                }
            }
            self.ra_art = key.as_ref().and_then(|key| {
                let root = app.root()?.to_path_buf();
                let cart = app.carts().find(|c| c.platform == key.0 && c.stem == key.1)?.clone();
                crate::ra_art::RaArt::spawn(root, cart, key.2)
            });
        }
        self.booklet_now = key.and_then(|key| {
            let root = app.root()?.to_path_buf();
            let cart = app.carts().find(|c| c.platform == key.0 && c.stem == key.1)?.clone();
            let worker = crate::booklet_fetch::BookletFetch::spawn(root, cart, key.2);
            Some((key, worker))
        });
        if reset {
            self.session.app_mut().man_reset();
        }
    }


    /// The cover once the worker has it: uploaded, and shown the next time the booklet opens.
    fn sync_booklet_cover(&mut self, compositor: &mut Compositor) {
        if !self.session.app().booklet_settled() {
            return;
        }
        #[cfg(feature = "retroachievements")]
        if let Some((cover, page)) = self.ra_art.as_ref().and_then(|w| w.take()) {
            if let Some(face) = cover.as_deref().and_then(slot_ui::game_cover_face) {
                let tex = compositor.create_texture(face.w, face.h, &face.rgba);
                slot_ui::set_ra_cover(Some((tex, face.w, face.h)));
            }
            if let Some(face) = page.as_deref().and_then(slot_ui::game_cover_face) {
                if let Ok(mut a) = crate::ra_page::panini::ART.lock() {
                    *a = Some(slot_ui::CartFace { rgba: face.rgba, w: face.w, h: face.h });
                }
            }
        }
        let Some(path) = self.booklet_now.as_ref().and_then(|(_, w)| w.take()) else {
            return;
        };
        if let Some(face) = slot_ui::game_cover_face(&path) {
            let tex = compositor.create_texture(face.w, face.h, &face.rgba);
            slot_ui::set_game_cover(Some((tex, face.w, face.h)));
        }
    }

    /// The manual of the game in the slot: its page count from the card's note, the booklet's
    /// legend, and, while Instructions is open, the pages it needs asked for and the ones that
    /// have come uploaded.
    fn sync_manual(&mut self, compositor: &mut Compositor) {
        if !self.session.app().booklet_settled() {
            return;
        }
        let Some((platform, stem)) = self.session.app().cart_in_slot() else {
            return;
        };
        let (root, cart) = {
            let app = self.session.app();
            let Some(root) = app.root().map(|r| r.to_path_buf()) else { return };
            let Some(cart) = app.carts().find(|c| c.platform == platform && c.stem == stem).cloned() else { return };
            (root, cart)
        };
        let pre = self.manual_pre.as_ref().is_some_and(|r| r.load(std::sync::atomic::Ordering::Relaxed));
        let busy = pre || self.booklet_now.as_ref().is_some_and(|(_, w)| w.working()) || self.manual_now.is_some() && self.session.app().man_wanted().len() > 0;
        self.session.app_mut().set_man_busy(busy);
        if self.session.app().man_count() == 0 && self.manual_probe.is_none_or(|t| t.elapsed() >= Duration::from_secs(2)) {
            self.manual_probe = Some(Instant::now());
            if let Some(n) = slot_labels::manual_count(&root, &cart).filter(|n| *n > 1) {
                self.session.app_mut().set_man_count(n);
            }
        }
        // Instructions opens once every page is on the card (Roy 5-dec: turning must not wait).
        if !self.session.app().man_ready_now() && self.manual_whole_probe.is_none_or(|t| t.elapsed() >= Duration::from_millis(500)) {
            self.manual_whole_probe = Some(Instant::now());
            let n = self.session.app().man_count();
            let whole = n > 0 && (0..n).all(|p| slot_labels::manual_page_path(&root, &cart, p).is_file());
            self.session.app_mut().set_man_whole(whole);
        }
        if self.session.app().man_faces_wanted() {
            let mut up = |f: slot_ui::UndoFace| {
                let (w, h) = (f.w, f.h);
                (compositor.create_texture(f.w, f.h, &f.rgba), w, h)
            };
            let Some(missing_face) = slot_ui::help_line_face("This page isn't available.") else { return };
            let missing = up(missing_face);
            // The reader's legend, light on its dim strip: the arrows turn, B closes, MENU
            // hides the booklet and shows it again (Roy 22-nov).
            let ink = [236, 236, 232];
            let legend: Vec<(slot_ui::TexId, u32)> = [
                slot_ui::arrows_hint_coloured("Turn", ink),
                slot_ui::hint_wide_coloured("B", "Close", ink),
                slot_ui::hint_wide_coloured("MENU", "Hide/Show", ink),
            ]
            .into_iter()
            .map(|f| {
                let w = f.w;
                (up(f).0, w)
            })
            .collect();
            self.session.app_mut().man_set_faces(slot_ui::ManualFaces { legend, missing });
        }
        let wanted = self.session.app().man_wanted();
        if !wanted.is_empty() && self.manual_now.as_ref().is_none_or(|(_, asked)| *asked != wanted) {
            let online = {
                let app = self.session.app();
                app.home_wifi_on() && app.home_connected()
            };
            if self.manual_now.is_none() {
                self.manual_now = Some((crate::manual_fetch::ManualFetch::spawn(root.clone(), cart.clone(), online), Vec::new()));
            }
            if let Some((worker, asked)) = self.manual_now.as_mut() {
                worker.ask(wanted.clone());
                *asked = wanted;
            }
        }
        while let Some(landed) = self.manual_now.as_ref().and_then(|(w, _)| w.take()) {
            match landed {
                crate::manual_fetch::Landed::Page(n, count, path) => {
                    self.session.app_mut().set_man_count(count);
                    let Some(mut face) = slot_ui::game_cover_face(&path) else {
                        self.session.app_mut().man_fail(n);
                        continue;
                    };
                    // The staples sit in the scan's own holes (Roy 5-dec; not the SNES's).
                    let holes = if platform != Console::Snes { slot_ui::staple_holes(&face.rgba, face.w, face.h, if platform == Console::Psx { 2 } else { 1 }) } else { None };
                    self.session.app_mut().man_set_holes(n, holes);
                    // The page that lies at the spine takes the paper's round corners.
                    // SNES (Roy 21-nov): every outer corner the small round, the spine square.
                    if platform != Console::Snes {
                        round_spine_corners(&mut face, 7, false);
                    } else {
                        let back = self.session.app().man_back_page() == Some(n);
                        let outer_right = n == 0 || (!back && n % 2 == 0);
                        round_spine_corners(&mut face, 3, outer_right);
                    }
                    let keep = self.session.app().man_keep();
                    // A texture of its own: the page's last, else an empty one, else the one of a
                    // page no longer near the open spread.
                    let at = self
                        .manual_slots
                        .iter()
                        .position(|s| s.1 == Some(n))
                        .or_else(|| self.manual_slots.iter().position(|s| s.1.is_none()))
                        .or_else(|| self.manual_slots.iter().position(|s| s.1.is_some_and(|p| !keep.contains(&p))));
                    let Some(at) = at else { continue };
                    if let Some(old) = self.manual_slots[at].1.filter(|p| *p != n) {
                        self.session.app_mut().man_drop(old);
                    }
                    let id = match self.manual_slots[at].0 {
                        Some(id) => {
                            compositor.update_texture(id, face.w, face.h, &face.rgba);
                            id
                        }
                        None => compositor.create_texture(face.w, face.h, &face.rgba),
                    };
                    self.manual_slots[at] = (Some(id), Some(n));
                    self.session.app_mut().man_land(n, (id, face.w, face.h));
                }
                crate::manual_fetch::Landed::Failed(n) => self.session.app_mut().man_fail(n),
            }
        }
    }

    /// A game started with Wi-Fi connected has its cheats fetched straight away, so the
    /// Cheats page has them while it is played; carts without a file are asked after once.

    /// A game started with Wi-Fi connected has its cheats fetched straight away, so the
    /// Cheats page has them while it is played; carts without a file are asked after once.
    fn fetch_cheats_of_game(&mut self) {
        let app = self.session.app();
        let online = app.home_wifi_on() && app.home_connected();
        // Not during the opening: the fetches, their decoding and the card writes wait until the
        // game is up and its screen fully lit (Roy 29-nov).
        // Cheats and the manual are fetched once the in-game menu is opened (Roy 5-dec), not as
        // the game starts; the worker stays when the menu closes.
        if app.cart_in_slot().is_some() && app.in_game_menu().is_none() {
            return;
        }
        let key = app.cart_in_slot().filter(|_| online && app.booklet_settled());
        if self.cheat_now.as_ref().map(|(k, _)| k) == Some(&key) {
            return;
        }
        // The manual's first pages come to the card along with the cheats, so Instructions
        // opens without waiting.
        if let (Some((platform, stem)), Some(root)) = (key.as_ref(), app.root()) {
            if let Some(cart) = app.carts().find(|c| c.platform == *platform && c.stem == *stem) {
                self.manual_pre = Some(crate::manual_fetch::preload(root.to_path_buf(), cart.clone()));
            }
        }
        let worker = key.as_ref().and_then(|(platform, stem)| {
            let root = app.root()?.to_path_buf();
            let cart = app
                .carts()
                .find(|c| c.platform == *platform && c.stem == *stem)?
                .clone();
            Some(crate::cheat_fetch::CheatFetch::spawn(root, vec![cart]))
        });
        // The worker stays while the game is in the slot; a new game ends the old one.
        self.cheat_now = Some((key, worker));
    }

    /// The Cheats row: a spinner while the game's cheats are fetched, and the file looked for
    /// again (once a second) while the in-game menu is open and there are none.
    fn sync_cheats_row(&mut self) {
        if self.session.app().cheats_on() || self.session.app().cart_in_slot().is_none() {
            return;
        }
        // Only while the in-game menu is up: no card read on the main thread while a game opens or plays.
        if self.session.app().in_game_menu().is_none() {
            return;
        }
        let busy = self.cheat_now.as_ref().and_then(|(_, w)| w.as_ref()).is_some_and(|w| w.working());
        self.session.app_mut().set_cheats_busy(busy);
        self.session.app_mut().set_net_failed(crate::manual_fetch::net_failed(), crate::cheat_fetch::net_failed());
        if self.cheat_probe.is_none_or(|t| t.elapsed() >= Duration::from_secs(1)) {
            self.cheat_probe = Some(Instant::now());
            self.session.app_mut().reload_cheats();
        }
    }

    pub fn app(&self) -> &crate::app::App {
        self.session.app()
    }

    pub fn core_settling(&self) -> bool {
        self.session.core_settling()
    }

    pub fn advance_at(&mut self, input: &mut dyn InputSource, now: Millis, dt: f32) {
        let events = input.poll(now);
        self.session
            .set_menu_dpad_display(input.menu_dpad_display());
        self.session.feed(events, now);
        self.session.update(dt);
        self.fetch_once_online();
    }

    fn now(&self) -> Millis {
        self.start.elapsed().as_millis() as Millis
    }

    pub fn powering_off(&self) -> bool {
        self.session.app().ready_to_power_off()
    }

    /// The light sleep: the screen is off and nothing needs drawing.
    pub fn dozing(&self) -> bool {
        matches!(self.session.app().phase(), Phase::Doze { .. })
    }

    /// A game is open (playing or in its menu), the screen on.
    pub fn game_open(&self) -> bool {
        self.session.has_core() && !self.dozing()
    }

    pub fn restarting(&self) -> bool {
        self.session.app().ready_to_restart()
    }

    pub fn restart(&mut self) {
        self.leave_boot_picture();
        self.session.close_audio();
        self.session.app_mut().restart();
    }

    pub fn poweroff(&mut self) {
        self.leave_boot_picture();
        self.session.close_audio();
        self.session.app_mut().poweroff();
    }

    /// Shutting down in a game: its picture becomes the boot screen.
    fn leave_boot_picture(&mut self) {
        let app = self.session.app_mut();
        let Some((rgba, w, h)) = app.take_boot_picture() else {
            return;
        };
        if let Some(root) = app.root().map(|r| r.to_path_buf()) {
            crate::bootlogo::install_picture(&root, &rgba, (w as usize, h as usize));
        }
    }

    /// For previews: the picture a shutdown would leave as the boot screen.
    pub fn boot_picture(&mut self) -> Option<(Vec<u8>, u32, u32)> {
        self.session.app_mut().take_boot_picture()
    }

    pub fn stop(&mut self) {
        self.session.app_mut().flush_resume();
        self.session.app_mut().settle_saves();
        self.session.app_mut().clear_loading_mark();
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
    // The booklet's help line (v1.4 experiment).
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
    // The booklet: the cheat's own capitals at the row size, cut with an ellipsis.
    // Roy 18-nov: the name ran into the check box; it now stops short of the leaders' gap.
    slot_ui::quick_name_face(name, 372)
}

#[allow(dead_code)]
fn cheat_name_face_classic(name: &str) -> slot_ui::UndoFace {
    use slot_ui::text;
    let Some(font) = text::label_font() else {
        return slot_ui::UndoFace {
            rgba: Vec::new(),
            w: 0,
            h: 0,
        };
    };
    // Shrink to fit; past the smallest size, drop words from the end behind an ellipsis.
    let words: Vec<&str> = name.split_whitespace().collect();
    let mut layout = text::fit(font, name, slot_ui::NAME_MAX_W, 1, 26.0, 15.0);
    for n in (1..=words.len()).rev() {
        let candidate = match n == words.len() {
            true => words.join(" "),
            false => format!("{}…", words[..n].join(" ")),
        };
        let l = text::fit(font, &candidate, slot_ui::NAME_MAX_W, 1, 26.0, 15.0);
        let whole = l.lines.len() == 1 && l.lines[0] == candidate.to_uppercase();
        layout = l;
        if whole {
            break;
        }
    }
    let set = layout
        .lines
        .iter()
        .map(|l| text::line_width(font, l, layout.px, layout.tracking))
        .fold(0.0, f32::max);
    let reference = quick_value_face("Hg", false);
    let (w, h) = (
        (set.ceil() as u32 + 4)
            .min(slot_ui::NAME_MAX_W as u32 + 4)
            .max(1),
        reference.h,
    );
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    text::draw_centred(&mut rgba, w, h, &layout, [0xff, 0xff, 0xff]);
    slot_ui::UndoFace { rgba, w, h }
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

/// A line of white text at `px`, fitted into `max_w`.
#[allow(dead_code)]
fn text_face(line: &str, px: f32, max_w: f32) -> slot_ui::UndoFace {
    use slot_ui::text;
    let Some(font) = text::label_font() else {
        return slot_ui::UndoFace {
            rgba: Vec::new(),
            w: 0,
            h: 0,
        };
    };
    let layout = text::fit(font, line, max_w, 1, px, 12.0);
    let set = layout
        .lines
        .iter()
        .map(|l| text::line_width(font, l, layout.px, layout.tracking))
        .fold(0.0, f32::max);
    let (w, h) = (
        (set.ceil() as u32 + 4).min(max_w as u32 + 4),
        (px * 1.5).ceil() as u32,
    );
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    text::draw_centred(&mut rgba, w, h, &layout, [0xff, 0xff, 0xff]);
    slot_ui::UndoFace { rgba, w, h }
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
            // The booklet: the game's name as a label in the header's corner.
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
            let (n, p) = slot_ui::list_row_faces(name, platform, words.upper);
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

/// The two corners at the spine cut round, as the booklet's paper has them.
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
