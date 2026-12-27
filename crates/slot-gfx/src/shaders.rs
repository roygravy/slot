use crate::surface::GfxError;

const VERT_PREAMBLE: &str = "#version 330 core\n#define attribute in\n#define varying out\n";

const FRAG_PREAMBLE: &str = "#version 330 core\n#define varying in\n\
                             #define texture2D texture\nout vec4 FRAG_COLOR;\n";

const VERT_PREAMBLE_ES: &str = "";
const FRAG_PREAMBLE_ES: &str = "#define FRAG_COLOR gl_FragColor\n";

pub fn program(vert: &str, frag: &str) -> Result<gl::types::GLuint, GfxError> {
    let (vp, fp) = match crate::gl::es() {
        true => (VERT_PREAMBLE_ES, FRAG_PREAMBLE_ES),
        false => (VERT_PREAMBLE, FRAG_PREAMBLE),
    };
    crate::gl::program(&format!("{vp}{vert}"), &format!("{fp}{frag}"))
}

pub const RECT_VERT: &str = r#"
attribute vec2 a_pos;
uniform vec4 u_rect;
uniform vec2 u_target;
varying vec2 v_uv;
void main() {
    v_uv = a_pos;
    vec2 p = (u_rect.xy + a_pos * u_rect.zw) / u_target;
    gl_Position = vec4(p.x * 2.0 - 1.0, 1.0 - p.y * 2.0, 0.0, 1.0);
}
"#;

pub const SPRITE_VERT: &str = r#"
attribute vec2 a_pos;
uniform vec4 u_rect;
uniform vec2 u_target;
uniform vec2 u_turn;
uniform vec4 u_src;
uniform float u_soft;
uniform vec2 u_slant;
uniform vec4 u_tilt;
varying vec2 v_uv;
varying vec4 v_edge;
void main() {
    // A turned sprite grows a pixel on each side so its edge can fade out smoothly instead of
    // stepping along the pixel grid (Roy: the swaying Game Boy pak looked jagged).
    vec2 size = u_rect.zw;
    vec2 px = a_pos * (size + 2.0 * u_soft) - u_soft;
    v_uv = u_src.xy + (px / size) * u_src.zw;
    v_edge = vec4(px, size - px);
    vec2 mid = size * 0.5;
    vec2 local = px - mid;
    vec2 turned = vec2(u_turn.x * local.x - u_turn.y * local.y,
                       u_turn.y * local.x + u_turn.x * local.y);
    vec2 q = u_rect.xy + mid + turned;
    // A slanted strip: its right edge stands lower and taller by u_slant.
    q.y += a_pos.x * u_slant.x + a_pos.x * a_pos.y * u_slant.y;
    // The whole manual swinging in: turned about one pivot (cos, sin, pivot).
    vec2 r = q - u_tilt.zw;
    q = u_tilt.zw + vec2(u_tilt.x * r.x - u_tilt.y * r.y, u_tilt.y * r.x + u_tilt.x * r.y);
    vec2 p = q / u_target;
    gl_Position = vec4(p.x * 2.0 - 1.0, 1.0 - p.y * 2.0, 0.0, 1.0);
}
"#;

pub const GAME_FRAG: &str = r#"
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
uniform sampler2D u_game;
uniform sampler2D u_game_soft;
uniform sampler2D u_lin;
uniform sampler2D u_paper;
uniform sampler2D u_lcd_overlay;
uniform vec2 u_src;
uniform vec2 u_output_size;
uniform vec2 u_lcd_overlay_size;
uniform vec4 u_uv;
uniform float u_bright;
#ifndef K_MODE
uniform float u_mode;
#endif
uniform float u_paper_size;
uniform vec2 u_origin;
uniform vec4 u_rect;
uniform vec2 u_fbo;
uniform vec4 u_pic;
uniform vec3 u_bg;
uniform float u_picture_dim;
uniform vec3 u_shadow;
uniform vec3 u_tint;
uniform float u_saturation;
uniform float u_pale_opacity;
#ifndef K_PANEL
uniform float u_panel_fixed;
#endif
#ifndef K_EDGE
uniform float u_black_edge;
#endif
#ifndef K_SHARP
uniform float u_sharp;
#endif
uniform vec3 u_lcd_mix;
uniform float u_grid_opacity;
#ifndef K_PT
uniform float u_pixel_transparency;
#endif
#ifndef K_PTM
uniform float u_pt_mode;
#endif
uniform vec2 u_tv;
// The Game Boy's own grid, per palette: the curve from panel to darkest dot; the darkest
// shade's luma, the scale from there, the middle's bend and a line's share of a dot; the
// shadow's reach, spread, strength and how much of it a dot hides.
uniform vec3 u_gb_a;
uniform vec3 u_gb_b;
uniform vec3 u_gb_c;
uniform vec4 u_gb_dark;
uniform vec4 u_gb_drop;
uniform mat3 u_tv_colors;
#ifndef K_LIGHT
uniform float u_backlight;
#endif
#ifndef SHADOW_SOFT
#define SHADOW_SOFT u_shadow.z
#endif
varying vec2 v_uv;
const vec3 offsets = vec3(3.141592654) * vec3(1.0 / 2.0, 1.0 / 2.0 - 2.0 / 3.0, 1.0 / 2.0 - 4.0 / 3.0);
const float TV_SCANLINE = 0.72;
const float TV_MASK = 0.18;
const float BACKLIGHT_GLOW = 0.30;
const float BACKLIGHT_CENTRE = 0.06;
const vec3 luma_coeff = vec3(0.2126, 0.7152, 0.0722);
vec2 grid_band(vec2 x) {
    return floor(x) / 3.0 + min(fract(x), vec2(1.0 / 3.0));
}
// How much of [x0, x1] falls on the band [a, b) of a pattern that repeats every 1.
float band_cover(float x0, float x1, float a, float b) {
    float sum = 0.0;
    for (int k = -1; k <= 1; k++) {
        float o = float(k);
        sum += max(0.0, min(x1, b + o) - max(x0, a + o));
    }
    return sum;
}
// How much of a dot-sized square round a spot lies on the picture: 1 on it, 0 clear of it,
// the share in between along its edges.
float on_picture(vec2 spot) {
    vec2 side = clamp(0.5 + min(spot - u_pic.xy, u_pic.zw - spot) * u_src, 0.0, 1.0);
    return side.x * side.y;
}
float dot_weight(vec2 f, vec2 o, float bloom) {
    return exp(-4.0 * length(f - (o + vec2(0.5))) * bloom);
}
// How dark one of the Game Boy palette's shades is: 0 for bare panel, 1 for the darkest.
float gb_dark(vec3 shade) {
    float d = clamp(1.0 - (dot(shade, luma_coeff) - u_gb_dark.x) * u_gb_dark.y, 0.0, 1.0);
    return d + u_gb_dark.z * d * (1.0 - d);
}
void main() {
    vec2 uv = u_uv.xy + v_uv * u_uv.zw;
    vec2 f = fract(uv * u_src);
    vec2 px = max((u_rect.zw * u_fbo) / (u_uv.zw * u_src), vec2(1.0));
    vec2 d = fract(uv * u_src) - 0.5;
    vec2 span = 0.5 - 0.5 / px;
    vec2 sharp = (floor(uv * u_src) + (d - clamp(d, -span, span)) * px + 0.5) / u_src;
    vec3 c = vec3(0.0);
    // 2: a TV console's Sharp Pixels, the texture smooth-filtered: the same blend in one read.
    if (u_sharp < 0.5 || u_sharp > 1.5) {
        c = texture2D(u_game, sharp).rgb;
    }
    // A TV console's picture is evened out too, before its lines, mask and glow.
    if (u_sharp > 0.5 && u_sharp < 1.5) {
        // Sharp Shimmerless: scaled by no whole number, a screen pixel on the line between two
        // of the game's takes each in the share it covers, so every pixel shows the same size.
        // The game's texture is nearest, so the blend of the four round it is done here.
        // The four stay inside the picture: past its edge the texture is black, which drew a
        // thin dark line along the right and bottom (and top and left) edges.
        vec2 p = sharp * u_src - 0.5;
        vec2 i0 = floor(p);
        vec2 t = p - i0;
        vec2 lo = floor(u_pic.xy * u_src + 0.001);
        vec2 hi = max(ceil(u_pic.zw * u_src - 0.001) - 1.0, lo);
        vec3 a = texture2D(u_game, (clamp(i0, lo, hi) + 0.5) / u_src).rgb;
        vec3 b = texture2D(u_game, (clamp(i0 + vec2(1.0, 0.0), lo, hi) + 0.5) / u_src).rgb;
        vec3 e = texture2D(u_game, (clamp(i0 + vec2(0.0, 1.0), lo, hi) + 0.5) / u_src).rgb;
        vec3 g = texture2D(u_game, (clamp(i0 + 1.0, lo, hi) + 0.5) / u_src).rgb;
        c = mix(mix(a, b, t.x), mix(e, g, t.x), t.y);
    }
    vec4 lcd = vec4(0.0);
    float dark = 0.0;
    bool inside = all(greaterThanEqual(uv, u_pic.xy)) && all(lessThan(uv, u_pic.zw));
    if (!inside) {
        c = u_black_edge > 0.5 ? vec3(0.0) : u_bg;
    } else if (u_mode > 6.5) {
        // The Game Boy's grid. One smooth read: a dot, or on a line the mean of the dots on
        // either side of it. How dark that is (0 the panel, 1 the darkest shade) picks its
        // colour from a curve; a line is thinner than a dot, and where two cross the panel shows.
        vec2 hp = 0.5 / px;
        vec2 edge = clamp((grid_band(f + hp) - grid_band(f - hp)) / (2.0 * hp), 0.0, 1.0);
        vec2 at = clamp((floor(uv * u_src) + 0.5 - 0.5 * edge) / u_src, u_pic.xy + 0.5 / u_src, u_pic.zw - 0.5 / u_src);
        dark = gb_dark(texture2D(u_game_soft, at).rgb);
        dark *= (1.0 - (1.0 - u_gb_dark.w) * max(edge.x, edge.y)) * (1.0 - min(edge.x, edge.y));
        c = u_bg + dark * (u_gb_a + dark * (u_gb_b + dark * u_gb_c));
    } else if (u_mode > 5.5) {
        // A TV's picture: the console's pixels as they are, every other screen line a little
        // darker, and a faint slot mask over them. Worked in linear light, but only the
        // darkening of a line needs it (how bright the pixel is); the rest is a plain
        // multiplication, which in the screen's levels is a multiplication by its 1/2.2 root.
        vec2 screen_px = floor(gl_FragCoord.xy / u_fbo);
        float k = 1.0;
        if (u_tv.x > 0.5 && mod(screen_px.y, 2.0) > 0.5) {
            // c^2.2 from a 256-entry table (read smooth-filtered, three bytes of precision).
            vec3 ci = c * (255.0 / 256.0) + 0.5 / 256.0;
            const vec3 unpack = vec3(1.0, 1.0 / 255.0, 1.0 / 65025.0);
            vec3 lin = vec3(
                dot(texture2D(u_lin, vec2(ci.r, 0.5)).rgb, unpack),
                dot(texture2D(u_lin, vec2(ci.g, 0.5)).rgb, unpack),
                dot(texture2D(u_lin, vec2(ci.b, 0.5)).rgb, unpack));
            float luma = dot(lin, luma_coeff);
            k = pow(mix(TV_SCANLINE, 1.0, luma * 0.5), 1.0 / 2.2);
        }
        if (u_tv.y > 0.5) {
            float cell = mod(screen_px.x + floor(screen_px.y / 2.0) * 1.5, 3.0);
            // (1 - TV_MASK) and (1 + 2 TV_MASK), each to the power 1/2.2.
            vec3 mask = vec3(cell < 1.0 ? 1.0 : 0.0, cell >= 1.0 && cell < 2.0 ? 1.0 : 0.0, cell >= 2.0 ? 1.0 : 0.0);
            c *= mix(vec3(0.9137438740312401), vec3(1.150004404781619), mask);
        }
        c = clamp(c * k, 0.0, 1.0);
    } else if (u_mode > 4.5) {
        // Across a panel wider than 4:3 the stripes keep to the screen's own pixels, three
        // to a cell, past the overlay's 640 columns too, rather than being stretched.
        vec2 screen_px = floor(gl_FragCoord.xy / u_fbo.y);
        vec2 overlay_px = floor(screen_px * u_lcd_overlay_size / u_output_size);
        if (overlay_px.x > u_lcd_overlay_size.x - 2.0) {
            overlay_px.x = 3.0 + mod(overlay_px.x, 3.0);
        }

        vec2 overlay_uv = (overlay_px + 0.5) / u_lcd_overlay_size;
        // Only a screen with no fixed panel takes the overlay (the GBA's and the GBC's draw their
        // own stripes): the read is left out where nothing uses it.
        if (u_panel_fixed < 0.5) {
            lcd = texture2D(u_lcd_overlay, overlay_uv);
        }
        if (u_panel_fixed > 0.5) {
            // The GBC's LCD, drawn on its own pixels (three screen pixels each way): a solid
            // red, green and blue line down each pixel, and a faint dark line under every row.
            // On the GBA, which is not scaled a whole number of times, the cells follow the
            // screen's own pixels instead, three to a cell.
            // Each screen pixel takes the stripes it covers, so a picture scaled by no whole
            // number, full screen, keeps the colours it has at three times.
            vec3 stripe;
            float dark;
            if (u_lcd_mix.z > 0.5) {
                vec2 cell = mod(screen_px, 3.0);
                stripe = cell.x < 0.5 ? vec3(1.0, 0.0, 0.0) : (cell.x < 1.5 ? vec3(0.0, 1.0, 0.0) : vec3(0.0, 0.0, 1.0));
                dark = cell.y > 1.5 ? 1.0 : 0.0;
            } else {
                vec2 w = 0.5 / px;
                vec2 lo = f - w;
                vec2 hi = f + w;
                stripe = vec3(
                    band_cover(lo.x, hi.x, 0.0, 1.0 / 3.0),
                    band_cover(lo.x, hi.x, 1.0 / 3.0, 2.0 / 3.0),
                    band_cover(lo.x, hi.x, 2.0 / 3.0, 1.0)) / (2.0 * w.x);
                dark = band_cover(lo.y, hi.y, 2.0 / 3.0, 1.0) / (2.0 * w.y);
            }
            // The stripes half as strong on black as on white: bright on black they flickered
            // as the device moved (Roy). The same on the GBA and the GBC.
            float stripes = u_lcd_mix.y * mix(0.5, 1.0, clamp(dot(c, luma_coeff), 0.0, 1.0));
            c = mix(c, stripe, stripes);
            c = mix(c, vec3(0.0), u_lcd_mix.x * dark);
            if (u_lcd_mix.z < 0.5) {
                // The GBC's black, greyer the less light falls on its unlit panel.
                vec3 ink = u_lcd_mix.z * vec3(1.0, 1.04, 1.15);
                c = ink + (1.0 - ink) * c;
            }
        } else {
            c = mix(c, lcd.rgb, lcd.a * 0.45);
        }
    } else if (u_mode > 3.5) {
        c = pow(c, vec3(1.05));
        vec2 d = abs(f - 0.5);
        float x2 = max(d.x, d.y);
        x2 = x2 * x2;
        float x4 = x2 * x2;
        float w = 48.0 * (x4 - (8.0 / 3.0) * x4 * x2);
        w = w * (w + (1.0 - w) * 0.65) * 0.65;
        float luma = dot(c, luma_coeff);
        w = w * luma;
        c = mix(c, vec3(1.0), w);
        vec3 bg = vec3(texture2D(u_paper, (floor(gl_FragCoord.xy - u_origin) + 0.5) / u_paper_size).r) * c;
        c = mix(c, bg, dot(c, luma_coeff));
    } else if (u_mode > 2.5) {
        float bloom = mix(1.05, 0.95, dot(c, vec3(0.30, 0.59, 0.11)));
        float mid = dot_weight(f, vec2(0.0), bloom);
        float sum = 0.0;
        for (int j = -1; j <= 1; j++) {
            for (int i = -1; i <= 1; i++) {
                sum += dot_weight(f, vec2(float(i), float(j)), bloom);
            }
        }
        c = mix(c, mix(1.2 * c * mid, c * sum, 0.85), 0.85);
    } else if (u_mode > 1.5) {
        vec2 hp = 0.5 * u_uv.zw * u_src / (u_rect.zw * u_fbo);
        vec2 edge = (grid_band(f + hp) - grid_band(f - hp)) / (2.0 * hp);
        float line = clamp(max(edge.x, edge.y), 0.0, 1.0);
        c = mix(c, u_bg, line * u_grid_opacity);
    } else if (u_mode > 0.5) {
        vec2 angle = f * 6.283185307;
        float yfactor = (16.0 + sin(angle.y)) / 17.0;
        vec3 xfactors = (4.0 + sin(angle.x + offsets)) / 5.0;
        c *= yfactor * xfactors;
    }
    if (u_mode > 6.5 && u_black_edge < 0.5) {
        // The soft shadow of the dots up and to the left, on the panel round the picture too:
        // the same four smooth reads as Pixel Transparency's.
        vec2 caster = uv - u_gb_drop.x / u_src;
        vec2 h = u_gb_drop.y / u_src;
        vec2 lo = u_pic.xy + 0.5 / u_src;
        vec2 hi = u_pic.zw - 0.5 / u_src;
        vec3 over = texture2D(u_game_soft, clamp(caster - h, lo, hi)).rgb;
        over += texture2D(u_game_soft, clamp(caster + vec2(h.x, -h.y), lo, hi)).rgb;
        over += texture2D(u_game_soft, clamp(caster + vec2(-h.x, h.y), lo, hi)).rgb;
        over += texture2D(u_game_soft, clamp(caster + h, lo, hi)).rgb;
        float shade = gb_dark(over * 0.25) * on_picture(caster);
        // A dot in front of the shadow hides most of it.
        c *= 1.0 - shade * u_gb_drop.z * (1.0 - u_gb_drop.w * dark);
    }
    if (inside && u_mode < 6.5) {
        // A TV's decoder: the console's own colours, or a Trinitron's (identity on handhelds).
        c = max(u_tv_colors * c, 0.0);
        c *= 1.0 - u_picture_dim;
        // How vivid the screen shows colour: a little less than the raw colours on a GBA.
        c = mix(vec3(dot(c, luma_coeff)), c, u_saturation);
        // A reflective panel: the brighter each channel, the more it takes the panel's tone.
        c *= mix(vec3(1.0), u_tint, clamp(c, 0.0, 1.0));
    }
    if (inside && u_pixel_transparency > 0.5) {
        mediump vec3 panel = (u_mode > 4.5 && u_panel_fixed < 0.5) ? lcd.rgb : u_bg;
        mediump float luma = clamp(dot(c, luma_coeff), 0.0, 1.0);
        mediump float ink = 1.0 - smoothstep(0.05, 0.88, luma);
        mediump float opacity = mix(u_pale_opacity, 0.97, ink);
        c = mix(panel, c, opacity);

        vec2 texel = vec2(1.0 / u_src.x, 1.0 / u_src.y);
        vec2 edge_distance = min((uv - u_pic.xy) / texel, (u_pic.zw - uv) / texel);
        bool away_from_edge = all(greaterThan(edge_distance, vec2(1.0)));
        if (u_pt_mode < 0.5 || u_pt_mode > 1.5) {
        vec2 shadow_uv = sharp - texel;
        float spread = u_shadow.y;
        mediump float shadow_luma;
        mediump vec3 shadow_rgb = vec3(0.0);
        if (SHADOW_SOFT > 0.5 && u_pt_mode > 1.5 && u_pt_mode < 2.5) {
            shadow_rgb = texture2D(u_game, uv - texel * 0.85).rgb;
            shadow_luma = dot(shadow_rgb, luma_coeff);
        } else if (SHADOW_SOFT > 0.5) {
            // Soft: a small blur over the pixel up and to the left, edges fading out. Four
            // smooth-filtered taps half a spread out make the same 1-2-1 blur as nine sharp
            // ones a spread out, at less than half the cost (nine made GBA games slow, Roy).
            vec2 soft_uv = uv - texel * 0.85;
            vec2 h = texel * spread * 0.5;
            // Only the game's own pixels cast shadows: never sample past its picture.
            vec2 lo = u_pic.xy + texel * 0.5;
            vec2 hi = u_pic.zw - texel * 0.5;
            shadow_rgb = texture2D(u_game_soft, clamp(soft_uv + vec2(-h.x, -h.y), lo, hi)).rgb;
            shadow_rgb += texture2D(u_game_soft, clamp(soft_uv + vec2(h.x, -h.y), lo, hi)).rgb;
            shadow_rgb += texture2D(u_game_soft, clamp(soft_uv + vec2(-h.x, h.y), lo, hi)).rgb;
            shadow_rgb += texture2D(u_game_soft, clamp(soft_uv + h, lo, hi)).rgb;
            shadow_rgb *= 0.25;
            shadow_luma = dot(shadow_rgb, luma_coeff);
        } else {
            shadow_luma = dot(texture2D(u_game, shadow_uv).rgb, luma_coeff) * 0.60;
            shadow_luma += dot(texture2D(u_game, shadow_uv - vec2(texel.x * spread, 0.0)).rgb, luma_coeff) * 0.10;
            shadow_luma += dot(texture2D(u_game, shadow_uv + vec2(texel.x * spread, 0.0)).rgb, luma_coeff) * 0.10;
            shadow_luma += dot(texture2D(u_game, shadow_uv - vec2(0.0, texel.y * spread)).rgb, luma_coeff) * 0.10;
            shadow_luma += dot(texture2D(u_game, shadow_uv + vec2(0.0, texel.y * spread)).rgb, luma_coeff) * 0.10;
        }
        mediump float shadow_ink = 1.0 - smoothstep(0.05, 0.45, shadow_luma);
        mediump float exposed_panel = smoothstep(0.08, 0.70, luma);
        if (SHADOW_SOFT > 0.5) {
            // The whole LCD lets light through: every pixel darker than the spot its shadow
            // falls on casts one, a coloured pixel as well as a black one, the darker the more.
            mediump float here = dot(texture2D(u_game, sharp).rgb, luma_coeff);
            shadow_ink = smoothstep(0.0, 0.6, here - shadow_luma);
            exposed_panel = 1.0;
        }
        mediump float shadow = away_from_edge ? shadow_ink * exposed_panel * u_shadow.x : 0.0;
        // Light through a coloured pixel is coloured: its shadow is a darker shade of it.
        mediump vec3 shade = SHADOW_SOFT > 0.5 ? shadow_rgb * 0.5 : vec3(0.0);
        c = mix(c, c * shade, shadow);
        }
    }
    if (u_black_edge < 0.5 && u_backlight > 0.5) {
        // The Light's backlight shines through the LCD: the light round each pixel spills
        // over the dark ones, and the middle of the screen is a little brighter.
        vec2 texel = vec2(1.0 / u_src.x, 1.0 / u_src.y);
        vec3 glow = vec3(0.0);
        for (int j = -1; j <= 1; j++) {
            for (int i = -1; i <= 1; i++) {
                vec2 at = uv + vec2(float(i), float(j)) * texel * 1.5;
                bool on = all(greaterThanEqual(at, u_pic.xy)) && all(lessThan(at, u_pic.zw));
                glow += (on ? texture2D(u_game, at).rgb : u_bg) / 9.0;
            }
        }
        c = 1.0 - (1.0 - c) * (1.0 - glow * BACKLIGHT_GLOW);
        // A soft falloff that never clips: no ring where a channel reached white, and no
        // edge where the circle ended (Roy 19-nov).
        vec2 r = (v_uv - 0.5) * 2.0;
        float centre = BACKLIGHT_CENTRE * exp(-1.6 * dot(r, r));
        c = 1.0 - (1.0 - c) * (1.0 - centre);
    }
    FRAG_COLOR = vec4(c * u_bright, 1.0);
}
"#;

pub const SPRITE_FRAG: &str = r#"
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
uniform sampler2D u_tex;
uniform vec4 u_colour;
uniform float u_soft;
uniform float u_flat;
varying vec2 v_uv;
varying vec4 v_edge;
void main() {
    vec4 c = texture2D(u_tex, v_uv) * u_colour;
    if (u_flat > 0.5) {
        c = vec4(u_colour.rgb, texture2D(u_tex, v_uv).a * u_colour.a);
    }
    if (u_soft > 0.0) {
        float d = min(min(v_edge.x, v_edge.z), min(v_edge.y, v_edge.w));
        c.a *= clamp(d + 0.5, 0.0, 1.0);
    }
    FRAG_COLOR = c;
}
"#;

pub const BLIT_VERT: &str = r#"
attribute vec2 a_pos;
uniform vec4 u_uv;
varying vec2 v_uv;
void main() {
    v_uv = u_uv.xy + a_pos * u_uv.zw;
    gl_Position = vec4(a_pos * 2.0 - 1.0, 0.0, 1.0);
}
"#;

/// Out of focus: a golden-angle spiral of smooth taps round each pixel, `u_r` pixels wide.
pub const BLUR_FRAG: &str = r#"
precision mediump float;
uniform sampler2D u_tex;
uniform vec2 u_px;
uniform float u_r;
uniform float u_ink;
// The 20 sample offsets on the unit disc (a sunflower spiral), worked out once on the CPU
// instead of 20 sin, cos and sqrt for every pixel.
uniform vec2 u_off[20];
varying vec2 v_uv;
void main() {
    vec3 c = texture2D(u_tex, v_uv).rgb;
    vec2 k = u_r * u_px;
    for (int i = 0; i < 20; i++) {
        c += texture2D(u_tex, v_uv + u_off[i] * k).rgb;
    }
    c /= 21.0;
    // Print: the ink spreads, so the soft edge of dark letters turns darker (dot gain).
    c = pow(c, vec3(1.0 + u_ink));
    FRAG_COLOR = vec4(c, 1.0);
}
"#;

pub const TURN_VERT: &str = r#"
attribute vec2 a_pos;
uniform float u_ccw;
varying vec2 v_uv;
void main() {
    vec2 cw = vec2(1.0 - a_pos.y, a_pos.x);
    vec2 ccw = vec2(a_pos.y, 1.0 - a_pos.x);
    v_uv = mix(cw, ccw, u_ccw);
    gl_Position = vec4(a_pos * 2.0 - 1.0, 0.0, 1.0);
}
"#;

pub const BLIT_FRAG: &str = r#"
precision mediump float;
uniform sampler2D u_tex;
uniform vec3 u_gain;
uniform float u_sat;
varying vec2 v_uv;
// The whole screen's colour: 1.0 as the picture came. More colour stops short of a channel's
// end, softly, so bright reds and blues keep their shading instead of clipping flat.
vec3 colour(vec3 c, float s) {
    float l = dot(c, vec3(0.2126, 0.7152, 0.0722));
    vec3 d = c - l;
    if (s > 1.0) {
        // Each channel eases into its own edge, so a smooth ramp stays smooth.
        vec3 r = max(mix(vec3(l), vec3(1.0 - l), step(0.0, d)), 0.001);
        vec3 u = abs(d) * s / r;
        float u0 = 1.0 / s;
        vec3 v = clamp((u - u0) / (s - u0), 0.0, 1.0);
        vec3 h = mix(u, u0 + (1.0 - u0) * (1.0 - pow(1.0 - v, vec3(s + 1.0))), step(u0, u));
        return clamp(l + sign(d) * h * r, 0.0, 1.0);
    }
    return clamp(l + d * s, 0.0, 1.0);
}
// Screen Calibration, worked out here per pixel rather than in the display engine's 8-bit
// table, which ran neighbouring tones together in smooth gradients (Roy 2026-11-18): each
// channel's curve, contrast on the middle and light tones, then the white point.
uniform vec3 u_cal_gain;
uniform vec3 u_cal_gamma;
uniform float u_contrast;
uniform float u_dither;
// Fine noise per pixel, 0 to 1, the same every frame.
float noise() {
#ifdef GL_FRAGMENT_PRECISION_HIGH
    highp vec2 p = gl_FragCoord.xy;
    return fract(52.9829189 * fract(dot(p, vec2(0.06711056, 0.00583715))));
#else
    return 0.5;
#endif
}
// Half a step of noise on the way in as well: more colour, contrast or a steeper curve pull
// the picture's 256 tones apart, and a gradient's one-tone steps became bands of two or three
// (Roy 2026-11-21). Spread before they are pulled apart, the steps stay invisible.
vec3 deband(vec3 c) {
    if (u_dither <= 0.0) return c;
    return c + (noise() - 0.5) / 255.0 * u_dither;
}
vec3 calibrate(vec3 c) {
    c = pow(clamp(c, 0.0, 1.0), u_cal_gamma);
    vec3 u = max((c - 0.2) / 0.8, 0.0);
    c += u_contrast * 5.0 * u * u * (1.0 - c) * (1.0 - c);
    c *= u_cal_gain;
    // Half a step of fine noise on the way out: the in-between tones the 8-bit panel cannot
    // show come back as a mix of the two around them.
    if (u_dither <= 0.0) return c;
    return c + (fract(noise() + 0.5) - 0.5) / 255.0 * u_dither;
}
void main() {
    vec3 c = colour(deband(texture2D(u_tex, v_uv).rgb), u_sat);
    FRAG_COLOR = vec4(calibrate(c * u_gain), 1.0);
}
"#;

pub const BEZEL_FRAG: &str = r#"
precision mediump float;
uniform sampler2D u_tex;
uniform vec3 u_gain;
uniform float u_alpha;
uniform float u_sat;
varying vec2 v_uv;
// The whole screen's colour: 1.0 as the picture came. More colour stops short of a channel's
// end, softly, so bright reds and blues keep their shading instead of clipping flat.
vec3 colour(vec3 c, float s) {
    float l = dot(c, vec3(0.2126, 0.7152, 0.0722));
    vec3 d = c - l;
    if (s > 1.0) {
        // Each channel eases into its own edge, so a smooth ramp stays smooth.
        vec3 r = max(mix(vec3(l), vec3(1.0 - l), step(0.0, d)), 0.001);
        vec3 u = abs(d) * s / r;
        float u0 = 1.0 / s;
        vec3 v = clamp((u - u0) / (s - u0), 0.0, 1.0);
        vec3 h = mix(u, u0 + (1.0 - u0) * (1.0 - pow(1.0 - v, vec3(s + 1.0))), step(u0, u));
        return clamp(l + sign(d) * h * r, 0.0, 1.0);
    }
    return clamp(l + d * s, 0.0, 1.0);
}
// Screen Calibration, worked out here per pixel rather than in the display engine's 8-bit
// table, which ran neighbouring tones together in smooth gradients (Roy 2026-11-18): each
// channel's curve, contrast on the middle and light tones, then the white point.
uniform vec3 u_cal_gain;
uniform vec3 u_cal_gamma;
uniform float u_contrast;
uniform float u_dither;
// Fine noise per pixel, 0 to 1, the same every frame.
float noise() {
#ifdef GL_FRAGMENT_PRECISION_HIGH
    highp vec2 p = gl_FragCoord.xy;
    return fract(52.9829189 * fract(dot(p, vec2(0.06711056, 0.00583715))));
#else
    return 0.5;
#endif
}
// Half a step of noise on the way in as well: more colour, contrast or a steeper curve pull
// the picture's 256 tones apart, and a gradient's one-tone steps became bands of two or three
// (Roy 2026-11-21). Spread before they are pulled apart, the steps stay invisible.
vec3 deband(vec3 c) {
    if (u_dither <= 0.0) return c;
    return c + (noise() - 0.5) / 255.0 * u_dither;
}
vec3 calibrate(vec3 c) {
    c = pow(clamp(c, 0.0, 1.0), u_cal_gamma);
    vec3 u = max((c - 0.2) / 0.8, 0.0);
    c += u_contrast * 5.0 * u * u * (1.0 - c) * (1.0 - c);
    c *= u_cal_gain;
    // Half a step of fine noise on the way out: the in-between tones the 8-bit panel cannot
    // show come back as a mix of the two around them.
    if (u_dither <= 0.0) return c;
    return c + (fract(noise() + 0.5) - 0.5) / 255.0 * u_dither;
}
void main() {
    vec4 c = texture2D(u_tex, v_uv);
    vec3 rgb = colour(deband(c.rgb), u_sat);
    FRAG_COLOR = vec4(calibrate(rgb * u_gain), c.a * u_alpha);
}
"#;
