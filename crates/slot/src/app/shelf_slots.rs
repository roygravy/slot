use super::*;

impl App {
    pub(super) fn draw_shelf_footer(&self, out: &mut Vec<Draw>) {
        draw_footer(
            self.canvas(),
            self.battery,
            self.battery_percent,
            self.bolt,
            self.shelf_clock,
            self.wifi_shown(self.wifi),
            footer_ink(self.slot_light()),
            out,
        );
    }

    /// The Super Game Boy just went in: the camera closes in on it until its top is the slot
    /// band, the SNES and the clock passing out of the picture under it, and the Game Boy shelf
    /// comes down into place. No fades: the camera only moves (Roy).
    pub(super) fn draw_sgb_zoom(&self, u: f32, gb_shelf: usize, out: &mut Vec<Draw>) {
        // The camera takes the first three quarters, as it always did; the Super Game Boy 2's
        // cart fades into its band only once the band stands in place, over the last quarter.
        let clear = self.sgb_two();
        let v = if clear { (u / SGB_CAMERA_PART).min(1.0) } else { u };
        let come = ease(((v - 0.4) / 0.6).clamp(0.0, 1.0));
        let fade = if clear { u } else { v };
        self.draw_sgb_camera(ease(v), come, fade, gb_shelf, out)
    }

    /// The camera `e` of the way from the SNES to the Super Game Boy's top, the Game Boy shelf
    /// `come` of the way down into place, the sharp band showing from `u` 0.55 on.
    pub(super) fn draw_sgb_camera(&self, e: f32, come: f32, u: f32, gb_shelf: usize, out: &mut Vec<Draw>) {
        self.draw_background(out);
        let (Some(model), Some(sets)) = (self.sgb_model(), self.slot_sets.as_ref()) else {
            return;
        };
        let canvas = self.canvas();
        let a = slot_ui::sgb_seated_rect(model.mould(), canvas);
        let b = slot_ui::sgb_band_rect(model, canvas);
        // The SGB grows evenly on the way, and the camera follows it there.
        let k = (b.2 / a.2).powf(e);
        let (x, y) = (a.0 + (b.0 - a.0) * e, a.1 + (b.1 - a.1) * e);
        let (dx, dy) = (x - k * a.0, y - k * a.1);
        // The Game Boy shelf comes down from above over the second half.
        if come > 0.0 {
            slot_ui::set_sgb_band(true);
            // Cart by cart, the outer ones first, as on a shelf change (Roy).
            self.shelves[gb_shelf]
                .1
                .draw_row_coming_down(canvas, come, out);
        }
        // The SNES around it, the SGB standing in its slot, the clock: all under the camera.
        slot_ui::set_sgb_band(false);
        let snes = Some(match self.originals() {
            true => sets[12 + orig_kind(Platform::Snes)],
            false => sets[3 * 2 + usize::from(self.light())],
        });
        let snes_from = out.len();
        slot_ui::draw_slot_part(canvas, snes, false, out);
        let face = self
            .shelves
            .iter()
            .filter(|(r, _)| *r == Rack::Of(Platform::Snes))
            .find_map(|(_, s)| s.find(slot_store::SGB_STEM))
            .and_then(|(_, face)| face);
        // The clear Super Game Boy 2 zooms in as its cart, whole, and only over the last frames
        // does the sharp band fade in on top of it (Roy). Its face goes in the very last ones,
        // once the band covers it, so the two clear plastics never show through each other.
        let clear = model == slot_ui::SgbModel::Sgb2;
        let sharp = match clear {
            true => ((u - SGB_CAMERA_PART) / (1.0 - SGB_CAMERA_PART)).clamp(0.0, 1.0),
            false => ease(((u - 0.35) / 0.55).clamp(0.0, 1.0)),
        };
        // The face goes out exactly as the band comes in: while the band is not yet whole, the
        // two clear plastics would add up to a flash if the face stayed (Roy).
        // Drawn under a band at `sharp`, the face fades so that the two together keep the clear
        // plastic's own cover all the way: a plain crossfade lets it thin out halfway, a blink
        // to more see-through just as the band lands (Roy). COVER is about what both let through.
        const COVER: f32 = 0.7;
        let face_alpha = match clear {
            true => ((1.0 - (1.0 - COVER) / (1.0 - COVER * sharp)) / COVER).clamp(0.0, 1.0),
            false => 1.0,
        };
        // As the camera closes in, the shelf face gives way to the same face drawn at the band's
        // size, its top the band's own art: the zoom stays as sharp as the slots instead of
        // growing soft, and the band lands on what is already there (Roy, xh2). Same place,
        // same shape, so the two never show double; the clear one keeps its plastic's cover
        // while they cross, as with the band.
        let hd = ease((e / 0.45).clamp(0.0, 1.0));
        let cover = if clear { COVER } else { 1.0 };
        let under = ((1.0 - (1.0 - cover) / (1.0 - cover * hd)) / cover).clamp(0.0, 1.0);
        let big = self.sgb_zoom_faces.map(|t| t[model as usize]);
        let layers = [(face, if big.is_some() { under } else { 1.0 }), (big, hd)];
        for (tex, k) in layers {
            if let (Some(tex), true) = (tex, k * face_alpha > 0.0) {
                out.push(Draw::Tex {
                    x: a.0,
                    y: a.1,
                    w: a.2,
                    h: a.3,
                    tex,
                    alpha: face_alpha * k,
                });
            }
        }
        slot_ui::draw_slot_part(canvas, snes, true, out);
        self.draw_shelf_footer(out);
        for d in &mut out[snes_from..] {
            zoom_draw(d, k, dx, dy, 1.0);
        }
        // Over the second half the band's own sharp art fades in over the enlarged face, under
        // the same camera, so the zoom lands on it without a jump (Roy: the enlarged face went
        // soft). The band art is matched to the face's colours (tools/sgb/sgb_band_match.py),
        // so only the sharpness changes, and slowly.
        slot_ui::set_sgb_band(true);
        if sharp > 0.0 {
            let band = Some(sets[8 + model as usize]);
            let k1 = b.2 / a.2;
            let (dx1, dy1) = (b.0 - k1 * a.0, b.1 - k1 * a.1);
            let r = k / k1;
            let from = out.len();
            slot_ui::draw_slot_part(canvas, band, false, out);
            slot_ui::draw_slot_part(canvas, band, true, out);
            for d in &mut out[from..] {
                zoom_draw(d, r, dx - dx1 * r, dy - dy1 * r, sharp);
            }
            // The band's shadow goes under the SNES and the face, on the wallpaper only: over
            // them it showed through the band while that faded in, a dark veil on the
            // Super Game Boy (Roy, xh1).
            let (shades, band): (Vec<Draw>, Vec<Draw>) = out
                .split_off(from)
                .into_iter()
                .partition(|d| matches!(d, Draw::Shade { .. }));
            out.extend(band);
            out.splice(snes_from..snes_from, shades);
        }
        slot_ui::set_sgb_band(self.sgb_band());
        slot_ui::set_ps_band(self.slot_platform() == Platform::Psx);
    }

    /// Whether the slot is the Super Game Boy's top: the Game Boy carts go into it.
    pub(super) fn sgb_band(&self) -> bool {
        self.sgb
            && matches!(self.slot_platform(), Platform::Gb | Platform::Gbc)
            && self.sgb_model().is_some()
    }

    /// Whether the Super Game Boy in is the Super Game Boy 2, with its secret: it takes Game Boy
    /// Color games too, and plays them in colour.
    pub fn sgb_two(&self) -> bool {
        self.sgb_model() == Some(slot_ui::SgbModel::Sgb2)
    }

    /// Which Super Game Boy is on the SNES shelf.
    pub fn sgb_model(&self) -> Option<slot_ui::SgbModel> {
        self.shelves
            .iter()
            .filter(|(r, _)| *r == Rack::Of(Platform::Snes))
            .flat_map(|(_, s)| s.carts.iter())
            .find(|c| c.is_sgb())
            .map(slot_ui::sgb_model_of)
    }

    /// Whether the cart going in or seated is the Super Game Boy itself.
    pub fn sgb_seated(&self) -> bool {
        self.seated_cart().is_some_and(Cart::is_sgb) || self.sk_entering()
    }

    /// Take the Super Game Boy out: back to the SNES shelf, the SGB coming out of its slot.
    pub(super) fn eject_sgb(&mut self) {
        let Some(at) = self
            .shelves
            .iter()
            .position(|(r, _)| *r == Rack::Of(Platform::Snes))
        else {
            self.sgb = false;
            return;
        };
        let Some(i) = self.shelves[at].1.carts.iter().position(Cart::is_sgb) else {
            self.sgb = false;
            return;
        };
        self.shelf_mut().release_hold();
        // The camera pulls back out first, the Game Boy shelf going up out of the picture.
        self.sgb_unzoom = Some((self.now(), self.shelf_at));
        self.sgb_zoom_at = None;
        self.sgb = false;
        self.shelf_at = at;
        self.shelf_mut().select(i);
        self.shelf_platform = slot_ui::Printed::default();
        self.slot_letter = None;
        self.shelf_named = None;
        self.name_pending = true;
        self.phase = Phase::Ejecting {
            cart: slot_store::SGB_STEM.to_string(),
            t: -(self.sgb_unzoom_ms() / 1000.0 + 0.05),
        };
    }

    /// The Super Game Boy is in: on to the Game Boy shelf, to pick the game that goes in it.
    pub(super) fn seat_sgb(&mut self) {
        let Some(at) = self
            .shelves
            .iter()
            .position(|(r, _)| *r == Rack::Of(Platform::Gb))
        else {
            return;
        };
        self.sgb = true;
        self.sgb_zoom_at = Some(self.now());
        self.shelf_at = at;
        self.shelf_platform = slot_ui::Printed::default();
        self.slot_letter = None;
        self.shelf_named = None;
        self.name_pending = true;
    }

    pub fn may_load_state(&self) -> bool {
        !self.link_active()
    }

    pub fn may_fast_forward(&self) -> bool {
        !self.link_active()
    }

    pub fn end_link(&mut self) {
        self.link = None;
        self.link_player = None;
        self.sync_link_badge();
        self.radio.ask(RadioJob::Down);
        self.radio.ask(RadioJob::Cool);
    }

    pub fn peer_lost(&mut self) {
        if matches!(self.game_menu, Some(GameMenu::Linked { .. })) {
            self.game_menu = None;
        }
        let now = self.now();
        if let Some(session) = &mut self.link {
            session.lost_at.get_or_insert(now);
        }
        self.sync_link_badge();
    }

    pub fn bios_mismatch(&mut self) {
        if !self.link_active() {
            return;
        }
        let role = self
            .link_client_id()
            .map_or(self.last_role, LinkRow::from_client_id);
        self.end_link();
        self.hud.toast(Toast::BiosMismatch, self.now());
        self.unplug(role);
    }

    pub fn peer_ended(&mut self) {
        if !self.link_active() {
            return;
        }
        let role = self
            .link_client_id()
            .map_or(self.last_role, LinkRow::from_client_id);
        self.end_link();
        self.hud.toast(Toast::PeerEnded, self.now());
        self.unplug(role);
    }

    pub fn link_badge(&self) -> LinkBadge {
        self.hud.link()
    }

    pub fn set_link_badge_faces(&mut self, faces: Vec<TexId>) {
        self.hud.set_link_faces(faces);
    }

    pub(super) fn sync_link_badge(&mut self) {
        let badge = match &self.link {
            None => LinkBadge::Off,
            Some(s) => match (s.client_id == 0, s.lost_at.is_some()) {
                (true, false) => LinkBadge::Hosting,
                (false, false) => LinkBadge::Joined,
                (true, true) => LinkBadge::HostingLost,
                (false, true) => LinkBadge::JoinedLost,
            },
        };
        self.hud.set_link(badge);
    }

    pub fn take_sfx(&mut self) -> Option<Sfx> {
        self.sfx.take()
    }

    pub fn set_power(&mut self, mut power: Power) {
        power.set_backlight(self.state.brightness + 1);
        // Bluetooth headphones count as headphones: their own volume and the headphone icon.
        self.bt_connected = crate::audio::bt_route().is_some();
        self.headphones = power.headphones() || self.bt_connected;
        self.hud.set_headphones(self.headphones);
        let secs = power.now();
        if matches!(self.phase, Phase::SetClock { .. }) || secs < CLOCK_FLOOR {
            self.phase = clock_screen(secs, self.time_zone(), self.state.clock_24h, false);
        }
        self.copy_card_log(&power);
        self.power = Some(power);
        self.battery_at = self.now();
        self.charge_at = self.now();
        self.last_led = None;
    }

    pub(super) fn copy_card_log(&self, power: &Power) {
        let (Some(log), Some(root)) = (power.card_log(), &self.root) else {
            return;
        };
        if let Err(e) = crate::card_log::copy_to_card(&log, root) {
            eprintln!("slot: card log: {e}");
        }
    }

    pub(super) fn log_card(&self, alarm: bool) {
        let Some(power) = &self.power else {
            return;
        };
        let Some(log) = power.card_log() else {
            return;
        };
        let kernel = if alarm {
            power.card_kernel_lines()
        } else {
            Vec::new()
        };
        let write_error = self.card_writes.last_error();
        let entry = crate::card_log::entry(&crate::card_log::CardEvent {
            secs: power.now(),
            alarm,
            read_only: self.card_read_only,
            write_error: write_error.as_deref(),
            cart: self.seated(),
            kernel: &kernel,
        });
        if let Err(e) = crate::card_log::append(&log, &entry) {
            eprintln!("slot: card log: {e}");
        }
    }

    pub fn set_rumble(&mut self, strength: u16) {
        if let Some(power) = &mut self.power {
            power.set_rumble(strength);
        }
    }

    pub fn rumble_enabled(&self) -> bool {
        self.state.rumble && self.state.vibration
    }

    /// Ask for a buzz; the session plays it. Nothing with Vibration off or while asleep.
    pub fn buzz(&mut self, buzz: Buzz) {
        // Asleep the console stays still, except for the charger: plugging it in for the night
        // is when the tap is wanted most.
        let asleep = matches!(self.phase, Phase::Doze { .. }) && buzz != Buzz::Charger;
        if self.state.vibration && !asleep {
            self.buzz = Some(buzz);
        }
    }

    /// The charger going in: one tap. Looked at every second with the charge light, so the
    /// tap comes as the plug goes in, not up to ten seconds later with the percentage. A read
    /// that failed (Unknown) is skipped, so it never counts as the plug coming out.
    pub(super) fn buzz_on_charger(&mut self) {
        let Some(charge) = self.battery.map(|b| b.charge) else {
            return;
        };
        if charge == Charge::Unknown {
            return;
        }
        let plugged = |c: Charge| matches!(c, Charge::Charging | Charge::Full);
        if self.charge_seen.is_some_and(|c| !plugged(c)) && plugged(charge) {
            self.buzz(Buzz::Charger);
        }
        self.charge_seen = Some(charge);
    }

    pub fn take_buzz(&mut self) -> Option<Buzz> {
        self.buzz.take()
    }

    pub fn ff_speed(&self) -> u8 {
        self.state.ff_speed
    }

    pub fn screen_shader(&self) -> Shader {
        match self.playing_platform() {
            Platform::Gba => self.state.shader_gba,
            Platform::Gb => self.state.shader_gb,
            Platform::Gbc => self.state.shader_gbc,
            Platform::Nes | Platform::Snes | Platform::Psx | Platform::Md => Shader::Off,
        }
    }

    /// SELECT + B switched every screen effect of a Game Boy off: the emulator's own picture,
    /// without slot.'s dimming, saturation, panel tone or palette either. Switching them off
    /// one by one in the menu leaves the rest as it is: Ghosting off keeps the palette (Roy).
    /// The GBA has no palette to keep: every effect off in the menu is bare too, as SELECT + B.
    pub fn screen_bare(&self) -> bool {
        self.effects_all_off() && (self.effects_off || self.playing_platform() == Platform::Gba)
    }

    /// Every screen effect of the playing Game Boy is off, however that came to be.
    pub(super) fn effects_all_off(&self) -> bool {
        let platform = self.playing_platform();
        !platform.tv()
            && self.screen_shader() == Shader::Off
            && !self.pixel_transparency()
            && !self.lcd_ghosting_for(platform)
    }

    /// The console the game plays on, for its screen and menus: the SNES for a Game Boy game in
    /// the Super Game Boy.
    /// The console the game manual belongs to: the game's own, so a Game Boy game in the Super
    /// Game Boy keeps the Game Boy manual while its menu looks like the SNES's.
    /// The Mega Drive is on the SNES's screen rows, with its own settings (Roy 19-dec).
    pub(super) fn md_screen(&self) -> bool {
        self.playing_platform() == Platform::Md
    }

    pub(super) fn snes_screen_now(&self) -> slot_store::SnesScreenNow {
        self.state.snes_screen_now(self.md_screen())
    }

    pub fn manual_platform(&self) -> Platform {
        self.seated_cart().map_or(self.platform, |c| c.platform)
    }

    /// The SNES's manual, upright pages two to a spread: the Mega Drive's is shaped the same (Roy 19-dec).
    pub fn manual_flat(&self) -> bool {
        matches!(self.manual_platform(), Platform::Snes | Platform::Md)
    }

    pub fn playing_platform(&self) -> Platform {
        if let Phase::GameSettings { console } = self.phase {
            return console;
        }
        if self.sgb_playing() {
            return Platform::Snes;
        }
        self.seated_cart().map_or(self.platform, |c| c.platform)
    }

    /// How much light falls on the GBC's screen: 0 bright, 1 soft, 2 dim.
    pub fn gbc_light(&self) -> u8 {
        self.state.gbc_light.min(2)
    }

    /// Whether the playing GB or GBC picture is framed in black rather than the screen's glass.
    pub fn black_border(&self) -> bool {
        match self.playing_platform() {
            Platform::Gb => self.state.gb_black_border,
            Platform::Gbc => self.state.gbc_black_border,
            Platform::Gba => self.state.gba_black_border,
            Platform::Nes | Platform::Snes | Platform::Psx | Platform::Md => false,
        }
    }

    /// What a Recents photo of this platform shows round its Game Boy picture: the screen's
    /// own edge, or the frame's black when Black Border is on.
    pub fn recents_edge(&self, platform: Platform) -> slot_ui::PhotoEdge {
        use slot_ui::PhotoEdge;
        let channel = |v: f32| (v * 255.0).round().clamp(0.0, 255.0) as u8;
        match platform {
            Platform::Gb if self.state.gb_black_border => PhotoEdge::Keep,
            Platform::Gb => match self.recents_grid(platform) {
                Some(g) => PhotoEdge::Colour(g.panel.map(channel)),
                None => PhotoEdge::Lightest,
            },
            Platform::Gbc if self.state.gbc_black_border => PhotoEdge::Keep,
            Platform::Gbc => PhotoEdge::Colour(crate::frontend::gbc_edge(self.gbc_light()).map(channel)),
            _ => PhotoEdge::Keep,
        }
    }

    /// The Game Boy's own grid look, when the screen shows it with the chosen palette.
    fn recents_grid(&self, platform: Platform) -> Option<slot_ui::GridLook> {
        let own = platform == Platform::Gb && self.state.pixel_transparency_gb && self.state.shader_gb == Shader::Grid;
        let g = self.gb_palette().filter(|_| own).and_then(|p| crate::frontend::gb_grid_of(p.core_name()))?;
        Some(slot_ui::GridLook { panel: g.panel, tone: g.tone, dark: g.dark })
    }

    /// Everything the screen does to a game's picture that its Recents photo must show too.
    pub fn recents_look(&self, platform: Platform) -> slot_ui::PhotoLook {
        let (saturation, tint) = crate::frontend::lcd_tone(platform, self.gbc_light());
        // The GBA fills the screen 4:3 unless its 3:2 shape is on.
        let ratio = (platform == Platform::Gba && !(self.state.gba_shape && !self.framed_panel())).then_some(0.75);
        let grid = self.recents_grid(platform);
        slot_ui::PhotoLook { edge: self.recents_edge(platform), ratio, saturation, tint, grid }
    }

    pub fn light(&self) -> bool {
        self.state.appearance.light()
    }

    /// The platform whose slot is showing: the cart in it, else the one picked on the shelf.
    pub(super) fn slot_platform(&self) -> Platform {
        if let Some(cart) = self.seated_cart() {
            return cart.platform;
        }
        let shelf = self.shelf();
        match shelf.carts.get(shelf.index) {
            Some(cart) => cart.platform,
            None => self.shelves[self.shelf_at]
                .0
                .platform()
                .unwrap_or(self.platform),
        }
    }

    /// The slot art for the platform showing: the GBA slot, the Game Boy's for GB and GBC
    /// carts, the NES band with its lid or the SNES band, in the theme's housing.
    pub(super) fn slot_faces(&self) -> Option<(TexId, TexId)> {
        if self.sk_band() {
            return self.sk_faces();
        }
        let sets = self.slot_sets.as_ref()?;
        sets.get(self.slot_index()).copied()
    }

    pub(super) fn slot_index(&self) -> usize {
        // The PlayStation's band, the last set.
        if self.slot_platform() == Platform::Psx {
            return self.slot_sets.as_ref().map_or(0, |s| s.len().saturating_sub(1));
        }
        // The Genesis band: its four sets just before the PlayStation's; cart black in Originals.
        if self.slot_platform() == Platform::Md {
            let first = self.slot_sets.as_ref().map_or(0, |s| s.len().saturating_sub(5));
            return first + match (self.fav_gold().is_some(), self.originals()) {
                (true, _) => 2,
                // Original = the carts' black (set 3), Light = the Light theme's band
                (false, true) => if self.tv_slot_case() >= 1 { 1 } else { 3 },
                (false, false) => usize::from(self.light()),
            };
        }
        // With the Super Game Boy in, the Game Boy carts go into its top: its own colours,
        // whatever the theme.
        if let (true, Platform::Gb | Platform::Gbc) = (self.sgb, self.slot_platform()) {
            if let Some(model) = self.sgb_model() {
                return 8 + model as usize;
            }
        }
        if let Some(kind) = self.fav_gold() {
            return 16 + slot_ui::GB_SLOT_CASES.len() + 4 + kind;
        }
        if self.originals() {
            if let (Platform::Gb | Platform::Gbc | Platform::Gba, case @ 1..) = (self.slot_platform(), self.gb_slot_case()) {
                // the Dark or Light theme's housing: that theme's own art
                return match slot_ui::slot_theme_case(case) {
                    Some(light) => self.theme_slot_index(light),
                    None => 16 + case,
                };
            }
            // the NES's and SNES's Dark, or DMG Grey (after the GBC's theme slots)
            let snes = usize::from(self.slot_platform() == Platform::Snes);
            match (self.slot_platform(), self.tv_slot_case()) {
                (Platform::Nes | Platform::Snes, 1) => return (2 + snes) * 2,
                (Platform::Nes | Platform::Snes, 2) => return (2 + snes) * 2 + 1,
                _ => {}
            }
            return 12 + orig_kind(self.slot_platform());
        }
        self.theme_slot_index(self.light())
    }

    /// The slot set of the Dark or Light theme for the platform showing.
    fn theme_slot_index(&self, light: bool) -> usize {
        if self.slot_platform() == Platform::Gbc {
            return 16 + slot_ui::GB_SLOT_CASES.len() + usize::from(light);
        }
        let kind = match self.slot_platform() {
            Platform::Gba => 0,
            Platform::Gb | Platform::Gbc => 1,
            Platform::Nes => 2,
            Platform::Snes | Platform::Psx | Platform::Md => 3,
        };
        kind * 2 + usize::from(light)
    }

    /// The Game Boy slot's case in Originals, as an index into slot_ui::GB_SLOT_CASES: the
    /// studio's while it is open on the Slot tab, else the one kept.
    /// On the Game Boy Color shelf it is one of the Color's own (from GBC_SLOT_FIRST), on the
    /// Advance's one of its own (from GBA_SLOT_FIRST).
    /// The NES's or SNES's slot case kept, in slot_ui::TV_SLOT_CASES.
    pub(super) fn tv_slot_kept(&self) -> u8 {
        match self.slot_platform() {
            Platform::Snes => self.state.slot_case_snes,
            Platform::Psx => self.state.slot_case_psx,
            Platform::Md => self.state.slot_case_md,
            _ => self.state.slot_case_nes,
        }
    }

    /// The NES's or SNES's slot case shown: the studio's while it is open, else the one kept.
    pub(super) fn tv_slot_case(&self) -> usize {
        let case = self
            .shell_picker
            .as_ref()
            .and_then(|p| p.slot_case())
            .unwrap_or(usize::from(self.tv_slot_kept()));
        let cases = match self.slot_platform() {
            Platform::Psx => slot_ui::PS_SLOT_CASES.len(),
            Platform::Md => slot_ui::MD_SLOT_CASES.len(),
            _ => slot_ui::TV_SLOT_CASES.len(),
        };
        if case < cases { case } else { 0 }
    }

    /// The Game Boy slot case the shelf shows (1.. in slot_ui::GB_SLOT_CASES), for the
    /// frontend to paint when it is first shown.
    pub fn slot_case_wanted(&self) -> Option<usize> {
        let gb = matches!(self.slot_platform(), Platform::Gb | Platform::Gbc | Platform::Gba);
        (gb && self.originals()).then(|| self.gb_slot_case()).filter(|c| *c > 0 && slot_ui::slot_theme_case(*c).is_none())
    }

    pub(super) fn gb_slot_case(&self) -> usize {
        let platform = self.slot_platform();
        if matches!(platform, Platform::Nes | Platform::Snes) {
            return 0;
        }
        let kept = match platform {
            Platform::Gbc => self.state.slot_case_gbc,
            Platform::Gba => self.state.slot_case_gba,
            _ => self.state.slot_case_gb,
        };
        let case = self
            .shell_picker
            .as_ref()
            .and_then(|p| p.slot_case())
            .unwrap_or(usize::from(kept));
        let gba_count: usize = slot_ui::GBA_SLOT_MODELS.iter().sum();
        match platform {
            Platform::Gbc if case < slot_ui::GBC_SLOT_MODELS[0] => slot_ui::GBC_SLOT_FIRST + case,
            Platform::Gbc => slot_ui::GBC_SLOT_FIRST,
            Platform::Gba if case < gba_count => slot_ui::GBA_SLOT_FIRST + case,
            Platform::Gba => slot_ui::GBA_SLOT_FIRST,
            _ if case < slot_ui::GBC_SLOT_FIRST => case,
            _ => 0,
        }
    }

    /// Whether the slot's mouth is the shallow one (Pocket, Light, Game Boy Color in
    /// Originals; the Game Boy Color in the dark and light themes too), so the pak lies on it
    /// and casts a shadow.
    pub(super) fn slot_perched(&self) -> bool {
        if self.sgb {
            return false;
        }
        match (self.originals(), self.slot_platform()) {
            (true, Platform::Gb | Platform::Gbc) => !slot_ui::GB_SLOT_CASES[self.gb_slot_case()].lock,
            (false, Platform::Gbc) => true,
            _ => false,
        }
    }

    /// On the Favorites shelf the slots are gold (Roy, sh11), unless switched off or the studio
    /// is showing its own: which gold slot, in slot_ui::slot_fav_gold's kinds.
    /// Gold Slots, unless favourites are marked Off: then no gold either.
    pub(super) fn gold_slots_on(&self) -> bool {
        self.state.favorite_gold && self.state.favorite_mark != FavoriteMark::Off
    }

    pub(super) fn fav_gold(&self) -> Option<usize> {
        if !self.gold_slots_on()
            || self.shelves[self.shelf_at].0 != Rack::Favorites
            || self.shell_picker.is_some()
        {
            return None;
        }
        Some(match self.slot_platform() {
            Platform::Gb if self.originals() => slot_ui::slot_model(self.gb_slot_case()).min(1),
            Platform::Gb => 0,
            Platform::Gbc => 2,
            Platform::Gba => 3,
            Platform::Nes => 4,
            Platform::Snes | Platform::Psx | Platform::Md => 5,
        })
    }

    pub(super) fn gb_case_clear(&self) -> bool {
        self.fav_gold().is_none() && self.originals() && (slot_ui::GB_SLOT_CASES[self.gb_slot_case()].finish == slot_ui::SlotFinish::Clear)
    }

    pub(super) fn originals(&self) -> bool {
        self.state.appearance == slot_store::Appearance::Originals
    }

    /// Whether the housing round the slot showing is a light one, so the footer on it inks
    /// dark: the theme's, or with Originals the console's own (the GBC's and GBA's purples
    /// are dark).
    pub fn slot_light(&self) -> bool {
        if self.fav_gold().is_some() {
            return true;
        }
        // the PlayStation's band follows the theme like the others: black in Dark, light in Light
        if self.slot_platform() == Platform::Psx && !self.originals() {
            return self.light();
        }
        match self.originals() {
            true => match self.slot_platform() {
                Platform::Gb | Platform::Gbc | Platform::Gba => slot_ui::GB_SLOT_CASES[self.gb_slot_case()].light,
                Platform::Md => slot_ui::MD_SLOT_CASES[self.tv_slot_case()].light,
                Platform::Nes | Platform::Snes => slot_ui::TV_SLOT_CASES[self.tv_slot_case()].light,
                Platform::Psx => slot_ui::PS_SLOT_CASES[self.tv_slot_case()].light,
            },
            false => self.light(),
        }
    }

    /// How many seconds an NES or SNES insert takes for each second of the slot's own: they go
    /// in at their own pace. 1 for the handhelds.
    pub(super) fn insert_pace(&self, stem: &str) -> f32 {
        self.shelf()
            .find(stem)
            .and_then(|(cart, _)| slot_ui::insert_seconds(slot_ui::mould_of(cart)))
            .map_or(1.0, |s| s / SEATED_AT)
    }

    /// How far the carts beside the one going in have faded off the shelf: as quickly as they
    /// do for a Game Boy pak, however long an NES or SNES cart takes, so they stay put.
    pub(super) fn recede(&self, stem: &str) -> f32 {
        (self.seat() * self.insert_pace(stem)).min(1.0)
    }

    pub(super) fn click_at(&self, stem: &str) -> f32 {
        self.shelf()
            .find(stem)
            .map_or(1.0, |(cart, _)| slot_ui::click_at(slot_ui::mould_of(cart)))
    }

    pub fn status_ink(&self) -> [u8; 3] {
        match self.phase {
            Phase::Playing { .. } | Phase::Polaroids { .. } => footer_ink(false),
            _ => footer_ink(self.slot_light()),
        }
    }

    /// The playing system's Pixel Transparency.
    pub fn pixel_transparency(&self) -> bool {
        match self.playing_platform() {
            Platform::Gb => self.state.pixel_transparency_gb,
            Platform::Gbc => self.state.pixel_transparency_gbc,
            Platform::Gba => self.state.pixel_transparency_gba,
            Platform::Nes | Platform::Snes | Platform::Psx | Platform::Md => false,
        }
    }

    /// The GBA in its own 3:2 shape instead of stretched to the screen (row or SELECT + L2/R2);
    /// only a 4:3 panel has the choice, a 3:2 one shows the GBA as it is.
    pub fn gba_shape(&self) -> bool {
        self.playing_platform() == Platform::Gba && self.state.gba_shape && !self.framed_panel()
    }

    /// Whether the playing picture is drawn with every pixel the same size when it is not
    /// scaled a whole number of times; on a TV console before its CRT.
    pub fn sharp_pixels(&self) -> bool {
        match self.playing_platform() {
            Platform::Gb => self.state.sharp_pixels_gb,
            Platform::Gbc => self.state.sharp_pixels_gbc,
            Platform::Gba => self.state.sharp_pixels_gba,
            Platform::Nes => self.state.sharp_pixels_nes,
            Platform::Snes => self.state.sharp_pixels_snes,
            Platform::Psx => self.state.sharp_pixels_psx,
            Platform::Md => self.state.sharp_pixels_md,
        }
    }

    pub fn lcd_ghosting(&self) -> bool {
        self.lcd_ghosting_for(self.playing_platform())
    }

    pub fn lcd_ghosting_for(&self, platform: Platform) -> bool {
        match platform {
            Platform::Gb => self.state.lcd_ghosting_gb,
            Platform::Gbc => self.state.lcd_ghosting_gbc,
            Platform::Gba => self.state.lcd_ghosting_gba,
            Platform::Nes | Platform::Snes | Platform::Psx | Platform::Md => false,
        }
    }

    /// A TV console's screen effects as chosen, or none while SELECT + B has them off; the
    /// Game Boys have none of them.
    pub fn tv_look(&self, platform: Platform) -> Option<TvLook> {
        let s = &self.state;
        let look = match platform {
            Platform::Nes if s.tv_filter_nes => TvLook {
                cable: s.tv_cable_nes,
                colors: s.nes_colors,
                scanlines: s.tv_scanlines_nes,
                mask: s.tv_mask_nes,
                afterglow: s.tv_afterglow_nes,
            },
            Platform::Snes if s.tv_filter_snes => TvLook {
                cable: s.tv_cable_snes,
                colors: s.snes_colors,
                scanlines: s.tv_scanlines_snes,
                mask: s.tv_mask_snes,
                afterglow: s.tv_afterglow_snes,
            },
            Platform::Md if s.tv_filter_md => TvLook {
                cable: s.tv_cable_md,
                colors: s.md_colors,
                scanlines: s.tv_scanlines_md,
                mask: s.tv_mask_md,
                afterglow: s.tv_afterglow_md,
            },
            Platform::Psx if s.tv_filter_psx => TvLook {
                cable: s.tv_cable_psx,
                colors: s.psx_colors,
                scanlines: s.tv_scanlines_psx,
                mask: s.tv_mask_psx,
                afterglow: s.tv_afterglow_psx,
            },
            _ => return None,
        };
        Some(look)
    }

    /// Left / Right on one of a TV console's screen rows; false for any other row.
    pub(super) fn change_tv_setting(&mut self, row: QuickRow, right: bool) -> bool {
        let md = self.md_screen();
        let s = &mut self.state;
        match row {
            QuickRow::NesCable => s.tv_cable_nes = step_cable(s.tv_cable_nes, right),
            QuickRow::SnesCable => {
                let t = s.snes_screen(md);
                *t.tv_cable = step_cable(*t.tv_cable, right);
            }
            QuickRow::PsxCable => s.tv_cable_psx = step_cable(s.tv_cable_psx, right),
            QuickRow::NesColors => s.nes_colors = step_colors(s.nes_colors, right),
            QuickRow::SnesColors => {
                let t = s.snes_screen(md);
                *t.colors = step_colors(*t.colors, right);
            }
            QuickRow::PsxColors => s.psx_colors = step_colors(s.psx_colors, right),
            // CRT Filter is the old Scanlines, Mask and Afterglow in one switch: any of them
            // on shows as on, a press sets all three.
            QuickRow::NesScanlines => {
                let on = !(s.tv_scanlines_nes || s.tv_mask_nes || s.tv_afterglow_nes);
                (s.tv_scanlines_nes, s.tv_mask_nes, s.tv_afterglow_nes) = (on, on, on);
            }
            QuickRow::SnesScanlines => {
                let t = s.snes_screen(md);
                let on = !(*t.tv_scanlines || *t.tv_mask || *t.tv_afterglow);
                (*t.tv_scanlines, *t.tv_mask, *t.tv_afterglow) = (on, on, on);
            }
            QuickRow::PsxScanlines => {
                let on = !(s.tv_scanlines_psx || s.tv_mask_psx || s.tv_afterglow_psx);
                (s.tv_scanlines_psx, s.tv_mask_psx, s.tv_afterglow_psx) = (on, on, on);
            }
            QuickRow::NesMask => s.tv_mask_nes = !s.tv_mask_nes,
            QuickRow::SnesMask => {
                let t = s.snes_screen(md);
                *t.tv_mask = !*t.tv_mask;
            }
            QuickRow::PsxMask => s.tv_mask_psx = !s.tv_mask_psx,
            QuickRow::NesAfterglow => s.tv_afterglow_nes = !s.tv_afterglow_nes,
            QuickRow::SnesAfterglow => {
                let t = s.snes_screen(md);
                *t.tv_afterglow = !*t.tv_afterglow;
            }
            QuickRow::PsxAfterglow => s.tv_afterglow_psx = !s.tv_afterglow_psx,
            _ => return false,
        }
        // A choice made in the menu shows: the effects come back on with it.
        match row {
            QuickRow::NesCable
            | QuickRow::NesColors
            | QuickRow::NesScanlines
            | QuickRow::NesMask
            | QuickRow::NesAfterglow => s.tv_filter_nes = true,
            QuickRow::PsxCable
            | QuickRow::PsxColors
            | QuickRow::PsxScanlines
            | QuickRow::PsxMask
            | QuickRow::PsxAfterglow => s.tv_filter_psx = true,
            _ => *s.snes_screen(md).tv_filter = true,
        }
        true
    }

    /// Whether this game shows in one of the Game Boy palettes, rather than in its own GBC
    /// colours (Color Palettes off), which take the GBC's screen.
    pub fn gb_palette_live(&self) -> bool {
        if let Phase::GameSettings { console } = self.phase {
            return console == Platform::Gb && self.state.gb_palettes;
        }
        self.palette_live
    }

    pub fn powering_off(&self) -> bool {
        self.powering_off
    }

    pub fn ready_to_power_off(&self) -> bool {
        self.powering_off && self.now() >= self.act_at
    }

    pub fn ready_to_restart(&self) -> bool {
        self.restarting && self.now() >= self.act_at
    }

    pub fn shutting_down(&self) -> bool {
        self.powering_off || self.restarting
    }

    pub fn restarting(&self) -> bool {
        self.restarting
    }

    pub fn restart(&mut self) {
        self.settle_saves();
        if let Some(power) = &mut self.power {
            power.restart();
        }
    }

    pub fn core_picker(&self) -> Option<Core> {
        self.core_picker.map(|p| p.seat())
    }

    pub fn core_picker_chip(&self) -> Option<Chip> {
        self.core_picker.map(|p| p.chip(self.now()))
    }

    pub fn game_menu_open(&self) -> bool {
        self.game_menu.is_some()
    }

    pub fn game_menu(&self) -> Option<GameMenu> {
        self.game_menu
    }

    pub fn take_link_gb_peer(&mut self) -> Option<std::net::IpAddr> {
        self.link_gb_peer.take()
    }

    pub fn take_link_transport(&mut self) -> Option<(u16, Box<dyn LinkChannel>)> {
        self.link_transport.take()
    }

    pub fn take_link_reload(&mut self) -> Option<(String, &'static str)> {
        self.link_reload.take()
    }

    pub fn link_player(&self) -> Option<u8> {
        self.link_player
    }

    pub fn gbc_colour(&self) -> u8 {
        self.state.gbc_colour.min(2)
    }

    pub fn take_gbc_colour(&mut self) -> Option<u8> {
        self.gbc_colour_pending.take()
    }

    pub fn take_lcd_ghosting(&mut self) -> Option<bool> {
        self.lcd_ghosting_pending.take()
    }

    pub fn take_sgb_border_changed(&mut self) -> bool {
        std::mem::take(&mut self.sgb_border_changed)
    }

    pub fn sgb_border(&self) -> u8 {
        self.state.sgb_border
    }

    pub fn take_disc(&mut self) -> Option<u32> {
        self.disc_pending.take()
    }

    /// How many discs the PlayStation game in the slot has (1 for a single disc).
    pub(super) fn disc_count(&self) -> u32 {
        match self.seated_cart() {
            Some(c) if c.platform == Platform::Psx && c.rom.file_stem().and_then(|s| s.to_str()).and_then(slot_store::disc_number).is_some() => {
                slot_store::sibling_discs(&c.rom).len() as u32
            }
            _ => 1,
        }
    }

    /// The disc in the drive, from 0: the first for a game just put in.
    pub(super) fn current_disc(&self) -> u32 {
        match self.seated_cart() {
            Some(c) if c.stem == self.disc.0 => self.disc.1,
            _ => 0,
        }
    }

    pub fn take_tv_changed(&mut self) -> bool {
        std::mem::take(&mut self.tv_changed)
    }

    pub fn gb_palette(&self) -> Option<GbPalette> {
        self.state.gb_palettes.then_some(self.state.gb_palette)
    }

    /// A card read as `Some` file contents (or none on the card), or `None` when the card failed it.
    pub fn card_read(
        &self,
        what: &str,
        read: std::io::Result<Option<Vec<u8>>>,
    ) -> Option<Option<Vec<u8>>> {
        match read {
            Ok(bytes) => Some(bytes),
            Err(e) => {
                eprintln!("slot: {what} read: {e}");
                self.card_writes.failed(what, &e);
                None
            }
        }
    }

    pub fn set_resume_unread(&mut self, unread: bool) {
        self.resume_unread = unread;
    }

    pub fn set_palette_live(&mut self, live: bool) {
        self.palette_live = live;
    }

    pub fn palette_live(&self) -> bool {
        self.palette_live
    }

    pub fn set_palette_capable(&mut self, capable: bool) {
        self.palette_capable = capable;
    }

    pub fn take_gb_palette(&mut self) -> Option<Option<GbPalette>> {
        self.palette_pending.take()
    }

    pub fn core(&self) -> Core {
        self.core
    }

    pub fn link_reload_done(&mut self) {
        let Some(reload) = self.reload.take() else {
            return;
        };
        if reload.fallback {
            self.link_choices.insert(reload.stem, reload.from);
            self.close_game_menu();
            return self.refuse();
        }
        if reload.cancelled {
            // cancelled with B while it loaded: the plug comes back out first (Roy 2026-11-13)
            let working = match self.game_menu {
                Some(GameMenu::Working { role, .. }) => Some(role),
                _ => None,
            };
            self.close_game_menu();
            if let Some(role) = working {
                self.unplug(role);
                self.unplug_to_pick = true;
            }
            return;
        }
        let since = match self.game_menu {
            Some(GameMenu::Working { since, .. }) => since,
            _ => self.now(),
        };
        self.start_link_from(self.spawn_link(reload.role), reload.role.client_id(), since);
    }

    pub fn link_reload_failed(&mut self) {
        let Some(mut reload) = self.reload.take() else {
            return;
        };
        if !reload.fallback {
            self.link_reload = Some((reload.stem.clone(), reload.from_serial));
            reload.fallback = true;
            self.reload = Some(reload);
            return;
        }
        self.link_choices.insert(reload.stem, reload.from);
        self.refuse_seated();
    }

    pub fn selected_cart(&self) -> Option<&Cart> {
        self.shelf().carts.get(self.shelf().index)
    }

    pub fn selected_stem(&self) -> Option<&str> {
        self.shelf()
            .carts
            .get(self.shelf().index)
            .map(|c| c.stem.as_str())
    }

    pub fn battery(&self) -> Option<Battery> {
        self.battery
    }

    pub fn poweroff(&mut self) {
        if let Some(stem) = self.eject_flush.take() {
            self.flush_eject(&stem);
        }
        self.settle_saves();
        if let Some(power) = &mut self.power {
            power.poweroff();
        }
    }

    pub fn apply(&mut self, action: Action) {
        if matches!(action, Action::PowerPress | Action::PowerTap | Action::PowerHold | Action::PowerCancel | Action::PowerOff) {
            eprintln!("slot: power: {action:?} at {} ms, {}", self.now(), if matches!(self.phase, Phase::Doze { .. }) { "asleep" } else { "awake" });
        }
        // Asleep by POWER: the buttons are locked, only POWER (or the lid) wakes it.
        if self.doze_locked
            && matches!(self.phase, Phase::Doze { .. })
            && !matches!(
                action,
                Action::PowerPress
                    | Action::PowerTap
                    | Action::PowerHold
                    | Action::PowerCancel
                    | Action::PowerOff
                    | Action::LidOpen
                    | Action::LidClose
            )
        {
            return;
        }
        self.track_held_dir(action);
        self.last_activity = self.now();
        match action {
            Action::Screenshot => {
                self.end_power_hold();
                return self.screenshot();
            }
            Action::ResetGame => return self.reset_game(),
            _ => {}
        }
        if self.now() < self.power_quiet_until
            && matches!(
                action,
                Action::PowerPress | Action::PowerTap | Action::PowerHold | Action::PowerCancel
            )
        {
            return;
        }
        match action {
            Action::LidClose => return self.doze(),
            Action::LidOpen => return self.wake(),
            Action::PowerPress => {
                if self.link_active() {
                    self.end_link();
                    return;
                }
                self.woke_on_press = matches!(self.phase, Phase::Doze { .. });
                if self.woke_on_press {
                    self.wake();
                } else if !self.shutting_down() {
                    self.power_held_since = Some(self.now());
                }
                return self.flush_resume();
            }
            Action::PowerTap => {
                self.end_power_hold();
                return self.power_press();
            }
            Action::PowerCancel => return self.end_power_hold(),
            Action::PowerHold => {
                if self.power_held_since.is_some() {
                    self.end_power_hold();
                    self.close_game_menu();
                    self.begin_power_off();
                }
                return;
            }
            Action::PowerOff => return,
            _ => {}
        }
        // Any button wakes the light sleep, and is spent on waking: letting go does nothing.
        if matches!(self.phase, Phase::Doze { .. }) {
            if !matches!(
                action,
                Action::GbaUp(_) | Action::RewindStop | Action::FfStop | Action::LidClose
            ) {
                self.wake();
            }
            return;
        }
        // MENU outside a game goes straight back to the shelf, from any menu page (Roy 2026-11-17).
        if action == Action::QuickMenu && self.menu_home() {
            return;
        }
        if self.shots.is_some() {
            return self.shots_input(action);
        }
        if let Phase::SetClock {
            picker, from_menu, night, ..
        } = &mut self.phase
        {
            match action {
                Action::GbaDown(Btn::Left) | Action::ShelfLeft => picker.left(),
                Action::GbaDown(Btn::Right) | Action::ShelfRight => picker.right(),
                Action::GbaDown(Btn::Up) => picker.up(),
                Action::GbaDown(Btn::Down) => picker.down(),
                Action::GbaDown(Btn::A) | Action::Insert => self.confirm_clock(),
                Action::GbaDown(Btn::B) if *from_menu => {
                    self.phase = Phase::QuickMenu {
                        row: night.unwrap_or(QuickRow::DateTime),
                    }
                }
                _ => {}
            }
            return;
        }
        if self.adjust(action) {
            return;
        }
        match action {
            Action::GbaUp(Btn::Left) => self.shelf_mut().release_left(),
            Action::GbaUp(Btn::Right) => self.shelf_mut().release_right(),
            _ => {}
        }
        if self.game_menu.is_some() {
            return self.game_menu_input(action);
        }
        if self.in_game_menu.is_none() {
            self.cheat_page = None;
            self.ach_page = None;
            self.ra_view = None;
            self.reader = None;
        }
        if let (Some(_), Some(_), Phase::Playing { .. }) =
            (self.in_game_menu, self.ach_page, &self.phase)
        {
            if action != Action::Eject {
                return self.ach_input(action);
            }
        }
        if let (Some(_), Some(_), Phase::Playing { .. }) =
            (self.in_game_menu, self.ra_view, &self.phase)
        {
            return self.ra_input(action);
        }
        if let (Some(_), Some(_), Phase::Playing { .. }) =
            (self.in_game_menu, self.reader, &self.phase)
        {
            return self.reader_input(action);
        }
        if let (Some(_), Some(_), Phase::Playing { .. }) =
            (self.in_game_menu, self.cheat_page, &self.phase)
        {
            if action != Action::Eject {
                return self.cheat_page_input(action);
            }
        }
        if let (Some(row), Phase::Playing { .. }) = (self.in_game_menu, &self.phase) {
            if action != Action::Eject {
                return self.in_game_menu_input(row, action);
            }
        }
        if self.list_page.as_ref().is_some_and(|p| !p.closing()) {
            return self.list_page_input(action);
        }
        let now = self.now();
        match self.phase {
            Phase::Shelf => match action {
                _ if self.label_search.as_ref().is_some_and(|s| !s.closing()) => {
                    self.label_search_input(action)
                }
                _ if self.shell_picker.is_some() => self.shell_picker_input(action),
                // START: the slot studio straight away; X: a GBA game's emulator, but on Recents
                // X takes the game off the list (Roy 2026-11-17).
                Action::GbaDown(Btn::Start) if self.core_picker.is_none() => {
                    self.open_slot_studio()
                }
                Action::GbaDown(Btn::X) if self.core_picker.is_none() && self.shelf_at != RECENTS_AT => {
                    self.open_core_picker()
                }
                Action::GbaDown(Btn::Select) if self.core_picker.is_none() => {
                    self.open_shell_picker()
                }
                _ if self.core_picker.is_some() => self.core_picker_input(action),
                Action::GbaDown(Btn::Up) => self.jump_letter(-1),
                Action::GbaDown(Btn::Down) => self.jump_letter(1),
                Action::ShelfLeft | Action::GbaDown(Btn::Left) => self.shelf_mut().hold_left(now),
                Action::ShelfRight | Action::GbaDown(Btn::Right) => {
                    self.shelf_mut().hold_right(now)
                }
                Action::QuickMenu => self.open_quick_menu(),
                Action::GbaDown(Btn::A) => self.play_held = Some(now),
                Action::GbaUp(Btn::A) => {
                    if self.play_held.take().is_some() {
                        self.blow_then_insert(!self.state.eject_save);
                    }
                }
                Action::Insert => self.insert(!self.state.eject_save),
                Action::GbaDown(Btn::L1) => self.switch_shelf(-1),
                Action::GbaDown(Btn::R1) => self.switch_shelf(1),
                Action::GbaDown(Btn::Y) => self.toggle_favorite(),
                Action::GbaDown(Btn::X) if self.shelf_at == RECENTS_AT => self.forget_recent(),
                Action::GbaDown(Btn::B) | Action::Eject if self.sgb => self.eject_sgb(),
                Action::GbaDown(Btn::B) | Action::Eject if self.sk => self.eject_sk(),
                // B lays the cart on the Deck or takes it off (Roy); in the Super Game Boy it
                // still takes the SGB out.
                Action::GbaDown(Btn::B) if self.state.show_deck => self.toggle_deck(),
                _ => {}
            },
            Phase::Inserting { .. } if action == Action::Eject => self.eject(),
            Phase::Playing { .. } => match action {
                Action::GbaDown(Btn::L1) if self.slot_owns_the_shoulders() => {
                    self.set_picture(self.video_mode().bigger())
                }
                Action::GbaDown(Btn::R1) if self.slot_owns_the_shoulders() => {
                    self.set_picture(self.video_mode().smaller())
                }
                Action::Eject => self.eject(),
                Action::GameMenu => self.game_menu_shortcut(),
                Action::QuickMenu if self.reader_back() => {}
                Action::QuickMenu if self.ra_back() => {}
                Action::QuickMenu => {
                    // The menu opens on its first row: the achievements button when it shows.
                    let hidden = self.in_game_hidden();
                    let first = QuickRow::Achievements.shown(&hidden).first().copied();
                    // ... or, put away while reading the manual, at that page again (Roy
                    // 20-nov: only there; anywhere else it opens at the cover).
                    let last = self
                        .game_menu_last
                        .take()
                        .filter(|(r, spread)| {
                            (*r == QuickRow::Instructions && spread.is_some() && self.man_ready() || *r == QuickRow::Achievements && self.ra_last.is_some())
                                && !hidden.contains(r)
                        });
                    match last {
                        Some((row, spread)) => {
                            self.tap_in_game_menu(Some(row));
                            self.man_view = spread;
                            if row == QuickRow::Achievements {
                                if let Some((view, cover)) = self.ra_last.take() {
                                    self.ra_view = Some(view);
                                    self.ra_cover = cover;
                                    self.ra_dirty = true;
                                }
                            }
                            // Straight back up at the page: no cover in between.
                            slot_ui::book_skip_cover();
                        }
                        None => self.tap_in_game_menu(Some(first.unwrap_or(QuickRow::States))),
                    }
                }
                Action::Polaroids => self.double_tap_states(),
                Action::SaveState => self.save_state(),
                Action::LoadState => self.load_newest(),
                Action::RewindStart if !self.may_rewind() => self.refuse(),
                Action::FfStart if !self.may_fast_forward() => self.refuse(),
                _ => {}
            },
            Phase::Polaroids { .. }
                if self.polaroids.as_ref().is_some_and(|p| p.confirm.is_some()) =>
            {
                match action {
                    Action::GbaDown(Btn::A) | Action::Insert => {
                        self.end_state_confirm();
                        self.delete_selected();
                    }
                    Action::GbaDown(Btn::B) | Action::Polaroids => self.end_state_confirm(),
                    _ => {}
                }
            }
            Phase::Polaroids { .. } => match action {
                _ if self.picture_shoulder(action) => {}
                Action::ShelfLeft | Action::GbaDown(Btn::Left) => self.flick(Polaroids::left),
                Action::ShelfRight | Action::GbaDown(Btn::Right) => self.flick(Polaroids::right),
                Action::GbaDown(Btn::A) => self.load_selected(),
                Action::GbaDown(Btn::B) | Action::Polaroids => self.close_polaroids(),
                Action::GbaDown(Btn::Y) => self.ask_state_delete(),
                _ => {}
            },
            Phase::About if action == Action::QuickMenu => {
                self.about_sheet_open = 0;
                self.phase = Phase::Shelf
            }
            Phase::About if action == Action::GbaDown(Btn::A) && !self.about_sheet.is_empty() => {
                self.about_sheet_open = (self.about_sheet_open + 1) % (slot_ui::SHEET_PAGES + 1);
            }
            Phase::About if action == Action::GbaDown(Btn::B) && self.about_sheet_open > 0 => {
                self.about_sheet_open = 0;
            }
            Phase::About if action == Action::GbaDown(Btn::B) => {
                self.phase = Phase::QuickMenu {
                    row: QuickRow::About,
                }
            }
            Phase::GameSettings { console } => self.game_settings_input(console, action),
            Phase::ScreenColorsPage => match action {
                Action::GbaDown(Btn::A) => self.open_explained(),
                Action::GbaDown(Btn::B) => {
                    self.phase = Phase::QuickMenu {
                        row: self.explain_row,
                    }
                }
                Action::QuickMenu => {
                    self.menu_home();
                }
                _ => {}
            },
            Phase::ScreenColors => {
                let now = self.now() as u64;
                let cal = &mut self.calibrate;
                match action {
                    Action::GbaDown(Btn::Left) | Action::ShelfLeft => cal.console_input(now, |c| c.nudge(-1)),
                    Action::GbaDown(Btn::Right) | Action::ShelfRight => cal.console_input(now, |c| c.nudge(1)),
                    Action::GbaDown(Btn::Up) => cal.console_input(now, |c| c.row_by(-1)),
                    Action::GbaDown(Btn::Down) => cal.console_input(now, |c| c.row_by(1)),
                    Action::GbaDown(Btn::L1) => cal.console_input(now, |c| c.step_by(-1)),
                    Action::GbaDown(Btn::R1) => cal.console_input(now, |c| c.step_by(1)),
                    Action::GbaDown(Btn::Y) => cal.console_input(now, |c| c.reset()),
                    Action::GbaDown(Btn::A) => {
                        cal.console_input(now, |_| {});
                        self.save_screen_colors();
                    }
                    Action::GbaDown(Btn::B) => self.close_screen_colors(),
                    Action::QuickMenu => {}
                    // Any other button only brings the bars back.
                    Action::GbaDown(_) => cal.console_input(now, |_| {}),
                    _ => {}
                }
            }
            Phase::Buttons { page } => {
                let n = slot_ui::BUTTON_SHEETS;
                match action {
                    Action::ShelfLeft | Action::GbaDown(Btn::Left) | Action::GbaDown(Btn::L1) => {
                        self.phase = Phase::Buttons {
                            page: (page + n - 1) % n,
                        }
                    }
                    Action::ShelfRight | Action::GbaDown(Btn::Right) | Action::GbaDown(Btn::R1) => {
                        self.phase = Phase::Buttons {
                            page: (page + 1) % n,
                        }
                    }
                    Action::GbaDown(Btn::B) => {
                        self.set_contents_sub(page.min(n - 1));
                        self.phase = Phase::QuickMenu {
                            row: QuickRow::Buttons,
                        }
                    }
                    Action::QuickMenu => self.phase = Phase::Shelf,
                    _ => {}
                }
            }
            Phase::QuickMenu { row } => self.quick_menu_input(row, action),
            _ => {}
        }
    }

    /// MENU on a main-menu page (General, Wi-Fi, Manager, Achievements, About, Buttons, Screen
    /// Calibration (back to the manual), the clock, a list or keyboard page): everything closes and the shelf shows.
    /// In a game, and on the shelf itself, MENU keeps its own job.
    pub(super) fn menu_home(&mut self) -> bool {
        let in_menu = match &self.phase {
            Phase::QuickMenu { .. } | Phase::About | Phase::Buttons { .. } | Phase::ScreenColors | Phase::ScreenColorsPage => true,
            Phase::SetClock { from_menu, .. } => *from_menu,
            _ => false,
        };
        if !in_menu || self.game_menu.is_some() || self.in_game_menu.is_some() {
            return false;
        }
        // Screen Calibration: MENU saves and closes the menu, B goes one page back (Roy 6-dec).
        if matches!(self.phase, Phase::ScreenColors) {
            self.close_screen_colors();
            self.phase = Phase::Shelf;
            return true;
        }
        // A list page stops what it runs (Manager, WPS) as on B.
        if self.list_page.as_ref().is_some_and(|p| !p.closing()) {
            self.list_page_input(Action::QuickMenu);
        }
        self.shots = None;
        self.shot_pics.clear();
        self.phase = Phase::Shelf;
        true
    }

    pub(super) fn open_quick_menu(&mut self) {
        self.calib_tab = false;
        slot_ui::set_calib_tab(false);
        self.set_contents_sub(0);
        self.phase = Phase::QuickMenu {
            row: QuickRow::MAIN[0],
        };
    }

    /// The pages of a contents chapter that has its own entries (General, Wi-Fi & Bluetooth).
    pub(super) fn contents_pages(&self, row: QuickRow) -> Vec<QuickRow> {
        let g = match row {
            QuickRow::General => 1,
            QuickRow::Network => 2,
            // The Buttons sheets: three entries, each opens its sheet.
            QuickRow::Buttons => return vec![QuickRow::Buttons; slot_ui::BUTTON_SHEETS],
            _ => return Vec::new(),
        };
        let hidden = self.hidden_rows();
        QuickRow::TAB_GROUPS[g].iter().filter_map(|(page, _)| page[0].shown(&hidden).first().copied()).collect()
    }

    pub(super) fn set_contents_sub(&mut self, n: usize) {
        self.contents_sub = n;
        slot_ui::set_contents_sub(n);
    }

    /// The contents lists Shelf, Clock, Device, Wi-Fi and Bluetooth as entries of their own:
    /// the focus steps over them and A opens that page (Roy 28-nov).
    pub(super) fn quick_menu_input(&mut self, row: QuickRow, action: Action) {
        // The main menu is the v1.3.2 list again: Up and Down step over its rows.
        let contents = false && row.page() == QuickRow::MAIN.as_slice();
        if contents {
            let pages = self.contents_pages(row);
            match action {
                Action::GbaDown(Btn::Down) if self.contents_sub + 1 < pages.len() => {
                    return self.set_contents_sub(self.contents_sub + 1);
                }
                Action::GbaDown(Btn::Up) if self.contents_sub > 0 => {
                    return self.set_contents_sub(self.contents_sub - 1);
                }
                Action::GbaDown(Btn::A) if !pages.is_empty() => {
                    let page = pages[self.contents_sub.min(pages.len() - 1)];
                    if row == QuickRow::Buttons {
                        self.phase = Phase::Buttons { page: self.contents_sub };
                        return;
                    }
                    self.phase = Phase::QuickMenu { row: page };
                    return;
                }
                _ => {}
            }
        }
        let tab = row.tabs(&self.hidden_rows());
        self.quick_menu_rows(row, action);
        if let Phase::QuickMenu { row: new } = self.phase {
            if contents && new != row && new.page() == QuickRow::MAIN.as_slice() {
                let n = if action == Action::GbaDown(Btn::Up) { self.contents_pages(new).len().saturating_sub(1) } else { 0 };
                self.set_contents_sub(n);
            } else if !contents && new.page() == QuickRow::MAIN.as_slice() {
                // Back on the contents from a page: the focus on that page's entry.
                let n = match tab {
                    Some((1 | 2, t)) => t,
                    _ => 0,
                };
                self.set_contents_sub(n);
            }
        }
    }

    pub(super) fn quick_menu_rows(&mut self, row: QuickRow, action: Action) {
        let row = match action {
            Action::GbaDown(Btn::Up | Btn::Down) if row == QuickRow::ScreenColors && !self.calib_tab => {
                row.step_on(&QuickRow::MAIN, &self.hidden_rows(), action == Action::GbaDown(Btn::Down))
            }
            Action::GbaDown(Btn::Up) => row.up(&self.hidden_rows()),
            Action::GbaDown(Btn::Down) => row.down(&self.hidden_rows()),
            Action::GbaDown(Btn::Left) => return self.change_setting(row, false),
            Action::GbaDown(Btn::Right) => return self.change_setting(row, true),
            Action::GbaDown(b @ (Btn::L1 | Btn::R1)) => match row.other_tab(&self.hidden_rows(), b == Btn::R1) {
                Some(row) => row,
                None => return,
            },
            Action::GbaDown(Btn::A) => return self.open_quick_row(row),
            Action::GbaDown(Btn::X) if row.bt_mine().is_some() => return self.forget_bt(row),
            Action::GbaDown(Btn::X) if row.mine_slot().is_some() => return self.forget_mine(row),
            Action::GbaDown(Btn::B) => {
                self.calib_tab = false;
                slot_ui::set_calib_tab(false);
                self.phase = match row.parent() {
                    Some(row) => Phase::QuickMenu { row },
                    None => Phase::Shelf,
                };
                return;
            }
            // MENU closes the manual from any page (Roy 16-nov).
            Action::QuickMenu => {
                self.phase = Phase::Shelf;
                return;
            }
            _ => return,
        };
        self.phase = Phase::QuickMenu { row };
    }

    pub(super) fn in_game_menu_input(&mut self, row: QuickRow, action: Action) {
        if self.picture_shoulder(action) {
            return;
        }
        // The explain page only shows while the manual moves: no buttons then.
        if self.game_explain.is_some() {
            return;
        }
        let hidden = self.in_game_hidden();
        self.in_game_menu = match action {
            Action::GbaDown(Btn::Up) => Some(row.up(&hidden)),
            Action::GbaDown(Btn::Down) => Some(row.down(&hidden)),
            Action::GbaDown(Btn::Left) => return self.change_setting(row, false),
            Action::GbaDown(Btn::Right) => return self.change_setting(row, true),
            Action::GbaDown(Btn::A) => return self.open_in_game_row(row),
            // The Screen page is the console's own menu: B saves and closes it, and the manual
            // comes back at the page it dropped from (Roy 21-nov: always back to the manual).
            Action::GbaDown(Btn::B) if Self::console_page(row) && row.page() != QuickRow::PLAY.as_slice() => {
                let up = row.parent_in_game();
                self.screen_linger = Some((row, self.now() as u64 + slot_ui::SLOW_LEAD + 400));
                return self.tap_in_game_menu(up);
            }
            Action::GbaDown(Btn::B) => {
                let up = row.parent_in_game();
                if up.is_none() {
                    self.game_menu_last = Some((row, None));
                }
                up
            }
            Action::QuickMenu => return self.tap_in_game_menu(None),
            Action::Polaroids => return self.double_tap_states(),
            _ => return,
        };
    }

    /// A on a row that leaves the manual for a screen of its own: its explain page turns in
    /// first, then the manual drops (Roy 21-nov).
    pub(super) fn open_in_game_row(&mut self, row: QuickRow) {
        // The main menu is the console's own now: no manual explain page in between.
        let kind: Option<usize> = None;
        match kind {
            Some(kind) => {
                self.explain_drawn.set(false);
                self.game_explain = Some((kind, self.now() as u64 + GAME_EXPLAIN_GO_MS, true, row));
            }
            None => self.open_in_game_now(row),
        }
    }

    pub(super) fn open_in_game_now(&mut self, row: QuickRow) {
        match row {
            QuickRow::Resume => self.in_game_menu = None,
            QuickRow::States if self.no_states() => self.refuse(),
            QuickRow::States => self.open_states(),
            QuickRow::Instructions if !self.man_ready() && self.man_net_failed && !self.man_busy => self.hud.toast(Toast::ConnectionFailed, self.now()),
            QuickRow::Instructions if !self.man_ready() => self.refuse(),
            QuickRow::Instructions => self.open_reader(),
            QuickRow::Cheats => self.open_cheats(),
            // Cheats on: achievements wait, so the button is off and shakes no, like States
            // with nothing saved (Roy 2026-11-12).
            QuickRow::Achievements if Self::ra_paused() || !Self::ra_on() => self.refuse(),
            // The console window (Roy 27-nov); the Panini manual stays behind it, unused.
            QuickRow::Achievements if self.screen_menu_on() => self.ach_page = Some((0, false, false)),
            QuickRow::Achievements => {
                self.ra_view = Some((0, 0, false));
                self.ra_cover = 1;
                self.ra_dirty = true;
                self.reader_since = self.now();
                self.reader_hint_at = self.now();
                self.reader_from_menu = true;
                self.reader_drop_until = 0;
            }
            QuickRow::GameScreenshots => self.open_shots(true),
            QuickRow::ExitGame => self.eject(),
            _ => {
                // The page opens on its first row this game shows; a page it shows none of
                // does not open.
                let hidden = self.in_game_hidden();
                if let Some(child) = row.child().and_then(|c| c.shown(&hidden).first().copied()) {
                    self.in_game_menu = Some(child);
                } else if self.quick_value(row).is_some() {
                    // A steps a setting on, as Right does, like the main menu.
                    self.change_setting(row, true);
                }
            }
        }
    }

    /// The seated or playing cart, and its platform.
    /// The game is up and its screen fully lit: only then the manual's cover and manual are
    /// fetched, decoded and uploaded, so none of that work lands in the opening animation.
    pub fn manual_settled(&self) -> bool {
        matches!(self.phase, Phase::Playing { .. } | Phase::Polaroids { .. }) && self.screen >= 1.0
    }

    pub fn cart_in_slot(&self) -> Option<(Platform, String)> {
        let stem = match &self.phase {
            Phase::Playing { cart } | Phase::Inserting { cart, .. } => cart.clone(),
            Phase::Polaroids { cart } => cart.clone(),
            _ => return None,
        };
        let platform = self.seated_cart().map_or(self.platform, |c| c.platform);
        Some((platform, stem))
    }

    /// Read the cheats of the game in the slot, unless they are read already. A game that had
    /// none is read again, as its files may have been fetched while it ran.
    pub(super) fn load_cheats(&mut self) {
        let Some(key) = self.cart_in_slot() else {
            return;
        };
        if self.cheats_for.as_ref() == Some(&key) && !self.cheats.is_empty() {
            return;
        }
        self.cheats = match self.root() {
            Some(root) => crate::cheats::load(root, key.0, &key.1),
            None => Vec::new(),
        };
        self.cheats_for = Some(key);
        self.cheats_rev += 1;
    }

    /// The codes to hand a freshly loaded core: the cheats this game left on.
    pub fn start_cheats(&mut self) -> Vec<String> {
        self.load_cheats();
        crate::cheats::codes(&self.cheats)
    }

    pub fn take_cheats(&mut self) -> Option<Vec<String>> {
        self.cheats_pending.take()
    }

    /// Whether the struck-out trophy shows: a cheat is on while RetroAchievements would count
    /// for this game (nothing when RetroAchievements is off).
    pub fn cheat_icon_shown(&self) -> bool {
        Self::ra_on() && self.cheats_on()
    }

    pub fn cheats_on(&self) -> bool {
        self.cheats_for.is_some()
            && self.cart_in_slot() == self.cheats_for
            && self.cheats.iter().any(|c| c.on)
    }

    pub fn cheats_rev(&self) -> u64 {
        self.cheats_rev
    }

    pub fn cheat_names(&self) -> Vec<String> {
        self.cheats.iter().map(|c| c.name.clone()).collect()
    }

    pub fn cheat_counts(&self) -> (usize, usize) {
        (
            self.cheats.iter().filter(|c| c.on).count(),
            self.cheats.len(),
        )
    }

    pub fn cheat_platform(&self) -> Platform {
        self.cheats_for
            .as_ref()
            .map_or(self.playing_platform(), |k| k.0)
    }

    pub fn set_cheat_faces(&mut self, faces: slot_ui::CheatFaces) {
        self.cheat_faces = Some(faces);
    }

    /// Whether the cheat page's faces are wanted yet: only with the in-game menu open.
    pub fn cheat_faces_wanted(&self) -> bool {
        self.in_game_menu_shown().is_some()
    }

    pub fn cheat_faces_mut(&mut self) -> Option<&mut slot_ui::CheatFaces> {
        self.cheat_faces.as_mut()
    }

    pub fn set_cheat_badges(&mut self, badges: [(TexId, u32, u32); 2]) {
        self.cheat_badges = Some(badges);
    }

    /// Achievements switched on in Game Settings (the login is checked when a game starts).
    pub fn achievements_on(&self) -> bool {
        self.state.achievements
    }
}
