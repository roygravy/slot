use slot_store::{Cart, Platform, ShellFinish};

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Finish {
    Solid,
    Translucent,
    Glitter,
    /// Opaque, with the glitter's flecks.
    SolidGlitter,
    Metallic,
}

impl Finish {
    /// See-through plastic: clear, and glitter, which is clear plastic with flecks in it.
    pub fn clear(self) -> bool {
        matches!(self, Finish::Translucent | Finish::Glitter)
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Shell {
    pub colour: [u8; 3],
    pub finish: Finish,
}

pub const DEFAULT_SHELL: Shell = Shell {
    colour: [0x35, 0x35, 0x3a],
    finish: Finish::Solid,
};

const fn shell(colour: [u8; 3], finish: Finish) -> Shell {
    Shell { colour, finish }
}

const EXACT: &[(&str, Shell)] = &[
    ("AXV", shell([0xc0, 0x28, 0x2c], Finish::Translucent)),
    ("AXP", shell([0x2f, 0x5c, 0xc0], Finish::Translucent)),
    ("BPE", shell([0x24, 0x9c, 0x60], Finish::Translucent)),
    ("BPR", shell([0xd8, 0x52, 0x24], Finish::Solid)),
    ("BPG", shell([0x63, 0xb0, 0x44], Finish::Solid)),
    ("U3I", GB_CLEAR_SHELL),
    ("U32", GB_CLEAR_SHELL),
    ("U33", GB_CLEAR_SHELL),
    ("V49", shell([0xa9, 0x51, 0x3b], Finish::Solid)),
    ("KYGE", YOSHI),
    ("KYGP", YOSHI),
    ("RZW", GB_CLEAR_SHELL),
    ("RZWJ", shell([0xec, 0xee, 0xe8], Finish::Solid)),
];

const YOSHI: Shell = shell([0x2f, 0x8f, 0x4e], Finish::Solid);

const FAMILY: &[(u8, Shell)] = &[(b'M', shell([0xc6, 0xc6, 0xc9], Finish::Solid))];

/// The NES's and the American SNES's mid grey.
pub const TV_GREY_SHELL: Shell = shell([0x86, 0x86, 0x8a], Finish::Solid);
/// The Super Famicom's and the European SNES's light grey.
/// The Genesis / Mega Drive cart's black plastic (as the in-console preview, 0x2e2c2c).
pub const MD_SHELL: Shell = shell([0x26, 0x26, 0x2a], Finish::Solid); // real black: the Zelda / black Game Boy cart's (Roy 19-dec)
pub const SFC_SHELL: Shell = shell([0xc6, 0xc6, 0xc9], Finish::Solid);
pub const DMG_SHELL: Shell = shell([0x9a, 0x97, 0x8f], Finish::Solid);

pub const DUAL_MODE_SHELL: Shell = shell([0x26, 0x26, 0x2a], Finish::Solid);

/// The Game Boy Color's standard cart: clear smoke-grey plastic.
pub const GBC_CLEAR_SHELL: Shell = shell([0x7c, 0x7a, 0x8a], Finish::Translucent);

pub const GB_CLEAR_SHELL: Shell = shell([0x7c, 0x7a, 0x8a], Finish::Translucent);

const GB_CODES: &[(&str, Shell)] = &[
    ("AAU", shell([0xb3, 0x8b, 0x3a], Finish::Solid)),
    ("AAUJ", DUAL_MODE_SHELL),
    ("AAX", shell([0xa9, 0xaa, 0xa7], Finish::Solid)),
    ("AAXJ", DUAL_MODE_SHELL),
    ("BYT", CRYSTAL),
    ("BXT", CRYSTAL),
    ("KTN", KIRBY),
    ("KKK", KIRBY),
    ("KCE", shell([0x1f, 0x9f, 0xb6], Finish::Translucent)),
    ("VCA", shell([0xf0, 0xa9, 0x5e], Finish::Translucent)),
    ("VPHJ", shell([0xe2, 0xb4, 0x13], Finish::Solid)),
    ("BMG", DUAL_MODE_SHELL),
];

const GB_OVERSEAS_TITLES: &[(&str, Shell)] = &[
    ("POKEMON RED", shell([0xc0, 0x28, 0x2c], Finish::Solid)),
    ("POKEMON BLU", shell([0x2b, 0x3a, 0x88], Finish::Solid)),
    ("POKEMON YEL", shell([0xe9, 0xa8, 0x26], Finish::Solid)),
];

const CRYSTAL: Shell = shell([0x86, 0xb9, 0xbf], Finish::Glitter);
const KIRBY: Shell = shell([0xec, 0x94, 0xb4], Finish::Translucent);

pub fn shell_for(cart: &Cart) -> Shell {
    if let Some(choice) = cart.shell {
        let finish = match choice.finish {
            ShellFinish::Solid => Some(Finish::Solid),
            ShellFinish::Clear => Some(Finish::Translucent),
            ShellFinish::Glitter => Some(Finish::Glitter),
            ShellFinish::SolidGlitter => Some(Finish::SolidGlitter),
            ShellFinish::Metallic => Some(Finish::Metallic),
            ShellFinish::Own => None,
        };
        if let Some(finish) = finish {
            return shell(choice.colour, finish);
        }
    }
    original_shell(cart)
}

/// Original: the cart the game itself shipped in. Pokémon, Kirby and the like had their own
/// plastic; a dual-mode Game Boy Color game came in black, a Color-only one in clear; the rest
/// get their console's standard cart.
pub fn original_shell(cart: &Cart) -> Shell {
    match cart.platform {
        Platform::Gba if cart.code.is_empty() => {
            gba_shell_for(&slot_store::gba_cached_code(&cart.rom))
        }
        Platform::Gba => gba_shell_for(&cart.code),
        Platform::Gb | Platform::Gbc => gb_original(cart),
        Platform::Nes if is_gold_zelda(&cart.stem) => GOLD_SHELL,
        Platform::Nes | Platform::Psx => TV_GREY_SHELL,
        // Every Genesis / Mega Drive cart is black.
        Platform::Md => MD_SHELL,
        Platform::Snes => match crate::cart::mould_of(cart) {
            crate::Mould::SnesPal => SFC_SHELL,
            _ => TV_GREY_SHELL,
        },
    }
}

/// The Legend of Zelda and Zelda II came in gold carts on the NES.
/// At 60% of its colour, as the gold slot (Roy 2026-11-17).
pub const GOLD_SHELL: Shell = shell([0xba, 0xa2, 0x67], Finish::Metallic);

fn is_gold_zelda(stem: &str) -> bool {
    let s = stem.to_ascii_lowercase();
    s.contains("zelda") && !s.contains("link's awakening")
}

fn gb_original(cart: &Cart) -> Shell {
    let standard = if cart.platform == Platform::Gbc {
        GBC_CLEAR_SHELL
    } else {
        DMG_SHELL
    };
    let Some(h) = slot_store::gb::cached_header(&cart.rom) else {
        return standard;
    };
    // Only Color-era headers carry a game code; an older title runs on into those bytes.
    if h.cgb & 0x80 != 0 {
        if let Some(s) = by_code(&h.code, GB_CODES) {
            return s;
        }
    }
    if !h.japan {
        if let Some((_, s)) = GB_OVERSEAS_TITLES.iter().find(|(t, _)| h.title.starts_with(t)) {
            return *s;
        }
    }
    match h.cgb {
        0x80 => DUAL_MODE_SHELL,
        // A Game Boy shelf plays everything as a Game Boy game, whatever the header claims.
        0xc0 if cart.platform == Platform::Gbc => GBC_CLEAR_SHELL,
        _ => DMG_SHELL,
    }
}

pub fn gba_shell_for(code: &str) -> Shell {
    lookup(code, EXACT, FAMILY)
}

pub fn table_keys() -> Vec<&'static str> {
    EXACT.iter().map(|(k, _)| *k).collect()
}

pub fn gba_plastics() -> Vec<[u8; 3]> {
    let mut colours = vec![DEFAULT_SHELL.colour, FAMILY[0].1.colour];
    colours.extend(EXACT.iter().map(|(_, s)| s.colour));
    unique(colours)
}

pub fn gb_plastics() -> Vec<[u8; 3]> {
    let mut colours = vec![
        DMG_SHELL.colour,
        DUAL_MODE_SHELL.colour,
        GB_CLEAR_SHELL.colour,
    ];
    colours.extend(
        GB_CODES
            .iter()
            .chain(GB_OVERSEAS_TITLES)
            .map(|(_, s)| s.colour),
    );
    unique(colours)
}

fn unique(colours: Vec<[u8; 3]>) -> Vec<[u8; 3]> {
    let mut out = Vec::new();
    for colour in colours {
        if !out.contains(&colour) {
            out.push(colour);
        }
    }
    out
}

pub fn gb_table_shells() -> Vec<Shell> {
    GB_CODES
        .iter()
        .chain(GB_OVERSEAS_TITLES)
        .map(|(_, s)| *s)
        .collect()
}

pub fn lookup_order_is_exact_then_family_then_default() -> bool {
    const A: Shell = shell([1, 1, 1], Finish::Solid);
    const B: Shell = shell([2, 2, 2], Finish::Solid);
    let exact = [("MSK", A)];
    let family = [(b'M', B)];
    lookup("MSKE", &exact, &family) == A
        && lookup("MPOE", &exact, &family) == B
        && lookup("ZZZZ", &exact, &family) == DEFAULT_SHELL
}

fn lookup(code: &str, exact: &[(&str, Shell)], family: &[(u8, Shell)]) -> Shell {
    if let Some(s) = by_code(code, exact) {
        return s;
    }
    if let Some(first) = code.as_bytes().first() {
        if let Some((_, s)) = family.iter().find(|(k, _)| k == first) {
            return *s;
        }
    }
    DEFAULT_SHELL
}

fn by_code(code: &str, table: &[(&str, Shell)]) -> Option<Shell> {
    let whole: String = code.chars().take(4).collect();
    let prefix: String = code.chars().take(3).collect();
    [whole, prefix]
        .iter()
        .find_map(|key| table.iter().find(|(k, _)| k == key).map(|(_, s)| *s))
}

pub fn shell_presets() -> Vec<(&'static str, Shell)> {
    const GBA: &[(&str, &str)] = &[
        ("Pokémon Ruby", "AXV"),
        ("Pokémon Sapphire", "AXP"),
        ("Pokémon Emerald", "BPE"),
        ("Pokémon FireRed", "BPR"),
        ("Pokémon LeafGreen", "BPG"),
        ("Drill Dozer red", "V49"),
        ("Yoshi green", "KYGE"),
        ("Made in Wario white", "RZWJ"),
    ];
    const GB: &[(&str, &str)] = &[
        ("Pokémon Gold", "AAU"),
        ("Pokémon Silver", "AAX"),
        ("Pokémon Crystal", "BYT"),
        ("Kirby pink", "KTN"),
        ("Command Master turquoise", "KCE"),
        ("Chee-Chai Alien orange", "VCA"),
        ("Pinball yellow", "VPHJ"),
    ];
    let mut out = vec![
        ("Game Boy grey", DMG_SHELL),
        ("Game Boy black", DUAL_MODE_SHELL),
        ("Game Boy Color clear", GB_CLEAR_SHELL),
        ("Advance charcoal", DEFAULT_SHELL),
        ("Advance Video grey", FAMILY[0].1),
    ];
    out.extend(
        GBA.iter()
            .filter_map(|(n, k)| Some((*n, by_code(k, EXACT)?))),
    );
    out.extend(
        GB.iter()
            .filter_map(|(n, k)| Some((*n, by_code(k, GB_CODES)?))),
    );
    out.extend(
        [
            ("Pokémon Red", "POKEMON RED"),
            ("Pokémon Blue", "POKEMON BLU"),
            ("Pokémon Yellow", "POKEMON YEL"),
        ]
        .iter()
        .filter_map(|(n, t)| {
            let s = GB_OVERSEAS_TITLES.iter().find(|(k, _)| k == t)?.1;
            Some((*n, s))
        }),
    );
    out
}
