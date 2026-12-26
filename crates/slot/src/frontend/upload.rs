use super::*;

impl Frontend {
    pub(super) fn upload_paper(compositor: &mut Compositor) {
        let mut dec = png::Decoder::new(std::io::Cursor::new(PAPER));
        dec.set_transformations(png::Transformations::normalize_to_color8());
        let Ok(mut reader) = dec.read_info() else {
            return;
        };
        let mut buf = vec![0u8; reader.output_buffer_size()];
        let Ok(info) = reader.next_frame(&mut buf) else {
            return;
        };
        if info.color_type != png::ColorType::Grayscale || info.width != info.height {
            return;
        }
        compositor.set_paper(info.width, &buf[..info.buffer_size()]);
    }

    pub(super) fn upload_gba_lcd_overlay(compositor: &mut Compositor) {
        let mut dec = png::Decoder::new(std::io::Cursor::new(GBA_LCD_OVERLAY));
        dec.set_transformations(png::Transformations::normalize_to_color8());
        let Ok(mut reader) = dec.read_info() else {
            return;
        };
        let mut buf = vec![0u8; reader.output_buffer_size()];
        let Ok(info) = reader.next_frame(&mut buf) else {
            return;
        };
        if info.color_type != png::ColorType::Rgba || (info.width, info.height) != (OUT_W, OUT_H) {
            return;
        }
        compositor.set_lcd_overlay(info.width, info.height, &buf[..info.buffer_size()]);
    }

    pub fn upload_faces(&mut self, compositor: &mut Compositor) {
        self.upload_boot_faces(compositor);
        if let Some(faces) = self.ui_faces.take().and_then(|rx| rx.recv().ok()) {
            self.place_ui_faces(compositor, faces);
        }
    }

    pub fn upload_boot_faces(&mut self, compositor: &mut Compositor) {
        Self::upload_paper(compositor);
        Self::upload_gba_lcd_overlay(compositor);
        crate::boot_time::mark("paper");
        if self.rebuild.is_none() {
            self.cart_faces.sync(self.session.app_mut(), compositor);
        }
        crate::boot_time::mark("cart faces");
        let (tx, rx) = std::sync::mpsc::channel();
        let spawned = std::thread::Builder::new()
            .name("slot-ui-faces".into())
            .spawn(move || {
                let _ = tx.send(UiFaces::build());
            });
        match spawned {
            Ok(_) => self.ui_faces = Some(rx),
            Err(_) => self.place_ui_faces(compositor, UiFaces::build()),
        }
        let icons = Icon::ALL
            .iter()
            .map(|i| icon_face(*i, HUD_ICON_PX, HUD_INK))
            .chain((0..slot_ui::SUN_STEPS).map(|k| slot_ui::sun_face(k, HUD_ICON_PX, HUD_INK)))
            .chain((0..slot_ui::SUN_STEPS).map(|k| slot_ui::moon_face(k, HUD_ICON_PX, HUD_INK)))
            .map(|f| compositor.create_texture(f.w, f.h, &f.rgba))
            .collect();
        self.session.app_mut().set_icon_faces(icons);
        let legend = legend_faces(compositor, &LEGEND);
        self.session.app_mut().set_legend_faces(legend);
        let hint = set_clock_hint_face();
        self.clocks.hint = Some(compositor.create_texture(hint.w, hint.h, &hint.rgba));
        let drops = Mould::ALL.map(|m| {
            let (cw, ch) = slot_ui::cart_box(m);
            let f = match m {
                Mould::Disc => slot_ui::drop_shadow_disc(cw, slot_ui::DROP_MARGIN),
                _ => slot_ui::drop_shadow_face(cw, ch, slot_ui::DROP_MARGIN),
            };
            compositor.create_texture(f.w, f.h, &f.rgba)
        });
        self.session.app_mut().set_drop_shadows(drops);
        let perch = Mould::ALL.map(|m| {
            let f = slot_ui::perch_shadow_face(m);
            compositor.create_texture(f.w, f.h, &f.rgba)
        });
        self.session.app_mut().set_perch_shadows(perch);
        let (w, h, rgba) = slot_ui::ps_shadow_face();
        slot_ui::set_ps_shadow(compositor.create_texture(w, h, &rgba));
        let white = Mould::ALL.map(|m| {
            let glow = slot_ui::fav_glow_face(m);
            compositor.create_texture(glow.w, glow.h, &glow.rgba)
        });
        let rims = Mould::ALL.map(|m| {
            let edge = slot_ui::fav_edge_face(m);
            compositor.create_texture(edge.w, edge.h, &edge.rgba)
        });
        let star = slot_ui::sticker_star_face(slot_ui::STAR_PX);
        let star_id = compositor.create_texture(star.w, star.h, &star.rgba);
        let dot = slot_ui::puff_dot_face();
        let dot_id = compositor.create_texture(dot.w, dot.h, &dot.rgba);
        let beam = slot_ui::spot_beam_face();
        let beam_id = compositor.create_texture(beam.w, beam.h, &beam.rgba);
        let edges = Mould::ALL.map(|m| {
            let edge = slot_ui::spot_edge_face(m);
            compositor.create_texture(edge.w, edge.h, &edge.rgba)
        });
        let pool_id = [0, 1, 2].map(|k| {
            let f = match k {
                2 => slot_ui::spot_room_classic_face(),
                _ => slot_ui::spot_pool_face(k == 1),
            };
            compositor.create_texture(f.w, f.h, &f.rgba)
        });
        let rays = [0u32, 1, 2].map(|seed| {
            let f = slot_ui::spot_rays_face(seed);
            compositor.create_texture(f.w, f.h, &f.rgba)
        });
        let room = slot_ui::spot_room_face();
        let room_id = compositor.create_texture(room.w, room.h, &room.rgba);
        let under = slot_ui::spot_shadow_face();
        let under_id = compositor.create_texture(under.w, under.h, &under.rgba);
        let oval = slot_ui::spot_shadow_oval_face();
        let oval_id = compositor.create_texture(oval.w, oval.h, &oval.rgba);
        self.session.app_mut().set_spot_faces(beam_id, pool_id, rays, room_id, (under_id, oval_id), edges);
        let spark = slot_ui::sparkle_face(64);
        let spark_id = compositor.create_texture(spark.w, spark.h, &spark.rgba);
        self.session
            .app_mut()
            .set_mark_faces(white, rims, (star_id, star.w, star.h), dot_id, spark_id);
        let shadows = Mould::ALL.map(|m| {
            let shadow = cart_shadow(m);
            compositor.create_texture(shadow.w, shadow.h, &shadow.rgba)
        });
        self.session.app_mut().set_cart_shadows(shadows);
        let boards = Mould::ALL.map(|m| {
            let board = slot_ui::cart_backing(m);
            compositor.create_texture(board.w, board.h, &board.rgba)
        });
        self.session.app_mut().set_cart_backings(boards);
        let zoom = SgbModel::ALL.map(|m| {
            let (rgba, w, h) = slot_ui::sgb_zoom_face(m);
            compositor.create_texture(w, h, rgba)
        });
        self.session.app_mut().set_sgb_zoom_faces(zoom);
        // Sonic & Knuckles as the band: the lid's steps behind the cart, one front over it.
        let sk_sets = slot_ui::SkModel::ALL
            .into_iter()
            .flat_map(|model| {
                let bytes = slot_ui::sk_band(model, 0, true);
                let front = compositor.create_texture(slot_ui::SLOT_W, slot_ui::SK_BAND_H, bytes);
                (0..=slot_ui::SK_LID_FRAMES)
                    .map(|i| {
                        let bytes = slot_ui::sk_band(model, i, false);
                        (compositor.create_texture(slot_ui::SLOT_W, slot_ui::SK_BAND_H, bytes), front)
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        self.session.app_mut().set_sk_sets(sk_sets);
        // The colour of each slot's panel, read off its front: the link screen's port wears it.
        let mut slot_colours: Vec<[f32; 4]> = Vec::new();
        let mut port_crops: Vec<Option<Vec<u8>>> = Vec::new();
        let slot = {
            let mut upload = |bytes: &[u8]| {
                // a slot case's place, painted when first shown; its colour is its swatch
                if bytes.len() == 4 {
                    slot_colours.push([0.0; 4]);
                    port_crops.push(None);
                    return compositor.create_texture(1, 1, bytes);
                }
                port_crops.push(Some(slot_ui::port_from_slot(bytes)));
                let at = ((40 * slot_ui::SLOT_W + 40) * 4) as usize;
                if let Some(px) = bytes.get(at..at + 4) {
                    slot_colours.push([px[0] as f32 / 255.0, px[1] as f32 / 255.0, px[2] as f32 / 255.0, 1.0]);
                }
                // The Super Game Boy's band stands taller than the console's.
                let h = bytes.len() as u32 / (slot_ui::SLOT_W * 4);
                debug_assert!(h == slot_ui::SLOT_H || h == slot_ui::SGB_BAND_H || h == slot_ui::MD_BAND_H);
                compositor.create_texture(slot_ui::SLOT_W, h, bytes)
            };
            let mut sets = vec![
                (upload(slot_back()), upload(slot_front())),
                (upload(slot_back_light()), upload(slot_front_light())),
                (
                    upload(slot_ui::slot_back_gb(false)),
                    upload(slot_ui::slot_front_gb(false)),
                ),
                (
                    upload(slot_ui::slot_back_gb(true)),
                    upload(slot_ui::slot_front_gb(true)),
                ),
                (
                    upload(slot_ui::slot_tv(true, false, false)),
                    upload(slot_ui::slot_tv(true, true, false)),
                ),
                (
                    upload(slot_ui::slot_tv(true, false, true)),
                    upload(slot_ui::slot_tv(true, true, true)),
                ),
                (
                    upload(slot_ui::slot_tv(false, false, false)),
                    upload(slot_ui::slot_tv(false, true, false)),
                ),
                (
                    upload(slot_ui::slot_tv(false, false, true)),
                    upload(slot_ui::slot_tv(false, true, true)),
                ),
                (
                    upload(slot_ui::sgb_band(SgbModel::Ntsc, false)),
                    upload(slot_ui::sgb_band(SgbModel::Ntsc, true)),
                ),
                (
                    upload(slot_ui::sgb_band(SgbModel::Pal, false)),
                    upload(slot_ui::sgb_band(SgbModel::Pal, true)),
                ),
                (
                    upload(slot_ui::sgb_band(SgbModel::Sfc, false)),
                    upload(slot_ui::sgb_band(SgbModel::Sfc, true)),
                ),
                (
                    upload(slot_ui::sgb_band(SgbModel::Sgb2, false)),
                    upload(slot_ui::sgb_band(SgbModel::Sgb2, true)),
                ),
                (upload(slot_ui::slot_orig(0, false)), upload(slot_ui::slot_orig(0, true))),
                (upload(slot_ui::slot_orig(1, false)), upload(slot_ui::slot_orig(1, true))),
                (upload(slot_ui::slot_orig(2, false)), upload(slot_ui::slot_orig(2, true))),
                (upload(slot_ui::slot_orig(3, false)), upload(slot_ui::slot_orig(3, true))),
                (upload(slot_ui::slot_orig(4, false)), upload(slot_ui::slot_orig(4, true))),
                // the slot cases, coloured from their models' neutral images (Roy 2026-11-06)
            ];
            // their places only: each is painted when first shown (paint_slot_case)
            debug_assert_eq!(sets.len(), SLOT_CASE_FIRST);
            sets.extend((1..slot_ui::GB_SLOT_CASES.len()).map(|_| {
                (upload(&[0; 4]), upload(&[0; 4]))
            }));
            // the Game Boy Color's shallow slot in the dark and the light theme
            sets.extend([false, true].map(|light| {
                (upload(slot_ui::slot_gbc_theme(light, false)), upload(slot_ui::slot_gbc_theme(light, true)))
            }));
            // the NES's and the SNES's in the DMG's grey (slot studio, Roy 2026-11-12)
            sets.extend([true, false].map(|nes| {
                (upload(slot_ui::slot_tv_grey(nes, false)), upload(slot_ui::slot_tv_grey(nes, true)))
            }));
            // the Favorites shelf's gold slots (sh11)
            sets.extend((0..slot_ui::FAV_GOLD_KINDS).map(|k| {
                (upload(slot_ui::slot_fav_gold(k, false)), upload(slot_ui::slot_fav_gold(k, true)))
            }));
            // the Genesis band: dark, light, Favorites gold (just before the PlayStation's, the last)
            sets.extend((0..4).map(|v| (upload(slot_ui::slot_md(v, false)), upload(slot_ui::slot_md(v, true)))));
            // the PlayStation's band, lid shut (its lid and body atlases come with `ps_atlas`)
            sets.push((upload(slot_ui::slot_ps(false)), upload(slot_ui::slot_ps(true))));
            sets
        };
        let slot_colours: Vec<[f32; 4]> = slot_colours.chunks(2).map(|p| p[p.len() - 1]).collect();
        // the back of each set (uploaded first of its pair)
        let port_crops: Vec<Option<Vec<u8>>> = port_crops.chunks_mut(2).map(|p| p[0].take()).collect();
        self.session.app_mut().set_slot_colours(slot_colours);
        let nes_lids = [
            slot_ui::nes_lid(false),
            slot_ui::nes_lid(true),
            slot_ui::nes_lid_orig(),
            slot_ui::nes_lid_grey(),
            slot_ui::nes_lid_gold(),
        ]
        .map(|lid| compositor.create_texture(slot_ui::NES_LID_W, slot_ui::SLOT_H, lid));
        let ps_atlas = [false, true]
            .map(|lid| compositor.create_texture(slot_ui::PS_ATLAS_W, slot_ui::PS_ATLAS_H, slot_ui::ps_atlas(lid)));
        let behind = (
            compositor.create_texture(
                slot_ui::POWER_TAB_BEHIND_W,
                slot_ui::POWER_TAB_BEHIND_H,
                &slot_ui::power_tab_behind(),
            ),
            compositor.create_texture(slot_ui::POWER_STEM_W, slot_ui::POWER_STEM_H, &slot_ui::power_stem_behind()),
            compositor.create_texture(slot_ui::POCKET_IMG_W, slot_ui::POCKET_IMG_H, &slot_ui::pocket_slider_image()),
        );
        let power = [false, true].map(|light| {
            let knob = slot_ui::power_knob(light);
            let tab = slot_ui::power_tab(light);
            (
                compositor.create_texture(slot_ui::POWER_KNOB_W, slot_ui::POWER_KNOB_H, knob),
                compositor.create_texture(slot_ui::POWER_TAB_W, slot_ui::POWER_TAB_H, tab),
                behind,
            )
        });
        self.session.app_mut().set_power_faces(power);
        let dark_bolt = icon_face(Icon::Charging, BOLT_PX, footer_ink(false));
        let light_bolt = icon_face(Icon::Charging, BOLT_PX, footer_ink(true));
        let bolt = [
            compositor.create_texture(dark_bolt.w, dark_bolt.h, &dark_bolt.rgba),
            compositor.create_texture(light_bolt.w, light_bolt.h, &light_bolt.rgba),
        ];
        let wifi = [false, true].map(|light| {
            let f = slot_ui::wifi_face(footer_ink(light));
            compositor.create_texture(f.w, f.h, &f.rgba)
        });
        let bt = [false, true].map(|light| {
            let f = slot_ui::bt_face(footer_ink(light));
            compositor.create_texture(f.w, f.h, &f.rgba)
        });
        self.look = Some(ShelfLook {
            cases_painted: vec![false; slot_ui::GB_SLOT_CASES.len()],
            port_crops,
            slot,
            nes_lids,
            ps_atlas,
            bolt,
            wifi,
            bt,
            port: [None, None],
            legend: [Vec::new(), Vec::new()],
            applied: None,
        });
        self.apply_look();
        crate::boot_time::mark("shelf faces");
        self.upload_ground(compositor);
    }

    pub(super) fn upload_ground(&mut self, compositor: &mut Compositor) {
        let Some(rgba) = slot_ui::default_background() else {
            return;
        };
        let id = compositor.create_texture(OUT_W, OUT_H, rgba);
        self.session.app_mut().set_ground(id);
        self.session.app_mut().set_shadow_ground(id, rgba);
        if let Some(rgba) = slot_ui::light_background() {
            let id = compositor.create_texture(OUT_W, OUT_H, rgba);
            self.session.app_mut().set_ground_light(id);
            self.session.app_mut().set_shadow_ground(id, rgba);
        }
    }

    pub(super) fn apply_look(&mut self) {
        // The footer's icons sit on the slot: their ink follows its housing.
        let light = self.session.app().slot_light();
        let ready = self.look.as_ref().map(|look| {
            let i = usize::from(light);
            let legend_ready = !look.legend[i].is_empty();
            let port_ready = look.port[i].is_some();
            (
                look.applied == Some((light, legend_ready, port_ready)),
                (look.slot.clone(), look.nes_lids, look.ps_atlas),
                look.bolt[i],
                (look.wifi[i], look.wifi[0], look.bt[i], look.bt[0]),
                look.bolt[0],
                look.port[i],
                look.legend[i].clone(),
                legend_ready,
                port_ready,
            )
        });
        let Some((done, slot, bolt, wifi, hud_bolt, port, legend, legend_ready, port_ready)) =
            ready
        else {
            return;
        };
        if done {
            return;
        }
        self.session.app_mut().set_slot_sets(slot.0, slot.1, slot.2);
        self.session.app_mut().set_bolt_face(bolt);
        self.session.app_mut().set_wifi_face(wifi.0, wifi.1);
        self.session.app_mut().set_bt_face(wifi.2, wifi.3);
        self.session.app_mut().set_hud_bolt_face(hud_bolt);
        if let Some(tex) = port {
            self.session.app_mut().set_link_port(tex);
        }
        if legend_ready {
            self.session.app_mut().set_link_legend_faces(legend);
        }
        if let Some(look) = &mut self.look {
            look.applied = Some((light, legend_ready, port_ready));
        }
    }

    pub(super) fn poll_ui_faces(&mut self, compositor: &mut Compositor) {
        let Some(rx) = &self.ui_faces else {
            return;
        };
        // A menu open while the faces are still being drawn would show an empty page: wait for them.
        let app = self.session.app();
        let menu = app.quick_menu().is_some() || app.in_game_menu().is_some();
        let got = if menu {
            rx.recv_timeout(std::time::Duration::from_secs(10)).map_err(|e| match e {
                std::sync::mpsc::RecvTimeoutError::Timeout => std::sync::mpsc::TryRecvError::Empty,
                std::sync::mpsc::RecvTimeoutError::Disconnected => std::sync::mpsc::TryRecvError::Disconnected,
            })
        } else {
            rx.try_recv()
        };
        match got {
            Ok(faces) => {
                self.ui_faces = None;
                self.place_ui_faces(compositor, faces);
                crate::boot_time::mark("ui faces");
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
            // The worker died: build them here, else the menus stay empty for good.
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.ui_faces = None;
                self.place_ui_faces(compositor, UiFaces::build());
            }
        }
    }

    pub(super) fn place_ui_faces(&mut self, compositor: &mut Compositor, faces: UiFaces) {
        let mut cart = |f: CartFace| compositor.create_texture(f.w, f.h, &f.rgba);
        let link_badges = faces.link_badges.into_iter().map(&mut cart).collect();
        let toast_sizes: Vec<(u32, u32)> = faces.toasts.iter().map(|f| (f.w, f.h)).collect();
        let toasts = faces.toasts.into_iter().map(&mut cart).collect();
        let sockets = faces.sockets.into_iter().map(&mut cart).collect();
        let chips = faces.chips.into_iter().map(&mut cart).collect();
        let blank = cart(faces.blank_chip);
        let shadow = cart(faces.chip_shadow);
        let mut up = |f: UndoFace| (compositor.create_texture(f.w, f.h, &f.rgba), f.w, f.h);
        let labels = faces
            .quick_labels
            .into_iter()
            .map(|l| l.map(&mut up))
            .collect();
        let pointer = up(faces.quick_pointer);
        let values = faces
            .quick_values
            .into_iter()
            .map(|v| v.map(&mut up))
            .collect();
        let carets = faces.quick_carets.map(&mut up);
        let more = faces.quick_more.map(&mut up);
        let quick_tabs = faces.quick_tabs.into_iter().map(&mut up).collect();
        let book: Vec<_> = faces.book.into_iter().map(&mut up).collect();
        slot_ui::set_book_faces(book.clone());
        let switches = faces.quick_switches.map(&mut up);
        let quick_wifi = up(faces.quick_wifi);
        let quick_lock = up(faces.quick_lock);
        let button_tabs = faces.button_tabs.into_iter().map(&mut up).collect();
        let button_bodies = faces.button_bodies.into_iter().map(&mut up).collect();
        let button_rows = faces.button_rows.into_iter().map(&mut up).collect();
        let [left, right] = faces.button_arrows;
        let button_arrows = [up(left), up(right)];
        let cal = faces.screen_cal;
        let screen_cal = slot_ui::ScreenCalFaces {
            book: cal.book.into_iter().map(&mut up).collect(),
            explain: cal.explain.into_iter().map(|p| p.into_iter().map(&mut up).collect()).collect(),
            tabs: cal.tabs.into_iter().map(&mut up).collect(),
            labels: cal.labels.into_iter().map(&mut up).collect(),
            glyphs: cal.glyphs.into_iter().map(&mut up).collect(),
            hints: cal.hints.into_iter().map(&mut up).collect(),
            legend: cal
                .legend
                .into_iter()
                .map(|f| {
                    let (tex, w, _) = up(f);
                    (tex, w)
                })
                .collect(),
        };
        let button_legend = faces.button_legend.map(|f| {
            let (tex, w, _) = up(f);
            (tex, w)
        });
        let help = faces
            .quick_help
            .into_iter()
            .map(|f| f.map(&mut up))
            .collect();
        let legend = faces.quick_legend.map(|f| {
            let (tex, w, _) = up(f);
            (tex, w)
        });
        let core_legend = faces.core_legend.into_iter().map(&mut up).collect();
        let [disc, ring, original] = faces.shell_shapes.map(|f| up(f).0);
        let mut words: Vec<(TexId, u32)> = faces
            .shell_words
            .into_iter()
            .map(|f| {
                let (tex, w, _) = up(f);
                (tex, w)
            })
            .collect();
        let wear_words = words.split_off(words.len() - WEAR_WORDS.len());
        let slot_names = words.split_off(words.len() - slot_ui::GB_SLOT_CASES.len() - slot_ui::TV_SLOT_CASES.len() - slot_ui::PS_SLOT_CASES.len() - slot_ui::MD_SLOT_CASES.len());
        let inks = words.split_off(words.len() - crate::shell_picker::MARKERS.len());
        let found = words.split_off(words.len() - 2);
        let tabs = words.split_off(words.len() - 7);
        let models = words.split_off(words.len() - MODEL_WORDS.len());
        let finishes = words.split_off(words.len() - crate::shell_picker::FINISH_NAMES.len() - 1);
        // The slot's cases' names go after the cart's colours' (see App::draw_shell_picker).
        words.extend(slot_names);
        let mut shell_legend: Vec<(TexId, u32)> = faces
            .shell_legend
            .into_iter()
            .map(|f| {
                let (tex, w, _) = up(f);
                (tex, w)
            })
            .collect();
        let mut disc_words = shell_legend.split_off(shell_legend.len() - 3);
        let wear_legend = shell_legend.split_off(shell_legend.len() - 3);
        let search_hint = shell_legend.pop().expect("the search hint");
        let remove_hint = shell_legend.pop().expect("the remove hint");
        let confirm = shell_legend.split_off(shell_legend.len() - 2);
        let shell_faces = slot_ui::ShellPickerFaces {
            disc,
            ring,
            original,
            names: words,
            finishes,
            models,
            tabs: [tabs[0], tabs[1], tabs[2], tabs[3], tabs[4], tabs[5]],
            disc_art: tabs[6],
            looking: found[0],
            none_found: found[1],
            inks,
            legend: shell_legend,
            remove: remove_hint,
            confirm_disc: disc_words.split_off(1),
            remove_disc: disc_words.pop().expect("the disc remove hint"),
            confirm,
            search: search_hint,
            wear: wear_words,
            wear_legend,
        };
        let roles = faces.link_roles.into_iter().map(&mut up).collect();
        let linked = up(faces.linked);
        let mut pack = |faces: Vec<UndoFace>| -> Vec<(TexId, u32)> {
            faces
                .into_iter()
                .map(|f| {
                    let (tex, w, _) = up(f);
                    (tex, w)
                })
                .collect()
        };
        let link_legend = pack(faces.link_legend);
        let link_legend_light = pack(faces.link_legend_light);
        let steps = faces.link_steps.into_iter().map(&mut up).collect();
        let fails = faces.link_fails.into_iter().map(&mut up).collect();
        if let Some(look) = &mut self.look {
            look.legend = [link_legend.clone(), link_legend_light];
            look.applied = None;
        }
        let app = self.session.app_mut();
        app.set_link_badge_faces(link_badges);
        app.set_quick_menu_faces(QuickMenuFaces {
            labels,
            pointer,
            values,
            carets,
            legend,
            switches,
            help,
            more,
            tabs: quick_tabs,
            book,
            wifi: quick_wifi,
            lock: quick_lock,
        });
        app.set_screen_cal_faces(screen_cal);
        app.set_buttons_faces(slot_ui::ButtonsFaces {
            tabs: button_tabs,
            bodies: button_bodies,
            rows: button_rows,
            legend: button_legend,
            arrows: button_arrows,
        });
        app.set_core_part_faces(sockets, chips, blank, shadow);
        app.set_core_legend_faces(core_legend);
        app.set_shell_picker_faces(shell_faces);
        app.set_link_menu_faces(roles);
        app.set_link_linked_face(linked);
        app.set_link_legend_faces(link_legend);
        app.set_link_step_faces(steps);
        app.set_link_fail_faces(fails);
        app.set_toast_faces(toasts);
        app.set_toast_sizes(toast_sizes);
    }

    pub fn upload_bezel(&mut self, compositor: &mut Compositor, panel: (u32, u32)) {
        self.session.app_mut().set_panel(panel);
        if !slot_gfx::framed(panel) {
            return;
        }
        let Some(path) = self
            .session
            .app()
            .root()
            .and_then(|root| crate::bezel::pick(root, panel))
        else {
            return;
        };
        if let Some(rgba) = bezel_face(&path, panel.0, panel.1) {
            compositor.set_bezel(panel.0, panel.1, &rgba);
            eprintln!("slot: bezel {}", path.display());
        }
    }
}
