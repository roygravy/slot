mod common;

use common::{
    app_booting_at, app_booting_with_clock, app_playing_in, tmp_root_with_carts, Clock,
    CLOCK_IS_SET,
};
use slot::app::{App, Phase};
use slot_input::{Action, Btn};
use slot_store::{
    read_slot_state, write_slot_state, Appearance, BezelPick, Platform, Shader, SlotState,
    WallpaperPick,
};
use slot_ui::{
    Draw, Icon, QuickMenuFaces, QuickRow, QuickValue, TexId, MENU_PAD, OUT_W, QUICK_EDGE,
    QUICK_LABEL_X,
};
use tempfile::TempDir;

fn on_carousel_with(state: SlotState) -> (TempDir, App, Clock) {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    write_slot_state(
        d.path(),
        &SlotState {
            clock_set: true,
            ..state
        },
    )
    .expect("write slot.state");
    let (a, clock) = app_booting_at(d.path(), CLOCK_IS_SET);
    assert!(
        matches!(a.phase(), Phase::Shelf),
        "not on the carousel: {:?}",
        a.phase()
    );
    (d, a, clock)
}

fn on_carousel() -> (TempDir, App, Clock) {
    on_carousel_with(SlotState::default())
}

fn press(a: &mut App, btn: Btn) {
    a.apply(Action::GbaDown(btn));
    a.apply(Action::GbaUp(btn));
}

fn open_at(a: &mut App, row: QuickRow) {
    a.apply(Action::QuickMenu);
    let mut path = vec![row];
    while let Some(parent) = path.last().and_then(|r| r.parent()) {
        path.push(parent);
    }
    for (depth, step) in path.iter().rev().enumerate() {
        if depth > 0 {
            press(a, Btn::A);
        }
        // A tab page past the first: A opens the first tab, R1 turns to it.
        if depth > 0 {
            for _ in 0..step.tab(&a.hidden_rows()).unwrap_or(0) {
                press(a, Btn::R1);
            }
        }
        for _ in 0..step.position(&a.hidden_rows()) {
            press(a, Btn::Down);
        }
    }
    assert_eq!(a.quick_menu(), Some(row), "the bar never reached {row:?}");
}

#[test]
fn menu_opens_the_quick_menu_with_its_top_row_selected_every_time() {
    let (_d, mut a, _) = on_carousel();
    a.apply(Action::QuickMenu);
    assert_eq!(a.quick_menu(), Some(QuickRow::MAIN[0]));
    press(&mut a, Btn::Down);
    a.apply(Action::QuickMenu);
    a.apply(Action::QuickMenu);
    assert_eq!(
        a.quick_menu(),
        Some(QuickRow::MAIN[0]),
        "the menu opened where it was last left"
    );
}

#[test]
fn menu_or_b_closes_it_back_onto_the_carousel_where_you_were() {
    for close in [Action::QuickMenu, Action::GbaDown(Btn::B)] {
        let (_d, mut a, _) = on_carousel();
        press(&mut a, Btn::Right);
        assert_eq!(
            a.selected_stem(),
            Some("Fusion"),
            "the carousel never moved"
        );
        a.apply(Action::QuickMenu);
        a.apply(close);
        assert!(
            matches!(a.phase(), Phase::Shelf),
            "{close:?} left {:?}",
            a.phase()
        );
        assert_eq!(a.selected_stem(), Some("Fusion"), "{close:?} lost the cart");
    }
}

#[test]
fn the_quick_menu_is_only_on_the_carousel() {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    let mut a = app_playing_in(d.path(), "Emerald");
    a.apply(Action::QuickMenu);
    assert!(
        matches!(a.phase(), Phase::Playing { .. }),
        "MENU raised the quick menu over a game: {:?}",
        a.phase()
    );
    assert_eq!(a.quick_menu(), None);
}

fn random_card(names: &[&str]) -> TempDir {
    let (d, _, _) = on_carousel_with(SlotState {
        wallpaper: WallpaperPick::Random,
        ..SlotState::default()
    });
    let dir = d.path().join("Wallpapers");
    std::fs::create_dir_all(&dir).unwrap();
    for name in names {
        std::fs::write(dir.join(name), b"png").unwrap();
    }
    d
}

#[test]
fn random_shows_one_of_the_folder_and_keeps_it_for_the_boot() {
    let d = random_card(&["a.png", "b.png", "c.png"]);
    let (mut a, _) = app_booting_at(d.path(), CLOCK_IS_SET);
    let first = a.shown_wallpaper().expect("random showed nothing");
    assert!(
        ["a.png", "b.png", "c.png"].contains(&first.as_str()),
        "{first}"
    );
    for _ in 0..5 {
        assert_eq!(a.shown_wallpaper().as_deref(), Some(first.as_str()));
    }
}

#[test]
fn random_deals_every_wallpaper_once_before_a_repeat_across_boots() {
    let names = ["a.png", "b.png", "c.png"];
    let d = random_card(&names);
    let mut seen: Vec<String> = (0..names.len())
        .map(|_| {
            let (mut a, _) = app_booting_at(d.path(), CLOCK_IS_SET);
            a.shown_wallpaper().expect("random showed nothing")
        })
        .collect();
    seen.sort();
    assert_eq!(seen, names);
}

#[test]
fn random_with_an_empty_folder_shows_the_default() {
    let d = random_card(&[]);
    let (mut a, _) = app_booting_at(d.path(), CLOCK_IS_SET);
    assert_eq!(a.resolved_wallpaper(), WallpaperPick::Random);
    assert_eq!(a.shown_wallpaper(), None);
}

#[test]
fn theme_switches_between_dark_and_light_and_saves() {
    let (d, mut a, _) = on_carousel();
    open_at(&mut a, QuickRow::Theme);
    assert_eq!(a.quick_menu(), Some(QuickRow::Theme));
    assert_eq!(a.quick_value(QuickRow::Theme), Some(QuickValue::Dark));
    press(&mut a, Btn::Right);
    assert_eq!(a.quick_value(QuickRow::Theme), Some(QuickValue::Light));
    assert_eq!(read_slot_state(d.path()).appearance, Appearance::Light);
    press(&mut a, Btn::A);
    assert_eq!(a.quick_menu(), Some(QuickRow::Theme), "theme opened a page");
    // A steps on to the next look (Originals) and opens no page.
    assert_eq!(a.quick_value(QuickRow::Theme), Some(QuickValue::Originals));
    press(&mut a, Btn::Left);
    press(&mut a, Btn::Left);
    assert_eq!(a.quick_value(QuickRow::Theme), Some(QuickValue::Dark));
    assert_eq!(read_slot_state(d.path()).appearance, Appearance::Dark);
}

#[test]
fn the_arrows_change_nothing_on_a_row_that_opens() {
    let (d, mut a, _) = on_carousel();
    let before = std::fs::read(d.path().join("Config/slot.state")).expect("read slot.state");
    for row in [QuickRow::General, QuickRow::DateTime, QuickRow::About] {
        open_at(&mut a, row);
        press(&mut a, Btn::Left);
        press(&mut a, Btn::Right);
        assert_eq!(a.quick_menu(), Some(row), "an arrow left {row:?}");
        while a.quick_menu().is_some() {
            press(&mut a, Btn::B);
        }
    }
    assert_eq!(
        std::fs::read(d.path().join("Config/slot.state")).expect("read slot.state"),
        before,
        "an arrow on a row that opens wrote the card"
    );
}

#[test]
fn a_on_about_opens_the_label_and_b_comes_back_to_the_menu() {
    let (_d, mut a, _) = on_carousel();
    open_at(&mut a, QuickRow::About);
    press(&mut a, Btn::A);
    assert!(matches!(a.phase(), Phase::About), "{:?}", a.phase());
    press(&mut a, Btn::B);
    assert_eq!(a.quick_menu(), Some(QuickRow::About));
}

#[test]
fn a_on_date_and_time_opens_the_clock_at_the_time_it_already_has() {
    let (_d, mut a, _) = on_carousel_with(SlotState {
        utc_offset_min: -300,
        ..SlotState::default()
    });
    open_at(&mut a, QuickRow::DateTime);
    press(&mut a, Btn::A);
    let picker = a.picker().expect("A on Date & Time did not open the clock");
    assert_eq!(picker.offset_min(), -300, "the offset started over");
    assert_eq!(
        picker.secs(),
        CLOCK_IS_SET - CLOCK_IS_SET % 60,
        "the picker does not show the minute the clock is in"
    );
}

#[test]
fn b_on_the_clock_from_the_menu_comes_back_without_changing_anything() {
    let (d, mut a, clock) = on_carousel_with(SlotState {
        utc_offset_min: -300,
        ..SlotState::default()
    });
    open_at(&mut a, QuickRow::DateTime);
    press(&mut a, Btn::A);
    press(&mut a, Btn::Up);
    for _ in 0..5 {
        press(&mut a, Btn::Right);
    }
    press(&mut a, Btn::Down);
    press(&mut a, Btn::B);
    assert_eq!(a.quick_menu(), Some(QuickRow::DateTime), "{:?}", a.phase());
    assert_eq!(clock.get(), CLOCK_IS_SET, "B set the clock");
    assert_eq!(
        read_slot_state(d.path()).utc_offset_min,
        -300,
        "B saved the offset"
    );
}

#[test]
fn the_first_boot_clock_still_has_no_way_back() {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    let (mut a, _) = app_booting_with_clock(d.path());
    press(&mut a, Btn::B);
    a.apply(Action::QuickMenu);
    assert!(
        matches!(a.phase(), Phase::SetClock { .. }),
        "left the first boot clock: {:?}",
        a.phase()
    );
}

fn fake_faces(a: &mut App) {
    let id = TexId::from_raw;
    a.set_quick_menu_faces(QuickMenuFaces {
        labels: (0..QuickRow::ALL.len())
            .map(|i| [(id(100 + i), 200, 40), (id(130 + i), 200, 40)])
            .collect(),
        pointer: (id(700), 32, 48),
        values: (0..QuickValue::ALL.len())
            .map(|i| [(id(200 + i), 60, 40), (id(210 + i), 60, 40)])
            .collect(),
        carets: [(id(300), 10, 40), (id(301), 10, 40)],
        legend: [
            (id(400), 70),
            (id(401), 110),
            (id(402), 80),
            (id(403), 90),
            (id(404), 90),
            (id(405), 90),
            (id(406), 90),
            (id(407), 90),
            (id(408), 90),
            (id(409), 110),
            (id(410), 90),
        ],
        wifi: (id(950), 24, 24),
        lock: (id(951), 24, 24),
        switches: [(id(600), 52, 30), (id(601), 52, 30)],
        help: vec![None; QuickRow::ALL.len()],
        more: [(id(800), 20, 20), (id(801), 20, 20)],
        book: Vec::new(),
        tabs: (0..5).map(|i| (id(900 + i), 80, 30)).collect(),
    });
    a.set_quick_clock_faces((id(500), 150, 40), (id(501), 150, 40));
}

fn label(row: QuickRow, lit: bool) -> usize {
    if lit {
        130 + row.index()
    } else {
        100 + row.index()
    }
}

fn value(v: QuickValue, lit: bool) -> usize {
    if lit {
        210 + v.index()
    } else {
        200 + v.index()
    }
}

fn frame(a: &App) -> Vec<Draw> {
    let mut out = Vec::new();
    a.draw(&mut out);
    out
}

fn placed(out: &[Draw], id: usize) -> Option<[f32; 4]> {
    out.iter().find_map(|d| match *d {
        Draw::Tex {
            x, y, w, h, tex, ..
        } if tex == TexId::from_raw(id) => Some([x, y, w, h]),
        _ => None,
    })
}

fn drawn(out: &[Draw], id: usize) -> bool {
    placed(out, id).is_some()
}

fn on_own_wallpaper(tint: slot_store::WallpaperTint) -> (TempDir, App) {
    let (d, _, _) = on_carousel_with(SlotState {
        wallpaper: WallpaperPick::File("bright.png".into()),
        wallpaper_tint: tint,
        ..SlotState::default()
    });
    let dir = d.path().join("Wallpapers");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("bright.png"), b"png").unwrap();
    let (mut a, _) = app_booting_at(d.path(), CLOCK_IS_SET);
    a.set_ground(TexId::from_raw(800));
    a.set_wallpaper(TexId::from_raw(802));
    (d, a)
}

fn black_washes(draws: &[Draw]) -> Vec<f32> {
    draws
        .iter()
        .filter_map(|d| match d {
            Draw::Rect { x, y, w, h, colour }
                if *x == 0.0
                    && *y == 0.0
                    && *w == OUT_W as f32
                    && *h == slot_ui::OUT_H as f32
                    && colour[..3] == [0.0; 3] =>
            {
                Some(colour[3])
            }
            _ => None,
        })
        .collect()
}

#[test]
fn a_frame_file_that_is_gone_reads_back_as_none() {
    let (_d, a, _) = on_carousel_with(SlotState {
        bezel_gb: BezelPick::File("gone.png".into()),
        ..SlotState::default()
    });
    assert_eq!(a.resolved_bezel(Platform::Gb), BezelPick::None);
}
