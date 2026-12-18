use super::*;

// ---------------------------------------------------------------------------------------------
// The manual moving (Roy 2026-11-16, "maak het levendig"): pages turn in 170 ms, tabs in
// 120 ms, the manual comes up over the game in 180 ms with a little spring and drops low for
// the Screen page, and the selection block glides from row to row.

/// Slower than first tried (Roy 16-nov and 17-nov: too fast to follow). A turn is a whole
/// leaf flipping over its spine, thumb tabs and all.
pub(super) const TURN_MS: f32 = 520.0;
pub(super) const FLAT_TURN_MS: f32 = 700.0;
/// The GB/GBC/GBA/NES reader leaf: the roll in view keeps its 434 ms, the swing behind is cut.
pub(super) const SWING_TURN_MS: f32 = 460.0;
pub(super) const TAB_MS: f32 = 420.0;
pub(super) const PAPER_MS: f32 = 620.0;
/// The roll the leaf turns round, at its widest.
pub(super) const ROLL_R: f32 = 46.0;
/// The manual coming in: its slide, how far right it starts, and its cover opening.
pub(super) const ENTER_MS: f32 = 560.0;
pub(super) const ENTER_X: f32 = 400.0;
/// It comes in at a slant and swings straight, overshooting a touch the other way, a little
/// after the slide (Roy 18-nov: playful, turning in naturally, not stiff).
pub(super) const TILT: f32 = -0.22;
pub(super) const TILT_MS: f32 = 780.0;
/// The closed cover shows a moment before it opens (Roy 20-nov: a little longer).
pub(super) const COVER_AFTER: u64 = 320;
/// Put away: how long it falls, how far it leans left (radians) and drifts left.
pub(super) const CLOSE_MS: f32 = 340.0;
pub(super) const CLOSE_VEIL_MS: f32 = 520.0;
/// Put away for good: it shuts (the page turns back to the cover) while it drops.
pub(super) const CLOSE_SHUT_MS: f32 = 460.0;
pub(super) const SHUT_TURN_MS: f32 = 340.0;
/// The quick turn to an explain page before the drop to a screen of its own.
pub const FAST_TURN_MS: f32 = 240.0;
pub(super) const CLOSE_TILT: f32 = -0.06;
pub(super) const CLOSE_X: f32 = 24.0;
pub(super) const COVER_MS: f32 = 960.0;
/// To and from a screen of its own (Screen settings, Save States, Screen Calibration; Roy
/// 21-nov: the focus pull must show on the manual): one thing after the other. Going: the
/// manual blurs while it drops, then the screen comes sharp. Coming back: the screen goes
/// soft, then the manual rises, soft, and comes sharp.
pub(super) const SLOW_DROP_MS: f32 = 680.0;
/// The screen goes soft first (also the wait before the manual rises).
pub const SLOW_LEAD: u64 = 80;
/// How soft the manual is, at most, while it moves.
pub(super) const SLOW_BLUR: f32 = 0.7;
pub(super) const BAR_MS: f32 = 150.0;
pub(super) const TURN_PX: f32 = 64.0;
pub(super) const TAB_PX: f32 = 32.0;
/// How long the veil over a game fades in before the manual starts to rise.
pub(super) const GAME_VEIL_LEAD: u64 = 160;
/// The veil over a game: black, see-through, the clock and battery on it.
pub const GAME_VEIL: f32 = 0.6;
pub const GAME_VEIL_MS: f32 = 200.0;

pub(super) struct Anim {
    pub(super) seen: Option<u64>,
    /// The frame it was last drawn in (book_frame).
    pub(super) seen_frame: u64,
    pub(super) over_game: bool,
    pub(super) page: usize,
    pub(super) depth: usize,
    pub(super) tab: Option<(usize, usize)>,
    pub(super) turn_at: Option<u64>,
    pub(super) turn_ms: f32,
    pub(super) turn_px: f32,
    pub(super) paper_from: f32,
    pub(super) paper_to: f32,
    pub(super) dim_from: f32,
    pub(super) dim_to: f32,
    pub(super) paper_at: Option<u64>,
    pub(super) bar_from: f32,
    pub(super) bar_to: f32,
    pub(super) bar_at: Option<u64>,
    pub(super) bar_h_from: f32,
    pub(super) bar_h_to: f32,
    pub(super) bar_h_at: Option<u64>,
    pub(super) jump: bool,
    /// The cover is on the leaf being turned: the manual opening as it comes in.
    pub(super) cover: bool,
    /// ...and it is the game's own cover, not the console manual's.
    pub(super) game_cover: bool,
    /// Coming in from the bottom right (until the paper is sent elsewhere).
    pub(super) entering: bool,
    /// Where the manual lies this frame, sideways, as it slides in.
    pub(super) paper_x: f32,
    /// The page as drawn last frame, and the page being turned away (or back over).
    pub(super) last: Vec<Draw>,
    pub(super) leaving: Vec<Draw>,
    /// 0 a spread or page, 1 the narrow cover, 2 the narrow back (SNES reader).
    pub(super) last_kind: u8,
    /// Whether the page drawn last, and the page turned away from, show the staples.
    pub(super) last_staples: bool,
    pub(super) leaving_staples: bool,
    pub(super) leaving_kind: u8,
    /// Put away: it is falling off the screen, and comes in fresh when opened again.
    pub(super) closing: bool,
    /// Coming back from a page of its own (Screen Calibration): up from below, already open.
    pub(super) skip_cover: bool,
    /// Coming back up the way it dropped (no cover): straight up, leaning a touch left.
    pub(super) rising: bool,
    /// It dropped away to a screen of its own, and comes back up the slow way (soft first).
    pub(super) slow_out: bool,
    pub(super) slow_in: bool,
    /// The next page turn is quick (the explain page of a screen of its own, on the way down).
    pub(super) fast_turn: bool,
    /// Where the paper lay (sideways, up) this frame, and as the last page and the page being
    /// turned away were drawn: the page turned away follows the paper if it moves meanwhile.
    pub(super) paper_y: f32,
    pub(super) last_pos: (f32, f32),
    pub(super) leaving_pos: (f32, f32),
}

thread_local! {
    /// The Instructions reader is drawing (v1.3.3): the manual opens shut on its cover and stays
    /// there until the reader turns the page.
    pub(super) static READER: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub fn set_reader(on: bool) {
    READER.with(|r| r.set(on));
}

thread_local! {
    /// The next turn goes forward whatever the page depths say (the last page turns over to the
    /// cover, Roy 21-nov), and the picture on the turning leaf's back (the manual's back).
    pub(super) static FORCE_FORWARD: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    pub(super) static FORCE_BACK: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    pub(super) static WRAP_REV: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    pub(super) static LEAF_BACK: std::cell::Cell<Option<TexId>> = const { std::cell::Cell::new(None) };
}

thread_local! {
    /// The reader's pages lie as spreads (the SNES's upright ones) and do not turn: they cross-fade.
    pub(super) static FLAT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

thread_local! {
    /// The manual as a whole turns round (last spread to the cover).
    pub(super) static FLAT_WRAP: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

thread_local! {
    /// How much narrower the reader's paper is on each side: the PlayStation's square manual
    /// (Roy 28-nov: the Game Boy's, less wide). 0 for every other console.
    pub(super) static INSET: std::cell::Cell<f32> = const { std::cell::Cell::new(0.0) };
}

/// The PlayStation's manual is square: its paper as wide as it is tall.
pub const SQUARE_INSET: f32 = ((PAPER_R - PAPER_L) - (PAPER_B - PAPER_T)) / 2.0;

/// Narrows the reader's paper by `inset` on each side (0: full width).
pub fn set_book_inset(inset: f32) {
    INSET.with(|i| i.set(inset));
}

pub(super) fn book_inset() -> f32 {
    if READER.with(|r| r.get()) { INSET.with(|i| i.get()) } else { 0.0 }
}

thread_local! {
    /// The page being drawn is the SNES manual's cover (1) or back (2), one page wide.
    pub(super) static NARROW: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
}

pub fn set_reader_narrow(kind: u8) {
    NARROW.with(|n| n.set(kind));
}

pub fn set_reader_flat(on: bool, wrap: bool) {
    FLAT.with(|f| f.set(on));
    FLAT_WRAP.with(|f| f.set(on && wrap));
}

pub fn book_force_back() {
    FORCE_BACK.with(|f| f.set(true));
}

/// The wrap between cover and back runs from the cover to the back.
pub fn set_reader_wrap_rev(on: bool) {
    WRAP_REV.with(|f| f.set(on));
}

pub fn book_force_forward() {
    FORCE_FORWARD.with(|f| f.set(true));
}

/// The achievements manual's black back as a texture, for the leaf that turns from its last page.
pub fn ra_back_tex() -> Option<TexId> {
    with_book(|b| book_tail(b, TAIL_RA_BACK).map(|f| f.0))
}

pub fn set_leaf_back(tex: Option<TexId>) {
    LEAF_BACK.with(|b| b.set(tex));
}

thread_local! {
    pub(super) static ANIM: std::cell::RefCell<Anim> = const { std::cell::RefCell::new(Anim {
        seen: None,
        seen_frame: 0,
        over_game: false,
        page: 0,
        depth: 0,
        tab: None,
        turn_at: None,
        turn_ms: TURN_MS,
        turn_px: 0.0,
        paper_from: 0.0,
        paper_to: 0.0,
        dim_from: 0.0,
        dim_to: 0.0,
        paper_at: None,
        bar_from: 0.0,
        bar_to: 0.0,
        bar_at: None,
        bar_h_from: 0.0,
        bar_h_to: 0.0,
        bar_h_at: None,
        jump: true,
        cover: false,
        game_cover: false,
        entering: false,
        paper_x: 0.0,
        last: Vec::new(),
        leaving: Vec::new(),
        last_kind: 0,
        last_staples: true,
        leaving_staples: true,
        leaving_kind: 0,
        closing: false,
        skip_cover: false,
        rising: false,
        slow_out: false,
        slow_in: false,
        fast_turn: false,
        paper_y: 0.0,
        last_pos: (0.0, 0.0),
        leaving_pos: (0.0, 0.0),
    }) };
}

#[derive(Copy, Clone)]
pub(super) struct Motion {
    /// Where the paper's top edge is now.
    pub(super) paper_y: f32,
    /// How far right of its place the manual lies (only while it slides in).
    pub(super) paper_x: f32,
    /// The manual's slant while it swings in (radians, 0 at rest).
    pub(super) tilt: f32,
    /// The game's dimming above the paper.
    pub(super) dim: f32,
    /// The page's words, sliding in and coming up.
    pub(super) turn_x: f32,
    pub(super) turn_alpha: f32,
    pub(super) turning: bool,
}

pub(super) fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// Gentler than `ease_out`: the paper is seen travelling, not only arriving (Roy 16-nov).
pub(super) fn ease_soft(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(2)
}

/// Out with a small overshoot, as a spring settles.
pub(super) fn spring(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let (c1, c3) = (1.1f32, 2.1f32);
    1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
}

/// How deep a row's page lies in the in-game manual (for pages turned in after it).
pub fn book_depth(row: QuickRow) -> usize {
    depth(row)
}

pub(super) fn depth(row: QuickRow) -> usize {
    let mut d = 0;
    let mut r = row;
    while let Some(p) = r.parent_in_game() {
        d += 1;
        r = p;
        if d > 8 {
            break;
        }
    }
    d
}

pub(super) fn since_ms(at: Option<u64>, now: u64) -> f32 {
    at.map_or(f32::INFINITY, |a| now.saturating_sub(a) as f32)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn motion_for(
    page: usize,
    tab: Option<(usize, usize)>,
    deep: usize,
    over_game: bool,
    dim_to: f32,
    paper_top: f32,
    now: u64,
) -> Motion {
    struct Menu {
        over_game: bool,
    }
    let menu = Menu { over_game };
    // The game manual lies under the status bar (Roy 19-nov): the clock and the battery stay
    // in view over the game, so its paper comes down by the bar's height less its own margin.
    let paper_top = if over_game && paper_top < 0.5 { GAME_DROP.max(paper_top) } else { paper_top };
    ANIM.with(|a| {
        let mut a = a.borrow_mut();
        // (a long frame, as after GRAVY Manager fills the shelves afresh, is not a manual
        // opened again: no cover then, Roy 22-nov)
        let keep = (BOOK_KEEP.with(|k| k.take()) && a.seen.is_some_and(|t| now.saturating_sub(t) < 5000) || book_woke() && a.seen.is_some()) && !a.closing;
        let fresh = !keep
            && (a.seen.is_none_or(|t| away(&a, t, now))
                || a.over_game != menu.over_game
                || a.closing);
        a.closing = false;
        let paper_ms = since_ms(a.paper_at, now);
        let paper_now = a.paper_from + (a.paper_to - a.paper_from) * ease_soft(paper_ms / PAPER_MS);
        let dim_now = a.dim_from + (a.dim_to - a.dim_from) * ease_out(paper_ms / PAPER_MS);
        a.jump = false;
        if fresh {
            // Opened: the manual is brought up from below and laid on the screen (Roy 16-nov:
            // the held manual should be felt), over a game as over the shelf.
            a.paper_from = OUT_H as f32;
            a.paper_to = paper_top;
            a.dim_from = 0.0;
            a.dim_to = dim_to;
            // Over a game the dark veil with the clock fades in first, then the manual comes
            // up (Roy 16-nov).
            // Back from a screen of its own: that goes soft first, then the manual rises.
            a.slow_in = a.slow_out;
            a.slow_out = false;
            let start = now
                + if a.slow_in {
                    SLOW_LEAD
                } else if menu.over_game {
                    GAME_VEIL_LEAD
                } else {
                    0
                };
            a.paper_at = Some(start);
            // Roy 18-nov: it slides in from the bottom right with a spring, as the carts move,
            // closed, and its cover opens while it comes.
            a.turn_at = Some(start + COVER_AFTER);
            a.turn_ms = COVER_MS;
            a.turn_px = TURN_PX;
            // Over a game the manual opens from the game's own cover, each time it is opened
            // (Roy 20-nov); without one it is long open: no cover.
            let own = menu.over_game && game_cover_unseen().is_some();
            let reader = READER.with(|r| r.get());
            a.cover = !reader && !a.skip_cover && !a.slow_in && (!menu.over_game || own);
            a.game_cover = (a.cover || reader) && own;
            if a.game_cover {
                game_cover_seen();
            }
            a.entering = true;
            a.leaving = if reader || a.skip_cover || a.slow_in { Vec::new() } else { vec![Draw::Game] };
            // Back from a screen of its own it rises the way it dropped.
            a.rising = a.skip_cover || a.slow_in;
            a.skip_cover = false;
            a.jump = true;
        } else if a.page != page {
            a.cover = false;
            a.leaving_kind = a.last_kind;
            a.leaving_staples = a.last_staples;
            a.leaving = std::mem::take(&mut a.last);
            a.leaving_pos = a.last_pos;
            let same_group = matches!((a.tab, tab), (Some((g0, _)), Some((g1, _))) if g0 == g1);
            match (same_group, a.tab, tab) {
                (true, Some((_, t0)), Some((_, t1))) => {
                    a.turn_ms = TAB_MS;
                    a.turn_px = if t1 > t0 { TAB_PX } else { -TAB_PX };
                }
                _ => {
                    a.turn_ms = if std::mem::take(&mut a.fast_turn) {
                        FAST_TURN_MS
                    } else if !FLAT.with(|f| f.get()) {
                        // the part behind the manual is shorter: nothing of it is seen, so it
                        // must not feel like a stop (Roy 22-nov)
                        SWING_TURN_MS
                    } else if READER.with(|r| r.get()) {
                        // the reader's leaf: a touch longer, so it flows (Roy 21-nov, all manuals)
                        FLAT_TURN_MS
                    } else {
                        TURN_MS
                    };
                    let (fwd, back) = (FORCE_FORWARD.with(|f| f.take()), FORCE_BACK.with(|f| f.take()));
                    a.turn_px = if !back && (deep >= a.depth || fwd) { TURN_PX } else { -TURN_PX };
                }
            }
            a.turn_at = Some(now);
            a.jump = true;
            if (paper_top - a.paper_to).abs() > 0.5 || (dim_to - a.dim_to).abs() > 0.01 {
                a.paper_from = paper_now;
                a.paper_to = paper_top;
                a.dim_from = dim_now;
                a.dim_to = dim_to;
                // First the page turns, then the manual moves (Roy 18-nov: turning while it
                // dropped to the Screen page went wrong).
                a.paper_at = Some(now + a.turn_ms as u64);
                a.entering = false;
            }
        } else if (paper_top - a.paper_to).abs() > 0.5 {
            // The same page grew or shrank (a row came or went): settle there.
            a.entering = false;
            a.paper_from = paper_now;
            a.paper_to = paper_top;
            a.paper_at = Some(now);
        }
        a.seen = Some(now);
        a.seen_frame = FRAME.with(|f| f.get());
        a.over_game = menu.over_game;
        a.page = page;
        a.depth = deep;
        a.tab = tab;
        let paper_ms = since_ms(a.paper_at, now);
        let (paper_y, paper_x) = if a.entering {
            // coming in: from low on the right, overshooting a little and settling
            let k = 1.0 - spring(paper_ms / ENTER_MS);
            let x = if a.rising { -CLOSE_X * k } else { ENTER_X * k };
            (a.paper_to + (a.paper_from - a.paper_to) * k, x)
        } else {
            (a.paper_from + (a.paper_to - a.paper_from) * ease_soft(paper_ms / PAPER_MS), 0.0)
        };
        a.paper_x = paper_x;
        a.paper_y = paper_y;
        let tilt = if a.entering && a.rising {
            CLOSE_TILT * (1.0 - spring(paper_ms / ENTER_MS))
        } else if a.entering && (a.cover || READER.with(|r| r.get())) {
            let t = (paper_ms / TILT_MS).clamp(0.0, 1.0);
            if t >= 1.0 { 0.0 } else { TILT * (-3.0 * t).exp() * (1.6 * std::f32::consts::PI * t).cos() * (1.0 - t * t * t) }
        } else {
            0.0
        };
        let dim = a.dim_from + (a.dim_to - a.dim_from) * ease_out(paper_ms / PAPER_MS);
        let turn_t = (since_ms(a.turn_at, now) / a.turn_ms).min(1.0);
        // The words no longer slide: the whole leaf turns (`page_turn`).
        Motion {
            paper_y,
            paper_x,
            tilt,
            dim,
            turn_x: 0.0,
            turn_alpha: 1.0,
            turning: a.jump || turn_t < 1.0,
        }
    })
}

/// The selection block's top: it glides to a new row, and jumps when the page changed.
pub(super) fn glide(y: f32, jump: bool, now: u64) -> f32 {
    glide_box(y, BOOK_PITCH, jump, now).0
}

/// The selection block's top and height: it glides to a new row and grows or shrinks to it,
/// so the achievements box is chosen as any row is (Roy 18-nov).
pub(super) fn glide_box(y: f32, h: f32, jump: bool, now: u64) -> (f32, f32) {
    if GHOST.with(|g| g.get()) {
        return (y.round(), h);
    }
    let top = glide_top(y, jump, now);
    ANIM.with(|a| {
        let mut a = a.borrow_mut();
        if jump {
            a.bar_h_from = h;
            a.bar_h_to = h;
            a.bar_h_at = None;
            return (top, h);
        }
        if (h - a.bar_h_to).abs() > 0.5 {
            let t = since_ms(a.bar_h_at, now) / BAR_MS;
            let cur = a.bar_h_from + (a.bar_h_to - a.bar_h_from) * spring(t);
            a.bar_h_from = cur;
            a.bar_h_to = h;
            a.bar_h_at = Some(now);
        }
        let t = since_ms(a.bar_h_at, now) / BAR_MS;
        (top, (a.bar_h_from + (a.bar_h_to - a.bar_h_from) * spring(t)).round())
    })
}

pub(super) fn glide_top(y: f32, jump: bool, now: u64) -> f32 {
    if GHOST.with(|g| g.get()) {
        return y.round();
    }
    ANIM.with(|a| {
        let mut a = a.borrow_mut();
        if jump {
            a.bar_from = y;
            a.bar_to = y;
            a.bar_at = None;
            return y;
        }
        if (y - a.bar_to).abs() > 0.5 {
            let t = since_ms(a.bar_at, now) / BAR_MS;
            let cur = a.bar_from + (a.bar_to - a.bar_from) * spring(t);
            a.bar_from = cur;
            a.bar_to = y;
            a.bar_at = Some(now);
        }
        let t = since_ms(a.bar_at, now) / BAR_MS;
        (a.bar_from + (a.bar_to - a.bar_from) * spring(t)).round()
    })
}

thread_local! {
    /// Each check box's state as last drawn, when it last changed, and when it was last seen.
    pub(super) static CHECKS: std::cell::RefCell<std::collections::HashMap<usize, (bool, u64, u64)>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
}
pub(super) const CHECK_MS: f32 = 260.0;

/// A check box at `x`, centred on `mid` (Roy 18-nov: the tick may move): switched on, the
/// tick is written in from left to right while the box gives a small spring; switched off,
/// the tick fades out. A box not drawn a moment ago just shows how it is.
#[allow(clippy::too_many_arguments)]
pub(super) fn check_box(out: &mut Vec<Draw>, key: usize, on: bool, faces: [(TexId, u32, u32); 2], x: f32, mid: f32, colour: [f32; 4], now: u64) {
    let ghost = GHOST.with(|g| g.get());
    let changed = if ghost { 0 } else { CHECKS.with(|c| {
        let mut c = c.borrow_mut();
        let e = c.entry(key).or_insert((on, 0, now));
        let fresh = now.saturating_sub(e.2) > 300;
        if e.0 != on && !fresh {
            e.1 = now;
        }
        e.0 = on;
        e.2 = now;
        e.1
    }) };
    let t = if ghost { 1.0 } else { (now.saturating_sub(changed) as f32 / CHECK_MS).clamp(0.0, 1.0) };
    let (off, tick) = (faces[0], faces[1]);
    let (w, h) = (off.1 as f32, off.2 as f32);
    // the box springs a little bigger and settles
    let pop = if t < 1.0 { 1.0 + 0.18 * (std::f32::consts::PI * t).sin() * (1.0 - t) } else { 1.0 };
    let (pw, ph) = (w * pop, h * pop);
    let (bx, by) = (x + (w - pw) / 2.0, mid - ph / 2.0);
    out.push(Draw::Tint { x: bx.round(), y: by.round(), w: pw.round(), h: ph.round(), tex: off.0, colour });
    if on {
        // written in: the tick's face revealed from the left
        let k = if t < 1.0 { (t / 0.8).min(1.0) } else { 1.0 };
        let k = 1.0 - (1.0 - k).powi(2);
        if k > 0.0 {
            out.push(Draw::Slice { x: bx.round(), y: by.round(), w: (pw * k).round().max(1.0), h: ph.round(), tex: tick.0, colour, uv: [0.0, 0.0, k, 1.0], flat: false, slant: [0.0, 0.0] });
        }
    } else if t < 1.0 {
        out.push(Draw::Tint { x: bx.round(), y: by.round(), w: pw.round(), h: ph.round(), tex: tick.0, colour: fade(colour, 1.0 - t) });
    }
}

/// The manual comes back from a page of its own: next time it is opened, no cover.
/// The game cover's pixels, read from the card.
/// Where a scan's own staple holes lie near its stapled (left) edge, as a shift (x, y) from
/// where the staples are drawn: a scan is cut differently each time, and the staples should
/// sit in its holes (Roy 5-dec). None when no pair of holes is found.
pub fn staple_holes(rgba: &[u8], w: u32, h: u32, staples: u8) -> Option<(f32, f32)> {
    let (w, h) = (w as usize, h as usize);
    if w < 40 || h < 200 || rgba.len() < w * h * 4 {
        return None;
    }
    let len = 62usize;
    let strip = 16usize;
    let luma = |x: usize, y: usize| {
        let i = (y * w + x) * 4;
        (rgba[i] as f32 * 0.3 + rgba[i + 1] as f32 * 0.59 + rgba[i + 2] as f32 * 0.11) as i32
    };
    // how much darker each row of the strip is than the paper around it
    let mut dark = vec![0i32; h];
    for (y, d) in dark.iter_mut().enumerate() {
        let mut row: Vec<i32> = (0..strip).map(|x| luma(x, y)).collect();
        row.sort_unstable();
        let paper = row[strip * 3 / 4];
        *d = (paper - row[0]).max(0);
    }
    let rows: &[f32] = if staples >= 2 { &[0.25, 0.75] } else { &[0.5] };
    let mut found: Vec<(i32, f32)> = Vec::new();
    for c in rows {
        let top = (h as f32 * c - len as f32 / 2.0).round() as i32;
        let mut best: Option<(i32, i32)> = None;
        for dy in -24i32..=24 {
            let (a, b) = (top + dy, top + dy + len as i32);
            if a < 2 || b as usize + 2 >= h {
                continue;
            }
            let hole = |y: i32| (-2..=2).map(|k| dark[(y + k) as usize]).max().unwrap_or(0);
            let (ha, hb) = (hole(a), hole(b));
            // both holes clearly dark, and darker than the paper between them
            let between = (a + 8..b - 8).map(|y| dark[y as usize]).sum::<i32>() / (len as i32 - 16);
            let score = ha.min(hb) - between;
            if ha >= 40 && hb >= 40 && score >= 30 && best.is_none_or(|(_, s)| score > s) {
                best = Some((dy, score));
            }
        }
        let (dy, _) = best?;
        // the holes' column: the darkest in the strip at the top hole
        let y = (top + dy) as usize;
        let mut col = (0usize, i32::MAX);
        for x in 0..strip {
            let v = (y.saturating_sub(2)..=(y + 2).min(h - 1)).map(|yy| luma(x, yy)).min().unwrap_or(255);
            if v < col.1 {
                col = (x, v);
            }
        }
        found.push((dy, col.0 as f32));
    }
    let n = found.len() as f32;
    let dy = found.iter().map(|f| f.0 as f32).sum::<f32>() / n;
    let hx = found.iter().map(|f| f.1).sum::<f32>() / n;
    // the staple's wire is drawn about 1.5 px in from the paper's edge
    Some(((hx - 1.5).round().clamp(0.0, 6.0), dy.round()))
}

thread_local! {
    /// The open page's staple shift (see staple_holes).
    pub(super) static STAPLE_SHIFT: std::cell::Cell<(f32, f32)> = const { std::cell::Cell::new((0.0, 0.0)) };
}

pub fn set_staple_shift(dx: f32, dy: f32) {
    STAPLE_SHIFT.with(|s| s.set((dx, dy)));
}

pub fn game_cover_face(path: &std::path::Path) -> Option<UndoFace> {
    let bytes = std::fs::read(path).ok()?;
    let (rgba, w, h) = crate::art::decode_png_bytes(&bytes)?;
    Some(UndoFace { rgba, w, h })
}

/// The next page turn is quick.
pub fn book_fast_turn() {
    ANIM.with(|a| a.borrow_mut().fast_turn = true);
}

pub fn book_skip_cover() {
    ANIM.with(|a| a.borrow_mut().skip_cover = true);
}

/// The manual put away (Roy 19-nov): the last page drawn drops off the bottom of the screen,
/// leaning a touch to the left, with the smallest lift first. Called every frame; it draws only
/// in the frames after the manual stopped being drawn.
/// `focus`: what lies under the manual comes into focus as it drops, as over a game
/// (Screen Calibration's picture).
pub fn book_closing(out: &mut Vec<Draw>, now: u64, canvas_w: f32, focus: bool, slow: bool, stay_open: bool) {
    ANIM.with(|a| {
        let mut a = a.borrow_mut();
        let Some(seen) = a.seen else { return };
        if a.last.is_empty() || now <= seen {
            // Only a drop to a screen of its own stays "slow" until the manual is back.
            a.slow_out = a.slow_out && slow;
            return;
        }
        a.closing = true;
        a.slow_out = slow;
        let ms = (now - seen) as f32;
        // Put away for good, the manual shuts as it drops (Roy 21-nov); it stays open to a
        // screen of its own and at the instructions.
        let shut = !slow && !stay_open;
        let t = ms / if slow { SLOW_DROP_MS } else if shut { CLOSE_SHUT_MS } else { CLOSE_MS };
        let soft = |x: f32| {
            let x = x.clamp(0.0, 1.0);
            x * x * (3.0 - 2.0 * x)
        };
        // Slow: the manual goes soft while it drops (what lies under it stays as soft, the two
        // together), and only when it is gone does the screen come sharp. Quick: the focus
        // is pulled at once, as a camera pulls focus from the manual to the game (Roy 19-nov).
        let (veil, book_soft) = if slow {
            // The camera pulls focus from the manual to the screen: the manual is sharp and the
            // screen soft at first, half way both are half soft, at the end the screen is sharp
            // and the manual soft (Roy 21-nov: one is always out of focus when the other is in).
            let f = soft((t - 0.25) / 0.55);
            (if t < 1.0 { 1.0 - f } else { 0.0 }, if t < 1.0 { SLOW_BLUR * f } else { 0.0 })
        } else {
            let v = 1.0 - ms / CLOSE_VEIL_MS;
            (soft(v), 0.0)
        };
        let live = if slow { ms < SLOW_DROP_MS } else { veil > 0.0 };
        if (a.over_game || focus) && live {
            out.push(Draw::Blur { amount: veil });
        }
        if t >= 1.0 {
            if !live {
                a.last.clear();
                a.leaving.clear();
            }
            return;
        }
        let k = 1.15 * t * t - 0.15 * t;
        let mut page = a.last.clone();
        // Dropping to a screen of its own, the explain page is still being turned in: the turn
        // goes on while the manual falls, one movement (Roy 21-nov).
        if slow && !a.leaving.is_empty() && since_ms(a.turn_at, now) < a.turn_ms {
            let last = page.clone();
            page = page_turn_in(&mut a, last.clone(), now);
            a.last = last;
        }
        // (shut from the cover itself, there is nothing to fold over)
        // (the SNES manual has no cover of ours to fold over at all: it goes as it lies)
        // (the achievements manual has a cover of its own, never the manual's: no fold over it)
        let ra_book = a.page == 0x9fff || a.page == 0x9ffe || (0xa000..0xb000).contains(&a.page);
        let on_cover = ra_book || a.page == 0xb00b_ffff || a.page == 0xb00b_fffe || (READER.with(|r| r.get()) || a.page & 0xffff_0000 == 0xb00b_0000 || a.page & 0xffff_0000 == 0xb00c_0000) && FLAT.with(|f| f.get())
            // (nor one with no cover of its own fetched: it would fold over blank and grey)
            || (a.page & 0xffff_0000 == 0xb00b_0000 || a.page & 0xffff_0000 == 0xb00c_0000) && game_cover_unseen().is_none();
        if shut && !on_cover && ms < SHUT_TURN_MS {
            // The cover, folded round behind the manual, comes back over the spine and lands on
            // the page (Roy 21-nov: the page rolling off a cover underneath works nowhere), then
            // the closed manual drops.
            let (last, game_cover) = (a.last.clone(), a.game_cover);
            a.turn_at = Some(seen);
            a.turn_ms = SHUT_TURN_MS;
            a.turn_px = -TURN_PX;
            a.cover = false;
            a.leaving = last.clone();
            a.leaving_pos = a.last_pos;
            let closed = cover_of(&last, game_cover);
            if !closed.is_empty() {
                page = page_turn_in(&mut a, closed, now);
            }
            a.last = last;
        } else if shut && !on_cover {
            let closed = cover_of(&page, a.game_cover);
            if !closed.is_empty() {
                page = closed;
            }
        }
        let top = a.paper_to;
        let dy = (OUT_H as f32 - top + 40.0) * k;
        shift(&mut page, -CLOSE_X * k.max(0.0), dy, 1.0);
        tilted(out, page, CLOSE_TILT * t * t, canvas_w * 0.5 - CLOSE_X * k.max(0.0), (top + OUT_H as f32) * 0.5 + dy);
        if book_soft > 0.0 && (a.over_game || focus) {
            out.push(Draw::Blur { amount: book_soft });
        }
    })
}

/// How soft the manual is now while it rises back from a screen of its own (0 sharp). The
/// screen under it is drawn that much less soft, so the two together stay as soft as it was.
pub fn book_slow_blur(now: u64) -> f32 {
    ANIM.with(|a| {
        let a = a.borrow();
        let Some(at) = a.paper_at.filter(|at| a.slow_in && a.entering && now >= *at) else { return 0.0 };
        let p = ((now - at) as f32 / ENTER_MS).clamp(0.0, 1.0);
        // the focus stays on the screen until the manual is half in view, then moves to it
        let q = ((p - 0.5) / 0.5).clamp(0.0, 1.0);
        SLOW_BLUR * (1.0 - q * q * (3.0 - 2.0 * q))
    })
}

/// ...and the manual itself, made soft as long as that lasts.
pub fn book_slow_blur_draw(out: &mut Vec<Draw>, now: u64) {
    let b = book_slow_blur(now);
    if b > 0.0 {
        out.push(Draw::Blur { amount: b });
    }
}

/// The manual is coming back (or about to) from a screen of its own: the screen goes soft
/// first, the manual rises after.
pub fn book_slow_in() -> bool {
    ANIM.with(|a| a.borrow().slow_in)
}

/// The manual's draws, turned by `tilt` about (x, y) while it swings in.
pub(super) fn tilted(out: &mut Vec<Draw>, page: Vec<Draw>, tilt: f32, x: f32, y: f32) {
    if tilt.abs() < 0.0005 {
        out.extend(page);
        return;
    }
    out.push(Draw::Tilt { turn: tilt, x, y });
    out.extend(page);
    out.push(Draw::Tilt { turn: 0.0, x: 0.0, y: 0.0 });
}

/// Keeps the part of `draws` that lies between x = `lo` and `hi` (art is cut, not squeezed).
pub(super) fn clip_x(draws: &[Draw], lo: f32, hi: f32) -> Vec<Draw> {
    let mut out = Vec::new();
    for d in draws {
        match d {
            Draw::Rect { x, y, w, h, colour } => {
                let (a, b) = (x.max(lo), (x + w).min(hi));
                if b > a {
                    out.push(Draw::Rect { x: a, y: *y, w: b - a, h: *h, colour: *colour });
                }
            }
            Draw::Tex { x, y, w, h, tex, alpha } => {
                let (a, b) = (x.max(lo), (x + w).min(hi));
                if a == *x && b == x + w {
                    // wholly inside: kept as it is (a leaf bends whole art, not cuts)
                    out.push(d.clone());
                } else if b > a {
                    out.push(Draw::Part { x: a, y: *y, w: b - a, h: *h, tex: *tex, alpha: *alpha, uv: [(a - x) / w, 0.0, (b - a) / w, 1.0] });
                }
            }
            Draw::Part { x, y, w, h, tex, alpha, uv } => {
                let (a, b) = (x.max(lo), (x + w).min(hi));
                if b > a {
                    out.push(Draw::Part { x: a, y: *y, w: b - a, h: *h, tex: *tex, alpha: *alpha, uv: [uv[0] + uv[2] * (a - x) / w, uv[1], uv[2] * (b - a) / w, uv[3]] });
                }
            }
            Draw::Slice { x, y, w, h, tex, colour, uv, flat, slant } => {
                let (a, b) = (x.max(lo), (x + w).min(hi));
                if b > a {
                    out.push(Draw::Slice { x: a, y: *y, w: b - a, h: *h, tex: *tex, colour: *colour, uv: [uv[0] + uv[2] * (a - x) / w, uv[1], uv[2] * (b - a) / w, uv[3]], flat: *flat, slant: *slant });
                }
            }
            Draw::Tint { x, w, .. } | Draw::Shade { x, w, .. } | Draw::Light { x, w, .. } | Draw::Turned { x, w, .. } => {
                let c = x + w / 2.0;
                if c >= lo && c < hi {
                    out.push(d.clone());
                }
            }
            _ => {}
        }
    }
    out
}

/// Squeezes `draws` toward x = `spine` to `k` of their width.
pub(super) fn scale_x(draws: &mut [Draw], spine: f32, k: f32) {
    for d in draws.iter_mut() {
        match d {
            Draw::Rect { x, w, .. }
            | Draw::Tex { x, w, .. }
            | Draw::Part { x, w, .. }
            | Draw::Slice { x, w, .. }
            | Draw::Tint { x, w, .. }
            | Draw::Shade { x, w, .. }
            | Draw::Light { x, w, .. }
            | Draw::Turned { x, w, .. } => {
                *x = spine + (*x - spine) * k;
                *w *= k;
            }
            _ => {}
        }
    }
}

/// Moves drawn things by (dx, dy) and fades them by `alpha`.
pub(super) fn shift(draws: &mut [Draw], dx: f32, dy: f32, alpha: f32) {
    if dx == 0.0 && dy == 0.0 && alpha >= 1.0 {
        return;
    }
    let (dx, dy) = (dx.round(), dy.round());
    for d in draws.iter_mut() {
        match d {
            Draw::Rect { x, y, colour, .. }
            | Draw::Tint { x, y, colour, .. }
            | Draw::Shade { x, y, colour, .. }
            | Draw::Slice { x, y, colour, .. }
            | Draw::Dim { x, y, colour, .. }
            | Draw::Mul { x, y, colour, .. } => {
                *x += dx;
                *y += dy;
                colour[3] *= alpha;
            }
            Draw::Tex { x, y, alpha: a, .. }
            | Draw::Part { x, y, alpha: a, .. }
            | Draw::Turned { x, y, alpha: a, .. }
            | Draw::Light { x, y, alpha: a, .. } => {
                *x += dx;
                *y += dy;
                *a *= alpha;
            }
            Draw::Tilt { x, y, .. } => {
                *x += dx;
                *y += dy;
            }
            Draw::Game | Draw::Shot { .. } | Draw::Blur { .. } => {}
        }
    }
}

/// A page turning as a leaf of paper over its spine at the paper's left edge (Roy 17-nov: the
/// thumb tabs are printed on it and go with it, and more playful). Forward, the page just left
/// lifts off the new one and folds away to the spine; back, the page come back to falls open
/// over the one left, with a little bounce as it lands. `page` is everything on the paper this
/// frame; it is kept to be turned away from next.
pub(super) fn page_turn(page: Vec<Draw>) -> Vec<Draw> {
    ANIM.with(|a| {
        let mut a = a.borrow_mut();
        let now = a.seen.unwrap_or(0);
        page_turn_in(&mut a, page, now)
    })
}

pub(super) fn page_turn_in(a: &mut Anim, page: Vec<Draw>, now: u64) -> Vec<Draw> {
    {
        a.last = page.clone();
        a.last_kind = NARROW.with(|n| n.get());
        a.last_staples = STAPLES_ON.with(|s| s.get());
        a.last_pos = (a.paper_x, a.paper_y);
        let t = since_ms(a.turn_at, now) / a.turn_ms;
        if a.leaving.is_empty() || !(0.0..1.0).contains(&t) {
            if t >= 1.0 {
                a.leaving.clear();
                a.cover = false;
            }
            return page;
        }
        // Spreads that stay spreads (stapled in the middle, Roy 21-nov): one half turns over the
        // middle and the book does not move on.
        let mut split: Option<f32> = None;
        let mut preset: Option<(Vec<Draw>, Vec<Draw>, Option<TexId>)> = None;
        // The spread's fold shade and staples (x, top, bottom, alpha): taken off the pages and
        // laid over the whole turn once, so they neither roll along with the leaf nor pop back
        // as it lands (Roy 21-nov: the shadows flickered, the staples went).
        let mut hinge: Option<(f32, f32, f32, f32)> = None;
        // the back's staples, seen from outside as the back comes round (Roy 22-nov: they went)
        let mut back_crown: Option<(f32, f32, f32, f32)> = None;
        // the cover opening: its staples are the crown on its outside until the leaf lifts off
        let mut cover_hinge = false;
        // whether the page turned to has the staples at this hinge (not the cover or the back,
        // which carry their own)
        let mut hinge_after = true;
        // (the shadow draws, whether they lie left of the hinge, the hinge)
        let mut side_shadow: Option<(Vec<Draw>, bool, f32)> = None;
        let strip_fold = |v: Vec<Draw>, at: f32| -> Vec<Draw> {
            v.into_iter().filter(|d| !matches!(d, Draw::Rect { x, w, .. } if *w <= 3.5 && (*x - at).abs() < 50.0) && !is_staple_draw(d)).collect()
        };
        let ys = |v: &[Draw]| {
            v.iter().fold((f32::MAX, f32::MIN), |(a, b), d| match d {
                Draw::Tex { y, h, .. } | Draw::Part { y, h, .. } => (a.min(*y), b.max(*y + *h)),
                _ => (a, b),
            })
        };
        if READER.with(|r| r.get()) && FLAT.with(|f| f.get()) && !a.cover {
            let e = (t * t * (3.0 - 2.0 * t)).clamp(0.0, 1.0);
            let forward = a.turn_px >= 0.0;
            // The fold's shade and staples lie over the pages, but go while the leaf passes over
            // the spine and are back once it lies down (Roy 22-nov: the leaf went under them).
            // Times read off the sim: when the leaf leaves the spine and when it lands past it.
            let sm = |x: f32| {
                let x = x.clamp(0.0, 1.0);
                x * x * (3.0 - 2.0 * x)
            };
            let mut gone = a.leaving.clone();
            shift(&mut gone, a.paper_x - a.leaving_pos.0, a.paper_y - a.leaving_pos.1, 1.0);
            let (mut lo, mut hi) = (f32::MAX, f32::MIN);
            // (the page left too: the back has no picture on its first frame and the manual
            // showed it whole for that frame, its staples on the wrong side, Roy 4-dec)
            for v in [&page, &gone] {
                if lo < hi {
                    break;
                }
                for d in v.iter() {
                    if let Draw::Tex { x, w, .. } | Draw::Part { x, w, .. } = skip_staple(d) {
                        lo = lo.min(*x);
                        hi = hi.max(*x + *w);
                    }
                }
            }
            if lo >= hi {
                return page;
            }
            let spine = ((lo + hi) / 2.0).round();
            let (big, small) = (f32::MIN / 4.0, f32::MAX / 4.0);
            let (lk, nk) = (a.leaving_kind, NARROW.with(|n| n.get()));
            if (lk == 0) != (nk == 0) {
                // The cover or the back is one page wide and stands centred; the spread
                // slides over as it opens (Roy 21-nov), the stapled edge staying the hinge.
                let (spread, narrow, kind, ee) = match (lk, nk) {
                    (1, 0) | (2, 0) => (page.clone(), gone.clone(), lk, if lk == 1 { e } else { 1.0 - e }),
                    _ => (gone.clone(), page.clone(), nk, if nk == 1 { 1.0 - e } else { e }),
                };
                let (mut slo, mut shi) = (f32::MAX, f32::MIN);
                for d in &spread {
                    if let Draw::Tex { x, w, .. } | Draw::Part { x, w, .. } = skip_staple(d) {
                        slo = slo.min(*x);
                        shi = shi.max(*x + *w);
                    }
                }
                if slo >= shi {
                    return page;
                }
                let (c0, cell) = (((slo + shi) / 2.0).round(), (shi - slo) / 4.0);
                // Playful (Roy 21-nov: not so stiff): the manual slides with a little
                // overshoot and settles, lifting a touch on the way.
                let back_ease = |x: f32| {
                    let (c, x) = (1.7_f32, x.clamp(0.0, 1.0));
                    1.0 + (c + 1.0) * (x - 1.0).powi(3) + c * (x - 1.0).powi(2)
                };
                let reversed = matches!((lk, nk), (0, 1) | (2, 0));
                let ee = if reversed { 1.0 - back_ease(1.0 - ee) } else { back_ease(ee) };
                let bob = -7.0 * (std::f32::consts::PI * e).sin();
                let (sp, mut sprd, mut nar) = if kind == 1 {
                    (c0 - cell * (1.0 - ee), spread, narrow)
                } else {
                    (c0 + cell * ee, spread, narrow)
                };
                if kind == 1 {
                    shift(&mut sprd, -cell * (1.0 - ee), bob, 1.0);
                    shift(&mut nar, cell * ee, bob, 1.0);
                } else {
                    shift(&mut sprd, cell * ee, bob, 1.0);
                    shift(&mut nar, -cell * (1.0 - ee), bob, 1.0);
                }
                let sp = sp.round();
                let c0s = c0 + if kind == 1 { -cell * (1.0 - ee) } else { cell * ee };
                let sprd = strip_fold(sprd, c0s);
                let (hy0, hy1) = ys(&sprd);
                let open = if kind == 1 { ee } else { 1.0 - ee };
                let _ = open;
                // onto a spread: once the leaf has landed; onto the cover or the back: gone
                // before the leaf comes over the spine
                // (alpha once the leaf has come over the spine: back in after it lands on a
                // spread, the cover or the back then lies over it)
                let land = sm((t - 0.64) / 0.06);
                let ha = if nk == 0 { land } else { 0.0 };
                hinge = Some((sp, hy0, hy1, ha));
                hinge_after = nk == 0;
                cover_hinge = kind == 1;
                if kind == 2 {
                    let (ny0, ny1) = ys(&nar);
                    // (only on the back lying still: over the turning leaf it showed through
                    // it, Roy 22-nov) in once the leaf has landed, out as it lifts
                    let ba = if nk == 2 { land } else { 1.0 - sm(t / 0.06) };
                    let _ = open;
                    back_crown = Some((sp - 3.0, ny0, ny1, ba));
                }
                // the cover and the back are thin paper too: they roll over the stapled edge
                // like a page, the manual sliding along (Roy 21-nov)
                let lft = |d: &[Draw]| clip_x(d, big, sp);
                let rgt = |d: &[Draw]| clip_x(d, sp, small);
                let first = |d: &[Draw]| {
                    d.iter().find_map(|d| match skip_staple(d) {
                        Draw::Tex { tex, .. } | Draw::Part { tex, .. } => Some(*tex),
                        _ => None,
                    })
                };
                // The spread's shadow on the background on the side the leaf comes down on (or
                // lifts off): laid under the leaf as far as the leaf reaches, so it grows with it
                // instead of popping in as it lands (Roy 22-nov).
                let dark = |v: Vec<Draw>| -> Vec<Draw> {
                    v.into_iter().filter(|d| matches!(d, Draw::Rect { w, colour, .. } if *w > 100.0 && colour[3] < 0.3 && colour[0] < 0.01)).collect()
                };
                side_shadow = Some((if kind == 1 { dark(lft(&sprd)) } else { dark(rgt(&sprd)) }, kind == 1, sp));
                preset = Some(if kind == 1 {
                    let back = first(&lft(&sprd));
                    // (cut at the hinge: the cover's shadow left of it would set the leaf off it)
                    (rgt(&sprd), rgt(&nar), back)
                } else {
                    let back = first(&nar);
                    (lft(&sprd), rgt(&sprd), back)
                });
            }
            if preset.is_none() && FLAT_WRAP.with(|f| f.get()) {
                // the closed manual turns on its stapled edge (Roy 21-nov): the edge at the
                // camera stays, the other swings to the back, the front opens the other way
                // playful: it swings away, comes back with a little overshoot and pops up
                // a touch as it passes the camera, the turning side a bit darker
                // (cover to back: the same film run backwards, Roy 22-nov)
                let rev = WRAP_REV.with(|f| f.get());
                let (gone, page) = if rev { (page, gone) } else { (gone, page) };
                let e = if rev { 1.0 - e } else { e };
                // Roy 4-dec (it went thick all at once and then was over): it turns as a real
                // manual does, its width the cosine of the angle, so it narrows evenly to its
                // edge and opens again; playful: a little wind-up the other way first, a touch too
                // far at the end and back, and it hops up a little as it turns.
                let lin = since_ms(a.turn_at, now) / a.turn_ms;
                let lin = if rev { 1.0 - lin.clamp(0.0, 1.0) } else { lin.clamp(0.0, 1.0) };
                let _ = e;
                // (even over the whole turn, not all in the middle frames)
                let tau = 2.0 * std::f32::consts::PI;
                let p = 0.5 - 0.5 * (std::f32::consts::PI * lin).cos() - 0.07 * (tau * lin).sin();
                let ang = std::f32::consts::PI * p;
                let k = ang.cos().abs().max(0.02);
                let e = p.clamp(0.0, 1.0);
                let x = (2.0 * e - 1.0).abs();
                let hop = 12.0 * (std::f32::consts::PI * e).sin();
                let src = if p < 0.5 { gone } else { page };
                // (its staples are laid on again whole at the stapled edge below: cut in strips
                // they went, Roy 22-nov)
                let src: Vec<Draw> = src.into_iter().filter(|d| !matches!(d, Draw::Rect { w, h, .. } if *w <= 3.5 && *h < 60.0) && !is_staple_draw(d)).collect();
                // (the manual's own shadow on the game is laid again below, round the turning
                // sheet: cut into strips with it, it went for the whole turn, Roy 5-dec)
                let src: Vec<Draw> = src.into_iter().filter(|d| !matches!(d, Draw::Rect { w, colour, .. } if *w > 100.0 && colour[3] <= 0.21 && colour[0] < 0.01 && colour[1] < 0.01 && colour[2] < 0.01)).collect();
                let anchor = hi + (lo - hi) * e;
                let pop = 1.0 + 0.04 * (std::f32::consts::PI * e).sin();
                // Seen in perspective (Roy 21-nov: more 3D): the edge that swings away is
                // farther off, so it stands lower, cut in narrow strips like the bending leaf.
                let mut one: Vec<Draw> = Vec::new();
                // its shadow on the game, as book_paper lays it, round the sheet as it stands now
                {
                    let (sx0, sx1) = (anchor + (lo - anchor) * k, anchor + (hi - anchor) * k);
                    let (sy0, sh) = (240.0 - 228.0 * pop - hop, 456.0 * pop);
                    for i in 1..=7 {
                        let g = i as f32;
                        let kk = 0.20 * (1.0 - g / 8.0);
                        round_rect(&mut one, sx0 - 4.0 - g + 2.0, sy0 - g + 5.0, sx1 - sx0 + 6.0 + 2.0 * g, sh + 2.0 * g, 3.0 + g, [0.0, 0.0, 0.0, kk]);
                    }
                }
                let far_right = anchor > (lo + hi) / 2.0;
                let step = 6.0_f32;
                let mut a = lo;
                while a < hi {
                    let b = (a + step).min(hi);
                    let mut strip = clip_x(&src, a, b);
                    scale_x(&mut strip, anchor, k);
                    // 0 at the anchor, 1 at the far edge
                    let c = (a + b) / 2.0;
                    // (only the side that swings away stands lower: with the distance either way both edges
                    // sank and the sheet turned into a pointed hexagon, Roy 29-nov)
                    let d = (if far_right { anchor - c } else { c - anchor } / (if far_right { anchor - lo } else { hi - anchor }).max(1.0)).clamp(0.0, 1.0);
                    let sc = pop * (1.0 - 0.16 * (1.0 - k) * d);
                    for dr in strip.iter_mut() {
                        match dr {
                            Draw::Rect { y, h, .. } | Draw::Tex { y, h, .. } | Draw::Part { y, h, .. } | Draw::Slice { y, h, .. } => {
                                *y = 240.0 + (*y - 240.0) * sc - hop;
                                *h *= sc;
                            }
                            _ => {}
                        }
                    }
                    one.extend(strip);
                    a = b;
                }
                // The manual's thickness: the cut edge of the leaves along the far side.
                let far_src = if far_right { lo } else { hi };
                let fx = anchor + (far_src - anchor) * k;
                let sf = pop * (1.0 - 0.16 * (1.0 - k));
                // (a thin manual: its edge as it stands, never thicker than a few pixels)
                let th = 4.0 * ang.sin().abs();
                if th > 0.5 {
                    let ex = if far_right { fx - th } else { fx };
                    let (ey, eh) = (240.0 - 228.0 * sf - hop, 456.0 * sf);
                    // (in the shade, turned from the light: no white strip, Roy 22-nov)
                    one.push(Draw::Rect { x: ex, y: ey, w: th, h: eh, colour: [0.20, 0.20, 0.21, 1.0] });
                    for n in 1..4 {
                        let lx = ex + th * n as f32 / 4.0;
                        one.push(Draw::Rect { x: lx, y: ey, w: 1.0, h: eh, colour: [1.0, 1.0, 1.0, 0.06] });
                    }
                }
                let shade = 0.22 * ang.sin().abs();
                let _ = x;
                one.push(Draw::Rect { x: anchor + (lo - anchor) * k, y: 240.0 - 240.0 * pop - hop, w: (hi - lo) * k, h: 480.0 * pop, colour: [0.0, 0.0, 0.0, shade] });
                // the staples stay at the stapled edge, toward the camera
                let sx = if far_right { anchor + (hi - anchor) * k - 3.0 } else { anchor + (lo - anchor) * k + 1.0 };
                staple_crown(&mut one, sx, 240.0 - 228.0 * pop - hop, 456.0 * pop, 1.0);
                return one;
            }
            // a spread to a spread: the right page rolls over the fold, as the other
            // manuals' leaves do (Roy 21-nov: thin paper, not stiff)
            let _ = (big, small, forward, e);
            if preset.is_none() {
                split = Some(spine);
                let (hy0, hy1) = ys(&page);
                // (forward the leaf now lands at the end of the turn: the shade and staples come back
                // over it only then, not over the leaf still in the air, Roy 29-nov)
                let ha = if forward { sm((t - 0.88) / 0.12) } else { sm((t - 0.58) / 0.06) };
                hinge = Some((spine, hy0, hy1, ha.clamp(0.0, 1.0)));
            }
        }
        let forward = a.turn_px >= 0.0;
        let mut leaving = if a.cover { cover_of(&page, a.game_cover) } else { a.leaving.clone() };
        // The manual may still be rising as the page turns: the page left goes with it.
        if !a.cover {
            shift(&mut leaving, a.paper_x - a.leaving_pos.0, a.paper_y - a.leaving_pos.1, 1.0);
        }
        // (the SNES cover and back: thin paper, but blank inside, nothing shows through)
        let blank_inside = preset.is_some();
        let (under, leaf) = match (preset, split) {
            (Some((u, l, back)), _) => {
                LEAF_BACK.with(|b| b.set(back));
                (u, l)
            }
            (None, split) => match split {
            Some(sp) => {
                let (page, leaving) = (strip_fold(page, sp), strip_fold(leaving, sp));
                let l = |d: &[Draw]| clip_x(d, f32::MIN / 4.0, sp);
                let r = |d: &[Draw]| clip_x(d, sp, f32::MAX / 4.0);
                // the leaf's back is the page it lies on once turned: forward the new left
                // page, back the left page now open
                let backside = if forward { l(&page) } else { l(&leaving) };
                LEAF_BACK.with(|b| {
                    b.set(backside.iter().find_map(|d| match skip_staple(d) {
                        Draw::Tex { tex, .. } | Draw::Part { tex, .. } => Some(*tex),
                        _ => None,
                    }))
                });
                if forward {
                    let mut u = l(&leaving);
                    u.extend(r(&page));
                    (u, r(&leaving))
                } else {
                    let mut u = l(&page);
                    u.extend(r(&leaving));
                    (u, r(&page))
                }
            }
            None if forward => (page, leaving),
            None => (leaving, page),
            },
        };
        // Thin paper (Roy 17-nov: "stijf en plat"): the leaf bends as it turns. Each point at
        // `u` from the spine stands at its own angle, the free edge ahead of the spine (a curl
        // that is strongest half way and gone as the leaf lands), and comes up toward the
        // viewer as it stands, so it grows and catches the light across the bend.
        use std::f32::consts::{FRAC_PI_2, PI};
        let t = t.clamp(0.0, 1.0);
        // Roy 18-nov: the leaf rolls over, as paper does round a roll. A fold line travels from
        // the free edge to the spine: the paper before it lies flat, at the fold it wraps
        // round a roll and comes back over itself, its back up. Back, the roll runs the
        // other way and the leaf unrolls onto the page.
        let e = t * t * (3.0 - 2.0 * t);
        // The reader's leaf opens right out first (the fold stops a moment at the spine, the
        // leaf standing open over the left edge) and then rolls on behind (Roy 21-nov).
        // The SNES spread's leaf (Roy 21-nov: it let go and jumped): one even movement over
        // the fold, no hold, landing softly.
        // (Roy 21-nov: what the SNES leaf learnt goes for every manual in the reader)
        // (Roy 22-nov: the manual menu turns its leaves as the reader does)
        let flat_reader = true;
        // The other manuals fold back (Roy 21-nov): the leaf rolls over the spine in the first
        // part, then swings on round it to the manual's back.
        let swing = flat_reader && !FLAT.with(|f| f.get());
        // (times kept in ms: the roll in view as it was, only the unseen part shorter)
        const ROLL_PART: f32 = 434.0 / SWING_TURN_MS;
        // (it starts curling away as the roll lands, no standing still between: Roy 22-nov)
        const CURL_FROM: f32 = 330.0 / SWING_TURN_MS;
        // Back is the same film run backwards (Roy 22-nov): the leaf curls out from behind the
        // manual first, then rolls open onto the page.
        let tf = if forward || !swing { t } else { 1.0 - t };
        let behind = if swing { ((tf - CURL_FROM) / (1.0 - CURL_FROM)).clamp(0.0, 1.0) } else { 0.0 };
        let e = if flat_reader {
            let x = if swing { (tf / ROLL_PART).min(1.0) } else { t.clamp(0.0, 1.0) };
            // (gentle at both ends, even in between: the roll over the spine gets its frames)
            let ease = 0.5 - 0.5 * (std::f32::consts::PI * x).cos();
            if swing && !forward { 1.0 - ease } else { ease }
        } else if READER.with(|r| r.get()) {
            let sm = |x: f32| {
                let x = x.clamp(0.0, 1.0);
                x * x * (3.0 - 2.0 * x)
            };
            // 0..1 over the first half is the fold crossing the page; the hold; then the rest
            let half = 0.78;
            // (turning back the same movement runs the other way, so the hold stays at the
            // spine and the leaf lands briskly instead of braking before it is flat)
            let g = |t: f32| {
                if t < 0.5 {
                    let x = t / 0.5;
                    half * x * (0.4 + 0.6 * x)
                } else if t < 0.62 {
                    half + 0.02 * (t - 0.5) / 0.12
                } else {
                    (half + 0.02) + (1.0 - half - 0.02) * sm((t - 0.62) / 0.38)
                }
            };
            if forward { g(t) } else { 1.0 - g(1.0 - t) }
        } else {
            e
        };
        let fold_k = if forward { 1.0 - e } else { e };
        let mut out = under;
        // The fold shade and staples also lie on the pages under the leaf, so the leaf covers
        // them only where it really is (Roy 22-nov: they went while the leaf was still beside
        // the spine); the overlay drawn after the leaf takes over while it lies on the spine.
        let hinge_at = out.len();
        // Only the page itself turns (Roy 17-nov): the leaves under it at the right edge and
        // the manual's shadow stay with the manual, so the page's own copies of them are left
        // out of the leaf; what lies outside the paper is not on the page.
        let sheet = leaf
            .iter()
            .filter_map(|d| match d {
                // (a sheet, never a staple's wire)
                Draw::Rect { x, y, w, h, colour } if colour[3] > 0.9 && *w > 40.0 => Some((*w * *h, *x, *x + *w, *y, *y + *h)),
                _ => None,
            })
            .max_by(|a, b| a.0.total_cmp(&b.0));
        let leaf: Vec<Draw> = match sheet {
            Some((_, px, px1, sy0, sy1)) => {
                let px0 = px - 8.0;
                // (nor the manual's shadow above and below it: the leaf would be cut taller)
                let (sy0, sy1) = (sy0 - 4.5, sy1 + 4.5);
                leaf.into_iter()
                    .filter(|d| match d {
                        Draw::Rect { x, w, .. }
                        | Draw::Tint { x, w, .. }
                        | Draw::Shade { x, w, .. }
                        | Draw::Tex { x, w, .. }
                        | Draw::Part { x, w, .. }
                        | Draw::Slice { x, w, .. }
                        | Draw::Light { x, w, .. } => (is_staple_draw(d) && !FLAT.with(|f| f.get())) || (*x >= px0 - 0.5 && *x + *w <= px1 + 0.5),
                        _ => true,
                    })
                    .filter(|d| match d {
                        Draw::Rect { y, h, .. }
                        | Draw::Tint { y, h, .. }
                        | Draw::Shade { y, h, .. }
                        | Draw::Tex { y, h, .. }
                        | Draw::Part { y, h, .. }
                        | Draw::Slice { y, h, .. }
                        | Draw::Light { y, h, .. } => *y >= sy0 && *y + *h <= sy1,
                        // turned art's box is not where it shows (the cover's title)
                        Draw::Turned { .. } => true,
                        _ => true,
                    })
                    .collect()
            }
            None => leaf,
        };
        let Some((x0, y0, x1, y1)) = bounds(&leaf) else { return out };
        let wide = (x1 - x0).max(1.0);
        let mid = (y0 + y1) / 2.0;
        // The leaf's profile, sampled from the spine to the free edge.
        const N: usize = 192;
        // The fold runs on past the spine (Roy 19-nov: the page seemed to vanish at the end):
        // the rolled leaf carries on to the left and goes out of view, as if pulled over.
        // (the reader's leaf is hinged: once it has rolled over the spine it lies still, so the
        // movement ends there instead of in frames where nothing moves, Roy 21-nov)
        // (the reader's roll at the spine tightens as the leaf lands, so its white edge there
        // shrinks away instead of standing still and vanishing at the end, Roy 21-nov)
        let roll = if true { ROLL_R * (1.0 - e * e).max(0.04) } else { ROLL_R };
        // SNES: the fold ends where the tightened roll has just laid the leaf flat, so the leaf
        // lands softly at the end of the turn; it ran on past that and stopped dead at 60 %,
        // the rest standing still (Roy 29-nov: the turn was jerky).
        // (not the cover and the back: their leaf goes with the manual sliding over and lands
        // with it; landing later it seemed to come loose from the manual, Roy 4-dec)
        let past = if FLAT.with(|f| f.get()) && !blank_inside { PI * roll } else { PI * ROLL_R };
        let fold = -past + (wide + past) * fold_k;
        let fold_u = fold;
        // A staple lies on the sheet only while the fold has not yet reached the spine; once the
        // sheet rolls over it the staple is gone from it (it is under the sheet, on the page below).
        let leaf: Vec<Draw> = if FLAT.with(|f| f.get()) || fold >= 0.0 { leaf } else { leaf.into_iter().filter(|d| !is_staple_draw(d)).collect() };
        let angle = |u: f32| if u <= fold { 0.0 } else { ((u - fold) / roll).min(PI) };
        // where the spine's point lies when the fold has passed it: as if the leaf went on to
        // the left of the spine and was rolled from there
        // The reader's leaf stays hinged at the spine: past it, it lies open to the left, joined to
        // the manual (it came away from it, a gap of ground showing, Roy 21-nov).
        let hinged = true;
        let (lead_x, lead_z) = if fold < 0.0 && !hinged {
            let n = 64;
            let dv = -fold / n as f32;
            let (mut x, mut z) = (fold, 0.0f32);
            for i in 0..n {
                let th = (((i as f32 + 0.5) * dv) / roll).min(PI);
                x += th.cos() * dv;
                z += th.sin() * dv;
            }
            (x, z)
        } else {
            (0.0, 0.0)
        };
        let mut xs = [0.0f32; N + 1];
        let mut zs = [0.0f32; N + 1];
        let du = wide / N as f32;
        for i in 1..=N {
            let th = angle((i as f32 - 0.5) * du);
            xs[i] = xs[i - 1] + th.cos() * du;
            zs[i] = zs[i - 1] + th.sin() * du;
        }
        let at = |u: f32| -> (f32, f32, f32) {
            let f = (u / du).clamp(0.0, N as f32);
            let i = (f.floor() as usize).min(N - 1);
            let k = f - i as f32;
            (x0 + lead_x + xs[i] + (xs[i + 1] - xs[i]) * k, lead_z + zs[i] + (zs[i + 1] - zs[i]) * k, angle(u))
        };
        // nearer the viewer is larger, and a little higher
        // (the SNES leaf hardly comes up: thin paper over a flat spread)
        let lift = if flat_reader { 0.12 } else { 0.42 };
        // (and it lands flat: the roll's height comes off as it settles, no step at the end,
        // Roy 21-nov: page 1 stood taller than page 2 at the fold)
        let lift = if flat_reader { lift * (1.0 - e) } else { lift };
        let grow = |z: f32| 1.0 + lift * z / wide;
        let rise = |z: f32| 0.1 * z;
        // The page underneath darkens beside the free edge, where the leaf hangs over it.
        // the farthest the leaf reaches, at the roll
        let edge_x = x0 + lead_x + xs.iter().copied().fold(0.0f32, f32::max);
        // (a soft cast shadow, deepest half way when the leaf stands highest and gone when it
        // lies flat, both ways round: it hardly showed before, Roy 22-nov)
        let shade = (0.2 * (PI * e.clamp(0.0, 1.0)).sin() * ((edge_x - x0) / 60.0).clamp(0.0, 1.0)).max(0.0);
        // (one pixel a column: 16 wider bands overlapped where rounded and showed as stripes,
        // Roy 22-nov)
        let sx = edge_x.max(x0).round();
        for i in 0..56 {
            let f = i as f32 / 56.0;
            out.push(Draw::Rect { x: sx + i as f32, y: y0, w: 1.0, h: y1 - y0, colour: [0.0, 0.0, 0.0, shade * (1.0 - f) * (1.0 - f)] });
        }
        // The paper's own colour, for the back of the leaf where it curls over.
        // The cover has no paper of its own drawn: its inside is the manual's paper.
        let paper_of = |draws: &[Draw]| {
            draws
                .iter()
                .filter_map(|d| match d {
                    Draw::Rect { w, h, colour, .. } if colour[3] > 0.9 && *w > 40.0 => Some((*w * *h, *colour)),
                    _ => None,
                })
                .max_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(_, c)| c)
        };
        // The cover's inside is white card (Roy 19-nov: on a dark manual its back was as dark
        // as the page, so it did not seem to wrap round the manual as a page does).
        let paper = if a.cover { Some([1.0, 1.0, 1.0, 1.0]) } else { paper_of(&leaf).or_else(|| paper_of(&out)) };
        // Everything on the leaf is cut where the bend needs it, so paper and print bend as
        // one sheet; flat stretches stay whole, which keeps the draws few (Roy 18-nov: the
        // turn stuttered on the device with thousands of thin slices).
        // A piece is drawn flat and level, so it is cut until the bend across it and the step in
        // height to its neighbours stay under half a pixel.
        let pos = |u: f32, y: f32| {
            let (x, z, _) = at(u);
            let g = grow(z);
            (x, mid + (y - mid) * g - rise(z))
        };
        let cut = |a: f32, b: f32, y: f32, h: f32| -> Vec<f32> {
            let mut out = vec![a];
            let mut todo = vec![(a, b)];
            while let Some((p, q)) = todo.pop() {
                let m = (p + q) / 2.0;
                let ((xp, tp), (xq, tq), (xm, tm)) = (pos(p, y), pos(q, y), pos(m, y));
                let (bp, bq, bm) = (pos(p, y + h).1, pos(q, y + h).1, pos(m, y + h).1);
                // Each strip is drawn slanted from its left edge to its right, so only how far
                // the bend strays from a straight line inside it counts.
                let off = (xm - (xp + xq) / 2.0).abs() + (tm - (tp + tq) / 2.0).abs().max((bm - (bp + bq) / 2.0).abs());
                if off > 0.8 && q - p > 2.0 {
                    todo.push((m, q));
                    todo.push((p, m));
                } else {
                    out.push(q);
                }
            }
            out
        };
        let mut front: Vec<Draw> = Vec::new();
        let mut bleed: Vec<Draw> = Vec::new();
        for d in leaf.into_iter() {
            let (x, y, w, h) = match &d {
                Draw::Rect { x, y, w, h, .. }
                | Draw::Tint { x, y, w, h, .. }
                | Draw::Shade { x, y, w, h, .. }
                | Draw::Tex { x, y, w, h, .. }
                | Draw::Part { x, y, w, h, .. }
                | Draw::Turned { x, y, w, h, .. }
                | Draw::Slice { x, y, w, h, .. }
                | Draw::Light { x, y, w, h, .. } => (*x, *y, *w, *h),
                _ => continue,
            };
            let (ua, ub) = (x - x0, x + w - x0);
            // turned and light art keep their own shape, at their middle
            if matches!(d, Draw::Turned { .. } | Draw::Light { .. }) {
                let (cx, z, th) = at((ua + ub) / 2.0);
                if th.cos() <= 0.03 {
                    continue;
                }
                let (gw, g) = (w * th.cos(), grow(z));
                let (nx, ny, nh) = (cx - gw / 2.0, mid + (y - mid) * g - rise(z), h * g);
                front.push(match d {
                    // art turned on its side narrows along its own height
                    Draw::Turned { tex, alpha, turn, .. } if turn.sin().abs() > 0.7 => {
                        let (tw, th2) = (w * g, h * th.cos());
                        Draw::Turned { x: cx - tw / 2.0, y: mid + (y + h / 2.0 - mid) * g - rise(z) - th2 / 2.0, w: tw, h: th2, tex, alpha, turn }
                    }
                    Draw::Turned { tex, alpha, turn, .. } => Draw::Turned { x: nx, y: ny, w: gw, h: nh, tex, alpha, turn },
                    Draw::Light { tex, alpha, .. } => Draw::Light { x: nx, y: ny, w: gw, h: nh, tex, alpha },
                    _ => continue,
                });
                continue;
            }
            let cuts = cut(ua, ub, y, h);
            for k in cuts.windows(2) {
                let (pa, pb) = (k[0], k[1]);
                let (xa, _, ta) = at(pa);
                let (xb, _, tb) = at(pb);
                // the print shows faintly through the back of the leaf, mirrored
                let through = SHOW_THROUGH && ta.cos() < -0.03 && tb.cos() < -0.03 && xa - xb > 0.01;
                if !through && (ta.cos() <= 0.03 || tb.cos() <= 0.03 || xb - xa < 0.01) {
                    continue;
                }
                let ((_, ya), (_, yb)) = (pos(pa, y), pos(pb, y));
                let (ha, hb) = (pos(pa, y + h).1 - ya, pos(pb, y + h).1 - yb);
                let (fa, fb) = ((pa - ua) / w.max(0.001), (pb - ua) / w.max(0.001));
                let part = |uv: [f32; 4]| [uv[0] + uv[2] * fa, uv[1], uv[2] * (fb - fa), uv[3]];
                let whole = [0.0, 0.0, 1.0, 1.0];
                let (tex, colour, uv, flat) = match d {
                    Draw::Rect { colour, .. } => (TexId::WHITE, colour, whole, false),
                    Draw::Tex { tex, alpha, .. } => (tex, [1.0, 1.0, 1.0, alpha], whole, false),
                    Draw::Part { tex, alpha, uv, .. } => (tex, [1.0, 1.0, 1.0, alpha], uv, false),
                    Draw::Tint { tex, colour, .. } => (tex, colour, whole, false),
                    Draw::Shade { tex, colour, .. } => (tex, colour, whole, true),
                    Draw::Slice { tex, colour, uv, flat, .. } => (tex, colour, uv, flat),
                    _ => break,
                };
                if through {
                    // (in the reader only the print shows through, as faint as on the page the
                    // leaf lands as: no step when it lands, Roy 21-nov)
                    let in_reader = true;
                    if in_reader && matches!(d, Draw::Rect { .. }) {
                        continue;
                    }
                    let p = part(uv);
                    let mirrored = [p[0] + p[2], p[1], -p[2], p[3]];
                    let faint = [colour[0], colour[1], colour[2], colour[3] * if in_reader { 0.06 } else { 0.07 }];
                    bleed.push(Draw::Slice { x: xb, y: yb, w: xa - xb, h: hb, tex, colour: faint, uv: mirrored, flat, slant: [ya - yb, ha - hb] });
                    continue;
                }
                front.push(Draw::Slice { x: xa, y: ya, w: xb - xa, h: ha, tex, colour, uv: part(uv), flat, slant: [yb - ya, hb - ha] });
            }
        }
        let mut back: Vec<Draw> = Vec::new();
        let mut light: Vec<Draw> = Vec::new();
        // light and shade across the bend, and the back of the leaf where it has curled over
        let strips = (wide / 10.0).ceil() as usize;
        let sw = wide / strips as f32;
        for i in 0..strips {
            let (ua, ub) = (sw * i as f32, sw * (i + 1) as f32);
            let (xa, za, tha) = at(ua);
            let (xb, zb, _) = at(ub);
            let (left, right) = (xa.min(xb), xa.max(xb));
            if right - left < 0.05 {
                continue;
            }
            let _ = (za, zb);
            // slanted like the leaf's own strips, so the shade has no steps at the edges
            let ((_, ta), (_, tb)) = (pos(ua, y0), pos(ub, y0));
            let (ba, bb) = (pos(ua, y1).1, pos(ub, y1).1);
            let (lt, lb, rt, rb) = if xa <= xb { (ta, ba, tb, bb) } else { (tb, bb, ta, ba) };
            let strip = |colour: [f32; 4]| Draw::Slice {
                x: left,
                y: lt,
                w: right - left,
                h: lb - lt,
                tex: TexId::WHITE,
                colour,
                uv: [0.0, 0.0, 1.0, 1.0],
                flat: false,
                slant: [rt - lt, (rb - rt) - (lb - lt)],
            };
            let th = tha;
            if th.cos() <= 0.03 {
                if let Some(p) = paper {
                    // the back of the leaf, lit at the top of the roll, greyer where it lies flat
                    // (in the reader the back lands as bright as the page it becomes)
                    let k = if true { 1.0 - 0.1 * th.sin() } else { 0.9 + 0.08 * th.sin() };
                    let mut st = strip([p[0] * k, p[1] * k, p[2] * k, 1.0]);
                    // the manual's own back, where the leaf turned is the last one
                    if let (Some(tex), Draw::Slice { tex: t, colour, uv, .. }) = (LEAF_BACK.with(|b| b.get()), &mut st) {
                        *t = tex;
                        *colour = [k, k, k, 1.0];
                        *uv = [1.0 - ub / wide, 0.0, (ub - ua) / wide, 1.0];
                    }
                    back.push(st);
                }
                continue;
            }
            // facing the light a little as it lifts, then darker as it stands on edge
            let dark = 0.38 * th.sin().powf(2.2);
            let glow = 0.07 * (2.0 * th).sin().max(0.0) * (1.0 - th / FRAC_PI_2).max(0.0);
            if dark > 0.01 {
                light.push(strip([0.0, 0.0, 0.0, dark]));
            }
            if glow > 0.005 {
                light.push(strip([1.0, 1.0, 1.0, glow]));
            }
        }
        // Past the spine the leaf goes on round it to the back of the manual (Roy 21-nov: it let
        // go and was gone): what has gone round is hidden behind the spine, so the leaf slips
        // out of view there, and the cover comes in from there.
        // The reader's leaf opens out over the left edge instead (Roy 21-nov), what runs off the
        // screen is simply gone.
        let reader = READER.with(|r| r.get());
        // (the menu's leaf opens out over the left edge too and curls away behind, Roy 22-nov)
        let spine = |v: Vec<Draw>| v;
        let _ = reader;
        let mut curl: Vec<Draw> = Vec::new();
        if behind > 0.0 {
            // Round the spine to the back, rolling (Roy 22-nov: as the opening rolls): the open
            // leaf's free edge curls away under it and the curl runs to the spine, the paper
            // before it lying still; what has gone round the spine is behind the manual.
            let q = behind * behind * (2.2 - 1.2 * behind);
            let r = ROLL_R * 1.3;
            let mut flat = wide - (wide + r) * q;
            // (the menu's leaf too lies open off the screen, Roy 22-nov)
            if true {
                // The reader's leaf lies open off the screen: the curl runs fast while unseen and
                // takes its time over the strip left of the spine, so the leaf's edge is seen
                // going over the background into the manual (Roy 22-nov).
                let m = x0.max(2.0);
                let reach = if behind < 0.25 {
                    let k = behind / 0.25;
                    (wide + r) + (m - wide - r) * k
                } else {
                    m * (1.0 - (behind - 0.25) / 0.75)
                };
                flat = reach - r;
            }
            let edge = x0;
            let roll_one = |v: &Vec<Draw>, shade: bool| -> Vec<Draw> {
                let mut o = if flat > 0.0 { clip_x(v, edge - flat, edge) } else { Vec::new() };
                const STEPS: usize = 14;
                for i in 0..STEPS {
                    let (p1, p2) = (FRAC_PI_2 * i as f32 / STEPS as f32, FRAC_PI_2 * (i + 1) as f32 / STEPS as f32);
                    let (u1, u2) = (flat + r * p1, flat + r * p2);
                    if u2 <= 0.0 || u1 >= wide {
                        continue;
                    }
                    let (u1, u2) = (u1.max(0.0), u2.min(wide));
                    let (s0, s1) = (edge - u2, edge - u1);
                    let at = |u: f32| edge - flat - r * ((u - flat) / r).sin();
                    let (xa, xb) = (at(u2), at(u1).min(edge));
                    if xb <= xa + 0.01 {
                        continue;
                    }
                    let k = (xb - xa) / (s1 - s0).max(0.01);
                    let mut piece = clip_x(v, s0, s1);
                    scale_x(&mut piece, s0, k);
                    for d in piece.iter_mut() {
                        if let Draw::Rect { x, .. } | Draw::Tex { x, .. } | Draw::Part { x, .. } | Draw::Slice { x, .. } | Draw::Tint { x, .. } | Draw::Shade { x, .. } | Draw::Light { x, .. } | Draw::Turned { x, .. } = d {
                            *x += xa - s0;
                        }
                    }
                    let piece = clip_x(&piece, f32::MIN / 4.0, edge);
                    let any = !piece.is_empty();
                    o.extend(piece);
                    if shade && any {
                        // turning from the light as it curls away
                        let ph = (p1 + p2) / 2.0;
                        let a = 0.55 * ph.sin().powf(1.6);
                        o.push(Draw::Rect { x: xa, y: y0, w: xb - xa, h: y1 - y0, colour: [0.0, 0.0, 0.0, a] });
                        // the sheen where it starts to bend
                        let g = 0.16 * (-((ph - 0.35) / 0.18).powi(2)).exp();
                        if g > 0.005 {
                            o.push(Draw::Rect { x: xa, y: y0, w: xb - xa, h: y1 - y0, colour: [1.0, 1.0, 1.0, g] });
                        }
                    }
                }
                o
            };
            front = roll_one(&front, false);
            bleed = roll_one(&bleed, false);
            light = roll_one(&light, false);
            back = roll_one(&back, true);
            // the shade sits over the print that shows through too
            let (sh, paper): (Vec<Draw>, Vec<Draw>) = back.into_iter().partition(|d| matches!(d, Draw::Rect { colour, .. } if colour[3] < 0.99));
            back = paper;
            curl = sh;
            // the curl's rim, where the paper turns out of sight
            let rim = edge - flat - r;
            if rim < edge - 1.0 && !back.is_empty() {
                curl.push(Draw::Rect { x: rim, y: y0, w: 1.0, h: y1 - y0, colour: [0.0, 0.0, 0.0, 0.35] });
            }
        }
        out.extend(spine(front));
        let front_end = out.len();
        out.extend(spine(light));
        // The part curled back over casts its shadow on the flat part of the same leaf, beside
        // its free edge (Roy 22-nov); the curled part itself is drawn over it next.
        {
            let (fx, _, th) = at(wide);
            let k = 0.2 * (PI * e.clamp(0.0, 1.0)).sin();
            if th > FRAC_PI_2 && k > 0.004 {
                let fx = fx.round();
                for i in 0..36 {
                    let x = fx - 1.0 - i as f32;
                    if x < x0 {
                        break;
                    }
                    let f = i as f32 / 36.0;
                    out.push(Draw::Rect { x, y: y0, w: 1.0, h: y1 - y0, colour: [0.0, 0.0, 0.0, k * (1.0 - f) * (1.0 - f)] });
                }
            }
        }
        out.extend(spine(back));
        // the cover's inside is plain paper; a page's print shows through faintly
        // (in the reader: the cover's inside is blank too, the leaf's back then plain paper)
        let blank_back = reader && (blank_inside || LEAF_BACK.with(|b| b.get()).is_none());
        if !a.cover && !blank_back {
            out.extend(spine(bleed));
        }
        out.extend(curl);
        let front_tail = out.len() - front_end;
        // SNES: the leaf coming down casts its soft shadow on the page it lands on, beside its
        // free edge, under the leaf (Roy 27-nov: page 3 must shade page 1).
        if FLAT.with(|f| f.get()) {
            let (mut lo, mut hi) = (f32::MAX, f32::MIN);
            for d in &out[hinge_at..] {
                if let Draw::Slice { x, w, colour: [_, _, _, a], .. } | Draw::Tex { x, w, alpha: a, .. } | Draw::Part { x, w, alpha: a, .. } = skip_staple(d) {
                    if *a > 0.5 && *w > 0.5 {
                        lo = lo.min(*x);
                        hi = hi.max(*x + *w);
                    }
                }
            }
            let k = 0.2 * (PI * e.clamp(0.0, 1.0)).sin();
            if lo < hi && k > 0.004 {
                let mut cast = Vec::new();
                for i in 0..36 {
                    let f = i as f32 / 36.0;
                    let x = if forward { lo.round() - 1.0 - i as f32 } else { hi.round() + i as f32 };
                    cast.push(Draw::Rect { x, y: y0, w: 1.0, h: y1 - y0, colour: [0.0, 0.0, 0.0, k * (1.0 - f) * (1.0 - f)] });
                }
                out.splice(hinge_at..hinge_at, cast);
            }
        }
        if let Some((sh, left, sx)) = side_shadow {
            let (mut lo, mut hi) = (f32::MAX, f32::MIN);
            for d in &out[hinge_at..] {
                if let Draw::Slice { x, w, colour: [_, _, _, a], .. } | Draw::Tex { x, w, alpha: a, .. } | Draw::Part { x, w, alpha: a, .. } = skip_staple(d) {
                    if *a > 0.5 && *w > 0.5 {
                        lo = lo.min(*x);
                        hi = hi.max(*x + *w);
                    }
                }
            }
            if lo < hi {
                let cut = if left { clip_x(&sh, lo - 6.0, sx) } else { clip_x(&sh, sx, hi + 6.0) };
                out.splice(hinge_at..hinge_at, cut);
            }
        }
        if let Some((hx, hy0, hy1, land)) = hinge {
            // Over the leaf as long as it has not come over the spine (it lies in the fold
            // there), then under it, so it covers them only where it really is; back over it
            // once it has landed (Roy 22-nov: they went while the leaf was beside the spine).
            let crossed = out[hinge_at..].iter().any(|d| match skip_staple(d) {
                Draw::Slice { x, w, colour: [_, _, _, a], .. } | Draw::Tex { x, w, alpha: a, .. } | Draw::Part { x, w, alpha: a, .. } if *a > 0.5 && *w > 0.5 => {
                    if forward { *x < hx - 2.0 } else { *x + *w > hx + 2.0 }
                }
                _ => false,
            });
            let ha = if crossed { land.clamp(0.0, 1.0) } else { 1.0 };
            let ua = 1.0 - ha;
            // The fold's shade and sheen reach 46 px to both sides of the spine: where the cover
            // or the back lies alone, the empty side showed them as a light glow over the game
            // (Roy 29-nov). They are cut to where paper is.
            // (all the paper, under the leaf too: cut to the leaf alone, the shade went off the
            // page it does not cover while the leaf lay on the other, Roy 29-nov)
            let (mut plo, mut phi) = (f32::MAX, f32::MIN);
            for d in &out[..] {
                if let Draw::Slice { x, w, colour: [_, _, _, a], .. } | Draw::Tex { x, w, alpha: a, .. } | Draw::Part { x, w, alpha: a, .. } = skip_staple(d) {
                    if *a > 0.5 && *w > 0.5 {
                        plo = plo.min(*x);
                        phi = phi.max(*x + *w);
                    }
                }
            }
            let fold = |v: &mut Vec<Draw>, a: f32| {
                let mut f = Vec::new();
                fold_shade(&mut f, hx, hy0, hy1, a);
                if plo < phi {
                    f = clip_x(&f, plo, phi);
                }
                v.extend(f);
            };
            if ua > 0.01 && hy0 < hy1 {
                let mut u = Vec::new();
                fold(&mut u, ua);
                out.splice(hinge_at..hinge_at, u);
            }
            // SNES spread: right of the spine the leaf lies flat in the fold while it turns: the
            // shade stays on that flat part, under the part that curls over it (Roy 4-dec: it
            // went for a few frames; laid over the whole leaf it lay on the paper in the air).
            let flat_to = x0 + fold_u;
            if split.is_some() && ua > 0.01 && hy0 < hy1 && flat_to > hx + 1.0 {
                let mut f = Vec::new();
                fold_shade(&mut f, hx, hy0, hy1, ua);
                let at = out.len() - front_tail;
                out.splice(at..at, clip_x(&f, hx, flat_to));
            }
            if ha > 0.01 && hy0 < hy1 {
                // (the closed cover keeps its own edge shade: the fold's laid over it darkened
                // the edge at once as the cover began to open, Roy 4-dec)
                if !(cover_hinge && forward && !crossed) {
                    fold(&mut out, ha);
                }
            }
            // The staples (Roy 5-dec): seen as long as no turning leaf lies over them, gone while
            // it does, back once it has gone over them; only where the page has them.
            let (mut left, mut right) = (false, false);
            for d in &out[hinge_at..] {
                if let Draw::Slice { x, w, colour: [_, _, _, a], .. } | Draw::Tex { x, w, alpha: a, .. } | Draw::Part { x, w, alpha: a, .. } = skip_staple(d) {
                    if *a > 0.5 && *w > 0.5 {
                        left |= *x < hx - 2.0;
                        right |= *x + *w > hx + 3.0;
                    }
                }
            }
            let over = left && right;
            let has = if crossed { hinge_after && STAPLES_ON.with(|s| s.get()) } else { a.leaving_staples };
            if has && !over && hy0 < hy1 {
                // (the closed cover's own staples, where and as they lay: the inside pair two
                // pixels left of them made them jump as the cover opened, Roy 4-dec)
                if cover_hinge && forward && !crossed {
                    staple_crown(&mut out, hx + 1.0, hy0, hy1 - hy0, 1.0);
                } else {
                    staple_pair(&mut out, hx - 1.0, hy0, hy1 - hy0, 1.0);
                }
            }
        }
        if let Some((bx, by0, by1, ba)) = back_crown {
            if ba > 0.01 && by0 < by1 {
                staple_crown(&mut out, bx, by0, by1 - by0, ba);
            }
        }
        out
    }
}

/// The manual's cover over the page (Roy 18-nov, after the Game Boy manuals, the neutral
/// black one): black, a white band at the spine with the title running up it, and
/// INSTRUCTION MANUAL low on the right. It lies where the page's paper lies.
pub(super) fn cover_of(page: &[Draw], game: bool) -> Vec<Draw> {
    cover_of_tail(page, game, TAIL_COVER)
}

pub(super) fn cover_of_tail(page: &[Draw], game: bool, tail: usize) -> Vec<Draw> {
    let Some((_, px, y, px1, h)) = page
        .iter()
        .filter_map(|d| match d {
            Draw::Rect { x, y, w, h, colour } if colour[3] > 0.9 => Some((*w * *h, *x, *y, *x + *w, *h)),
            _ => None,
        })
        .max_by(|a, b| a.0.total_cmp(&b.0))
    else {
        return Vec::new();
    };
    let x0 = px - PAPER_ROUND;
    let w = px1 - x0;
    let own = if tail == TAIL_RA_COVER { RA_COVER.with(|c| c.get()) } else { None };
    let mut out = match game.then(|| GAME_COVER.with(|c| c.get())).flatten().or(own) {
        Some((tex, _, _, _)) => vec![Draw::Tex { x: x0, y, w, h, tex, alpha: 1.0 }],
        None => with_book(|book| match book_tail(book, tail) {
            Some((tex, _, _)) => {
                let mut out = Vec::new();
                // (the achievements manual's own cover, when its game has no art: the same, Roy 26-nov)
                if tail == TAIL_COVER || tail == TAIL_RA_COVER {
                    // The main cover (Roy 26-nov): the spine band and white ink printed over
                    // the current wallpaper, which lies under the card right of the band
                    // (black when Wallpaper is Off).
                    let bx = x0 + COVER_BAND;
                    match WALL.with(|c| c.get()) {
                        Some((ground, _)) => {
                            let u = Canvas { w: w - COVER_BAND, h }.cover(OUT_W as f32, OUT_H as f32);
                            out.push(Draw::Part { x: bx, y, w: px1 - bx, h, tex: ground, alpha: 1.0, uv: u });
                        }
                        None => rect(&mut out, bx, y, px1 - bx, h, [0.0, 0.0, 0.0, 1.0]),
                    }
                }
                out.push(Draw::Tex { x: x0, y, w, h, tex, alpha: 1.0 });
                out
            }
            None => vec![Draw::Rect { x: x0, y, w, h, colour: [0.17, 0.16, 0.17, 1.0] }],
        }),
    };
    // One staple look for every cover, the game manuals' and the menu manual's alike.
    cover_staples(&mut out, x0, y, h);
    out
}

/// The spine band's width on the main cover (tools/manual_cover.py BAND).
pub(super) const COVER_BAND: f32 = 80.0;

/// The staples seen from the cover (Roy 21-nov): their backs lie along the spine's fold, a
/// glint of wire at the very edge, the card pressed in a little beside each, where the pages'
/// staples are (a quarter of the page from the top and the bottom).
pub(super) fn cover_staples(out: &mut Vec<Draw>, x0: f32, y0: f32, h: f32) {
    // as the SNES cover's: the straight smooth staple
    staple_crown(out, x0.round() + 1.0, y0, h, 1.0);
}

/// The box around everything drawn.
pub(super) fn bounds(draws: &[Draw]) -> Option<(f32, f32, f32, f32)> {
    let mut b: Option<(f32, f32, f32, f32)> = None;
    for d in draws {
        // (a staple lies on the paper's edge; it is not part of the sheet's box)
        if is_staple_draw(d) && !FLAT.with(|f| f.get()) {
            continue;
        }
        let (x, y, w, h) = match d {
            Draw::Rect { x, y, w, h, .. }
            | Draw::Tint { x, y, w, h, .. }
            | Draw::Slice { x, y, w, h, .. }
            | Draw::Shade { x, y, w, h, .. }
            | Draw::Tex { x, y, w, h, .. }
            | Draw::Part { x, y, w, h, .. }
            | Draw::Turned { x, y, w, h, .. }
            | Draw::Light { x, y, w, h, .. } => (*x, *y, *w, *h),
            _ => continue,
        };
        b = Some(match b {
            None => (x, y, x + w, y + h),
            Some((a, b0, c, e)) => (a.min(x), b0.min(y), c.max(x + w), e.max(y + h)),
        });
    }
    b
}

/// The soft shadow of the page being turned: a band sweeping across the paper, the way the
/// leaf goes, fading as it lands.
pub(super) fn turn_shadow(canvas: Canvas, top: f32, turn_x: f32, alpha: f32) -> Vec<Draw> {
    let mut out = Vec::new();
    let strength = (1.0 - alpha) * 0.22;
    if strength <= 0.01 || turn_x == 0.0 {
        return out;
    }
    let w = canvas.w;
    let k = (turn_x.abs() / TURN_PX).clamp(0.0, 1.0);
    // Forward: the leaf's edge travels right to left; back: left to right.
    let edge = if turn_x > 0.0 { w * k } else { w * (1.0 - k) };
    let band = 36.0;
    for i in 0..12 {
        let f = i as f32 / 12.0;
        let a = strength * (1.0 - f) * (1.0 - f);
        let x = if turn_x > 0.0 { edge + f * band } else { edge - (f + 1.0 / 12.0) * band };
        out.push(Draw::Rect { x: x.round(), y: top, w: (band / 12.0).ceil(), h: OUT_H as f32 - top, colour: [0.0, 0.0, 0.0, a] });
    }
    out
}

thread_local! {
    /// Drawing the page behind (its print showing through), not the page itself.
    pub(super) static GHOST: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// This page has the real page behind it: no stand-in print on the paper.
    pub(super) static NO_WEAR: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    pub(super) static MOVED: std::cell::Cell<(f32, f32, f32)> = const { std::cell::Cell::new((0.0, 0.0, 1.0)) };
    /// The menu's wallpaper and canvas as last drawn, for the main cover to print on.
    pub(super) static WALL: std::cell::Cell<Option<(TexId, Canvas)>> = const { std::cell::Cell::new(None) };
    pub(super) static GAME_COVER: std::cell::Cell<Option<(TexId, u32, u32, bool)>> = const { std::cell::Cell::new(None) };
    /// The achievements manual's cover made from the game's logo and picture.
    pub(super) static RA_COVER: std::cell::Cell<Option<(TexId, u32, u32, bool)>> = const { std::cell::Cell::new(None) };
    pub(super) static PRINTED: std::cell::RefCell<Vec<Draw>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Draws the app prints on the next menu page itself (the achievements box's tally), so they
/// turn and slide with the page's words instead of fading out (Roy 19-nov).
/// The open game's manual cover (Roy 19-nov), once fetched and uploaded: the manual shows it
/// the first time it is opened over that game. `None` when the game changes.
pub fn set_ra_cover(cover: Option<(TexId, u32, u32)>) {
    RA_COVER.with(|c| c.set(cover.map(|(t, w, h)| (t, w, h, false))));
}

pub fn set_game_cover(cover: Option<(TexId, u32, u32)>) {
    GAME_COVER.with(|c| c.set(cover.map(|(t, w, h)| (t, w, h, false))));
}

/// The game cover, if there is one (shown every time the manual opens over the game).
pub(super) fn game_cover_unseen() -> Option<(TexId, u32, u32)> {
    GAME_COVER.with(|c| c.get().map(|(t, w, h, _)| (t, w, h)))
}

pub(super) fn game_cover_seen() {
    GAME_COVER.with(|c| c.set(c.get().map(|(t, w, h, _)| (t, w, h, true))));
}

pub fn book_print(draws: Vec<Draw>) {
    PRINTED.with(|p| *p.borrow_mut() = draws);
}

/// How far the manual's words are moved and faded this frame, for what the app draws on
/// the page itself (the achievements counts): dx, dy, alpha.
pub fn book_moved() -> (f32, f32, f32) {
    MOVED.with(|c| c.get())
}

