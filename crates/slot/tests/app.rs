mod common;

use std::path::Path;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use slot::app::{App, Phase, EJECT_S, INSERT_S, SEATED_AT};
use slot::audio::Sfx;
use slot::emu::{EmuHandle, Speed};
use slot::session::Session;
use slot_gfx::WHOLE_TEXTURE;
use slot_input::{Action, Btn, RawEvent};
use slot_retro::ButtonMask;
use slot_store::{write_slot_state, Cart, Core, Platform, SlotState};
use slot_ui::{
    board_at, board_in, grown, lid_at, lid_from, on_board, opening, shelf_cart_at, Canvas, Draw,
    Icon, Placed, TexId, BOARD_W, CART_H, CART_W, CHIP_H, CHIP_U, CHIP_V, CHIP_W, HINT_EDGE,
    HINT_H, LID_TURN, SLIDE_UP, SOCKET_H, SOCKET_U, SOCKET_V, SOCKET_W, TURN_PAD,
};

fn play(a: &mut App) {
    a.apply(Action::GbaDown(Btn::A));
    a.apply(Action::GbaUp(Btn::A));
}

fn app_with_carts(stems: &[&str]) -> App {
    App::new(
        stems
            .iter()
            .map(|stem| Cart {
                platform: Platform::Gba,
                stem: (*stem).to_string(),
                rom: format!("Games/GBA/{stem}.gba").into(),
                label: None,
                code: String::new(),
                shell: None,
                marker: None,
                title: stem.to_uppercase(),
            })
            .collect(),
    )
}

fn is_mouth(d: &Draw) -> bool {
    match *d {
        Draw::Rect { colour, .. } => (0..3).all(|i| (colour[i] - opening()[i]).abs() < 0.001),
        _ => false,
    }
}

fn playing(stem: &str) -> App {
    let mut a = app_with_carts(&[stem, "Zzz"]);
    a.apply(Action::Insert);
    a.on_core_ready();
    for _ in 0..120 {
        a.update(1.0 / 60.0);
    }
    a
}

#[test]
fn insert_waits_for_the_core_even_after_the_animation_floor() {
    let mut a = app_with_carts(&["Emerald"]);
    a.apply(Action::Insert);
    for _ in 0..120 {
        a.update(1.0 / 60.0);
    }
    assert!(
        matches!(a.phase(), Phase::Inserting { .. }),
        "advanced without the core"
    );
    a.on_core_ready();
    a.update(1.0 / 60.0);
    assert!(matches!(a.phase(), Phase::Playing { .. }));
}

#[test]
fn insert_does_not_advance_before_the_animation_floor_even_if_the_core_is_instant() {
    let mut a = app_with_carts(&["Emerald"]);
    a.apply(Action::Insert);
    a.on_core_ready();
    a.update(1.0 / 60.0);
    assert!(matches!(a.phase(), Phase::Inserting { .. }));
}

fn seconds_until(a: &mut App, done: fn(&App) -> bool) -> f32 {
    let mut t = 0.0;
    while !done(a) && t < 5.0 {
        a.update(1.0 / 60.0);
        t += 1.0 / 60.0;
    }
    t
}

#[test]
fn the_insert_reads_as_a_push_and_the_eject_takes_the_same_time() {
    let mut a = app_with_carts(&["Emerald", "Zzz"]);
    a.apply(Action::Insert);
    a.on_core_ready();
    let insert = seconds_until(&mut a, |a| matches!(a.phase(), Phase::Playing { .. }));
    a.apply(Action::Eject);
    let eject = seconds_until(&mut a, |a| matches!(a.phase(), Phase::Shelf));
    assert!(insert >= 0.4, "insert is {insert}s, still a wipe");
    assert!(
        eject > EJECT_S,
        "the eject is {eject}s, so the cart moved before the picture was out"
    );
}

#[test]
fn the_game_does_not_appear_the_instant_the_cart_seats() {
    let mut a = app_with_carts(&["Emerald"]);
    a.apply(Action::Insert);
    a.on_core_ready();
    while a.seat() < 1.0 {
        a.update(1.0 / 60.0);
    }
    assert!(
        matches!(a.phase(), Phase::Inserting { .. }),
        "revealed on the same frame it seated"
    );
    let beat = ((INSERT_S - SEATED_AT) * 60.0).ceil() as u32 + 1;
    for _ in 0..beat {
        a.update(1.0 / 60.0);
    }
    assert!(matches!(a.phase(), Phase::Playing { .. }));
}

#[test]
fn the_game_does_not_draw_during_the_insert() {
    let d = common::tmp_root_with_real_carts(&["Emerald", "Fusion"]);
    common::clocked(d.path());
    let mut s = Session::boot(d.path().to_path_buf());
    s.feed([RawEvent::Down(Btn::A), RawEvent::Up(Btn::A)], 16);
    for i in 0..120 {
        s.update(1.0 / 60.0);
        std::thread::sleep(Duration::from_millis(1));
        if matches!(s.app().phase(), Phase::Inserting { .. }) {
            assert!(
                !s.game_visible(),
                "frame {i}: the game is playing behind the cart"
            );
        }
    }
    assert!(
        s.game_visible(),
        "the core never published, so the insert proved nothing"
    );
}

#[test]
fn the_reveal_waits_for_the_power_on_to_finish() {
    let d = common::tmp_root_with_carts(&["Emerald"]);
    let mut a = App::boot(d.path());
    a.apply(Action::Insert);
    a.on_core_ready();
    while a.seat() < 1.0 {
        a.update(1.0 / 60.0);
    }
    assert!(
        a.screen_power() < 1.0,
        "the screen was already on when the cart landed"
    );
    for _ in 0..20 {
        a.update(1.0 / 60.0);
    }
    assert!((a.screen_power() - 1.0).abs() < 0.01);
}

#[test]
fn the_cart_sounds_when_it_reaches_the_slot_and_not_when_it_starts_moving() {
    let mut a = app_with_carts(&["Emerald", "Zzz"]);
    a.apply(Action::Insert);
    a.update(1.0 / 60.0);
    assert_eq!(a.take_sfx(), None, "it sounded before it touched anything");
    let mut heard = None;
    while a.seat() < 1.0 && heard.is_none() {
        a.update(1.0 / 60.0);
        heard = a.take_sfx();
    }
    assert_eq!(heard, Some(Sfx::Insert));
}

#[test]
fn a_resumed_cart_makes_no_sound() {
    let d = common::tmp_root_with_carts(&["Emerald", "Zzz"]);
    write_slot_state(
        d.path(),
        &SlotState {
            cart: Some("Emerald".into()),
            clock_set: true,
            utc_offset_min: 0,
            ..Default::default()
        },
    )
    .unwrap();
    let mut a = App::boot(d.path());
    for _ in 0..120 {
        a.update(1.0 / 60.0);
    }
    assert_eq!(a.take_sfx(), None);
}

#[test]
fn the_cart_sounds_as_it_comes_free_and_not_before_the_screen_is_out() {
    let mut a = playing("Emerald");
    a.take_sfx();
    a.apply(Action::Eject);
    assert_eq!(a.take_sfx(), None, "it sounded over a live picture");
    let mut heard = None;
    for _ in 0..120 {
        a.update(1.0 / 60.0);
        if let Some(s) = a.take_sfx() {
            heard = Some(s);
            break;
        }
    }
    assert_eq!(heard, Some(Sfx::Eject));
    assert_eq!(a.screen_power(), 0.0, "the picture was still going out");
}

#[test]
fn a_cart_that_fails_to_load_returns_to_the_shelf() {
    let mut a = app_with_carts(&["Broken"]);
    a.apply(Action::Insert);
    a.on_core_failed();
    for _ in 0..120 {
        a.update(1.0 / 60.0);
    }
    assert!(matches!(a.phase(), Phase::Shelf));
}

#[test]
fn a_refused_cart_pushes_back_out_from_where_it_caught() {
    let mut a = app_with_carts(&["Broken"]);
    a.apply(Action::Insert);
    for _ in 0..6 {
        a.update(1.0 / 60.0);
    }
    let caught = a.seat();
    assert!(
        caught > 0.05 && caught < 0.95,
        "test needs a part seated cart, got {caught}"
    );
    a.on_core_failed();
    assert!(
        (a.seat() - caught).abs() < 1e-3,
        "cart jumped from {caught} to {}",
        a.seat()
    );
}

#[test]
fn an_empty_shelf_has_nothing_to_insert() {
    let mut a = app_with_carts(&[]);
    a.apply(Action::Insert);
    assert!(matches!(a.phase(), Phase::Shelf));
}

#[test]
fn face_buttons_drive_the_shelf_only_while_it_is_showing() {
    let mut a = app_with_carts(&["Emerald", "Wars"]);
    a.apply(Action::GbaDown(Btn::Right));
    play(&mut a);
    let Phase::Inserting { cart, .. } = a.phase() else {
        panic!("A on the shelf did not insert: {:?}", a.phase())
    };
    assert_eq!(cart, "Wars");

    a.on_core_ready();
    for _ in 0..120 {
        a.update(1.0 / 60.0);
    }
    a.apply(Action::GbaDown(Btn::Left));
    a.apply(Action::Eject);
    for _ in 0..120 {
        a.update(1.0 / 60.0);
    }
    a.apply(Action::Insert);
    let Phase::Inserting { cart, .. } = a.phase() else {
        panic!("insert after eject did nothing: {:?}", a.phase())
    };
    assert_eq!(cart, "Wars", "the game's d-pad moved the shelf behind it");
}

#[test]
fn a_held_direction_walks_the_shelf_and_a_release_stops_it() {
    let mut a = app_with_carts(&["A", "B", "C", "D", "E", "F", "G"]);
    a.apply(Action::GbaDown(Btn::Right));
    for _ in 0..30 {
        a.update(1.0 / 60.0);
    }
    a.apply(Action::GbaUp(Btn::Right));
    for _ in 0..120 {
        a.update(1.0 / 60.0);
    }
    play(&mut a);
    let Phase::Inserting { cart, .. } = a.phase() else {
        panic!("A on the shelf did not insert: {:?}", a.phase())
    };
    assert_eq!(cart, "C", "one press and one repeat, then nothing");
}

fn app_with_platforms(carts: &[(Platform, &str)]) -> App {
    App::new(
        carts
            .iter()
            .map(|(platform, stem)| Cart {
                platform: *platform,
                stem: (*stem).to_string(),
                rom: format!(
                    "Games/{}/{stem}.{}",
                    platform.dir_name(),
                    platform.extensions()[0]
                )
                .into(),
                label: None,
                code: String::new(),
                shell: None,
                marker: None,
                title: stem.to_uppercase(),
            })
            .collect(),
    )
}

fn tap(a: &mut App, btn: Btn) {
    a.apply(Action::GbaDown(btn));
    a.apply(Action::GbaUp(btn));
}

#[test]
fn the_shoulders_do_nothing_when_there_is_one_shelf_to_be_on() {
    let mut a = app_with_platforms(&[(Platform::Gba, "Emerald"), (Platform::Gba, "Fusion")]);
    for btn in [Btn::L1, Btn::R1] {
        tap(&mut a, btn);
        assert_eq!(
            a.selected_stem(),
            Some("Emerald"),
            "{btn:?} moved a shelf with no neighbour"
        );
        assert_eq!(
            a.toast(),
            None,
            "{btn:?} said something about doing nothing"
        );
        assert_eq!(
            a.shelf_shake(),
            0.0,
            "{btn:?} refused where it should have done nothing"
        );
    }
}

#[test]
fn the_carousel_opens_on_a_shelf_that_has_carts() {
    let a = app_with_platforms(&[(Platform::Gbc, "Chromatic")]);
    assert_eq!(a.selected_stem(), Some("Chromatic"));
}

#[test]
fn a_cart_in_flight_is_not_also_left_standing_on_the_shelf() {
    let mut a = app_with_carts(&["Emerald"]);
    a.apply(Action::Insert);
    a.update(0.2);
    let mut out = Vec::new();
    a.draw(&mut out);
    let carts = out
        .iter()
        .filter(|d| match **d {
            Draw::Rect { w, h, .. }
            | Draw::Tex { w, h, .. }
            | Draw::Part { w, h, .. }
            | Draw::Turned { w, h, .. }
            | Draw::Tint { w, h, .. }
            | Draw::Shade { w, h, .. }
            | Draw::Light { w, h, .. } => {
                w > 200.0
                    && w <= CART_W as f32 + 0.01
                    && (w / h - CART_W as f32 / CART_H as f32).abs() < 0.05
            }
            _ => false,
        })
        .count();
    assert_eq!(
        carts, 1,
        "the shelf still holds the cart the slot is taking"
    );
}

#[test]
fn the_shelf_shows_the_empty_slot() {
    let a = app_with_carts(&["Emerald", "Zzz"]);
    let mut out = Vec::new();
    a.draw(&mut out);
    assert!(
        out.iter().any(is_mouth),
        "the shelf has no slot, so the cart has nowhere visible to go"
    );
}

#[test]
fn inserting_still_has_a_mouth_to_go_into() {
    let mut a = app_with_carts(&["Emerald"]);
    a.apply(Action::Insert);
    a.update(1.0 / 60.0);
    let mut out = Vec::new();
    a.draw(&mut out);
    assert!(
        out.iter().any(is_mouth),
        "the cart has nothing to slide into"
    );
}

#[test]
fn eject_returns_to_the_shelf_only_once_the_cart_is_out() {
    let mut a = playing("Emerald");
    a.apply(Action::Eject);
    dark(&mut a);
    while a.seat() > 0.0 {
        assert!(
            matches!(a.phase(), Phase::Ejecting { .. }),
            "the shelf came back with the cart {} of the way in",
            a.seat()
        );
        a.update(1.0 / 60.0);
    }
    a.update(1.0 / 60.0);
    assert!(matches!(a.phase(), Phase::Shelf));
}

fn dark(a: &mut App) {
    for _ in 0..300 {
        if a.screen_power() == 0.0 {
            return;
        }
        a.update(1.0 / 60.0);
    }
    panic!("the screen never went dark");
}

fn lists_game(a: &App) -> bool {
    let mut out = Vec::new();
    a.draw(&mut out);
    out.iter().any(|d| matches!(d, Draw::Game))
}

#[test]
fn the_game_layer_is_listed_only_once_the_screen_is_up() {
    let mut a = app_with_carts(&["Emerald", "Zzz"]);
    a.set_game_ready(true);
    a.apply(Action::Insert);
    a.on_core_ready();
    while a.seat() < 1.0 {
        a.update(1.0 / 60.0);
        assert!(
            !lists_game(&a),
            "the picture is drawn while the cart is still going in"
        );
    }
    for _ in 0..30 {
        a.update(1.0 / 60.0);
    }
    assert!(lists_game(&a), "the game never reached the draw list");
}

#[test]
fn the_cart_waits_for_the_screen_to_go_dark() {
    let d = common::tmp_root_with_carts(&["Emerald", "Zzz"]);
    let mut a = common::app_playing_in(d.path(), "Emerald");
    a.apply(Action::Eject);
    while a.screen_power() > 0.0 {
        assert_eq!(
            a.seat(),
            1.0,
            "the cart started leaving while the screen was still lit"
        );
        a.update(1.0 / 60.0);
        assert!(a.now() < 5_000, "the screen never went dark");
    }
    for _ in 0..40 {
        a.update(1.0 / 60.0);
    }
    assert!(
        a.seat() < 1.0,
        "the cart never left once the screen was dark"
    );
}

#[test]
fn eject_is_the_insert_backwards() {
    let d = common::tmp_root_with_carts(&["Emerald", "Zzz"]);
    let mut a = common::app_playing_in(d.path(), "Emerald");
    a.apply(Action::Eject);
    let first = a.screen_power();
    a.update(1.0 / 60.0);
    assert!(a.screen_power() < first, "the screen is not closing");
}

#[test]
fn the_quick_menu_opens_from_the_shelf_and_nowhere_else() {
    let d = common::tmp_root_with_carts(&["Emerald", "Fusion"]);
    let (mut s, _motor) = common::session_with_platform(d.path());

    assert!(
        matches!(s.app().phase(), slot::app::Phase::Shelf),
        "not on the shelf: {:?}",
        s.app().phase()
    );
    s.app_mut().apply(slot_input::Action::QuickMenu);
    assert!(matches!(
        s.app().phase(),
        slot::app::Phase::QuickMenu { .. }
    ));

    s.app_mut()
        .apply(slot_input::Action::GbaDown(slot_input::Btn::B));
    s.app_mut().apply(slot_input::Action::Insert);
    s.app_mut().apply(slot_input::Action::QuickMenu);
    assert!(
        !matches!(s.app().phase(), slot::app::Phase::QuickMenu { .. }),
        "a menu opened over a seated cart"
    );
}

fn on_shelf(stems: &[&str]) -> (tempfile::TempDir, App) {
    booted_on_shelf(common::tmp_root_with_carts(stems))
}

fn on_shelf_gb(stems: &[&str]) -> (tempfile::TempDir, App) {
    booted_on_shelf(common::tmp_root_with_gb_carts(stems))
}

fn booted_on_shelf(d: tempfile::TempDir) -> (tempfile::TempDir, App) {
    write_slot_state(
        d.path(),
        &SlotState {
            clock_set: true,
            ..Default::default()
        },
    )
    .unwrap();
    let app = App::boot(d.path());
    (d, app)
}

fn let_it_close(app: &mut App) {
    app.update(0.4);
}

fn let_it_hop(app: &mut App) {
    app.update(0.25);
}

fn start_on(mut pressed: App, mut untouched: App) -> (Option<Core>, f32, bool) {
    fake_picker_faces(&mut pressed);
    fake_picker_faces(&mut untouched);
    pressed.apply(Action::GbaDown(Btn::Start));
    let_it_hop(&mut pressed);
    let_it_hop(&mut untouched);
    let moved = frame(&pressed) != frame(&untouched);
    (pressed.core_picker(), pressed.shelf_shake(), moved)
}

#[test]
fn b_closes_the_picker_without_writing() {
    let (d, mut app) = on_shelf(&["Emerald", "Zzz"]);
    fake_picker_faces(&mut app);
    app.apply(Action::GbaDown(Btn::Start));
    app.apply(Action::GbaDown(Btn::Right));
    app.apply(Action::GbaDown(Btn::B));
    let_it_close(&mut app);

    assert_eq!(app.core_picker(), None);
    assert_eq!(
        slot_store::core_for(d.path(), "Emerald"),
        Core::Mgba,
        "backing out of the picker still changed the cart"
    );
}

#[test]
fn shutting_the_lid_closes_the_picker_without_writing() {
    let (d, mut app) = on_shelf(&["Emerald", "Zzz"]);
    fake_picker_faces(&mut app);
    app.apply(Action::GbaDown(Btn::Start));
    app.apply(Action::GbaDown(Btn::Right));
    app.apply(Action::LidClose);
    assert_eq!(app.core_picker(), None, "the picker survived the lid");
    assert_eq!(slot_store::core_for(d.path(), "Emerald"), Core::Mgba);
}

#[test]
fn the_picker_does_not_open_on_an_empty_shelf() {
    let (_d, mut app) = on_shelf(&[]);
    app.apply(Action::GbaDown(Btn::Start));
    assert_eq!(app.core_picker(), None);
}

#[test]
fn select_on_the_shelf_leaves_the_picker_shut_so_it_can_still_chord() {
    let (_d, mut app) = on_shelf(&["Emerald", "Zzz"]);

    app.apply(Action::GbaDown(Btn::Select));
    assert_eq!(
        app.core_picker(),
        None,
        "SELECT must stay free for brightness and blue light on the shelf"
    );
}

struct PickerFaces {
    board: TexId,
    lid: TexId,
    sockets: [TexId; 2],
    chips: [TexId; 2],
    blank: TexId,
    shadow: TexId,
    legend: [(TexId, u32, u32); 4],
}

fn fake_boot_faces(app: &mut App) -> PickerFaces {
    let id = TexId::from_raw;
    let f = PickerFaces {
        board: id(900),
        lid: id(901),
        sockets: [id(902), id(903)],
        chips: [id(904), id(905)],
        blank: id(906),
        shadow: id(907),
        legend: [(id(908), 60, 18), (id(909), 90, 18), (id(910), 80, 18), (id(911), 300, 24)],
    };
    app.set_core_part_faces(f.sockets.to_vec(), f.chips.to_vec(), f.blank, f.shadow);
    app.set_core_legend_faces(f.legend.to_vec());
    f
}

fn fake_picker_faces(app: &mut App) -> PickerFaces {
    let f = fake_boot_faces(app);
    app.set_core_board_faces(f.board, f.lid, f.lid);
    f
}

fn resting_cart(out: &[Draw]) -> f32 {
    out.iter()
        .filter_map(|d| match *d {
            Draw::Rect { x, w, .. } | Draw::Tex { x, w, .. } => Some((x, w)),
            _ => None,
        })
        .find(|(_, w)| (w - CART_W as f32).abs() < 0.01)
        .expect("no cart standing on the row")
        .0
}

fn frame(app: &App) -> Vec<Draw> {
    let mut out = Vec::new();
    app.draw(&mut out);
    out
}

fn tex_at(out: &[Draw], want: TexId) -> Option<(usize, [f32; 4])> {
    out.iter().enumerate().find_map(|(i, d)| match *d {
        Draw::Tex {
            x, y, w, h, tex, ..
        } if tex == want => Some((i, [x, y, w, h])),
        _ => None,
    })
}

fn tex_all(out: &[Draw], want: TexId) -> Vec<(usize, [f32; 4])> {
    out.iter()
        .enumerate()
        .filter_map(|(i, d)| match *d {
            Draw::Tex {
                x, y, w, h, tex, ..
            } if tex == want => Some((i, [x, y, w, h])),
            _ => None,
        })
        .collect()
}

fn turned_at(out: &[Draw], want: TexId) -> Option<(usize, [f32; 4], f32)> {
    out.iter().enumerate().find_map(|(i, d)| match *d {
        Draw::Turned {
            x,
            y,
            w,
            h,
            tex,
            turn,
            ..
        } if tex == want => Some((i, [x, y, w, h], turn)),
        _ => None,
    })
}

fn near(a: [f32; 4], b: [f32; 4]) -> bool {
    a.iter().zip(b).all(|(p, q)| (p - q).abs() < 0.01)
}

fn alpha_of(out: &[Draw], want: TexId) -> Option<f32> {
    out.iter().find_map(|d| match *d {
        Draw::Tex { tex, alpha, .. } if tex == want => Some(alpha),
        _ => None,
    })
}

fn assert_parts_on_board(out: &[Draw], f: &PickerFaces, board: Placed, when: &str) {
    let zoom = board.w / BOARD_W as f32;
    for (i, socket) in f.sockets.iter().enumerate() {
        let (x, y) = on_board(board, SOCKET_U[i], SOCKET_V);
        let (_, at) = tex_at(out, *socket).unwrap_or_else(|| panic!("a socket is missing {when}"));
        assert!(
            near(
                at,
                [
                    x.round(),
                    y.round(),
                    SOCKET_W as f32 * zoom,
                    SOCKET_H as f32 * zoom
                ]
            ),
            "socket {i} at {at:?} {when}"
        );
    }
    let (cx, cy) = on_board(board, CHIP_U[0], CHIP_V);
    let want_chip = grown(
        Placed {
            x: cx,
            y: cy,
            w: CHIP_W as f32 * zoom,
            h: CHIP_H as f32 * zoom,
        },
        TURN_PAD as f32 * zoom,
    );
    let (_, chip, _) =
        turned_at(out, f.chips[0]).unwrap_or_else(|| panic!("no seated chip {when}"));
    assert!(
        near(
            chip,
            [
                want_chip.x.round(),
                want_chip.y.round(),
                want_chip.w,
                want_chip.h
            ]
        ),
        "the chip is not riding the board {when}: {chip:?}"
    );
}

fn carts_standing(out: &[Draw], board: TexId) -> usize {
    out.iter()
        .filter(|d| match **d {
            Draw::Rect { w, .. } => (w - CART_W as f32).abs() < 0.01,
            Draw::Tex { w, tex, .. } => tex != board && (w - CART_W as f32).abs() < 0.01,
            _ => false,
        })
        .count()
}

fn assert_plain_shelf(out: &[Draw], f: &PickerFaces, when: &str) {
    assert!(
        !out.iter().any(|d| matches!(d, Draw::Turned { .. })),
        "a turned face is drawn {when}"
    );
    let picker = [
        f.board,
        f.lid,
        f.sockets[0],
        f.sockets[1],
        f.chips[0],
        f.chips[1],
        f.blank,
        f.shadow,
        f.legend[0].0,
        f.legend[1].0,
        f.legend[2].0,
    ];
    let drawn: Vec<TexId> = out
        .iter()
        .filter_map(|d| match *d {
            Draw::Tex { tex, .. } if picker.contains(&tex) => Some(tex),
            _ => None,
        })
        .collect();
    assert!(drawn.is_empty(), "the picker drew {drawn:?} {when}");
    assert_eq!(
        carts_standing(out, f.board),
        1,
        "the highlighted cart is not standing in the row {when}"
    );
}

fn let_it_open(app: &mut App) {
    app.update(0.5);
}

fn session_playing(root: &Path) -> Session {
    common::clocked(root);
    let mut s = Session::boot(root.to_path_buf());
    s.feed([RawEvent::Down(Btn::A)], 16);
    s.feed([RawEvent::Up(Btn::A)], 32);
    let deadline = Instant::now() + Duration::from_secs(10);
    while !matches!(s.app().phase(), Phase::Playing { .. }) {
        assert!(Instant::now() < deadline, "the cart never seated");
        s.update(1.0 / 60.0);
        std::thread::sleep(Duration::from_millis(1));
    }
    s
}

const GB_WINDOW: [f32; 4] = [40.0 / 240.0, 8.0 / 160.0, 160.0 / 240.0, 144.0 / 160.0];

fn pad(s: &Session) -> u16 {
    s.emu().expect("no core in the slot").input().0
}

#[test]
fn l_and_r_change_the_mode_on_a_game_boy_cart_and_not_on_a_gba_one() {
    let d = common::tmp_root_with_gb_carts(&["Tetris", "Zzz"]);
    let mut s = session_playing(d.path());
    assert_eq!(
        s.app().source_rect(),
        WHOLE_TEXTURE,
        "it did not open actual size"
    );

    s.feed([RawEvent::Down(Btn::L1)], 100);
    assert!(
        s.app().fills_height(),
        "L did not make it as tall as the screen"
    );
    assert_eq!(pad(&s) & ButtonMask::L, 0, "L reached the game as well");
    s.feed([RawEvent::Up(Btn::L1)], 120);
    s.feed([RawEvent::Down(Btn::L1)], 140);
    assert_eq!(
        s.app().source_rect(),
        GB_WINDOW,
        "L did not stretch the picture"
    );
    s.feed([RawEvent::Up(Btn::L1)], 160);

    s.feed([RawEvent::Down(Btn::R1)], 200);
    assert!(
        s.app().fills_height(),
        "R did not step back to as tall as the screen"
    );
    s.feed([RawEvent::Up(Btn::R1)], 210);
    s.feed([RawEvent::Down(Btn::R1)], 220);
    assert_eq!(
        s.app().source_rect(),
        WHOLE_TEXTURE,
        "R did not give it back"
    );
    assert!(!s.app().fills_height());
    assert_eq!(pad(&s) & ButtonMask::R, 0, "R reached the game as well");
    s.feed([RawEvent::Up(Btn::R1)], 230);

    let d = common::tmp_root_with_carts(&["Emerald", "Zzz"]);
    let mut s = session_playing(d.path());
    s.feed([RawEvent::Down(Btn::L1)], 100);
    assert_ne!(pad(&s) & ButtonMask::L, 0, "the GBA lost its own L");
    s.feed([RawEvent::Down(Btn::R1)], 120);
    assert_ne!(pad(&s) & ButtonMask::R, 0, "the GBA lost its own R");
    assert_eq!(
        s.app().source_rect(),
        WHOLE_TEXTURE,
        "a GBA picture moved when its shoulders were pressed"
    );
}

#[test]
fn full_screen_is_one_setting_for_every_game_boy_game_and_is_kept() {
    let d = common::tmp_root_with_gb_carts(&["Tetris", "Zzz"]);
    let mut s = session_playing(d.path());
    assert_eq!(
        s.app().source_rect(),
        WHOLE_TEXTURE,
        "full screen from the start"
    );
    s.feed([RawEvent::Down(Btn::L1)], 100);
    s.feed([RawEvent::Up(Btn::L1)], 120);
    s.feed([RawEvent::Down(Btn::L1)], 140);
    s.feed([RawEvent::Up(Btn::L1)], 160);
    assert_eq!(s.app().source_rect(), GB_WINDOW);
    s.app_mut().flush_resume();
    drop(s);
    assert!(slot_store::read_slot_state(d.path()).gb_fullscreen);

    let mut s = session_playing(d.path());
    assert_eq!(
        s.app().source_rect(),
        GB_WINDOW,
        "full screen did not come back with the next game"
    );
    s.feed([RawEvent::Down(Btn::R1)], 100);
    assert!(s.app().fills_height());
    s.app_mut().flush_resume();
    drop(s);
    assert!(slot_store::read_slot_state(d.path()).gb_fill_height);
    let mut s = session_playing(d.path());
    assert!(
        s.app().fills_height(),
        "as tall as the screen did not come back"
    );
    s.feed([RawEvent::Down(Btn::R1)], 100);
    assert_eq!(s.app().source_rect(), WHOLE_TEXTURE);
}

#[test]
fn a_chorded_select_never_reaches_the_pad() {
    let d = common::tmp_root_with_carts(&["Emerald", "Zzz"]);
    let mut s = session_playing(d.path());
    let (power, backlight) = common::panel(d.path(), Duration::from_secs(180));
    s.app_mut().set_power(power);
    let lit = backlight.load(Ordering::Relaxed);
    assert!(lit > 0 && lit < 9, "the level has to have room to move");

    s.feed([RawEvent::Down(Btn::Select)], 1000);
    assert_eq!(
        pad(&s) & ButtonMask::SELECT,
        0,
        "the game got a SELECT that may yet be a chord"
    );

    s.feed([RawEvent::Down(Btn::Up)], 1120);
    assert_eq!(
        backlight.load(Ordering::Relaxed),
        lit + 1,
        "SELECT+Up stopped being the brightness chord"
    );
    assert_eq!(
        pad(&s) & ButtonMask::UP,
        0,
        "the chord's second key reached the game as well as firing the chord"
    );
    s.feed([RawEvent::Up(Btn::Up)], 1200);
    assert_eq!(
        pad(&s) & ButtonMask::UP,
        0,
        "the release of a swallowed press reached the game on its own"
    );

    s.feed([RawEvent::Up(Btn::Select)], 1400);
    assert_eq!(
        pad(&s) & ButtonMask::SELECT,
        0,
        "the chord's SELECT reached the game on its release"
    );
}

#[test]
fn a_latched_fast_forward_does_not_outlive_the_cart() {
    let d = common::tmp_root_with_carts(&["Emerald", "Zzz"]);
    let mut s = session_playing(d.path());
    s.feed([RawEvent::Down(Btn::R2)], 1000);
    s.feed([RawEvent::Up(Btn::R2)], 1050);
    s.feed([RawEvent::Down(Btn::R2)], 1150);
    s.feed([RawEvent::Up(Btn::R2)], 1200);
    let mut now = run(&mut s, 1200, 2);
    assert_eq!(
        s.app().ff_badge(),
        Some(Icon::FastForwardLatched),
        "the latch never took"
    );
    let deadline = Instant::now() + Duration::from_secs(10);
    while s.emu().map(EmuHandle::observed_speed) != Some(Speed::Fast) {
        assert!(Instant::now() < deadline, "the worker never ran fast");
        now = run(&mut s, now, 1);
    }
    s.feed([RawEvent::Down(Btn::Menu)], now + 16);
    now = run(&mut s, now + 1100, 250);
    s.feed([RawEvent::Up(Btn::Menu)], now + 16);
    now += 32;
    assert!(
        matches!(s.app().phase(), Phase::Shelf),
        "the cart never came out"
    );
    s.feed([RawEvent::Down(Btn::A)], now);
    s.feed([RawEvent::Up(Btn::A)], now + 16);
    now += 32;
    let deadline = Instant::now() + Duration::from_secs(10);
    while !matches!(s.app().phase(), Phase::Playing { .. }) {
        assert!(Instant::now() < deadline, "the cart never seated");
        now += 16;
        s.feed([], now);
        s.update(1.0 / 60.0);
        std::thread::sleep(Duration::from_millis(1));
    }
    run(&mut s, now, 60);
    assert_eq!(
        s.app().ff_badge(),
        None,
        "the next cart came up with the last cart's latch still showing"
    );
    assert_ne!(
        s.emu().map(EmuHandle::observed_speed),
        Some(Speed::Fast),
        "the next cart came up fast forwarding off a latch the last one was left holding"
    );
}

fn run(s: &mut Session, from: u64, frames: u64) -> u64 {
    let mut now = from;
    for _ in 0..frames {
        now += 16;
        s.feed([], now);
        s.update(1.0 / 60.0);
        std::thread::sleep(Duration::from_millis(1));
    }
    now
}

fn slot_text_alpha(a: &App, tex: slot_ui::TexId) -> f32 {
    let mut out = Vec::new();
    a.draw(&mut out);
    out.iter()
        .find_map(|d| match *d {
            Draw::Tex { tex: t, alpha, .. } if t == tex => Some(alpha),
            _ => None,
        })
        .unwrap_or(0.0)
}

#[test]
fn the_shader_shortcut_does_nothing_on_the_shelf() {
    let d = common::tmp_root_with_carts(&["Emerald", "Fusion"]);
    let (mut s, _motor) = common::session_with_platform(d.path());
    let before = slot_store::read_slot_state(d.path());
    s.app_mut().apply(slot_input::Action::ShaderNext);
    let after = slot_store::read_slot_state(d.path());
    assert_eq!(
        (after.shader_gba, after.shader_gb),
        (before.shader_gba, before.shader_gb)
    );
    assert_eq!(s.app().toast(), None);
}

#[test]
fn the_shader_shortcut_does_nothing_in_the_save_state_switcher() {
    let d = common::tmp_root_with_carts(&["Emerald", "Fusion"]);
    slot_store::StateRing::new(d.path(), Platform::Gba, Core::Mgba, "Emerald")
        .push(&[1u8; 64], b"png", "2026-08-09_00-00-00")
        .unwrap();
    let mut a = common::app_in_switcher(d.path(), "Emerald");
    assert!(matches!(a.phase(), Phase::Polaroids { .. }));
    let before = slot_store::read_slot_state(d.path()).shader_gba;
    a.apply(Action::ShaderNext);
    a.apply(Action::ShaderPrev);
    a.apply(Action::ShaderPrev);
    assert_eq!(slot_store::read_slot_state(d.path()).shader_gba, before);
    assert_eq!(a.toast(), None);
}

#[test]
fn l_and_r_still_size_the_picture_over_the_in_game_menu_and_save_states() {
    let d = common::tmp_root_with_gb_carts(&["Tetris", "Zzz"]);
    let mut s = session_playing(d.path());
    let tap = |s: &mut Session, b: Btn| s.app_mut().apply(Action::GbaDown(b));
    s.app_mut().apply(Action::QuickMenu);
    assert!(s.app().in_game_menu().is_some(), "the in-game menu did not open");
    tap(&mut s, Btn::L1);
    assert!(s.app().fills_height(), "L did nothing over the menu");
    tap(&mut s, Btn::L1);
    assert_eq!(s.app().source_rect(), GB_WINDOW);
    tap(&mut s, Btn::R1);
    assert!(s.app().fills_height(), "R did nothing over the menu");
    assert!(s.app().in_game_menu().is_some(), "L/R closed or moved the menu");
    s.app_mut().apply(Action::Polaroids);
    s.app_mut().apply(Action::Polaroids);
    tap(&mut s, Btn::R1);
    assert!(!s.app().fills_height(), "R did nothing in Save States");
}
