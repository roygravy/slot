//! The game booklet's Instructions (Roy 19-nov): the game's real manual, a page (SNES: two
//! upright pages side by side) on every page of the booklet. A page that has not come yet
//! shows as a ghost of text lines breathing softly; the scan fades in over it.

use crate::draw::{Canvas, Draw, TexId};
use crate::quick_menu::{BookHead, BookPage, QuickRow};

/// The room a manual page has: inside the booklet's margins, between header and foot.
pub const FIT_W: u32 = 612;
pub const FIT_H: u32 = 456;
const FADE_MS: f32 = 320.0;

pub struct ManualFaces {
    /// Back, Page.
    pub legend: Vec<(TexId, u32)>,
    /// "This page isn't available."
    pub missing: (TexId, u32, u32),
}

/// One side of a spread: its scan once it is there.
#[derive(Copy, Clone)]
pub struct ManualSide {
    pub tex: Option<(TexId, u32, u32)>,
    /// When the scan came, for its fade (the page clock).
    pub since: u64,
    pub failed: bool,
}

pub struct ManualPage<'a> {
    /// Which spread, counted from 0.
    pub spread: usize,
    /// SNES: two upright pages, each half the paper.
    pub two: bool,
    pub sides: &'a [ManualSide],
    /// The page on the other side of each leaf, showing through faintly.
    pub through: &'a [Option<(TexId, u32, u32)>],
    pub faces: Option<&'a ManualFaces>,
    pub canvas: Canvas,
    pub ink: crate::theme::Ink,
    pub now: u64,
}

fn ghost(out: &mut Vec<Draw>, x: f32, y: f32, w: f32, h: f32, colour: [f32; 4], now: u64, seed: usize) {
    // A page of text, drawn as lines: a title, then paragraphs.
    let breathe = 0.5 + 0.5 * ((now as f32 / 520.0) + seed as f32 * 0.9).sin();
    let a = colour[3] * (0.55 + 0.45 * breathe);
    let c = [colour[0], colour[1], colour[2], a];
    let line = |out: &mut Vec<Draw>, yy: f32, frac: f32| {
        out.push(Draw::Rect { x: x + 16.0, y: yy, w: (w - 32.0) * frac, h: 6.0, colour: c });
    };
    out.push(Draw::Rect { x: x + 16.0, y: y + 18.0, w: (w - 32.0) * 0.46, h: 12.0, colour: c });
    let fracs = [1.0, 0.94, 1.0, 0.88, 0.97, 0.52, 1.0, 0.92, 0.99, 0.84, 0.4, 1.0, 0.95, 0.9, 0.62, 1.0, 0.93];
    let mut yy = y + 50.0;
    let mut i = seed;
    while yy < y + h - 18.0 {
        line(out, yy, fracs[i % fracs.len()]);
        yy += 15.0;
        i += 1;
        if i % 6 == 0 {
            yy += 10.0;
        }
    }
}

impl ManualPage<'_> {
    pub fn draw(&self, out: &mut Vec<Draw>) {
        let page = BookPage {
            canvas: self.canvas,
            ink: self.ink,
            chapter: crate::quick_menu::book_chapter(QuickRow::Instructions, true),
            head: BookHead::Row(QuickRow::Instructions),
            over_game: true,
            now: self.now,
            key: 0xb00c_0000 + self.spread,
            depth: self.spread + 1,
            tabbed: false,
            sheet: self.spread,
        };
        let cx = page.begin_bare(out);
        let ink = page.ink();
        // The scan is the page: the whole paper, spine and all (Roy 19-nov).
        let (px, py, pw, ph) = page.paper();
        let cell_w = pw / if self.two { 2.0 } else { 1.0 };
        for (i, side) in self.sides.iter().enumerate() {
            let x = px + cell_w * i as f32;
            let seen = side.tex.map_or(0.0, |_| ((self.now.saturating_sub(side.since)) as f32 / FADE_MS).min(1.0));
            if seen < 1.0 && !side.failed {
                // The ghost: lines of text breathing on the paper itself.
                ghost(out, x + 24.0, py + 20.0, cell_w - 48.0, ph - 30.0, [ink.dim[0], ink.dim[1], ink.dim[2], 0.22 * (1.0 - seen)], self.now, i);
            }
            if side.failed {
                if let Some(f) = self.faces.map(|f| f.missing) {
                    out.push(Draw::Tint { x: (x + (cell_w - f.1 as f32) / 2.0).round(), y: (py + ph / 2.0).round(), w: f.1 as f32, h: f.2 as f32, tex: f.0, colour: ink.dim });
                }
            }
            if let Some((tex, tw, th)) = side.tex {
                out.push(Draw::Tex { x: x.round(), y: py.round(), w: tw as f32, h: th as f32, tex, alpha: seen });
                if let Some(Some((back, _, _))) = self.through.get(i).filter(|_| crate::quick_menu::SHOW_THROUGH) {
                    // laid on the front's own rectangle, so the other side matches it edge to edge
                    out.push(Draw::Part { x: x.round(), y: py.round(), w: tw as f32, h: th as f32, tex: *back, alpha: 0.06 * seen, uv: [1.0, 0.0, -1.0, 1.0] });
                }
            }
        }
        page.spine_over(out);
        // No page number of our own: the scan carries its own (Roy 29-nov).
        page.finish_bare(out, cx);
    }
}
