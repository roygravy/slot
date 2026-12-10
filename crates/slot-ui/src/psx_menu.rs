//! The PlayStation's in-game menu after its own system screens (Roy 28-nov: the console's
//! Memory Card and CD Player menus): a deep blue ground lit in its middle, shaded balls in two
//! corners, the head in a lined box top right, white letters with a dark shadow, and the
//! chosen line on a splash of rainbow paint. Painted into the game's frame at the canvas's
//! own resolution, so the TV's look goes over it as over the game.

use std::sync::OnceLock;

use crate::console_menu::{fit, share, tier, AchEntry, AchMenu, AchSum, ConsoleMarks, ConsoleMenu, Rgb, TAB_ACH_LIST, TAB_ACH_ONE};

static FONT: OnceLock<fontdue::Font> = OnceLock::new();

fn font() -> &'static fontdue::Font {
    FONT.get_or_init(|| {
        fontdue::Font::from_bytes(include_bytes!("../assets/psx.ttf") as &[u8], fontdue::FontSettings::default())
            .expect("psx.ttf")
    })
}

struct Canvas<'a> {
    buf: &'a mut [u8],
    w: i32,
    h: i32,
}

impl Canvas<'_> {
    /// Lays `c` over the pixel at `a` (0..1).
    fn blend(&mut self, x: i32, y: i32, c: Rgb, a: f32) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h || a <= 0.0 {
            return;
        }
        let i = ((y * self.w + x) * 4) as usize;
        let a = a.min(1.0);
        for (k, v) in [c[2], c[1], c[0]].into_iter().enumerate() {
            let o = f32::from(self.buf[i + k]);
            self.buf[i + k] = (o + (f32::from(v) - o) * a).round() as u8;
        }
        self.buf[i + 3] = 0xff;
    }

    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb, a: f32) {
        for j in y..y + h {
            for i in x..x + w {
                self.blend(i, j, c, a);
            }
        }
    }
}

/// How wide `s` is at `px`.
fn measure(s: &str, px: f32) -> f32 {
    s.chars().map(|ch| font().metrics(ch, px).advance_width).sum()
}

/// A solid arrowhead pointing left or right, `h` tall, with the same shadow as the letters;
/// `x` its left edge, `cy` its centre line.
fn tri(cv: &mut Canvas, x: i32, cy: i32, h: i32, left: bool, ink: Rgb) {
    let wd = (h as f32 * 0.6).round() as i32;
    let off = (h as f32 / 11.0 * 1.3).round().max(2.0) as i32;
    for &(sh, colour, k) in &[(1, [6, 6, 40], 0.85f32), (0, ink, 1.0)] {
        for dx in 0..wd {
            let t = if left { dx as f32 / wd as f32 } else { 1.0 - dx as f32 / wd as f32 };
            let half = (h as f32 / 2.0) * t;
            let (lo, hi) = ((cy as f32 - half).round() as i32, (cy as f32 + half).round() as i32);
            for y in lo..=hi {
                cv.blend(x + dx + sh * off, y + sh * off, colour, k);
            }
        }
    }
}

/// White letters with the system screens' dark shadow, down and right; `x` the left edge,
/// `base` the baseline.
fn text(cv: &mut Canvas, x: f32, base: f32, s: &str, px: f32, ink: Rgb, shadow: bool) {
    let off = (px / 11.0).round().max(2.0) as i32;
    let passes: &[(i32, Rgb, f32)] = if shadow { &[(1, [6, 6, 40], 0.85), (0, ink, 1.0)] } else { &[(0, ink, 1.0)] };
    for &(sh, colour, k) in passes {
        let mut pen = x;
        for ch in s.chars() {
            let (m, bitmap) = font().rasterize(ch, px);
            let gx = pen.round() as i32 + m.xmin + sh * off;
            let gy = base.round() as i32 - m.height as i32 - m.ymin + sh * off;
            for row in 0..m.height {
                for col in 0..m.width {
                    let a = f32::from(bitmap[row * m.width + col]) / 255.0;
                    cv.blend(gx + col as i32, gy + row as i32, colour, a * k);
                }
            }
            pen += m.advance_width;
        }
    }
}

/// A small, cheap hash to a number 0..1, for the paint's ragged edge.
fn noise(x: i32, y: i32, seed: u32) -> f32 {
    let mut n = (x as u32).wrapping_mul(374_761_393) ^ (y as u32).wrapping_mul(668_265_263) ^ seed.wrapping_mul(2_246_822_519);
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    ((n ^ (n >> 16)) & 0xffff) as f32 / 65535.0
}

/// Smooth noise over cells `cell` wide.
fn smooth(x: f32, y: f32, cell: f32, seed: u32) -> f32 {
    let (fx, fy) = (x / cell, y / cell);
    let (ix, iy) = (fx.floor() as i32, fy.floor() as i32);
    let (tx, ty) = (fx - ix as f32, fy - iy as f32);
    let (sx, sy) = (tx * tx * (3.0 - 2.0 * tx), ty * ty * (3.0 - 2.0 * ty));
    let a = noise(ix, iy, seed) + (noise(ix + 1, iy, seed) - noise(ix, iy, seed)) * sx;
    let b = noise(ix, iy + 1, seed) + (noise(ix + 1, iy + 1, seed) - noise(ix, iy + 1, seed)) * sx;
    a + (b - a) * sy
}

fn hue(t: f32) -> Rgb {
    // Red, orange, yellow, green, cyan, violet: the splash's run from left to right.
    const STOPS: [Rgb; 6] = [[230, 30, 20], [250, 140, 0], [240, 230, 0], [40, 220, 40], [0, 220, 230], [200, 60, 230]];
    let t = t.clamp(0.0, 1.0) * (STOPS.len() - 1) as f32;
    let i = (t.floor() as usize).min(STOPS.len() - 2);
    let f = t - i as f32;
    [0, 1, 2].map(|k| (f32::from(STOPS[i][k]) + (f32::from(STOPS[i + 1][k]) - f32::from(STOPS[i][k])) * f) as u8)
}

/// The splash of paint behind a chosen line: ragged at its edges, specks flying off it, laid in
/// blocks of two canvas pixels as the console's low resolution drew it.
fn splash(cv: &mut Canvas, x: i32, y: i32, w: i32, h: i32, seed: u32) {
    let pad = 14;
    for by in ((y - pad) / 2)..((y + h + pad) / 2) {
        for bx in ((x - pad) / 2)..((x + w + pad) / 2) {
            let (px, py) = (bx * 2, by * 2);
            // Distance outside the core, as a share of the margin.
            let dx = ((x - px).max(px - (x + w)).max(0)) as f32 / pad as f32;
            let dy = ((y - py).max(py - (y + h)).max(0)) as f32 / pad as f32;
            let edge = (dx * dx + dy * dy).sqrt();
            let n = smooth(px as f32, py as f32, 9.0, seed) * 0.7 + noise(bx, by, seed) * 0.3;
            let lit = n > 0.32 + edge * 0.75;
            if !lit {
                continue;
            }
            let t = (px - x + pad) as f32 / (w + 2 * pad) as f32 + (smooth(px as f32, py as f32, 20.0, seed + 7) - 0.5) * 0.25;
            let c = hue(t);
            let a = if edge > 0.0 { 0.9 } else { 0.95 };
            cv.rect(px, py, 2, 2, c, a);
        }
    }
}

/// A ball lit from the top left, as on the system screens.
fn ball(cv: &mut Canvas, cx: f32, cy: f32, r: f32) {
    let (x0, x1) = ((cx - r).floor() as i32, (cx + r).ceil() as i32);
    let (y0, y1) = ((cy - r).floor() as i32, (cy + r).ceil() as i32);
    for y in y0..=y1 {
        for x in x0..=x1 {
            let (dx, dy) = ((x as f32 + 0.5 - cx) / r, (y as f32 + 0.5 - cy) / r);
            let d2 = dx * dx + dy * dy;
            if d2 > 1.0 {
                continue;
            }
            let dz = (1.0 - d2).sqrt();
            // Light from up left and in front; the rim falls to the deep blue.
            let l = ((-dx * 0.45 - dy * 0.55 + dz * 0.7) / 1.0).clamp(0.0, 1.0);
            let spec = l.powf(14.0) * 0.5;
            let k = l.powf(1.4);
            let c = [
                (14.0 + 108.0 * k + 120.0 * spec).min(255.0) as u8,
                (14.0 + 108.0 * k + 120.0 * spec).min(255.0) as u8,
                (60.0 + 180.0 * k + 40.0 * spec).min(255.0) as u8,
            ];
            let aa = ((1.0 - d2.sqrt()) * r).clamp(0.0, 1.0);
            cv.blend(x, y, c, aa);
        }
    }
}

/// The deep blue ground, lit in its middle, with the four balls; the game shows through faintly.
fn backdrop(cv: &mut Canvas, dim: u8) {
    let (w, h) = (cv.w, cv.h);
    let cover = 0.94 * f32::from(dim.max(45)) / 45.0;
    // The glow is the same every time: worked out once per size, not per painted frame.
    static GLOW: std::sync::Mutex<Option<((i32, i32), std::sync::Arc<Vec<[u8; 3]>>)>> = std::sync::Mutex::new(None);
    let glow = {
        let mut g = GLOW.lock().unwrap();
        match &*g {
            Some((size, v)) if *size == (w, h) => v.clone(),
            _ => {
                let (cx, cy) = (w as f32 * 0.52, h as f32 * 0.5);
                let reach = (cx * cx + cy * cy).sqrt();
                let mut v = Vec::with_capacity((w * h) as usize);
                for y in 0..h {
                    for x in 0..w {
                        let d = (((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt() / reach).min(1.0);
                        let k = (1.0 - d).powf(1.6);
                        v.push([(8.0 + 112.0 * k) as u8, (8.0 + 112.0 * k) as u8, (40.0 + 200.0 * k) as u8]);
                    }
                }
                let v = std::sync::Arc::new(v);
                *g = Some(((w, h), v.clone()));
                v
            }
        }
    };
    for y in 0..h {
        for x in 0..w {
            cv.blend(x, y, glow[(y * w + x) as usize], cover.min(0.94));
        }
    }
    // Two balls top left, two bottom right, clear of the lines.
    ball(cv, 72.0, 64.0, 50.0);
    ball(cv, 140.0, 104.0, 36.0);
    ball(cv, 560.0, 392.0, 60.0);
    ball(cv, 486.0, 420.0, 28.0);
}

/// A lined box, black at its left going to blue at its right, as the CD PLAYER box.
fn panel(cv: &mut Canvas, bx: i32, by: i32, bw: i32, bh: i32) {
    for i in 0..bw {
        let k = i as f32 / bw as f32;
        let c = [(4.0 + 46.0 * k) as u8, (4.0 + 46.0 * k) as u8, (16.0 + 150.0 * k) as u8];
        cv.rect(bx + i, by, 1, bh, c, 0.97);
    }
    for (i, c) in [[60, 60, 210], [60, 60, 210], [20, 20, 90], [70, 70, 200]].iter().enumerate() {
        let i = i as i32;
        cv.rect(bx + i, by + i, bw - 2 * i, 1, *c, 1.0);
        cv.rect(bx + i, by + bh - 1 - i, bw - 2 * i, 1, *c, 1.0);
        cv.rect(bx + i, by + i, 1, bh - 2 * i, *c, 1.0);
        cv.rect(bx + bw - 1 - i, by + i, 1, bh - 2 * i, *c, 1.0);
    }
}

/// The head split round its arrows: "L1 < NAME > R1" is drawn with solid arrowheads, not
/// the font's chevrons. Other heads come back whole.
fn head_parts(head: &str) -> Option<(&str, &str, &str)> {
    let (pre, rest) = head.split_once(" < ")?;
    let (name, post) = rest.split_once(" > ")?;
    Some((pre, name, post))
}

/// The head in its lined box, top right.
fn head_box(cv: &mut Canvas, head: &str) {
    if head.is_empty() {
        return;
    }
    let px = 34.0;
    let white = [255, 255, 255];
    let parts = head_parts(head);
    // An arrowhead is as high as a capital's two thirds and as wide as the font's chevron.
    let (ah, gap) = ((px * 0.62) as i32, 10);
    let aw = (ah as f32 * 0.6).round() as i32;
    let tw = match parts {
        Some((a, n, z)) => (measure(a, px) + measure(n, px) + measure(z, px)).ceil() as i32 + 2 * (aw + 2 * gap),
        None => measure(head, px).ceil() as i32,
    };
    let (bw, bh) = (tw + 48, 52);
    let (bx, by) = (cv.w - 54 - bw, 40);
    panel(cv, bx, by, bw, bh);
    let base = by + 39;
    match parts {
        Some((a, n, z)) => {
            let cy = base - (px * 0.36) as i32;
            let mut x = (bx + 24) as f32;
            text(cv, x, base as f32, a, px, white, true);
            x += measure(a, px) + gap as f32;
            tri(cv, x as i32, cy, ah, true, white);
            x += (aw + gap) as f32;
            text(cv, x, base as f32, n, px, white, true);
            x += measure(n, px) + gap as f32;
            tri(cv, x as i32, cy, ah, false, white);
            x += (aw + gap) as f32;
            text(cv, x, base as f32, z, px, white, true);
        }
        None => text(cv, (bx + 24) as f32, base as f32, head, px, white, true),
    }
}

/// A round grey plastic controller button with its letter pressed in; `cx`,`cy` its middle.
fn pad_button(cv: &mut Canvas, cx: f32, cy: f32, r: f32, ch: char) {
    // Shadow under it, then the disc: lit from up left, the rim darker.
    for (oy, a, rr) in [(2.5, 0.45, r + 1.0), (1.5, 0.3, r + 1.5)] {
        for y in (cy - rr - 2.0) as i32..=(cy + rr + 4.0) as i32 {
            for x in (cx - rr - 2.0) as i32..=(cx + rr + 2.0) as i32 {
                let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy - oy).powi(2)).sqrt();
                cv.blend(x, y, [4, 4, 30], a * (rr + 0.5 - d).clamp(0.0, 1.0));
            }
        }
    }
    for y in (cy - r - 1.0) as i32..=(cy + r + 1.0) as i32 {
        for x in (cx - r - 1.0) as i32..=(cx + r + 1.0) as i32 {
            let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
            let d = (dx * dx + dy * dy).sqrt();
            let aa = (r + 0.5 - d).clamp(0.0, 1.0);
            if aa <= 0.0 {
                continue;
            }
            let (nx, ny) = (dx / r, dy / r);
            let l = (0.62 - nx * 0.22 - ny * 0.3).clamp(0.0, 1.0);
            let rim = ((d / r - 0.78) / 0.22).clamp(0.0, 1.0);
            let v = (22.0 + 50.0 * l - 14.0 * rim).clamp(0.0, 255.0) as u8;
            cv.blend(x, y, [v, v, (v as f32 * 1.03).min(255.0) as u8], aa);
        }
    }
    // The letter in the controller's colours: A red, B blue, X green, Y pink.
    let ink = match ch { 'B' => [120, 150, 235], 'A' => [235, 80, 90], 'X' => [60, 190, 160], 'Y' => [220, 120, 205], _ => [190, 190, 200] };
    let px = r * 1.3;
    let w = measure(&ch.to_string(), px);
    text(cv, cx - w / 2.0, cy + px * 0.36, &ch.to_string(), px, ink, false);
}

/// Key hints: a letter (A, B, X, Y) becomes a grey button, the words after it follow.
/// The whole line is centred at `cx` on baseline `base`.
fn keys(cv: &mut Canvas, tab: &str, cx: f32, base: f32, px: f32, ink: Rgb) {
    let mut segs: Vec<(Option<char>, String)> = Vec::new();
    for t in tab.split_whitespace() {
        let mut it = t.chars();
        let one = match (it.next(), it.next()) { (Some(c), None) if c.is_ascii_alphabetic() => Some(c), _ => None };
        match (one, segs.last_mut()) {
            (Some(c), _) => segs.push((Some(c), String::new())),
            (None, Some(l)) => {
                if !l.1.is_empty() {
                    l.1.push(' ');
                }
                l.1.push_str(t);
            }
            (None, None) => segs.push((None, t.to_string())),
        }
    }
    let r = px * 0.72;
    let (gap, sep) = (8.0, 30.0);
    let width = |g: &(Option<char>, String)| {
        let b = if g.0.is_some() { r * 2.0 + gap } else { 0.0 };
        b + measure(&g.1, px)
    };
    let total: f32 = segs.iter().map(width).sum::<f32>() + sep * segs.len().saturating_sub(1) as f32;
    let mut x = cx - total / 2.0;
    for g in &segs {
        if let Some(c) = g.0 {
            pad_button(cv, x + r, base - px * 0.32, r, c);
            x += r * 2.0 + gap;
        }
        text(cv, x, base, &g.1.to_uppercase(), px, ink, true);
        x += measure(&g.1, px) + sep;
    }
}

/// The legend along the foot.
fn legend(cv: &mut Canvas, tab: &str) {
    keys(cv, tab, cv.w as f32 / 2.0, (cv.h - 26) as f32, 17.0, [220, 220, 255]);
}

/// A flat button of the CD Player: lit when chosen.
fn button(cv: &mut Canvas, x: i32, y: i32, w: i32, h: i32, on: bool) {
    let (fill, a) = if on { ([96, 96, 220], 0.95) } else { ([52, 52, 150], 0.85) };
    cv.rect(x, y, w, h, fill, a);
}

/// Letters wrapped to `maxw` at `px`.
/// `s` cut with "..." so that it is at most `maxw` pixels wide.
fn fit_px(s: &str, px: f32, maxw: f32) -> String {
    if measure(s, px) <= maxw {
        return s.to_string();
    }
    let mut t: String = s.to_string();
    while !t.is_empty() && measure(&format!("{t}..."), px) > maxw {
        t.pop();
    }
    format!("{}...", t.trim_end())
}

fn wrap_px(s: &str, px: f32, maxw: f32) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for word in s.split_whitespace() {
        match out.last_mut() {
            Some(l) if measure(&format!("{l} {word}"), px) <= maxw => {
                l.push(' ');
                l.push_str(word);
            }
            _ => out.push(word.to_string()),
        }
    }
    out
}

/// A progress bar: a lined box, filled in light blue.
fn bar(cv: &mut Canvas, x: i32, y: i32, w: i32, h: i32, frac: f32) {
    cv.rect(x, y, w, h, [225, 225, 255], 1.0);
    cv.rect(x + 2, y + 2, w - 4, h - 4, [10, 10, 60], 1.0);
    let fill = (((w - 8) as f32) * frac.clamp(0.0, 1.0)) as i32;
    cv.rect(x + 4, y + 4, fill, h - 8, [225, 225, 255], 1.0);
}

/// A badge (RGB, `n` x `n`) drawn `size` pixels wide, in a thin light frame.
fn badge(cv: &mut Canvas, x: i32, y: i32, size: i32, px: &[u8], n: i32) {
    cv.rect(x - 2, y - 2, size + 4, size + 4, [225, 225, 255], 1.0);
    if px.len() < (n * n * 3) as usize {
        cv.rect(x, y, size, size, [30, 30, 100], 1.0);
        return;
    }
    for j in 0..size {
        for i in 0..size {
            let o = (((j * n / size) * n + i * n / size) * 3) as usize;
            cv.blend(x + i, y + j, [px[o], px[o + 1], px[o + 2]], 1.0);
        }
    }
}

const BIG_H: i32 = 86;

/// The big Achievements button: its name and progress on a flat button, the chosen one on the paint.
fn big_button(cv: &mut Canvas, row: &crate::console_menu::MenuRow, sum: AchSum, on: bool, y: i32, now: u64) {
    let (x, w) = (54, cv.w - 108);
    button(cv, x, y, w, BIG_H, on);
    let ink = if row.dim { [150, 150, 200] } else { [255, 255, 255] };
    let px = 30.0;
    let base = y + 34;
    let label = row.label.to_uppercase();
    let lw = measure(&label, px).ceil() as i32;
    let total = sum.total.max(1);
    let pc = if sum.beaten { "BEATEN".to_string() } else { format!("{}%", sum.got * 100 / total) };
    if on {
        splash(cv, 58, base - 22 - 4, lw + 12, 32, 0x5eed);
    }
    text(cv, 64.0, base as f32, &label, px, ink, true);
    if row.busy {
        spinner(cv, (cv.w - 64) as f32 - 12.0, base as f32 - 10.0, 10.0, now, ink);
    } else if sum.total > 0 {
        text(cv, (cv.w - 64) as f32 - measure(&pc, px), base as f32, &pc, px, ink, true);
    }
    bar(cv, 64, y + 44, cv.w - 128, 14, sum.got as f32 / total as f32);
    let (l, r) = (format!("{} OF {}", sum.got, sum.total), format!("{}/{} PTS", sum.points, sum.points_total));
    text(cv, 64.0, (y + 78) as f32, &l, 19.0, ink, true);
    text(cv, (cv.w - 64) as f32 - measure(&r, 19.0), (y + 78) as f32, &r, 19.0, ink, true);
}

/// The achievements, list or one: flat CD Player buttons on the system screens' ground.
fn paint_ach(cv: &mut Canvas, m: &AchMenu) {
    let (w, h) = (cv.w, cv.h);
    let (x, bw) = (54, w - 108);
    let sum = m.sum;
    if !m.detail {
        head_box(cv, if m.todo { "ACHIEVEMENTS: TO EARN" } else { "ACHIEVEMENTS: ALL" });
        let (l, r) = if sum.mastered() {
            ("MASTERED".to_string(), String::new())
        } else {
            (format!("{}/{}", sum.got, sum.total), format!("{}/{} PTS", sum.points, sum.points_total))
        };
        text(cv, 64.0, 134.0, &l, 28.0, [255, 255, 255], true);
        let rw = if r.is_empty() { 0.0 } else { measure(&r, 24.0) + 14.0 };
        let bx = 64 + measure(&l, 28.0).ceil() as i32 + 16;
        let bwid = (w - 64 - rw as i32) - bx;
        bar(cv, bx, 116, bwid, 20, sum.got as f32 / sum.total.max(1) as f32);
        if !r.is_empty() {
            text(cv, (w - 64) as f32 - measure(&r, 24.0), 134.0, &r, 24.0, [255, 255, 255], true);
        }
        let n = m.shown.len();
        if n == 0 {
            let s = "ALL EARNED!";
            text(cv, (w as f32 - measure(s, 34.0)) / 2.0, 260.0, s, 34.0, [255, 255, 255], true);
            legend(cv, TAB_ACH_LIST);
            return;
        }
        let (top, ih) = (156, 58);
        let vis = (((h - 64 - top) / ih) as usize).clamp(1, 4).min(n);
        let first = m.sel.saturating_sub(vis / 2).min(n - vis);
        for r in 0..vis {
            let j = first + r;
            let a: &AchEntry = &m.entries[m.shown[j]];
            let y = top + ih * r as i32;
            let on = j == m.sel;
            button(cv, x, y, bw, ih - 6, on);
            badge(cv, x + 10, y + 3, 44, &a.badge32, 32);
            let ink = if a.got || on { [255, 255, 255] } else { [170, 170, 220] };
            let room = (bw - 64 - 120) as f32;
            let mut title = a.title.to_uppercase();
            while measure(&title, 25.0) > room && title.chars().count() > 3 {
                title.pop();
            }
            text(cv, (x + 68) as f32, (y + 24) as f32, &title, 25.0, ink, true);
            let line2 = if a.progress.is_empty() { tier(a.rarity).to_string() } else { a.progress.clone() };
            text(cv, (x + 68) as f32, (y + 44) as f32, &line2, 17.0, [200, 200, 245], true);
            let p = a.points.to_string();
            text(cv, (x + bw - 60) as f32 - measure(&p, 25.0), (y + 30) as f32, &p, 25.0, ink, true);
            // Earned: a ticked box; still to earn: an empty one.
            let (bx, by) = (x + bw - 46, y + 12);
            cv.rect(bx, by, 26, 26, [225, 225, 255], 1.0);
            cv.rect(bx + 2, by + 2, 22, 22, [10, 10, 60], 1.0);
            if a.got {
                cv.rect(bx + 5, by + 5, 16, 16, [225, 225, 255], 1.0);
            }
        }
        let cx = w / 2;
        for k in 0..6 {
            if first > 0 {
                cv.rect(cx - k - 1, top - 14 + k, 2 * k + 2, 1, [225, 225, 255], 1.0);
            }
            if first + vis < n {
                cv.rect(cx - (5 - k) - 1, top + ih * vis as i32 - 2 + k, 2 * (5 - k) + 2, 1, [225, 225, 255], 1.0);
            }
        }
        legend(cv, TAB_ACH_LIST);
        return;
    }
    let Some(&idx) = m.shown.get(m.sel) else { return };
    let a = &m.entries[idx];
    head_box(cv, &format!("ACHIEVEMENT {}/{}", m.sel + 1, m.shown.len()));
    let counter = !a.got && !a.progress.is_empty();
    let top = 112;
    let tl = wrap_px(&a.title.to_uppercase(), 30.0, (bw - 100) as f32);
    let th = 14 + 34 * tl.len().min(2) as i32;
    cv.rect(x, top, bw, 300, [52, 52, 150], 0.85);
    button(cv, x, top, bw, th, true);
    for (i, l) in tl.iter().take(2).enumerate() {
        text(cv, (x + 14) as f32, (top + 34 + 34 * i as i32) as f32, l, 30.0, [255, 255, 255], true);
    }
    let bx = x + bw - 46;
    cv.rect(bx, top + 10, 26, 26, [225, 225, 255], 1.0);
    cv.rect(bx + 2, top + 12, 22, 22, [96, 96, 220], 1.0);
    if a.got {
        cv.rect(bx + 5, top + 15, 16, 16, [225, 225, 255], 1.0);
    }
    let by = top + th + 16;
    badge(cv, x + 16, by, 96, &a.badge32, 32);
    let facts = [
        (format!("{} POINT{}", a.points, if a.points == 1 { "" } else { "S" }), 28.0, [255u8, 255, 255]),
        (if a.got { format!("EARNED {}", a.date) } else { "NOT YET EARNED".to_string() }, 24.0, [255, 255, 255]),
        (tier(a.rarity).to_string(), 21.0, [200, 200, 245]),
        (share(a.rarity), 21.0, [200, 200, 245]),
    ];
    for (i, (t, px, c)) in facts.iter().enumerate() {
        text(cv, (x + 136) as f32, (by + 26 + 24 * i as i32) as f32, &fit(&t.to_uppercase(), 34), *px, *c, true);
    }
    let ry = by + 96 + 14;
    cv.rect(x + 14, ry, bw - 28, 2, [225, 225, 255], 1.0);
    let dl = wrap_px(&a.description, 22.0, (bw - 28) as f32);
    for (i, l) in dl.iter().take(4).enumerate() {
        text(cv, (x + 14) as f32, (ry + 28 + 27 * i as i32) as f32, l, 22.0, [255, 255, 255], true);
    }
    if counter {
        let y = ry + 28 + 27 * dl.len().min(4) as i32 + 4;
        let pw = measure(&a.progress, 22.0).ceil() as i32;
        bar(cv, x + 14, y, bw - 28 - pw - 14, 16, a.progress_pct / 100.0);
        text(cv, (x + bw - 14) as f32 - pw as f32, (y + 15) as f32, &a.progress, 22.0, [255, 255, 255], true);
    }
    legend(cv, TAB_ACH_ONE);
}

pub fn paint_psx_menu(buf: &mut [u8], canvas: (u32, u32), menu: &ConsoleMenu) {
    let (w, h) = (canvas.0 as i32, canvas.1 as i32);
    if buf.len() < (w * h * 4) as usize || (menu.rows.is_empty() && menu.ach.is_none()) {
        return;
    }
    let mut cv = Canvas { buf, w, h };
    backdrop(&mut cv, menu.dim);
    if let Some(ach) = &menu.ach {
        return paint_ach(&mut cv, ach);
    }
    head_box(&mut cv, menu.head);
    // The lines, from the left, as the system screens set their buttons.
    let n = menu.rows.len();
    // The main menu's chosen line lies on the paint splash (Roy 28-nov: fun there, not
    // everywhere); the pages under it are the CD Player's flat buttons.
    let main = menu.head == "PAUSED" || (head_parts(menu.head).is_some() && menu.tab.starts_with("A SELECT"));
    // The big Achievements button, when the page has it, is the first row.
    let start = usize::from(menu.big.is_some() && n > 0);
    let (pitch, px) = if start == 1 { (36, 27.0) } else if n > 6 { (40, 30.0) } else { (48, 34.0) };
    let top = if start == 1 { 104 + BIG_H + 10 } else { 128 };
    if let (Some(sum), true) = (menu.big, start == 1) {
        big_button(&mut cv, &menu.rows[0], sum, menu.sel == 0, 104, menu.now);
    }
    let rest = n - start;
    let room = ((h - 64 - top) / pitch).max(1) as usize;
    let visible = rest.min(room);
    let sel = menu.sel.saturating_sub(start);
    let first = if rest == 0 { 0 } else { sel.saturating_sub(visible / 2).min(rest - visible) };
    let x = 64;
    for r in 0..visible {
        let j = start + first + r;
        let row = &menu.rows[j];
        let base = top + pitch * r as i32 + pitch / 2 + (px * 0.36) as i32;
        let on = j == menu.sel;
        let value = row.value.to_uppercase();
        let arrows = on && row.choice && !value.is_empty();
        // A long name stops short of the status at the right and ends in "...".
        let room_px = if value.is_empty() { (w - 2 * x) as f32 } else { (w - 2 * x) as f32 - measure(&value, px * 0.8) - 24.0 - if arrows { px } else { 0.0 } };
        // A long name is set smaller first (down to 70 %), then cut.
        let full = row.label.to_uppercase();
        let mut lpx = px;
        while lpx > px * 0.7 && measure(&full, lpx) > room_px {
            lpx -= 0.5;
        }
        let label = fit_px(&full, lpx, room_px);
        let lw = measure(&label, lpx).ceil() as i32;
        let cap = (px * 0.72) as i32;
        if main && on {
            let right = if !value.is_empty() { w - 64 } else if row.book { x + lw + 14 + (cap * 4 / 5) } else { x + lw };
            splash(&mut cv, x - 6, base - cap - 4, right - x + 12, cap + 10, 0x5eed + j as u32 * 31);
        } else if !main {
            // A flat button the row's width; the chosen one lit.
            button(&mut cv, x - 10, base - cap - 9, w - 2 * 64 + 20, cap + 18, on);
        }
        let ink = if row.dim { [150, 150, 200] } else { [255, 255, 255] };
        text(&mut cv, x as f32, base as f32, &label, lpx, ink, true);
        if !value.is_empty() {
            let vw = measure(&value, px * 0.8);
            let (ah, gap) = ((px * 0.5) as i32, 10);
            let aw = (ah as f32 * 0.6).round() as i32;
            let cy = base - (px * 0.26) as i32;
            let end = if arrows { w - 64 - aw - gap } else { w - 64 };
            if arrows {
                tri(&mut cv, w - 64 - aw, cy, ah, false, ink);
                tri(&mut cv, end - vw.round() as i32 - gap - aw, cy, ah, true, ink);
            }
            text(&mut cv, end as f32 - vw, base as f32, &value, px * 0.8, ink, true);
        } else if row.busy {
            spinner(&mut cv, (w - 64) as f32 - px * 0.4, base as f32 - px * 0.26, px * 0.36, menu.now, ink);
        } else if row.book {
            let bh = (px * 0.72) as i32;
            let r = x + lw + 14 + bh * 4 / 5;
            let off = (px / 11.0).round().max(2.0) as i32;
            booklet(&mut cv, r + off, base - bh + off, bh, [6, 6, 40]);
            booklet(&mut cv, r, base - bh, bh, ink);
        }
    }
    legend(&mut cv, menu.tab);
}

/// The loading ring: eight round dots, the head white and the tail fading behind it.
fn spinner(cv: &mut Canvas, cx: f32, cy: f32, r: f32, now: u64, ink: Rgb) {
    let head = ((now % 800) * 8 / 800) as usize;
    for i in 0..8usize {
        let age = (head + 8 - i) % 8;
        let a = [1.0, 0.8, 0.6, 0.45, 0.3, 0.2, 0.12, 0.12][age];
        let t = i as f32 / 8.0 * std::f32::consts::TAU;
        let (x, y) = (cx + r * t.sin(), cy - r * t.cos());
        let d = r * 0.22;
        for py in (y - d - 1.0).floor() as i32..=(y + d + 1.0).ceil() as i32 {
            for px in (x - d - 1.0).floor() as i32..=(x + d + 1.0).ceil() as i32 {
                let dist = ((px as f32 + 0.5 - x).powi(2) + (py as f32 + 0.5 - y).powi(2)).sqrt();
                cv.blend(px, py, ink, a * (d + 0.5 - dist).clamp(0.0, 1.0));
            }
        }
    }
}

/// The booklet mark: a lined cover with a spine and two text lines, `h` high, ending at `right`.
fn booklet(cv: &mut Canvas, right: i32, y: i32, h: i32, ink: Rgb) {
    let w = h * 4 / 5;
    let x = right - w;
    let t = (h / 12).max(2);
    cv.rect(x, y, w, t, ink, 1.0);
    cv.rect(x, y + h - t, w, t, ink, 1.0);
    cv.rect(x, y, t, h, ink, 1.0);
    cv.rect(x + w - t, y, t, h, ink, 1.0);
    cv.rect(x + t * 2, y, t, h, ink, 1.0);
    cv.rect(x + t * 4, y + h / 3, w - t * 6, t, ink, 1.0);
    cv.rect(x + t * 4, y + h * 3 / 5, w - t * 6, t, ink, 1.0);
}

/// The Save States screen over a saved picture (already in `buf`): the system screens' blue
/// ground, the head box top right, the picture in a lined frame in the middle, the time and
/// the legend under it.
pub fn paint_psx_save(buf: &mut [u8], canvas: (u32, u32), index: usize, count: usize, when: &str, confirm: bool) {
    let (w, h) = (canvas.0 as i32, canvas.1 as i32);
    if (w, h) != (640, 480) || buf.len() < (w * h * 4) as usize {
        return;
    }
    let mut cv = Canvas { buf, w, h };
    // The saved picture fills the screen, a little darker; the window lies in its middle
    // like the other consoles' Save States window, in the system screens' lined boxes.
    cv.rect(0, 0, w, h, [6, 6, 50], 0.35);
    let n = index + 1;
    let (bw, bh) = (400, 132);
    let (bx, by) = ((w - bw) / 2, (h - bh - 40) / 2);
    panel(&mut cv, bx, by, bw, bh);
    let title = if confirm { format!("DELETE SAVE {n}?") } else { format!("SAVE {n}") };
    let tpx = 36.0;
    let mid = |s: &str, px: f32| bx as f32 + (bw as f32 - measure(s, px)) / 2.0;
    text(&mut cv, mid(&title, tpx), (by + 52) as f32, &title, tpx, [255, 255, 255], true);
    if !confirm {
        if index > 0 {
            tri(&mut cv, bx + 24, by + 52 - (tpx * 0.36) as i32, (tpx * 0.7) as i32, true, [255, 255, 255]);
        }
        if index + 1 < count {
            tri(&mut cv, bx + bw - 24 - (tpx * 0.7 * 0.6) as i32, by + 52 - (tpx * 0.36) as i32, (tpx * 0.7) as i32, false, [255, 255, 255]);
        }
    }
    cv.rect(bx + 24, by + 66, bw - 48, 2, [90, 90, 220], 1.0);
    let when = when.to_uppercase();
    if count <= 8 && !confirm {
        text(&mut cv, mid(&when, 22.0), (by + 96) as f32, &when, 22.0, [200, 200, 255], true);
        let left = bx + (bw - (count as i32 * 18 - 8)) / 2;
        for i in 0..count as i32 {
            let c = if i as usize == index { [255, 255, 255] } else { [110, 110, 200] };
            cv.rect(left + i * 18, by + 108, 10, 10, c, 1.0);
        }
    } else {
        let line = if confirm { when } else { format!("{when}   {n} OF {count}") };
        text(&mut cv, mid(&line, 22.0), (by + 104) as f32, &line, 22.0, [200, 200, 255], true);
    }
    // The keys on a flat button under the window, as the CD Player's.
    let tabs = if confirm { "A YES    B NO" } else { "A LOAD    Y DELETE    B BACK" };
    button(&mut cv, bx, by + bh + 8, bw, 36, false);
    keys(&mut cv, tabs, (bx + bw / 2) as f32, (by + bh + 33) as f32, 19.0, [235, 235, 255]);
}


/// What the console draws over its picture while playing, in the system screens' look: the
/// FPS counter lower left, an unlocked achievement as a box hanging from the top edge, the
/// struck trophy at the top right while RetroAchievements waits.
/// The trophy slot. had before the console marks (ra_page::trophy_cov), in a 24-unit
/// square: cup, two handles, stem and foot; `struck` adds the small "no" sign at its foot.
fn trophy_at(ux: f32, uy: f32, struck: bool) -> bool {
    const POLY: [(f32, f32); 14] = [
        (6.0, 3.0), (18.0, 3.0), (18.0, 9.0), (15.6, 12.6), (13.0, 14.0), (13.0, 16.6), (16.0, 18.6),
        (16.0, 21.0), (8.0, 21.0), (8.0, 18.6), (11.0, 16.6), (11.0, 14.0), (8.4, 12.6), (6.0, 9.0),
    ];
    let mut inside = false;
    let mut j = POLY.len() - 1;
    for i in 0..POLY.len() {
        let ((xi, yi), (xj, yj)) = (POLY[i], POLY[j]);
        if (yi > uy) != (yj > uy) && ux < (xj - xi) * (uy - yi) / (yj - yi) + xi {
            inside = !inside;
        }
        j = i;
    }
    let handle = |cx: f32, left: bool| {
        let d = ((ux - cx).powi(2) + (uy - 7.2).powi(2)).sqrt();
        (2.0..=3.6).contains(&d) && if left { ux < cx } else { ux > cx }
    };
    let (bx, by) = (ux - 19.0, uy - 18.0);
    let r = (bx * bx + by * by).sqrt();
    let slash = ((bx + by) / std::f32::consts::SQRT_2).abs() <= 0.7 && r <= 3.2;
    let sign = struck && ((2.6..=4.0).contains(&r) || slash);
    let gap = struck && r <= 5.0;
    sign || ((inside || handle(6.0, true) || handle(18.0, false)) && !gap)
}

/// The trophy `h` pixels tall at `at`, white, with the system screens' shadow under it.
fn trophy(cv: &mut Canvas, at: (f32, f32), h: f32, struck: bool) {
    let unit = h / 24.0;
    let off = 2;
    let (ax, ay) = (at.0.floor() as i32, at.1.floor() as i32);
    let (fx, fy) = (at.0 - ax as f32, at.1 - ay as f32);
    for (d, c, a) in [(off, [6u8, 6, 40], 0.85f32), (0, [255, 255, 255], 1.0)] {
        for py in 0..h.ceil() as i32 + 1 {
            for px in 0..h.ceil() as i32 + 1 {
                let mut n = 0;
                for sy in 0..4 {
                    for sx in 0..4 {
                        let u = (px as f32 + (sx as f32 + 0.5) / 4.0 - fx) / unit;
                        let v = (py as f32 + (sy as f32 + 0.5) / 4.0 - fy) / unit;
                        if trophy_at(u, v, struck) {
                            n += 1;
                        }
                    }
                }
                cv.blend(ax + px + d, ay + py + d, c, n as f32 / 16.0 * a);
            }
        }
    }
}

pub fn paint_psx_marks(buf: &mut [u8], canvas: (u32, u32), marks: &ConsoleMarks) {
    let (w, h) = (canvas.0 as i32, canvas.1 as i32);
    if buf.len() < (w * h * 4) as usize {
        return;
    }
    let mut cv = Canvas { buf, w, h };
    if let Some((title, down)) = marks.unlock {
        let px = 23.0;
        let mut t = title.to_uppercase();
        while measure(&t, px) > 480.0 && t.chars().count() > 3 {
            t.pop();
        }
        // The trophy a little taller than the capitals (2 px over at top and foot), the same room at
        // the left, between trophy and title, and at the right.
        let unit = 20.0f32 / 18.0;
        let (cw, gap) = ((19.2 * unit).round() as i32, 12);
        let bw = cw + gap + measure(&t, px).ceil() as i32 + 35;
        let bh = 42;
        let x0 = (w - bw) / 2;
        let y0 = (-(bh + 4) as f32 * (1.0 - down)).round() as i32;
        panel(&mut cv, x0, y0, bw, bh);
        trophy(&mut cv, ((x0 + 18) as f32 - 2.4 * unit, y0 as f32 + 11.0 - 3.0 * unit), 24.0 * unit, false);
        text(&mut cv, (x0 + 18 + cw + gap) as f32, (y0 + 29) as f32, &t, px, [255, 255, 255], true);
    }
    if let Some((note, down)) = marks.note {
        let px = 23.0;
        let bw = measure(note, px).ceil() as i32 + 35;
        let bh = 42;
        let x0 = (w - bw) / 2;
        let y0 = (-(bh + 4) as f32 * (1.0 - down)).round() as i32;
        panel(&mut cv, x0, y0, bw, bh);
        text(&mut cv, (x0 + 18) as f32, (y0 + 29) as f32, note, px, [255, 255, 255], true);
    }
    if let Some(n) = marks.fps {
        let t = format!("{n} FPS");
        let px = 22.0;
        let (bw, bh) = (measure(&t, px).ceil() as i32 + 28, 36);
        let (x0, y0) = (14, h - bh - 14 - if marks.ra_off { 56 } else { 0 });
        panel(&mut cv, x0, y0, bw, bh);
        text(&mut cv, (x0 + 14) as f32, (y0 + 27) as f32, &t, px, [255, 255, 255], true);
    }
    if marks.ra_off {
        // The trophy with the small "no" sign at its foot, bottom left (Roy 8-dec).
        trophy(&mut cv, (14.0, (h - 14 - 44) as f32), 40.0, true);
    }
}

#[cfg(test)]
mod preview {
    use super::*;
    use crate::console_menu::{ConsoleLook, MenuRow};
    use std::sync::Arc;

    fn load(path: &str) -> Vec<u8> {
        let dec = png::Decoder::new(std::fs::File::open(path).unwrap());
        let mut r = dec.read_info().unwrap();
        let mut b = vec![0; r.output_buffer_size()];
        let info = r.next_frame(&mut b).unwrap();
        let ch = info.color_type.samples();
        let mut out = vec![255u8; 640 * 480 * 4];
        for i in 0..640 * 480 {
            out[i * 4] = b[i * ch + 2];
            out[i * 4 + 1] = b[i * ch + 1];
            out[i * 4 + 2] = b[i * ch];
        }
        out
    }

    fn save(path: &str, bgra: &[u8]) {
        let mut rgba = bgra.to_vec();
        for p in rgba.chunks_exact_mut(4) {
            p.swap(0, 2);
        }
        let mut e = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(path).unwrap()), 640, 480);
        e.set_color(png::ColorType::Rgba);
        e.set_depth(png::BitDepth::Eight);
        e.write_header().unwrap().write_image_data(&rgba).unwrap();
    }

    fn row(l: &str, v: &str, dim: bool) -> MenuRow {
        MenuRow { label: l.into(), value: v.into(), choice: false, dim, busy: false, book: false }
    }

    #[test]
    #[ignore]
    fn previews() {
        let (Ok(bg), Ok(out)) = (std::env::var("PSX_BG"), std::env::var("PSX_OUT")) else { return };
        let base = load(&bg);
        let badge: Vec<u8> = (0..32 * 32).flat_map(|i| [(i % 32 * 8) as u8, (i / 32 * 8) as u8, 120]).collect();
        let entries: Vec<AchEntry> = (0..9)
            .map(|i| AchEntry {
                title: format!("Dragon Hunter {}", i + 1),
                description: "Defeat the great dragon of the Forgotten Worlds without taking any damage on the way there.".into(),
                points: 5 + i,
                got: i % 3 == 0,
                rarity: [3.0, 12.0, 30.0, 70.0][i as usize % 4],
                date: "28 OCT".into(),
                badge16: vec![],
                badge32: badge.clone(),
                progress: if i == 1 { "7/13".into() } else { String::new() },
                progress_pct: 54.0,
            })
            .collect();
        let sum = AchSum { got: 3, total: 9, points: 40, points_total: 120, beaten: false };
        let mk = |rows: Vec<MenuRow>, sel, head: &'static str, tab: &'static str, big| ConsoleMenu {
            look: ConsoleLook::Psx, rows, sel, tab, head, centred: true, now: 0, dim: 45, big, ach: None,
        };
        let main_rows = vec![
            row("Achievements", "", false), row("Cheats", "", false), row("Save States", "", false), row("Game Manual", "", false),
            row("Screen Settings", "", false), row("Gameplay Settings", "", false), row("Exit Game", "", false),
        ];
        let cheat_rows: Vec<MenuRow> = [("Spidey - Infinite Career Money", "OFF"), ("Steve Caballero - Max Career Money", "OFF"), ("Steve Caballero - Max Lip Balance", "OFF"), ("Steve Caballero - Max Rail Balance", "ON"), ("Tony Hawk - Max Career Money", "OFF")]
            .iter().map(|(l, v)| row(l, v, false)).collect();
        let shots: Vec<(&str, ConsoleMenu)> = vec![
            ("cheats", mk(cheat_rows, 2, "", "A SWITCH   Y OFF   B BACK", None)),
            ("big-on", mk(main_rows.clone(), 0, "PAUSED", "A SELECT   B RESUME", Some(sum))),
            ("big-off", mk(main_rows.clone(), 3, "PAUSED", "A SELECT   B RESUME", Some(sum))),
            ("list", ConsoleMenu { ach: Some(AchMenu { entries: Arc::new(entries.clone()), sum, shown: (0..9).collect(), sel: 1, detail: false, todo: false }), ..mk(vec![], 0, "", "", None) }),
            ("detail", ConsoleMenu { ach: Some(AchMenu { entries: Arc::new(entries), sum, shown: (0..9).collect(), sel: 1, detail: true, todo: false }), ..mk(vec![], 0, "", "", None) }),
        ];
        let mut busy_rows = main_rows.clone();
        busy_rows[0].busy = true;
        busy_rows[3].book = true;
        let mut shots = shots;
        shots.push(("busy-book", mk(busy_rows.clone(), 3, "PAUSED", "A SELECT   B RESUME", Some(sum))));
        let mut m2 = mk(busy_rows, 4, "PAUSED", "A SELECT   B RESUME", None);
        m2.now = 200;
        shots.push(("busy-nobig", m2));
        for (name, m) in shots {
            let mut b = base.clone();
            paint_psx_menu(&mut b, (640, 480), &m);
            save(&format!("{out}/{name}.png"), &b);
        }
        for (name, unlock, ra_off, fps) in [("marks", Some(("Dragon Hunter", 1.0)), true, Some(60u32)), ("marks-fps", None, false, Some(30))] {
            let mut b = base.clone();
            paint_psx_marks(&mut b, (640, 480), &ConsoleMarks { look: ConsoleLook::Psx, unlock, ra_off, note: None, fps, ff: 0, rewind: None });
            save(&format!("{out}/{name}.png"), &b);
        }
    }
}
