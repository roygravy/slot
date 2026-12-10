mod common;

use common::{app_playing_in, tmp_root_with_carts};
use slot::app::{App, Phase};
use slot_input::{Action, Btn};
use slot_store::{Platform, Shader, StateRing};
use slot_ui::QuickRow;
use tempfile::TempDir;

fn playing() -> (TempDir, App) {
    let d = tmp_root_with_carts(&["Emerald", "Fusion"]);
    let a = app_playing_in(d.path(), "Emerald");
    assert!(
        matches!(a.phase(), Phase::Playing { .. }),
        "{:?}",
        a.phase()
    );
    (d, a)
}

fn press(a: &mut App, btn: Btn) {
    a.apply(Action::GbaDown(btn));
    a.apply(Action::GbaUp(btn));
}

fn go_to(a: &mut App, row: QuickRow) {
    a.apply(Action::QuickMenu);
    let path: &[QuickRow] = match row.page() {
        p if p == QuickRow::PLAY => &[],
        p if p == QuickRow::PLAY_SCREEN => &[QuickRow::PlayScreen],
        _ => &[QuickRow::PlayGameplay],
    };
    for step in path.iter().copied().chain([row]) {
        for _ in 0..12 {
            if a.in_game_menu() == Some(step) {
                break;
            }
            press(a, Btn::Down);
        }
        assert_eq!(a.in_game_menu(), Some(step), "never reached {step:?}");
        if step != row {
            press(a, Btn::A);
        }
    }
}

#[test]
fn b_closes_it_back_into_the_game() {
    for close in [Btn::B] {
        let (_d, mut a) = playing();
        a.apply(Action::QuickMenu);
        press(&mut a, close);
        assert_eq!(a.in_game_menu(), None, "{close:?}");
        assert!(matches!(a.phase(), Phase::Playing { .. }));
    }
}

#[test]
fn a_tap_of_menu_closes_it_from_any_page() {
    let (_d, mut a) = playing();
    go_to(&mut a, QuickRow::Rumble);
    a.apply(Action::QuickMenu);
    assert_eq!(a.in_game_menu(), None);
    assert!(matches!(a.phase(), Phase::Playing { .. }));
}

#[test]
fn b_climbs_the_in_game_pages_and_never_the_shelf_ones() {
    let (_d, mut a) = playing();
    go_to(&mut a, QuickRow::Rumble);
    press(&mut a, Btn::B);
    assert_eq!(a.in_game_menu(), Some(QuickRow::PlayGameplay));
    press(&mut a, Btn::B);
    press(&mut a, Btn::B);
    assert_eq!(a.in_game_menu(), None);
    assert!(matches!(a.phase(), Phase::Playing { .. }));
}

#[test]
fn states_with_nothing_saved_is_refused_and_the_menu_stays() {
    let (_d, mut a) = playing();
    go_to(&mut a, QuickRow::States);
    press(&mut a, Btn::A);
    assert_eq!(a.in_game_menu(), Some(QuickRow::States));
    assert!(matches!(a.phase(), Phase::Playing { .. }));
}

#[test]
fn states_opens_the_switcher_and_b_comes_back_to_the_menu() {
    let (_d, mut a) = playing();
    a.apply(Action::SaveState);
    go_to(&mut a, QuickRow::States);
    press(&mut a, Btn::A);
    assert!(matches!(a.phase(), Phase::Polaroids { .. }));
    press(&mut a, Btn::B);
    assert!(matches!(a.phase(), Phase::Playing { .. }));
    assert_eq!(a.in_game_menu(), Some(QuickRow::States));
}

#[test]
fn loading_from_states_lands_in_the_game_with_no_menu() {
    let (_d, mut a) = playing();
    a.apply(Action::SaveState);
    go_to(&mut a, QuickRow::States);
    press(&mut a, Btn::A);
    press(&mut a, Btn::A);
    assert!(matches!(a.phase(), Phase::Playing { .. }));
    assert_eq!(a.in_game_menu(), None);
}

#[test]
fn a_double_tap_inside_the_menu_opens_states() {
    let (_d, mut a) = playing();
    a.apply(Action::SaveState);
    a.apply(Action::QuickMenu);
    a.apply(Action::Polaroids);
    assert!(matches!(a.phase(), Phase::Polaroids { .. }));
}

#[test]
fn a_double_tap_in_game_opens_the_switcher_and_b_goes_back_to_the_game() {
    let (_d, mut a) = playing();
    a.apply(Action::SaveState);
    a.apply(Action::QuickMenu);
    a.apply(Action::Polaroids);
    assert!(matches!(a.phase(), Phase::Polaroids { .. }));
    press(&mut a, Btn::B);
    assert!(matches!(a.phase(), Phase::Playing { .. }));
    assert_eq!(a.in_game_menu(), None);
}

#[test]
fn a_refused_double_tap_in_game_leaves_the_game_playing() {
    let (_d, mut a) = playing();
    a.apply(Action::QuickMenu);
    a.apply(Action::Polaroids);
    assert!(matches!(a.phase(), Phase::Playing { .. }));
    assert_eq!(a.in_game_menu(), None);
}

#[test]
fn a_double_tap_inside_the_menu_comes_back_to_the_menu() {
    let (_d, mut a) = playing();
    a.apply(Action::SaveState);
    go_to(&mut a, QuickRow::PlayScreen);
    a.apply(Action::QuickMenu);
    a.apply(Action::Polaroids);
    assert!(matches!(a.phase(), Phase::Polaroids { .. }));
    press(&mut a, Btn::B);
    assert_eq!(a.in_game_menu(), Some(QuickRow::States));
}

#[test]
fn dozing_in_states_wakes_back_to_the_menu_and_forgets_it_after() {
    let (_d, mut a) = playing();
    a.apply(Action::SaveState);
    go_to(&mut a, QuickRow::States);
    press(&mut a, Btn::A);
    assert!(matches!(a.phase(), Phase::Polaroids { .. }));
    a.apply(Action::PowerTap);
    assert!(matches!(a.phase(), Phase::Doze { .. }));
    a.apply(Action::PowerTap);
    assert!(matches!(a.phase(), Phase::Playing { .. }));
    assert_eq!(a.in_game_menu(), Some(QuickRow::States));
    press(&mut a, Btn::B);
    for _ in 0..30 {
        a.update(1.0 / 60.0);
    }
    a.apply(Action::QuickMenu);
    a.apply(Action::Polaroids);
    press(&mut a, Btn::B);
    assert!(matches!(a.phase(), Phase::Playing { .. }));
    assert_eq!(a.in_game_menu(), None);
}

#[test]
fn exit_game_ejects_like_holding_menu() {
    let (_d, mut a) = playing();
    go_to(&mut a, QuickRow::ExitGame);
    press(&mut a, Btn::A);
    assert!(matches!(a.phase(), Phase::Ejecting { .. }));
    assert_eq!(a.in_game_menu(), None);
}

#[test]
fn holding_menu_with_the_menu_open_ejects_and_drops_it() {
    let (_d, mut a) = playing();
    a.apply(Action::QuickMenu);
    a.apply(Action::Eject);
    assert!(matches!(a.phase(), Phase::Ejecting { .. }));
    assert_eq!(a.in_game_menu(), None);
}

#[test]
fn the_shelf_menu_still_opens_from_the_shelf() {
    let (_d, mut a) = playing();
    a.apply(Action::Eject);
    for _ in 0..240 {
        a.update(1.0 / 60.0);
    }
    assert!(matches!(a.phase(), Phase::Shelf), "{:?}", a.phase());
    a.apply(Action::QuickMenu);
    assert_eq!(a.quick_menu(), Some(QuickRow::MAIN[0]));
    assert_eq!(a.in_game_menu(), None);
}

#[test]
fn exit_game_is_offered_with_two_carts() {
    let (_d, a) = playing();
    assert!(!a.in_game_hidden().contains(&QuickRow::ExitGame));
}

#[test]
fn select_b_switches_only_the_chosen_effects_off_and_back_on() {
    let (_d, mut a) = playing();
    let value = |a: &App, row| a.quick_value(row).and_then(slot_ui::QuickValue::switch);
    go_to(&mut a, QuickRow::PixelTransparency);
    press(&mut a, Btn::Right);
    assert_eq!(value(&a, QuickRow::PixelTransparency), Some(false));
    a.apply(Action::QuickMenu);
    assert!(a.in_game_menu().is_none());
    a.apply(Action::ShaderPrev);
    for row in [
        QuickRow::Shader,
        QuickRow::PixelTransparency,
        QuickRow::LcdGhosting,
    ] {
        assert_eq!(value(&a, row), Some(false), "{row:?} stayed on");
    }
    a.apply(Action::ShaderPrev);
    assert_eq!(value(&a, QuickRow::Shader), Some(true));
    assert_eq!(value(&a, QuickRow::LcdGhosting), Some(true));
    assert_eq!(
        value(&a, QuickRow::PixelTransparency),
        Some(false),
        "an effect switched off by hand came back"
    );
}

#[test]
fn select_b_with_every_effect_off_brings_the_standard_look() {
    let (_d, mut a) = playing();
    let value = |a: &App, row| a.quick_value(row).and_then(slot_ui::QuickValue::switch);
    for row in [
        QuickRow::Shader,
        QuickRow::PixelTransparency,
        QuickRow::LcdGhosting,
    ] {
        go_to(&mut a, row);
        press(&mut a, Btn::Right);
        a.apply(Action::QuickMenu);
        assert_eq!(value(&a, row), Some(false));
    }
    a.apply(Action::ShaderPrev);
    assert_eq!(value(&a, QuickRow::Shader), Some(true));
    assert_eq!(value(&a, QuickRow::PixelTransparency), Some(false));
    assert_eq!(value(&a, QuickRow::LcdGhosting), Some(false));
}

#[test]
fn a_flips_a_switch_in_game_like_left_and_right() {
    let (_d, mut a) = playing();
    let value = |a: &App, row| a.quick_value(row).and_then(slot_ui::QuickValue::switch);
    go_to(&mut a, QuickRow::LcdGhosting);
    let before = value(&a, QuickRow::LcdGhosting).expect("a switch");
    press(&mut a, Btn::A);
    assert_eq!(value(&a, QuickRow::LcdGhosting), Some(!before));
    assert_eq!(a.in_game_menu(), Some(QuickRow::LcdGhosting), "the menu stays on the row");
    press(&mut a, Btn::A);
    assert_eq!(value(&a, QuickRow::LcdGhosting), Some(before));
}
