use super::*;

impl App {
    pub fn screen_saturation(&self) -> f32 {
        self.calibrate.saturation()
    }

    pub fn dim(&self) -> u8 {
        // The test pictures are judged without software dimming or warming.
        if self.calibrate.picture().is_some() {
            return 0;
        }
        self.state.dim
    }

    pub(super) fn set_slider_levels(&self) {
        slot_ui::set_sliders(
            (self.brightness_level(), DIM_MAX + BRIGHTNESS_MAX),
            (self.state.blue_light, BLUE_LIGHT_MAX),
            (self.state.night_temp, BLUE_LIGHT_MAX),
        );
    }

    pub(super) fn brightness_level(&self) -> u8 {
        DIM_MAX - self.state.dim.min(DIM_MAX) + self.state.brightness
    }

    pub(super) fn hud_value(&self, kind: HudKind, value: u8) -> u8 {
        match kind {
            HudKind::Volume => self.output_volume(),
            _ => value,
        }
    }

    pub fn show_rewind(&mut self, fill: u8) {
        let now = self.now();
        self.hud.show(HudKind::Rewind, fill, false, now);
    }

    pub fn hide_rewind(&mut self) {
        self.hud.release_rewind();
    }

    pub fn set_ff(&mut self, ff: FfState) {
        self.hud.set_ff(ff);
    }

    pub fn ff_badge(&self) -> Option<Icon> {
        self.hud.badge()
    }

    pub fn blue_light(&self) -> u8 {
        if self.calibrate.picture().is_some() {
            return 0;
        }
        match self.night_preview {
            Some((level, until)) if self.now() < until => level,
            _ => self.night_level(),
        }
    }

    /// The Temperature in force: the set one by day; with Night Shift on it walks to the night
    /// one over the hour before From, holds until To, and walks back over the hour after.
    pub(super) fn night_level(&self) -> u8 {
        let s = &self.state;
        if !s.night_shift {
            return s.blue_light;
        }
        let now = (self.wall_secs().div_euclid(60)).rem_euclid(1440) as i32;
        let (from, to) = (i32::from(s.night_from), i32::from(s.night_to));
        let span = (to - from).rem_euclid(1440);
        let (before, after) = ((from - now).rem_euclid(1440), (now - to).rem_euclid(1440));
        let into = (now - from).rem_euclid(1440);
        let progress = if span == 0 {
            0.0
        } else if into < span {
            1.0
        } else if before < NIGHT_RAMP_MIN {
            1.0 - before as f32 / NIGHT_RAMP_MIN as f32
        } else if after < NIGHT_RAMP_MIN {
            1.0 - after as f32 / NIGHT_RAMP_MIN as f32
        } else {
            0.0
        };
        let (day, night) = (f32::from(s.blue_light), f32::from(s.night_temp));
        (day + (night - day) * progress).round().clamp(0.0, f32::from(BLUE_LIGHT_MAX)) as u8
    }

    pub fn brightness(&self) -> u8 {
        self.state.brightness
    }

    pub fn volume(&self) -> u8 {
        self.level()
    }

    pub(super) fn level(&self) -> u8 {
        if self.headphones {
            self.state.volume_hp
        } else {
            self.state.volume
        }
    }

    pub(super) fn level_mut(&mut self) -> &mut u8 {
        if self.headphones {
            &mut self.state.volume_hp
        } else {
            &mut self.state.volume
        }
    }

    pub fn muted(&self) -> bool {
        if self.headphones {
            self.state.muted_hp
        } else {
            self.state.muted
        }
    }

    pub(super) fn muted_mut(&mut self) -> &mut bool {
        if self.headphones {
            &mut self.state.muted_hp
        } else {
            &mut self.state.muted
        }
    }

    pub fn output_volume(&self) -> u8 {
        if self.muted() {
            0
        } else {
            self.level()
        }
    }

    pub fn hud_icon(&self) -> Icon {
        self.hud.glyph()
    }

    pub fn now(&self) -> Millis {
        self.clock as Millis
    }

    pub(super) fn flick(&mut self, step: fn(&mut Polaroids)) {
        if let Some(p) = &mut self.polaroids {
            step(p);
        }
    }

    pub fn update(&mut self, dt: f32) {
        // Putting a game in or out: a frame the card or the core kept long (a save read or
        // written) holds the motion back rather than skipping it, so the picture's opening
        // and closing are seen every time.
        let moving = matches!(self.phase, Phase::Inserting { .. } | Phase::Ejecting { .. })
            || (matches!(self.phase, Phase::Playing { .. }) && self.screen < 1.0);
        let dt = if moving { dt.min(1.0 / 30.0) } else { dt };
        self.clock += dt as f64 * 1000.0;
        if self.effects_off && !self.effects_all_off() {
            self.effects_off = false;
        }
        self.keep_shots(dt);
        if let (Some((at, going)), Phase::ScreenColorsPage) = (self.cal_page, &self.phase) {
            if self.now() as u64 >= at && self.explain_drawn.get() {
                self.cal_page = None;
                if going {
                    self.open_explained();
                } else {
                    self.phase = Phase::QuickMenu { row: self.explain_row };
                }
            }
        } else if !matches!(self.phase, Phase::ScreenColorsPage) {
            self.cal_page = None;
        }
        if let Some(at) = self.gs_closing {
            if !matches!(self.phase, Phase::GameSettings { .. }) {
                self.gs_closing = None;
            } else if self.now() as u64 >= at + (POWER_OFF_S * 1000.0) as u64 {
                self.gs_closing = None;
                self.in_game_menu = None;
                self.persist();
                self.phase = Phase::QuickMenu { row: self.explain_row };
            }
        }
        if let Some((_, at, going, row)) = self.game_explain {
            if !matches!(self.phase, Phase::Playing { .. }) || self.in_game_menu.is_none() && !going {
                self.game_explain = None;
            } else if self.now() as u64 >= at && self.explain_drawn.get() {
                self.game_explain = None;
                if going {
                    self.open_in_game_now(row);
                }
            }
        }
        if self.name_pending && self.shelf_platform.face.is_some() {
            self.name_pending = false;
            self.shelf_named = Some(self.now());
        }
        if matches!(self.phase, Phase::Shelf) {
            self.track_title_pick();
        }
        self.timers();
        // The saved screen calibration onto the panel at start, unless switched off.
        self.calibrate.set_off(self.state.calibration_off, self.root.as_deref());
        self.calibrate.tick(self.root.as_deref());
        if self.calibrate.picture().is_some() {
            self.keep_awake();
        }
        self.poll_link();
        let now = self.now();
        let ready = self.core_faces_ready();
        if let Some(picker) = &mut self.core_picker {
            if picker.waiting() && (ready || picker.waited(now) >= FACES_WAIT_MS) {
                picker.start(now);
            }
        }
        if self.core_picker.is_some_and(|p| p.finished(now)) {
            self.core_picker = None;
        }
        if self.shell_picker.as_ref().is_some_and(|p| p.finished(now)) {
            self.shell_picker = None;
        }
        if self.label_search.as_ref().is_some_and(|s| s.finished(now)) {
            self.label_search = None;
        }
        if self.list_page.as_ref().is_some_and(|p| p.finished(now)) {
            self.list_page = None;
            self.search_texts = None;
        }
        self.wifi_timers(now);
        if !self.on_shelf() {
            self.shelf_mut().release_hold();
        }
        let mut touched = false;
        let at = self.shelf_at;
        let (pace, click) = match &self.phase {
            Phase::Inserting { cart, .. } | Phase::Ejecting { cart, .. } => {
                (self.insert_pace(cart), self.click_at(cart))
            }
            _ => (1.0, 1.0),
        };
        // The Super Game Boy runs nothing of its own: once it is in, the Game Boy shelf.
        let sgb_going_in = self.sgb_seated() && matches!(self.phase, Phase::Inserting { .. });
        let mut sgb_in = false;
        // The picture is shut: the save is written now, behind the black, and the pak waits
        // for the next frame so the write does not eat its motion.
        let mut flushing = false;
        if matches!(self.phase, Phase::Ejecting { .. }) && self.screen <= 0.0 {
            if let Some(stem) = self.eject_flush.take() {
                self.flush_eject(&stem);
                flushing = true;
            }
        }
        let next = match &mut self.phase {
            Phase::Shelf => {
                if let Some(i) = self.shelf_leaving {
                    match self.shelves.get_mut(i) {
                        Some((_, old)) => {
                            old.run_swap(dt);
                            if !old.departing() {
                                self.shelf_leaving = None;
                            }
                        }
                        None => self.shelf_leaving = None,
                    }
                }
                let shelf = &mut self.shelves[at].1;
                shelf.tick(now);
                shelf.update(dt);
                None
            }
            Phase::Inserting {
                cart,
                t,
                core_ready,
                resumed,
                ..
            } => {
                let was = *t;
                // Up to seated the cart moves at its own console's pace; the hold after is the same.
                *t += if was < SEATED_AT { dt / pace } else { dt };
                let at = SEATED_AT * click - Sfx::Insert.lead() / pace;
                touched = !*resumed && was < at && *t >= at;
                if sgb_going_in {
                    // No core to wait for: the camera moves in just after the click (Roy: snappier).
                    sgb_in = *t >= SEATED_AT + 0.08;
                    sgb_in.then_some(Phase::Shelf)
                } else {
                    (*t >= INSERT_S && *core_ready).then(|| Phase::Playing {
                        cart: std::mem::take(cart),
                    })
                }
            }
            Phase::Ejecting { t, .. } => {
                if self.screen <= 0.0 && !flushing {
                    let was = *t;
                    // Every cart comes out as quickly as a Game Boy pak, an NES or SNES one the
                    // way it went in (Roy).
                    *t += dt;
                    touched = was < 0.0 && *t >= 0.0;
                }
                (*t >= EJECT_S).then_some(Phase::Shelf)
            }
            _ => None,
        };
        if touched {
            self.sfx = Some(match self.phase {
                Phase::Ejecting { .. } => Sfx::Eject,
                _ => Sfx::Insert,
            });
        }
        if sgb_in {
            self.phase = Phase::Shelf;
            match self.sk_entering {
                true => self.seat_sk(),
                false => self.seat_sgb(),
            }
        } else if let Some(phase) = next {
            self.phase = phase;
            self.refused_from = None;
            let seated = match &self.phase {
                Phase::Playing { cart } => Some(cart.clone()),
                _ => None,
            };
            if seated.is_none() {
                self.link_loaded = None;
            }
            self.record_cart(seated);
        }
        self.step_screen(dt);
    }

    pub(super) fn step_screen(&mut self, dt: f32) {
        // Leaving Game Settings, the picture shuts like a TV going off (Roy 6-dec).
        let lit = matches!(self.phase, Phase::Playing { .. } | Phase::Polaroids { .. })
            || (matches!(self.phase, Phase::GameSettings { .. }) && self.gs_closing.is_none());
        // Coming back from the boot screen's picture, the game is simply there: no fade.
        if self.resume_picture.is_some() || self.picture_wanted {
            self.screen = if lit { 1.0 } else { 0.0 };
        }
        let step = if lit {
            dt / POWER_ON_S
        } else {
            -dt / POWER_OFF_S
        };
        self.screen = (self.screen + step).clamp(0.0, 1.0);
        let docked = matches!(
            self.phase,
            Phase::Shelf | Phase::Inserting { .. } | Phase::Ejecting { .. }
        );
        let sliding = matches!(
            self.phase,
            Phase::Inserting { .. }
                | Phase::Playing { .. }
                | Phase::Polaroids { .. }
                | Phase::Ejecting { .. }
        );
        let reach = if sliding { dt / POWER_ON_S } else { 1.0 };
        self.lift = match docked {
            true => (self.lift - reach).max(0.0),
            false => (self.lift + reach).min(1.0),
        };
    }

    pub fn set_panel(&mut self, panel: (u32, u32)) {
        self.panel = panel;
    }

    /// Whether a game's picture fills the panel on a 3:2 panel, drawn on the full-width canvas
    /// with no bezel: a GBA game (720x480 is its picture at 3x), and a Game Boy or Game Boy
    /// Color game, full screen or with its ground run to the edges (Roy: no black bars).
    pub fn game_fills(&self) -> bool {
        slot_gfx::framed(self.panel)
            && match self.playing_platform() {
                Platform::Gba | Platform::Gb | Platform::Gbc => true,
                // The TV's 4:3 picture, unless chosen across the whole screen.
                Platform::Nes => self.state.tv_full_nes,
                Platform::Snes => self.state.tv_full_snes,
                Platform::Md => self.state.tv_full_md,
                Platform::Psx => false,
            }
    }

    pub fn layout(&self) -> Layout {
        if self.game_fills() {
            return Layout::Native;
        }
        if matches!(self.phase, Phase::Playing { .. }) && self.in_game_menu_shown().is_some() && self.reader.is_none() {
            return IN_GAME_MENU;
        }
        if matches!(self.phase, Phase::GameSettings { .. }) {
            return IN_GAME_MENU;
        }
        match &self.phase {
            Phase::Playing { .. } | Phase::Polaroids { .. } => Layout::Framed,
            Phase::Ejecting { .. } if self.overlay_slide() > 0.0 => Layout::Framed,
            Phase::Doze { cart: Some(_) } => Layout::Framed,
            _ => Layout::Native,
        }
    }

    pub fn canvas(&self) -> Canvas {
        Canvas::of(self.layout(), self.panel)
    }

    pub fn overlay_slide(&self) -> f32 {
        match &self.phase {
            Phase::Ejecting { t, .. } => ((-t - (EJECT_HOLD_S - POWER_ON_S)) / POWER_ON_S)
                .clamp(0.0, 1.0)
                .min(self.eject_overlay),
            Phase::Playing { .. } | Phase::Polaroids { .. } | Phase::Doze { cart: Some(_) } => {
                self.lift
            }
            _ => 0.0,
        }
    }

    pub(super) fn framed_panel(&self) -> bool {
        slot_gfx::framed(self.panel)
    }

    pub(super) fn draw_powering(&self, out: &mut Vec<Draw>) {
        out.push(Draw::Rect {
            x: 0.0,
            y: 0.0,
            w: self.canvas().w,
            h: OUT_H as f32,
            colour: [0.0, 0.0, 0.0, 1.0],
        });
        if self.game_ready && self.screen > 0.0 {
            out.push(Draw::Game);
        }
    }

    pub fn screen_power(&self) -> f32 {
        self.screen
    }

    pub fn set_game_ready(&mut self, ready: bool) {
        self.game_ready = ready;
    }

    pub fn game_ready(&self) -> bool {
        self.game_ready
    }

    pub fn game_visible(&self) -> bool {
        self.game_ready && self.screen > 0.0
    }

    pub fn tick_ms(&mut self, now: Millis) {
        self.clock = self.clock.max(now as f64);
        self.timers();
    }

    /// Count the seconds a game is really running towards its wear, and save them now and then
    /// (every minute while playing, and at once when play stops: eject, doze, power off).
    pub(super) fn track_play(&mut self) {
        let now = self.now();
        let playing = matches!(self.phase, Phase::Playing { .. }) && self.game_ready;
        let last = self.play_tick.replace(now);
        if playing {
            if let (Some(last), Some((platform, stem))) = (last, self.cart_in_slot()) {
                // A long gap (sleep, a stalled frame) is not play time.
                let dt = now.saturating_sub(last).min(1000) as u64;
                let key = slot_store::wear::key(platform, &stem);
                // A game that is played had its dust blown off first: it comes back clean (Roy).
                if self.wear.dust_level(&key, self.utc_secs().max(0) as u64) > 0 {
                    self.clear_dust(&key);
                }
                let before = self.wear.get(&key).play_secs;
                self.play_unsaved_ms += dt;
                let whole = self.play_unsaved_ms / 1000;
                if whole > 0 {
                    self.play_unsaved_ms -= whole * 1000;
                    let utc = self.utc_secs().max(0) as u64;
                    self.wear.add_play(&key, whole, utc);
                    self.wear_dirty = true;
                }
                if self.wear.get(&key).play_secs / 60 != before / 60 {
                    self.save_wear();
                }
            }
        } else if self.wear_dirty {
            self.save_wear();
        }
    }

    pub(super) fn save_wear(&mut self) {
        self.wear_dirty = false;
        if let Some(root) = &self.root {
            if let Err(e) = self.wear.write(root) {
                eprintln!("slot: wear: could not save: {e}");
            }
        }
    }

    pub(super) fn timers(&mut self) {
        if let Some(since) = self.power_held_since {
            // A tap sleeps; held past it, the bar counts down to powering off.
            let held = self.now().saturating_sub(since);
            // The bar waits a beat past the tap, so a tap never flashes it.
            let start = slot_input::POWER_TAP_MS + POWER_BAR_DELAY_MS;
            if held >= start {
                let span = slot_input::POWER_HOLD_MS - start;
                let done = (held - start).min(span) * 100 / span;
                self.hud.show(HudKind::Power, done as u8, false, self.now());
            }
        }
        self.play_hold();
        self.track_play();
        self.finish_blow();
        self.repeat_held_dir();
        if self.auto_sleep_expired() {
            self.doze();
            self.doze_locked = false;
        }
        if self.deep_sleep_due() {
            self.deep_sleep();
        }
        if self.doze_expired() {
            self.on_doze_timeout();
        }
        self.settle_loading_mark();
        if self.now() >= self.autosave_at.min(self.resume_at) {
            self.autosave();
        }
        if self.now() >= self.card_check_at {
            self.card_check_at = self.now() + CARD_CHECK_MS;
            self.card_read_only = self.power.as_ref().is_some_and(|p| p.card_read_only());
        }
        let failing = self.card_writes.failing() || self.card_read_only;
        if failing != self.hud.alarmed() {
            eprintln!(
                "slot: card: alarm {} (read-only {})",
                if failing { "on" } else { "off" },
                self.card_read_only
            );
            self.log_card(failing);
        }
        self.hud.set_alarm(failing, self.now());
        if self.now() >= self.battery_at {
            self.battery_at = self.now() + BATTERY_POLL_MS;
            self.battery = self.power.as_ref().and_then(|p| p.battery());
            self.buzz_on_charger();
            if let Some(b) = self.battery {
                self.on_battery(b);
            }
        }
        self.hud.tick(self.now());
        if let Some((toast, at)) = self.hud.said_at() {
            if self.toast_buzzed != Some(at) {
                self.toast_buzzed = Some(at);
                if let Some(b) = Buzz::for_toast(toast) {
                    self.buzz(b);
                }
            }
        }
        if self.now() >= self.headphones_at {
            self.headphones_at = self.now() + HEADPHONES_POLL_MS;
            self.bt_connected = crate::audio::bt_route().is_some();
            // Connected devices that drop say so (Roy 22-nov).
            let wifi = self.home_wifi_on() && self.radio.home_connected();
            if self.was_bt && !self.bt_connected {
                self.hud.toast(Toast::BtDisconnected, self.now());
            }
            if self.was_wifi && !wifi && self.home_wifi_on() {
                self.hud.toast(Toast::WifiDisconnected, self.now());
            }
            if self.links_seen {
                if !self.was_bt && self.bt_connected {
                    self.hud.toast(Toast::BtConnected, self.now());
                }
                // A join in progress says so itself when it is through.
                if !self.was_wifi && wifi && self.joining.is_none() {
                    self.hud.toast(Toast::WifiConnected, self.now());
                    self.hud.toast(Toast::ManagerOn, self.now());
                }
            }
            self.links_seen = true;
            self.was_bt = self.bt_connected;
            self.was_wifi = wifi;
            let on = self.power.as_ref().is_some_and(|p| p.headphones()) || self.bt_connected;
            if on != self.headphones {
                self.headphones = on;
                self.hud.set_headphones(on);
                let now = self.now();
                self.hud
                    .show(HudKind::Volume, self.output_volume(), self.muted(), now);
            }
        }
        if self.now() >= self.charge_at {
            self.charge_at = self.now() + CHARGE_POLL_MS;
            if let (Some(power), Some(b)) = (self.power.as_ref(), self.battery.as_mut()) {
                b.charge = power.charge();
            }
            self.buzz_on_charger();
            let state = self.led_state();
            self.set_led(state);
        }
        if let Some(GameMenu::Linked {
            since,
            opened: false,
            ..
        }) = self.game_menu
        {
            if self.now().saturating_sub(since) >= LINKED_HOLD_MS {
                self.game_menu = None;
            }
        }
        if let Some(GameMenu::Unplug { role, since }) = self.game_menu {
            if self.now().saturating_sub(since) >= UNPLUG_HOLD_MS {
                self.game_menu = match std::mem::take(&mut self.unplug_to_pick) {
                    true => Some(GameMenu::Pick(role)),
                    false => None,
                };
            }
        }
        if let Some(at) = self.link.as_ref().and_then(|s| s.lost_at) {
            if self.now().saturating_sub(at) >= LINK_LOST_MS {
                self.end_link();
            }
        }
    }

    pub fn led_state(&self) -> LedState {
        let Some(b) = self.battery else {
            return LedState::Running;
        };
        match b.charge {
            Charge::Charging => LedState::Charging,
            Charge::Full => LedState::Charged,
            _ if b.percent <= BATTERY_LOW => LedState::Low,
            _ => LedState::Running,
        }
    }

    pub(super) fn set_led(&mut self, state: LedState) {
        if self.shutting_down() && state != LedState::Off {
            return;
        }
        if self.last_led == Some(state) {
            return;
        }
        self.last_led = Some(state);
        if let Some(power) = self.power.as_mut() {
            power.set_led(state);
        }
    }

    pub(super) fn restock_recents(&mut self) {
        let carts: Vec<Cart> = match self.state.show_recents {
            true => self
                .state
                .recents
                .iter()
                .filter_map(|r| {
                    self.carts()
                        .find(|c| c.platform == r.platform && c.stem == r.stem)
                })
                .cloned()
                .collect(),
            false => Vec::new(),
        };
        self.restock(RECENTS_AT, carts);
        // A game just put away has a new last moment: look its photos up again.
        let old = self.shelves[RECENTS_AT].1.forget_photos();
        self.orphaned.extend(old);
        self.mark_stars();
    }

    pub(super) fn restock_favorites(&mut self) {
        let favorites_on = self.state.favorite_mark != FavoriteMark::Off;
        let mut carts: Vec<Cart> = self
            .carts()
            .filter(|c| favorites_on && self.state.is_favorite(c.platform, &c.stem))
            .cloned()
            .collect();
        carts.sort_by(|a, b| {
            (slot_store::sort_key(&a.stem), a.platform as u8)
                .cmp(&(slot_store::sort_key(&b.stem), b.platform as u8))
        });
        self.restock(FAVORITES_AT, carts);
        self.mark_stars();
    }

    /// The Deck in the order the games were laid on it; empty, and so passed by, when hidden.
    pub(super) fn restock_deck(&mut self) {
        let carts: Vec<Cart> = match self.state.show_deck {
            true => self
                .state
                .deck
                .iter()
                .filter_map(|d| {
                    self.carts()
                        .find(|c| c.platform == d.platform && c.stem == d.stem)
                })
                .cloned()
                .collect(),
            false => Vec::new(),
        };
        self.restock(DECK_AT, carts);
        self.mark_stars();
    }

    /// X on a cart: lay it on the Deck, or take it off; a bar says which.
    pub(super) fn toggle_deck(&mut self) {
        let Some(cart) = self.shelf().carts.get(self.shelf().index) else {
            return;
        };
        let (platform, stem) = (cart.platform, cart.stem.clone());
        let on = self.state.toggle_deck(platform, &stem);
        let shelf_at = self.shelf_at;
        self.restock_deck();
        self.shelf_emptied(shelf_at);
        self.say_deck(on);
        self.persist();
    }

    pub(super) fn say_deck(&mut self, on: bool) {
        let toast = if on { Toast::DeckOn } else { Toast::DeckOff };
        self.hud.toast(toast, self.now());
    }

    pub(super) fn restock(&mut self, at: usize, carts: Vec<Cart>) {
        let stocked = &self.shelves[at].1.carts;
        if stocked.len() == carts.len()
            && stocked
                .iter()
                .zip(&carts)
                .all(|(a, b)| a.platform == b.platform && a.stem == b.stem)
        {
            return;
        }
        // The shelf stays on the cart it stood at (or the same place when that one is gone).
        let was = {
            let shelf = &self.shelves[at].1;
            shelf.carts.get(shelf.index).map(|c| (c.platform, c.stem.clone())).map(|k| (k, shelf.index))
        };
        let old = self.shelves[at].1.restock(carts);
        self.orphaned.extend(old);
        if let Some(((platform, stem), index)) = was {
            let shelf = &mut self.shelves[at].1;
            let found = shelf.carts.iter().position(|c| c.platform == platform && c.stem == stem);
            match found.or(shelf.carts.len().checked_sub(1).map(|last| index.min(last))) {
                Some(i) => shelf.select(i),
                None => {}
            }
        }
        let empty = self.shelves[at].1.carts.is_empty();
        if self.shelf_at == at && empty {
            self.shelf_at = self.next_shelf(1).unwrap_or(0);
        }
    }

    pub(super) fn toggle_favorite(&mut self) {
        let Some(cart) = self.shelf().carts.get(self.shelf().index) else {
            return;
        };
        let (platform, stem) = (cart.platform, cart.stem.clone());
        self.state.toggle_favorite(platform, &stem);
        let shelf_at = self.shelf_at;
        self.restock_favorites();
        self.shelf_emptied(shelf_at);
        self.persist();
    }

    /// B on the shelf: blow the dust off the cart in the middle. The cart takes a small shove
    /// and the grains fly; halfway through the puff the cart is drawn again clean. Without dust
    /// it only rocks a little.
    pub(super) fn blow(&mut self) {
        if self.blow_due.is_some() {
            return;
        }
        let shelf = self.shelf();
        let Some(cart) = shelf.carts.get(shelf.index) else {
            return;
        };
        let key = slot_store::wear::key(cart.platform, &cart.stem);
        let dusty = self.wear.dust_level(&key, self.utc_secs().max(0) as u64) > 0;
        self.shelf_mut().start_puff(dusty);
        if dusty {
            self.blow_due = Some((key, self.now() + BLOW_CLEAN_MS));
        }
    }

    /// The moment in a puff that the dust is really gone: written to the wear book, and every
    /// copy of the cart on the shelves drawn again.
    pub(super) fn finish_blow(&mut self) {
        let Some((key, due)) = &self.blow_due else {
            return;
        };
        if self.now() < *due {
            return;
        }
        let key = key.clone();
        self.blow_due = None;
        self.clear_dust(&key);
        // in, unless the shelf moved on to another cart meanwhile
        if let Some(clean) = self.insert_after_blow.take() {
            let shelf = self.shelf();
            let same = shelf
                .carts
                .get(shelf.index)
                .is_some_and(|c| slot_store::wear::key(c.platform, &c.stem) == key);
            if same {
                self.insert(clean);
            }
        }
    }

    /// The cart's dust gone: written to the wear book, and every copy of the cart on the
    /// shelves drawn again.
    pub(super) fn clear_dust(&mut self, key: &str) {
        self.wear.blow(key, self.utc_secs().max(0) as u64);
        self.save_wear();
        for (_, shelf) in &mut self.shelves {
            for index in 0..shelf.carts.len() {
                let cart = &shelf.carts[index];
                if slot_store::wear::key(cart.platform, &cart.stem) == *key {
                    self.orphaned.extend(shelf.take_face(index));
                    self.orphaned.extend(shelf.take_interior(index));
                }
            }
        }
    }

    /// Every cart drawn again (dust and wear switched on or off).
    pub(super) fn reface_all(&mut self) {
        for (_, shelf) in &mut self.shelves {
            for index in 0..shelf.carts.len() {
                self.orphaned.extend(shelf.take_face(index));
                self.orphaned.extend(shelf.take_interior(index));
            }
        }
    }

    /// X on the Recents shelf takes the selected game off it (Roy, for kids who try many
    /// games); the cursor stays on the same spot, and an emptied shelf hands over to the next.
    pub(super) fn forget_recent(&mut self) {
        let shelf = &self.shelves[RECENTS_AT].1;
        let Some(cart) = shelf.carts.get(shelf.index) else {
            return;
        };
        let (platform, stem, index) = (cart.platform, cart.stem.clone(), shelf.index);
        self.state.forget_recent(platform, &stem);
        self.restock_recents();
        let shelf = &mut self.shelves[RECENTS_AT].1;
        if self.shelf_at == RECENTS_AT && !shelf.carts.is_empty() {
            shelf.select(index.min(shelf.carts.len() - 1));
        }
        self.shelf_emptied(RECENTS_AT);
        self.persist();
    }

    /// Renames the shelf on screen when a restock moved the cursor off `shelf_at`.
    pub(super) fn shelf_emptied(&mut self, shelf_at: usize) {
        if self.shelf_at != shelf_at {
            self.shelf_platform = slot_ui::Printed::default();
            self.slot_letter = None;
            self.shelf_named = None;
            self.name_pending = true;
        }
    }

    pub(super) fn record_cart(&mut self, cart: Option<String>) {
        let platform = self.seated_cart().map(|c| c.platform);
        if let (Some(stem), Some(platform)) = (&cart, platform) {
            let first = self.state.recents.first();
            if first.is_none_or(|r| r.platform != platform || r.stem != *stem) {
                let stem = stem.clone();
                self.state.played(platform, &stem);
                self.restock_recents();
                self.persist();
            }
        }
        let sgb = cart.is_some() && self.sgb;
        if self.state.cart == cart
            && self.state.cart_platform == platform
            && self.state.cart_sgb == sgb
        {
            return;
        }
        self.state.cart = cart;
        self.state.cart_platform = platform;
        self.state.cart_sgb = sgb;
        self.persist();
    }

    pub(super) fn persist(&self) {
        let Some(root) = &self.root else {
            return;
        };
        self.state_writer.flush();
        let written = write_slot_state(root, &self.state);
        if let Err(e) = &written {
            eprintln!("slot: slot.state: {e}");
        }
        self.card_writes.wrote("slot.state", &written);
    }

    pub(super) fn persist_soon(&self) {
        if let Some(root) = &self.root {
            self.state_writer.save(root, &self.state);
        }
    }

    pub fn flush_state(&self) {
        self.state_writer.flush();
    }

    pub fn on_core_ready(&mut self) {
        let Phase::Inserting {
            cart, core_ready, ..
        } = &mut self.phase
        else {
            return;
        };
        *core_ready = true;
        let cart = cart.clone();
        self.retire_refused_resume(&cart);
    }
}
