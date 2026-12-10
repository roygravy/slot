//! The About page: the back of an original Game Boy with the credits moulded into the plastic
//! (drawn by tools/about_art.py) and this build's serial printed on its paper label.

use crate::art::decode_png_bytes;
use crate::draw::{Canvas, Draw, TexId, OUT_H, OUT_W};
use crate::plate::UndoFace;
use crate::text;

const LIGHT_PNG: &[u8] = include_bytes!("../../../assets/about_light.png");

/// The paper label, as tools/about_art.py draws it.
const LABEL: (u32, u32, u32, u32) = (200, 34, 440, 92);
const SERIAL_PX: f32 = 34.0;
const INK: [u8; 3] = [0x1c, 0x1c, 0x1e];
/// The sticker's tilt, as tools/about_art.py sticks it on (degrees, PIL's sense:
/// positive turns anticlockwise).
const STICKER_DEG: f32 = -0.9;

/// The whole About screen, always the original DMG grey (Roy), with `serial` printed on the
/// label.
pub fn about_face(serial: &str) -> UndoFace {
    let png = LIGHT_PNG;
    let (mut rgba, w, h) = decode_png_bytes(png)
        .unwrap_or_else(|| (vec![0; (OUT_W * OUT_H * 4) as usize], OUT_W, OUT_H));
    if let Some(font) = text::serial_font() {
        let (lx, ly, lx1, ly1) = LABEL;
        let (lw, lh) = (lx1 - lx, ly1 - ly);
        let layout = text::fit(font, serial, lw as f32 - 32.0, 1, SERIAL_PX, 14.0);
        let mut label = vec![0u8; (lw * lh * 4) as usize];
        text::draw_centred_in(font, &mut label, lw, lh, &layout, INK);
        // Print it turned with the sticker: map each screen pixel back into the flat label.
        let (sin, cos) = STICKER_DEG.to_radians().sin_cos();
        let (cx, cy) = (lw as f32 / 2.0, lh as f32 / 2.0);
        let alpha_at = |x: i32, y: i32| -> f32 {
            if x < 0 || y < 0 || x >= lw as i32 || y >= lh as i32 {
                return 0.0;
            }
            label[((y as u32 * lw + x as u32) * 4 + 3) as usize] as f32
        };
        for y in 0..lh {
            for x in 0..lw {
                let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                let sx = cos * dx - sin * dy + cx - 0.5;
                let sy = sin * dx + cos * dy + cy - 0.5;
                let (fx, fy) = (sx.floor(), sy.floor());
                let (tx, ty) = (sx - fx, sy - fy);
                let (ix, iy) = (fx as i32, fy as i32);
                let a = alpha_at(ix, iy) * (1.0 - tx) * (1.0 - ty)
                    + alpha_at(ix + 1, iy) * tx * (1.0 - ty)
                    + alpha_at(ix, iy + 1) * (1.0 - tx) * ty
                    + alpha_at(ix + 1, iy + 1) * tx * ty;
                let a = (a * 0.92).round() as u32;
                if a == 0 || x + lx >= w || y + ly >= h {
                    continue;
                }
                let d = (((y + ly) * w + x + lx) * 4) as usize;
                for c in 0..3 {
                    rgba[d + c] =
                        ((INK[c] as u32 * a + rgba[d + c] as u32 * (255 - a)) / 255) as u8;
                }
            }
        }
    }
    UndoFace { rgba, w, h }
}

pub fn draw_about(canvas: Canvas, face: Option<TexId>, out: &mut Vec<Draw>) {
    let Some(tex) = face else {
        return;
    };
    let (w, h) = (OUT_W as f32, OUT_H as f32);
    let ox = canvas.centred(w).max(0.0);
    // A canvas wider than the plate (3:2) carries its plastic out to the edges.
    if ox > 0.0 {
        let edge = 0.02;
        for (x, u) in [(0.0, 0.0), (ox + w, 1.0 - edge)] {
            out.push(Draw::Part {
                x,
                y: 0.0,
                w: ox,
                h,
                tex,
                alpha: 1.0,
                uv: [u, 0.0, edge, 1.0],
            });
        }
    }
    out.push(Draw::Part {
        x: ox,
        y: 0.0,
        w: w.min(canvas.w),
        h,
        tex,
        alpha: 1.0,
        uv: canvas.window(w),
    });
}

/// The credits, as the plastic on the back used to carry them.
const CREDITS: &str = "The skeuomorphic artwork is made by Markus. Emulation by mGBA, gpSP, \
Gambatte, FCEUmm and Snes9x, NTSC filter by Blargg. Underlying OS is BaseOS; Home Wi-Fi, \
link and label scraping by pvaibhav. Label scans shared by the community, cheats from the \
libretro database, screen shaders after the libretro collection. Type is FreeSans, Open Sans, \
Liberation Sans, Permanent Marker by Font Diner and Nerd Fonts Symbols by Ryan L McIntyre.";

/// The About page as the manual sets it (About B): the specifications' names (bold) and
/// values (plain) alternate, then the two subheads, then the credits in lines of 12.5 px.
pub fn about_book_faces(serial: &str, version: &str) -> Vec<UndoFace> {
    use crate::quick_menu::manual_line;
    let rows = [
        ("slot.", "Brandon T. Kowalski"),
        ("Extra Gravy", "Roy Gravy"),
        ("Model No.", "DMG-01"),
        ("Serial", serial),
        ("Version", version),
    ];
    let mut out = Vec::new();
    for (name, value) in rows {
        out.push(manual_line(name, 17.5, true));
        out.push(manual_line(value, 17.5, false));
    }
    out.push(crate::quick_menu::manual_line_tr("SPECIFICATIONS", 14.0, true, 0.6));
    out.push(crate::quick_menu::manual_line_tr("CREDITS", 14.0, true, 0.6));
    let Some(font) = text::manual_font() else {
        return out;
    };
    let max = 640.0 - 2.0 * crate::quick_menu::MANUAL_LEFT;
    let mut line = String::new();
    for word in CREDITS.split_whitespace() {
        let next = if line.is_empty() { word.to_owned() } else { format!("{line} {word}") };
        if text::line_width(font, &next, 14.0, -0.2) > max && !line.is_empty() {
            out.push(manual_line_regular(&line));
            line = word.to_owned();
        } else {
            line = next;
        }
    }
    if !line.is_empty() {
        out.push(manual_line_regular(&line));
    }
    out
}

fn manual_line_regular(line: &str) -> UndoFace {
    crate::quick_menu::manual_line(line, 14.0, false)
}

pub const ABOUT_ROWS: usize = 5;

/// The type sheet behind About (Roy 18-nov, a test to judge type on the device): every cut
/// and size the booklet uses, on two pages. Each line a small grey tag (size and where it is
/// used), then a sample in that cut and size. Tag, sample, tag, sample...
/// (page, cut: B bold, R regular, I italic, C bold caps; px, tracking, where, sample)
pub const SHEET_LINES: [(u8, &str, f32, f32, &str, &str); 23] = [
    (1, "B", 30.0, 0.0, "Power menu", "Sleep   Power Off"),
    (1, "B", 28.0, 0.0, "Manager code", "4821  0429"),
    (1, "B", 26.0, 0.0, "Message lead", "Press the WPS button"),
    (1, "B", 22.0, 0.0, "Message", "Connect to Home Wi-Fi?"),
    (1, "B", 21.0, 0.0, "Keyboard keys", "Q W E R T Y  1 2 3"),
    (1, "B", 20.0, 0.0, "Rows, field", "Wi-Fi & Bluetooth  Dark"),
    (1, "B", 18.0, 1.8, "Calibration", "WHITE  RED  GREEN"),
    (1, "B", 17.0, 0.0, "Buttons tabs", "Always  Shelf  In Game"),
    (1, "B", 16.0, 0.0, "Tabs, help, nr.", "1.1 Shelf  1.2 Clock  1.1.4"),
    (1, "B", 15.0, 0.0, "Help line", "Theme, slot color, shelves and sleep."),
    (2, "B", 14.0, 0.0, "Key caps", "A  B  L1  R1  MENU  SELECT"),
    (2, "B", 13.0, 0.0, "Credits", "Emulation powered by mGBA and Snes9x."),
    (2, "B", 11.0, 0.2, "Fine print", "Keep this page open while you use the Manager."),
    (2, "C", 19.0, 3.0, "List rows", "HOME WI-FI  POKEMON RED"),
    (2, "C", 16.0, 1.0, "Legend", "OPEN   BACK   TAB"),
    (2, "C", 13.0, 3.0, "Page header", "1. GENERAL   CONTENTS"),
    (2, "R", 16.0, 0.0, "Notes, Buttons", "Rather type? Go to gravy.local"),
    (2, "R", 20.0, 0.0, "Regular 20", "Theme, slot color, shelves and sleep."),
    (2, "R", 18.0, 0.0, "Regular 18", "Theme, slot color, shelves and sleep."),
    (2, "R", 14.0, 0.0, "Regular 14", "Theme, slot color, shelves and sleep."),
    (2, "I", 19.0, 0.0, "Manager words", "This code is your key to the"),
    (2, "I", 17.0, 0.0, "Italic 17", "Scan it with your phone to fill the shelves."),
    (2, "I", 15.0, 0.0, "Italic 15", "Scan it with your phone to fill the shelves."),
];

pub const SHEET_PAGES: u8 = 2;

pub fn about_sheet_faces() -> Vec<UndoFace> {
    let mut out = Vec::new();
    for (_, cut, px, track, tag, sample) in SHEET_LINES {
        out.push(sheet_face(text::regular_font(), &format!("{px} {tag}"), 11.0, 0.0));
        let font = match cut {
            "R" => text::regular_font(),
            "I" => text::italic_font(),
            _ => text::label_font(),
        };
        out.push(sheet_face(font, sample, px, track));
    }
    out
}

/// One line at `px`, as tall as the size needs, baseline at 1.1 × px.
fn sheet_face(font: Option<&'static fontdue::Font>, line: &str, px: f32, tracking: f32) -> UndoFace {
    let Some(font) = font else {
        return UndoFace { rgba: vec![0; 4], w: 1, h: 1 };
    };
    let h = (px * 1.4).ceil() as u32;
    let base = (px * 1.1).round();
    let w = (text::line_width(font, line, px, tracking).ceil() as u32 + 4).max(1);
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    let mut pen = 1.0f32;
    for ch in line.chars() {
        let (m, cov) = font.rasterize(ch, px);
        let gx = (pen + m.xmin as f32).round() as i32;
        let gy = (base - (m.height as f32 + m.ymin as f32)).round() as i32;
        for y in 0..m.height {
            for x in 0..m.width {
                let (qx, qy) = (gx + x as i32, gy + y as i32);
                if qx < 0 || qy < 0 || qx >= w as i32 || qy >= h as i32 {
                    continue;
                }
                let at = ((qy as u32 * w + qx as u32) * 4) as usize;
                let a = cov[y * m.width + x].max(rgba[at + 3]);
                rgba[at..at + 4].copy_from_slice(&[255, 255, 255, a]);
            }
        }
        pen += m.advance_width + tracking;
    }
    UndoFace { rgba, w, h }
}
