//! Searching for a label by name: a keyboard laid out as a phone's, a field over it with what
//! is typed, and the games the search found as a list to pick from.
use crate::draw::{Canvas, Draw, TexId, OUT_H, OUT_W};
use crate::plate::{centred_hints, hint_face, tint_mask, UndoFace, HINT_H, LEGEND_GAP};
use crate::text;
use crate::theme::Ink;
use crate::quick_menu::BookPage;

/// The keyboard is ten letter keys wide.
pub const UNITS: f32 = 10.0;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Key {
    Char(char),
    Shift,
    Delete,
    /// Between the letters and the numbers.
    Layer,
    /// Between the numbers and the other marks (#+= / 123), where shift sits on the letters.
    Symbols,
    Space,
    Search,
}

/// A key and where it sits in its row, in letter keys from the left.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Cap {
    pub key: Key,
    pub x: f32,
    pub w: f32,
}

fn chars(keys: &str, from: f32, w: f32) -> Vec<Cap> {
    keys.chars()
        .enumerate()
        .map(|(i, c)| Cap {
            key: Key::Char(c),
            x: from + i as f32 * w,
            w,
        })
        .collect()
}

/// Which of the phone's three keyboards shows: letters, numbers, or the other marks (#+=).
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default)]
pub enum Board {
    #[default]
    Letters,
    Numbers,
    Symbols,
}

impl Board {
    pub const ALL: [Board; 3] = [Board::Letters, Board::Numbers, Board::Symbols];
}

/// The rows, top to bottom: the letters as a phone lays them out, its numbers, or its marks.
pub fn key_rows(board: Board) -> [Vec<Cap>; 4] {
    let cap = |key, x, w| Cap { key, x, w };
    let bottom = vec![
        cap(Key::Layer, 0.0, 2.5),
        cap(Key::Space, 2.5, 5.0),
        cap(Key::Search, 7.5, 2.5),
    ];
    if board != Board::Letters {
        let mut third = vec![cap(Key::Symbols, 0.0, 1.5)];
        third.extend(chars(".,?!'", 1.5, 1.4));
        third.push(cap(Key::Delete, 8.5, 1.5));
        let (first, second) = if board == Board::Numbers {
            ("1234567890", "-/:;()$&@\"")
        } else {
            ("[]{}#%^*+=", "_\\|~<>€£¥•")
        };
        [chars(first, 0.0, 1.0), chars(second, 0.0, 1.0), third, bottom]
    } else {
        let mut third = vec![cap(Key::Shift, 0.0, 1.5)];
        third.extend(chars("zxcvbnm", 1.5, 1.0));
        third.push(cap(Key::Delete, 8.5, 1.5));
        [
            chars("qwertyuiop", 0.0, 1.0),
            chars("asdfghjkl", 0.5, 1.0),
            third,
            bottom,
        ]
    }
}

/// The letters a key also types, as a phone offers them when the key is held: X shows them.
pub fn accents(c: char) -> &'static [char] {
    match c {
        'a' => &['à', 'á', 'â', 'ä', 'ã', 'å', 'æ'],
        'c' => &['ç'],
        'e' => &['è', 'é', 'ê', 'ë'],
        'i' => &['ì', 'í', 'î', 'ï'],
        'n' => &['ñ'],
        'o' => &['ò', 'ó', 'ô', 'ö', 'õ', 'ø', 'œ'],
        's' => &['ß'],
        'u' => &['ù', 'ú', 'û', 'ü'],
        'y' => &['ý', 'ÿ'],
        _ => &[],
    }
}

// ---- where it all goes on the 640 x 480 screen ----
#[allow(dead_code)]
const HEADING_Y: f32 = 18.0;
/// The keyboard pops up over the whole screen, black and see-through, over the manual
/// (Roy 16-nov): the field on top, the keys under it, the legend at the bottom.
const FIELD: (f32, f32, f32, f32) = (70.0, 104.0, 500.0, 40.0);
#[allow(dead_code)]
const PANEL_Y: f32 = 156.0;
#[allow(dead_code)]
const PANEL_H: f32 = 236.0;
const ROW_Y: f32 = 166.0;
const ROW_PITCH: f32 = 48.0;
const KEY_H: f32 = 40.0;
const MARGIN: f32 = 70.0 - GAP / 2.0;
const KEYS_W: f32 = 500.0 + GAP;
const VEIL: f32 = 0.88;
const POP_HEAD_Y: f32 = 70.0;
const GAP: f32 = 6.0;
const RADIUS: f32 = 7.0;
const RING_OUT: f32 = 3.0;
/// The accents of the key chosen, in a row of keys between the field and the keyboard.
const STRIP_Y: f32 = 148.0;
const STRIP_KEY: (f32, f32) = (40.0, 34.0);
const STRIP_GAP: f32 = 6.0;
/// The bubble round the accents.
const BUBBLE_PAD: f32 = 6.0;

/// The bubble's box round `n` accent keys whose first is `first`.
fn bubble_box(first: (f32, f32, f32, f32), n: usize) -> (f32, f32, f32, f32) {
    let w = n as f32 * STRIP_KEY.0 + (n as f32 - 1.0) * STRIP_GAP;
    (first.0 - BUBBLE_PAD, first.1 - BUBBLE_PAD, w + 2.0 * BUBBLE_PAD, STRIP_KEY.1 + 2.0 * BUBBLE_PAD)
}
/// The legend sits where every menu has it.
const KEYS_LEGEND_GAP: f32 = 22.0;
const KEY_PX: f32 = 21.0;
const WORD_PX: f32 = 16.0;
const FIELD_PX: f32 = 20.0;
const ICON: u32 = 26;
/// The results' rows.
const LIST_Y: f32 = 66.0;
const LIST_PITCH: f32 = 58.0;
const BOOK_LEGEND_Y: f32 = 428.0;
const LIST_SHOWN: usize = 6;
const LIST_X: f32 = 32.0;
/// The label search's list in the menus' rows (QUICK_PX text, 52 px rows).
const MENU_LIST_Y: f32 = 52.0;
const MENU_ROW: f32 = 52.0;

fn unit() -> f32 {
    KEYS_W / UNITS
}

/// A key's box on the screen, before the keyboard is centred on a wider one.
fn key_box(row: usize, cap: &Cap) -> (f32, f32, f32, f32) {
    let u = unit();
    let x = (MARGIN + cap.x * u + GAP / 2.0).round();
    let w = (cap.w * u - GAP).round();
    (x, ROW_Y + row as f32 * ROW_PITCH, w, KEY_H)
}

/// The accents' keys, `n` of them, centred under the key they belong to and kept on screen.
fn strip_boxes(row: usize, cap: &Cap, n: usize) -> Vec<(f32, f32, f32, f32)> {
    let (kx, _, kw, _) = key_box(row, cap);
    let (w, h) = STRIP_KEY;
    let total = n as f32 * w + (n as f32 - 1.0) * STRIP_GAP;
    let x0 = (kx + kw / 2.0 - total / 2.0)
        .clamp(MARGIN, MARGIN + KEYS_W - total)
        .round();
    // In a bubble just over the key's own row (Roy 16-nov), not a row of its own.
    let y = ROW_Y + row as f32 * ROW_PITCH - h - BUBBLE_PAD - 6.0;
    let _ = STRIP_Y;
    (0..n)
        .map(|i| (x0 + i as f32 * (w + STRIP_GAP), y.round(), w, h))
        .collect()
}

fn strip_ring(b: (f32, f32, f32, f32)) -> (f32, f32, f32, f32) {
    (
        b.0 - RING_OUT,
        b.1 - RING_OUT,
        b.2 + 2.0 * RING_OUT,
        b.3 + 2.0 * RING_OUT,
    )
}

fn ring_box(row: usize, cap: &Cap) -> (f32, f32, f32, f32) {
    let (x, y, w, h) = key_box(row, cap);
    (
        x - RING_OUT,
        y - RING_OUT,
        w + 2.0 * RING_OUT,
        h + 2.0 * RING_OUT,
    )
}

/// The rounded shapes, by size: filled, or a ring.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Shape {
    pub w: u32,
    pub h: u32,
    pub ring: bool,
}

fn shape_of(b: (f32, f32, f32, f32), ring: bool) -> Shape {
    Shape {
        w: b.2 as u32,
        h: b.3 as u32,
        ring,
    }
}

/// Every shape the keyboard draws.
fn shapes() -> Vec<Shape> {
    let mut all: Vec<Shape> = Vec::new();
    let mut add = |s: Shape| {
        if !all.contains(&s) {
            all.push(s);
        }
    };
    for board in Board::ALL {
        for (r, row) in key_rows(board).iter().enumerate() {
            for cap in row {
                add(shape_of(key_box(r, cap), false));
                add(shape_of(ring_box(r, cap), true));
            }
        }
    }
    let strip = (0.0, 0.0, STRIP_KEY.0, STRIP_KEY.1);
    add(shape_of(strip, false));
    for n in 1..=8 {
        add(shape_of(bubble_box(strip, n), false));
    }
    add(shape_of(strip_ring(strip), true));
    add(Shape {
        w: FIELD.2 as u32,
        h: FIELD.3 as u32,
        ring: false,
    });
    all
}

fn rounded(s: Shape) -> UndoFace {
    let r = if s.h as f32 >= FIELD.3 && !s.ring && s.w as f32 >= FIELD.2 {
        FIELD.3 / 2.0
    } else {
        RADIUS + if s.ring { RING_OUT } else { 0.0 }
    };
    let (hw, hh) = (s.w as f32 / 2.0, s.h as f32 / 2.0);
    let mut rgba = vec![0u8; (s.w * s.h * 4) as usize];
    for y in 0..s.h {
        for x in 0..s.w {
            let (px, py) = (x as f32 + 0.5 - hw, y as f32 + 0.5 - hh);
            let (qx, qy) = (px.abs() - hw + r, py.abs() - hh + r);
            let d = (qx.max(0.0).hypot(qy.max(0.0))) + qx.max(qy).min(0.0) - r;
            let a = if s.ring {
                (0.5 - d).clamp(0.0, 1.0) * (0.5 + d + 2.0).clamp(0.0, 1.0)
            } else {
                (0.5 - d).clamp(0.0, 1.0)
            };
            let at = ((y * s.w + x) * 4) as usize;
            rgba[at..at + 4].copy_from_slice(&[255, 255, 255, (a * 255.0) as u8]);
        }
    }
    UndoFace {
        rgba,
        w: s.w,
        h: s.h,
    }
}

/// White text on nothing, set as it is typed (no capitals forced), for `Draw::Tint`.
fn plain(s: &str, px: f32, tracking: f32, upper: bool) -> UndoFace {
    let line = if upper {
        s.to_uppercase()
    } else {
        s.to_owned()
    };
    let h = (px * 1.6).ceil() as u32;
    let Some(font) = text::label_font() else {
        return UndoFace {
            rgba: vec![0; 4],
            w: 1,
            h: 1,
        };
    };
    let w = (text::line_width(font, &line, px, tracking).ceil() as u32 + 4).max(1);
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    let layout = text::Layout {
        lines: vec![line],
        px,
        tracking,
    };
    text::draw_centred(&mut rgba, w, h, &layout, [255, 255, 255]);
    UndoFace { rgba, w, h }
}

/// Distance from a point to a segment.
fn seg(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
}

fn inside(p: (f32, f32), pts: &[(f32, f32)]) -> bool {
    let mut odd = false;
    let mut j = pts.len() - 1;
    for i in 0..pts.len() {
        let (a, b) = (pts[i], pts[j]);
        if (a.1 > p.1) != (b.1 > p.1) && p.0 < (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1) + a.0 {
            odd = !odd;
        }
        j = i;
    }
    odd
}

/// An icon drawn by a coverage function over its square, centred on the origin, with four
/// samples a pixel.
fn icon(cover: impl Fn(f32, f32) -> bool) -> UndoFace {
    let s = ICON;
    let c = s as f32 / 2.0;
    let mut rgba = vec![0u8; (s * s * 4) as usize];
    for y in 0..s {
        for x in 0..s {
            let mut a = 0.0;
            for sy in 0..4 {
                for sx in 0..4 {
                    let (px, py) = (
                        x as f32 + (sx as f32 + 0.5) / 4.0 - c,
                        y as f32 + (sy as f32 + 0.5) / 4.0 - c,
                    );
                    a += f32::from(u8::from(cover(px, py)));
                }
            }
            let at = ((y * s + x) * 4) as usize;
            rgba[at..at + 4].copy_from_slice(&[255, 255, 255, (a / 16.0 * 255.0) as u8]);
        }
    }
    UndoFace { rgba, w: s, h: s }
}

fn outline(pts: &[(f32, f32)], stroke: f32, fill: bool) -> impl Fn(f32, f32) -> bool + '_ {
    move |x, y| {
        let p = (x, y);
        let edge = (0..pts.len()).any(|i| seg(p, pts[i], pts[(i + 1) % pts.len()]) <= stroke / 2.0);
        edge || (fill && inside(p, pts))
    }
}

const SHIFT: [(f32, f32); 7] = [
    (0.0, -9.0),
    (9.0, 0.5),
    (4.0, 0.5),
    (4.0, 8.0),
    (-4.0, 8.0),
    (-4.0, 0.5),
    (-9.0, 0.5),
];
const DELETE: [(f32, f32); 5] = [
    (-11.0, 0.0),
    (-5.0, -8.0),
    (11.0, -8.0),
    (11.0, 8.0),
    (-5.0, 8.0),
];

/// Shift, shift held, delete, the magnifier and the clear button.
fn icons() -> [UndoFace; 5] {
    let stroke = 1.9;
    let cross = |x: f32, y: f32, cx: f32, arm: f32| {
        (x - cx).abs() <= arm
            && y.abs() <= arm
            && ((x - cx - y).abs() <= stroke * 0.75 || (x - cx + y).abs() <= stroke * 0.75)
    };
    [
        icon(outline(&SHIFT, stroke, false)),
        icon(outline(&SHIFT, stroke, true)),
        icon(move |x, y| outline(&DELETE, stroke, false)(x, y) || cross(x, y, 2.5, 3.6)),
        icon(move |x, y| {
            let d = (x + 2.0).hypot(y + 2.0);
            (d <= 7.5 && d >= 7.5 - 2.3) || seg((x, y), (3.6, 3.6), (9.0, 9.0)) <= 1.4
        }),
        // A disc with the cross knocked out of it.
        icon(move |x, y| x.hypot(y) <= 9.0 && !cross(x, y, 0.0, 3.8)),
    ]
}

/// A face, its texture and size, once uploaded.
pub type Up = (TexId, u32, u32);

/// The keyboard's faces. Built once, as `UndoFace`s, then uploaded in place with `map`.
pub struct KeyboardFaces<T> {
    /// Each key's letter, lower and upper case, and its numbers and marks.
    pub glyphs: Vec<(char, T)>,
    /// space, search, 123, ABC, #+=.
    pub words: [T; 5],
    pub shapes: Vec<(Shape, T)>,
    /// Shift, shift held, delete, magnifier, clear.
    pub icons: [T; 5],
    /// A soft round dot, scaled and tinted: the password check's spinner and check.
    pub disc: T,
    /// The field's hint while nothing is typed.
    pub placeholder: T,
    pub searching: T,
    /// Under "nothing found": what to try.
    pub try_again: T,
    pub legend_typing: Vec<T>,
    /// On a letter with accents: X shows them.
    pub legend_accents: Vec<T>,
    /// While the accents show.
    pub legend_strip: Vec<T>,
    /// While nothing is typed, B closes.
    pub legend_empty: Vec<T>,
    pub legend_results: Vec<T>,
    pub legend_back: Vec<T>,
    /// Legends of the screens built on this one, picked by the caller (see `WifiLegend`).
    pub extra: Vec<Vec<T>>,
}

/// What the keyboard is for: the words on its keys and legends follow.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Purpose {
    Search,
    Password,
}

/// The Wi-Fi pages' own legends, in `KeyboardFaces::extra` of the password faces.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum WifiLegend {
    Nearby = 0,
    Saved = 1,
    Confirm = 2,
    Wps = 3,
    Zones = 4,
    Back = 5,
    /// A password turned down: type it again.
    Retry = 6,
}

impl KeyboardFaces<UndoFace> {
    pub fn build() -> Self {
        Self::build_for(Purpose::Search)
    }

    pub fn build_for(purpose: Purpose) -> Self {
        let pw = purpose == Purpose::Password;
        let go = if pw { "Join" } else { "Search" };
        let set: String = Board::ALL
            .iter()
            .flat_map(|&b| key_rows(b))
            .flatten()
            .filter_map(|c| match c.key {
                Key::Char(c) => Some(c),
                _ => None,
            })
            .flat_map(|c| std::iter::once(c).chain(accents(c).iter().copied()))
            .collect();
        let all: Vec<char> = set
            .chars()
            .chain(
                set.chars()
                    .filter(|c| c.is_alphabetic())
                    .flat_map(char::to_uppercase),
            )
            .collect();
        let hint = |k: &str, l: &str| tint_mask(hint_face(k, l));
        KeyboardFaces {
            glyphs: all
                .iter()
                .map(|&c| (c, plain(&c.to_string(), KEY_PX, 0.0, false)))
                .collect(),
            words: ["space", if pw { "join" } else { "search" }, "123", "ABC", "#+="]
                .map(|w| plain(w, WORD_PX, 0.0, true)),
            shapes: shapes().into_iter().map(|s| (s, rounded(s))).collect(),
            icons: icons(),
            disc: disc_face(),
            placeholder: plain(if pw { "Password" } else { "Game title" }, FIELD_PX, 0.0, true),
            searching: crate::quick_menu::manual_line(if pw { "SEARCHING FOR NETWORKS..." } else { "SEARCHING..." }, 17.0, true),
            try_again: plain(
                if pw {
                    "Move closer to the router"
                } else {
                    "Try fewer or other words"
                },
                crate::quick_menu::HELP_PX,
                2.0,
                true,
            ),
            // One legend while typing, the same keys in the same places (Roy 16-nov): X clears,
            // or opens the accents on a letter that has them. MENU closes from anywhere.
            legend_typing: vec![
                hint("B", "Delete"),
                hint("Y", "Space"),
                hint("X", "Clear"),
                hint("SELECT", "Shift"),
                hint("START", go),
            ],
            legend_accents: vec![
                hint("B", "Delete"),
                hint("Y", "Space"),
                hint("X", "Accents"),
                hint("SELECT", "Shift"),
                hint("START", go),
            ],
            legend_strip: vec![hint("A", "Type"), hint("B", "Close")],
            legend_empty: vec![
                hint("B", "Close"),
                hint("Y", "Space"),
                hint("X", "Clear"),
                hint("SELECT", "Shift"),
                hint("START", go),
            ],
            legend_results: vec![hint("A", "Select"), hint("B", "Back"), hint("MENU", "Exit")],
            legend_back: vec![hint("B", "Back"), hint("MENU", "Exit")],
            extra: if pw {
                vec![
                    vec![hint("A", "Join"), hint("Y", "Scan Again"), hint("B", "Back")],
                    vec![hint("A", "Join"), hint("Y", "Forget"), hint("B", "Back")],
                    vec![hint("A", "Yes"), hint("B", "No")],
                    vec![hint("B", "Cancel")],
                    vec![hint("A", "Select"), hint("B", "Back")],
                    vec![hint("B", "Back")],
                    vec![hint("A", "Try Again"), hint("B", "Back")],
                ]
            } else {
                Vec::new()
            },
        }
    }

    pub fn map<T>(self, mut up: impl FnMut(UndoFace) -> T) -> KeyboardFaces<T> {
        let mut many = |v: Vec<UndoFace>| v.into_iter().map(&mut up).collect::<Vec<T>>();
        let legend_typing = many(self.legend_typing);
        let legend_accents = many(self.legend_accents);
        let legend_strip = many(self.legend_strip);
        let legend_empty = many(self.legend_empty);
        let legend_results = many(self.legend_results);
        let legend_back = many(self.legend_back);
        let extra = self.extra.into_iter().map(&mut many).collect();
        KeyboardFaces {
            glyphs: self.glyphs.into_iter().map(|(c, f)| (c, up(f))).collect(),
            words: self.words.map(&mut up),
            shapes: self.shapes.into_iter().map(|(s, f)| (s, up(f))).collect(),
            icons: self.icons.map(&mut up),
            disc: up(self.disc),
            placeholder: up(self.placeholder),
            searching: up(self.searching),
            try_again: up(self.try_again),
            legend_typing,
            legend_accents,
            legend_strip,
            legend_empty,
            legend_results,
            legend_back,
            extra,
        }
    }
}

/// The search's own words, made again as they change.
pub struct SearchTexts<T> {
    /// "Search for a label · Game Boy".
    pub heading: T,
    /// What is typed; None while nothing is.
    pub typed: Option<T>,
    /// Over the results: how many were found, or that none were.
    pub status: Option<T>,
    /// Each game found: its name, and its platform under it.
    pub rows: Vec<(T, T)>,
    /// Under the status on the message screen, in place of "try fewer words".
    pub note: Option<T>,
    /// Large over the status on the message screen: the ROM Manager's PIN.
    pub big: Option<T>,
    /// Over the big line: the ROM Manager's address as a QR code.
    pub qr: Option<T>,
    /// WPS: a large Wi-Fi sign over the status, which then reads at menu size.
    pub icon: Option<T>,
    /// WPS: the Wi-Fi sign's dot and its three arcs.
    pub bands: Vec<T>,
    /// In the empty field in place of the purpose's own: "Network name".
    pub placeholder: Option<T>,
    /// The status small, in the header's corner over a list.
    pub count: Option<T>,
    /// A "do this" page laid out like an instruction manual (WPS, the Manager).
    pub guide: Option<Guide<T>>,
}

/// A "do this" page (ontwerpregels.md, Uitlegpagina's): a framed box with large lines and a
/// small print under them, the seal (QR code or spinner) on its right, then a section label
/// and a short list.
pub struct Guide<T> {
    /// The large lines in the box, 18 px.
    pub lines: Vec<T>,
    /// Under them, 12 px grey.
    pub small: T,
    /// The section label under the box, 11 px caps.
    pub heading: T,
    /// The list under the label, 13 px.
    pub bullets: Vec<T>,
    /// "PIN", over the cheque the Manager's PIN is written on.
    pub label: T,
    /// The page's help line in the foot.
    pub help: Option<T>,
    /// A red box of lines under the rest.
    pub caution: Vec<T>,
    /// Per line: 0 plain, n a step "(n)", 255 a step's second line.
    pub marks: Vec<u8>,
}

pub fn guide_big_face(text: &str) -> UndoFace {
    crate::quick_menu::book_line(text, 22.0, 0.0, GUIDE_BIG_H, GUIDE_BIG_BASE)
}

/// A line of the Manager page's box in Open Sans Italic, as an old manual's seal text; the
/// first line starts with a large initial (Roy 17-nov).
pub fn guide_italic_face(text: &str, initial: bool) -> UndoFace {
    face_in(crate::text::italic_font(), text, 19.0, if initial { 30.0 } else { 19.0 }, GUIDE_BIG_H, GUIDE_BIG_BASE)
}

/// A line under the Manager's box in Open Sans Regular, thinner than the menus' bold.
pub fn guide_note_face(text: &str) -> UndoFace {
    face_in(crate::text::regular_font(), text, 16.0, 16.0, 24, 18.0)
}

fn face_in(font: Option<&'static fontdue::Font>, text: &str, px: f32, first_px: f32, h: u32, base: f32) -> UndoFace {
    const PX: f32 = 0.0;
    let _ = PX;
    let Some(font) = font else {
        return UndoFace { rgba: vec![0; 4], w: 1, h: 1 };
    };
    let initial = first_px != px;
    #[allow(non_snake_case)]
    let (PX_, INITIAL_PX) = (px, first_px);
    let size = |i: usize| if initial && i == 0 { INITIAL_PX } else { PX_ };
    let width: f32 = text.chars().enumerate().map(|(i, c)| font.metrics(c, size(i)).advance_width).sum();
    let w = (width.ceil() as u32 + 6).max(1);
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    let mut pen = 1.0f32;
    for (i, ch) in text.chars().enumerate() {
        let (m, cov) = font.rasterize(ch, size(i));
        let gx = (pen + m.xmin as f32).round() as i32;
        let gy = (base - (m.height as f32 + m.ymin as f32)).round() as i32;
        for y in 0..m.height {
            for x in 0..m.width {
                let (px, py) = (gx + x as i32, gy + y as i32);
                if px < 0 || py < 0 || px >= w as i32 || py >= h as i32 {
                    continue;
                }
                let at = ((py as u32 * w + px as u32) * 4) as usize;
                let a = cov[y * m.width + x].max(rgba[at + 3]);
                rgba[at..at + 4].copy_from_slice(&[255, 255, 255, a]);
            }
        }
        pen += m.advance_width;
    }
    UndoFace { rgba, w, h }
}

/// The small print under the box's words, 11 px.
pub fn guide_fine_face(text: &str) -> UndoFace {
    crate::quick_menu::book_line(text, 11.0, 0.2, 16, 12.0)
}

pub fn guide_small_face(text: &str) -> UndoFace {
    crate::quick_menu::book_line(text, 15.0, 0.0, 22, 17.0)
}
const GUIDE_BIG_H: u32 = 32;
const GUIDE_BIG_BASE: f32 = 24.0;

/// What the empty field says.
pub fn search_placeholder_face(text: &str) -> UndoFace {
    plain(text, FIELD_PX, 0.0, false)
}

pub fn search_heading_face(text: &str) -> UndoFace {
    plain(text, crate::quick_menu::HELP_PX, 2.0, true)
}

/// A line of text in the manual's 16 px, as it is written: the note under a message.
pub fn search_note_face(text: &str) -> UndoFace {
    search_heading_face(text)
}

/// The list's count in the header's corner, 12 px.
pub fn search_count_face(text: &str) -> UndoFace {
    search_heading_face(text)
}

/// How wide the typed words can show in the field, between the magnifier and the clear button.
const TYPED_MAX: u32 = FIELD.2 as u32 - 100;
/// How far in the first letters shown fade, when the start of a long name is cut off.
const TYPED_FADE: u32 = 24;
/// How wide a game's name can show in the list.
const ROW_MAX: f32 = OUT_W as f32 - 2.0 * LIST_X;

/// What is typed. A name longer than the field shows its end, where the caret is, the
/// letters before it fading out at the field's left, as a phone's search field does.
pub fn search_typed_face(text: &str) -> UndoFace {
    let face = plain(text, FIELD_PX, 0.0, false);
    if face.w <= TYPED_MAX {
        return face;
    }
    let (w, h) = (TYPED_MAX, face.h);
    let skip = face.w - w;
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let from = ((y * face.w + x + skip) * 4) as usize;
            let to = ((y * w + x) * 4) as usize;
            rgba[to..to + 4].copy_from_slice(&face.rgba[from..from + 4]);
            if x < TYPED_FADE {
                let a = rgba[to + 3] as u32 * x / TYPED_FADE;
                rgba[to + 3] = a as u8;
            }
        }
    }
    UndoFace { rgba, w, h }
}

/// Where a caret after `cursor` bytes of `text` stands in its `search_typed_face`, which
/// shows the end of a text too long for the field.
pub fn search_caret_x(text: &str, cursor: usize) -> u16 {
    let full = plain(text, FIELD_PX, 0.0, false).w;
    let before = if cursor == 0 {
        0
    } else {
        plain(&text[..cursor], FIELD_PX, 0.0, false).w
    };
    let skip = full.saturating_sub(TYPED_MAX);
    before.saturating_sub(skip).saturating_sub(2) as u16
}

/// A white disc with a smooth edge, large enough to scale down cleanly.
fn disc_face() -> UndoFace {
    const N: u32 = 64;
    let r = N as f32 / 2.0;
    let mut rgba = Vec::with_capacity((N * N * 4) as usize);
    for y in 0..N {
        for x in 0..N {
            let d = (x as f32 + 0.5 - r).hypot(y as f32 + 0.5 - r);
            let a = (r - d + 0.5).clamp(0.0, 1.0);
            rgba.extend_from_slice(&[255, 255, 255, (a * 255.0).round() as u8]);
        }
    }
    UndoFace { rgba, w: N, h: N }
}

fn dot(out: &mut Vec<Draw>, disc: Up, x: f32, y: f32, d: f32, colour: [f32; 4]) {
    out.push(Draw::Tint {
        x: x - d / 2.0,
        y: y - d / 2.0,
        w: d,
        h: d,
        tex: disc.0,
        colour,
    });
}

/// The password check's spinner: eight round dots on a ring, the newest largest and
/// brightest, the ones behind it shrinking and fading as they trail.
pub fn draw_round_spinner(out: &mut Vec<Draw>, disc: Up, cx: f32, cy: f32, r: f32, d: f32, now: u64, colour: [f32; 4]) {
    // Smoothly round, not in steps: the head glides from dot to dot.
    let head = (now % 900) as f32 / 900.0 * 8.0;
    for i in 0..8 {
        let a = i as f32 * std::f32::consts::FRAC_PI_4 - std::f32::consts::FRAC_PI_2;
        let age = (head - i as f32).rem_euclid(8.0) / 8.0;
        let fade = 1.0 - age;
        let size = d * (0.5 + 0.5 * fade);
        let c = [colour[0], colour[1], colour[2], colour[3] * (0.2 + 0.8 * fade)];
        dot(out, disc, cx + a.cos() * (r - d / 2.0), cy + a.sin() * (r - d / 2.0), size, c);
    }
}

/// A check `s` from its middle to its tips, a round-ended stroke `w` wide, drawn as far as
/// `t` (0 to 1): the short stroke down first, then the long one up.
pub fn draw_round_check(out: &mut Vec<Draw>, disc: Up, cx: f32, cy: f32, s: f32, w: f32, t: f32, colour: [f32; 4]) {
    let pts = [(cx - s * 0.95, cy + s * 0.02), (cx - s * 0.3, cy + s * 0.62), (cx + s, cy - s * 0.66)];
    let len = |a: (f32, f32), b: (f32, f32)| (b.0 - a.0).hypot(b.1 - a.1);
    let (l1, l2) = (len(pts[0], pts[1]), len(pts[1], pts[2]));
    // Eased, so the pen slows as it lands.
    let e = 1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3);
    let mut left = e * (l1 + l2);
    for (a, b, l) in [(pts[0], pts[1], l1), (pts[1], pts[2], l2)] {
        let run = left.min(l);
        let mut at = 0.0;
        // Round dots half a pixel apart make one smooth stroke with round ends.
        while at <= run {
            let f = at / l;
            dot(out, disc, a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f, w, colour);
            at += 0.5;
        }
        left -= run;
        if left <= 0.0 {
            break;
        }
    }
}

/// How wide the QR code shows, its quiet zone included.
const QR_PX: u32 = 176;

/// `text` as a QR code, black on a white square with a quiet zone round it so a phone's
/// camera finds it on the dark screen.
pub fn qr_face(text: &str) -> UndoFace {
    use qrcodegen::{QrCode, QrCodeEcc};
    let Ok(qr) = QrCode::encode_text(text, QrCodeEcc::Medium) else {
        return UndoFace {
            rgba: vec![0; 4],
            w: 1,
            h: 1,
        };
    };
    let quiet = 2;
    let n = qr.size() + 2 * quiet;
    let px = (QR_PX / n as u32).max(1);
    let w = px * n as u32;
    let mut rgba = vec![255u8; (w * w * 4) as usize];
    for y in 0..w {
        for x in 0..w {
            let (mx, my) = ((x / px) as i32 - quiet, (y / px) as i32 - quiet);
            if qr.get_module(mx, my) {
                let at = ((y * w + x) * 4) as usize;
                rgba[at..at + 3].fill(0);
            }
        }
    }
    UndoFace { rgba, w, h: w }
}

/// The ROM Manager's PIN, big enough to read off the console from arm's length.
pub fn search_big_face(text: &str) -> UndoFace {
    plain(text, 40.0, 27.0, false)
}

/// A list's heading over its rows ("Networks Nearby", "3 Games Found"), as every list heading.
pub fn search_status_face(text: &str) -> UndoFace {
    plain(text, crate::quick_menu::HELP_PX, 3.0, true)
}

/// The one size of a message screen's line, loading or not: "Starting...", "Scanning",
/// "Not connected", the GRAVY Manager's address. The line under it is at help size.
pub const MESSAGE_PX: f32 = 22.0;

/// A message screen's lead line at menu size, over two lines if it must: WPS's instruction.
pub fn search_lead_face(text: &str) -> UndoFace {
    let Some(font) = text::label_font() else {
        return UndoFace { rgba: vec![0; 4], w: 1, h: 1 };
    };
    // Narrow enough that "Press the WPS button" and "on your router" break apart.
    let layout = text::fit(font, text, 400.0, 2, 26.0, 20.0);
    let (w, h) = (560, LEAD_H);
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    text::draw_centred(&mut rgba, w, h, &layout, [255, 255, 255]);
    UndoFace { rgba, w, h }
}

/// Under a lead line: the WPS countdown.
pub fn search_sub_face(text: &str) -> UndoFace {
    plain(text, 20.0, 2.0, true)
}

const LEAD_H: u32 = 84;
const ICON_Y: f32 = 96.0;
/// The middle of the large Wi-Fi sign, where the password check turns and ticks.
pub const SEARCH_ICON_MID: f32 = ICON_Y + 42.0;
const LEAD_Y: f32 = 214.0;
const SUB_Y: f32 = 312.0;
/// The GRAVY Manager's QR code, clear of the heading.
const QR_Y: f32 = 64.0;

/// The GRAVY Manager's address under its PIN: larger, to type it over from the screen.
pub fn search_address_face(text: &str) -> UndoFace {
    plain(text, MESSAGE_PX, 3.0, true)
}

/// A game found: its name, cut short with an ellipsis when it is wider than the list, and
/// its platform under it.
pub fn search_row_faces(name: &str, platform: &str) -> (UndoFace, UndoFace) {
    list_row_faces(name, platform, true)
}

/// A row of a list on this screen; `upper` false keeps a network's name as it is written.
pub fn list_row_faces(name: &str, platform: &str, upper: bool) -> (UndoFace, UndoFace) {
    row_faces(name, platform, upper, 19.0, 3.0)
}

/// A game found, in the menus' row size: the label search's list.
pub fn menu_row_faces(name: &str, platform: &str) -> (UndoFace, UndoFace) {
    row_faces(name, platform, true, crate::quick_menu::QUICK_PX, 2.0)
}

fn row_faces(name: &str, platform: &str, upper: bool, px: f32, tracking: f32) -> (UndoFace, UndoFace) {
    let fits = |s: &str| {
        text::label_font().is_none_or(|font| {
            let s = if upper { s.to_uppercase() } else { s.to_owned() };
            text::line_width(font, &s, px, tracking) + 4.0 <= ROW_MAX
        })
    };
    let mut shown = name.trim().to_owned();
    if !fits(&shown) {
        let mut chars: Vec<char> = shown.chars().collect();
        while !chars.is_empty() {
            chars.pop();
            let cut: String = chars.iter().collect();
            let cut = format!("{}…", cut.trim_end());
            if fits(&cut) {
                shown = cut;
                break;
            }
        }
    }
    (
        plain(&shown, px, if upper { tracking } else { 1.0 }, upper),
        plain(platform, 11.0, 2.5, true),
    )
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum SearchScreen {
    Keyboard {
        row: usize,
        col: usize,
        board: Board,
        shift: bool,
        /// Caps lock: shift drawn held, with a bar under it.
        caps: bool,
        /// Where the caret stands in the typed face, when it is not at its end.
        caret_x: Option<u16>,
        /// The caret, which blinks.
        caret: bool,
        /// The chosen key's accents are showing, this one of them chosen.
        accent: Option<usize>,
    },
    Searching,
    Results {
        at: usize,
    },
    /// Nothing was found, or the search could not be made.
    Nothing,
}

pub struct SearchView<'a> {
    pub faces: &'a KeyboardFaces<Up>,
    pub texts: &'a SearchTexts<Up>,
    pub ink: Ink,
    pub ground: [f32; 4],
    pub light: bool,
    pub screen: SearchScreen,
    /// How far it has faded in.
    pub openness: f32,
    /// In place of the search's own legend, on every screen but the keyboard.
    pub legend: Option<&'a [Up]>,
    /// How much of the large Wi-Fi sign shows: it makes way for the password check.
    pub icon_alpha: f32,
    /// The manual's chapter this page belongs to: its thumb tab is the open one.
    pub chapter: Option<usize>,
    /// Its section number ("3.1.13"), else the chapter's.
    pub path: Option<String>,
    pub now: u64,
}

fn rgb(c: [u8; 3], a: f32) -> [f32; 4] {
    [
        c[0] as f32 / 255.0,
        c[1] as f32 / 255.0,
        c[2] as f32 / 255.0,
        a,
    ]
}

/// The keyboard's colours, as a phone's in its dark or light look: the panel, a letter key, a
/// key that does something else, the balloon and the field.
struct Keys {
    #[allow(dead_code)]
    panel: [f32; 4],
    key: [f32; 4],
    func: [f32; 4],
    balloon: [f32; 4],
    field: [f32; 4],
    glyph: [f32; 4],
    faint: [f32; 4],
    /// The thin shade under each key that lifts a white key off the light panel, as on a
    /// phone's light keyboard. The dark keys stand out on their own.
    shadow: Option<[f32; 4]>,
}

fn keys(light: bool, a: f32) -> Keys {
    if light {
        Keys {
            panel: rgb([0xcc, 0xcb, 0xc6], a),
            key: rgb([0xfb, 0xfb, 0xf9], a),
            func: rgb([0xaa, 0xab, 0xa8], a),
            balloon: rgb([0xff, 0xff, 0xff], a),
            field: rgb([0xd8, 0xd6, 0xd0], a),
            glyph: rgb([0x1c, 0x1c, 0x1e], a),
            faint: rgb([0x80, 0x80, 0x84], a),
            shadow: Some(rgb([0x8c, 0x8b, 0x87], a)),
        }
    } else {
        Keys {
            panel: rgb([0x2b, 0x2b, 0x2e], a),
            key: rgb([0x6b, 0x6b, 0x6e], a),
            func: rgb([0x46, 0x46, 0x4a], a),
            balloon: rgb([0x96, 0x96, 0x9a], a),
            field: rgb([0x3a, 0x3a, 0x3e], a),
            glyph: rgb([0xff, 0xff, 0xff], a),
            faint: rgb([0x9c, 0x9c, 0xa0], a),
            shadow: None,
        }
    }
}

fn faded(c: [f32; 4], a: f32) -> [f32; 4] {
    [c[0], c[1], c[2], c[3] * a]
}

fn tint(tex: TexId, x: f32, y: f32, w: f32, h: f32, colour: [f32; 4]) -> Draw {
    Draw::Tint {
        x: x.round(),
        y: y.round(),
        w,
        h,
        tex,
        colour,
    }
}

/// A face centred in a box.
fn centred_in(f: Up, b: (f32, f32, f32, f32), colour: [f32; 4], out: &mut Vec<Draw>) {
    out.push(tint(
        f.0,
        b.0 + (b.2 - f.1 as f32) / 2.0,
        b.1 + (b.3 - f.2 as f32) / 2.0,
        f.1 as f32,
        f.2 as f32,
        colour,
    ));
}

/// A "do this" page as an instruction manual draws it (ontwerpregels.md, Uitlegpagina's):
/// the seal box (outer rule 3, gap 4, inner rule 1) with large lines and small print on the
/// left and the seal on the right, then a section label after a square and a dotted list.
/// The box and the list share the page between header rule and foot rule with three equal
/// gaps.
/// The GRAVY Manager: the code on the left; on its right the address and the PIN on a dashed
/// cheque, the two as tall as the code; under them one line of what it is for.
fn draw_manager(out: &mut Vec<Draw>, g: &Guide<Up>, v: &SearchView, pin: Option<Up>, (m, r): (f32, f32), book: crate::theme::Ink, a: f32) {
    // As the front of an old instruction manual (Roy 17-nov): the seal box (double frame)
    // with what the Manager does in large words and the QR code where the seal sat, its PIN
    // right under it; then a few lines with the address and the version this console runs;
    // the caution last, one line in a thin frame over the foot.
    const QR: f32 = 100.0;
    const EDGE: f32 = 8.0;
    const IN: f32 = 14.0;
    const LINE_BIG: f32 = 28.0;
    const LINE: f32 = 24.0;
    const WARN_H: f32 = 40.0;
    let ink = faded(book.text, a);
    let dim = faded(book.dim, a);
    let rect = |out: &mut Vec<Draw>, x: f32, y: f32, w: f32, h: f32| out.push(Draw::Rect { x, y, w, h, colour: ink });
    let seal_h = QR + pin.map_or(0.0, |p| 4.0 + p.2 as f32 - 6.0);
    let frame_h = seal_h + 2.0 * (EDGE + IN);
    let list_h = LINE * g.bullets.len().max(1) as f32;
    let head = BookPage::HEAD + 2.0;
    // The caution sits on the foot rule's shoulder, the box and lines share what is above.
    let wy = BookPage::FOOT_LINE - 4.0 - WARN_H;
    let gap = ((wy - head - frame_h - list_h) / 3.0).floor();

    // the seal box: thick outer frame, thin inner one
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
    // the seal: the code (dark on cream, also on dark paper) and the PIN centred under it
    let col = QR.max(pin.map_or(0.0, |p| p.1 as f32));
    let cx = (r - EDGE - IN - col / 2.0).round();
    let qy = top + EDGE + IN;
    match (v.texts.qr, v.texts.icon) {
        (Some(q), _) => out.push(tint(q.0, (cx - QR / 2.0).round(), qy, QR, QR, faded(crate::theme::BOOK_LIGHT.wash, a))),
        // WPS: the Wi-Fi sign calling out, its bands lighting from the dot outward
        (None, Some(_)) => {
            const CYCLE: f32 = 1800.0;
            let t = (v.now % CYCLE as u64) as f32 / CYCLE;
            for k in 0..v.texts.bands.len() {
                // the dot, then each arc in turn, all hold, then all ease back together
                let on = ((t - 0.1 * k as f32) / 0.12).clamp(0.0, 1.0);
                let off = ((t - 0.78) / 0.18).clamp(0.0, 1.0);
                let lit = 0.2 + 0.8 * (on * (1.0 - off));
                if let Some(&(tex, bw, bh)) = v.texts.bands.get(k) {
                    let (x, y) = ((cx - bw as f32 / 2.0).round(), (qy + (QR - bh as f32) / 2.0 + 6.0).round());
                    out.push(tint(tex, x, y, bw as f32, bh as f32, faded(book.text, a * lit)));
                }
            }
        }
        (None, None) => crate::quick_menu::draw_spinner_sized(out, cx, qy + QR / 2.0, 34.0, 10.0, v.now, ink),
    }
    if let Some(pin) = pin {
        out.push(tint(pin.0, (cx - pin.1 as f32 / 2.0).round(), qy + QR + 2.0, pin.1 as f32, pin.2 as f32, ink));
    }
    // the words in italics, as the seal's text, the small print centred under them
    let tx = m + EDGE + IN + 4.0;
    let text_r = cx - col / 2.0 - 18.0;
    let lines = g.lines.len().max(1) as f32;
    const LINE_IT: f32 = 25.0;
    let body = LINE_IT * lines;
    let first = (top + frame_h / 2.0 - body / 2.0 + 20.0).round();
    for (i, f) in g.lines.iter().enumerate() {
        let base = first + LINE_IT * i as f32;
        out.push(tint(f.0, tx - 1.0, base - GUIDE_BIG_BASE, f.1 as f32, f.2 as f32, ink));
    }
    let _ = LINE_BIG;

    // under the box: a few lines, each after a dot
    let below = top + frame_h + gap;
    for (i, f) in g.bullets.iter().enumerate() {
        let base = below + 16.0 + LINE * i as f32;
        crate::quick_menu::round_dot(out, m + 4.0, base - 8.5, 5.0, ink);
        out.push(tint(f.0, m + 16.0 - 1.0, base - 18.0, f.1 as f32, f.2 as f32, ink));
    }

    // the caution: an even 2 px frame on whole pixels (Roy 18-nov: the 1.5 px lines came out
    // thicker at the top and right), a smooth warning triangle and one line, over the foot
    let (bx0, bx1, by0) = (m.round(), r.round(), wy.round());
    rect(out, bx0, by0, bx1 - bx0, 2.0);
    rect(out, bx0, by0 + WARN_H - 2.0, bx1 - bx0, 2.0);
    rect(out, bx0, by0, 2.0, WARN_H);
    rect(out, bx1 - 2.0, by0, 2.0, WARN_H);
    let (tw, th) = (18.0f32, 16.0f32);
    let tx = bx0 + 12.0;
    let ty = (by0 + (WARN_H - th) / 2.0).round();
    // each pixel lit as much of it as the triangle covers, so its sides are smooth
    const SS: i32 = 4;
    for py in 0..th as i32 {
        for px in 0..tw as i32 {
            let mut hit = 0;
            for sy in 0..SS {
                for sx in 0..SS {
                    let fx = px as f32 + (sx as f32 + 0.5) / SS as f32;
                    let fy = py as f32 + (sy as f32 + 0.5) / SS as f32;
                    let half = tw / 2.0 * fy / th;
                    hit += i32::from((fx - tw / 2.0).abs() <= half);
                }
            }
            if hit > 0 {
                let c = hit as f32 / (SS * SS) as f32;
                out.push(Draw::Rect { x: tx + px as f32, y: ty + py as f32, w: 1.0, h: 1.0, colour: [ink[0], ink[1], ink[2], ink[3] * c] });
            }
        }
    }
    let paper = faded(book.wash, a);
    out.push(Draw::Rect { x: tx + tw / 2.0 - 1.0, y: ty + 5.0, w: 2.0, h: 6.0, colour: paper });
    out.push(Draw::Rect { x: tx + tw / 2.0 - 1.0, y: ty + 12.0, w: 2.0, h: 2.0, colour: paper });
    let sm = g.small;
    out.push(tint(sm.0, tx + tw + 9.0, (wy + WARN_H / 2.0 + 6.0 - 17.0).round(), sm.1 as f32, sm.2 as f32, ink));
}

/// The Gravy Manager as the manual's "How to Use" page (Manager A): numbered steps, what it
/// does as a list of dots, the code at the right, the caution in a red box.
fn draw_manager_a(out: &mut Vec<Draw>, g: &Guide<Up>, v: &SearchView, pin: Option<Up>, ox: f32, book: crate::theme::Ink, a: f32) {
    use crate::quick_menu::{manual_put, manual_step, MANUAL_LEFT, MANUAL_RIGHT};
    let ink = faded(book.text, a);
    let l = ox + MANUAL_LEFT;
    let line = |out: &mut Vec<Draw>, k: usize, x: f32, base: f32| {
        if let Some(&f) = g.lines.get(k) {
            manual_put(out, f, x, base, ink);
        }
    };
    manual_step(out, 1, l, 84.0, a);
    line(out, 0, l + 28.0, 84.0);
    manual_step(out, 2, l, 110.0, a);
    line(out, 1, l + 28.0, 110.0);
    manual_step(out, 3, l, 136.0, a);
    line(out, 2, l + 28.0, 136.0);
    line(out, 3, l + 28.0, 154.0);
    line(out, 4, l + 28.0, 172.0);
    manual_put(out, g.heading, l, 206.0, ink);
    let mut y = 226.0;
    for f in &g.bullets {
        crate::quick_menu::round_dot(out, l + 12.0, y - 7.0, 4.5, ink);
        manual_put(out, *f, l + 26.0, y, ink);
        y += 20.0;
    }
    manual_put(out, g.small, l, y + 10.0, ink);
    // the code at the right, dark on the paper; the PIN under it
    const QR: f32 = 124.0;
    let (qx, qy) = (ox + MANUAL_RIGHT - QR, 84.0);
    match v.texts.qr {
        Some(q) => out.push(tint(q.0, qx, qy, QR, QR, faded(crate::theme::BOOK_LIGHT.wash, a))),
        None => crate::quick_menu::draw_spinner_sized(out, qx + QR / 2.0, qy + QR / 2.0, 34.0, 10.0, v.now, ink),
    }
    if let Some(p) = pin {
        // one dashed box round the code and the PIN: the digits' outer edges line up with the
        // code's own (its ink sits 9 px in from the image's edge, the same all round)
        crate::quick_menu::dashed_rect(out, qx, qy, QR, QR + 46.0, ink);
        out.push(tint(p.0, (qx + QR / 2.0 + 2.0 - p.1 as f32 / 2.0).round(), (qy + QR + 21.0 - p.2 as f32 / 2.0).round(), p.1 as f32, p.2 as f32, ink));
    }
    crate::quick_menu::manual_manager_box(out, l, ox + MANUAL_RIGHT, 338.0, a, faded(book.dim, a));
}

/// A "How to" page as the manual sets it (WPS, Clear Cache): its lines, steps with a red
/// "(n)", the Wi-Fi sign printed in halftone at the right with the time left under it, a red
/// box, the help line in the foot.
fn draw_manual_steps(out: &mut Vec<Draw>, g: &Guide<Up>, v: &SearchView, ox: f32, book: crate::theme::Ink, a: f32) {
    use crate::quick_menu::{manual_put, manual_step, MANUAL_LEFT, MANUAL_RIGHT, MANUAL_RED};
    let ink = faded(book.text, a);
    let (l, r) = (ox + MANUAL_LEFT, ox + MANUAL_RIGHT);
    let mut y = 84.0;
    for (k, f) in g.lines.iter().enumerate() {
        let mark = g.marks.get(k).copied().unwrap_or(0);
        if f.1 <= 9 {
            y += 12.0;
            continue;
        }
        match mark {
            0 => manual_put(out, *f, l, y, ink),
            255 => {
                y -= 6.0;
                manual_put(out, *f, l + 28.0, y, ink);
            }
            n => {
                manual_step(out, n as usize, l, y, a);
                manual_put(out, *f, l + 28.0, y, ink);
            }
        }
        y += 24.0;
    }
    if g.heading.1 > 9 {
        y += 10.0;
        manual_put(out, g.heading, l, y, ink);
        y += 22.0;
        for f in &g.bullets {
            crate::quick_menu::round_dot(out, l + 12.0, y - 7.0, 4.5, ink);
            manual_put(out, *f, l + 26.0, y, ink);
            y += 20.0;
        }
    }
    let mut low = y;
    if v.texts.icon.is_some() {
        if let Some((tex, w, h)) = crate::quick_menu::manual_wifi_sign() {
            const BOX: f32 = 124.0;
            let (sx, sy) = (r - BOX, 112.0);
            if v.icon_alpha > 0.0 {
                out.push(tint(tex, (sx + (BOX - w as f32) / 2.0).round(), sy, w as f32, h as f32, faded(book.text, a * v.icon_alpha)));
            }
            low = low.max(sy + h as f32 + 10.0);
        }
    }
    if !g.caution.is_empty() {
        let red = faded(MANUAL_RED, a);
        let top = low + 14.0;
        let bh = 8.0 + 18.0 * g.caution.len() as f32 + 6.0;
        crate::quick_menu::dashed_box_solid(out, l, top, r - l, bh, red, 1.2);
        for (k, f) in g.caution.iter().enumerate() {
            manual_put(out, *f, l + 12.0, top + 19.0 + 18.0 * k as f32, red);
        }
    }
    if let Some((tex, w, h)) = g.help {
        out.push(tint(tex, l - 1.0, crate::quick_menu::BOOK_HELP_BASE - crate::quick_menu::BOOK_LINE_BASE, w as f32, h as f32, faded(book.dim, a)));
    }
}

fn draw_guide(out: &mut Vec<Draw>, g: &Guide<Up>, v: &SearchView, (m, r): (f32, f32), book: crate::theme::Ink, a: f32) {
    // The Manager and WPS both read as an old manual's front page (Roy 17-nov).
    if v.texts.icon.is_none() && g.help.is_none() {
        return draw_manager_a(out, g, v, v.texts.big, m - BookPage::M, book, a);
    }
    if g.help.is_some() {
        return draw_manual_steps(out, g, v, m - BookPage::M, book, a);
    }
    if v.texts.big.is_some() || v.texts.icon.is_some() {
        return draw_manager(out, g, v, v.texts.big, (m, r), book, a);
    }
    const SEAL: f32 = 125.0;
    const EDGE: f32 = 8.0;
    const IN: f32 = 12.0;
    const LINE_BIG: f32 = 28.0;
    const LINE: f32 = 24.0;
    let ink = faded(book.text, a);
    let dim = faded(book.dim, a);
    let rect = |out: &mut Vec<Draw>, x: f32, y: f32, w: f32, h: f32| out.push(Draw::Rect { x, y, w, h, colour: ink });
    // The Manager's PIN on a cheque of its own (Roy 16-nov): a dashed box, the PIN large.
    let pin = v.texts.big;
    const CHEQUE_H: f32 = 78.0;
    let cheque_h = if pin.is_some() { CHEQUE_H } else { 0.0 };
    let n = g.bullets.len().max(1) as f32;
    let list_h = 10.0 + 30.0 + LINE * (n - 1.0) + 5.0;
    let seal = if pin.is_some() { 104.0 } else { SEAL };
    let frame_h = seal + 2.0 * (EDGE + IN);
    let head = BookPage::HEAD + 2.0;
    let parts = if pin.is_some() { 4.0 } else { 3.0 };
    let gap = ((BookPage::FOOT - head - frame_h - cheque_h - list_h) / parts).round();
    let top = head + gap;
    // the frame
    rect(out, m, top, r - m, 3.0);
    rect(out, m, top + frame_h - 3.0, r - m, 3.0);
    rect(out, m, top, 3.0, frame_h);
    rect(out, r - 3.0, top, 3.0, frame_h);
    let (i0, i1, j0, j1) = (m + 7.0, r - 7.0, top + 7.0, top + frame_h - 7.0);
    rect(out, i0, j0, i1 - i0, 1.0);
    rect(out, i0, j1 - 1.0, i1 - i0, 1.0);
    rect(out, i0, j0, 1.0, j1 - j0);
    rect(out, i1 - 1.0, j0, 1.0, j1 - j0);
    // the words, centred on the box's height
    let tx = m + EDGE + IN;
    let lines = g.lines.len().max(1) as f32;
    let body = LINE_BIG * lines + 8.0 + 15.0;
    let first = (top + frame_h / 2.0 - body / 2.0 + 16.0).round();
    for (i, f) in g.lines.iter().enumerate() {
        let base = first + LINE_BIG * i as f32;
        out.push(tint(f.0, tx - 1.0, base - GUIDE_BIG_BASE, f.1 as f32, f.2 as f32, ink));
    }
    let small_base = first + LINE_BIG * (lines - 1.0) + 27.0;
    out.push(tint(g.small.0, tx - 1.0, small_base - 17.0, g.small.1 as f32, g.small.2 as f32, dim));
    // the seal: the QR code (dark on cream, also on dark paper), else the spinner
    let (sx, sy) = (r - EDGE - IN - seal, top + EDGE + IN);
    match v.texts.qr {
        Some(q) => out.push(tint(q.0, sx, sy, seal, seal, faded(crate::theme::BOOK_LIGHT.wash, a))),
        None => crate::quick_menu::draw_spinner_sized(out, sx + seal / 2.0, sy + seal / 2.0, 40.0, 12.0, v.now, ink),
    }
    let mut below = top + frame_h + gap;
    if let Some(p) = pin {
        // the cheque: a dashed edge, PIN in the corner, the digits on a line in the middle
        let (cx0, cy0, cw) = (m, below, r - m);
        crate::quick_menu::dashed_rect(out, cx0, cy0, cw, CHEQUE_H, ink);
        let l = g.label;
        out.push(tint(l.0, cx0 + IN, cy0 + 10.0, l.1 as f32, l.2 as f32, dim));
        let px = (cx0 + (cw - p.1 as f32) / 2.0).round();
        let py = (cy0 + (CHEQUE_H - p.2 as f32) / 2.0 + 2.0).round();
        out.push(tint(p.0, px, py, p.1 as f32, p.2 as f32, ink));
        out.push(Draw::Rect { x: cx0 + 120.0, y: cy0 + CHEQUE_H - 16.0, w: cw - 240.0, h: 1.0, colour: dim });
        below += CHEQUE_H + gap;
    }
    // section label and list
    let head_base = below + 10.0;
    rect(out, m + IN, head_base - 10.0, 10.0, 10.0);
    let h = g.heading;
    out.push(tint(h.0, m + IN + 18.0 - 1.0, head_base - 18.0, h.1 as f32, h.2 as f32, ink));
    for (i, f) in g.bullets.iter().enumerate() {
        let base = head_base + 30.0 + LINE * i as f32;
        crate::quick_menu::round_dot(out, m + IN + 2.0, base - 8.5, 6.0, ink);
        out.push(tint(f.0, m + IN + 18.0 - 1.0, base - 18.0, f.1 as f32, f.2 as f32, ink));
    }
}

pub fn draw_label_search(canvas: Canvas, v: &SearchView, out: &mut Vec<Draw>) {
    // The menu's list pages (Manager, Wi-Fi lists, WPS, time zones) are the v1.3.2 pages again.
    if v.chapter.is_some() {
        return draw_label_search_classic(canvas, v, out);
    }
    // The manual (v1.4 experiment): paper and ink, a header over a rule, a footer rule.
    // Off the menus (the studio's label search) there is no manual to lie on: the pages are
    // the same black see-through pop-up as the keyboard, in white (Roy 16-nov).
    let popup = v.chapter.is_none();
    let book = if popup { crate::theme::BOOK_DARK } else { crate::theme::book(v.ink) };
    let paper_light = book == crate::theme::BOOK_LIGHT;
    let a = v.openness.clamp(0.0, 1.0);
    let _ = paper_light;
    // On the black pop-up every key is white let through at one strength, the chosen one a
    // touch stronger; all letters white, as on a phone's dark keyboard (Roy 16-nov).
    let _ = keys;
    let glass = |o: f32| [1.0, 1.0, 1.0, o * a];
    let k = Keys {
        panel: glass(0.0),
        key: glass(0.16),
        func: glass(0.16),
        balloon: glass(0.34),
        field: glass(0.12),
        glyph: [1.0, 1.0, 1.0, a],
        faint: glass(0.45),
        shadow: None,
    };
    let white = [1.0, 1.0, 1.0, a];
    let ox = canvas.centred(OUT_W as f32).round();
    let at = |b: (f32, f32, f32, f32)| (b.0 + ox, b.1, b.2, b.3);
    let shape = |b: (f32, f32, f32, f32), ring: bool, colour: [f32; 4], out: &mut Vec<Draw>| {
        let want = shape_of(b, ring);
        if let Some((_, f)) = v.faces.shapes.iter().find(|(s, _)| *s == want) {
            out.push(tint(f.0, b.0 + ox, b.1, f.1 as f32, f.2 as f32, colour));
        }
    };
    if popup {
        out.push(Draw::Rect { x: 0.0, y: 0.0, w: canvas.w, h: OUT_H as f32, colour: [0.0, 0.0, 0.0, VEIL * a] });
        // The studio's own legend behind it is wiped, so no ghost letters run into ours.
        out.push(Draw::Rect { x: 0.0, y: crate::quick_menu::LEGEND_Y - 6.0, w: canvas.w, h: HINT_H as f32 + 12.0, colour: [0.0, 0.0, 0.0, 0.9 * a] });
    } else {
        crate::quick_menu::book_veil(out, canvas, a);
        crate::quick_menu::book_paper(out, canvas, book, 0.0, true, a);
    }
    // The legend centred on the page column, as on every manual page.
    let page_mid = ox + (BookPage::M + BookPage::R) / 2.0 - canvas.w / 2.0;
    let legend = |faces: &[Up], gap: f32, out: &mut Vec<Draw>| {
        let pairs: Vec<(TexId, u32)> = faces.iter().map(|f| (f.0, f.1)).collect();
        let _ = (gap, page_mid);
        let _ = pairs; // the manual has no legend
        if false {
            for (tex, w, x) in centred_hints(canvas, &pairs, gap) {
                out.push(tint(tex, x, BOOK_LEGEND_Y, w as f32, HINT_H as f32, faded(book.text, a)));
            }
        }
    };
    let (m, r) = (ox + BookPage::M, ox + BookPage::R);
    // Header and footer as on every manual page: chapter number, title, rule; rule, page number.
    let header = |f: Up, out: &mut Vec<Draw>| {
        if popup {
            // The studio's pop-ups wear the menus' look: a grey heading, no red, no rule.
            out.push(tint(f.0, canvas.centred(f.1 as f32), HEADING_Y, f.1 as f32, f.2 as f32, faded(v.ink.dim, a)));
        } else {
            crate::quick_menu::manual_header(out, canvas, Some((f.0, f.1, f.2)), faded(book.text, a), a);
        }
    };
    // The Manager page's caution box stands where the foot rule would be (Roy 17-nov).
    let manager = (v.texts.big.is_some() || v.texts.icon.is_some()) && v.texts.guide.is_some();
    let footer = |out: &mut Vec<Draw>| {
        let path = v.path.clone().or(v.chapter.map(|c| c.to_string()));
        crate::quick_menu::book_page_number(out, path.and_then(|p| crate::quick_menu::book_page_of(&p, 0)), crate::quick_menu::book_no_right(r), faded(book.dim, a));
    };
    let heading = |f: Up, y: f32, colour: [f32; 4], out: &mut Vec<Draw>| {
        out.push(tint(
            f.0,
            canvas.centred(f.1 as f32),
            y,
            f.1 as f32,
            f.2 as f32,
            colour,
        ));
    };

    match v.screen {
        SearchScreen::Keyboard {
            row,
            col,
            board,
            shift,
            caps: caps_lock,
            caret_x,
            caret,
            accent,
        } => {
            // Black and see-through over the whole screen, the manual faint behind it.
            if !popup {
                out.push(Draw::Rect { x: 0.0, y: 0.0, w: canvas.w, h: OUT_H as f32, colour: [0.0, 0.0, 0.0, VEIL * a] });
            }
            let hf = v.texts.heading;
            out.push(tint(hf.0, canvas.centred(hf.1 as f32), POP_HEAD_Y, hf.1 as f32, hf.2 as f32, faded([1.0, 1.0, 1.0, 0.7], a)));
            // The field: a pill with the magnifier, what is typed and its caret, and the clear
            // button once there is something to clear.
            shape(FIELD, false, k.field, out);
            let (fx, fy, fw, fh) = at(FIELD);
            // The magnifier only when searching: a password or network name is typed, not
            // looked up (the Wi-Fi faces carry their own legends in `extra`).
            let typing_in = !v.faces.extra.is_empty();
            if !typing_in {
                let ic = v.faces.icons[3];
                out.push(tint(
                    ic.0,
                    fx + 14.0,
                    fy + (fh - ic.2 as f32) / 2.0,
                    ic.1 as f32,
                    ic.2 as f32,
                    k.faint,
                ));
            }
            let tx = if typing_in { fx + 20.0 } else { fx + 48.0 };
            let typed_w = match v.texts.typed {
                Some(f) => {
                    out.push(tint(
                        f.0,
                        tx,
                        fy + (fh - f.2 as f32) / 2.0,
                        f.1 as f32,
                        f.2 as f32,
                        k.glyph,
                    ));
                    let clear = v.faces.icons[4];
                    out.push(tint(
                        clear.0,
                        fx + fw - 14.0 - clear.1 as f32,
                        fy + (fh - clear.2 as f32) / 2.0,
                        clear.1 as f32,
                        clear.2 as f32,
                        k.faint,
                    ));
                    f.1 as f32 - 2.0
                }
                None => {
                    let p = v.texts.placeholder.unwrap_or(v.faces.placeholder);
                    out.push(tint(
                        p.0,
                        tx,
                        fy + (fh - p.2 as f32) / 2.0,
                        p.1 as f32,
                        p.2 as f32,
                        k.faint,
                    ));
                    0.0
                }
            };
            if caret {
                let cx = caret_x.map_or(typed_w, f32::from);
                out.push(Draw::Rect {
                    x: (tx + cx + 1.0).round(),
                    y: fy + 11.0,
                    w: 2.0,
                    h: fh - 22.0,
                    colour: white,
                });
            }

            let rows = key_rows(board);
            let mut strip = None;
            for (r, caps) in rows.iter().enumerate() {
                for (c, cap) in caps.iter().enumerate() {
                    let b = key_box(r, cap);
                    let chosen = r == row && c == col;
                    let (fill, glyph) = match cap.key {
                        // The key chosen lights up where it is: nothing floats over the others.
                        Key::Char(_) if chosen => (k.balloon, k.glyph),
                        Key::Char(_) => (k.key, k.glyph),
                        Key::Space => (k.key, k.glyph),
                        Key::Search => (k.key, k.glyph),
                        Key::Shift if shift => (k.balloon, k.glyph),
                        _ => (k.func, k.glyph),
                    };
                    if let Some(sh) = k.shadow {
                        shape((b.0, b.1 + 1.0, b.2, b.3), false, sh, out);
                    }
                    shape(b, false, fill, out);
                    let face = match cap.key {
                        Key::Char(ch) => {
                            if chosen {
                                strip = accent.map(|at| (r, *cap, ch, at));
                            }
                            // All caps as the rest of the firmware; only a password or network name has lower case (Roy 19-dec).
                            let ch = if shift || v.faces.extra.is_empty() { ch.to_ascii_uppercase() } else { ch };
                            v.faces
                                .glyphs
                                .iter()
                                .find(|(g, _)| *g == ch)
                                .map(|(_, f)| *f)
                        }
                        Key::Shift => Some(v.faces.icons[usize::from(shift)]),
                        Key::Delete => Some(v.faces.icons[2]),
                        Key::Space => Some(v.faces.words[0]),
                        Key::Search => Some(v.faces.words[1]),
                        Key::Layer => Some(v.faces.words[if board == Board::Letters { 2 } else { 3 }]),
                        Key::Symbols => {
                            Some(v.faces.words[if board == Board::Numbers { 4 } else { 2 }])
                        }
                    };
                    if let Some(f) = face {
                        centred_in(f, at(b), glyph, out);
                        // Caps lock: a bar under the held shift arrow, as on a phone.
                        if caps_lock && cap.key == Key::Shift {
                            let (bx, by, bw, bh) = at(b);
                            out.push(Draw::Rect {
                                x: (bx + bw / 2.0 - 7.0).round(),
                                y: (by + bh / 2.0 + f.2 as f32 / 2.0 + 2.0).round(),
                                w: 14.0,
                                h: 2.0,
                                colour: glyph,
                            });
                        }
                    }
                    if chosen {
                        let ring = if accent.is_some() { [1.0, 1.0, 1.0, 0.5] } else { [1.0, 1.0, 1.0, 1.0] };
                        shape(ring_box(r, cap), true, faded(ring, a), out);
                    }
                }
            }
            if let Some((r, cap, ch, chosen)) = strip {
                let marks = accents(ch);
                let boxes = strip_boxes(r, &cap, marks.len());
                if let Some(&first) = boxes.first() {
                    // A dark bubble lifted off the keys, so the accents read as their own.
                    shape(bubble_box(first, boxes.len()), false, [0.08, 0.08, 0.09, 0.96 * a], out);
                }
                for (i, b) in boxes.into_iter().enumerate() {
                    let on = i == chosen;
                    shape(b, false, if on { k.balloon } else { k.key }, out);
                    let mark = if shift {
                        marks[i].to_uppercase().next().unwrap_or(marks[i])
                    } else {
                        marks[i]
                    };
                    if let Some((_, f)) = v.faces.glyphs.iter().find(|(g, _)| *g == mark) {
                        centred_in(*f, at(b), k.glyph, out);
                    }
                    if on {
                        shape(strip_ring(b), true, white, out);
                    }
                }
            }
            let on_accents = match rows[row].get(col).map(|c| c.key) {
                Some(Key::Char(c)) => !accents(c).is_empty(),
                _ => false,
            };
            let hints = if accent.is_some() {
                    &v.faces.legend_strip
                } else if on_accents {
                    &v.faces.legend_accents
                } else if v.texts.typed.is_some() {
                    &v.faces.legend_typing
                } else {
                    &v.faces.legend_empty
                };
            let pairs: Vec<(TexId, u32)> = hints.iter().map(|f| (f.0, f.1)).collect();
            let typing = accent.is_none();
            for (i, (tex, w, x)) in centred_hints(canvas, &pairs, KEYS_LEGEND_GAP).into_iter().enumerate() {
                let c = if typing && i == 2 && !on_accents && v.texts.typed.is_none() { faded(white, 0.35) } else { white };
                out.push(tint(tex, x, BOOK_LEGEND_Y, w as f32, HINT_H as f32, c));
            }
        }
        SearchScreen::Searching => {
            header(v.texts.heading, out);
            footer(out);
            // One line in the manual's type while it searches, a spinner under it.
            let f = v.faces.searching;
            crate::quick_menu::manual_put(out, f, (canvas.centred(f.1 as f32 - 8.0) + 1.0).round(), 220.0, faded(book.text, a));
            crate::quick_menu::draw_spinner_sized(out, canvas.w / 2.0, 262.0, 26.0, 7.0, v.now, faded(book.text, a));
        }
        SearchScreen::Nothing => {
            header(v.texts.heading, out);
            footer(out);
            if let Some(g) = &v.texts.guide {
                draw_guide(out, g, v, (m, r), book, a);
                legend(v.legend.unwrap_or(&v.faces.legend_back), LEGEND_GAP, out);
                return;
            }
            // WPS: a grey Wi-Fi sign, the instruction at menu size, the countdown under it.
            if v.texts.icon.is_some() {
                // The Wi-Fi sign printed in halftone, as the manual's figures (Roy 28-nov).
                if let Some(sign) = crate::quick_menu::manual_wifi_sign() {
                    if v.icon_alpha > 0.0 {
                        heading(sign, SEARCH_ICON_MID - sign.2 as f32 / 2.0, faded(book.text, a * v.icon_alpha), out);
                    }
                }
                let mid = |f: Up| (canvas.centred(f.1 as f32 - 8.0) + 1.0).round();
                if let Some(s) = v.texts.status {
                    crate::quick_menu::manual_put(out, s, mid(s), 262.0, faded(book.text, a));
                }
                if let Some(n) = v.texts.note {
                    crate::quick_menu::manual_put(out, n, mid(n), 286.0, faded(book.text, a));
                }
                legend(v.legend.unwrap_or(&v.faces.legend_back), LEGEND_GAP, out);
                return;
            }
            // A plain message reads as the page's first lines: the line at row size, the note
            // under it in grey.
            if v.texts.qr.is_none() && v.texts.big.is_none() {
                let l = m - BookPage::M + crate::quick_menu::MANUAL_LEFT;
                if let Some(s) = v.texts.status {
                    crate::quick_menu::manual_put(out, s, l, 86.0, faded(book.text, a));
                }
                if let Some(n) = v.texts.note {
                    crate::quick_menu::manual_put(out, n, l, 110.0, faded(book.text, a));
                }
                legend(v.legend.unwrap_or(&v.faces.legend_back), LEGEND_GAP, out);
                return;
            }
            // With a big line the status and note move down under it, and a QR code above
            // it moves all three down again.
            let mut low = 0.0;
            if let Some(q) = v.texts.qr {
                out.push(tint(
                    q.0,
                    canvas.centred(q.1 as f32),
                    QR_Y,
                    q.1 as f32,
                    q.2 as f32,
                    [1.0, 1.0, 1.0, a],
                ));
                low = 90.0;
            }
            if let Some(b) = v.texts.big {
                heading(b, 150.0 + low, faded(book.text, a), out);
                low += 66.0;
            }
            if let Some(s) = v.texts.status {
                heading(s, 200.0 + low, faded(book.text, a), out);
            }
            // The message line is at message size on every screen: the note keeps clear of it.
            // Under a QR code the note sits where every menu's help line sits, as clear of
            // the legend.
            let note_drop = if v.texts.qr.is_some() { -1.0 } else { 8.0 };
            heading(
                v.texts.note.unwrap_or(v.faces.try_again),
                236.0 + low + note_drop,
                faded(book.dim, a),
                out,
            );
            legend(v.legend.unwrap_or(&v.faces.legend_back), LEGEND_GAP, out);
        }
        SearchScreen::Results { at: chosen } => {
            // The menus' own list (Roy 19-dec): grey heading, rows of 52 px in the menu's size,
            // the chosen one a solid bar of the theme's ink.
            let head = match (v.texts.heading.1 > 8, v.texts.count) {
                (false, Some(c)) => c,
                _ => v.texts.heading,
            };
            header(head, out);
            let pairs: Vec<(TexId, u32)> = v.faces.legend_results.iter().map(|f| (f.0, f.1)).collect();
            for (tex, w, x) in centred_hints(canvas, &pairs, LEGEND_GAP) {
                crate::plate::shaded_hint(out, tex, x.round(), crate::quick_menu::LEGEND_Y.round(), w as f32, HINT_H as f32, faded(v.ink.text, a), v.ink.wash);
            }
            let n = v.texts.rows.len();
            let first = chosen
                .saturating_sub(LIST_SHOWN - 1)
                .min(n.saturating_sub(LIST_SHOWN));
            for (i, (name, platform)) in
                v.texts.rows.iter().enumerate().skip(first).take(LIST_SHOWN)
            {
                let y = MENU_LIST_Y + (i - first) as f32 * MENU_ROW;
                let on = i == chosen;
                if on {
                    out.push(Draw::Rect { x: 0.0, y, w: canvas.w, h: MENU_ROW - 4.0, colour: faded(v.ink.bar, a) });
                }
                let big = if on { faded(v.ink.on_bar, a) } else { faded(v.ink.dim, a) };
                let _ = platform;
                out.push(tint(name.0, ox + LIST_X, y + 3.0, name.1 as f32, name.2 as f32, big));
            }
        }
    }
    if v.chapter.is_some() && !matches!(v.screen, SearchScreen::Keyboard { .. }) {
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_row_fills_the_keyboard_and_no_keys_overlap() {
        for board in Board::ALL {
            for row in key_rows(board) {
                for pair in row.windows(2) {
                    assert!(pair[0].x + pair[0].w <= pair[1].x + 1e-4);
                }
                let end = row.last().map(|c| c.x + c.w).unwrap();
                assert!(end <= UNITS + 1e-4);
            }
        }
    }

    #[test]
    fn every_key_shape_is_made() {
        let all = shapes();
        for board in Board::ALL {
            for (r, row) in key_rows(board).iter().enumerate() {
                for cap in row {
                    assert!(all.contains(&shape_of(key_box(r, cap), false)));
                }
            }
        }
    }
}

// ---- v1.3.2 list pages (verbatim from gravy-final) ----
const LEGEND_Y: f32 = crate::quick_menu::LEGEND_Y;
pub fn draw_label_search_classic(canvas: Canvas, v: &SearchView, out: &mut Vec<Draw>) {
    let a = v.openness.clamp(0.0, 1.0);
    let k = keys(v.light, a);
    let ox = canvas.centred(OUT_W as f32).round();
    let at = |b: (f32, f32, f32, f32)| (b.0 + ox, b.1, b.2, b.3);
    let shape = |b: (f32, f32, f32, f32), ring: bool, colour: [f32; 4], out: &mut Vec<Draw>| {
        let want = shape_of(b, ring);
        if let Some((_, f)) = v.faces.shapes.iter().find(|(s, _)| *s == want) {
            out.push(tint(f.0, b.0 + ox, b.1, f.1 as f32, f.2 as f32, colour));
        }
    };
    out.push(Draw::Rect {
        x: 0.0,
        y: 0.0,
        w: canvas.w,
        h: canvas.h,
        colour: faded(v.ground, a),
    });
    let legend = |faces: &[Up], gap: f32, out: &mut Vec<Draw>| {
        let pairs: Vec<(TexId, u32)> = faces.iter().map(|f| (f.0, f.1)).collect();
        for (tex, w, x) in centred_hints(canvas, &pairs, gap) {
            let (x, y) = (x.round(), LEGEND_Y.round());
            crate::plate::shaded_hint(out, tex, x, y, w as f32, HINT_H as f32, faded(v.ink.text, a), v.ink.wash);
        }
    };
    let heading = |f: Up, y: f32, colour: [f32; 4], out: &mut Vec<Draw>| {
        out.push(tint(
            f.0,
            canvas.centred(f.1 as f32),
            y,
            f.1 as f32,
            f.2 as f32,
            colour,
        ));
    };

    match v.screen {
        SearchScreen::Keyboard {
            row,
            col,
            board,
            shift,
            caps: caps_lock,
            caret_x,
            caret,
            accent,
        } => {
            heading(v.texts.heading, HEADING_Y, faded(v.ink.dim, a), out);
            // The field: a pill with the magnifier, what is typed and its caret, and the clear
            // button once there is something to clear.
            shape(FIELD, false, k.field, out);
            let (fx, fy, fw, fh) = at(FIELD);
            let ic = v.faces.icons[3];
            out.push(tint(
                ic.0,
                fx + 14.0,
                fy + (fh - ic.2 as f32) / 2.0,
                ic.1 as f32,
                ic.2 as f32,
                k.faint,
            ));
            let tx = fx + 48.0;
            let typed_w = match v.texts.typed {
                Some(f) => {
                    out.push(tint(
                        f.0,
                        tx,
                        fy + (fh - f.2 as f32) / 2.0,
                        f.1 as f32,
                        f.2 as f32,
                        k.glyph,
                    ));
                    let clear = v.faces.icons[4];
                    out.push(tint(
                        clear.0,
                        fx + fw - 14.0 - clear.1 as f32,
                        fy + (fh - clear.2 as f32) / 2.0,
                        clear.1 as f32,
                        clear.2 as f32,
                        k.faint,
                    ));
                    f.1 as f32 - 2.0
                }
                None => {
                    let p = v.texts.placeholder.unwrap_or(v.faces.placeholder);
                    out.push(tint(
                        p.0,
                        tx,
                        fy + (fh - p.2 as f32) / 2.0,
                        p.1 as f32,
                        p.2 as f32,
                        k.faint,
                    ));
                    0.0
                }
            };
            if caret {
                let cx = caret_x.map_or(typed_w, f32::from);
                out.push(Draw::Rect {
                    x: (tx + cx + 1.0).round(),
                    y: fy + 11.0,
                    w: 2.0,
                    h: fh - 22.0,
                    colour: faded(v.ink.text, a),
                });
            }

            out.push(Draw::Rect {
                x: 0.0,
                y: PANEL_Y,
                w: canvas.w,
                h: PANEL_H,
                colour: k.panel,
            });
            let rows = key_rows(board);
            let mut strip = None;
            for (r, caps) in rows.iter().enumerate() {
                for (c, cap) in caps.iter().enumerate() {
                    let b = key_box(r, cap);
                    let chosen = r == row && c == col;
                    let (fill, glyph) = match cap.key {
                        // The key chosen lights up where it is: nothing floats over the others.
                        Key::Char(_) if chosen => (k.balloon, k.glyph),
                        Key::Char(_) => (k.key, k.glyph),
                        Key::Space => (k.key, k.glyph),
                        Key::Search => (faded(v.ink.bar, a), faded(v.ink.on_bar, a)),
                        Key::Shift if shift => (k.balloon, k.glyph),
                        _ => (k.func, k.glyph),
                    };
                    if let Some(sh) = k.shadow {
                        shape((b.0, b.1 + 1.0, b.2, b.3), false, sh, out);
                    }
                    shape(b, false, fill, out);
                    let face = match cap.key {
                        Key::Char(ch) => {
                            if chosen {
                                strip = accent.map(|at| (r, *cap, ch, at));
                            }
                            // All caps as the rest of the firmware; only a password or network name has lower case (Roy 19-dec).
                            let ch = if shift || v.faces.extra.is_empty() { ch.to_ascii_uppercase() } else { ch };
                            v.faces
                                .glyphs
                                .iter()
                                .find(|(g, _)| *g == ch)
                                .map(|(_, f)| *f)
                        }
                        Key::Shift => Some(v.faces.icons[usize::from(shift)]),
                        Key::Delete => Some(v.faces.icons[2]),
                        Key::Space => Some(v.faces.words[0]),
                        Key::Search => Some(v.faces.words[1]),
                        Key::Layer => Some(v.faces.words[if board == Board::Letters { 2 } else { 3 }]),
                        Key::Symbols => {
                            Some(v.faces.words[if board == Board::Numbers { 4 } else { 2 }])
                        }
                    };
                    if let Some(f) = face {
                        centred_in(f, at(b), glyph, out);
                        // Caps lock: a bar under the held shift arrow, as on a phone.
                        if caps_lock && cap.key == Key::Shift {
                            let (bx, by, bw, bh) = at(b);
                            out.push(Draw::Rect {
                                x: (bx + bw / 2.0 - 7.0).round(),
                                y: (by + bh / 2.0 + f.2 as f32 / 2.0 + 2.0).round(),
                                w: 14.0,
                                h: 2.0,
                                colour: glyph,
                            });
                        }
                    }
                    if chosen {
                        let ring = if accent.is_some() {
                            v.ink.dim
                        } else {
                            v.ink.text
                        };
                        shape(ring_box(r, cap), true, faded(ring, a), out);
                    }
                }
            }
            if let Some((r, cap, ch, chosen)) = strip {
                let marks = accents(ch);
                for (i, b) in strip_boxes(r, &cap, marks.len()).into_iter().enumerate() {
                    let on = i == chosen;
                    shape(b, false, if on { k.balloon } else { k.key }, out);
                    let mark = if shift {
                        marks[i].to_uppercase().next().unwrap_or(marks[i])
                    } else {
                        marks[i]
                    };
                    if let Some((_, f)) = v.faces.glyphs.iter().find(|(g, _)| *g == mark) {
                        centred_in(*f, at(b), k.glyph, out);
                    }
                    if on {
                        shape(strip_ring(b), true, faded(v.ink.text, a), out);
                    }
                }
            }
            let on_accents = match rows[row].get(col).map(|c| c.key) {
                Some(Key::Char(c)) => !accents(c).is_empty(),
                _ => false,
            };
            legend(
                if accent.is_some() {
                    &v.faces.legend_strip
                } else if on_accents {
                    &v.faces.legend_accents
                } else if v.texts.typed.is_some() {
                    &v.faces.legend_typing
                } else {
                    &v.faces.legend_empty
                },
                KEYS_LEGEND_GAP,
                out,
            );
        }
        SearchScreen::Searching => {
            heading(v.texts.heading, HEADING_Y, faded(v.ink.dim, a), out);
            heading(v.faces.searching, 220.0, faded(v.ink.text, a), out);
            legend(v.legend.unwrap_or(&v.faces.legend_back), LEGEND_GAP, out);
        }
        SearchScreen::Nothing => {
            heading(v.texts.heading, HEADING_Y, faded(v.ink.dim, a), out);
            // WPS: a grey Wi-Fi sign, the instruction at menu size, the countdown under it.
            if let Some(icon) = v.texts.icon {
                if v.icon_alpha > 0.0 {
                    heading(icon, ICON_Y, faded(v.ink.dim, a * v.icon_alpha), out);
                }
                if let Some(s) = v.texts.status {
                    heading(s, LEAD_Y, faded(v.ink.text, a), out);
                }
                if let Some(n) = v.texts.note {
                    heading(n, SUB_Y, faded(v.ink.dim, a), out);
                }
                legend(v.legend.unwrap_or(&v.faces.legend_back), LEGEND_GAP, out);
                return;
            }
            // With a big line the status and note move down under it, and a QR code above
            // it moves all three down again.
            let mut low = 0.0;
            if let Some(q) = v.texts.qr {
                out.push(tint(
                    q.0,
                    canvas.centred(q.1 as f32),
                    QR_Y,
                    q.1 as f32,
                    q.2 as f32,
                    [1.0, 1.0, 1.0, a],
                ));
                low = 90.0;
            }
            if let Some(b) = v.texts.big {
                // The spacing trails the last digit: the PIN is nudged back under the QR code.
                out.push(tint(b.0, canvas.centred(b.1 as f32) + 3.0, 150.0 + low, b.1 as f32, b.2 as f32, faded(v.ink.text, a)));
                low += 66.0;
            }
            if let Some(s) = v.texts.status {
                heading(s, 200.0 + low, faded(v.ink.text, a), out);
            }
            // The message line is at message size on every screen: the note keeps clear of it.
            // Under a QR code the note sits where every menu's help line sits, as clear of
            // the legend.
            let note_drop = if v.texts.qr.is_some() { -1.0 } else { 8.0 };
            heading(
                v.texts.note.unwrap_or(v.faces.try_again),
                236.0 + low + note_drop,
                faded(v.ink.dim, a),
                out,
            );
            legend(v.legend.unwrap_or(&v.faces.legend_back), LEGEND_GAP, out);
        }
        SearchScreen::Results { at: chosen } => {
            if let Some(s) = v.texts.status {
                heading(s, HEADING_Y + 6.0, faded(v.ink.dim, a), out);
            }
            let n = v.texts.rows.len();
            let first = chosen
                .saturating_sub(LIST_SHOWN - 1)
                .min(n.saturating_sub(LIST_SHOWN));
            for (i, (name, platform)) in
                v.texts.rows.iter().enumerate().skip(first).take(LIST_SHOWN)
            {
                let y = LIST_Y + (i - first) as f32 * LIST_PITCH;
                let on = i == chosen;
                if on {
                    out.push(Draw::Rect {
                        x: 0.0,
                        y,
                        w: canvas.w,
                        h: LIST_PITCH - 4.0,
                        colour: faded(v.ink.bar, a),
                    });
                }
                let (big, small) = if on {
                    (faded(v.ink.on_bar, a), faded(v.ink.on_bar, 0.6 * a))
                } else {
                    (faded(v.ink.text, a), faded(v.ink.dim, a))
                };
                let x = ox + LIST_X;
                out.push(tint(name.0, x, y + 6.0, name.1 as f32, name.2 as f32, big));
                out.push(tint(
                    platform.0,
                    x,
                    y + 34.0,
                    platform.1 as f32,
                    platform.2 as f32,
                    small,
                ));
            }
            legend(v.legend.unwrap_or(&v.faces.legend_results), LEGEND_GAP, out);
        }
    }
}
