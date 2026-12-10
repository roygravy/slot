use crate::quad::Quad;
use crate::shaders::{SPRITE_FRAG, SPRITE_VERT};
use crate::surface::{GfxError, OUT_H, OUT_W};

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct TexId(usize);

impl TexId {
    /// Plain white: a Slice of it is a flat colour (a bent strip of paper).
    pub const WHITE: TexId = TexId(usize::MAX);
}

#[cfg(feature = "test-support")]
impl TexId {
    pub const fn from_raw(id: usize) -> Self {
        TexId(id)
    }
}

#[derive(Copy, Clone, PartialEq, Debug)]
pub enum Draw {
    Rect {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        colour: [f32; 4],
    },
    Tex {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        tex: TexId,
        alpha: f32,
    },
    Part {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        tex: TexId,
        alpha: f32,
        uv: [f32; 4],
    },
    Turned {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        tex: TexId,
        alpha: f32,
        turn: f32,
    },
    /// A texture multiplied by a colour: white art takes the colour, so one face serves
    /// every theme.
    Tint {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        tex: TexId,
        colour: [f32; 4],
    },
    /// A texture's shape in one flat colour (its alpha times the colour's): a small drop shadow
    /// under text and icons whatever their own ink.
    Shade {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        tex: TexId,
        colour: [f32; 4],
    },
    /// A texture added onto what is below it, as light is: it brightens, never paints over.
    Light {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        tex: TexId,
        alpha: f32,
    },
    /// A texture taken off what is below it (its colour times alpha subtracted): the darks go
    /// to black while the brights keep their colour, as when the house lights go down.
    Dim {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        tex: TexId,
        colour: [f32; 4],
    },
    /// What is below multiplied, channel by channel: by the colour where the (premultiplied)
    /// texture is full, by 1 where it is clear.
    Mul {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        tex: TexId,
        colour: [f32; 4],
    },
    /// A cut of a texture (`uv` = left, top, width, height in 0..1) in a colour, or in one flat
    /// colour like Shade when `flat`: art cut in narrow slices so it can bend with the paper.
    Slice {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        tex: TexId,
        colour: [f32; 4],
        uv: [f32; 4],
        flat: bool,
        /// How much lower its right edge's top stands than its left's, and how much taller
        /// the right edge is: a strip of a bending page, so neighbours meet without a step.
        slant: [f32; 2],
    },
    /// Everything drawn after this, up to the next Tilt, turns by `turn` radians about
    /// (`x`, `y`): the whole booklet swinging in as one sheet. `turn` 0 ends it.
    Tilt {
        turn: f32,
        x: f32,
        y: f32,
    },
    Game,
    Shot {
        tex: TexId,
    },
    /// Everything drawn so far goes out of focus by `amount` (0 sharp, 1 fully soft): what
    /// lies behind the booklet, as a camera pulls focus (Roy 19-nov).
    Blur {
        amount: f32,
    },
}

pub struct Sprites {
    prog: gl::types::GLuint,
    white: gl::types::GLuint,
    textures: Vec<gl::types::GLuint>,
    u_rect: gl::types::GLint,
    u_colour: gl::types::GLint,
    u_turn: gl::types::GLint,
    u_soft: gl::types::GLint,
    u_flat: gl::types::GLint,
    u_slant: gl::types::GLint,
    u_tilt: gl::types::GLint,
    u_target: gl::types::GLint,
    u_src: gl::types::GLint,
}

impl Sprites {
    pub fn new() -> Result<Self, GfxError> {
        let prog = crate::shaders::program(SPRITE_VERT, SPRITE_FRAG)?;
        let white = crate::gl::texture(
            1,
            1,
            gl::NEAREST,
            gl::CLAMP_TO_EDGE,
            gl::RGBA,
            Some(&[255u8; 4]),
        );
        let (u_rect, u_colour, u_turn, u_soft, u_flat, u_slant, u_tilt, u_target, u_src);
        unsafe {
            gl::UseProgram(prog);
            gl::Uniform1i(crate::gl::uniform_location(prog, "u_tex"), 0);
            u_target = crate::gl::uniform_location(prog, "u_target");
            gl::Uniform2f(u_target, OUT_W as f32, OUT_H as f32);
            u_src = crate::gl::uniform_location(prog, "u_src");
            u_rect = crate::gl::uniform_location(prog, "u_rect");
            u_colour = crate::gl::uniform_location(prog, "u_colour");
            u_turn = crate::gl::uniform_location(prog, "u_turn");
            u_soft = crate::gl::uniform_location(prog, "u_soft");
            u_flat = crate::gl::uniform_location(prog, "u_flat");
            u_slant = crate::gl::uniform_location(prog, "u_slant");
            u_tilt = crate::gl::uniform_location(prog, "u_tilt");
        }
        Ok(Sprites {
            prog,
            white,
            textures: Vec::new(),
            u_rect,
            u_colour,
            u_turn,
            u_soft,
            u_flat,
            u_slant,
            u_tilt,
            u_target,
            u_src,
        })
    }

    pub fn set_target(&mut self, canvas: crate::Canvas) {
        unsafe {
            gl::UseProgram(self.prog);
            gl::Uniform2f(self.u_target, canvas.w, canvas.h);
        }
    }

    pub fn create_texture(&mut self, w: u32, h: u32, rgba: &[u8]) -> TexId {
        self.push(w, h, rgba, gl::LINEAR)
    }

    pub fn create_texture_nearest(&mut self, w: u32, h: u32, rgba: &[u8]) -> TexId {
        self.push(w, h, rgba, gl::NEAREST)
    }

    fn push(&mut self, w: u32, h: u32, rgba: &[u8], filter: gl::types::GLenum) -> TexId {
        let tex = crate::gl::texture(w, h, filter, gl::CLAMP_TO_EDGE, gl::RGBA, Some(rgba));
        self.textures.push(tex);
        TexId(self.textures.len() - 1)
    }

    pub fn update_texture(&mut self, id: TexId, w: u32, h: u32, rgba: &[u8]) {
        let Some(tex) = self.textures.get(id.0) else {
            return;
        };
        if rgba.len() < (w * h * 4) as usize {
            return;
        }
        unsafe {
            gl::BindTexture(gl::TEXTURE_2D, *tex);
            gl::PixelStorei(gl::UNPACK_ALIGNMENT, 1);
            gl::TexImage2D(
                gl::TEXTURE_2D,
                0,
                crate::gl::internal_format(gl::RGBA),
                w as i32,
                h as i32,
                0,
                gl::RGBA,
                gl::UNSIGNED_BYTE,
                rgba.as_ptr() as *const std::ffi::c_void,
            );
        }
    }

    pub fn source(&self, id: TexId) -> Option<gl::types::GLuint> {
        self.textures.get(id.0).copied()
    }

    pub fn draw(&self, items: &[Draw], quad: &Quad) {
        unsafe {
            gl::Enable(gl::BLEND);
            gl::BlendFunc(gl::SRC_ALPHA, gl::ONE_MINUS_SRC_ALPHA);
            gl::UseProgram(self.prog);
            gl::ActiveTexture(gl::TEXTURE0);
            gl::Uniform4f(self.u_tilt, 1.0, 0.0, 0.0, 0.0);
        }
        // What the program's uniforms and unit hold now (NaN: unknown).
        struct Last {
            tex: gl::types::GLuint,
            turn: [f32; 2],
            soft: f32,
            slant: [f32; 2],
            flat: f32,
            src: [f32; 4],
            colour: [f32; 4],
        }
        let mut last = Last { tex: u32::MAX, turn: [f32::NAN; 2], soft: f32::NAN, slant: [f32::NAN; 2], flat: f32::NAN, src: [f32::NAN; 4], colour: [f32::NAN; 4] };
        let mut mode = 0u8;
        for item in items {
            let whole = [0.0, 0.0, 1.0, 1.0];
            let want = match item {
                Draw::Light { .. } => 1u8,
                Draw::Dim { .. } => 2,
                Draw::Mul { .. } => 3,
                _ => 0,
            };
            if want != mode {
                mode = want;
                unsafe {
                    match want {
                        1 => {
                            gl::BlendEquation(gl::FUNC_ADD);
                            gl::BlendFunc(gl::SRC_ALPHA, gl::ONE)
                        }
                        2 => {
                            gl::BlendEquation(gl::FUNC_REVERSE_SUBTRACT);
                            gl::BlendFunc(gl::SRC_ALPHA, gl::ONE)
                        }
                        3 => {
                            gl::BlendEquation(gl::FUNC_ADD);
                            gl::BlendFunc(gl::DST_COLOR, gl::ONE_MINUS_SRC_ALPHA)
                        }
                        _ => {
                            gl::BlendEquation(gl::FUNC_ADD);
                            gl::BlendFunc(gl::SRC_ALPHA, gl::ONE_MINUS_SRC_ALPHA)
                        }
                    }
                }
            }
            if let Draw::Tilt { turn, x, y } = *item {
                unsafe { gl::Uniform4f(self.u_tilt, turn.cos(), turn.sin(), x, y) };
                continue;
            }
            let (x, y, w, h, tex, colour, turn, uv) = match *item {
                Draw::Rect { x, y, w, h, colour } => (x, y, w, h, self.white, colour, 0.0, whole),
                Draw::Tex {
                    x,
                    y,
                    w,
                    h,
                    tex,
                    alpha,
                } => match self.textures.get(tex.0) {
                    Some(t) => (x, y, w, h, *t, [1.0, 1.0, 1.0, alpha], 0.0, whole),
                    None => continue,
                },
                Draw::Part {
                    x,
                    y,
                    w,
                    h,
                    tex,
                    alpha,
                    uv,
                } => match self.textures.get(tex.0) {
                    Some(t) => (x, y, w, h, *t, [1.0, 1.0, 1.0, alpha], 0.0, uv),
                    None => continue,
                },
                Draw::Turned {
                    x,
                    y,
                    w,
                    h,
                    tex,
                    alpha,
                    turn,
                } => match self.textures.get(tex.0) {
                    Some(t) => (x, y, w, h, *t, [1.0, 1.0, 1.0, alpha], turn, whole),
                    None => continue,
                },
                Draw::Tint {
                    x,
                    y,
                    w,
                    h,
                    tex,
                    colour,
                } => match self.textures.get(tex.0) {
                    Some(t) => (x, y, w, h, *t, colour, 0.0, whole),
                    None => continue,
                },
                Draw::Shade {
                    x,
                    y,
                    w,
                    h,
                    tex,
                    colour,
                } => match self.textures.get(tex.0) {
                    Some(t) => (x, y, w, h, *t, colour, 0.0, whole),
                    None => continue,
                },
                Draw::Light {
                    x,
                    y,
                    w,
                    h,
                    tex,
                    alpha,
                } => match self.textures.get(tex.0) {
                    Some(t) => (x, y, w, h, *t, [1.0, 1.0, 1.0, alpha], 0.0, whole),
                    None => continue,
                },
                Draw::Dim { x, y, w, h, tex, colour } | Draw::Mul { x, y, w, h, tex, colour } => {
                    match self.textures.get(tex.0) {
                        Some(t) => (x, y, w, h, *t, colour, 0.0, whole),
                        None => continue,
                    }
                }
                Draw::Slice {
                    x,
                    y,
                    w,
                    h,
                    tex,
                    colour,
                    uv,
                    ..
                } => match if tex == TexId::WHITE { Some(&self.white) } else { self.textures.get(tex.0) } {
                    Some(t) => (x, y, w, h, *t, colour, 0.0, uv),
                    None => continue,
                },
                Draw::Game | Draw::Shot { .. } | Draw::Tilt { .. } | Draw::Blur { .. } => continue,
            };
            let (cos, sin) = if turn == 0.0 {
                (1.0, 0.0)
            } else {
                (turn.cos(), turn.sin())
            };
            // Fully transparent: nothing to draw (the soft shadows are many hairlines).
            if colour[3] <= 0.0 {
                continue;
            }
            let slant = match item {
                Draw::Slice { slant, .. } => *slant,
                _ => [0.0, 0.0],
            };
            let flat = matches!(item, Draw::Shade { .. } | Draw::Slice { flat: true, .. }) as u8 as f32;
            let soft = if turn == 0.0 { 0.0 } else { 1.0 };
            // Only what changed since the last item goes to the driver: hundreds of hairlines and
            // slices of one page differ only in rectangle and colour (Roy 27-nov: menu heavy).
            unsafe {
                if last.tex != tex {
                    gl::BindTexture(gl::TEXTURE_2D, tex);
                    last.tex = tex;
                }
                gl::Uniform4f(self.u_rect, x, y, w, h);
                if last.turn != [cos, sin] {
                    gl::Uniform2f(self.u_turn, cos, sin);
                    last.turn = [cos, sin];
                }
                if last.soft != soft {
                    gl::Uniform1f(self.u_soft, soft);
                    last.soft = soft;
                }
                if last.slant != slant {
                    gl::Uniform2f(self.u_slant, slant[0], slant[1]);
                    last.slant = slant;
                }
                if last.flat != flat {
                    gl::Uniform1f(self.u_flat, flat);
                    last.flat = flat;
                }
                if last.src != uv {
                    gl::Uniform4f(self.u_src, uv[0], uv[1], uv[2], uv[3]);
                    last.src = uv;
                }
                if last.colour != colour {
                    gl::Uniform4f(self.u_colour, colour[0], colour[1], colour[2], colour[3]);
                    last.colour = colour;
                }
            }
            quad.draw();
        }
        unsafe {
            gl::BlendEquation(gl::FUNC_ADD);
            gl::BlendFunc(gl::SRC_ALPHA, gl::ONE_MINUS_SRC_ALPHA);
            gl::Disable(gl::BLEND);
        }
    }
}

impl Drop for Sprites {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteTextures(self.textures.len() as i32, self.textures.as_ptr());
            gl::DeleteTextures(1, &self.white);
            gl::DeleteProgram(self.prog);
        }
    }
}
