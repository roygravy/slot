use super::*;

// ---------------------------------------------------------------------------------------------
// The manual for every other page: the same paper, header, rows, footer and thumb tabs as the
// settings pages, for the pages drawn elsewhere (cheats, lists, about, buttons...).

thread_local! {
    pub(super) static BOOK: std::cell::RefCell<Vec<(TexId, u32, u32)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// The manual's faces once uploaded, for pages that do not get the quick menu's faces.
pub fn set_book_faces(faces: Vec<(TexId, u32, u32)>) {
    BOOK.with(|b| *b.borrow_mut() = faces);
}

pub(super) fn with_book<R>(f: impl FnOnce(&[(TexId, u32, u32)]) -> R) -> R {
    BOOK.with(|b| f(&b.borrow()))
}

/// What a page's header says after its chapter number.
#[derive(Copy, Clone)]
pub enum BookHead {
    /// A menu row's name, in the label caps.
    Row(QuickRow),
    /// A face of the page's own, as tall as a row's.
    Face((TexId, u32, u32)),
    None,
}

/// What stands at the right end of a row.
#[derive(Copy, Clone)]
pub enum BookValue {
    None,
    /// Words, with the row face's padding.
    Text((TexId, u32, u32)),
    /// A switch, or any icon, centred on the row.
    Icon((TexId, u32, u32)),
    /// A check box (its off and on faces), on or off, and a key of its own for its animation.
    Check([(TexId, u32, u32); 2], bool, usize),
}

pub struct BookPage {
    pub canvas: Canvas,
    /// The theme's ink; the manual picks its paper from it.
    pub ink: Ink,
    pub chapter: Option<usize>,
    pub head: BookHead,
    /// Over a game the thumb tab 8 is the open one.
    pub over_game: bool,
    pub now: u64,
    /// Which page this is (any number of its own) and how deep it lies, for the page turn.
    pub key: usize,
    pub depth: usize,
    /// Tabs under the header: the rows start lower.
    pub tabbed: bool,
    /// Which screen of a page that runs over more than one (Buttons): each is a page of its
    /// own in the manual's page numbers.
    pub sheet: usize,
}

/// Where a page's words start in the draw list, and how they move this frame.
pub struct BookCtx {
    pub(super) start: usize,
    /// Where the paper starts: the whole manual comes up from below as it opens.
    pub(super) paper: usize,
    pub(super) motion: Motion,
}

impl BookPage {
    pub fn ink(&self) -> Ink {
        theme::book(self.ink)
    }

    fn ox(&self) -> f32 {
        self.canvas.centred(OUT_W as f32).round()
    }

    /// The left margin, the right margin.
    pub fn margins(&self) -> (f32, f32) {
        (self.ox() + BOOK_M, self.ox() + BOOK_R)
    }

    pub const ROWS: usize = BOOK_ROWS;
    pub const PITCH: f32 = BOOK_PITCH;
    pub const TOP: f32 = BOOK_ROWS_TOP;
    pub const FOOT: f32 = BOOK_FOOT_RULE;
    pub const INSET: f32 = BOOK_IN;
    pub const M: f32 = BOOK_M;
    pub const R: f32 = BOOK_R;
    pub const HEAD: f32 = BOOK_HEAD_RULE;
    pub const LINE_BASE: f32 = BOOK_LINE_BASE;
    pub const HELP_BASE: f32 = BOOK_HELP_BASE;
    pub const TABBED_TOP: f32 = BOOK_TABBED_TOP;
    pub const FOOT_LINE: f32 = BOOK_FOOT_LINE;

    /// The paper and the header; the page then draws its words.
    pub fn begin(&self, out: &mut Vec<Draw>) -> BookCtx {
        let ink = self.ink();
        if !self.over_game {
            book_veil(out, self.canvas, shelf_veil(self.now));
        }
        let paper = out.len();
        book_paper(out, self.canvas, ink, 0.0, true, 1.0);
        let motion = motion_for(self.key, None, self.depth, self.over_game, 0.0, 0.0, self.now);
        let start = out.len();
        self.draw_header(out);
        BookCtx { start, paper, motion }
    }

    /// The paper's rectangle: where a page that fills it (the manual's scans) is laid.
    pub fn paper(&self) -> (f32, f32, f32, f32) {
        let ox = self.ox();
        let inset = book_inset();
        (ox + PAPER_L + inset, PAPER_T, PAPER_R - PAPER_L - 2.0 * inset, PAPER_B - PAPER_T)
    }

    /// The spine's shade over a scan that fills the paper, so it bends into the binding too.
    pub fn spine_over(&self, out: &mut Vec<Draw>) {
        let (x, y, w, h) = self.paper();
        if READER.with(|r| r.get()) && FLAT.with(|f| f.get()) && NARROW.with(|n| n.get()) == 0 {
            let mid = (x + w / 2.0).round();
            fold_shade(out, mid, y, y + h, 1.0);
            if staples_here() {
                staple_pair(out, mid - 1.0, y, h, 1.0);
            }
            return;
        }
        // Shaded right into the round corners: the scan's own corners are cut round.
        spine_shade(out, x, y, y + h, true, 1.0, false);
        // the manual's staples over the scan too, where the page has them, in its own
        // holes (Roy 5-dec)
        if staples_here() {
            let (dx, dy) = STAPLE_SHIFT.with(|s| s.get());
            staple_pair(out, x + 1.0 + dx, y + dy, h, 1.0);
        }
    }

    /// The manual's cover as a page of its own (the Instructions reader opens on it).
    pub fn reader_cover(&self, out: &mut Vec<Draw>) {
        let cx = self.begin_bare(out);
        let (px, py, pw, ph) = self.paper();
        out.extend(cover_of(&[Draw::Rect { x: px + PAPER_ROUND, y: py, w: pw - PAPER_ROUND, h: ph, colour: [1.0, 1.0, 1.0, 1.0] }], true));
        self.finish_bare(out, cx);
    }

    /// The RetroAchievements manual's cover as a page of its own.
    pub fn reader_ra_cover(&self, out: &mut Vec<Draw>) {
        let cx = self.begin_bare(out);
        let (px, py, pw, ph) = self.paper();
        out.extend(cover_of_tail(&[Draw::Rect { x: px + PAPER_ROUND, y: py, w: pw - PAPER_ROUND, h: ph, colour: [1.0, 1.0, 1.0, 1.0] }], false, TAIL_RA_COVER));
        self.finish_bare(out, cx);
    }

    /// The RetroAchievements manual's black back, the RA mark low in the middle.
    pub fn reader_ra_back(&self, out: &mut Vec<Draw>) {
        let cx = self.begin_bare(out);
        let (px, py, pw, ph) = self.paper();
        out.extend(cover_of_tail(&[Draw::Rect { x: px + PAPER_ROUND, y: py, w: pw - PAPER_ROUND, h: ph, colour: [1.0, 1.0, 1.0, 1.0] }], false, TAIL_RA_BACK));
        self.finish_bare(out, cx);
    }

    /// The SNES manual's cover (`back` false) or back: the real scan, one page wide.
    pub fn reader_narrow(&self, out: &mut Vec<Draw>, tex: Option<(TexId, u32, u32)>, alpha: f32, back: bool) {
        let cx = self.begin_bare(out);
        let (px, py, pw, ph) = self.paper();
        let x = if back { px + pw / 2.0 } else { px };
        // While the scan is still coming, a ghost of a cover breathes on the paper, as the
        // pages' text lines do (Roy 21-nov); the scan fades in over it.
        if alpha < 1.0 {
            let ink = self.ink();
            let breathe = 0.5 + 0.5 * (self.now as f32 / 520.0).sin();
            let c = [ink.dim[0], ink.dim[1], ink.dim[2], 0.22 * (1.0 - alpha) * (0.55 + 0.45 * breathe)];
            let w = pw / 2.0;
            let mut block = |bx: f32, by: f32, bw: f32, bh: f32| {
                out.push(Draw::Rect { x: (x + bx).round(), y: (py + by).round(), w: bw.round(), h: bh.round(), colour: c });
            };
            if back {
                block(w * 0.4, ph * 0.70, w * 0.2, w * 0.2);
                block(w * 0.18, ph * 0.70 + w * 0.2 + 16.0, w * 0.64, 6.0);
                block(w * 0.32, ph * 0.70 + w * 0.2 + 30.0, w * 0.36, 6.0);
            } else {
                block(24.0, 28.0, w - 48.0, ph * 0.40);
                block(w * 0.3, ph * 0.62, w * 0.4, 8.0);
                block(24.0, ph - 70.0, 30.0, 30.0);
                block(w - 24.0 - w * 0.42, ph - 52.0, w * 0.42, 14.0);
            }
        }
        if let Some(tex) = tex {
            out.push(Draw::Tex { x: x.round(), y: py.round(), w: tex.1 as f32, h: tex.2 as f32, tex: tex.0, alpha });
        }
        if back {
            staple_crown(out, px + pw - 3.0, py, ph, 1.0);
        } else {
            let (x, y, _, h) = self.paper();
            spine_shade(out, x, y, y + h, true, 1.0, false);
            staple_crown(out, x + 1.0, y, h, 1.0);
        }
        self.finish_bare(out, cx);
    }

    /// The manual's back: the plain card the cover is printed on, the staples at the spine.
    pub fn reader_back(&self, out: &mut Vec<Draw>) {
        let cx = self.begin_bare(out);
        let (px, py, pw, ph) = self.paper();
        let x0 = px;
        out.push(Draw::Rect { x: x0, y: py, w: pw, h: ph, colour: [0.17, 0.16, 0.17, 1.0] });
        if staples_here() {
            cover_staples(out, x0, py, ph);
        }
        self.finish_bare(out, cx);
    }

    /// The paper alone, for a page that fills it (the manual's scans): no header.
    pub fn begin_bare(&self, out: &mut Vec<Draw>) -> BookCtx {
        let paper = out.len();
        book_paper(out, self.canvas, self.ink(), 0.0, true, 1.0);
        let motion = motion_for(self.key, None, self.depth, self.over_game, 0.0, 0.0, self.now);
        let start = out.len();
        BookCtx { start, paper, motion }
    }

    /// As `finish`, for a page that fills the paper: no foot, no legend.
    pub fn finish_bare(&self, out: &mut Vec<Draw>, cx: BookCtx) {
        let words: Vec<Draw> = out.drain(cx.start..).collect();
        if cx.motion.turn_alpha < 1.0 {
            out.extend(turn_shadow(self.canvas, 0.0, cx.motion.turn_x, cx.motion.turn_alpha));
        }
        let at = out.len();
        out.extend(words);
        shift(&mut out[at..], cx.motion.turn_x, 0.0, cx.motion.turn_alpha);
        MOVED.with(|c| c.set((cx.motion.turn_x.round(), 0.0, cx.motion.turn_alpha)));
        if self.now != 0 {
            shift(&mut out[cx.paper..], cx.motion.paper_x, cx.motion.paper_y, 1.0);
            let mut page: Vec<Draw> = out.drain(cx.paper..).collect();
            let kind = NARROW.with(|n| n.get());
            if kind != 0 {
                // one page wide: half of the paper, centred (the other half is not there)
                // (the paper has already been moved as the manual comes in: cut where it is now)
                let (px, _, pw, _) = self.paper();
                let mid = px + pw / 2.0 + cx.motion.paper_x.round();
                // (the paper is already one page wide: its shadow reaches past the cut and is
                // kept whole, corners and all; Roy 22-nov: the closed manual missed it there)
                let is_dark = |d: &Draw| matches!(d, Draw::Rect { w, colour, .. } if *w > 100.0 && colour[3] < 0.1 && colour[0] < 0.01);
                let dark: Vec<Draw> = page.iter().filter(|d| is_dark(d)).cloned().collect();
                let rest: Vec<Draw> = page.into_iter().filter(|d| !is_dark(d)).collect();
                if kind == 1 {
                    page = clip_x(&rest, f32::MIN / 4.0, mid);
                    page.splice(0..0, dark);
                    shift(&mut page, pw / 4.0, 0.0, 1.0);
                } else {
                    page = clip_x(&rest, mid, f32::MAX / 4.0);
                    page.splice(0..0, dark);
                    shift(&mut page, -pw / 4.0, 0.0, 1.0);
                }
            }
            let m = cx.motion;
            tilted(out, page_turn(page), m.tilt, self.canvas.w * 0.5 + m.paper_x, m.paper_y + self.canvas.h * 0.5);
        }
    }

    /// The page's number printed small at (`right`, `bottom`): in a block of ink, or plain.
    pub fn badge(&self, out: &mut Vec<Draw>, right: f32, bottom: f32, boxed: bool) {
        let Some(c) = self.page_number() else { return };
        let ink = self.ink();
        with_book(|book| {
            let s = page_text(c);
            let nw = number_width(book, &s);
            let (bw, bh) = (nw + 16.0, 24.0);
            let (bx, by) = (right - bw, bottom - bh);
            // The digits' ink sits a little low in their face: up, to sit in the middle.
            let y = (by + bh / 2.0 - row_cap_centre()).round() - 2.0;
            if boxed {
                rect(out, bx, by, bw, bh, ink.bar);
                draw_number(out, book, &s, bx + 8.0, y, ink.on_bar);
            } else {
                rect(out, bx, by, bw, bh, fade(ink.wash, 0.85));
                draw_number(out, book, &s, bx + 8.0, y, ink.text);
            }
        });
    }

    fn draw_header(&self, out: &mut Vec<Draw>) {
        let ink = self.ink();
        let (m, r) = self.margins();
        let base = row_baseline();
        let head_base = BOOK_HEAD_RULE - 8.0;
        with_book(|book| {
            // The manual's head is the name alone, in red (no section number, no tabs).
            let hx = self.ox() + MANUAL_LEFT;
            match self.head {
                BookHead::Row(row) => {
                    if let Some(&(tex, w, h)) = book.get(book_heads() + row.index()) {
                        tint(out, tex, hx - 1.0, head_base - BOOK_LINE_BASE, w, h, MANUAL_RED);
                    }
                }
                BookHead::Face((tex, w, h)) => {
                    tint(out, tex, hx - MENU_PAD as f32, head_base - base, w, h, MANUAL_RED)
                }
                BookHead::None => {}
            }
        });
        // The head rule runs as far as the foot rule, out to the page number (Roy 20-nov).
        rect(out, self.ox() + MANUAL_LEFT, BOOK_HEAD_RULE, MANUAL_RIGHT - MANUAL_LEFT, 4.0, ink.text);
    }

    /// This page's section number: the row it was opened from, else its chapter.
    pub fn path(&self) -> Option<String> {
        match self.head {
            BookHead::Row(row) => book_row_number(row).or_else(|| self.chapter.map(chapter_text)),
            _ => self.chapter.map(chapter_text),
        }
    }

    /// This page's number in the manual, at the foot's right.
    pub fn page_number(&self) -> Option<usize> {
        book_page_of(&self.path()?, self.sheet)
    }

    /// The number of the `i`th row of this page's own list: "8.3.1".
    pub fn sub_number(&self, i: usize) -> String {
        match self.path() {
            Some(p) => format!("{p}.{}", i + 1),
            None => format!("{}.", i + 1),
        }
    }

    /// The top of the `i`th row on screen.
    pub fn row_top(&self, i: usize) -> f32 {
        let top = if self.tabbed { BOOK_TABBED_TOP } else { BOOK_ROWS_TOP };
        top + BOOK_PITCH * i as f32
    }

    /// The tab row under the header, the open one a block of ink: faces as `book_tab_face`.
    pub fn tabs(&self, out: &mut Vec<Draw>, tabs: &[(TexId, u32, u32)], lit: usize) {
        let ink = self.ink();
        let (m, r) = self.margins();
        let widths: Vec<u32> = tabs.iter().map(|t| t.1).collect();
        for (i, (&(tex, w, h), (x, cell))) in tabs.iter().zip(tab_cells(&widths, m, r)).enumerate() {
            let colour = if i == lit {
                rect(out, x, BOOK_TABS_Y, cell, BOOK_TABS_H, ink.bar);
                ink.on_bar
            } else {
                ink.dim
            };
            tint(out, tex, (x + (cell - w as f32) / 2.0 - 1.0).round(), BOOK_TABS_Y, w, h, colour);
        }
    }

    /// One numbered row: the block of ink when chosen, the number, the name, dot leaders and
    /// the value at the right margin. `faded` greys a row that takes no input.
    #[allow(clippy::too_many_arguments)]
    pub fn row(
        &self,
        out: &mut Vec<Draw>,
        cx: &BookCtx,
        i: usize,
        number: &str,
        name: Option<(TexId, u32, u32)>,
        lit: bool,
        faded: bool,
        value: BookValue,
    ) {
        let ink = self.ink();
        let (m, r) = self.margins();
        let row_top = self.row_top(i);
        if lit {
            let y = glide(row_top, cx.motion.turning, self.now);
            rect(out, m, y, r - m, BOOK_PITCH, ink.bar);
        }
        let centre = row_cap_centre();
        let y = (row_top + BOOK_PITCH / 2.0 - centre).round();
        let a = if faded { 0.45 } else { 1.0 };
        let colour = fade(if lit { ink.on_bar } else { ink.text }, a);
        let grey = fade(if lit { fade(ink.on_bar, 0.7) } else { ink.dim }, a);
        let pad = MENU_PAD as f32;
        with_book(|book| {
            draw_number(out, book, number, m + BOOK_IN, y, grey);
            let name_x = self.ox() + BOOK_NAME_X.max(BOOK_M + BOOK_IN + number_width(book, number) + 14.0);
            let mut end = name_x;
            if let Some((tex, w, h)) = name {
                tint(out, tex, name_x - pad, y, w, h, colour);
                end = name_x + w as f32 - 2.0 * pad;
            }
            let right = r - BOOK_IN;
            let start = match value {
                BookValue::None => None,
                BookValue::Text((tex, w, h)) => {
                    let x = right + pad - w as f32;
                    tint(out, tex, x, y, w, h, colour);
                    Some(x + pad)
                }
                BookValue::Icon((tex, w, h)) => {
                    let x = right - w as f32;
                    tint(out, tex, x, (row_top + BOOK_PITCH / 2.0 - h as f32 / 2.0).round(), w, h, colour);
                    Some(x)
                }
                BookValue::Check(faces, on, key) => {
                    let x = right - faces[0].1 as f32;
                    check_box(out, key, on, faces, x, row_top + BOOK_PITCH / 2.0, colour, self.now);
                    Some(x)
                }
            };
            if let Some(s) = start {
                let dots = if lit { fade(ink.on_bar, 0.6) } else { fade(ink.dim, 0.8) };
                leaders(out, book, end + 8.0, s - 8.0, y + row_baseline(), fade(dots, a));
            }
        });
    }

    /// Words of the page's own, white, tinted in the ink (or grey when `dim`).
    pub fn text(&self, out: &mut Vec<Draw>, f: (TexId, u32, u32), x: f32, y: f32, dim: bool) {
        let ink = self.ink();
        tint(out, f.0, x, y, f.1, f.2, if dim { ink.dim } else { ink.text });
    }

    /// The footer and legend; the page's words turn in, the thumb tabs and legend stay.
    pub fn finish(
        &self,
        out: &mut Vec<Draw>,
        cx: BookCtx,
        help: Option<(TexId, u32, u32)>,
        legend: &[(TexId, u32)],
    ) {
        let ink = self.ink();
        let words: Vec<Draw> = out.drain(cx.start..).collect();
        if cx.motion.turn_alpha < 1.0 {
            out.extend(turn_shadow(self.canvas, 0.0, cx.motion.turn_x, cx.motion.turn_alpha));
        }
        let at = out.len();
        out.extend(words);
        shift(&mut out[at..], cx.motion.turn_x, 0.0, cx.motion.turn_alpha);
        MOVED.with(|c| c.set((cx.motion.turn_x.round(), 0.0, cx.motion.turn_alpha)));
        book_foot(out, self.canvas, ink, self.page_number(), help, legend);
        // A page drawn without a clock (now 0) stays where it lies: it cannot come up.
        if self.now != 0 {
            shift(&mut out[cx.paper..], cx.motion.paper_x, cx.motion.paper_y, 1.0);
            let page: Vec<Draw> = out.drain(cx.paper..).collect();
            let m = cx.motion;
            tilted(out, page_turn(page), m.tilt, self.canvas.w * 0.5 + m.paper_x, m.paper_y + self.canvas.h * 0.5);
        }
    }

}

/// The foot of every manual page: the help line over the rule, then the legend from the left
/// margin and the page number at the right one, on one line under the rule.
pub fn book_foot(out: &mut Vec<Draw>, canvas: Canvas, ink: Ink, page_no: Option<usize>, help: Option<(TexId, u32, u32)>, legend: &[(TexId, u32)]) {
    let ox = canvas.centred(OUT_W as f32).round();
    let (m, r) = (ox + BOOK_M, ox + BOOK_R);
    let page_no = MANUAL_PAGE_NO.with(|c| c.take()).or(page_no);
    if let Some((tex, w, h)) = help {
        tint(out, tex, ox + MANUAL_LEFT - 1.0, BOOK_HELP_BASE - BOOK_LINE_BASE, w, h, ink.dim);
    }
    let _ = r;
    let _ = legend;
    let marks = SCROLL_MARKS.with(|c| c.take());
    if let Some(c) = page_no {
        with_book(|book| {
            let s = page_text(c);
            let nw = number_width(book, &s);
            let y = (BOOK_HELP_BASE - row_baseline()).round();
            let mut right = ox + MANUAL_RIGHT;
            // A page that scrolls: ˄ 4 ˅, close to it; the arrow that leads nowhere is gone, the
            // number stays put (Roy 22-nov).
            if let Some((up, down, can_up, can_down, side)) = marks {
                // (on the digits' middle, which sits 2 px under the legend's: Roy 22-nov)
                let mid = BOOK_LEGEND_TOP + HINT_H as f32 / 2.0 + 2.0;
                // (the arrow's face has room round it: its ink ends where a plain page number's does)
                let (gap, pad) = if side { (PAGE_MARK_GAP, PAGE_MARK_PAD) } else { (SCROLL_MARK_GAP, SCROLL_MARK_PAD) };
                let dx = right + pad - down.1 as f32;
                if can_down {
                    tint(out, down.0, dx.round(), (mid - down.2 as f32 / 2.0).round(), down.1, down.2, ink.dim);
                }
                right = dx - gap;
                let ux = right - nw - gap - up.1 as f32;
                if can_up {
                    tint(out, up.0, ux.round(), (mid - up.2 as f32 / 2.0).round(), up.1, up.2, ink.dim);
                }
            }
            draw_number(out, book, &s, right - nw, y, ink.text);
        });
    }
}

/// The gap between the page number and its scroll arrows.
pub(super) const SCROLL_MARK_GAP: f32 = -12.0;
/// How far the down arrow's face reaches past its ink on the right, less the digits' own.
pub(super) const SCROLL_MARK_PAD: f32 = 10.0;

/// The same for pages that turn sideways (< A2 >), whose arrows' faces lie the other way.
pub(super) const PAGE_MARK_GAP: f32 = 3.0;
pub(super) const PAGE_MARK_PAD: f32 = -3.0;

pub(super) type Mark = (TexId, u32, u32);

thread_local! {
    /// A page whose number in the manual is its own: the next foot prints it.
    pub(super) static MANUAL_PAGE_NO: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}

/// The next foot prints `n` as the page's number (the manual's own numbering).
pub fn manual_page_no(n: usize) {
    MANUAL_PAGE_NO.with(|c| c.set(Some(n)));
}

thread_local! {
    pub(super) static SCROLL_MARKS: std::cell::Cell<Option<(Mark, Mark, bool, bool, bool)>> = const { std::cell::Cell::new(None) };
}

/// The page being drawn scrolls: the next foot puts up and down arrows round its page number.
pub fn book_scroll_marks(up: Mark, down: Mark, can_up: bool, can_down: bool) {
    SCROLL_MARKS.with(|c| c.set(Some((up, down, can_up, can_down, false))));
}

/// The pages turn sideways (the achievements): the next foot puts < and > round its number.
pub fn book_page_marks(left: Mark, right: Mark, can_left: bool, can_right: bool) {
    SCROLL_MARKS.with(|c| c.set(Some((left, right, can_left, can_right, true))));
}

/// The legend alone, in the foot from the left margin.
pub fn book_legend(out: &mut Vec<Draw>, canvas: Canvas, colour: [f32; 4], legend: &[(TexId, u32)]) {
    let mut x = canvas.centred(OUT_W as f32).round() + BOOK_M;
    for &(tex, w) in legend {
        out.push(Draw::Tint { x: x.round(), y: BOOK_LEGEND_TOP, w: w as f32, h: HINT_H as f32, tex, colour });
        x += w as f32 + BOOK_LEGEND_GAP;
    }
}

/// A help line for a manual page: 12 px, grey, cut to the page's width.
pub fn book_help_face(line: &str) -> UndoFace {
    book_hint_line(line)
}

/// The chapter a menu row belongs to, for pages opened from it.
/// A page drawn outside `BookPage` (the list pages: Gravy Manager, Time Zone, WPS) still
/// lies on the held manual: everything from `from` on is its paper, which comes up, turns
/// over from the page before and turns back as every manual page does (Roy 21-nov).
pub fn book_turn(out: &mut Vec<Draw>, from: usize, key: usize, depth: usize, canvas: Canvas, now: u64) {
    if from > out.len() || now == 0 {
        return;
    }
    let m = motion_for(key, None, depth, false, 0.0, 0.0, now);
    shift(&mut out[from..], m.paper_x, m.paper_y, 1.0);
    let page: Vec<Draw> = out.drain(from..).collect();
    tilted(out, page_turn(page), m.tilt, canvas.w * 0.5 + m.paper_x, m.paper_y + canvas.h * 0.5);
}

pub fn book_chapter(row: QuickRow, in_game_now: bool) -> Option<usize> {
    if in_game_now {
        return game_chapter_of(row).or(Some(game_chapters()));
    }
    if row.page() == QuickRow::MAIN {
        return QuickRow::MAIN.iter().position(|m| *m == row).map(|p| p + 1);
    }
    chapter(row, &[])
}

/// Where the page number ends for a page whose text column ends at `r`: out at the paper's edge.
pub fn book_no_right(r: f32) -> f32 {
    r + (BOOK_NO_R - BOOK_R)
}

pub fn book_page_number(out: &mut Vec<Draw>, page_no: Option<usize>, right: f32, colour: [f32; 4]) {
    let page_no = MANUAL_PAGE_NO.with(|c| c.take()).or(page_no);
    let Some(c) = page_no else { return };
    // (the manual's foot: the number at the right margin, on the help line's baseline)
    let right = right - book_no_right(BOOK_R) + MANUAL_RIGHT;
    with_book(|book| {
        let s = page_text(c);
        let nw = number_width(book, &s);
        let y = (BOOK_HELP_BASE - row_baseline()).round();
        draw_number(out, book, &s, right - nw, y, [colour[0].min(0.1), colour[1].min(0.1), colour[2].min(0.1), colour[3]]);
    });
}

/// A tab's name as the manual sets it: "1.1  Shelf" (a tab is a section), or the name alone
/// for the steps of one job (Screen Calibration).
pub fn book_tab_face(number: Option<&str>, name: &str) -> UndoFace {
    // All caps, spaced like the headings (Roy 19-nov).
    let line = match number {
        Some(n) => format!("{n}  {}", name.to_uppercase()),
        None => name.to_uppercase(),
    };
    book_line(&line, TAB_CAPS_PX, TAB_CAPS_TRACK, BOOK_TABS_H as u32, 20.0)
}

impl BookPage {
    /// The header alone (number, name, thick rule), for a page that lays its own ground.
    pub fn header_only(&self, out: &mut Vec<Draw>) {
        self.draw_header(out);
    }

    /// The footer alone: its rule, the help line and the page's number.
    pub fn footer_only(&self, out: &mut Vec<Draw>, help: Option<(TexId, u32, u32)>) {
        book_foot(out, self.canvas, self.ink(), self.page_number(), help, &[]);
    }

    /// A row's number in the 13 px digits, on the row face's baseline at `y`.
    pub fn number(&self, out: &mut Vec<Draw>, s: &str, x: f32, y: f32, colour: [f32; 4]) {
        with_book(|book| {
            draw_number(out, book, s, x, y, colour);
        });
    }

    /// Where a row face sits for a row whose top is `row_top`, `pitch` tall.
    pub fn face_y(row_top: f32, pitch: f32) -> f32 {
        (row_top + pitch / 2.0 - row_cap_centre()).round()
    }

    /// Where a row's name starts after its number `s`, as on every page.
    pub fn name_x_for(s: &str) -> f32 {
        with_book(|book| BOOK_NAME_X.max(BOOK_M + BOOK_IN + number_width(book, s) + 14.0))
    }

    pub const LEGEND_TOP: f32 = BOOK_LEGEND_TOP;
    pub const NAME_X: f32 = BOOK_NAME_X;
    pub const TABS_Y: f32 = BOOK_TABS_Y;
}

/// A stand-in print showing through the paper (Roy 21-nov), for pages with no page of the
/// menu behind them: a page of rows, mirrored, faint and soft, on the manual's own lines.
/// One face the size of the page, made once.
pub(super) fn wear_face() -> UndoFace {
    let (w, h) = ((PAPER_R - PAPER_L) as usize, (PAPER_B - PAPER_T) as usize);
    let mut ink = vec![0f32; w * h];
    let put = |face: &UndoFace, ox: f32, oy: f32, k: f32, ink: &mut Vec<f32>| {
        let (fw, fh) = (face.w as usize, face.h as usize);
        for y in 0..fh {
            for x in 0..fw {
                let a = face.rgba[(y * fw + x) * 4 + 3] as f32 / 255.0 * k;
                let (tx, ty) = (ox as usize + x, oy as usize + y);
                if a > 0.0 && tx < w && ty < h {
                    // mirrored about the print's middle, as the page behind shows
                    let mx = (MANUAL_LEFT + MANUAL_RIGHT - 2.0 * PAPER_L) as usize - 1 - tx;
                    if mx < w {
                        ink[ty * w + mx] = ink[ty * w + mx].max(a);
                    }
                }
            }
        }
    };
    // The manual's Device page (Roy 28-nov), as the page behind shows it.
    let at = |line: &str, px: f32, bold: bool, x: f32, base: f32, k: f32, ink: &mut Vec<f32>| {
        let f = manual_line(line, px, bold);
        put(&f, x - 1.0 - PAPER_L, base - (px * 1.1).round() - PAPER_T, k, ink);
    };
    at("Device", 18.0, true, MANUAL_LEFT, BOOK_HEAD_RULE - 8.0, 1.0, &mut ink);
    let rule = UndoFace { rgba: [0u8, 0, 0, 255].repeat(((MANUAL_RIGHT - MANUAL_LEFT) * 4.0) as usize), w: (MANUAL_RIGHT - MANUAL_LEFT) as u32, h: 4 };
    put(&rule, MANUAL_LEFT - PAPER_L, BOOK_HEAD_RULE - PAPER_T, 0.9, &mut ink);
    let values = ["On", "1 min", "10 min", "On", "On", "On", "Off", ""];
    let mut y = 82.0;
    for (n, (row, value)) in MANUAL_ROWS[10..18].iter().zip(values).enumerate() {
        at(&format!("({}) {}", n + 1, row.1), 15.0, true, MANUAL_LEFT + 8.0, y, 0.8, &mut ink);
        at(row.2, MANUAL_PX, false, MANUAL_LEFT + 32.0, y + 17.0, 0.8, &mut ink);
        if !value.is_empty() {
            let v = manual_line(value, MANUAL_PX, true);
            put(&v, MANUAL_RIGHT - (v.w as f32 - 8.0) - PAPER_L, y - 16.0 - PAPER_T, 0.8, &mut ink);
        }
        y += 38.0;
    }
    at(MANUAL_LIST_HELP, MANUAL_PX - 2.5, false, MANUAL_LEFT, BOOK_HELP_BASE, 0.7, &mut ink);
    // soft, as print seen through paper is: three box blurs
    for _ in 0..3 {
        let src = ink.clone();
        for py in 2..h - 2 {
            for px in 2..w - 2 {
                let mut sum = 0.0;
                for dy in 0..5 {
                    for dx in 0..5 {
                        sum += src[(py + dy - 2) * w + px + dx - 2];
                    }
                }
                ink[py * w + px] = sum / 25.0;
            }
        }
    }
    let mut rgba = vec![0u8; w * h * 4];
    for i in 0..w * h {
        rgba[i * 4 + 3] = (ink[i] * GHOST_ALPHA * 2.0 * 255.0).min(255.0) as u8;
        // the paper's own grain, as a printed page has it (Roy 28-nov)
        let hsh = (i as u32).wrapping_mul(2654435761).rotate_left(13) ^ 0x9e37_79b9;
        let hsh = hsh.wrapping_mul(0x85eb_ca6b) >> 24;
        if hsh < 9 {
            rgba[i * 4 + 3] = rgba[i * 4 + 3].max(8 + hsh as u8 * 2);
        }
    }
    UndoFace { rgba, w: w as u32, h: h as u32 }
}

/// Sim only (SLOT_SIM_ZOOM=0.5): the manual drawn smaller and moved right, so a leaf that
/// opens out past the screen's left edge can be watched whole.
pub(super) fn sim_zoom(draws: &mut [Draw]) {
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

/// The next pages bring their own print showing through (the achievements manual draws
/// its neighbour page): no stand-in print on them.
pub fn book_no_wear(on: bool) {
    NO_WEAR.with(|c| c.set(on));
}

// ---- v1.3.2 system menu faces (verbatim from gravy-final) ----
pub fn sys_quick_label_face(row: QuickRow, _lit: bool) -> UndoFace {
    match row {
        QuickRow::Wallpaper => return sys_quick_text_face("Theme", FACE_INK),
        QuickRow::General => return sys_quick_text_face("General Settings", FACE_INK),
        _ => {}
    }
    if row.heading() {
        return sys_heading_face(row.label());
    }
    sys_quick_text_face(row.label(), FACE_INK)
}

/// A list heading on a menu page: the help line's size, low in a row's face so it sits just
/// over the rows it names.
pub(super) fn sys_heading_face(label: &str) -> UndoFace {
    let Some(font) = text::label_font() else {
        return UndoFace { rgba: Vec::new(), w: 0, h: 0 };
    };
    let layout = text::fit(font, label, OUT_W as f32, 1, HELP_PX, HELP_PX);
    let set = layout
        .lines
        .iter()
        .map(|l| text::line_width(font, l, layout.px, layout.tracking))
        .fold(0.0, f32::max);
    let w = set.ceil() as u32 + 2 * MENU_PAD;
    let mut rgba = vec![0u8; (w * MENU_H * 4) as usize];
    text::draw_centred(&mut rgba, w, MENU_H, &layout, FACE_INK);
    // Down so it sits over the next row rather than in the middle of its own.
    let drop = (MENU_H as usize / 5) * (w as usize) * 4;
    let mut low = vec![0u8; rgba.len()];
    low[drop..].copy_from_slice(&rgba[..rgba.len() - drop]);
    UndoFace { rgba: low, w, h: MENU_H }
}

/// A network's name as a menu row: its own capitals kept, cut with an ellipsis at `max_w`.
pub fn sys_quick_name_face(name: &str, max_w: u32) -> UndoFace {
    let Some(font) = text::label_font() else {
        return UndoFace { rgba: Vec::new(), w: 0, h: 0 };
    };
    let fit = |s: &str| text::fit_keep_case(font, s, OUT_W as f32, 1, QUICK_PX, QUICK_PX);
    let width = |l: &text::Layout| {
        l.lines
            .iter()
            .map(|t| text::line_width(font, t, l.px, l.tracking))
            .fold(0.0, f32::max)
    };
    let mut layout = fit(name);
    let mut chars: Vec<char> = name.chars().collect();
    while width(&layout) > max_w as f32 && !chars.is_empty() {
        chars.pop();
        layout = fit(&format!("{}…", chars.iter().collect::<String>().trim_end()));
    }
    let w = width(&layout).ceil() as u32 + 2 * MENU_PAD;
    let mut rgba = vec![0u8; (w * MENU_H * 4) as usize];
    text::draw_centred(&mut rgba, w, MENU_H, &layout, FACE_INK);
    UndoFace { rgba, w, h: MENU_H }
}

pub fn sys_quick_value_face(text: &str, _lit: bool) -> UndoFace {
    sys_quick_text_face(text, FACE_INK)
}

pub fn sys_quick_text_face(label: &str, colour: [u8; 3]) -> UndoFace {
    let Some(font) = text::label_font() else {
        return UndoFace {
            rgba: Vec::new(),
            w: 0,
            h: 0,
        };
    };
    let layout = text::fit(font, label, OUT_W as f32, 1, QUICK_PX, QUICK_PX);
    let set = layout
        .lines
        .iter()
        .map(|l| text::line_width(font, l, layout.px, layout.tracking))
        .fold(0.0, f32::max);
    let w = set.ceil() as u32 + 2 * MENU_PAD;
    let mut rgba = vec![0u8; (w * MENU_H * 4) as usize];
    text::draw_centred(&mut rgba, w, MENU_H, &layout, colour);
    UndoFace { rgba, w, h: MENU_H }
}

/// The help line for a row, in white for tinting. Rows with nothing to say have none.
pub fn sys_quick_help_face(row: QuickRow) -> Option<UndoFace> {
    sys_help_line_face(row.help()?)
}

/// A help line in white for tinting, as the menus' under their rows: for the pages that say
/// what is going on over their legend.
pub fn sys_help_line_face(line: &str) -> Option<UndoFace> {
    let line = &line.to_uppercase();
    let font = text::label_font()?;
    let layout = text::fit(font, line, HELP_MAX_W, 1, HELP_PX, HELP_MIN_PX);
    let set = layout
        .lines
        .iter()
        .map(|l| text::line_width(font, l, layout.px, layout.tracking))
        .fold(0.0, f32::max);
    let w = (set.ceil() as u32 + 4).min(HELP_MAX_W as u32);
    let mut rgba = vec![0u8; (w * HELP_H * 4) as usize];
    text::draw_centred(&mut rgba, w, HELP_H, &layout, FACE_INK);
    Some(UndoFace { rgba, w, h: HELP_H })
}

/// The switch in white: off is an outlined pill with the knob on the left, on is a filled pill
/// with the knob cut out on the right.
pub fn sys_quick_switch_face(on: bool) -> UndoFace {
    const SS: usize = 4;
    let (w, h) = (SYS_SWITCH_W as usize, SYS_SWITCH_H as usize);
    let r = h as f32 / 2.0;
    let pill = |x: f32, y: f32| -> f32 {
        // Signed distance to the pill's outline, negative inside.
        let cx = x.clamp(r, w as f32 - r);
        ((x - cx).powi(2) + (y - r).powi(2)).sqrt() - r
    };
    let knob_r = if on { r - 3.0 } else { r - 4.5 };
    let knob_x = if on { w as f32 - r } else { r };
    let mut rgba = vec![0u8; w * h * 4];
    for py in 0..h {
        for px in 0..w {
            let mut cover = 0.0f32;
            for sy in 0..SS {
                for sx in 0..SS {
                    let x = px as f32 + (sx as f32 + 0.5) / SS as f32;
                    let y = py as f32 + (sy as f32 + 0.5) / SS as f32;
                    let d = pill(x, y);
                    let knob = ((x - knob_x).powi(2) + (y - r).powi(2)).sqrt() - knob_r;
                    let ink = if on {
                        d <= 0.0 && knob > 0.0
                    } else {
                        (d <= 0.0 && d > -SWITCH_STROKE) || knob <= 0.0
                    };
                    if ink {
                        cover += 1.0;
                    }
                }
            }
            let a = (cover / (SS * SS) as f32 * 255.0).round() as u8;
            let at = (py * w + px) * 4;
            rgba[at..at + 4].copy_from_slice(&[0xff, 0xff, 0xff, a]);
        }
    }
    UndoFace {
        rgba,
        w: SYS_SWITCH_W,
        h: SYS_SWITCH_H,
    }
}

