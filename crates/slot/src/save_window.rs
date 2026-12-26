//! Save States on the console itself (Roy 20-nov): the saved picture fills the screen and a
//! small window lies in the middle of it, drawn into the game's own frame at the console's
//! own pixels, so the screen's look (dot matrix, LCD, CRT), its ratio and its palette go
//! over it as over the game. Each console's window looks like its games' own text boxes.

use slot_store::Platform;
use slot_ui::{text_width, Pad, TAB_H};

/// What the window says: which save, how long ago, and whether Y asked to delete it.
pub struct SaveWindow<'a> {
    pub platform: Platform,
    pub index: usize,
    pub count: usize,
    pub when: &'a str,
    pub confirm: bool,
}

/// The saved picture with the window drawn in, as the game frame (xrgb8888, the core's own
/// layout) and its size; None when the picture cannot be read.
pub fn compose(thumb_png: &[u8], win: &SaveWindow) -> Option<(Vec<u8>, u32, u32)> {
    let (rgb, w, h) = decode(thumb_png)?;
    let mut f = Frame { px: Vec::with_capacity((w * h * 4) as usize), w, h, kx: 1 };
    for p in rgb.chunks_exact(3) {
        f.px.extend_from_slice(&[p[2], p[1], p[0], 0xff]);
    }
    // The TV consoles' frame is the filter's 602 columns for 256 pixels: two columns a dot.
    f.kx = if w > 400 { 2 } else { 1 };
    if win.platform == slot_store::Platform::Psx {
        // The PlayStation's own system-screen look, over the whole 640 x 480 frame.
        slot_ui::paint_psx_save(&mut f.px, (w, h), win.index, win.count, win.when, win.confirm);
        return Some((f.px, w, h));
    }
    let (pw, ph) = win.platform.picture();
    let (pw, ph) = (pw.min(w), ph.min(h));
    let pic = ((w - pw) / 2, (h - ph) / 2, pw, ph);
    let look = Look::of(win.platform, &f, pic);
    draw(&mut f, pic, &look, win);
    Some((f.px, w, h))
}

fn decode(png_bytes: &[u8]) -> Option<(Vec<u8>, u32, u32)> {
    let mut dec = png::Decoder::new(std::io::Cursor::new(png_bytes));
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = dec.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    let n = (info.width * info.height) as usize;
    let rgb = match info.color_type {
        png::ColorType::Rgb => buf[..n * 3].to_vec(),
        png::ColorType::Rgba => buf[..n * 4].chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect(),
        png::ColorType::Grayscale => buf[..n].iter().flat_map(|&g| [g, g, g]).collect(),
        png::ColorType::GrayscaleAlpha => buf[..n * 2].chunks_exact(2).flat_map(|p| [p[0], p[0], p[0]]).collect(),
        _ => return None,
    };
    Some((rgb, info.width, info.height))
}

struct Frame {
    px: Vec<u8>,
    w: u32,
    h: u32,
    /// Frame columns per dot of the window.
    kx: u32,
}

type Rgb = slot_ui::Rgb;

impl Frame {
    fn get(&self, x: u32, y: u32) -> Rgb {
        let i = ((y * self.w + x) * 4) as usize;
        [self.px[i + 2], self.px[i + 1], self.px[i]]
    }
}

/// The window's colours: the Game Boy takes its game's own shades (so the palette and its
/// screen colour them), the GBC a white box with black ink, the rest a dark box with white.
struct Look {
    fill: Rgb,
    frame: Rgb,
    ink: Rgb,
    dim: Rgb,
    /// The Game Boys draw a second, outer line round their boxes.
    double: bool,
    /// What the picture behind goes dark toward.
    deep: Rgb,
}

impl Look {
    fn of(platform: Platform, f: &Frame, pic: (u32, u32, u32, u32)) -> Look {
        match platform {
            Platform::Gb => {
                let shades = shades(f, pic);
                let lightest = shades.last().copied().unwrap_or([255; 3]);
                let mut darkest = shades.first().copied().unwrap_or([0; 3]);
                // A picture of one shade (a blank screen): ink that stands off it.
                if darkest == lightest {
                    darkest = if lightest.iter().map(|&c| u32::from(c)).sum::<u32>() > 384 { [0; 3] } else { [255; 3] };
                }
                let dim = if shades.len() >= 3 { shades[1] } else { darkest };
                Look { fill: lightest, frame: darkest, ink: darkest, dim, double: true, deep: darkest }
            }
            // The same boxes as the in-game Screen settings: light paper, the console's ink.
            Platform::Gbc | Platform::Nes | Platform::Psx | Platform::Md => Look::light([248, 248, 248], [24, 24, 24]),
            Platform::Gba => Look::light([240, 240, 248], [32, 32, 64]),
            Platform::Snes => Look::light([240, 244, 255], [32, 48, 128]),
        }
    }
}

impl Look {
    fn light(fill: Rgb, ink: Rgb) -> Look {
        let dim = [0, 1, 2].map(|i| ((u16::from(fill[i]) + u16::from(ink[i]) * 2) / 3) as u8);
        Look { fill, frame: ink, ink, dim, double: true, deep: [0; 3] }
    }
}

/// The picture's shades, darkest first (a Game Boy's four, or as many as it shows).
fn shades(f: &Frame, (x0, y0, w, h): (u32, u32, u32, u32)) -> Vec<Rgb> {
    let mut seen: Vec<(Rgb, u32)> = Vec::new();
    for y in (y0..y0 + h).step_by(2) {
        for x in (x0..x0 + w).step_by(2) {
            let c = f.get(x, y);
            if let Some(i) = seen.iter().position(|(s, _)| *s == c) {
                seen[i].1 += 1;
            } else if seen.len() < 64 {
                seen.push((c, 1));
            }
        }
    }
    // The four most used, as a Game Boy has four.
    seen.sort_by(|a, b| b.1.cmp(&a.1));
    seen.truncate(4);
    let mut out: Vec<Rgb> = seen.into_iter().map(|(c, _)| c).collect();
    out.sort_by_key(|c| 299 * u32::from(c[0]) + 587 * u32::from(c[1]) + 114 * u32::from(c[2]));
    out
}

const WIN_W: i32 = 136;
const WIN_H: i32 = 40;
/// Up to this many saves show as small boxes; more and the window says "3 OF 12".
const PIPS: usize = 8;
/// How far the picture behind the window goes dark (Roy 20-nov: dimmed).
const DIM: u32 = 45;

fn draw(f: &mut Frame, (x0, y0, w, h): (u32, u32, u32, u32), look: &Look, win: &SaveWindow) {
    // The picture behind goes dark: toward the Game Boy's darkest shade, else black.
    let deep = look.deep;
    for y in y0..y0 + h {
        for x in x0..x0 + w {
            let i = ((y * f.w + x) * 4) as usize;
            for (c, d) in [(i, deep[2]), (i + 1, deep[1]), (i + 2, deep[0])] {
                f.px[c] = ((u32::from(f.px[c]) * (100 - DIM) + u32::from(d) * DIM) / 100) as u8;
            }
        }
    }
    // The window in the console's own pixels, with the in-game Screen settings' drawing.
    let (fw, fh, kx) = (f.w, f.h, f.kx);
    let mut pad = Pad::new(&mut f.px, (fw, fh), (w, h), kx);
    let cx = pad.width() / 2;
    let wx = cx - WIN_W / 2;
    let wy = (pad.height() - WIN_H - TAB_H) / 2;
    pad.fill(wx, wy, WIN_W, WIN_H, look.fill);
    if look.double {
        pad.outline(wx, wy, WIN_W, WIN_H, look.frame);
    }
    pad.outline(wx + 2, wy + 2, WIN_W - 4, WIN_H - 4, look.frame);

    let n = win.index + 1;
    let title = if win.confirm { format!("DELETE SAVE {n}?") } else { format!("SAVE {n}") };
    let y = wy + 6;
    pad.text(cx - text_width(&title) / 2, y, &title, look.ink, false);
    if !win.confirm {
        if win.index > 0 {
            pad.text(wx + 7, y, "<", look.ink, false);
        }
        if win.index + 1 < win.count {
            pad.text(wx + WIN_W - 12, y, ">", look.ink, false);
        }
    }
    let when = win.when.to_uppercase();
    pad.text(cx - text_width(&when) / 2, wy + 16, &when, look.dim, false);
    if win.count <= PIPS {
        let step = 9;
        let left = cx - (win.count as i32 * step - (step - 5)) / 2;
        for i in 0..win.count {
            let x = left + i as i32 * step;
            if i == win.index {
                pad.fill(x, wy + 28, 5, 5, look.ink);
            } else {
                pad.outline(x, wy + 28, 5, 5, look.dim);
            }
        }
    } else {
        let of = format!("{n} OF {}", win.count);
        pad.text(cx - text_width(&of) / 2, wy + 27, &of, look.dim, false);
    }
    // The legend in a tab of the window's ink under it, the full width of the window.
    let keys = if win.confirm { "A YES  B NO" } else { "A LOAD Y DELETE B BACK" };
    pad.legend_tab(wx, wy + WIN_H - 1, WIN_W, keys, look.ink, look.fill, false);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png_of(w: u32, h: u32, c: [u8; 3]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut enc = png::Encoder::new(&mut out, w, h);
        enc.set_color(png::ColorType::Rgb);
        enc.set_depth(png::BitDepth::Eight);
        let mut wr = enc.write_header().unwrap();
        wr.write_image_data(&c.repeat((w * h) as usize)).unwrap();
        wr.finish().unwrap();
        out
    }

    #[test]
    fn the_window_lies_in_the_picture_and_keeps_the_frame_size() {
        for (platform, w, h) in [(Platform::Gb, 240, 160), (Platform::Gba, 240, 160), (Platform::Nes, 602, 224), (Platform::Psx, 640, 480)] {
            let png = png_of(w, h, [200, 200, 200]);
            let win = SaveWindow { platform, index: 0, count: 3, when: "just now", confirm: false };
            let (px, fw, fh) = compose(&png, &win).expect("composed");
            assert_eq!((fw, fh), (w, h));
            assert_eq!(px.len(), (w * h * 4) as usize);
            // The middle changed, the corner did not.
            let mid = (((h / 2) * w + w / 2) * 4) as usize;
            let changed = (0..w * h).any(|i| px[(i * 4) as usize] != 200);
            assert!(changed, "{platform:?}: no window drawn");
            let (pw, ph) = platform.picture();
            let corner = ((((h - ph.min(h)) / 2) * w + (w - pw.min(w)) / 2) * 4) as usize;
            assert!(px[corner] < 200, "{platform:?}: the picture is not dimmed");
            let _ = mid;
        }
    }
}

/// Game Settings' picture (Roy 28-nov): a plain test card of four bars, light to dark, in the
/// console's picture, as the game frame. The consoles with colour get seven colour bars above
/// the four greys (Roy 29-nov); the Game Boy keeps its palette's shades.
pub fn still(platform: slot_store::Platform, shades: Option<[u32; 4]>) -> Vec<u8> {
    let (cw, ch) = platform.canvas();
    let (pw, ph) = platform.picture();
    // The TV consoles' frame is the filter's columns: two a dot.
    let kx = if cw > 400 { 2 } else { 1 };
    let (pw, ph) = ((pw * kx).min(cw), ph.min(ch));
    let (x0, y0) = ((cw - pw) / 2, (ch - ph) / 2);
    let bars: [u8; 4] = [0xff, 0xaa, 0x55, 0x00];
    // White, yellow, cyan, green, magenta, red, blue (R, G, B) at 75%, as a TV's colour bars.
    let colour: [[u8; 3]; 7] =
        [[191; 3], [191, 191, 0], [0, 191, 191], [0, 191, 0], [191, 0, 191], [191, 0, 0], [0, 0, 191]];
    let colourful = platform != slot_store::Platform::Gb;
    let mut px = vec![0u8; (cw * ch * 4) as usize];
    for y in 0..ch {
        for x in 0..cw {
            let k = if x >= x0 && x < x0 + pw && y >= y0 && y < y0 + ph { (((x - x0) * 4) / pw).min(3) as usize } else { 0 };
            // The Game Boy's picture is in its palette's four shades, as the core draws it.
            let top = colourful && y >= y0 && y < y0 + ph * 2 / 3 && x >= x0 && x < x0 + pw;
            let [b, g, r] = if top {
                let [r, g, b] = colour[(((x - x0) * 7) / pw).min(6) as usize];
                [b, g, r]
            } else {
                match shades {
                    Some(s) => [s[k] as u8, (s[k] >> 8) as u8, (s[k] >> 16) as u8],
                    None => [bars[k]; 3],
                }
            };
            let i = ((y * cw + x) * 4) as usize;
            px[i..i + 4].copy_from_slice(&[b, g, r, 0xff]);
        }
    }
    px
}
