use std::f32::consts::PI;

const BRIGHTEN_SCANLINES: f32 = 16.0;
const BRIGHTEN_LCD: f32 = 4.0;
const OFFSETS: [f32; 3] = [PI / 2.0, PI * (0.5 - 2.0 / 3.0), PI * (0.5 - 4.0 / 3.0)];

pub fn lcd3x_factors(x: f32, y: f32) -> [f32; 3] {
    let yfactor = (BRIGHTEN_SCANLINES + (2.0 * PI * y).sin()) / (BRIGHTEN_SCANLINES + 1.0);
    OFFSETS.map(|o| yfactor * (BRIGHTEN_LCD + (2.0 * PI * x + o).sin()) / (BRIGHTEN_LCD + 1.0))
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum ScreenEffect {
    None,
    Lcd3x,
    Grid,
    Dot,
    Simpletex,
    GbaLcd,
    /// A TV console's picture: scanlines, a faint mask and glow.
    Crt,
    /// The Game Boy's grid: its own dots, lines and soft shadow, in a palette's [`GbGrid`].
    GbGrid,
}

/// How the Game Boy's grid draws one palette (see `u_gb_a` in the game shader).
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct GbGrid {
    /// The bare LCD, behind and round the dots.
    pub panel: [f32; 3],
    /// The curve from the panel to the darkest dot.
    pub tone: [[f32; 3]; 3],
    /// The darkest shade's luma, the scale from there, the middle's bend, a line's share.
    pub dark: [f32; 4],
    /// The shadow's reach, spread, strength, and how much of it a dot hides.
    pub shadow: [f32; 4],
}

impl ScreenEffect {
    pub fn mode(self) -> f32 {
        self as u8 as f32
    }
}

pub fn lcd3x_mask() -> [[[f32; 3]; 3]; 3] {
    let mut mask = [[[0.0f32; 3]; 3]; 3];
    for (oy, row) in mask.iter_mut().enumerate() {
        for (ox, cell) in row.iter_mut().enumerate() {
            *cell = lcd3x_factors((ox as f32 + 0.5) / 3.0, (oy as f32 + 0.5) / 3.0);
        }
    }
    mask
}
