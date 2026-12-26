//! Wear on a cart face, baked in once with a seed per cart so the pattern never changes. The
//! plastic goes matte and dull where hands hold it and takes a few fine scuffs in clusters, as
//! from a pocket; the sticker bleaches, loses ink in fine specks at its edge and gets a lifted
//! corner. On dark plastic the wear reads pale grey, on light plastic grimy and warm.

use crate::dust::{hash, noise};
use crate::CartFace;

const WEAR: [f32; 4] = [0.0, 0.35, 0.7, 1.0];
type Rect = (u32, u32, u32, u32);

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Move a pixel toward its worn tone by `a` (0..1). Dark plastic goes pale grey, light plastic
/// goes darker and warmer.
fn rub(px: &mut [u8], a: f32) {
    let l = 0.299 * px[0] as f32 + 0.587 * px[1] as f32 + 0.114 * px[2] as f32;
    let light = smooth(90.0, 170.0, l);
    let dark_to = [176.0, 174.0, 170.0];
    for c in 0..3 {
        let base = px[c] as f32;
        let warm = [0.84, 0.80, 0.70][c];
        let to = dark_to[c] * (1.0 - light) + base * warm * light;
        // a pale haze reads weaker than a grimy one: scale it
        let k = a * (0.55 + 0.45 * light);
        px[c] = (base + (to - base) * k).round().clamp(0.0, 255.0) as u8;
    }
}

fn inside(r: Option<Rect>, x: i32, y: i32) -> bool {
    r.is_some_and(|(rx, ry, rw, rh)| x >= rx as i32 && y >= ry as i32 && x < (rx + rw) as i32 && y < (ry + rh) as i32)
}

/// Wear of the plastic (level 0..=3). The alpha of the face is the cart's outline; `keep` (the
/// sticker) is left alone.
pub fn wear_plastic(face: &mut CartFace, level: u8, seed: u64, keep: Option<Rect>) {
    wear_plastic_shaped(face, level, seed, keep, None);
}

/// As `wear_plastic`, where what is left alone is the sticker's own shape (`mask`, one flag per
/// pixel of the face) and not a rectangle.
pub fn wear_plastic_shaped(face: &mut CartFace, level: u8, seed: u64, keep: Option<Rect>, mask: Option<&[bool]>) {
    let w = WEAR[level.min(3) as usize];
    if w <= 0.0 {
        return;
    }
    let (fw, fh) = (face.w as i32, face.h as i32);
    let idx = |x: i32, y: i32| (y * fw + x) as usize * 4;
    let inside = |r: Option<Rect>, x: i32, y: i32| match mask {
        Some(m) => x >= 0 && y >= 0 && x < fw && y < fh && m[(y * fw + x) as usize],
        None => inside(r, x, y),
    };
    let (mut top, mut bot, mut left, mut right) = (fh, 0, fw, 0);
    for y in 0..fh {
        for x in 0..fw {
            if face.rgba[idx(x, y) + 3] > 128 {
                top = top.min(y);
                bot = bot.max(y);
                left = left.min(x);
                right = right.max(x);
            }
        }
    }
    if bot <= top {
        return;
    }
    let span = (bot - top) as f32;
    let width = (right - left).max(1) as f32;
    let solid = |f: &CartFace, x: i32, y: i32| x >= 0 && y >= 0 && x < fw && y < fh && f.rgba[idx(x, y) + 3] > 128;
    let src = CartFace { rgba: face.rgba.clone(), w: face.w, h: face.h };
    // dulling: where the hand holds (lower half, the sides), in soft patches
    for y in top..=bot {
        for x in left..=right {
            if !solid(&src, x, y) || inside(keep, x, y) {
                continue;
            }
            let (fx, fy) = (x as f32, y as f32);
            let v = (fy - top as f32) / span;
            let side = ((x - left).min(right - x)) as f32;
            let hold = 0.30 + 0.70 * smooth(0.35, 1.0, v);
            let sides = 0.55 * (-side / 26.0).exp();
            let patch = 0.65 * noise(seed ^ 31, fx, fy, 28.0) + 0.35 * noise(seed ^ 32, fx, fy, 10.0);
            let field = (0.55 * hold + sides) * (0.30 + 0.95 * patch);
            let i = idx(x, y);
            // matte grain: the sheen is gone, a little pixel-level unevenness stays
            let grain = (hash(seed ^ 33, x as i64, y as i64) - 0.5) * 0.35;
            let a = (field * (1.0 + grain)).clamp(0.0, 1.0) * w * 0.34;
            rub(&mut face.rgba[i..i + 3], a);
            // yellowing: light plastic only, in uneven clouds, stronger near the sticker
            let l = 0.299 * face.rgba[i] as f32 + 0.587 * face.rgba[i + 1] as f32 + 0.114 * face.rgba[i + 2] as f32;
            let light = smooth(110.0, 170.0, l);
            let cloud = smooth(0.38, 0.80, 0.6 * noise(seed ^ 34, fx, fy, 46.0) + 0.4 * noise(seed ^ 35, fx, fy, 15.0));
            let y_a = light * cloud * (0.25 + 0.75 * (1.0 - v * 0.5)) * w * 0.34;
            face.rgba[i + 1] = (face.rgba[i + 1] as f32 * (1.0 - 0.045 * y_a * 3.0)).round() as u8;
            face.rgba[i + 2] = (face.rgba[i + 2] as f32 * (1.0 - 0.20 * y_a * 3.0)).round() as u8;
        }
    }
    // small nicks and scratches: short, any direction, a few tiny pits; not long lines
    let count = (6.0 + 26.0 * w) as i64;
    for n in 0..count {
        let x0 = left as f32 + 4.0 + hash(seed ^ 41, n, 0) * (width - 8.0);
        let y0 = top as f32 + span * (0.12 + 0.86 * hash(seed ^ 41, n, 1).sqrt());
        if !solid(&src, x0 as i32, y0 as i32) || inside(keep, x0 as i32, y0 as i32) {
            continue;
        }
        let pit = hash(seed ^ 41, n, 5) < 0.3;
        let ang = hash(seed ^ 41, n, 2) * std::f32::consts::PI;
        let len = if pit { 1.0 } else { 3.0 + 7.0 * hash(seed ^ 41, n, 3).powi(2) };
        let strength = 0.22 + 0.30 * hash(seed ^ 41, n, 4);
        let (dx, dy) = (ang.cos(), ang.sin());
        let mut t = 0.0;
        while t < len {
            let env = if pit { 1.0 } else { (std::f32::consts::PI * (t + 0.5) / len).sin().max(0.25) };
            let (px, py) = (x0 + dx * t, y0 + dy * t);
            let (xi, yi) = (px.floor() as i32, py.floor() as i32);
            let (tx, ty) = (px - xi as f32, py - yi as f32);
            for (ox, oy, wt) in [(0, 0, (1.0 - tx) * (1.0 - ty)), (1, 0, tx * (1.0 - ty)), (0, 1, (1.0 - tx) * ty), (1, 1, tx * ty)] {
                let (x, y) = (xi + ox, yi + oy);
                if solid(&src, x, y) && !inside(keep, x, y) {
                    let i = idx(x, y);
                    // pale scratch with a hair of shadow under it on light plastic; a dark
                    // one on dark plastic
                    let l = 0.299 * face.rgba[i] as f32 + 0.587 * face.rgba[i + 1] as f32 + 0.114 * face.rgba[i + 2] as f32;
                    let light = smooth(90.0, 170.0, l);
                    for c in 0..3 {
                        let v = face.rgba[i + c] as f32;
                        let to = if light > 0.5 { 255.0 } else { 0.0 };
                        let k = strength * env * wt * if light > 0.5 { 1.0 } else { 1.5 };
                        face.rgba[i + c] = (v + (to - v) * k.min(0.9)).round().clamp(0.0, 255.0) as u8;
                    }
                    if light > 0.5 && y + 1 < fh && solid(&src, x, y + 1) && !inside(keep, x, y + 1) {
                        let j = idx(x, y + 1);
                        for c in 0..3 {
                            face.rgba[j + c] = (face.rgba[j + c] as f32 * (1.0 - 0.10 * env * wt)).round() as u8;
                        }
                    }
                }
            }
            t += 0.5;
        }
    }
    // corners rounded by use: a convex corner has little plastic round it, so it wears away
    let r = (2.0 + 4.0 * w) as i32;
    let mut cut: Vec<(i32, i32, f32, f32)> = Vec::new();
    for y in top..=bot {
        for x in left..=right {
            if !solid(&src, x, y) {
                continue;
            }
            let (mut n, mut tot) = (0, 0);
            for dy in -r..=r {
                for dx in -r..=r {
                    if dx * dx + dy * dy <= r * r {
                        tot += 1;
                        if solid(&src, x + dx, y + dy) {
                            n += 1;
                        }
                    }
                }
            }
            let fill = n as f32 / tot as f32;
            if fill < 0.62 {
                cut.push((x, y, smooth(0.22, 0.40, fill), fill));
            }
        }
    }
    for (x, y, keep_a, fill) in cut {
        let i = idx(x, y);
        // the worn corner shows lighter, with its edge going soft
        if keep_a > 0.0 && fill < 0.52 {
            rub(&mut face.rgba[i..i + 3], 0.35 * w);
        }
        face.rgba[i + 3] = (face.rgba[i + 3] as f32 * keep_a).round() as u8;
    }
}

/// Wear of the sticker at `rect` (x, y, w, h) in the face, level 1..=3. The print fades and its
/// ink rubs off to the white paper at the edges, with fine white scratches. A corner first lifts
/// and curls (levels 1 and 2), then tears off (level 3): the print layer peels back to white
/// paper along the tear, and the cart shows through where the paper is gone. `bare` is the face
/// without the sticker (aged the same as the plastic): what shows through.
pub fn wear_label(face: &mut CartFace, rect: Rect, level: u8, seed: u64, bare: Option<&[u8]>) {
    wear_label_shaped(face, rect, level, seed, bare, None, false);
}

/// As `wear_label`, for a sticker that is not a rectangle: `mask` has one flag per pixel of the
/// face, set where the sticker is, and `rect` is its bounding box. The worn edge follows the
/// mask's own outline (not the cart's own edge: a label running over the top of a cart has
/// none there). With `own_shape` (a sticker that is not a rectangle at all) the chips and the
/// lifting corner follow the outline too; else they sit where a rectangle's would.
pub fn wear_label_shaped(face: &mut CartFace, rect: Rect, level: u8, seed: u64, bare: Option<&[u8]>, mask: Option<&[bool]>, own_shape: bool) {
    if level == 0 {
        return;
    }
    let w = WEAR[level.min(3) as usize];
    let (lx, ly, lw, lh) = (rect.0 as i32, rect.1 as i32, rect.2 as i32, rect.3 as i32);
    let (fw, fh) = (face.w as i32, face.h as i32);
    let idx = |x: i32, y: i32| (y * fw + x) as usize * 4;
    let in_rect = |x: i32, y: i32| x >= lx && y >= ly && x < lx + lw && y < ly + lh && x >= 0 && y >= 0 && x < fw && y < fh;
    let paper = [243.0f32, 240.0, 232.0];
    // which pixels are sticker: where the face differs from the bare cart
    let sticker: Vec<bool> = (0..fh)
        .flat_map(|y| (0..fw).map(move |x| (x, y)))
        .map(|(x, y)| {
            if !in_rect(x, y) {
                return false;
            }
            let i = idx(x, y);
            if let Some(m) = mask {
                return face.rgba[i + 3] > 200 && m[i / 4];
            }
            face.rgba[i + 3] > 200 && bare.is_none_or(|b| (0..3).any(|c| (face.rgba[i + c] as i32 - b[i + c] as i32).abs() > 4))
        })
        .collect();
    // how far inside the sticker a pixel is, from its own outline (chamfer, 3-4)
    let depth: Option<Vec<f32>> = mask.map(|_| {
        let mut d: Vec<f32> = sticker.iter().map(|&s| if s { 1e4 } else { 0.0 }).collect();
        // the cart's own edge is not the sticker's: past it the sticker goes on
        let at = |d: &Vec<f32>, x: i32, y: i32| {
            if x < 0 || y < 0 || x >= fw || y >= fh || face.rgba[((y * fw + x) * 4 + 3) as usize] <= 200 {
                1e4
            } else {
                d[(y * fw + x) as usize]
            }
        };
        for y in 0..fh {
            for x in 0..fw {
                let i = (y * fw + x) as usize;
                if d[i] > 0.0 {
                    d[i] = d[i].min(at(&d, x - 1, y) + 1.0).min(at(&d, x, y - 1) + 1.0).min(at(&d, x - 1, y - 1) + 1.4).min(at(&d, x + 1, y - 1) + 1.4);
                }
            }
        }
        for y in (0..fh).rev() {
            for x in (0..fw).rev() {
                let i = (y * fw + x) as usize;
                if d[i] > 0.0 {
                    d[i] = d[i].min(at(&d, x + 1, y) + 1.0).min(at(&d, x, y + 1) + 1.0).min(at(&d, x + 1, y + 1) + 1.4).min(at(&d, x - 1, y + 1) + 1.4);
                }
            }
        }
        d
    });
    let rim: Vec<(i32, i32)> = match &depth {
        Some(d) if own_shape => (ly.max(0)..(ly + lh).min(fh)).flat_map(|y| (lx.max(0)..(lx + lw).min(fw)).map(move |x| (x, y))).filter(|&(x, y)| {
            let v = d[(y * fw + x) as usize];
            v > 0.0 && v <= 1.5
        }).collect(),
        _ => Vec::new(),
    };
    let on = |x: i32, y: i32| x >= 0 && y >= 0 && x < fw && y < fh && sticker[(y * fw + x) as usize];
    let bare_at = |f: &CartFace, x: i32, y: i32| -> [f32; 3] {
        let i = idx(x, y);
        match bare {
            Some(b) => [b[i] as f32, b[i + 1] as f32, b[i + 2] as f32],
            None => [f.rgba[i] as f32 * 0.5, f.rgba[i + 1] as f32 * 0.5, f.rgba[i + 2] as f32 * 0.5],
        }
    };

    // 1. the print fades; ink rubs off to the paper at the edges and on worn spots
    // a narrow sticker (the Sonic & Knuckles pill) wears in proportion: its edge band is thinner
    let slim = if own_shape { (lw.min(lh) as f32 / 90.0).clamp(0.35, 1.0) } else { 1.0 };
    let reach = (1.5 + 4.0 * w) * slim;
    for y in ly..ly + lh {
        for x in lx..lx + lw {
            if !on(x, y) {
                continue;
            }
            let i = idx(x, y);
            let (fx, fy) = (x as f32, y as f32);
            let mut px = [face.rgba[i] as f32, face.rgba[i + 1] as f32, face.rgba[i + 2] as f32];
            let l = 0.299 * px[0] + 0.587 * px[1] + 0.114 * px[2];
            for c in 0..3 {
                px[c] += (l - px[c]) * 0.30 * w; // less colour
                px[c] += (paper[c] - px[c]) * 0.12 * w; // the ink thins
            }
            let e = match &depth {
                Some(d) => d[(y * fw + x) as usize] - 1.0,
                None => (x - lx).min(lx + lw - 1 - x).min(y - ly).min(ly + lh - 1 - y) as f32,
            };
            let edge = (-e / reach).exp();
            let spots = smooth(0.62, 0.88, noise(seed ^ 71, fx, fy, 22.0)) * 0.55 * w;
            let grain = 0.55 * noise(seed ^ 72, fx, fy, 1.7) + 0.45 * noise(seed ^ 73, fx, fy, 4.5);
            let rub = (edge * (0.55 + 0.45 * w) + spots) * (0.45 + 1.1 * grain);
            let a = smooth(0.42, 0.95, rub) * 0.92;
            for c in 0..3 {
                px[c] += (paper[c] * (0.97 + 0.03 * grain) - px[c]) * a;
                face.rgba[i + c] = px[c].round().clamp(0.0, 255.0) as u8;
            }
        }
    }

    // 2. fine white scratches through the ink, some long and broken, most short
    let count = [0, 3, 8, 15][level.min(3) as usize];
    for n in 0..count as i64 {
        let x0 = lx as f32 + hash(seed ^ 74, n, 0) * lw as f32;
        let y0 = ly as f32 + hash(seed ^ 74, n, 1) * lh as f32;
        let ang = (hash(seed ^ 74, n, 2) - 0.5) * 2.4 + if hash(seed ^ 74, n, 6) < 0.5 { 0.0 } else { 1.57 };
        let len = 6.0 + 50.0 * hash(seed ^ 74, n, 3).powi(2);
        let strength = 0.35 + 0.45 * hash(seed ^ 74, n, 4);
        let bend = (hash(seed ^ 74, n, 5) - 0.5) * 0.02;
        let mut t = 0.0;
        while t < len {
            let a2 = ang + bend * t;
            let (px, py) = (x0 + a2.cos() * t, y0 + a2.sin() * t);
            let broken = smooth(0.30, 0.50, noise(seed ^ 75 ^ n as u64, t, 0.0, 5.0));
            let env = (std::f32::consts::PI * t / len).sin().powf(0.4) * broken * strength;
            let (xi, yi) = (px.floor() as i32, py.floor() as i32);
            let (tx, ty) = (px - xi as f32, py - yi as f32);
            for (ox, oy, wt) in [(0, 0, (1.0 - tx) * (1.0 - ty)), (1, 0, tx * (1.0 - ty)), (0, 1, (1.0 - tx) * ty), (1, 1, tx * ty)] {
                let (x, y) = (xi + ox, yi + oy);
                if on(x, y) {
                    let i = idx(x, y);
                    for c in 0..3 {
                        let v = face.rgba[i + c] as f32;
                        face.rgba[i + c] = (v + (paper[c] - v) * (env * wt * 0.9).min(0.9)).round() as u8;
                    }
                }
            }
            t += 0.4;
        }
    }

    // 2b. many faint hairlines, as from a pocket or a drawer
    let hair = [0, 10, 24, 44][level.min(3) as usize];
    for n in 0..hair as i64 {
        let x0 = lx as f32 + hash(seed ^ 76, n, 0) * lw as f32;
        let y0 = ly as f32 + hash(seed ^ 76, n, 1) * lh as f32;
        let ang = hash(seed ^ 76, n, 2) * std::f32::consts::PI;
        let len = 8.0 + 40.0 * hash(seed ^ 76, n, 3);
        let strength = 0.14 + 0.22 * hash(seed ^ 76, n, 4);
        let mut t = 0.0;
        while t < len {
            let (px, py) = (x0 + ang.cos() * t, y0 + ang.sin() * t);
            let env = (std::f32::consts::PI * t / len).sin() * strength;
            let (xi, yi) = (px.round() as i32, py.round() as i32);
            if on(xi, yi) {
                let i = idx(xi, yi);
                for c in 0..3 {
                    let v = face.rgba[i + c] as f32;
                    face.rgba[i + c] = (v + (paper[c] - v) * env).round() as u8;
                }
            }
            t += 0.7;
        }
    }
    // 2c. chips: little flakes of print gone to the white paper, mostly along the edges
    let chips = [0, 6, 18, 34][level.min(3) as usize];
    for n in 0..chips as i64 {
        let edge = hash(seed ^ 77, n, 0) < 0.72;
        let (cx, cy) = if edge && !rim.is_empty() {
            // a bite out of the sticker's own outline
            let (x, y) = rim[(hash(seed ^ 77, n, 2) * rim.len() as f32) as usize % rim.len()];
            (x as f32 + 0.5, y as f32 + 0.5)
        } else if edge {
            let side = (hash(seed ^ 77, n, 1) * 4.0) as i32;
            let along = hash(seed ^ 77, n, 2);
            let inset = hash(seed ^ 77, n, 3).powi(2) * 4.0;
            match side {
                0 => (lx as f32 + along * lw as f32, ly as f32 + inset),
                1 => (lx as f32 + along * lw as f32, (ly + lh) as f32 - inset),
                2 => (lx as f32 + inset, ly as f32 + along * lh as f32),
                _ => ((lx + lw) as f32 - inset, ly as f32 + along * lh as f32),
            }
        } else {
            (lx as f32 + hash(seed ^ 77, n, 1) * lw as f32, ly as f32 + hash(seed ^ 77, n, 2) * lh as f32)
        };
        // no flake on a label that runs over the cart's own edge: the label has no edge there
        if mask.is_some() && !own_shape && (-4..=4).any(|dy| (-4..=4).any(|dx| {
            let (x, y) = (cx as i32 + dx, cy as i32 + dy);
            x < 0 || y < 0 || x >= fw || y >= fh || face.rgba[idx(x, y) + 3] <= 200
        })) {
            continue;
        }
        let r = (0.7 + 2.8 * hash(seed ^ 77, n, 4).powi(2) * (0.6 + 0.6 * w)) * slim.max(0.6);
        let (sx, sy) = (0.6 + 0.8 * hash(seed ^ 77, n, 5), 0.6 + 0.8 * hash(seed ^ 77, n, 6));
        let reach = (r * 1.8 + 2.0) as i32;
        for y in cy as i32 - reach..=cy as i32 + reach {
            for x in cx as i32 - reach..=cx as i32 + reach {
                if !on(x, y) {
                    continue;
                }
                let mut cov = 0.0;
                for sub in 0..4 {
                    let (gx, gy) = (x as f32 + 0.25 + 0.5 * (sub % 2) as f32, y as f32 + 0.25 + 0.5 * (sub / 2) as f32);
                    let d = (((gx - cx) / sx).powi(2) + ((gy - cy) / sy).powi(2)).sqrt();
                    let wob = 0.45 * r * (noise(seed ^ 78 ^ n as u64, gx, gy, 1.2) - 0.5);
                    if d < r + wob {
                        cov += 0.25;
                    }
                }
                if cov > 0.0 {
                    let i = idx(x, y);
                    for c in 0..3 {
                        let v = face.rgba[i + c] as f32;
                        face.rgba[i + c] = (v + (paper[c] - v) * cov * 0.92).round() as u8;
                    }
                }
            }
        }
    }

    // 3. the corners
    let worn = face.rgba.clone();
    // a corner of a shaped sticker is the point of the shape nearest the box's corner
    let anchors: [Option<(f32, f32)>; 4] = std::array::from_fn(|k| {
        mask.filter(|_| own_shape)?;
        let (ix, iy) = (k & 1 == 0, k & 2 == 0);
        let corner = (if ix { lx } else { lx + lw - 1 }, if iy { ly } else { ly + lh - 1 });
        let best = (ly..ly + lh)
            .flat_map(|y| (lx..lx + lw).map(move |x| (x, y)))
            .filter(|&(x, y)| on(x, y))
            .min_by_key(|&(x, y)| (x - corner.0).pow(2) + (y - corner.1).pow(2))?;
        Some(((if ix { best.0 } else { best.0 + 1 }) as f32, (if iy { best.1 } else { best.1 + 1 }) as f32))
    });
    let scale = (lw.min(lh) as f32 / 170.0).max(0.4);
    let main = (hash(seed ^ 55, 0, 0) * 4.0) as u32 % 4;
    match level {
        1 => curl(face, &worn, &on, &bare_at, rect, main, 12.0 * scale, seed, anchors[main as usize]),
        2 => curl(face, &worn, &on, &bare_at, rect, main, 28.0 * scale, seed, anchors[main as usize]),
        _ => {
            tear(face, &worn, &on, &bare_at, rect, main, 0.30 * lw.min(lh) as f32, seed, anchors[main as usize]);
            let second = (main + 1 + (hash(seed ^ 55, 1, 0) * 3.0) as u32 % 3) % 4;
            curl(face, &worn, &on, &bare_at, rect, second, 12.0 * scale, seed, anchors[second as usize]);
        }
    }
}

/// A corner's frame: its exact point, the unit direction `n` into the sticker (at a slant of its
/// own per cart) and `m` across it.
fn corner_frame(rect: Rect, corner: u32, seed: u64, anchor: Option<(f32, f32)>) -> ((f32, f32), (f32, f32), (f32, f32)) {
    let (lx, ly, lw, lh) = (rect.0 as f32, rect.1 as f32, rect.2 as f32, rect.3 as f32);
    let (ix, iy) = (if corner & 1 == 0 { 1.0 } else { -1.0 }, if corner & 2 == 0 { 1.0 } else { -1.0 });
    let c = anchor.unwrap_or((if ix > 0.0 { lx } else { lx + lw }, if iy > 0.0 { ly } else { ly + lh }));
    let phi = (32.0 + 26.0 * hash(seed ^ 57, corner as i64, 0)).to_radians();
    let n = (ix * phi.cos(), iy * phi.sin());
    (c, n, (-n.1, n.0))
}

fn sample(src: &[u8], fw: i32, fh: i32, x: f32, y: f32) -> [f32; 3] {
    let (x, y) = ((x - 0.5).clamp(0.0, fw as f32 - 1.001), (y - 0.5).clamp(0.0, fh as f32 - 1.001));
    let (x0, y0) = (x.floor() as i32, y.floor() as i32);
    let (tx, ty) = (x - x0 as f32, y - y0 as f32);
    let mut out = [0.0; 3];
    for (ox, oy, wt) in [(0, 0, (1.0 - tx) * (1.0 - ty)), (1, 0, tx * (1.0 - ty)), (0, 1, (1.0 - tx) * ty), (1, 1, tx * ty)] {
        let i = (((y0 + oy).min(fh - 1)) * fw + (x0 + ox).min(fw - 1)) as usize * 4;
        for c in 0..3 {
            out[c] += src[i + c] as f32 * wt;
        }
    }
    out
}

/// What a point of a curled corner shows, seen from the front: `Some((colour, height))` where
/// the lifted paper is, `None` where it isn't. The paper from the corner up to `tt` is rolled
/// round a cylinder of radius `r` lying on the sticker at `tt`; the print faces up on the near
/// side of the roll, the paper's back on top of it.
#[allow(clippy::too_many_arguments)]
fn curl_at(t: f32, q: f32, tt: f32, r: f32, c: (f32, f32), n: (f32, f32), m: (f32, f32), worn: &[u8], fw: i32, fh: i32, on: &dyn Fn(i32, i32) -> bool) -> Option<([f32; 3], f32)> {
    let pi = std::f32::consts::PI;
    let src = |s: f32| (c.0 + n.0 * s + m.0 * q, c.1 + n.1 * s + m.1 * q);
    let exists = |s: f32| {
        let (x, y) = src(s);
        s >= 0.0 && on(x.floor() as i32, y.floor() as i32)
    };
    let back = [226.0, 223.0, 214.0];
    // flat on top of the roll, back up
    if t >= tt {
        let s = tt - (pi * r + (t - tt));
        if exists(s) {
            return Some((back.map(|v| v * 0.97), 2.0 * r));
        }
    }
    if t <= tt && t >= tt - r {
        let k = ((tt - t) / r).clamp(0.0, 1.0);
        // upper half of the roll: the back
        let th = pi - k.asin();
        let s = tt - r * th;
        if exists(s) {
            let lit = 0.62 + 0.38 * (-th.cos()) + 0.07 * (-((th - 0.78 * pi) / 0.12).powi(2)).exp();
            return Some((back.map(|v| (v * lit).min(255.0)), r * (1.0 - th.cos())));
        }
        // lower half: the print, turning away from the light
        let th = k.asin();
        let s = tt - r * th;
        if exists(s) {
            let (x, y) = src(s);
            let p = sample(worn, fw, fh, x, y);
            let lit = 0.55 + 0.45 * th.cos();
            return Some((p.map(|v| v * lit), r * (1.0 - th.cos())));
        }
    }
    None
}

#[allow(clippy::too_many_arguments)]
fn curl(face: &mut CartFace, worn: &[u8], on: &dyn Fn(i32, i32) -> bool, bare_at: &dyn Fn(&CartFace, i32, i32) -> [f32; 3], rect: Rect, corner: u32, size: f32, seed: u64, anchor: Option<(f32, f32)>) {
    let (fw, fh) = (face.w as i32, face.h as i32);
    let (c, n, m) = corner_frame(rect, corner, seed, anchor);
    let r = (size * 0.36).max(2.0);
    let tt = size;
    let reach = (2.0 * tt + 3.0 * r + 6.0) as i32;
    let (cx, cy) = (c.0 as i32, c.1 as i32);
    let shift = |t: f32, q: f32, d: f32| (t - d * (n.0 + n.1) * 0.7, q - d * (m.0 + m.1) * 0.7);
    for y in cy - reach..=cy + reach {
        for x in cx - reach..=cx + reach {
            if x < 0 || y < 0 || x >= fw || y >= fh || face.rgba[((y * fw + x) * 4 + 3) as usize] < 128 {
                continue;
            }
            let i = ((y * fw + x) * 4) as usize;
            let here = [worn[i] as f32, worn[i + 1] as f32, worn[i + 2] as f32];
            let under = bare_at(face, x, y);
            let mut acc = [0.0f32; 3];
            let mut changed = false;
            for sy in 0..3 {
                for sx in 0..3 {
                    let (px, py) = (x as f32 + (sx as f32 + 0.5) / 3.0 - c.0, y as f32 + (sy as f32 + 0.5) / 3.0 - c.1);
                    let (t, q) = (px * n.0 + py * n.1, px * m.0 + py * m.1);
                    let col = if let Some((col, _)) = curl_at(t, q, tt, r, c, n, m, worn, fw, fh, on) {
                        changed = true;
                        col
                    } else {
                        // soft shadow of the roll, cast down and right
                        let mut sh = 0.0;
                        for d in [1.0, 2.0, 3.5] {
                            let (t2, q2) = shift(t, q, d);
                            if curl_at(t2, q2, tt, r, c, n, m, worn, fw, fh, on).is_some() {
                                sh += 0.11;
                            }
                        }
                        // where the paper was: the cart, darker close under the roll
                        let gone = t < tt && {
                            let (sx2, sy2) = (c.0 + n.0 * t + m.0 * q, c.1 + n.1 * t + m.1 * q);
                            on(sx2.floor() as i32, sy2.floor() as i32)
                        };
                        let base = if gone {
                            changed = true;
                            let near = smooth(tt - 3.0 * r, tt - r * 0.6, t);
                            under.map(|v| v * (1.0 - 0.30 * near))
                        } else {
                            here
                        };
                        if sh > 0.0 {
                            changed = true;
                        }
                        base.map(|v| v * (1.0 - sh))
                    };
                    for k in 0..3 {
                        acc[k] += col[k] / 9.0;
                    }
                }
            }
            if changed {
                for k in 0..3 {
                    face.rgba[i + k] = acc[k].round().clamp(0.0, 255.0) as u8;
                }
            }
        }
    }
}

/// The corner torn off: a tear line meandering across it, the print peeled back to white paper
/// along it (wider in places), fibres at the edge, a thin shadow of the paper's thickness on
/// the cart and a little glue left behind.
#[allow(clippy::too_many_arguments)]
fn tear(face: &mut CartFace, worn: &[u8], on: &dyn Fn(i32, i32) -> bool, bare_at: &dyn Fn(&CartFace, i32, i32) -> [f32; 3], rect: Rect, corner: u32, size: f32, seed: u64, anchor: Option<(f32, f32)>) {
    // a sticker with its own shape leaves clean plastic: no glue patches, no fibres on it
    let clean = anchor.is_some();
    let (fw, fh) = (face.w as i32, face.h as i32);
    let (c, n, m) = corner_frame(rect, corner, seed, anchor);
    let size = size * (0.8 + 0.5 * hash(seed ^ 81, 0, 0));
    let paper = [244.0f32, 241.0, 233.0];
    let line = |q: f32| size * (1.0 + 0.45 * (noise(seed ^ 82, q, 3.0, 26.0) - 0.5) + 0.18 * (noise(seed ^ 83, q, 7.0, 9.0) - 0.5)) + 0.9 * (noise(seed ^ 84, q, 1.0, 2.2) - 0.5);
    let band = |q: f32, x: f32, y: f32| 2.2 + 8.0 * smooth(0.30, 0.85, noise(seed ^ 85, q, 5.0, 13.0)) + 1.6 * (noise(seed ^ 86, x, y, 2.0) - 0.5);
    let reach = (size * 2.2 + 12.0) as i32;
    let (cx, cy) = (c.0 as i32, c.1 as i32);
    for y in cy - reach..=cy + reach {
        for x in cx - reach..=cx + reach {
            if x < 0 || y < 0 || x >= fw || y >= fh || !on(x, y) {
                continue;
            }
            let i = ((y * fw + x) * 4) as usize;
            let print = [worn[i] as f32, worn[i + 1] as f32, worn[i + 2] as f32];
            let under = bare_at(face, x, y);
            let mut acc = [0.0f32; 3];
            let mut changed = false;
            for sy in 0..3 {
                for sx in 0..3 {
                    let (gx, gy) = (x as f32 + (sx as f32 + 0.5) / 3.0, y as f32 + (sy as f32 + 0.5) / 3.0);
                    let (px, py) = (gx - c.0, gy - c.1);
                    let (t, q) = (px * n.0 + py * n.1, px * m.0 + py * m.1);
                    let d = t - line(q);
                    let col = if d < 0.0 {
                        changed = true;
                        // the cart; the paper's edge shades it, glue stays in patches near it
                        let (sx2, sy2) = (px - 1.2, py - 1.2);
                        let d2 = sx2 * n.0 + sy2 * n.1 - line(sx2 * m.0 + sy2 * m.1);
                        let shade = if d2 >= 0.0 { 0.80 } else { 1.0 - 0.08 * (-(-d) / 2.0).exp() };
                        let glue = if clean { 0.0 } else { smooth(0.58, 0.80, noise(seed ^ 87, gx, gy, 4.0)) * (d / 7.0).exp() * 0.30 };
                        let fibre = if !clean && d > -1.3 && noise(seed ^ 88, gx, gy, 0.9) > 0.66 { 0.55 } else { 0.0 };
                        let mut v = under.map(|v| v * shade);
                        for k in 0..3 {
                            v[k] += ([214.0, 211.0, 202.0][k] - v[k]) * glue;
                            v[k] += (paper[k] - v[k]) * fibre;
                        }
                        v
                    } else if d < band(q, gx, gy) {
                        changed = true;
                        // white paper where the print peeled off, with its fibre
                        let f = 0.955 + 0.045 * noise(seed ^ 89, gx, gy, 1.3);
                        let edge = if d < 0.7 { 0.93 } else { 1.0 };
                        paper.map(|v| v * f * edge)
                    } else {
                        // the peeled print's edge lifts a hair: a faint shadow on it
                        let b = band(q, gx, gy);
                        let lip = if d < b + 1.2 { 0.90 } else { 1.0 };
                        if lip < 1.0 {
                            changed = true;
                        }
                        print.map(|v| v * lip)
                    };
                    for k in 0..3 {
                        acc[k] += col[k] / 9.0;
                    }
                }
            }
            if changed {
                for k in 0..3 {
                    face.rgba[i + k] = acc[k].round().clamp(0.0, 255.0) as u8;
                }
            }
        }
    }
}

/// Wear of a cd (level 0..=3): fine circular scratches from the tray, a few short stray ones,
/// and from level 2 a haze of faint swirls; light catches each scratch most where it runs
/// across the light, as on a real disc. Drawn anti-aliased and thin, over the print, never
/// into the hole. The same seed gives the same marks.
pub fn wear_disc(face: &mut CartFace, level: u8, black: bool, seed: u64) {
    let (arcs, strays, haze) = match level.min(3) {
        0 => return,
        1 => (9, 4, 0),
        2 => (24, 9, 40),
        _ => (46, 18, 110),
    };
    let (w, h) = (face.w as usize, face.h as usize);
    let c = w as f32 / 2.0;
    let r_out = c * 0.97;
    let light = -2.35f32; // from the top left
    let mut lit = vec![0.0f32; w * h];
    let mut dark = vec![0.0f32; w * h];
    // One stroke: a polyline with a soft thin profile, thinner and fainter towards its ends.
    let mut stroke = |pts: &[(f32, f32)], width: f32, peak: f32, bright: f32| {
        let n = pts.len();
        for s in 0..n - 1 {
            let (a, b) = (pts[s], pts[s + 1]);
            let t = (s as f32 + 0.5) / (n - 1) as f32;
            let taper = (4.0 * t * (1.0 - t)).sqrt().clamp(0.0, 1.0);
            let pad = width + 1.5;
            let (x0, x1) = ((a.0.min(b.0) - pad).floor().max(0.0) as usize, (a.0.max(b.0) + pad).ceil().min(w as f32 - 1.0) as usize);
            let (y0, y1) = ((a.1.min(b.1) - pad).floor().max(0.0) as usize, (a.1.max(b.1) + pad).ceil().min(h as f32 - 1.0) as usize);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let l2 = (dx * dx + dy * dy).max(1e-6);
            for y in y0..=y1 {
                for x in x0..=x1 {
                    let (px, py) = (x as f32 + 0.5 - a.0, y as f32 + 0.5 - a.1);
                    let u = ((px * dx + py * dy) / l2).clamp(0.0, 1.0);
                    let d = ((px - u * dx).powi(2) + (py - u * dy).powi(2)).sqrt();
                    let cov = (1.0 - d / (width * taper + 0.35)).clamp(0.0, 1.0);
                    let k = cov * cov * (3.0 - 2.0 * cov) * peak * taper;
                    let i = y * w + x;
                    lit[i] = lit[i].max(k * bright);
                    dark[i] = dark[i].max(k * (1.0 - bright));
                }
            }
        }
    };
    let tau = std::f32::consts::TAU;
    let swirl = |n: i64, salt: u64, rmin: f32, rmax: f32, span: f32| -> (Vec<(f32, f32)>, f32) {
        let r = c * (rmin + (rmax - rmin) * hash(seed ^ salt, n, 0));
        let a0 = hash(seed ^ salt, n, 1) * tau;
        let sweep = span * (0.3 + 0.7 * hash(seed ^ salt, n, 2));
        let wob = 0.6 + 1.2 * hash(seed ^ salt, n, 3);
        let ph = hash(seed ^ salt, n, 4) * tau;
        let steps = ((r * sweep / 3.0) as usize).clamp(8, 160);
        let pts = (0..=steps)
            .map(|s| {
                let t = s as f32 / steps as f32;
                let a = a0 + sweep * t;
                let rr = r + wob * (t * 5.0 + ph).sin() + wob * 0.5 * (t * 13.0 + ph * 2.0).sin();
                (c + rr * a.cos(), c + rr * a.sin())
            })
            .collect();
        // Brightest where the scratch runs across the light.
        let mid = a0 + sweep / 2.0;
        (pts, (mid - light).cos().abs())
    };
    for n in 0..arcs {
        let (pts, side) = swirl(n, 21, 0.30, 0.94, 1.2);
        let peak = 0.30 + 0.35 * hash(seed ^ 22, n, 0);
        let width = 0.45 + 0.5 * hash(seed ^ 22, n, 1);
        stroke(&pts, width, peak, 0.25 + 0.75 * side);
    }
    for n in 0..strays {
        let x = c + (hash(seed ^ 23, n, 0) - 0.5) * 1.5 * r_out;
        let y = c + (hash(seed ^ 23, n, 1) - 0.5) * 1.5 * r_out;
        let a = hash(seed ^ 23, n, 2) * tau;
        let len = 10.0 + 38.0 * hash(seed ^ 23, n, 3);
        let bend = (hash(seed ^ 23, n, 4) - 0.5) * 0.5;
        let pts: Vec<(f32, f32)> = (0..=8)
            .map(|s| {
                let t = s as f32 / 8.0;
                let a = a + bend * t;
                (x + a.cos() * len * t, y + a.sin() * len * t)
            })
            .collect();
        let across = ((a - light).sin()).abs();
        stroke(&pts, 0.4 + 0.3 * hash(seed ^ 23, n, 5), 0.28 + 0.3 * hash(seed ^ 23, n, 6), 0.25 + 0.75 * across);
    }
    for n in 0..haze {
        let (pts, side) = swirl(n, 24, 0.26, 0.97, 2.6);
        stroke(&pts, 0.35, 0.07 + 0.08 * hash(seed ^ 25, n, 0), 0.2 + 0.8 * side);
    }
    for (i, px) in face.rgba.chunks_exact_mut(4).enumerate() {
        if px[3] == 0 || (lit[i] <= 0.0 && dark[i] <= 0.0) {
            continue;
        }
        let (hi, lo): ([f32; 3], [f32; 3]) = if black { ([205.0, 207.0, 212.0], [0.0; 3]) } else { ([255.0; 3], [70.0, 72.0, 78.0]) };
        let (a, d) = (lit[i].min(0.85), if black { 0.0 } else { dark[i].min(0.6) });
        for k in 0..3 {
            let v = px[k] as f32;
            let v = v + (hi[k] - v) * a;
            px[k] = (v + (lo[k] - v) * d).round().clamp(0.0, 255.0) as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(w: u32, h: u32) -> CartFace {
        CartFace { rgba: [60, 70, 80, 255].repeat((w * h) as usize), w, h }
    }

    #[test]
    fn level_zero_changes_nothing() {
        let mut f = flat(60, 80);
        let before = f.rgba.clone();
        wear_plastic(&mut f, 0, 1, None);
        wear_label(&mut f, (10, 10, 40, 30), 0, 1, None);
        assert_eq!(f.rgba, before);
    }

    #[test]
    fn wear_is_fixed_per_seed_and_grows() {
        let run = |level, seed| {
            let mut f = flat(90, 100);
            wear_plastic(&mut f, level, seed, None);
            wear_label(&mut f, (15, 20, 60, 40), level, seed, None);
            f.rgba
        };
        assert_eq!(run(3, 5), run(3, 5));
        assert_ne!(run(3, 5), run(3, 6));
        let diff = |a: &[u8]| a.iter().zip(flat(90, 100).rgba).filter(|(x, y)| **x != *y).count();
        assert!(diff(&run(1, 5)) < diff(&run(3, 5)));
    }
}
