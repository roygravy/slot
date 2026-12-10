//! The PlayStation's cd: a round face, bare silver rim, the print, the hub and its hole. Drawn
//! in code at 3x3 samples per pixel, so the edges are smooth at any size (Roy: no pixelated
//! graphics). The hole counts as outside the silhouette, so glow, rim light and shadow follow it.

use std::sync::OnceLock;

use crate::text;

/// The cd's box on the shelf: between an NES and an SNES cart in width.
pub const DISC_D: u32 = 336;
/// The print's own picture is kept at this size (the label's, slot-labels), and sampled straight
/// into the face: one resampling step, so a thin printed ring comes out round.
pub const ART_D: u32 = 360;
/// The silver rim, 2.5 mm of a 120 mm disc.
const RIM: f32 = 2.5 / 60.0;
/// The hole, 15 mm of 120.
const HOLE: f32 = 15.0 / 120.0;
/// The hub's stacking ring, 33 mm of 120.
const N: usize = 3;
/// Samples per side on a pixel the face changes in.
const EDGE_N: usize = 8;
/// Every radius, in face radii, where the face's colour changes.
const BANDS: [f32; 13] = [HOLE, HOLE + 0.012, 0.232, 0.240, 0.275, SILVER_IN - 0.005, SILVER_IN, 1.0 - RIM, SILVER_OUT, SILVER_OUT + 0.005, 0.975, 1.0, 1.2];

const PRINT_PNG: &[u8] = include_bytes!("../../../assets/ps_cdr_print.png");

/// The blank PlayStation CD-R's print (`tools/carts/ps_cdr_print.py`), DISC_D square, straight alpha.
fn cdr_print() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    P.get_or_init(|| {
        let (rgba, w, h) = crate::art::decode_png_bytes(PRINT_PNG).expect("the CD-R print decodes");
        assert_eq!((w, h), (DISC_D, DISC_D));
        rgba
    })
}

/// The title's line (the print's first field), turned with the print.
const TITLE_ANGLE: f32 = 0.0;
/// The blank CD-R's silver runs from the hub out to a few mm short of the edge (Roy's photo).
const SILVER_IN: f32 = 0.342;
const SILVER_OUT: f32 = 0.951;

/// A cd is about 1 mm thick (Roy): 3 px of edge at this scale, seen below the face and on the
/// hole's far wall, the face lifted by as much.
const THICK: f32 = 3.0;

/// Distance from the face's middle, in face radii, and the angle.
fn dist(fx: f32, fy: f32) -> (f32, f32) {
    let m = DISC_D as f32 / 2.0;
    let rf = m - THICK / 2.0;
    let (dx, dy) = (fx - m, fy - (m - THICK / 2.0));
    ((dx * dx + dy * dy).sqrt() / rf, dy.atan2(dx))
}

/// The same for the underside, THICK lower: where it shows past the face, that is the edge.
fn under(fx: f32, fy: f32) -> f32 {
    let m = DISC_D as f32 / 2.0;
    let rf = m - THICK / 2.0;
    let (dx, dy) = (fx - m, fy - (m + THICK / 2.0));
    (dx * dx + dy * dy).sqrt() / rf
}

fn solid(r: f32) -> bool {
    (HOLE..=1.0).contains(&r)
}

/// Coverage of the cd's silhouette, hole cut out.
pub fn disc_mask() -> &'static [u8] {
    static MASK: OnceLock<Vec<u8>> = OnceLock::new();
    MASK.get_or_init(|| {
        let d = DISC_D as usize;
        let mut out = vec![0u8; d * d];
        for y in 0..d {
            for x in 0..d {
                let cover = |fx: f32, fy: f32| solid(dist(fx, fy).0) || solid(under(fx, fy));
                let at = |i: usize, n: usize| (i as f32 + 0.5) / n as f32;
                let first = cover(x as f32 + at(0, N), y as f32 + at(0, N));
                let flat = (0..N).all(|j| (0..N).all(|i| cover(x as f32 + at(i, N), y as f32 + at(j, N)) == first));
                let n = if flat { N } else { EDGE_N };
                let mut c = 0;
                for j in 0..n {
                    for i in 0..n {
                        if cover(x as f32 + at(i, n), y as f32 + at(j, n)) {
                            c += 1;
                        }
                    }
                }
                out[y * d + x] = (c * 255 / (n * n)) as u8;
            }
        }
        out
    })
}

/// A fixed noise in 0..1 per point, for the plastic's and the ink's grain.
fn grain(x: f32, y: f32) -> f32 {
    let mut h = (x * 4.0) as u32 ^ ((y * 4.0) as u32).wrapping_mul(0x9E37_79B9);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h & 0xFFFF) as f32 / 65535.0
}

fn silver(r: f32, ang: f32) -> f32 {
    let k = ((r - (1.0 - RIM)) / RIM).clamp(0.0, 1.0);
    150.0 + 55.0 * (2.0 * ang + 0.5).cos().powi(2) + 20.0 * (6.0 * ang).cos().powi(8) - 25.0 * k.powi(4)
}

/// Where the picture's own hole lies from its middle, in its pixels (0 when it has none).
fn hole_offset(a: &[u8], d: usize) -> (f32, f32) {
    let m = d as f32 / 2.0;
    let (mut sx, mut sy, mut n) = (0.0_f32, 0.0_f32, 0.0_f32);
    for y in 0..d {
        for x in 0..d {
            let (dx, dy) = (x as f32 + 0.5 - m, y as f32 + 0.5 - m);
            if dx * dx + dy * dy < (0.2 * m) * (0.2 * m) && a[(y * d + x) * 4 + 3] < 128 {
                sx += dx;
                sy += dy;
                n += 1.0;
            }
        }
    }
    if n < 20.0 {
        return (0.0, 0.0);
    }
    let (ox, oy) = (sx / n, sy / n);
    if ox.abs() > 4.0 || oy.abs() > 4.0 { (0.0, 0.0) } else { (ox, oy) }
}

/// The picture at (`u`, `v`) in its pixels, bilinear, edges held.
fn art_px(a: &[u8], d: usize, u: f32, v: f32) -> [f32; 4] {
    let (u, v) = ((u - 0.5).clamp(0.0, d as f32 - 1.001), (v - 0.5).clamp(0.0, d as f32 - 1.001));
    let (x0, y0) = (u as usize, v as usize);
    let (fx, fy) = (u - x0 as f32, v - y0 as f32);
    // Premultiplied, so a clear pixel's colour does not bleed into the print's edge as a halo.
    let at = |x: usize, y: usize, q: usize| {
        let al = a[(y * d + x) * 4 + 3] as f32 / 255.0;
        if q == 3 { a[(y * d + x) * 4 + 3] as f32 } else { a[(y * d + x) * 4 + q] as f32 * al }
    };
    let mut out = [0.0; 4];
    for q in 0..4 {
        out[q] = at(x0, y0, q) * (1.0 - fx) * (1.0 - fy) + at(x0 + 1, y0, q) * fx * (1.0 - fy) + at(x0, y0 + 1, q) * (1.0 - fx) * fy + at(x0 + 1, y0 + 1, q) * fx * fy;
    }
    if out[3] > 0.0 {
        for q in 0..3 {
            out[q] = out[q] * 255.0 / out[3];
        }
    }
    out
}

/// The cd with its print: `art` is a square picture the size of the box (a printed disc),
/// otherwise a plain CD-R with `title` in marker on its Title line. `black`: a disc of black
/// plastic all through, its print the silver one's turned over (Roy 3-dec).
pub fn disc_face(art: Option<&[u8]>, title: &str, ink: Option<[u8; 3]>, black: bool, seed: u64) -> Vec<u8> {
    let d = DISC_D as usize;
    let title_cov = match (art, text::marker_font()) {
        (None, Some(font)) if !title.is_empty() => {
            let (bw, bh) = ((DISC_D as f32 * 0.41) as u32, (DISC_D as f32 * 0.075) as u32);
            let max_px = DISC_D as f32 * 0.06;
            let mut layout = text::fit_box(font, title, bw as f32, bh as f32, 1, max_px, 8.0);
            layout.tracking = 0.0;
            Some((bw, bh, text::marker_coverage(bw, bh, &layout, seed)))
        }
        _ => None,
    };
    // The tick in the PlayStation box, in the same marker as the title.
    let tick = match (art, text::marker_font()) {
        (None, Some(font)) => {
            let n = 15_u32;
            let layout = text::fit_box(font, "X", n as f32, n as f32, 1, n as f32 * 1.25, 4.0);
            Some((n, text::marker_coverage(n, n, &layout, seed ^ 0x5a)))
        }
        _ => None,
    };
    // The box sits on the Title line, right of its label (Roy's photo).
    let (sin, cos) = TITLE_ANGLE.to_radians().sin_cos();
    let half = DISC_D as f32 / 2.0;
    let (tcx, tcy) = (half + 0.10 * half, half - 0.648 * half);
    let ink = ink.unwrap_or(if black { [184, 184, 190] } else { [40, 40, 46] });
    let ad = art.map_or(d, |a| ((a.len() / 4) as f32).sqrt().round() as usize);
    let art_off = art.map_or((0.0, 0.0), |a| hole_offset(a, ad));
    let mut out = vec![0u8; d * d * 4];
    // One sample's colour and cover, added into `acc`.
    let shade = |fx: f32, fy: f32, acc: &mut [f32; 4]| {
            let (r, ang) = dist(fx, fy);
            if !solid(r) {
                // The edge: clear plastic seen side on, under the face and on the hole's
                // far wall.
                let u = under(fx, fy);
                if solid(u) {
                    let (c, al) = match (black, r < HOLE) {
                        // a black disc is black all through: its edge too
                        (true, true) => ([10.0, 10.0, 12.0], 0.97),
                        (true, false) => ([48.0, 48.0, 54.0], 0.98),
                        (false, true) => ([84.0, 86.0, 92.0], 0.85),
                        (false, false) => ([118.0, 120.0, 126.0], 0.9),
                    };
                    for q in 0..3 {
                        acc[q] += c[q] * al;
                    }
                    acc[3] += al;
                }
                return;
            }
            let mut c: [f32; 3];
            let mut al = 1.0_f32;
            if art.is_none() {
                // A blank PlayStation CD-R, measured off Roy's photo: cool metallic silver
                // with a bright diagonal streak, the print, a clear hub and a clear rim.
                // Light from the top left: 1 where a surface faces it, -1 away.
                let l = (ang + 2.356).cos();
                let g = grain(fx, fy) - 0.5;
                let reach = ((r - 0.2) * 2.5).clamp(0.0, 1.0);
                // fine concentric tooling marks, only seen where the light catches
                let rings = (r * 900.0 + 3.0 * (r * 37.0).sin()).sin();
                let sheen = (2.0 * ang - 0.6).cos() * 34.0 + (4.0 * ang + 1.0).cos() * 8.0;
                if black {
                    // Glossy black: a soft bow-tie of reflected light across the face, a broad
                    // glow toward the light, a cool tint in the reflection, fine grain.
                    let bow = (2.0 * ang - 0.6).cos().max(0.0).powi(5) * reach;
                    let b = 4.0 + 34.0 * bow * (0.88 + 0.12 * rings) + 9.0 * l.max(0.0).powi(2) * reach + 2.0 * g;
                    c = [b * 0.94, b * 0.97, b * 1.08 + 1.0];
                } else {
                    let base = 176.0 + sheen * reach - 16.0 * r.powi(4) + 9.0 * l * reach + 2.5 * rings * reach + 3.0 * g;
                    c = [base - 3.0, base, base + 4.0];
                }
                if r > SILVER_OUT {
                    // The rim, a few mm of bare plastic with a rounded edge: the side toward the
                    // light catches it, the far side falls dark.
                    if black {
                        let k = if r > 0.975 { 10.0 + 70.0 * l.max(0.0).powi(3) } else { 7.0 + 14.0 * l.max(0.0) };
                        c = [k, k, k + 2.0];
                        al = 0.98;
                    } else {
                        c = [206.0 + 30.0 * l, 208.0 + 30.0 * l, 212.0 + 30.0 * l];
                        al = 0.28;
                        if r > 0.975 {
                            let k = 120.0 + 90.0 * l.max(0.0).powi(2) - 30.0 * (-l).max(0.0);
                            c = [k, k + 2.0, k + 6.0];
                            al = 0.6;
                        }
                        if r < SILVER_OUT + 0.005 {
                            c = [96.0, 96.0, 102.0];
                            al = 0.85;
                        }
                    }
                } else if r < SILVER_IN {
                    // The hub, its stacking ring raised: lit on the near side, shaded on the far.
                    let ring = (r - 0.236).abs() < 0.006;
                    let step = r > SILVER_IN - 0.006;
                    if black {
                        let k = if ring { 22.0 + 34.0 * l } else if step { 12.0 + 30.0 * (-l).max(0.0) } else { 8.0 + 10.0 * l.max(0.0).powi(2) + 1.5 * g };
                        c = [k * 0.96, k, k * 1.06 + 1.0];
                        al = 0.97;
                    } else if step {
                        c = [110.0 + 40.0 * (-l), 110.0 + 40.0 * (-l), 116.0 + 40.0 * (-l)];
                        al = 0.9;
                    } else if r > 0.275 {
                        c = [176.0 + 14.0 * l, 178.0 + 14.0 * l, 182.0 + 14.0 * l];
                        al = 0.45;
                    } else {
                        c = [226.0, 228.0, 232.0];
                        al = 0.6;
                        if ring {
                            c = [168.0 + 46.0 * l, 170.0 + 46.0 * l, 176.0 + 46.0 * l];
                            al = 0.85;
                        }
                    }
                } else {
                    // The print: matte screen ink, no gloss, a slight fall-off from the light
                    // and its own grain; the ink stands a hair proud, so it throws a faint
                    // shadow down to the right.
                    let at = |x: f32, y: f32| ((y as usize).min(d - 1) * d + (x as usize).min(d - 1)) * 4;
                    let pr = cdr_print();
                    let k = at(fx, fy);
                    let pa = pr[k + 3] as f32 / 255.0;
                    let behind = pr[at((fx - 1.0).max(0.0), (fy - 1.0).max(0.0)) + 3] as f32 / 255.0;
                    let lift = 1.0 + 0.05 * l * r + 0.025 * g;
                    let shadow = (behind - pa).max(0.0) * if black { 0.0 } else { 0.14 };
                    for q in 0..3 {
                        let pv = if black { 190.0 - pr[k + q] as f32 * 0.80 } else { pr[k + q] as f32 };
                        c[q] = (c[q] * (1.0 - shadow)) * (1.0 - pa) + pv * lift * pa;
                    }
                }
                if let Some((n, cov)) = &tick {
                    let (tx, ty) = (fx - 143.5 + *n as f32 / 2.0, fy - 291.4 + *n as f32 / 2.0);
                    if tx >= 0.0 && ty >= 0.0 && (tx as u32) < *n && (ty as u32) < *n {
                        let a = cov[(ty as u32 * n + tx as u32) as usize] as f32 / 255.0 * 0.92;
                        for q in 0..3 {
                            c[q] = c[q] * (1.0 - a) + ink[q] as f32 * a;
                        }
                    }
                }
                if let Some((bw, bh, cov)) = &title_cov {
                    // into the box's own frame: turn back by the print's angle
                    let (dx, dy) = (fx - tcx, fy - tcy);
                    let (tx, ty) = (dx * cos - dy * sin + *bw as f32 / 2.0, dx * sin + dy * cos + *bh as f32 - 3.0);
                    if tx >= 0.0 && ty >= 0.0 && (tx as u32) < *bw && (ty as u32) < *bh {
                        let a = cov[(ty as u32 * bw + tx as u32) as usize] as f32 / 255.0 * 0.92;
                        for q in 0..3 {
                            c[q] = c[q] * (1.0 - a) + ink[q] as f32 * a;
                        }
                    }
                }
            } else if r > 1.0 - RIM {
                if black {
                    let l = (ang + 2.356).cos();
                    let k = if r > 0.975 { 10.0 + 70.0 * l.max(0.0).powi(3) } else { 7.0 + 14.0 * l.max(0.0) };
                    c = [k, k, k + 2.0];
                } else {
                    let s = silver(r, ang);
                    c = [s, s, s + 4.0];
                }
            } else {
                let sheen = 14.0 * (2.0 * ang - 0.6).cos().max(0.0).powi(8) * ((r - 0.3) * 2.0).clamp(0.0, 1.0);
                let base = 236.0 - 14.0 * r.powi(3) - 4.0 * (fx / d as f32 * 2.0 - 1.0);
                c = [base, base, base + 3.0];
                if black {
                    // the black plastic wherever the picture leaves it bare
                    let l = (ang + 2.356).cos();
                    let reach = ((r - 0.2) * 2.5).clamp(0.0, 1.0);
                    let bow = (2.0 * ang - 0.6).cos().max(0.0).powi(5) * reach;
                    let b = 4.0 + 34.0 * bow + 9.0 * l.max(0.0).powi(2) * reach + 2.0 * (grain(fx, fy) - 0.5);
                    c = [b * 0.94, b * 0.97, b * 1.08 + 1.0];
                }
                if let Some(a) = art {
                    // The picture covers the face (not the box, which reaches THICK lower),
                    // centred on its own hole.
                    let rf = d as f32 / 2.0 - THICK / 2.0;
                    let (u, v) = ((fx - (half - rf)) / (2.0 * rf) * ad as f32 + art_off.0, (fy - (half - THICK / 2.0 - rf)) / (2.0 * rf) * ad as f32 + art_off.1);
                    let mut p = art_px(a, ad, u, v);
                    if p[3] < 250.0 && r > 0.6 {
                        // The picture's own edge, ragged and short of the rim: take the colour a
                        // little further in, so the print runs on under the rim.
                        let (cx, cy) = (ad as f32 / 2.0 + art_off.0, ad as f32 / 2.0 + art_off.1);
                        let (dx, dy) = (u - cx, v - cy);
                        let len = (dx * dx + dy * dy).sqrt().max(1.0);
                        for k in 1..=16 {
                            let back = art_px(a, ad, u - dx / len * k as f32, v - dy / len * k as f32);
                            if back[3] >= 250.0 {
                                p = back;
                                break;
                            }
                        }
                    }
                    let al = p[3] / 255.0;
                    for q in 0..3 {
                        c[q] = c[q] * (1.0 - al) + p[q] * al;
                    }
                    for q in c.iter_mut() {
                        *q += sheen * 2.8;
                    }
                }
            }
            // The hole's edge.
            if r < HOLE + 0.012 {
                let l = (ang + 2.356).cos();
                let k = if black { 14.0 + 40.0 * (-l).max(0.0) } else { 104.0 + 50.0 * (-l) };
                c = [k, k, k + 6.0];
                al = 0.8;
            }
            for q in 0..3 {
                acc[q] += c[q].clamp(0.0, 255.0) * al;
            }
            acc[3] += al;

    };
    // Where the face changes (rim, hole, bands, the edge under the face) a pixel is sampled 8x8,
    // else 3x3: the circles then have 64 steps of cover instead of 9 and no longer look choppy.
    let band = |fx: f32, fy: f32| -> usize {
        let r = dist(fx, fy).0;
        BANDS.iter().filter(|&&t| r > t).count() * 2 + solid(under(fx, fy)) as usize
    };
    for y in 0..d {
        for x in 0..d {
            let mut acc = [0f32; 4];
            let at = |i: usize, n: usize| (i as f32 + 0.5) / n as f32;
            let first = band(x as f32 + at(0, N), y as f32 + at(0, N));
            let flat = (0..N).all(|j| (0..N).all(|i| band(x as f32 + at(i, N), y as f32 + at(j, N)) == first));
            let (n, area) = if flat { (N, (N * N) as f32) } else { (EDGE_N, (EDGE_N * EDGE_N) as f32) };
            for j in 0..n {
                for i in 0..n {
                    shade(x as f32 + at(i, n), y as f32 + at(j, n), &mut acc);
                }
            }
            if acc[3] > 0.0 {
                let o = (y * d + x) * 4;
                for q in 0..3 {
                    out[o + q] = (acc[q] / acc[3]) as u8;
                }
                out[o + 3] = (acc[3] * 255.0 / area) as u8;
            }
        }
    }
    bleed(&mut out, d);
    out
}

/// A plain disc with no title: the template other parts of the cart code treat as its paint.
pub fn blank_face() -> &'static [u8] {
    static BLANK: OnceLock<Vec<u8>> = OnceLock::new();
    BLANK.get_or_init(|| disc_face(None, "", None, false, 0))
}

/// Clear pixels take the colour of the covered ones beside them (two pixels deep), so the
/// shelf's smooth scaling blends the cd's edge and its hole with the cd and not with black.
fn bleed(px: &mut [u8], d: usize) {
    let mut have: Vec<bool> = px.chunks_exact(4).map(|p| p[3] != 0).collect();
    for _ in 0..2 {
        let src = px.to_vec();
        let was = have.clone();
        for y in 0..d {
            for x in 0..d {
                if was[y * d + x] {
                    continue;
                }
                let (mut sum, mut n) = ([0u32; 3], 0u32);
                for (nx, ny) in [(x.wrapping_sub(1), y), (x + 1, y), (x, y.wrapping_sub(1)), (x, y + 1)] {
                    if nx < d && ny < d && was[ny * d + nx] {
                        for q in 0..3 {
                            sum[q] += src[(ny * d + nx) * 4 + q] as u32;
                        }
                        n += 1;
                    }
                }
                if n > 0 {
                    have[y * d + x] = true;
                    for q in 0..3 {
                        px[(y * d + x) * 4 + q] = (sum[q] / n) as u8;
                    }
                }
            }
        }
    }
}
