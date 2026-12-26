use crate::{Btn, Millis, RawEvent};

pub const SELECT_CHORD_MS: Millis = 600;
/// SELECT + a display, state or palette key still counts this long after SELECT went down:
/// SELECT is already with the game, so a slower second key is no loss to it.
pub const SELECT_KEYS_MS: Millis = 1500;

pub const SELECT_TAP_MS: Millis = 50;
pub const MENU_TAP_MS: Millis = 250;
pub const MENU_DOUBLE_TAP_MS: Millis = 350;
pub const MENU_HOLD_MS: Millis = 1000;
pub const FF_DOUBLE_TAP_MS: Millis = 250;
pub const MUTE_CHORD_MS: Millis = 200;
/// Let go of POWER before this and it is a tap: sleep.
pub const POWER_TAP_MS: Millis = 700;
/// Held this long, POWER powers off; the bar counts down from the tap to here.
pub const POWER_HOLD_MS: Millis = 1900;
/// START, SELECT, L1 and R1 held together this long reset the cartridge.

pub const VOLUME_REPEAT_DELAY_MS: Millis = 400;
pub const VOLUME_REPEAT_MS: Millis = 120;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Action {
    GbaDown(Btn),
    GbaUp(Btn),
    ShelfLeft,
    ShelfRight,
    Insert,
    Eject,
    Polaroids,
    SaveState,
    LoadState,
    RewindStart,
    RewindStop,
    FfStart,
    FfStop,
    BrightnessUp,
    BrightnessDown,
    BlueLightUp,
    BlueLightDown,
    /// SELECT + L2 or R2 on the GBA (its palette chord): the GBA between stretched and its own 3:2 shape.
    ScreenShape,
    VolumeUp,
    VolumeDown,
    QuickMenu,
    GameMenu,
    MuteToggle,
    PaletteNext,
    PalettePrev,
    ShaderNext,
    ShaderPrev,
    PowerPress,
    PowerTap,
    PowerHold,
    /// POWER let go after a tap's time but before powering off: nothing happens.
    PowerCancel,
    PowerOff,
    LidClose,
    LidOpen,
    /// VOL+ and POWER together, the iPhone way.
    Screenshot,
    /// START, SELECT, L1 and R1 held: back to power on.
    ResetGame,
}

const RESET_KEYS: u8 = 0b11;

fn reset_bit(b: Btn) -> u8 {
    match b {
        Btn::Start => 1,
        Btn::Select => 2,
        _ => 0,
    }
}

#[derive(Copy, Clone, Default)]
enum Select {
    #[default]
    Idle,
    Held {
        since: Millis,
        chorded: bool,
        sent: Option<Millis>,
    },
    ReleaseDue(Millis),
}

#[derive(Default)]
pub struct Gestures {
    select: Select,
    menu_dpad_display: bool,
    triggers_to_game: bool,
    r2_to_game: bool,
    chord_held: u16,
    menu_down_at: Option<Millis>,
    menu_last_tap: Option<Millis>,
    menu_eject_fired: bool,
    /// When MENU, still held after its eject, ejects again: the Super Game Boy, after the
    /// game that was in it (Roy).
    menu_eject_again: Option<Millis>,
    menu_display_chorded: bool,
    /// A held brightness or temperature chord key repeats: (key, action, down, last sent).
    display_repeat: Option<(u16, Action, Millis, Option<Millis>)>,
    power_down_at: Option<Millis>,
    power_hold_fired: bool,
    vol_up_at: Option<Millis>,
    vol_down_at: Option<Millis>,
    vol_up_ramp: Option<Millis>,
    vol_down_ramp: Option<Millis>,
    mute_fired: bool,
    ff_on: bool,
    ff_latched: bool,
    ff_latching_press: bool,
    r2_refused: bool,
    r2_last_release: Option<Millis>,
    rewinding: bool,
    /// VOL+ and POWER made a screenshot: neither does its own job until both are let go.
    shot_fired: bool,
    /// Which of START, SELECT, L1 and R1 are down, and since when all four.
    reset_held: u8,
    reset_fired: bool,
    /// Both reset keys were down at once since the last of them came up.
    reset_formed: bool,
    /// SELECT + L1 or R1 waits for its release, so a reset can still cancel it.
    state_pending: Option<(u16, Action)>,
}

fn ramp_due(down: Option<Millis>, last: Option<Millis>, now: Millis) -> bool {
    let Some(down) = down else {
        return false;
    };
    if now.saturating_sub(down) < VOLUME_REPEAT_DELAY_MS {
        return false;
    }
    last.is_none_or(|l| now.saturating_sub(l) >= VOLUME_REPEAT_MS)
}

impl Gestures {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_menu_dpad_display(&mut self, enabled: bool) {
        self.menu_dpad_display = enabled;
    }

    /// L2 and R2 are the game's own buttons (the PlayStation's), not rewind and fast-forward.
    pub fn set_triggers_to_game(&mut self, enabled: bool) {
        self.triggers_to_game = enabled;
    }

    /// R2 alone is the game's own button (the Mega Drive's Mode); L2 stays rewind.
    pub fn set_r2_to_game(&mut self, enabled: bool) {
        self.r2_to_game = enabled;
    }

    pub fn ff_latched(&self) -> bool {
        self.ff_latched
    }

    pub fn drop_ff_latch(&mut self) -> Vec<Action> {
        if !self.ff_latched {
            return Vec::new();
        }
        self.ff_clear()
    }

    pub fn feed(&mut self, ev: RawEvent, now: Millis) -> Vec<Action> {
        match ev {
            RawEvent::Down(b) => {
                self.reset_held |= reset_bit(b);
                let mut out = self.down(b, now);
                if self.reset_held == RESET_KEYS && !self.reset_fired {
                    // START + SELECT resets the moment both are down; the game never sees them.
                    self.reset_fired = true;
                    self.reset_formed = true;
                    self.state_pending = None;
                    out.retain(|a| {
                        !matches!(a, Action::GbaDown(Btn::Start) | Action::GbaDown(Btn::Select))
                    });
                    // SELECT's release is no tap for the game, and a START that went down
                    // first is let go before the reset.
                    if b == Btn::Select {
                        if let Select::Held { sent, .. } = &mut self.select {
                            *sent = None;
                        }
                        out.push(Action::GbaUp(Btn::Start));
                    }
                    out.extend(self.mark_chorded());
                    out.push(Action::ResetGame);
                }
                out
            }
            RawEvent::Up(b) => {
                let bit = reset_bit(b);
                if bit != 0 {
                    self.reset_held &= !bit;
                    self.reset_fired = false;
                    if self.reset_held == 0 {
                        self.reset_formed = false;
                    }
                }
                self.up(b, now)
            }
        }
    }

    pub fn tick(&mut self, now: Millis) -> Vec<Action> {
        let mut out = Vec::new();
        if let Select::ReleaseDue(due) = self.select {
            if now >= due {
                self.select = Select::Idle;
                out.push(Action::GbaUp(Btn::Select));
            }
        }
        if let Select::Held {
            since,
            chorded: false,
            sent: None,
        } = self.select
        {
            if now.saturating_sub(since) >= SELECT_CHORD_MS {
                out.extend(self.hand_over_select(now));
            }
        }
        if let Some(d) = self.menu_down_at {
            if !self.menu_eject_fired && now.saturating_sub(d) >= MENU_HOLD_MS {
                self.menu_eject_fired = true;
                self.menu_eject_again = Some(d + 2 * MENU_HOLD_MS);
                out.push(Action::Eject);
            } else if self.menu_eject_fired && self.menu_eject_again.is_some_and(|at| now >= at) {
                self.menu_eject_again = None;
                out.push(Action::Eject);
            }
        }
        if let Some(d) = self.power_down_at {
            if !self.shot_fired && !self.power_hold_fired && now.saturating_sub(d) >= POWER_HOLD_MS {
                self.power_hold_fired = true;
                out.push(Action::PowerHold);
            }
        }
        if let Some((bit, action, down, last)) = self.display_repeat {
            if ramp_due(Some(down), last, now) {
                self.display_repeat = Some((bit, action, down, Some(now)));
                out.push(action);
            }
        }
        if !self.mute_fired && !self.shot_fired {
            if ramp_due(self.vol_up_at, self.vol_up_ramp, now) {
                self.vol_up_ramp = Some(now);
                out.push(Action::VolumeUp);
            }
            if ramp_due(self.vol_down_at, self.vol_down_ramp, now) {
                self.vol_down_ramp = Some(now);
                out.push(Action::VolumeDown);
            }
        }
        out
    }

    fn down(&mut self, b: Btn, now: Millis) -> Vec<Action> {
        if let Some((bit, action)) = self.menu_display_chord(b) {
            self.menu_display_chorded = true;
            self.menu_down_at = None;
            self.menu_last_tap = None;
            self.menu_eject_fired = false;
            self.chord_held |= bit;
            self.display_repeat = Some((bit, action, now, None));
            return vec![action];
        }
        if let (true, Some((bit, action))) = (self.chording_for(now, SELECT_KEYS_MS), chord(b)) {
            let mut out = self.mark_chorded();
            self.chord_held |= bit;
            if bit <= 8 {
                self.display_repeat = Some((bit, action, now, None));
            }
            if matches!(action, Action::SaveState | Action::LoadState) {
                if !self.reset_formed {
                    self.state_pending = Some((bit, action));
                }
                return out;
            }
            out.push(action);
            return out;
        }
        match b {
            Btn::Select => self.select_down(now),
            Btn::Menu => self.menu_down(now),
            Btn::Power => {
                self.power_down_at = Some(now);
                self.power_hold_fired = false;
                if self.vol_up_at.is_some() {
                    self.shot_fired = true;
                    return vec![Action::Screenshot];
                }
                vec![Action::PowerPress]
            }
            Btn::VolUp if self.power_down_at.is_some() && !self.power_hold_fired => {
                self.vol_up_at = Some(now);
                self.vol_up_ramp = None;
                self.shot_fired = true;
                vec![Action::Screenshot]
            }
            Btn::Lid => vec![Action::LidClose],
            Btn::VolUp | Btn::VolDown => self.volume_press(b, now),
            Btn::L2 if !self.triggers_to_game => self.rewind_start(),
            Btn::R2 if !self.triggers_to_game && !self.r2_to_game => self.ff_down(now),
            _ => {
                let mut out = self.hand_over_select(now);
                out.push(Action::GbaDown(b));
                out
            }
        }
    }

    fn up(&mut self, b: Btn, now: Millis) -> Vec<Action> {
        if let Some((bit, _)) = chord(b) {
            if self.chord_held & bit != 0 {
                self.chord_held &= !bit;
                if self.display_repeat.is_some_and(|(k, ..)| k == bit) {
                    self.display_repeat = None;
                }
                return match self.state_pending {
                    Some((pending, action)) if pending == bit => {
                        self.state_pending = None;
                        vec![action]
                    }
                    _ => Vec::new(),
                };
            }
        }
        match b {
            Btn::Select => self.select_up(now),
            Btn::Menu => self.menu_up(now),
            Btn::Power => self.power_up(now),
            Btn::Lid => vec![Action::LidOpen],
            Btn::VolUp | Btn::VolDown => self.volume_release(b),
            Btn::L2 if !self.triggers_to_game => self.rewind_stop(),
            Btn::R2 if !self.triggers_to_game && !self.r2_to_game => self.ff_up(now),
            _ => vec![Action::GbaUp(b)],
        }
    }

    fn chording(&self, now: Millis) -> bool {
        self.chording_for(now, SELECT_CHORD_MS)
    }

    fn chording_for(&self, now: Millis, window: Millis) -> bool {
        match self.select {
            Select::Held { since, chorded, .. } => chorded || now.saturating_sub(since) < window,
            _ => false,
        }
    }

    /// A combination formed: SELECT was already handed to the game, so let it go again.
    fn mark_chorded(&mut self) -> Vec<Action> {
        match &mut self.select {
            Select::Held { chorded, sent, .. } if !*chorded => {
                *chorded = true;
                if sent.take().is_some() {
                    return vec![Action::GbaUp(Btn::Select)];
                }
                Vec::new()
            }
            _ => Vec::new(),
        }
    }

    fn select_down(&mut self, now: Millis) -> Vec<Action> {
        let mut out = Vec::new();
        if matches!(self.select, Select::ReleaseDue(_)) {
            out.push(Action::GbaUp(Btn::Select));
        }
        if !matches!(self.select, Select::Held { .. }) {
            // Straight to the game; a combination taking it back costs a short blip.
            self.select = Select::Held {
                since: now,
                chorded: false,
                sent: Some(now),
            };
            out.push(Action::GbaDown(Btn::Select));
        }
        out
    }

    fn hand_over_select(&mut self, now: Millis) -> Vec<Action> {
        match &mut self.select {
            Select::Held {
                chorded: false,
                sent: sent @ None,
                ..
            } => {
                *sent = Some(now);
                vec![Action::GbaDown(Btn::Select)]
            }
            _ => Vec::new(),
        }
    }

    fn select_up(&mut self, now: Millis) -> Vec<Action> {
        let Select::Held { chorded, sent, .. } = std::mem::take(&mut self.select) else {
            return Vec::new();
        };
        match (sent, chorded) {
            (Some(at), _) if now.saturating_sub(at) >= SELECT_TAP_MS => {
                vec![Action::GbaUp(Btn::Select)]
            }
            (Some(at), _) => {
                self.select = Select::ReleaseDue(at + SELECT_TAP_MS);
                Vec::new()
            }
            (None, true) => Vec::new(),
            (None, false) => {
                self.select = Select::ReleaseDue(now + SELECT_TAP_MS);
                vec![Action::GbaDown(Btn::Select)]
            }
        }
    }

    fn menu_down(&mut self, now: Millis) -> Vec<Action> {
        self.menu_display_chorded = false;
        if self.chording(now) {
            let mut out = self.mark_chorded();
            self.menu_down_at = None;
            self.menu_last_tap = None;
            out.push(Action::GameMenu);
            return out;
        }
        if let Some(tap) = self.menu_last_tap {
            if now.saturating_sub(tap) <= MENU_DOUBLE_TAP_MS {
                self.menu_last_tap = None;
                self.menu_down_at = None;
                return vec![Action::Polaroids];
            }
        }
        self.menu_down_at = Some(now);
        self.menu_eject_fired = false;
        Vec::new()
    }

    fn menu_up(&mut self, now: Millis) -> Vec<Action> {
        if self.menu_display_chorded {
            self.menu_display_chorded = false;
            self.menu_down_at = None;
            self.menu_eject_fired = false;
            return Vec::new();
        }
        let Some(d) = self.menu_down_at.take() else {
            return Vec::new();
        };
        let ejected = self.menu_eject_fired;
        self.menu_eject_fired = false;
        let tapped = !ejected && now.saturating_sub(d) < MENU_TAP_MS;
        self.menu_last_tap = tapped.then_some(now);
        match tapped {
            true => vec![Action::QuickMenu],
            false => Vec::new(),
        }
    }

    fn power_up(&mut self, now: Millis) -> Vec<Action> {
        let held = self.power_hold_fired;
        let tap = self
            .power_down_at
            .is_some_and(|d| now.saturating_sub(d) < POWER_TAP_MS);
        self.power_down_at = None;
        self.power_hold_fired = false;
        if self.shot_fired {
            self.shot_fired = self.vol_up_at.is_some();
            return Vec::new();
        }
        vec![if held {
            Action::PowerOff
        } else if tap {
            Action::PowerTap
        } else {
            Action::PowerCancel
        }]
    }

    fn volume_press(&mut self, b: Btn, now: Millis) -> Vec<Action> {
        let (mine, other, action) = match b {
            Btn::VolUp => (&mut self.vol_up_at, self.vol_down_at, Action::VolumeUp),
            _ => (&mut self.vol_down_at, self.vol_up_at, Action::VolumeDown),
        };
        *mine = Some(now);
        match b {
            Btn::VolUp => self.vol_up_ramp = None,
            _ => self.vol_down_ramp = None,
        }
        let mut out = vec![action];
        let paired = other.is_some_and(|t| now.abs_diff(t) <= MUTE_CHORD_MS);
        if paired && !self.mute_fired {
            self.mute_fired = true;
            out.push(Action::MuteToggle);
        }
        out
    }

    fn volume_release(&mut self, b: Btn) -> Vec<Action> {
        match b {
            Btn::VolUp => (self.vol_up_at, self.vol_up_ramp) = (None, None),
            _ => (self.vol_down_at, self.vol_down_ramp) = (None, None),
        }
        if self.vol_up_at.is_none() && self.vol_down_at.is_none() {
            self.mute_fired = false;
        }
        if self.vol_up_at.is_none() && self.power_down_at.is_none() {
            self.shot_fired = false;
        }
        Vec::new()
    }

    fn rewind_start(&mut self) -> Vec<Action> {
        if self.rewinding {
            return Vec::new();
        }
        let mut out = Vec::new();
        out.extend(self.ff_clear());
        self.rewinding = true;
        out.push(Action::RewindStart);
        out
    }

    fn rewind_stop(&mut self) -> Vec<Action> {
        if !self.rewinding {
            return Vec::new();
        }
        self.rewinding = false;
        vec![Action::RewindStop]
    }

    fn ff_down(&mut self, now: Millis) -> Vec<Action> {
        if self.rewinding {
            self.r2_refused = true;
            return Vec::new();
        }
        if self.ff_latched {
            self.ff_latching_press = false;
        } else {
            let double = self
                .r2_last_release
                .is_some_and(|rel| now.saturating_sub(rel) <= FF_DOUBLE_TAP_MS);
            self.ff_latched = double;
            self.ff_latching_press = double;
        }
        if self.ff_on {
            return Vec::new();
        }
        self.ff_on = true;
        vec![Action::FfStart]
    }

    fn ff_up(&mut self, now: Millis) -> Vec<Action> {
        if std::mem::take(&mut self.r2_refused) {
            return Vec::new();
        }
        self.r2_last_release = Some(now);
        if self.ff_latching_press {
            self.ff_latching_press = false;
            return Vec::new();
        }
        self.ff_clear()
    }

    fn ff_clear(&mut self) -> Vec<Action> {
        self.ff_latched = false;
        self.ff_latching_press = false;
        if !self.ff_on {
            return Vec::new();
        }
        self.ff_on = false;
        vec![Action::FfStop]
    }
}

impl Gestures {
    fn menu_display_chord(&self, b: Btn) -> Option<(u16, Action)> {
        if self.menu_eject_fired || (self.menu_down_at.is_none() && !self.menu_display_chorded) {
            return None;
        }
        match b {
            _ if self.menu_dpad_display => display_chord(b),
            _ => None,
        }
    }
}

fn display_chord(b: Btn) -> Option<(u16, Action)> {
    Some(match b {
        Btn::Up => (1, Action::BrightnessUp),
        Btn::Down => (2, Action::BrightnessDown),
        Btn::Left => (4, Action::BlueLightDown),
        Btn::Right => (8, Action::BlueLightUp),
        _ => return None,
    })
}

fn chord(b: Btn) -> Option<(u16, Action)> {
    Some(match b {
        Btn::Up | Btn::Down | Btn::Left | Btn::Right => display_chord(b)?,
        Btn::L1 => (16, Action::LoadState),
        Btn::R1 => (32, Action::SaveState),
        Btn::L2 => (128, Action::PalettePrev),
        Btn::R2 => (256, Action::PaletteNext),
        Btn::B => (1024, Action::ShaderPrev),
        Btn::VolUp => (2048, Action::MuteToggle),
        Btn::VolDown => (4096, Action::MuteToggle),
        _ => return None,
    })
}
