//! The Screenshots page: a carousel of framed pictures on the menu's flat ground, the chosen
//! one in a white frame between its neighbours, and A to see it fill the screen. Deleting asks
//! first: A deletes, B cancels.

use crate::draw::{Canvas, Draw, TexId, OUT_H};
use crate::hud::{PLATE, PLATE_H};
use crate::plate::{centred_hints, HINT_H, LEGEND_GAP};
use crate::theme::Ink;

/// The picture in the middle, its frame, and the step to its neighbours.
pub const SHOT_W: f32 = 400.0;
pub const SHOT_H: f32 = 300.0;
const SHOT_TOP: f32 = 58.0;
const FRAME: f32 = 6.0;
const PITCH: f32 = SHOT_W + 24.0;
const DOTS_Y: f32 = SHOT_TOP + SHOT_H + 18.0;
const LINE_Y: f32 = 392.0;
const LEGEND_Y: f32 = crate::quick_menu::LEGEND_Y;
const EMPTY_Y: f32 = 170.0;
const DOT: f32 = 6.0;
const DOT_GAP: f32 = 10.0;
const DOT_DIM: f32 = 0.35;
const DOTS_MAX: usize = 15;
const MARGIN: f32 = 16.0;
const PLATE_GAP: f32 = 16.0;

pub type Face = (TexId, u32, u32);
pub type Hint = (TexId, u32);

pub struct ShotFaces {
    /// The game the chosen picture is from; the date and time it was taken.
    pub title: Option<Face>,
    /// "7 / 24": where the chosen picture is among all of them.
    pub counter: Option<Face>,
    pub date: Option<Face>,
    pub confirm: Face,
    pub empty: Face,
    pub empty_help: Face,
    /// Back, View, Delete; Back alone; Cancel, Delete.
    pub legend: Vec<Hint>,
    pub legend_empty: Vec<Hint>,
    pub legend_confirm: Vec<Hint>,
    /// Full screen: Close and Delete on the left, Flick on the right.
    pub full_left: Vec<Hint>,
    pub full_right: Vec<Hint>,
    /// The polaroid's white card and its soft shadow (`polaroid_faces`), and the page's
    /// NOTES label.
    pub card: Option<Face>,
    pub card_shadow: Option<Face>,
    pub notes: Option<Face>,
    /// The in-game States page on the same notes page: Load, Delete, Back; and its question.
    pub state_legend: Vec<Hint>,
    pub state_confirm: Option<Face>,
}

/// A plain print on the notes page (Roy 19-nov: bigger, hardly crooked, an ordinary white
/// photo border all round, the picture in its own proportions): one at a time, no words.
const CARD_BORDER: f32 = 7.0;
const CARD_PIC_H: f32 = 288.0;
pub const CARD_H: f32 = CARD_PIC_H + 2.0 * CARD_BORDER;
/// The widest print (a 3:2 picture); the card and shadow textures are made this size and
/// drawn to each print's own.
pub const CARD_W: f32 = CARD_PIC_H * 1.5 + 2.0 * CARD_BORDER;
/// The Screenshots page's prints: as big as the page lets them be (Roy 29-nov: far too small).
const SHOT_PIC_H: f32 = 336.0;
const SHOT_BORDER: f32 = 8.0;
/// The middle of the print between the head rule and the foot line.
const SHOT_MID: f32 = 244.0;
const CARD_SOFT: u32 = 10;
/// Each picture lies a hair crooked, its own way.
const CARD_TURNS: [f32; 6] = [-0.5, 0.4, -0.3, 0.5, -0.6, 0.3];

/// The print's card (white) and its shadow (black, soft-edged), as textures
/// drawn turned.
pub fn polaroid_faces() -> (crate::plate::UndoFace, crate::plate::UndoFace) {
    let (w, h) = (CARD_W as u32, CARD_H as u32);
    let mut card = Vec::with_capacity((w * h * 4) as usize);
    for _ in 0..w * h {
        card.extend_from_slice(&[255, 255, 255, 255]);
    }
    let pad = CARD_SOFT;
    let (sw, sh) = (w + 2 * pad, h + 2 * pad);
    // A box-blurred rectangle, three passes: a soft, even edge.
    let mut a = vec![0f32; (sw * sh) as usize];
    for y in pad..pad + h {
        for x in pad..pad + w {
            a[(y * sw + x) as usize] = 1.0;
        }
    }
    let r = 3i32;
    for _ in 0..3 {
        let src = a.clone();
        for y in 0..sh as i32 {
            for x in 0..sw as i32 {
                let mut t = 0.0;
                for k in -r..=r {
                    let xx = (x + k).clamp(0, sw as i32 - 1);
                    t += src[(y * sw as i32 + xx) as usize];
                }
                a[(y * sw as i32 + x) as usize] = t / (2 * r + 1) as f32;
            }
        }
        let src = a.clone();
        for y in 0..sh as i32 {
            for x in 0..sw as i32 {
                let mut t = 0.0;
                for k in -r..=r {
                    let yy = (y + k).clamp(0, sh as i32 - 1);
                    t += src[(yy * sw as i32 + x) as usize];
                }
                a[(y * sw as i32 + x) as usize] = t / (2 * r + 1) as f32;
            }
        }
    }
    let shadow = a.iter().flat_map(|v| [0, 0, 0, (v * 255.0).round() as u8]).collect();
    (
        crate::plate::UndoFace { rgba: card, w, h },
        crate::plate::UndoFace { rgba: shadow, w: sw, h: sh },
    )
}

/// The notes page the polaroids lie on: its NOTES label and ruled lines, as the real booklets
/// end with.
pub fn notes_page(out: &mut Vec<Draw>, page: &crate::quick_menu::BookPage, faces: &ShotFaces) {
    use crate::quick_menu::BookPage;
    let (m, r) = page.margins();
    let ink = page.ink();
    // The NOTES label is left off (Roy 19-nov): the print is big and lies over it.
    let _ = faces.notes;
    let mut y = BookPage::HEAD + 62.0;
    while y < BookPage::FOOT - 4.0 {
        rect(out, m, y, r - m, 1.0, fade(ink.dim, 0.28));
        y += 28.0;
    }
}

/// Where the polaroid's middle lies on the page.
pub fn polaroid_spot(page: &crate::quick_menu::BookPage) -> (f32, f32) {
    use crate::quick_menu::BookPage;
    let (m, r) = page.margins();
    (((m + r) / 2.0).round(), ((BookPage::HEAD + BookPage::FOOT) / 2.0).round())
}

/// The same print at its own size: `ph` the picture's height, `border` the white all round.
#[allow(clippy::too_many_arguments)]
pub fn draw_print(out: &mut Vec<Draw>, faces: &ShotFaces, x: f32, qy: f32, i: usize, pic: Option<TexId>, aspect: f32, ink: Ink, ph: f32, border: f32) {
    let turn = CARD_TURNS[i % CARD_TURNS.len()].to_radians();
    let pw = (ph * aspect).round();
    let (cw, ch) = (pw + 2.0 * border, ph + 2.0 * border);
    if let Some(sh) = faces.card_shadow {
        let (sw, shh) = (cw + 2.0 * CARD_SOFT as f32, ch + 2.0 * CARD_SOFT as f32);
        out.push(Draw::Turned {
            x: x + 1.0 - sw / 2.0,
            y: qy + 3.0 - shh / 2.0,
            w: sw,
            h: shh,
            tex: sh.0,
            alpha: 0.30,
            turn,
        });
    }
    if let Some(c) = faces.card {
        out.push(Draw::Turned { x: x - cw / 2.0, y: qy - ch / 2.0, w: cw, h: ch, tex: c.0, alpha: 1.0, turn });
    }
    // Evenly framed: the picture's middle is the card's middle.
    match pic {
        Some(tex) => out.push(Draw::Turned { x: x - pw / 2.0, y: qy - ph / 2.0, w: pw, h: ph, tex, alpha: 1.0, turn }),
        None => rect(out, x - pw / 2.0, qy - ph / 2.0, pw, ph, fade(ink.dim, 0.2)),
    }
}

pub struct ShotPage<'a> {
    pub count: usize,
    pub sel: usize,
    /// Where the carousel is, easing towards `sel` after a flick.
    pub pos: f32,
    /// The pictures loaded so far, by index.
    /// The pictures loaded: index, texture and the picture's width (640, or 720 off a 3:2
    /// panel), all 480 high.
    pub pics: &'a [(usize, TexId, f32)],
    pub full: bool,
    /// 0 to 1: the print growing to full screen (and back).
    pub zoom: f32,
    /// How much of the full-screen hint plate shows.
    pub hints: f32,
    pub confirm: bool,
    pub faces: Option<&'a ShotFaces>,
    pub ink: Ink,
    pub ground: [f32; 4],
    pub canvas: Canvas,
    pub now: u64,
    /// The picture's TV power, 0 to 1: it opens from a line and shuts to one like a game's.
    pub power: f32,
}

fn tint(out: &mut Vec<Draw>, f: Face, x: f32, y: f32, colour: [f32; 4]) {
    out.push(Draw::Tint {
        x: x.round(),
        y: y.round(),
        w: f.1 as f32,
        h: f.2 as f32,
        tex: f.0,
        colour,
    });
}

fn rect(out: &mut Vec<Draw>, x: f32, y: f32, w: f32, h: f32, colour: [f32; 4]) {
    out.push(Draw::Rect { x, y, w, h, colour });
}

fn fade(mut c: [f32; 4], a: f32) -> [f32; 4] {
    c[3] *= a;
    c
}

impl ShotPage<'_> {
    fn pic(&self, i: usize) -> Option<(TexId, f32)> {
        self.pics.iter().find(|(k, ..)| *k == i).map(|(_, t, w)| (*t, *w))
    }

    /// The Screenshots chapter of the booklet: the header names the chapter and the game, the
    /// pictures lie on the paper, the date is the footer's line.
    pub fn draw(&self, out: &mut Vec<Draw>) {
        if self.full && self.zoom >= 1.0 && self.count > 0 {
            return self.draw_full(out);
        }
        if true {
            return self.draw_classic(out);
        }
        use crate::quick_menu::{BookHead, BookPage, QuickRow};
        let page = BookPage {
            canvas: self.canvas,
            ink: self.ink,
            chapter: crate::quick_menu::book_chapter(QuickRow::Screenshots, false),
            head: BookHead::Row(QuickRow::Screenshots),
            over_game: false,
            now: self.now,
            key: 0x5407,
            depth: 1,
            tabbed: false,
            sheet: 0,
        };
        let cx = page.begin(out);
        let ink = page.ink();
        let Some(faces) = self.faces else {
            page.finish(out, cx, None, &[]);
            return;
        };
        let (m, r) = page.margins();
        if self.count == 0 {
            page.text(out, faces.empty, m + BookPage::INSET - crate::power_menu::MENU_PAD as f32, BookPage::TOP, false);
            crate::quick_menu::manual_page_no(14);
            page.finish(out, cx, Some(faces.empty_help), &faces.legend_empty);
            return;
        }
        notes_page(out, &page, faces);
        // One polaroid at a time, no words on it (Roy 16-nov); flicking slides the next one in.
        let (qx, _) = polaroid_spot(&page);
        let qy = SHOT_MID;
        let lo = self.pos.floor().max(0.0) as usize;
        let hi = (self.pos.ceil() as usize).min(self.count - 1);
        for i in lo..=hi {
            let d = i as f32 - self.pos;
            if d.abs() >= 1.0 {
                continue;
            }
            let x = qx + d * (r - m);
            let aspect = self.pic(i).map_or(4.0 / 3.0, |p| p.1 / 480.0);
            draw_print(out, faces, x, qy, i, self.pic(i).map(|p| p.0), aspect, ink, SHOT_PIC_H, SHOT_BORDER);
        }
        let _ = (SHOT_TOP, PITCH, FRAME);
        let (help, legend) = match self.confirm {
            true => (Some(faces.confirm), &faces.legend_confirm),
            false => (crate::quick_menu::manual_shot_help(), &faces.legend),
        };
        crate::quick_menu::manual_page_no(14);
        page.finish(out, cx, help, legend);
        self.draw_zoom(qx, qy, out);
    }

    /// A opens the picture: the print grows from its place on the page to the whole screen.
    fn draw_zoom(&self, qx: f32, qy: f32, out: &mut Vec<Draw>) {
        let z = self.zoom;
        if z <= 0.0 || self.count == 0 {
            return;
        }
        let Some((tex, pw)) = self.pic(self.sel) else {
            return;
        };
        let e = 1.0 - (1.0 - z) * (1.0 - z);
        let (cw, ch) = (self.canvas.w, OUT_H as f32);
        rect(out, 0.0, 0.0, cw, ch, [0.0, 0.0, 0.0, e]);
        let (fw, fh) = (pw.min(cw), ch);
        let (sw, sh) = ((SHOT_PIC_H * pw / 480.0).round(), SHOT_PIC_H);
        let lerp = |a: f32, b: f32| a + (b - a) * e;
        let (w, h) = (lerp(sw, fw), lerp(sh, fh));
        let (cx, cy) = (lerp(qx, cw / 2.0), lerp(qy, ch / 2.0));
        out.push(Draw::Part {
            x: (cx - w / 2.0).round(),
            y: (cy - h / 2.0).round(),
            w,
            h,
            tex,
            alpha: 1.0,
            uv: Canvas { w: fw, h: ch }.window(pw),
        });
    }

    #[allow(dead_code)]
    fn draw_classic(&self, out: &mut Vec<Draw>) {
        if self.full && self.count > 0 {
            return self.draw_full(out);
        }
        let w = self.canvas.w;
        rect(out, 0.0, 0.0, w, OUT_H as f32, self.ground);
        let Some(faces) = self.faces else {
            return;
        };
        let ink = self.ink;
        if self.count == 0 {
            tint(
                out,
                faces.empty,
                self.canvas.centred(faces.empty.1 as f32),
                EMPTY_Y,
                ink.dim,
            );
            let h = faces.empty_help;
            tint(out, h, self.canvas.centred(h.1 as f32), LINE_Y, ink.dim);
            self.legend(&faces.legend_empty, out);
            return;
        }
        let centre_x = self.canvas.centred(SHOT_W);
        let lo = (self.pos.floor() as isize - 2).max(0) as usize;
        let hi = ((self.pos.ceil() as usize) + 2).min(self.count - 1);
        for i in lo..=hi {
            let x = centre_x + (i as f32 - self.pos) * PITCH;
            if x + SHOT_W + FRAME < 0.0 || x - FRAME > w {
                continue;
            }
            let off = (i as f32 - self.pos).abs().min(1.0);
            let (fx, fy, fw, fh) = (
                x - FRAME,
                SHOT_TOP - FRAME,
                SHOT_W + 2.0 * FRAME,
                SHOT_H + 2.0 * FRAME,
            );
            rect(out, fx, fy, fw, fh, fade(ink.dim, 0.3));
            rect(out, fx, fy, fw, fh, fade(ink.bar, 1.0 - off));
            match self.pic(i) {
                // A wider picture shows its 4:3 middle in the frame.
                Some((tex, pw)) => out.push(Draw::Part {
                    x: x.round(),
                    y: SHOT_TOP,
                    w: SHOT_W,
                    h: SHOT_H,
                    tex,
                    alpha: 1.0,
                    uv: Canvas::FRAMED.window(pw),
                }),
                None => rect(out, x, SHOT_TOP, SHOT_W, SHOT_H, fade(ink.dim, 0.2)),
            }
            if off > 0.0 {
                rect(out, fx, fy, fw, fh, fade(self.ground, 0.6 * off));
            }
        }
        self.dots(DOTS_Y, ink.text, out);
        if let Some(t) = faces.title {
            tint(
                out,
                t,
                self.canvas.centred(t.1 as f32),
                (PLATE_H - t.2 as f32) / 2.0,
                ink.text,
            );
        }
        if self.confirm {
            let c = faces.confirm;
            tint(out, c, self.canvas.centred(c.1 as f32), LINE_Y, ink.text);
            self.legend(&faces.legend_confirm, out);
        } else {
            if let Some(d) = faces.date {
                tint(out, d, self.canvas.centred(d.1 as f32), LINE_Y, ink.dim);
            }
            self.legend(&faces.legend, out);
        }
    }

    fn legend(&self, hints: &[Hint], out: &mut Vec<Draw>) {
        for (tex, w, x) in centred_hints(self.canvas, hints, LEGEND_GAP) {
            crate::plate::shaded_hint(out, tex, x, LEGEND_Y, w as f32, HINT_H as f32, self.ink.text, self.ink.wash);
        }
    }

    fn dots(&self, y: f32, colour: [f32; 4], out: &mut Vec<Draw>) {
        self.dots_max(y, colour, DOTS_MAX, out);
    }

    /// At most `max` dots, the chosen one lit. When more pictures lie beyond the row, its end
    /// dots shrink, so the row reads as a window on a longer one and the last picture's dot is
    /// always in view when it is chosen.
    fn dots_max(&self, y: f32, colour: [f32; 4], max: usize, out: &mut Vec<Draw>) {
        if self.count < 2 {
            return;
        }
        let shown = self.count.min(max);
        let first = self.sel.saturating_sub(shown / 2).min(self.count - shown);
        let row = shown as f32 * DOT + (shown as f32 - 1.0) * DOT_GAP;
        let mut x = self.canvas.centred(row).round();
        for i in first..first + shown {
            let a = if i == self.sel { 1.0 } else { DOT_DIM };
            let k = i - first;
            let edge = |more: bool, d: usize| -> f32 { match (more, d) {
                (true, 0) => 0.5,
                (true, 1) => 0.75,
                _ => 1.0,
            } };
            let sc = edge(first > 0, k).min(edge(first + shown < self.count, shown - 1 - k));
            let sz = (DOT * sc).round().max(2.0);
            let o = ((DOT - sz) / 2.0).round();
            rect(out, x + o, y + o, sz, sz, fade(colour, a));
            x += DOT + DOT_GAP;
        }
    }

    fn draw_full(&self, out: &mut Vec<Draw>) {
        let w = self.canvas.w;
        // While the TV opens or shuts the menu behind shows around the picture.
        if self.power >= 1.0 {
            rect(out, 0.0, 0.0, w, OUT_H as f32, [0.0, 0.0, 0.0, 1.0]);
        }
        if let Some((tex, pw)) = self.pic(self.sel) {
            // As wide as it was taken, its middle where the canvas is narrower; on the way in
            // and out the TV's own squeeze to a line and a dot.
            let w = pw.min(self.canvas.w);
            let (_, ty, tw, th) = slot_gfx::fullscreen_game_rect(self.power.clamp(0.0, 1.0));
            let sx = tw / slot_gfx::OUT_W as f32;
            let cx = self.canvas.centred(w) + w / 2.0;
            out.push(Draw::Part {
                x: (cx - w * sx / 2.0).round(),
                y: ty.round(),
                w: w * sx,
                h: th.max(1.0),
                tex,
                alpha: 1.0,
                uv: Canvas { w, h: OUT_H as f32 }.window(pw),
            });
        }
        let a = self.hints * self.power.clamp(0.0, 1.0).powi(4);
        let Some(faces) = self.faces.filter(|_| a > 0.0) else {
            return;
        };
        let top = OUT_H as f32 - PLATE_H;
        rect(out, 0.0, top, w, PLATE_H, fade(PLATE, a));
        let white = [1.0, 1.0, 1.0, a];
        // The title bar: the game on the left, the picture's number on the right.
        rect(out, 0.0, 0.0, w, PLATE_H, fade(PLATE, a));
        if let Some(t) = faces.title {
            tint(out, t, MARGIN, (PLATE_H - t.2 as f32) / 2.0, white);
        }
        if let Some(c) = faces.counter {
            tint(out, c, w - MARGIN - c.1 as f32, (PLATE_H - c.2 as f32) / 2.0, white);
        }
        let y = top + (PLATE_H - HINT_H as f32) / 2.0;
        let (left, right): (&[Hint], &[Hint]) = match self.confirm {
            true => (&faces.legend_confirm[..1], &faces.legend_confirm[1..]),
            false => (&faces.full_left, &faces.full_right),
        };
        let mut x = MARGIN;
        for &(tex, hw) in left {
            tint(out, (tex, hw, HINT_H), x, y, white);
            x += hw as f32 + PLATE_GAP;
        }
        let right_w: f32 = right.iter().map(|&(_, hw)| hw as f32).sum::<f32>()
            + PLATE_GAP * right.len().saturating_sub(1) as f32;
        let mut x = w - MARGIN - right_w;
        for &(tex, hw) in right {
            tint(out, (tex, hw, HINT_H), x, y, white);
            x += hw as f32 + PLATE_GAP;
        }
        if self.confirm {
            let c = faces.confirm;
            tint(
                out,
                c,
                self.canvas.centred(c.1 as f32),
                top + (PLATE_H - c.2 as f32) / 2.0,
                white,
            );
        } else {
            self.dots_max(top + (PLATE_H - DOT) / 2.0, white, 7, out);
        }
    }
}
