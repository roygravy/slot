use super::*;

impl App {
    pub(super) fn draw_shell_picker(&self, picker: &ShellPicker, out: &mut Vec<Draw>) {
        let Some(faces) = &self.shell_picker_faces else {
            return;
        };
        let Some((cart, face)) = self.shelf().find(&picker.stem) else {
            return;
        };
        let (w, h) = slot_ui::cart_box(slot_ui::mould_of(cart));
        let (rest, scale) = self.shelf().selected_at(self.canvas());
        let from = slot_ui::Placed {
            x: rest,
            // From where it stands, popped up as the shelf's middle cart is.
            y: slot_ui::foot_y(h as f32) - h as f32 * scale - self.shelf().selected_play().0,
            w: w as f32 * scale,
            h: h as f32 * scale,
        };
        let openness = picker.openness(self.now());
        // Its shadow fades as the cart rises off the shelf, gone before it flies to the studio
        // (Roy 2026-11-06: it stayed too long),
        self.shelf().draw_drop(
            &picker.stem,
            from,
            scale,
            slot_ui::shell_picker_hop(openness),
            // and while the slot studio has sent the cart up out of sight, it is not there
            // either: it comes back with the cart, not before it (Roy)
            (1.0 - slot_ui::slide_of(openness)) * (1.0 - studio_moves(picker, self.now()).0).clamp(0.0, 1.0),
            out,
        );
        let on_slot = picker.slot_mode() == Some(true);
        let swatches: Vec<(Option<[u8; 3]>, usize)> = match on_slot {
            // The slot's cases, their names after the cart's colours' in the faces.
            true => {
                let off = match self.slot_platform() {
                    Platform::Gbc => slot_ui::GBC_SLOT_FIRST,
                    Platform::Gba => slot_ui::GBA_SLOT_FIRST,
                    _ => 0,
                };
                let tv = matches!(self.slot_platform(), Platform::Nes | Platform::Snes);
                let ps = self.slot_platform() == Platform::Psx;
                let md = self.slot_platform() == Platform::Md;
                picker
                    .slot_shown()
                    .into_iter()
                    .map(|c| match tv || ps || md {
                        // the Genesis's after the PlayStation's (frontend)
                        true if md => (
                            Some(slot_ui::MD_SLOT_CASES[c].swatch),
                            shell_picker::swatch_names().len() + slot_ui::GB_SLOT_CASES.len() + slot_ui::TV_SLOT_CASES.len() + slot_ui::PS_SLOT_CASES.len() + c,
                        ),
                        // the PlayStation's after the TV cases' (frontend)
                        true if ps => (
                            Some(slot_ui::PS_SLOT_CASES[c].swatch),
                            shell_picker::swatch_names().len() + slot_ui::GB_SLOT_CASES.len() + slot_ui::TV_SLOT_CASES.len() + c,
                        ),
                        // the TV cases' names after the Game Boys' (frontend)
                        true => (
                            Some(slot_ui::TV_SLOT_CASES[c].swatch),
                            shell_picker::swatch_names().len() + slot_ui::GB_SLOT_CASES.len() + c,
                        ),
                        false => (Some(slot_ui::GB_SLOT_CASES[off + c].swatch), shell_picker::swatch_names().len() + off + c),
                    })
                    .collect()
            }
            false => picker
                .swatches()
                .iter()
                .filter(|_| !picker.sgb())
                // The disc's Original is drawn as the carts' is: a ring with a slash.
                .map(|s| (if *s == shell_picker::Swatch::DiscBlack { None } else { s.colour() }, s.name_index()))
                .collect(),
        };
        let light = self.light_ground();
        let view = slot_ui::ShellPickerView {
            faces,
            ink: slot_ui::theme::ink(light),
            ground: slot_ui::theme::menu_flat(light),
            cart: face,
            behind: self.shelf().behind(&picker.stem),
            studio: picker.slot_mode(),
            away: studio_moves(picker, self.now()).0,
            drop: self.shelf().drop_face(slot_ui::mould_of(cart)),
            light,
            gba: cart.platform == Platform::Gba,
            cart_box: (w, h),
            from,
            openness,
            swatches: &swatches,
            swatch: match on_slot {
                true => {
                    let picked = picker.slot_case().unwrap_or(0);
                    picker.slot_shown().iter().position(|&c| c == picked).unwrap_or(0)
                }
                false => picker.swatch(),
            },
            // the slot's finishes, as the carts' (Roy 2026-11-05, Pearl and Metallic 2026-11-06)
            finish: match on_slot {
                true => picker.slot_finish().map_or(0, |f| picker.slot_finishes().iter().position(|k| *k == f).unwrap_or(0)),
                false => picker.finish(),
            },
            finishes: match (on_slot, picker.slot_finish()) {
                (true, Some(_)) => picker.slot_finishes().iter().map(|f| shell_picker::slot_finish_face(*f)).collect(),
                (true, None) => Vec::new(),
                (false, _) if picker.is_disc() => Vec::new(),
                (false, _) => picker.finish_faces(),
            },
            finish_on: if on_slot { picker.slot_finish().is_some() } else { picker.finish_on() },
            model: match on_slot {
                // The slot's models, after the carts' shapes in the faces.
                // a model row of one model is not shown (Roy)
                true => picker.slot_group().filter(|_| picker.slot_models() > 1).map(|(g, _, _)| match self.slot_platform() {
                    Platform::Gbc => (3, 1, g),
                    Platform::Gba => (9, 1, g),
                    _ => (7, 2, g),
                }),
                false => picker.model().map(|m| match (picker.sgb(), cart.platform) {
                (true, _) if picker.pinball() => (10, shell_picker::PINBALL_MODELS.len(), m),
                (true, _) if picker.sk() => (12, shell_picker::SK_MODELS.len(), m),
                (true, _) => (4, shell_picker::SGB_MODELS.len(), m),
                (false, Platform::Snes) => (0, 2, m),
                (false, Platform::Md) => (10, 2, m),
                (false, _) => (2, 2, m),
            }),
            },
            cursor: picker.cursor(),
            row: match picker.row() {
                shell_picker::Row::Tabs => slot_ui::PickerRow::Tabs,
                shell_picker::Row::Colour => slot_ui::PickerRow::Colour,
                shell_picker::Row::Finish => slot_ui::PickerRow::Finish,
                shell_picker::Row::Model => slot_ui::PickerRow::Model,
                shell_picker::Row::Label => slot_ui::PickerRow::Label,
                shell_picker::Row::Marker => slot_ui::PickerRow::Marker,
                shell_picker::Row::Slot => slot_ui::PickerRow::Colour,
                shell_picker::Row::SlotModel => slot_ui::PickerRow::Model,
                shell_picker::Row::SlotFinish => slot_ui::PickerRow::Finish,
            },
            tabs: picker.tabs().into_iter().map(tab_face).collect(),
            tab: tab_face(picker.tab()),
            disc: picker.is_disc(),
            label: match picker.versions() {
                shell_picker::Versions::Unasked | shell_picker::Versions::Looking => {
                    slot_ui::LabelTab::Looking
                }
                shell_picker::Versions::Missing => slot_ui::LabelTab::Missing,
                shell_picker::Versions::Found(_) => slot_ui::LabelTab::Found {
                    thumbs: &self.version_thumbs,
                    captions: &self.version_captions,
                    at: picker.version(),
                },
            },
            marker: picker.marker(),
            inks: shell_picker::MARKERS.map(|(_, ink)| ink),
            remove: picker.offers_remove(),
            search: picker.offers_search(),
            wear: (picker.offers_new_cart() || picker.swapping()).then(|| slot_ui::WearView {
                dust: picker.wear().0,
                wear: picker.wear().1,
                new_cart: picker.offers_new_cart(),
                disc: picker.is_disc(),
                asking: picker.swapping(),
            }),
            confirming: picker.confirming(),
            // the Genesis's slot studio is a studio like any other, whatever cart it was opened on
            sgb: picker.sgb() && picker.slot_mode() != Some(true),
            alone: picker.sgb(),
            poke: picker.motion(self.now()).0,
            clock: picker.motion(self.now()).1,
            rest_turn: self.shelf().selected_play().1,
        };
        slot_ui::draw_shell_picker(self.canvas(), &view, out);
        // The slot itself, live in the case picked, where it stands on the shelf: it springs up
        // into view for the slot's studio, hops at each new case and drops away again (Roy).
        let (_, rise) = studio_moves(picker, self.now());
        if rise > 0.01 {
            let from = out.len();
            // Behind a clear slot the studio's own ground, not the shelf's wallpaper (Roy 22-dec).
            self.set_slot_frost(1.0 - slot_ui::lift_of(openness));
            self.draw_idle_slot(out);
            self.set_slot_frost(1.0);
            let mut dy = (1.0 - rise) * SLOT_RISE_PX;
            if let (_, Some((s, k))) = picker.slot_motion(self.now()) {
                if s < SLOT_HOP_S {
                    let u = s / SLOT_HOP_S;
                    dy -= k * SLOT_HOP_PX * (std::f32::consts::PI * u).sin() * (1.0 - u);
                }
            }
            nudge(&mut out[from..], dy.round());
            // Hopping up it bares the ground under it: that stays black on every
            // wallpaper, not the light menu ground (Roy).
            if dy.round() < 0.0 {
                let c = self.canvas();
                out.push(Draw::Rect { x: 0.0, y: c.h + dy.round(), w: c.w, h: -dy.round(), colour: [0.0, 0.0, 0.0, 1.0] });
            }
        }
    }

    pub(super) fn core_faces_ready(&self) -> bool {
        let (Some((platform, stem)), Some(cart)) = (&self.core_faces_for, self.selected_cart())
        else {
            return false;
        };
        cart.platform == *platform && cart.stem == *stem
    }

    pub(super) fn core_picker_input(&mut self, action: Action) {
        let press = match action {
            Action::GbaDown(Btn::Left) | Action::ShelfLeft => Press::Left,
            Action::GbaDown(Btn::Right) | Action::ShelfRight => Press::Right,
            Action::GbaDown(Btn::A) => Press::Keep,
            Action::GbaDown(Btn::B) | Action::GbaDown(Btn::X) => Press::Back,
            _ => return,
        };
        let now = self.now();
        let Some(picker) = &mut self.core_picker else {
            return;
        };
        let outcome = picker.press(press, now);
        if let Outcome::Write(core) = outcome {
            self.write_core(core);
        }
    }

    pub(super) fn open_game_menu(&mut self) {
        if self.game_menu.is_some() {
            return;
        }
        if self.link_active() {
            return self.refuse();
        }
        // Game Boy and Color: gambatte's own network link, over the same screens (Roy 2026-11-12).
        if self.core == Core::Gambatte {
            self.link_hardware = LinkKind::Cable;
            self.radio.ask(RadioJob::Warm);
            self.game_menu = Some(GameMenu::Pick(self.last_role));
            return;
        }
        if self.core == Core::Mgba {
            let wireless = self
                .seated()
                .is_some_and(|stem| self.link_mode(stem).0 == LinkKind::Wireless);
            if wireless {
                self.hud.toast(Toast::NeedsGpsp, self.now());
                return;
            }
            self.link_hardware = LinkKind::Cable;
            self.radio.ask(RadioJob::Warm);
            self.game_menu = Some(GameMenu::Pick(self.last_role));
            return;
        }
        if self.platform != Platform::Gba {
            self.hud.toast(Toast::NoLink, self.now());
            return;
        }
        let carried = self
            .seated()
            .and_then(|stem| self.auto_link(stem))
            .is_some_and(|(cart, _)| link_carried(&cart.code, &cart.title));
        if !carried {
            self.hud.toast(Toast::NoLink, self.now());
            return;
        }
        if self.core != Core::Gpsp {
            self.hud.toast(Toast::NeedsGpsp, self.now());
            return;
        }
        let hardware = self
            .seated()
            .map_or(LinkKind::Cable, |stem| self.link_mode(stem).0);
        self.link_hardware = hardware;
        self.radio.ask(RadioJob::Warm);
        self.game_menu = Some(GameMenu::Pick(self.last_role));
    }

    pub(super) fn game_menu_shortcut(&mut self) {
        let Some(client_id) = self.link_client_id() else {
            return self.open_game_menu();
        };
        let now = self.now();
        self.game_menu = Some(GameMenu::Linked {
            role: LinkRow::from_client_id(client_id),
            worked: now,
            since: now,
            opened: true,
        });
    }

    pub(super) fn end_link_from_menu(&mut self) {
        let role = self
            .link_client_id()
            .map_or(self.last_role, LinkRow::from_client_id);
        self.end_link();
        self.hud.toast(Toast::LinkEnded, self.now());
        self.unplug(role);
    }

    pub(super) fn unplug(&mut self, role: LinkRow) {
        self.unplug_to_pick = false;
        self.game_menu = Some(GameMenu::Unplug {
            role,
            since: self.now(),
        });
    }

    pub fn set_radio_jobs(&mut self, jobs: Box<dyn RadioJobs>) {
        self.radio = jobs;
    }

    pub(super) fn game_menu_input(&mut self, action: Action) {
        let Some(menu) = self.game_menu else {
            return;
        };
        match menu {
            GameMenu::Pick(role) => match action {
                Action::GbaDown(Btn::Left) | Action::GbaDown(Btn::Right) => {
                    self.last_role = role.other();
                    self.game_menu = Some(GameMenu::Pick(role.other()));
                }
                Action::GbaDown(Btn::Select) => self.switch_hardware(),
                Action::GbaDown(Btn::A) => self.pick_link(role),
                Action::GbaDown(Btn::B) | Action::GameMenu => self.close_game_menu(),
                _ => {}
            },
            GameMenu::Working { .. } => {
                if action == Action::GbaDown(Btn::B) {
                    if let Some(starting) = &mut self.starting {
                        starting.starter.cancel();
                    }
                    if let Some(reload) = &mut self.reload {
                        reload.cancelled = true;
                    }
                }
            }
            GameMenu::Linked { opened: true, .. } => match action {
                Action::GbaDown(Btn::A) => self.end_link_from_menu(),
                Action::GbaDown(Btn::B) | Action::GameMenu => self.close_game_menu(),
                _ => {}
            },
            GameMenu::Linked { .. } => {}
            GameMenu::Failed { .. } => {
                if matches!(
                    action,
                    Action::GbaDown(Btn::A) | Action::GbaDown(Btn::B) | Action::GameMenu
                ) {
                    self.close_game_menu();
                }
            }
            GameMenu::Unplug { .. } => {}
        }
    }

    pub fn start_link(&mut self, starter: LinkStarter, client_id: u16) {
        self.start_link_from(starter, client_id, self.now());
    }

    pub(super) fn start_link_from(&mut self, starter: LinkStarter, client_id: u16, since: Millis) {
        if let Some(mut old) = self.starting.replace(LinkStarting { starter, client_id }) {
            old.starter.cancel();
        }
        self.game_menu = Some(GameMenu::Working {
            role: LinkRow::from_client_id(client_id),
            step: LinkStep::Radio,
            since,
        });
    }

    pub(super) fn switch_hardware(&mut self) {
        let Some(stem) = self.seated().map(str::to_string) else {
            return;
        };
        if !self.link_switchable(&stem) {
            return self.refuse();
        }
        let other = self.link_hardware.other();
        self.link_hardware = other;
        self.link_choices.insert(stem, other);
    }

    pub(super) fn link_switchable(&self, stem: &str) -> bool {
        self.platform == Platform::Gba && self.auto_link(stem).is_some_and(|(cart, auto)| {
            serial_option(self.link_hardware.other(), auto, &cart.code, &cart.title)
                != serial_option(self.link_hardware, auto, &cart.code, &cart.title)
        })
    }

    /// The real starter for this cart, which names its game to the other handheld by header code.
    pub(super) fn spawn_link(&self, role: LinkRow) -> LinkStarter {
        let game = self.seated_cart().map_or("", |c| c.code.as_str());
        LinkStarter::spawn(role.role(), link_port(), game)
    }

    pub(super) fn pick_link(&mut self, role: LinkRow) {
        let Some(stem) = self.seated().map(str::to_string) else {
            return;
        };
        let loaded = self.link_loaded.unwrap_or("auto");
        if self.core == Core::Mgba {
            let player = role.client_id() as u8;
            if self.link_player == Some(player) {
                return self.start_link(self.spawn_link(role), role.client_id());
            }
            if self.snapshot.as_ref().is_some_and(|s| !s.resume_trusted()) {
                return self.refuse();
            }
            self.link_player = Some(player);
            self.link_reload = Some((stem.clone(), loaded));
            self.reload = Some(Reload {
                stem,
                role,
                cancelled: false,
                from: self.link_hardware,
                from_serial: loaded,
                fallback: false,
            });
            self.game_menu = Some(GameMenu::Working {
                role,
                step: LinkStep::Radio,
                since: self.now(),
            });
            return;
        }
        let (_, serial) = self.link_mode(&stem);
        if serial == loaded {
            return self.start_link(self.spawn_link(role), role.client_id());
        }
        if self.snapshot.as_ref().is_some_and(|s| !s.resume_trusted()) {
            return self.refuse();
        }
        self.link_reload = Some((stem.clone(), serial));
        self.reload = Some(Reload {
            stem,
            role,
            cancelled: false,
            from: self.link_hardware.other(),
            from_serial: loaded,
            fallback: false,
        });
        self.game_menu = Some(GameMenu::Working {
            role,
            step: LinkStep::Radio,
            since: self.now(),
        });
    }

    pub(super) fn refuse_seated(&mut self) {
        self.close_game_menu();
        let caught = self.seat();
        let cart = match &mut self.phase {
            Phase::Playing { cart } => Some(std::mem::take(cart)),
            Phase::Doze { cart } => {
                *cart = None;
                None
            }
            _ => None,
        };
        if let Some(cart) = cart {
            self.refuse_out(cart, caught);
        }
    }

    pub(super) fn close_game_menu(&mut self) {
        self.game_menu = None;
        if let Some(mut starting) = self.starting.take() {
            starting.starter.cancel();
        }
        if !self.link_active() {
            self.radio.ask(RadioJob::Cool);
        }
        let uncollected =
            self.link_reload.is_some() && self.reload.as_ref().is_some_and(|r| !r.fallback);
        if uncollected {
            self.link_reload = None;
            self.reload = None;
        } else if let Some(reload) = &mut self.reload {
            reload.cancelled = true;
        }
    }

    pub(super) fn working_role(&self, client_id: u16) -> (LinkRow, Millis) {
        match self.game_menu {
            Some(GameMenu::Working { role, since, .. }) => (role, since),
            _ => (LinkRow::from_client_id(client_id), self.now()),
        }
    }

    pub(super) fn poll_link(&mut self) {
        let Some(mut starting) = self.starting.take() else {
            return;
        };
        match starting.starter.poll() {
            None => self.starting = Some(starting),
            Some(LinkProgress::At(step)) => {
                if let Some(GameMenu::Working { role, since, .. }) = self.game_menu {
                    self.game_menu = Some(GameMenu::Working { role, step, since });
                }
                self.starting = Some(starting);
            }
            Some(LinkProgress::Ready(link)) => {
                let (role, worked) = self.working_role(starting.client_id);
                self.game_menu = Some(GameMenu::Linked {
                    role,
                    worked,
                    since: self.now(),
                    opened: false,
                });
                self.begin_link(starting.client_id);
                if self.core == Core::Gambatte {
                    self.link_gb_peer = link.peer_ip();
                }
                self.link_transport = Some((starting.client_id, Box::new(link)));
            }
            // Cancel is not Close (Roy 2026-11-13): once the cancel lands, the plug comes back
            // out and the role picker stays up; a second B closes it.
            Some(LinkProgress::Failed(LinkFail::Cancelled)) => {
                let (role, _) = self.working_role(starting.client_id);
                self.unplug(role);
                self.unplug_to_pick = true;
            }
            Some(LinkProgress::Failed(fail)) => {
                let (role, worked) = self.working_role(starting.client_id);
                self.game_menu = Some(GameMenu::Failed {
                    role,
                    fail,
                    worked,
                    since: self.now(),
                });
            }
        }
    }

    pub(super) fn write_core(&self, core: Core) {
        let (Some(root), Some(cart)) = (
            self.root.clone(),
            self.shelf().carts.get(self.shelf().index),
        ) else {
            return;
        };
        if let Err(e) = slot_store::write_selected_core(&root, &cart.stem, core) {
            eprintln!("slot: core: could not write selected_core.txt: {e}");
        }
    }

    /// VOL+ and POWER: keep the next frame as it shows, HUD aside. A volume step the
    /// chord began with is taken back.
    pub(super) fn screenshot(&mut self) {
        if matches!(self.phase, Phase::Doze { .. })
            || self.shutting_down()
            || self.capturing
            || self.root().is_none()
        {
            return;
        }
        let now = self.now();
        if let Some(&(volume, muted, at)) = self.vol_before.last() {
            if now.saturating_sub(at) <= SHOT_CHORD_MS {
                *self.level_mut() = volume;
                *self.muted_mut() = muted;
                self.vol_before.clear();
                self.persist_soon();
            }
        }
        if self.hud.kind == HudKind::Volume {
            self.hud.shown_at = None;
        }
        self.shot_pending = true;
    }

    /// Two shots in one second keep apart: "… 2.png", "… 3.png".
    pub(super) fn free_shot_path(&self, path: PathBuf) -> PathBuf {
        let taken = |p: &PathBuf| p.exists() || self.last_shot.as_ref() == Some(p);
        if !taken(&path) {
            return path;
        }
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("slot")
            .to_string();
        (2..)
            .map(|n| path.with_file_name(format!("{stem} {n}.png")))
            .find(|p| !taken(p))
            .unwrap_or(path)
    }

    pub fn shot_pending(&self) -> bool {
        self.shot_pending
    }

    /// The frame the screenshot asked for, read back: written to the card, then the flash.
    pub fn save_screenshot(&mut self, rgba: Vec<u8>, w: u32, h: u32) {
        self.shot_pending = false;
        let Some(root) = self.root().map(Path::to_path_buf) else {
            return;
        };
        let stamp = slot_store::format_stamp(self.wall_secs());
        let path = match (
            matches!(self.phase, Phase::Playing { .. }),
            self.cart_in_slot(),
        ) {
            (true, Some((platform, stem))) => root
                .join("Screenshots")
                .join(platform.dir_name())
                .join(format!("{stem} {stamp}.png")),
            _ => root.join("Screenshots").join(format!("slot {stamp}.png")),
        };
        let path = self.free_shot_path(path);
        self.last_shot = Some(path.clone());
        crate::screenshot::save(path, rgba, w, h);
        let now = self.now();
        self.shot_flash = Some(now);
        self.hud.toast(Toast::ScreenshotSaved, now);
    }

    /// The Screenshots page: this game's from the in-game menu, every one from the main menu.
    pub(super) fn open_shots(&mut self, in_game: bool) {
        let Some(root) = self.root().map(Path::to_path_buf) else {
            return;
        };
        let list = match (in_game, self.cart_in_slot()) {
            (true, Some((platform, stem))) => crate::shots::for_game(&root, platform, &stem),
            (true, None) => return,
            (false, _) => crate::shots::all(&root),
        };
        // Nothing taken yet: shake no, like States with nothing saved, and stay in the menu.
        if list.is_empty() {
            return self.refuse();
        }
        self.shot_pics.clear();
        // It opens straight on the full-screen picture, with its hints showing.
        self.shots_closing = None;
        self.shot_power = 0.0;
        if !in_game {
            self.menu_leave = Some((self.now() as u64, QuickRow::Screenshots));
        }
        let mut view = crate::shots::ShotView::new(list, in_game, self.now());
        view.hint_hold = SHOT_HINTS_MS as f32 / 1000.0;
        self.shots = Some(view);
    }

    /// Close the page when what it was opened from has gone (the game ended, the menu closed).
    pub(super) fn keep_shots(&mut self, dt: f32) {
        let step = match self.shots_closing {
            Some(_) => -dt / POWER_OFF_S,
            None => dt / POWER_ON_S,
        };
        self.shot_power = (self.shot_power + step).clamp(0.0, 1.0);
        if self.shots_closing.is_some_and(|at| self.now() as u64 >= at + (POWER_OFF_S * 1000.0) as u64) {
            self.shots_closing = None;
            self.shots = None;
            self.shot_pics.clear();
        }
        let Some(view) = &mut self.shots else {
            return;
        };
        view.ease(dt);
        let home = match view.in_game {
            true => matches!(self.phase, Phase::Playing { .. }) && self.in_game_menu.is_some(),
            false => matches!(self.phase, Phase::QuickMenu { .. }),
        };
        if !home {
            self.shots = None;
            self.shot_pics.clear();
        }
    }

    pub(super) fn shots_input(&mut self, action: Action) {
        if self.shots_closing.is_some() {
            return;
        }
        let Some(view) = &mut self.shots else {
            return;
        };
        // Any key brings the full-screen hints back for a while.
        view.hint_hold = SHOT_HINTS_MS as f32 / 1000.0;
        if view.confirm {
            match action {
                Action::GbaDown(Btn::A) | Action::Insert => {
                    view.confirm = false;
                    view.delete_selected();
                }
                Action::GbaDown(Btn::B) | Action::QuickMenu => view.confirm = false,
                _ => {}
            }
            return;
        }
        match action {
            Action::GbaDown(Btn::Left) | Action::ShelfLeft => {
                view.step(false);
            }
            Action::GbaDown(Btn::Right) | Action::ShelfRight => {
                view.step(true);
            }
            Action::GbaDown(Btn::Y) if !view.shots.is_empty() => view.confirm = true,
            Action::GbaDown(Btn::B) if !view.in_game => self.shots_closing = Some(self.now() as u64),
            Action::GbaDown(Btn::B) => {
                self.shots = None;
                self.shot_pics.clear();
            }
            Action::QuickMenu => {
                let in_game = view.in_game;
                self.shots = None;
                self.shot_pics.clear();
                if in_game {
                    self.in_game_menu = None;
                } else if matches!(self.phase, Phase::QuickMenu { .. }) {
                    self.phase = Phase::Shelf;
                }
            }
            _ => {}
        }
    }

    pub(super) fn draw_shots(&self, view: &crate::shots::ShotView, out: &mut Vec<Draw>) {
        if view.zoom < 1.0 {
            self.draw_under_book(out);
        } else if view.full {
            // The picture fills the screen and the manual is not drawn: it stays open.
            slot_ui::book_hold(self.now() as u64);
        }
        let light = self.about_light();
        let full_hints = view.hints;
        // Like Game Settings: the menu fades out over the picture, and back in when it closes.
        let smooth = |t: f32| t * t * (3.0 - 2.0 * t);
        let opening = match (self.menu_leave, view.in_game) {
            (Some((_, row)), false) => (self.shot_power < 1.0 && self.shots_closing.is_none()).then_some((0.0, row)),
            _ => None,
        };
        // The menu stays put under the turning-on and turning-off picture.
        if let Some((_, row)) = opening {
            self.draw_quick_page(&row, true, out);
        } else if self.shots_closing.is_some() {
            self.draw_quick_page(&QuickRow::Screenshots, false, out);
        }
        slot_ui::ShotPage {
            count: view.shots.len(),
            sel: view.sel,
            pos: view.pos,
            pics: &self.shot_pics,
            full: view.full,
            zoom: view.zoom,
            hints: full_hints,
            confirm: view.confirm,
            faces: self.shot_faces.as_ref(),
            ink: self.menu_ink(),
            ground: slot_ui::theme::menu_flat(light),
            canvas: self.canvas(),
            now: self.now(),
            power: self.shot_power,
        }
        .draw(out);
        // A full page like the settings pages: no clock, battery or Wi-Fi in the corners.
    }

    pub fn shot_view(&self) -> Option<&crate::shots::ShotView> {
        self.shots.as_ref()
    }

    pub fn set_shot_faces(&mut self, faces: slot_ui::ShotFaces) {
        self.shot_faces = Some(faces);
    }

    pub fn shot_faces_mut(&mut self) -> Option<&mut slot_ui::ShotFaces> {
        self.shot_faces.as_mut()
    }

    pub fn set_shot_pics(&mut self, pics: Vec<(usize, TexId, f32)>) {
        self.shot_pics = pics;
    }

    /// START+SELECT+L+R: the cart starts over, as from power on.
    pub(super) fn reset_game(&mut self) {
        if !(matches!(self.phase, Phase::Playing { .. }) && self.game_ready) || self.link_active() {
            return;
        }
        self.reset_pending = true;
        self.in_game_menu = None;
        self.cheat_page = None;
        self.ach_page = None;
        self.hud.toast(Toast::GameReset, self.now());
    }

    pub fn take_reset(&mut self) -> bool {
        std::mem::take(&mut self.reset_pending)
    }

    /// Shutting down with a game playing and Resume Game on: keep its picture for the boot
    /// screen, as the device will start back into that game.
    pub(super) fn begin_capture(&mut self) {
        let playing = matches!(self.phase, Phase::Playing { .. }) && self.game_ready;
        self.capturing = playing && self.state.resume_game && !self.link_active();
    }

    pub fn capturing(&self) -> bool {
        self.capturing
    }

    pub fn set_boot_picture(&mut self, rgba: Vec<u8>, w: u32, h: u32) {
        self.capturing = false;
        self.boot_picture = Some((rgba, w, h));
    }

    pub fn take_boot_picture(&mut self) -> Option<(Vec<u8>, u32, u32)> {
        self.boot_picture.take()
    }

    pub fn picture_wanted(&self) -> bool {
        self.picture_wanted && self.resume_picture.is_none()
    }

    pub fn set_resume_picture(&mut self, tex: Option<TexId>) {
        self.picture_wanted = false;
        self.resume_picture = tex;
    }

    pub fn resume_picture_done(&self) -> bool {
        self.resume_picture.is_some()
            && matches!(self.phase, Phase::Playing { .. })
            && self.game_ready
    }

    pub fn clear_resume_picture(&mut self) -> Option<TexId> {
        self.resume_picture.take()
    }

    pub(super) fn begin_restart(&mut self) {
        if self.shutting_down() {
            return;
        }
        self.radio.wifi(WifiJob::RomManagerOff);
        if self.link_active() {
            self.end_link();
        }
        self.begin_capture();
        self.close_game_menu();
        self.remember_shelf();
        self.restarting = true;
        self.act_at = self.now() + SHUTDOWN_SHOW_MS;
        self.set_led(LedState::Off);
    }

    pub(super) fn begin_power_off(&mut self) {
        if self.powering_off {
            return;
        }
        if self.link_active() {
            self.end_link();
        }
        self.begin_capture();
        self.close_game_menu();
        self.remember_shelf();
        self.powering_off = true;
        self.act_at = self.now() + SHUTDOWN_SHOW_MS;
        self.set_led(LedState::Off);
    }

    pub fn on_battery(&mut self, b: Battery) {
        if b.percent > BATTERY_CRITICAL || self.powering_off {
            return;
        }
        if matches!(b.charge, Charge::Charging | Charge::Full) {
            return;
        }
        self.flush_resume();
        self.begin_power_off();
    }

    pub(super) fn doze_expired(&self) -> bool {
        if self.link_active() {
            return false;
        }
        let (Phase::Doze { .. }, Some(power)) = (&self.phase, &self.power) else {
            return false;
        };
        // Powered off only where the deep sleep could not be had, and never before it was due.
        let timeout = (power.timeout().as_millis() as Millis).max(self.deep_sleep_after());
        self.deep_tried && self.now().saturating_sub(self.dozed_at) >= timeout
    }

    /// Something is going on that is not a press: Auto Sleep starts counting again.
    pub fn keep_awake(&mut self) {
        self.last_activity = self.now();
    }

    /// Files go over the network with no button pressed: the console stays awake for them.
    /// The Manager's own page is up on the console. A phone with the Manager open in its browser
    /// keeps the console awake (`rom_manager_open`) but must not blank the menus: only drawing asks this.
    pub(super) fn manager_page_open(&self) -> bool {
        self.list_page
            .as_ref()
            .is_some_and(|p| p.kind == list_page::Kind::RomManager && !p.closing())
    }

    pub(super) fn rom_manager_open(&self) -> bool {
        self.list_page
            .as_ref()
            .is_some_and(|p| p.kind == list_page::Kind::RomManager && !p.closing())
            || crate::link_radio::web_active()
    }

    pub(super) fn auto_sleep_expired(&self) -> bool {
        let mut timeout = Millis::from(self.state.auto_sleep_secs) * 1_000;
        // Intros and cutscenes play with no press: in a game the screen waits far longer.
        if timeout > 0 && matches!(self.phase, Phase::Playing { .. }) {
            timeout = timeout.max(GAME_SLEEP_MIN_MS);
        }
        timeout > 0
            && !self.powering_off
            && !self.link_active()
            && !self.rom_manager_open()
            && !matches!(self.phase, Phase::Doze { .. })
            && self.now().saturating_sub(self.last_activity) >= timeout
    }

    pub fn settle_saves(&mut self) {
        self.state_writer.flush();
        if let Some(h) = self.pending_save.take() {
            let _ = h.join();
        }
    }

    pub(super) fn autosave(&mut self) {
        self.autosave_at = self.now() + AUTOSAVE_MS;
        self.settle_saves();
        let resume = self.now() >= self.resume_at;
        if resume {
            self.resume_at = self.now() + RESUME_MS;
        }
        let (Some(root), Some(snapshot), Some(cart)) = (&self.root, &self.snapshot, self.seated())
        else {
            return;
        };
        let (state, sav, what) = if resume {
            let Some(state) = snapshot.state() else {
                eprintln!("slot: autosave: the core gave up no state");
                return;
            };
            let (state, sav) = trusted_write(snapshot.as_ref(), state, "autosave");
            (state, sav, "autosave")
        } else {
            match trusted_sav(snapshot.as_ref(), "autosave") {
                Some(sav) => (None, Some(sav), "in-game save"),
                None => return,
            }
        };
        let (root, platform, core, cart) =
            (root.clone(), self.platform, self.core, cart.to_owned());
        let failing = self.card_writes.clone();
        let write = move || {
            let written = persist::flush(
                &root,
                platform,
                core,
                &cart,
                state.as_deref(),
                sav.as_deref(),
            );
            if let Err(e) = &written {
                eprintln!("slot: {what}: {e}");
            }
            failing.wrote(what, &written);
        };
        match std::thread::Builder::new()
            .name("slot-autosave".into())
            .spawn(write)
        {
            Ok(h) => self.pending_save = Some(h),
            Err(e) => eprintln!("slot: autosave: no writer thread: {e}"),
        }
    }

    pub fn flush_resume(&mut self) {
        self.settle_saves();
        self.autosave_at = self.now() + AUTOSAVE_MS;
        self.resume_at = self.now() + RESUME_MS;
        let (Some(root), Some(snapshot), Some(cart)) = (&self.root, &self.snapshot, self.seated())
        else {
            return;
        };
        let Some(state) = snapshot.state() else {
            eprintln!("slot: flush: the core gave up no state");
            return;
        };
        let (state, sav) = trusted_write(snapshot.as_ref(), state, "flush");
        let written = persist::flush(
            root,
            self.platform,
            self.core,
            cart,
            state.as_deref(),
            sav.as_deref(),
        );
        if let Err(e) = &written {
            eprintln!("slot: flush: {e}");
        }
        self.card_writes.wrote("flush", &written);
    }

    pub(super) fn ring(&self) -> Option<StateRing> {
        let (Some(root), Some(cart)) = (&self.root, self.seated()) else {
            return None;
        };
        Some(StateRing::new(root, self.platform, self.core, cart))
    }

    pub(super) fn seated(&self) -> Option<&str> {
        match &self.phase {
            Phase::Playing { cart } | Phase::Polaroids { cart } => Some(cart),
            _ => None,
        }
    }

    /// The saves on the card once a save being written is in: waits for it, at most 3 s.
    pub(super) fn entries_settled(&self) -> Vec<StateEntry> {
        if let Some(h) = &self.pending_save {
            let until = std::time::Instant::now() + std::time::Duration::from_secs(3);
            while !h.is_finished() && std::time::Instant::now() < until {
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
        }
        self.entries()
    }

    pub(super) fn entries(&self) -> Vec<StateEntry> {
        self.ring().and_then(|r| r.list().ok()).unwrap_or_default()
    }

    /// Nothing saved for this game yet (looked at once a second, not every frame).
    pub(super) fn no_states(&self) -> bool {
        let (at, none) = self.states_probe.get();
        if self.now().saturating_sub(at) < 1000 && at != 0 {
            return none;
        }
        let none = self.entries_settled().is_empty();
        self.states_probe.set((self.now().max(1), none));
        none
    }

    pub(super) fn open_polaroids(&mut self) {
        if self.link_active() {
            return self.refuse();
        }
        let entries = self.entries_settled();
        if entries.is_empty() {
            return self.refuse();
        }
        let Phase::Playing { cart } = &mut self.phase else {
            return;
        };
        let cart = std::mem::take(cart);
        self.polaroids = Some(Polaroids::new(entries));
        self.phase = Phase::Polaroids { cart };
        self.push_hint_faces();
    }

    pub(super) fn close_polaroids(&mut self) {
        let Phase::Polaroids { cart } = &mut self.phase else {
            return;
        };
        let cart = std::mem::take(cart);
        self.polaroids = None;
        self.phase = Phase::Playing { cart };
        if std::mem::take(&mut self.states_from_menu) {
            self.in_game_menu = Some(QuickRow::States);
        }
    }

    pub(super) fn load_selected(&mut self) {
        let state = self
            .polaroids
            .as_ref()
            .and_then(|p| p.selected())
            .map(|e| e.state.clone());
        let refused = state.map(|state| self.load_file(&state)) == Some(false);
        if !refused {
            self.states_from_menu = false;
            self.close_polaroids();
        }
    }

    /// Y on a state asks first: A deletes it, B keeps it.
    pub(super) fn ask_state_delete(&mut self) {
        let faces = self.state_confirm;
        if let (Some(p), Some(faces)) = (&mut self.polaroids, faces) {
            if !p.is_empty() {
                p.confirm = Some(faces);
            }
        }
    }

    pub(super) fn end_state_confirm(&mut self) {
        if let Some(p) = &mut self.polaroids {
            p.confirm = None;
        }
    }

    pub fn set_state_confirm_faces(&mut self, faces: slot_ui::ConfirmFaces) {
        self.state_confirm = Some(faces);
    }

    pub(super) fn delete_selected(&mut self) {
        self.settle_saves();
        let stamp = self
            .polaroids
            .as_ref()
            .and_then(|p| p.selected())
            .map(|e| e.stamp.clone());
        let (Some(stamp), Some(ring)) = (stamp, self.ring()) else {
            return;
        };
        if let Err(e) = ring.remove(&stamp) {
            eprintln!("slot: delete: {e}");
            return;
        }
        let Some(p) = &mut self.polaroids else {
            return;
        };
        p.remove_selected();
        if p.is_empty() {
            self.close_polaroids();
        }
    }

    pub(super) fn load_newest(&mut self) {
        let Some(newest) = self.entries_settled().first().map(|e| e.state.clone()) else {
            return self.refuse();
        };
        self.load_file(&newest);
    }

    pub(super) fn load_file(&mut self, state: &Path) -> bool {
        if !self.may_load_state() {
            self.refuse();
            return false;
        }
        let Some(snapshot) = &self.snapshot else {
            return false;
        };
        let bytes = match std::fs::read(state) {
            Ok(bytes) => bytes,
            Err(e) => {
                eprintln!("slot: load: {e}");
                return false;
            }
        };
        snapshot.load(bytes);
        self.hud.toast(Toast::StateLoaded, self.now());
        true
    }

    pub(super) fn save_state(&mut self) {
        let (Some(ring), Some(snapshot)) = (self.ring(), &self.snapshot) else {
            return;
        };
        if !snapshot.resume_trusted() {
            eprintln!("slot: save: the core refused the resume it was given, not pushing a state");
            return self.refuse();
        }
        let Some(state) = snapshot.state() else {
            eprintln!("slot: save: the core gave up no state");
            return;
        };
        let thumb = snapshot.thumb().unwrap_or_default();
        let stamp = free_stamp(&ring, self.wall_secs());
        // A PlayStation state is 4 MB: written with fsync on a slow card it holds the screen
        // for seconds. The card is written on its own thread (temp file, then rename), and a
        // save asked for while the last is still being written is declined, never waited on.
        let writing = self.pending_save.as_ref().is_some_and(|h| !h.is_finished());
        if writing {
            eprintln!("slot: save: the last save is still being written, not starting another");
            return;
        }
        self.settle_saves();
        let failing = self.card_writes.clone();
        let write = move || {
            let pushed = ring.push(&state, &thumb, &stamp);
            if let Err(e) = &pushed {
                eprintln!("slot: save: {e}");
            }
            failing.wrote("save state", &pushed);
        };
        match std::thread::Builder::new().name("slot-save".into()).spawn(write) {
            Ok(h) => self.pending_save = Some(h),
            Err(e) => {
                eprintln!("slot: save: no writer thread: {e}");
                return;
            }
        }
        self.hud.toast(Toast::StateSaved, self.now());
    }

    pub fn set_legend_faces(&mut self, faces: Vec<TexId>) {
        self.legend_faces = faces;
        self.push_hint_faces();
    }

    pub(super) fn push_hint_faces(&mut self) {
        let faces = self.legend_faces.clone();
        if let Some(p) = &mut self.polaroids {
            p.set_hint_faces(faces);
        }
    }

    pub fn set_icon_faces(&mut self, faces: Vec<TexId>) {
        self.hud.set_icons(faces);
    }

    pub fn set_toast_faces(&mut self, faces: Vec<TexId>) {
        self.hud.set_toasts(faces);
    }

    pub fn set_toast_sizes(&mut self, sizes: Vec<(u32, u32)>) {
        self.hud.set_toast_sizes(sizes);
    }

    pub fn show_toast(&mut self, toast: Toast) {
        let now = self.now();
        self.hud.toast(toast, now);
    }

    pub fn toast_tex(&self, toast: Toast) -> Option<TexId> {
        self.hud.toast_tex(toast)
    }

    pub fn toast(&self) -> Option<Toast> {
        self.hud.said(self.now())
    }

    /// New labels are cached in the background while no game is running.
    pub fn labels_may_cache(&self) -> bool {
        matches!(
            self.phase,
            Phase::SetClock { .. }
                | Phase::Shelf
                | Phase::QuickMenu { .. }
                | Phase::About
                | Phase::ScreenColors
                | Phase::ScreenColorsPage
                | Phase::Buttons { .. }
        )
    }

    /// The caching banner takes the top bar on the shelf while nothing else is in it.
    pub fn labels_banner_shown(&self) -> bool {
        let now = self.now();
        self.on_shelf()
            && self.core_picker.is_none()
            && self.shell_picker.is_none()
            && !self.hud.visible(now)
            && self.hud.said(now).is_none()
    }

    pub fn say_labels_ready(&mut self) {
        self.hud.toast(Toast::LabelsReady, self.now());
    }

    pub fn card_alarm(&self) -> bool {
        self.hud.alarmed()
    }

    pub fn polaroid_entries(&self) -> &[StateEntry] {
        match &self.polaroids {
            Some(p) => &p.entries,
            None => &[],
        }
    }

    pub fn set_polaroid_faces(&mut self, faces: Vec<TexId>) {
        if let Some(p) = &mut self.polaroids {
            p.set_faces(faces);
        }
    }

    /// The save the console shows now: its picture, which of how many, and whether Y asked
    /// to delete it.
    pub fn save_window_of(&self) -> Option<(std::path::PathBuf, usize, usize, bool)> {
        let p = self.polaroids.as_ref()?;
        let e = p.selected()?;
        Some((e.thumb.clone(), p.index, p.entries.len(), p.confirm.is_some()))
    }

    pub fn polaroid_stamp(&self) -> Option<&str> {
        self.polaroids
            .as_ref()
            .and_then(|p| p.selected())
            .map(|e| e.stamp.as_str())
    }

    pub fn polaroid_title(&self, now: &str) -> String {
        self.polaroids
            .as_ref()
            .map_or_else(String::new, |p| p.title(now))
    }

    pub fn set_polaroid_title_face(&mut self, face: TexId, w: u32, h: u32) {
        if let Some(p) = &mut self.polaroids {
            p.set_title_face(Some((face, w, h)));
        }
    }
}
