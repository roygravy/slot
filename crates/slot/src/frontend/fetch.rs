use super::*;

impl Frontend {
    /// A game in the slot gets its manual cover looked for: found on the card at once, fetched
    /// when Home Wi-Fi is connected. A game gone from the slot takes its cover with it.
    pub(super) fn fetch_manual_of_game(&mut self) {
        if let Some(root) = self.session.app().root() {
            if !self.cache_checked {
                self.cache_checked = true;
                slot_labels::check_manual_cache(root);
            }
        }
        let app = self.session.app();
        let online = app.home_wifi_on() && app.home_connected();
        let key = app.cart_in_slot().map(|(p, s)| (p, s, online));
        // A game still going in waits: no disk, decoding or thread start in the opening animation.
        // (and until the in-game menu is opened: cover and achievement art come then, Roy 5-dec)
        if key.is_some() && (!app.manual_settled() || app.in_game_menu().is_none()) {
            return;
        }
        if self.cover_now.as_ref().map(|(k, _)| k) == key.as_ref() {
            return;
        }
        let same_game = |a: &(slot_store::Platform, String, bool), b: &(slot_store::Platform, String, bool)| a.0 == b.0 && a.1 == b.1;
        let kept = matches!((&self.cover_now, &key), (Some((a, _)), Some(b)) if same_game(a, b));
        let mut reset = false;
        if !kept {
            slot_ui::set_game_cover(None);
            reset = true;
            self.manual_now = None;
            self.manual_probe = None;
            for slot in &mut self.manual_slots {
                slot.1 = None;
            }
        }
        #[cfg(feature = "retroachievements")]
        {
            if !kept {
                slot_ui::set_ra_cover(None);
                if let Ok(mut a) = crate::ra_page::panini::ART.lock() {
                    *a = None;
                }
            }
            self.ra_art = key.as_ref().and_then(|key| {
                let root = app.root()?.to_path_buf();
                let cart = app.carts().find(|c| c.platform == key.0 && c.stem == key.1)?.clone();
                crate::ra_art::RaArt::spawn(root, cart, key.2)
            });
        }
        self.cover_now = key.and_then(|key| {
            let root = app.root()?.to_path_buf();
            let cart = app.carts().find(|c| c.platform == key.0 && c.stem == key.1)?.clone();
            let worker = crate::cover_fetch::CoverFetch::spawn(root, cart, key.2);
            Some((key, worker))
        });
        if reset {
            self.session.app_mut().man_reset();
        }
    }


    /// The cover once the worker has it: uploaded, and shown the next time the manual opens.
    pub(super) fn sync_manual_cover(&mut self, compositor: &mut Compositor) {
        if !self.session.app().manual_settled() {
            return;
        }
        #[cfg(feature = "retroachievements")]
        if let Some((cover, page)) = self.ra_art.as_ref().and_then(|w| w.take()) {
            if let Some(face) = cover.as_deref().and_then(slot_ui::game_cover_face) {
                let tex = compositor.create_texture(face.w, face.h, &face.rgba);
                slot_ui::set_ra_cover(Some((tex, face.w, face.h)));
            }
            if let Some(face) = page.as_deref().and_then(slot_ui::game_cover_face) {
                if let Ok(mut a) = crate::ra_page::panini::ART.lock() {
                    *a = Some(slot_ui::CartFace { rgba: face.rgba, w: face.w, h: face.h });
                }
            }
        }
        let Some(path) = self.cover_now.as_ref().and_then(|(_, w)| w.take()) else {
            return;
        };
        if let Some(face) = slot_ui::game_cover_face(&path) {
            let tex = compositor.create_texture(face.w, face.h, &face.rgba);
            slot_ui::set_game_cover(Some((tex, face.w, face.h)));
        }
    }

    /// The manual of the game in the slot: its page count from the card's note, the manual's
    /// legend, and, while Instructions is open, the pages it needs asked for and the ones that
    /// have come uploaded.
    pub(super) fn sync_manual(&mut self, compositor: &mut Compositor) {
        if !self.session.app().manual_settled() {
            return;
        }
        let Some((platform, stem)) = self.session.app().cart_in_slot() else {
            return;
        };
        let (root, cart) = {
            let app = self.session.app();
            let Some(root) = app.root().map(|r| r.to_path_buf()) else { return };
            let Some(cart) = app.carts().find(|c| c.platform == platform && c.stem == stem).cloned() else { return };
            (root, cart)
        };
        let pre = self.manual_pre.as_ref().is_some_and(|r| r.load(std::sync::atomic::Ordering::Relaxed));
        let busy = pre || self.cover_now.as_ref().is_some_and(|(_, w)| w.working()) || self.manual_now.is_some() && self.session.app().man_wanted().len() > 0;
        self.session.app_mut().set_man_busy(busy);
        if self.session.app().man_count() == 0 && self.manual_probe.is_none_or(|t| t.elapsed() >= Duration::from_secs(2)) {
            self.manual_probe = Some(Instant::now());
            if let Some(n) = slot_labels::manual_count(&root, &cart).filter(|n| *n > 1) {
                self.session.app_mut().set_man_count(n);
            }
        }
        // Instructions opens once every page is on the card (Roy 5-dec: turning must not wait).
        if !self.session.app().man_ready_now() && self.manual_whole_probe.is_none_or(|t| t.elapsed() >= Duration::from_millis(500)) {
            self.manual_whole_probe = Some(Instant::now());
            let n = self.session.app().man_count();
            let whole = n > 0 && (0..n).all(|p| slot_labels::manual_page_path(&root, &cart, p).is_file());
            self.session.app_mut().set_man_whole(whole);
        }
        if self.session.app().man_faces_wanted() {
            let mut up = |f: slot_ui::UndoFace| {
                let (w, h) = (f.w, f.h);
                (compositor.create_texture(f.w, f.h, &f.rgba), w, h)
            };
            let Some(missing_face) = slot_ui::help_line_face("This page isn't available.") else { return };
            let missing = up(missing_face);
            // The reader's legend, light on its dim strip: the arrows turn, B closes, MENU
            // hides the manual and shows it again (Roy 22-nov).
            let ink = [236, 236, 232];
            let legend: Vec<(slot_ui::TexId, u32)> = [
                slot_ui::arrows_hint_coloured("Turn", ink),
                slot_ui::hint_wide_coloured("B", "Close", ink),
                slot_ui::hint_wide_coloured("MENU", "Hide/Show", ink),
            ]
            .into_iter()
            .map(|f| {
                let w = f.w;
                (up(f).0, w)
            })
            .collect();
            self.session.app_mut().man_set_faces(slot_ui::ManualFaces { legend, missing });
        }
        let wanted = self.session.app().man_wanted();
        if !wanted.is_empty() && self.manual_now.as_ref().is_none_or(|(_, asked)| *asked != wanted) {
            let online = {
                let app = self.session.app();
                app.home_wifi_on() && app.home_connected()
            };
            if self.manual_now.is_none() {
                self.manual_now = Some((crate::manual_fetch::ManualFetch::spawn(root.clone(), cart.clone(), online), Vec::new()));
            }
            if let Some((worker, asked)) = self.manual_now.as_mut() {
                worker.ask(wanted.clone());
                *asked = wanted;
            }
        }
        while let Some(landed) = self.manual_now.as_ref().and_then(|(w, _)| w.take()) {
            match landed {
                crate::manual_fetch::Landed::Page(n, count, path) => {
                    self.session.app_mut().set_man_count(count);
                    let Some(mut face) = slot_ui::game_cover_face(&path) else {
                        self.session.app_mut().man_fail(n);
                        continue;
                    };
                    // The staples sit in the scan's own holes (Roy 5-dec; not the SNES's).
                    let holes = if !matches!(platform, Console::Snes | Console::Md) { slot_ui::staple_holes(&face.rgba, face.w, face.h, if platform == Console::Psx { 2 } else { 1 }) } else { None };
                    self.session.app_mut().man_set_holes(n, holes);
                    // The page that lies at the spine takes the paper's round corners.
                    // SNES (Roy 21-nov): every outer corner the small round, the spine square.
                    if !matches!(platform, Console::Snes | Console::Md) {
                        round_spine_corners(&mut face, 7, false);
                    } else {
                        let back = self.session.app().man_back_page() == Some(n);
                        let outer_right = n == 0 || (!back && n % 2 == 0);
                        round_spine_corners(&mut face, 3, outer_right);
                    }
                    let keep = self.session.app().man_keep();
                    // A texture of its own: the page's last, else an empty one, else the one of a
                    // page no longer near the open spread.
                    let at = self
                        .manual_slots
                        .iter()
                        .position(|s| s.1 == Some(n))
                        .or_else(|| self.manual_slots.iter().position(|s| s.1.is_none()))
                        .or_else(|| self.manual_slots.iter().position(|s| s.1.is_some_and(|p| !keep.contains(&p))));
                    let Some(at) = at else { continue };
                    if let Some(old) = self.manual_slots[at].1.filter(|p| *p != n) {
                        self.session.app_mut().man_drop(old);
                    }
                    let id = match self.manual_slots[at].0 {
                        Some(id) => {
                            compositor.update_texture(id, face.w, face.h, &face.rgba);
                            id
                        }
                        None => compositor.create_texture(face.w, face.h, &face.rgba),
                    };
                    self.manual_slots[at] = (Some(id), Some(n));
                    self.session.app_mut().man_land(n, (id, face.w, face.h));
                }
                crate::manual_fetch::Landed::Failed(n) => self.session.app_mut().man_fail(n),
            }
        }
    }

    /// A game started with Wi-Fi connected has its cheats fetched straight away, so the
    /// Cheats page has them while it is played; carts without a file are asked after once.

    /// A game started with Wi-Fi connected has its cheats fetched straight away, so the
    /// Cheats page has them while it is played; carts without a file are asked after once.
    pub(super) fn fetch_cheats_of_game(&mut self) {
        let app = self.session.app();
        let online = app.home_wifi_on() && app.home_connected();
        // Not during the opening: the fetches, their decoding and the card writes wait until the
        // game is up and its screen fully lit (Roy 29-nov).
        // Cheats and the manual are fetched once the in-game menu is opened (Roy 5-dec), not as
        // the game starts; the worker stays when the menu closes.
        if app.cart_in_slot().is_some() && app.in_game_menu().is_none() {
            return;
        }
        let key = app.cart_in_slot().filter(|_| online && app.manual_settled());
        if self.cheat_now.as_ref().map(|(k, _)| k) == Some(&key) {
            return;
        }
        // The manual's first pages come to the card along with the cheats, so Instructions
        // opens without waiting.
        if let (Some((platform, stem)), Some(root)) = (key.as_ref(), app.root()) {
            if let Some(cart) = app.carts().find(|c| c.platform == *platform && c.stem == *stem) {
                self.manual_pre = Some(crate::manual_fetch::preload(root.to_path_buf(), cart.clone()));
            }
        }
        let worker = key.as_ref().and_then(|(platform, stem)| {
            let root = app.root()?.to_path_buf();
            let cart = app
                .carts()
                .find(|c| c.platform == *platform && c.stem == *stem)?
                .clone();
            Some(crate::cheat_fetch::CheatFetch::spawn(root, vec![cart]))
        });
        // The worker stays while the game is in the slot; a new game ends the old one.
        self.cheat_now = Some((key, worker));
    }

    /// The Cheats row: a spinner while the game's cheats are fetched, and the file looked for
    /// again (once a second) while the in-game menu is open and there are none.
    pub(super) fn sync_cheats_row(&mut self) {
        if self.session.app().cheats_on() || self.session.app().cart_in_slot().is_none() {
            return;
        }
        // Only while the in-game menu is up: no card read on the main thread while a game opens or plays.
        if self.session.app().in_game_menu().is_none() {
            return;
        }
        let busy = self.cheat_now.as_ref().and_then(|(_, w)| w.as_ref()).is_some_and(|w| w.working());
        self.session.app_mut().set_cheats_busy(busy);
        self.session.app_mut().set_net_failed(crate::manual_fetch::net_failed(), crate::cheat_fetch::net_failed());
        if self.cheat_probe.is_none_or(|t| t.elapsed() >= Duration::from_secs(1)) {
            self.cheat_probe = Some(Instant::now());
            self.session.app_mut().reload_cheats();
        }
    }

    pub fn app(&self) -> &crate::app::App {
        self.session.app()
    }

    pub fn core_settling(&self) -> bool {
        self.session.core_settling()
    }

    pub fn advance_at(&mut self, input: &mut dyn InputSource, now: Millis, dt: f32) {
        let events = input.poll(now);
        self.session
            .set_menu_dpad_display(input.menu_dpad_display());
        self.session.feed(events, now);
        self.session.update(dt);
        self.fetch_once_online();
    }

    pub(super) fn now(&self) -> Millis {
        self.start.elapsed().as_millis() as Millis
    }

    pub fn powering_off(&self) -> bool {
        self.session.app().ready_to_power_off()
    }

    /// The light sleep: the screen is off and nothing needs drawing.
    pub fn dozing(&self) -> bool {
        matches!(self.session.app().phase(), Phase::Doze { .. })
    }

    /// A game is open (playing or in its menu), the screen on.
    pub fn game_open(&self) -> bool {
        self.session.has_core() && !self.dozing()
    }

    pub fn restarting(&self) -> bool {
        self.session.app().ready_to_restart()
    }

    pub fn restart(&mut self) {
        self.leave_boot_picture();
        self.session.close_audio();
        self.session.app_mut().restart();
    }

    pub fn poweroff(&mut self) {
        self.leave_boot_picture();
        self.session.close_audio();
        self.session.app_mut().poweroff();
    }

    /// Shutting down in a game: its picture becomes the boot screen.
    pub(super) fn leave_boot_picture(&mut self) {
        let app = self.session.app_mut();
        let Some((rgba, w, h)) = app.take_boot_picture() else {
            return;
        };
        if let Some(root) = app.root().map(|r| r.to_path_buf()) {
            crate::bootlogo::install_picture(&root, &rgba, (w as usize, h as usize));
        }
    }

    /// For previews: the picture a shutdown would leave as the boot screen.
    pub fn boot_picture(&mut self) -> Option<(Vec<u8>, u32, u32)> {
        self.session.app_mut().take_boot_picture()
    }

    pub fn stop(&mut self) {
        self.session.app_mut().flush_resume();
        self.session.app_mut().settle_saves();
        self.session.app_mut().clear_loading_mark();
    }
}
