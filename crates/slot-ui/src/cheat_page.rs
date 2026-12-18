//! The Cheats page of the in-game menu: one row per cheat with a switch, scrolling when the
//! game has more cheats than fit, laid out like the other settings pages. Also the masked
//! robber that shows while any cheat is on: in the menu's corner beside the battery, and in
//! the bottom left while playing.

use crate::draw::{Canvas, Draw, TexId, OUT_H};
use crate::icon::{icon_glyph_face, Icon};
use crate::plate::{UndoFace};

/// Rows on screen at once, and their pitch: the settings pages' own.
pub const CHEAT_ROWS: usize = crate::quick_menu::BookPage::ROWS;

/// The robber's height in the menu corner (the battery's, Roy ui5) and in play.
pub const BADGE_MENU_H: u32 = 23;
pub const BADGE_GAME_H: u32 = 28;
/// In play the robber mirrors the fast-forward badge: this far in from the bottom left.
const BADGE_GAME_X: f32 = 14.0;
const BADGE_GAME_BOTTOM: f32 = 12.0;

pub struct CheatFaces {
    /// Each cheat's name, white.
    pub names: Vec<(TexId, u32, u32)>,
    /// "N of M cheats on…", rebuilt when the count changes.
    pub help: Option<(TexId, u32, u32)>,
    pub empty: (TexId, u32, u32),
    pub empty_help: (TexId, u32, u32),
    /// Back, Toggle, All Off; and Back alone for a game without cheats.
    pub legend: Vec<(TexId, u32)>,
    pub legend_empty: Vec<(TexId, u32)>,
    /// Off, on.
    pub switches: [(TexId, u32, u32); 2],
    /// Pointing up and down, for more rows above or below.
    pub more: [(TexId, u32, u32); 2],
}

/// The first row shown so that `sel` is on screen, keeping the list still while it can.
pub fn first_shown(sel: usize, count: usize, first: usize) -> usize {
    crate::quick_menu::window_first(sel, count, first, CHEAT_ROWS)
}

pub struct CheatPage<'a> {
    pub sel: usize,
    pub first: usize,
    pub on: &'a [bool],
    pub faces: Option<&'a CheatFaces>,
    pub canvas: Canvas,
    pub ink: crate::theme::Ink,
    pub now: u64,
}

impl CheatPage<'_> {
    /// The cheats as a page of the manual's chapter 8.
    pub fn draw(&self, out: &mut Vec<Draw>) {
        use crate::quick_menu::{BookHead, BookPage, BookValue, QuickRow};
        let page = BookPage {
            canvas: self.canvas,
            ink: self.ink,
            chapter: crate::quick_menu::book_chapter(QuickRow::Cheats, true),
            head: BookHead::Row(QuickRow::Cheats),
            over_game: true,
            now: self.now,
            key: 0xc4ea7,
            depth: 2,
            tabbed: false,
            sheet: 0,
        };
        let Some(faces) = self.faces else {
            page.begin(out);
            return;
        };
        let cx = page.begin(out);
        let count = self.on.len().min(faces.names.len());
        if count == 0 {
            let (m, _) = page.margins();
            page.text(out, faces.empty, m + BookPage::INSET - crate::power_menu::MENU_PAD as f32, BookPage::TOP, true);
            page.finish(out, cx, Some(faces.empty_help), &faces.legend_empty);
            return;
        }
        let first = first_shown(self.sel, count, self.first);
        let last = (first + CHEAT_ROWS).min(count);
        for (row, i) in (first..last).enumerate() {
            let check = BookValue::Check(faces.switches, self.on[i], 0x00c4_0000 + i);
            page.row(out, &cx, row, &page.sub_number(i), Some(faces.names[i]), i == self.sel, false, check);
        }
        // Up and down by the page number at the foot (Roy 22-nov).
        if first > 0 || last < count {
            crate::quick_menu::book_scroll_marks(faces.more[0], faces.more[1], first > 0, last < count);
        }
        page.finish(out, cx, faces.help, &faces.legend);
    }

}

/// How wide a cheat's name may run before it shrinks, leaving room for its switch.
pub const NAME_MAX_W: f32 = 500.0;

/// The robber in white with its dark one-pixel rim, `h` pixels tall.
pub fn cheat_badge_face(h: u32) -> UndoFace {
    // Find the size whose glyph is `h` pixels tall.
    let mut px = h as f32;
    for _ in 0..12 {
        let f = icon_glyph_face(Icon::Cheats, px, [0xff, 0xff, 0xff]);
        if f.h == 0 {
            break;
        }
        let glyph_h = f.h.saturating_sub(2);
        if glyph_h == h {
            break;
        }
        px *= h as f32 / glyph_h.max(1) as f32;
    }
    let f = icon_glyph_face(Icon::Cheats, px, [0xff, 0xff, 0xff]);
    UndoFace {
        rgba: f.rgba,
        w: f.w,
        h: f.h,
    }
}

/// The robber in play: bottom left, mirroring the fast-forward badge in the top right.
pub fn draw_cheat_badge_in_game(canvas: Canvas, face: (TexId, u32, u32), out: &mut Vec<Draw>) {
    let _ = canvas;
    out.push(Draw::Tex {
        x: BADGE_GAME_X - 1.0,
        y: (OUT_H as f32 - BADGE_GAME_BOTTOM - face.2 as f32 + 1.0).round(),
        w: face.1 as f32,
        h: face.2 as f32,
        tex: face.0,
        alpha: 1.0,
    });
}

/// The robber in the menu's corner, right after the clock.
pub fn draw_cheat_badge_in_menu(x: f32, face: (TexId, u32, u32), out: &mut Vec<Draw>) {
    // On the clock's digits, which run from 14 to 27 in the 40 px plate.
    let centre = 20.0;
    out.push(Draw::Tex {
        x: x.round(),
        y: (centre - face.2 as f32 / 2.0 + 0.5).round(),
        w: face.1 as f32,
        h: face.2 as f32,
        tex: face.0,
        alpha: 1.0,
    });
}
