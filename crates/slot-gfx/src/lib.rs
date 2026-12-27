macro_rules! eprintln {
    ($($arg:tt)*) => {{
        use std::io::Write as _;
        let _ = writeln!(std::io::stderr(), $($arg)*);
    }};
}

mod bezel;
mod displaycal;
mod draw;
mod fbdev;
mod fbo;
mod gl;
mod grade;
#[cfg(target_os = "macos")]
mod headless;
#[cfg(all(target_os = "linux", not(feature = "device")))]
#[path = "headless_linux.rs"]
mod headless;
#[cfg(feature = "host")]
mod host;
mod layout;
mod lcd3x;
mod pipeline;
mod power;
mod quad;
mod shaders;
mod surface;

pub use bezel::{framed, lifted_rect, screen_rect};
pub use displaycal::{saturation_default, saturation_range, Calibration};
pub use draw::{Draw, TexId};
pub mod calibration {
    pub use crate::displaycal::{apply, load, release};
}
pub use fbdev::{egl_error, panel_mode, panel_size, FbdevSurface};
pub use fbo::{canvas_size, Compositor, BACKDROP};
pub use grade::{blue_light_gain, dim_gain, BLUE_LIGHT_MAX};
#[cfg(any(target_os = "macos", all(target_os = "linux", not(feature = "device"))))]
pub use headless::HeadlessSurface;
#[cfg(feature = "host")]
pub use host::HostSurface;
pub use layout::{Canvas, Layout};
pub use lcd3x::{lcd3x_factors, lcd3x_mask, GbGrid, ScreenEffect};
pub use pipeline::{finish_timed, GAME_NS, GPU_NS, PT_MODE, TIMING, UPLOAD_NS, PALE_OPACITY, PIXEL_SHADOW, SRC_H, SRC_W, WHOLE_TEXTURE};
pub use power::{fullscreen_game_rect, screen_brightness, screen_scale, screen_width, GAME_H};
pub use surface::{blit_rect, blit_rect_fit, fit_rect, fit_scale, GfxError, Surface, OUT_H, OUT_W};
