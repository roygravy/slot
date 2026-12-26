use super::*;

impl App {
    pub(super) fn retire_refused_resume(&mut self, stem: &str) {
        let Some(snapshot) = &self.snapshot else {
            return;
        };
        if snapshot.resume_trusted() || self.resume_unread {
            return;
        }
        if !self.named_core {
            return;
        }
        let Some(root) = &self.root else {
            return;
        };
        if let Some(h) = self.pending_save.take() {
            let _ = h.join();
        }
        let ring = StateRing::new(root, self.platform, self.core, stem);
        match ring.retire_resume(&format_stamp(self.wall_secs())) {
            Ok(Some(to)) => eprintln!(
                "slot: resume: {} refused this state, moved it to {}",
                self.core.as_str(),
                to.display()
            ),
            Ok(None) => {}
            Err(e) => eprintln!("slot: resume: could not move the refused state aside: {e}"),
        }
    }

    pub fn on_core_failed(&mut self) {
        let caught = self.seat();
        let Phase::Inserting { cart, .. } = &mut self.phase else {
            return;
        };
        let cart = std::mem::take(cart);
        self.refuse_out(cart, caught);
    }

    pub(super) fn refuse_out(&mut self, cart: String, caught: f32) {
        let t = (1.0 - caught) * EJECT_S;
        self.phase = Phase::Ejecting { cart, t };
        self.refused_from = Some(t);
        self.hud.toast(Toast::GameFailed, self.now());
    }

    pub fn refuse(&mut self) {
        self.refusal = Some(Refusal::started(self.now()));
    }

    pub fn refusal_active(&self, now: Millis) -> bool {
        self.refusal.is_some_and(|r| r.active(now))
    }

    pub fn seat(&self) -> f32 {
        match &self.phase {
            Phase::Shelf => 0.0,
            Phase::Inserting { t, resumed, .. } => {
                if *resumed {
                    1.0
                } else {
                    (t / SEATED_AT).clamp(0.0, 1.0)
                }
            }
            Phase::Ejecting { t, .. } => 1.0 - (t / EJECT_S).clamp(0.0, 1.0),
            _ => 1.0,
        }
    }

    /// Screen Calibration's bars over its test picture, while buttons are being pressed.
    pub(super) fn draw_screen_colors(&self, out: &mut Vec<Draw>) {
        if let Some(console) = self.calibrate.console() {
            self.draw_cal_bars(console, out);
        }
    }

    pub(super) fn draw_cal_bars(&self, console: &crate::calibrate::Console, out: &mut Vec<Draw>) {
        let Some(faces) = &self.screen_cal_faces else {
            return;
        };
        let sliders = crate::calibrate::sliders(console.step)
            .iter()
            .map(|&label| {
                let (at, from, value) = console.shown(label);
                slot_ui::CalSlider { label, at, from, value }
            })
            .collect();
        slot_ui::ScreenCalView {
            canvas: self.canvas(),
            step: console.step,
            row: console.row,
            sliders,
            shown: console.bars(self.now() as u64),
            opening: console.opening(self.now() as u64),
            faces,
        }
        .draw(out);
    }

    pub fn draw(&self, out: &mut Vec<Draw>) {
        slot_ui::book_frame();
        slot_ui::set_clear_ground(false);
        slot_ui::theme::set_book_light(self.state.book_light);
        slot_ui::set_sgb_band(self.sgb_band());
        slot_ui::set_ps_band(self.slot_platform() == Platform::Psx);
        // A resumed game's cart goes in over black: no wallpaper there to see through the slot.
        let resumed = matches!(self.phase, Phase::Inserting { resumed: true, .. });
        self.set_slot_frost(if resumed { 0.0 } else { 1.0 });
        // North America (Honolulu to Halifax) says Genesis, the rest Mega Drive.
        let west = match self.state.time_zone.and_then(slot_store::zone_named) {
            Some(zone) => zone.standard_min <= -240,
            None => (-600..=-240).contains(&self.state.utc_offset_min),
        };
        slot_store::set_america(west);
        slot_ui::set_md_band(self.slot_platform() == Platform::Md && !self.sgb_band());
        slot_ui::set_sk_band(self.sk_band());
        let face = self.ground_face();
        let ground = self.shadow_grounds.iter().find(|(f, _)| Some(*f) == face);
        slot_ui::set_shadow_ground(ground.map(|(_, g)| g.clone()), self.canvas().w);
        // Screen Calibration's test picture covers everything.
        if self.calibrate.picture().is_some() {
            // The picture opens from a line like a game's screen turning on.
            let fade = self.calibrate.console().map_or(1.0, |c| (c.opening(self.now() as u64) * 680.0 / 1000.0 / POWER_ON_S).min(1.0));
            if fade < 1.0 {
                // The menu it came from stays under the picture as that fades in.
                match self.menu_leave {
                    Some((_, row)) => self.draw_quick_page(&row, true, out),
                    None => self.draw_under_book(out),
                }
            }
            let pic = out.len();
            self.calibrate.draw(out, self.now() as u64);
            // The manual drops off the picture as when the menu closes, the picture coming
            // into focus (Roy 19-nov).
            // The screen, bars and all, lies under the manual: it never shows through it.
            let bars = out.len();
            self.draw_screen_colors(out);
            let _ = bars;
            crate::calibrate::squash(&mut out[pic..], fade);
            slot_ui::book_closing(out, self.now(), self.canvas().w, true, true, true);
            // The black top bar over it: "saved" after A, the volume bar.
            self.hud.draw(self.canvas(), self.now(), out);
            return;
        }
        let start = out.len();
        // Game Settings: the menu stays put under the turning-on and turning-off picture.
        if matches!(self.phase, Phase::GameSettings { .. }) && (self.screen < 1.0 || self.gs_closing.is_some()) {
            self.draw_quick_page(&self.explain_row, false, out);
        }
        if !self.draw_menu_scene(out) {
            self.draw_every(out);
        }
        // To About and back: the menu stays put, the page fades in and out over it.
        {
            let now = self.now() as u64;
            let is_about = matches!(self.phase, Phase::About);
            let (was, at) = self.about_fade.get();
            let at = if is_about != was { now } else { at };
            self.about_fade.set((is_about, at));
            let t = now.saturating_sub(at) as f32 / 150.0;
            if at != 0 && t < 1.0 {
                let k = t * t * (3.0 - 2.0 * t);
                if is_about {
                    let page: Vec<Draw> = out.drain(start..).collect();
                    self.draw_quick_page(&QuickRow::About, false, out);
                    let from = out.len();
                    out.extend(page);
                    Self::fade_draws(&mut out[from..], k);
                } else {
                    let from = out.len();
                    self.draw_about_page(out);
                    Self::fade_draws(&mut out[from..], 1.0 - k);
                }
            }
        }
        // The other menu screens (lists, keyboard, clock, Buttons) come in as one soft whole.
        let page_key = match (&self.phase, &self.list_page) {
            (Phase::QuickMenu { .. }, Some(p)) => Some(0x100 + p.kind as usize),
            (Phase::Buttons { .. }, _) => Some(0x200),
            (Phase::SetClock { .. }, _) => Some(0x300),
            _ => None,
        };
        if let Some(key) = page_key {
            let k = slot_ui::page_in(key, self.now() as u64, 1);
            if k < 1.0 {
                let w = self.canvas().w;
                for d in &mut out[start..] {
                    if matches!(d, Draw::Rect { w: rw, h, .. } if *rw >= w && *h >= OUT_H as f32) || matches!(d, Draw::Part { w: rw, h, .. } if *rw >= w && *h >= OUT_H as f32) {
                        continue;
                    }
                    Self::fade_draws(std::slice::from_mut(d), k);
                }
            }
        }
        // Back from Screen Calibration: the picture fades out over the menu.
        if matches!(self.phase, Phase::QuickMenu { .. }) {
            let now = self.now() as u64;
            let from = out.len();
            self.calibrate.draw_fade_out(out, now, POWER_OFF_S * 1000.0, |o| {
                if let Some(console) = self.calibrate.left_console(now) {
                    self.draw_cal_bars(console, o);
                }
            });
            let _ = from;
        }
        // The manual coming back from a screen of its own is soft, and comes sharp.
        slot_ui::book_slow_blur_draw(out, self.now());
        // The manual put away falls off the screen: to the game the slow way (soft while it
        // drops, then the game sharp), to the menu it shuts as it goes.
        if !self.shutting_down() { slot_ui::book_closing(out, self.now(), self.canvas().w, false, self.reader_away.is_some() || self.screen_menu_on() || matches!(self.phase, Phase::Polaroids { .. }), self.reader_away.is_some()); }
        // A refusal in a menu (States or Screenshots with nothing in them): its words shake no.
        let in_menu = matches!(self.phase, Phase::QuickMenu { .. }) || self.in_game_menu.is_some();
        let dx = self.refusal.map_or(0.0, |r| r.offset(self.now()));
        if in_menu && dx != 0.0 {
            let button = self.ra_button.map(|(t, _, _)| t);
            for d in &mut out[start..] {
                match d {
                    Draw::Tint { x, .. } | Draw::Slice { x, .. } => *x += dx,
                    // The achievements button shakes with its words.
                    Draw::Tex { x, tex, .. } if Some(*tex) == button => *x += dx,
                    _ => {}
                }
            }
        }
    }

    /// The main menu's page for `row` (also drawn fading out as Screen Calibration or Game
    /// Settings comes in).
    /// The menu opening from the shelf and closing back (Roy 7-dec): the slot sinks, the carts
    /// move aside and up, the picture dims and the menu grows out of the middle. True when it
    /// drew the frame.
    pub(super) fn draw_menu_scene(&self, out: &mut Vec<Draw>) -> bool {
        let now = self.now() as u64;
        let is_menu = matches!(self.phase, Phase::QuickMenu { .. }) && !self.manager_page_open();
        // Opening 360 ms, closing 300 ms (was 600 both ways, Roy 9-dec: snappier).
        let ms: f32 = if is_menu { 360.0 } else { 300.0 };
        let (was, at, last, was_shelf, animate) = self.menu_scene.get();
        let row = if let Phase::QuickMenu { row } = &self.phase { *row } else { last };
        let on_shelf = matches!(self.phase, Phase::Shelf) && self.core_picker.is_none() && self.shell_picker.is_none() && self.shots.is_none();
        let (at, animate) = if is_menu != was {
            (now, if is_menu { was_shelf } else { on_shelf })
        } else {
            (at, animate)
        };
        self.menu_scene.set((is_menu, at, row, matches!(self.phase, Phase::Shelf), animate));
        let t = now.saturating_sub(at) as f32 / ms;
        if !animate || t >= 1.0 || self.calibrate.picture().is_some() {
            return false;
        }
        // one steady glide over the whole time, so it never stops while the picture still dims
        // One run u from 0 (shelf) to 1 (menu); closing runs it backwards. The shelf goes away
        // and the picture darkens first, then the menu's words come in row by row.
        let u = if is_menu { t } else { 1.0 - t }.clamp(0.0, 1.0);
        let sm = |x: f32| {
            let x = x.clamp(0.0, 1.0);
            x * x * (3.0 - 2.0 * x)
        };
        let away = sm(u / 0.6);
        // The move itself is one plain ease-out that ends together with the words coming in, so the
        // shelf never stands still while the menu is still arriving.
        let x = (u / 0.75).clamp(0.0, 1.0);
        let e = 1.0 - (1.0 - x) * (1.0 - x);
        let fadeamt = away;
        let c = self.canvas();
        self.draw_background(out);
        let from = out.len();
        self.shelf().draw_row(c, None, 0.0, 0.0, 1.0, out);
        for d in &mut out[from..] {
            // The dark/light room behind the carts stays put and fades away, it does not slide.
            if let Draw::Mul { w, h, colour, .. } | Draw::Dim { w, h, colour, .. } | Draw::Shade { w, h, colour, .. } = d {
                if *w >= c.w && *h >= c.h {
                    let k = 1.0 - fadeamt;
                    colour[0] *= k;
                    colour[1] *= k;
                    colour[2] *= k;
                    colour[3] *= k;
                    continue;
                }
            }
            // The spotlight's light (floor pool, halos) fades out with the room, so no glow
            // stays behind at the top when the carts have gone.
            if let Draw::Light { alpha, .. } = d {
                *alpha *= 1.0 - fadeamt;
            }
            let (x, w) = match d {
                Draw::Rect { x, w, .. } | Draw::Tex { x, w, .. } | Draw::Part { x, w, .. } | Draw::Turned { x, w, .. } | Draw::Tint { x, w, .. } | Draw::Shade { x, w, .. } | Draw::Light { x, w, .. } | Draw::Dim { x, w, .. } | Draw::Mul { x, w, .. } | Draw::Slice { x, w, .. } => (*x, *w),
                _ => continue,
            };
            let side = x + w / 2.0 - c.w / 2.0;
            // a whole cart moves by the same amount, whichever of its parts this is
            let dx = if side.abs() > 125.0 { side.signum() * 170.0 * e } else { 0.0 };
            Self::shift_draw(d, dx, -380.0 * e);
        }
        let from = out.len();
        self.draw_idle_slot(out);
        for d in &mut out[from..] {
            Self::shift_draw(d, 0.0, 150.0 * e);
        }
        let from = out.len();
        slot_ui::set_clear_ground(true);
        self.draw_quick_page(&row, false, out);
        let m = ((u - 0.5) / 0.5).clamp(0.0, 1.0) * 1.5;
        for d in &mut out[from..] {
            let (y, h, wide) = match d {
                Draw::Rect { y, h, w, .. } => (*y, *h, *w >= c.w && *h >= OUT_H as f32),
                Draw::Tex { y, h, .. } | Draw::Part { y, h, .. } | Draw::Tint { y, h, .. } | Draw::Shade { y, h, .. } | Draw::Slice { y, h, .. } => (*y, *h, false),
                _ => continue,
            };
            if wide {
                // the dark see-through layer follows the shelf going away
                Self::fade_draws(std::slice::from_mut(d), fadeamt);
                continue;
            }
            // later rows start later
            let p = sm(m - 0.5 * (y + h / 2.0) / OUT_H as f32);
            Self::shift_draw(d, 0.0, 14.0 * (1.0 - p));
            Self::fade_draws(std::slice::from_mut(d), p);
        }
        true
    }

    pub(super) fn shift_draw(d: &mut Draw, dx: f32, dy: f32) {
        match d {
            Draw::Rect { x, y, .. } | Draw::Tex { x, y, .. } | Draw::Part { x, y, .. } | Draw::Turned { x, y, .. } | Draw::Tint { x, y, .. } | Draw::Shade { x, y, .. } | Draw::Light { x, y, .. } | Draw::Dim { x, y, .. } | Draw::Mul { x, y, .. } | Draw::Slice { x, y, .. } | Draw::Tilt { x, y, .. } => {
                *x += dx;
                *y += dy;
            }
            _ => {}
        }
    }

    pub(super) fn draw_quick_page(&self, row: &QuickRow, under: bool, out: &mut Vec<Draw>) {
        if under {
            slot_ui::set_clear_ground(!self.manager_page_open());
            // The shelf's carts and slot have moved away: only its wallpaper stays under the menu.
            if self.manager_page_open() {
                self.draw_under_book(out);
            } else {
                self.draw_background(out);
            }
        }
                QuickMenu {
                row: *row,
                hidden: &self.hidden_rows(),
                nearby: &self.quick_nearby,
                joined: self.joined().1,
                signal: self.joined_seen().map_or(0, |s| bars(s.signal)),
                texts: &self.quick_texts,
                names: &self.quick_names,
                busy: self.bt_busy.as_ref().and_then(|mac| {
                    let (mine, other) = self.bt_split();
                    mine.iter()
                        .position(|d| &d.mac == mac)
                        .map(|k| QuickRow::BT_MINE[k])
                        .or_else(|| other.iter().position(|d| &d.mac == mac).map(|k| QuickRow::BT_OTHER[k]))
                }),
                busy_too: None,
                bt_connected: self.bt_device(*row).is_some_and(|d| d.connected),
                title: self.quick_title.filter(|_| row.page() == QuickRow::NET_DETAILS),
                now: self.now(),
                values: {
                    self.set_slider_levels();
                    QuickRow::ALL.map(|r| self.quick_value(r))
                },
                clock: self.quick_clock_faces,
                network: self.quick_network_faces,
                zone: self.quick_zone_faces,
                // Each page has at most one locked row: Gameplay's Achievements without a login.
                locked: if row.page() == QuickRow::SLEEP {
                    (!self.ra_login()).then_some(QuickRow::RaToggle)
                } else if row.page() == QuickRow::GAME {
                    (!self.state.vibration).then_some(QuickRow::Rumble)
                } else if row.page() == QuickRow::GENERAL {
                    (self.state.favorite_mark == FavoriteMark::Off).then_some(QuickRow::FavoriteGold)
                } else if !self.state.home_wifi_enabled {
                    Some(QuickRow::AutoTime)
                } else if self.joined().1 == slot_ui::Joined::NotConnected {
                    Some(QuickRow::ConnectedTo)
                } else {
                    self.state.auto_time.then_some(QuickRow::DateTime)
                },
                locked_too: None,
                locked_rows: if row.page() == QuickRow::GENERAL_SCREEN && !self.state.night_shift {
                    &QuickRow::NIGHT_ROWS
                } else {
                    &[]
                },
                wallpaper: self.quick_wallpaper_faces,
                faces: self.quick_menu_faces.as_ref(),
                ground: self.menu_ground(),
                palette: self.quick_palette_faces,
                gba_bezel: self.quick_bezel_faces[bezel_slot(Platform::Gba)],
                gb_bezel: self.quick_bezel_faces[bezel_slot(Platform::Gb)],
                gbc_bezel: self.quick_bezel_faces[bezel_slot(Platform::Gbc)],
                bezel: None,
                over_game: false,
                canvas: self.canvas(),
                ink: self.menu_ink(),
                first: self.menu_first(*row, &self.hidden_rows()),
                named_as: if self.state.gb_palettes {
                    &[]
                } else {
                    &[(QuickRow::GbShader, QuickRow::GbcShader)]
                },
            }
            .draw(out)
    }

    pub(super) fn draw_every(&self, out: &mut Vec<Draw>) {
        match &self.shots {
            Some(view) if !self.capturing && !self.shutting_down() => {
                self.draw_shots(view, out);
                if !self.shot_pending {
                    self.hud.draw(self.canvas(), self.now(), out);
                }
            }
            _ => self.draw_screen(out),
        }
        if let (false, Some(at)) = (self.capturing, self.shot_flash) {
            let t = self.now().saturating_sub(at) as f32 / SHOT_FLASH_MS as f32;
            if t < 1.0 {
                let alpha = 0.9 * (1.0 - t) * (1.0 - t);
                out.push(Draw::Rect {
                    x: 0.0,
                    y: 0.0,
                    w: self.canvas().w,
                    h: OUT_H as f32,
                    colour: [1.0, 1.0, 1.0, alpha],
                });
            }
        }
    }

    pub(super) fn draw_screen(&self, out: &mut Vec<Draw>) {
        if self.capturing {
            out.push(Draw::Game);
            return;
        }
        if let Some(tex) = self.resume_picture {
            if !(matches!(self.phase, Phase::Playing { .. }) && self.game_ready) {
                out.push(Draw::Tex {
                    x: 0.0,
                    y: 0.0,
                    w: self.canvas().w,
                    h: OUT_H as f32,
                    tex,
                    alpha: 1.0,
                });
                return;
            }
        }
        // An open manual stays as it is while it powers down (Roy 22-nov, as the reader).
        let book_up = self.reader.is_some() || self.in_game_menu.is_some() || matches!(self.phase, Phase::QuickMenu { .. });
        if self.shutting_down() && !book_up {
            out.push(Draw::Rect {
                x: 0.0,
                y: 0.0,
                w: self.canvas().w,
                h: OUT_H as f32,
                colour: [0.0, 0.0, 0.0, 1.0],
            });
            // Straight to black: no words while it powers down.
            return;
        }
        match &self.phase {
            Phase::SetClock {
                picker, from_menu, ..
            } => {
                self.draw_under_book(out);
                let (line, hint) = match self.clock_faces {
                    Some((line, hint)) => (Some(line), Some(hint)),
                    None => (None, None),
                };
                let back = self
                    .quick_menu_faces
                    .as_ref()
                    .filter(|_| *from_menu)
                    .map(|f| f.legend[0]);
                picker.draw(
                    self.canvas(),
                    self.menu_ground(),
                    self.menu_ink(),
                    line,
                    hint,
                    back,
                    out,
                );
                return;
            }
            Phase::QuickMenu { .. } if self.manager_page_open() => {
                // GRAVY Manager lies on the menu ground like the other menu pages (Roy 6-dec).
                slot_ui::draw_menu_ground(self.canvas(), self.menu_ground(), self.menu_ink(), out)
            }
            Phase::QuickMenu { row } => self.draw_quick_page(row, true, out),
            Phase::Shelf if self.sk_zoom().is_some() => {
                let u = self.sk_zoom().unwrap_or(1.0);
                self.draw_sk_camera(ease(u), ease(((u - 0.35) / 0.65).clamp(0.0, 1.0)), self.shelf_at, out)
            }
            Phase::Ejecting { .. } if self.sk_unzoom().is_some() => {
                if let Some((s, shelf)) = self.sk_unzoom() {
                    let e = 1.0 - ease(s);
                    self.draw_sk_camera(e, ease((1.0 - s / 0.65).clamp(0.0, 1.0)), shelf, out)
                }
            }
            Phase::Shelf if self.sgb_zoom().is_some() => {
                self.draw_sgb_zoom(self.sgb_zoom().unwrap_or(1.0), self.shelf_at, out)
            }
            Phase::Ejecting { .. } if self.sgb_unzoom().is_some() => {
                if let Some((s, shelf)) = self.sgb_unzoom() {
                    // The zoom in reverse: the clear Super Game Boy 2's band first fades back
                    // into its cart with the camera still, as it came (Roy: fading while the
                    // camera already moved glitched). Then off, the shelf going up first; a soft
                    // landing on the SNES.
                    let hold = if self.sgb_model() == Some(slot_ui::SgbModel::Sgb2) {
                        SGB_UNZOOM_FADE
                    } else {
                        0.0
                    };
                    let c = ((s - hold) / (1.0 - hold)).clamp(0.0, 1.0);
                    let e = (1.0 - c) * (1.0 - c);
                    let come = (1.0 - c / 0.6).clamp(0.0, 1.0).powi(2);
                    let u = match hold > 0.0 {
                        true => 1.0 - (1.0 - SGB_CAMERA_PART) * (s / hold).min(1.0),
                        false => 1.0 - s,
                    };
                    self.draw_sgb_camera(e, come, u, shelf, out)
                }
            }
            Phase::Shelf => {
                self.draw_background(out);
                match (self.core_picker_shown(), self.selected_stem()) {
                    _ if self.shell_picker.is_some() => {
                        // The studio: the shelf parts around the cart and fades as it lifts.
                        let picker = self.shell_picker.as_ref().unwrap();
                        let open = ease(picker.openness(self.now()));
                        self.shelf().draw_row(
                            self.canvas(),
                            Some(&picker.stem),
                            0.0,
                            open,
                            1.0 - open,
                            out,
                        );
                        self.draw_idle_slot(out);
                        draw_slot_name(
                            self.canvas(),
                            self.shelf_platform,
                            self.slot_name_alpha() * (1.0 - open),
                            self.shelf_ink().text,
                            out,
                        );
                        slot_ui::draw_slot_title(
                            self.canvas(),
                            self.shelf_title,
                            self.title_alpha() * (1.0 - open),
                            self.shelf_ink().text,
                            out,
                        );
                    }
                    (Some(picker), Some(stem)) => {
                        // As the studio: the shelf parts and fades whole under the page's
                        // ground, no carts left see-through at the sides (Roy 2026-11-07).
                        let open = ease(picker.openness(self.now()));
                        self.shelf().draw_row(
                            self.canvas(),
                            Some(stem),
                            0.0,
                            open,
                            1.0 - open,
                            out,
                        );
                        self.draw_idle_slot(out);
                    }
                    _ => {
                        let leaving = self.shelf_leaving.filter(|i| *i != self.shelf_at);
                        if let Some((_, old)) = leaving.and_then(|i| self.shelves.get(i)) {
                            old.draw_row(self.canvas(), None, 0.0, 0.0, 1.0, out);
                        }
                        self.shelf()
                            .draw_row(self.canvas(), None, self.shelf_shake(), 0.0, 1.0, out);
                        self.draw_idle_slot(out);
                        draw_slot_name(
                            self.canvas(),
                            self.shelf_platform,
                            self.slot_name_alpha(),
                            self.shelf_ink().text,
                            out,
                        );
                        slot_ui::draw_slot_title(
                            self.canvas(),
                            self.shelf_title,
                            self.title_alpha(),
                            self.shelf_ink().text,
                            out,
                        );
                    }
                }
                // Over the Super Game Boy the shelf is all SGB: no console band, no clock.
                if !self.sgb_band() && !self.sk_band() {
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
            }
            Phase::Buttons { page } => {
                self.draw_under_book(out);
                slot_ui::ButtonsHelp {
                    page: *page,
                    faces: self.buttons_faces.as_ref(),
                    ground: self.menu_ground(),
                    canvas: self.canvas(),
                    ink: self.book_ink(),
                    now: self.now(),
                }
                .draw(out);
                return;
            }
            // Its test picture covers everything; see `draw`.
            Phase::ScreenColors => {}
            // The console's own menu is painted into its picture; nothing over it.
            Phase::GameSettings { .. } => {
                if self.screen > 0.0 {
                    out.push(Draw::Game);
                }
                return;
            }
            Phase::ScreenColorsPage => {
                self.draw_under_book(out);
                let Some(faces) = &self.screen_cal_faces else { return };
                self.explain_drawn.set(true);
                let row = self.explain_row;
                let page = slot_ui::BookPage {
                    canvas: self.canvas(),
                    ink: self.book_ink(),
                    chapter: slot_ui::book_chapter(row, false),
                    head: slot_ui::BookHead::None,
                    over_game: false,
                    now: self.now(),
                    key: 0xca1,
                    depth: 2,
                    tabbed: false,
                    sheet: 0,
                };
                let cx = page.begin(out);
                // As the manual's "How to" pages (Game Settings A, Calibration A).
                let (howto, book) = match row {
                    QuickRow::Screen => (&slot_ui::GAME_HOWTO, faces.explain.get(1).unwrap_or(&faces.book)),
                    _ => (&slot_ui::CAL_HOWTO, &faces.book),
                };
                slot_ui::draw_howto(out, self.canvas().centred(640.0).round(), howto, book, page.ink());
                page.finish(out, cx, None, &[]);
                return;
            }
            Phase::About if false && !self.about_book.is_empty() => {
                self.draw_under_book(out);
                // The manual's colophon (v1.4 experiment): no picture, the credits as text.
                let page = slot_ui::BookPage {
                    canvas: self.canvas(),
                    ink: self.book_ink(),
                    chapter: slot_ui::book_chapter(QuickRow::About, false),
                    head: slot_ui::BookHead::Row(QuickRow::About),
                    over_game: false,
                    now: self.now(),
                    key: 0xab0,
                    depth: 1,
                    tabbed: false,
                    sheet: 0,
                };
                let cx = page.begin(out);
                if self.about_sheet_open > 0 {
                    // The type sheet: grey tag on the left, the sample beside it.
                    let (m, _) = page.margins();
                    let x0 = m + slot_ui::BookPage::INSET - 1.0;
                    let mut y = page.row_top(0) + 2.0;
                    for (pair, line) in self.about_sheet.chunks(2).zip(slot_ui::SHEET_LINES) {
                        let [tag, sample] = pair else { continue };
                        if line.0 != self.about_sheet_open {
                            continue;
                        }
                        page.text(out, *sample, x0 + 104.0, y, false);
                        page.text(out, *tag, x0, y + sample.2 as f32 * 0.79 - tag.2 as f32 * 0.79, true);
                        y += (sample.2 as f32 / 1.4 * 1.14).round() + 1.0;
                    }
                    let back: Vec<(TexId, u32)> = self.buttons_faces.as_ref().map(|f| vec![f.legend[0]]).unwrap_or_default();
                    page.finish(out, cx, None, &back);
                    return;
                }
                // As the manual (About B): SPECIFICATIONS, a rule, the rows with a grey line
                // under each; CREDITS, a rule, the credits.
                let book = &self.about_book;
                let n = slot_ui::ABOUT_ROWS;
                let ink = page.ink();
                let ox = self.canvas().centred(640.0).round();
                let (l, r) = (ox + slot_ui::MANUAL_LEFT, ox + slot_ui::MANUAL_RIGHT);
                let put = |out: &mut Vec<Draw>, f: (TexId, u32, u32), x: f32, base: f32, c: [f32; 4]| {
                    let px = f.2 as f32 / 1.5;
                    out.push(Draw::Tint { x: x - 1.0, y: base - (px * 1.1).round(), w: f.1 as f32, h: f.2 as f32, tex: f.0, colour: c });
                };
                let red = slot_ui::MANUAL_RED;
                if let Some(&f) = book.get(2 * n) {
                    put(out, f, l, 92.0, red);
                }
                out.push(Draw::Rect { x: l, y: 100.0, w: r - l, h: 1.0, colour: ink.text });
                let mut y = 126.0;
                for i in 0..n {
                    let (Some(&name), Some(&value)) = (book.get(2 * i), book.get(2 * i + 1)) else { continue };
                    if value.1 <= 10 {
                        continue;
                    }
                    put(out, name, l, y, ink.text);
                    put(out, value, ox + 220.0, y, ink.text);
                    out.push(Draw::Rect { x: l, y: y + 10.0, w: r - l, h: 1.0, colour: [190.0 / 255.0, 190.0 / 255.0, 186.0 / 255.0, 1.0] });
                    y += 30.0;
                }
                if let Some(&f) = book.get(2 * n + 1) {
                    put(out, f, l, y + 14.0, red);
                }
                out.push(Draw::Rect { x: l, y: y + 22.0, w: r - l, h: 1.0, colour: ink.text });
                for (k, &line) in book[2 * n + 2..].iter().enumerate() {
                    put(out, line, l, y + 44.0 + 17.0 * k as f32, ink.text);
                }
                slot_ui::manual_page_no(18);
                let back: Vec<(TexId, u32)> = self.buttons_faces.as_ref().map(|f| vec![f.legend[0]]).unwrap_or_default();
                page.finish(out, cx, None, &back);
                return;
            }
            Phase::About => {
                self.draw_about_page(out);
                return;
            }
            Phase::Inserting { cart, resumed, .. } => {
                if !resumed {
                    self.draw_background(out);
                    self.shelf().draw_row(
                        self.canvas(),
                        Some(cart),
                        0.0,
                        self.recede(cart),
                        1.0,
                        out,
                    );
                }
                self.chrome(cart, 0.0, out);
                // The Super Game Boy goes in with the clock still showing: it goes as the camera
                // closes in.
                if self.sgb_seated() {
                    self.draw_shelf_footer(out);
                }
            }
            Phase::Ejecting { .. }
                if self.framed_panel()
                    && (self.layout() == Layout::Framed || self.screen > 0.0) =>
            {
                self.draw_powering(out)
            }
            Phase::Playing { .. } if self.framed_panel() && self.screen < 1.0 => {
                self.draw_powering(out)
            }
            Phase::Ejecting { cart, .. } => {
                self.draw_background(out);
                self.shelf()
                    .draw_row(self.canvas(), Some(cart), 0.0, self.recede(cart), 1.0, out);
                self.chrome(cart, 0.0, out);
                // The Super Game Boy comes out under the clock the camera pulled back to.
                if cart == slot_store::SGB_STEM {
                    self.draw_shelf_footer(out);
                }
            }
            Phase::Playing { cart } if self.screen < 1.0 => {
                self.draw_background(out);
                self.chrome(cart, 0.0, out);
            }
            Phase::Playing { .. } => self.push_game(out),
            // Save States on the console itself: the saved picture is the game's frame, its
            // window drawn into it (save_window), so the screen's look goes over both.
            Phase::Polaroids { .. } => self.push_game(out),
            Phase::Doze { .. } => {
                out.push(Draw::Rect {
                    x: 0.0,
                    y: 0.0,
                    w: self.canvas().w,
                    h: OUT_H as f32,
                    colour: [0.0, 0.0, 0.0, 1.0],
                });
                return;
            }
        }
        if let (Some(page), Phase::Playing { .. }, true) = (self.reader, &self.phase, self.screen >= 1.0) {
            self.menu_fade.set((None, 0, None));
            self.push_game(out);
            out.push(Draw::Blur { amount: self.reader_blur() });
            let from = out.len();
            self.draw_reader(page, out);
            Self::sim_zoom(&mut out[from..]);
            // Print look: a hair of softness over the paper, covers included (Roy 26-nov).
            // (print-look pass off: a second full-screen blur per frame made the manuals slow on the console)
            return;
        }
        if let (Some(_), Phase::Playing { .. }, true) = (self.ra_view, &self.phase, self.screen >= 1.0) {
            if self.in_game_menu_shown().is_some() && (self.ra_cover > 0 || self.ra_tex.is_some()) {
                self.menu_fade.set((None, 0, None));
                self.push_game(out);
                out.push(Draw::Blur { amount: self.reader_blur() });
                let from = out.len();
                self.draw_ra_manual(out);
                Self::sim_zoom(&mut out[from..]);
                // (print-look pass off: a second full-screen blur per frame made the manuals slow on the console)
                return;
            }
        }
        // (the cheats are the console's own menu now, see screen_menu)
        let page: Option<(usize, usize)> = None;
        if let (Some((sel, first)), Phase::Playing { .. }, true) =
            (page, &self.phase, self.screen >= 1.0)
        {
            let on: Vec<bool> = self.cheats.iter().map(|c| c.on).collect();
            slot_ui::CheatPage {
                sel,
                first,
                on: &on,
                faces: self.cheat_faces.as_ref(),
                canvas: self.canvas(),
                ink: self.menu_ink(),
                now: self.now(),
            }
            .draw(out);
        } else if let (Some(row), Phase::Playing { .. }, true, false) =
            (self.in_game_menu_shown(), &self.phase, self.screen >= 1.0, self.screen_menu_on())
        {
            // (the manual-style in-game menu is gone; this only keeps the fade timing)
            let _ = self.menu_fade_in(Some(row));
        } else if let (Some(_), Phase::Playing { .. }, true) =
            (self.menu_fade_out(), &self.phase, self.screen >= 1.0)
        {}
        // The struck trophy over the game is the console's own now (console_marks).
        if let Some(picker) = self.core_picker_shown() {
            self.draw_core_picker(&picker, out);
        }
        if let Some(picker) = &self.shell_picker {
            self.draw_shell_picker(picker, out);
        }
        if let Some(search) = &self.label_search {
            self.draw_label_search(search, out);
        }
        if let Some(page) = &self.list_page {
            self.draw_list_page(page, out);
        }
        if let Some(menu) = self.game_menu {
            self.draw_game_menu(menu, out);
        }
        if !self.shot_pending {
            // Over the game, a toast is the console's own tab in the picture (console_marks).
            let in_picture = self.toast_in_picture();
            self.hud.draw_over_game(self.canvas(), self.now(), out, !in_picture);
        }
    }

    /// The in-game menu's page for `row`, over the game.
    /// Fades what was drawn from `from` on to `a`.
    pub(super) fn fade_draws(draws: &mut [Draw], a: f32) {
        for d in draws {
            match d {
                Draw::Rect { colour, .. } | Draw::Tint { colour, .. } | Draw::Shade { colour, .. } | Draw::Slice { colour, .. } => colour[3] *= a,
                Draw::Tex { alpha, .. } | Draw::Part { alpha, .. } => *alpha *= a,
                _ => {}
            }
        }
    }

    /// The in-game menu as it comes in: 0 to 1 over MENU_FADE_MS from when it appeared (it
    /// also notes a menu that just went, to fade it out).
    pub(super) fn menu_fade_in(&self, shown: Option<QuickRow>) -> f32 {
        let now = self.now();
        let (last, since, leaving) = self.menu_fade.get();
        let (since, leaving) = match (last, shown) {
            (None, Some(_)) => (now, None),
            _ => (since, leaving),
        };
        self.menu_fade.set((shown, since, leaving));
        let t = (now.saturating_sub(since) as f32 / MENU_FADE_MS).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    /// The menu that just went, fading out.
    pub(super) fn menu_fade_out(&self) -> Option<(QuickRow, f32)> {
        let now = self.now();
        let (last, since, leaving) = self.menu_fade.get();
        let mut leaving = leaving;
        if let (Some(row), true) = (last, self.reader.is_none()) {
            leaving = Some((row, now));
        }
        self.menu_fade.set((None, since, leaving));
        let (row, at) = leaving?;
        let t = now.saturating_sub(at) as f32 / MENU_FADE_MS;
        (t < 1.0).then(|| (row, (1.0 - t) * (1.0 - t)))
    }

    pub fn screen_shake(&self) -> f32 {
        self.shake_at(self.now())
    }

    pub fn shake_at(&self, now: Millis) -> f32 {
        self.shake_when(matches!(self.phase, Phase::Playing { .. }), now)
    }

    pub fn shelf_shake(&self) -> f32 {
        self.shake_when(
            self.on_shelf() && self.core_picker.is_none() && self.shell_picker.is_none(),
            self.now(),
        )
    }

    pub(super) fn shake_when(&self, mine: bool, now: Millis) -> f32 {
        if !mine {
            return 0.0;
        }
        self.refusal.map_or(0.0, |r| r.offset(now))
    }

    pub(super) fn push_game(&self, out: &mut Vec<Draw>) {
        if self.game_visible() {
            out.push(Draw::Game);
        }
    }

    pub(super) fn chrome(&self, stem: &str, dim: f32, out: &mut Vec<Draw>) {
        let Some((cart, face)) = self.shelf().find(stem) else {
            return;
        };
        let (rest, scale) = self.shelf().selected_at(self.canvas());
        let (lift, turn) = self.shelf().selected_play();
        slot_ui::set_rest_pose(lift, turn);
        SlotChrome {
            cart,
            face,
            rest,
            scale,
            seat: self.seat(),
            alert: None,
            dim,
            screen: self.screen,
            game: self.game_ready,
            over: !matches!(
                &self.phase,
                Phase::Inserting { resumed: true, .. }
                    | Phase::Playing { .. }
                    | Phase::Ejecting { .. }
            ),
            behind: self.shelf().behind(stem),
            slot: self.slot_faces(),
            canvas: self.canvas(),
            // Every cart seats with its top level with the slot's top edge, a Game Boy or
            // Game Boy Color pak a little deeper in its slot (Roy).
            lift: match cart.platform {
                Platform::Gb | Platform::Gbc if self.slot_perched() => {
                    slot_ui::GB_SEAT_LIFT - slot_ui::GB_SINK_SHALLOW
                }
                Platform::Gb | Platform::Gbc => slot_ui::GB_SEAT_LIFT - slot_ui::GB_SINK,
                _ => slot_ui::GB_SEAT_LIFT,
            },
            lid: self
                .nes_lids
                .filter(|_| cart.platform == Platform::Nes)
                .map(|l| {
                    l[match (self.originals(), self.tv_slot_case()) {
                        _ if self.fav_gold().is_some() => 4,
                        (true, 1) => 0,
                        (true, 2) => 1,
                        (true, _) => 2,
                        (false, _) => usize::from(self.light()),
                    }]
                }),
            light: self.slot_light(),
            ejecting: matches!(self.phase, Phase::Ejecting { .. }) && self.refused_from.is_none(),
            power: self.power_switch(),
            perched: self
                .perch_shadows
                .filter(|_| self.slot_perched())
                .map(|t| t[slot_ui::mould_of(cart).index()]),
            drop: self.shelf().drop_face(slot_ui::mould_of(cart)),
            ps: self.ps_atlas[self.ps_case()].or(self.ps_atlas[0]).filter(|_| cart.platform == Platform::Psx),
            ps_rest: self.ps_case() != 0 && self.ps_atlas[self.ps_case()].is_some(),
        }
        .draw(out);
    }

    /// A cart the console would not play says so in the black bar on top, long enough to read.
    pub fn alert_visible(&self) -> bool {
        self.hud.said(self.now()) == Some(Toast::GameFailed)
    }

    pub fn set_perch_shadows(&mut self, faces: [TexId; Mould::ALL.len()]) {
        self.perch_shadows = Some(faces);
    }

    pub fn set_core_interior_face(&mut self, interior: TexId) {
        self.core_interior_face = Some(interior);
    }

    pub fn set_core_board_faces(&mut self, board: TexId, lid: TexId, lid_small: TexId) {
        self.core_board_face = Some(board);
        self.core_lid_face = Some(lid);
        self.core_lid_small_face = Some(lid_small);
        self.core_faces_for = self.selected_cart().map(|c| (c.platform, c.stem.clone()));
    }

    pub fn set_core_part_faces(
        &mut self,
        sockets: Vec<TexId>,
        chips: Vec<TexId>,
        blank: TexId,
        shadow: TexId,
    ) {
        self.core_socket_faces = sockets;
        self.core_chip_faces = chips;
        self.core_blank_chip_face = Some(blank);
        self.core_chip_shadow_face = Some(shadow);
    }

    pub fn set_core_legend_faces(&mut self, faces: Vec<(TexId, u32, u32)>) {
        self.core_legend_faces = faces;
    }

    pub fn set_link_menu_faces(&mut self, faces: Vec<(TexId, u32, u32)>) {
        self.link_menu_faces = faces;
    }

    pub fn set_link_linked_face(&mut self, face: (TexId, u32, u32)) {
        self.link_linked_face = Some(face);
    }

    pub fn set_link_step_faces(&mut self, faces: Vec<(TexId, u32, u32)>) {
        self.link_step_faces = faces;
    }

    pub fn set_link_fail_faces(&mut self, faces: Vec<(TexId, u32, u32)>) {
        self.link_fail_faces = faces;
    }

    pub fn set_link_legend_faces(&mut self, faces: Vec<(TexId, u32)>) {
        self.link_legend_faces = faces;
    }

    pub fn set_link_sprites(&mut self, sprites: LinkSprites) {
        self.link_sprites = Some(sprites);
    }

    pub fn set_link_shot(&mut self, tex: Option<TexId>) {
        self.link_shot = tex;
    }

    /// Which of the slot sets is on the shelf now, for the link screen's port.
    pub fn slot_set(&self) -> usize {
        self.slot_index()
    }

    pub fn link_port_tex(&self) -> Option<TexId> {
        self.link_sprites.as_ref().map(|s| s.port.tex)
    }

    pub fn set_link_port(&mut self, tex: TexId) {
        if let Some(sprites) = &mut self.link_sprites {
            sprites.port.tex = tex;
        }
    }

    pub fn link_sprites_ready(&self) -> bool {
        self.link_sprites.is_some()
    }

    /// The first row to show for `row`'s page, remembering it for the next frame.
    pub(super) fn menu_first(&self, row: QuickRow, hidden: &[QuickRow]) -> usize {
        let page = row.page()[0].index();
        let (last_page, prev) = self.menu_scroll.get();
        let prev = if last_page == page { prev } else { 0 };
        let first = slot_ui::quick_first(row, hidden, prev);
        self.menu_scroll.set((page, first));
        first
    }

    pub(super) fn core_picker_shown(&self) -> Option<CorePicker> {
        self.core_picker.filter(|p| !p.waiting())
    }

    pub(super) fn draw_core_picker(&self, picker: &CorePicker, out: &mut Vec<Draw>) {
        let now = self.now();
        if let Some(stem) = self.selected_stem() {
            if let Some((cart, face)) = self.shelf().find(stem) {
                if matches!(cart.platform, Platform::Gb | Platform::Gbc) {
                    self.draw_handheld_core_picker(picker, slot_ui::mould_of(cart), face, now, out);
                    return;
                }
            }
        }
        let progress = picker.openness(now);
        let lift = lift_of(progress);
        let (rest, scale) = self.shelf().selected_at(self.canvas());
        let (rest_lift, rest_turn) = self.shelf().selected_play();
        let shelf = shelf_cart_at(rest, scale);
        let board = board_from(self.canvas(), shelf, progress);
        // The lid leaves the shelf from where the cart stood (popped up, turned as it breathed)
        // and, held up, breathes the same way.
        let shelf = Placed {
            y: shelf.y - rest_lift * (1.0 - lift),
            ..shelf
        };
        let held = picker.held_for(now);
        let calm = (held / 0.6).clamp(0.0, 1.0);
        let phase = std::f32::consts::TAU * held / LID_SWAY_S;
        // The open cart floats too, a beat behind the lid, as if both hang in water (Roy, xe1).
        // Smooth, not in whole pixels: stepping a pixel at a time it looked stiff next to the
        // shelf's and the studio's cart (Roy 2026-11-13). Sockets and chip ride along with it.
        let float = BOARD_BOB * (1.0 - (2.0 * phase - BOARD_LAG).cos()) * 0.5 * calm;
        let board = Placed {
            y: board.y - float,
            ..board
        };
        let lid_pose = || {
            let (lid, turn) = lid_from(self.canvas(), shelf, progress);
            let lid = Placed {
                y: lid.y - LID_BOB * (1.0 - (2.0 * phase).cos()) * 0.5 * calm,
                ..lid
            };
            (lid, turn + rest_turn * (1.0 - lift) + LID_SWAY * phase.sin() * calm)
        };
        let zoom = board_zoom(board);
        let ready = self.core_faces_ready();
        // The studios' flat ground, coming up as the lid lifts.
        let light = self.light_ground();
        let ground = slot_ui::theme::menu_flat(light);
        out.push(Draw::Rect {
            x: 0.0,
            y: 0.0,
            w: self.canvas().w,
            h: OUT_H as f32,
            colour: [ground[0], ground[1], ground[2], ground[3] * lift],
        });

        if let (Some(stem), true) = (self.selected_stem(), ready) {
            // Its shadow on the studio ground, further and softer the higher it floats.
            self.shelf().draw_drop(
                stem,
                board,
                board.w / CART_W as f32,
                (BOARD_DROP_RISE + float * 3.0) * lift,
                lift,
                out,
            );
        }
        if ready {
            if let Some(tex) = self.core_interior_face {
                out.push(Draw::Tex {
                    x: board.x,
                    y: board.y,
                    w: board.w,
                    h: board.h,
                    tex,
                    alpha: 1.0,
                });
            }
            if let Some(tex) = self.core_board_face {
                out.push(Draw::Tex {
                    x: board.x,
                    y: board.y,
                    w: board.w,
                    h: board.h,
                    tex,
                    alpha: 1.0,
                });
            }
            for (side, core) in picker.choices().iter().copied().enumerate() {
                let Some(tex) = self.core_socket_faces.get(core.index()).copied() else {
                    continue;
                };
                let (x, y) = on_board(board, SOCKET_U[side], SOCKET_V);
                out.push(Draw::Tex {
                    x,
                    y,
                    w: SOCKET_W as f32 * zoom,
                    h: SOCKET_H as f32 * zoom,
                    tex,
                    alpha: 1.0,
                });
            }

            let chip = picker.chip(now);
            let u = CHIP_U[0] + (CHIP_U[1] - CHIP_U[0]) * chip.across;
            if chip.lift > 0.0 {
                if let Some(tex) = self.core_chip_shadow_face {
                    let (cx, cy) = on_board(board, u + 19.0, CHIP_V + 29.4);
                    let (w, h) = (SHADOW_W as f32 * zoom, SHADOW_H as f32 * zoom);
                    out.push(Draw::Tex {
                        x: cx - w / 2.0,
                        y: cy - h / 2.0,
                        w,
                        h,
                        tex,
                        alpha: 0.6 * chip.lift * lift,
                    });
                }
            }
            let face = match chip.seated {
                Some(core) => self.core_chip_faces.get(core.index()).copied(),
                None => self.core_blank_chip_face,
            };
            if let Some(tex) = face {
                let (x, y) = on_board(board, u, CHIP_V - HOP_LIFT * chip.lift);
                let body = Placed {
                    x: x + chip.shake,
                    y,
                    w: CHIP_W as f32 * zoom,
                    h: CHIP_H as f32 * zoom,
                };
                let at = grown(body, TURN_PAD as f32 * zoom);
                out.push(Draw::Turned {
                    x: at.x,
                    y: at.y,
                    w: at.w,
                    h: at.h,
                    tex,
                    alpha: 1.0,
                    turn: chip.tip,
                });
            }
        }

        if let Some(stem) = self.selected_stem() {
            // The lid casts its shadow on the wallpaper behind it, falling further the higher
            // it is held, as a cart's does on the shelf (Roy).
            let (lid, _) = lid_pose();
            self.shelf()
                .draw_drop(stem, lid, lid.w / CART_W as f32, LID_DROP_RISE * lift, 1.0, out);
        }

        if ready {
            // Full size while it slides off the shelf; held up, the copy shrunk to that size
            // takes over, smooth instead of pixelated (Roy, xe2). Same place and shape.
            let small = ease(((lift - 0.55) / 0.45).clamp(0.0, 1.0));
            let (lid, turn) = lid_pose();
            let at = grown(lid, TURN_PAD as f32 * lid.w / CART_W as f32);
            let layers = [(self.core_lid_face, 1.0), (self.core_lid_small_face, small)];
            for (tex, alpha) in layers {
                if let (Some(tex), true) = (tex, alpha > 0.0) {
                    out.push(Draw::Turned {
                        x: at.x,
                        y: at.y,
                        w: at.w,
                        h: at.h,
                        tex,
                        alpha,
                        turn,
                    });
                }
            }
        } else if let Some((_, Some(tex))) = self
            .selected_stem()
            .and_then(|stem| self.shelf().find(stem))
        {
            let (lid, turn) = lid_pose();
            out.push(Draw::Turned {
                x: lid.x,
                y: lid.y,
                w: lid.w,
                h: lid.h,
                tex,
                alpha: 1.0,
                turn,
            });
        }

        if let [cancel, swap, choose, help] = self.core_legend_faces.as_slice() {
            // As the studio's: the legend where every menu has it, the help line over it, in the
            // studio's ink.
            let ink = slot_ui::theme::ink(light);
            let tint = |c: [f32; 4]| [c[0], c[1], c[2], c[3] * lift];
            out.push(Draw::Tint {
                x: self.canvas().centred(help.1 as f32).round(),
                y: slot_ui::HELP_Y,
                w: help.1 as f32,
                h: help.2 as f32,
                tex: help.0,
                colour: tint(ink.dim),
            });
            // Arrows first, Select, Cancel last (Roy 2026-11-14).
            let legend = [(swap.0, swap.1), (choose.0, choose.1), (cancel.0, cancel.1)];
            for (tex, w, x) in slot_ui::centred_hints(self.canvas(), &legend, slot_ui::LEGEND_GAP) {
                out.push(Draw::Tint {
                    x,
                    y: slot_ui::MENU_LEGEND_Y,
                    w: w as f32,
                    h: HINT_H as f32,
                    tex,
                    colour: tint(ink.text),
                });
            }
        }
    }

    pub(super) fn draw_handheld_core_picker(
        &self,
        picker: &CorePicker,
        mould: Mould,
        face: Option<TexId>,
        now: Millis,
        out: &mut Vec<Draw>,
    ) {
        let progress = picker.openness(now);
        let movement = ease(progress);
        let reveal = lift_of(progress);
        let (rest_x, rest_scale) = self.shelf().selected_at(self.canvas());
        let (cart_w, cart_h) = cart_box(mould);
        let source = Placed {
            x: rest_x,
            y: foot_y(cart_h as f32) - cart_h as f32 * rest_scale,
            w: cart_w as f32 * rest_scale,
            h: cart_h as f32 * rest_scale,
        };
        let scale = 0.56;
        let target = Placed {
            x: self.canvas().centred(cart_w as f32 * scale),
            y: 30.0,
            w: cart_w as f32 * scale,
            h: cart_h as f32 * scale,
        };
        let cart = Placed {
            x: source.x + (target.x - source.x) * movement,
            y: source.y + (target.y - source.y) * movement,
            w: source.w + (target.w - source.w) * movement,
            h: source.h + (target.h - source.h) * movement,
        };

        out.push(Draw::Rect {
            x: 0.0,
            y: 0.0,
            w: self.canvas().w,
            h: OUT_H as f32,
            colour: [0.0, 0.0, 0.0, 0.32 * movement],
        });
        if let Some(tex) = face {
            out.push(Draw::Tex {
                x: cart.x,
                y: cart.y,
                w: cart.w,
                h: cart.h,
                tex,
                alpha: 1.0,
            });
        }

        if reveal > 0.0 {
            let scale = 2.1;
            let centres = [215.0_f32, 425.0_f32];
            let socket_w = SOCKET_W as f32 * scale;
            let socket_h = SOCKET_H as f32 * scale;
            let socket_y = 267.0;
            for (side, core) in picker.choices().iter().copied().enumerate() {
                let Some(tex) = self.core_socket_faces.get(core.index()).copied() else {
                    continue;
                };
                out.push(Draw::Tex {
                    x: centres[side] - socket_w / 2.0,
                    y: socket_y,
                    w: socket_w,
                    h: socket_h,
                    tex,
                    alpha: reveal,
                });
            }

            let chip = picker.chip(now);
            let centre_x = centres[0] + (centres[1] - centres[0]) * chip.across;
            let body = Placed {
                x: centre_x - CHIP_W as f32 * scale / 2.0 + chip.shake,
                y: socket_y + (socket_h - CHIP_H as f32 * scale) / 2.0
                    - HOP_LIFT * scale * chip.lift,
                w: CHIP_W as f32 * scale,
                h: CHIP_H as f32 * scale,
            };
            if chip.lift > 0.0 {
                if let Some(tex) = self.core_chip_shadow_face {
                    let w = SHADOW_W as f32 * scale;
                    let h = SHADOW_H as f32 * scale;
                    out.push(Draw::Tex {
                        x: centre_x - w / 2.0,
                        y: socket_y + socket_h + 8.0 - h / 2.0,
                        w,
                        h,
                        tex,
                        alpha: 0.6 * chip.lift * reveal,
                    });
                }
            }
            let face = match chip.seated {
                Some(core) => self.core_chip_faces.get(core.index()).copied(),
                None => self.core_blank_chip_face,
            };
            if let Some(tex) = face {
                let at = grown(body, TURN_PAD as f32 * scale);
                out.push(Draw::Turned {
                    x: at.x,
                    y: at.y,
                    w: at.w,
                    h: at.h,
                    tex,
                    alpha: reveal,
                    turn: chip.tip,
                });
            }
        }

        if let [cancel, swap, choose, ..] = self.core_legend_faces.as_slice() {
            // Dark keys on a light wallpaper, light ones on a dark one, like the menus' legends.
            let ink = self.wall_ink().text;
            let board_x = board_x(self.canvas());
            let right = board_x + BOARD_W as f32;
            let seen = |w: u32| w.saturating_sub(HINT_EDGE) as f32;
            for (tex, w, x) in [
                // Arrows left, Select in the middle, Cancel right (Roy 2026-11-14).
                (swap.0, swap.1, board_x),
                (choose.0, choose.1, self.canvas().centred(seen(choose.1))),
                (cancel.0, cancel.1, right - seen(cancel.1)),
            ] {
                out.push(Draw::Tint {
                    x: x.round(),
                    y: CORE_LEGEND_Y,
                    w: w as f32,
                    h: HINT_H as f32,
                    tex,
                    colour: [ink[0], ink[1], ink[2], reveal],
                });
            }
        }
    }

    pub(super) fn draw_game_menu(&self, menu: GameMenu, out: &mut Vec<Draw>) {
        if let Some(tex) = self.link_shot {
            out.push(Draw::Tex {
                x: 0.0,
                y: 0.0,
                w: OUT_W as f32,
                h: OUT_H as f32,
                tex,
                alpha: 1.0,
            });
        }
        out.push(Draw::Rect {
            x: 0.0,
            y: 0.0,
            w: self.canvas().w,
            h: OUT_H as f32,
            colour: LINK_SCRIM,
        });
        if let Some(sprites) = &self.link_sprites {
            crate::link_screen::draw_link_art(menu, self.link_hardware, matches!(self.slot_platform(), Platform::Gb | Platform::Gbc), self.now(), sprites, out);
            // Which network a link started now would use, read the way the service will decide
            // it: a device on the home network links over it.
            crate::link_screen::draw_network_label(menu, self.radio.home_connected(), sprites, out);
        }
        let line = match menu {
            GameMenu::Pick(role) => self.link_menu_faces.get(role.index()).copied(),
            GameMenu::Working { step, .. } => self
                .link_step_faces
                .get(step.shown(self.radio.warmed()).index())
                .copied(),
            GameMenu::Linked { .. } => self.link_linked_face,
            GameMenu::Failed { fail, .. } => fail
                .shown()
                .and_then(|i| self.link_fail_faces.get(i).copied()),
            GameMenu::Unplug { .. } => None,
        };
        if let Some((tex, w, h)) = line {
            out.push(Draw::Tex {
                x: ((OUT_W as f32 - w as f32) / 2.0).round(),
                y: LINK_TEXT_Y,
                w: w as f32,
                h: h as f32,
                tex,
                alpha: 1.0,
            });
        }
        let switchable = self.seated().is_some_and(|stem| self.link_switchable(stem));
        // One legend, centred where every menu has it: the arrows first, then A and SELECT,
        // B last (Roy 2026-11-14).
        let keys: &[LinkLegend] = match menu {
            GameMenu::Pick(_) if switchable => &[
                LinkLegend::Swap,
                LinkLegend::Link,
                LinkLegend::Mode,
                LinkLegend::Cancel,
            ],
            GameMenu::Pick(_) => &[LinkLegend::Swap, LinkLegend::Link, LinkLegend::Cancel],
            GameMenu::Working { .. } => &[LinkLegend::Cancel],
            GameMenu::Linked { opened: true, .. } => &[LinkLegend::EndLink, LinkLegend::Back],
            GameMenu::Linked { .. } => &[],
            GameMenu::Failed { .. } => &[LinkLegend::Ok],
            GameMenu::Unplug { .. } => &[],
        };
        self.draw_link_keys(keys, out);
    }

    pub(super) fn draw_link_keys(&self, keys: &[LinkLegend], out: &mut Vec<Draw>) {
        let faces: Vec<(TexId, u32)> = keys
            .iter()
            .filter_map(|k| self.link_legend_faces.get(k.index()).copied())
            .collect();
        for (tex, w, x) in slot_ui::centred_hints(self.canvas(), &faces, slot_ui::LEGEND_GAP) {
            out.push(Draw::Tex {
                x,
                y: slot_ui::MENU_LEGEND_Y,
                w: w as f32,
                h: HINT_H as f32,
                tex,
                alpha: 1.0,
            });
        }
    }

    pub(super) fn auto_link(&self, stem: &str) -> Option<(&Cart, LinkKind)> {
        let cart = self.shelf().carts.iter().find(|c| c.stem == stem)?;
        let auto = link_kind(&cart.code, &cart.title, slot_store::header_clean(&cart.rom));
        Some((cart, auto))
    }

    pub(super) fn on_shelf(&self) -> bool {
        matches!(self.phase, Phase::Shelf)
    }

    pub fn browsed_rom(&self) -> Option<&std::path::Path> {
        if !self.on_shelf() {
            return None;
        }
        let shelf = self.shelf();
        shelf.carts.get(shelf.index).map(|c| c.rom.as_path())
    }

    /// A dusty cart is blown clean first, the way one is before it goes in (Roy 2026-11-06):
    /// the puff starts, and the cart goes in once its dust is gone.
    pub(super) fn blow_then_insert(&mut self, clean: bool) {
        if self.insert_after_blow.is_some() || !self.on_shelf() {
            return;
        }
        // No dust any more (Roy, xg2): only a forced preview still blows first.
        if crate::aging::forced().is_some_and(|(d, _)| d > 0) && self.blow_due.is_none() {
            self.blow();
            if self.blow_due.is_some() {
                self.insert_after_blow = Some(clean);
                return;
            }
            // nothing to blow off: no shove either, straight in
            self.shelf_mut().stop_puff();
        }
        self.insert(clean);
    }

    pub(super) fn insert(&mut self, clean: bool) {
        if !self.on_shelf() {
            return;
        }
        let at = self.shelf().index;
        let Some(cart) = self.shelf_mut().carts.get_mut(at).map(|c| {
            c.read_header();
            c.stem.clone()
        }) else {
            return;
        };
        // Sonic & Knuckles from the Genesis shelf: in it goes, then the Sonic carts' shelf.
        self.sk_entering = !self.sk && self.shelf().carts.get(at).is_some_and(slot_ui::is_sk);
        eprintln!(
            "slot: launch: insert {cart} at {:.1} ms",
            crate::boot_time::ms()
        );
        self.play_held = None;
        self.refusal = None;
        self.refused_from = None;
        if let Some(mark) = &self.loading {
            mark.set(&cart);
            self.marked = true;
            self.playing_since = None;
        }
        self.phase = Phase::Inserting {
            cart,
            t: 0.0,
            core_ready: false,
            resumed: false,
            clean,
        };
    }

    pub fn starting_clean(&self) -> bool {
        matches!(self.phase, Phase::Inserting { clean: true, .. })
    }

    pub(super) fn play_hold(&mut self) {
        let Some(at) = self.play_held else {
            return;
        };
        if !self.on_shelf() {
            self.play_held = None;
            return;
        }
        if self.now().saturating_sub(at) >= PLAY_HOLD_MS {
            self.blow_then_insert(true);
        }
    }

    pub(super) fn eject(&mut self) {
        if self.single_cart() {
            return self.refuse();
        }
        self.eject_overlay = match self.layout() {
            Layout::Framed => self.overlay_slide(),
            Layout::Native => 0.0,
        };
        self.in_game_menu = None;
        let cart = match &mut self.phase {
            Phase::Playing { cart } | Phase::Inserting { cart, .. } => std::mem::take(cart),
            _ => return,
        };
        self.end_link();
        self.close_game_menu();
        self.eject_flush = Some(cart.clone());
        self.refusal = None;
        self.refused_from = None;
        self.phase = Phase::Ejecting {
            cart,
            t: -EJECT_HOLD_S,
        };
    }

    pub(super) fn flush_eject(&mut self, stem: &str) {
        self.settle_saves();
        let (Some(root), Some(snapshot)) = (&self.root, &self.snapshot) else {
            return;
        };
        let (state, sav) = match snapshot.state() {
            Some(state) => trusted_write(snapshot.as_ref(), state, "eject"),
            None => {
                eprintln!("slot: eject: the core gave up no state");
                (None, None)
            }
        };
        // Put away, a game leaves a state with its photo among the saved ones.
        if let Some(state) = &state {
            let ring = StateRing::new(root, self.platform, self.core, stem);
            let thumb = snapshot.thumb().unwrap_or_default();
            let stamp = free_stamp(&ring, self.wall_secs());
            let pushed = ring.push_exit(state, &thumb, &stamp);
            self.card_writes.wrote("exit state", &pushed);
            if let Err(e) = pushed {
                eprintln!("slot: eject: exit state: {e}");
            }
        }
        let state = state.filter(|_| self.state.eject_save);
        self.state_writer.flush();
        match persist::eject(
            root,
            self.platform,
            self.core,
            stem,
            state.as_deref(),
            sav.as_deref(),
            &self.state,
        ) {
            Ok(()) => {
                self.state.cart = None;
                self.state.cart_platform = None;
                self.card_writes.ok("eject");
            }
            Err(e) => {
                eprintln!("slot: eject: {e}");
                self.card_writes.failed("eject", &e);
            }
        }
    }

    pub(super) fn doze(&mut self) {
        if self.link_active() {
            self.end_link();
        }
        self.close_game_menu();
        self.end_power_hold();
        self.core_picker = None;
        if matches!(self.phase, Phase::Doze { .. }) {
            return;
        }
        self.state_writer.flush();
        self.flush_resume();
        let cart = match &mut self.phase {
            Phase::Playing { cart } | Phase::Polaroids { cart } => Some(std::mem::take(cart)),
            _ => None,
        };
        if std::mem::take(&mut self.states_from_menu) {
            self.in_game_menu = Some(QuickRow::States);
        }
        self.polaroids = None;
        // A menu or page off the shelf comes back on waking, as a game does.
        let before = std::mem::replace(&mut self.phase, Phase::Shelf);
        self.doze_return = Some(before).filter(|p| cart.is_none() && !matches!(p, Phase::Shelf));
        self.phase = Phase::Doze { cart };
        self.dozed_at = self.now();
        self.deep_tried = false;
        self.doze_locked = true;
        self.radio.ask(RadioJob::Cool);
        if let Some(power) = &mut self.power {
            power.on_close();
            power.blink_led();
        }
    }

    pub(super) fn wake(&mut self) {
        let Phase::Doze { cart } = &mut self.phase else {
            return;
        };
        self.phase = match cart.take() {
            Some(cart) => {
                // Waking straight back into the game: no power-on animation, the screen is
                // simply on again.
                self.screen = 1.0;
                Phase::Playing { cart }
            }
            None => self.doze_return.take().unwrap_or(Phase::Shelf),
        };
        // An open manual stays as it was: it does not come in again (Roy 26-nov).
        slot_ui::book_keep_awake();
        if let Some(power) = &mut self.power {
            power.on_open();
        }
    }

    /// How long the light sleep lasts before the deep one: Wi-Fi stays on meanwhile, so
    /// downloads go on.
    pub(super) fn deep_sleep_after(&self) -> Millis {
        (Millis::from(self.state.deep_sleep_mins) * 60_000).max(DEEP_SLEEP_AFTER_MS)
    }

    pub(super) fn deep_sleep_due(&self) -> bool {
        matches!(self.phase, Phase::Doze { .. })
            && !self.deep_tried
            && !self.link_active()
            && self.now().saturating_sub(self.dozed_at) >= self.deep_sleep_after()
    }

    /// Suspend to RAM; back from it, the console wakes straight up, or powers off when the
    /// battery ran down. Where the kernel cannot, the light sleep goes on and still powers
    /// off after its timeout.
    pub(super) fn deep_sleep(&mut self) {
        self.deep_tried = true;
        let Some(power) = &mut self.power else {
            return;
        };
        self.radio.deep_sleep(true);
        let woke = power.deep_sleep(BATTERY_CRITICAL);
        self.radio.deep_sleep(false);
        match woke {
            None => {}
            Some(Woke::LowBattery) => self.begin_power_off(),
            Some(Woke::Button) => {
                self.power_quiet_until = self.now() + WAKE_QUIET_MS;
                self.wake();
            }
        }
    }

    pub fn on_doze_timeout(&mut self) {
        if !matches!(self.phase, Phase::Doze { .. }) {
            return;
        }
        self.begin_power_off();
    }

    /// POWER let go, or done with: the countdown bar goes.
    pub(super) fn end_power_hold(&mut self) {
        if self.power_held_since.take().is_some() {
            self.hud.release_power();
        }
    }

    pub(super) fn power_press(&mut self) {
        if std::mem::take(&mut self.woke_on_press) {
            return;
        }
        match self.phase {
            Phase::Doze { .. } => self.wake(),
            _ => self.doze(),
        }
    }

    pub(super) fn open_core_picker(&mut self) {
        let Some(root) = self.root.clone() else {
            return;
        };
        let Some(cart) = self.shelf().carts.get(self.shelf().index) else {
            return;
        };
        if cart.platform != Platform::Gba {
            return;
        }
        let choices = [Core::Mgba, Core::Gpsp];
        let seat = slot_store::core_for_platform(&root, &cart.stem, cart.platform);
        let now = self.now();
        let mut picker = CorePicker::open_for(seat, choices, now);
        if self.core_faces_ready() {
            picker.start(now);
        }
        self.core_picker = Some(picker);
        self.shelf_mut().release_hold();
        self.play_held = None;
    }

    pub fn set_shell_picker_faces(&mut self, faces: slot_ui::ShellPickerFaces) {
        self.shell_picker_faces = Some(faces);
    }

    pub(super) fn open_shell_picker(&mut self) {
        // The Game Boy shelf over the Super Game Boy has no studio: its slot is the SGB's top
        // (Roy 2026-11-07). The GB carts get their studio on the Game Boy shelf itself.
        // The Sonic shelf of the lock-on has no studio either (Roy 2026-12-21).
        if self.shell_picker_faces.is_none() || self.sgb_band() || self.lock_on_at() == Some(self.shelf_at) {
            return;
        }
        let Some(cart) = self.shelf().carts.get(self.shelf().index) else {
            return;
        };
        let no_label = cart.label.is_none()
            && self
                .root
                .as_ref()
                .is_some_and(|root| slot_store::has_no_label(root, cart.platform, &cart.stem));
        let picker = ShellPicker::open(
            cart.rom.clone(),
            cart.stem.clone(),
            cart.shell,
            cart.label.is_some(),
            no_label,
            cart.marker,
            cart.platform == Platform::Gba,
            self.now(),
        );
        let label_was = cart.label.clone();
        let disc_rom = (cart.platform == Platform::Psx).then(|| cart.rom.clone());
        let wear_key = slot_store::wear::key(cart.platform, &cart.stem);
        let mut picker = picker;
        if let Some((dust, wear)) = crate::aging::forced() {
            picker.set_wear(dust, wear);
        } else {
            // Wear always counts, an easter egg; no dust (Roy, xg1 xg2).
            let level = if slot_ui::is_sk(cart) { self.wear.sk_wear_level(&wear_key) } else { self.wear.wear_level(&wear_key) };
            picker.set_wear(0, level);
        }
        let picker = match cart.platform {
            Platform::Snes if cart.is_sgb() => picker.with_sgb(slot_ui::sgb_model_of(cart)),
            Platform::Md if slot_ui::is_sk(cart) => picker.with_sk(slot_ui::sk_model_of(cart)),
            Platform::Snes => {
                // The shape the cart shows when none is picked: its label's, else its
                // region's. Picking the other one writes it down, so a label never holds
                // the cart in its shape.
                let pal = cart
                    .label
                    .as_deref()
                    .and_then(slot_ui::is_wide_snes_label)
                    .unwrap_or(
                        slot_store::snes::cached_region(&cart.rom) == slot_store::snes::Region::Pal,
                    );
                picker.with_snes_model(if pal { 0 } else { 1 })
            }
            // GB games get no Model row: only the Game Boy cart (Roy 2026-11-06).
            Platform::Gb | Platform::Gbc if slot_ui::is_pinball(cart) => {
                picker.with_pinball(slot_ui::pinball_model_of(cart), slot_ui::pinball_rom_model(cart))
            }
            Platform::Gb => picker.without_model(),
            // A dual-mode or Game Boy game in the Color folder came in the Game Boy's cart.
            Platform::Gbc => picker.with_model(match slot_ui::gbc_folder_mould(cart) {
                slot_ui::Mould::Notched => 0,
                _ => 1,
            }),
            Platform::Nes => picker.with_metallic(),
            // Genesis / Mega Drive: the American cart or the Japanese one; auto is the ROM's region.
            Platform::Md => picker.with_model(
                (slot_store::md::cached_region(&cart.rom) == slot_store::md::Region::Japan).into(),
            ),
            // A cd has no cart colour: the studio opens on its Color tab.
            Platform::Psx => picker.with_disc(),
            _ => picker,
        };
        // The studio opens on the cart's own shell; Original is the console's plain cart.
        let picker = {
            let plastic = |s: slot_ui::Shell| {
                let finish = match s.finish {
                    slot_ui::Finish::Solid => slot_store::ShellFinish::Solid,
                    slot_ui::Finish::Translucent => slot_store::ShellFinish::Clear,
                    slot_ui::Finish::Glitter => slot_store::ShellFinish::Glitter,
                    slot_ui::Finish::SolidGlitter => slot_store::ShellFinish::SolidGlitter,
                    slot_ui::Finish::Metallic => slot_store::ShellFinish::Metallic,
                };
                (s.colour, finish)
            };
            let standards = match cart.platform {
                Platform::Gb | Platform::Gbc => {
                    vec![plastic(slot_ui::DMG_SHELL), plastic(slot_ui::GBC_CLEAR_SHELL)]
                }
                Platform::Gba => vec![plastic(slot_ui::DEFAULT_SHELL)],
                Platform::Nes => vec![plastic(slot_ui::TV_GREY_SHELL)],
                // Both Genesis carts are black.
                Platform::Md => vec![plastic(slot_ui::MD_SHELL), plastic(slot_ui::MD_SHELL)],
                Platform::Snes | Platform::Psx => {
                    vec![plastic(slot_ui::SFC_SHELL), plastic(slot_ui::TV_GREY_SHELL)]
                }
            };
            picker.with_original(plastic(slot_ui::original_shell(cart)), standards)
        };
        // In Originals the Game Boy slot's case is picked on the studio's Slot tab (Roy).
        let picker = match (self.originals(), self.slot_platform()) {
            (true, Platform::Gb) => picker.with_slot_case(
                usize::from(self.state.slot_case_gb),
                &slot_ui::GB_SLOT_MODELS,
                &slot_ui::GB_SLOT_CASES[..slot_ui::GBC_SLOT_FIRST].iter().map(|c| studio_finish(c.finish)).collect::<Vec<_>>(),
            ),
            (true, Platform::Gbc) => picker.with_slot_case(
                usize::from(self.state.slot_case_gbc),
                &slot_ui::GBC_SLOT_MODELS,
                &slot_ui::GB_SLOT_CASES[slot_ui::GBC_SLOT_FIRST..slot_ui::GBA_SLOT_FIRST].iter().map(|c| studio_finish(c.finish)).collect::<Vec<_>>(),
            ),
            (true, Platform::Gba) => picker.with_slot_case(
                usize::from(self.state.slot_case_gba),
                &slot_ui::GBA_SLOT_MODELS,
                &slot_ui::GB_SLOT_CASES[slot_ui::GBA_SLOT_FIRST..].iter().map(|c| studio_finish(c.finish)).collect::<Vec<_>>(),
            ),
            // the PlayStation's: its original colours (Roy 2026-11-29)
            (true, Platform::Psx) => picker.with_slot_case(
                usize::from(self.tv_slot_kept()),
                &[slot_ui::PS_SLOT_CASES.len()],
                &slot_ui::PS_SLOT_CASES.map(|c| c.finish),
            ),
            // the NES and SNES their own, Dark or DMG Grey (Roy 2026-11-12, st5)
            (true, Platform::Nes | Platform::Snes) => picker.with_slot_case(
                usize::from(self.tv_slot_kept()),
                &[slot_ui::TV_SLOT_CASES.len()],
                &slot_ui::TV_SLOT_CASES.map(|c| c.finish),
            ),
            // the Genesis: its black and the Light theme's
            (true, Platform::Md) => picker.with_slot_case(
                usize::from(self.tv_slot_kept()),
                &[slot_ui::MD_SLOT_CASES.len()],
                &slot_ui::MD_SLOT_CASES.map(|c| c.finish),
            ),
            _ => picker,
        };
        self.label_was = label_was;
        self.version_paths.clear();
        self.version_thumbs.clear();
        self.version_captions.clear();
        self.version_all.clear();
        self.shell_picker = Some(picker);
        // A disc's studio opens on its label tab: the versions are looked for at once.
        if let Some(rom) = disc_rom {
            if self.home_wifi_on() {
                if let Some(p) = &mut self.shell_picker {
                    p.look_up_versions();
                }
                self.versions_auto = true;
                self.ask_versions(&rom);
            }
        }
        self.shelf_mut().release_hold();
        self.play_held = None;
    }

    /// START on the shelf: the studio opened on its Slot tab. Only Originals has a slot studio;
    /// elsewhere the shelf shakes no.
    pub(super) fn open_slot_studio(&mut self) {
        self.open_shell_picker();
        let now = self.now();
        let on_slot = self.shell_picker.as_mut().is_some_and(|p| p.open_on_slot(now));
        if !on_slot {
            self.shell_picker = None;
            self.refuse();
        }
    }

    pub(super) fn shell_picker_input(&mut self, action: Action) {
        use shell_picker::{Outcome, Press};
        let press = match action {
            Action::GbaDown(Btn::Left) | Action::ShelfLeft => Press::Left,
            Action::GbaDown(Btn::Right) | Action::ShelfRight => Press::Right,
            Action::GbaDown(Btn::Up) => Press::Up,
            Action::GbaDown(Btn::Down) => Press::Down,
            Action::GbaDown(Btn::L1) => Press::TabLeft,
            Action::GbaDown(Btn::R1) => Press::TabRight,
            Action::GbaDown(Btn::A) => Press::Keep,
            Action::GbaDown(Btn::Y) => Press::Remove,
            Action::GbaDown(Btn::X) => Press::NewCart,
            // START from the cart studio goes to the slot studio, SELECT from the slot studio to
            // the cart studio, as on the shelf (Roy 2026-11-17); the same button again closes it.
            Action::GbaDown(Btn::Start)
                if self.shell_picker.as_ref().and_then(|p| p.slot_mode()) == Some(false) =>
            {
                Press::TabRight
            }
            Action::GbaDown(Btn::Select)
                if self.shell_picker.as_ref().and_then(|p| p.slot_mode()) == Some(true) =>
            {
                Press::TabLeft
            }
            Action::GbaDown(Btn::B) | Action::GbaDown(Btn::Select) | Action::GbaDown(Btn::Start) => {
                Press::Back
            }
            _ => return,
        };
        let now = self.now();
        let Some(picker) = &mut self.shell_picker else {
            return;
        };
        let (rom, stem) = (picker.rom.clone(), picker.stem.clone());
        let was_marker = picker.was_marker();
        let marker = picker.marker_choice();
        let pal_was = picker.snes_pal();
        let outcome = picker.press(press, now);
        let version = picker.confirmed_version();
        let slot_case = picker.slot_case();
        let reshaped = picker.snes_pal() != pal_was;
        match outcome {
            Outcome::None => {}
            Outcome::Preview(choice) => {
                self.restyle(&rom, choice, marker);
                if reshaped {
                    self.fit_versions(&rom);
                }
            }
            Outcome::Marker(ink) => {
                let choice = self.shell_picker.as_ref().and_then(|p| p.choice());
                self.restyle(&rom, choice, ink);
            }
            Outcome::Revert(choice, ink) => {
                self.restyle(&rom, choice, ink);
                self.relabel(&rom, self.label_was.clone());
            }
            Outcome::Save(choice, ink) => {
                if let Some(case) = slot_case.and_then(|c| u8::try_from(c).ok()) {
                    let kept = match self.slot_platform() {
                        Platform::Gbc => &mut self.state.slot_case_gbc,
                        Platform::Gba => &mut self.state.slot_case_gba,
                        Platform::Nes => &mut self.state.slot_case_nes,
                        Platform::Snes => &mut self.state.slot_case_snes,
                        Platform::Md => &mut self.state.slot_case_md,
                        Platform::Psx => &mut self.state.slot_case_psx,
                        _ => &mut self.state.slot_case_gb,
                    };
                    if case != *kept {
                        *kept = case;
                        self.persist_soon();
                    }
                }
                self.restyle(&rom, choice, ink);
                match version {
                    Some(i) => self.keep_version(&rom, i),
                    // A label only shown while browsing goes back to the one confirmed.
                    None => self.relabel(&rom, self.label_was.clone()),
                }
                if let Some(root) = &self.root {
                    if let Err(e) = slot_store::write_shell_choice(root, &stem, choice) {
                        eprintln!(
                            "slot: shell: could not write {}: {e}",
                            slot_store::LABELS_SHELL_FILE
                        );
                    }
                    if ink != was_marker {
                        if let Err(e) = slot_store::write_marker(root, &stem, ink) {
                            eprintln!(
                                "slot: shell: could not write {}: {e}",
                                slot_store::CART_MARKER_FILE
                            );
                        }
                    }
                }
            }
            Outcome::NewCart => self.new_cart(&rom),
            Outcome::RemoveLabel => self.remove_label(&rom),
            Outcome::Versions => self.ask_versions(&rom),
            Outcome::Search => self.open_label_search(&rom, &stem),
            Outcome::Version(i) => {
                if let Some(path) = self.version_paths.get(i).cloned() {
                    self.relabel(&rom, Some(path));
                }
            }
        }
    }

    /// New Cart: the wear (scratches, yellowing, label damage) and the dust start over, the
    /// play time stays. Every copy of the cart is drawn again.
    pub(super) fn new_cart(&mut self, rom: &Path) {
        let Some(cart) = self.shelf().carts.iter().find(|c| c.rom == rom) else {
            return;
        };
        let key = slot_store::wear::key(cart.platform, &cart.stem);
        let now_secs = self.utc_secs().max(0) as u64;
        if slot_ui::is_sk(cart) {
            self.wear.new_sk_cart(&key, now_secs);
        } else {
            self.wear.new_cart(&key, now_secs);
        }
        self.save_wear();
        let now = self.now();
        if let Some(picker) = &mut self.shell_picker {
            picker.hop(now);
        }
        for (_, shelf) in &mut self.shelves {
            for index in 0..shelf.carts.len() {
                if shelf.carts[index].rom == rom {
                    self.orphaned.extend(shelf.take_face(index));
                    self.orphaned.extend(shelf.take_interior(index));
                }
            }
        }
    }

    /// Show every shelf's copy of a cart in another label, or none.
    pub(super) fn relabel(&mut self, rom: &Path, label: Option<std::path::PathBuf>) {
        for (_, shelf) in &mut self.shelves {
            for index in 0..shelf.carts.len() {
                if shelf.carts[index].rom != rom || shelf.carts[index].label == label {
                    continue;
                }
                shelf.carts[index].label = label.clone();
                self.orphaned.extend(shelf.take_face(index));
                self.orphaned.extend(shelf.take_interior(index));
            }
        }
    }

    /// The version picked becomes the cart's label, in the file the old one was kept in.
    pub(super) fn keep_version(&mut self, rom: &Path, i: usize) {
        let (Some(root), Some(path)) = (self.root.clone(), self.version_paths.get(i).cloned())
        else {
            return;
        };
        let Some(mut cart) = self.shelf().carts.iter().find(|c| c.rom == rom).cloned() else {
            return;
        };
        cart.label = self.label_was.clone();
        let saved = std::fs::read(&path)
            .map_err(slot_labels::Error::from)
            .and_then(|png| slot_labels::save_label(&root, &cart, &png));
        match saved {
            Ok(saved) => {
                slot_store::forget_no_label(&root, cart.platform, &cart.stem);
                slot_store::forget_label_removed(&root, cart.platform, &cart.stem);
                self.relabel(rom, Some(saved));
            }
            Err(e) => {
                eprintln!("slot: labels: {}: {e}", cart.stem);
                self.relabel(rom, self.label_was.clone());
            }
        }
    }

    /// Home Wi-Fi on and a network joined: labels can be looked up.
    pub(super) fn online(&self) -> bool {
        self.home_wifi_on() && self.home_connected()
    }

    /// Why a label can't be looked up: Wi-Fi is off, or on but not connected yet.
    pub(super) fn offline_toast(&self) -> Toast {
        if self.home_wifi_on() {
            Toast::NoConnection
        } else {
            Toast::TurnOnWifi
        }
    }

    /// A lookup that failed: for want of a connection when it dropped meanwhile.
    pub(super) fn failed_toast(&self) -> Toast {
        if self.online() {
            Toast::LabelFailed
        } else {
            self.offline_toast()
        }
    }

    /// The label tab's versions are looked up online, off the frame loop.
    pub(super) fn ask_versions(&mut self, rom: &Path) {
        let cart = self.shelf().carts.iter().find(|c| c.rom == rom).cloned();
        match cart {
            Some(mut cart) if self.online() => {
                cart.label = self.label_was.clone();
                self.versions_ask = Some((cart, None));
            }
            _ => {
                self.hud.toast(self.offline_toast(), self.now());
                if let Some(picker) = &mut self.shell_picker {
                    picker.found(None);
                }
            }
        }
    }
}
