use std::sync::OnceLock;

use fontdue::{Font, FontSettings};

const LABEL_TTF: &[u8] = include_bytes!("../assets/label.ttf");
/// Permanent Marker by Font Diner, Apache 2.0: a title written on a blank label by hand.
const MARKER_TTF: &[u8] = include_bytes!("../assets/marker.ttf");
const SERIAL_TTF: &[u8] = include_bytes!("../assets/serial.ttf");
/// Open Sans Italic (same family and licence as label.ttf): the booklet's running text in Hint boxes.
const ITALIC_TTF: &[u8] = include_bytes!("../assets/italic.ttf");
/// Open Sans Regular (same family and licence): thinner running text (the Manager page).
const REGULAR_TTF: &[u8] = include_bytes!("../assets/regular.ttf");

/// GNU FreeSans Regular and Bold (GPLv3 with font exception): the booklet's manual type.
const FREESANS_TTF: &[u8] = include_bytes!("../assets/freesans.ttf");
const FREESANS_BOLD_TTF: &[u8] = include_bytes!("../assets/freesans_bold.ttf");

pub fn manual_font() -> Option<&'static Font> {
    static FONT: OnceLock<Option<Font>> = OnceLock::new();
    FONT.get_or_init(|| Font::from_bytes(FREESANS_TTF, FontSettings::default()).ok())
        .as_ref()
}

pub fn manual_bold_font() -> Option<&'static Font> {
    static FONT: OnceLock<Option<Font>> = OnceLock::new();
    FONT.get_or_init(|| Font::from_bytes(FREESANS_BOLD_TTF, FontSettings::default()).ok())
        .as_ref()
}

pub struct Layout {
    pub lines: Vec<String>,
    pub px: f32,
    pub tracking: f32,
}

pub fn label_font() -> Option<&'static Font> {
    static FONT: OnceLock<Option<Font>> = OnceLock::new();
    FONT.get_or_init(|| Font::from_bytes(LABEL_TTF, FontSettings::default()).ok())
        .as_ref()
}

/// The plain grotesque printed on the Game Boy's serial sticker (digits and capitals only).
pub fn serial_font() -> Option<&'static Font> {
    static FONT: OnceLock<Option<Font>> = OnceLock::new();
    FONT.get_or_init(|| Font::from_bytes(SERIAL_TTF, FontSettings::default()).ok())
        .as_ref()
}

pub fn regular_font() -> Option<&'static Font> {
    static FONT: OnceLock<Option<Font>> = OnceLock::new();
    FONT.get_or_init(|| Font::from_bytes(REGULAR_TTF, FontSettings::default()).ok())
        .as_ref()
}

pub fn italic_font() -> Option<&'static Font> {
    static FONT: OnceLock<Option<Font>> = OnceLock::new();
    FONT.get_or_init(|| Font::from_bytes(ITALIC_TTF, FontSettings::default()).ok())
        .as_ref()
}

pub fn marker_font() -> Option<&'static Font> {
    static FONT: OnceLock<Option<Font>> = OnceLock::new();
    FONT.get_or_init(|| Font::from_bytes(MARKER_TTF, FontSettings::default()).ok())
        .as_ref()
}

/// Lines of `layout` set in the marker font, centred in the box, each line climbing a little
/// to the right and nudged off centre, as a hand writes. Returns coverage per pixel.
pub fn marker_coverage(dst_w: u32, dst_h: u32, layout: &Layout, seed: u64) -> Vec<u8> {
    let mut out = vec![0u8; (dst_w * dst_h) as usize];
    let Some(font) = marker_font() else {
        return out;
    };
    let Some(vm) = font.horizontal_line_metrics(layout.px) else {
        return out;
    };
    let line_h = vm.new_line_size * 0.86;
    let block_h = line_h * layout.lines.len() as f32;
    let mut baseline = (dst_h as f32 - block_h) / 2.0 + vm.ascent * 0.92;
    let mut h = seed | 1;
    let mut jitter = || {
        h ^= h << 13;
        h ^= h >> 7;
        h ^= h << 17;
        (h % 1000) as f32 / 1000.0 - 0.5
    };
    let slope = -0.035 + 0.02 * jitter();
    for line in &layout.lines {
        let w = line_width(font, line, layout.px, layout.tracking);
        let mut pen = (dst_w as f32 - w) / 2.0 + jitter() * layout.px * 0.3;
        let start = pen;
        for ch in line.chars() {
            let (m, cov) = font.rasterize(ch, layout.px);
            let lift = (pen - start - w / 2.0) * slope;
            stamp(
                &mut out,
                dst_w,
                dst_h,
                (pen + m.xmin as f32).round() as i32,
                (baseline + lift - (m.height as f32 + m.ymin as f32)).round() as i32,
                &cov,
                m.width as u32,
                m.height as u32,
            );
            pen += m.advance_width + layout.tracking;
        }
        baseline += line_h;
    }
    out
}

pub fn fit(
    font: &Font,
    text: &str,
    max_w: f32,
    max_lines: usize,
    max_px: f32,
    min_px: f32,
) -> Layout {
    fit_box(font, text, max_w, f32::INFINITY, max_lines, max_px, min_px)
}

/// As `fit`, keeping the text's own capitals: a network's name.
pub fn fit_keep_case(
    font: &Font,
    text: &str,
    max_w: f32,
    max_lines: usize,
    max_px: f32,
    min_px: f32,
) -> Layout {
    fit_inner(font, text.to_owned(), max_w, f32::INFINITY, max_lines, max_px, min_px)
}

#[allow(clippy::too_many_arguments)]
pub fn fit_box(
    font: &Font,
    text: &str,
    max_w: f32,
    max_h: f32,
    max_lines: usize,
    max_px: f32,
    min_px: f32,
) -> Layout {
    fit_inner(font, text.to_uppercase(), max_w, max_h, max_lines, max_px, min_px)
}

#[allow(clippy::too_many_arguments)]
fn fit_inner(
    font: &Font,
    upper: String,
    max_w: f32,
    max_h: f32,
    max_lines: usize,
    max_px: f32,
    min_px: f32,
) -> Layout {
    let mut px = max_px;
    while px > min_px {
        let tracking = tracking_for(px);
        let lines = wrap(font, &upper, px, tracking, max_w, false);
        if lines.len() <= max_lines
            && lines
                .iter()
                .all(|l| line_width(font, l, px, tracking) <= max_w)
            && block_height(font, px, lines.len()) <= max_h
        {
            return Layout {
                lines,
                px,
                tracking,
            };
        }
        px -= 1.0;
    }
    let tracking = tracking_for(min_px);
    Layout {
        lines: wrap(font, &upper, min_px, tracking, max_w, true)
            .into_iter()
            .take(max_lines)
            .collect(),
        px: min_px,
        tracking,
    }
}

pub fn draw_centred(dst: &mut [u8], dst_w: u32, dst_h: u32, layout: &Layout, colour: [u8; 3]) {
    for (i, a) in coverage(dst_w, dst_h, layout).into_iter().enumerate() {
        if a > 0 {
            blend(&mut dst[i * 4..i * 4 + 4], a as u32, colour);
        }
    }
}

pub fn coverage(dst_w: u32, dst_h: u32, layout: &Layout) -> Vec<u8> {
    match label_font() {
        Some(font) => coverage_in(font, dst_w, dst_h, layout),
        None => vec![0u8; (dst_w * dst_h) as usize],
    }
}

/// `draw_centred`, set in `font` rather than the label face.
pub fn draw_centred_in(
    font: &Font,
    dst: &mut [u8],
    dst_w: u32,
    dst_h: u32,
    layout: &Layout,
    colour: [u8; 3],
) {
    for (i, a) in coverage_in(font, dst_w, dst_h, layout)
        .into_iter()
        .enumerate()
    {
        if a > 0 {
            blend(&mut dst[i * 4..i * 4 + 4], a as u32, colour);
        }
    }
}

fn coverage_in(font: &Font, dst_w: u32, dst_h: u32, layout: &Layout) -> Vec<u8> {
    let mut out = vec![0u8; (dst_w * dst_h) as usize];
    let Some(vm) = font.horizontal_line_metrics(layout.px) else {
        return out;
    };
    let line_h = vm.new_line_size;
    let block_h = line_h * layout.lines.len() as f32;
    let mut baseline = (dst_h as f32 - block_h) / 2.0 + vm.ascent;

    for line in &layout.lines {
        let mut pen = (dst_w as f32 - line_width(font, line, layout.px, layout.tracking)) / 2.0;
        for ch in line.chars() {
            let (m, cov) = font.rasterize(ch, layout.px);
            stamp(
                &mut out,
                dst_w,
                dst_h,
                (pen + m.xmin as f32).round() as i32,
                (baseline - (m.height as f32 + m.ymin as f32)).round() as i32,
                &cov,
                m.width as u32,
                m.height as u32,
            );
            pen += m.advance_width + layout.tracking;
        }
        baseline += line_h;
    }
    out
}

fn block_height(font: &Font, px: f32, lines: usize) -> f32 {
    match font.horizontal_line_metrics(px) {
        Some(vm) => vm.new_line_size * lines as f32,
        None => 0.0,
    }
}

pub fn line_width(font: &Font, line: &str, px: f32, tracking: f32) -> f32 {
    let mut w = 0.0;
    let mut n = 0;
    for ch in line.chars() {
        w += font.metrics(ch, px).advance_width;
        n += 1;
    }
    w + tracking * (n as f32 - 1.0).max(0.0)
}

fn tracking_for(px: f32) -> f32 {
    (px * 0.10).round()
}

fn wrap(
    font: &Font,
    text: &str,
    px: f32,
    tracking: f32,
    max_w: f32,
    break_words: bool,
) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let parts = if break_words {
            break_word(font, word, px, tracking, max_w)
        } else {
            vec![word.to_string()]
        };
        for part in parts {
            let joined = if line.is_empty() {
                part.clone()
            } else {
                format!("{line} {part}")
            };
            if line.is_empty() || line_width(font, &joined, px, tracking) <= max_w {
                line = joined;
            } else {
                lines.push(std::mem::take(&mut line));
                line = part;
            }
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

fn break_word(font: &Font, word: &str, px: f32, tracking: f32, max_w: f32) -> Vec<String> {
    if line_width(font, word, px, tracking) <= max_w {
        return vec![word.to_string()];
    }
    let mut parts = Vec::new();
    let mut part = String::new();
    for ch in word.chars() {
        part.push(ch);
        if line_width(font, &part, px, tracking) > max_w && part.chars().count() > 1 {
            part.pop();
            parts.push(std::mem::take(&mut part));
            part.push(ch);
        }
    }
    if !part.is_empty() {
        parts.push(part);
    }
    parts
}

#[allow(clippy::too_many_arguments)]
fn stamp(dst: &mut [u8], dst_w: u32, dst_h: u32, x: i32, y: i32, cov: &[u8], gw: u32, gh: u32) {
    for gy in 0..gh {
        let dy = y + gy as i32;
        if dy < 0 || dy >= dst_h as i32 {
            continue;
        }
        for gx in 0..gw {
            let dx = x + gx as i32;
            if dx < 0 || dx >= dst_w as i32 {
                continue;
            }
            let i = (dy as u32 * dst_w + dx as u32) as usize;
            dst[i] = dst[i].max(cov[(gy * gw + gx) as usize]);
        }
    }
}

fn blend(px: &mut [u8], a: u32, colour: [u8; 3]) {
    let under = px[3] as u32 * (255 - a) / 255;
    let out = a + under;
    for c in 0..3 {
        px[c] = ((colour[c] as u32 * a + px[c] as u32 * under + out / 2) / out) as u8;
    }
    px[3] = out as u8;
}
