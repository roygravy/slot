use crate::draw::{Canvas, Draw, TexId};
use crate::text;

pub const HINT_H: u32 = 24;
pub const CAP: u32 = 20;
const CAP_PAD: u32 = 4;
const CAP_MAX_W: f32 = 64.0;
pub const HINT_GAP: f32 = 14.0;

pub const CAP_GAP: u32 = 5;
const EDGE: u32 = 2;
pub const HINT_EDGE: u32 = EDGE;
const LABEL_MAX_W: f32 = 140.0;
const WORD_MAX_W: f32 = 320.0;

pub const TITLE_W: u32 = 360;
pub const TITLE_H: u32 = 24;

const INK: [u8; 3] = [0xf6, 0xf4, 0xef];
const CAP_INK: [u8; 3] = [0x1a, 0x19, 0x17];
const KEY_PX: f32 = 14.0;
const LABEL_PX: f32 = 16.0;
const LABEL_MIN_PX: f32 = 10.0;
const TITLE_PX: f32 = 20.0;
const TITLE_MIN_PX: f32 = 12.0;

pub const TITLE_LINE_H: u32 = HINT_H;
const TITLE_LINE_PX: f32 = LABEL_PX;
const TITLE_LINE_MIN_PX: f32 = LABEL_MIN_PX;
const TITLE_LINE_MAX_W: f32 = 560.0;

pub struct UndoFace {
    pub rgba: Vec<u8>,
    pub w: u32,
    pub h: u32,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Hint {
    pub key: &'static str,
    pub label: String,
}

pub fn hint_row(legend: &[(&'static str, &'static str)]) -> Vec<Hint> {
    legend
        .iter()
        .map(|(key, label)| Hint {
            key,
            label: label.to_string(),
        })
        .collect()
}

pub fn cap_width(key: &str) -> u32 {
    let Some(font) = text::label_font() else {
        return CAP;
    };
    let layout = text::fit(font, key, CAP_MAX_W, 1, KEY_PX, KEY_PX);
    let ink = layout
        .lines
        .iter()
        .map(|l| text::line_width(font, l, layout.px, layout.tracking))
        .fold(0.0, f32::max);
    CAP.max(ink.ceil() as u32 + 2 * CAP_PAD)
}

pub fn hint_width(key: &str, label: &str) -> u32 {
    cap_width(key) + CAP_GAP + band_width(label) + EDGE
}

pub fn hint_face(key: &str, label: &str) -> UndoFace {
    hint_coloured(key, label, INK)
}

pub fn hint_coloured(key: &str, label: &str, ink: [u8; 3]) -> UndoFace {
    keys_hint_coloured(&[key], label, ink)
}

/// A hint with a key cap of its own for each key, as the arrows have: "L1" "R1" Tab (Roy
/// 2026-11-07).
pub fn keys_hint_face(keys: &[&str], label: &str) -> UndoFace {
    keys_hint_coloured(keys, label, INK)
}

fn keys_hint_coloured(keys: &[&str], label: &str, ink: [u8; 3]) -> UndoFace {
    keys_hint_max(keys, label, ink, LABEL_MAX_W)
}

/// A hint whose words may run longer than a legend's usual label (the reader's one MENU key).
pub fn hint_wide_coloured(key: &str, label: &str, ink: [u8; 3]) -> UndoFace {
    keys_hint_max(&[key], label, ink, WORD_MAX_W)
}

fn keys_hint_max(keys: &[&str], label: &str, ink: [u8; 3], max_w: f32) -> UndoFace {
    let caps_w: u32 = keys.iter().map(|k| cap_width(k)).sum::<u32>()
        + ARROW_GAP * keys.len().saturating_sub(1) as u32;
    let w = caps_w + CAP_GAP + capped_width(label, max_w) + EDGE;
    let mut rgba = vec![0u8; (w * HINT_H * 4) as usize];

    let mut x = 0;
    for key in keys {
        let cap_w = cap_width(key);
        let mut cap = Vec::with_capacity((cap_w * CAP * 4) as usize);
        for _ in 0..cap_w * CAP {
            cap.extend_from_slice(&[INK[0], INK[1], INK[2], 255]);
        }
        if let Some(font) = text::label_font() {
            let layout = text::fit(font, key, cap_w as f32, 1, KEY_PX, KEY_PX);
            text::draw_centred(&mut cap, cap_w, CAP, &layout, CAP_INK);
        }
        blit(&mut rgba, w, &cap, cap_w, CAP, x, (HINT_H - CAP) / 2);
        x += cap_w + ARROW_GAP;
    }

    let text_w = capped_width(label, max_w);
    let mut band = vec![0u8; (text_w * HINT_H * 4) as usize];
    if let Some(font) = text::label_font() {
        let layout = text::fit(font, label, text_w as f32, 1, LABEL_PX, LABEL_MIN_PX);
        text::draw_centred(&mut band, text_w, HINT_H, &layout, ink);
    }
    blit(&mut rgba, w, &band, text_w, HINT_H, caps_w + CAP_GAP, 0);

    UndoFace { rgba, w, h: HINT_H }
}

/// Turn a face into a white mask for `Draw::Tint`: dark ink inside a key cap becomes a hole,
/// so the cap reads in any theme's colour with the key letter knocked out of it.
pub fn tint_mask(mut face: UndoFace) -> UndoFace {
    for px in face.rgba.chunks_exact_mut(4) {
        let lum = (px[0] as u32 * 54 + px[1] as u32 * 183 + px[2] as u32 * 19) / 256;
        let lum = (lum * 255 / INK[1] as u32).min(255);
        px[3] = (px[3] as u32 * lum / 255) as u8;
        px[0] = 0xff;
        px[1] = 0xff;
        px[2] = 0xff;
    }
    face
}

pub fn word_width(text: &str) -> u32 {
    capped_width(text, WORD_MAX_W)
}

pub fn word_face(text: &str) -> UndoFace {
    word_ink(text, INK)
}

pub fn word_ink(text: &str, ink: [u8; 3]) -> UndoFace {
    let w = word_width(text);
    let mut rgba = vec![0u8; (w * HINT_H * 4) as usize];
    if let Some(font) = text::label_font() {
        let layout = text::fit(font, text, w as f32, 1, LABEL_PX, LABEL_MIN_PX);
        text::draw_centred(&mut rgba, w, HINT_H, &layout, ink);
    }
    UndoFace { rgba, w, h: HINT_H }
}

/// The status bar's clock: a touch larger than the hint labels and set tighter, as a phone
/// sets its time.
const STATUS_CLOCK_PX: f32 = 20.0;
const STATUS_CLOCK_TRACKING: f32 = 1.0;

pub fn status_clock_face(text: &str, ink: [u8; 3]) -> UndoFace {
    let Some(font) = text::label_font() else {
        return word_ink(text, ink);
    };
    let w = text::line_width(font, text, STATUS_CLOCK_PX, STATUS_CLOCK_TRACKING).ceil() as u32 + 2;
    let mut rgba = vec![0u8; (w * HINT_H * 4) as usize];
    let layout = text::Layout {
        lines: vec![text.to_uppercase()],
        px: STATUS_CLOCK_PX,
        tracking: STATUS_CLOCK_TRACKING,
    };
    text::draw_centred(&mut rgba, w, HINT_H, &layout, ink);
    UndoFace { rgba, w, h: HINT_H }
}

pub fn hint_quad(x: f32, y: f32, w: f32, face: Option<TexId>) -> Draw {
    let h = HINT_H as f32;
    match face {
        Some(tex) => Draw::Tex {
            x,
            y,
            w,
            h,
            tex,
            alpha: 1.0,
        },
        None => Draw::Rect {
            x,
            y,
            w,
            h,
            colour: [1.0, 1.0, 1.0, 0.12],
        },
    }
}

pub const LEGEND_GAP: f32 = 36.0;

pub fn centred_hints(canvas: Canvas, hints: &[(TexId, u32)], gap: f32) -> Vec<(TexId, u32, f32)> {
    let seen = |w: u32| w.saturating_sub(HINT_EDGE) as f32;
    let total = hints.iter().map(|&(_, w)| seen(w)).sum::<f32>()
        + gap * hints.len().saturating_sub(1) as f32;
    let mut x = canvas.centred(total).round();
    hints
        .iter()
        .map(|&(tex, w)| {
            let at = x.round();
            x += seen(w) + gap;
            (tex, w, at)
        })
        .collect()
}

fn band_width(label: &str) -> u32 {
    capped_width(label, LABEL_MAX_W)
}

fn capped_width(label: &str, max_w: f32) -> u32 {
    let Some(font) = text::label_font() else {
        return max_w as u32;
    };
    let layout = text::fit(font, label, max_w, 1, LABEL_PX, LABEL_MIN_PX);
    let ink = layout
        .lines
        .iter()
        .map(|l| text::line_width(font, l, layout.px, layout.tracking))
        .fold(0.0, f32::max);
    (ink.ceil() as u32).clamp(1, max_w as u32)
}

pub fn title_line_face(text: &str) -> UndoFace {
    let Some(font) = text::label_font() else {
        return UndoFace {
            rgba: Vec::new(),
            w: 0,
            h: 0,
        };
    };
    let layout = text::fit(
        font,
        text,
        TITLE_LINE_MAX_W,
        1,
        TITLE_LINE_PX,
        TITLE_LINE_MIN_PX,
    );
    let ink = layout
        .lines
        .iter()
        .map(|l| text::line_width(font, l, layout.px, layout.tracking))
        .fold(0.0, f32::max);
    let w = (ink.ceil() as u32).clamp(1, TITLE_LINE_MAX_W as u32);
    let mut rgba = vec![0u8; (w * TITLE_LINE_H * 4) as usize];
    text::draw_centred(&mut rgba, w, TITLE_LINE_H, &layout, [0xff, 0xff, 0xff]);
    UndoFace {
        rgba,
        w,
        h: TITLE_LINE_H,
    }
}

pub fn title_face(text: &str) -> UndoFace {
    let mut rgba = vec![0u8; (TITLE_W * TITLE_H * 4) as usize];
    if let Some(font) = text::label_font() {
        let layout = text::fit(font, text, TITLE_W as f32, 1, TITLE_PX, TITLE_MIN_PX);
        text::draw_centred(&mut rgba, TITLE_W, TITLE_H, &layout, INK);
    }
    UndoFace {
        rgba,
        w: TITLE_W,
        h: TITLE_H,
    }
}

pub(crate) fn blit(dst: &mut [u8], dst_w: u32, src: &[u8], src_w: u32, src_h: u32, x: u32, y: u32) {
    for row in 0..src_h {
        let from = ((row * src_w) * 4) as usize;
        let to = (((y + row) * dst_w + x) * 4) as usize;
        dst[to..to + (src_w * 4) as usize].copy_from_slice(&src[from..from + (src_w * 4) as usize]);
    }
}

pub const ARROW_GAP: u32 = 3;

const LEFT_CARET: char = '\u{f0d9}';
const RIGHT_CARET: char = '\u{f0da}';

pub fn arrows_hint_width(label: &str) -> u32 {
    2 * CAP + ARROW_GAP + CAP_GAP + band_width(label) + EDGE
}

pub fn arrows_hint_face(label: &str) -> UndoFace {
    arrows_hint_coloured(label, INK)
}

pub fn arrows_hint_coloured(label: &str, ink: [u8; 3]) -> UndoFace {
    let w = arrows_hint_width(label);
    let mut rgba = vec![0u8; (w * HINT_H * 4) as usize];
    for (i, glyph) in [LEFT_CARET, RIGHT_CARET].into_iter().enumerate() {
        blit(
            &mut rgba,
            w,
            &glyph_cap(glyph),
            CAP,
            CAP,
            i as u32 * (CAP + ARROW_GAP),
            (HINT_H - CAP) / 2,
        );
    }
    let text_w = band_width(label);
    let mut band = vec![0u8; (text_w * HINT_H * 4) as usize];
    if let Some(font) = text::label_font() {
        let layout = text::fit(font, label, text_w as f32, 1, LABEL_PX, LABEL_MIN_PX);
        text::draw_centred(&mut band, text_w, HINT_H, &layout, ink);
    }
    blit(
        &mut rgba,
        w,
        &band,
        text_w,
        HINT_H,
        2 * CAP + ARROW_GAP + CAP_GAP,
        0,
    );
    UndoFace { rgba, w, h: HINT_H }
}

fn glyph_cap(glyph: char) -> Vec<u8> {
    let mut cap = Vec::with_capacity((CAP * CAP * 4) as usize);
    for _ in 0..CAP * CAP {
        cap.extend_from_slice(&[INK[0], INK[1], INK[2], 255]);
    }
    let Some(font) = crate::icon::symbols_font() else {
        return cap;
    };
    let (m, cov) = font.rasterize(glyph, KEY_PX);
    let x0 = (CAP as i32 - m.width as i32) / 2;
    let y0 = (CAP as i32 - m.height as i32) / 2;
    for gy in 0..m.height {
        for gx in 0..m.width {
            let (dx, dy) = (x0 + gx as i32, y0 + gy as i32);
            if dx < 0 || dy < 0 || dx >= CAP as i32 || dy >= CAP as i32 {
                continue;
            }
            let a = cov[gy * m.width + gx] as u32;
            let at = ((dy as u32 * CAP + dx as u32) * 4) as usize;
            for k in 0..3 {
                cap[at + k] =
                    ((CAP_INK[k] as u32 * a + cap[at + k] as u32 * (255 - a)) / 255) as u8;
            }
        }
    }
    cap
}

/// A legend hint (or the help line) in `colour`, with the shelf's soft shadow under it while
/// the wallpaper shows through the menu's wash: readable over busy wallpapers (Roy 2026-11-07).
pub fn shaded_hint(out: &mut Vec<Draw>, tex: TexId, x: f32, y: f32, w: f32, h: f32, colour: [f32; 4], wash: [f32; 4]) {
    // On a flat ground too, in both themes: the keys' white caps stand off it (Roy 2026-11-12,
    // ui7); plain black there, the wallpaper's colour only where it shows.
    crate::slot_chrome::soft_shadow_over(tex, x, y, w, h, colour, 1.0, wash[3] < 1.0, out);
    out.push(Draw::Tint {
        x,
        y,
        w,
        h,
        tex,
        colour,
    });
}
