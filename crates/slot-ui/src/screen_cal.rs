//! General > Screen Calibration: the panel's colours set by eye on the console itself, no phone needed.
//! The test picture fills the screen; the tabs (the steps), the sliders, the help line and the
//! legend lie over it and fade away when no button is pressed, so the picture is judged whole.

use crate::draw::{Canvas, Draw, TexId, OUT_H};
use crate::plate::{
    arrows_hint_face, centred_hints, hint_face, keys_hint_face, tint_mask, UndoFace, HINT_H,
    LEGEND_GAP,
};
use crate::power_menu::MENU_H;
use crate::quick_menu::{help_line_face, quick_value_face, HELP_Y, LEGEND_Y, QUICK_EDGE};
use crate::text;
use crate::theme;

/// The steps, as the GRAVY Manager's Screen tab has them.
pub const CAL_STEPS: [&str; 6] = ["White", "Red", "Green", "Blue", "Check", "Color"];
pub const CAL_SLIDERS: [&str; 5] = ["Warmth", "Tint", "Curve", "Saturation", "Contrast"];
const CAL_HINTS: [&str; 6] = [
    "Adjust until white is neutral and grey has no tint",
    "Adjust until the squares blend into the lines",
    "Adjust until the squares blend into the lines",
    "Adjust until the squares blend into the lines",
    "Adjust until the grey squares blend in and look neutral",
    "Adjust for natural skin tones and visible steps in every shade",
];
const GLYPHS: &str = "0123456789+-.%";
const LABEL_PX: f32 = 18.0;

/// The TV menu: its green, the green of a line not chosen, the dark see-through band under
/// the words (Roy 19-nov: a touch lighter than first drawn), the margin and the line pitch.
const OSD_GREEN: [f32; 4] = [64.0 / 255.0, 1.0, 96.0 / 255.0, 1.0];
const OSD_DIM: [f32; 4] = [44.0 / 255.0, 178.0 / 255.0, 70.0 / 255.0, 1.0];
const OSD_BAND: [f32; 4] = [0.0, 0.0, 0.0, 0.62];
const OSD_EDGE: f32 = 32.0;
const OSD_LINE: f32 = 40.0;
/// The slider's bar: so many blocks, each two cells wide with a cell between.
const OSD_BLOCKS: usize = 24;

/// The TV menu's own block letters, five by seven cells, drawn as they were on old sets
/// (no font of any real TV: made for slot).
pub(crate) const OSD_FONT: &[(char, [u8; 7])] = &[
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
    ('&', [0b01100, 0b10010, 0b10100, 0b01000, 0b10101, 0b10010, 0b01101]),
    (':', [0b00000, 0b01100, 0b01100, 0b00000, 0b01100, 0b01100, 0b00000]),
    ('?', [0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b00000, 0b00100]),
    ('%', [0b11001, 0b11010, 0b00010, 0b00100, 0b01000, 0b01011, 0b10011]),
];

/// Width of a line of block letters at `k` pixels a cell.
fn osd_width(s: &str, k: u32) -> f32 {
    let n = s.chars().count() as f32;
    (n * 6.0 - 1.0) * k as f32
}

/// A line of block letters at (x, y), `k` pixels a cell: each row of a letter drawn as its
/// runs of lit cells, so a line is a few hundred rectangles at most.
fn osd_text(out: &mut Vec<Draw>, x: f32, y: f32, s: &str, k: u32, colour: [f32; 4]) {
    let k = k as f32;
    let (x, y) = (x.round(), y.round());
    for (i, ch) in s.chars().enumerate() {
        let Some((_, rows)) = OSD_FONT.iter().find(|(c, _)| *c == ch) else { continue };
        let gx = x + i as f32 * 6.0 * k;
        for (j, bits) in rows.iter().enumerate() {
            let mut c = 0;
            while c < 5 {
                if bits & (0b10000 >> c) == 0 {
                    c += 1;
                    continue;
                }
                let from = c;
                while c < 5 && bits & (0b10000 >> c) != 0 {
                    c += 1;
                }
                out.push(Draw::Rect { x: gx + from as f32 * k, y: y + j as f32 * k, w: (c - from) as f32 * k, h: k, colour });
            }
        }
    }
}

/// A slider as a TV shows one: tall blocks up to the value, a thin dash after.
fn osd_bar(out: &mut Vec<Draw>, x: f32, y: f32, at: f32, colour: [f32; 4]) {
    let k = 3.0;
    let filled = (at.clamp(0.0, 1.0) * OSD_BLOCKS as f32).round() as usize;
    for i in 0..OSD_BLOCKS {
        let bx = x + i as f32 * 3.0 * k;
        if i < filled {
            out.push(Draw::Rect { x: bx, y, w: 2.0 * k, h: 7.0 * k, colour });
        } else {
            out.push(Draw::Rect { x: bx, y: y + 3.0 * k, w: 2.0 * k, h: k, colour });
        }
    }
}

/// The top band holding the tabs.
pub const CAL_TOP: f32 = 74.0;
const TAB_Y: f32 = 22.0;
const TAB_PAD: f32 = 16.0;
const ROW_H: f32 = 44.0;
const PANEL_GAP: f32 = 12.0;
const TRACK_X: f32 = 268.0;
const TRACK_W: f32 = 230.0;
const KNOB: f32 = 18.0;
/// The ground under the bars: the menus' black, solid so the picture never shows through.
const GROUND: [f32; 4] = [5.0 / 255.0, 5.0 / 255.0, 5.0 / 255.0, 1.0];

/// Where the bars end and the picture shows on its own, for a step with `rows` sliders.
pub fn cal_panel_top(rows: usize) -> f32 {
    HELP_Y - PANEL_GAP - ROW_H * rows as f32 - if rows > 0 { PANEL_GAP } else { 0.0 }
}

/// An explanation page for a function that leaves the booklet for the screen itself (Roy
/// 20-nov): the booklet lies in your lap, out of sight, while you work on the screen, so its
/// page tells what is going on, in the vein of the Manager's: the story in italics in the
/// double frame, a short list in Regular 16 with round dots, the page's help line.
pub struct Explain {
    /// The box's words, wrapped to fill its width.
    pub text: &'static str,
    pub bullets: &'static [&'static str],
    pub help: &'static str,
}

/// Calibrate Screen's page.
pub const CAL_EXPLAIN: Explain = Explain {
    text: "Set the colors of your screen by eye. Press Start and a test picture fills the whole screen. Change the settings until it looks right, then press A to save.",
    bullets: &[
        "Warmth makes white look cooler or warmer.",
        "Tint makes white look greener or pinker.",
        "Curve makes the grey tones darker or lighter.",
        "Saturation makes the colors paler or richer.",
        "Contrast makes the picture flatter or stronger.",
    ],
    help: "Use L1 and R1 to switch between the six test pictures.",
};

/// Save States' page, shown while the booklet drops to the console's own picture of them.
pub const STATES_EXPLAIN: Explain = Explain {
    text: "Save States keep your game exactly where you left it. Open them and your saved states lie in front of you. Pick one to carry on from that moment.",
    bullets: &[
        "Press Left or Right to browse your states.",
        "Press A to load the selected state.",
        "Press Y to delete it. You are asked first.",
        "Press B to close this page.",
    ],
    help: "Each state shows a picture of the moment you saved it.",
};

/// Game Settings' page in the main menu (Roy 28-nov): the console's own menu over its last
/// picture. (Was the in-game Screen page's, which no longer has an explain page.)
pub const SCREEN_EXPLAIN: Explain = Explain {
    text: "Choose how the games of each console look and play. The manual drops away and the console's own menu appears over a test picture, so you see every change as it will look in a game.",
    bullets: &[
        "Press L1 or R1 to change the console.",
        "Press Up or Down to select a setting, Left or Right to change it.",
        "Press B to save and return to the manual.",
    ],
    help: "Gameplay settings count for every console.",
};

/// The in-game Gameplay page: the console's own menu over the game too.
pub const GAMEPLAY_EXPLAIN: Explain = Explain {
    text: "Change how the game plays while the game stays in view. The manual drops away, so you can try each setting right away and then carry on playing.",
    bullets: &[
        "Press Up or Down to select a setting.",
        "Press Left or Right to change it.",
        "Press B to save and return to the manual.",
    ],
    help: "The settings you see depend on the console you are playing.",
};

/// How wide the box's words may run: the column less the frame and its padding on each side.
const EXPLAIN_W: f32 = crate::quick_menu::BookPage::R - crate::quick_menu::BookPage::M - 2.0 * 26.0;

/// The box's words broken into lines that fill its width.
pub fn explain_lines(e: &Explain) -> Vec<String> {
    let Some(font) = text::italic_font() else { return vec![e.text.to_string()] };
    let mut out = Vec::new();
    let mut line = String::new();
    for word in e.text.split_whitespace() {
        let next = if line.is_empty() { word.to_owned() } else { format!("{line} {word}") };
        if text::line_width(font, &next, 19.0, 0.0) > EXPLAIN_W && !line.is_empty() {
            out.push(std::mem::replace(&mut line, word.to_owned()));
        } else {
            line = next;
        }
    }
    if !line.is_empty() {
        out.push(line);
    }
    out
}

/// The faces of an explanation page in order: its lines, its list, its help line.
pub fn explain_faces(e: &Explain) -> Vec<UndoFace> {
    use crate::keyboard::{guide_italic_face, guide_note_face};
    let mut out: Vec<UndoFace> = explain_lines(e).iter().map(|l| guide_italic_face(l, false)).collect();
    out.extend(e.bullets.iter().map(|l| guide_note_face(l)));
    out.push(crate::quick_menu::book_help_face(e.help));
    out
}

fn screen_cal_book_faces() -> Vec<UndoFace> {
    howto_faces(&CAL_HOWTO)
}

fn tintd(tex: TexId, x: f32, y: f32, w: f32, h: f32, colour: [f32; 4]) -> Draw {
    Draw::Tint { x: x.round(), y: y.round(), w, h, tex, colour }
}

/// Draws an explanation page's body between its header and footer rules; `faces` as
/// `explain_faces` made them for `e`. The help line goes to `BookPage::finish`.
pub fn draw_explain_page(out: &mut Vec<Draw>, (m, r): (f32, f32), e: &Explain, faces: &[(TexId, u32, u32)], ink: crate::theme::Ink) {
    let (nl, nb) = (faces.len().saturating_sub(e.bullets.len() + 1), e.bullets.len());
    if faces.len() < nl + nb {
        return;
    }
    let text = ink.text;
    let rect = |out: &mut Vec<Draw>, x: f32, y: f32, w: f32, h: f32| out.push(Draw::Rect { x, y, w, h, colour: text });
    // as the Manager's box and list (keyboard.rs draw_manager)
    const EDGE: f32 = 8.0;
    const IN: f32 = 14.0;
    const LINE_IT: f32 = 25.0;
    const BASE: f32 = 24.0;
    const LINE: f32 = 24.0;
    let frame_h = LINE_IT * nl as f32 + 2.0 * (EDGE + IN) - 14.0;
    let list_h = LINE * nb as f32;
    let head = crate::quick_menu::BookPage::HEAD + 2.0;
    let foot = crate::quick_menu::BookPage::FOOT;
    let gap = ((foot - head - frame_h - list_h) / 3.0).floor();
    let top = head + gap;
    rect(out, m, top, r - m, 3.0);
    rect(out, m, top + frame_h - 3.0, r - m, 3.0);
    rect(out, m, top, 3.0, frame_h);
    rect(out, r - 3.0, top, 3.0, frame_h);
    let (i0, i1, j0, j1) = (m + 7.0, r - 7.0, top + 7.0, top + frame_h - 7.0);
    rect(out, i0, j0, i1 - i0, 1.0);
    rect(out, i0, j1 - 1.0, i1 - i0, 1.0);
    rect(out, i0, j0, 1.0, j1 - j0);
    rect(out, i1 - 1.0, j0, 1.0, j1 - j0);
    let tx = m + EDGE + IN + 4.0;
    let first = (top + frame_h / 2.0 - LINE_IT * nl as f32 / 2.0 + 20.0).round();
    for (i, f) in faces[..nl].iter().enumerate() {
        let base = first + LINE_IT * i as f32;
        out.push(tintd(f.0, tx - 1.0, base - BASE, f.1 as f32, f.2 as f32, text));
    }
    let list_top = top + frame_h + gap;
    for (i, f) in faces[nl..nl + nb].iter().enumerate() {
        let base = list_top + 16.0 + LINE * i as f32;
        crate::quick_menu::round_dot(out, m + 4.0, base - 8.5, 5.0, text);
        out.push(tintd(f.0, m + 16.0 - 1.0, base - 18.0, f.1 as f32, f.2 as f32, text));
    }
}

/// A "How to" page of the manual (Game Settings A, Calibration A): numbered steps, then a
/// red box or the one table, and for Game Settings a drawing of the console's own menu.
pub struct HowTo {
    pub head: &'static str,
    /// Each step's baseline and its lines.
    pub steps: &'static [(f32, &'static [&'static str])],
    pub red_box: &'static [&'static str],
    pub table: &'static [(&'static str, &'static str)],
    pub page: usize,
    pub figure: bool,
}

pub const GAME_HOWTO: HowTo = HowTo {
    head: "How to Use Game Settings",
    steps: &[
        (84.0, &["Press A to start. The manual drops away and the", "console's own menu appears over a test picture."]),
        (150.0, &["Press L1 or R1 to choose a console."]),
        (196.0, &["Choose Screen Settings or Gameplay Settings", "and change a setting with left and right.", "The test picture shows how a game will look."]),
        (280.0, &["Press B to return to the manual."]),
    ],
    red_box: &["Gameplay Settings (Fast Forward, Rewind, Turbo Buttons and Rumble)", "are the same for every console."],
    table: &[],
    page: 5,
    figure: true,
};

pub const CAL_HOWTO: HowTo = HowTo {
    head: "How to Calibrate the Screen",
    steps: &[
        (84.0, &["Press A to start. A test picture fills the whole screen."]),
        (110.0, &["Change the settings until it looks right.", "L1 and R1 switch between the six test pictures."]),
        (154.0, &["Press A to save. The settings apply to every game."]),
    ],
    red_box: &[],
    table: &[
        ("Warmth", "White looks cooler or warmer."),
        ("Tint", "White looks greener or pinker."),
        ("Curve", "Grey tones get darker or lighter."),
        ("Saturation", "Colors get paler or richer."),
        ("Contrast", "The picture gets flatter or stronger."),
    ],
    page: 6,
    figure: false,
};

const FIGURE_WORDS: [(&str, f32); 4] = [("< GAME BOY >", 13.0), ("SCREEN SETTINGS", 11.5), ("GAMEPLAY SETTINGS", 11.5), ("A SELECT   B CLOSE", 10.5)];

/// A How to page's faces: the head, every step's lines, the red box's lines, the table's two
/// heads and its cells, the figure's words.
pub fn howto_faces(h: &HowTo) -> Vec<UndoFace> {
    use crate::quick_menu::{manual_head_face, manual_line, manual_line_tr};
    let mut out = vec![manual_head_face(h.head)];
    for (_, lines) in h.steps {
        out.extend(lines.iter().map(|l| manual_line(l, 16.0, false)));
    }
    out.extend(h.red_box.iter().map(|l| manual_line(l, 16.0, false)));
    if !h.table.is_empty() {
        out.push(manual_line("Setting", 15.5, true));
        out.push(manual_line("What it changes", 15.5, true));
        for (a, b) in h.table {
            out.push(manual_line(a, 16.0, false));
            out.push(manual_line(b, 16.0, false));
        }
    }
    if h.figure {
        out.extend(FIGURE_WORDS.iter().map(|(t, px)| manual_line_tr(t, *px, true, 1.0)));
    }
    out
}

/// Draws a How to page on a `BookPage` begun with no head; `faces` as `howto_faces` made them.
pub fn draw_howto(out: &mut Vec<Draw>, ox: f32, h: &HowTo, faces: &[(TexId, u32, u32)], ink: crate::theme::Ink) {
    use crate::quick_menu::{manual_put, manual_step, MANUAL_LEFT, MANUAL_RED, MANUAL_RIGHT};
    let (l, r) = (ox + MANUAL_LEFT, ox + MANUAL_RIGHT);
    let mut f = faces.iter().copied();
    if let Some(head) = f.next() {
        out.push(tintd(head.0, l - 1.0, crate::quick_menu::BookPage::HEAD - 8.0 - crate::quick_menu::BookPage::LINE_BASE, head.1 as f32, head.2 as f32, MANUAL_RED));
    }
    let rect = |out: &mut Vec<Draw>, x: f32, y: f32, w: f32, hh: f32, c: [f32; 4]| out.push(Draw::Rect { x, y, w, h: hh, colour: c });
    let frame = |out: &mut Vec<Draw>, x0: f32, y0: f32, x1: f32, y1: f32, t: f32, c: [f32; 4]| {
        rect(out, x0, y0, x1 - x0, t, c);
        rect(out, x0, y1 - t, x1 - x0, t, c);
        rect(out, x0, y0, t, y1 - y0, c);
        rect(out, x1 - t, y0, t, y1 - y0, c);
    };
    for (n, (y, lines)) in h.steps.iter().enumerate() {
        manual_step(out, n + 1, l, *y, 1.0);
        for k in 0..lines.len() {
            if let Some(face) = f.next() {
                manual_put(out, face, l + 28.0, y + 18.0 * k as f32, ink.text);
            }
        }
    }
    if !h.red_box.is_empty() {
        frame(out, l, 330.0, r, 378.0, 1.2, MANUAL_RED);
        for k in 0..h.red_box.len() {
            if let Some(face) = f.next() {
                manual_put(out, face, l + 12.0, 349.0 + 18.0 * k as f32, MANUAL_RED);
            }
        }
    }
    if !h.table.is_empty() {
        // the manual's one table: a grey head row, a rule under each row, a line between
        let ty = 182.0;
        crate::quick_menu::halftone(out, l, ty, r - l, 20.0, 0, ink.text);
        let (a, b) = (f.next(), f.next());
        if let Some(a) = a {
            manual_put(out, a, l + 70.0 - (a.1 as f32 - 8.0) / 2.0, ty + 15.0, ink.text);
        }
        if let Some(b) = b {
            manual_put(out, b, ox + 380.0 - (b.1 as f32 - 8.0) / 2.0, ty + 15.0, ink.text);
        }
        let mut y = ty + 20.0;
        for _ in h.table {
            if let (Some(a), Some(b)) = (f.next(), f.next()) {
                manual_put(out, a, l + 8.0, y + 19.0, ink.text);
                manual_put(out, b, l + 158.0, y + 19.0, ink.text);
            }
            rect(out, l, y + 27.0, r - l, 1.0, ink.text);
            y += 27.0;
        }
        frame(out, l, ty, r, y + 1.0, 1.0, ink.text);
        rect(out, l + 148.0, ty, 1.0, y - ty, ink.text);
    }
    if h.figure {
        // the console's own menu over the test picture, as a drawing
        let (fx0, fy0, fx1, fy1) = (ox + 400.0, 80.0, ox + 602.0, 226.0);
        let bw = (fx1 - fx0) / 4.0;
        // the test picture's four greys, printed as halftone screens
        for i in 0..4 {
            crate::quick_menu::halftone(out, fx0 + bw * i as f32, fy0, bw, fy1 - fy0, i, ink.text);
        }
        let (x0, y0, x1, y1) = (ox + 414.0, 96.0, ox + 588.0, 198.0);
        let light = [248.0 / 255.0, 248.0 / 255.0, 248.0 / 255.0, 1.0];
        let dark = [24.0 / 255.0, 24.0 / 255.0, 24.0 / 255.0, 1.0];
        rect(out, x0, y0, x1 - x0, y1 - y0, light);
        frame(out, x0, y0, x1, y1, 2.0, dark);
        frame(out, x0 + 4.0, y0 + 4.0, x1 - 4.0, y1 - 4.0, 1.0, dark);
        let mid = (x0 + x1) / 2.0;
        let words: Vec<_> = (0..4).filter_map(|_| f.next()).collect();
        if words.len() == 4 {
            manual_put(out, words[0], mid - (words[0].1 as f32 - 8.0) / 2.0, y0 + 24.0, dark);
            rect(out, x0 + 12.0, y0 + 37.0, x1 - x0 - 24.0, 21.0, dark);
            manual_put(out, words[1], x0 + 22.0, y0 + 52.0, light);
            manual_put(out, words[2], x0 + 22.0, y0 + 78.0, dark);
            rect(out, x0, y1, x1 - x0, 18.0, dark);
            manual_put(out, words[3], mid - (words[3].1 as f32 - 8.0) / 2.0, y1 + 13.0, light);
        }
        frame(out, fx0, fy0, fx1, fy1, 1.2, ink.text);
    }
    crate::quick_menu::manual_page_no(h.page);
}

pub struct ScreenCalUiFaces {
    pub book: Vec<UndoFace>,
    /// The in-game explain pages: Save States, Screen.
    pub explain: Vec<Vec<UndoFace>>,
    pub tabs: Vec<UndoFace>,
    pub labels: Vec<UndoFace>,
    pub glyphs: Vec<UndoFace>,
    pub hints: Vec<UndoFace>,
    pub legend: Vec<UndoFace>,
}

pub struct ScreenCalFaces {
    pub book: Vec<(TexId, u32, u32)>,
    pub explain: Vec<Vec<(TexId, u32, u32)>>,
    pub tabs: Vec<(TexId, u32, u32)>,
    pub labels: Vec<(TexId, u32, u32)>,
    pub glyphs: Vec<(TexId, u32, u32)>,
    pub hints: Vec<(TexId, u32, u32)>,
    pub legend: Vec<(TexId, u32)>,
}

fn glyph_face(ch: char) -> UndoFace {
    let Some(font) = text::label_font() else {
        return UndoFace { rgba: vec![0; 4], w: 1, h: 1 };
    };
    let layout = text::fit(font, &ch.to_string(), 100.0, 1, LABEL_PX, LABEL_PX);
    let w = text::line_width(font, &layout.lines.concat(), layout.px, 0.0).ceil() as u32 + 2;
    let mut rgba = vec![0u8; (w * MENU_H * 4) as usize];
    text::draw_centred(&mut rgba, w, MENU_H, &layout, [0xff, 0xff, 0xff]);
    UndoFace { rgba, w, h: MENU_H }
}

pub fn screen_cal_faces() -> ScreenCalUiFaces {
    ScreenCalUiFaces {
        book: screen_cal_book_faces(),
        explain: vec![explain_faces(&STATES_EXPLAIN), howto_faces(&GAME_HOWTO), explain_faces(&GAMEPLAY_EXPLAIN)],
        tabs: CAL_STEPS.iter().map(|s| crate::quick_menu::book_tab_face(None, s)).collect(),
        labels: CAL_SLIDERS.iter().map(|s| quick_value_face(s, false)).collect(),
        glyphs: GLYPHS.chars().map(glyph_face).collect(),
        hints: CAL_HINTS
            .iter()
            .map(|h| help_line_face(h).unwrap_or(UndoFace { rgba: vec![0; 4], w: 1, h: 1 }))
            .collect(),
        legend: vec![
            // Arrows first, then Save, Reset, Back, L1 R1 last: as on every menu.
            tint_mask(arrows_hint_face("Change")),
            tint_mask(hint_face("A", "Save")),
            // Y puts the chosen slider back to its standard.
            tint_mask(hint_face("Y", "Reset")),
            tint_mask(hint_face("B", "Back")),
            tint_mask(keys_hint_face(&["L1", "R1"], "Tab")),
            // The booklet page's own: A starts the picture.
            tint_mask(hint_face("A", "Start")),
        ],
    }
}

/// One slider: which label, where the knob sits and where its fill starts (0 to 1), and the
/// value as written beside it.
pub struct CalSlider {
    pub label: usize,
    pub at: f32,
    pub from: f32,
    pub value: String,
}

pub struct ScreenCalView<'a> {
    pub canvas: Canvas,
    pub step: usize,
    pub row: usize,
    pub sliders: Vec<CalSlider>,
    /// 1 while buttons are pressed, fading to 0 when they are left alone.
    pub shown: f32,
    /// 0 as the page opens (the booklet still over the picture), 1 once it has slid down.
    pub opening: f32,
    pub faces: &'a ScreenCalFaces,
}

fn fade(c: [f32; 4], a: f32) -> [f32; 4] {
    [c[0], c[1], c[2], c[3] * a]
}

impl ScreenCalView<'_> {
    /// The settings as an old TV puts them on its picture (Roy 19-nov, v1.4 booklet): the
    /// booklet has dropped away, the test picture fills the screen and green block letters lie
    /// over it on dark see-through bands: the step at the top, the sliders as bars of blocks
    /// low on the screen, the keys at the bottom. Left alone a few seconds, it all goes, as a
    /// TV's menu does, and any press brings it back.
    pub fn draw(&self, out: &mut Vec<Draw>) {
        if self.shown <= 0.0 {
            return;
        }
        let w = self.canvas.w;
        let (left, right) = (self.canvas.centred(640.0) + OSD_EDGE, self.canvas.centred(640.0) + 640.0 - OSD_EDGE);
        let band = |out: &mut Vec<Draw>, y0: f32, y1: f32| {
            out.push(Draw::Rect { x: 0.0, y: y0, w, h: y1 - y0, colour: OSD_BAND });
        };
        // The step, and which of the six it is.
        band(out, 16.0, 62.0);
        let name = CAL_STEPS.get(self.step).copied().unwrap_or("").to_uppercase();
        osd_text(out, left, 28.0, &format!("PICTURE {name}"), 3, OSD_GREEN);
        let count = format!("{}/{}", self.step + 1, CAL_STEPS.len());
        osd_text(out, right - osd_width(&count, 3), 28.0, &count, 3, OSD_GREEN);
        // The sliders, one line each.
        let n = self.sliders.len();
        let keys_y = OUT_H as f32 - 40.0;
        let mut y = keys_y - OSD_LINE * n as f32 - 34.0;
        if n > 0 {
            band(out, y - 14.0, y + OSD_LINE * (n - 1) as f32 + 35.0);
        }
        for (i, s) in self.sliders.iter().enumerate() {
            let lit = i == self.row;
            let c = if lit { OSD_GREEN } else { OSD_DIM };
            if lit {
                osd_text(out, left, y, ">", 3, c);
            }
            let label = CAL_SLIDERS.get(s.label).copied().unwrap_or("").to_uppercase();
            osd_text(out, left + 32.0, y, &label, 3, c);
            osd_bar(out, left + 232.0, y, s.at, c);
            osd_text(out, right - osd_width(&s.value, 3), y, &s.value, 3, c);
            y += OSD_LINE;
        }
        // The keys; Check has nothing to slide.
        band(out, keys_y - 12.0, keys_y + 26.0);
        let keys = if n > 0 { "< > ADJUST  A SAVE  Y RESET  B BACK  L1 R1 PAGE" } else { "A SAVE  B BACK  L1 R1 PAGE" };
        osd_text(out, left, keys_y, keys, 2, OSD_GREEN);
    }

    #[allow(dead_code)]
    fn draw_classic(&self, out: &mut Vec<Draw>) {
        let a = self.shown;
        if a <= 0.0 {
            return;
        }
        let ink = theme::DARK;
        let w = self.canvas.w;
        let tint = |out: &mut Vec<Draw>, (tex, tw, th): (TexId, u32, u32), x: f32, y: f32, c| {
            out.push(Draw::Tint {
                x: x.round(),
                y: y.round(),
                w: tw as f32,
                h: th as f32,
                tex,
                colour: fade(c, a),
            })
        };
        // The tabs' band.
        out.push(Draw::Rect { x: 0.0, y: 0.0, w, h: CAL_TOP, colour: fade(GROUND, a) });
        let total: f32 = self.faces.tabs.iter().map(|t| t.1 as f32 + 2.0 * TAB_PAD).sum();
        let mut x = self.canvas.centred(total).round();
        for (i, &tab) in self.faces.tabs.iter().enumerate() {
            let cell = tab.1 as f32 + 2.0 * TAB_PAD;
            let lit = i == self.step;
            if lit {
                out.push(Draw::Rect { x, y: TAB_Y, w: cell, h: tab.2 as f32, colour: fade(ink.bar, a) });
            }
            tint(out, tab, x + TAB_PAD, TAB_Y, if lit { ink.on_bar } else { ink.dim });
            x += cell;
        }
        // The sliders, the help line and the legend.
        let top = cal_panel_top(self.sliders.len());
        out.push(Draw::Rect { x: 0.0, y: top, w, h: OUT_H as f32 - top, colour: fade(GROUND, a) });
        let right = w - QUICK_EDGE;
        for (i, s) in self.sliders.iter().enumerate() {
            let y = top + PANEL_GAP + ROW_H * i as f32;
            let lit = i == self.row;
            if lit {
                out.push(Draw::Rect { x: 0.0, y, w, h: ROW_H, colour: fade(ink.bar, a) });
            }
            let c = if lit { ink.on_bar } else { ink.dim };
            let face_y = y + (ROW_H - MENU_H as f32) / 2.0;
            if let Some(&label) = self.faces.labels.get(s.label) {
                // The label faces carry the menus' padding on both sides.
                tint(out, label, QUICK_EDGE - crate::MENU_PAD as f32, face_y, c);
            }
            // The track, its fill from the neutral point to the knob, and the knob.
            let mid = (y + ROW_H / 2.0).round();
            let track = if lit { fade(theme::DARK.on_bar, 0.25) } else { fade(ink.dim, 0.45) };
            out.push(Draw::Rect { x: TRACK_X, y: mid - 2.0, w: TRACK_W, h: 4.0, colour: fade(track, a) });
            let (kx, fx) = (TRACK_X + TRACK_W * s.at, TRACK_X + TRACK_W * s.from);
            out.push(Draw::Rect {
                x: kx.min(fx).round(),
                y: mid - 2.0,
                w: (kx - fx).abs().round(),
                h: 4.0,
                colour: fade(c, a),
            });
            crate::quick_menu::round_dot(out, (kx - KNOB / 2.0).round(), mid - KNOB / 2.0, KNOB, fade(c, a));
            if lit {
                crate::quick_menu::round_dot(out, (kx - 4.0).round(), mid - 4.0, 8.0, fade(ink.bar, a));
            }
            self.number(out, &s.value, right, face_y, fade(c, a));
        }
        if let Some(&(tex, tw, th)) = self.faces.hints.get(self.step) {
            let x = self.canvas.centred(tw as f32).round();
            out.push(Draw::Tint { x, y: HELP_Y.round(), w: tw as f32, h: th as f32, tex, colour: fade(ink.dim, a) });
        }
        // Check has nothing to slide: no Change, no Reset.
        let legend: Vec<_> = self
            .faces
            .legend
            .iter()
            .enumerate()
            .filter(|(i, _)| !matches!(i, 0 | 2) || !self.sliders.is_empty())
            .map(|(_, &h)| h)
            .collect();
        for (tex, hw, x) in centred_hints(self.canvas, &legend, LEGEND_GAP) {
            out.push(Draw::Tint {
                x: x.round(),
                y: LEGEND_Y.round(),
                w: hw as f32,
                h: HINT_H as f32,
                tex,
                colour: fade(ink.text, a),
            });
        }
    }

    /// A value, set right-aligned at `right` from the digit faces.
    fn number(&self, out: &mut Vec<Draw>, value: &str, right: f32, y: f32, colour: [f32; 4]) {
        let track = (LABEL_PX * 0.10).round();
        let faces: Vec<_> = value
            .chars()
            .filter_map(|c| GLYPHS.find(c).and_then(|i| self.faces.glyphs.get(i)))
            .collect();
        let total: f32 = faces.iter().map(|g| g.1 as f32 - 2.0 + track).sum::<f32>() - track;
        let mut x = right - total;
        for &&(tex, gw, gh) in &faces {
            out.push(Draw::Tint { x: (x - 1.0).round(), y: y.round(), w: gw as f32, h: gh as f32, tex, colour });
            x += gw as f32 - 2.0 + track;
        }
    }
}
