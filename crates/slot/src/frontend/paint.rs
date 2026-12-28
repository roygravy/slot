use super::*;

impl Frontend {
    pub fn render(&mut self, compositor: &mut Compositor, window: (u32, u32)) {
        self.session.app_mut().set_panel(window);
        self.paint_slot_case(compositor);
        self.upload_ps_case(compositor);
        self.sync_manual_cover(compositor);
        self.sync_manual(compositor);
        compositor.fit(window);
        self.compose(compositor);
        compositor.end_frame(window);
    }

    /// Paint the Game Boy slot case the shelf shows into its place, the first time it is
    /// shown (Roy 2026-11-12: 136 of them, too many to paint and keep at start).
    pub(super) fn paint_slot_case(&mut self, compositor: &mut Compositor) {
        let Some(case) = self.session.app().slot_case_wanted() else {
            return;
        };
        let Some(look) = self.look.as_mut() else {
            return;
        };
        if look.cases_painted.get(case).copied().unwrap_or(true) {
            return;
        }
        let Some(&(back, front)) = look.slot.get(SLOT_CASE_FIRST + case - 1) else {
            return;
        };
        let back_rgba = slot_ui::slot_gb_case(case - 1, false);
        compositor.update_texture(back, slot_ui::SLOT_W, slot_ui::SLOT_H, &back_rgba);
        if let Some(crop) = look.port_crops.get_mut(SLOT_CASE_FIRST + case - 1) {
            *crop = Some(slot_ui::port_from_slot(&back_rgba));
        }
        compositor.update_texture(front, slot_ui::SLOT_W, slot_ui::SLOT_H, &slot_ui::slot_gb_case(case - 1, true));
        look.cases_painted[case] = true;
    }

    /// Upload the PlayStation case the shelf shows, the first time it is shown (an atlas pair
    /// is 14 MB, so only the ones used are kept).
    pub(super) fn upload_ps_case(&mut self, compositor: &mut Compositor) {
        let Some(case) = self.session.app().ps_case_wanted() else {
            return;
        };
        let atlas = [false, true]
            .map(|lid| compositor.create_texture(slot_ui::PS_ATLAS_W, slot_ui::PS_ATLAS_H, &slot_ui::ps_atlas_case(lid, case)));
        self.session.app_mut().set_ps_atlas(case, atlas);
    }

    pub(super) fn grab_link_shot(&mut self, compositor: &mut Compositor) {
        let open = self.session.app().game_menu_open();
        if !open {
            if self.link_shot_shown {
                self.link_shot_shown = false;
                self.session.app_mut().set_link_shot(None);
            }
            return;
        }
        if self.link_shot_shown {
            return;
        }
        let (w, h) = compositor.frame_size();
        if w == 0 || h == 0 {
            return;
        }
        let rgba = compositor.read_frame();
        if rgba.len() < (w * h * 4) as usize {
            return;
        }
        let tex = match self.link_shot {
            Some(id) if self.link_shot_size == (w, h) => {
                compositor.update_texture(id, w, h, &rgba);
                id
            }
            _ => {
                let id = compositor.create_texture_nearest(w, h, &rgba);
                self.link_shot = Some(id);
                self.link_shot_size = (w, h);
                id
            }
        };
        self.session.app_mut().set_link_shot(Some(tex));
        self.link_shot_shown = true;
        // the port: a piece of the slot on the shelf now, in its colour (Roy 2026-11-13)
        let set = self.session.app().slot_set();
        let crop = self.look.as_ref().and_then(|l| l.port_crops.get(set)).and_then(Option::as_ref);
        if let (Some(port), Some(crop)) = (self.session.app().link_port_tex(), crop) {
            compositor.update_texture(port, slot_ui::PORT_W, slot_ui::PORT_H, crop);
        }
    }

    /// Read back the game-only frame drawn for the boot screen, the frame after it was drawn.
    pub(super) fn grab_boot_picture(&mut self, compositor: &mut Compositor) {
        if std::mem::take(&mut self.capture_pending) {
            let (w, h) = compositor.frame_size();
            let rgba = compositor.read_frame();
            if w > 0 && h > 0 && rgba.len() >= (w * h * 4) as usize {
                self.session.app_mut().set_boot_picture(rgba, w, h);
            }
        }
        if self.session.app().capturing() {
            self.capture_pending = true;
        }
    }

    /// Read back the frame drawn for a screenshot, the frame after it was asked for.
    /// Hand the game's newest frame to the screen. While the Screen menu is up it is painted into
    /// a copy of the frame, at the console's own pixels, so the console's shader goes over it.
    pub(super) fn upload_game_frame(&mut self, compositor: &mut Compositor) {
        let fresh = self.session.frame();
        if let Some(frame) = &fresh {
            self.last_frame.clear();
            self.last_frame.extend_from_slice(frame);
        }
        // Game Settings from the main menu: no game runs; its console's test card is the frame.
        let still = self.session.app().game_settings_console();
        // The card is redrawn when the console or the Game Boy palette changes.
        let key = still.map(|c| {
            let a = self.session.app();
            (c, if c == slot_store::Platform::Gb && a.gb_palette_live() { a.gb_palette().map(|p| p.core_name()) } else { None })
        });
        if key != self.gs_key {
            if let Some(console) = still {
                // The Game Boy's card in the chosen palette's shades (the core colours a game).
                let app = self.session.app();
                let shades = (console == slot_store::Platform::Gb && app.gb_palette_live())
                    .then(|| app.gb_palette())
                    .flatten()
                    .map(|p| match p.core_name() {
                        "GB Pocket" => [0x778D78, 0x627463, 0x4B574A, 0x313931],
                        "GB Light" => [0x2AEEE3, 0x1FBAB3, 0x178281, 0x085A5C],
                        _ => crate::core::DMG_GREEN,
                    });
                self.last_frame = crate::save_window::still(console, shades);
            } else if self.gs_key.is_some() {
                self.last_frame.clear();
                compositor.clear_game();
            }
            self.gs_key = key;
        }
        // Save States: the chosen save's picture with its window in it is the game's frame,
        // uploaded every frame as the game's own so the afterglow and ghosting settle on it.
        if let Some((thumb, index, count, confirm)) = self.session.app().save_window_of() {
            if fresh.is_some() {
                crate::latency::taken();
            }
            let app = self.session.app();
            let when = app.polaroid_title(&format_stamp(app.wall_secs()));
            let key = format!("{}|{index}|{count}|{confirm}|{when}", thumb.display());
            if self.save_shown.as_deref() != Some(key.as_str()) {
                let win = crate::save_window::SaveWindow { platform: app.platform(), index, count, when: &when, confirm };
                let composed = std::fs::read(&thumb).ok().and_then(|png| crate::save_window::compose(&png, &win));
                self.save_frame = composed.map(|(px, _, _)| px).unwrap_or_default();
                self.save_shown = Some(key);
            }
            // A picture of another size than the game's frame (a state saved by an older
            // build) is never uploaded: the texture would be read past its end.
            let fits = self.last_frame.is_empty() || self.last_frame.len() == self.save_frame.len();
            if !self.save_frame.is_empty() && fits {
                compositor.upload_game(&self.save_frame);
                // Back to the game: its own last frame again until the next one comes.
                self.menu_painted = true;
            }
            return;
        }
        self.save_shown = None;
        let menu = self.session.app().screen_menu();
        // Fade the menu in and out behind a manual; otherwise it is there or not at once.
        let now = self.session.app().now() as u64;
        let dt = self.menu_alpha_at.map_or(0.0, |t| now.saturating_sub(t) as f32 / 1000.0);
        self.menu_alpha_at = Some(now);
        let target = if menu.is_some() { 1.0 } else { 0.0 };
        if self.session.app().menu_fades() {
            let step = dt / 0.22;
            self.menu_alpha = if target > self.menu_alpha {
                (self.menu_alpha + step).min(target)
            } else {
                (self.menu_alpha - step).max(target)
            };
        } else {
            self.menu_alpha = target;
        }
        if let Some(m) = &menu {
            self.menu_last = Some(m.clone());
        }
        let menu = menu.or_else(|| self.menu_last.clone().filter(|_| self.menu_alpha > 0.0));
        let alpha = self.menu_alpha;
        match (menu, fresh) {
            (Some(menu), fresh) => {
                if fresh.is_some() {
                    crate::latency::taken();
                }
                if self.last_frame.is_empty() {
                    return;
                }
                let platform = self.session.app().platform();
                let mut shown = self.last_frame.clone();
                // A TV console's canvas is wider than its pixels: two canvas pixels to one.
                let sx = if platform.tv() && !matches!(platform, slot_store::Platform::Psx | slot_store::Platform::Md) { 2 } else { 1 };
                // The struck trophy sits in the game picture, the menu over it (Roy 6-dec, 8-dec).
                if self.session.app().cheat_icon_shown() {
                    let m = slot_ui::ConsoleMarks { look: menu.look, unlock: None, ra_off: true, note: None, fps: None, ff: 0, rewind: None };
                    slot_ui::paint_console_marks(&mut shown, platform.canvas(), platform.picture(), sx, &m);
                }
                slot_ui::paint_console_menu(&mut shown, platform.canvas(), platform.picture(), sx, &menu);
                if let Some((text, down)) = self.session.app().console_note() {
                    let m = slot_ui::ConsoleMarks { look: menu.look, unlock: None, ra_off: false, note: Some((text.as_str(), down)), fps: None, ff: 0, rewind: None };
                    slot_ui::paint_console_marks(&mut shown, platform.canvas(), platform.picture(), sx, &m);
                }
                if alpha < 1.0 {
                    for (o, base) in shown.iter_mut().zip(self.last_frame.iter()) {
                        *o = (f32::from(*base) * (1.0 - alpha) + f32::from(*o) * alpha) as u8;
                    }
                }
                compositor.upload_game(&shown);
                self.menu_painted = true;
            }
            (None, Some(frame)) => {
                match self.session.app().console_marks() {
                    Some(marks) => self.upload_with_marks(compositor, &frame, marks),
                    None => {
                        compositor.upload_game(&frame);
                        self.menu_painted = false;
                    }
                }
                crate::latency::taken();
            }
            // No new frame (paused): the marks still move, or go, on the last one.
            (None, None) if self.session.app().console_marks().is_some() && !self.last_frame.is_empty() => {
                let marks = self.session.app().console_marks().unwrap();
                let frame = self.last_frame.clone();
                self.upload_with_marks(compositor, &frame, marks);
            }
            (None, None) if self.menu_painted && !self.last_frame.is_empty() => {
                compositor.upload_game(&self.last_frame);
                self.menu_painted = false;
            }
            (None, None) => {}
        }
    }

    /// The game's frame with the console's own marks painted in at its pixels (Roy 28-nov).
    pub(super) fn upload_with_marks(&mut self, compositor: &mut Compositor, frame: &[u8], marks: (slot_ui::ConsoleLook, Option<(String, f32)>, bool, Option<(String, f32)>)) {
        let platform = self.session.app().platform();
        let sx = if platform.tv() && !matches!(platform, slot_store::Platform::Psx | slot_store::Platform::Md) { 2 } else { 1 };
        let mut shown = frame.to_vec();
        let (look, unlock, ra_off, note) = marks;
        let fps = self.session.app().show_fps().then(|| {
            let (now, frames) = (Instant::now(), self.session.frames_published());
            let (at, was, shown) = self.fps_seen.unwrap_or((now, frames, 0));
            let secs = now.duration_since(at).as_secs_f64();
            if secs >= 1.0 {
                self.fps_seen = Some((now, frames, (frames.saturating_sub(was) as f64 / secs).round() as u32));
            } else {
                self.fps_seen = Some((at, was, shown));
            }
            self.fps_seen.map_or(0, |s| s.2)
        });
        let speed = self.session.app().console_speed().unwrap_or((0, None));
        let m = slot_ui::ConsoleMarks { look, unlock: unlock.as_ref().map(|(t, d)| (t.as_str(), *d)), ra_off, note: note.as_ref().map(|(t, d)| (t.as_str(), *d)), fps, ff: speed.0, rewind: speed.1 };
        slot_ui::paint_console_marks(&mut shown, platform.canvas(), platform.picture(), sx, &m);
        compositor.upload_game(&shown);
        // Back to the bare frame once the marks are gone.
        self.menu_painted = true;
    }

    pub(super) fn grab_screenshot(&mut self, compositor: &mut Compositor) {
        if std::mem::take(&mut self.shot_pending) {
            let (w, h) = compositor.frame_size();
            let rgba = compositor.read_frame();
            if w > 0 && h > 0 && rgba.len() >= (w * h * 4) as usize {
                self.session.app_mut().save_screenshot(rgba, w, h);
            }
        }
        if self.session.app().shot_pending() {
            self.shot_pending = true;
        }
    }

    /// Booting back into a game: the picture it left as the boot screen, until it runs again.
    pub(super) fn load_resume_picture(&mut self, compositor: &mut Compositor) {
        let app = self.session.app_mut();
        if app.resume_picture_done() {
            if let Some(tex) = app.clear_resume_picture() {
                // Shrink the picture's texture away; it shows once a boot.
                compositor.update_texture(tex, 1, 1, &[0, 0, 0, 0]);
            }
            return;
        }
        if !app.picture_wanted() {
            return;
        }
        let tex = app
            .root()
            .map(|r| r.to_path_buf())
            .and_then(|root| crate::bootlogo::take_picture(&root))
            .map(|bmp| {
                let rgba: Vec<u8> = bmp
                    .rgb
                    .iter()
                    .flat_map(|p| [p[0], p[1], p[2], 255])
                    .collect();
                compositor.create_texture(bmp.width as u32, bmp.height as u32, &rgba)
            });
        app.set_resume_picture(tex);
    }

    pub fn compose(&mut self, compositor: &mut Compositor) {
        #[cfg(feature = "retroachievements")]
        {
            self.send_kept_unlocks();
            self.achievement_toast(compositor);
            self.achievement_page(compositor);
        }
        compositor.set_blue_light(self.session.app().blue_light());
        compositor.set_dim(self.session.app().dim());
        compositor.set_screen_saturation(self.session.app().screen_saturation());
        compositor.set_screen_calibration(self.session.app().screen_calibration());
        compositor.set_picture(self.session.app().picture_rect());
        let (cw, ch) = self.session.app().platform().canvas();
        compositor.set_game_canvas(cw, ch);
        let platform = self.session.app().playing_platform();
        // A Game Boy game in its own Game Boy Color colors (Color Palettes off) is drawn as
        // the GBC draws it: the GBC's panel, LCD lines and saturation.
        let colour = !self.session.app().gb_palette_live();
        let gb = platform == slot_store::Platform::Gb && !colour;
        let gbc = platform == slot_store::Platform::Gbc
            || (platform == slot_store::Platform::Gb && colour);
        // Effects off is the emulator's own picture: no dimming, saturation or panel tone.
        let bare = self.session.app().screen_bare();
        compositor.set_picture_appearance(gb, if gb && !bare { 0.03 } else { 0.0 });
        compositor.set_gb_palette(self.session.app().gb_palette().map(|p| p.core_name()));
        // The Light's backlight glows through its whole screen; the DMG's and the Pocket's
        // bare LCD round the picture is the picture's ground (Roy).
        let light = self.session.app().gb_palette().map(|p| p.core_name()) == Some("GB Light");
        compositor.set_backlight(gb && !bare && light);
        let gba = platform == slot_store::Platform::Gba;
        // The colour screens, GBC and GBA, cast lighter shadows than the Game Boy's.
        let light = &GBC_LIGHT[usize::from(self.session.app().gbc_light())];
        compositor.set_pixel_shadow(match (gba || gbc, gb) {
            (true, _) => COLOUR_PIXEL_SHADOW,
            (_, true) => GB_PIXEL_SHADOW,
            _ => slot_gfx::PIXEL_SHADOW,
        });
        compositor.set_pale_opacity(match gba || gbc {
            true => COLOUR_PALE_OPACITY,
            false => GB_PALE_OPACITY,
        });
        compositor.set_lcd_mix(GBC_LCD[0], GBC_LCD[1], gba, light.ink);
        // Effects off: black around the picture too, nothing of slot.'s screen left.
        compositor.set_black_edge(self.session.app().black_border() || bare);
        compositor.set_sharp_pixels(self.session.app().sharp_pixels());
        compositor.set_gba_shape(self.session.app().gba_shape());
        compositor.set_saturation(match (gba, gbc) {
            _ if bare => 1.0,
            (true, _) => GBA_SATURATION,
            (_, true) => light.saturation,
            _ => 1.0,
        });
        // Dot Matrix with see-through pixels on: the Game Boy's own grid, in its palette.
        let own_grid = gb
            && !bare
            && self.session.app().pixel_transparency()
            && self.session.app().screen_shader() == slot_store::Shader::Grid;
        let gb_grid = own_grid
            .then(|| self.session.app().gb_palette())
            .flatten()
            .and_then(|p| match p.core_name() {
                "DMG Green" => Some(DMG_GRID),
                "GB Pocket" => Some(POCKET_GRID),
                "GB Light" => Some(LIGHT_GRID),
                _ => None,
            });
        compositor.set_gb_grid(gb_grid);
        match gbc || gba {
            true if bare => compositor.set_panel(Some(GBC_PANEL), [1.0; 3]),
            true if gbc => compositor.set_panel(Some(light.edge), light.panel),
            true => compositor.set_panel(Some(GBC_PANEL), GBC_PANEL),
            false => compositor.set_panel(gb_grid.map(|g| g.panel), [1.0; 3]),
        }
        // The Game Boy's grid softer: a hard one shimmers as the screen moves in the hand
        // (Roy 2026-11-07: 0.35).
        compositor.set_grid_opacity(if gb {
            0.35
        } else if gbc {
            0.20
        } else {
            0.30
        });
        // A TV console's picture is a tube's, not an LCD's: no see-through pixels.
        let tv = platform.tv();
        // A TV console's screen effects go on and off together: the filter and colours in
        // its core, the scanlines and the phosphor's afterglow here.
        let tv_look = self.session.app().tv_look(platform);
        let afterglow = tv_look.is_some_and(|l| l.afterglow);
        compositor.set_afterglow(if afterglow { TV_AFTERGLOW } else { 0 });
        let lines = tv_look.map_or((false, false), |l| (l.scanlines, l.mask));
        compositor.set_tv_lines(lines.0, lines.1);
        // The NES's colours come from its core's palette; the SNES's RGB (and the Mega Drive's) takes the decoder here.
        compositor.set_tv_colors(
            matches!(platform, Console::Snes | Console::Md)
                && tv_look.is_some_and(|l| l.colors == slot_store::NesColors::Sony),
        );
        compositor.set_pixel_transparency(self.session.app().pixel_transparency() && !tv);
        compositor.set_screen_effect(match self.session.app().screen_shader() {
            _ if tv && (lines.0 || lines.1) => ScreenEffect::Crt,
            _ if tv => ScreenEffect::None,
            slot_store::Shader::Off => ScreenEffect::None,
            slot_store::Shader::Grid if gbc => ScreenEffect::GbaLcd,
            slot_store::Shader::Lcd3x => ScreenEffect::Lcd3x,
            slot_store::Shader::Grid if gb_grid.is_some() => ScreenEffect::GbGrid,
            slot_store::Shader::Grid => ScreenEffect::Grid,
            slot_store::Shader::Dot => ScreenEffect::Dot,
            slot_store::Shader::Simpletex => ScreenEffect::Simpletex,
            // The GBC's LCD is the GBA's mode, drawn on the GBC's own pixels over its panel.
            slot_store::Shader::GbaLcd | slot_store::Shader::GbcLcd => ScreenEffect::GbaLcd,
        });
        compositor.set_shake(self.session.app().screen_shake());
        compositor.set_screen_power(self.session.app().screen_power());
        compositor.set_overlay_slide(self.session.app().overlay_slide());
        compositor.set_game_source_rect(self.session.app().source_rect());
        compositor.set_game_fills_height(self.session.app().fills_height());
        compositor.set_game_tv_native(self.session.app().tv_native());
        self.grab_link_shot(compositor);
        self.grab_boot_picture(compositor);
        self.grab_screenshot(compositor);
        self.load_resume_picture(compositor);
        compositor.set_game_fills(self.session.app().game_fills());
        compositor.begin_frame(self.session.app().layout());
        self.poll_ui_faces(compositor);
        self.poll_rebuild();
        // A game ending or a new one starting wipes the last picture: no frame of the previous
        // game shows while the next one opens.
        let published = self.session.frames_published();
        let live = self.session.has_core();
        if (self.game_dirty && !live) || published < self.last_published {
            compositor.clear_game();
            self.game_dirty = false;
        }
        self.game_dirty |= live;
        self.last_published = published;
        self.upload_game_frame(compositor);
        self.sync_labels();
        if self.session.app_mut().take_cache_clear() {
            if let Some(root) = self.session.app().root().map(|r| r.to_path_buf()) {
                slot_labels::clear_manual_cache(&root);
            }
            slot_ui::set_game_cover(None);
            self.cover_now = None;
            self.manual_now = None;
            self.manual_probe = None;
            for slot in &mut self.manual_slots {
                slot.1 = None;
            }
        }
        self.sync_manual_cover(compositor);
        self.sync_manual(compositor);
        self.fetch_asked_label();
        self.fetch_versions(compositor);
        self.search_labels();
        sync_label_search(self.session.app_mut(), compositor, &mut self.search_tex);
        self.cart_faces.sync(self.session.app_mut(), compositor);
        // Sonic & Knuckles: a Sonic cart going into it starts locked on.
        let partner = self.session.app().sk_partner();
        self.session.set_lock_on(partner);
        sync_clock(self.session.app_mut(), compositor, &mut self.clocks);
        sync_about(self.session.app_mut(), compositor, &mut self.about);
        sync_cheats(self.session.app_mut(), compositor, &mut self.cheats);
        sync_shots(self.session.app_mut(), compositor, &mut self.shot_tex);
        sync_quick_clock(self.session.app_mut(), compositor, &mut self.quick_clock);
        sync_quick_network(self.session.app_mut(), compositor, &mut self.quick_network);
        sync_quick_zone(self.session.app_mut(), compositor, &mut self.quick_zone);
        sync_quick_palette(self.session.app_mut(), compositor, &mut self.quick_palette);
        sync_wallpaper(self.session.app_mut(), compositor, &mut self.wallpaper);
        sync_game_bezel(self.session.app_mut(), compositor, &mut self.game_bezel);
        compositor.set_game_bezel(self.session.app().shown_game_bezel());
        compositor.set_sp_frame(self.session.app().sp_frame());
        sync_core_picker(
            self.session.app_mut(),
            compositor,
            &self.faces,
            &mut self.core_asked,
            &mut self.core_tex,
            &mut self.core_built,
        );
        if !self.link_art_done {
            if let Some(art) = self.link_art.take() {
                let mut up = |f: &slot_ui::CartFace| Sprite {
                    tex: compositor.create_texture(f.w, f.h, &f.rgba),
                    w: f.w,
                    h: f.h,
                };
                let port_dark = up(&art.port);
                let port_light = up(&art.port_light);
                if let Some(look) = &mut self.look {
                    look.port = [Some(port_dark.tex), Some(port_light.tex)];
                    look.applied = None;
                }
                let sprites = LinkSprites {
                    port: port_dark,
                    port_shade: up(&art.port_shade),
                    plug_host: up(&art.plug_host),
                    plug_join: up(&art.plug_join),
                    plug_gb: up(&art.plug_gb),
                    plug_gb_join: up(&art.plug_gb_join),
                    adapter: up(&art.adapter),
                    arcs_right: [
                        up(&art.arcs_right[0]),
                        up(&art.arcs_right[1]),
                        up(&art.arcs_right[2]),
                    ],
                    arcs_left: [
                        up(&art.arcs_left[0]),
                        up(&art.arcs_left[1]),
                        up(&art.arcs_left[2]),
                    ],
                    clicks: up(&art.clicks),
                    arrow_left: up(&art.arrow_left),
                    arrow_right: up(&art.arrow_right),
                    net_home: up(&art.net_home),
                    net_direct: up(&art.net_direct),
                };
                self.session.app_mut().set_link_sprites(sprites);
                self.link_art_done = true;
            }
        }
        self.apply_look();
        sync_switcher(
            self.session.app_mut(),
            compositor,
            Faces {
                pool: &mut self.polaroid_texes,
                title: &mut self.title_tex,
            },
            &mut self.switcher,
        );
        self.draws.clear();
        self.session.app().draw(&mut self.draws);
        compositor.draw_list(&self.draws);
        self.draw_rebuild(compositor);
    }

    pub fn drive_emulator(&mut self) {
        self.session.set_driven(true);
    }

    pub fn step_emulator(&self, present: Duration, timeout: Duration, ahead: bool) -> bool {
        self.session.step_emulator(present, timeout, ahead)
    }

    pub fn native_mhz(&self) -> u32 {
        self.session.native_mhz()
    }

    pub fn set_present(&self, present: Duration) {
        self.session.set_present(present);
    }

    /// A label the background worker fetched: the cart takes it and its face is drawn again.
    pub(super) fn sync_labels(&mut self) {
        let Some(ready) = self.labels.take() else {
            return;
        };
        let Some(path) = ready.cart.label else {
            return;
        };
        self.session.app_mut().attach_label(&ready.cart.rom, path);
        let ready_key = Some((ready.cart.platform, ready.cart.stem.clone()));
        if self.core_asked == ready_key || self.core_built == ready_key {
            self.core_asked = None;
            self.core_built = None;
        }
    }

    /// The label search asked for the games some words find: looked for on a thread of its own.
    pub(super) fn search_labels(&mut self) {
        if let Some(rx) = &self.search_fetch {
            match rx.try_recv() {
                Ok((asked, games)) => {
                    self.search_fetch = None;
                    self.session.app_mut().search_found(asked, games);
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => return,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => self.search_fetch = None,
            }
        }
        let Some((asked, words, platform)) = self.session.app_mut().take_search_ask() else {
            return;
        };
        let (tx, rx) = std::sync::mpsc::channel();
        let spawned = std::thread::Builder::new()
            .name("slot-label-search".into())
            .spawn(move || {
                let games = match slot_labels::Downloader::default().search(&words, platform) {
                    Ok(games) => Some(games),
                    Err(slot_labels::Error::Unavailable(_)) => Some(Vec::new()),
                    Err(e) => {
                        eprintln!("slot: labels: search {words:?}: {e}");
                        None
                    }
                };
                let _ = tx.send((asked, games));
            });
        match spawned {
            Ok(_) => self.search_fetch = Some(rx),
            Err(e) => eprintln!("slot: labels: search thread failed to start: {e}"),
        }
    }

    /// The studio's label tab asked for the versions of a cart's label: fetched and cut on a
    /// thread of its own, then each one's thumbnail and caption uploaded.
    /// The in-game menu's big achievements button.
    #[cfg(feature = "retroachievements")]
    pub(super) fn achievement_chrome(&mut self, compositor: &mut Compositor) {
        let chosen = self.session.app().ra_button_chosen();
        let off = App::ra_paused() || !self.session.app().ra_playing_on();
        let due = self
            .ra_button_drawn
            .is_none_or(|(t, c, o)| c != chosen || o != off || t.elapsed() >= std::time::Duration::from_secs(2));
        if self.session.app().in_game_menu().is_none() || !due {
            return;
        }
        self.ra_button_drawn = Some((std::time::Instant::now(), chosen, off));
        // (a game with no achievements, or none loaded, still gets its button)
        let info = crate::ra::STATUS.lock().unwrap().info.clone().unwrap_or_else(|| slot_achievements::Info {
            state: slot_achievements::State::Idle,
            game_id: 0,
            game_title: String::new(),
            game_badge: String::new(),
            user: String::new(),
            error: String::new(),
            total: 0,
            unlocked: 0,
            points_total: 0,
            points_unlocked: 0,
            beaten_time: 0,
        });
        let f = crate::ra_page::button_face(&info, chosen, off);
        match self.session.app().ra_button() {
            Some((id, _, _)) => compositor.update_texture(id, f.w, f.h, &f.rgba),
            None => {
                let id = compositor.create_texture(f.w, f.h, &f.rgba);
                self.session.app_mut().set_ra_button((id, f.w, f.h));
            }
        }
    }

    /// The achievements screens: drawn again when something changed, and every second while
    /// open (badges arrive, time runs).
    #[cfg(feature = "retroachievements")]
    pub(super) fn achievement_page(&mut self, compositor: &mut Compositor) {
        self.achievement_chrome(compositor);
        let Some((page, sel, detail)) = self.session.app().ra_view() else {
            return;
        };
        // The once-a-second redraw waits while a page is turning: no hitch half way.
        let due = self.ra_drawn.is_none_or(|t| t.elapsed() >= std::time::Duration::from_secs(1));
        if !self.session.app_mut().ra_take_dirty() && !due {
            return;
        }
        self.ra_drawn = Some(std::time::Instant::now());
        let face = {
            let st = crate::ra::STATUS.lock().unwrap();
            let Some(info) = st.info.clone() else { return };
            let view = crate::ra_page::View { page, sel, detail };
            crate::ra_page::render_book(&info, &st.list, &view, st.played, st.paused, true)
        };
        let key = (page, if detail { sel } else { usize::MAX }, detail);
        let at = self.session.app().ra_tex();
        let mut slot = self.ra_bufs.iter().position(|b| b.map(|b| b.0) == at.map(|b| b.0)).unwrap_or(0);
        if self.ra_shown.is_some_and(|k| k != key) {
            slot ^= 1;
        }
        self.ra_shown = Some(key);
        let tex = match self.ra_bufs[slot] {
            Some((id, _, _)) => {
                compositor.update_texture(id, face.w, face.h, &face.rgba);
                (id, face.w, face.h)
            }
            None => (compositor.create_texture(face.w, face.h, &face.rgba), face.w, face.h),
        };
        self.ra_bufs[slot] = Some(tex);
        self.session.app_mut().set_ra_tex(tex);
    }

    /// With Wi-Fi up and no game open, unlocks kept on the card are sent (a game open does it itself).
    #[cfg(feature = "retroachievements")]
    fn send_kept_unlocks(&mut self) {
        let due = self.kept_at.map_or(true, |t| t.elapsed() >= std::time::Duration::from_secs(20));
        if !due || self.game_open() || !self.session.app().home_connected() {
            return;
        }
        self.kept_at = Some(std::time::Instant::now());
        crate::ra::send_kept(self.session.root());
    }

    /// An unlock the emulator thread left shows as a toast, one at a time.
    #[cfg(feature = "retroachievements")]
    pub(super) fn achievement_toast(&mut self, compositor: &mut Compositor) {
        if self.session.app().ra_toast_busy() {
            return;
        }
        let achievement = {
            let mut st = crate::ra::STATUS.lock().unwrap();
            if st.toasts.is_empty() {
                return;
            }
            let (id, points, title, description, badge) = match st.toasts.remove(0) {
                slot_achievements::Event::Unlocked { id, points, title, description, badge } => (id, points, title, description, badge),
                slot_achievements::Event::Synced(_) => {
                    drop(st);
                    self.session.app_mut().show_toast(slot_ui::Toast::AchievementsSent);
                    return;
                }
                _ => return,
            };
            st.list.iter().find(|a| a.id == id).cloned().unwrap_or(slot_achievements::Achievement {
                id, points, unlocked: true, unlock_time: 0, rarity: 50.0, title, description, badge,
                progress: String::new(), progress_pct: 0.0,
            })
        };
        let _ = compositor;
        self.session.app_mut().show_ra_unlock(achievement.title);
    }

    pub(super) fn fetch_versions(&mut self, compositor: &mut Compositor) {
        if let Some(rx) = &self.versions_fetch {
            let (rom, got) = match rx.try_recv() {
                Ok(got) => got,
                Err(std::sync::mpsc::TryRecvError::Empty) => return,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.versions_fetch = None;
                    return;
                }
            };
            self.versions_fetch = None;
            let found = got.map(|versions| {
                versions
                    .into_iter()
                    .enumerate()
                    .map(|(i, v)| {
                        if self.version_tex.len() <= i {
                            self.version_tex.resize(i + 1, (None, None));
                        }
                        let thumb =
                            upload_rgba(compositor, &mut self.version_tex[i].0, v.w, v.h, &v.thumb);
                        let word = slot_ui::shell_picker_word(&v.caption);
                        let caption = upload_rgba(
                            compositor,
                            &mut self.version_tex[i].1,
                            word.w,
                            word.h,
                            &word.rgba,
                        );
                        (v.path, (thumb, v.w, v.h), (caption, word.w))
                    })
                    .collect()
            });
            self.session.app_mut().versions_found(&rom, found);
            return;
        }
        let Some((cart, picked)) = self.session.app_mut().take_versions_ask() else {
            return;
        };
        let Some(root) = self.session.app().root().map(|r| r.to_path_buf()) else {
            return;
        };
        let (tx, rx) = std::sync::mpsc::channel();
        let spawned = std::thread::Builder::new()
            .name("slot-label-versions".into())
            .spawn(move || {
                let mut downloader = slot_labels::Downloader::default();
                let versions = match picked {
                    Some(game) => downloader.versions_of(&cart, game),
                    None => downloader.versions(&cart),
                };
                let got = match versions {
                    Ok(versions) => Some(version_files(&root, &cart, versions)),
                    Err(slot_labels::Error::Unavailable(_) | slot_labels::Error::Image(_)) => {
                        Some(Vec::new())
                    }
                    Err(e) => {
                        eprintln!("slot: labels: {}: {e}", cart.stem);
                        None
                    }
                };
                let _ = tx.send((cart.rom, got));
            });
        match spawned {
            Ok(_) => self.versions_fetch = Some(rx),
            Err(e) => eprintln!("slot: labels: versions thread failed to start: {e}"),
        }
    }

    /// The shell picker asked for one cart's label: fetched on a thread of its own, as the
    /// background worker fetches them, and attached when it comes.
    pub(super) fn fetch_asked_label(&mut self) {
        if let Some(rx) = &self.label_fetch {
            let (cart, got) = match rx.try_recv() {
                Ok(got) => got,
                Err(std::sync::mpsc::TryRecvError::Empty) => return,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.label_fetch = None;
                    return;
                }
            };
            self.label_fetch = None;
            let app = self.session.app_mut();
            let found = match got {
                LabelFetched::Found(path) => {
                    app.attach_label(&cart.rom, path);
                    Some(true)
                }
                LabelFetched::Missing => Some(false),
                LabelFetched::Failed => None,
            };
            app.label_fetched(&cart.rom, found);
            return;
        }
        let Some(cart) = self.session.app_mut().take_label_ask() else {
            return;
        };
        let Some(root) = self.session.app().root().map(|r| r.to_path_buf()) else {
            return;
        };
        let (tx, rx) = std::sync::mpsc::channel();
        let spawned = std::thread::Builder::new()
            .name("slot-label-ask".into())
            .spawn(move || {
                let got = match slot_labels::Downloader::default().prepare(&root, &cart) {
                    Ok(path) => {
                        slot_store::forget_no_label(&root, cart.platform, &cart.stem);
                        LabelFetched::Found(path)
                    }
                    Err(slot_labels::Error::Unavailable(_) | slot_labels::Error::Image(_)) => {
                        slot_store::note_no_label(&root, cart.platform, &cart.stem);
                        LabelFetched::Missing
                    }
                    Err(e) => {
                        eprintln!("slot: labels: {}: {e}", cart.stem);
                        LabelFetched::Failed
                    }
                };
                let _ = tx.send((cart, got));
            });
        match spawned {
            Ok(_) => self.label_fetch = Some(rx),
            Err(e) => eprintln!("slot: labels: fetch thread failed to start: {e}"),
        }
    }

    pub(super) fn check_labels(
        root: &std::path::Path,
        carts: Vec<slot_store::Cart>,
    ) -> Option<std::sync::mpsc::Receiver<Vec<slot_store::Cart>>> {
        let (tx, rx) = std::sync::mpsc::channel();
        let root = root.to_path_buf();
        std::thread::Builder::new()
            .name("slot-label-check".into())
            .spawn(move || {
                let _ = tx.send(label_cache::stale(&root, carts.iter()));
            })
            .ok()
            .map(|_| rx)
    }

    pub(super) fn poll_label_check(&mut self) {
        let Some(rx) = &self.stale_check else {
            return;
        };
        let stale = match rx.try_recv() {
            Ok(stale) => stale,
            Err(std::sync::mpsc::TryRecvError::Empty) => return,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => Vec::new(),
        };
        self.stale_check = None;
        let Some(root) = self.session.app().root().map(|r| r.to_path_buf()) else {
            return;
        };
        if !stale.is_empty() {
            eprintln!("slot: label cache: {} new labels", stale.len());
            self.rebuild = Some(Rebuild::start(&root, stale));
        }
    }

    /// New labels are cached on worker threads while the shelf is in use; they wait
    /// while a game runs. On the shelf a banner along the top counts them.
    pub(super) fn poll_rebuild(&mut self) {
        self.poll_label_check();
        let Some(rebuild) = &self.rebuild else {
            return;
        };
        if rebuild.finished() {
            // A handful done before the banner ever showed needs no word that they are.
            if self.rebuild_faces.shown.is_some() {
                self.session.app_mut().say_labels_ready();
            }
            self.rebuild = None;
            self.rebuild_faces.shown = None;
            return;
        }
        rebuild.set_paused(!self.session.app().labels_may_cache());
    }

    pub(super) fn draw_rebuild(&mut self, compositor: &mut Compositor) {
        let Some(rebuild) = &self.rebuild else {
            return;
        };
        if !self.session.app().labels_banner_shown()
            || rebuild.started().elapsed() < REBUILD_BANNER_AFTER
        {
            return;
        }
        let done = rebuild.done();
        let faces = &mut self.rebuild_faces;
        if faces.shown != Some(done) {
            let f = rebuild_banner_face(&format!("Caching Labels  {done} / {}", rebuild.total()));
            upload_rgba(compositor, &mut faces.line, f.w, f.h, &f.rgba);
            faces.shown = Some(done);
        }
        let banner = RebuildBanner {
            line: faces.line,
            fraction: done as f32 / rebuild.total().max(1) as f32,
        };
        self.draws.clear();
        banner.draw(self.session.app().canvas(), &mut self.draws);
        compositor.draw_list(&self.draws);
    }

    pub fn advance(&mut self, input: &mut dyn InputSource) {
        let now = self.now();
        let events = input.poll(now);
        self.session
            .set_menu_dpad_display(input.menu_dpad_display());
        self.session.feed(events, now);
        let dt = self.last.elapsed().as_secs_f32();
        self.last = Instant::now();
        self.session.update(dt);
        self.fetch_once_online();
    }

    /// Cheat files and labels come only from online: their workers start the first time Home
    /// Wi-Fi is connected, whether that is shortly after boot or after it is switched on in
    /// the menu. They give up on a network that keeps failing, so every time the connection
    /// comes back (after the deep sleep, or Wi-Fi off and on) fresh ones start for the carts
    /// still without a label or a cheat look-up.
    pub(super) fn fetch_once_online(&mut self) {
        #[cfg(feature = "retroachievements")]
        if self.session.app().in_game_menu().is_some() {
            crate::ra::menu_opened();
        }
        self.fetch_cheats_of_game();
        self.sync_cheats_row();
        self.fetch_manual_of_game();
        let app = self.session.app();
        let online = app.home_wifi_on() && app.home_connected();
        let back = online && !self.was_online;
        self.was_online = online;
        // Games added from the ROM Manager: their labels and cheats are looked for at once,
        // not at the next start (Roy).
        let added = online && app.games_rev() != self.games_rev;
        if !back && !added {
            return;
        }
        self.games_rev = app.games_rev();
        let Some(root) = app.root().map(|r| r.to_path_buf()) else {
            return;
        };
        let carts: Vec<_> = app.carts().cloned().collect();
        self.labels = crate::labels::Labels::spawn(root.clone(), carts.clone());
        self.cheat_fetch = Some(crate::cheat_fetch::CheatFetch::spawn(root, carts));
    }
}
