use slot_power::{Battery, Charge};
use slot_store::{Cart, Platform};
use slot_ui::{
    draw_footer, footer_ink, label_colour, rest_y, Canvas, Draw, GbShell, Mould, Printed, Shelf, TexId,
    CART_H, CART_W, GB_CART_H, GB_CART_W, LABEL_W, LABEL_X, LABEL_Y, OUT_W,
};

fn shelf_with(n: usize) -> Shelf {
    Shelf::new(
        (0..n)
            .map(|i| Cart {
                platform: Platform::Gba,
                stem: format!("Game {i}"),
                rom: format!("Games/GBA/Game {i}.gba").into(),
                label: None,
                code: String::new(),
                shell: None,
                marker: None,
                title: format!("GAME {i}"),
            })
            .collect(),
    )
}

fn placed(s: &Shelf) -> Vec<(f32, f32)> {
    let mut out = Vec::new();
    s.draw_row(Canvas::FRAMED, None, 0.0, 0.0, 1.0, &mut out);
    out.iter()
        .map(|d| match *d {
            Draw::Rect { x, w, .. } => (x, w),
            Draw::Tex { x, w, .. } => (x, w),
            Draw::Part { x, w, .. } => (x, w),
            Draw::Turned { x, w, .. }
            | Draw::Tint { x, w, .. }
            | Draw::Shade { x, w, .. }
            | Draw::Dim { x, w, .. }
            | Draw::Mul { x, w, .. }
            | Draw::Light { x, w, .. } => (x, w),
            Draw::Game | Draw::Shot { .. } | Draw::Tilt { .. } | Draw::Blur { .. } | Draw::Slice { .. } => (0.0, OUT_W as f32),
        })
        .collect()
}

fn xw(d: &Draw) -> (f32, f32) {
    match *d {
        Draw::Rect { x, w, .. }
        | Draw::Tex { x, w, .. }
        | Draw::Part { x, w, .. }
        | Draw::Turned { x, w, .. }
        | Draw::Tint { x, w, .. }
        | Draw::Shade { x, w, .. }
        | Draw::Dim { x, w, .. }
        | Draw::Mul { x, w, .. }
        | Draw::Light { x, w, .. } => (x, w),
        Draw::Game | Draw::Shot { .. } | Draw::Tilt { .. } | Draw::Blur { .. } | Draw::Slice { .. } => (0.0, OUT_W as f32),
    }
}

fn settle(s: &mut Shelf) {
    for _ in 0..600 {
        s.update(1.0 / 60.0);
    }
}

fn drawn_cart_indices(out: &[Draw]) -> Vec<usize> {
    let keys: Vec<[u8; 3]> = (0..16)
        .map(|i| label_colour(&format!("Game {i}")))
        .collect();
    out.iter()
        .map(|d| {
            let Draw::Rect { colour, .. } = d else {
                panic!("a cart with no face should draw as a rect");
            };
            let rgb = [0, 1, 2].map(|c| (colour[c] * 255.0).round() as u8);
            keys.iter()
                .position(|k| *k == rgb)
                .unwrap_or_else(|| panic!("quad {rgb:?} belongs to no cart"))
        })
        .collect()
}

#[test]
fn the_shelf_wraps_at_both_ends() {
    let mut s = shelf_with(4);
    s.left();
    assert_eq!(
        s.index, 3,
        "going left from the first cart should reach the last"
    );
    s.right();
    assert_eq!(
        s.index, 0,
        "going right from the last cart should reach the first"
    );
}

#[test]
fn wrapping_animates_one_step_not_the_long_way_back() {
    let mut s = shelf_with(8);
    for _ in 0..7 {
        s.right();
    }
    settle(&mut s);
    let before = s.scroll;
    s.right();
    let travel = (s.scroll_target() - before).abs();
    assert!(
        travel < 1.5,
        "the spring is travelling {travel} slots to move one"
    );
}

#[test]
fn a_settled_wrap_still_lands_on_the_selected_cart() {
    let mut s = shelf_with(5);
    s.left();
    settle(&mut s);
    assert_eq!(s.index, 4);
    assert!(
        (s.scroll.rem_euclid(5.0) - 4.0).abs() < 0.01,
        "scroll {} did not settle",
        s.scroll
    );
}

#[test]
fn the_neighbour_of_the_last_cart_is_the_first() {
    let s = shelf_with(4);
    assert_eq!(
        s.cart_at_offset(-1),
        Some(3),
        "left of the first is the last"
    );
    assert_eq!(s.cart_at_offset(1), Some(1));
}

#[test]
fn no_cart_is_drawn_twice_in_a_settled_row_of_three_or_more() {
    for n in [3usize, 4, 7] {
        let s = shelf_with(n);
        let mut out = Vec::new();
        s.draw_row(Canvas::FRAMED, None, 0.0, 0.0, 1.0, &mut out);
        let drawn = drawn_cart_indices(&out);
        let mut uniq = drawn.clone();
        uniq.sort();
        uniq.dedup();
        assert_eq!(drawn.len(), uniq.len(), "{n} carts: one is on screen twice");
    }
}

#[test]
fn a_press_slides_the_row_rather_than_redrawing_it() {
    let occupied = |s: &Shelf| {
        let mut out = Vec::new();
        s.draw_row(Canvas::FRAMED, None, 0.0, 0.0, 1.0, &mut out);
        let which = drawn_cart_indices(&out);
        let mut row: Vec<(i64, usize)> = out
            .iter()
            .zip(which)
            .map(|(d, i)| {
                let (x, w) = xw(d);
                (
                    ((x + w / 2.0 - OUT_W as f32 / 2.0) / 240.0 * 1000.0).round() as i64,
                    i,
                )
            })
            .collect();
        row.sort();
        row
    };
    for n in [2usize, 3, 4, 5, 10] {
        for (name, press) in [
            ("right", Shelf::right as fn(&mut Shelf)),
            ("left", Shelf::left as fn(&mut Shelf)),
        ] {
            let mut s = shelf_with(n);
            settle(&mut s);
            let before = occupied(&s);
            press(&mut s);
            assert_eq!(
                occupied(&s),
                before,
                "{n} carts: the {name} press redrew the row instead of moving it"
            );
        }
    }
}

#[test]
fn a_row_travels_the_way_it_was_pressed() {
    for n in [2usize, 3, 4, 5, 10] {
        for (name, press, way) in [
            ("right", Shelf::right as fn(&mut Shelf), 1.0f32),
            ("left", Shelf::left as fn(&mut Shelf), -1.0),
        ] {
            let mut s = shelf_with(n);
            s.select(if way > 0.0 { n - 1 } else { 0 });
            settle(&mut s);
            let mut aim = s.scroll_target();
            for tap in 0..2 * n {
                press(&mut s);
                let sent = s.scroll_target();
                assert!(
                    (sent - aim - way).abs() < 0.01,
                    "{n} carts, tap {tap} {name}: the row was sent {} from {aim}, not one slot \
                     {name}",
                    sent - aim
                );
                assert_eq!(
                    (sent - s.scroll).signum(),
                    way,
                    "{n} carts, tap {tap} {name}: the row is travelling the other way"
                );
                aim = sent;
                for _ in 0..4 {
                    s.update(1.0 / 60.0);
                }
                assert_eq!(
                    s.scroll_target(),
                    sent,
                    "{n} carts, tap {tap} {name}: the row changed its mind in mid flight"
                );
            }
        }
    }
}

#[test]
fn a_held_scroll_never_travels_against_the_button() {
    for n in [2usize, 3, 4, 5, 10] {
        for (name, hold, way) in [
            ("right", Shelf::hold_right as fn(&mut Shelf, u64), 1.0f32),
            ("left", Shelf::hold_left as fn(&mut Shelf, u64), -1.0),
        ] {
            let mut s = shelf_with(n);
            s.select(if way > 0.0 { n - 1 } else { 0 });
            hold(&mut s, 0);
            let mut was = s.scroll;
            for f in 1..120u64 {
                s.tick(f * 1000 / 60);
                s.update(1.0 / 60.0);
                // The row rides a spring (playful shelf): it may give back a hair as it lands
                // on a cart, never a visible step against the button.
                assert!(
                    (s.scroll - was) * way >= -0.005,
                    "{n} carts, held {name}: the row travelled {} at frame {f}",
                    s.scroll - was
                );
                was = s.scroll;
            }
            let gone = (s.scroll - (if way > 0.0 { n - 1 } else { 0 }) as f32) * way;
            assert!(
                gone > 14.0,
                "{n} carts, held {name}: two seconds of holding moved the row {gone} pitches"
            );
        }
    }
}

#[test]
fn the_shelf_says_where_its_selected_cart_stands() {
    for n in [1usize, 2, 3, 5] {
        for frames in [0usize, 1, 2, 3, 5, 8, 13, 400] {
            let mut s = shelf_with(n);
            settle(&mut s);
            s.right();
            for _ in 0..frames {
                s.update(1.0 / 60.0);
            }
            let stem = s.carts[s.index].stem.clone();
            let mut whole = Vec::new();
            s.draw_row(Canvas::FRAMED, None, 0.0, 0.0, 1.0, &mut whole);
            let mut without = Vec::new();
            s.draw_row(Canvas::FRAMED, Some(&stem), 0.0, 0.0, 1.0, &mut without);
            let dropped: Vec<(f32, f32)> = whole
                .iter()
                .map(xw)
                .filter(|q| !without.iter().map(xw).any(|k| k == *q))
                .collect();
            if n != 2 || frames == 400 {
                assert_eq!(
                    dropped.len(),
                    1,
                    "{n} carts, {frames} frames in: the row drew {} images of its selection",
                    dropped.len()
                );
            }
            let (said_x, scale) = s.selected_at(Canvas::FRAMED);
            let said = (said_x, CART_W as f32 * scale);
            assert!(
                dropped
                    .iter()
                    .any(|(x, w)| (x - said.0).abs() < 0.01 && (w - said.1).abs() < 0.01),
                "{n} carts, {frames} frames in: the shelf says its selection is at {said:?} and \
                 the row drew it at {dropped:?}"
            );
        }
    }
}

#[test]
fn a_row_of_three_or_more_is_centred_on_its_selection() {
    for n in [3usize, 4, 7] {
        let mut s = shelf_with(n);
        s.right();
        settle(&mut s);
        let (x, w) = placed(&s)
            .into_iter()
            .fold((0.0, 0.0), |a, b| if b.1 > a.1 { b } else { a });
        let centre = x + w / 2.0;
        assert!(
            (centre - OUT_W as f32 / 2.0).abs() < 0.5,
            "{n} carts: the selected cart sits at {centre}"
        );
    }
}

#[test]
fn shelf_scroll_settles_on_the_selected_index() {
    let mut s = shelf_with(5);
    s.right();
    s.right();
    for _ in 0..600 {
        s.update(1.0 / 60.0);
    }
    assert!(
        (s.scroll - 2.0).abs() < 0.01,
        "scroll {} did not settle",
        s.scroll
    );
}

#[test]
fn scroll_springs_only_a_little_past_the_cart_it_lands_on() {
    // The playful shelf slides on an underdamped spring: a small swing past the cart and
    // back, never as far as the next one.
    let mut s = shelf_with(5);
    s.right();
    for _ in 0..600 {
        s.update(1.0 / 60.0);
        assert!(s.scroll <= 1.0 + 0.05, "overshot to {}", s.scroll);
    }
    assert!((s.scroll - 1.0).abs() < 1e-3, "did not settle: {}", s.scroll);
}

#[test]
fn an_empty_shelf_is_inert() {
    let mut s = shelf_with(0);
    s.right();
    s.left();
    assert_eq!(s.index, 0);
    s.update(1.0 / 60.0);
    assert!(placed(&s).is_empty());
}

#[test]
fn holding_a_direction_repeats_after_a_delay() {
    let mut s = shelf_with(6);
    s.hold_right(0);
    assert_eq!(s.index, 1, "the first press did not move");
    s.tick(399);
    assert_eq!(s.index, 1, "it repeated before the delay");
    s.tick(400);
    assert_eq!(s.index, 2, "it never repeated");
    s.tick(510);
    assert_eq!(s.index, 3);
    s.release_right();
    s.tick(2_000);
    assert_eq!(s.index, 3, "it kept repeating after release");
}

#[test]
fn a_held_direction_winds_down_to_a_floor() {
    let mut s = shelf_with(40);
    s.hold_right(0);
    assert_eq!(s.index, 1, "the first press did not move");

    let mut at = 400;
    for (rate, want) in [(110, 2), (85, 3), (65, 4), (50, 5)] {
        s.tick(at - 1);
        assert_eq!(s.index, want - 1, "it repeated early on its way to {want}");
        s.tick(at);
        assert_eq!(s.index, want, "it never repeated into {want}");
        at += rate;
    }

    for want in 6..=9 {
        s.tick(at - 1);
        assert_eq!(s.index, want - 1, "the floor gave way before {want}");
        s.tick(at);
        assert_eq!(s.index, want, "the floor stopped repeating at {want}");
        at += 50;
    }
}

#[test]
fn a_new_press_starts_the_repeat_over_at_the_slow_rate() {
    let mut s = shelf_with(40);
    s.hold_right(0);
    let mut at = 400;
    for rate in [110, 85, 65] {
        s.tick(at);
        at += rate;
    }
    assert_eq!(s.index, 4, "the hold did not wind down as expected");

    s.release_right();
    s.hold_right(at);
    assert_eq!(s.index, 5, "the fresh press did not move");
    s.tick(at + 400 - 1);
    assert_eq!(s.index, 5, "the fresh press repeated before the full delay");
    s.tick(at + 400);
    assert_eq!(s.index, 6, "the fresh press never repeated");
    s.tick(at + 400 + 110 - 1);
    assert_eq!(s.index, 6, "the fresh press kept the old hold's fast rate");
}

#[test]
fn the_other_direction_letting_go_does_not_stop_the_repeat() {
    let mut s = shelf_with(6);
    s.hold_right(0);
    s.release_left();
    s.tick(400);
    assert_eq!(s.index, 2, "releasing left stopped a held right");
}

#[test]
fn the_gauge_starts_at_the_case_margin() {
    let mut out = Vec::new();
    draw_footer(
        Canvas::FRAMED,
        Some(Battery {
            percent: 68,
            charge: Charge::Charging,
        }),
        Printed { face: None, w: 30 },
        Some(TexId::from_raw(1)),
        Printed { face: None, w: 40 },
        None,
        [255, 255, 255],
        &mut out,
    );
    let leftmost = out
        .iter()
        .map(|d| match *d {
            Draw::Rect { x, .. } | Draw::Tex { x, .. } => x,
            _ => f32::MAX,
        })
        .fold(f32::MAX, f32::min);
    assert_eq!(leftmost, 24.0, "the case margin is the case margin");
}

#[test]
fn the_footer_does_not_move_the_gauge_when_the_charge_state_changes() {
    let mut idle = Vec::new();
    draw_footer(
        Canvas::FRAMED,
        Some(Battery {
            percent: 68,
            charge: Charge::Discharging,
        }),
        Printed { face: None, w: 30 },
        None,
        Printed { face: None, w: 40 },
        None,
        [255, 255, 255],
        &mut idle,
    );
    let mut charging = Vec::new();
    draw_footer(
        Canvas::FRAMED,
        Some(Battery {
            percent: 68,
            charge: Charge::Charging,
        }),
        Printed { face: None, w: 30 },
        Some(TexId::from_raw(2)),
        Printed { face: None, w: 40 },
        None,
        [255, 255, 255],
        &mut charging,
    );
    for d in &idle {
        assert!(
            charging.contains(d),
            "{d:?} moved or vanished when charging started"
        );
    }
}

#[test]
fn a_band_with_no_gauge_still_draws_its_clock() {
    let mut out = Vec::new();
    draw_footer(
        Canvas::FRAMED,
        None,
        Printed::default(),
        None,
        Printed { face: None, w: 40 },
        None,
        [255, 255, 255],
        &mut out,
    );
    assert_eq!(out.len(), 1);
}

#[test]
fn a_refusal_moves_the_carts_and_leaves_the_device_where_it_is() {
    let s = shelf_with(3);
    let (mut still, mut shaken) = (Vec::new(), Vec::new());
    s.draw(Canvas::FRAMED, 0.0, None, &mut still);
    s.draw(Canvas::FRAMED, 9.0, None, &mut shaken);
    assert_eq!(still.len(), shaken.len(), "the shake changed the row");
    let mut row = Vec::new();
    s.draw_row(Canvas::FRAMED, None, 0.0, 0.0, 1.0, &mut row);
    let carts = row.len();
    assert!(
        carts > 0 && carts < still.len(),
        "{carts} of {}",
        still.len()
    );
    for (i, (a, b)) in still.iter().zip(&shaken).enumerate() {
        let ((ax, _), (bx, _)) = (xw(a), xw(b));
        if i < carts {
            assert!((bx - ax - 9.0).abs() < 0.01, "a cart stood still");
        } else {
            assert_eq!(ax, bx, "the device moved with the carts");
        }
    }
}

#[test]
fn carts_past_the_edges_of_the_row_are_not_drawn() {
    let mut s = shelf_with(30);
    for _ in 0..8 {
        s.right();
    }
    settle(&mut s);
    let n = placed(&s).len();
    assert!(n > 1, "only {n} carts drawn, the neighbours should peek in");
    assert!(n <= 5, "{n} carts drawn into a 640 px row");
}

#[test]
fn the_neighbours_peek_in_from_both_edges() {
    let s = shelf_with(5);
    let mut out = Vec::new();
    s.draw(Canvas::FRAMED, 0.0, None, &mut out);
    let mut spans = cart_spans(&out);
    spans.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    assert_eq!(spans.len(), 3, "expected three carts, got {}", spans.len());
    let (left, mid, right) = (spans[0], spans[1], spans[2]);
    assert!(
        mid.0 >= 0.0 && mid.1 <= OUT_W as f32,
        "the selected cart runs off screen at {mid:?}"
    );
    assert!(
        left.0 < 0.0 && left.1 > 20.0,
        "the left neighbour is not peeking in: {left:?}"
    );
    assert!(
        right.1 > OUT_W as f32 && right.0 < OUT_W as f32 - 20.0,
        "the right neighbour is not peeking in: {right:?}"
    );
}

fn cart_spans(out: &[Draw]) -> Vec<(f32, f32)> {
    out.iter()
        .filter_map(|d| match *d {
            Draw::Rect { x, w, h, .. }
            | Draw::Tex { x, w, h, .. }
            | Draw::Part { x, w, h, .. }
            | Draw::Turned { x, w, h, .. }
            | Draw::Tint { x, w, h, .. }
            | Draw::Shade { x, w, h, .. }
            | Draw::Dim { x, w, h, .. }
            | Draw::Mul { x, w, h, .. }
            | Draw::Light { x, w, h, .. } => (h > 60.0).then_some((x, x + w)),
            Draw::Game | Draw::Shot { .. } | Draw::Tilt { .. } | Draw::Blur { .. } | Draw::Slice { .. } => None,
        })
        .filter(|(x0, x1)| *x1 > 0.0 && *x0 < OUT_W as f32)
        .collect()
}

#[test]
fn the_row_parts_for_the_cart_going_in() {
    let s = shelf_with(5);
    let at = |recede: f32| {
        let mut out = Vec::new();
        s.draw_row(Canvas::FRAMED, Some("Game 0"), 0.0, recede, 1.0, &mut out);
        out
    };
    let start = at(0.0);
    // A 640 px canvas is narrower than the old 720 px one, so the side carts reach
    // the edge sooner. Stay early in the parting, before they leave the screen.
    let part = at(0.25);
    assert_eq!(start.len(), part.len(), "a cart left the row early");

    let centre = OUT_W as f32 / 2.0;
    for (a, b) in start.iter().zip(&part) {
        let (ax, aw) = xw(a);
        let (bx, _) = xw(b);
        let side = (ax + aw / 2.0) - centre;
        assert!(
            (bx - ax).signum() == side.signum(),
            "a cart at {ax} moved to {bx}, which is towards the slot, not away from it"
        );
        assert!((bx - ax).abs() > 1.0, "the cart at {ax} did not move");
    }
    assert!(
        at(1.0).is_empty(),
        "the row is still on screen with the cart seated"
    );
}

#[test]
fn a_cart_off_centre_stays_opaque() {
    let mut s = shelf_with(3);
    let side = TexId::from_raw(11);
    s.set_faces(vec![TexId::from_raw(10), side, TexId::from_raw(12)]);
    let mut out = Vec::new();
    s.draw_row(Canvas::FRAMED, Some("Game 0"), 0.0, 0.0, 1.0, &mut out);
    let alpha = out
        .iter()
        .find_map(|d| match *d {
            Draw::Tex { tex, alpha, .. } if tex == side => Some(alpha),
            _ => None,
        })
        .expect("the side cart is not drawn");
    assert_eq!(alpha, 1.0, "an off-centre cart faded to {alpha}");
}

fn gb_shelf_with(n: usize) -> Shelf {
    Shelf::new(
        (0..n)
            .map(|i| Cart {
                platform: Platform::Gb,
                stem: format!("Pak {i}"),
                rom: format!("Games/GB/Pak {i}.gb").into(),
                label: None,
                code: String::new(),
                shell: None,
                marker: None,
                title: format!("PAK {i}"),
            })
            .collect(),
    )
}

#[test]
fn a_clear_cart_draws_its_interior_then_the_board_then_the_plastic() {
    let mut s = Shelf::new(vec![Cart {
        platform: Platform::Gba,
        stem: "Game".into(),
        rom: "Games/GBA/Game.gba".into(),
        label: None,
        code: "BPEE".into(),
        shell: None,
        marker: None,
        title: "GAME".into(),
    }]);
    settle(&mut s);
    let (interior, board, face) = (
        TexId::from_raw(81),
        TexId::from_raw(80),
        TexId::from_raw(20),
    );
    s.set_faces(vec![face]);
    s.set_backing(Mould::Gba, board);
    s.set_interior(0, interior);
    let mut out = Vec::new();
    s.draw_row(Canvas::FRAMED, None, 0.0, 0.0, 1.0, &mut out);
    let at = |t: TexId| {
        out.iter()
            .position(|d| matches!(*d, Draw::Tex { tex, .. } | Draw::Turned { tex, .. } if tex == t))
            .expect("layer drawn")
    };
    assert!(at(interior) < at(board) && at(board) < at(face));
    let size = |t: TexId| {
        out.iter().find_map(|d| match *d {
            Draw::Tex { w, h, tex, .. } if tex == t => Some((w, h)),
            _ => None,
        })
    };
    assert_eq!(
        size(interior),
        size(face),
        "the back shell is not the cart's size"
    );
    assert_eq!(size(board), size(face), "the board is not the cart's size");
    assert_eq!(s.take_interior(0), Some(interior));
}

#[test]
fn a_clear_pak_draws_its_interior_then_the_board_then_the_plastic() {
    use slot_store::{Outline, ShellChoice, ShellFinish};
    let mut s = Shelf::new(vec![Cart {
        platform: Platform::Gb,
        stem: "Pak".into(),
        rom: "Games/GB/Pak.gb".into(),
        label: None,
        code: String::new(),
        shell: Some(ShellChoice {
            outline: Outline::Notched,
            colour: [0xff; 3],
            finish: ShellFinish::Clear,
        }),
        marker: None,
        title: "PAK".into(),
    }]);
    settle(&mut s);
    let (interior, board, face) = (
        TexId::from_raw(81),
        TexId::from_raw(80),
        TexId::from_raw(20),
    );
    s.set_faces(vec![face]);
    s.set_backing(Mould::Notched, board);
    s.set_interior(0, interior);
    let mut out = Vec::new();
    s.draw_row(Canvas::FRAMED, None, 0.0, 0.0, 1.0, &mut out);
    let at = |t: TexId| {
        out.iter()
            .position(|d| matches!(*d, Draw::Tex { tex, .. } | Draw::Turned { tex, .. } if tex == t))
            .expect("layer drawn")
    };
    assert!(at(interior) < at(board) && at(board) < at(face));
}

#[test]
fn only_a_clear_cart_has_anything_behind_its_plastic() {
    let cart = |stem: &str, code: &str| Cart {
        platform: Platform::Gba,
        stem: stem.into(),
        rom: format!("Games/GBA/{stem}.gba").into(),
        label: None,
        code: code.into(),
        shell: None,
        marker: None,
        title: stem.to_uppercase(),
    };
    let (interior, board) = (TexId::from_raw(81), TexId::from_raw(80));
    for (code, clear) in [("BPEE", true), ("BPRE", false)] {
        let mut s = Shelf::new(vec![cart("Game", code)]);
        s.set_faces(vec![TexId::from_raw(20)]);
        s.set_backing(Mould::Gba, board);
        s.set_interior(0, interior);
        let want = if clear {
            [Some(interior), Some(board)]
        } else {
            [None, None]
        };
        assert_eq!(s.behind("Game"), want, "{code}");
    }
    let s = Shelf::new(vec![cart("Game", "BPEE")]);
    assert_eq!(s.behind("Nothing"), [None, None]);
}

fn mixed_shelf(platforms: &[Platform]) -> Shelf {
    let mut s = Shelf::new(
        platforms
            .iter()
            .enumerate()
            .map(|(i, p)| Cart {
                platform: *p,
                stem: format!("Mixed {i}"),
                rom: match p {
                    Platform::Gba => format!("Games/GBA/Mixed {i}.gba"),
                    _ => format!("Games/GB/Mixed {i}.gb"),
                }
                .into(),
                label: None,
                code: String::new(),
                shell: None,
                marker: None,
                title: format!("MIXED {i}"),
            })
            .collect(),
    );
    s.set_faces(
        (0..platforms.len())
            .map(|i| TexId::from_raw(60 + i))
            .collect(),
    );
    s
}

fn face_spans(s: &Shelf, n: usize) -> Vec<Option<(f32, f32)>> {
    let mut out = Vec::new();
    s.draw_row(Canvas::FRAMED, None, 0.0, 0.0, 1.0, &mut out);
    (0..n)
        .map(|i| {
            out.iter().find_map(|d| match *d {
                Draw::Tex { x, w, tex, .. } | Draw::Turned { x, w, tex, .. }
                    if tex == TexId::from_raw(60 + i) =>
                {
                    Some((x, x + w))
                }
                _ => None,
            })
        })
        .collect()
}

#[test]
fn a_game_boy_pak_beside_a_gba_cart_sits_the_gap_two_gba_carts_do() {
    let gba = mixed_shelf(&[Platform::Gba, Platform::Gba, Platform::Gba]);
    let mut gba = gba;
    gba.select(1);
    settle(&mut gba);
    let spans = face_spans(&gba, 3);
    let gba_gap = spans[1].unwrap().0 - spans[0].unwrap().1;
    assert!(gba_gap > 10.0, "two GBA carts touch: {gba_gap}");

    let order = [
        Platform::Gb,
        Platform::Gba,
        Platform::Gb,
        Platform::Gba,
        Platform::Gb,
    ];
    for selected in [1, 2] {
        let mut s = mixed_shelf(&order);
        s.select(selected);
        settle(&mut s);
        let spans = face_spans(&s, 5);
        let at = |i: usize| spans[i].expect("a neighbour of the selected cart is not drawn");
        for (a, b) in [(selected - 1, selected), (selected, selected + 1)] {
            let gap = at(b).0 - at(a).1;
            assert!(
                (gap - gba_gap).abs() < 0.5,
                "with cart {selected} selected, carts {a} and {b} sit {gap} apart, two GBA carts {gba_gap}"
            );
        }
    }
}

#[test]
fn a_mixed_row_does_not_jump_when_the_selection_moves() {
    let order = [
        Platform::Gb,
        Platform::Gba,
        Platform::Gb,
        Platform::Gba,
        Platform::Gb,
    ];
    let mut s = mixed_shelf(&order);
    s.select(2);
    settle(&mut s);
    let before = face_spans(&s, 5);
    s.right();
    let after = face_spans(&s, 5);
    for i in 1..=3 {
        let (b, a) = (before[i].unwrap(), after[i].unwrap());
        assert!(
            (b.0 - a.0).abs() < 0.01,
            "cart {i} jumped from {b:?} to {a:?} the moment the selection moved"
        );
    }
}

