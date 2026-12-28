use slot_gfx::{Canvas, Draw, TexId, OUT_H};
use slot_store::{BLUE_LIGHT_MAX, BRIGHTNESS_MAX, DIM_MAX, VOLUME_MAX};

use crate::icon::{icon_box, SUN_STEPS};
use crate::toast::toast_rect;
use crate::{Badge, Icon, Toast};

pub type Millis = u64;

pub const HUD_MS: Millis = 1500;
const FADE_MS: Millis = 250;
const PULSE_MS: Millis = 500;

pub const PLATE_H: f32 = 40.0;
pub(crate) const PLATE: [f32; 4] = [0.0, 0.0, 0.0, 0.72];
pub const ALARM_BAND_H: f32 = 120.0;
const ALARM_BRIGHT: [f32; 4] = [0.82, 0.10, 0.10, 0.94];
const ALARM_DIM: [f32; 4] = [0.40, 0.03, 0.03, 0.94];

pub const HUD_ICON_PX: f32 = 24.0;
pub const HUD_INK: [u8; 3] = [0xf5, 0xf2, 0xef];

pub const FOOTER_INK: [u8; 3] = [0xff, 0xff, 0xff];
pub const FOOTER_INK_LIGHT: [u8; 3] = [0x00, 0x00, 0x00];

pub fn footer_ink(light: bool) -> [u8; 3] {
    if light {
        FOOTER_INK_LIGHT
    } else {
        FOOTER_INK
    }
}
const ICON_GAP: f32 = 10.0;

const BADGE_MARGIN: f32 = 12.0;

pub fn badge_at(canvas: Canvas, w: f32, h: f32) -> (f32, f32) {
    (canvas.w - BADGE_MARGIN - w, (PLATE_H - h) / 2.0)
}

const BAR_W: f32 = 320.0;
const BAR_H: f32 = 6.0;
const BAR_Y: f32 = (PLATE_H - BAR_H) / 2.0;
pub(crate) const TRACK: [f32; 4] = [1.0, 1.0, 1.0, 0.18];
pub(crate) const FILL: [f32; 4] = [
    HUD_INK[0] as f32 / 255.0,
    HUD_INK[1] as f32 / 255.0,
    HUD_INK[2] as f32 / 255.0,
    1.0,
];

#[derive(Copy, Clone, Default, PartialEq, Eq, Debug)]
pub enum HudKind {
    #[default]
    Brightness,
    BlueLight,
    Volume,
    Rewind,
    /// POWER held: the bar fills towards powering off.
    Power,
}

impl HudKind {
    pub fn icon(self, value: u8, muted: bool, headphones: bool) -> Icon {
        match self {
            HudKind::Brightness => Icon::Brightness,
            HudKind::BlueLight => Icon::BlueLight,
            HudKind::Volume if headphones && muted => Icon::HeadphonesMuted,
            HudKind::Volume if headphones => Icon::Headphones,
            HudKind::Volume if muted => Icon::VolumeMuted,
            HudKind::Volume if value == 0 => Icon::VolumeZero,
            HudKind::Volume => Icon::Volume,
            HudKind::Rewind => Icon::Rewind,
            HudKind::Power => Icon::Power,
        }
    }

    fn max(self) -> u8 {
        match self {
            HudKind::Brightness => BRIGHTNESS_MAX + DIM_MAX,
            HudKind::BlueLight => BLUE_LIGHT_MAX,
            HudKind::Volume => VOLUME_MAX,
            HudKind::Rewind | HudKind::Power => 100,
        }
    }
}

#[derive(Copy, Clone, Default, PartialEq, Eq, Debug)]
pub enum FfState {
    #[default]
    Off,
    Held,
    Latched,
}

pub fn ff_badge(state: FfState) -> Option<Icon> {
    match state {
        FfState::Off => None,
        FfState::Held => Some(Icon::FastForward),
        FfState::Latched => Some(Icon::FastForwardLatched),
    }
}

pub const LINK_HOST_INK: [u8; 3] = [0x8a, 0x74, 0xcf];
pub const LINK_JOIN_INK: [u8; 3] = [0xb2, 0xb2, 0xb8];

#[derive(Copy, Clone, Default, PartialEq, Eq, Debug)]
pub enum LinkBadge {
    #[default]
    Off,
    Hosting,
    Joined,
    HostingLost,
    JoinedLost,
}

impl LinkBadge {
    pub const FACES: [LinkBadge; 4] = [
        LinkBadge::Hosting,
        LinkBadge::Joined,
        LinkBadge::HostingLost,
        LinkBadge::JoinedLost,
    ];

    pub fn face_index(self) -> Option<usize> {
        LinkBadge::FACES.iter().position(|b| *b == self)
    }

    pub fn badge(self) -> Option<Badge> {
        match self {
            LinkBadge::Off => None,
            LinkBadge::Hosting | LinkBadge::Joined => Some(Badge::Link),
            LinkBadge::HostingLost | LinkBadge::JoinedLost => Some(Badge::LinkBroken),
        }
    }

    pub fn colour(self) -> Option<[u8; 3]> {
        match self {
            LinkBadge::Off => None,
            LinkBadge::Hosting | LinkBadge::HostingLost => Some(LINK_HOST_INK),
            LinkBadge::Joined | LinkBadge::JoinedLost => Some(LINK_JOIN_INK),
        }
    }
}

#[derive(Default)]
pub struct Hud {
    pub kind: HudKind,
    pub value: u8,
    pub shown_at: Option<Millis>,
    held: bool,
    muted: bool,
    headphones: bool,
    ff: FfState,
    said: Option<(Toast, Millis)>,
    /// Notices that came while another one was still up, and when each one starts.
    waiting: Vec<(Toast, Millis)>,
    alarm: Option<Millis>,
    icons: Vec<TexId>,
    toasts: Vec<TexId>,
    /// Each toast face's size, for the strip.
    toast_sizes: Vec<(u32, u32)>,
    link: LinkBadge,
    link_faces: Vec<TexId>,
}

impl Hud {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_icons(&mut self, icons: Vec<TexId>) {
        self.icons = icons;
    }

    pub fn set_toasts(&mut self, toasts: Vec<TexId>) {
        self.toasts = toasts;
    }

    pub fn set_toast_sizes(&mut self, sizes: Vec<(u32, u32)>) {
        self.toast_sizes = sizes;
    }

    pub fn toast_tex(&self, toast: Toast) -> Option<TexId> {
        self.toasts.get(toast.index()).copied()
    }

    pub fn toast(&mut self, toast: Toast, now: Millis) {
        if toast.queued() {
            // Notices of the Wi-Fi/Manager kind wait their turn instead of replacing each other.
            let busy_until = self
                .waiting
                .last()
                .map(|(_, at)| at + HUD_MS)
                .or_else(|| match self.said {
                    Some((said, at)) if said.queued() && now.saturating_sub(at) < HUD_MS => Some(at + HUD_MS),
                    _ => None,
                });
            if let Some(start) = busy_until {
                let same = self.said.is_some_and(|(t, _)| t == toast) || self.waiting.iter().any(|(t, _)| *t == toast);
                if !same && self.waiting.len() < 4 {
                    self.waiting.push((toast, start));
                }
                return;
            }
        } else {
            // A direct toast goes up at once; the waiting notices follow it, none lost.
            for (i, (_, at)) in self.waiting.iter_mut().enumerate() {
                *at = (*at).max(now + HUD_MS * (i as Millis + 1));
            }
        }
        self.said = Some((toast, now));
    }

    /// The next waiting notice goes up once the one before it is through.
    pub fn tick(&mut self, now: Millis) {
        while self.waiting.first().is_some_and(|(_, at)| *at <= now) {
            let (toast, at) = self.waiting.remove(0);
            self.said = Some((toast, at));
        }
    }

    pub fn set_alarm(&mut self, on: bool, now: Millis) {
        self.alarm = match (on, self.alarm) {
            (true, Some(since)) => Some(since),
            (true, None) => Some(now),
            (false, _) => None,
        };
    }

    pub fn alarmed(&self) -> bool {
        self.alarm.is_some()
    }

    pub fn toast_visible(&self, now: Millis) -> bool {
        self.toast_alpha(now) > 0.0
    }

    /// The last toast and when it was said, shown or not.
    pub fn said_at(&self) -> Option<(Toast, Millis)> {
        self.said
    }

    pub fn said(&self, now: Millis) -> Option<Toast> {
        self.toast_visible(now)
            .then(|| self.said.map(|(t, _)| t))
            .flatten()
    }

    pub fn show(&mut self, kind: HudKind, value: u8, muted: bool, now: Millis) {
        self.kind = kind;
        self.value = value;
        self.muted = muted;
        self.shown_at = Some(now);
        self.held = matches!(kind, HudKind::Rewind | HudKind::Power);
    }

    pub fn release_power(&mut self) {
        if self.kind == HudKind::Power {
            self.shown_at = None;
            self.held = false;
        }
    }

    pub fn release_rewind(&mut self) {
        if self.kind == HudKind::Rewind {
            self.shown_at = None;
        }
        self.held = false;
    }

    pub fn glyph(&self) -> Icon {
        self.kind.icon(self.value, self.muted, self.headphones)
    }

    pub fn set_headphones(&mut self, on: bool) {
        self.headphones = on;
    }

    pub fn badge(&self) -> Option<Icon> {
        ff_badge(self.ff)
    }

    pub fn set_ff(&mut self, ff: FfState) {
        self.ff = ff;
    }

    pub fn set_link(&mut self, badge: LinkBadge) {
        self.link = badge;
    }

    pub fn link(&self) -> LinkBadge {
        self.link
    }

    pub fn set_link_faces(&mut self, faces: Vec<TexId>) {
        self.link_faces = faces;
    }

    pub fn visible(&self, now: Millis) -> bool {
        self.alpha(now) > 0.0
    }

    pub fn draw(&self, canvas: Canvas, now: Millis, out: &mut Vec<Draw>) {
        self.draw_with(canvas, now, out, true);
    }

    /// Like `draw`, with `toasts` false the toast bar is left out (the console paints it itself).
    pub fn draw_with(&self, canvas: Canvas, now: Millis, out: &mut Vec<Draw>, toasts: bool) {
        self.draw_inner(canvas, now, out, toasts, false);
    }

    /// Over the game's own picture: the rewind bar and the fast-forward badge are the console's
    /// marks (Roy 8-dec), so they are left out here.
    pub fn draw_over_game(&self, canvas: Canvas, now: Millis, out: &mut Vec<Draw>, toasts: bool) {
        self.draw_inner(canvas, now, out, toasts, true);
    }

    /// How far the rewind has gone (0..=100) while the button is held.
    pub fn rewind_fill(&self) -> Option<u8> {
        (self.kind == HudKind::Rewind && self.held && self.shown_at.is_some()).then_some(self.value.min(100))
    }

    pub fn ff(&self) -> FfState {
        self.ff
    }

    fn draw_inner(&self, canvas: Canvas, now: Millis, out: &mut Vec<Draw>, toasts: bool, console: bool) {
        let alpha = match console && self.kind == HudKind::Rewind {
            true => 0.0,
            false => self.alpha(now),
        };
        let toast = if toasts { self.toast_alpha(now) } else { 0.0 };
        if alpha > 0.0 || toast > 0.0 {
            // The power-off countdown runs along the bottom, clear of the banners on top.
            let top = match toast > 0.0 || self.kind != HudKind::Power {
                true => 0.0,
                false => canvas.h - PLATE_H,
            };
            out.push(Draw::Rect {
                x: 0.0,
                y: top,
                w: canvas.w,
                h: PLATE_H,
                // A toast's bar is solid black: nothing under it shows through its words.
                colour: match toast > 0.0 {
                    true => faded([0.0, 0.0, 0.0, 1.0], toast),
                    false => faded(PLATE, alpha),
                },
            });
            if toast > 0.0 {
                self.draw_toast(canvas, now, out);
            } else {
                self.draw_bar(canvas, top, alpha, out);
            }
        }
        let link = self
            .link
            .face_index()
            .and_then(|i| self.link_faces.get(i).copied());
        let ff = ff_badge(self.ff).and_then(|i| self.icons.get(i.index()).copied()).filter(|_| !console);
        if let Some(tex) = link.or(ff) {
            self.place_badge(canvas, tex, out);
        }
        if let Some(since) = self.alarm {
            self.draw_alarm(canvas, now.saturating_sub(since), out);
        }
    }

    fn draw_bar(&self, canvas: Canvas, top: f32, alpha: f32, out: &mut Vec<Draw>) {
        let x = canvas.centred(BAR_W);
        if let Some(tex) = self.icon() {
            let (w, h) = icon_box(HUD_ICON_PX);
            out.push(Draw::Tex {
                x: x - ICON_GAP - w as f32,
                y: top + (PLATE_H - h as f32) / 2.0,
                w: w as f32,
                h: h as f32,
                tex,
                alpha,
            });
        }
        // Round ends, the empty part see-through (Roy 2026-11-12, ui2).
        pill(x, top + BAR_Y, BAR_W, BAR_H, faded(TRACK, alpha), out);
        let fill = BAR_W * self.fraction();
        if fill > 0.0 {
            pill(x, top + BAR_Y, fill.max(BAR_H), BAR_H, faded(FILL, alpha), out);
        }
    }

    fn place_badge(&self, canvas: Canvas, tex: TexId, out: &mut Vec<Draw>) {
        let (w, h) = icon_box(HUD_ICON_PX);
        let (w, h) = (w as f32, h as f32);
        let (x, y) = badge_at(canvas, w, h);
        out.push(Draw::Tex {
            x,
            y,
            w,
            h,
            tex,
            alpha: 1.0,
        });
    }

    fn draw_alarm(&self, canvas: Canvas, age: Millis, out: &mut Vec<Draw>) {
        out.push(Draw::Rect {
            x: 0.0,
            y: (OUT_H as f32 - ALARM_BAND_H) / 2.0,
            w: canvas.w,
            h: ALARM_BAND_H,
            colour: pulse(age),
        });
        let alarm = Toast::CardUnwritable;
        let Some(tex) = self.toasts.get(alarm.index()).copied() else {
            return;
        };
        let (x, y, w, h) = toast_rect(canvas, alarm);
        out.push(Draw::Tex {
            x,
            y,
            w,
            h,
            tex,
            alpha: 1.0,
        });
    }

    fn draw_toast(&self, canvas: Canvas, now: Millis, out: &mut Vec<Draw>) {
        let alpha = self.toast_alpha(now);
        if alpha <= 0.0 {
            return;
        }
        let Some(tex) = self
            .said
            .and_then(|(t, _)| self.toasts.get(t.index()))
            .copied()
        else {
            return;
        };
        let Some((said, shown)) = self.said else {
            return;
        };
        let (x, y, w, h) = toast_rect(canvas, said);
        let _ = shown;
        out.push(Draw::Tex { x, y, w, h, tex, alpha });
    }

    fn icon(&self) -> Option<TexId> {
        // Brightness and Temperature: the rays grow with the level; the faces follow the other icons.
        let first = match self.kind {
            HudKind::Brightness => Some(Icon::ALL.len()),
            HudKind::BlueLight => Some(Icon::ALL.len() + SUN_STEPS),
            _ => None,
        };
        if let Some(first) = first {
            let top = usize::from(self.kind.max()).max(1);
            let k = (usize::from(self.value) * (SUN_STEPS - 1) + top / 2) / top;
            if let Some(tex) = self.icons.get(first + k) {
                return Some(*tex);
            }
        }
        self.icons.get(self.glyph().index()).copied()
    }

    fn fraction(&self) -> f32 {
        let max = self.kind.max();
        if max == 0 {
            return 0.0;
        }
        self.value.min(max) as f32 / max as f32
    }

    fn alpha(&self, now: Millis) -> f32 {
        let Some(shown) = self.shown_at else {
            return 0.0;
        };
        if self.held {
            return 1.0;
        }
        fade(shown, now)
    }

    fn toast_alpha(&self, now: Millis) -> f32 {
        match self.said {
            Some((_, shown)) => fade(shown, now),
            None => 0.0,
        }
    }
}

fn fade(shown: Millis, now: Millis) -> f32 {
    let age = now.saturating_sub(shown);
    if age >= HUD_MS {
        return 0.0;
    }
    ((HUD_MS - age) as f32 / FADE_MS as f32).min(1.0)
}

fn pulse(age: Millis) -> [f32; 4] {
    let phase = (age % PULSE_MS) as f32 / PULSE_MS as f32;
    let t = 0.5 + 0.5 * (phase * std::f32::consts::TAU).cos();
    std::array::from_fn(|i| ALARM_DIM[i] + (ALARM_BRIGHT[i] - ALARM_DIM[i]) * t)
}

fn faded(colour: [f32; 4], alpha: f32) -> [f32; 4] {
    [colour[0], colour[1], colour[2], colour[3] * alpha]
}

/// A bar with round ends, from flat rects: each row inset to the ends' circle, its edge pixel
/// faded by how much of it the circle covers.
pub(crate) fn pill(x: f32, y: f32, w: f32, h: f32, colour: [f32; 4], out: &mut Vec<Draw>) {
    let r = h / 2.0;
    for row in 0..h.round() as i32 {
        let dy = row as f32 + 0.5 - r;
        let inset = r - (r * r - dy * dy).max(0.0).sqrt();
        let full = inset.ceil();
        let edge = full - inset;
        let y = y + row as f32;
        out.push(Draw::Rect {
            x: x + full,
            y,
            w: (w - 2.0 * full).max(0.0),
            h: 1.0,
            colour,
        });
        if edge > 0.01 && full >= 1.0 {
            let c = [colour[0], colour[1], colour[2], colour[3] * edge];
            for ex in [x + full - 1.0, x + w - full] {
                out.push(Draw::Rect { x: ex, y, w: 1.0, h: 1.0, colour: c });
            }
        }
    }
}
