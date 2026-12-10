//! The colours that change with the theme. Text faces are rendered white and drawn with
//! `Draw::Tint`, so one face serves every theme.

fn rgb(c: [u8; 3], a: f32) -> [f32; 4] {
    [
        c[0] as f32 / 255.0,
        c[1] as f32 / 255.0,
        c[2] as f32 / 255.0,
        a,
    ]
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Ink {
    /// Selected text, values and switch fills.
    pub text: [f32; 4],
    /// Text on the rows that are not selected.
    pub dim: [f32; 4],
    /// The selection bar behind the current row.
    pub bar: [f32; 4],
    /// Text sitting on the selection bar.
    pub on_bar: [f32; 4],
    /// The wash laid over a wallpaper in menus.
    pub wash: [f32; 4],
}

const fn grey(v: u8, a: f32) -> [f32; 4] {
    [v as f32 / 255.0, v as f32 / 255.0, v as f32 / 255.0, a]
}

/// Dark theme, monochrome: white text, grey for the rows not chosen, and the chosen row a
/// solid white bar with black text.
pub const DARK: Ink = Ink {
    text: grey(0xf4, 1.0),
    dim: grey(0x9c, 1.0),
    bar: grey(0xf4, 1.0),
    on_bar: grey(0x16, 1.0),
    wash: [0.0, 0.0, 0.0, 0.65],
};

/// Over a paused game: the dark theme's ink, the game dimmed behind it.
pub const OVER_GAME: Ink = Ink {
    text: grey(0xf4, 1.0),
    dim: grey(0xa6, 1.0),
    bar: grey(0xf4, 1.0),
    on_bar: grey(0x16, 1.0),
    wash: [0.0, 0.0, 0.0, 0.95],
};

/// Light theme, monochrome: near-black text on the light ground, grey for the rows not
/// chosen, and the chosen row a solid black bar with white text.
pub fn light() -> Ink {
    Ink {
        text: grey(0x1c, 1.0),
        dim: grey(0x66, 1.0),
        bar: grey(0x1c, 1.0),
        on_bar: grey(0xf4, 1.0),
        wash: rgb([0xd6, 0xd4, 0xce], 0.35),
    }
}

/// The flat ground of the menus on the theme's own wallpaper: the wallpaper's middle tone, so
/// menus read as the shelf's ground without its gradient. The boot logo uses the dark one.
pub const MENU_FLAT_DARK: [u8; 3] = [0x16, 0x17, 0x1a];
pub const MENU_FLAT_LIGHT: [u8; 3] = [0xea, 0xe8, 0xe3];

pub fn menu_flat(light_ground: bool) -> [f32; 4] {
    rgb(
        if light_ground {
            MENU_FLAT_LIGHT
        } else {
            MENU_FLAT_DARK
        },
        1.0,
    )
}

pub fn ink(light_theme: bool) -> Ink {
    if light_theme {
        light()
    } else {
        DARK
    }
}

/// The instruction booklet (v1.4 experiment): paper and ink. Light paper with black ink, or a
/// dark booklet with light ink; the chosen row a solid block of ink with the paper's colour
/// on it.
pub const BOOK_LIGHT: Ink = Ink {
    text: [24.0 / 255.0, 24.0 / 255.0, 24.0 / 255.0, 1.0],
    dim: [118.0 / 255.0, 116.0 / 255.0, 108.0 / 255.0, 1.0],
    bar: [24.0 / 255.0, 24.0 / 255.0, 24.0 / 255.0, 1.0],
    on_bar: [1.0, 1.0, 1.0, 1.0],
    wash: [1.0, 1.0, 1.0, 1.0],
};

pub const BOOK_DARK: Ink = Ink {
    text: [1.0, 1.0, 1.0, 1.0],
    dim: [134.0 / 255.0, 134.0 / 255.0, 130.0 / 255.0, 1.0],
    bar: [1.0, 1.0, 1.0, 1.0],
    on_bar: [22.0 / 255.0, 23.0 / 255.0, 25.0 / 255.0, 1.0],
    wash: [22.0 / 255.0, 23.0 / 255.0, 25.0 / 255.0, 1.0],
};

/// The booklet that goes with a theme's ink: dark text means light paper.
pub fn book(ink: Ink) -> Ink {
    // The dark booklet is off for now (Roy 19-nov): always white paper.
    if !DARK_BOOK {
        return BOOK_LIGHT;
    }
    let luma = ink.text[0] * 0.3 + ink.text[1] * 0.59 + ink.text[2] * 0.11;
    if luma < 0.5 {
        BOOK_LIGHT
    } else {
        BOOK_DARK
    }
}

/// Whether the dark booklet can be chosen (General > Menus).
pub const DARK_BOOK: bool = false;

thread_local! {
    static BOOK_NOW: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The booklet chosen in General (light paper or dark), set by the app each frame, for what
/// is drawn without a menu's ink: the strip notifications.
pub fn set_book_light(light: bool) {
    BOOK_NOW.with(|c| c.set(light));
}

pub fn current_book() -> Ink {
    if !DARK_BOOK || BOOK_NOW.with(|c| c.get()) {
        BOOK_LIGHT
    } else {
        BOOK_DARK
    }
}
