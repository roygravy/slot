use std::path::Path;

pub fn cover(path: &Path, w: u32, h: u32) -> Option<Vec<u8>> {
    let (src, sw, sh) = decode(path)?;
    cover_rgba(&src, sw, sh, w, h)
}

/// An American SNES label cut for an earlier well (221x109, then 221x99) is drawn whole in
/// the new one, so nothing of the sticker is cut off; any other picture covers the well.
pub fn cover_label(path: &Path, w: u32, h: u32) -> Option<Vec<u8>> {
    let (src, sw, sh) = decode(path)?;
    if matches!((sw, sh), (221, 109) | (221, 99)) && (w, h) == (224, 102) {
        return Some(stretch_rgba(&src, sw, sh, w, h));
    }
    cover_rgba(&src, sw, sh, w, h)
}

/// As [`cover_label`] with the well `times` as large: the label's own proportions as at the
/// shelf's size, whatever the size of the picture.
pub fn cover_label_large(path: &Path, w: u32, h: u32, times: u32) -> Option<Vec<u8>> {
    let (src, sw, sh) = decode(path)?;
    let (tw, th) = (w * times, h * times);
    if matches!((sw, sh), (221, 109) | (221, 99)) && (w, h) == (224, 102) {
        return Some(stretch_rgba(&src, sw, sh, tw, th));
    }
    // A picture smaller than the well is drawn out smoothly, not in blocks.
    if sw < tw || sh < th {
        let k = (tw as f32 / sw as f32).max(th as f32 / sh as f32);
        let (ox, oy) = ((sw as f32 - tw as f32 / k) / 2.0, (sh as f32 - th as f32 / k) / 2.0);
        return Some(
            (0..th)
                .flat_map(|y| (0..tw).map(move |x| (x, y)))
                .flat_map(|(x, y)| crate::cart::sample(&src, sw, sh, ox + (x as f32 + 0.5) / k, oy + (y as f32 + 0.5) / k))
                .collect(),
        );
    }
    cover_rgba(&src, sw, sh, tw, th)
}

/// A state's photo as the game's screen draws it: a frame the size of its canvas (the
/// GBA's for the Game Boys, a TV console's own) is kept pixel for pixel; an older TV photo,
/// kept at 256 columns, is drawn back out to the canvas; anything else covers `w`x`h`.
pub fn photo(path: &Path, w: u32, h: u32) -> Option<(Vec<u8>, u32, u32)> {
    let (src, sw, sh) = decode(path)?;
    let (tw, th) = slot_store::TV_CANVAS;
    match (sw, sh) {
        _ if (sw, sh) == (w, h) || (sw, sh) == (tw, th) => Some((src, sw, sh)),
        (256, _) if sh == th => Some((stretch_rgba(&src, sw, sh, tw, th), tw, th)),
        _ => cover_rgba(&src, sw, sh, w, h).map(|px| (px, w, h)),
    }
}

fn stretch_rgba(src: &[u8], sw: u32, sh: u32, w: u32, h: u32) -> Vec<u8> {
    let (sx, sy) = (sw as f32 / w as f32, sh as f32 / h as f32);
    let mut out = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let (x0, y0) = (x as f32 * sx, y as f32 * sy);
            let px = box_average(src, sw, sh, x0, y0, x0 + sx, y0 + sy);
            out[((y * w + x) * 4) as usize..][..4].copy_from_slice(&px);
        }
    }
    out
}

pub fn cover_bytes(bytes: &[u8], w: u32, h: u32) -> Option<Vec<u8>> {
    let (src, sw, sh) = decode_png_bytes(bytes)?;
    cover_rgba(&src, sw, sh, w, h)
}

fn cover_rgba(src: &[u8], sw: u32, sh: u32, w: u32, h: u32) -> Option<Vec<u8>> {
    if sw == 0 || sh == 0 {
        return None;
    }

    let scale = (w as f32 / sw as f32).max(h as f32 / sh as f32);
    let ox = (sw as f32 - w as f32 / scale) / 2.0;
    let oy = (sh as f32 - h as f32 / scale) / 2.0;

    let mut out = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        let y0 = oy + y as f32 / scale;
        let y1 = oy + (y + 1) as f32 / scale;
        for x in 0..w {
            let x0 = ox + x as f32 / scale;
            let x1 = ox + (x + 1) as f32 / scale;
            let px = box_average(src, sw, sh, x0, y0, x1, y1);
            out[((y * w + x) * 4) as usize..][..4].copy_from_slice(&px);
        }
    }
    Some(out)
}

fn box_average(src: &[u8], sw: u32, sh: u32, x0: f32, y0: f32, x1: f32, y1: f32) -> [u8; 4] {
    let xa = (x0.floor().max(0.0) as u32).min(sw - 1);
    let ya = (y0.floor().max(0.0) as u32).min(sh - 1);
    let xb = ((x1.ceil() as u32).max(xa + 1)).min(sw);
    let yb = ((y1.ceil() as u32).max(ya + 1)).min(sh);

    let mut acc = [0u32; 4];
    let mut n = 0u32;
    for y in ya..yb {
        for x in xa..xb {
            let i = ((y * sw + x) * 4) as usize;
            for c in 0..4 {
                acc[c] += src[i + c] as u32;
            }
            n += 1;
        }
    }
    let mut out = [0u8; 4];
    for c in 0..4 {
        out[c] = ((acc[c] + n / 2) / n) as u8;
    }
    out
}

/// Whether a SNES label is the wide PAL/SFC sticker (277x97) rather than the taller NTSC one
/// (221x99), from the PNG's header. Remembered by the file's size and time, as the studio
/// writes a picked version over the same file.
pub fn is_wide_snes_label(path: &Path) -> Option<bool> {
    use std::collections::HashMap;
    use std::io::Read;
    use std::path::PathBuf;
    use std::sync::{Mutex, OnceLock};
    use std::time::SystemTime;
    type Seen = HashMap<PathBuf, (u64, Option<SystemTime>, Option<bool>)>;
    static SEEN: OnceLock<Mutex<Seen>> = OnceLock::new();
    let meta = std::fs::metadata(path).ok()?;
    let stamp = (meta.len(), meta.modified().ok());
    let seen = SEEN.get_or_init(Default::default);
    if let Some(&(len, time, wide)) = seen.lock().ok()?.get(path) {
        if (len, time) == stamp {
            return wide;
        }
    }
    let mut head = [0u8; 24];
    let wide = std::fs::File::open(path)
        .and_then(|mut f| f.read_exact(&mut head))
        .ok()
        .filter(|_| &head[12..16] == b"IHDR")
        .map(|_| {
            let w = u32::from_be_bytes(head[16..20].try_into().unwrap());
            let h = u32::from_be_bytes(head[20..24].try_into().unwrap()).max(1);
            w as f32 / h as f32 > 2.45
        });
    seen.lock()
        .ok()?
        .insert(path.to_path_buf(), (stamp.0, stamp.1, wide));
    wide
}

fn decode(path: &Path) -> Option<(Vec<u8>, u32, u32)> {
    let bytes = std::fs::read(path).ok()?;
    decode_png_bytes(&bytes)
}

pub(crate) fn decode_png_bytes(bytes: &[u8]) -> Option<(Vec<u8>, u32, u32)> {
    let orientation = exif_chunk(bytes).and_then(exif_orientation).unwrap_or(1);
    let mut dec = png::Decoder::new(bytes);
    dec.set_transformations(png::Transformations::normalize_to_color8());
    dec.set_limits(png::Limits { bytes: 64 << 20 });

    let mut reader = dec.read_info().ok()?;
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    let src = &buf[..info.buffer_size()];
    let n = (info.width * info.height) as usize;

    let mut rgba = vec![255u8; n * 4];
    match info.color_type {
        png::ColorType::Rgba => rgba.copy_from_slice(src),
        png::ColorType::Rgb => {
            for i in 0..n {
                rgba[i * 4..i * 4 + 3].copy_from_slice(&src[i * 3..i * 3 + 3]);
            }
        }
        png::ColorType::Grayscale => {
            for i in 0..n {
                rgba[i * 4..i * 4 + 3].fill(src[i]);
            }
        }
        png::ColorType::GrayscaleAlpha => {
            for i in 0..n {
                rgba[i * 4..i * 4 + 3].fill(src[i * 2]);
                rgba[i * 4 + 3] = src[i * 2 + 1];
            }
        }
        png::ColorType::Indexed => return None,
    }
    Some(orient(rgba, info.width, info.height, orientation))
}

fn exif_chunk(png: &[u8]) -> Option<&[u8]> {
    let mut at = 8;
    loop {
        let len = u32::from_be_bytes(png.get(at..at + 4)?.try_into().ok()?) as usize;
        let kind = png.get(at + 4..at + 8)?;
        match kind {
            b"eXIf" => return png.get(at + 8..at + 8 + len),
            b"IDAT" | b"IEND" => return None,
            _ => at += 12 + len,
        }
    }
}

fn exif_orientation(exif: &[u8]) -> Option<u16> {
    let big = match exif.get(..2)? {
        b"MM" => true,
        b"II" => false,
        _ => return None,
    };
    let u16_at = |i: usize| {
        let b: [u8; 2] = exif.get(i..i + 2)?.try_into().ok()?;
        Some(if big {
            u16::from_be_bytes(b)
        } else {
            u16::from_le_bytes(b)
        })
    };
    let u32_at = |i: usize| {
        let b: [u8; 4] = exif.get(i..i + 4)?.try_into().ok()?;
        Some(if big {
            u32::from_be_bytes(b)
        } else {
            u32::from_le_bytes(b)
        })
    };
    let ifd = u32_at(4)? as usize;
    let count = u16_at(ifd)? as usize;
    (0..count)
        .map(|n| ifd + 2 + n * 12)
        .find(|&e| u16_at(e) == Some(0x0112))
        .and_then(|e| u16_at(e + 8))
}

fn orient(src: Vec<u8>, w: u32, h: u32, orientation: u16) -> (Vec<u8>, u32, u32) {
    if !(2..=8).contains(&orientation) {
        return (src, w, h);
    }
    let (dw, dh) = if orientation >= 5 { (h, w) } else { (w, h) };
    let mut out = vec![0u8; src.len()];
    for y in 0..dh {
        for x in 0..dw {
            let (sx, sy) = match orientation {
                2 => (w - 1 - x, y),
                3 => (w - 1 - x, h - 1 - y),
                4 => (x, h - 1 - y),
                5 => (y, x),
                6 => (y, h - 1 - x),
                7 => (w - 1 - y, h - 1 - x),
                _ => (w - 1 - y, x),
            };
            let s = ((sy * w + sx) * 4) as usize;
            let d = ((y * dw + x) * 4) as usize;
            out[d..d + 4].copy_from_slice(&src[s..s + 4]);
        }
    }
    (out, dw, dh)
}

pub(crate) fn render_svg(svg: &str, w: u32, h: u32) -> Option<Vec<u8>> {
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default()).ok()?;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(w, h)?;
    let size = tree.size();
    let scale =
        resvg::tiny_skia::Transform::from_scale(w as f32 / size.width(), h as f32 / size.height());
    resvg::render(&tree, scale, &mut pixmap.as_mut());
    let mut rgba = pixmap.data().to_vec();
    unpremultiply(&mut rgba);
    Some(rgba)
}

fn unpremultiply(rgba: &mut [u8]) {
    for px in rgba.chunks_exact_mut(4) {
        let a = px[3];
        if a == 0 || a == 255 {
            continue;
        }
        for c in &mut px[..3] {
            *c = ((*c as u32 * 255 + a as u32 / 2) / a as u32).min(255) as u8;
        }
    }
}
