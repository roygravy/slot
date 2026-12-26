//! The in-game Screen settings as the console's own firmware menu (Roy 20-nov, v1.4 manual):
//! painted into the game's frame in the console's own pixels, so the console's screen shader
//! (dot matrix, LCD stripes, scanlines) goes over it as over the game. A light window low in
//! the picture with the settings as a list, the chosen line inverted, and a tab under it with
//! the legend. The picture stays mostly visible.

/// The TV menu's own block letters, five by seven cells, drawn as they were on old sets
/// (no font of any real TV: made for slot).
const OSD_FONT: &[(char, [u8; 7])] = &[
    ('A', [0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001]),
    ('B', [0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110]),
    ('C', [0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110]),
    ('D', [0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110]),
    ('E', [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111]),
    ('F', [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000]),
    ('G', [0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01111]),
    ('H', [0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001]),
    ('I', [0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110]),
    ('J', [0b00111, 0b00010, 0b00010, 0b00010, 0b00010, 0b10010, 0b01100]),
    ('K', [0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001]),
    ('L', [0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111]),
    ('M', [0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001]),
    ('N', [0b10001, 0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001]),
    ('O', [0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110]),
    ('P', [0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000]),
    ('Q', [0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101]),
    ('R', [0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001]),
    ('S', [0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110]),
    ('T', [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100]),
    ('U', [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110]),
    // A V that stays a V (Roy 20-nov: the round one read as a U).
    ('V', [0b10001, 0b10001, 0b10001, 0b01010, 0b01010, 0b00100, 0b00100]),
    ('W', [0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b10101, 0b01010]),
    ('X', [0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001]),
    ('×', [0, 0, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001]),
    ('Y', [0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100]),
    ('Z', [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111]),
    ('0', [0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110]),
    ('1', [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110]),
    ('2', [0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b11111]),
    ('3', [0b11111, 0b00010, 0b00100, 0b00010, 0b00001, 0b10001, 0b01110]),
    ('4', [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010]),
    ('5', [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110]),
    ('6', [0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110]),
    ('7', [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000]),
    ('8', [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110]),
    ('9', [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100]),
    ('+', [0b00000, 0b00100, 0b00100, 0b11111, 0b00100, 0b00100, 0b00000]),
    ('-', [0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000]),
    ('.', [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b01100, 0b01100]),
    ('/', [0b00001, 0b00010, 0b00010, 0b00100, 0b01000, 0b01000, 0b10000]),
    ('>', [0b01000, 0b01100, 0b01110, 0b01111, 0b01110, 0b01100, 0b01000]),
    ('<', [0b00010, 0b00110, 0b01110, 0b11110, 0b01110, 0b00110, 0b00010]),
    (' ', [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000]),
    ('\'', [0b00100, 0b00100, 0b01000, 0, 0, 0, 0]),
    (',', [0, 0, 0, 0, 0b00100, 0b00100, 0b01000]),
    ('&', [0b01100, 0b10010, 0b10100, 0b01000, 0b10101, 0b10010, 0b01101]),
    (':', [0b00000, 0b01100, 0b01100, 0b00000, 0b01100, 0b01100, 0b00000]),
    ('?', [0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b00000, 0b00100]),
    ('%', [0b11001, 0b11010, 0b00010, 0b00100, 0b01000, 0b01011, 0b10011]),
];

/// Which console's menu.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ConsoleLook {
    Gb,
    Gbc,
    Gba,
    Nes,
    Snes,
    /// Sega blue on white, the blue of the SEGA logo the games show (Roy 19-dec).
    Md,
    /// The PlayStation's own system screens (psx_menu.rs).
    Psx,
}

#[derive(Clone)]
pub struct MenuRow {
    pub label: String,
    pub value: String,
    /// More than on/off: the chosen line shows the arrows round its value.
    pub choice: bool,
    /// Takes no input: its letters are drawn in a lighter ink.
    pub dim: bool,
    /// Its work is under way: a small spinner turns where the value goes.
    pub busy: bool,
    /// A little manual after the name: this row opens one.
    pub book: bool,
}

#[derive(Clone)]
pub struct ConsoleMenu {
    pub look: ConsoleLook,
    pub rows: Vec<MenuRow>,
    pub sel: usize,
    /// The legend tab's text.
    pub tab: &'static str,
    /// A tab on the window's head, like the legend on its foot (empty = none): "PAUSED".
    pub head: &'static str,
    /// The main in-game menu: in the middle of the picture, not low.
    pub centred: bool,
    /// The clock in milliseconds, for what turns.
    pub now: u64,
    /// How far the picture behind goes dark, in percent (45; less while a manual has the focus).
    pub dim: u8,
    /// The first line is the big Achievements button with this progress (Roy 27-nov).
    pub big: Option<AchSum>,
    /// The achievements window instead of the lines (list or one achievement).
    pub ach: Option<AchMenu>,
}

/// Progress over a game's achievements.
#[derive(Clone, Copy, Default, Debug)]
pub struct AchSum {
    pub got: u32,
    pub total: u32,
    pub points: u32,
    pub points_total: u32,
    /// The game is beaten (RetroAchievements' own call).
    pub beaten: bool,
}

impl AchSum {
    pub fn mastered(&self) -> bool {
        self.total > 0 && self.got >= self.total
    }
}

/// One achievement as the console window shows it.
#[derive(Clone, Default)]
pub struct AchEntry {
    pub title: String,
    pub description: String,
    pub points: u32,
    pub got: bool,
    /// Share of players that have it, 0..100 (0 = unknown).
    pub rarity: f32,
    /// "28 OCT" when earned.
    pub date: String,
    /// The badge, RGB, 16x16 and 32x32 (empty while it loads).
    pub badge16: Vec<u8>,
    pub badge32: Vec<u8>,
    /// A counter still running ("7/13") and its share done (0..100).
    pub progress: String,
    pub progress_pct: f32,
}

/// The achievements window: the list, or one achievement (`detail`).
#[derive(Clone)]
pub struct AchMenu {
    pub entries: std::sync::Arc<Vec<AchEntry>>,
    pub sum: AchSum,
    /// Indexes into `entries` the list shows (all, or those still to earn).
    pub shown: Vec<usize>,
    /// The chosen line in `shown`.
    pub sel: usize,
    pub detail: bool,
    /// Only the ones still to earn.
    pub todo: bool,
}

const PITCH: i32 = 9;
pub const TAB_CLOSE: &str = "B SAVE & CLOSE";
pub const TAB_CHEATS: &str = "A SWITCH  Y OFF  B BACK";
pub const TAB_BACK: &str = "A SELECT   B BACK";
pub const TAB_RESUME: &str = "A SELECT   B RESUME";
pub const TAB_ACH_LIST: &str = "A SELECT  Y SHOW  B BACK";
pub const TAB_ACH_ONE: &str = "< > BROWSE   B BACK";
/// The legend tab's height.
pub const TAB_H: i32 = 9;

pub type Rgb = [u8; 3];

struct Colours {
    bg: Rgb,
    fg: Rgb,
}

fn glyph(ch: char) -> Option<&'static [u8; 7]> {
    OSD_FONT.iter().find(|(c, _)| *c == ch).map(|(_, rows)| rows)
}

/// Width of a line of the 5x7 letters, in the console's own pixels.
pub fn text_width(s: &str) -> i32 {
    (s.chars().count() as i32 * 6 - 1).max(0)
}

/// The frame as a console draws it: `canvas` pixels, BGRA bytes. A logical pixel is `sx`
/// canvas pixels wide (the TV consoles' canvas is wider than their pixels) and one tall.
pub struct Pad<'a> {
    buf: &'a mut [u8],
    canvas_w: i32,
    canvas_h: i32,
    sx: i32,
    /// The logical grid's origin in the canvas, and its size.
    ox: i32,
    oy: i32,
    w: i32,
    h: i32,
}

impl<'a> Pad<'a> {
    /// A pad over a frame: BGRA bytes of `canvas` pixels, the game's own `picture` centred in
    /// it, `sx` canvas pixels to one of the console's. Pixels are counted from the picture's
    /// top left; `width` and `height` give its size in them.
    pub fn new(buf: &'a mut [u8], canvas: (u32, u32), picture: (u32, u32), sx: u32) -> Pad<'a> {
        let (cw, ch) = (canvas.0 as i32, canvas.1 as i32);
        let sx = sx.max(1) as i32;
        let (ox, oy) = ((cw - picture.0 as i32) / 2, (ch - picture.1 as i32) / 2);
        Pad { buf, canvas_w: cw, canvas_h: ch, sx, ox, oy, w: picture.0 as i32 / sx, h: picture.1 as i32 }
    }

    pub fn width(&self) -> i32 {
        self.w
    }

    pub fn height(&self) -> i32 {
        self.h
    }

    /// The black-on-light tab of the firmware menus: `fg` filled over `w` pixels from (x, y),
    /// `label` centred in it in `bg` (Roy 20-nov: the legend as a tab on the window's foot).
    pub fn legend_tab(&mut self, x: i32, y: i32, w: i32, label: &str, fg: Rgb, bg: Rgb, bold: bool) {
        self.fill(x, y, w, TAB_H, fg);
        self.text(x + (w - text_width(label)) / 2, y + 1, label, bg, bold);
    }

    pub fn dot(&mut self, x: i32, y: i32, c: Rgb) {
        let (cx, cy) = (self.ox + x * self.sx, self.oy + y);
        if cy < 0 || cy >= self.canvas_h {
            return;
        }
        for i in 0..self.sx {
            let px = cx + i;
            if px < 0 || px >= self.canvas_w {
                continue;
            }
            let at = ((cy * self.canvas_w + px) * 4) as usize;
            if at + 3 < self.buf.len() {
                self.buf[at..at + 4].copy_from_slice(&[c[2], c[1], c[0], 0xff]);
            }
        }
    }

    /// The colour at a console pixel, as the frame holds it now.
    pub fn get(&self, x: i32, y: i32) -> Option<Rgb> {
        let (cx, cy) = (self.ox + x * self.sx, self.oy + y);
        if cy < 0 || cy >= self.canvas_h || cx < 0 || cx >= self.canvas_w {
            return None;
        }
        let at = ((cy * self.canvas_w + cx) * 4) as usize;
        self.buf.get(at..at + 3).map(|p| [p[2], p[1], p[0]])
    }

    pub fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
        for j in y..y + h {
            for i in x..x + w {
                self.dot(i, j, c);
            }
        }
    }

    pub fn outline(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
        self.fill(x, y, w, 1, c);
        self.fill(x, y + h - 1, w, 1, c);
        self.fill(x, y, 1, h, c);
        self.fill(x + w - 1, y, 1, h, c);
    }

    /// `bold`: every lit cell a second one wide, for light letters on a dark bar, which an
    /// LCD's dot grid would otherwise thin out.
    pub fn text(&mut self, x: i32, y: i32, s: &str, c: Rgb, bold: bool) {
        for (i, ch) in s.chars().enumerate() {
            let Some(rows) = glyph(ch.to_ascii_uppercase()) else { continue };
            for (j, bits) in rows.iter().enumerate() {
                for col in 0..5 {
                    let lit = bits & (0b10000 >> col) != 0;
                    if lit {
                        self.dot(x + i as i32 * 6 + col, y + j as i32, c);
                        if bold && col < 4 {
                            self.dot(x + i as i32 * 6 + col + 1, y + j as i32, c);
                        }
                    }
                }
            }
        }
    }
}

fn mix(a: Rgb, b: Rgb, w: u16) -> Rgb {
    [0, 1, 2].map(|i| ((a[i] as u16 + b[i] as u16 * w) / (1 + w)) as u8)
}

/// A little manual, 7x7 console pixels: cover, a title bar and two lines.
fn book(pad: &mut Pad, x: i32, y: i32, ink: Rgb) {
    const ROWS: [&str; 7] = ["XXXXXXX", "X.....X", "X.XXX.X", "X.....X", "X.XXX.X", "X.....X", "XXXXXXX"];
    for (dy, r) in ROWS.iter().enumerate() {
        for (dx, c) in r.chars().enumerate() {
            if c == 'X' {
                pad.dot(x + dx as i32, y + dy as i32, ink);
            }
        }
    }
}

/// A 7x7 ring of eight console pixels; the head is full ink and the tail fades behind it.
fn spinner(pad: &mut Pad, x: i32, y: i32, now: u64, ink: Rgb, ground: Rgb) {
    const RING: [(i32, i32); 8] = [(3, 0), (5, 1), (6, 3), (5, 5), (3, 6), (1, 5), (0, 3), (1, 1)];
    let head = ((now % 800) * 8 / 800) as usize;
    for (i, (dx, dy)) in RING.iter().enumerate() {
        let age = (head + 8 - i) % 8;
        let w = [0u16, 0, 0, 1, 1, 2, 3, 4][age];
        pad.dot(x + dx, y + dy, mix(ink, ground, w));
    }
}

fn luma(c: Rgb) -> u32 {
    c[0] as u32 * 3 + c[1] as u32 * 6 + c[2] as u32
}

/// The Game Boy's menu takes its two inks from the picture: the lightest and darkest colour on
/// it, whatever palette is on.
fn gb_inks(buf: &[u8], canvas_w: i32, canvas_h: i32, ox: i32, oy: i32, w: i32, h: i32) -> Colours {
    let (mut light, mut dark) = ([0xffu8; 3], [0u8; 3]);
    let (mut lo, mut hi) = (u32::MAX, 0u32);
    for y in (oy.max(0)..(oy + h).min(canvas_h)).step_by(2) {
        for x in (ox.max(0)..(ox + w).min(canvas_w)).step_by(2) {
            let at = ((y * canvas_w + x) * 4) as usize;
            if at + 2 >= buf.len() {
                continue;
            }
            let c = [buf[at + 2], buf[at + 1], buf[at]];
            let l = luma(c);
            if l < lo {
                lo = l;
                dark = c;
            }
            if l > hi {
                hi = l;
                light = c;
            }
        }
    }
    Colours { bg: light, fg: dark }
}

/// Paint the menu into `buf` (BGRA, `canvas` pixels). `picture` is the game's own size inside
/// the canvas, centred; `sx` how many canvas pixels make one of the console's.
pub fn paint_console_menu(buf: &mut [u8], canvas: (u32, u32), picture: (u32, u32), sx: u32, menu: &ConsoleMenu) {
    let (cw, ch) = (canvas.0 as i32, canvas.1 as i32);
    let sx = sx.max(1) as i32;
    if buf.len() < (cw * ch * 4) as usize || (menu.rows.is_empty() && menu.ach.is_none()) {
        return;
    }
    // The PlayStation's lines are its own system screens.
    if menu.look == ConsoleLook::Psx {
        return crate::psx_menu::paint_psx_menu(buf, canvas, menu);
    }
    let (pw, ph) = (picture.0 as i32, picture.1 as i32);
    let (ox, oy) = ((cw - pw) / 2, (ch - ph) / 2);
    let (w, h) = (pw / sx, ph);
    let colours = match menu.look {
        ConsoleLook::Gb => gb_inks(buf, cw, ch, ox, oy, pw, ph),
        ConsoleLook::Gbc | ConsoleLook::Nes => Colours { bg: [248, 248, 248], fg: [24, 24, 24] },
        ConsoleLook::Gba => Colours { bg: [240, 240, 248], fg: [32, 32, 64] },
        ConsoleLook::Snes | ConsoleLook::Psx => Colours { bg: [240, 244, 255], fg: [32, 48, 128] },
        ConsoleLook::Md => Colours { bg: [248, 248, 248], fg: [0, 101, 239] },
    };
    let Colours { bg, fg } = colours;
    ROUND.store(menu.look == ConsoleLook::Md, std::sync::atomic::Ordering::Relaxed);
    // The picture behind the menu goes dark, as behind the Save States window: toward the
    // Game Boy's darkest shade, else black (Roy 22-nov: the whole menu).
    let deep = if menu.look == ConsoleLook::Gb { fg } else { [0, 0, 0] };
    let dim = u32::from(menu.dim).min(100);
    for y in oy.max(0)..(oy + ph).min(ch) {
        for x in ox.max(0)..(ox + pw).min(cw) {
            let i = ((y * cw + x) * 4) as usize;
            for (c, d) in [(i, deep[2]), (i + 1, deep[1]), (i + 2, deep[0])] {
                buf[c] = ((u32::from(buf[c]) * (100 - dim) + u32::from(d) * dim) / 100) as u8;
            }
        }
    }
    let mut pad = Pad::new(buf, canvas, picture, sx as u32);
    if let Some(ach) = &menu.ach {
        return paint_ach(&mut pad, menu.look == ConsoleLook::Gb, fg, bg, ach);
    }
    if let Some(sum) = menu.big {
        return paint_with_big(&mut pad, fg, bg, menu, sum);
    }
    let n = menu.rows.len();
    // Every line shows at once (Roy 20-nov, immersion) unless the picture is too short for
    // them: then the window scrolls (long cheat lists).
    let visible = n.min(((h - 16 - TAB_H - 8) / PITCH).max(1) as usize);
    // The chosen line stays in the middle while the list scrolls under it.
    let first = menu.sel.saturating_sub(visible / 2).min(n - visible);
    let bw = if w <= 160 {
        w - 14
    } else if w >= 280 {
        196
    } else {
        168
    };
    let bh = PITCH * visible as i32 + 8;
    let x0 = (w - bw) / 2;
    let y0 = if menu.centred {
        (h - bh - TAB_H + 1) / 2 + if menu.head.is_empty() { 0 } else { (TAB_H - 1) / 2 }
    } else {
        h - bh - 10 - if w <= 160 { 6 } else { 10 }
    };
    // The window: a double line round it.
    let up = if menu.head.is_empty() { 0 } else { TAB_H - 1 };
    let under = corners_under(&pad, x0 - 1, y0 - 1 - up, bw + 2, bh - 1 + TAB_H + 2 + up);
    pad.fill(x0, y0, bw, bh, bg);
    pad.outline(x0, y0, bw, bh, fg);
    pad.outline(x0 + 2, y0 + 2, bw - 4, bh - 4, fg);
    for r in 0..visible {
        let j = first + r;
        let row = &menu.rows[j];
        let y = y0 + 4 + PITCH * r as i32;
        // The top line is an arrow when more lines wait above, the bottom one when more wait
        // below (Roy 22-nov); the chosen line is never one of them.
        let arrow_up = r == 0 && first > 0;
        let arrow_down = r + 1 == visible && first + visible < n;
        if arrow_up || arrow_down {
            let cx = x0 + bw / 2;
            let tri: [i32; 3] = [1, 3, 5];
            for (k, wdt) in tri.iter().enumerate() {
                let ky = if arrow_up { y + 2 + k as i32 } else { y + 6 - k as i32 };
                pad.fill(cx - wdt / 2, ky, *wdt, 1, fg);
            }
            continue;
        }
        let on = j == menu.sel;
        if on {
            pad.fill(x0 + 4, y, bw - 8, PITCH, fg);
        }
        let ink = if on { bg } else { fg };
        // A row with nothing to open: its ink half way to the window's other ink.
        let full = ink;
        let ink = if row.dim { if on { mix(ink, fg, 1) } else { mix(ink, bg, 1) } } else { ink };
        let value = if on && row.choice { format!("<{}>", row.value) } else { row.value.clone() };
        // A long name stops before its value.
        let room = ((bw - 14 - text_width(&value) - 6) / 6).max(1) as usize;
        let label: String = row.label.chars().take(room).collect();
        pad.text(x0 + 7, y + 1, &label, ink, false);
        pad.text(x0 + bw - 7 - text_width(&value), y + 1, &value, ink, false);
        // The spinner turns where the manual comes up once the loading is over.
        if row.book && !row.busy {
            book(&mut pad, x0 + bw - 7 - 7, y + 1, ink);
        }
        if row.busy {
            spinner(&mut pad, x0 + bw - 7 - 7, y + 1, menu.now, full, if on { fg } else { bg });
        }
    }
    // The legend: a tab on the window's foot, the window's width, in its dark ink.
    pad.legend_tab(x0, y0 + bh - 1, bw, menu.tab, fg, bg, false);
    // A light line round window and tab, so it stands out on a dark picture (Roy 22-nov).
    if up > 0 {
        pad.legend_tab(x0, y0 - up, bw, menu.head, fg, bg, false);
    }
    pad.outline(x0 - 1, y0 - 1 - up, bw + 2, bh - 1 + TAB_H + 2 + up, bg);
    round_corners(&mut pad, under, x0 - 1, y0 - 1 - up, bw + 2, bh - 1 + TAB_H + 2 + up);
}


/// The Mega Drive's window has round corners, so it differs from the Nintendo ones (Roy 19-dec).
static ROUND: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
const ROUND_R: i32 = 6;

/// What lies under the window's four corners, before it is drawn: put back outside the round.
fn corners_under(pad: &Pad, x: i32, y: i32, w: i32, h: i32) -> Option<Vec<Option<Rgb>>> {
    if !ROUND.load(std::sync::atomic::Ordering::Relaxed) {
        return None;
    }
    let mut out = Vec::new();
    for (right, foot) in [(false, false), (true, false), (false, true), (true, true)] {
        for j in 0..ROUND_R {
            for i in 0..ROUND_R {
                out.push(pad.get(if right { x + w - 1 - i } else { x + i }, if foot { y + h - 1 - j } else { y + j }));
            }
        }
    }
    Some(out)
}

/// Rounds the drawn window's corners: outside the round the picture comes back; on it, the
/// lines the window's edge has there (its side's lines near the side, its top's near the top)
/// follow the curve.
fn round_corners(pad: &mut Pad, under: Option<Vec<Option<Rgb>>>, x: i32, y: i32, w: i32, h: i32) {
    let Some(under) = under else { return };
    let r = ROUND_R;
    for (c, (right, foot)) in [(false, false), (true, false), (false, true), (true, true)].into_iter().enumerate() {
        let at = |i: i32, j: i32| (if right { x + w - 1 - i } else { x + i }, if foot { y + h - 1 - j } else { y + j });
        let side: Vec<Option<Rgb>> = (0..r).map(|k| { let (px, py) = at(k, r); pad.get(px, py) }).collect();
        let top: Vec<Option<Rgb>> = (0..r).map(|k| { let (px, py) = at(r, k); pad.get(px, py) }).collect();
        for j in 0..r {
            for i in 0..r {
                let (px, py) = at(i, j);
                let d = ((r as f32 - i as f32 - 0.5).powi(2) + (r as f32 - j as f32 - 0.5).powi(2)).sqrt();
                let colour = if d > r as f32 {
                    under[(c as i32 * r * r + j * r + i) as usize]
                } else {
                    let k = (r as f32 - d).floor() as usize;
                    if k >= r as usize {
                        continue;
                    }
                    if i < j { side[k] } else { top[k] }
                };
                if let Some(colour) = colour {
                    pad.dot(px, py, colour);
                }
            }
        }
    }
}

/// The window's width for a picture `w` console pixels wide.
fn window_width(w: i32) -> i32 {
    if w <= 160 {
        w - 14
    } else if w >= 280 {
        196
    } else {
        168
    }
}

/// The window with its double line, head tab and legend tab, as the main menu has.
fn frame(pad: &mut Pad, x0: i32, y0: i32, bw: i32, bh: i32, head: &str, tab: &str, fg: Rgb, bg: Rgb) {
    let up = if head.is_empty() { 0 } else { TAB_H - 1 };
    let under = corners_under(pad, x0 - 1, y0 - 1 - up, bw + 2, bh - 1 + TAB_H + 2 + up);
    pad.fill(x0, y0, bw, bh, bg);
    pad.outline(x0, y0, bw, bh, fg);
    pad.outline(x0 + 2, y0 + 2, bw - 4, bh - 4, fg);
    pad.legend_tab(x0, y0 + bh - 1, bw, tab, fg, bg, false);
    if up > 0 {
        pad.legend_tab(x0, y0 - up, bw, head, fg, bg, false);
    }
    pad.outline(x0 - 1, y0 - 1 - up, bw + 2, bh - 1 + TAB_H + 2 + up, bg);
    round_corners(pad, under, x0 - 1, y0 - 1 - up, bw + 2, bh - 1 + TAB_H + 2 + up);
}

/// A progress bar 5 high: outline, inside filled for `frac`. `on`: on a black line.
fn bar(pad: &mut Pad, x: i32, y: i32, w: i32, frac: f32, fg: Rgb, bg: Rgb, on: bool) {
    let (f, b) = if on { (bg, fg) } else { (fg, bg) };
    pad.fill(x, y, w, 5, f);
    pad.fill(x + 1, y + 1, w - 2, 3, b);
    pad.fill(x + 1, y + 1, ((w - 2) as f32 * frac.clamp(0.0, 1.0)) as i32, 3, f);
}

/// Height of the strip above and below the list that holds the scroll arrows.
const ARROW_H: i32 = 6;

/// A 5-wide, 3-high arrow, solid.
fn arrow(pad: &mut Pad, cx: i32, y: i32, up: bool, ink: Rgb) {
    for k in 0..3 {
        let w = if up { 1 + 2 * k } else { 5 - 2 * k };
        pad.fill(cx - w / 2, y + k, w, 1, ink);
    }
}

/// A 7x7 box: ticked and filled when `on`, empty otherwise. `back` is what lies behind it.
fn check_box(pad: &mut Pad, x: i32, y: i32, on: bool, ink: Rgb, back: Rgb) {
    pad.outline(x, y, 7, 7, ink);
    if on {
        pad.fill(x + 1, y + 1, 5, 5, ink);
        for (dx, dy) in [(1, 3), (2, 4), (3, 3), (4, 2), (5, 1)] {
            pad.dot(x + dx, y + dy, back);
        }
    }
}

pub(crate) fn wrap(s: &str, cols: usize) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for w in s.split_whitespace() {
        match out.last_mut() {
            Some(l) if l.chars().count() + 1 + w.chars().count() <= cols => {
                l.push(' ');
                l.push_str(w);
            }
            _ => out.push(w.chars().take(cols).collect()),
        }
    }
    out
}

pub(crate) fn fit(s: &str, n: usize) -> String {
    if s.chars().count() > n {
        format!("{}..", s.chars().take(n.saturating_sub(2)).collect::<String>().trim_end())
    } else {
        s.to_string()
    }
}

/// PlayStation's rarity names.
pub(crate) fn tier(r: f32) -> &'static str {
    if r <= 0.0 {
        ""
    } else if r < 5.0 {
        "ULTRA RARE"
    } else if r < 15.0 {
        "VERY RARE"
    } else if r < 50.0 {
        "RARE"
    } else {
        "COMMON"
    }
}

pub(crate) fn share(r: f32) -> String {
    if r <= 0.0 {
        String::new()
    } else if r < 1.0 {
        format!("{r:.1}% HAVE IT")
    } else {
        format!("{}% HAVE IT", r.round() as u32)
    }
}

/// A badge `n` console pixels square: its own colours, on the Game Boy the palette's four shades.
fn paint_badge(pad: &mut Pad, x: i32, y: i32, n: i32, px: &[u8], gb: bool, fg: Rgb, bg: Rgb) {
    if px.len() < (n * n * 3) as usize {
        // Still loading: a light square with the ink's dither.
        for j in 0..n {
            for i in 0..n {
                if (i + j) % 2 == 0 {
                    pad.dot(x + i, y + j, mix(fg, bg, 3));
                }
            }
        }
        return;
    }
    let shade = |k: u32| -> Rgb { [0, 1, 2].map(|i| ((fg[i] as u32 * (3 - k) + bg[i] as u32 * k) / 3) as u8) };
    for j in 0..n {
        for i in 0..n {
            let o = ((j * n + i) * 3) as usize;
            let c = [px[o], px[o + 1], px[o + 2]];
            let c = if gb {
                let l = (c[0] as u32 * 30 + c[1] as u32 * 59 + c[2] as u32 * 11) / 100;
                shade((l * 4 / 256).min(3))
            } else {
                c
            };
            pad.dot(x + i, y + j, c);
        }
    }
}

/// The main in-game menu with the big Achievements button as its first line (Roy 27-nov).
fn paint_with_big(pad: &mut Pad, fg: Rgb, bg: Rgb, menu: &ConsoleMenu, sum: AchSum) {
    let (w, h) = (pad.width(), pad.height());
    let bw = window_width(w).max(146.min(w - 14));
    let (big, gap) = (30, 3);
    let rest = &menu.rows[1..];
    let bh = 8 + big + gap + PITCH * rest.len() as i32 + 2;
    let x0 = (w - bw) / 2;
    let y0 = (h - bh - TAB_H + 1) / 2 + if menu.head.is_empty() { 0 } else { (TAB_H - 1) / 2 };
    frame(pad, x0, y0, bw, bh, menu.head, menu.tab, fg, bg);
    let row = &menu.rows[0];
    let on = menu.sel == 0;
    let by = y0 + 4;
    if on {
        pad.fill(x0 + 4, by, bw - 8, big, fg);
    } else {
        pad.outline(x0 + 4, by, bw - 8, big, fg);
    }
    let ink = if on { bg } else { fg };
    let ink = if row.dim { if on { mix(ink, fg, 1) } else { mix(ink, bg, 1) } } else { ink };
    pad.text(x0 + 9, by + 3, &row.label, ink, false);
    let total = sum.total.max(1);
    let pc = if sum.beaten { "BEATEN".to_string() } else { format!("{}%", sum.got * 100 / total) };
    if row.busy {
        spinner(pad, x0 + bw - 9 - 7, by + 3, menu.now, if on { bg } else { fg }, if on { fg } else { bg });
    } else if sum.total > 0 {
        pad.text(x0 + bw - 9 - text_width(&pc), by + 3, &pc, ink, false);
    }
    let bar_ink = if row.dim { mix(fg, bg, 1) } else { fg };
    bar(pad, x0 + 9, by + 13, bw - 18, sum.got as f32 / total as f32, bar_ink, bg, on);
    let l = format!("{} OF {}", sum.got, sum.total);
    let r = format!("{}/{} PTS", sum.points, sum.points_total);
    pad.text(x0 + 9, by + 20, &l, ink, false);
    pad.text(x0 + bw - 9 - text_width(&r), by + 20, &r, ink, false);
    for (i, row) in rest.iter().enumerate() {
        let y = by + big + gap + PITCH * i as i32;
        let on = menu.sel == i + 1;
        if on {
            pad.fill(x0 + 4, y, bw - 8, PITCH, fg);
        }
        let ink = if on { bg } else { fg };
        let ink = if row.dim { if on { mix(ink, fg, 1) } else { mix(ink, bg, 1) } } else { ink };
        let value = if on && row.choice { format!("<{}>", row.value) } else { row.value.clone() };
        let room = ((bw - 14 - text_width(&value) - 6) / 6).max(1) as usize;
        let label: String = row.label.chars().take(room).collect();
        pad.text(x0 + 7, y + 1, &label, ink, false);
        pad.text(x0 + bw - 7 - text_width(&value), y + 1, &value, ink, false);
        if row.book && !row.busy {
            book(pad, x0 + bw - 7 - 7, y + 1, ink);
        }
        if row.busy {
            spinner(pad, x0 + bw - 7 - 7, y + 1, menu.now, if on { bg } else { fg }, if on { fg } else { bg });
        }
    }
}

/// The achievements window: the list (badge, title, points; rarity and date or share under
/// it), or one achievement (title bar, badge with the facts beside it, the description).
fn paint_ach(pad: &mut Pad, gb: bool, fg: Rgb, bg: Rgb, m: &AchMenu) {
    let (w, h) = (pad.width(), pad.height());
    let bw = if w <= 160 { w - 14 } else { 196.min(w - 24) };
    let x0 = (w - bw) / 2;
    let cols = ((bw - 14) / 6) as usize;
    let grey = mix(fg, bg, 1);
    let sum = m.sum;
    if !m.detail {
        let ih = 20;
        let n = m.shown.len();
        let vis = (((h - 57) / ih) as usize).clamp(1, 4).min(n.max(1));
        let bh = 8 + 17 + ARROW_H * 2 + ih * vis as i32 + 2;
        let y0 = (h - bh - TAB_H + 1) / 2 + (TAB_H - 1) / 2;
        frame(pad, x0, y0, bw, bh, if m.todo { "ACHIEVEMENTS: TO EARN" } else { "ACHIEVEMENTS: ALL" }, TAB_ACH_LIST, fg, bg);
        // Header: the count and its bar; a beaten game says BEATEN, a finished one MASTERED.
        let (l, r) = if sum.mastered() {
            ("MASTERED".to_string(), String::new())
        } else {
            (format!("{}/{}", sum.got, sum.total), format!("{}/{} PTS", sum.points, sum.points_total))
        };
        pad.text(x0 + 7, y0 + 5, &l, fg, false);
        let bx = x0 + 7 + text_width(&l) + 5;
        let cup_w = if sum.mastered() { 11 + 5 } else { 0 };
        let rw = if r.is_empty() { 0 } else { text_width(&r) + 5 };
        let bwid = bw - 7 - rw - cup_w - (bx - x0);
        bar(pad, bx, y0 + 6, bwid, sum.got as f32 / sum.total.max(1) as f32, fg, bg, false);
        if !r.is_empty() {
            pad.text(x0 + bw - 7 - text_width(&r), y0 + 5, &r, fg, false);
        }
        if sum.mastered() {
            for (i, j) in cells(&CUP) {
                pad.dot(x0 + bw - 7 - 11 + i, y0 + 3 + j, fg);
            }
        }
        pad.fill(x0 + 5, y0 + 15, bw - 10, 1, fg);
        if n == 0 {
            let s = "ALL EARNED!";
            pad.text(x0 + (bw - text_width(s)) / 2, y0 + 17 + (ih - 7) / 2, s, fg, false);
            return;
        }
        let first = m.sel.saturating_sub(vis / 2).min(n - vis);
        let tc = ((bw - 7 - 28 - 18) / 6) as usize;
        for r in 0..vis {
            let j = first + r;
            let a = &m.entries[m.shown[j]];
            let y = y0 + 17 + ARROW_H + ih * r as i32;
            let on = j == m.sel;
            if on {
                pad.fill(x0 + 4, y, bw - 8, ih, fg);
                pad.fill(x0 + 6, y + 1, 18, 18, bg);
            }
            let ink = if on { bg } else { fg };
            let soft = if on { mix(bg, fg, 1) } else { grey };
            paint_badge(pad, x0 + 7, y + 2, 16, &a.badge16, gb, fg, bg);
            pad.text(x0 + 28, y + 2, &fit(&a.title, tc), if a.got || on { ink } else { soft }, false);
            // Earned: a ticked box; still to earn: an empty one.
            check_box(pad, x0 + bw - 7 - 7, y + 2, a.got, ink, if on { fg } else { bg });
            let p = a.points.to_string();
            pad.text(x0 + bw - 7 - 7 - 4 - text_width(&p), y + 2, &p, if a.got || on { ink } else { soft }, false);
            let line2 = if a.got && !on { mix(fg, grey, 1) } else if a.got { ink } else { soft };
            pad.text(x0 + 28, y + 11, if a.progress.is_empty() { tier(a.rarity) } else { &a.progress }, line2, false);
        }
        // More above / below: a real arrow in a strip of its own, centred over the list.
        let cx = x0 + bw / 2;
        if first > 0 {
            arrow(pad, cx, y0 + 17 + 1, true, fg);
        }
        if first + vis < n {
            arrow(pad, cx, y0 + 17 + ARROW_H + ih * vis as i32 + 1, false, fg);
        }
        return;
    }
    let Some(&idx) = m.shown.get(m.sel) else { return };
    let a = &m.entries[idx];
    let tl: Vec<String> = wrap(&a.title, cols).into_iter().take(2).collect();
    let dl: Vec<String> = wrap(&a.description, cols).into_iter().take(4).collect();
    let th = PITCH * tl.len().max(1) as i32 + 2;
    let counter = !a.got && !a.progress.is_empty();
    let bh = 4 + th + 4 + 34 + 5 + PITCH * dl.len() as i32 + if counter { 11 } else { 0 } + 6;
    let y0 = (h - bh - TAB_H + 1) / 2 + (TAB_H - 1) / 2;
    frame(pad, x0, y0, bw, bh, &format!("ACHIEVEMENT {}/{}", m.sel + 1, m.shown.len()), TAB_ACH_ONE, fg, bg);
    // The title in the black bar, as a chosen line.
    pad.fill(x0 + 4, y0 + 4, bw - 8, th, fg);
    for (i, l) in tl.iter().enumerate() {
        pad.text(x0 + 7, y0 + 6 + PITCH * i as i32, l, bg, false);
    }
    check_box(pad, x0 + bw - 7 - 7, y0 + 5, a.got, bg, fg);
    // The badge, the facts beside it.
    let by = y0 + 4 + th + 4;
    pad.outline(x0 + 6, by, 34, 34, fg);
    paint_badge(pad, x0 + 7, by + 1, 32, &a.badge32, gb, fg, bg);
    let facts = [
        (format!("{} POINT{}", a.points, if a.points == 1 { "" } else { "S" }), fg),
        (if a.got { format!("EARNED {}", a.date) } else { "NOT YET EARNED".to_string() }, fg),
        (tier(a.rarity).to_string(), grey),
        (share(a.rarity), grey),
    ];
    for (i, (t, c)) in facts.iter().enumerate() {
        pad.text(x0 + 46, by + 1 + PITCH * i as i32, &fit(t, ((bw - 46 - 7) / 6) as usize), *c, false);
    }
    // The description under a line.
    let ry = by + 34 + 2;
    pad.fill(x0 + 5, ry, bw - 10, 1, fg);
    for (i, l) in dl.iter().enumerate() {
        pad.text(x0 + 7, ry + 3 + PITCH * i as i32, l, fg, false);
    }
    // A counter still running: its bar under the description.
    if counter {
        let y = ry + 3 + PITCH * dl.len() as i32;
        let bwid = bw - 14 - text_width(&a.progress) - 5;
        bar(pad, x0 + 7, y + 1, bwid, a.progress_pct / 100.0, fg, bg, false);
        pad.text(x0 + bw - 7 - text_width(&a.progress), y, &a.progress, fg, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn menu(look: ConsoleLook) -> ConsoleMenu {
        let row = |l: &str, v: &str, c| MenuRow { label: l.into(), value: v.into(), choice: c, dim: false, busy: false, book: false };
        ConsoleMenu {
            look,
            rows: vec![row("Dot Matrix", "On", false), row("Palette", "DMG", true), row("Ghosting", "On", false)],
            sel: 1,
            tab: TAB_CLOSE,
            head: "",
            centred: false,
            now: 0,
            dim: 45,
            big: None,
            ach: None,
        }
    }

    #[test]
    fn the_menu_lies_low_and_leaves_the_top_of_the_picture_alone() {
        let mut buf = vec![0x40u8; 240 * 160 * 4];
        let m = menu(ConsoleLook::Gbc);
        paint_console_menu(&mut buf, (240, 160), (160, 144), 1, &m);
        let row = |y: usize| &buf[(y * 240 + 120) * 4..(y * 240 + 120) * 4 + 4];
        // The whole picture goes dark behind the menu (Roy 22-nov), the top included.
        let dark = (0x40u32 * (100 - u32::from(m.dim).min(100)) / 100) as u8;
        assert_eq!(row(10), &[dark, dark, dark, 0x40], "the picture's top is dimmed like the rest");
        assert!(buf.chunks(4).any(|p| p == [248, 248, 248, 0xff]), "the window is light");
    }

    #[test]
    fn a_tv_picture_is_drawn_two_canvas_pixels_to_a_pixel() {
        let mut buf = vec![0u8; 602 * 224 * 4];
        paint_console_menu(&mut buf, (602, 224), (602, 224), 2, &menu(ConsoleLook::Snes));
        let lit = buf.chunks(4).filter(|p| p[3] == 0xff).count();
        assert!(lit > 0 && lit % 2 == 0);
    }

    #[test]
    fn a_short_frame_is_left_alone() {
        let mut buf = vec![0u8; 16];
        paint_console_menu(&mut buf, (240, 160), (160, 144), 1, &menu(ConsoleLook::Gb));
        assert_eq!(buf, vec![0u8; 16]);
    }
}

/// The trophy of the console's own marks, 11 x 10, drawn by hand (Roy 28-nov).
pub(crate) const CUP: [&str; 10] = [
    "###########",
    "#.#######.#",
    "#.#######.#",
    ".#.#####.#.",
    "...#####...",
    "....###....",
    ".....#.....",
    "....###....",
    "...#####...",
    "...#####...",
];

/// The open "no" sign at the trophy's foot, 7 x 7: ring and one diagonal.
pub(crate) const NO_SIGN: [&str; 7] = ["..###..", ".#...#.", "#.#...#", "#..#..#", "#...#.#", ".#...#.", "..###.."];

pub(crate) fn cells(rows: &[&str]) -> Vec<(i32, i32)> {
    let mut v = Vec::new();
    for (j, r) in rows.iter().enumerate() {
        for (i, ch) in r.chars().enumerate() {
            if ch == '#' {
                v.push((i as i32, j as i32));
            }
        }
    }
    v
}

/// The cells inside the sign's ring: they stay light.
pub(crate) fn ring_inside(rows: &[&str]) -> Vec<(i32, i32)> {
    let mut v = Vec::new();
    for (j, r) in rows.iter().enumerate() {
        let (Some(a), Some(b)) = (r.find('#'), r.rfind('#')) else { continue };
        for (i, ch) in r.chars().enumerate() {
            if ch == '.' && i > a && i < b {
                v.push((i as i32, j as i32));
            }
        }
    }
    v
}

/// What the console draws over its own game picture while playing (Roy 28-nov): an unlocked
/// achievement as a dark tab hanging from the top edge, and the struck trophy at the top right
/// while RetroAchievements waits (cheats on).
pub struct ConsoleMarks<'a> {
    pub look: ConsoleLook,
    /// The achievement's title and how far its tab is down (0 hidden, 1 fully down).
    pub unlock: Option<(&'a str, f32)>,
    pub ra_off: bool,
    /// A short note (the picture shape just switched) and how far its tab is down.
    pub note: Option<(&'a str, f32)>,
    /// The FPS counter's number, lower left.
    pub fps: Option<u32>,
    /// Fast-forward: 0 off, 1 held, 2 latched.
    pub ff: u8,
    /// Rewind: how far it has gone (0..=100) while the button is held.
    pub rewind: Option<u8>,
}

/// The fast-forward / rewind arrows, 4 x 7 each, two side by side.
const ARROWS: [&str; 7] = ["#...#...", "##..##..", "###.###.", "########", "###.###.", "##..##..", "#...#..."];

impl ConsoleMarks<'_> {
    pub fn any(&self) -> bool {
        self.unlock.is_some() || self.note.is_some() || self.ra_off || self.fps.is_some() || self.ff > 0 || self.rewind.is_some()
    }
}

fn look_inks(look: ConsoleLook, buf: &[u8], cw: i32, ch: i32, ox: i32, oy: i32, pw: i32, ph: i32) -> Colours {
    match look {
        ConsoleLook::Gb => {
            let c = gb_inks(buf, cw, ch, ox, oy, pw, ph);
            // A picture of one colour gives no two inks: the DMG's then.
            if luma(c.bg).saturating_sub(luma(c.fg)) < 600 {
                Colours { bg: [155, 188, 15], fg: [15, 56, 15] }
            } else {
                c
            }
        }
        ConsoleLook::Gbc | ConsoleLook::Nes => Colours { bg: [248, 248, 248], fg: [24, 24, 24] },
        ConsoleLook::Gba => Colours { bg: [240, 240, 248], fg: [32, 32, 64] },
        ConsoleLook::Snes | ConsoleLook::Psx => Colours { bg: [240, 244, 255], fg: [32, 48, 128] },
        ConsoleLook::Md => Colours { bg: [248, 248, 248], fg: [0, 101, 239] },
    }
}

/// Paint the marks into `buf` (BGRA, `canvas` pixels), at the console's own pixels like the
/// in-game menu, so the console's shader goes over them.
pub fn paint_console_marks(buf: &mut [u8], canvas: (u32, u32), picture: (u32, u32), sx: u32, marks: &ConsoleMarks) {
    let (cw, ch) = (canvas.0 as i32, canvas.1 as i32);
    if buf.len() < (cw * ch * 4) as usize || !marks.any() {
        return;
    }
    if marks.look == ConsoleLook::Psx {
        return crate::psx_menu::paint_psx_marks(buf, canvas, marks);
    }
    let (pw, ph) = (picture.0 as i32, picture.1 as i32);
    let (ox, oy) = ((cw - pw) / 2, (ch - ph) / 2);
    let Colours { bg: light, fg: dark } = look_inks(marks.look, buf, cw, ch, ox, oy, pw, ph);
    let mut pad = Pad::new(buf, canvas, picture, sx);
    let w = pad.width();
    let cup = cells(&CUP);
    if let Some((title, down)) = marks.unlock {
        let room = ((w - 8 - 23 + 1) / 6).max(4) as usize;
        let t = fit(&title.to_uppercase(), room);
        let (bw, bh) = (text_width(&t) + 11 + 4 + 8, 13);
        let x0 = (w - bw) / 2;
        let y0 = (-(bh + 1) as f32 * (1.0 - down)).round() as i32;
        pad.fill(x0, y0, bw, bh, dark);
        pad.outline(x0 - 1, y0 - 1, bw + 2, bh + 2, light);
        for &(x, y) in &cup {
            pad.dot(x0 + 4 + x, y0 + 1 + y, light);
        }
        pad.text(x0 + 4 + 11 + 4, y0 + 3, &t, light, false);
    }
    if let Some((text, down)) = marks.note {
        let room = ((w - 8 - 8 + 1) / 6).max(4) as usize;
        let t = fit(text, room);
        let (bw, bh) = (text_width(&t) + 8, 13);
        let x0 = (w - bw) / 2;
        let y0 = (-(bh + 1) as f32 * (1.0 - down)).round() as i32;
        pad.fill(x0, y0, bw, bh, dark);
        pad.outline(x0 - 1, y0 - 1, bw + 2, bh + 2, light);
        pad.text(x0 + 4, y0 + 3, &t, light, false);
    }
    if let Some(n) = marks.fps {
        let t = format!("{n} FPS");
        let (bw, bh) = (text_width(&t) + 8, 13);
        let (x0, y0) = (3, pad.height() - bh - 3 - if marks.ra_off { 14 } else { 0 });
        pad.fill(x0, y0, bw, bh, dark);
        pad.outline(x0 - 1, y0 - 1, bw + 2, bh + 2, light);
        pad.text(x0 + 4, y0 + 3, &t, light, false);
    }
    let arrows = |pad: &mut Pad, x: i32, y: i32, back: bool, c: Rgb| {
        for (j, r) in ARROWS.iter().enumerate() {
            for (i, ch) in r.chars().enumerate() {
                if ch == '#' {
                    pad.dot(x + if back { 7 - i as i32 } else { i as i32 }, y + j as i32, c);
                }
            }
        }
    };
    if marks.ff > 0 {
        // A small tab at the top right; latched on = a bar after the arrows (>>I).
        let (bw, bh) = (if marks.ff == 2 { 19 } else { 16 }, 13);
        let (x0, y0) = (w - bw - 3, 3);
        pad.fill(x0, y0, bw, bh, dark);
        pad.outline(x0 - 1, y0 - 1, bw + 2, bh + 2, light);
        arrows(&mut pad, x0 + 4, y0 + 3, false, light);
        if marks.ff == 2 {
            pad.fill(x0 + 4 + 9, y0 + 3, 2, 7, light);
        }
    }
    if let Some(fill) = marks.rewind {
        // A tab hanging from the top edge, centred: the arrows and the time bar.
        let (track, bw, bh) = (88, 5 + 8 + 5 + 88 + 5, 17);
        let (x0, y0) = ((w - bw) / 2, 0);
        pad.fill(x0, y0, bw, bh, dark);
        pad.outline(x0 - 1, y0 - 1, bw + 2, bh + 2, light);
        arrows(&mut pad, x0 + 5, y0 + 5, true, light);
        let bx = x0 + 5 + 8 + 5;
        pad.outline(bx, y0 + 5, track, 7, light);
        pad.fill(bx + 2, y0 + 7, (track - 4) * i32::from(fill) / 100, 3, light);
    }
    if marks.ra_off {
        let (x0, y0) = (3, pad.height() - 14);
        let (sx0, sy0) = (8, 4);
        let sign: Vec<(i32, i32)> = cells(&NO_SIGN).into_iter().map(|(x, y)| (sx0 + x, sy0 + y)).collect();
        let hole: Vec<(i32, i32)> = ring_inside(&NO_SIGN).into_iter().map(|(x, y)| (sx0 + x, sy0 + y)).collect();
        let near = |p: &(i32, i32)| sign.iter().chain(hole.iter()).any(|s| (s.0 - p.0).abs() <= 1 && (s.1 - p.1).abs() <= 1);
        let body: Vec<(i32, i32)> = cup.iter().copied().filter(|p| !near(p)).collect();
        for &(x, y) in body.iter().chain(sign.iter()) {
            for dy in -1..=1 {
                for dx in -1..=1 {
                    pad.dot(x0 + x + dx, y0 + y + dy, light);
                }
            }
        }
        for &(x, y) in body.iter().chain(sign.iter()) {
            pad.dot(x0 + x, y0 + y, dark);
        }
        for &(x, y) in &hole {
            pad.dot(x0 + x, y0 + y, light);
        }
    }
}
