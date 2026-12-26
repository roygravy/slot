use std::sync::OnceLock;

use slot_gfx::OUT_W;

use crate::art::decode_png_bytes;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Mould {
    Gba,
    Notched,
    Rounded,
    /// The NES's grey toaster cart.
    Nes,
    /// The American SNES cart, ridged sides and a raised middle.
    SnesNtsc,
    /// The European SNES and Super Famicom cart: smaller, rounded ends, an inset label.
    SnesPal,
    /// The American Super Game Boy: the ridged SNES cart, taller, a Game Boy bay in its top.
    SgbNtsc,
    /// The European and Japanese Super Game Boy, and the Super Game Boy 2.
    SgbPal,
    /// The PlayStation's cd: round, drawn in code (`disc.rs`).
    Disc,
    /// The American and European Genesis / Mega Drive cart: a black block, rounded sides.
    Md,
    /// The Japanese Mega Drive cart: a narrower block with ribbed grips on its sides.
    MdJp,
    /// Sonic & Knuckles: the lock-on cart, a Genesis cart under a logo block, a connector
    /// and a roll-top lid; finished art (previews/sk-lockon/), no colour of its own.
    MdSk,
    /// Pokémon Pinball's rumble cart: a Game Boy pak with the battery part above its label;
    /// finished art from Roy's photos (assets/pinball_cart.png, the Japanese one _jp), no
    /// colour of its own.
    Pinball,
}

impl Mould {
    pub const ALL: [Mould; 13] = [
        Mould::Gba,
        Mould::Notched,
        Mould::Rounded,
        Mould::Nes,
        Mould::SnesNtsc,
        Mould::SnesPal,
        Mould::SgbNtsc,
        Mould::SgbPal,
        Mould::Disc,
        Mould::Md,
        Mould::MdJp,
        Mould::MdSk,
        Mould::Pinball,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    /// The cart's box on the shelf, in pixels. Not to scale between consoles: an SNES cart
    /// stands a little wider than a Game Boy pak rather than twice as wide.
    pub fn size(self) -> (u32, u32) {
        match self {
            Mould::Gba => (GBA_CART_W, GBA_CART_H),
            Mould::Notched | Mould::Rounded | Mould::Nes => (GB_CART_W, GB_CART_H),
            Mould::SnesNtsc => (SNES_CART_W, SNES_CART_H),
            Mould::SnesPal => (SNES_PAL_CART_W, SNES_PAL_CART_H),
            Mould::SgbNtsc => (SGB_CART_W, SGB_CART_H),
            Mould::SgbPal => (SGB_PAL_CART_W, SGB_PAL_CART_H),
            Mould::Disc => (crate::disc::DISC_D, crate::disc::DISC_D),
            Mould::Md | Mould::MdJp => (MD_CART_W, MD_CART_H),
            Mould::MdSk => (MD_SK_CART_W, MD_SK_CART_H),
            Mould::Pinball => (PINBALL_CART_W, PINBALL_CART_H),
        }
    }

    /// A TV console's cart: its art comes as a full set of cart, neutral, clear, interior
    /// and board, all the cart's own size.
    pub fn tv(self) -> bool {
        matches!(
            self,
            Mould::Nes | Mould::SnesNtsc | Mould::SnesPal | Mould::SgbNtsc | Mould::SgbPal | Mould::Md | Mould::MdJp | Mould::MdSk
        )
    }

    /// A Super Game Boy: its art is finished, sticker and plastic, one picture per model.
    pub fn sgb(self) -> bool {
        matches!(self, Mould::SgbNtsc | Mould::SgbPal)
    }
}

pub const GBA_CART_W: u32 = 360;
pub const GBA_CART_H: u32 = 212;
pub const GB_CART_W: u32 = 312;
pub const GB_CART_H: u32 = 337;
/// The Pinball cart, drawn at shelf size (as high as a Game Boy pak) so it stays sharp.
pub const PINBALL_CART_W: u32 = 256;
pub const PINBALL_CART_H: u32 = 337;
/// The same cart drawn at the size the shelf shows it at rest in the middle (0.88 of its box):
/// laid on whole pixels at 1:1, so its slanted sides are not resampled.
pub const PINBALL_REST_W: u32 = 225;
pub const PINBALL_REST_H: u32 = 297;
pub const SNES_CART_W: u32 = 360;
pub const SNES_CART_H: u32 = 231;
/// The Genesis cart, 0.82 of the American SNES cart's width as the real ones are; art from
/// previews/genesis-slot/carts/genesis_render.py.
pub const MD_CART_W: u32 = 320;
pub const MD_CART_H: u32 = 206;
/// Sonic & Knuckles: the logo block and lid stand wider than the Genesis cart under them.
pub const MD_SK_CART_W: u32 = 358;
pub const MD_SK_CART_H: u32 = 257;
/// Sonic & Knuckles as the slot band, its lid open for a Sonic cart (Roy 20-dec: as the Super
/// Game Boy): `SK_BAND_H` tall, the S&K at `SK_SCALE` of its shelf size (Roy: smaller, so the
/// titles show), its top `SK_TOP` under the band's top.
pub const SK_BAND_H: u32 = 140;
pub const SK_SCALE: f32 = 1.0;
pub const SK_TOP: f32 = 8.0 * SK_SCALE;
/// Its lid band (back, connector, lid, side walls), the Sonic cart's foot 6 px under it.
pub const SK_LID_H: f32 = 67.0 * SK_SCALE;
/// The lid's steps from shut to rolled back; one more is open with a seated cart's shade.
pub const SK_LID_FRAMES: usize = 8;
pub const SNES_PAL_CART_W: u32 = 336;
pub const SNES_PAL_CART_H: u32 = 228;
pub const SGB_CART_W: u32 = 360;
pub const SGB_CART_H: u32 = 315;
pub const SGB_PAL_CART_W: u32 = 336;
pub const SGB_PAL_CART_H: u32 = 319;
pub const BOARD_W: u32 = GBA_CART_W;
pub const BOARD_H: u32 = GBA_CART_H;
pub const SOCKET_W: u32 = 64;
pub const SOCKET_H: u32 = 46;
pub const CHIP_W: u32 = 59;
pub const CHIP_H: u32 = 41;
/// The slot strips are drawn 720 wide: a 4:3 canvas shows their middle, a 3:2 one all of it.
pub const SLOT_W: u32 = 720;
pub const SLOT_H: u32 = 58;
/// The band while the Super Game Boy is in: its top stands above the console's.
pub const SGB_BAND_H: u32 = 87;
/// The Genesis band: the body's 58 rows and the round bump with the slot standing 42 above it.
pub const MD_BAND_H: u32 = 72;
pub const MD_RISE: u32 = MD_BAND_H - SLOT_H;
pub const PORT_W: u32 = OUT_W;
pub const PORT_H: u32 = SLOT_H;
pub const PLUG_W: u32 = 92;
pub const PLUG_H: u32 = 244;
pub const ADAPTER_W: u32 = 290;
pub const ADAPTER_H: u32 = 180;

const GBA_CART_PNG: &[u8] = include_bytes!("../../../assets/gba_cart.png");
const GB_CART_PNG: &[u8] = include_bytes!("../../../assets/gb_cart.png");
const GBC_CART_PNG: &[u8] = include_bytes!("../../../assets/gbc_cart.png");
const GBA_INTERIOR_PNG: &[u8] = include_bytes!("../../../assets/gba_interior.png");
const GB_INTERIOR_PNG: &[u8] = include_bytes!("../../../assets/gb_interior.png");
const GBC_INTERIOR_PNG: &[u8] = include_bytes!("../../../assets/gbc_interior.png");
const GB_BOARD_PNG: &[u8] = include_bytes!("../../../assets/gb_board.png");
const BOARD_PNG: &[u8] = include_bytes!("../../../assets/board.png");
const SOCKET_PNG: &[u8] = include_bytes!("../../../assets/socket.png");
const CHIP_PNG: &[u8] = include_bytes!("../../../assets/chip.png");
const SLOT_BACK_DARK_PNG: &[u8] = include_bytes!("../../../assets/slot_back_dark.png");
const SLOT_BACK_LIGHT_PNG: &[u8] = include_bytes!("../../../assets/slot_back_light.png");
const SLOT_FRONT_DARK_PNG: &[u8] = include_bytes!("../../../assets/slot_front_dark.png");
const SLOT_FRONT_LIGHT_PNG: &[u8] = include_bytes!("../../../assets/slot_front_light.png");
const SLOT_BACK_GB_DARK_PNG: &[u8] = include_bytes!("../../../assets/slot_back_gb_dark.png");
const SLOT_FRONT_GB_DARK_PNG: &[u8] = include_bytes!("../../../assets/slot_front_gb_dark.png");
const SLOT_BACK_GB_LIGHT_PNG: &[u8] = include_bytes!("../../../assets/slot_back_gb_light.png");
const SLOT_FRONT_GB_LIGHT_PNG: &[u8] = include_bytes!("../../../assets/slot_front_gb_light.png");
const POWER_KNOB_DARK_PNG: &[u8] = include_bytes!("../../../assets/power_knob_dark.png");
const POWER_KNOB_LIGHT_PNG: &[u8] = include_bytes!("../../../assets/power_knob_light.png");
const POWER_TAB_DARK_PNG: &[u8] = include_bytes!("../../../assets/power_tab_dark.png");
const POWER_TAB_LIGHT_PNG: &[u8] = include_bytes!("../../../assets/power_tab_light.png");
/// The original Game Boy's power switch, from `tools/power_switch.py`: the knob on the band's
/// top edge (its plate's left edge `POWER_KNOB_PAD` px in) and the lock tab.
pub const POWER_KNOB_W: u32 = 23;
pub const POWER_KNOB_H: u32 = 11;
pub const POWER_KNOB_PAD: u32 = 3;
pub const POWER_TAB_W: u32 = 17;
pub const POWER_TAB_H: u32 = 7;
/// The tab behind the clear slot's plastic (power_tab_behind): how far its soft sides reach, how
/// much longer than the tab it is, and its size with both.
pub const POWER_TAB_PAD: u32 = 4;
pub const POWER_TAB_EXTRA: u32 = 10;
pub const POWER_TAB_BEHIND_W: u32 = POWER_TAB_W + POWER_TAB_EXTRA + POWER_TAB_PAD;
pub const POWER_TAB_BEHIND_H: u32 = POWER_TAB_H + 2 * POWER_TAB_PAD;
/// The knob's stem behind it (power_stem_behind), with the same soft sides.
pub const POWER_STEM_W: u32 = 14 + 2 * POWER_TAB_PAD;
pub const POWER_STEM_H: u32 = 10;
const SLOT_BACK_NES_DARK_PNG: &[u8] = include_bytes!("../../../assets/slot_back_nes_dark.png");
const SLOT_FRONT_NES_DARK_PNG: &[u8] = include_bytes!("../../../assets/slot_front_nes_dark.png");
const SLOT_BACK_NES_LIGHT_PNG: &[u8] = include_bytes!("../../../assets/slot_back_nes_light.png");
const SLOT_FRONT_NES_LIGHT_PNG: &[u8] = include_bytes!("../../../assets/slot_front_nes_light.png");
const SLOT_BACK_SNES_DARK_PNG: &[u8] = include_bytes!("../../../assets/slot_back_snes_dark.png");
const SLOT_FRONT_SNES_DARK_PNG: &[u8] = include_bytes!("../../../assets/slot_front_snes_dark.png");
const SLOT_BACK_SNES_LIGHT_PNG: &[u8] = include_bytes!("../../../assets/slot_back_snes_light.png");
const SLOT_FRONT_SNES_LIGHT_PNG: &[u8] =
    include_bytes!("../../../assets/slot_front_snes_light.png");
const SLOT_BACK_NES_GREY_PNG: &[u8] = include_bytes!("../../../assets/slot_back_nes_grey.png");
const SLOT_FRONT_NES_GREY_PNG: &[u8] = include_bytes!("../../../assets/slot_front_nes_grey.png");
const SLOT_BACK_SNES_GREY_PNG: &[u8] = include_bytes!("../../../assets/slot_back_snes_grey.png");
const SLOT_FRONT_SNES_GREY_PNG: &[u8] = include_bytes!("../../../assets/slot_front_snes_grey.png");
const NES_LID_GREY_PNG: &[u8] = include_bytes!("../../../assets/nes_lid_grey.png");
const NES_LID_DARK_PNG: &[u8] = include_bytes!("../../../assets/nes_lid_dark.png");
const NES_LID_LIGHT_PNG: &[u8] = include_bytes!("../../../assets/nes_lid_light.png");
const NES_LID_ORIG_PNG: &[u8] = include_bytes!("../../../assets/nes_lid_orig.png");
/// The Originals housings, back and front: GBA, GB, GBC, NES, SNES.
const SLOT_ORIG_PNG: [[&[u8]; 2]; 5] = [
    [
        include_bytes!("../../../assets/slot_back_orig.png"),
        include_bytes!("../../../assets/slot_front_orig.png"),
    ],
    [
        include_bytes!("../../../assets/slot_back_gb_orig.png"),
        include_bytes!("../../../assets/slot_front_gb_orig.png"),
    ],
    [
        include_bytes!("../../../assets/slot_back_gb_orig_gbc.png"),
        include_bytes!("../../../assets/slot_front_gb_orig_gbc.png"),
    ],
    [
        include_bytes!("../../../assets/slot_back_nes_orig.png"),
        include_bytes!("../../../assets/slot_front_nes_orig.png"),
    ],
    [
        include_bytes!("../../../assets/slot_back_snes_orig.png"),
        include_bytes!("../../../assets/slot_front_snes_orig.png"),
    ],
];
const PORT_DARK_PNG: &[u8] = include_bytes!("../../../assets/link_port_dark.png");
const PORT_LIGHT_PNG: &[u8] = include_bytes!("../../../assets/link_port_light.png");
const PLUG_HOST_PNG: &[u8] = include_bytes!("../../../assets/link_plug_host.png");
const PLUG_JOIN_PNG: &[u8] = include_bytes!("../../../assets/link_plug_join.png");
const ADAPTER_PNG: &[u8] = include_bytes!("../../../assets/link_adapter.png");

fn load_raw(bytes: &'static [u8], w: u32, h: u32) -> Vec<u8> {
    let (mut rgba, sw, sh) = decode_png_bytes(bytes).expect("a template png decodes");
    if sh == h && sw > w {
        rgba = crop_centre(&rgba, sw, sh, w);
    } else if (sw, sh) != (w, h) {
        rgba = scale(&rgba, sw, sh, w, h);
    }
    // Transparent pixels are often stored as white. The cart is sampled with a linear
    // filter, which would pull that white in along every edge.
    bleed(&mut rgba, w, h);
    rgba
}

fn load(bytes: &'static [u8], w: u32, h: u32, slot: &'static OnceLock<Vec<u8>>) -> &'static [u8] {
    slot.get_or_init(|| load_raw(bytes, w, h))
}

/// A Dark housing's band in the black of the black carts (MD_SHELL 26262A, as the Mega Drive's
/// slot shows it: the seated cart's face measured on screen, 20-dec), one black for every Dark
/// slot (Roy 21-dec). The Dark art itself is drawn at 2A2A2D.
fn load_dark(bytes: &'static [u8], w: u32, h: u32, slot: &'static OnceLock<Vec<u8>>) -> &'static [u8] {
    slot.get_or_init(|| {
        let mut rgba = load_raw(bytes, w, h);
        let k = [29.7 / 40.7, 29.7 / 40.7, 32.7 / 43.6];
        for px in rgba.chunks_exact_mut(4) {
            for c in 0..3 {
                px[c] = (f32::from(px[c]) * k[c]).round().clamp(0.0, 255.0) as u8;
            }
        }
        rgba
    })
}

/// Copy an opaque neighbour's colour into each transparent pixel, leaving its alpha at 0.
fn bleed(rgba: &mut [u8], w: u32, h: u32) {
    let src = rgba.to_vec();
    let (w, h) = (w as i32, h as i32);
    for y in 0..h {
        for x in 0..w {
            let i = ((y * w + x) * 4) as usize;
            if src[i + 3] != 0 {
                continue;
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x + dx, y + dy);
                if nx < 0 || ny < 0 || nx >= w || ny >= h {
                    continue;
                }
                let n = ((ny * w + nx) * 4) as usize;
                if src[n + 3] == 0 {
                    continue;
                }
                rgba[i..i + 3].copy_from_slice(&src[n..n + 3]);
                break;
            }
        }
    }
}

fn crop_centre(src: &[u8], sw: u32, sh: u32, w: u32) -> Vec<u8> {
    let left = ((sw - w) / 2) as usize;
    let mut out = Vec::with_capacity((w * sh * 4) as usize);
    for row in src.chunks_exact(sw as usize * 4) {
        out.extend_from_slice(&row[left * 4..(left + w as usize) * 4]);
    }
    out
}

fn scale(src: &[u8], sw: u32, sh: u32, w: u32, h: u32) -> Vec<u8> {
    let mut out = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        let sy = y * sh / h;
        for x in 0..w {
            let sx = x * sw / w;
            let from = ((sy * sw + sx) * 4) as usize;
            let to = ((y * w + x) * 4) as usize;
            out[to..to + 4].copy_from_slice(&src[from..from + 4]);
        }
    }
    out
}

pub fn gba_cart() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(GBA_CART_PNG, GBA_CART_W, GBA_CART_H, &P)
}

pub fn gb_cart() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(GB_CART_PNG, GB_CART_W, GB_CART_H, &P)
}

pub fn gbc_cart() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(GBC_CART_PNG, GB_CART_W, GB_CART_H, &P)
}

/// The inside of a GBA cart, from `assets/gba_interior.png`. Same size as the cart and
/// the board, so the carousel can stack the three 1:1. Its colour is set by the game, with the
/// same overlay blend the shells use.
pub fn gba_interior() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(GBA_INTERIOR_PNG, BOARD_W, BOARD_H, &P)
}

/// The back of a Game Boy pak, from `assets/gb_interior.png`.
pub fn gb_interior() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(GB_INTERIOR_PNG, GB_CART_W, GB_CART_H, &P)
}

/// The back of a Game Boy Color pak, from `assets/gbc_interior.png`.
pub fn gbc_interior() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(GBC_INTERIOR_PNG, GB_CART_W, GB_CART_H, &P)
}

/// The Game Boy PCB, from `assets/gb_board.png`, drawn between the pak's back and front plastic.
pub fn gb_board() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(GB_BOARD_PNG, GB_CART_W, GB_CART_H, &P)
}

pub fn board() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(BOARD_PNG, BOARD_W, BOARD_H, &P)
}

pub fn socket() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(SOCKET_PNG, SOCKET_W, SOCKET_H, &P)
}

pub fn chip() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(CHIP_PNG, CHIP_W, CHIP_H, &P)
}

pub fn slot_back() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load_dark(SLOT_BACK_DARK_PNG, SLOT_W, SLOT_H, &P)
}

pub fn slot_back_light() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(SLOT_BACK_LIGHT_PNG, SLOT_W, SLOT_H, &P)
}

pub fn slot_front() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load_dark(SLOT_FRONT_DARK_PNG, SLOT_W, SLOT_H, &P)
}

/// The Game Boy and Game Boy Color slot, behind the cart: the original Game Boy's top edge,
/// in the dark or the light housing.
pub fn slot_back_gb(light: bool) -> &'static [u8] {
    static D: OnceLock<Vec<u8>> = OnceLock::new();
    static L: OnceLock<Vec<u8>> = OnceLock::new();
    match light {
        false => load_dark(SLOT_BACK_GB_DARK_PNG, SLOT_W, SLOT_H, &D),
        true => load(SLOT_BACK_GB_LIGHT_PNG, SLOT_W, SLOT_H, &L),
    }
}

/// The Game Boy slot in front of the cart, with the mouth open.
pub fn slot_front_gb(light: bool) -> &'static [u8] {
    static D: OnceLock<Vec<u8>> = OnceLock::new();
    static L: OnceLock<Vec<u8>> = OnceLock::new();
    match light {
        false => load_dark(SLOT_FRONT_GB_DARK_PNG, SLOT_W, SLOT_H, &D),
        true => load(SLOT_FRONT_GB_LIGHT_PNG, SLOT_W, SLOT_H, &L),
    }
}

/// The original Game Boy's power switch knob, in the dark or the light housing's grey.
pub fn power_knob(light: bool) -> &'static [u8] {
    static D: OnceLock<Vec<u8>> = OnceLock::new();
    static L: OnceLock<Vec<u8>> = OnceLock::new();
    match light {
        false => load(POWER_KNOB_DARK_PNG, POWER_KNOB_W, POWER_KNOB_H, &D),
        true => load(POWER_KNOB_LIGHT_PNG, POWER_KNOB_W, POWER_KNOB_H, &L),
    }
}

/// The lock tab on the power switch, which slides over the cart's notch.
pub fn power_tab(light: bool) -> &'static [u8] {
    static D: OnceLock<Vec<u8>> = OnceLock::new();
    static L: OnceLock<Vec<u8>> = OnceLock::new();
    match light {
        false => load(POWER_TAB_DARK_PNG, POWER_TAB_W, POWER_TAB_H, &D),
        true => load(POWER_TAB_LIGHT_PNG, POWER_TAB_W, POWER_TAB_H, &L),
    }
}

/// The tab as the clear slot shows it inside the wall: the same dark grey bar, as strong, but a
/// little out of focus behind the plastic (Roy 23-dec). It runs on past its left side, where the
/// wall's edge cuts it; its other sides fade out over POWER_TAB_PAD.
pub fn power_tab_behind() -> Vec<u8> {
    /// How far out of focus, in pixels.
    const SOFT: f32 = 1.0;
    let tab = power_tab(false);
    let pad = POWER_TAB_PAD as i32;
    let end = (POWER_TAB_BEHIND_W - POWER_TAB_PAD) as i32;
    // the bar's own rows, from its middle: no lit or cut end
    let row = |y: i32| -> [f32; 4] {
        if !(0..POWER_TAB_H as i32).contains(&y) {
            return [0.0; 4];
        }
        let i = (y as usize * POWER_TAB_W as usize + POWER_TAB_W as usize / 2) * 4;
        [0, 1, 2, 3].map(|c| f32::from(tab[i + c]))
    };
    let reach = pad;
    let bell = |d: i32| (-((d * d) as f32) / (2.0 * SOFT * SOFT)).exp();
    let total: f32 = (-reach..=reach).map(bell).sum();
    let mut out = Vec::with_capacity((POWER_TAB_BEHIND_W * POWER_TAB_BEHIND_H * 4) as usize);
    for y in 0..POWER_TAB_BEHIND_H as i32 {
        let (mut lit, mut cover) = ([0.0_f32; 3], 0.0_f32);
        for d in -reach..=reach {
            let px = row(y - pad + d);
            let a = px[3] / 255.0 * bell(d) / total;
            cover += a;
            for c in 0..3 {
                lit[c] += px[c] * a;
            }
        }
        for x in 0..POWER_TAB_BEHIND_W as i32 {
            let across: f32 = (-reach..=reach).filter(|d| x + d < end).map(bell).sum::<f32>() / total;
            out.extend(lit.map(|v| (v / cover.max(1e-4)).round().clamp(0.0, 255.0) as u8));
            out.push((cover * across * 255.0).round() as u8);
        }
    }
    out
}

/// The knob's stem behind the clear slot's plastic, down to the slider: soft at its sides, and per
/// row as much of it as the rim and the wall let through (Roy 23-dec).
pub fn power_stem_behind() -> Vec<u8> {
    const SOFT: f32 = 1.0;
    const SEEN: [f32; POWER_STEM_H as usize] = [0.12, 0.14, 0.18, 0.2, 0.24, 0.28, 0.36, 0.42, 0.45, 0.45];
    let pad = POWER_TAB_PAD as i32;
    let bell = |d: i32| (-((d * d) as f32) / (2.0 * SOFT * SOFT)).exp();
    let total: f32 = (-pad..=pad).map(bell).sum();
    let inside = pad..POWER_STEM_W as i32 - pad;
    let mut out = Vec::with_capacity((POWER_STEM_W * POWER_STEM_H * 4) as usize);
    for (row, seen) in SEEN.into_iter().enumerate() {
        let v = 74.0 - row as f32;
        for x in 0..POWER_STEM_W as i32 {
            let across: f32 = (-pad..=pad).filter(|d| inside.contains(&(x + d))).map(bell).sum::<f32>() / total;
            out.extend([v, v - 2.0, v - 5.0].map(|v| v as u8));
            out.push((across * seen * 255.0).round() as u8);
        }
    }
    out
}

/// The NES band (`nes`) or the SNES one, behind (`front` false) or in front of the cart, in the
/// dark or the light housing. The NES back has its lid shut; the front leaves the lid's mouth open.
pub fn slot_tv(nes: bool, front: bool, light: bool) -> &'static [u8] {
    static P: [OnceLock<Vec<u8>>; 8] = [const { OnceLock::new() }; 8];
    let bytes = match (nes, front, light) {
        (true, false, false) => SLOT_BACK_NES_DARK_PNG,
        (true, true, false) => SLOT_FRONT_NES_DARK_PNG,
        (true, false, true) => SLOT_BACK_NES_LIGHT_PNG,
        (true, true, true) => SLOT_FRONT_NES_LIGHT_PNG,
        (false, false, false) => SLOT_BACK_SNES_DARK_PNG,
        (false, true, false) => SLOT_FRONT_SNES_DARK_PNG,
        (false, false, true) => SLOT_BACK_SNES_LIGHT_PNG,
        (false, true, true) => SLOT_FRONT_SNES_LIGHT_PNG,
    };
    let i = usize::from(nes) * 4 + usize::from(front) * 2 + usize::from(light);
    if light { load(bytes, SLOT_W, SLOT_H, &P[i]) } else { load_dark(bytes, SLOT_W, SLOT_H, &P[i]) }
}

/// The Genesis / Mega Drive band (previews/genesis-slot/assets-bouw/md_band.py; back = front since
/// 20-dec, no piece behind the cart; bump redrawn as one shape in the SNES groove/edge style,
/// patches/genesis-20dec/bult-een-vorm.py): `var` 0 dark
/// (also its Originals), 1 light, 2 Favorites gold; the back whole, the front the band under the
/// slot's lip, which hides the seated cart's foot.
pub fn slot_md(var: usize, front: bool) -> &'static [u8] {
    static P: [OnceLock<Vec<u8>>; 6] = [const { OnceLock::new() }; 6];
    // 3: Originals = the dark band (both in the carts' black, Roy 19-dec / 21-dec)
    let var = if var == 3 { 0 } else { var };
    const PNGS: [[&[u8]; 2]; 3] = [
        [include_bytes!("../../../assets/md_band_dark_back.png"), include_bytes!("../../../assets/md_band_dark_front.png")],
        [include_bytes!("../../../assets/md_band_light_back.png"), include_bytes!("../../../assets/md_band_light_front.png")],
        [include_bytes!("../../../assets/md_band_gold_back.png"), include_bytes!("../../../assets/md_band_gold_front.png")],
    ];
    let cell = &P[var * 2 + usize::from(front)];
    if var == 0 { load_dark(PNGS[0][usize::from(front)], SLOT_W, MD_BAND_H, cell) } else { load(PNGS[var][usize::from(front)], SLOT_W, MD_BAND_H, cell) }
}

/// The NES band (`nes`) or the SNES one in the DMG's grey, for the slot studio's DMG Grey.
pub fn slot_tv_grey(nes: bool, front: bool) -> &'static [u8] {
    static P: [OnceLock<Vec<u8>>; 4] = [const { OnceLock::new() }; 4];
    let bytes = match (nes, front) {
        (true, false) => SLOT_BACK_NES_GREY_PNG,
        (true, true) => SLOT_FRONT_NES_GREY_PNG,
        (false, false) => SLOT_BACK_SNES_GREY_PNG,
        (false, true) => SLOT_FRONT_SNES_GREY_PNG,
    };
    load(bytes, SLOT_W, SLOT_H, &P[usize::from(nes) * 2 + usize::from(front)])
}

/// The NES lid in the DMG's grey.
pub fn nes_lid_grey() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(NES_LID_GREY_PNG, NES_LID_W, SLOT_H, &P)
}

pub const NES_LID_W: u32 = 256;

/// The NES lid, shut: the band's own plastic, as wide as the mouth and as deep as the band.
pub fn nes_lid(light: bool) -> &'static [u8] {
    static D: OnceLock<Vec<u8>> = OnceLock::new();
    static L: OnceLock<Vec<u8>> = OnceLock::new();
    match light {
        false => load_dark(NES_LID_DARK_PNG, NES_LID_W, SLOT_H, &D),
        true => load(NES_LID_LIGHT_PNG, NES_LID_W, SLOT_H, &L),
    }
}

/// A slot in its console's own housing (Originals): `kind` 0 GBA, 1 GB, 2 GBC, 3 NES, 4 SNES.
pub fn slot_orig(kind: usize, front: bool) -> &'static [u8] {
    static P: [OnceLock<Vec<u8>>; 10] = [const { OnceLock::new() }; 10];
    let i = kind * 2 + usize::from(front);
    load(SLOT_ORIG_PNG[kind][usize::from(front)], SLOT_W, SLOT_H, &P[i])
}

/// How a slot case's plastic is finished (Roy 2026-11-06: the slots as the carts, Solid, Clear,
/// Pearl and Metallic).
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum SlotFinish {
    Solid,
    Clear,
    Pearl,
    Metallic,
}

impl SlotFinish {
    pub const ALL: [SlotFinish; 4] = [SlotFinish::Solid, SlotFinish::Clear, SlotFinish::Pearl, SlotFinish::Metallic];
}

/// The slots' neutral images (tools/slot_cases/neutral.py), coloured when drawn as the carts
/// are. Solid, Pearl and Metallic: per mouth K (what is not plastic: plate, shadow,
/// catch-lights) and T (the plastic's shading and coverage, x T_SCALE; its alpha the coverage
/// alone), back then front.
const SLOT_NEUTRAL_PNG: [[[&[u8]; 2]; 2]; 4] = [
    [
        [include_bytes!("../../../assets/slot_back_n_dmg_k.png"), include_bytes!("../../../assets/slot_back_n_dmg_t.png")],
        [include_bytes!("../../../assets/slot_front_n_dmg_k.png"), include_bytes!("../../../assets/slot_front_n_dmg_t.png")],
    ],
    [
        [include_bytes!("../../../assets/slot_back_n_flat_k.png"), include_bytes!("../../../assets/slot_back_n_flat_t.png")],
        [include_bytes!("../../../assets/slot_front_n_flat_k.png"), include_bytes!("../../../assets/slot_front_n_flat_t.png")],
    ],
    [
        [include_bytes!("../../../assets/slot_back_n_gbc_k.png"), include_bytes!("../../../assets/slot_back_n_gbc_t.png")],
        [include_bytes!("../../../assets/slot_front_n_gbc_k.png"), include_bytes!("../../../assets/slot_front_n_gbc_t.png")],
    ],
    [
        [include_bytes!("../../../assets/slot_back_n_gba_k.png"), include_bytes!("../../../assets/slot_back_n_gba_t.png")],
        [include_bytes!("../../../assets/slot_front_n_gba_k.png"), include_bytes!("../../../assets/slot_front_n_gba_t.png")],
    ],
];
const T_SCALE: f32 = 170.0;
/// How much of the clear slot's remaining see-through is filled with plastic.
const CLEAR_BODY: f32 = 0.62;
/// In the mouth too there are two layers of plastic, the back wall and the other half of the shell
/// behind the board: how much the second lets through, so the wallpaper shows as faintly there as
/// through the housing (Roy 22-dec).
const CLEAR_MOUTH: f32 = 0.28;
/// How light that second layer is next to the housing's.
const CLEAR_WALL: f32 = 0.94;
/// The empty plastic in the art (tools/slot_cases: smoke).
const CLEAR_SMOKE: [f32; 3] = [150.0, 156.0, 154.0];
/// The clear fronts' plastic grey, and the dark of the soft shadows drawn round their edges.
const CLEAR_FACE: f32 = 236.0;
const CLEAR_SHADE: f32 = 19.0;
/// How white the light on the clear fronts' round rim gets.
const CLEAR_GLINT: f32 = 0.5;
/// How many rows the clear cases' round top rim takes.
const CLEAR_RIM_H: f32 = 7.0;

/// Each model's clear case in colourless plastic over its own board, back and front, and the
/// back's mask of what takes the tint (the metal plate stays silver, Roy 2026-11-06).
type ClearPngs = ([&'static [u8]; 2], Option<&'static [u8]>);
const SLOT_CLEAR_PNG: [ClearPngs; 4] = [
    ([include_bytes!("../../../assets/slot_back_gb_clear.png"), include_bytes!("../../../assets/slot_front_gb_clear.png")], None),
    ([include_bytes!("../../../assets/slot_back_gb_pocket_clear.png"), include_bytes!("../../../assets/slot_front_gb_pocket_clear.png")], None),
    ([include_bytes!("../../../assets/slot_back_gbc_neutral.png"), include_bytes!("../../../assets/slot_front_gbc_neutral.png")], None),
    ([include_bytes!("../../../assets/slot_back_gba_clear.png"), include_bytes!("../../../assets/slot_front_gba_clear.png")], Some(include_bytes!("../../../assets/slot_back_c_gba_m.png"))),
];

/// The GBA front's cut edge round the mouth: how much of each pixel the plastic covers (R) and the
/// shade in the rest of it (G), so the edge is exactly one pixel wide (Roy 23-dec).
const SLOT_FRONT_GBA_EDGE_PNG: &[u8] = include_bytes!("../../../assets/slot_front_c_gba_m.png");

/// How many of GB_SLOT_CASES each slot model has, in order: DMG, Pocket/Light.
pub const GB_SLOT_MODELS: [usize; 2] = [SLOT_COLOURS, SLOT_COLOURS];

/// A slot case: its name, swatch, whether it is light (dark ink on it), its finish, whether it
/// has the DMG's lock, and its paint: the plastic's colour, or for a clear one what the plastic
/// lets through (255 lets all through).
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct SlotCase {
    pub name: &'static str,
    pub swatch: [u8; 3],
    pub light: bool,
    pub finish: SlotFinish,
    pub lock: bool,
    pub paint: [u8; 3],
}

const fn rgb(v: u32) -> [u8; 3] {
    [(v >> 16) as u8, (v >> 8) as u8, v as u8]
}

const fn case(name: &'static str, swatch: u32, light: bool, finish: SlotFinish, lock: bool, paint: u32) -> SlotCase {
    SlotCase { name, swatch: rgb(swatch), light, finish, lock, paint: rgb(paint) }
}

use SlotFinish::{Clear, Metallic, Pearl, Solid};

/// The slot cases the studio offers (Roy 2026-11-12): every Game Boy slot the same colours,
/// all that any of them was sold in plus Clear Black (no Kiwi, Cobalt, Graphite: 2026-11-13),
/// one hex each, the warm Play It Loud tints throughout. Each model names them as Nintendo
/// did for it (Flame on the SP, Play It Loud Red on the DMG), else by their best-known name. DMG Grey first; then the Solid, Clear
/// and Metallic ones (the Pearls among the Metallic, Pearl still their own sheen). One block
/// per model: the DMG, the Pocket/Light, the Game Boy Color (from GBC_SLOT_FIRST), the GBA SP
/// (from GBA_SLOT_FIRST).
pub const GB_SLOT_CASES: [SlotCase; 4 * SLOT_COLOURS] = [
    // The DMG (its Original is the grey and has the lock).
    case("Original", 0xC4C0B7, true, Solid, true, 0xC4C0B7),
    case("Grape", 0x684E92, false, Solid, true, 0x684E92),
    case("Indigo", 0x544A98, false, Solid, true, 0x544A98),
    case("Play It Loud Red", 0xCC3E30, false, Solid, true, 0xCC3E30),
    case("Berry", 0xB8243C, false, Solid, true, 0xB8243C),
    case("Pink", 0xE59BB5, true, Solid, true, 0xE59BB5),
    case("Play It Loud Yellow", 0xE9A826, true, Solid, true, 0xE9A826),
    case("Lime Green", 0xA4CC3A, true, Solid, true, 0xA4CC3A),
    case("Play It Loud Green", 0x4E9E5C, false, Solid, true, 0x4E9E5C),
    case("Teal", 0x1E9AA6, false, Solid, true, 0x1E9AA6),
    case("Surf Blue", 0x4E9CD4, false, Solid, true, 0x4E9CD4),
    case("Play It Loud Blue", 0x406CB8, false, Solid, true, 0x406CB8),
    case("Purple", 0x6A4C9C, false, Solid, true, 0x6A4C9C),
    case("Play It Loud Black", 0x26262A, false, Solid, true, 0x26262A),
    case("Play It Loud White", 0xECE8DE, true, Solid, true, 0xECE8DE),
    case("Play It Loud Clear", 0xE8ECEC, true, Clear, true, 0xFFFFFF),
    case("Clear Black", 0x4C4C54, false, Clear, true, 0x4D4D54),
    case("Atomic Purple", 0x8E76C4, false, Clear, true, 0xD6BDFF),
    case("Fuchsia", 0xD0509C, false, Clear, true, 0xFFB3E0),
    case("Clear Yellow", 0xF0D870, true, Clear, true, 0xFFE59E),
    case("Clear Green", 0x8CD08C, true, Clear, true, 0x9EEB9E),
    case("Ice Blue", 0xB0D4EC, true, Clear, true, 0xCCEBFF),
    case("Glacier", 0x94ACE2, true, Clear, true, 0xB8C8FF),
    case("Water Blue", 0x8CC0E4, true, Clear, true, 0xA8DBFF),
    case("Midnight Blue", 0x4C5CB4, false, Clear, true, 0x667AE0),
    case("Silver", 0xB8BABE, true, Metallic, true, 0xB8BABE),
    case("Gold", 0xBAA371, true, Metallic, true, 0xBAA371),
    // Gold, Pearl Pink, Blue and Green at 60% of their colour: fuller they read too loud on livelier
    // panels (RG SP tester, Roy 2026-11-17). Pearl Blue after Roy's SP photos: cyan, not silver.
    case("Pearl White", 0xEEEDE8, true, Pearl, true, 0xEEEDE8),
    case("Pearl Pink", 0xDEC1CB, true, Pearl, true, 0xDEC1CB),
    case("Pearl Blue", 0x93B9D0, true, Pearl, true, 0x93B9D0),
    case("Pearl Green", 0xB3CCB1, true, Pearl, true, 0xB3CCB1),
    // The Pocket and the Light: one flat slot.
    case("DMG Grey", 0xC4C0B7, true, Solid, false, 0xC4C0B7),
    case("Grape", 0x684E92, false, Solid, false, 0x684E92),
    case("Indigo", 0x544A98, false, Solid, false, 0x544A98),
    case("Red", 0xCC3E30, false, Solid, false, 0xCC3E30),
    case("Berry", 0xB8243C, false, Solid, false, 0xB8243C),
    case("Pink", 0xE59BB5, true, Solid, false, 0xE59BB5),
    case("Yellow", 0xE9A826, true, Solid, false, 0xE9A826),
    case("Lime Green", 0xA4CC3A, true, Solid, false, 0xA4CC3A),
    case("Green", 0x4E9E5C, false, Solid, false, 0x4E9E5C),
    case("Teal", 0x1E9AA6, false, Solid, false, 0x1E9AA6),
    case("Surf Blue", 0x4E9CD4, false, Solid, false, 0x4E9CD4),
    case("Blue", 0x406CB8, false, Solid, false, 0x406CB8),
    case("Purple", 0x6A4C9C, false, Solid, false, 0x6A4C9C),
    case("Black", 0x26262A, false, Solid, false, 0x26262A),
    case("White", 0xECE8DE, true, Solid, false, 0xECE8DE),
    case("Clear", 0xE8ECEC, true, Clear, false, 0xFFFFFF),
    case("Clear Black", 0x4C4C54, false, Clear, false, 0x4D4D54),
    case("Clear Purple", 0x8E76C4, false, Clear, false, 0xD6BDFF),
    case("Fuchsia", 0xD0509C, false, Clear, false, 0xFFB3E0),
    case("Clear Yellow", 0xF0D870, true, Clear, false, 0xFFE59E),
    case("Clear Green", 0x8CD08C, true, Clear, false, 0x9EEB9E),
    case("Ice Blue", 0xB0D4EC, true, Clear, false, 0xCCEBFF),
    case("Glacier", 0x94ACE2, true, Clear, false, 0xB8C8FF),
    case("Water Blue", 0x8CC0E4, true, Clear, false, 0xA8DBFF),
    case("Midnight Blue", 0x4C5CB4, false, Clear, false, 0x667AE0),
    case("Silver", 0xB8BABE, true, Metallic, false, 0xB8BABE),
    case("Gold", 0xBAA371, true, Metallic, false, 0xBAA371),
    case("Pearl White", 0xEEEDE8, true, Pearl, false, 0xEEEDE8),
    case("Pearl Pink", 0xDEC1CB, true, Pearl, false, 0xDEC1CB),
    case("Pearl Blue", 0x93B9D0, true, Pearl, false, 0x93B9D0),
    case("Pearl Green", 0xB3CCB1, true, Pearl, false, 0xB3CCB1),
    // The Game Boy Color.
    case("DMG Grey", 0xC4C0B7, true, Solid, false, 0xC4C0B7),
    case("Original", 0x684E92, false, Solid, false, 0x684E92),
    case("Indigo", 0x544A98, false, Solid, false, 0x544A98),
    case("Red", 0xCC3E30, false, Solid, false, 0xCC3E30),
    case("Berry", 0xB8243C, false, Solid, false, 0xB8243C),
    case("Pink", 0xE59BB5, true, Solid, false, 0xE59BB5),
    case("Dandelion", 0xE9A826, true, Solid, false, 0xE9A826),
    case("Lime Green", 0xA4CC3A, true, Solid, false, 0xA4CC3A),
    case("Green", 0x4E9E5C, false, Solid, false, 0x4E9E5C),
    case("Teal", 0x1E9AA6, false, Solid, false, 0x1E9AA6),
    case("Surf Blue", 0x4E9CD4, false, Solid, false, 0x4E9CD4),
    case("Blue", 0x406CB8, false, Solid, false, 0x406CB8),
    case("Purple", 0x6A4C9C, false, Solid, false, 0x6A4C9C),
    case("Black", 0x26262A, false, Solid, false, 0x26262A),
    case("White", 0xECE8DE, true, Solid, false, 0xECE8DE),
    case("Clear", 0xE8ECEC, true, Clear, false, 0xF5F7F7),
    case("Clear Black", 0x4C4C54, false, Clear, false, 0x4D4D54),
    case("Atomic Purple", 0x8E76C4, false, Clear, false, 0xD6BDFF),
    case("Fuchsia", 0xD0509C, false, Clear, false, 0xFFB3E0),
    case("Clear Yellow", 0xF0D870, true, Clear, false, 0xFFE59E),
    case("Clear Green", 0x8CD08C, true, Clear, false, 0x9EEB9E),
    case("Ice Blue", 0xB0D4EC, true, Clear, false, 0xCCEBFF),
    case("Glacier", 0x94ACE2, true, Clear, false, 0xB8C8FF),
    case("Water Blue", 0x8CC0E4, true, Clear, false, 0xA8DBFF),
    case("Midnight Blue", 0x4C5CB4, false, Clear, false, 0x667AE0),
    case("Silver", 0xB8BABE, true, Metallic, false, 0xB8BABE),
    case("Gold", 0xBAA371, true, Metallic, false, 0xBAA371),
    case("Pearl White", 0xEEEDE8, true, Pearl, false, 0xEEEDE8),
    case("Pearl Pink", 0xDEC1CB, true, Pearl, false, 0xDEC1CB),
    case("Pearl Blue", 0x93B9D0, true, Pearl, false, 0x93B9D0),
    case("Pearl Green", 0xB3CCB1, true, Pearl, false, 0xB3CCB1),
    // The Game Boy Advance SP.
    case("DMG Grey", 0xC4C0B7, true, Solid, false, 0xC4C0B7),
    case("Grape", 0x684E92, false, Solid, false, 0x684E92),
    case("Original", 0x544A98, false, Solid, false, 0x544A98),
    case("Flame", 0xCC3E30, false, Solid, false, 0xCC3E30),
    case("Berry", 0xB8243C, false, Solid, false, 0xB8243C),
    case("Pink", 0xE59BB5, true, Solid, false, 0xE59BB5),
    case("Yellow", 0xE9A826, true, Solid, false, 0xE9A826),
    case("Lime Green", 0xA4CC3A, true, Solid, false, 0xA4CC3A),
    case("Green", 0x4E9E5C, false, Solid, false, 0x4E9E5C),
    case("Teal", 0x1E9AA6, false, Solid, false, 0x1E9AA6),
    case("Surf Blue", 0x4E9CD4, false, Solid, false, 0x4E9CD4),
    case("Blue", 0x406CB8, false, Solid, false, 0x406CB8),
    case("Purple", 0x6A4C9C, false, Solid, false, 0x6A4C9C),
    case("Onyx", 0x26262A, false, Solid, false, 0x26262A),
    case("Arctic", 0xECE8DE, true, Solid, false, 0xECE8DE),
    case("Clear", 0xE8ECEC, true, Clear, false, 0xFFFFFF),
    case("Clear Black", 0x4C4C54, false, Clear, false, 0x4D4D54),
    case("Atomic Purple", 0x8E76C4, false, Clear, false, 0xD6BDFF),
    case("Fuchsia", 0xD0509C, false, Clear, false, 0xFFB3E0),
    case("Clear Yellow", 0xF0D870, true, Clear, false, 0xFFE59E),
    case("Clear Green", 0x8CD08C, true, Clear, false, 0x9EEB9E),
    case("Ice Blue", 0xB0D4EC, true, Clear, false, 0xCCEBFF),
    case("Glacier", 0x94ACE2, true, Clear, false, 0xB8C8FF),
    case("Water Blue", 0x8CC0E4, true, Clear, false, 0xA8DBFF),
    case("Midnight Blue", 0x4C5CB4, false, Clear, false, 0x667AE0),
    case("Platinum", 0xB8BABE, true, Metallic, false, 0xB8BABE),
    case("Gold", 0xBAA371, true, Metallic, false, 0xBAA371),
    case("Pearl White", 0xEEEDE8, true, Pearl, false, 0xEEEDE8),
    case("Pearl Pink", 0xDEC1CB, true, Pearl, false, 0xDEC1CB),
    case("Pearl Blue", 0x93B9D0, true, Pearl, false, 0x93B9D0),
    case("Pearl Green", 0xB3CCB1, true, Pearl, false, 0xB3CCB1),
];

/// How many colours each Game Boy slot model offers.
pub const SLOT_COLOURS: usize = 31;
/// No colour of a model is a theme's housing any more: Dark was the black, Light the DMG Grey.
pub const SLOT_THEME_CASES: usize = 0;

/// Whether a GB_SLOT_CASES index is a Dark (Some(false)) or Light (Some(true)) theme housing.
pub fn slot_theme_case(case: usize) -> Option<bool> {
    // Dark and Light are no cases of their own: their blacks and the DMG Grey are in the list
    let _ = case;
    None
}

/// The NES and SNES slot studio (Roy 2026-11-12, st5): the console's own Original, the dark
/// housing and the DMG's grey, each a finished band of its own (tools/carts/tv_slots.py).
pub const TV_SLOT_CASES: [SlotCase; 3] = [
    case("Original", 0xC0BFBD, true, Solid, false, 0xC0BFBD),
    case("Dark", 0x26262A, false, Solid, false, 0x26262A),
    // the Light theme's housing, the DMG's grey (Dark is the second)
    case("Light", 0xC4C0B7, true, Solid, false, 0xC4C0B7),
];

/// The Genesis / Mega Drive slot studio: its black (also the Dark theme's) and the Light theme's.
pub const MD_SLOT_CASES: [SlotCase; 2] = [
    case("Original", 0x26262A, false, Solid, false, 0x26262A),
    case("Light", 0xC4C0B7, true, Solid, false, 0xC4C0B7),
];

/// The PlayStation slot studio (Roy 2026-11-29): the console as Sony made it, each a finished
/// band of its own (tools/carts/ps_slot.py, one atlas pair per case). Net Yaroze and the dev
/// kits were never sold in shops, but Roy has them. After these, the gold of the Favorites shelf.
pub const PS_SLOT_CASES: [SlotCase; 7] = [
    case("Original", 0xBABABC, true, Solid, false, 0xBABABC),
    case("PSone", 0xE9E9E6, true, Solid, false, 0xE9E9E6),
    case("Net Yaroze", 0x26262A, false, Solid, false, 0x26262A),
    case("Midnight Blue", 0x0E1330, false, Solid, false, 0x0E1330),
    case("Dev Kit Blue", 0x253F70, false, Solid, false, 0x253F70),
    case("Dev Kit Green", 0x0C3C44, false, Solid, false, 0x0C3C44),
    // the Light theme's housing (Net Yaroze is the black)
    case("Light", 0xC4C0B7, true, Solid, false, 0xC4C0B7),
];
/// The Favorites shelf's gold band: the atlas after the studio's cases.
pub const PS_GOLD: usize = PS_SLOT_CASES.len();
/// The Light theme's band: the same plastic colour as the NES and SNES in Light (Roy 19-dec).
pub const PS_LIGHT: usize = PS_GOLD + 1;
/// The Dark theme's band: the plastic of the other consoles' Dark, with the same edge light.
pub const PS_DARK: usize = PS_LIGHT + 1;
/// Net Yaroze's place in PS_SLOT_CASES.
const PS_YAROZE: usize = 2;

/// Where the Game Boy Color slot's cases start in GB_SLOT_CASES, and how many it has (one
/// model).
pub const GBC_SLOT_FIRST: usize = 2 * SLOT_COLOURS;
pub const GBC_SLOT_MODELS: [usize; 1] = [SLOT_COLOURS];

/// Where the Game Boy Advance slot's cases start in GB_SLOT_CASES, and how many each of its
/// models has: one, the SP (no plain GBA, Roy 2026-11-06).
pub const GBA_SLOT_FIRST: usize = 3 * SLOT_COLOURS;
pub const GBA_SLOT_MODELS: [usize; 1] = [SLOT_COLOURS];

/// A case's model: 0 DMG, 1 Pocket/Light, 2 Game Boy Color, 3 GBA SP.
pub fn slot_model(case: usize) -> usize {
    match case {
        c if c >= GBA_SLOT_FIRST => 3,
        c if c >= GBC_SLOT_FIRST => 2,
        c if c >= GB_SLOT_MODELS[0] => 1,
        _ => 0,
    }
}

/// A Game Boy slot case past the grey (1.. in GB_SLOT_CASES, here from 0), drawn once from its
/// model's neutral image in its paint and finish. Not kept: the frontend paints a case only
/// when it is first shown (136 of them).
pub fn slot_gb_case(case: usize, front: bool) -> Vec<u8> {
    let mut rgba = paint_slot(&GB_SLOT_CASES[case + 1], slot_model(case + 1), front);
    bleed(&mut rgba, SLOT_W, SLOT_H);
    rgba
}

/// The Game Boy Color slot in the dark or the light theme: the Color's own shallow mouth
/// (the slot studio's GBC model), in the theme's housing colour (Roy 2026-11-07).
pub fn slot_gbc_theme(light: bool, front: bool) -> &'static [u8] {
    static P: [OnceLock<Vec<u8>>; 4] = [const { OnceLock::new() }; 4];
    P[usize::from(light) * 2 + usize::from(front)].get_or_init(|| {
        let paint = if light { 0xC4C0B7 } else { 0x26262A };
        let case = case("Theme", paint, light, SlotFinish::Solid, false, paint);
        let mut rgba = paint_slot(&case, 2, front);
        bleed(&mut rgba, SLOT_W, SLOT_H);
        rgba
    })
}

/// The gold of the Favorites shelf's slots (Roy, sh11): its own, deeper and warmer than the
/// studio's two Golds, and not on offer in the studio.
pub const FAV_GOLD: u32 = 0xE3A72F;
pub const FAV_GOLD_KINDS: usize = 6;

/// A slot on the Favorites shelf, in gold metal: `kind` 0 DMG, 1 Pocket/Light, 2 Game Boy
/// Color, 3 GBA SP (their neutral images under the metal's ramp), 4 NES, 5 SNES (their grey
/// bands turned to gold).
pub fn slot_fav_gold(kind: usize, front: bool) -> &'static [u8] {
    static P: [OnceLock<Vec<u8>>; FAV_GOLD_KINDS * 2] = [const { OnceLock::new() }; FAV_GOLD_KINDS * 2];
    P[kind * 2 + usize::from(front)].get_or_init(|| {
        if kind >= 4 {
            let mut rgba = gilded(slot_tv_grey(kind == 4, front), u32::from(front), 0.0);
            fav_light(&mut rgba);
            return rgba;
        }
        let case = case("Favorites", FAV_GOLD, true, SlotFinish::Metallic, kind == 0, FAV_GOLD);
        let mut rgba = paint_slot(&case, kind, front);
        fav_light(&mut rgba);
        bleed(&mut rgba, SLOT_W, SLOT_H);
        rgba
    })
}

/// The Favorites gold lit from above: brighter at the top, down to a deeper, warmer gold at
/// the bottom, so it reads as metal rather than flat yellow (Roy 2026-11-17, A).
fn fav_light(rgba: &mut [u8]) {
    let rows = (rgba.len() / 4 / SLOT_W as usize).max(2);
    fav_light_at(rgba, 0.0, rows as f32);
}

/// `fav_light` over a band `rows` high that starts `y0` rows down; rows above it (the
/// raised PlayStation lid) get the top's light.
fn fav_light_at(rgba: &mut [u8], y0: f32, rows: f32) {
    for (i, px) in rgba.chunks_exact_mut(4).enumerate() {
        let t = (((i / SLOT_W as usize) as f32 - y0) / (rows - 1.0)).clamp(0.0, 1.0);
        let g = 1.06 - 0.28 * t;
        let warm = ((t - 0.5) * 0.25).max(0.0);
        let k = [g, g * (1.0 - warm * 0.5), g * (1.0 - warm)];
        for c in 0..3 {
            px[c] = (f32::from(px[c]) * k[c]).round().clamp(0.0, 255.0) as u8;
        }
    }
}

/// The NES lid in the Favorites gold.
pub fn nes_lid_gold() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    P.get_or_init(|| gilded(nes_lid_grey(), 2, (SLOT_W - NES_LID_W) as f32 / 2.0))
}

/// DMG-grey plastic turned to the Favorites gold: the grey's own light and shade carried
/// over the metal's ramp (deep shadow, the paint, a pale highlight); what is darker than
/// plastic (the mouth, the seams) stays dark.
fn gilded(grey: &[u8], seed: u32, x_off: f32) -> Vec<u8> {
    gilded_at(grey, (grey.len() / 4 / SLOT_H as usize) as u32, 0.0, seed, x_off)
}

/// `gilded` for a picture `row` pixels wide whose band starts `y0` rows down (the
/// PlayStation tiles carry the raised lid above their band).
fn gilded_at(grey: &[u8], row: u32, y0: f32, seed: u32, x_off: f32) -> Vec<u8> {
    let paint = rgb(FAV_GOLD).map(f32::from);
    let base = rgb(0xC4C0B7).map(f32::from);
    let base = (base[0] + base[1] + base[2]) / 3.0;
    let mut rgba = grey.to_vec();
    let w = SLOT_W as f32;
    for (i, px) in rgba.chunks_exact_mut(4).enumerate() {
        let v = (f32::from(px[0]) + f32::from(px[1]) + f32::from(px[2])) / 3.0 / base;
        // the same metal as the Game Boys' gold slots (Roy 2026-11-12): their broad sheen high
        // on the face and their fine flake, on the plastic only
        let (x, y) = ((i as u32 % row) as f32 + x_off, (i as u32 / row) as f32 - y0);
        let plastic = (v / 0.8).clamp(0.0, 1.0);
        let sheen = 0.16
            * (-((y - 9.0) / 7.0).powi(2)).exp()
            * (0.75 + 0.25 * (x / w * std::f32::consts::TAU * 1.5 + 0.6).cos());
        let (nz, u) = noise(i as u32, 7 + seed);
        let flake = nz * 0.022 + if u > 0.992 { 0.10 } else { 0.0 };
        // the grey's own rim is lit already: no sheen on top of it
        let lit = ((1.12 - v) / 0.12).clamp(0.0, 1.0);
        let v = v + (v * sheen * lit + flake) * plastic;
        let t_lo = ((1.0 - v) / 0.45).clamp(0.0, 1.0);
        let t_hi = ((v - 1.0) / 0.28).clamp(0.0, 1.0).powf(0.9);
        // Below the ramp's foot the grey's own darkness takes over.
        let dark = (v / 0.55).min(1.0);
        for c in 0..3 {
            let p = paint[c];
            let out = p + (p * 0.6 - p) * t_lo;
            let out = out + (p + (255.0 - p) * 0.72 - out) * t_hi;
            px[c] = (out * dark).round().clamp(0.0, 255.0) as u8;
        }
    }
    rgba
}

fn decoded(bytes: &[u8]) -> Vec<u8> {
    let (rgba, w, h) = decode_png_bytes(bytes).expect("a slot png decodes");
    assert_eq!((w, h), (SLOT_W, SLOT_H), "slot png is not {SLOT_W}x{SLOT_H}");
    rgba
}

/// A slot case in its paint: K + paint x T for Solid; the metal's ramp over T for Pearl and
/// Metallic (the metal ramp the Pocket's silver and gold were drawn with: deep shadow, the paint, a pale highlight, a
/// broad sheen high on the face and fine flake; Pearl softer, milkier and with less flake); the
/// colourless clear case through the paint for Clear, its plate kept.
pub fn paint_slot(case: &SlotCase, model: usize, front: bool) -> Vec<u8> {
    let paint = case.paint.map(f32::from);
    if case.finish == SlotFinish::Clear {
        let (pngs, mask) = SLOT_CLEAR_PNG[model];
        let mut rgba = decoded(pngs[usize::from(front)]);
        let mask = mask.filter(|_| !front).map(decoded);
        let shell = (!front).then(|| decoded(pngs[1]));
        let edge = (model == 3).then(|| decoded(SLOT_FRONT_GBA_EDGE_PNG));
        let body = case.swatch.map(f32::from);
        let brightest = |c: [f32; 3]| c.iter().copied().fold(1.0, f32::max);
        // What the plastic lets through: its own hue, as bright as the paint says.
        let through = body.map(|c| c / brightest(body) * brightest(paint) / 255.0);
        for (i, px) in rgba.chunks_exact_mut(4).enumerate() {
            let m = mask.as_ref().map_or(1.0, |m| f32::from(m[i * 4]) / 255.0);
            let own = [0, 1, 2].map(|c| f32::from(px[c]));
            let a = f32::from(px[3]);
            // Less see-through, so the plastic's own colour shows better (Roy 22-dec). The back
            // is plastic all over; on the front the rim runs from the plastic's grey into a soft
            // dark shadow, which keeps its own faint alpha. What is added is plastic only, so
            // the rim's smoothing stays as drawn.
            let tone = (own[0] + own[1] + own[2]) / 3.0;
            let plastic = if front { ((tone - CLEAR_SHADE) / (CLEAR_FACE - CLEAR_SHADE)).clamp(0.0, 1.0) } else { 1.0 };
            let more = (255.0 - a) * CLEAR_BODY * plastic;
            // The top rim runs on across the mouth in the back's art, there as dense as the back
            // and front together: it is coloured as the front's is, so the light on it is one line.
            let row = (i as u32 / SLOT_W) as f32;
            let (rim, dense) = match front {
                true => (1.0, a),
                false => (((CLEAR_RIM_H - row) / 2.0).clamp(0.0, 1.0), 255.0 * (1.0 - (1.0 - a / 255.0).sqrt())),
            };
            // The light follows how dense the rim is, not the art's own grain: smooth, one line.
            let glint = ((dense - 110.0) / 110.0).clamp(0.0, 1.0) * plastic * CLEAR_GLINT;
            for c in 0..3 {
                // As the clear carts take their colour: the flat plastic is the case's own
                // colour, and only the dense round rim catches white light.
                let v = (own[c] * a + CLEAR_FACE.max(own[c]) * more) / (a + more).max(1.0);
                let flat = body[c] * (v / CLEAR_FACE).min(1.0);
                let face = flat + (255.0 - flat) * glint;
                let seen = own[c] * (1.0 + (through[c] - 1.0) * m);
                px[c] = (seen + (face - seen) * rim).round().clamp(0.0, 255.0) as u8;
            }
            // Where no front shell lies over the back wall.
            let covers = edge.as_ref().map(|e| f32::from(e[i * 4]) / 255.0);
            let open = shell.as_ref().map_or(0.0, |s| {
                if let Some(covers) = covers.filter(|c| *c < 1.0) {
                    return (1.0 - covers) * (1.0 - rim);
                }
                let s = &s[i * 4..i * 4 + 4];
                let tone = (f32::from(s[0]) + f32::from(s[1]) + f32::from(s[2])) / 3.0;
                let plastic = ((tone - CLEAR_SHADE) / (CLEAR_FACE - CLEAR_SHADE)).clamp(0.0, 1.0);
                (1.0 - f32::from(s[3]) * plastic / 64.0).max(0.0) * (1.0 - rim)
            });
            let lets = (255.0 - a - more) * (1.0 - open * (1.0 - CLEAR_MOUTH));
            // Behind the board is the other half of the shell: the case's own plastic again, a
            // little in the shade (Roy 22-dec). It takes the place of the art's thin smoke, as
            // shaded as that is; what is lit before it (the LEDs, the ribs' glints) stays as drawn.
            // Only where nothing stands behind the wall: over the board's soft outline the layer
            // is mixed in as is, or the outline turns hard again.
            let bare = ((110.0 - a) / 24.0).clamp(0.0, 1.0);
            let drawn = (0..3).map(|c| own[c] - CLEAR_SMOKE[c]).fold(0.0, f32::max);
            let added = (255.0 - lets - a) * open * (1.0 - bare * ((drawn - 8.0) / 32.0).clamp(0.0, 1.0));
            for c in 0..3 {
                let layer = body[c] * CLEAR_WALL * (1.0 - bare * (1.0 - (own[c] / CLEAR_SMOKE[c]).min(1.0)));
                let v = (f32::from(px[c]) * a + layer * added) / (a + added).max(1.0);
                px[c] = v.round() as u8;
            }
            px[3] = (255.0 - lets).round() as u8;
            // The front's edge pixels: the plastic by its share of the pixel, the shade in the rest.
            if let (true, Some(e)) = (front, &edge) {
                let (covers, shade) = (f32::from(e[i * 4]) / 255.0, f32::from(e[i * 4 + 1]));
                if covers < 1.0 {
                    let lit = f32::from(px[3]) * covers;
                    let all = lit + shade;
                    for v in &mut px[..3] {
                        *v = ((f32::from(*v) * lit + CLEAR_SHADE * shade) / all.max(1.0)).round() as u8;
                    }
                    px[3] = all.round().min(255.0) as u8;
                }
            }
        }
        return rgba;
    }
    let [k, t] = SLOT_NEUTRAL_PNG[model][usize::from(front)];
    let mut rgba = decoded(k);
    let t = decoded(t);
    if !matches!(case.finish, SlotFinish::Pearl | SlotFinish::Metallic) {
        for (px, t) in rgba.chunks_exact_mut(4).zip(t.chunks_exact(4)) {
            let tone = f32::from(t[0]) / T_SCALE;
            for c in 0..3 {
                px[c] = (f32::from(px[c]) + paint[c] * tone).round().clamp(0.0, 255.0) as u8;
            }
        }
        // The Color's black read ~39 on screen, the other black slots ~30 (Roy 21-dec): the
        // same black as load_dark gives them.
        // Measured 24-dec on the DMG (35/39), Pocket (39), Color (39) and SP (39): all to ~30.
        if case.paint == [0x26, 0x26, 0x2A] {
            let k = if model == 0 { 0.82 } else { 0.77 };
            for px in rgba.chunks_exact_mut(4) {
                for v in &mut px[..3] {
                    *v = (f32::from(*v) * k).round() as u8;
                }
            }
        }
        return rgba;
    }
    // Pearl and Metallic: T's alpha is the plastic's coverage, so the shading is T / coverage.
    // The metal's ramp is not linear, and on a 1 px line (the lip's catch-light, the wall's
    // edge) it turns the edge's smoothing into steps; so the ramp follows the shading softened
    // a little, the fine detail above it is added back linearly, and all of it is laid down by
    // coverage, as Solid's edges are.
    let n = rgba.len() / 4;
    let cov: Vec<f32> = (0..n).map(|i| f32::from(t[i * 4 + 3]) / 255.0).collect();
    let shade: Vec<f32> =
        (0..n).map(|i| if cov[i] > 0.0 { f32::from(t[i * 4]) / T_SCALE / cov[i] } else { 0.0 }).collect();
    let weighted: Vec<f32> = shade.iter().zip(&cov).map(|(s, c)| s * c).collect();
    let (soft_w, soft_c) = (soften(&weighted), soften(&cov));
    let pearl = case.finish == SlotFinish::Pearl;
    let (w, seed) = (SLOT_W as f32, 7 + u32::from(front));
    for (i, px) in rgba.chunks_exact_mut(4).enumerate() {
        if cov[i] <= 0.0 {
            continue;
        }
        let base = soft_w[i] / soft_c[i].max(1e-6);
        let detail = shade[i] - base;
        let (x, y) = ((i as u32 % SLOT_W) as f32, (i as u32 / SLOT_W) as f32);
        let sheen = 0.16
            * (-((y - 9.0) / 7.0).powi(2)).exp()
            * (0.75 + 0.25 * (x / w * std::f32::consts::TAU * 1.5 + 0.6).cos());
        let fk = if pearl { 0.35 } else { 1.0 };
        let (nz, u) = noise(i as u32, seed);
        let flake = fk * (nz * 0.022 + if u > 0.992 { 0.10 } else { 0.0 });
        let v = base * (1.0 + sheen) + flake;
        let t_lo = ((1.0 - v) / 0.45).clamp(0.0, 1.0);
        let t_hi = ((v - 1.0) / 0.28).clamp(0.0, 1.0).powf(0.9);
        let hi_k = if pearl { 0.88 } else { 0.72 };
        let glow = if pearl { 0.10 * (-((y - 12.0) / 10.0).powi(2)).exp() } else { 0.0 };
        for c in 0..3 {
            let p = paint[c];
            let (lo, hi) = (p * 0.6, p + (255.0 - p) * hi_k);
            let out = p + (lo - p) * t_lo;
            let out = out + (hi - out) * t_hi;
            let out = out + (255.0 - out) * glow;
            let out = if detail > 0.0 { out + (255.0 - out) * detail * 1.5 } else { out + out * detail };
            px[c] = (f32::from(px[c]) + out * cov[i]).round().clamp(0.0, 255.0) as u8;
        }
    }
    rgba
}

/// A slot-sized plane softened by a 5-tap binomial blur across, then down (edges held).
fn soften(src: &[f32]) -> Vec<f32> {
    const K: [f32; 5] = [1.0 / 16.0, 4.0 / 16.0, 6.0 / 16.0, 4.0 / 16.0, 1.0 / 16.0];
    let (w, h) = (SLOT_W as i32, (src.len() / SLOT_W as usize) as i32);
    let pass = |src: &[f32], dx: i32, dy: i32| -> Vec<f32> {
        (0..w * h)
            .map(|i| {
                let (x, y) = (i % w, i / w);
                K.iter()
                    .enumerate()
                    .map(|(k, f)| {
                        let o = k as i32 - 2;
                        let (sx, sy) = ((x + o * dx).clamp(0, w - 1), (y + o * dy).clamp(0, h - 1));
                        f * src[(sy * w + sx) as usize]
                    })
                    .sum()
            })
            .collect()
    };
    pass(&pass(src, 1, 0), 0, 1)
}

/// Per pixel: about normal noise, and an even one in 0..1.
fn noise(i: u32, seed: u32) -> (f32, f32) {
    let mut h = i.wrapping_mul(0x9e37_79b9) ^ seed.wrapping_mul(0x85eb_ca6b);
    let mut next = || {
        h ^= h >> 15;
        h = h.wrapping_mul(0x2c1b_3c6d);
        h ^= h >> 12;
        h = h.wrapping_mul(0x297a_2d39);
        h ^= h >> 15;
        (h >> 8) as f32 / (1u32 << 24) as f32
    };
    let n = (next() + next() + next() - 1.5) * 2.0;
    (n, next())
}

/// The NES's lid in its own light grey (Originals).
pub fn nes_lid_orig() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(NES_LID_ORIG_PNG, NES_LID_W, SLOT_H, &P)
}

pub fn slot_front_light() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(SLOT_FRONT_LIGHT_PNG, SLOT_W, SLOT_H, &P)
}

pub fn link_port() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(PORT_DARK_PNG, PORT_W, PORT_H, &P)
}

pub fn link_port_light() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(PORT_LIGHT_PNG, PORT_W, PORT_H, &P)
}

pub fn link_plug_host() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(PLUG_HOST_PNG, PLUG_W, PLUG_H, &P)
}

pub fn link_plug_join() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(PLUG_JOIN_PNG, PLUG_W, PLUG_H, &P)
}

pub fn link_adapter() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    load(ADAPTER_PNG, ADAPTER_W, ADAPTER_H, &P)
}

// Shells are hand drawn. There is no Game Boy clear file yet, so a clear Game Boy pak uses
// the neutral shell at 80%.
const GBA_SHELL_PNG: &[u8] = include_bytes!("../../../assets/gba_neutral.png");
const GB_SHELL_PNG: &[u8] = include_bytes!("../../../assets/gb_neutral.png");
const GBC_SHELL_PNG: &[u8] = include_bytes!("../../../assets/gbc_neutral.png");
const GBA_CLEAR_PNG: &[u8] = include_bytes!("../../../assets/gba_clear.png");
const GB_CLEAR_PNG: &[u8] = include_bytes!("../../../assets/gb_neutral.png");
const GBC_CLEAR_PNG: &[u8] = include_bytes!("../../../assets/gbc_clear.png");

/// The neutral shell asset for a mould, opaque or the separate clear one. The game's colour is
/// blended onto it by the caller.
pub fn shell_asset(mould: Mould, clear: bool) -> &'static [u8] {
    if mould.tv() {
        return tv_art(
            mould,
            if clear {
                TvPart::Clear
            } else {
                TvPart::Neutral
            },
        );
    }
    static GBA: OnceLock<Vec<u8>> = OnceLock::new();
    static GB: OnceLock<Vec<u8>> = OnceLock::new();
    static GBC: OnceLock<Vec<u8>> = OnceLock::new();
    static GBA_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    static GB_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    static GBC_CLEAR: OnceLock<Vec<u8>> = OnceLock::new();
    let (bytes, w, h, slot) = match (mould, clear) {
        (Mould::Gba, false) => (GBA_SHELL_PNG, GBA_CART_W, GBA_CART_H, &GBA),
        (Mould::Notched, false) => (GB_SHELL_PNG, GB_CART_W, GB_CART_H, &GB),
        (Mould::Rounded, false) => (GBC_SHELL_PNG, GB_CART_W, GB_CART_H, &GBC),
        (Mould::Gba, true) => (GBA_CLEAR_PNG, GBA_CART_W, GBA_CART_H, &GBA_CLEAR),
        (Mould::Notched, true) => (GB_CLEAR_PNG, GB_CART_W, GB_CART_H, &GB_CLEAR),
        (Mould::Rounded, true) => (GBC_CLEAR_PNG, GB_CART_W, GB_CART_H, &GBC_CLEAR),
        _ => unreachable!("a TV cart's shell is its own art"),
    };
    load(bytes, w, h, slot)
}

/// The layers of a TV console's cart, rendered from photos by `tools/carts`.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum TvPart {
    /// White where the cart is: its silhouette.
    Cart,
    Neutral,
    Clear,
    Interior,
    Board,
}

const NES_PNGS: [&[u8]; 5] = [
    include_bytes!("../../../assets/nes_cart.png"),
    include_bytes!("../../../assets/nes_neutral.png"),
    include_bytes!("../../../assets/nes_clear.png"),
    include_bytes!("../../../assets/nes_interior.png"),
    include_bytes!("../../../assets/nes_board.png"),
];
const SNES_PNGS: [&[u8]; 5] = [
    include_bytes!("../../../assets/snes_cart.png"),
    include_bytes!("../../../assets/snes_neutral.png"),
    include_bytes!("../../../assets/snes_clear.png"),
    include_bytes!("../../../assets/snes_interior.png"),
    include_bytes!("../../../assets/snes_board.png"),
];
const MD_PNGS: [&[u8]; 5] = [
    include_bytes!("../../../assets/md_cart.png"),
    include_bytes!("../../../assets/md_neutral.png"),
    include_bytes!("../../../assets/md_clear.png"),
    include_bytes!("../../../assets/md_interior.png"),
    include_bytes!("../../../assets/md_board.png"),
];
const MD_SK_PNGS: [&[u8]; 5] = [
    include_bytes!("../../../assets/md_sk_cart.png"),
    include_bytes!("../../../assets/md_sk_neutral.png"),
    include_bytes!("../../../assets/md_sk_clear.png"),
    include_bytes!("../../../assets/md_sk_interior.png"),
    include_bytes!("../../../assets/md_sk_board.png"),
];

/// The Sonic & Knuckles carts the studio offers: the European one is the original; the
/// logo block's sticker is the one difference (tools/carts/sk_labels).
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum SkModel {
    Pal,
    Ntsc,
    Jp,
}

impl SkModel {
    pub const ALL: [SkModel; 3] = [SkModel::Pal, SkModel::Ntsc, SkModel::Jp];
}

/// The cart's face: the USA one is the art as drawn, the others have their sticker.
pub fn sk_face(model: SkModel) -> &'static [u8] {
    static SLOTS: [OnceLock<Vec<u8>>; 3] = [const { OnceLock::new() }; 3];
    let bytes: &[u8] = match model {
        SkModel::Pal => include_bytes!("../../../assets/md_sk_neutral_eu.png"),
        SkModel::Ntsc => include_bytes!("../../../assets/md_sk_neutral.png"),
        SkModel::Jp => include_bytes!("../../../assets/md_sk_neutral_jp.png"),
    };
    load(bytes, MD_SK_CART_W, MD_SK_CART_H, &SLOTS[model as usize])
}

/// The Sonic & Knuckles band: behind the cart with the lid at step `frame` (0 shut ..
/// `SK_LID_FRAMES` - 1 open, `SK_LID_FRAMES` open round a seated cart), or in front of it.
pub fn sk_band(model: SkModel, frame: usize, front: bool) -> &'static [u8] {
    static SLOTS: [[OnceLock<Vec<u8>>; SK_LID_FRAMES + 2]; 3] =
        [const { [const { OnceLock::new() }; SK_LID_FRAMES + 2] }; 3];
    macro_rules! backs {
        ($($sfx:literal),*) => {
            [$([
                include_bytes!(concat!("../../../assets/sk_band_back_0", $sfx, ".png")),
                include_bytes!(concat!("../../../assets/sk_band_back_1", $sfx, ".png")),
                include_bytes!(concat!("../../../assets/sk_band_back_2", $sfx, ".png")),
                include_bytes!(concat!("../../../assets/sk_band_back_3", $sfx, ".png")),
                include_bytes!(concat!("../../../assets/sk_band_back_4", $sfx, ".png")),
                include_bytes!(concat!("../../../assets/sk_band_back_5", $sfx, ".png")),
                include_bytes!(concat!("../../../assets/sk_band_back_6", $sfx, ".png")),
                include_bytes!(concat!("../../../assets/sk_band_back_7", $sfx, ".png")),
                include_bytes!(concat!("../../../assets/sk_band_back_8", $sfx, ".png")),
            ] as [&[u8]; SK_LID_FRAMES + 1]),*]
        };
    }
    const BACKS: [[&[u8]; SK_LID_FRAMES + 1]; 3] = backs!("_eu", "", "_jp");
    const FRONTS: [&[u8]; 3] = [
        include_bytes!("../../../assets/sk_band_front_eu.png"),
        include_bytes!("../../../assets/sk_band_front.png"),
        include_bytes!("../../../assets/sk_band_front_jp.png"),
    ];
    let m = model as usize;
    let (bytes, at) = match front {
        true => (FRONTS[m], SK_LID_FRAMES + 1),
        false => (BACKS[m][frame.min(SK_LID_FRAMES)], frame.min(SK_LID_FRAMES)),
    };
    load(bytes, SLOT_W, SK_BAND_H, &SLOTS[m][at])
}

const MD_JP_PNGS: [&[u8]; 5] = [
    include_bytes!("../../../assets/md_jp_cart.png"),
    include_bytes!("../../../assets/md_jp_neutral.png"),
    include_bytes!("../../../assets/md_jp_clear.png"),
    include_bytes!("../../../assets/md_jp_interior.png"),
    include_bytes!("../../../assets/md_jp_board.png"),
];
const SNES_PAL_PNGS: [&[u8]; 5] = [
    include_bytes!("../../../assets/snes_pal_cart.png"),
    include_bytes!("../../../assets/snes_pal_neutral.png"),
    include_bytes!("../../../assets/snes_pal_clear.png"),
    include_bytes!("../../../assets/snes_pal_interior.png"),
    include_bytes!("../../../assets/snes_pal_board.png"),
];

// The Super Game Boys have no plain plastic of their own to dye: every part is the finished
// cart, and only the silhouette is its own.
const SGB_PNGS: [&[u8]; 5] = [
    include_bytes!("../../../assets/sgb_ntsc_cart.png"),
    include_bytes!("../../../assets/sgb_face_ntsc.png"),
    include_bytes!("../../../assets/sgb_face_ntsc.png"),
    include_bytes!("../../../assets/sgb_face_ntsc.png"),
    include_bytes!("../../../assets/sgb_face_ntsc.png"),
];
const SGB_PAL_PNGS: [&[u8]; 5] = [
    include_bytes!("../../../assets/sgb_pal_cart.png"),
    include_bytes!("../../../assets/sgb_face_pal.png"),
    include_bytes!("../../../assets/sgb_face_pal.png"),
    include_bytes!("../../../assets/sgb_face_pal.png"),
    include_bytes!("../../../assets/sgb_face_pal.png"),
];

/// The Super Game Boy models, each its own finished cart.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum SgbModel {
    /// The American one: ridged, grey, the red and blue sticker.
    Ntsc,
    /// The European one: light grey, the Super NES dots on its sticker.
    Pal,
    /// The Japanese one: as the European, the Super Famicom seal on its sticker.
    Sfc,
    /// The Super Game Boy 2: clear blue, its own purple sticker and the link port.
    Sgb2,
}

impl SgbModel {
    pub const ALL: [SgbModel; 4] = [SgbModel::Ntsc, SgbModel::Pal, SgbModel::Sfc, SgbModel::Sgb2];

    pub fn mould(self) -> Mould {
        match self {
            SgbModel::Ntsc => Mould::SgbNtsc,
            _ => Mould::SgbPal,
        }
    }
}

/// The Pokémon Pinball carts the studio offers: the black one for the USA and Europe, and
/// the yellow Japanese one.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum PinballModel {
    West,
    Jp,
}

/// The Pinball cart: black, or the Japanese one (`jp`) yellow with a black lid.
pub fn pinball_face(jp: bool) -> &'static [u8] {
    static SLOT: OnceLock<Vec<u8>> = OnceLock::new();
    static SLOT_JP: OnceLock<Vec<u8>> = OnceLock::new();
    match jp {
        false => load(include_bytes!("../../../assets/pinball_cart.png"), PINBALL_CART_W, PINBALL_CART_H, &SLOT),
        true => load(include_bytes!("../../../assets/pinball_cart_jp.png"), PINBALL_CART_W, PINBALL_CART_H, &SLOT_JP),
    }
}

/// The Pinball cart at its resting size on the shelf, drawn from the same source as
/// [`pinball_face`] straight at that size.
pub fn pinball_rest_face(jp: bool) -> &'static [u8] {
    static SLOT: OnceLock<Vec<u8>> = OnceLock::new();
    static SLOT_JP: OnceLock<Vec<u8>> = OnceLock::new();
    match jp {
        false => load(include_bytes!("../../../assets/pinball_cart_shelf.png"), PINBALL_REST_W, PINBALL_REST_H, &SLOT),
        true => load(include_bytes!("../../../assets/pinball_cart_shelf_jp.png"), PINBALL_REST_W, PINBALL_REST_H, &SLOT_JP),
    }
}

pub fn sgb_face(model: SgbModel) -> &'static [u8] {
    static SLOTS: [OnceLock<Vec<u8>>; 4] = [const { OnceLock::new() }; 4];
    let bytes: &[u8] = match model {
        SgbModel::Ntsc => include_bytes!("../../../assets/sgb_face_ntsc.png"),
        SgbModel::Pal => include_bytes!("../../../assets/sgb_face_pal.png"),
        SgbModel::Sfc => include_bytes!("../../../assets/sgb_face_sfc.png"),
        SgbModel::Sgb2 => include_bytes!("../../../assets/sgb_face_sgb2.png"),
    };
    let (w, h) = model.mould().size();
    load(bytes, w, h, &SLOTS[model as usize])
}

/// The Super Game Boy as the camera closes in on it: its face at the band's size, the top the
/// band's own art (`tools/sgb/sgb_zoom_face.py`), so the zoom stays as sharp as the slots and
/// lands on the band unchanged (Roy, xh2). (rgba, w, h)
pub fn sgb_zoom_face(model: SgbModel) -> (&'static [u8], u32, u32) {
    static SLOTS: [OnceLock<Vec<u8>>; 4] = [const { OnceLock::new() }; 4];
    let bytes: &[u8] = match model {
        SgbModel::Ntsc => include_bytes!("../../../assets/sgb_zoom_ntsc.png"),
        SgbModel::Pal => include_bytes!("../../../assets/sgb_zoom_pal.png"),
        SgbModel::Sfc => include_bytes!("../../../assets/sgb_zoom_sfc.png"),
        SgbModel::Sgb2 => include_bytes!("../../../assets/sgb_zoom_sgb2.png"),
    };
    let (w, h) = match model {
        SgbModel::Ntsc => (543, 475),
        _ => (472, 448),
    };
    (load(bytes, w, h, &SLOTS[model as usize]), w, h)
}

/// The slot band while the Super Game Boy is in: its top around the Game Boy cart, behind
/// (`front` false) or in front of it.
pub fn sgb_band(model: SgbModel, front: bool) -> &'static [u8] {
    static SLOTS: [[OnceLock<Vec<u8>>; 2]; 4] = [const { [const { OnceLock::new() }; 2] }; 4];
    let bytes: [&[u8]; 2] = match model {
        SgbModel::Ntsc => [
            include_bytes!("../../../assets/sgb_band_ntsc_back.png"),
            include_bytes!("../../../assets/sgb_band_ntsc_front.png"),
        ],
        SgbModel::Pal => [
            include_bytes!("../../../assets/sgb_band_pal_back.png"),
            include_bytes!("../../../assets/sgb_band_pal_front.png"),
        ],
        SgbModel::Sfc => [
            include_bytes!("../../../assets/sgb_band_sfc_back.png"),
            include_bytes!("../../../assets/sgb_band_sfc_front.png"),
        ],
        SgbModel::Sgb2 => [
            include_bytes!("../../../assets/sgb_band_sgb2_back.png"),
            include_bytes!("../../../assets/sgb_band_sgb2_front.png"),
        ],
    };
    load(bytes[usize::from(front)], SLOT_W, SGB_BAND_H, &SLOTS[model as usize][usize::from(front)])
}

pub fn tv_art(mould: Mould, part: TvPart) -> &'static [u8] {
    static SLOTS: [[OnceLock<Vec<u8>>; 5]; 8] = [const { [const { OnceLock::new() }; 5] }; 8];
    let (row, pngs) = match mould {
        Mould::Nes => (0, NES_PNGS),
        Mould::SnesNtsc => (1, SNES_PNGS),
        Mould::SnesPal => (2, SNES_PAL_PNGS),
        Mould::SgbNtsc => (3, SGB_PNGS),
        Mould::SgbPal => (4, SGB_PAL_PNGS),
        Mould::Md => (5, MD_PNGS),
        Mould::MdJp => (6, MD_JP_PNGS),
        Mould::MdSk => (7, MD_SK_PNGS),
        _ => unreachable!("only a TV cart has TV art"),
    };
    let (w, h) = mould.size();
    load(pngs[part as usize], w, h, &SLOTS[row][part as usize])
}

/// The PlayStation's band with its lid, from `tools/carts/ps_slot.py`: two atlases of
/// `PS_FRAMES` lid angles, `PS_COLS` tiles across, each tile `SLOT_W` x `PS_TILE_H` with the band
/// in its bottom `SLOT_H` rows and the room the raised lid needs above it. The body (the band
/// with the lid's shadow and the well) goes under the cd, the lid over it.
pub const PS_FRAMES: usize = 14;
pub const PS_COLS: usize = 4;
pub const PS_ROWS: usize = 4;
pub const PS_STEP: f32 = 5.5;
pub const PS_TILE_H: u32 = SLOT_H + PS_ABOVE;
pub const PS_ABOVE: u32 = 90;
pub const PS_ATLAS_W: u32 = SLOT_W * PS_COLS as u32;
pub const PS_ATLAS_H: u32 = PS_TILE_H * PS_ROWS as u32;
const PS_BODY_PNG: &[u8] = include_bytes!("../../../assets/ps_band_body.png");
const PS_LID_PNG: &[u8] = include_bytes!("../../../assets/ps_band_lid.png");

pub fn ps_atlas(lid: bool) -> &'static [u8] {
    static BODY: OnceLock<Vec<u8>> = OnceLock::new();
    static LID: OnceLock<Vec<u8>> = OnceLock::new();
    let (png, cell) = if lid { (PS_LID_PNG, &LID) } else { (PS_BODY_PNG, &BODY) };
    cell.get_or_init(|| ps_decode(png))
}

fn ps_decode(png: &[u8]) -> Vec<u8> {
    // preview only: SLOT_PS_FILES=<suffix> would read the atlas from disk (not in this build)
    let (mut rgba, w, h) = decode_png_bytes(png).expect("the PlayStation atlas decodes");
    assert_eq!((w, h), (PS_ATLAS_W, PS_ATLAS_H));
    bleed(&mut rgba, w, h);
    rgba
}

/// A PlayStation case's atlas (0 the Original, PS_SLOT_CASES in order, then PS_GOLD), decoded
/// when it is first shown and not kept: the frontend uploads it.
pub fn ps_atlas_case(lid: bool, case: usize) -> Vec<u8> {
    match case {
        // the Favorites gold: the grey turned to the same metal as every other gold slot
        PS_GOLD => ps_gold(ps_atlas(lid)),
        PS_LIGHT => ps_tinted(lid, [194, 190, 181], 0.0),
        // Net Yaroze is the black of every Dark slot (Roy 24-dec): the same colour, no extra rim light
        PS_DARK | PS_YAROZE => ps_tinted(lid, [PSD, PSD, PSD + 3], 0.0),
        c if c > 0 && c < PS_SLOT_CASES.len() => ps_tinted(lid, PS_SLOT_CASES[c].paint, PS_HL[c]),
        _ => ps_atlas(lid).to_vec(),
    }
}

/// How strongly each PlayStation case lights its rims and grain on top of its colour: the dark
/// plastics need it to stay readable (0 Original, PSone, Net Yaroze, Midnight Blue, Dev Kit
/// Blue, Dev Kit Green).
const PS_HL: [f32; 7] = [0.0, 0.0, 0.9, 1.0, 0.4, 0.5, 0.0];
/// The grey the Original atlas is painted in, and the highlight layer (signed, around 128) the
/// dark cases add: both from tools/carts/ps_slot.py, so a case is its hex colour and nothing else.
const PS_GREY: [f32; 3] = [186.0, 186.0, 188.0];
const PS_BODY_HL_PNG: &[u8] = include_bytes!("../../../assets/ps_band_body_hl.png");
const PS_LID_HL_PNG: &[u8] = include_bytes!("../../../assets/ps_band_lid_hl.png");

/// A PlayStation case from its hex colour, the way the other slots get theirs: the grey atlas
/// scaled to the colour, plus the highlight layer for the dark plastics.
fn ps_tinted(lid: bool, colour: [u8; 3], hl: f32) -> Vec<u8> {
    let grey = ps_atlas(lid);
    let k = colour.map(f32::from);
    let k = [k[0] / PS_GREY[0], k[1] / PS_GREY[1], k[2] / PS_GREY[2]];
    let layer = (hl > 0.0).then(|| ps_decode(if lid { PS_LID_HL_PNG } else { PS_BODY_HL_PNG }));
    let mut out = grey.to_vec();
    for (i, px) in out.chunks_exact_mut(4).enumerate() {
        for c in 0..3 {
            let lift = layer.as_ref().map_or(0.0, |l| hl * (f32::from(l[i * 4 + c]) - 128.0));
            px[c] = (f32::from(px[c]) * k[c] + lift).round().clamp(0.0, 255.0) as u8;
        }
    }
    out
}

/// The grey PlayStation atlas turned to the Favorites gold tile by tile, with the gilding
/// and the light from above of `slot_fav_gold`, so the PS band matches the other gold slots.
fn ps_gold(grey: &[u8]) -> Vec<u8> {
    let (aw, tw, th) = (PS_ATLAS_W as usize, SLOT_W as usize, PS_TILE_H as usize);
    let mut out = grey.to_vec();
    let mut tile = vec![0u8; tw * th * 4];
    for n in 0..PS_COLS * PS_ROWS {
        let (x0, y0) = ((n % PS_COLS) * tw, (n / PS_COLS) * th);
        for y in 0..th {
            let at = ((y0 + y) * aw + x0) * 4;
            tile[y * tw * 4..(y + 1) * tw * 4].copy_from_slice(&grey[at..at + tw * 4]);
        }
        let mut gold = gilded_at(&tile, SLOT_W, PS_ABOVE as f32, 0, 0.0);
        fav_light_at(&mut gold, PS_ABOVE as f32, SLOT_H as f32);
        for y in 0..th {
            let at = ((y0 + y) * aw + x0) * 4;
            out[at..at + tw * 4].copy_from_slice(&gold[y * tw * 4..(y + 1) * tw * 4]);
        }
    }
    out
}

/// The PlayStation's band, lid shut: the atlas' first body tile, and nothing in front of it.
pub fn slot_ps(front: bool) -> &'static [u8] {
    static BACK: OnceLock<Vec<u8>> = OnceLock::new();
    static FRONT: OnceLock<Vec<u8>> = OnceLock::new();
    if front {
        return FRONT.get_or_init(|| vec![0; (SLOT_W * SLOT_H * 4) as usize]);
    }
    BACK.get_or_init(|| {
        let atlas = ps_atlas(false);
        let mut out = Vec::with_capacity((SLOT_W * SLOT_H * 4) as usize);
        for y in PS_ABOVE..PS_TILE_H {
            let at = (y * PS_ATLAS_W * 4) as usize;
            out.extend_from_slice(&atlas[at..at + (SLOT_W * 4) as usize]);
        }
        out
    })
}
const PSD: u8 = 30;
