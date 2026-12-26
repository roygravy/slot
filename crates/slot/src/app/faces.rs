use super::*;
use super::sk::SK_TITLE_IN_MS;

impl App {
    pub fn set_buttons_faces(&mut self, faces: slot_ui::ButtonsFaces) {
        self.buttons_faces = Some(faces);
    }

    pub fn set_quick_menu_faces(&mut self, faces: QuickMenuFaces) {
        self.quick_menu_faces = Some(faces);
    }

    pub fn set_quick_zone_faces(&mut self, dim: (TexId, u32, u32), lit: (TexId, u32, u32)) {
        self.quick_zone_faces = Some([dim, lit]);
    }

    /// The clock's city for Time Zone, or its bare offset from before cities.
    pub fn zone_name(&self) -> String {
        match self.time_zone() {
            TimeZone::City(zone) => zone.name.to_string(),
            TimeZone::Fixed(min) => {
                let sign = if min < 0 { '-' } else { '+' };
                format!("UTC{sign}{:02}:{:02}", min.abs() / 60, min.abs() % 60)
            }
        }
    }

    pub fn clock_24h(&self) -> bool {
        self.state.clock_24h
    }

    pub fn set_quick_network_faces(&mut self, dim: (TexId, u32, u32), lit: (TexId, u32, u32)) {
        self.quick_network_faces = Some([dim, lit]);
    }

    /// The home network's name while Home Wi-Fi is on and connected.
    pub fn home_network(&self) -> Option<String> {
        self.state
            .home_wifi_enabled
            .then(|| self.radio.home_ssid())
            .flatten()
    }

    pub fn set_quick_clock_faces(&mut self, dim: (TexId, u32, u32), lit: (TexId, u32, u32)) {
        self.quick_clock_faces = Some([dim, lit]);
    }

    pub fn set_quick_wallpaper_faces(&mut self, dim: (TexId, u32, u32), lit: (TexId, u32, u32)) {
        self.quick_wallpaper_faces = Some([dim, lit]);
    }

    pub fn set_quick_bezel_faces(
        &mut self,
        platform: Platform,
        dim: (TexId, u32, u32),
        lit: (TexId, u32, u32),
    ) {
        self.quick_bezel_faces[bezel_slot(platform)] = Some([dim, lit]);
    }

    pub fn bezel_files(&self, platform: Platform) -> Vec<String> {
        match platform {
            Platform::Gba => Vec::new(),
            _ => self
                .root()
                .map(|root| crate::bezel::list(root, platform))
                .unwrap_or_default(),
        }
    }

    pub(super) fn bezel_choices(&self, _platform: Platform) -> Vec<BezelPick> {
        vec![BezelPick::None]
    }

    pub(super) fn bezel_pick(&mut self, platform: Platform) -> &mut BezelPick {
        match platform {
            Platform::Gba | Platform::Nes | Platform::Snes | Platform::Psx | Platform::Md => &mut self.state.bezel_gba,
            Platform::Gb => &mut self.state.bezel_gb,
            Platform::Gbc => &mut self.state.bezel_gbc,
        }
    }

    pub fn resolved_bezel(&self, platform: Platform) -> BezelPick {
        let pick = match platform {
            Platform::Gba | Platform::Nes | Platform::Snes | Platform::Psx | Platform::Md => &self.state.bezel_gba,
            Platform::Gb => &self.state.bezel_gb,
            Platform::Gbc => &self.state.bezel_gbc,
        };
        match self.bezel_choices(platform).contains(pick) {
            true => pick.clone(),
            false => BezelPick::None,
        }
    }

    pub(super) fn cycle_bezel(&mut self, platform: Platform, right: bool) {
        let choices = self.bezel_choices(platform);
        let key = self.resolved_bezel(platform).key();
        let at = choices.iter().position(|c| c.key() == key).unwrap_or(0);
        let n = choices.len();
        *self.bezel_pick(platform) = choices[if right {
            (at + 1) % n
        } else {
            (at + n - 1) % n
        }]
        .clone();
    }

    pub fn sp_frame(&self) -> bool {
        !self.game_fills() && self.resolved_bezel(self.playing_platform()) == BezelPick::Ags102
    }

    pub fn set_game_bezel(&mut self, tex: Option<TexId>) {
        self.game_bezel = tex;
    }

    pub fn shown_game_bezel(&self) -> Option<TexId> {
        if self.video_mode() != VideoMode::Actual || self.game_fills() {
            return None;
        }
        self.game_bezel
    }

    pub fn wallpaper_files(&self) -> Vec<String> {
        self.root().map(crate::wallpaper::list).unwrap_or_default()
    }

    pub fn wallpaper(&self) -> WallpaperPick {
        self.state.wallpaper.clone()
    }

    /// What Wallpaper shows: Dark, Light or one of your own. A card still on Default (or the
    /// old blur, or the Off there once was) shows the theme's own wallpaper, and so does your
    /// own file while it cannot be loaded.
    pub fn resolved_wallpaper(&self) -> WallpaperPick {
        let theme = if self.light() {
            WallpaperPick::Light
        } else {
            WallpaperPick::Dark
        };
        match &self.state.wallpaper {
            WallpaperPick::Dark => WallpaperPick::Dark,
            WallpaperPick::Light => WallpaperPick::Light,
            WallpaperPick::File(name) => WallpaperPick::File(name.clone()),
            WallpaperPick::Random => WallpaperPick::Random,
            _ => theme,
        }
    }

    pub fn shown_wallpaper(&mut self) -> Option<String> {
        match self.resolved_wallpaper() {
            WallpaperPick::File(name) => Some(name),
            WallpaperPick::Random => self.random_wallpaper(),
            _ => None,
        }
    }

    pub(super) fn random_wallpaper(&mut self) -> Option<String> {
        if self.random_wallpaper.is_none() {
            let seed = self.wall_secs().unsigned_abs();
            let pick = self
                .root()
                .and_then(|root| crate::wallpaper::pick(root, seed))
                .and_then(|path| Some(path.file_name()?.to_str()?.to_owned()));
            self.random_wallpaper = Some(pick);
        }
        self.random_wallpaper.clone().flatten()
    }

    pub(super) fn cycle_wallpaper(&mut self, right: bool) {
        let mut choices = vec![WallpaperPick::Dark, WallpaperPick::Light];
        choices.extend(self.wallpaper_files().into_iter().map(WallpaperPick::File));
        let key = self.resolved_wallpaper().key();
        let at = choices.iter().position(|c| c.key() == key).unwrap_or(0);
        let n = choices.len();
        let next = if right {
            (at + 1) % n
        } else {
            (at + n - 1) % n
        };
        self.state.wallpaper = choices[next].clone();
        self.mark_stars();
    }

    /// The wallpaper behind the shelf and menus: the theme's own default, or none (black) when
    /// Wallpaper is Off.
    pub(super) fn ground_face(&self) -> Option<TexId> {
        match self.resolved_wallpaper() {
            WallpaperPick::None => None,
            WallpaperPick::Light => self.ground_light.or(self.ground),
            WallpaperPick::File(_) | WallpaperPick::Random if self.wallpaper.is_some() => {
                self.wallpaper
            }
            WallpaperPick::File(_) | WallpaperPick::Random if self.light() => {
                self.ground_light.or(self.ground)
            }
            _ => self.ground,
        }
    }

    /// Which About back to show: the one matching the wallpaper, Dark or Light; with your own
    /// wallpaper the dark one, like its menus.
    pub fn about_light(&self) -> bool {
        self.light_ground()
    }

    /// Whether the wallpaper behind the shelf and menus is a light one, so text and shadows on
    /// it go dark. Over your own wallpaper the menus are always the black ones, whatever the
    /// Slot Color (Roy).
    pub(super) fn light_ground(&self) -> bool {
        match self.resolved_wallpaper() {
            WallpaperPick::Light => true,
            WallpaperPick::File(_) | WallpaperPick::Random => {
                !self.own_wallpaper_shown() && self.light()
            }
            _ => false,
        }
    }

    /// The shelf's console name and game title: on your own wallpaper black over a light one
    /// and white over a dark one, not tied to the menus (Roy 2026-11-17); on Dark and Light as
    /// the menus are.
    pub(super) fn shelf_ink(&self) -> slot_ui::theme::Ink {
        let face = self.ground_face();
        match self.shadow_grounds.iter().find(|(f, _)| Some(*f) == face) {
            Some((_, ground)) if self.own_wallpaper_shown() => {
                slot_ui::theme::ink(ground.light(tint_alpha(self.state.wallpaper_tint)))
            }
            _ => self.menu_ink(),
        }
    }

    pub(super) fn menu_ground(&self) -> Option<TexId> {
        self.ground_face()
    }

    /// Dark ink on a light wallpaper, light ink on a dark one or on black (Wallpaper Off).
    /// The light manual (dark ink on light paper) or the dark one.
    pub fn book_light(&self) -> bool {
        self.state.book_light
    }

    pub fn menu_ink(&self) -> slot_ui::theme::Ink {
        // One menu for every wallpaper: the Dark and Light ones get the same wash, shadow and
        // see-through as your own wallpapers (Roy 2026-11-12, ui9).
        // The system menu follows the wallpaper again, as in v1.3.2 (Roy 5-dec).
        let mut ink = slot_ui::theme::ink(self.light_ground());
        // Over your own wallpaper the wash is a touch darker (Roy 6-dec).
        if self.own_wallpaper_shown() && !self.light_ground() {
            ink.wash[3] = (ink.wash[3] + OWN_WALLPAPER_EXTRA_WASH).min(1.0);
        }
        ink
    }

    /// The manual picks its own paper, apart from the wallpaper (Roy 2026-11-16).
    pub fn book_ink(&self) -> slot_ui::theme::Ink {
        slot_ui::theme::ink(self.state.book_light)
    }

    /// Words that stand on the wallpaper itself (the slot's name, the game's title, the core
    /// picker's keys): dark on a light wallpaper, light on a dark one, whatever paper the
    /// manual has (Roy 2026-11-16).
    pub fn wall_ink(&self) -> slot_ui::theme::Ink {
        slot_ui::theme::ink(self.light_ground())
    }

    /// What the held manual lies over (Roy 16-nov): the shelf as it is, carts and slot.
    pub(super) fn draw_under_book(&self, out: &mut Vec<Draw>) {
        self.draw_background(out);
        self.shelf().draw_row(self.canvas(), None, 0.0, 0.0, 1.0, out);
        self.draw_idle_slot(out);
        // The clock and battery go as the veil comes, not at once (Roy 22-nov).
        let left = 1.0 - slot_ui::shelf_veil(self.now() as u64);
        if left > 0.01 {
            let from = out.len();
            self.draw_shelf_footer(out);
            for d in &mut out[from..] {
                match d {
                    Draw::Rect { colour, .. } | Draw::Tint { colour, .. } | Draw::Shade { colour, .. } | Draw::Slice { colour, .. } => colour[3] *= left,
                    Draw::Tex { alpha, .. } | Draw::Part { alpha, .. } => *alpha *= left,
                    _ => {}
                }
            }
        }
        // Back from Screen Calibration: its picture lies under the manual and fades.
        let now = self.now() as u64;
        let _ = now;
    }

    pub(super) fn draw_about_page(&self, out: &mut Vec<Draw>) {
        slot_ui::draw_about(self.canvas(), self.sticker_face, out);
        if let Some(back) = self.buttons_faces.as_ref().map(|f| [f.legend[0]]) {
            // The About back is always the DMG grey, so always the dark Back (Roy).
            let ink = slot_ui::theme::ink(true);
            for (tex, w, x) in
                slot_ui::centred_hints(self.canvas(), &back, slot_ui::LEGEND_GAP)
            {
                out.push(Draw::Tint {
                    x,
                    y: slot_ui::MENU_LEGEND_Y,
                    w: w as f32,
                    h: slot_ui::HINT_H as f32,
                    tex,
                    colour: ink.text,
                });
            }
        }
    }

    pub(super) fn draw_background(&self, out: &mut Vec<Draw>) {
        let face = self.ground_face();
        out.push(Draw::Rect {
            x: 0.0,
            y: 0.0,
            w: self.canvas().w,
            h: OUT_H as f32,
            colour: [0.0, 0.0, 0.0, 1.0],
        });
        draw_ground(self.canvas(), face, out);
        let alpha = tint_alpha(self.state.wallpaper_tint);
        if alpha > 0.0 && self.own_wallpaper_shown() {
            out.push(Draw::Rect {
                x: 0.0,
                y: 0.0,
                w: self.canvas().w,
                h: OUT_H as f32,
                colour: [0.0, 0.0, 0.0, alpha],
            });
        }
    }

    /// How much of the wallpaper shows behind a clear slot, out of focus: all of it on the shelf,
    /// none over a ground of its own. The built-in wallpapers are plain already.
    pub(super) fn set_slot_frost(&self, shown: f32) {
        slot_ui::set_slot_frost(
            self.wallpaper_frost
                .filter(|_| shown > 0.0)
                .filter(|_| self.own_wallpaper_shown() && self.gb_case_clear() && !self.sgb_band())
                .filter(|_| matches!(self.slot_platform(), Platform::Gb | Platform::Gbc | Platform::Gba))
                .map(|tex| (tex, tint_alpha(self.state.wallpaper_tint), shown)),
        );
    }

    pub(super) fn own_wallpaper_shown(&self) -> bool {
        match self.state.wallpaper {
            WallpaperPick::File(_) => self.wallpaper.is_some(),
            WallpaperPick::Random => self.random_drawn() && self.wallpaper.is_some(),
            _ => false,
        }
    }

    pub fn hidden_rows(&self) -> Vec<QuickRow> {
        let own = matches!(
            self.state.wallpaper,
            WallpaperPick::File(_) | WallpaperPick::Random
        );
        let mut hidden = Vec::new();
        if !own {
            hidden.push(QuickRow::WallpaperTint);
        }
        if cfg!(not(feature = "retroachievements")) {
            hidden.push(QuickRow::RaToggle);
        }
        if !self.framed_panel() {
            hidden.push(QuickRow::GbaBezel);
        } else {
            // A 3:2 panel draws the GBA and the Game Boys as they are, always.
            hidden.extend([QuickRow::GbaShape, QuickRow::GbSize, QuickRow::GbcSize]);
        }
        // With Wi-Fi on the joined network's row is always there, saying how it is going; the
        // networks nearby show as many rows as were heard.
        if self.state.home_wifi_enabled {
            hidden.extend_from_slice(&QuickRow::NEARBY[self.nearby.len().min(8)..]);
            hidden.extend_from_slice(&QuickRow::MINE[self.mine.len().min(4)..]);
            if self.mine.is_empty() {
                hidden.push(QuickRow::MineHeading);
            }
        } else {
            hidden.extend_from_slice(&QuickRow::MINE);
            hidden.extend_from_slice(&[
                QuickRow::MineHeading,
                QuickRow::ConnectedTo,
                QuickRow::NearbyHeading,
                QuickRow::OtherNetwork,
            ]);
            hidden.extend_from_slice(&QuickRow::NEARBY);
        }
        // Bluetooth on: the headphones paired, then those nearby, as many rows as there are.
        if self.state.bluetooth_enabled {
            let (mine, other) = self.bt_split();
            hidden.extend_from_slice(&QuickRow::BT_MINE[mine.len()..]);
            hidden.extend_from_slice(&QuickRow::BT_OTHER[other.len()..]);
            if mine.is_empty() {
                hidden.push(QuickRow::BtMineHeading);
            }
        } else {
            hidden.extend_from_slice(&QuickRow::BLUETOOTH[1..]);
        }
        hidden
    }

    /// The paired devices (at most four) and the others nearby (at most six), in list order.
    pub(super) fn bt_split(&self) -> (Vec<&BtDevice>, Vec<&BtDevice>) {
        let mut mine: Vec<&BtDevice> = self.bt_devices.iter().filter(|d| d.paired).collect();
        let mut other: Vec<&BtDevice> = self.bt_devices.iter().filter(|d| !d.paired).collect();
        mine.truncate(QuickRow::BT_MINE.len());
        other.truncate(QuickRow::BT_OTHER.len());
        (mine, other)
    }

    pub(super) fn bt_device(&self, row: QuickRow) -> Option<BtDevice> {
        let (mine, other) = self.bt_split();
        match (row.bt_mine(), row.bt_other()) {
            (Some(k), _) => mine.get(k).map(|d| (*d).clone()),
            (_, Some(k)) => other.get(k).map(|d| (*d).clone()),
            _ => None,
        }
    }

    /// A on a device: one nearby pairs and connects, a paired one connects or disconnects.
    pub(super) fn choose_bt(&mut self, row: QuickRow) {
        let Some(d) = self.bt_device(row) else { return };
        if self.bt_busy.is_some() {
            return;
        }
        let verb = match (d.paired, d.connected) {
            (false, _) => "pair",
            (true, true) => "disconnect",
            (true, false) => "connect",
        };
        self.bt_busy = Some(d.mac.clone());
        self.radio.bt(BtJob::Act(verb, d.mac));
    }

    /// X on a paired device: forgotten, pairing again needs its pairing mode.
    /// X on a saved network: off the card; the cursor moves to the row above.
    pub(super) fn forget_mine(&mut self, row: QuickRow) {
        let Some(ssid) = row.mine_slot().and_then(|k| self.mine.get(k)).cloned() else {
            return;
        };
        self.drop_network(&ssid);
        self.hud.toast(Toast::WifiForgotten, self.now());
        self.refresh_mine();
        let k = row.mine_slot().unwrap_or(0).min(self.mine.len().saturating_sub(1));
        self.phase = Phase::QuickMenu {
            row: if self.mine.is_empty() { QuickRow::ConnectedTo } else { QuickRow::MINE[k] },
        };
    }

    /// The saved networks under My Networks, read from the card.
    pub(super) fn refresh_mine(&mut self) {
        let away = [self.home_network(), self.joining.as_ref().map(|j| j.ssid().to_owned())];
        self.mine = self
            .root
            .as_deref()
            .map(slot_store::wifi::read)
            .unwrap_or_default()
            .into_iter()
            .map(|n| n.ssid)
            .filter(|n| !away.iter().flatten().any(|a| a == n))
            .take(QuickRow::MINE.len())
            .collect();
        self.nearby.retain(|s| !self.mine.contains(&s.ssid));
    }

    pub(super) fn forget_bt(&mut self, row: QuickRow) {
        let Some(d) = self.bt_device(row) else { return };
        if self.bt_busy.is_some() {
            return;
        }
        self.bt_busy = Some(d.mac.clone());
        self.radio.bt(BtJob::Act("forget", d.mac));
    }

    /// While the Bluetooth page is open: the list every second, a new search every 15 s,
    /// and how a pair or connect is going.
    pub(super) fn follow_bt(&mut self, now: Millis) {
        while let Some(answer) = self.radio.bt_answer() {
            match answer {
                BtAnswer::Listed(Some(devices)) => {
                    // The cursor stays on the device it was on, as far as it can.
                    let was = match self.phase {
                        Phase::QuickMenu { row } => self.bt_device(row).map(|d| d.mac),
                        _ => None,
                    };
                    self.bt_devices = devices;
                    if let Some(mac) = was {
                        let (mine, other) = self.bt_split();
                        let row = mine
                            .iter()
                            .position(|d| d.mac == mac)
                            .map(|k| QuickRow::BT_MINE[k])
                            .or_else(|| other.iter().position(|d| d.mac == mac).map(|k| QuickRow::BT_OTHER[k]));
                        if let Some(row) = row {
                            self.phase = Phase::QuickMenu { row };
                        }
                    }
                }
                BtAnswer::Listed(None) => {}
                BtAnswer::Job(j) if j == "FAILED" => {
                    if self.bt_busy.take().is_some() {
                        self.hud.toast(Toast::BtFailed, now);
                    }
                }
                BtAnswer::Job(j) if j == "DONE" || j == "NONE" => {
                    self.bt_busy = None;
                    self.bt_list_at = 0;
                }
                BtAnswer::Job(_) => {}
                BtAnswer::PowerFailed(_) => {
                    // The switch stays on, as on a phone: the service keeps trying.
                    self.hud.toast(Toast::BtNotReady, now);
                }
            }
        }
        let open = matches!(self.phase, Phase::QuickMenu { row } if row.page() == QuickRow::BLUETOOTH);
        if !open || !self.state.bluetooth_enabled {
            self.bt_scan_at = 0;
            return;
        }
        if now >= self.bt_list_at {
            self.bt_list_at = now + 1000;
            if self.bt_busy.is_some() {
                // While connecting: only how it goes, no search and no list in its way.
                self.radio.bt(BtJob::Status);
                return;
            }
            self.radio.bt(BtJob::List);
        }
        if self.bt_busy.is_none() && now >= self.bt_scan_at {
            self.bt_scan_at = now + 15_000;
            self.radio.bt(BtJob::Scan);
        }
    }

    pub(super) fn random_drawn(&self) -> bool {
        matches!(self.random_wallpaper, Some(Some(_)))
    }

    pub fn set_about_sheet(&mut self, faces: Vec<(TexId, u32, u32)>) {
        self.about_sheet = faces;
    }

    pub fn set_about_book(&mut self, faces: Vec<(TexId, u32, u32)>) {
        self.about_book = faces;
    }

    pub fn set_sticker_face(&mut self, face: TexId) {
        self.sticker_face = Some(face);
    }

    pub fn set_clock_faces(&mut self, line: TexId, hint: TexId) {
        self.clock_faces = Some((line, hint));
    }

    /// The spotlight's beam, and its light on a cart's top per mould in `Mould::ALL` order.
    pub fn set_spot_faces(
        &mut self,
        beam: TexId,
        pool: [TexId; 3],
        rays: [TexId; 3],
        room: TexId,
        under: (TexId, TexId),
        edges: [TexId; Mould::ALL.len()],
    ) {
        for (_, shelf) in &mut self.shelves {
            shelf.set_spot_faces(beam, pool, rays, room, under, edges);
        }
    }

    /// Per mould, in `Mould::ALL` order.
    pub fn set_mark_faces(
        &mut self,
        halo: [TexId; Mould::ALL.len()],
        rims: [TexId; Mould::ALL.len()],
        star: (TexId, u32, u32),
        puff_dot: TexId,
        sparkle: TexId,
    ) {
        for (_, shelf) in &mut self.shelves {
            for (mould, face) in Mould::ALL.into_iter().zip(halo) {
                shelf.set_glow(mould, face);
            }
            for (mould, face) in Mould::ALL.into_iter().zip(rims) {
                shelf.set_rim(mould, face);
            }
            shelf.set_sparkle(sparkle);
            shelf.set_star(star.0, star.1, star.2);
            shelf.set_puff_dot(puff_dot);
        }
    }

    pub(super) fn mark_stars(&mut self) {
        let light_ground = self.light_ground();
        let own_ground = self.own_wallpaper_shown();
        slot_ui::set_light_ground(light_ground);
        let state = &self.state;
        for (rack, shelf) in &mut self.shelves {
            shelf.set_mark(state.favorite_mark);
            // Every cart on the Favorites shelf is a favourite and carries its own mark (Roy).
            let on_favorites = *rack == Rack::Favorites;
            shelf.mark_starred(|c| on_favorites || state.is_favorite(c.platform, &c.stem));
            shelf.set_spotlight(*rack == Rack::Deck);
            shelf.set_light_ground(light_ground);
            shelf.set_own_ground(own_ground);
        }
    }

    /// Per mould, in `Mould::ALL` order.
    pub fn set_drop_shadows(&mut self, faces: [TexId; Mould::ALL.len()]) {
        for (_, shelf) in &mut self.shelves {
            for (mould, face) in Mould::ALL.into_iter().zip(faces) {
                shelf.set_drop(mould, face);
            }
        }
    }

    /// Per mould, in `Mould::ALL` order.
    pub fn set_cart_shadows(&mut self, faces: [TexId; Mould::ALL.len()]) {
        for (_, shelf) in &mut self.shelves {
            for (mould, face) in Mould::ALL.into_iter().zip(faces) {
                shelf.set_shadow(mould, face);
            }
        }
    }

    /// The board behind a clear cart, per mould, in `Mould::ALL` order.
    pub fn set_cart_backings(&mut self, faces: [TexId; Mould::ALL.len()]) {
        for (_, shelf) in &mut self.shelves {
            for (mould, face) in Mould::ALL.into_iter().zip(faces) {
                shelf.set_backing(mould, face);
            }
        }
    }

    pub fn set_ground(&mut self, face: TexId) {
        self.ground = Some(face);
    }

    pub fn set_ground_light(&mut self, face: TexId) {
        self.ground_light = Some(face);
    }

    pub fn set_wallpaper_frost(&mut self, face: TexId) {
        self.wallpaper_frost = Some(face);
    }

    pub fn set_wallpaper(&mut self, face: TexId) {
        self.wallpaper = Some(face);
        // The shelves learn it is your own wallpaper now it is there (the Deck's beam).
        self.mark_stars();
    }

    /// The colours of a wallpaper face (`rgba`, OUT_W x OUT_H), so shadows over it take them.
    pub fn set_shadow_ground(&mut self, face: TexId, rgba: &[u8]) {
        let ground = std::rc::Rc::new(slot_ui::ShadowGround::new(rgba, OUT_W, OUT_H));
        self.shadow_grounds.retain(|(f, _)| *f != face);
        self.shadow_grounds.push((face, ground));
    }

    pub fn set_wifi_face(&mut self, face: TexId, hud: TexId) {
        self.hud_wifi = Some(hud);
        self.wifi = Some(face);
    }

    pub fn set_bt_face(&mut self, face: TexId, hud: TexId) {
        self.hud_bt = Some(hud);
        self.bt_face = Some(face);
    }

    /// The menu's Home Wi-Fi setting, whether or not a network is up yet.
    pub fn home_wifi_on(&self) -> bool {
        self.state.home_wifi_enabled
    }

    pub fn home_connected(&self) -> bool {
        self.radio.home_connected()
    }

    pub fn set_bolt_face(&mut self, bolt: TexId) {
        self.bolt = Some(bolt);
    }

    /// The Wi-Fi mark, only while home Wi-Fi is on and connected.
    /// Wi-Fi off: no fan. On and joined: solid; on but not joined: see-through (Roy, ui11).
    pub(super) fn wifi_shown(&self, face: Option<TexId>) -> slot_ui::Marks {
        let wifi = face
            .filter(|_| self.state.home_wifi_enabled)
            .map(|face| (face, if self.radio.home_connected() { 1.0 } else { 0.35 }));
        // The Bluetooth mark in the same ink as the Wi-Fi mark beside it.
        let bt_face = if face == self.hud_wifi { self.hud_bt } else { self.bt_face };
        let bt = bt_face
            .filter(|_| self.state.bluetooth_enabled)
            .map(|face| (face, if self.bt_connected { 1.0 } else { 0.35 }));
        slot_ui::Marks { wifi, bt }
    }

    pub fn set_hud_bolt_face(&mut self, bolt: TexId) {
        self.hud_bolt = Some(bolt);
    }

    pub fn set_power_faces(&mut self, faces: [(TexId, TexId, (TexId, TexId, TexId)); 2]) {
        self.power_faces = Some(faces);
    }

    /// The original Game Boy's power switch, on the Game Boy slot only (not the Color's, not
    /// the Super Game Boy's): off on the shelf, slid on once the pak is in, which locks it, and
    /// off again before it comes out (Roy).
    pub(super) fn power_switch(&self) -> Option<slot_ui::PowerSwitch> {
        let faces = self.power_faces?;
        if self.slot_platform() != Platform::Gb || self.sgb_band() || self.sgb {
            return None;
        }
        let light = self.slot_light();
        let clear = self.gb_case_clear();
        // In Originals the switch is dark grey on every case; on the clear one knob, tab and
        // slider are one dark grey part (Roy).
        let (knob, tab, behind) = faces[usize::from(light && !self.originals())];
        Some(slot_ui::PowerSwitch {
            knob,
            tab,
            behind,
            on: self.power_on(),
            light: light || clear,
            clear,
            lock: !self.originals() || slot_ui::GB_SLOT_CASES[self.gb_slot_case()].lock,
        })
    }

    /// The empty slot of the shelf with its switch, off, its tab in the wall.
    pub(super) fn draw_idle_slot(&self, out: &mut Vec<Draw>) {
        let case = self.ps_case();
        if let (true, Some(atlas)) = (case != 0, self.ps_atlas[case]) {
            slot_ui::draw_ps_rest(self.canvas(), atlas[0], out);
            return;
        }
        slot_ui::draw_empty_slot_power(self.canvas(), self.slot_faces(), self.power_switch(), out);
    }

    pub(super) fn power_on(&self) -> f32 {
        match &self.phase {
            Phase::Shelf => 0.0,
            Phase::Inserting { t, resumed, .. } => match resumed {
                true => 1.0,
                false => {
                    ease(((t - SEATED_AT - POWER_LOCK_AFTER_S) / POWER_LOCK_S).clamp(0.0, 1.0))
                }
            },
            // Off first, the tab out of the notch, then the pak comes out.
            Phase::Ejecting { t, .. } => {
                1.0 - ease(((t + POWER_UNLOCK_BEFORE_S) / POWER_LOCK_S).clamp(0.0, 1.0))
            }
            _ => 1.0,
        }
    }

    pub fn set_slot_colours(&mut self, colours: Vec<[f32; 4]>) {
        self.slot_colours = colours;
    }

    /// The colour of the slot on the shelf: a studio case's own colour code, else the panel of
    /// the slot showing. The link screen's port wears it (Roy 2026-11-12).
    pub fn slot_colour(&self) -> [f32; 4] {
        let rgb = |c: [u8; 3]| [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0, 1.0];
        if self.originals()
            && matches!(self.slot_platform(), Platform::Gb | Platform::Gbc | Platform::Gba)
        {
            let case = self.gb_slot_case();
            if (1..slot_ui::GB_SLOT_CASES.len()).contains(&case) {
                return rgb(slot_ui::GB_SLOT_CASES[case].swatch);
            }
        }
        self.slot_colours
            .get(self.slot_index())
            .copied()
            .unwrap_or([0.16, 0.16, 0.17, 1.0])
    }

    pub fn set_sgb_zoom_faces(&mut self, faces: [TexId; 4]) {
        self.sgb_zoom_faces = Some(faces);
    }

    pub fn set_slot_sets(&mut self, sets: Vec<(TexId, TexId)>, nes_lids: [TexId; 5], ps_atlas: [TexId; 2]) {
        self.slot_sets = Some(sets);
        self.ps_atlas[0] = Some(ps_atlas);
        self.nes_lids = Some(nes_lids);
    }

    /// The PlayStation case whose band the shelf shows: its gold on the Favorites shelf, else with
    /// Originals the one kept (or the studio's), else the Original grey.
    pub(super) fn ps_case(&self) -> usize {
        if self.slot_platform() != Platform::Psx {
            return 0;
        }
        if self.fav_gold().is_some() {
            return slot_ui::PS_GOLD;
        }
        // Dark and Light follow the other consoles' bands: Net Yaroze black, and the light plastic
        if self.originals() {
            self.tv_slot_case()
        } else if self.light() {
            slot_ui::PS_LIGHT
        } else {
            slot_ui::PS_DARK
        }
    }

    /// The PlayStation case the frontend has to upload before it can be drawn.
    pub fn ps_case_wanted(&self) -> Option<usize> {
        let case = self.ps_case();
        (case > 0 && self.ps_atlas[case].is_none()).then_some(case)
    }

    pub fn set_ps_atlas(&mut self, case: usize, atlas: [TexId; 2]) {
        self.ps_atlas[case] = Some(atlas);
    }

    pub fn set_shelf_platform_face(&mut self, face: TexId, w: u32) {
        self.shelf_platform = slot_ui::Printed::new(face, w);
    }

    pub fn clear_shelf_platform(&mut self) {
        self.shelf_platform = slot_ui::Printed::default();
    }

    pub fn slot_text(&self) -> Option<String> {
        match self.slot_letter {
            Some(letter) => Some(letter.to_string()),
            None => self.shelf_platform_name().map(str::to_string),
        }
    }

    pub fn title_text(&self) -> Option<String> {
        // On Sonic & Knuckles' shelf the title always shows: it names the empty place (Roy).
        if !self.state.show_titles && !self.sk_band() {
            return None;
        }
        let shelf = self.shelf();
        shelf.carts.get(shelf.index).map(slot_ui::label_text)
    }

    pub fn set_shelf_title_face(&mut self, face: TexId, w: u32) {
        self.shelf_title = slot_ui::Printed::new(face, w);
    }

    pub fn clear_shelf_title(&mut self) {
        self.shelf_title = slot_ui::Printed::default();
    }

    pub(super) fn title_alpha(&self) -> f32 {
        // There it fades in softly once a cart is picked, and stays.
        if self.sk_band() {
            let t = self.title_picked.map_or(0, |(_, _, at)| self.now().saturating_sub(at));
            return ease((t as f32 / SK_TITLE_IN_MS).min(1.0));
        }
        if !self.state.show_titles || (self.name_pending && self.slot_text().is_some()) {
            return 0.0;
        }
        let named = self.shelf_named.map(|at| self.now().saturating_sub(at));
        if named.is_some_and(|t| t < SLOT_NAME_IN_MS + SLOT_NAME_HOLD_MS) {
            return 0.0;
        }
        let shown = 1.0 - self.slot_name_alpha() / SLOT_NAME_ALPHA;
        if !self.state.fade_titles {
            return shown;
        }
        shown * self.title_fade_t().map_or(0.0, |t| ease(name_level(t)))
    }

    pub fn shelf_platform_name(&self) -> Option<&'static str> {
        // In the Super Game Boy the shelf is its, whichever Game Boy shelf it shows (Roy).
        if self.sgb_band() {
            return Some(match self.sgb_two() {
                true => "Super Game Boy 2",
                false => "Super Game Boy",
            });
        }
        self.next_shelf(1)?;
        Some(match self.shelves[self.shelf_at].0 {
            Rack::Of(Platform::Nes) => "Nintendo Entertainment System",
            rack => rack.name(),
        })
    }

    pub fn set_battery_percent_face(&mut self, face: TexId, w: u32) {
        self.battery_percent = slot_ui::Printed::new(face, w);
    }

    pub fn set_shelf_clock_face(&mut self, face: TexId, w: u32) {
        self.shelf_clock = slot_ui::Printed::new(face, w);
    }

    pub fn phase(&self) -> &Phase {
        &self.phase
    }

    pub fn carts(&self) -> impl Iterator<Item = &Cart> {
        self.shelves
            .iter()
            .filter(|(r, _)| r.platform().is_some())
            .flat_map(|(_, shelf)| shelf.carts.iter())
    }

    pub fn seated_cart(&self) -> Option<&Cart> {
        let stem = match &self.phase {
            Phase::Inserting { cart, .. }
            | Phase::Playing { cart }
            | Phase::Ejecting { cart, .. }
            | Phase::Polaroids { cart } => cart,
            Phase::Doze { cart: Some(cart) } => cart,
            _ => return None,
        };
        self.shelf().carts.iter().find(|c| c.stem == *stem)
    }

    /// One game on the card: it plays at once and stays in. The Super Game Boy that stands
    /// beside a lone Game Boy game is no game of its own, so it does not count.
    pub fn single_cart(&self) -> bool {
        self.carts().filter(|c| !c.is_sgb()).count() == 1
    }

    pub fn set_faces(&mut self, faces: Vec<TexId>) {
        let mut faces = faces.into_iter();
        for (_, shelf) in &mut self.shelves {
            let n = shelf.carts.len();
            shelf.set_faces(faces.by_ref().take(n).collect());
        }
    }

    /// Attach a label fetched in the background to every shelf's copy of its cart, and let
    /// those faces go so they are drawn again with it. The shelf, selection and phase stay put.
    /// A cart that already has a label, its own or an earlier download, keeps it.
    pub fn attach_label(&mut self, rom: &Path, label: std::path::PathBuf) -> Vec<TexId> {
        let mut faces = Vec::new();
        for (_, shelf) in &mut self.shelves {
            for index in 0..shelf.carts.len() {
                if shelf.carts[index].rom != rom || shelf.carts[index].label.is_some() {
                    continue;
                }
                shelf.carts[index].label = Some(label.clone());
                faces.extend(shelf.take_face(index));
                self.orphaned.extend(shelf.take_interior(index));
                self.orphaned.extend(shelf.take_rest(index));
            }
        }
        self.orphaned.extend(faces.iter().copied());
        faces
    }

    pub fn face_wants(&self) -> Vec<FaceWant> {
        let here = self.shelf();
        let screen = here.on_screen();
        let mut wants: Vec<(usize, usize)> = screen.iter().map(|i| (self.shelf_at, *i)).collect();
        for at in self.neighbour_shelves() {
            wants.extend(self.shelves[at].1.on_screen().into_iter().map(|i| (at, i)));
        }
        wants.extend(
            here.around(FACE_AHEAD)
                .into_iter()
                .filter(|i| !screen.contains(i))
                .map(|i| (self.shelf_at, i)),
        );
        wants
            .into_iter()
            .filter(|(at, i)| self.shelves[*at].1.face(*i).is_none())
            .map(|(shelf, index)| FaceWant {
                shelf,
                index,
                on_screen: shelf == self.shelf_at && screen.contains(&index),
            })
            .collect()
    }

    pub fn face_cart(&self, shelf: usize, index: usize) -> Option<&Cart> {
        self.shelves.get(shelf)?.1.carts.get(index)
    }

    pub fn set_cart_face(&mut self, shelf: usize, index: usize, tex: TexId) -> Option<TexId> {
        self.shelves.get_mut(shelf)?.1.set_face(index, tex)
    }

    /// Carts on the Recents shelf whose last-moment photo is still to find.
    pub fn recents_photo_wants(&mut self) -> Vec<(usize, Platform, String)> {
        let shelf = &mut self.shelves[RECENTS_AT].1;
        shelf.recents_look = true;
        shelf
            .photo_wants()
            .into_iter()
            .filter_map(|i| shelf.carts.get(i).map(|c| (i, c.platform, c.stem.clone())))
            .collect()
    }

    pub fn set_recents_photo(&mut self, i: usize, photo: Option<(TexId, f32)>) {
        self.shelves[RECENTS_AT].1.set_photo(i, photo);
    }

    pub fn set_cart_interior(&mut self, shelf: usize, index: usize, tex: TexId) -> Option<TexId> {
        self.shelves.get_mut(shelf)?.1.set_interior(index, tex)
    }

    pub fn set_cart_rest(&mut self, shelf: usize, index: usize, tex: TexId) -> Option<TexId> {
        self.shelves.get_mut(shelf)?.1.set_rest(index, tex)
    }

    pub fn shed_faces(&mut self) -> Vec<TexId> {
        let neighbours = self.neighbour_shelves();
        let mut shed = std::mem::take(&mut self.orphaned);
        for (at, (_, shelf)) in self.shelves.iter_mut().enumerate() {
            let keep = if at == self.shelf_at {
                shelf.around(FACE_KEEP)
            } else if neighbours.contains(&at) {
                shelf.on_screen()
            } else {
                Vec::new()
            };
            for i in 0..shelf.carts.len() {
                if !keep.contains(&i) {
                    shed.extend(shelf.take_face(i));
                    shed.extend(shelf.take_interior(i));
                    shed.extend(shelf.take_rest(i));
                }
            }
        }
        shed
    }

    pub(super) fn neighbour_shelves(&self) -> Vec<usize> {
        let mut out = Vec::new();
        for by in [1, -1] {
            if let Some(at) = self.next_shelf(by) {
                if !out.contains(&at) {
                    out.push(at);
                }
            }
        }
        // The Super Game Boy's camera shows another shelf than the one chosen: the SNES one
        // (the SGB itself) while it is in, the Game Boy one it leaves while it comes out.
        // Their faces stay, or the SGB went missing in the zoom and the Game Boy carts turned
        // to bare silhouettes on their way up (Roy).
        let sgb_shelf = self.sgb.then(|| {
            self.shelves
                .iter()
                .position(|(r, _)| *r == Rack::Of(Platform::Snes))
        });
        let leaving = self.sgb_unzoom().map(|(_, shelf)| shelf);
        // The same for Sonic & Knuckles: the Genesis shelf (S&K itself) while it is in, the
        // Sonic shelf it leaves while it comes out (Roy: S&K went missing in the zoom).
        let sk_shelf = self.sk.then(|| {
            self.shelves
                .iter()
                .position(|(r, _)| *r == Rack::Of(Platform::Md))
        });
        let sk_leaving = self.sk_unzoom().map(|(_, shelf)| shelf);
        for at in [sgb_shelf.flatten(), leaving, sk_shelf.flatten(), sk_leaving].into_iter().flatten() {
            if at != self.shelf_at && !out.contains(&at) {
                out.push(at);
            }
        }
        out
    }

    pub fn set_snapshot(&mut self, snapshot: Box<dyn Snapshot>) {
        self.snapshot = Some(snapshot);
    }

    pub fn set_core(&mut self, core: Core) {
        self.core = core;
    }

    pub fn set_platform(&mut self, platform: Platform) {
        self.platform = platform;
    }

    pub fn set_named_core(&mut self, named: bool) {
        self.named_core = named;
    }

    /// Full screen, as tall as the screen, or the game's own size: one setting for the Game Boy and the Game Boy
    /// Color, kept between games. A game in the Super Game Boy is on the SNES's screen, which
    /// has its border round it: never cut to the Game Boy's picture (Roy: a full-screen game
    /// came out wrong in the SGB).
    pub(super) fn video_mode(&self) -> VideoMode {
        match self.screen_platform() {
            Platform::Gb => self.picture_mode(false),
            Platform::Gbc => self.picture_mode(true),
            _ => VideoMode::Actual,
        }
    }

    /// The Game Boy's or the Game Boy Color's picture size, each kept on its own.
    pub(super) fn picture_mode(&self, gbc: bool) -> VideoMode {
        let (full, tall) = match gbc {
            true => (self.state.gbc_fullscreen, self.state.gbc_fill_height),
            false => (self.state.gb_fullscreen, self.state.gb_fill_height),
        };
        match (full, tall) {
            (true, _) => VideoMode::Stretch,
            (_, true) => VideoMode::FillHeight,
            _ => VideoMode::Actual,
        }
    }

    /// How the NES or SNES picture is drawn: the TV's 4:3, the console's own 8:7, or (on a
    /// 3:2 panel) across the whole screen.
    pub(super) fn tv_size(&self, snes: bool) -> TvSize {
        let (full, narrow) = match snes {
            true => {
                let t = self.snes_screen_now();
                (t.tv_full, t.tv_8x7)
            }
            false => (self.state.tv_full_nes, self.state.tv_8x7_nes),
        };
        match (full && slot_gfx::framed(self.panel), narrow) {
            (true, _) => TvSize::Full,
            (_, true) => TvSize::Native,
            _ => TvSize::Tv,
        }
    }

    /// The playing NES or SNES picture is narrowed to 8:7.
    pub fn tv_native(&self) -> bool {
        match self.playing_platform() {
            Platform::Nes => self.tv_size(false) == TvSize::Native,
            Platform::Snes | Platform::Md => self.tv_size(true) == TvSize::Native,
            _ => false,
        }
    }

    pub fn fills_height(&self) -> bool {
        self.video_mode() == VideoMode::FillHeight
    }

    pub fn source_rect(&self) -> [f32; 4] {
        video_mode::source_rect(self.screen_platform(), self.video_mode())
    }

    pub(super) fn slot_owns_the_shoulders(&self) -> bool {
        matches!(self.phase, Phase::Playing { .. })
            && matches!(self.screen_platform(), Platform::Gb | Platform::Gbc)
    }

    pub fn taken_buttons(&self) -> &'static [Btn] {
        if self.slot_owns_the_shoulders() {
            &[Btn::L1, Btn::R1]
        } else {
            &[]
        }
    }

    pub fn takes_from_the_game(&self, action: Action) -> bool {
        match action {
            Action::GbaDown(btn) | Action::GbaUp(btn) => self.taken_buttons().contains(&btn),
            _ => false,
        }
    }

    /// L1 / R1 resize the Game Boy picture, also over the in-game menu pages and Save States
    /// (they have no tabs there). Returns whether the button was taken.
    pub(super) fn picture_shoulder(&mut self, action: Action) -> bool {
        if !matches!(self.screen_platform(), Platform::Gb | Platform::Gbc) {
            return false;
        }
        match action {
            Action::GbaDown(Btn::L1) => self.set_picture(self.video_mode().bigger()),
            Action::GbaDown(Btn::R1) => self.set_picture(self.video_mode().smaller()),
            _ => return false,
        }
        true
    }

    pub(super) fn set_picture(&mut self, mode: VideoMode) {
        let full = mode == VideoMode::Stretch;
        let tall = mode == VideoMode::FillHeight;
        let gbc = self.screen_platform() == Platform::Gbc;
        let (now_full, now_tall) = match gbc {
            true => (&mut self.state.gbc_fullscreen, &mut self.state.gbc_fill_height),
            false => (&mut self.state.gb_fullscreen, &mut self.state.gb_fill_height),
        };
        if (*now_full, *now_tall) == (full, tall) {
            return;
        }
        *now_full = full;
        *now_tall = tall;
        self.persist_soon();
    }

    pub fn set_link_loaded(&mut self, serial: &'static str) {
        self.link_loaded = Some(serial);
    }

    pub fn link_mode(&self, stem: &str) -> (LinkKind, &'static str) {
        let Some((cart, auto)) = self.auto_link(stem) else {
            return (LinkKind::Cable, "auto");
        };
        let chosen = self.link_choices.get(stem).copied().unwrap_or(auto);
        (chosen, serial_option(chosen, auto, &cart.code, &cart.title))
    }

    pub fn link_active(&self) -> bool {
        self.link.is_some()
    }

    pub fn begin_link(&mut self, client_id: u16) {
        self.link = Some(LinkSession {
            client_id,
            lost_at: None,
        });
        self.sync_link_badge();
    }

    pub fn link_client_id(&self) -> Option<u16> {
        self.link.as_ref().map(|s| s.client_id)
    }

    pub fn may_rewind(&self) -> bool {
        self.state.rewind && !self.link_active()
    }

    pub fn turbo(&self) -> bool {
        self.state.turbo
    }

    pub fn records_rewind(&self) -> bool {
        self.state.rewind
    }

    pub fn picture_rect(&self) -> [f32; 4] {
        let (w, h) = self.screen_platform().picture();
        let (sw, sh) = self.screen_platform().canvas();
        let (sw, sh) = (sw as f32, sh as f32);
        let (x, y) = ((sw - w as f32) / 2.0, (sh - h as f32) / 2.0);
        [x / sw, y / sh, (x + w as f32) / sw, (y + h as f32) / sh]
    }

    /// The console whose screen the game is on: the SNES's for a Game Boy game played through
    /// the Super Game Boy, else the game's own.
    pub fn platform(&self) -> Platform {
        self.screen_platform()
    }

    pub(super) fn screen_platform(&self) -> Platform {
        if let Phase::GameSettings { console } = self.phase {
            console
        } else if self.sgb_playing() {
            Platform::Snes
        } else {
            self.platform
        }
    }

    /// Whether a Game Boy game sits in the Super Game Boy.
    pub fn sgb_playing(&self) -> bool {
        self.sgb
            && self.seated_cart().is_some_and(|c| {
                c.platform == Platform::Gb
            })
    }

    /// How far the camera has closed in on the Super Game Boy, 0 to 1; None once it has.
    pub(super) fn sgb_zoom(&self) -> Option<f32> {
        let at = self.sgb_zoom_at?;
        let ms = if self.sgb_two() { SGB_ZOOM_MS_FADED } else { SGB_ZOOM_MS };
        let u = self.now().saturating_sub(at) as f32 / ms;
        (u < 1.0).then_some(u)
    }

    /// The Super Game Boy coming out: the zoom in reverse, 1 down to 0, and the Game Boy shelf
    /// it leaves; None once the camera is back on the SNES.
    pub(super) fn sgb_unzoom(&self) -> Option<(f32, usize)> {
        let (at, shelf) = self.sgb_unzoom?;
        let s = self.now().saturating_sub(at) as f32 / self.sgb_unzoom_ms();
        (s < 1.0).then_some((s, shelf))
    }

    /// The way out takes as long for the camera every time; the SGB2's fade comes on top.
    pub(super) fn sgb_unzoom_ms(&self) -> f32 {
        match self.sgb_two() {
            true => SGB_UNZOOM_MS / (1.0 - SGB_UNZOOM_FADE),
            false => SGB_UNZOOM_MS,
        }
    }
}
