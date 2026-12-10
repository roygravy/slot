//! Panini sticker album (design study, RA_PANINI=a|b): two looks for the achievements booklet.
use super::*;

const L: f32 = BM;
const R: f32 = BR;

/// The sticker album is the achievements booklet's look; RA_PANINI=a shows the framed study.
pub fn style() -> Option<char> {
    Some(std::env::var("RA_PANINI").ok().and_then(|s| s.chars().next()).unwrap_or('b'))
}

/// The game's picture for under the pages (System/Cache/Achievements), 612x456, once found.
pub static ART: std::sync::Mutex<Option<CartFace>> = std::sync::Mutex::new(None);

/// The game's art printed faintly under a page (preview: SLOT_FAKE_RA_ART, 552x346).
fn art_under(c: &mut Canvas) {
    let k: f32 = std::env::var("RA_ART").ok().and_then(|v| v.parse().ok()).unwrap_or(0.14);
    let lay = |c: &mut Canvas, f: &CartFace| {
        for y in 0..f.h as usize {
            for x in 0..f.w as usize {
                let i = (y * f.w as usize + x) * 4;
                c.blend(14 + x as i32, 12 + y as i32, [f.rgba[i], f.rgba[i + 1], f.rgba[i + 2]], k);
            }
        }
    };
    if let Some(f) = ART.lock().ok().as_ref().and_then(|a| a.as_ref()) {
        lay(c, f);
    } else if let Some(f) = png_env("SLOT_FAKE_RA_ART") {
        lay(c, &f);
    }
}

fn png_env(var: &str) -> Option<CartFace> {
    let path = std::env::var(var).ok()?;
    let dec = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(path).ok()?));
    let mut r = dec.read_info().ok()?;
    let mut buf = vec![0; r.output_buffer_size()];
    let info = r.next_frame(&mut buf).ok()?;
    buf.truncate(info.buffer_size());
    if buf.len() == (info.width * info.height * 3) as usize {
        buf = buf.chunks(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect();
    }
    Some(CartFace { rgba: buf, w: info.width, h: info.height })
}

fn tint(pen: Pen, k: f32) -> [u8; 3] {
    [0, 1, 2].map(|i| (pen.paper[i] as f32 + (pen.ink[i] as f32 - pen.paper[i] as f32) * k).round() as u8)
}

fn frame(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, t: f32, ink: [u8; 3]) {
    c.rect(x, y, w, t, ink);
    c.rect(x, y + h - t, w, t, ink);
    c.rect(x, y, t, h, ink);
    c.rect(x + w - t, y, t, h, ink);
}

/// The checklist: a numbered box for every achievement, filled once it is earned.
fn checklist(c: &mut Canvas, font: &Font, pen: Pen, list: &[Achievement], x0: f32, x1: f32, top: f32, sel: Option<u32>) -> f32 {
    let n = list.len().max(1);
    let gap = 4.0;
    let per = (((x1 - x0) + gap) / (22.0 + gap)).floor().max(1.0) as usize;
    let rows = n.div_ceil(per);
    let per = n.div_ceil(rows);
    let s = (((x1 - x0) + gap) / per as f32 - gap).min(24.0).floor();
    let used = per as f32 * (s + gap) - gap;
    let left = ((x0 + x1 - used) / 2.0).round();
    for (i, a) in list.iter().enumerate() {
        let x = left + (i % per) as f32 * (s + gap);
        let y = top + (i / per) as f32 * (s + gap);
        let num = (i + 1).to_string();
        if a.unlocked {
            c.rect(x, y, s, s, pen.ink);
            c.line(font, &num, x + s / 2.0, y + s / 2.0 - Canvas::cap(font, 11.0) / 2.0, 11.0, 0.0, pen.paper, 'c');
        } else {
            frame(c, x, y, s, s, 1.0, pen.dim);
            c.line(font, &num, x + s / 2.0, y + s / 2.0 - Canvas::cap(font, 11.0) / 2.0, 11.0, 0.0, pen.dim, 'c');
        }
        if sel == Some(a.id) {
            frame(c, x - 3.0, y - 3.0, s + 6.0, s + 6.0, 1.5, pen.ink);
        }
    }
    rows as f32 * (s + gap) - gap
}

fn number_of(list: &[Achievement], a: &Achievement) -> usize {
    list.iter().position(|b| b.id == a.id).map(|i| i + 1).unwrap_or(0)
}

/// A caption under a sticker: the name in up to two lines.
fn caption(c: &mut Canvas, font: &Font, pen: Pen, a: &Achievement, cx: f32, top: f32, w: f32) {
    let lines = Canvas::wrap(font, &a.title, 15.0, 0.0, w, 2, false);
    let ink = if a.unlocked { pen.ink } else { pen.dim };
    for (i, l) in lines.iter().enumerate() {
        let l = if i == 1 { fit(font, l, 15.0, 0.0, w) } else { l.clone() };
        on_base(c, font, &l, cx, top + 15.0 + 19.0 * i as f32, 15.0, 0.0, ink, 'c');
    }
}

// ---------- A: album frames ----------

fn a_slot(c: &mut Canvas, font: &Font, pen: Pen, list: &[Achievement], a: &Achievement, x: f32, y: f32, w: f32, h: f32, sel: bool, size: f32) {
    let t = if sel { 3.0 } else { 1.0 };
    frame(c, x, y, w, h, t, if sel { pen.ink } else { pen.dim });
    let n = number_of(list, a);
    c.line(font, &format!("{n}"), x + 8.0, y + 8.0, 13.0, 0.0, pen.dim, 'l');
    c.line(font, &format!("{}", a.points), x + w - 8.0, y + 8.0, 13.0, 0.0, pen.dim, 'r');
    let cy = y + 14.0 + (h - 60.0) / 2.0;
    if a.unlocked {
        sticker(c, pen, x + w / 2.0, cy, size, a, false, true);
    } else {
        sticker_place_blank(c, pen, x + w / 2.0, cy, size, a);
    }
    caption(c, font, pen, a, x + w / 2.0, y + h - 50.0, w - 14.0);
}

/// The dashed place without its points (the frame's corner has them).
fn sticker_place_blank(c: &mut Canvas, pen: Pen, cx: f32, cy: f32, size: f32, a: &Achievement) {
    let font = slot_ui::text::label_font().unwrap();
    let mut tmp = Canvas::new();
    sticker_place(&mut tmp, font, pen, cx, cy, size, a, false);
    // copy only the dashes (drop the number in the middle)
    let r = size * 0.36;
    for y in 0..H as i32 {
        for x in 0..W as i32 {
            let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
            if dx * dx + dy * dy < r * r {
                continue;
            }
            let i = ((y as u32 * W + x as u32) * 4) as usize;
            let al = tmp.px[i + 3];
            if al > 0 {
                c.blend(x, y, [tmp.px[i], tmp.px[i + 1], tmp.px[i + 2]], al as f32 / 255.0);
            }
        }
    }
}

fn a_first(c: &mut Canvas, font: &Font, pen: Pen, info: &Info, list: &[Achievement], items: &[&Achievement], view: &View, secs: u64) {
    on_base(c, font, &info.user, R, BOOK_HEAD_BASE, 15.0, 0.0, pen.dim, 'r');
    let mut y = 64.0;
    on_base(c, font, &info.game_title, (L + R) / 2.0, y + 20.0, 20.0, 0.0, pen.ink, 'c');
    y += 30.0;
    let meta = format!("{} of {} stickers  ·  {} of {} points  ·  {} played", info.unlocked, info.total, info.points_unlocked, info.points_total, play_time(secs));
    on_base(c, font, &meta, (L + R) / 2.0, y + 15.0, 15.0, 0.0, pen.dim, 'c');
    y += 28.0;
    y += checklist(c, font, pen, list, L, R, y, None) + 18.0;
    let w = ((R - L) - 3.0 * 12.0) / 4.0;
    let h = 404.0 - y;
    for (i, a) in items.iter().enumerate() {
        let x = L + i as f32 * (w + 12.0);
        a_slot(c, font, pen, list, a, x.round(), y.round(), w.round(), h.round(), i == view.sel, 64.0);
    }
    book_legend(c, vec![hint("A", "Details"), hint("B", "Back"), slot_ui::tint_mask(slot_ui::keys_hint_face(&["L1", "R1"], "Page"))], pen.ink);
}

fn a_list(c: &mut Canvas, font: &Font, pen: Pen, info: &Info, list: &[Achievement], items: &[&Achievement], view: &View) {
    on_base(c, font, &info.game_title, R, BOOK_HEAD_BASE, 15.0, 0.0, pen.dim, 'r');
    let w = ((R - L) - 3.0 * 12.0) / 4.0;
    let h = 164.0;
    for (i, a) in items.iter().enumerate() {
        let x = L + (i % COLS) as f32 * (w + 12.0);
        let y = 66.0 + (i / COLS) as f32 * (h + 10.0);
        a_slot(c, font, pen, list, a, x.round(), y, w.round(), h, i == view.sel, 72.0);
    }
    book_legend(c, vec![hint("A", "Details"), hint("B", "Back"), slot_ui::tint_mask(slot_ui::keys_hint_face(&["L1", "R1"], "Page"))], pen.ink);
}

fn a_detail(c: &mut Canvas, font: &Font, pen: Pen, info: &Info, list: &[Achievement], a: &Achievement) {
    on_base(c, font, &info.game_title, R, BOOK_HEAD_BASE, 15.0, 0.0, pen.dim, 'r');
    let (x, y, w, h) = (L, 66.0, 232.0, 338.0);
    frame(c, x, y, w, h, 1.0, pen.dim);
    let n = number_of(list, a);
    c.line(font, &format!("{n}"), x + 10.0, y + 10.0, 15.0, 0.0, pen.dim, 'l');
    if a.unlocked {
        sticker(c, pen, x + w / 2.0, y + h / 2.0, 150.0, a, false, true);
    } else {
        sticker_place_blank(c, pen, x + w / 2.0, y + h / 2.0, 150.0, a);
    }
    detail_text(c, font, pen, a, x + w + 24.0, R);
}

/// The right half of a detail page: date, name, what to do, then the facts.
fn detail_text(c: &mut Canvas, font: &Font, pen: Pen, a: &Achievement, x: f32, r: f32) {
    let it = slot_ui::text::italic_font().unwrap_or(font);
    let w = r - x;
    let mut y = 74.0;
    let when = if a.unlocked { format!("Earned {}", unlocked_on(a.unlock_time)) } else { "Not earned yet".to_string() };
    c.caps(font, &when, x, y, 13.0, 0.25, pen.dim, 'l');
    y += 22.0;
    for l in Canvas::wrap(font, &a.title, 20.0, 0.0, w, 3, false) {
        y += 26.0;
        on_base(c, font, &l, x, y, 20.0, 0.0, pen.ink, 'l');
    }
    y += 18.0;
    let words = Canvas::wrap(it, &a.description, 19.0, 0.0, w - if a.unlocked { 0.0 } else { 24.0 }, 4, false);
    if a.unlocked {
        for l in &words {
            y += 26.0;
            on_base(c, it, l, x, y, 19.0, 0.0, pen.ink, 'l');
        }
    } else {
        let top = y;
        y += 12.0;
        c.caps(font, "Hint", x + 12.0, y, 13.0, 0.25, pen.dim, 'l');
        y += 8.0;
        for l in &words {
            y += 26.0;
            on_base(c, it, l, x + 12.0, y, 19.0, 0.0, pen.ink, 'l');
        }
        y += 14.0;
        book_dashed(c, x, top, r, y, pen.ink);
    }
    // the facts, booklet rows: name, dotted leader, value
    let rarity = Rarity::of(a.rarity);
    let count = COUNTS.lock().ok().and_then(|c| c.as_ref()?.get(&a.id).copied());
    let players = match count {
        Some(n) => format!("{:.0}%  ·  {}", a.rarity, thousands(n)),
        None => format!("{:.0}%", a.rarity),
    };
    let rows = [("Points", a.points.to_string()), ("Players", players), ("Rarity", String::new())];
    let mut ry = 404.0 - 3.0 * 34.0 + 22.0;
    for (name, value) in rows {
        on_base(c, font, name, x, ry, 16.0, 0.0, pen.ink, 'l');
        let nw = Canvas::tracked_width(font, name, 16.0, 0.0);
        let vw = if value.is_empty() {
            let (_, tw) = Canvas::ink(font, &rarity.label().to_uppercase(), 12.0, 0.2);
            book_pill(c, font, r, ry - 6.0, rarity);
            (tw + 22.0).round()
        } else {
            on_base(c, font, &value, r, ry, 16.0, 0.0, pen.ink, 'r')
        };
        let mut dx = x + nw + 8.0;
        while dx < r - vw - 8.0 {
            c.rect(dx, ry - 1.0, 1.0, 1.0, pen.dim);
            dx += 4.0;
        }
        ry += 34.0;
    }
}

// ---------- B: grey sticker places with big numbers ----------

/// A Panini sticker: the whole place, the badge filling it inside a white border, with a thin
/// line in the rarity's colour and a strip at the foot with its number and points.
fn card_sticker(c: &mut Canvas, font: &Font, pen: Pen, a: &Achievement, n: usize, x: f32, y: f32, w: f32, h: f32, strip: bool) {
    // a soft, tight shadow: it lies flat on the paper
    for yy in (y - 1.0) as i32..(y + h + 3.0) as i32 {
        for xx in (x - 1.0) as i32..(x + w + 3.0) as i32 {
            let dx = (x - xx as f32 - 0.5).max(xx as f32 + 0.5 - (x + w) - 0.5).max(0.0);
            let dy = (y - yy as f32 - 0.5).max(yy as f32 + 0.5 - (y + h) - 1.0).max(0.0);
            let d = (dx * dx + dy * dy).sqrt();
            let al = (1.0 - d / 2.5).clamp(0.0, 1.0);
            if al > 0.0 {
                c.blend(xx, yy, [0, 0, 0], 0.22 * al * al);
            }
        }
    }
    c.rect(x, y, w, h, [255, 255, 255]);
    // every measure from the width, so a small and a big sticker are the same one scaled
    let u = w / 122.0;
    let bd = (7.0 * u).round();
    let fpx = (12.0 * u).round();
    let names = if strip { Canvas::wrap(font, &a.title, fpx, 0.0, w - 2.0 * bd, 2, false) } else { Vec::new() };
    let foot = if strip { (36.0 * u).round() } else { bd };
    // white border, the rarity's band, a thin white line, then the badge
    let (band, line) = ((4.0 * u).round(), (1.5 * u).round().max(1.0));
    let (bx, by, bw, bh) = (x + bd, y + bd, w - 2.0 * bd, h - bd - foot);
    let tone = Rarity::of(a.rarity).colour();
    frame(c, bx, by, bw, bh, band, tone);
    let k0 = band + line;
    let (ix, iy, iw, ih) = (bx + k0, by + k0, bw - 2.0 * k0, bh - 2.0 * k0);
    if let Some(b) = badge_of(a) {
        // the badge fills the inside (cut to its shape when the inside is not square)
        let side = 64usize;
        let k = (iw.max(ih)) / side as f32;
        let (ox, oy) = (ix + (iw - side as f32 * k) / 2.0, iy + (ih - side as f32 * k) / 2.0);
        for yy in iy as i32..(iy + ih) as i32 {
            for xx in ix as i32..(ix + iw) as i32 {
                let u = ((xx as f32 + 0.5 - ox) / k - 0.5).clamp(0.0, side as f32 - 1.0);
                let v = ((yy as f32 + 0.5 - oy) / k - 0.5).clamp(0.0, side as f32 - 1.0);
                let (x0, y0) = (u.floor() as usize, v.floor() as usize);
                let (x1, y1) = ((x0 + 1).min(side - 1), (y0 + 1).min(side - 1));
                let (fx, fy) = (u - x0 as f32, v - y0 as f32);
                let mut o = [0.0f32; 3];
                for (sx, sy, wt) in [(x0, y0, (1.0 - fx) * (1.0 - fy)), (x1, y0, fx * (1.0 - fy)), (x0, y1, (1.0 - fx) * fy), (x1, y1, fx * fy)] {
                    let i = (sy * side + sx) * 4;
                    let al = b[i + 3] as f32 / 255.0;
                    for q in 0..3 {
                        o[q] += (b[i + q] as f32 * al + 255.0 * (1.0 - al)) * wt;
                    }
                }
                c.blend(xx, yy, o.map(|v| v.round() as u8), 1.0);
            }
        }
    } else {
        c.rect(ix, iy, iw, ih, [136, 136, 136]);
    }
    let _ = n;
    let lh = (fpx * 1.25).round();
    let first = y + h - foot / 2.0 - (names.len() as f32 - 1.0) * lh / 2.0 + Canvas::cap(font, fpx) / 2.0 - bd * 0.15;
    for (i, l) in names.iter().enumerate() {
        on_base(c, font, &fit(font, l, fpx, 0.0, w - 2.0 * bd), x + w / 2.0, (first + lh * i as f32).round(), fpx, 0.0, [40, 40, 40], 'c');
    }
}

/// A place still empty: a dashed box, the number white in a grey disc, the name under it.
fn empty_place(c: &mut Canvas, font: &Font, pen: Pen, a: &Achievement, n: usize, x: f32, y: f32, w: f32, h: f32, name: bool) {
    book_dashed(c, x, y, x + w, y + h, pen.dim);
    let r = (w * 0.17).round().clamp(14.0, 34.0);
    let px = (r * 0.95).round();
    let lines = if name { Canvas::wrap(font, &a.title, 13.0, 0.0, w - 14.0, 2, false) } else { Vec::new() };
    let text_h = if name { 8.0 + 17.0 * 2.0 } else { 0.0 };
    let cy = (y + h / 2.0 - text_h / 2.0).round();
    c.disc(x + w / 2.0, cy, r, 0.0, pen.dim);
    c.line(font, &n.to_string(), x + w / 2.0, cy - Canvas::cap(font, px) / 2.0, px, 0.0, [255, 255, 255], 'c');
    for (i, l) in lines.iter().enumerate() {
        on_base(c, font, l, x + w / 2.0, cy + r + 8.0 + 13.0 + 17.0 * i as f32, 13.0, 0.0, pen.dim, 'c');
    }
}

fn b_place(c: &mut Canvas, font: &Font, pen: Pen, list: &[Achievement], a: &Achievement, cx: f32, cy: f32, s: f32, sel: bool, hh: f32) {
    let (w, s) = (s, hh);
    let x = (cx - w / 2.0).round();
    let y = (cy - s / 2.0).round();
    let n = number_of(list, a);
    if a.unlocked {
        card_sticker(c, font, pen, a, n, x, y, w, s, true);
    } else {
        empty_place(c, font, pen, a, n, x, y, w, s, true);
    }
    if sel {
        frame(c, x - 5.0, y - 5.0, w + 10.0, s + 10.0, 2.0, pen.ink);
    }
}

fn b_first(c: &mut Canvas, font: &Font, pen: Pen, info: &Info, list: &[Achievement], items: &[&Achievement], view: &View, secs: u64) {
    on_base(c, font, &info.user, R, BOOK_HEAD_BASE, 15.0, 0.0, pen.dim, 'r');
    art_under(c);
    let top = 66.0;
    let lh: f32 = 70.0;
    let x = L;
    on_base(c, font, &info.game_title, x, top + 18.0, 20.0, 0.0, pen.ink, 'l');
    let big = format!("{}", info.unlocked);
    let bw = on_base(c, font, &big, x, top + 62.0, 40.0, 0.0, pen.ink, 'l');
    on_base(c, font, &format!("/ {}", info.total), x + bw + 8.0, top + 62.0, 20.0, 0.0, pen.dim, 'l');
    on_base(c, font, &format!("{} of {} points  ·  {}", info.points_unlocked, info.points_total, play_time(secs)), x, top + 84.0, 15.0, 0.0, pen.dim, 'l');
    let y = top + lh.max(90.0) + 14.0;
    let ch = checklist(c, font, pen, list, L, R, y, None);
    let ly = y + ch + 22.0;
    label(c, font, if items.iter().any(|a| a.unlocked) { "Recently earned" } else { "Up next" }, L, ly, pen.dim);
    let cw = (R - L) / 4.0;
    let s = 122.0;
    let hh = 160.0;
    let cy = ly + 16.0 + hh / 2.0;
    for (i, a) in items.iter().enumerate() {
        let cx = L + cw * (i as f32 + 0.5);
        b_place(c, font, pen, list, a, cx, cy, s, i == view.sel, hh);
    }
    book_legend(c, vec![hint("A", "Details"), hint("B", "Back"), slot_ui::tint_mask(slot_ui::keys_hint_face(&["L1", "R1"], "Page"))], pen.ink);
}

fn b_list(c: &mut Canvas, font: &Font, pen: Pen, info: &Info, list: &[Achievement], items: &[&Achievement], view: &View) {
    art_under(c);
    on_base(c, font, &info.game_title, R, BOOK_HEAD_BASE, 15.0, 0.0, pen.dim, 'r');
    let cw = (R - L) / 4.0;
    let s = 122.0;
    let hh = 160.0;
    for (i, a) in items.iter().enumerate() {
        let cx = L + cw * ((i % COLS) as f32 + 0.5);
        let cy = 70.0 + hh / 2.0 + (i / COLS) as f32 * (hh + 14.0);
        b_place(c, font, pen, list, a, cx, cy, s, i == view.sel, hh);
    }
    book_legend(c, vec![hint("A", "Details"), hint("B", "Back"), slot_ui::tint_mask(slot_ui::keys_hint_face(&["L1", "R1"], "Page"))], pen.ink);
}

fn b_detail(c: &mut Canvas, font: &Font, pen: Pen, info: &Info, list: &[Achievement], a: &Achievement) {
    art_under(c);
    on_base(c, font, &info.game_title, R, BOOK_HEAD_BASE, 15.0, 0.0, pen.dim, 'r');
    let s = 232.0;
    let (x, y) = (L, 66.0);
    let n = number_of(list, a);
    if a.unlocked {
        card_sticker(c, font, pen, a, n, x, y, s, (s * 160.0 / 122.0).round(), true);
    } else {
        empty_place(c, font, pen, a, n, x, y, s, (s * 160.0 / 122.0).round(), false);
    }
    detail_text(c, font, pen, a, x + s + 24.0, R);
}

/// The page behind this one shows through the paper: mirrored, soft and faint, grey ink.
fn ghost(c: &mut Canvas, font: &Font, pen: Pen, style: char, info: &Info, list: &[Achievement], view: &View, secs: u64) {
    let total = pages(list);
    let behind = if view.detail {
        let (p, s) = step(list, view.page, view.sel, 'n');
        let (p, s) = if (p, s) == (view.page, view.sel) { step(list, view.page, view.sel, 'p') } else { (p, s) };
        View { page: p, sel: s, detail: true }
    } else if view.page + 1 < total {
        View { page: view.page + 1, sel: usize::MAX, detail: false }
    } else {
        View { page: view.page.saturating_sub(1), sel: usize::MAX, detail: false }
    };
    let mut g = Canvas::new();
    draw(&mut g, font, pen, style, info, list, &behind, secs);
    let (w, h) = (W as usize, H as usize);
    let top = (BOOK_LEGEND_TOP - 4.0) as usize;
    let mut ink = vec![0f32; w * h];
    let axis = (BM + BR) as i32;
    for y in 0..top {
        for x in 0..w {
            let i = (y * w + x) * 4;
            let al = g.px[i + 3] as f32 / 255.0;
            if al > 0.0 {
                let lum = (g.px[i] as f32 * 0.3 + g.px[i + 1] as f32 * 0.59 + g.px[i + 2] as f32 * 0.11) / 255.0;
                let mx = axis - 1 - x as i32;
                if mx >= 0 && (mx as usize) < w {
                    ink[y * w + mx as usize] = ink[y * w + mx as usize].max(al * (1.0 - lum).max(0.25));
                }
            }
        }
    }
    for _ in 0..2 {
        let src = ink.clone();
        for y in 2..top.saturating_sub(2) {
            for x in 2..w - 2 {
                let mut sum = 0.0;
                for dy in 0..5 {
                    for dx in 0..5 {
                        sum += src[(y + dy - 2) * w + x + dx - 2];
                    }
                }
                ink[y * w + x] = sum / 25.0;
            }
        }
    }
    let k: f32 = std::env::var("RA_GHOST").ok().and_then(|v| v.parse().ok()).unwrap_or(0.05);
    for y in 0..top {
        for x in 0..w {
            let v = ink[y * w + x];
            if v > 0.0 {
                c.blend(x as i32, y as i32, pen.ink, v * k);
            }
        }
    }
}

pub fn render(c: &mut Canvas, font: &Font, pen: Pen, style: char, info: &Info, list: &[Achievement], view: &View, secs: u64) {
    ghost(c, font, pen, style, info, list, view, secs);
    draw(c, font, pen, style, info, list, view, secs);
}

fn draw(c: &mut Canvas, font: &Font, pen: Pen, style: char, info: &Info, list: &[Achievement], view: &View, secs: u64) {
    let items = on_page(list, view.page);
    let b = style == 'b';
    if view.detail {
        if let Some(a) = items.get(view.sel) {
            if b { b_detail(c, font, pen, info, list, a) } else { a_detail(c, font, pen, info, list, a) }
        }
    } else if view.page == 0 {
        if b { b_first(c, font, pen, info, list, &items, view, secs) } else { a_first(c, font, pen, info, list, &items, view, secs) }
    } else if b {
        b_list(c, font, pen, info, list, &items, view)
    } else {
        a_list(c, font, pen, info, list, &items, view)
    }
    // the legend of a detail page has no A
    if view.detail {
        book_legend(c, vec![hint("B", "Back"), slot_ui::tint_mask(slot_ui::keys_hint_face(&["L1", "R1"], "Page"))], pen.ink);
    }
}
