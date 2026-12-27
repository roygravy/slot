use crate::displaycal::Calibration;
use crate::draw::{Draw, Sprites, TexId};
use crate::grade::{blue_light_gain, dim_gain};
use crate::pipeline::GamePass;
use crate::quad::Quad;
use crate::shaders::{BEZEL_FRAG, BLIT_FRAG, BLIT_VERT, BLUR_FRAG, TURN_VERT};
use crate::surface::{blit_rect, GfxError, Surface, OUT_H, OUT_W};
use crate::{Canvas, Layout};

pub const BACKDROP: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

struct Turn {
    panel: (u32, u32),
    prog: gl::types::GLuint,
    fbo: gl::types::GLuint,
    tex: gl::types::GLuint,
    size: (u32, u32),
}

/// Where a program takes Screen Calibration; `dither` off for a pass that only turns the picture.
#[derive(Clone, Copy)]
struct CalUniforms {
    gain: gl::types::GLint,
    gamma: gl::types::GLint,
    contrast: gl::types::GLint,
    dither: gl::types::GLint,
    dithered: bool,
}

impl CalUniforms {
    fn of(prog: gl::types::GLuint, dithered: bool) -> CalUniforms {
        CalUniforms {
            gain: crate::gl::uniform_location(prog, "u_cal_gain"),
            gamma: crate::gl::uniform_location(prog, "u_cal_gamma"),
            contrast: crate::gl::uniform_location(prog, "u_contrast"),
            dither: crate::gl::uniform_location(prog, "u_dither"),
            dithered,
        }
    }

    /// With the program in use. `sat` is the whole screen's saturation: with it at 1 and a
    /// neutral calibration nothing moves, and the picture goes out without noise.
    fn set(&self, cal: &Calibration, sat: f32) {
        let plain = Calibration { saturation: 1.0, ..*cal } == Calibration { saturation: 1.0, ..Default::default() }
            && (sat - 1.0).abs() < 1e-3;
        let [r, g, b] = cal.gain;
        let [er, eg, eb] = cal.gamma;
        unsafe {
            gl::Uniform3f(self.gain, r, g, b);
            gl::Uniform3f(self.gamma, er, eg, eb);
            gl::Uniform1f(self.contrast, cal.contrast);
            gl::Uniform1f(self.dither, if self.dithered && !plain { 1.0 } else { 0.0 });
        }
    }
}

pub struct Compositor {
    fbo: gl::types::GLuint,
    tex: gl::types::GLuint,
    size: (u32, u32),
    blit: gl::types::GLuint,
    u_gain: gl::types::GLint,
    u_sat: gl::types::GLint,
    u_bezel_sat: gl::types::GLint,
    sat: f32,
    /// Screen Calibration's white point, curves and contrast, and where each program takes them.
    cal: Calibration,
    u_cal: [CalUniforms; 2],
    u_blit_uv: gl::types::GLint,
    gain: [f32; 3],
    dim: f32,
    shake: f32,
    window: (u32, u32),
    layout: Layout,
    slide: f32,
    screen: f32,
    quad: Quad,
    game: GamePass,
    sprites: Sprites,
    bezel_prog: gl::types::GLuint,
    u_bezel_gain: gl::types::GLint,
    u_bezel_alpha: gl::types::GLint,
    bezel: Option<gl::types::GLuint>,
    game_bezel: Option<TexId>,
    sp_frame: bool,
    /// The game's picture takes the whole panel, not its 4:3 middle (a GBA game on 3:2).
    game_fills: bool,
    turn: Option<Turn>,
    /// Out of focus behind the manual: its program, and a copy of the frame so far.
    blur_prog: gl::types::GLuint,
    blur_tex: gl::types::GLuint,
    blur_size: (u32, u32),
}

/// How many pixels wide the softest blur reaches.
const BLUR_PX: f32 = 9.0;
/// Print look: how much darker the soft edge of dark ink gets (gamma 1 + this).
const INK_GAIN: f32 = 0.45;

impl Compositor {
    pub fn new(surface: &dyn Surface) -> Result<Self, GfxError> {
        crate::gl::load(surface);
        let blit = crate::shaders::program(BLIT_VERT, BLIT_FRAG)?;
        let bezel_prog = crate::shaders::program(BLIT_VERT, BEZEL_FRAG)?;
        let blur_prog = crate::shaders::program(BLIT_VERT, BLUR_FRAG)?;
        let tex = crate::gl::texture(OUT_W, OUT_H, gl::NEAREST, gl::CLAMP_TO_EDGE, gl::RGBA, None);
        unsafe {
            let mut fbo = 0;
            gl::GenFramebuffers(1, &mut fbo);
            gl::BindFramebuffer(gl::FRAMEBUFFER, fbo);
            gl::FramebufferTexture2D(
                gl::FRAMEBUFFER,
                gl::COLOR_ATTACHMENT0,
                gl::TEXTURE_2D,
                tex,
                0,
            );
            let status = gl::CheckFramebufferStatus(gl::FRAMEBUFFER);
            gl::BindFramebuffer(gl::FRAMEBUFFER, 0);
            if status != gl::FRAMEBUFFER_COMPLETE {
                gl::DeleteFramebuffers(1, &fbo);
                gl::DeleteTextures(1, &tex);
                gl::DeleteProgram(blit);
                gl::DeleteProgram(bezel_prog);
                return Err(GfxError::Framebuffer(status));
            }
            gl::UseProgram(blit);
            gl::Uniform1i(crate::gl::uniform_location(blit, "u_tex"), 0);
            let u_gain = crate::gl::uniform_location(blit, "u_gain");
            let u_sat = crate::gl::uniform_location(blit, "u_sat");
            let u_cal_blit = CalUniforms::of(blit, true);
            let u_blit_uv = crate::gl::uniform_location(blit, "u_uv");
            gl::Uniform4f(u_blit_uv, 0.0, 0.0, 1.0, 1.0);
            gl::UseProgram(bezel_prog);
            gl::Uniform1i(crate::gl::uniform_location(bezel_prog, "u_tex"), 0);
            let u_bezel_gain = crate::gl::uniform_location(bezel_prog, "u_gain");
            let u_bezel_sat = crate::gl::uniform_location(bezel_prog, "u_sat");
            let u_bezel_alpha = crate::gl::uniform_location(bezel_prog, "u_alpha");
            let u_cal_bezel = CalUniforms::of(bezel_prog, true);
            gl::Uniform4f(
                crate::gl::uniform_location(bezel_prog, "u_uv"),
                0.0,
                0.0,
                1.0,
                1.0,
            );

            Ok(Compositor {
                fbo,
                tex,
                size: (OUT_W, OUT_H),
                blit,
                u_gain,
                u_sat,
                u_bezel_sat,
                sat: 1.0,
                cal: Calibration::default(),
                u_cal: [u_cal_blit, u_cal_bezel],
                u_blit_uv,
                gain: blue_light_gain(0),
                dim: 1.0,
                shake: 0.0,
                window: (OUT_W, OUT_H),
                layout: Layout::Framed,
                slide: 1.0,
                screen: 0.0,
                quad: Quad::new(),
                game: GamePass::new()?,
                sprites: Sprites::new()?,
                bezel_prog,
                u_bezel_gain,
                u_bezel_alpha,
                bezel: None,
                game_bezel: None,
                sp_frame: true,
                game_fills: false,
                turn: None,
                blur_prog,
                blur_tex: 0,
                blur_size: (0, 0),
            })
        }
    }

    pub fn set_panel_turn(&mut self, panel: (u32, u32), ccw: bool) -> Result<(), GfxError> {
        let prog = crate::shaders::program(TURN_VERT, BLIT_FRAG)?;
        unsafe {
            gl::UseProgram(prog);
            gl::Uniform1i(crate::gl::uniform_location(prog, "u_tex"), 0);
            // No manual tilt in this pass.
            gl::Uniform4f(crate::gl::uniform_location(prog, "u_tilt"), 1.0, 0.0, 0.0, 0.0);
            gl::Uniform3f(crate::gl::uniform_location(prog, "u_gain"), 1.0, 1.0, 1.0);
            // The second, turning pass leaves colour alone.
            gl::Uniform1f(crate::gl::uniform_location(prog, "u_sat"), 1.0);
            CalUniforms::of(prog, false).set(&Calibration::default(), 1.0);
            gl::Uniform1f(
                crate::gl::uniform_location(prog, "u_ccw"),
                if ccw { 1.0 } else { 0.0 },
            );
        }
        self.turn = Some(Turn {
            panel,
            prog,
            fbo: 0,
            tex: 0,
            size: (0, 0),
        });
        Ok(())
    }

    pub fn upload_game(&mut self, xrgb8888: &[u8]) {
        self.game.upload(xrgb8888);
    }

    /// A new game starts: the last game's picture is wiped.
    pub fn clear_game(&mut self) {
        self.game.clear();
    }

    pub fn draw_game(&mut self) {
        self.game.draw(&self.quad);
    }

    pub fn draw_list(&mut self, items: &[Draw]) {
        let mut from = 0;
        for (i, item) in items.iter().enumerate() {
            match *item {
                Draw::Game => {
                    self.sprites.draw(&items[from..i], &self.quad);
                    let timed = crate::pipeline::TIMING.load(std::sync::atomic::Ordering::Relaxed);
                    if timed {
                        unsafe { gl::Finish() };
                    }
                    let at = std::time::Instant::now();
                    self.in_game_rect(|c| {
                        c.game.draw(&c.quad);
                        if timed {
                            unsafe { gl::Finish() };
                            crate::pipeline::GAME_NS.fetch_add(at.elapsed().as_nanos() as u64, std::sync::atomic::Ordering::Relaxed);
                        }
                        c.draw_game_bezel();
                    });
                }
                Draw::Blur { amount } => {
                    self.sprites.draw(&items[from..i], &self.quad);
                    self.blur(amount);
                }
                Draw::Shot { tex } => {
                    self.sprites.draw(&items[from..i], &self.quad);
                    if let Some(tex) = self.sprites.source(tex) {
                        self.in_game_rect(|c| c.game.draw_still(tex, &c.quad));
                    }
                }
                _ => continue,
            }
            from = i + 1;
        }
        self.sprites.draw(&items[from..], &self.quad);
    }

    pub fn create_texture(&mut self, w: u32, h: u32, rgba: &[u8]) -> TexId {
        self.sprites.create_texture(w, h, rgba)
    }

    pub fn create_texture_nearest(&mut self, w: u32, h: u32, rgba: &[u8]) -> TexId {
        self.sprites.create_texture_nearest(w, h, rgba)
    }

    pub fn update_texture(&mut self, id: TexId, w: u32, h: u32, rgba: &[u8]) {
        self.sprites.update_texture(id, w, h, rgba);
    }

    pub fn set_blue_light(&mut self, step: u8) {
        self.gain = blue_light_gain(step);
    }

    /// Colour of the whole screen, games and menus alike: 1.0 as drawn, above it richer.
    pub fn set_screen_saturation(&mut self, saturation: f32) {
        self.sat = saturation.clamp(0.0, 6.0);
    }

    pub fn set_dim(&mut self, step: u8) {
        self.dim = dim_gain(step);
    }

    pub fn set_gb_grid(&mut self, grid: Option<crate::GbGrid>) {
        self.game.set_gb_grid(grid);
    }

    pub fn set_screen_effect(&mut self, effect: crate::ScreenEffect) {
        self.game.set_effect(effect);
    }

    pub fn set_tv_lines(&mut self, scanlines: bool, mask: bool) {
        self.game.set_tv_lines(scanlines, mask);
    }

    pub fn set_tv_colors(&mut self, trinitron: bool) {
        self.game.set_tv_colors(trinitron);
    }

    pub fn set_backlight(&mut self, on: bool) {
        self.game.set_backlight(on);
    }

    pub fn set_afterglow(&mut self, keep: u32) {
        self.game.set_afterglow(keep);
    }

    pub fn set_picture(&mut self, rect: [f32; 4]) {
        self.game.set_picture(rect);
    }

    pub fn set_game_bezel(&mut self, tex: Option<TexId>) {
        self.game_bezel = tex;
    }

    pub fn set_sp_frame(&mut self, on: bool) {
        self.sp_frame = on;
    }

    pub fn set_game_fills(&mut self, on: bool) {
        self.game_fills = on;
    }

    fn draw_game_bezel(&mut self) {
        let Some(tex) = self.game_bezel else {
            return;
        };
        let (x, y, w, h) = self.game.frame();
        self.sprites.set_target(Canvas::FRAMED);
        self.sprites.draw(
            &[Draw::Tex {
                x,
                y,
                w,
                h,
                tex,
                alpha: 1.0,
            }],
            &self.quad,
        );
        self.sprites
            .set_target(Canvas::of(self.layout, self.window));
    }

    pub fn set_gb_palette(&mut self, name: Option<&str>) {
        self.game.set_gb_palette(name);
    }

    pub fn set_picture_appearance(&mut self, sample_background: bool, dim: f32) {
        self.game.set_picture_appearance(sample_background, dim);
    }

    pub fn set_lcd_mix(&mut self, scanlines: f32, tint: f32, on_screen_pixels: bool, ink: f32) {
        self.game.set_lcd_mix(scanlines, tint, on_screen_pixels, ink);
    }

    pub fn set_black_edge(&mut self, black: bool) {
        self.game.set_black_edge(black);
    }

    pub fn set_gba_shape(&mut self, on: bool) {
        self.game.set_gba_shape(on);
    }

    pub fn set_sharp_pixels(&mut self, on: bool) {
        self.game.set_sharp_pixels(on);
    }

    /// Screen Calibration on everything drawn: neutral leaves the picture as it is.
    pub fn set_screen_calibration(&mut self, cal: &Calibration) {
        self.cal = *cal;
    }

    pub fn set_pale_opacity(&mut self, opacity: f32) {
        self.game.set_pale_opacity(opacity);
    }

    pub fn set_saturation(&mut self, saturation: f32) {
        self.game.set_saturation(saturation);
    }

    pub fn set_panel(&mut self, panel: Option<[f32; 3]>, tint: [f32; 3]) {
        self.game.set_panel(panel, tint);
    }

    pub fn set_pixel_shadow(&mut self, shadow: [f32; 3]) {
        self.game.set_pixel_shadow(shadow);
    }

    pub fn set_grid_opacity(&mut self, opacity: f32) {
        self.game.set_grid_opacity(opacity);
    }

    pub fn set_pixel_transparency(&mut self, enabled: bool) {
        self.game.set_pixel_transparency(enabled);
    }

    pub fn set_paper(&mut self, size: u32, gray: &[u8]) {
        self.game.set_paper(size, gray);
    }

    pub fn set_lcd_overlay(&mut self, w: u32, h: u32, rgba: &[u8]) {
        self.game.set_lcd_overlay(w, h, rgba);
    }

    pub fn fit(&mut self, window: (u32, u32)) {
        self.window = window;
        // As begin_frame sizes it, so a native frame is not cut back and grown every frame.
        let size = if self.native() {
            window
        } else {
            canvas_size(window)
        };
        self.resize(size);
    }

    fn native(&self) -> bool {
        self.layout == Layout::Native && crate::bezel::framed(self.window)
    }

    fn resize(&mut self, size: (u32, u32)) {
        if size == self.size {
            return;
        }
        let tex = crate::gl::texture(
            size.0,
            size.1,
            gl::NEAREST,
            gl::CLAMP_TO_EDGE,
            gl::RGBA,
            None,
        );
        unsafe {
            gl::BindFramebuffer(gl::FRAMEBUFFER, self.fbo);
            gl::FramebufferTexture2D(
                gl::FRAMEBUFFER,
                gl::COLOR_ATTACHMENT0,
                gl::TEXTURE_2D,
                tex,
                0,
            );
            gl::BindFramebuffer(gl::FRAMEBUFFER, 0);
            gl::DeleteTextures(1, &self.tex);
        }
        self.tex = tex;
        self.size = size;
    }

    pub fn set_overlay_slide(&mut self, t: f32) {
        self.slide = t;
    }

    pub fn set_screen_power(&mut self, t: f32) {
        self.screen = t;
        self.game.set_power(t);
    }

    pub fn set_game_fills_frame(&mut self, on: bool) {
        self.game.set_fills_frame(on);
    }

    pub fn set_game_canvas(&mut self, w: u32, h: u32) {
        self.game.set_canvas(w, h);
    }

    pub fn set_game_source_rect(&mut self, rect: [f32; 4]) {
        self.game.set_source_rect(rect);
    }

    pub fn set_game_tv_native(&mut self, on: bool) {
        self.game.set_tv_native(on);
    }

    pub fn set_game_fills_height(&mut self, on: bool) {
        self.game.set_fills_height(on);
    }

    pub fn set_shake(&mut self, dx: f32) {
        self.shake = dx;
    }

    pub fn frame_size(&self) -> (u32, u32) {
        self.size
    }

    pub fn read_frame(&self) -> Vec<u8> {
        let (w, h) = self.size;
        let stride = w as usize * 4;
        let mut buf = vec![0u8; stride * h as usize];
        unsafe {
            gl::BindFramebuffer(gl::FRAMEBUFFER, self.fbo);
            gl::PixelStorei(gl::PACK_ALIGNMENT, 1);
            gl::ReadPixels(
                0,
                0,
                w as i32,
                h as i32,
                gl::RGBA,
                gl::UNSIGNED_BYTE,
                buf.as_mut_ptr() as *mut std::ffi::c_void,
            );
        }
        let mut top_down = Vec::with_capacity(buf.len());
        for row in buf.chunks_exact(stride).rev() {
            top_down.extend_from_slice(row);
        }
        top_down
    }

    pub fn read_window(&mut self, window: (u32, u32)) -> Vec<u8> {
        let (w, h) = window;
        let tex = crate::gl::texture(w, h, gl::NEAREST, gl::CLAMP_TO_EDGE, gl::RGBA, None);
        let mut fbo = 0;
        unsafe {
            gl::GenFramebuffers(1, &mut fbo);
            gl::BindFramebuffer(gl::FRAMEBUFFER, fbo);
            gl::FramebufferTexture2D(
                gl::FRAMEBUFFER,
                gl::COLOR_ATTACHMENT0,
                gl::TEXTURE_2D,
                tex,
                0,
            );
        }
        self.output(window, fbo);
        let stride = w as usize * 4;
        let mut buf = vec![0u8; stride * h as usize];
        unsafe {
            gl::BindFramebuffer(gl::FRAMEBUFFER, fbo);
            gl::PixelStorei(gl::PACK_ALIGNMENT, 1);
            gl::ReadPixels(
                0,
                0,
                w as i32,
                h as i32,
                gl::RGBA,
                gl::UNSIGNED_BYTE,
                buf.as_mut_ptr() as *mut std::ffi::c_void,
            );
            gl::BindFramebuffer(gl::FRAMEBUFFER, 0);
            gl::DeleteFramebuffers(1, &fbo);
            gl::DeleteTextures(1, &tex);
        }
        buf.chunks_exact(stride).rev().flatten().copied().collect()
    }

    pub fn begin_frame(&mut self, layout: Layout) {
        self.layout = layout;
        let size = if self.native() {
            self.window
        } else {
            canvas_size(self.window)
        };
        self.resize(size);
        self.sprites.set_target(Canvas::of(layout, self.window));
        self.game.set_fbo_scale(
            self.size.0 as f32 / OUT_W as f32,
            self.size.1 as f32 / OUT_H as f32,
        );
        unsafe {
            gl::BindFramebuffer(gl::FRAMEBUFFER, self.fbo);
            gl::Viewport(0, 0, self.size.0 as i32, self.size.1 as i32);
            gl::ClearColor(BACKDROP[0], BACKDROP[1], BACKDROP[2], BACKDROP[3]);
            gl::Clear(gl::COLOR_BUFFER_BIT);
        }
    }

    pub fn set_bezel(&mut self, w: u32, h: u32, rgba: &[u8]) {
        let stride = w as usize * 4;
        let mut bottom_up = Vec::with_capacity(rgba.len());
        for row in rgba.chunks_exact(stride).rev() {
            bottom_up.extend_from_slice(row);
        }
        let tex = crate::gl::texture(
            w,
            h,
            gl::LINEAR,
            gl::CLAMP_TO_EDGE,
            gl::RGBA,
            Some(&bottom_up),
        );
        if let Some(old) = self.bezel.replace(tex) {
            unsafe { gl::DeleteTextures(1, &old) };
        }
    }

    pub fn end_frame(&mut self, window: (u32, u32)) {
        let Some(mut turn) = self.turn.take() else {
            self.output(window, 0);
            return;
        };
        if turn.size != window {
            unsafe {
                if turn.fbo != 0 {
                    gl::DeleteFramebuffers(1, &turn.fbo);
                    gl::DeleteTextures(1, &turn.tex);
                }
                turn.tex = crate::gl::texture(
                    window.0,
                    window.1,
                    gl::NEAREST,
                    gl::CLAMP_TO_EDGE,
                    gl::RGBA,
                    None,
                );
                gl::GenFramebuffers(1, &mut turn.fbo);
                gl::BindFramebuffer(gl::FRAMEBUFFER, turn.fbo);
                gl::FramebufferTexture2D(
                    gl::FRAMEBUFFER,
                    gl::COLOR_ATTACHMENT0,
                    gl::TEXTURE_2D,
                    turn.tex,
                    0,
                );
            }
            turn.size = window;
        }
        self.output(window, turn.fbo);
        unsafe {
            gl::BindFramebuffer(gl::FRAMEBUFFER, 0);
            gl::Viewport(0, 0, turn.panel.0 as i32, turn.panel.1 as i32);
            gl::ClearColor(0.0, 0.0, 0.0, 1.0);
            gl::Clear(gl::COLOR_BUFFER_BIT);
            gl::UseProgram(turn.prog);
            gl::ActiveTexture(gl::TEXTURE0);
            gl::BindTexture(gl::TEXTURE_2D, turn.tex);
        }
        self.quad.draw();
        self.turn = Some(turn);
    }

    fn output(&mut self, window: (u32, u32), target: gl::types::GLuint) {
        unsafe {
            gl::BindFramebuffer(gl::FRAMEBUFFER, target);
            gl::Viewport(0, 0, window.0 as i32, window.1 as i32);
            gl::ClearColor(0.0, 0.0, 0.0, 1.0);
            gl::Clear(gl::COLOR_BUFFER_BIT);
            gl::UseProgram(self.blit);
            gl::ActiveTexture(gl::TEXTURE0);
            let [r, g, b] = self.gain.map(|g| g * self.dim);
            gl::Uniform3f(self.u_gain, r, g, b);
            gl::Uniform1f(self.u_sat, self.sat);
            self.u_cal[0].set(&self.cal, self.sat);
            gl::BindTexture(gl::TEXTURE_2D, self.tex);
        }
        if self.native() {
            let canvas = Canvas::of(Layout::Native, window);
            let dx = (self.shake * window.0 as f32 / canvas.w).round() as i32;
            self.blit_part(
                dx,
                0,
                window.0 as i32,
                window.1 as i32,
                [0.0, 0.0, 1.0, 1.0],
            );
            return;
        }
        let framed = crate::bezel::framed(window);
        let (x, mut y, w, h) = blit_rect(window, self.shake);
        if framed && !self.sp_frame {
            y = (window.1 as i32 - h) / 2;
        }
        self.blit_part(x, y, w, h, [0.0, 0.0, 1.0, 1.0]);
        let Some(bezel) = self
            .bezel
            .filter(|_| framed && self.sp_frame && self.slide > 0.0)
        else {
            return;
        };
        let drop = crate::bezel::lifted_rect(window, self.slide).1;
        unsafe {
            gl::Viewport(0, -drop, window.0 as i32, window.1 as i32);
            gl::UseProgram(self.bezel_prog);
            gl::Uniform3f(self.u_bezel_gain, self.gain[0], self.gain[1], self.gain[2]);
            gl::Uniform1f(self.u_bezel_sat, self.sat);
            self.u_cal[1].set(&self.cal, self.sat);
            gl::Uniform1f(self.u_bezel_alpha, 1.0);
            gl::BindTexture(gl::TEXTURE_2D, bezel);
            gl::Enable(gl::BLEND);
            gl::BlendFunc(gl::SRC_ALPHA, gl::ONE_MINUS_SRC_ALPHA);
        }
        self.quad.draw();
        unsafe { gl::Disable(gl::BLEND) };
    }
}

impl Compositor {
    fn in_game_rect(&mut self, draw: impl FnOnce(&mut Self)) {
        if !self.native() || self.game_fills {
            return draw(self);
        }
        let (w, h) = canvas_size(self.window);
        self.game
            .set_fbo_scale(w as f32 / OUT_W as f32, h as f32 / OUT_H as f32);
        let y = match self.sp_frame {
            true => self.size.1 - h,
            false => (self.size.1 - h) / 2,
        };
        // On a panel wider than 4:3 the game's picture stands in its middle.
        let x = (self.size.0.saturating_sub(w)) / 2;
        self.game.set_origin(x as f32, y as f32);
        unsafe { gl::Viewport(x as i32, y as i32, w as i32, h as i32) };
        draw(self);
        self.game.set_origin(0.0, 0.0);
        self.game.set_fbo_scale(
            self.size.0 as f32 / OUT_W as f32,
            self.size.1 as f32 / OUT_H as f32,
        );
        unsafe { gl::Viewport(0, 0, self.size.0 as i32, self.size.1 as i32) };
    }

    /// What is drawn so far goes soft: copied out of the frame and drawn back through the
    /// blur, `amount` of the way to the softest.
    fn blur(&mut self, amount: f32) {
        if std::env::var("NOBLUR").is_ok() { return; }
        // A negative amount is the print look: the same softness, with the ink spread.
        let ink = if amount < 0.0 { INK_GAIN } else { 0.0 };
        let amount = amount.abs();
        let r = BLUR_PX * amount.clamp(0.0, 1.0) * self.size.0 as f32 / OUT_W as f32;
        if r < 0.3 {
            return;
        }
        unsafe {
            if self.blur_size != self.size {
                if self.blur_tex != 0 {
                    gl::DeleteTextures(1, &self.blur_tex);
                }
                self.blur_tex = crate::gl::texture(self.size.0, self.size.1, gl::LINEAR, gl::CLAMP_TO_EDGE, gl::RGBA, None);
                self.blur_size = self.size;
            }
            gl::ActiveTexture(gl::TEXTURE0);
            gl::BindTexture(gl::TEXTURE_2D, self.blur_tex);
            gl::CopyTexSubImage2D(gl::TEXTURE_2D, 0, 0, 0, 0, 0, self.size.0 as i32, self.size.1 as i32);
            gl::UseProgram(self.blur_prog);
            gl::Uniform1i(crate::gl::uniform_location(self.blur_prog, "u_tex"), 0);
            gl::Uniform4f(crate::gl::uniform_location(self.blur_prog, "u_uv"), 0.0, 0.0, 1.0, 1.0);
            gl::Uniform2f(crate::gl::uniform_location(self.blur_prog, "u_px"), 1.0 / self.size.0 as f32, 1.0 / self.size.1 as f32);
            gl::Uniform1f(crate::gl::uniform_location(self.blur_prog, "u_r"), r);
            let mut off = [0f32; 40];
            for i in 0..20 {
                let f = i as f32;
                let (a, d) = (f * 2.39996, ((f + 0.5) / 20.0).sqrt());
                off[2 * i] = a.cos() * d;
                off[2 * i + 1] = a.sin() * d;
            }
            gl::Uniform2fv(crate::gl::uniform_location(self.blur_prog, "u_off"), 20, off.as_ptr());
            gl::Uniform1f(crate::gl::uniform_location(self.blur_prog, "u_ink"), ink);
            gl::Viewport(0, 0, self.size.0 as i32, self.size.1 as i32);
            gl::Disable(gl::BLEND);
        }
        self.quad.draw();
        unsafe { gl::Enable(gl::BLEND) };
    }

    fn blit_part(&self, x: i32, y: i32, w: i32, h: i32, uv: [f32; 4]) {
        unsafe {
            gl::Viewport(x, y, w, h);
            gl::Uniform4f(self.u_blit_uv, uv[0], uv[1], uv[2], uv[3]);
        }
        self.quad.draw();
    }
}

pub fn canvas_size(window: (u32, u32)) -> (u32, u32) {
    let (_, _, w, h) = blit_rect(window, 0.0);
    let (w, h) = (w.max(1) as u32, h.max(1) as u32);
    if w % OUT_W == 0 && h % OUT_H == 0 && w / OUT_W == h / OUT_H {
        (OUT_W, OUT_H)
    } else {
        (w, h)
    }
}

impl Drop for Compositor {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteFramebuffers(1, &self.fbo);
            gl::DeleteTextures(1, &self.tex);
            gl::DeleteProgram(self.blit);
            gl::DeleteProgram(self.bezel_prog);
            gl::DeleteProgram(self.blur_prog);
            if self.blur_tex != 0 {
                gl::DeleteTextures(1, &self.blur_tex);
            }
            if let Some(tex) = self.bezel {
                gl::DeleteTextures(1, &tex);
            }
            if let Some(turn) = &self.turn {
                gl::DeleteProgram(turn.prog);
                if turn.fbo != 0 {
                    gl::DeleteFramebuffers(1, &turn.fbo);
                    gl::DeleteTextures(1, &turn.tex);
                }
            }
        }
    }
}
