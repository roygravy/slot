use slot_store::{Cart, Outline, Platform};

use crate::art;
use crate::bitmaps::{self, Mould, PinballModel, SgbModel, SkModel, TvPart, SNES_CART_W};
use crate::board::{BOARD_H, BOARD_W};
use crate::shell::{shell_for, Finish, Shell};
use crate::silhouette::{mould_mask, GbShell};
use crate::text;

pub const CART_W: u32 = 360;
pub const CART_H: u32 = (CART_W * SEATED_H + SEATED_W / 2) / SEATED_W;

pub const GB_CART_W: u32 = 312;

pub const GB_CART_H: u32 = (GB_CART_W * GB_SEATED_H + SEATED_W / 2) / SEATED_W;

/// The GBA cart's label box, as drawn in `assets/gba_neutral.png`: x 48..312, y 50..186
/// of 360x212.
pub const fn label_panel(w: u32, h: u32) -> (u32, u32, u32, u32) {
    (
        (w * 133 + 500) / 1000,
        (h * 236 + 500) / 1000,
        (w * 867 + 500) / 1000,
        (h * 877 + 500) / 1000,
    )
}

pub const LABEL_WELL: [u8; 3] = [0x8d, 0x8d, 0x90];
/// Stickers have rounded corners, like the printed ones: each console's as round as its real
/// stickers', measured on LaunchBox cart photos. The GBA's are the roundest.
const GBA_LABEL_RADIUS: f32 = 11.0;
const GB_LABEL_RADIUS: f32 = 5.0;
const NES_LABEL_RADIUS: f32 = 4.0;
/// The American SNES sticker's corners run round with its well's (radius 7), 2px inside it.
const SNES_LABEL_RADIUS: f32 = 5.0;
const SNES_PAL_LABEL_RADIUS: f32 = 9.0;

pub const LABEL_X: u32 = label_panel(CART_W, CART_H).0;
pub const LABEL_Y: u32 = label_panel(CART_W, CART_H).1;
pub const LABEL_W: u32 = label_panel(CART_W, CART_H).2 - LABEL_X;
pub const LABEL_H: u32 = label_panel(CART_W, CART_H).3 - LABEL_Y;

pub const fn gb_label_panel(w: u32, h: u32) -> (u32, u32, u32, u32) {
    (
        (w * 147 + 500) / 1000,
        (h * 291 + 500) / 1000,
        (w * 854 + 500) / 1000,
        (h * 868 + 500) / 1000,
    )
}

pub const GB_LABEL_X: u32 = gb_label_panel(GB_CART_W, GB_CART_H).0;
pub const GB_LABEL_Y: u32 = gb_label_panel(GB_CART_W, GB_CART_H).1;
pub const GB_LABEL_W: u32 = gb_label_panel(GB_CART_W, GB_CART_H).2 - GB_LABEL_X;
pub const GB_LABEL_H: u32 = gb_label_panel(GB_CART_W, GB_CART_H).3 - GB_LABEL_Y;

/// The Game Boy Color pak's label box: exactly the flat label well drawn in
/// `assets/gbc_neutral.png`, x 45..267, y 110..308 of 312x337. It is the same 223x199
/// well as the Game Boy's (x 44..266, y 95..293), 1px right and 15px lower.
pub const GBC_LABEL_X: u32 = 45;
pub const GBC_LABEL_Y: u32 = 110;
pub const GBC_LABEL_W: u32 = 223;
pub const GBC_LABEL_H: u32 = 199;

const PAD: u32 = 10;
const MAX_LINES: usize = 3;
const MIN_PX: f32 = 10.0;

pub struct CartFace {
    pub rgba: Vec<u8>,
    pub w: u32,
    pub h: u32,
}

struct Spec {
    w: u32,
    h: u32,
    label: (u32, u32, u32, u32),
    /// The sticker wraps over the cart's top edge: square at the top, rounded below.
    square_top: bool,
    /// The sticker's corner radius, as round as the real ones.
    radius: f32,
    mask: &'static [u8],
    mould: Mould,
    paint: &'static [u8],
}

/// The NES label well, in `assets/nes_neutral.png`: x 126..267, y 0..228 of 312x337. The
/// sticker runs over the top edge.
const NES_LABEL: (u32, u32, u32, u32) = (126, 0, 141, 228);
/// The American SNES label well, x 68..292, y 0..102 of 360x231, over the top edge too:
/// measured on Roy's photo of an American cart (Dracula X), 2.2 wide to tall.
const SNES_LABEL: (u32, u32, u32, u32) = (68, 0, 224, 102);
/// The Genesis label: its well flush with the cart's top, x 42..278, down to y 189 of 320x206;
/// the Japanese cart has the same well.
const MD_LABEL: (u32, u32, u32, u32) = (42, 0, 236, 189);
const MD_LABEL_RADIUS: f32 = 5.0;
/// Rows over which a Mega Drive label fades in from the shell at its top edge.
const MD_FADE: u32 = 8;
/// The European and Japanese SNES label sits inset, with plastic above it: x 29..306,
/// y 13..110 of 336x228.
const SNES_PAL_LABEL: (u32, u32, u32, u32) = (29, 13, 277, 97);

/// The Sonic & Knuckles cart, by its header's name: the lock-on cart has a mould of its own.
pub fn is_sk(cart: &Cart) -> bool {
    cart.platform == Platform::Md && slot_store::md::cached_is_sk(&cart.rom)
}

/// Pokémon Pinball (VPHE / VPHP / VPHJ): its own rumble cart, black, the Japanese one yellow.
pub fn is_pinball(cart: &Cart) -> bool {
    matches!(cart.platform, Platform::Gb | Platform::Gbc)
        && slot_store::gb::cached_header(&cart.rom).is_some_and(|h| h.cgb & 0x80 != 0 && h.code.starts_with("VPH"))
}

/// Which Pokémon Pinball cart is shown: the studio's pick, kept in the cart's shell choice
/// (rounded: Japan, notched: USA/Europe), else the ROM's own region.
pub fn pinball_model_of(cart: &Cart) -> PinballModel {
    match cart.shell.map(|c| c.outline) {
        Some(Outline::Notched) => PinballModel::West,
        Some(Outline::Rounded) => PinballModel::Jp,
        _ => pinball_rom_model(cart),
    }
}

/// The region of the Pinball ROM itself (VPHJ is Japan, the rest USA/Europe).
pub fn pinball_rom_model(cart: &Cart) -> PinballModel {
    match slot_store::gb::cached_header(&cart.rom).map(|h| h.code.ends_with('J')) {
        Some(true) => PinballModel::Jp,
        _ => PinballModel::West,
    }
}

/// The mould a cart is drawn in: its console's, and for the Game Boys and the SNES the one
/// its region or colour picks, unless the player picked another.

pub fn mould_of(cart: &Cart) -> Mould {
    let outline = cart.shell.map(|c| c.outline);
    match cart.platform {
        Platform::Gba => Mould::Gba,
        Platform::Nes => Mould::Nes,
        Platform::Psx => Mould::Disc,
        // The studio's Cart row can pick either one; otherwise the ROM's region does.
        Platform::Md if is_sk(cart) => Mould::MdSk,
        Platform::Md => match outline {
            Some(Outline::Notched) => Mould::Md,
            Some(Outline::Rounded) => Mould::MdJp,
            _ => match slot_store::md::cached_region(&cart.rom) {
                slot_store::md::Region::West => Mould::Md,
                slot_store::md::Region::Japan => Mould::MdJp,
            },
        },
        Platform::Snes if cart.is_sgb() => sgb_model_of(cart).mould(),
        Platform::Snes => match outline {
            Some(Outline::Notched) => Mould::SnesNtsc,
            Some(Outline::Rounded) => Mould::SnesPal,
            // A sticker fits only the cart it was printed for: a wide PAL/SFC one goes on the
            // flatter cart, a taller NTSC one on the American cart, whatever the game's region.
            _ => match cart.label.as_deref().and_then(art::is_wide_snes_label) {
                Some(true) => Mould::SnesPal,
                Some(false) => Mould::SnesNtsc,
                None => match slot_store::snes::cached_region(&cart.rom) {
                    slot_store::snes::Region::Ntsc => Mould::SnesNtsc,
                    slot_store::snes::Region::Pal => Mould::SnesPal,
                },
            },
        },
        Platform::Gb | Platform::Gbc if is_pinball(cart) => Mould::Pinball,
        // An original Game Boy game only ever wears the Game Boy cart, even when an older
        // studio pick gave it the Color's shape (Roy 2026-11-06).
        Platform::Gb => Mould::Notched,
        // A Game Boy Color game's studio Model row can give it the Game Boy's shape, which
        // changes only how it looks.
        Platform::Gbc => match outline {
            Some(Outline::Notched) => Mould::Notched,
            Some(Outline::Rounded) => Mould::Rounded,
            _ => gbc_folder_mould(cart),
        },
    }
}

/// The shape a game in the Game Boy Color folder shipped in: only a Color-only game came in
/// the Color's own cart; a dual-mode one (Pokémon Gold, Silver, Yellow, Link's Awakening DX)
/// and an original Game Boy game came in the Game Boy's (Roy 2026-11-07).
pub fn gbc_folder_mould(cart: &Cart) -> Mould {
    match slot_store::gb::cached_header(&cart.rom) {
        Some(h) if h.cgb != 0xc0 => Mould::Notched,
        _ => Mould::Rounded,
    }
}

/// Which Super Game Boy the SGB cart is, as the studio set it: kept in its shell choice, the
/// notched outline for the American one, the rounded for the others, told apart by finish.
/// The European one is the original.
pub fn sgb_model_of(cart: &Cart) -> SgbModel {
    use slot_store::ShellFinish;
    match cart.shell {
        Some(c) if c.outline == Outline::Notched => SgbModel::Ntsc,
        Some(c) if c.outline == Outline::Rounded && c.finish == ShellFinish::Clear => SgbModel::Sgb2,
        Some(c) if c.outline == Outline::Rounded && c.finish == ShellFinish::Solid => SgbModel::Sfc,
        _ => SgbModel::Pal,
    }
}

/// Which Sonic & Knuckles the cart is, as the studio set it: kept in its shell choice, the
/// notched outline for the American one, the rounded for the Japanese. The European one is
/// the original.
pub fn sk_model_of(cart: &Cart) -> SkModel {
    match cart.shell.map(|c| c.outline) {
        Some(Outline::Notched) => SkModel::Ntsc,
        Some(Outline::Rounded) => SkModel::Jp,
        _ => SkModel::Pal,
    }
}

pub fn gb_shell_of(cart: &Cart) -> Option<GbShell> {
    match mould_of(cart) {
        Mould::Notched => Some(GbShell::Notched),
        Mould::Rounded => Some(GbShell::Rounded),
        _ => None,
    }
}

pub fn label_rect(mould: Mould) -> (f32, f32, f32, f32) {
    let s = spec(mould);
    let (x, y, w, h) = s.label;
    (
        x as f32 / s.w as f32,
        y as f32 / s.h as f32,
        w as f32 / s.w as f32,
        h as f32 / s.h as f32,
    )
}

fn spec(mould: Mould) -> Spec {
    let (w, h) = mould.size();
    let (label, square_top) = match mould {
        Mould::Gba => ((LABEL_X, LABEL_Y, LABEL_W, LABEL_H), false),
        Mould::Notched => ((GB_LABEL_X, GB_LABEL_Y, GB_LABEL_W, GB_LABEL_H), false),
        Mould::Rounded => ((GBC_LABEL_X, GBC_LABEL_Y, GBC_LABEL_W, GBC_LABEL_H), false),
        Mould::Nes => (NES_LABEL, true),
        Mould::SnesNtsc => (SNES_LABEL, true),
        Mould::SnesPal => (SNES_PAL_LABEL, false),
        Mould::Md | Mould::MdJp => (MD_LABEL, true),
        // The Super Game Boys' stickers are in their art.
        Mould::SgbNtsc | Mould::SgbPal | Mould::Disc | Mould::MdSk | Mould::Pinball => ((0, 0, w, h), false),
    };
    Spec {
        w,
        h,
        label,
        square_top,
        radius: match mould {
            Mould::Gba => GBA_LABEL_RADIUS,
            Mould::Notched | Mould::Rounded => GB_LABEL_RADIUS,
            Mould::Nes => NES_LABEL_RADIUS,
            Mould::SnesNtsc => SNES_LABEL_RADIUS,
            Mould::SnesPal => SNES_PAL_LABEL_RADIUS,
            Mould::Md | Mould::MdJp => MD_LABEL_RADIUS,
            Mould::SgbNtsc | Mould::SgbPal | Mould::Disc | Mould::MdSk | Mould::Pinball => 0.0,
        },
        mask: mould_mask(mould),
        mould,
        paint: match mould {
            Mould::Gba => bitmaps::gba_cart(),
            Mould::Notched => bitmaps::gb_cart(),
            Mould::Rounded => bitmaps::gbc_cart(),
            Mould::Disc => crate::disc::blank_face(),
            Mould::Pinball => bitmaps::pinball_face(false),
            tv => bitmaps::tv_art(tv, TvPart::Cart),
        },
    }
}

pub const SEATED_W: u32 = 240;
const MD_SEATED_W: u32 = 216;
const SEATED_H: u32 = 141;
const GB_SEATED_H: u32 = 259;

/// The cart seated in the slot, as wide as the mouth: each mould shrinks to the same 240.
/// The European SNES cart, smaller than the American one, sits 224 wide in the same slot.
pub fn seated_box(mould: Mould) -> (u32, u32) {
    // The cd shrinks on its way into its well, as every cart does.
    if mould == Mould::Disc {
        return (240, 240);
    }
    let (w, h) = mould.size();
    // In Sonic & Knuckles' band a Genesis cart is as much smaller as S&K is.
    if crate::slot_chrome::sk_band_on() && matches!(mould, Mould::Md | Mould::MdJp) {
        let k = bitmaps::SK_SCALE;
        return ((w as f32 * k).round() as u32, (h as f32 * k).round() as u32);
    }
    let seated_w = match mould {
        Mould::SnesPal | Mould::SgbPal => SEATED_W * w / SNES_CART_W,
        // The Genesis cart seats as wide as the SNES cart (Roy 19-dec), its slot made to fit.
        Mould::Md | Mould::MdJp => MD_SEATED_W,
        // Sonic & Knuckles: its Genesis body as wide as a Genesis cart's, the block and lid wider.
        Mould::MdSk => MD_SEATED_W * w / bitmaps::MD_CART_W,
        _ => SEATED_W,
    };
    let full = match mould {
        Mould::SnesPal | Mould::SgbPal => SNES_CART_W,
        Mould::Md | Mould::MdJp => w * SEATED_W / MD_SEATED_W,
        Mould::MdSk => bitmaps::MD_CART_W * SEATED_W / MD_SEATED_W,
        _ => w,
    };
    (seated_w, (h * SEATED_W + full / 2) / full)
}

pub fn cart_box(mould: Mould) -> (u32, u32) {
    mould.size()
}

/// A cart's shadow: its silhouette in black.
pub fn cart_shadow(mould: Mould) -> CartFace {
    let (w, h) = mould.size();
    shadow(w, h, mould_mask(mould))
}

/// How far a favourite's glow reaches past the cart's box, and how far its edge light does.
pub const FAV_GLOW_MARGIN: u32 = 60;
pub const FAV_EDGE_MARGIN: u32 = 12;

/// The distance in px from every pixel of a `w` x `h` plane to the nearest set one (two-pass
/// chamfer, good to a fraction of a pixel over these reaches).
fn distances(set: &[bool], w: usize, h: usize) -> Vec<f32> {
    let mut d: Vec<f32> = set.iter().map(|&s| if s { 0.0 } else { 1e6 }).collect();
    chamfer(&mut d, w, h);
    d
}

/// Two chamfer passes over a distance plane whose seeds are already set.
fn chamfer(d: &mut [f32], w: usize, h: usize) {
    const A: f32 = 1.0;
    const B: f32 = std::f32::consts::SQRT_2;
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let mut v = d[i];
            if x > 0 {
                v = v.min(d[i - 1] + A);
            }
            if y > 0 {
                v = v.min(d[i - w] + A);
                if x > 0 {
                    v = v.min(d[i - w - 1] + B);
                }
                if x + 1 < w {
                    v = v.min(d[i - w + 1] + B);
                }
            }
            d[i] = v;
        }
    }
    for y in (0..h).rev() {
        for x in (0..w).rev() {
            let i = y * w + x;
            let mut v = d[i];
            if x + 1 < w {
                v = v.min(d[i + 1] + A);
            }
            if y + 1 < h {
                v = v.min(d[i + w] + A);
                if x + 1 < w {
                    v = v.min(d[i + w + 1] + B);
                }
                if x > 0 {
                    v = v.min(d[i + w - 1] + B);
                }
            }
            d[i] = v;
        }
    }
}

/// The signed distance, in px, of every pixel centre of a `w` x `h` plane to the edge of a
/// silhouette whose edge is anti-aliased (`cover` 0..=255 per pixel, the box at (`m`, `m`)):
/// positive outside, negative inside. The edge pixels give their own distance from their
/// coverage and the direction of the edge, so a slanted side stays a straight line instead of
/// a stair of whole pixels; the rest is chamfered out from those.
fn aa_signed(mask: &[u8], cw: usize, ch: usize, m: usize) -> (Vec<f32>, usize, usize) {
    let (w, h) = (cw + 2 * m, ch + 2 * m);
    let mut a = vec![0f32; w * h];
    for y in 0..ch {
        for x in 0..cw {
            a[(y + m) * w + x + m] = mask[y * cw + x] as f32 / 255.0;
        }
    }
    let at = |x: i64, y: i64| -> f32 {
        if x < 0 || y < 0 || x >= w as i64 || y >= h as i64 { 0.0 } else { a[y as usize * w + x as usize] }
    };
    let mut edge = vec![f32::NAN; w * h];
    for y in 0..h {
        for x in 0..w {
            let v = a[y * w + x];
            if v <= 0.02 || v >= 0.98 {
                continue;
            }
            let (xi, yi) = (x as i64, y as i64);
            let gx = (at(xi + 1, yi - 1) + 2.0 * at(xi + 1, yi) + at(xi + 1, yi + 1))
                - (at(xi - 1, yi - 1) + 2.0 * at(xi - 1, yi) + at(xi - 1, yi + 1));
            let gy = (at(xi - 1, yi + 1) + 2.0 * at(xi, yi + 1) + at(xi + 1, yi + 1))
                - (at(xi - 1, yi - 1) + 2.0 * at(xi, yi - 1) + at(xi + 1, yi - 1));
            let g = gx.hypot(gy);
            // How far the pixel's coverage puts its centre from the edge, along the edge's
            // normal (a half-plane through a unit square: the chord is 1 / max(|nx|, |ny|)).
            let s = if g > 1e-4 { (0.5 - v) * (gx / g).abs().max((gy / g).abs()) } else { 0.5 - v };
            edge[y * w + x] = s.clamp(-0.75, 0.75);
        }
    }
    // A sharp edge (no partial pixel between cart and nothing) seeds from both sides: half a
    // pixel from the edge.
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            if !edge[i].is_nan() {
                continue;
            }
            let full = a[i] >= 0.98;
            let (xi, yi) = (x as i64, y as i64);
            let sharp = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dy)| {
                let n = at(xi + dx, yi + dy);
                if full { n <= 0.02 } else { n >= 0.98 }
            });
            if sharp {
                edge[i] = if full { -0.5 } else { 0.5 };
            }
        }
    }
    let mut out = vec![1e6f32; w * h];
    let mut inn = vec![1e6f32; w * h];
    for i in 0..w * h {
        if !edge[i].is_nan() {
            out[i] = edge[i];
            inn[i] = -edge[i];
        }
    }
    chamfer(&mut out, w, h);
    chamfer(&mut inn, w, h);
    let sd = (0..w * h)
        .map(|i| match (edge[i].is_nan(), a[i] > 0.5) {
            (false, _) => edge[i],
            (true, true) => -inn[i],
            (true, false) => out[i],
        })
        .collect();
    (sd, w, h)
}

/// The cart's silhouette on a plane `m` px larger all round: how far each pixel lies outside
/// it, and how far inside.
fn mould_distances(mould: Mould, m: usize) -> (Vec<f32>, Vec<f32>, usize, usize) {
    let (cw, ch) = mould.size();
    let mask = mould_mask(mould);
    if mould == Mould::Pinball {
        // Slanted sides: edge distances from the anti-aliased silhouette, so the glow and the
        // edge light run along them as straight lines. The values are the plane's own ones
        // as the whole-pixel version gives them (out: distance to the nearest inside pixel
        // centre, 0 inside; in: the same from outside).
        let (sd, w, h) = aa_signed(mask, cw as usize, ch as usize, m);
        let out_d = sd.iter().map(|&d| (d + 0.5).max(0.0)).collect();
        let in_d = sd.iter().map(|&d| (-d + 0.5).max(0.0)).collect();
        return (out_d, in_d, w, h);
    }
    let (w, h) = (cw as usize + 2 * m, ch as usize + 2 * m);
    let mut inside = vec![false; w * h];
    for y in 0..ch as usize {
        for x in 0..cw as usize {
            inside[(y + m) * w + x + m] = mask[y * cw as usize + x] > 127;
        }
    }
    let outside: Vec<bool> = inside.iter().map(|&s| !s).collect();
    (distances(&inside, w, h), distances(&outside, w, h), w, h)
}

/// A favourite's glow behind the cart (Roy, sh9, after his target picture): light that hugs
/// the cart's own outline, near white-yellow against the edge, gold close by and orange
/// further out, with a fan of soft rays rising from behind the cart. `FAV_GLOW_MARGIN` px
/// larger than the cart's box all round, built at half resolution.
pub fn fav_glow_face(mould: Mould) -> CartFace {
    let m = FAV_GLOW_MARGIN as usize;
    let (out_d, _, fw, fh) = mould_distances(mould, m);
    let (w, h) = (fw.div_ceil(2), fh.div_ceil(2));
    let (cx, cy) = (fw as f32 / 2.0, fh as f32 / 2.0);
    let reach = m as f32;
    let mut rgba = vec![0u8; w * h * 4];
    for py in 0..h {
        for px in 0..w {
            let (x, y) = ((px * 2).min(fw - 1), (py * 2).min(fh - 1));
            let d = out_d[y * fw + x];
            // Three lights laid over each other, the hottest closest.
            let hot = (-d / 3.0).exp();
            let gold = 0.62 * (-d / 9.0).exp();
            let far = 0.42 * (-d / 22.0).exp();
            // Rays: a fan about the cart's middle, strongest straight up, gone at the sides.
            let (dx, dy) = (x as f32 - cx, y as f32 - cy);
            let ang = dx.atan2(-dy);
            let up = (ang.cos()).max(0.0).powf(0.8);
            let fan = (0.5 + 0.5 * (ang * 17.0 + 0.6).sin()) * (0.5 + 0.5 * (ang * 29.0 + 2.1).sin());
            let fan = 0.25 + 0.75 * fan.powf(1.5);
            let rays = 0.7 * up * fan * (-d / 26.0).exp() * (1.0 - (-d / 6.0).exp());
            let a = hot + gold + far + rays;
            // Nothing at the face's own edge.
            let fade = ((reach - d) / (reach * 0.6)).clamp(0.0, 1.0);
            let fade = fade * fade * (3.0 - 2.0 * fade);
            let a = (a.min(1.0) * fade).clamp(0.0, 1.0);
            let colours = [
                ([255.0, 244.0, 190.0], hot),
                ([255.0, 200.0, 84.0], gold + rays),
                ([255.0, 150.0, 48.0], far),
            ];
            let sum: f32 = colours.iter().map(|c| c.1).sum::<f32>().max(1e-6);
            let o = (py * w + px) * 4;
            for c in 0..3 {
                rgba[o + c] = (colours.iter().map(|k| k.0[c] * k.1).sum::<f32>() / sum).round() as u8;
            }
            rgba[o + 3] = (a * 255.0).round() as u8;
        }
    }
    CartFace { rgba, w: w as u32, h: h as u32 }
}

/// A favourite's edge light, over the cart: a fine bright line along its outline, hottest
/// along the top, and a warm wash a few pixels into the plastic, as if the glow behind it
/// wraps round the edge. `FAV_EDGE_MARGIN` px larger than the cart's box all round.
pub fn fav_edge_face(mould: Mould) -> CartFace {
    let m = FAV_EDGE_MARGIN as usize;
    let (out_d, in_d, w, h) = mould_distances(mould, m);
    let mut rgba = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            // Signed: negative inside the cart.
            let d = if out_d[i] > 0.0 { out_d[i] - 0.5 } else { 0.5 - in_d[i] };
            let top = 1.0 - 0.45 * (y as f32 / h as f32);
            let line = (-(d / 1.3).powi(2)).exp() * top;
            let wash = if d < 0.0 { 0.42 * (d / 5.0).exp() * top } else { (-(d / 2.0).powi(2)).exp() * 0.5 };
            let a = (line + wash * (1.0 - line)).clamp(0.0, 1.0);
            if a < 0.004 {
                continue;
            }
            let k = line / (line + wash).max(1e-6);
            let (hot, warm) = ([255.0, 247.0, 205.0], [255.0, 196.0, 84.0]);
            let o = i * 4;
            for c in 0..3 {
                rgba[o + c] = (warm[c] + (hot[c] - warm[c]) * k).round() as u8;
            }
            rgba[o + 3] = (a * 255.0).round() as u8;
        }
    }
    CartFace { rgba, w: w as u32, h: h as u32 }
}

/// The Deck spotlight where it lands on the cart (Roy, sh10): light from straight above, so it
/// follows the cart's own silhouette. A fine hot line along every edge that faces up, a warm
/// wash a little way down into the plastic under it, and a soft halo just above the top where
/// the beam scatters; strongest in the beam's middle, in the favourite glow's colours.
/// `SPOT_EDGE_MARGIN` px larger than the cart's box all round.
pub fn spot_edge_face(mould: Mould) -> CartFace {
    let m = SPOT_EDGE_MARGIN as usize;
    let (cw, ch) = mould.size();
    let mask = mould_mask(mould);
    if mould == Mould::Pinball {
        return spot_edge_slanted(mask, cw as usize, ch as usize, m);
    }
    let (w, h) = (cw as usize + 2 * m, ch as usize + 2 * m);
    let inside = |x: usize, y: usize| {
        x >= m && y >= m && x < m + cw as usize && y < m + ch as usize
            && mask[(y - m) * cw as usize + (x - m)] > 127
    };
    let mut rgba = vec![0u8; w * h * 4];
    // Distance (chamfer) from the cart's silhouette, for a soft halo all round it.
    let mut dist = vec![1e3f32; w * h];
    for y in 0..h {
        for x in 0..w {
            if inside(x, y) {
                dist[y * w + x] = 0.0;
            }
        }
    }
    for pass in 0..2 {
        let range: Vec<usize> = if pass == 0 { (0..h).collect() } else { (0..h).rev().collect() };
        for y in range {
            let xs: Vec<usize> = if pass == 0 { (0..w).collect() } else { (0..w).rev().collect() };
            for x in xs {
                let mut d = dist[y * w + x];
                let nb: [(i32, i32, f32); 4] = if pass == 0 {
                    [(-1, 0, 1.0), (0, -1, 1.0), (-1, -1, 1.41), (1, -1, 1.41)]
                } else {
                    [(1, 0, 1.0), (0, 1, 1.0), (1, 1, 1.41), (-1, 1, 1.41)]
                };
                for (dx, dy, c) in nb {
                    let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                    if nx >= 0 && ny >= 0 && (nx as usize) < w && (ny as usize) < h {
                        d = d.min(dist[ny as usize * w + nx as usize] + c);
                    }
                }
                dist[y * w + x] = d;
            }
        }
    }
    for x in 0..w {
        // Across the cart: the beam's middle brightest, the sides softer.
        let u = (x as f32 - w as f32 / 2.0) / (cw as f32 / 2.0);
        let across = (1.0 - 0.45 * u * u).max(0.0);
        // Down the column: how far below the lit edge (inside), or above the cart (outside).
        let mut lit_at: Option<usize> = None;
        let first = (0..h).find(|&y| inside(x, y));
        for y in 0..h {
            let (line, wash, halo) = if inside(x, y) {
                let top = *lit_at.get_or_insert(y);
                let t = (y - top) as f32;
                // Only the first surface the light meets: a lower ledge lies in the cart's
                // shade, a little lit.
                let k = if Some(top) == first { 1.0 } else { 0.35 };
                // Light on the whole face too, as from the front, fading slowly downwards.
                (k * (-(t / 1.8).powi(2)).exp(), k * 0.42 * (-t / 12.0).exp() + 0.16 * (-t / 70.0).exp(), 0.0)
            } else {
                lit_at = None;
                // A halo of scattered light round the whole silhouette, strongest on top.
                let d = dist[y * w + x];
                let up = if matches!(first, Some(f) if y < f) { 1.0 } else { 0.15 };
                (0.0, 0.0, 0.5 * up * (-d / 6.0).exp())
            };
            let a = ((line + wash * (1.0 - line) + halo) * across).clamp(0.0, 1.0);
            if a < 0.004 {
                continue;
            }
            let k = line / (line + wash + halo).max(1e-6);
            let (hot, warm) = ([255.0, 244.0, 190.0], [255.0, 200.0, 84.0]);
            let o = (y * w + x) * 4;
            for c in 0..3 {
                rgba[o + c] = (warm[c] + (hot[c] - warm[c]) * k).round() as u8;
            }
            rgba[o + 3] = (a * 255.0).round() as u8;
        }
    }
    CartFace { rgba, w: w as u32, h: h as u32 }
}

pub const SPOT_EDGE_MARGIN: u32 = 22;

/// How much of the light from above an edge catches, from its outward normal's y (-1 faces
/// straight up): the top and its rounded corners, not a side that leans a few degrees.
fn faces_up(ny: f32) -> f32 {
    let t = ((-ny - 0.3) / 0.6).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The spotlight's edge light for a silhouette with slanted sides (the Pinball cart): the same
/// look as the others, but measured from the anti-aliased edge and its normal, not from whole
/// pixels per column, so the slanted sides carry no row of dots and the halo has no steps.
fn spot_edge_slanted(mask: &[u8], cw: usize, ch: usize, m: usize) -> CartFace {
    let (sd, w, h) = aa_signed(mask, cw, ch, m);
    let cover = |x: usize, y: usize| -> f32 {
        if x >= m && y >= m && x < m + cw && y < m + ch { mask[(y - m) * cw + (x - m)] as f32 / 255.0 } else { 0.0 }
    };
    // The outward normal's y of the distance field at a pixel.
    let ny = |x: usize, y: usize| -> f32 {
        let (x, y) = (x.clamp(1, w - 2), y.clamp(1, h - 2));
        let gx = sd[y * w + x + 1] - sd[y * w + x - 1];
        let gy = sd[(y + 1) * w + x] - sd[(y - 1) * w + x];
        gy / gx.hypot(gy).max(1e-6)
    };
    let mut rgba = vec![0u8; w * h * 4];
    for x in 0..w {
        let u = (x as f32 - w as f32 / 2.0) / (cw as f32 / 2.0);
        let across = (1.0 - 0.45 * u * u).max(0.0);
        // The column's top: its first pixel that is cart, and where its edge lies inside it.
        let top = (0..h).find(|&y| cover(x, y) >= 0.5);
        let (edge_y, col_up) = match top {
            Some(t) => {
                let c = |y: usize| if y < t + 1 { cover(x, y) } else { 0.0 };
                let covered = cover(x, t) + t.checked_sub(1).map_or(0.0, c) + t.checked_sub(2).map_or(0.0, c);
                ((t + 1) as f32 - covered, faces_up(ny(x, t)))
            }
            None => (0.0, 0.0),
        };
        for y in 0..h {
            let a = cover(x, y);
            let below = top.is_some_and(|t| y + 1 >= t);
            let (line, wash) = if a > 0.0 && below {
                let t = y as f32 - edge_y;
                let lit = col_up * a.min(1.0);
                (lit * (-(t / 1.8).powi(2)).exp(), lit * (0.42 * (-t.max(0.0) / 12.0).exp() + 0.16 * (-t.max(0.0) / 70.0).exp()))
            } else {
                (0.0, 0.0)
            };
            // A halo of scattered light round the whole silhouette, strongest on top.
            let d = sd[y * w + x].max(0.0) + 0.5;
            let halo = 0.5 * (0.15 + 0.85 * faces_up(ny(x, y))) * (-d / 6.0).exp() * (1.0 - a.min(1.0));
            // A side that leans away from the light still shows a fine line, an even one.
            let side = 0.3 * (1.0 - faces_up(ny(x, y))) * (-((sd[y * w + x] + 0.5) / 1.3).powi(2)).exp() * a.min(1.0);
            let line = line.max(side);
            let al = ((line + wash * (1.0 - line) + halo) * across).clamp(0.0, 1.0);
            if al < 0.004 {
                continue;
            }
            let k = line / (line + wash + halo).max(1e-6);
            let (hot, warm) = ([255.0, 244.0, 190.0], [255.0, 200.0, 84.0]);
            let o = (y * w + x) * 4;
            for c in 0..3 {
                rgba[o + c] = (warm[c] + (hot[c] - warm[c]) * k).round() as u8;
            }
            rgba[o + 3] = (al * 255.0).round() as u8;
        }
    }
    CartFace { rgba, w: w as u32, h: h as u32 }
}

/// Where the cart's foot touches the floor, as fractions of its box's width: the span of the
/// lowest few rows of its silhouette, so a ground shadow follows the foot and not the box
/// (a NES cart's feet sit in from its sides). A disc keeps its whole width.
pub fn foot_span(mould: Mould) -> (f32, f32) {
    if mould == Mould::Disc {
        return (0.0, 1.0);
    }
    let (cw, ch) = (mould.size().0 as usize, mould.size().1 as usize);
    let mask = mould_mask(mould);
    let Some(last) = (0..ch).rev().find(|&y| (0..cw).any(|x| mask[y * cw + x] > 127)) else {
        return (0.0, 1.0);
    };
    let row = last.saturating_sub(2);
    let (mut lo, mut hi) = (cw, 0);
    for x in 0..cw {
        if mask[row * cw + x] > 127 {
            lo = lo.min(x);
            hi = hi.max(x + 1);
        }
    }
    (lo as f32 / cw as f32, hi as f32 / cw as f32)
}

/// How far a pak's drop shadow on a shallow slot spreads past its box, in the cart's own pixels.
pub const PERCH_MARGIN: u32 = 36;

/// The soft drop shadow a pak casts on a shallow slot (Pocket, Light, Game Boy Color): its own
/// silhouette, blurred and fallen right and down as if lit from the top left, with the pak itself
/// cut out so it lands only on the slot around it (Roy 2026-11-05: "gewoon een zachte
/// slagschaduw"). `PERCH_MARGIN` px larger than the cart's box on every side.
pub fn perch_shadow_face(mould: Mould) -> CartFace {
    let (cw, ch) = mould.size();
    let mask = mould_mask(mould);
    let m = PERCH_MARGIN as usize;
    let (w, h) = (cw as usize + 2 * m, ch as usize + 2 * m);
    // the silhouette, fallen right and down
    const DX: usize = 10;
    const DY: usize = 12;
    let mut a = vec![0f32; w * h];
    for y in 0..ch as usize {
        for x in 0..cw as usize {
            a[(y + m + DY) * w + x + m + DX] = mask[y * cw as usize + x] as f32 / 255.0;
        }
    }
    // three box blurs: close to a gaussian
    for _ in 0..3 {
        box_blur(&mut a, w, h, 7);
    }
    let mut rgba = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        for x in 0..w {
            let (cx, cy) = (x as i64 - m as i64, y as i64 - m as i64);
            // The silhouette runs a few px past the pak's visible side (clear pixels in the face
            // art): cut out a slightly shrunk one, or a bright unshaded line shows beside the pak.
            let at = |x: i64, y: i64| {
                if x >= 0 && y >= 0 && x < cw as i64 && y < ch as i64 {
                    mask[y as usize * cw as usize + x as usize] as f32 / 255.0
                } else {
                    0.0
                }
            };
            const IN: i64 = 4;
            let inside = at(cx, cy).min(at(cx - IN, cy)).min(at(cx + IN, cy)).min(at(cx, cy - IN));
            let v = a[y * w + x] * (1.0 - inside);
            rgba.extend_from_slice(&[0, 0, 0, (v * 255.0).round() as u8]);
        }
    }
    CartFace { rgba, w: w as u32, h: h as u32 }
}

pub(crate) fn box_blur(a: &mut [f32], w: usize, h: usize, r: usize) {
    let n = (2 * r + 1) as f32;
    let mut tmp = vec![0f32; a.len()];
    for y in 0..h {
        for x in 0..w {
            let (lo, hi) = (x.saturating_sub(r), (x + r).min(w - 1));
            tmp[y * w + x] = a[y * w + lo..=y * w + hi].iter().sum::<f32>() / n;
        }
    }
    for y in 0..h {
        for x in 0..w {
            let (lo, hi) = (y.saturating_sub(r), (y + r).min(h - 1));
            a[y * w + x] = (lo..=hi).map(|yy| tmp[yy * w + x]).sum::<f32>() / n;
        }
    }
}

fn shadow(w: u32, h: u32, mask: &[u8]) -> CartFace {
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for cover in mask {
        rgba.extend_from_slice(&[0, 0, 0, *cover]);
    }
    CartFace { rgba, w, h }
}

pub fn cart_face(cart: &Cart) -> CartFace {
    let (lw, lh) = label_size(cart);
    let art = cart.label.as_deref().and_then(|p| art::cover(p, lw, lh));
    cart_face_with(cart, art)
}

pub fn is_clear(cart: &Cart) -> bool {
    // A Super Game Boy 2's clear plastic is in its finished art already.
    !cart.is_sgb() && mould_of(cart) != Mould::Pinball && shell_for(cart).finish.clear()
}

/// Whether the shelf draws this cart's coloured interior under its plastic: any clear cart.
pub fn shows_interior(cart: &Cart) -> bool {
    is_clear(cart)
}

/// The back plastic, with the game's colour blended onto it by the same overlay as the shells, at
/// the clear shells' opacity. A GBA cart uses `gba_interior.png`, a Game Boy pak `gb_interior.png`, and a Game
/// Boy Color pak `gbc_interior.png`. Same size as that cart's board and face.
pub fn cart_interior(cart: &Cart) -> CartFace {
    let colour = shell_for(cart).colour;
    let mould = mould_of(cart);
    if matches!(mould, Mould::Disc | Mould::Pinball) {
        let (w, h) = mould.size();
        return CartFace { rgba: vec![0; (w * h * 4) as usize], w, h };
    }
    let (src, w, h, mask) = match mould {
        Mould::Gba => (bitmaps::gba_interior(), BOARD_W, BOARD_H, None),
        mould => {
            let s = spec(mould);
            let src = match mould {
                Mould::Notched => bitmaps::gb_interior(),
                Mould::Rounded => bitmaps::gbc_interior(),
                tv => bitmaps::tv_art(tv, TvPart::Interior),
            };
            (src, s.w, s.h, Some(s.mask))
        }
    };
    let mut rgba = src.to_vec();
    for (i, px) in rgba.chunks_exact_mut(4).enumerate() {
        if let Some(mask) = mask {
            px[3] = ((px[3] as u32 * mask[i] as u32 + 127) / 255) as u8;
        }
        if px[3] == 0 {
            continue;
        }
        for c in 0..3 {
            px[c] = overlay(px[c], colour[c]);
        }
        px[3] = ((u32::from(px[3]) * u32::from(CLEAR_ALPHA) + 127) / 255) as u8;
    }
    CartFace { rgba, w, h }
}

/// The board a clear cart's plastic is drawn over, between the back and front shells. A GBA cart
/// gets `board.png`. A pak gets `gb_board.png`, cut to the notched or rounded outline.
pub fn cart_backing(mould: Mould) -> CartFace {
    if matches!(mould, Mould::Disc | Mould::Pinball) {
        let (w, h) = mould.size();
        return CartFace { rgba: vec![0; (w * h * 4) as usize], w, h };
    }
    if mould == Mould::Gba {
        return CartFace {
            rgba: bitmaps::board().to_vec(),
            w: BOARD_W,
            h: BOARD_H,
        };
    }
    let s = spec(mould);
    let mut rgba = match mould.tv() {
        true => bitmaps::tv_art(mould, TvPart::Board).to_vec(),
        false => bitmaps::gb_board().to_vec(),
    };
    for (px, cover) in rgba.chunks_exact_mut(4).zip(s.mask) {
        px[3] = ((px[3] as u32 * *cover as u32 + 127) / 255) as u8;
    }
    CartFace {
        rgba,
        w: s.w,
        h: s.h,
    }
}

pub fn label_size(cart: &Cart) -> (u32, u32) {
    if mould_of(cart) == Mould::Disc {
        return (crate::disc::ART_D, crate::disc::ART_D);
    }
    let (_, _, lw, lh) = spec(mould_of(cart)).label;
    (lw, lh)
}

pub fn cart_face_with(cart: &Cart, art: Option<Vec<u8>>) -> CartFace {
    cart_face_aged(cart, art, 0, 0, 0)
}

/// The Pinball cart's face at its resting size on the shelf (`PINBALL_REST_W` x `_H`), worn as
/// [`cart_face_aged`] wears it. None for every other cart.
pub fn cart_face_rest(cart: &Cart, wear: u8, seed: u64) -> Option<CartFace> {
    if mould_of(cart) != Mould::Pinball {
        return None;
    }
    let jp = pinball_model_of(cart) == PinballModel::Jp;
    let (w, h) = (bitmaps::PINBALL_REST_W, bitmaps::PINBALL_REST_H);
    let mut face = CartFace { rgba: bitmaps::pinball_rest_face(jp).to_vec(), w, h };
    if wear > 0 {
        // The wear is worked out once, on the full-size art, and what it changed is laid on this
        // one at its size, so the marks sit in the same places when the cart is picked up.
        let (bw, bh) = Mould::Pinball.size();
        let clean = bitmaps::pinball_face(jp);
        let mut big = CartFace { rgba: clean.to_vec(), w: bw, h: bh };
        worn_art_sticker(&mut big, wear, seed, (16, 12, 240, 102), 5..=7, if jp { 100.0 } else { 140.0 });
        let delta: Vec<f32> = big.rgba.iter().zip(clean).map(|(a, b)| *a as f32 - *b as f32).collect();
        let small = area_resample(&delta, bw as usize, bh as usize, w as usize, h as usize);
        for (px, d) in face.rgba.iter_mut().zip(small) {
            *px = (*px as f32 + d).round().clamp(0.0, 255.0) as u8;
        }
    }
    Some(face)
}

/// A 4-channel plane of `f32` resampled to `ow` x `oh` by area: each new pixel is the average
/// of the old ones it covers, in proportion.
fn area_resample(src: &[f32], w: usize, h: usize, ow: usize, oh: usize) -> Vec<f32> {
    let weights = |n: usize, on: usize| -> Vec<Vec<(usize, f32)>> {
        let k = n as f32 / on as f32;
        (0..on)
            .map(|o| {
                let (a, b) = (o as f32 * k, (o + 1) as f32 * k);
                (a.floor() as usize..(b.ceil() as usize).min(n))
                    .map(|i| (i, ((i + 1) as f32).min(b) - (i as f32).max(a)))
                    .map(|(i, wt)| (i, wt / k))
                    .collect()
            })
            .collect()
    };
    let (wx, wy) = (weights(w, ow), weights(h, oh));
    let mut tmp = vec![0f32; ow * h * 4];
    for y in 0..h {
        for (ox, taps) in wx.iter().enumerate() {
            for c in 0..4 {
                tmp[(y * ow + ox) * 4 + c] = taps.iter().map(|&(i, wt)| src[(y * w + i) * 4 + c] * wt).sum();
            }
        }
    }
    let mut out = vec![0f32; ow * oh * 4];
    for (oy, taps) in wy.iter().enumerate() {
        for x in 0..ow {
            for c in 0..4 {
                out[(oy * ow + x) * 4 + c] = taps.iter().map(|&(i, wt)| tmp[(i * ow + x) * 4 + c] * wt).sum();
            }
        }
    }
    out
}

/// The cart's face with `dust` and `wear` (0..=3 each) baked in: plastic and sticker wear first,
/// then the dust film over everything. The same seed always gives the same marks.
pub fn cart_face_aged(cart: &Cart, art: Option<Vec<u8>>, dust: u8, wear: u8, seed: u64) -> CartFace {
    let mould = mould_of(cart);
    if mould == Mould::Pinball {
        // The Pinball cart is one cart only: its sticker is in the art.
        let (w, h) = mould.size();
        let mut face = CartFace { rgba: bitmaps::pinball_face(pinball_model_of(cart) == PinballModel::Jp).to_vec(), w, h };
        let jp = pinball_model_of(cart) == PinballModel::Jp;
        worn_art_sticker(&mut face, wear, seed, (16, 12, 240, 102), 5..=7, if jp { 100.0 } else { 140.0 });
        return face;
    }
    if mould == Mould::MdSk {
        // Sonic & Knuckles: its sticker is in the art, one per model.
        let (w, h) = mould.size();
        let mut face = CartFace { rgba: bitmaps::sk_face(sk_model_of(cart)).to_vec(), w, h };
        worn_art_sticker(&mut face, wear, seed, (6, 71, 352, 110), 68..=69, 31.0);
        return face;
    }
    if mould.sgb() {
        let (w, h) = mould.size();
        let mut face = CartFace { rgba: bitmaps::sgb_face(sgb_model_of(cart)).to_vec(), w, h };
        // its logo label is plastic, not paper: it wears like the cart itself
        crate::wear::wear_plastic(&mut face, wear, seed, None);
        return face;
    }
    if mould == Mould::Disc {
        let (w, h) = mould.size();
        let mut seed: u64 = 0x9e37_79b9_7f4a_7c15;
        for b in label_text(cart).as_bytes() {
            seed = (seed ^ *b as u64).wrapping_mul(0x0000_0100_0000_01b3);
        }
        let rgba = crate::disc::disc_face(art.as_deref(), &label_text(cart), cart.marker, disc_is_black(cart), seed);
        let mut face = CartFace { rgba, w, h };
        crate::wear::wear_disc(&mut face, wear, disc_is_black(cart), seed);
        crate::dust::dust_face(&mut face, dust, seed);
        return face;
    }
    let s = spec(mould);
    let shell = shell_for(cart);
    let mut face = shell_face(&s, &shell);
    // The sticker's rounded corners show the recess under it, in the shell's own plastic.
    plastic_label_bed(&s, &shell, &mut face);
    sparkle(&s, shell.finish, &mut face);
    let paper = art.is_some();
    let bare = (wear > 0 && paper).then(|| face.rgba.clone());
    let label = art.unwrap_or_else(|| generated_label(&s, &shell, &label_text(cart), cart.marker));
    paste_label(&s, &mut face, &label, paper);
    if !paper {
        fade_md_well(&s, &mut face);
    }
    clip_to_silhouette(&s, &mut face);
    // What shows where the sticker is gone: the cart's own well, aged like the rest of it.
    let bare = bare.map(|rgba| {
        let mut b = CartFace { rgba, w: face.w, h: face.h };
        clip_to_silhouette(&s, &mut b);
        crate::wear::wear_plastic(&mut b, wear, seed, None);
        b.rgba
    });
    if wear > 0 {
        // Without a label art the name is marker straight on the plastic: no sticker to wear.
        if paper {
            // the sticker's own shape (its round corners, soft edge) as it was pasted
            let cover = label_cover(&s);
            let mask: Vec<bool> = cover.iter().map(|c| *c > 0.0).collect();
            crate::wear::wear_plastic_shaped(&mut face, wear, seed, Some(sticker_rect(&s)), Some(&mask));
            let before = face.rgba.clone();
            crate::wear::wear_label_shaped(&mut face, sticker_rect(&s), wear, seed, bare.as_deref(), Some(&mask), false);
            // the worn sticker meets the cart as softly as the print did
            for (i, c) in cover.iter().enumerate() {
                if *c > 0.0 && *c < 1.0 {
                    for k in 0..3 {
                        let v = before[i * 4 + k] as f32 * (1.0 - c) + face.rgba[i * 4 + k] as f32 * c;
                        face.rgba[i * 4 + k] = v.round() as u8;
                    }
                }
            }
        } else {
            crate::wear::wear_plastic(&mut face, wear, seed, None);
        }
    }
    crate::dust::dust_face(&mut face, dust, seed);
    face
}

/// Whether [`cart_face_large`] draws this cart's label itself: the special carts and the discs
/// have it in their art.
fn draws_label(mould: Mould) -> bool {
    !matches!(mould, Mould::Pinball | Mould::MdSk | Mould::Disc) && !mould.sgb()
}

/// The cart `times` as large as on the shelf, for the GRAVY Manager on a phone. The plastic is the
/// shelf's own, drawn out evenly; the label is drawn from the picture itself and the marker's
/// title from its letters, so both are as sharp as their source. `under` is laid behind a clear
/// cart's plastic.
pub fn cart_face_large(cart: &Cart, times: u32, under: &[CartFace]) -> CartFace {
    let mould = mould_of(cart);
    let s = spec(mould);
    let own = draws_label(mould);
    let shell = shell_for(cart);
    let mut face = if own {
        let mut face = shell_face(&s, &shell);
        plastic_label_bed(&s, &shell, &mut face);
        sparkle(&s, shell.finish, &mut face);
        // No label yet: only what the well itself wears.
        paste_label(&s, &mut face, &vec![0; (s.label.2 * s.label.3 * 4) as usize], false);
        if cart.label.is_none() {
            fade_md_well(&s, &mut face);
        }
        face
    } else {
        cart_face(cart)
    };
    // The outline is cut at the large size.
    let layers = under.iter().filter(|l| (l.w, l.h) == (face.w, face.h));
    let mut base = vec![0u8; face.rgba.len()];
    for top in layers.map(|l| &l.rgba).chain([&face.rgba]) {
        for (d, t) in base.chunks_exact_mut(4).zip(top.chunks_exact(4)) {
            lay_over(d, t);
        }
    }
    face.rgba = base;
    let mut big = enlarge(&face, times);
    if !own {
        return big;
    }
    let (_, _, ww, wh) = s.label;
    let (lx, ly, lw, lh) = sticker_rect(&s);
    let large = |v: u32| v * times;
    let art = cart.label.as_deref().and_then(|p| art::cover_label_large(p, ww, wh, times));
    if let Some(art) = art {
        let (lw, lh, lx, ly) = (large(lw), large(lh), large(lx), large(ly));
        let (ww, wh, radius) = (large(ww), large(wh), s.radius * times as f32);
        let shape = |x: u32, y: u32| match s.square_top {
            true => corner_cover(x, y + lh, lw, 2 * lh, radius),
            false => corner_cover(x, y, lw, lh, radius),
        };
        for y in 0..times.min(big.h - ly - lh) {
            for x in 0..lw {
                let cast = shape(x, lh - 1) * STICKER_SHADOW[0] / 255;
                let d = (((y + ly + lh) * big.w + x + lx) * 4) as usize;
                for c in 0..3 {
                    big.rgba[d + c] = (big.rgba[d + c] as u32 * (255 - cast) / 255) as u8;
                }
            }
        }
        let k = (lw as f32 / ww as f32).max(lh as f32 / wh as f32);
        let ox = (lw as f32 - ww as f32 * k) / 2.0;
        let oy = if s.square_top { 0.0 } else { (lh as f32 - wh as f32 * k) / 2.0 };
        let fade = MD_FADE * times;
        for y in 0..lh {
            let dark = if matches!(s.mould, Mould::Md | Mould::MdJp) && y < fade {
                let t = (y as f32 + 0.5) / fade as f32;
                0.15 + 0.85 * t * t * (3.0 - 2.0 * t)
            } else {
                1.0
            };
            for x in 0..lw {
                let mut px = sample(&art, ww, wh, (x as f32 + 0.5 - ox) / k, (y as f32 + 0.5 - oy) / k);
                for c in &mut px[..3] {
                    *c = (*c as f32 * dark).round() as u8;
                }
                px[3] = (px[3] as u32 * shape(x, y) / 255) as u8;
                let d = (((y + ly) * big.w + x + lx) * 4) as usize;
                lay_over(&mut big.rgba[d..d + 4], &px);
            }
        }
    } else {
        let ink = title_ink(&s, &shell, &label_text(cart), cart.marker, times);
        // Written over the well as the shelf's paste does, a touch smaller inside its margin.
        let k = (lw as f32 / ww as f32).max(lh as f32 / wh as f32);
        let ox = (lw as f32 - ww as f32 * k) / 2.0;
        let oy = if s.square_top { 0.0 } else { (lh as f32 - wh as f32 * k) / 2.0 };
        let t = times as f32;
        for y in 0..large(lh) {
            for x in 0..large(lw) {
                let px = sample(&ink, large(ww), large(wh), (x as f32 + 0.5 - ox * t) / k, (y as f32 + 0.5 - oy * t) / k);
                let d = (((y + large(ly)) * big.w + x + large(lx)) * 4) as usize;
                lay_over(&mut big.rgba[d..d + 4], &px);
            }
        }
    }
    let outline: Vec<u8> = s.mask.iter().flat_map(|a| [0, 0, 0, *a]).collect();
    let outline = enlarge(&CartFace { rgba: outline, w: s.w, h: s.h }, times);
    for (px, cover) in big.rgba.chunks_exact_mut(4).zip(outline.rgba.chunks_exact(4)) {
        px[3] = ((px[3] as u32 * cover[3] as u32 + 127) / 255) as u8;
    }
    big
}

/// `t` over `d`, both RGBA.
fn lay_over(d: &mut [u8], t: &[u8]) {
    let (ta, da) = (u32::from(t[3]), u32::from(d[3]));
    let oa = ta * 255 + da * (255 - ta);
    if ta == 0 || oa == 0 {
        return;
    }
    for c in 0..3 {
        d[c] = ((u32::from(t[c]) * ta * 255 + u32::from(d[c]) * da * (255 - ta) + oa / 2) / oa) as u8;
    }
    d[3] = ((oa + 127) / 255) as u8;
}

/// The picture `times` as large, drawn out along smooth curves (Catmull-Rom, one way at a time).
fn enlarge(face: &CartFace, times: u32) -> CartFace {
    if times <= 1 {
        return CartFace { rgba: face.rgba.clone(), w: face.w, h: face.h };
    }
    let n = times as usize;
    // The weights of the four source pixels round each of the `times` places in a pixel.
    let steps: Vec<(isize, [f32; 4])> = (0..n)
        .map(|i| {
            let at = (i as f32 + 0.5) / times as f32 - 0.5;
            let from = at.floor();
            let t = at - from;
            let w = [
                ((-0.5 * t + 1.0) * t - 0.5) * t,
                (1.5 * t - 2.5) * t * t + 1.0,
                ((-1.5 * t + 2.0) * t + 0.5) * t,
                (0.5 * t - 0.5) * t * t,
            ];
            (from as isize - 1, w)
        })
        .collect();
    let (w, h) = (face.w as usize, face.h as usize);
    let src: Vec<[f32; 4]> = face
        .rgba
        .chunks_exact(4)
        .map(|p| {
            let a = p[3] as f32 / 255.0;
            [p[0] as f32 * a, p[1] as f32 * a, p[2] as f32 * a, a]
        })
        .collect();
    let mix = |from: &[[f32; 4]], at: &dyn Fn(usize) -> usize, i: usize, len: usize| {
        let (off, weights) = &steps[i % n];
        let mut out = [0f32; 4];
        for (j, k) in weights.iter().enumerate() {
            let p = from[at(((i / n) as isize + off + j as isize).clamp(0, len as isize - 1) as usize)];
            for c in 0..4 {
                out[c] += p[c] * k;
            }
        }
        out
    };
    let mut wide = Vec::with_capacity(w * n * h);
    for y in 0..h {
        for x in 0..w * n {
            wide.push(mix(&src, &|i| y * w + i, x, w));
        }
    }
    let mut rgba = Vec::with_capacity(w * n * h * n * 4);
    for y in 0..h * n {
        for x in 0..w * n {
            let p = mix(&wide, &|i| i * w * n + x, y, h);
            let a = p[3].clamp(0.0, 1.0);
            let un = if a > 0.002 { 1.0 / a } else { 0.0 };
            for c in 0..3 {
                rgba.push((p[c] * un).round().clamp(0.0, 255.0) as u8);
            }
            rgba.push((a * 255.0).round() as u8);
        }
    }
    CartFace { rgba, w: face.w * times, h: face.h * times }
}

/// No label art on a Mega Drive cart: the empty well's top fades into the shell the same way.
fn fade_md_well(s: &Spec, face: &mut CartFace) {
    if !matches!(s.mould, Mould::Md | Mould::MdJp) {
        return;
    }
    let (lx, ly, lw, _) = sticker_rect(s);
    for y in 0..MD_FADE {
        let t = (y as f32 + 0.5) / MD_FADE as f32;
        let k = 0.15 + 0.85 * t * t * (3.0 - 2.0 * t);
        for x in 0..lw {
            let d = (((y + ly) * s.w + x + lx) * 4) as usize;
            for c in 0..3 {
                face.rgba[d + c] = (face.rgba[d + c] as f32 * k).round() as u8;
            }
        }
    }
}

/// Wear for a cart whose sticker is part of its art (Pinball, Sonic & Knuckles). The sticker's
/// own shape is read from the face, where it differs from the plastic round it (`rows` above
/// the sticker give that plastic; `window` is (x0, y0, x1, y1) to look in, `t` how far a pixel
/// must differ). The plastic under it is drawn, and the wear runs along that shape.
fn worn_art_sticker(face: &mut CartFace, wear: u8, seed: u64, window: (u32, u32, u32, u32), rows: std::ops::RangeInclusive<u32>, t: f32) {
    if wear == 0 {
        return;
    }
    let (w, h) = (face.w as i32, face.h as i32);
    let (x0, y0, x1, y1) = (window.0 as i32, window.1 as i32, window.2 as i32, window.3 as i32);
    let px = |x: i32, y: i32| {
        let i = ((y * w + x) * 4) as usize;
        [face.rgba[i] as f32, face.rgba[i + 1] as f32, face.rgba[i + 2] as f32]
    };
    let mut plastic = [0f32; 3];
    let mut n = 0f32;
    for y in rows {
        for x in (x0 + 40)..(x1 - 40) {
            let p = px(x, y as i32);
            for c in 0..3 {
                plastic[c] += p[c];
            }
            n += 1.0;
        }
    }
    let plastic = plastic.map(|v| v / n);
    let differs = |x: i32, y: i32| {
        let p = px(x, y);
        ((p[0] - plastic[0]).powi(2) + (p[1] - plastic[1]).powi(2) + (p[2] - plastic[2]).powi(2)).sqrt() > t
    };
    // the sticker is convex: its shape is the hull of the pixels that differ (where its print
    // is the colour of the plastic round it, an edge of it is missed; the hull closes that)
    let mut pts: Vec<(i32, i32)> = Vec::new();
    for y in y0..y1 {
        let xs: Vec<i32> = (x0..x1).filter(|&x| differs(x, y)).collect();
        pts.extend(xs.first().map(|&x| (x, y)));
        pts.extend(xs.last().map(|&x| (x, y)));
    }
    for x in x0..x1 {
        let ys: Vec<i32> = (y0..y1).filter(|&y| differs(x, y)).collect();
        pts.extend(ys.first().map(|&y| (x, y)));
        pts.extend(ys.last().map(|&y| (x, y)));
    }
    pts.sort();
    pts.dedup();
    let cross = |o: (i32, i32), a: (i32, i32), b: (i32, i32)| (a.0 - o.0) as i64 * (b.1 - o.1) as i64 - (a.1 - o.1) as i64 * (b.0 - o.0) as i64;
    let mut hull: Vec<(i32, i32)> = Vec::new();
    for pass in 0..2 {
        let start = hull.len();
        let it: Box<dyn Iterator<Item = &(i32, i32)>> = if pass == 0 { Box::new(pts.iter()) } else { Box::new(pts.iter().rev()) };
        for &p in it {
            while hull.len() >= start + 2 && cross(hull[hull.len() - 2], hull[hull.len() - 1], p) <= 0 {
                hull.pop();
            }
            hull.push(p);
        }
        hull.pop();
    }
    // how much of each pixel the sticker covers: 4 x 4 samples against the hull, so the edge
    // is as soft as the print's own
    let mut cov = vec![0f32; (w * h) as usize];
    let mut mask = vec![false; (w * h) as usize];
    let (mut bx0, mut by0, mut bx1, mut by1) = (w, h, 0, 0);
    if hull.len() >= 3 {
        // the pixel centres were the hull's corners: its true edge lies half a pixel further out
        let inside = |fx: f32, fy: f32| {
            (0..hull.len()).all(|k| {
                let (a, b) = (hull[k], hull[(k + 1) % hull.len()]);
                let (ax, ay, bx, by) = (a.0 as f32 + 0.5, a.1 as f32 + 0.5, b.0 as f32 + 0.5, b.1 as f32 + 0.5);
                let len = ((bx - ax).powi(2) + (by - ay).powi(2)).sqrt().max(1e-3);
                ((bx - ax) * (fy - ay) - (by - ay) * (fx - ax)) / len >= -0.5
            })
        };
        for y in y0..y1 {
            for x in x0..x1 {
                let mut n = 0;
                for sy in 0..4 {
                    for sx in 0..4 {
                        if inside(x as f32 + (sx as f32 + 0.5) / 4.0, y as f32 + (sy as f32 + 0.5) / 4.0) {
                            n += 1;
                        }
                    }
                }
                if n > 0 {
                    let i = (y * w + x) as usize;
                    cov[i] = n as f32 / 16.0;
                    mask[i] = true;
                    bx0 = bx0.min(x);
                    by0 = by0.min(y);
                    bx1 = bx1.max(x);
                    by1 = by1.max(y);
                }
            }
        }
    }
    if bx1 <= bx0 || by1 <= by0 {
        return;
    }
    let rect = (bx0 as u32, by0 as u32, (bx1 - bx0 + 1) as u32, (by1 - by0 + 1) as u32);
    let on = |x: i32, y: i32| x >= 0 && y >= 0 && x < w && y < h && mask[(y * w + x) as usize];
    // the same face without the sticker: its shape filled with the plastic, sunk a little,
    // darker along the edges the light comes over (top, left)
    let mut bare = CartFace { rgba: face.rgba.clone(), w: face.w, h: face.h };
    for y in (by0 - 1)..=(by1 + 1) {
        for x in (bx0 - 1)..=(bx1 + 1) {
            if x < 0 || y < 0 || x >= w || y >= h {
                continue;
            }
            // the shape grown by a pixel, so none of the sticker's edge is left
            let near = (-1..=1).any(|dy| (-1..=1).any(|dx| on(x + dx, y + dy)));
            if !near {
                continue;
            }
            let shade = (1..=3)
                .find(|k| !on(x, y - k) || !on(x - k, y))
                .map_or(if !on(x, y + 1) { 1.06 } else { 1.0 }, |k| 0.78 + 0.07 * (k - 1) as f32);
            let i = ((y * w + x) * 4) as usize;
            for c in 0..3 {
                bare.rgba[i + c] = (plastic[c] * shade).min(255.0).round() as u8;
            }
        }
    }
    crate::wear::wear_plastic(&mut bare, wear, seed, None);
    crate::wear::wear_plastic_shaped(face, wear, seed, Some(rect), Some(&mask));
    let before = face.rgba.clone();
    crate::wear::wear_label_shaped(face, rect, wear, seed, Some(&bare.rgba), Some(&mask), true);
    // the worn sticker meets the cart as softly as the print did
    for (i, c) in cov.iter().enumerate() {
        if *c > 0.0 && *c < 1.0 {
            for k in 0..3 {
                let v = before[i * 4 + k] as f32 * (1.0 - c) + face.rgba[i * 4 + k] as f32 * c;
                face.rgba[i * 4 + k] = v.round() as u8;
            }
        }
    }
}

fn clip_to_silhouette(s: &Spec, face: &mut CartFace) {
    for (px, cover) in face.rgba.chunks_exact_mut(4).zip(s.mask) {
        px[3] = ((px[3] as u32 * *cover as u32 + 127) / 255) as u8;
    }
}

pub fn label_colour(title: &str) -> [u8; 3] {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in title.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hsv_to_rgb((h % 360) as f32, 0.52, 0.74)
}

/// A disc picked black in the studio: the only colour a disc is offered.
pub fn disc_is_black(cart: &Cart) -> bool {
    match cart.shell {
        Some(s) => s.finish != slot_store::ShellFinish::Own,
        // Not chosen yet: black, the standard disc (Roy 24-dec).
        None => true,
    }
}

pub fn label_text(cart: &Cart) -> String {
    // A Sonic cart on Sonic & Knuckles' shelf plays as "... & Knuckles"; its label is its own.
    match cart.stem.strip_suffix(" & Knuckles") {
        Some(own) if slot_store::md::cached_is_sonic(&cart.rom) => clean_label(own),
        _ => clean_label(&cart.stem),
    }
}

pub fn clean_label(stem: &str) -> String {
    clean_label_with(stem, true)
}

/// The cart's printed text keeps the old look: a spaced hyphen is dropped, not shown as a colon.
pub fn clean_label_plain(stem: &str) -> String {
    clean_label_with(stem, false)
}

fn clean_label_with(stem: &str, colon_sep: bool) -> String {
    let mut bare = String::with_capacity(stem.len());
    let mut depth = 0u32;
    for ch in stem.chars() {
        match ch {
            '(' | '[' => depth += 1,
            ')' | ']' => depth = depth.saturating_sub(1),
            _ if depth == 0 => bare.push(ch),
            _ => {}
        }
    }

    let bare = article_first(&bare);
    let mut out = String::with_capacity(bare.len());
    let mut colon = false;
    for word in bare.split_whitespace() {
        if word == "-" {
            colon = colon_sep && !out.is_empty();
            continue;
        }
        if colon && !out.ends_with(':') {
            out.push(':');
        }
        colon = false;
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(word);
    }
    if out.is_empty() {
        stem.to_string()
    } else {
        out
    }
}

/// "Legend of Zelda, The - A Link" -> "The Legend of Zelda - A Link" (also ", A" / ", An" and the common French, German, Spanish, Italian, Dutch articles).
/// Sorting is untouched: the file name already sorts without the article.
const ARTICLES: [&str; 22] = [
    "The", "An", "A", "Les", "Le", "La", "L'", "Der", "Die", "Das", "El", "Los", "Las", "Il", "Lo",
    "Gli", "Un", "Una", "De", "Het", "Een", "I",
];

fn article_first(name: &str) -> String {
    for art in ARTICLES {
        let pat = format!(", {art}");
        let mut from = 0;
        while let Some(i) = name[from..].find(&pat) {
            let at = from + i;
            let after = &name[at + pat.len()..];
            if at > 0 && (after.is_empty() || after.starts_with(' ')) {
                let sep = if art.ends_with('\'') { "" } else { " " };
                return format!("{art}{sep}{}{}", name[..at].trim_start(), after);
            }
            from = at + pat.len();
        }
    }
    name.to_string()
}

pub fn label_tags(stem: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0u32;
    let mut cur = String::new();
    for ch in stem.chars() {
        match ch {
            '(' | '[' => {
                depth += 1;
                if depth == 1 {
                    cur.clear();
                    continue;
                }
            }
            ')' | ']' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    let t = cur.trim();
                    if !t.is_empty() {
                        out.push(t.to_string());
                    }
                    continue;
                }
            }
            _ => {}
        }
        if depth >= 1 {
            cur.push(ch);
        }
    }
    out
}

fn luma(px: &[u8]) -> u32 {
    (px[0] as u32 * 77 + px[1] as u32 * 150 + px[2] as u32 * 29) >> 8
}

fn shade_of(paint: &[u8], w: u32, h: u32, label: (u32, u32, u32, u32)) -> Vec<u32> {
    let (lx, ly, lw, lh) = label;
    let mut sum = 0u64;
    let mut n = 0u64;
    for y in 0..h {
        for x in 0..w {
            let i = ((y * w + x) * 4) as usize;
            if paint[i + 3] < 128 {
                continue;
            }
            let on_label = (lx..lx + lw).contains(&x) && (ly..ly + lh).contains(&y);
            if on_label {
                continue;
            }
            sum += u64::from(luma(&paint[i..]));
            n += 1;
        }
    }
    let mean = (sum / n.max(1)).max(1) as u32;
    paint
        .chunks_exact(4)
        .map(|px| (luma(px) * 256 / mean).clamp(176, 256))
        .collect()
}

/// The neutral shell asset for a mould: 50% grey plastic with the console name embossed on the
/// shoulder and the grey label box. `clear` makes the see-through variant, which is its own
/// asset with a rim and a sheen. The game's colour is blended on by `overlay`.
pub fn neutral_shell(mould: Mould, clear: bool) -> Vec<u8> {
    let s = spec(mould);
    assert_eq!(
        s.paint.len(),
        (s.w * s.h * 4) as usize,
        "cartridge template is not {}x{}",
        s.w,
        s.h
    );
    let shade = shade_of(s.paint, s.w, s.h, s.label);
    let mut rgba = vec![0u8; (s.w * s.h * 4) as usize];
    let inside = |x: i64, y: i64| {
        (0..i64::from(s.w)).contains(&x)
            && (0..i64::from(s.h)).contains(&y)
            && s.mask[(y * i64::from(s.w) + x) as usize] >= 128
    };
    for (i, (dst, shade)) in rgba.chunks_exact_mut(4).zip(shade).enumerate() {
        let (x, y) = ((i as u32 % s.w) as i64, (i as u32 / s.w) as i64);
        let grey = if clear {
            // Glassy plastic: flat 50% grey body, a darker rim where the walls are thick, and a
            // faint lighter diagonal sheen across the face.
            let rim = (1..=CLEAR_RIM as i64).find(|d| {
                ![(x - d, y), (x + d, y), (x, y - d), (x, y + d)]
                    .iter()
                    .all(|&(px, py)| inside(px, py))
            });
            let sheen = (x + y - i64::from(s.w) / 3).abs() < i64::from(s.w) / 14;
            match (rim, sheen) {
                (Some(_), _) => NEUTRAL - 28,
                (None, true) => NEUTRAL + 24,
                (None, false) => NEUTRAL,
            }
        } else {
            // The mould's shading (256 is unshaded) falls below 50% grey.
            NEUTRAL - ((256 - shade.min(256)) / 2) as u8
        };
        dst.copy_from_slice(&[grey, grey, grey, 255]);
    }
    let mut face = CartFace {
        rgba,
        w: s.w,
        h: s.h,
    };
    clip_to_silhouette(&s, &mut face);
    dress(&s, &mut face.rgba);
    face.rgba
}

fn dress(s: &Spec, rgba: &mut [u8]) {
    let (x0, y0, lw, lh) = s.label;
    for y in y0..y0 + lh {
        for x in x0..x0 + lw {
            let i = ((y * s.w + x) * 4) as usize;
            if rgba[i + 3] == 0 {
                continue;
            }
            rgba[i..i + 3].copy_from_slice(&LABEL_WELL);
        }
    }
    let title = match s.mould {
        Mould::Gba => "GAME BOY ADVANCE",
        Mould::Notched => "GAME BOY",
        Mould::Rounded => "GAME BOY COLOR",
        // The TV carts carry no name above a label that runs to their top edge.
        Mould::Nes | Mould::SnesNtsc | Mould::SnesPal | Mould::SgbNtsc | Mould::SgbPal | Mould::Disc | Mould::Md | Mould::MdJp | Mould::MdSk | Mould::Pinball => return,
    };
    stamp_console(rgba, s.w, s.h, title, y0);
}

fn stamp_console(rgba: &mut [u8], w: u32, h: u32, title: &str, label_top: u32) {
    let Some(font) = text::label_font() else {
        return;
    };
    let band = label_top.max(1);
    let layout = text::fit_box(font, title, w as f32 * 0.72, band as f32, 2, 26.0, 9.0);
    let cov = text::coverage(w, band, &layout);
    let mut ink_top = band;
    let mut ink_bottom = 0u32;
    for y in 0..band {
        let row = &cov[(y * w) as usize..(y * w + w) as usize];
        if row.iter().any(|a| *a > 0) {
            ink_top = ink_top.min(y);
            ink_bottom = y;
        }
    }
    if ink_bottom < ink_top {
        return;
    }
    let text_h = ink_bottom - ink_top + 1;
    let dest_top = label_top.saturating_sub(3 + text_h);
    for y in ink_top..=ink_bottom {
        let dy = dest_top + (y - ink_top);
        if dy >= h {
            continue;
        }
        for x in 0..w {
            let a = cov[(y * w + x) as usize] as u32;
            if a == 0 {
                continue;
            }
            let i = ((dy * w + x) * 4) as usize;
            if rgba[i + 3] == 0 {
                continue;
            }
            let base = [rgba[i], rgba[i + 1], rgba[i + 2]];
            let ink = relief(base);
            for c in 0..3 {
                rgba[i + c] = ((ink[c] as u32 * a + base[c] as u32 * (255 - a)) / 255) as u8;
            }
        }
    }
}

/// The embossed name is a darker grey than the plastic around it; the overlay then darkens
/// whatever colour the game sets by the same proportion.
fn relief(px: [u8; 3]) -> [u8; 3] {
    px.map(|c| (c as u32 * 3 / 5) as u8)
}

const CLEAR_RIM: u32 = 5;

/// How much of a clear shell is opaque: 80%, the board a little more in view again (Roy 2026-11-13;
/// 88% on 2026-11-12, st7).
const CLEAR_ALPHA: u8 = 204;

/// The neutral shell's flat plastic: 50% grey, the level that leaves the game's colour as it is.
const NEUTRAL: u8 = 128;

/// Photoshop's Overlay blend of one channel: the neutral shell is the base layer and the game's
/// colour the blend layer. A base of 50% grey gives the colour exactly, a darker base darkens it
/// toward black and a lighter base lightens it toward white, so the shell's highlights, shadows
/// and embossed console name all follow whatever colour the game sets.
fn overlay(base: u8, colour: u8) -> u8 {
    let (base, colour) = (i32::from(base), i32::from(colour));
    let out = if base >= i32::from(NEUTRAL) {
        colour + ((255 - colour) * (base - i32::from(NEUTRAL)) + 63) / 127
    } else {
        colour - (colour * (i32::from(NEUTRAL) - base) + 64) / i32::from(NEUTRAL)
    };
    out.clamp(0, 255) as u8
}

/// The SNES carts' security screws are steel whatever the plastic's colour (Roy 2026-11-15).
const SCREW_STEEL: [u8; 3] = [0xa4, 0xa6, 0xaa];

/// How much of a pixel is the head of one of the SNES carts' screws, 0 to 255: where
/// tools/carts/snes_render.py and snes_pal_render.py put them (gamebit), in asset pixels.
fn screw_cover(mould: Mould, x: u32, y: u32) -> u32 {
    let (heads, r): (&[(f32, f32)], f32) = match mould {
        Mould::SnesNtsc => (&[(31.5, 211.0), (328.5, 211.0)], 4.6),
        Mould::SnesPal => (&[(21.5, 211.0), (314.5, 211.0)], 4.6),
        _ => return 0,
    };
    let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
    heads
        .iter()
        .map(|&(cx, cy)| ((r + 0.5 - ((px - cx).powi(2) + (py - cy).powi(2)).sqrt()).clamp(0.0, 1.0) * 255.0) as u32)
        .max()
        .unwrap_or(0)
}

fn shell_face(s: &Spec, shell: &Shell) -> CartFace {
    let clear = shell.finish.clear();
    let src = bitmaps::shell_asset(s.mould, clear);
    assert_eq!(
        src.len(),
        (s.w * s.h * 4) as usize,
        "shell bitmap is not {}x{}",
        s.w,
        s.h
    );
    let mut rgba = src.to_vec();
    // The neutral asset is blended with the game's colour everywhere but the label box, which
    // stays the grey of the asset. A clear shell is its own asset with real transparency: what the
    // compositor drew underneath (the board) shows through and stays put while the shell moves.
    // The label box stays opaque.
    let (lx, ly, lw, lh) = s.label;
    for y in 0..s.h {
        for x in 0..s.w {
            let on_label = (lx..lx + lw).contains(&x) && (ly..ly + lh).contains(&y);
            let i = ((y * s.w + x) * 4) as usize;
            if !on_label {
                let metal = screw_cover(s.mould, x, y);
                for c in 0..3 {
                    let plastic = overlay(rgba[i + c], shell.colour[c]) as u32;
                    let steel = overlay(rgba[i + c], SCREW_STEEL[c]) as u32;
                    rgba[i + c] = ((steel * metal + plastic * (255 - metal) + 127) / 255) as u8;
                }
            }
            // The asset's own alpha is kept: its transparent corners and sides hold stray RGB
            // (often white), and only the alpha stops that being drawn.
            let own = u32::from(rgba[i + 3]);
            rgba[i + 3] = if on_label {
                255
            } else if clear {
                ((own * u32::from(CLEAR_ALPHA) + 127) / 255) as u8
            } else {
                own as u8
            };
        }
    }
    if shell.finish == Finish::Metallic {
        metal(&mut rgba, src, s, shell.colour);
    }
    CartFace {
        rgba,
        w: s.w,
        h: s.h,
    }
}

/// Gold paint, as on Nintendo's gold NES carts: the moulding's light and shade pushed harder,
/// a broad soft highlight running down the cart at a slant with a duller band after it, and a
/// faint fine grain in the paint. The label box is left as it is.
/// METAL is how hard all that is pushed over the plain moulding (1.0 was the first, too strong
/// for Roy, 2026-11-07).
const METAL: f32 = 0.6;

fn metal(rgba: &mut [u8], neutral: &[u8], s: &Spec, colour: [u8; 3]) {
    let k = METAL;
    let (lx, ly, lw, lh) = s.label;
    let shine = lerp(colour, [0xff; 3], 150, 255);
    for y in 0..s.h {
        for x in 0..s.w {
            if (lx..lx + lw).contains(&x) && (ly..ly + lh).contains(&y) {
                continue;
            }
            let i = ((y * s.w + x) * 4) as usize;
            if rgba[i + 3] == 0 {
                continue;
            }
            let shade = (neutral[i..i + 3].iter().map(|&c| c as f32).sum::<f32>() / 3.0 / 128.0)
                .clamp(0.0, 2.0);
            let lit = shade + (0.12 + 0.95 * shade.powf(2.2) - shade) * k;
            let u = x as f32 / s.w as f32 * 0.75 + y as f32 / s.h as f32 * 0.25;
            let band = |at: f32, width: f32| (-((u - at) / width).powi(2)).exp();
            let highlight = (0.75 * band(0.30, 0.08) + 0.30 * band(0.56, 0.06)) * (0.4 + 0.6 * k);
            let dull = 1.0 - (0.32 * band(0.76, 0.10) + 0.15 * band(0.12, 0.06)) * k;
            let grain = 1.0 + ((fleck_noise(x, y) % 9) as f32 - 4.0) * 0.006;
            for c in 0..3 {
                let body = colour[c] as f32 * lit * dull * grain;
                let v = body + (shine[c] as f32 - body).max(0.0) * highlight * shade.min(1.2);
                rgba[i + c] = v.clamp(0.0, 255.0) as u8;
            }
        }
    }
}

/// Glitter's flecks, over the shell and its bare well alike. In clear plastic they are sparse
/// white specks; in solid glitter plastic (Pokémon Gold and Silver) they are dense and fine,
/// most a lighter shade of the plastic catching the light, some a darker one.
fn sparkle(s: &Spec, finish: Finish, face: &mut CartFace) {
    for y in 0..s.h {
        for x in 0..s.w {
            let i = ((y * s.w + x) * 4) as usize;
            if face.rgba[i + 3] == 0 {
                continue;
            }
            let body = [face.rgba[i], face.rgba[i + 1], face.rgba[i + 2]];
            match finish {
                Finish::Glitter if fleck(x, y) => {
                    face.rgba[i..i + 3].copy_from_slice(&lerp(body, [0xff; 3], 100, 255));
                    face.rgba[i + 3] = 255;
                }
                Finish::SolidGlitter => {
                    let h = fleck_noise(x, y) % 1000;
                    let to = match h {
                        0..=59 => lerp(body, [0xff; 3], 40 + (h % 5) * 25, 255),
                        60..=89 => lerp(body, [0; 3], 50, 255),
                        _ => continue,
                    };
                    face.rgba[i..i + 3].copy_from_slice(&to);
                }
                _ => {}
            }
        }
    }
}

fn fleck_noise(x: u32, y: u32) -> u32 {
    let mut h = x.wrapping_mul(0x9e37_79b9) ^ y.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 15;
    h.wrapping_mul(0x2c1b_3c6d) >> 7
}

fn fleck(x: u32, y: u32) -> bool {
    let mut h = x.wrapping_mul(0x9e37_79b9) ^ y.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h.is_multiple_of(100)
}

fn lerp(a: [u8; 3], b: [u8; 3], num: u32, den: u32) -> [u8; 3] {
    let mut out = [0u8; 3];
    for c in 0..3 {
        out[c] = ((a[c] as u32 * (den - num) + b[c] as u32 * num) / den) as u8;
    }
    out
}

/// With no sticker, the label recess is bare plastic: the shell's art under the label, its
/// well's walls and floor and round corners, in the shell's own colour, with the mark the
/// moulding leaves there. A clear shell's well is as see-through as the rest of it.
fn plastic_label_bed(s: &Spec, shell: &Shell, face: &mut CartFace) {
    let (lx, ly, lw, lh) = s.label;
    let on_label = |x: u32, y: u32| (lx..lx + lw).contains(&x) && (ly..ly + lh).contains(&y);
    // The plastic's own opacity: the most common one on the shell, so the see-through bits of
    // its art (vents, gaps) never thin out a solid cart's recess (an average did: 97%).
    let mut count = [0u32; 256];
    for y in 0..s.h {
        for x in 0..s.w {
            let i = (y * s.w + x) as usize;
            if on_label(x, y) || s.mask[i] < 250 {
                continue;
            }
            count[face.rgba[i * 4 + 3] as usize] += 1;
        }
    }
    let Some((alpha, _)) = count.iter().enumerate().filter(|(_, n)| **n > 0).max_by_key(|(_, n)| **n) else {
        return;
    };
    let alpha = alpha as u8;
    // The round sink mark the moulding leaves in a cart's well, where it was screwed or
    // pinned shut, as a fraction of the well and of the cart's width. The Game Boy Color's is
    // a small real hole; the SNES carts show none.
    let mark = match s.mould {
        Mould::Notched => Some((
            0.5,
            0.522 * s.h as f32 / lh as f32 - ly as f32 / lh as f32,
            8.0 / 312.0,
            Mark::Sink(0.30),
        )),
        Mould::Gba => Some((0.48, 0.44, 0.026, Mark::Sink(0.40))),
        Mould::Rounded => Some((0.5, 0.65, 0.012, Mark::Hole)),
        // The NES cart's art has its own, from the photo it was drawn from.
        Mould::Nes | Mould::SnesNtsc | Mould::SnesPal | Mould::SgbNtsc | Mould::SgbPal | Mould::Disc | Mould::Md | Mould::MdJp | Mould::MdSk | Mould::Pinball => None,
    };
    let (dimple_x, dimple_y, dimple_r, kind) = match mark {
        Some((fx, fy, fr, kind)) => (lw as f32 * fx, lh as f32 * fy, s.w as f32 * fr, kind),
        None => (-1e4, -1e4, 1.0, Mark::Sink(0.0)),
    };
    for y in 0..lh {
        for x in 0..lw {
            let (dx, dy) = (x as f32 - dimple_x, y as f32 - dimple_y);
            let dimple = match kind {
                Mark::Sink(strength) => screw_dimple(dx, dy, dimple_r, strength),
                Mark::Hole => screw_hole(dx, dy, dimple_r),
            };
            let d = (((y + ly) * s.w + x + lx) * 4) as usize;
            for c in 0..3 {
                let px = overlay(face.rgba[d + c], shell.colour[c]) as f32 * dimple;
                face.rgba[d + c] = px.clamp(0.0, 255.0) as u8;
            }
            face.rgba[d + 3] = alpha;
        }
    }
}

/// A Game Boy pak's bare label recess shows a small round sink mark from the moulding: a
/// shallow dish with a soft rim and a tiny bump in its middle. Returns how much a pixel at
/// (dx, dy) from its centre is lit, lit from above like the rest of the shell, averaged over
/// 4x4 samples.
fn screw_dimple(dx: f32, dy: f32, radius: f32, strength: f32) -> f32 {
    if dx.abs() > radius * 1.5 || dy.abs() > radius * 1.5 {
        return 1.0;
    }
    let profile = |t: f32| {
        let dish = if t < 1.0 {
            -(1.0 - t * t).max(0.0).powf(0.6) + 0.25 * (-(t / 0.28).powi(2)).exp()
        } else {
            0.0
        };
        dish + 0.18 * (-((t - 1.02) / 0.10).powi(2)).exp()
    };
    let depth = radius * 0.22;
    let (lx, ly, lz) = {
        let (x, y, z) = (-0.25f32, -0.75f32, 0.62f32);
        let n = (x * x + y * y + z * z).sqrt();
        (x / n, y / n, z / n)
    };
    let mut sum = 0.0;
    for sy in 0..4 {
        for sx in 0..4 {
            let px = dx + (sx as f32 + 0.5) / 4.0 - 0.5;
            let py = dy + (sy as f32 + 0.5) / 4.0 - 0.5;
            let r = (px * px + py * py).sqrt().max(1e-3);
            let t = r / radius;
            let slope = (profile(t + 0.02) - profile(t - 0.02)) / 0.04 * depth / radius;
            let (gx, gy) = (slope * px / r, slope * py / r);
            let lit = (-gx * lx - gy * ly + lz) / (gx * gx + gy * gy + 1.0).sqrt();
            // Faint: it catches the light, it does not draw the eye.
            sum += 1.0 + (lit / lz - 1.0) * strength;
        }
    }
    sum / 16.0
}

/// A Game Boy Color pak's well has a small hole right through: dark inside, its lower rim
/// catching the light. Returns how much a pixel at (dx, dy) from its centre is lit, averaged
/// over 4x4 samples.
fn screw_hole(dx: f32, dy: f32, radius: f32) -> f32 {
    if dx.abs() > radius * 2.0 || dy.abs() > radius * 2.0 {
        return 1.0;
    }
    let mut sum = 0.0;
    for sy in 0..4 {
        for sx in 0..4 {
            let px = dx + (sx as f32 + 0.5) / 4.0 - 0.5;
            let py = dy + (sy as f32 + 0.5) / 4.0 - 0.5;
            let t = (px * px + py * py).sqrt() / radius;
            sum += if t < 1.0 {
                0.18
            } else if t < 1.35 && py > 0.0 {
                1.0 + 0.10 * (py / (t * radius))
            } else {
                1.0
            };
        }
    }
    sum / 16.0
}

#[derive(Clone, Copy)]
enum Mark {
    /// A shallow dish, this lit.
    Sink(f32),
    Hole,
}

/// A cart with no label art has no sticker at all: its title is written straight onto the
/// plastic in marker, dark on a Game Boy pak and white on a GBA cart or any near-black pak,
/// unless another marker was picked for it.
fn generated_label(s: &Spec, shell: &Shell, title: &str, marker: Option<[u8; 3]>) -> Vec<u8> {
    title_ink(s, shell, title, marker, 1)
}

/// The title in marker on a clear ground the size of the label's well, `times` as large.
fn title_ink(s: &Spec, shell: &Shell, title: &str, marker: Option<[u8; 3]>, times: u32) -> Vec<u8> {
    let (_, _, lw, lh) = s.label;
    let mut seed: u64 = 0x9e37_79b9_7f4a_7c15;
    for b in title.as_bytes() {
        seed = (seed ^ *b as u64).wrapping_mul(0x0000_0100_0000_01b3);
    }
    let mut rgba = vec![0u8; (lw * lh * times * times * 4) as usize];
    let Some(font) = text::marker_font() else {
        return rgba;
    };
    let room_w = (lw - 2 * PAD) as f32;
    let room_h = (lh - 2 * PAD) as f32;
    let max_px = match s.mould {
        Mould::Gba | Mould::SnesNtsc | Mould::SnesPal | Mould::SgbNtsc | Mould::SgbPal | Mould::Disc | Mould::Md | Mould::MdJp | Mould::MdSk | Mould::Pinball => {
            lh as f32 / 2.1
        }
        Mould::Notched | Mould::Rounded | Mould::Nes => room_h / 2.6,
    };
    let mut layout = text::fit_box(font, title, room_w, room_h, MAX_LINES, max_px, MIN_PX);
    layout.tracking = 0.0;
    // The same lines, only written larger.
    layout.px *= times as f32;
    let near_black = shell.colour.iter().map(|&c| u32::from(c)).sum::<u32>() < 3 * 0x30;
    let (ink, strength) = match s.mould {
        Mould::Notched
        | Mould::Rounded
        | Mould::Nes
        | Mould::SnesNtsc
        | Mould::SnesPal
        | Mould::SgbNtsc
        | Mould::SgbPal
            if !near_black =>
        {
            ([0x1b, 0x1c, 0x24], 235)
        }
        _ => ([0xf2, 0xf0, 0xea], 245),
    };
    let ink = marker.unwrap_or(ink);
    for (i, a) in text::marker_coverage(lw * times, lh * times, &layout, seed)
        .into_iter()
        .enumerate()
    {
        if a == 0 {
            continue;
        }
        let a = (a as u32 * strength / 255) as u8;
        rgba[i * 4..i * 4 + 4].copy_from_slice(&[ink[0], ink[1], ink[2], a]);
    }
    rgba
}

/// The stickers sit a little inside their well, so its edge shows round them (Roy 2026-11-15):
/// left, right, top and bottom, in the art's pixels. The NES and American SNES ones still run
/// over the top edge. The American SNES well (x 70..=291, floor down to y 101, made 4px deeper so
/// the sticker fits whole, Roy 2026-11-15): its sticker leaves 1px each side and 2px below,
/// its proportions the original label's.
fn label_inset(mould: Mould) -> (u32, u32, u32, u32) {
    match mould {
        Mould::Nes => (2, 2, 0, 2),
        Mould::SnesNtsc => (3, 1, 0, 2),
        Mould::SnesPal => (1, 1, 0, 2),
        Mould::Md | Mould::MdJp => (1, 1, 0, 2),
        // Set a little high in the well: even margins read as sitting too low (Roy 2026-11-15).
        Mould::Gba | Mould::Notched | Mould::Rounded => (1, 1, 0, 2),
        Mould::SgbNtsc | Mould::SgbPal | Mould::Disc | Mould::MdSk | Mould::Pinball => (0, 0, 0, 0),
    }
}

/// How dark a sticker's drop shadow falls on the plastic, row by row below its bottom edge:
/// small and sharp, as a sheet of paper lying on the cart (Roy 2026-11-15).
const STICKER_SHADOW: [u32; 1] = [100];

/// Where the sticker itself lies: its well less the margin round it.
fn sticker_rect(s: &Spec) -> (u32, u32, u32, u32) {
    let (wx, wy, ww, wh) = s.label;
    let (il, ir, it, ib) = label_inset(s.mould);
    (wx + il, wy + it, ww - il - ir, wh - it - ib)
}

/// How much of each pixel of the face the pasted sticker covers (0..=1): its rounded corners
/// as `paste_label` draws them.
fn label_cover(s: &Spec) -> Vec<f32> {
    let (lx, ly, lw, lh) = sticker_rect(s);
    let mut cover = vec![0f32; (s.w * s.h) as usize];
    for y in 0..lh {
        for x in 0..lw {
            let c = match s.square_top {
                true => corner_cover(x, y + lh, lw, 2 * lh, s.radius),
                false => corner_cover(x, y, lw, lh, s.radius),
            };
            if y + ly < s.h && x + lx < s.w {
                cover[((y + ly) * s.w + x + lx) as usize] = c as f32 / 255.0;
            }
        }
    }
    cover
}

fn paste_label(s: &Spec, face: &mut CartFace, label: &[u8], paper: bool) {
    let (_, _, ww, wh) = s.label;
    let (lx, ly, lw, lh) = sticker_rect(s);
    let shape = |x: u32, y: u32| match s.square_top {
        true => corner_cover(x, y + lh, lw, 2 * lh, s.radius),
        false => corner_cover(x, y, lw, lh, s.radius),
    };
    // The American SNES well's floor a touch lighter than the plastic round it, so the margin
    // round its sticker shows (Roy 2026-11-15). Its visible well: x 70..=291, floor down to
    // y 101, its lower corners round (radius 7); it runs out over the top edge.
    if s.mould == Mould::SnesNtsc {
        let (fx, fw, fh) = (70u32, 222u32, 102u32);
        for y in 0..fh {
            for x in 0..fw {
                let k = corner_cover(x, y + fh, fw, 2 * fh, 7.0);
                if k == 0 {
                    continue;
                }
                let d = ((y * s.w + x + fx) * 4) as usize;
                for c in 0..3 {
                    let v = face.rgba[d + c] as u32;
                    let lit = (v * 107 / 100 + 4).min(255);
                    face.rgba[d + c] = ((lit * k + v * (255 - k)) / 255) as u8;
                }
            }
        }
        // its side walls barely show in the art: a fine shadowed edge down each side, down to
        // where the lower corners start to round
        for x in [fx - 1, fx + fw] {
            for y in 0..fh - 7 {
                let d = ((y * s.w + x) * 4) as usize;
                for c in 0..3 {
                    face.rgba[d + c] = (face.rgba[d + c] as u32 * 60 / 100) as u8;
                }
            }
        }
    }
    // A printed sticker casts a small sharp shadow below it; the marker's ink does not.
    if paper {
        for (k, strength) in STICKER_SHADOW.iter().enumerate() {
            let y = lh + k as u32;
            if y + ly >= s.h {
                break;
            }
            for x in 0..lw {
                // the sticker's own bottom row, its round corners included, dropped k + 1 rows
                let cast = shape(x, lh - 1) * strength / 255;
                let d = (((y + ly) * s.w + x + lx) * 4) as usize;
                for c in 0..3 {
                    face.rgba[d + c] = (face.rgba[d + c] as u32 * (255 - cast) / 255) as u8;
                }
            }
        }
    }
    // The art is made for the whole well: drawn smaller into the inset sticker, its proportions
    // kept as the original label's (Roy 2026-11-15): scaled evenly to cover the sticker, the bit
    // over shared out between both sides, and on a sticker running over the top edge all off its
    // foot, so the top stays whole.
    let k = (lw as f32 / ww as f32).max(lh as f32 / wh as f32);
    let ox = (lw as f32 - ww as f32 * k) / 2.0;
    let oy = if s.square_top { 0.0 } else { (lh as f32 - wh as f32 * k) / 2.0 };
    for y in 0..lh {
        for x in 0..lw {
            let px = sample(label, ww, wh, (x as f32 + 0.5 - ox) / k, (y as f32 + 0.5 - oy) / k);
            // A sticker that wraps over the top edge is square there: measure its corners
            // as if it went on above.
            let a = px[3] as u32 * shape(x, y) / 255;
            if a == 0 {
                continue;
            }
            let d = (((y + ly) * s.w + x + lx) * 4) as usize;
            // A Mega Drive label's top fades into the dark shell, as on the real sticker.
            let mut px = px;
            if matches!(s.mould, Mould::Md | Mould::MdJp) && y < MD_FADE {
                let t = (y as f32 + 0.5) / MD_FADE as f32;
                let k = 0.15 + 0.85 * t * t * (3.0 - 2.0 * t);
                for c in 0..3 {
                    px[c] = (px[c] as f32 * k).round() as u8;
                }
            }
            for c in 0..3 {
                face.rgba[d + c] =
                    ((px[c] as u32 * a + face.rgba[d + c] as u32 * (255 - a) + 127) / 255)
                        as u8;
            }
            // Paper is opaque: on a clear shell the recess under it is see-through plastic,
            // and the sticker must not take that over.
            face.rgba[d + 3] = (a + (face.rgba[d + 3] as u32 * (255 - a) + 127) / 255) as u8;
        }
    }
}

/// The `w`x`h` RGBA image at (`fx`, `fy`), bilinear, colour weighted by its alpha.
pub(crate) fn sample(img: &[u8], w: u32, h: u32, fx: f32, fy: f32) -> [u8; 4] {
    if w == 0 || h == 0 {
        return [0; 4];
    }
    let (x, y) = ((fx - 0.5).clamp(0.0, (w - 1) as f32), (fy - 0.5).clamp(0.0, (h - 1) as f32));
    let (x0, y0) = (x as u32, y as u32);
    let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
    let (tx, ty) = (x - x0 as f32, y - y0 as f32);
    let mut acc = [0f32; 4];
    for (xx, yy, k) in [(x0, y0, (1.0 - tx) * (1.0 - ty)), (x1, y0, tx * (1.0 - ty)), (x0, y1, (1.0 - tx) * ty), (x1, y1, tx * ty)] {
        let p = &img[((yy * w + xx) * 4) as usize..][..4];
        let a = p[3] as f32 * k;
        for c in 0..3 {
            acc[c] += p[c] as f32 * a;
        }
        acc[3] += a;
    }
    let a = acc[3].max(1e-6);
    [(acc[0] / a).round() as u8, (acc[1] / a).round() as u8, (acc[2] / a).round() as u8, acc[3].round().min(255.0) as u8]
}

/// How much of a pixel a sticker with rounded corners covers, 0 to 255.
fn corner_cover(x: u32, y: u32, w: u32, h: u32, r: f32) -> u32 {
    if r <= 0.0 {
        return 255;
    }
    let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
    let cx = px.clamp(r, w as f32 - r);
    let cy = py.clamp(r, h as f32 - r);
    let d = ((px - cx).powi(2) + (py - cy).powi(2)).sqrt();
    ((r + 0.5 - d).clamp(0.0, 1.0) * 255.0) as u32
}

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> [u8; 3] {
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;
    let (r, g, b) = match (h / 60.0) as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    [
        ((r + m) * 255.0).round() as u8,
        ((g + m) * 255.0).round() as u8,
        ((b + m) * 255.0).round() as u8,
    ]
}
