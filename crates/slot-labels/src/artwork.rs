use crate::Error;
use image::codecs::jpeg::JpegEncoder;
use image::{imageops::FilterType, DynamicImage, ImageFormat, ImageReader, Limits, RgbImage};
use slot_store::Platform;
use std::io::Cursor;

fn bad(e: image::ImageError) -> Error {
    Error::Image(e.to_string())
}

fn decode(bytes: &[u8]) -> Result<DynamicImage, Error> {
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| Error::Image(e.to_string()))?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    limits.max_alloc = Some(64 * 1024 * 1024);
    reader.limits(limits);
    reader.decode().map_err(bad)
}

fn png(label: RgbImage) -> Result<Vec<u8>, Error> {
    let mut out = Cursor::new(Vec::new());
    label.write_to(&mut out, ImageFormat::Png).map_err(bad)?;
    Ok(out.into_inner())
}

/// A label from an artwork pack, which holds it at its own platform's size: a Game Boy cart filed
/// on the Game Boy Color shelf is resized to that shelf's label.
pub(crate) fn fit(bytes: &[u8], platform: Platform) -> Result<Vec<u8>, Error> {
    let (lw, lh) = crate::label_size(platform);
    let image = decode(bytes)?;
    if image.width() < 32 || image.height() < 32 {
        return Err(Error::Image("pack label too small".into()));
    }
    if (image.width(), image.height()) == (lw, lh) {
        return png(image.to_rgb8());
    }
    png(image.resize_exact(lw, lh, FilterType::Lanczos3).to_rgb8())
}

/// A straight-on photo of the whole cart, cropped to the label on it, as the device writes it.
thread_local! {
    /// How many times the shelf's size a label is cut at: more than once only for the Manager.
    static TIMES: std::cell::Cell<u32> = const { std::cell::Cell::new(1) };
}

fn cut_size(platform: Platform) -> (u32, u32) {
    let (w, h) = crate::label_size(platform);
    (w * TIMES.get(), h * TIMES.get())
}

/// The label cut `times` as large as the shelf's, when it is the same picture as `kept`, the
/// label the card has: a cart front of another region, or a label of the user's own, is not.
pub(crate) fn prepare_large(bytes: &[u8], platform: Platform, kept: &[u8], times: u32) -> Result<Vec<u8>, Error> {
    let (small, kept) = (decode(&prepare(bytes, platform)?)?.to_rgb8(), decode(kept)?.to_rgb8());
    let off: u64 = small.as_raw().iter().zip(kept.as_raw()).map(|(a, b)| u64::from(a.abs_diff(*b))).sum();
    if small.dimensions() != kept.dimensions() || off > 8 * small.as_raw().len() as u64 {
        return Err(Error::Image("another label".into()));
    }
    TIMES.set(times);
    let large = cart_label(bytes, platform).and_then(png);
    TIMES.set(1);
    large
}

/// The label cut `times` as large as the shelf's, from the original (a disc's print is large already).
pub(crate) fn prepare_times(bytes: &[u8], platform: Platform, times: u32) -> Result<Vec<u8>, Error> {
    if times <= 1 || platform == Platform::Psx {
        return prepare(bytes, platform);
    }
    TIMES.set(times);
    let large = cart_label(bytes, platform).and_then(png);
    TIMES.set(1);
    large
}

pub(crate) fn prepare(bytes: &[u8], platform: Platform) -> Result<Vec<u8>, Error> {
    if platform == Platform::Psx {
        return disc_label(bytes);
    }
    png(cart_label(bytes, platform)?)
}

/// The same label, as the JPEG an artwork pack holds.
pub fn cart_label_jpeg(bytes: &[u8], platform: Platform) -> Result<Vec<u8>, Error> {
    let mut out = Vec::new();
    JpegEncoder::new_with_quality(&mut out, 88)
        .encode_image(&cart_label(bytes, platform)?)
        .map_err(bad)?;
    Ok(out)
}

/// A PlayStation disc's print: LaunchBox's square "Disc" picture, the disc cut out on a clear
/// ground, trimmed to the disc and kept with its transparency (the hole shows through).
fn disc_label(bytes: &[u8]) -> Result<Vec<u8>, Error> {
    let image = decode(bytes)?.to_rgba8();
    let (w, h) = image.dimensions();
    let aspect = w as f32 / h as f32;
    if w < 200 || h < 200 || !(0.9..=1.1).contains(&aspect) {
        return Err(Error::Image(format!("unsupported disc layout {w}x{h}")));
    }
    let (mut l, mut t, mut r, mut b) = (w, h, 0, 0);
    for (x, y, p) in image.enumerate_pixels() {
        if p[3] > 128 {
            l = l.min(x);
            r = r.max(x + 1);
            t = t.min(y);
            b = b.max(y + 1);
        }
    }
    if r <= l || b <= t {
        return Err(Error::Image("empty disc picture".into()));
    }
    // Square on the disc's centre, the disc's longer side.
    let side = (r - l).max(b - t).min(w).min(h);
    let (cx, cy) = ((l + r) / 2, (t + b) / 2);
    let x0 = cx.saturating_sub(side / 2).min(w - side);
    let y0 = cy.saturating_sub(side / 2).min(h - side);
    let (lw, lh) = crate::label_size(Platform::Psx);
    let out = DynamicImage::ImageRgba8(image)
        .crop_imm(x0, y0, side, side)
        .resize_exact(lw, lh, FilterType::Lanczos3)
        .to_rgba8();
    let mut buf = Cursor::new(Vec::new());
    out.write_to(&mut buf, ImageFormat::Png).map_err(bad)?;
    Ok(buf.into_inner())
}

fn cart_label(bytes: &[u8], platform: Platform) -> Result<RgbImage, Error> {
    let image = decode(bytes)?;
    if matches!(platform, Platform::Nes | Platform::Snes) {
        return tv_label(&image, platform);
    }
    if platform == Platform::Md {
        let found = md_sticker(&image)
            .ok_or_else(|| Error::Image("no sticker on this cartridge scan".into()))?;
        return Ok(cut(&image, found, cut_size(platform)));
    }
    if matches!(platform, Platform::Gb | Platform::Gbc) {
        if let Some(found) = find_sticker(&image, &GB_SPEC) {
            return Ok(cut(&image, found, cut_size(platform)));
        }
        if let Some((l, t, r, b)) = game_boy_sticker(&image) {
            // Step just inside the sticker's edge, so no shell rims the label well.
            let (cw, ch) = (r - l, b - t);
            let (ix, iy) = (cw * 12 / 1000 + 1, ch * 12 / 1000 + 1);
            let (lw, lh) = cut_size(platform);
            return Ok(image
                .crop_imm(l + ix, t + iy, cw - 2 * ix, ch - 2 * iy)
                .resize_exact(lw, lh, FilterType::Lanczos3)
                .to_rgb8());
        }
    }
    // Only a straight-on scan of a GBA cart, which is about 1.7 times as wide as it is tall.
    let wide = image.width() as f32 / image.height() as f32;
    if platform == Platform::Gba && (1.5..=1.9).contains(&wide) {
        if let Some(found) = find_sticker(&image, &GBA_SPEC) {
            return Ok(cut(&image, found, cut_size(platform)));
        }
    }
    let (w, h) = (image.width(), image.height());
    let aspect = w as f64 / h as f64;
    // Only a straight-on scan of the whole cart. Reject box art, angled photos, and tiny
    // thumbnails rather than crop arbitrary imagery.
    let (left, top, right, bottom) = match (platform, w, h) {
        (Platform::Gba, 1000, 574) => (137, 130, 865, 497),
        (Platform::Gba, 600, 355) => (82, 82, 520, 305),
        (Platform::Gba, 473, 283) => (69, 68, 402, 246),
        (Platform::Gba, ..) if w >= 390 && (1.65..=1.80).contains(&aspect) => (
            w * 137 / 1000,
            h * 226 / 1000,
            w * 865 / 1000,
            h * 866 / 1000,
        ),
        (Platform::Gb | Platform::Gbc, ..) if w >= 300 && (0.84..=0.93).contains(&aspect) => (
            w * 135 / 1000,
            h * 285 / 1000,
            w * 865 / 1000,
            h * 858 / 1000,
        ),
        _ => {
            return Err(Error::Image(format!(
                "unsupported cartridge layout {w}x{h}"
            )))
        }
    };
    let (lw, lh) = cut_size(platform);
    let cw = right - left;
    let ch = bottom - top;
    // Fit without distortion. Anchor to the top, as in the approved standalone labels.
    let (cw, ch) = if cw * lh > ch * lw {
        (ch * lw / lh, ch)
    } else {
        (cw, cw * lh / lw)
    };
    let left = left + (right - left - cw) / 2;
    let label = image
        .crop_imm(left, top, cw, ch)
        .resize_exact(lw, lh, FilterType::Lanczos3)
        .to_rgb8();
    Ok(label)
}

/// LaunchBox's Mega Drive cart renders come on three stock shells, each at its own size: the
/// American Genesis one (its sticker's top folded over the cart's end), the European one and
/// the Japanese one. The whole sticker, Genesis column and grid strip with it, measured on
/// each: the grid strip is as dark as the shell, so its edge cannot be found.
const MD_SHELLS: [((u32, u32), (u32, u32, u32, u32)); 3] = [
    ((800, 518), (117, 14, 688, 460)),
    ((992, 643), (135, 0, 858, 582)),
    ((800, 507), (106, 2, 699, 444)),
];

/// The sticker on a Mega Drive cart render: a stock shell at its own size, else the shell of
/// that shape whose sticker edges stand out from the plastic beside them.
fn md_sticker(image: &DynamicImage) -> Option<(u32, u32, u32, u32)> {
    let (w, h) = (image.width(), image.height());
    if let Some((_, found)) = MD_SHELLS.iter().find(|(size, _)| *size == (w, h)) {
        return Some(*found);
    }
    let rgb = image.to_rgb8();
    // How far the sticker's side edges stand out, on average, over the rows its art fills.
    let edges = |(l, _, r, _): (u32, u32, u32, u32)| {
        let rows = h * 2 / 10..h * 6 / 10;
        let mut sum = 0u32;
        for y in rows.clone() {
            for (out, inside) in [(l.saturating_sub(3), l + 2), (r + 2, r.saturating_sub(3))] {
                let (a, b) = (rgb.get_pixel(out.min(w - 1), y), rgb.get_pixel(inside.min(w - 1), y));
                sum += (0..3).map(|c| a[c].abs_diff(b[c]) as u32).max().unwrap_or(0);
            }
        }
        sum / (rows.len() as u32 * 2).max(1)
    };
    MD_SHELLS
        .iter()
        .filter(|((sw, sh), _)| {
            let shape = (w as f32 / h as f32) / (*sw as f32 / *sh as f32);
            (0.98..=1.02).contains(&shape)
        })
        .map(|((sw, sh), (l, t, r, b))| {
            let x = |v: u32| v * w / sw;
            let y = |v: u32| v * h / sh;
            (x(*l), y(*t), x(*r), y(*b))
        })
        .map(|found| (edges(found), found))
        .filter(|(edge, _)| *edge >= 40)
        .max_by_key(|(edge, _)| *edge)
        .map(|(_, found)| found)
}

/// Where to look for a cart's sticker in a scan, as fractions of the cart: the rims beside the
/// sticker that show the shell's own plastic, the band of rows the sticker surely crosses, the
/// rows it may span, and the shapes a sticker of this cart takes.
struct Spec {
    rims: &'static [(f32, f32)],
    rim_rows: (f32, f32),
    /// More bare plastic, under the sticker: columns, then rows. A cart's top and its rims can
    /// be moulded or lit apart.
    below: &'static [((f32, f32), (f32, f32))],
    band: (f32, f32),
    rows: (f32, f32),
    aspect: (f32, f32),
    /// The sticker sits centred between the rims: a pale part of it lost against the plastic
    /// is found again by mirroring the other edge.
    centred: bool,
    /// The sticker's usual width, as a fraction of the cart, for when both its edges are lost
    /// to pale strips that match the plastic; 0 when stickers vary too much to guess.
    width: f32,
    /// The sticker's own width to height, for when its dark top runs on into a dark shell's
    /// moulding: the bottom edge is kept and the top set from the width. 0 for none.
    ratio: f32,
}

const SNES_SPEC: Spec = Spec {
    rims: &[(0.03, 0.10), (0.90, 0.97)],
    rim_rows: (0.10, 0.45),
    below: &[((0.40, 0.60), (0.52, 0.58))],
    band: (0.10, 0.40),
    rows: (0.0, 0.60),
    aspect: (1.8, 3.2),
    centred: true,
    width: 0.0,
    ratio: 0.0,
};

// The NES cart's left is its grip; only its right rim is bare plastic. A Famicom cart, or a
// sticker that is not one, does not fit the aspect.
const NES_SPEC: Spec = Spec {
    rims: &[(0.90, 0.97)],
    rim_rows: (0.10, 0.60),
    below: &[],
    band: (0.15, 0.60),
    rows: (0.0, 0.80),
    aspect: (0.5, 0.75),
    centred: false,
    width: 0.0,
    ratio: 0.0,
};

const GB_SPEC: Spec = Spec {
    rims: &[(0.02, 0.08), (0.92, 0.98)],
    rim_rows: (0.45, 0.75),
    below: &[((0.30, 0.70), (0.93, 0.97)), ((0.30, 0.70), (0.12, 0.24))],
    band: (0.45, 0.80),
    rows: (0.20, 0.97),
    aspect: (0.95, 1.3),
    centred: true,
    width: 0.73,
    ratio: 0.0,
};

const GBA_SPEC: Spec = Spec {
    rims: &[(0.02, 0.08), (0.92, 0.98)],
    rim_rows: (0.35, 0.75),
    below: &[],
    band: (0.35, 0.75),
    rows: (0.10, 0.95),
    aspect: (1.6, 2.4),
    centred: true,
    width: 0.0,
    ratio: 1.92,
};

/// A cart's sticker, found rather than measured, as every console's scans come in their own
/// size and framing: the shell's plastic is sampled on the rims beside the sticker, and the
/// sticker is the block of columns, then rows, that is not that plastic. Gaps narrower than a
/// few hundredths of the cart (a pale strip of the sticker) are bridged.
fn find_sticker(image: &DynamicImage, spec: &Spec) -> Option<(u32, u32, u32, u32)> {
    let rgba = image.to_rgba8();
    let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0, 0);
    for (x, y, px) in rgba.enumerate_pixels() {
        if px[3] > 128 {
            (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1));
        }
    }
    if x1 < x0 + 200 || y1 < y0 + 120 {
        return None;
    }
    let (w, h) = (x1 - x0, y1 - y0);
    let at_x = |f: f32| x0 + (w as f32 * f) as u32;
    let at_y = |f: f32| y0 + (h as f32 * f) as u32;
    let median = |areas: &[((u32, u32), (u32, u32))]| {
        let mut sample: [Vec<u8>; 3] = Default::default();
        for &((xa, xb), (ya, yb)) in areas {
            for y in ya..yb {
                for x in xa..xb {
                    for (c, v) in sample.iter_mut().zip(rgba.get_pixel(x, y).0) {
                        c.push(v);
                    }
                }
            }
        }
        (!sample[0].is_empty()).then(|| {
            sample.map(|mut c| {
                c.sort_unstable();
                c[c.len() / 2] as i32
            })
        })
    };
    let rim_rows = (at_y(spec.rim_rows.0), at_y(spec.rim_rows.1));
    let rims: Vec<_> = spec
        .rims
        .iter()
        .map(|&(a, b)| ((at_x(a), at_x(b)), rim_rows))
        .collect();
    let mut shells = vec![median(&rims)?];
    for &((xa, xb), (ya, yb)) in spec.below {
        shells.extend(median(&[((at_x(xa), at_x(xb)), (at_y(ya), at_y(yb)))]));
    }
    let sticker = |x: u32, y: u32| {
        let px = rgba.get_pixel(x, y);
        px[3] > 128
            && shells
                .iter()
                .all(|shell| (0..3).any(|c| (px[c] as i32 - shell[c]).abs() > 30))
    };
    let (band_top, band_bottom) = (at_y(spec.band.0), at_y(spec.band.1));
    let cols: Vec<f32> = (x0..x1)
        .map(|x| {
            (band_top..band_bottom).filter(|&y| sticker(x, y)).count() as f32
                / (band_bottom - band_top).max(1) as f32
        })
        .collect();
    // A recess's shadow is a narrow run of its own, too narrow to count.
    let (l, r) = bridged_run(&cols, 0.3, w * 3 / 100, w * 4 / 100);
    let (mut l, mut r) = (x0 + l, x0 + r);
    if spec.centred && (r - l) * 10 < w * 7 {
        // One edge was lost to a pale stretch of the sticker: the other one, mirrored.
        let (from_left, from_right) = (l - x0, x1 - r);
        let edge = from_left.min(from_right);
        (l, r) = (x0 + edge, x1 - edge);
    }
    let off = ((r - l) as f32 / w as f32 - spec.width).abs();
    if spec.width > 0.0 && off > spec.width * 0.06 {
        // Both edges lost to strips that match the plastic, or the plastic is as dark as the
        // sticker: a sticker of the usual width, centred, as the cart's recess is.
        let edge = (w as f32 * (1.0 - spec.width) / 2.0) as u32;
        (l, r) = (x0 + edge, x1 - edge);
    }
    let (top, bottom) = (at_y(spec.rows.0), at_y(spec.rows.1));
    let rows: Vec<f32> = (top..bottom)
        .map(|y| (l..r).filter(|&x| sticker(x, y)).count() as f32 / (r - l).max(1) as f32)
        .collect();
    let (t, b) = bridged_run(&rows, 0.5, h * 3 / 100, h * 3 / 100);
    let (t, b) = (top + t, top + b);
    let (t, b) = if spec.width > 0.0 {
        // Clear plastic shows the board behind it, so the rows found are rough. A Game Boy
        // sticker has a plain strip down each side: where a strip ends, the sticker does.
        let cw = r - l;
        let strips = [
            (l + cw * 2 / 100, l + cw * 8 / 100),
            (r - cw * 8 / 100, r - cw * 2 / 100),
        ];
        // A strip that ran on into plastic of its own grey is not one that ended.
        let shape =
            |(t, b): (u32, u32)| (1.08..=1.21).contains(&(cw as f32 / (b - t).max(1) as f32));
        let found: Vec<(u32, u32)> = strips
            .iter()
            .filter_map(|&(xa, xb)| {
                let mid = (t + b) / 2;
                let strip = median(&[((xa, xb), (mid - (b - t) / 4, mid + (b - t) / 4))])?;
                let rows: Vec<f32> = (y0..y1)
                    .map(|y| {
                        (xa..xb)
                            .filter(|&x| {
                                let px = rgba.get_pixel(x, y);
                                (0..3).all(|c| (px[c] as i32 - strip[c]).abs() <= 30)
                            })
                            .count() as f32
                            / (xb - xa).max(1) as f32
                    })
                    .collect();
                let (st, sb) = bridged_run(&rows, 0.5, h * 6 / 100, h * 3 / 100);
                Some((y0 + st, y0 + sb)).filter(|&found| shape(found))
            })
            // A strip as grey as the shell runs on into it, and ends where the recess does:
            // far from the rows the sticker's art spans, it is not the sticker's edge.
            .filter(|&(ft, fb)| ft.abs_diff(t) + fb.abs_diff(b) <= h / 8)
            .collect();
        match found[..] {
            [(ta, ba), (tb, bb)] if ta.abs_diff(tb) + ba.abs_diff(bb) <= h / 50 => {
                ((ta + tb) / 2, (ba + bb) / 2)
            }
            [one] => one,
            [a, b2] => {
                let off = |(ft, fb): (u32, u32)| ft.abs_diff(t) + fb.abs_diff(b);
                if off(a) <= off(b2) {
                    a
                } else {
                    b2
                }
            }
            _ => (t, b),
        }
    } else if spec.ratio > 0.0 && ((r - l) as f32) < (b - t) as f32 * spec.ratio * 0.94 {
        // Too tall for a sticker: its top ran on into the shell's moulding (a dark label on
        // a dark cart, Batman: Rise of Sin Tzu). The bottom edge is plain plastic, so it holds.
        (b.saturating_sub(((r - l) as f32 / spec.ratio) as u32).max(t), b)
    } else {
        (t, b)
    };
    // A whole GBA cart on its own (no backdrop): its sticker sits in the same place on every
    // one. An edge found far from there ran into a clear or dark shell (Pokémon Ruby).
    let whole_cart = (1.62..=1.80).contains(&(w as f32 / h.max(1) as f32));
    let (l, t, r, b) = if spec.ratio > 0.0 && whole_cart {
        let (fw, fh) = (w as f32, h as f32);
        let near = |found: u32, at: f32, span: f32| {
            if (found as f32 - at).abs() <= span * 0.04 {
                found
            } else {
                at.round() as u32
            }
        };
        (
            near(l, x0 as f32 + fw * 0.14, fw),
            near(t, y0 as f32 + fh * 0.232, fh),
            near(r, x1 as f32 - fw * 0.14, fw),
            near(b, y0 as f32 + fh * 0.866, fh),
        )
    } else {
        (l, t, r, b)
    };
    let (cw, ch) = (r - l, b - t);
    if cw < 60 || ch < 40 {
        return None;
    }
    let aspect = cw as f32 / ch as f32;
    (spec.aspect.0..=spec.aspect.1)
        .contains(&aspect)
        .then_some((l, t, r, b))
}

/// The sticker cut out, just inside its edge so no shell or outline rims the label well.
fn cut(image: &DynamicImage, (l, t, r, b): (u32, u32, u32, u32), size: (u32, u32)) -> RgbImage {
    let (cw, ch) = (r - l, b - t);
    let (ix, iy) = (cw * 15 / 1000 + 1, ch * 15 / 1000 + 1);
    image
        .crop_imm(l + ix, t + iy, cw - 2 * ix, ch - 2 * iy)
        .resize_exact(size.0, size.1, FilterType::Lanczos3)
        .to_rgb8()
}

fn tv_label(image: &DynamicImage, platform: Platform) -> Result<RgbImage, Error> {
    let spec = if platform == Platform::Nes {
        &NES_SPEC
    } else {
        &SNES_SPEC
    };
    let found = snes_render(image, platform)
        .or_else(|| find_sticker(image, spec))
        .ok_or_else(|| Error::Image("no sticker on this cartridge scan".into()))?;
    let (l, t, r, b) = found;
    // The SNES sticker keeps its own shape: a wide PAL/SFC one or a taller NTSC one. The shelf
    // fits it to whichever mould the cart takes.
    let size = match platform {
        Platform::Snes if (r - l) as f32 / (b - t) as f32 > 2.65 => (277 * TIMES.get(), 97 * TIMES.get()),
        _ => cut_size(platform),
    };
    Ok(cut(image, found, size))
}

/// LaunchBox's SNES cart renders come on two stock shells, always framed alike: the European
/// and Japanese one at 811x560, the American one at 811x518. Their sticker is where the
/// recess is, measured, rather than found: a black cart under a dark sticker (Killer Instinct)
/// shows no edge to find, and a sticker's grey margin (Tiny Toon's PAL one) melts into a grey
/// shell, which cut it narrower and sent its label to the American cart.
fn snes_render(image: &DynamicImage, platform: Platform) -> Option<(u32, u32, u32, u32)> {
    if platform != Platform::Snes {
        return None;
    }
    match (image.width(), image.height()) {
        (811, 560) => Some((83, 34, 723, 260)),
        (811, 518) => Some((158, 9, 654, 230)),
        _ => None,
    }
}

/// A Game Boy pak photo's sticker, found rather than measured: carts are shot with different
/// margins, and a Color pak's sticker sits lower than a Game Boy one's. The shell's plastic is
/// sampled on the rims either side of the sticker; the sticker is the block of columns, then
/// rows, that is not that plastic. Even a grey sticker edge on a grey pak differs enough.
fn game_boy_sticker(image: &DynamicImage) -> Option<(u32, u32, u32, u32)> {
    let rgba = image.to_rgba8();
    let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0, 0);
    for (x, y, px) in rgba.enumerate_pixels() {
        if px[3] > 128 {
            (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1));
        }
    }
    if x1 < x0 + 200 || y1 < y0 + 200 {
        return None;
    }
    let (w, h) = (x1 - x0, y1 - y0);
    let mut sample: [Vec<u8>; 3] = Default::default();
    for y in y0 + h * 45 / 100..y0 + h * 75 / 100 {
        for x in (x0 + w * 3 / 100..x0 + w * 9 / 100).chain(x0 + w * 91 / 100..x0 + w * 97 / 100) {
            for (c, v) in sample.iter_mut().zip(rgba.get_pixel(x, y).0) {
                c.push(v);
            }
        }
    }
    let shell = sample.map(|mut c| {
        c.sort_unstable();
        c[c.len() / 2] as i32
    });
    let sticker = |x: u32, y: u32| {
        let px = rgba.get_pixel(x, y);
        px[3] > 128 && (0..3).any(|c| (px[c] as i32 - shell[c]).abs() > 22)
    };
    let (band_top, band_bottom) = (y0 + h * 40 / 100, y0 + h * 80 / 100);
    let cols: Vec<f32> = (x0..x1)
        .map(|x| {
            (band_top..band_bottom).filter(|&y| sticker(x, y)).count() as f32
                / (band_bottom - band_top) as f32
        })
        .collect();
    let (l, r) = longest_run(&cols, 0.6);
    let (l, r) = (x0 + l, x0 + r);
    let (top, bottom) = (y0 + h * 20 / 100, y0 + h * 95 / 100);
    let rows: Vec<f32> = (top..bottom)
        .map(|y| (l..r).filter(|&x| sticker(x, y)).count() as f32 / (r - l).max(1) as f32)
        .collect();
    let (t, b) = longest_run(&rows, 0.6);
    let (t, b) = (top + t, top + b);
    let (cw, ch) = (r - l, b - t);
    // Anything but a sticker-shaped block across most of the pak is left to the fixed crop.
    let fits = cw * 100 >= w * 60 && (1.0..=1.3).contains(&(cw as f32 / ch.max(1) as f32));
    fits.then_some((l, t, r, b))
}

/// The longest run over the threshold, gaps up to `gap` long bridged; runs shorter than
/// `least` are specks and left out.
fn bridged_run(fill: &[f32], threshold: f32, gap: u32, least: u32) -> (u32, u32) {
    let (gap, least) = (gap as usize, least as usize);
    let mut runs: Vec<(usize, usize)> = Vec::new();
    let mut start = None;
    for (i, &v) in fill.iter().chain([&0.0]).enumerate() {
        match (v > threshold, start) {
            (true, None) => start = Some(i),
            (false, Some(s)) => {
                if i - s >= least.max(1) {
                    match runs.last_mut() {
                        Some(last) if s - last.1 <= gap => last.1 = i,
                        _ => runs.push((s, i)),
                    }
                }
                start = None;
            }
            _ => {}
        }
    }
    runs.into_iter()
        .max_by_key(|(s, e)| e - s)
        .map_or((0, 0), |(s, e)| (s as u32, e as u32))
}

fn longest_run(fill: &[f32], threshold: f32) -> (u32, u32) {
    let (mut best, mut start) = ((0, 0), None);
    for (i, &v) in fill.iter().chain([&0.0]).enumerate() {
        match (v > threshold, start) {
            (true, None) => start = Some(i),
            (false, Some(s)) => {
                if i - s > best.1 - best.0 {
                    best = (s, i);
                }
                start = None;
            }
            _ => {}
        }
    }
    (best.0 as u32, best.1 as u32)
}

/// Manual art is larger than a cart photo: a 4K fanart, a 5000 px wide logo.
fn decode_big(bytes: &[u8]) -> Result<DynamicImage, Error> {
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| Error::Image(e.to_string()))?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(160 * 1024 * 1024);
    reader.limits(limits);
    reader.decode().map_err(bad)
}

/// The colour a manual is printed in: the box's main colour, its most common lively one,
/// else white paper.
fn manual_colour(boxart: Option<&[u8]>, logo: Option<&[u8]>) -> [u8; 3] {
    let Some(img) = boxart.and_then(|b| decode_big(b).ok()) else {
        return PAPER;
    };
    // The art right of where a handheld box has its band.
    let skip = img.width() / 5;
    let art = img.crop_imm(skip, 0, img.width() - skip, img.height());
    let inks: Vec<[u8; 3]> = logo
        .and_then(|l| decode_big(l).ok())
        .map(|l| colours(&l, 0.0, 2).into_iter().map(|(c, _)| c).collect())
        .unwrap_or_default();
    // The box's lively colours, most first; the first that stands apart from the logo's.
    for (c, share) in colours(&art, 0.35, 6) {
        if share < 0.03 {
            break;
        }
        let apart = inks.iter().all(|i| (0..3).map(|k| (c[k] as f32 - i[k] as f32).powi(2)).sum::<f32>().sqrt() > 110.0);
        if apart {
            return c;
        }
    }
    PAPER
}

const PAPER: [u8; 3] = [240, 238, 232];

/// An image's commonest colours, each with its share of the (opaque) picture: lively ones
/// only when `lively` is above 0.
fn colours(img: &DynamicImage, lively: f32, most: usize) -> Vec<([u8; 3], f32)> {
    let small = img.resize_exact(64, 64, FilterType::Triangle).to_rgba8();
    let mut bins: std::collections::HashMap<(u8, u8, u8), (u32, [u32; 3])> = Default::default();
    let mut all = 0u32;
    for p in small.pixels() {
        let [r, g, b, a] = p.0;
        if a < 128 {
            continue;
        }
        all += 1;
        let (mx, mn) = (r.max(g).max(b) as f32, r.min(g).min(b) as f32);
        let (v, sat) = (mx / 255.0, if mx > 0.0 { (mx - mn) / mx } else { 0.0 });
        if lively > 0.0 && (sat < lively || !(0.25..=0.97).contains(&v)) {
            continue;
        }
        let e = bins.entry((r >> 5, g >> 5, b >> 5)).or_insert((0, [0; 3]));
        e.0 += 1;
        e.1[0] += r as u32;
        e.1[1] += g as u32;
        e.1[2] += b as u32;
    }
    let mut v: Vec<_> = bins.into_values().collect();
    v.sort_by_key(|(n, _)| std::cmp::Reverse(*n));
    v.into_iter()
        .take(most)
        .map(|(n, s)| ([(s[0] / n) as u8, (s[1] / n) as u8, (s[2] / n) as u8], n as f32 / all.max(1) as f32))
        .collect()
}

#[allow(dead_code)]
fn main_colour(img: &DynamicImage) -> [u8; 3] {
    colours(img, 0.4, 1).first().filter(|(_, s)| *s >= 1.0 / 12.0).map_or(PAPER, |(c, _)| *c)
}

/// A game's manual cover (Roy 19-nov), like the real Game Boy manuals: the console's band
/// at the spine with a coloured corner at its foot, the rest printed flat in the box's colour,
/// the clear logo on it and INSTRUCTION MANUAL under it. The spine's two corners are round.
pub(crate) fn manual(
    logo: Option<&[u8]>,
    boxart: Option<&[u8]>,
    band: Option<&[u8]>,
    text: &[u8],
    (w, h): (u32, u32),
    corner: [u8; 3],
    leg: f32,
    mono: bool,
) -> Result<Vec<u8>, Error> {
    use image::{Rgba, RgbaImage};
    let ground = if mono { manual_mono(logo) } else { manual_colour(boxart, logo) };
    let mut cover = RgbaImage::from_pixel(w, h, Rgba([ground[0], ground[1], ground[2], 255]));
    let bw = match band {
        Some(b) => band_on(&mut cover, b)?,
        None => 0,
    };
    let aw = w.saturating_sub(bw).max(1);
    let light = ground.iter().map(|&c| c as u32).sum::<u32>() > 3 * 110;
    if let Some(bytes) = logo {
        let art = decode_big(bytes)?.to_rgba8();
        let (mut l, mut t, mut r, mut b) = (art.width(), art.height(), 0, 0);
        for (x, y, p) in art.enumerate_pixels() {
            if p[3] > 8 {
                (l, t, r, b) = (l.min(x), t.min(y), r.max(x + 1), b.max(y + 1));
            }
        }
        if r > l && b > t {
            let art = image::imageops::crop_imm(&art, l, t, r - l, b - t).to_image();
            let (mw, mh) = (aw as f32 * 0.72, h as f32 * 0.42);
            let k = (mw / art.width() as f32).min(mh / art.height() as f32);
            let (lw, lh) = (((art.width() as f32 * k).round() as u32).max(1), ((art.height() as f32 * k).round() as u32).max(1));
            let art = image::imageops::resize(&art, lw, lh, FilterType::Lanczos3);
            let x = bw as i64 + (aw as i64 - lw as i64) / 2;
            let y = (h as f32 * 0.40 - lh as f32 / 2.0).round() as i64;
            image::imageops::overlay(&mut cover, &art, x, y);
        }
    }
    print_text(&mut cover, text, bw, aw, light, 0.80)?;
    if band.is_some() {
        corner_on(&mut cover, corner, leg);
    }
    finish(cover)
}

/// INSTRUCTION MANUAL under the art, in black on a light colour, else white.
fn print_text(cover: &mut image::RgbaImage, text: &[u8], bw: u32, aw: u32, light: bool, at: f32) -> Result<(), Error> {
    use image::Rgba;
    let h = cover.height();
    let text = image::load_from_memory(text).map_err(bad)?.to_rgba8();
    let tw = (aw as f32 * 0.56).round() as u32;
    let th = ((text.height() as f32 * tw as f32 / text.width() as f32).round() as u32).max(1);
    let mut text = image::imageops::resize(&text, tw, th, FilterType::Lanczos3);
    let ink = if light { [24, 24, 26] } else { [250, 250, 248] };
    for p in text.pixels_mut() {
        *p = Rgba([ink[0], ink[1], ink[2], p[3]]);
    }
    let tx = bw as i64 + (aw as i64 - tw as i64) / 2;
    let ty = (h as f32 * at - th as f32 / 2.0).round() as i64;
    image::imageops::overlay(cover, &text, tx, ty);
    Ok(())
}

/// The spine's two corners, round; the cover as PNG.
fn finish(mut cover: image::RgbaImage) -> Result<Vec<u8>, Error> {
    let (w, h) = cover.dimensions();
    let round = 3.0f32;
    for y in 0..h {
        for x in 0..(round as u32).min(w) {
            let cy = if (y as f32) < round { round - y as f32 - 0.5 } else if (y as f32) >= h as f32 - round { y as f32 + 0.5 - (h as f32 - round) } else { continue };
            let cx = round - x as f32 - 0.5;
            let d = (cx * cx + cy * cy).sqrt();
            let a = (round - d + 0.5).clamp(0.0, 1.0);
            let p = cover.get_pixel_mut(x, y);
            p[3] = (p[3] as f32 * a) as u8;
        }
    }
    let mut out = Cursor::new(Vec::new());
    cover.write_to(&mut out, ImageFormat::Png).map_err(bad)?;
    Ok(out.into_inner())
}

/// The SNES manual (Roy 19-nov): the game's cart label scaled across the cover from edge to
/// edge on black, INSTRUCTION MANUAL under it.
pub(crate) fn manual_label(scan: &[u8], text: &[u8], (w, h): (u32, u32), platform: Platform) -> Result<Vec<u8>, Error> {
    use image::{Rgba, RgbaImage};
    let image = decode(scan)?;
    let spec = if platform == Platform::Nes { &NES_SPEC } else { &SNES_SPEC };
    let found = snes_render(&image, platform)
        .or_else(|| find_sticker(&image, spec))
        .ok_or_else(|| Error::Image("no sticker on this cartridge scan".into()))?;
    let (l, t, r, b) = found;
    let lw = w;
    let lh = (lw as f32 * (b - t) as f32 / (r - l) as f32).round() as u32;
    let lh = lh.min((h as f32 * 0.62) as u32).max(1);
    let label = DynamicImage::ImageRgb8(cut(&image, found, (lw, lh)));
    // On the label's own deep black (Roy 19-nov), so label and paper are one print.
    let ground = {
        let (mut sum, mut n) = ([0u64; 3], 0u64);
        for p in label.to_rgb8().pixels() {
            if p.0.iter().all(|&c| c < 40) {
                for c in 0..3 {
                    sum[c] += p[c] as u64;
                }
                n += 1;
            }
        }
        match n {
            0 => [8, 8, 10],
            n => [(sum[0] / n) as u8, (sum[1] / n) as u8, (sum[2] / n) as u8],
        }
    };
    let mut cover = RgbaImage::from_pixel(w, h, Rgba([ground[0], ground[1], ground[2], 255]));
    let x = (w as i64 - lw as i64) / 2;
    let y = (h as f32 * 0.42 - lh as f32 / 2.0).round() as i64;
    image::imageops::overlay(&mut cover, &label.to_rgba8(), x, y);
    let light = ground.iter().map(|&c| c as u32).sum::<u32>() > 3 * 110;
    print_text(&mut cover, text, 0, w, light, 0.84)?;
    finish(cover)
}

/// How unlike the label cut from `scan` is to the label a cart wears: lower is closer.
pub(crate) fn unlike(scan: &[u8], chosen: &[u8], platform: Platform) -> Option<u64> {
    let a = DynamicImage::ImageRgb8(cart_label(scan, platform).ok()?);
    let b = image::load_from_memory(chosen).ok()?;
    let (a, b) = (a.resize_exact(32, 16, FilterType::Triangle).to_rgb8(), b.resize_exact(32, 16, FilterType::Triangle).to_rgb8());
    Some(a.pixels().zip(b.pixels()).map(|(p, q)| (0..3).map(|c| (p[c] as i64 - q[c] as i64).unsigned_abs()).sum::<u64>()).sum())
}

/// A label's main colour; one without a lively colour takes the colour round its edge.
#[allow(dead_code)]
fn main_colour_or_edge(label: &DynamicImage) -> [u8; 3] {
    let c = main_colour(label);
    if c != PAPER {
        return c;
    }
    let rgb = label.to_rgb8();
    let (w, h) = rgb.dimensions();
    let mut sum = [0u64; 3];
    let mut n = 0u64;
    for (x, y, p) in rgb.enumerate_pixels() {
        if x < 3 || y < 3 || x + 3 >= w || y + 3 >= h {
            for c in 0..3 {
                sum[c] += p[c] as u64;
            }
            n += 1;
        }
    }
    let n = n.max(1);
    [(sum[0] / n) as u8, (sum[1] / n) as u8, (sum[2] / n) as u8]
}

/// A soft edge along each row only, so a shadow cast straight right stays straight.
fn blur_rows(img: &image::RgbaImage, r: i32) -> image::RgbaImage {
    let (w, h) = img.dimensions();
    let mut out = img.clone();
    for y in 0..h {
        for x in 0..w as i32 {
            let (mut a, mut n) = (0u32, 0u32);
            for dx in -r..=r {
                let xx = x + dx;
                if xx >= 0 && xx < w as i32 {
                    a += img.get_pixel(xx as u32, y)[3] as u32;
                    n += 1;
                }
            }
            out.get_pixel_mut(x as u32, y)[3] = (a / n.max(1)) as u8;
        }
    }
    out
}


/// A manual's page scan: JPEG, or JPEG 2000 (as many of the Advance's manuals are kept).
fn decode_scan(scan: &[u8], (w, h): (u32, u32)) -> Result<image::RgbaImage, Error> {
    if !(scan.starts_with(b"\x00\x00\x00\x0C\x6A\x50\x20\x20") || scan.starts_with(b"\xFF\x4F\xFF\x51")) {
        return Ok(decode_big(scan)?.to_rgba8());
    }
    use hayro_jpeg2000::{ColorSpace, DecodeSettings, DecoderContext, Image};
    let bad = |e: hayro_jpeg2000::DecodeError| Error::Image(format!("jpeg 2000: {e:?}"));
    let settings = DecodeSettings { target_resolution: Some((w * 2, h * 2)), ..DecodeSettings::default() };
    let img = Image::new(scan, &settings).map_err(bad)?;
    let mut ctx = DecoderContext::default();
    let decoded = img.decode(&mut ctx).map_err(bad)?;
    let data = decoded.data_u8();
    let n = decoded.components().len();
    let px = data.len() / n.max(1);
    // The decoder may hand back a smaller level of the picture: its size follows from the data.
    let scale = ((px as f64) / (img.width() as f64 * img.height() as f64)).sqrt();
    let (iw, ih) = (((img.width() as f64 * scale).round() as u32).max(1), ((img.height() as f64 * scale).round() as u32).max(1));
    if (iw * ih) as usize != px {
        return Err(Error::Image("jpeg 2000: odd size".into()));
    }
    let grey = matches!(img.color_space(), ColorSpace::Gray);
    let mut out = image::RgbaImage::new(iw, ih);
    for (i, p) in out.pixels_mut().enumerate() {
        let c = &data[i * n..i * n + n];
        *p = if grey || n < 3 { image::Rgba([c[0], c[0], c[0], 255]) } else { image::Rgba([c[0], c[1], c[2], 255]) };
    }
    Ok(out)
}

/// One page of the real manual, shrunk to sit inside `fit` (Roy 19-nov: the game manual's
/// Instructions), kept as a PNG on the card.
/// `half`: of a spread, the right (true) or left (false) page.
pub(crate) fn manual_page(scan: &[u8], (w, h): (u32, u32), half: Option<bool>, platform: Platform) -> Result<Vec<u8>, Error> {
    // Only a spread's scan has the scanner's edge round it; a single page is taken as it is
    // (trimming white-margined pages squeezed them, Roy 21-nov).
    let mut art = decode_scan(scan, (w, h))?;
    // The handhelds' spreads: trimmed gently whole, then split (as before the NES's way came,
    // Roy 22-nov: Power Rangers' pages were cut badly again).
    // The Mega Drive's spreads are split as the NES's are, with no trimming before.
    let nes = matches!(platform, Platform::Nes | Platform::Md);
    if half.is_some() && !nes {
        art = trim_scan(&art, false);
    }
    if let Some(right) = half {
        // The spine is the middle of the scan: split there first, and only then take off the
        // scanner's dark edge. (Trimming the white margins first moved the middle and cut
        // into the print, Roy 22-nov.)
        let side = art.width() / 2;
        let from = if right { art.width() - side } else { 0 };
        art = image::imageops::crop_imm(&art, from, 0, side, art.height()).to_image();
        // (The Mega Drive's scans have no dark edge: trimming ate into Sonic 2's dark cover.)
        if platform == Platform::Nes {
            art = trim_dark(&art);
        }
    }
    // The page fills the manual's paper exactly: a scan is near its shape, and a touch of
    // stretch is the price of one piece with the manual (Roy 19-nov).
    let page = image::imageops::resize(&art, w, h, image::imageops::FilterType::Lanczos3);
    let mut out = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(page)
        .write_to(&mut out, image::ImageFormat::Png)
        .map_err(|e| Error::Image(e.to_string()))?;
    Ok(out.into_inner())
}

/// The real manual's scanned cover on the game manual (Roy 19-nov). A landscape cover fills
/// it, trimmed a little where the shapes differ; an upright one (the SNES's) stands in the
/// middle on its own edge colour.
pub(crate) fn manual_scan(scan: &[u8], (w, h): (u32, u32), platform: Platform) -> Result<Vec<u8>, Error> {
    use image::{Rgba, RgbaImage};
    let mut art = {
        let mut a = decode_scan(scan, (w, h))?;
        if platform == Platform::Psx {
            greatest_hits_black(&mut a);
        }
        // The PlayStation's logo strip sits close to the scan's edge: trimmed gently (Roy 7-dec).
        trim_scan(&a, platform != Platform::Psx)
    };
    // Some manuals open with the whole jacket scanned flat, back and front side by side
    // (Roy 19-nov): the front is the right half. A SNES cover stands upright, so any wide first
    // page of one is such a jacket; the handheld covers are landscape themselves.
    let jacket = if platform == Platform::Snes { 1.0 } else { 2.0 };
    if art.width() as f32 / art.height() as f32 > jacket {
        let half = art.width() / 2;
        art = image::imageops::crop_imm(&art, art.width() - half, 0, half, art.height()).to_image();
    }
    // The scanner's edge: a thin dark or white line around most scans.
    let (tx, ty) = if platform == Platform::Psx { (0, 0) } else { (art.width() / 100, art.height() / 100) };
    let art = image::imageops::crop_imm(&art, tx, ty, art.width() - 2 * tx, art.height() - 2 * ty).to_image();
    let (aw, ah) = (art.width() as f32, art.height() as f32);
    // Every cover ends up the manual's size, with band, text and corner in the same place.
    // The scans run from 1.33 to 1.35 wide, our page is 1.43: those are stretched that little.
    // Squarer ones (some are 1:1) keep their shape at full height and the paper goes on to the
    // right in the cover's own colour, row by row.
    if aw / ah >= 1.25 {
        let cover = image::imageops::resize(&art, w, h, FilterType::Lanczos3);
        return finish(cover);
    }
    if aw / ah >= 0.9 {
        let sw = ((aw * h as f32 / ah).round() as u32).clamp(1, w);
        let art = image::imageops::resize(&art, sw, h, FilterType::Lanczos3);
        let mut cover = RgbaImage::new(w, h);
        // The colour just inside the right edge, softened up and down.
        let mut edge: Vec<[f32; 3]> = (0..h)
            .map(|y| {
                let mut c = [0f32; 3];
                for x in sw.saturating_sub(8)..sw.saturating_sub(2) {
                    let p = art.get_pixel(x, y);
                    for k in 0..3 {
                        c[k] += p[k] as f32 / 6.0;
                    }
                }
                c
            })
            .collect();
        let src = edge.clone();
        for y in 0..h as i32 {
            let mut c = [0f32; 3];
            let mut n = 0.0;
            for d in -14..=14 {
                let yy = (y + d).clamp(0, h as i32 - 1) as usize;
                for k in 0..3 {
                    c[k] += src[yy][k];
                }
                n += 1.0;
            }
            edge[y as usize] = c.map(|v| v / n);
        }
        for y in 0..h {
            for x in sw..w {
                let c = edge[y as usize];
                cover.put_pixel(x, y, Rgba([c[0] as u8, c[1] as u8, c[2] as u8, 255]));
            }
        }
        image::imageops::overlay(&mut cover, &art, 0, 0);
        return finish(cover);
    }
    let sw = ((aw * h as f32 / ah).round() as u32).clamp(1, w);
    let art = image::imageops::resize(&art, sw, h, FilterType::Lanczos3);
    // The ground: the scan's outer columns; on a dark cover (the SNES's black) only its darkest
    // pixels, so the ground is the cover's own deep black and not the scan's brownish grey.
    let band = (sw / 16).max(1);
    let mut all = Vec::new();
    for y in (0..h).step_by(2) {
        for x in (0..band).chain(sw - band..sw) {
            all.push(*art.get_pixel(x, y));
        }
    }
    let average = |px: &[Rgba<u8>]| -> [u8; 3] {
        let n = px.len().max(1) as u64;
        let mut sum = [0u64; 3];
        for p in px {
            for k in 0..3 {
                sum[k] += p[k] as u64;
            }
        }
        sum.map(|c| (c / n) as u8)
    };
    let mut g = average(&all);
    if g.iter().map(|&c| c as u32).sum::<u32>() < 3 * 80 {
        let dark: Vec<_> = all.iter().copied().filter(|p| p[0].max(p[1]).max(p[2]) < 48).collect();
        if dark.len() > all.len() / 4 {
            g = average(&dark);
        }
    }
    let mut cover = RgbaImage::from_pixel(w, h, Rgba([g[0], g[1], g[2], 255]));
    image::imageops::overlay(&mut cover, &art, ((w - sw) / 2) as i64, 0);
    finish(cover)
}

/// The console's band at the spine with its drop shadow on the paper (Roy 19-nov: straight to
/// the right, no slant, soft; it follows the band's edge, the Advance's curve too). Returns the
/// band's solid width, where the page begins.
fn band_on(cover: &mut image::RgbaImage, band: &[u8]) -> Result<u32, Error> {
    use image::{Rgba, RgbaImage};
    let h = cover.height();
    let b = image::load_from_memory(band).map_err(bad)?;
    let bw = (b.width() as f32 * h as f32 / b.height() as f32).round() as u32;
    let b = b.resize_exact(bw.max(1), h, FilterType::Lanczos3).to_rgba8();
    // A band with a curved edge is cut out: its width is where it is narrowest at top and foot.
    let mut min = b.width();
    for y in [0, b.height() - 1] {
        let solid = (0..b.width()).take_while(|&x| b.get_pixel(x, y)[3] > 128).count() as u32;
        min = min.min(solid);
    }
    let pad = 12u32;
    let mut shade = RgbaImage::new(b.width() + 2 * pad, h);
    for (x, y, p) in b.enumerate_pixels() {
        shade.put_pixel(x + pad, y, Rgba([0, 0, 0, (p[3] as u32 * 110 / 255) as u8]));
    }
    let shade = blur_rows(&shade, 3);
    image::imageops::overlay(cover, &shade, 4 - pad as i64, 0);
    image::imageops::overlay(cover, &b, 0, 0);
    Ok(min)
}

const BAND_GBC_BRUSHED: &[u8] = include_bytes!("../../../assets/manual_band_gbc_alu.png");
const BAND_GBC_RADIAL: &[u8] = include_bytes!("../../../assets/manual_band_gbc_radiaal.png");

/// A Game Boy Color scan's strip is brushed metal when its pixels change faster across the
/// strip than along it (the streaks run lengthways). Measured on seven real scans: brushed ones
/// 1.13 to 1.19, smooth ones up to 1.07.
fn brushed_strip(art: &image::RgbaImage) -> bool {
    let (w, h) = art.dimensions();
    let (x0, x1) = ((w as f32 * 0.02) as u32, (w as f32 * 0.20) as u32);
    let (y0, y1) = ((h as f32 * 0.30) as u32, (h as f32 * 0.70) as u32);
    if x1 <= x0 + 2 || y1 <= y0 + 2 {
        return false;
    }
    let lum = |x: u32, y: u32| {
        let p = art.get_pixel(x, y);
        0.299 * p[0] as f32 + 0.587 * p[1] as f32 + 0.114 * p[2] as f32
    };
    let (mut across, mut along, mut n) = (0.0f32, 0.0f32, 0u32);
    for y in y0..y1 - 1 {
        for x in x0..x1 - 1 {
            across += (lum(x + 1, y) - lum(x, y)).abs();
            along += (lum(x, y + 1) - lum(x, y)).abs();
            n += 1;
        }
    }
    n > 0 && along > 0.0 && across / along > 1.10
}

/// The PlayStation Greatest Hits manuals have a green strip (Roy 7-dec: hated it): a real scan
/// of the black strip of the other editions takes its place, the game's own rating box kept. Only a
/// scan whose strip is mostly green is touched.
fn greatest_hits_black(art: &mut image::RgbaImage) {
    let (w, h) = art.dimensions();
    let probe = ((w as f32 * 0.158) as u32).min(w);
    if probe < 8 || h < 8 {
        return;
    }
    let green = |x: u32, y: u32| {
        let p = art.get_pixel(x, y);
        p[1] as i32 > p[0].max(p[2]) as i32 + 12
    };
    let col = |x: u32| (0..h).step_by(4).filter(|&y| green(x, y)).count() as f32 / (h as f32 / 4.0);
    if (0..probe).step_by(4).map(col).sum::<f32>() / (probe as f32 / 4.0) < 0.5 {
        return;
    }
    // Where the green strip ends: the first column past a tenth of the width that is hardly green.
    let Some(edge) = ((w / 10)..w.min(w * 3 / 10)).find(|&x| col(x) < 0.2) else { return };
    let Ok(black) = image::load_from_memory(include_bytes!("../../../assets/manual_psx_strip_black.png")) else { return };
    // The game's own rating box (the largest not-green block low in the strip) stays.
    let (y0, y1) = ((h as f32 * 0.77) as u32, (h as f32 * 0.95) as u32);
    let ng = |x: u32, y: u32| !green(x, y);
    let run = |hits: &dyn Fn(u32) -> f32, lo: u32, hi: u32| -> Option<(u32, u32)> {
        let (mut best, mut start): (Option<(u32, u32)>, Option<u32>) = (None, None);
        for i in lo..=hi {
            let on = i < hi && hits(i) > 0.5;
            match (on, start) {
                (true, None) => start = Some(i),
                (false, Some(s)) => {
                    if best.map_or(true, |b| i - s > b.1 - b.0) {
                        best = Some((s, i));
                    }
                    start = None;
                }
                _ => {}
            }
        }
        best
    };
    let colhit = |x: u32| (y0..y1).filter(|&y| ng(x, y)).count() as f32 / (y1 - y0) as f32;
    let boxed = run(&colhit, 0, edge).and_then(|(x0, x1)| {
        let rowhit = |y: u32| (x0..x1).filter(|&x| ng(x, y)).count() as f32 / (x1 - x0) as f32;
        run(&rowhit, y0, y1).map(|(ya, yb)| (x0, ya, x1 - x0, yb - ya))
    });
    // (3 px in from the box's ragged edge, the strip's black shows round it)
    let kept = boxed.filter(|&(_, _, bw, bh)| bw > 12 && bh > 12).map(|(x, y, bw, bh)| (x + 3, y + 3, image::imageops::crop_imm(art, x + 3, y + 3, bw - 6, bh - 6).to_image()));
    let strip = image::imageops::resize(&black.to_rgba8(), edge + 5, h, FilterType::Lanczos3);
    image::imageops::overlay(art, &strip, 0, 0);
    if let Some((x, y, b)) = kept {
        image::imageops::overlay(art, &b, x as i64, y as i64);
    }
}

/// The corner at the band's foot, a right triangle in the game's colour; its legs a share of
/// the cover's height (Roy 19-nov: the Game Boy's larger, the Color's and the Advance's smaller).
#[allow(dead_code)]
fn corner_on(cover: &mut image::RgbaImage, corner: [u8; 3], leg: f32) {
    let (w, h) = cover.dimensions();
    let leg = (h as f32 * leg).round() as u32;
    for y in h.saturating_sub(leg)..h {
        let run = leg - (h - 1 - y);
        for x in 0..run.min(w) {
            cover.put_pixel(x, y, image::Rgba([corner[0], corner[1], corner[2], 255]));
        }
    }
}

/// Whether a scan's cover is square (as the PlayStation's), not the handhelds' landscape.
pub(crate) fn scan_is_square(scan: &[u8], (w, h): (u32, u32)) -> bool {
    let Ok(mut art) = decode_scan(scan, (w, h)) else { return false };
    if art.width() as f32 / art.height() as f32 > 2.0 {
        let half = art.width() / 2;
        art = image::imageops::crop_imm(&art, art.width() - half, 0, half, art.height()).to_image();
    }
    let art = trim_scan(&art, false);
    let aspect = art.width() as f32 / art.height() as f32;
    (0.9..1.2).contains(&aspect)
}

/// A real cover under our own band and corner (Roy 19-nov): the scan's own band is cut off, the
/// rest is stretched over the page beside ours. Without a band in the scan (the Pokémon
/// Trainer's Guides) the whole scan is the page.
pub(crate) fn manual_scan_band(
    scan: &[u8],
    (w, h): (u32, u32),
    band: &[u8],
    has_band: bool,
    gba: bool,
    color: bool,
    corner: [u8; 3],
    leg: f32,
) -> Result<Vec<u8>, Error> {
    use image::{Rgba, RgbaImage};
    let mut art = decode_scan(scan, (w, h))?;
    if art.width() as f32 / art.height() as f32 > 2.0 {
        let half = art.width() / 2;
        art = image::imageops::crop_imm(&art, art.width() - half, 0, half, art.height()).to_image();
    }
    // Game Boy Color: the scan's own strip is brushed metal or a smooth radial shine, and ours
    // follows it (Roy 7-dec); the vertical streaks of the brushed one show in the strip's pixels.
    let band = if color && has_band {
        if brushed_strip(&art) { BAND_GBC_BRUSHED } else { BAND_GBC_RADIAL }
    } else {
        band
    };
    let art = trim_scan(&art, false);
    let mut cover = RgbaImage::from_pixel(w, h, Rgba([255, 255, 255, 255]));
    let bw = {
        let mut probe = RgbaImage::new(w, h);
        band_on(&mut probe, band)?
    };
    let aspect = art.width() as f32 / art.height() as f32;
    // The band in a scan is about 0.30 of its height wide (the Advance's a little less).
    let share = if aspect < 1.25 { 0.275 } else if gba { 0.24 } else if color { 0.29 } else { 0.30 };
    let cut = if has_band { (art.height() as f32 * share) as u32 } else { 0 };
    let page = image::imageops::crop_imm(&art, cut, 0, art.width() - cut, art.height()).to_image();
    let (pw, ph) = (w - bw, h);
    // Centred and stretched to meet the band (Roy 19-nov): the scans are a little narrower
    // than our page, so the whole cover is stretched across it, nothing cut off, nothing
    // smeared; the footer text sits at the same height on every cover.
    let page = image::imageops::resize(&page, pw, ph, FilterType::Lanczos3);
    image::imageops::overlay(&mut cover, &page, bw as i64, 0);
    band_on(&mut cover, band)?;
    // No corner of our own (Roy 7-dec): the real US manuals have none; the scan shows what it has.
    let _ = (corner, leg);
    finish(cover)
}

/// A scan without its scanner edge: the paper's white around the cover (black covers keep
/// their black), at most a twelfth off the sides and a seventh off top and bottom (Roy 21-nov: Power Rangers' cover kept a white strip on top), plus a sliver more for the blur of the edge.
fn trim_scan(art: &image::RgbaImage, loose: bool) -> image::RgbaImage {
    let (w, h) = art.dimensions();
    let edge = |a: (u32, u32), b: (u32, u32)| -> bool {
        // Is the line from a to b near white or near black, all along?
        let n = 24;
        let (mut white, mut black) = (0, 0u32);
        for i in 0..n {
            let x = a.0 + (b.0 - a.0) * i / n;
            let y = a.1 + (b.1 - a.1) * i / n;
            let p = art.get_pixel(x.min(w - 1), y.min(h - 1));
            let m = p[0].min(p[1]).min(p[2]);
            let x = p[0].max(p[1]).max(p[2]);
            if m > 232 {
                white += 1;
            }
            if x < 24 {
                black += 1;
            }
        }
        let _ = black;
        // (a page of text is mostly white itself: only a cover is judged by a third)
        if loose { white > n / 3 } else { white > n * 3 / 4 }
    };
    let (mut l, mut t, mut r, mut b) = (0, 0, 0, 0);
    let (mw, mh) = (w / 12, if loose { h / 7 } else { h / 12 });
    while l < mw && edge((l, h / 8), (l, h * 7 / 8)) {
        l += 1;
    }
    while r < mw && edge((w - 1 - r, h / 8), (w - 1 - r, h * 7 / 8)) {
        r += 1;
    }
    while t < mh && edge((w / 8, t), (w * 7 / 8, t)) {
        t += 1;
    }
    while b < mh && edge((w / 8, h - 1 - b), (w * 7 / 8, h - 1 - b)) {
        b += 1;
    }
    let m = if loose { h / 60 } else { h / 200 };
    let (l, t, r, b) = (l + w / 200 + 1, t + m + 1, r + w / 200 + 1, b + m + 1);
    image::imageops::crop_imm(art, l, t, w - l - r, h - t - b).to_image()
}

/// Takes off the scanner's dark edge (and nothing white): lines that are mostly dark, at most
/// a twelfth of the picture from each side.
fn trim_dark(art: &image::RgbaImage) -> image::RgbaImage {
    let (w, h) = art.dimensions();
    let dark = |a: (u32, u32), b: (u32, u32)| -> bool {
        let n = 24;
        let mut d = 0;
        for i in 0..n {
            let p = art.get_pixel((a.0 + (b.0 - a.0) * i / n).min(w - 1), (a.1 + (b.1 - a.1) * i / n).min(h - 1));
            if p[0].max(p[1]).max(p[2]) < 70 {
                d += 1;
            }
        }
        d > n * 3 / 4
    };
    let (mw, mh) = (w / 12, h / 12);
    let (mut l, mut t, mut r, mut b) = (0, 0, 0, 0);
    while l < mw && dark((l, h / 8), (l, h * 7 / 8)) {
        l += 1;
    }
    while r < mw && dark((w - 1 - r, h / 8), (w - 1 - r, h * 7 / 8)) {
        r += 1;
    }
    while t < mh && dark((w / 8, t), (w * 7 / 8, t)) {
        t += 1;
    }
    while b < mh && dark((w / 8, h - 1 - b), (w * 7 / 8, h - 1 - b)) {
        b += 1;
    }
    let (l, t, r, b) = (l + (l > 0) as u32, t + (t > 0) as u32, r + (r > 0) as u32, b + (b > 0) as u32);
    image::imageops::crop_imm(art, l, t, w - l - r, h - t - b).to_image()
}

/// The NES manual's paper (Roy 19-nov): white or black, whichever the logo stands out on.
fn manual_mono(logo: Option<&[u8]>) -> [u8; 3] {
    let Some(art) = logo.and_then(|b| decode_big(b).ok()) else { return [255, 255, 255] };
    let (mut sum, mut n) = (0f64, 0f64);
    for p in art.to_rgba8().pixels().step_by(7) {
        if p[3] > 128 {
            sum += (0.30 * p[0] as f64 + 0.59 * p[1] as f64 + 0.11 * p[2] as f64) * p[3] as f64 / 255.0;
            n += 1.0;
        }
    }
    // A pale logo needs the black paper, a dark or colourful one the white.
    if n > 0.0 && sum / n > 150.0 { [10, 10, 12] } else { [255, 255, 255] }
}

fn cover_crop(image: &DynamicImage, w: u32, h: u32) -> image::RgbaImage {
    image.resize_to_fill(w, h, FilterType::Lanczos3).to_rgba8()
}

fn rgba_png(image: &image::RgbaImage) -> Result<Vec<u8>, Error> {
    let mut out = Cursor::new(Vec::new());
    image.write_to(&mut out, ImageFormat::Png).map_err(bad)?;
    Ok(out.into_inner())
}

/// The achievements manual's page art: the game's picture filling the paper.
pub(crate) fn achievement_page(art: &[u8], size: (u32, u32)) -> Result<Vec<u8>, Error> {
    rgba_png(&cover_crop(&decode_big(art)?, size.0, size.1))
}

/// The achievements manual's cover (Roy 26-nov): the `base` cover's spine band, right of it
/// the game's picture soft and darkened (or the logo's own colour, darkened, when there is
/// none), the clear logo large with a soft shadow, and `text` (white, clear round it) over all.
pub(crate) fn achievement_cover(base: &[u8], band: u32, logo: &[u8], art: Option<&[u8]>, text: &[u8]) -> Result<Vec<u8>, Error> {
    let mut out = decode(base)?.to_rgba8();
    let (w, h) = out.dimensions();
    let aw = w - band;
    let logo = decode_big(logo)?.to_rgba8();
    let ground = match art.and_then(|a| decode_big(a).ok()) {
        Some(art) => {
            let mut g = image::imageops::blur(&cover_crop(&art, aw, h), 5.0);
            for p in g.pixels_mut() {
                for k in 0..3 {
                    p[k] = (p[k] as f32 * 0.62) as u8;
                }
            }
            g
        }
        None => {
            // the logo's own colour, deep
            let (mut sum, mut n) = ([0f32; 3], 0f32);
            for p in logo.pixels().filter(|p| p[3] > 200) {
                for k in 0..3 {
                    sum[k] += p[k] as f32;
                }
                n += 1.0;
            }
            let c = sum.map(|v| (v / n.max(1.0) * 0.35) as u8);
            image::RgbaImage::from_pixel(aw, h, image::Rgba([c[0], c[1], c[2], 255]))
        }
    };
    image::imageops::replace(&mut out, &ground, band as i64, 0);
    // the logo: 80% of the picture's width, at most a third of its height
    let (lw0, lh0) = logo.dimensions();
    let k = (aw as f32 * 0.8 / lw0 as f32).min(h as f32 * 0.34 / lh0 as f32);
    let (lw, lh) = ((lw0 as f32 * k).round() as u32, (lh0 as f32 * k).round() as u32);
    let logo = image::imageops::resize(&logo, lw.max(1), lh.max(1), FilterType::Lanczos3);
    let lx = band + (aw - lw) / 2;
    let ly = ((h as f32 * 0.42) - lh as f32 / 2.0).max(24.0) as u32;
    let mut shadow = image::RgbaImage::new(w, h);
    for (x, y, p) in logo.enumerate_pixels() {
        let (sx, sy) = (lx + x + 3, ly + y + 6);
        if sx < w && sy < h {
            shadow.put_pixel(sx, sy, image::Rgba([0, 0, 0, (p[3] as f32 * 0.6) as u8]));
        }
    }
    let shadow = image::imageops::blur(&shadow, 7.0);
    image::imageops::overlay(&mut out, &shadow, 0, 0);
    image::imageops::overlay(&mut out, &logo, lx as i64, ly as i64);
    let text = decode(text)?.to_rgba8();
    image::imageops::overlay(&mut out, &text, 0, 0);
    rgba_png(&out)
}
