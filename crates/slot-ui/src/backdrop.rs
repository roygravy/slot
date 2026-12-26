use std::path::Path;
use std::sync::OnceLock;

use slot_gfx::{Canvas, Draw, TexId, OUT_H, OUT_W};

use crate::art;

const BEZEL_GB_PNG: &[u8] = include_bytes!("../../../assets/bezel_gb.png");
const BEZEL_GBC_PNG: &[u8] = include_bytes!("../../../assets/bezel_gbc.png");

const SCRIM: f32 = 0.62;

pub fn wallpaper_face(path: &Path) -> Option<Vec<u8>> {
    art::cover(path, OUT_W, OUT_H)
}

/// A wallpaper a little out of focus, for behind the clear slots: made once per wallpaper, so
/// it costs nothing while drawing.
pub fn frost_face(rgba: &[u8]) -> (u32, u32, Vec<u8>) {
    const R: usize = 1;
    let (w, h) = (OUT_W as usize, OUT_H as usize);
    let blur = |a: &mut [f32]| (0..2).for_each(|_| crate::cart::box_blur(a, w, h, R));
    // The blur fades out at the picture's edges; dividing by a blurred plain field undoes that.
    let mut field = vec![1.0; w * h];
    blur(&mut field);
    let mut out = vec![255u8; w * h * 4];
    for c in 0..3 {
        let mut a: Vec<f32> = rgba.chunks_exact(4).map(|px| f32::from(px[c])).collect();
        blur(&mut a);
        for ((px, v), f) in out.chunks_exact_mut(4).zip(&a).zip(&field) {
            px[c] = (v / f).round().min(255.0) as u8;
        }
    }
    (OUT_W, OUT_H, out)
}

pub fn bezel_face(path: &Path, w: u32, h: u32) -> Option<Vec<u8>> {
    art::cover(path, w, h)
}

pub fn game_bezel_face(path: &Path) -> Option<Vec<u8>> {
    art::cover(path, OUT_W, OUT_H)
}

pub fn default_game_bezel_face(colour: bool) -> Option<Vec<u8>> {
    let png = if colour { BEZEL_GBC_PNG } else { BEZEL_GB_PNG };
    art::cover_bytes(png, OUT_W, OUT_H)
}

const DEFAULT_PNG: &[u8] = include_bytes!("../../../assets/background_default.png");
const LIGHT_PNG: &[u8] = include_bytes!("../../../assets/background_light.png");

/// The charcoal wallpaper the dark theme ships with, decoded to OUT_W x OUT_H RGBA.
pub fn default_background() -> Option<&'static [u8]> {
    static P: OnceLock<Option<Vec<u8>>> = OnceLock::new();
    P.get_or_init(|| art::cover_bytes(DEFAULT_PNG, OUT_W, OUT_H))
        .as_deref()
}

/// The warm Game Boy grey wallpaper the light theme ships with, decoded the same way.
pub fn light_background() -> Option<&'static [u8]> {
    static P: OnceLock<Option<Vec<u8>>> = OnceLock::new();
    P.get_or_init(|| art::cover_bytes(LIGHT_PNG, OUT_W, OUT_H))
        .as_deref()
}

pub fn draw_ground(canvas: Canvas, face: Option<TexId>, out: &mut Vec<Draw>) {
    let Some(tex) = face else {
        return;
    };
    out.push(ground(canvas, tex));
}

pub fn draw_backdrop(canvas: Canvas, face: Option<TexId>, out: &mut Vec<Draw>) {
    let Some(tex) = face else {
        return;
    };
    out.push(ground(canvas, tex));
    out.push(Draw::Rect {
        x: 0.0,
        y: 0.0,
        w: canvas.w,
        h: OUT_H as f32,
        colour: [0.0, 0.0, 0.0, SCRIM],
    });
}

fn ground(canvas: Canvas, tex: TexId) -> Draw {
    Draw::Part {
        x: 0.0,
        y: 0.0,
        w: canvas.w,
        h: OUT_H as f32,
        tex,
        alpha: 1.0,
        uv: canvas.cover(OUT_W as f32, OUT_H as f32),
    }
}
