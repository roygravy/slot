use super::*;

impl App {
    pub fn take_versions_ask(&mut self) -> Option<(Cart, Option<u64>)> {
        self.versions_ask.take()
    }

    /// Y on the studio's label tab: the keyboard opens with the cart's name typed.
    pub(super) fn open_label_search(&mut self, rom: &Path, stem: &str) {
        let Some(platform) = self
            .shelf()
            .carts
            .iter()
            .find(|c| c.rom == rom)
            .map(|c| c.platform)
        else {
            return;
        };
        if !self.online() {
            self.hud.toast(self.offline_toast(), self.now());
            return;
        }
        self.label_search = Some(LabelSearch::open(
            rom.to_path_buf(),
            platform,
            stem,
            self.now(),
        ));
    }

    pub(super) fn label_search_input(&mut self, action: Action) {
        use label_search::{Press, Step};
        let press = match action {
            Action::GbaDown(Btn::Left) | Action::ShelfLeft => Press::Left,
            Action::GbaDown(Btn::Right) | Action::ShelfRight => Press::Right,
            Action::GbaDown(Btn::Up) => Press::Up,
            Action::GbaDown(Btn::Down) => Press::Down,
            Action::GbaDown(Btn::A) => Press::Choose,
            Action::GbaDown(Btn::B) => Press::Back,
            Action::GbaDown(Btn::X) => Press::Clear,
            Action::GbaDown(Btn::Y) => Press::Space,
            Action::GbaDown(Btn::Select) => Press::Shift,
            Action::GbaDown(Btn::L1) => Press::CaretLeft,
            Action::GbaDown(Btn::R1) => Press::CaretRight,
            Action::GbaDown(Btn::Start) => Press::Search,
            Action::QuickMenu => Press::Exit,
            _ => return,
        };
        let now = self.now();
        let Some(search) = &mut self.label_search else {
            return;
        };
        let (rom, platform) = (search.rom.clone(), search.platform);
        match search.press(press, now) {
            Step::None | Step::Close => {}
            Step::Search(asked, words) => self.search_ask = Some((asked, words, platform)),
            Step::Pick(game) => {
                let cart = self.shelf().carts.iter().find(|c| c.rom == rom).cloned();
                if let (Some(mut cart), Some(picker)) = (cart, &mut self.shell_picker) {
                    picker.searched();
                    cart.label = self.label_was.clone();
                    self.versions_ask = Some((cart, Some(game.id)));
                    // The versions are kept in the files the last ones were, so the cart
                    // wears its own label until they come, to be drawn again with them.
                    self.relabel(&rom, self.label_was.clone());
                }
            }
        }
    }

    pub fn take_search_ask(&mut self) -> Option<(u64, String, Platform)> {
        self.search_ask.take()
    }

    /// The games a search found, or None when it could not be made.
    pub fn search_found(&mut self, asked: u64, games: Option<Vec<slot_labels::Game>>) {
        if let Some(search) = &mut self.label_search {
            if !search.found(asked, games) {
                self.hud.toast(self.failed_toast(), self.now());
            }
        }
    }

    pub fn label_search_open(&self) -> bool {
        self.label_search.is_some()
    }

    pub fn has_search_faces(&self) -> bool {
        match self.search_purpose() {
            slot_ui::Purpose::Search => self.search_faces.is_some(),
            slot_ui::Purpose::Password => self.list_faces.is_some(),
        }
    }

    /// The keyboard's faces for the screen that is open: the label search's, or the lists'.
    pub fn search_purpose(&self) -> slot_ui::Purpose {
        match self.list_page {
            Some(_) => slot_ui::Purpose::Password,
            None => slot_ui::Purpose::Search,
        }
    }

    /// A screen on the search's keyboard and list is open.
    pub fn search_screen_open(&self) -> bool {
        self.label_search.is_some() || self.list_page.is_some()
    }

    pub fn set_search_faces(&mut self, faces: slot_ui::KeyboardFaces<slot_ui::Up>) {
        match self.search_purpose() {
            slot_ui::Purpose::Search => self.search_faces = Some(faces),
            slot_ui::Purpose::Password => self.list_faces = Some(faces),
        }
    }

    /// The search's words, and the rev they belong to, when its faces were made for another.
    pub fn search_words(&self) -> Option<(u64, SearchWords)> {
        if let Some(page) = &self.list_page {
            if self
                .search_texts
                .as_ref()
                .is_some_and(|(rev, _)| *rev == page.rev())
            {
                return None;
            }
            let w = page.words();
            return Some((
                page.rev(),
                SearchWords {
                    heading: w.heading,
                    typed: w.typed,
                    status: w.status,
                    rows: w.rows,
                    note: w.note,
                    big: w.big,
                    qr: w.qr,
                    upper: w.upper,
                    large_status: w.large_status,
                    menu_rows: false,
                    wps: w.wps,
                    placeholder: w.placeholder,
                    guide: w.guide,
                },
            ));
        }
        let search = self.label_search.as_ref()?;
        if self
            .search_texts
            .as_ref()
            .is_some_and(|(rev, _)| *rev == search.rev())
        {
            return None;
        }
        let games = search.games();
        let status = if search.found_none() {
            Some("Nothing Found".to_owned())
        } else if games.len() == 1 {
            Some("1 Game Found".to_owned())
        } else if !games.is_empty() {
            Some(format!("{} Games Found", games.len()))
        } else {
            None
        };
        Some((
            search.rev(),
            SearchWords {
                heading: format!("Search for a label · {}", search.platform.name()),
                typed: Some(search.text().to_uppercase()).filter(|t| !t.is_empty()),
                status,
                rows: games
                    .iter()
                    .map(|g| (g.name.clone(), g.platform.clone()))
                    .collect(),
                note: None,
                big: None,
                qr: None,
                upper: true,
                large_status: search.found_none(),
                menu_rows: true,
                wps: false,
                placeholder: None,
                guide: None,
            },
        ))
    }

    pub fn set_search_texts(&mut self, rev: u64, texts: slot_ui::SearchTexts<slot_ui::Up>) {
        self.search_texts = Some((rev, texts));
    }

    pub(super) fn draw_label_search(&self, search: &LabelSearch, out: &mut Vec<Draw>) {
        let (Some(faces), Some((_, texts))) = (&self.search_faces, &self.search_texts) else {
            return;
        };
        let light = self.state.book_light;
        let now = self.now();
        let view = slot_ui::SearchView {
            faces,
            texts,
            ink: slot_ui::theme::ink(light),
            ground: slot_ui::theme::menu_flat(light),
            light,
            chapter: None,
            path: None,
            now,
            screen: search.screen(now),
            openness: search.openness(now),
            legend: None,
            icon_alpha: 1.0,
        };
        slot_ui::draw_label_search(self.canvas(), &view, out);
    }

    pub(super) fn draw_list_page(&self, page: &ListPage, out: &mut Vec<Draw>) {
        let (Some(faces), Some((_, texts))) = (&self.list_faces, &self.search_texts) else {
            return;
        };
        let light = self.state.book_light;
        let now = self.now();
        let view = slot_ui::SearchView {
            faces,
            texts,
            ink: slot_ui::theme::ink(light),
            ground: if page.kind == crate::list_page::Kind::RomManager {
                [0.0; 4]
            } else {
                slot_ui::theme::menu_flat(light)
            },
            light,
            // The chapter of the row that opened it: the numbers move when chapters do.
            chapter: slot_ui::book_chapter(
                match page.kind {
                    crate::list_page::Kind::Zones => QuickRow::TimeZone,
                    crate::list_page::Kind::RomManager => QuickRow::RomManager,
                    _ => QuickRow::Network,
                },
                false,
            )
            .or(Some(0)),
            // The section number of the row that opened it (Roy 16-nov numbering).
            path: {
                use crate::list_page::Kind;
                let row = match page.kind {
                    Kind::Zones => Some(QuickRow::TimeZone),
                    Kind::RomManager => Some(QuickRow::RomManager),
                    Kind::Wps => Some(QuickRow::Wps),
                    Kind::Saved => Some(QuickRow::SavedNetworks),
                    Kind::Details => Some(QuickRow::ConnectedTo),
                    Kind::Name => Some(QuickRow::OtherNetwork),
                    _ => None,
                };
                row.and_then(slot_ui::book_row_number)
            },
            now,
            screen: page.screen(now),
            openness: page.openness(now),
            legend: page
                .legend()
                .and_then(|l| faces.extra.get(l as usize))
                .map(Vec::as_slice),
            icon_alpha: 1.0,
        };
        // The password being tried: a spinner where the WPS screen has its Wi-Fi sign, and a
        // check in its place once the password is taken. Both pop in on a spring.
        let since = page.checking_since();
        let view = slot_ui::SearchView {
            icon_alpha: if page.checking() { 0.0 } else { 1.0 },
            ..view
        };
        slot_ui::draw_label_search(self.canvas(), &view, out);
        let Some(at) = since else {
            return;
        };
        let a = page.openness(now);
        let (cx, cy) = (self.canvas().w / 2.0, slot_ui::SEARCH_ICON_MID);
        // The ink of the page round it: dark on a light wallpaper.
        let ink = view.ink.text;
        let secs = |from: Millis| now.saturating_sub(from) as f32 / 1000.0;
        let taken = page.taken().map(secs);
        // The spinner pops in, overshoots a touch and settles; taken, it is drawn in to its
        // middle as the check pops out of it.
        let grow = spring(secs(at));
        let gone = taken.map_or(0.0, |t| (t / SPIN_OUT_S).min(1.0));
        let scale = grow * (1.0 - 0.8 * gone);
        if gone < 1.0 && scale > 0.0 {
            slot_ui::draw_round_spinner(
                out,
                faces.disc,
                cx,
                cy,
                CHECK_SPIN_R * scale,
                CHECK_DOT * scale.clamp(0.5, 1.0),
                now,
                [ink[0], ink[1], ink[2], a * (secs(at) * 5.0).min(1.0) * (1.0 - gone)],
            );
        }
        if let Some(t) = taken {
            let t = t - CHECK_DELAY_S;
            if t > 0.0 {
                let pop = spring(t);
                slot_ui::draw_round_check(
                    out,
                    faces.disc,
                    cx,
                    cy,
                    CHECK_SIZE * pop,
                    CHECK_STROKE * pop.clamp(0.6, 1.1),
                    (t / CHECK_DRAW_S).min(1.0),
                    [ink[0], ink[1], ink[2], a],
                );
            }
        }
    }

    pub(super) fn open_list_page(&mut self, page: ListPage) {
        self.search_texts = None;
        self.list_page = Some(page);
    }

    /// The ROM Manager runs by itself while Wi-Fi is connected; this screen shows its PIN and address.
    pub(super) fn open_rom_manager(&mut self) {
        let _ = std::fs::remove_file("/tmp/gravy-manager-news");
        self.manager_changed = false;
        self.radio.wifi(WifiJob::RomManagerOn);
        let mut page = ListPage::rom_manager(self.now());
        // Already known while Wi-Fi stays connected: shown now, the real answer follows.
        if self.radio.home_connected() {
            if let Some(seen) = self.manager_seen.clone() {
                page.rom_manager_ready(Some(seen));
            }
        }
        page.version = self
            .root()
            .and_then(|r| std::fs::read_to_string(r.join("System/version.txt")).ok())
            .map(|v| v.trim().to_string())
            .unwrap_or_default();
        self.open_list_page(page);
    }

    /// Games added, renamed or deleted from the ROM Manager: the shelves are filled afresh,
    /// keeping recents and favorites that are still there.
    pub(super) fn rescan_games(&mut self) {
        let Some(root) = self.root.clone() else {
            return;
        };
        slot_store::tidy_game_names(&root);
        self.follow_renames(&root);
        let carts = scan(&root).unwrap_or_default();
        retain_headers(&carts);
        // A label sent from the ROM Manager: the cart on the shelf wears it now, not after a
        // restart. One whose file was written over is drawn again too.
        let labels: Vec<_> = carts
            .iter()
            .map(|c| {
                let rewritten = !crate::label_cache::fresh(&root, c);
                (c.rom.clone(), c.label.clone(), rewritten)
            })
            .collect();
        // A cart whose colour, finish, model or marker was picked on the Manager's page.
        let looks: std::collections::HashMap<_, _> =
            carts.iter().map(|c| (c.rom.clone(), (c.shell, c.marker))).collect();
        for (at, (_, carts)) in shelves_of(carts).into_iter().enumerate() {
            if self.shelves[at].0.platform().is_some() {
                self.restock(at, carts.carts);
            }
        }
        let mut restyled: Vec<PathBuf> = Vec::new();
        for cart in self.shelves.iter().flat_map(|(_, s)| &s.carts) {
            let changed = looks.get(&cart.rom).is_some_and(|look| *look != (cart.shell, cart.marker));
            if changed && !restyled.contains(&cart.rom) {
                restyled.push(cart.rom.clone());
            }
        }
        for rom in restyled {
            let (shell, marker) = looks[&rom];
            self.restyle(&rom, shell, marker);
        }
        for (rom, label, rewritten) in labels {
            for (_, shelf) in &mut self.shelves {
                for index in 0..shelf.carts.len() {
                    let cart = &mut shelf.carts[index];
                    if cart.rom != rom || (cart.label == label && !rewritten) {
                        continue;
                    }
                    cart.label = label.clone();
                    self.orphaned.extend(shelf.take_face(index));
                    self.orphaned.extend(shelf.take_interior(index));
                }
            }
        }
        self.restock_recents();
        self.restock_favorites();
        self.restock_deck();
        self.note_seen();
        self.games_rev += 1;
    }

    pub fn games_rev(&self) -> u64 {
        self.games_rev
    }

    /// The GRAVY Manager journals each rename as "PLATFORM\told\tnew" (a deleted game: "PLATFORM\told\t"); recents,
    /// favorites and the cart in the slot follow the game to its new name.
    pub(super) fn follow_renames(&mut self, root: &Path) {
        let journal = root.join("Config/.renamed");
        let Ok(text) = std::fs::read_to_string(&journal) else {
            return;
        };
        for line in text.lines() {
            let mut parts = line.split('\t');
            let (Some(dir), Some(old), Some(new)) = (parts.next(), parts.next(), parts.next())
            else {
                continue;
            };
            let Some(platform) = Platform::ALL.into_iter().find(|p| p.dir_name() == dir) else {
                continue;
            };
            let state = &mut self.state;
            // A deleted game (no new name): it leaves recents, favorites, the deck and the slot.
            if new.is_empty() {
                state.recents.retain(|r| !(r.platform == platform && r.stem == old));
                state.favorites.retain(|r| !(r.platform == platform && r.stem == old));
                state.deck.retain(|r| !(r.platform == platform && r.stem == old));
                if state.shelf_cart.as_ref().is_some_and(|r| r.platform == platform && r.stem == old) {
                    state.shelf_cart = None;
                }
                if state.cart_platform == Some(platform) && state.cart.as_deref() == Some(old) {
                    state.cart = None;
                    state.cart_platform = None;
                }
                self.wear.forget(&slot_store::wear::key(platform, old));
                continue;
            }
            for r in state
                .recents
                .iter_mut()
                .chain(state.favorites.iter_mut())
                .chain(state.deck.iter_mut())
                .chain(state.shelf_cart.iter_mut())
            {
                if r.platform == platform && r.stem == old {
                    r.stem = new.to_string();
                }
            }
            if state.cart_platform == Some(platform) && state.cart.as_deref() == Some(old) {
                state.cart = Some(new.to_string());
            }
            self.wear.rename(&slot_store::wear::key(platform, old), &slot_store::wear::key(platform, new));
        }
        self.persist();
        let _ = std::fs::remove_file(&journal);
    }

    /// A GRAVY Manager update: the start script swaps System.new in on a restart, and keeps
    /// the old System until this one reaches the shelf and clears its .trial.
    pub(super) fn update_timers(&mut self) {
        let Some(root) = self.root.clone() else {
            return;
        };
        // Started well once the shelf shows, or a game resumed straight from boot (Roy).
        if self.on_trial && matches!(self.phase, Phase::Shelf | Phase::Playing { .. }) {
            self.on_trial = false;
            let _ = std::fs::remove_file(root.join("System/.trial"));
        }
        if !self.rom_manager_open() {
            return;
        }
        self.manager_news();
        if self.manager_rescan && matches!(self.phase, Phase::Shelf) {
            self.manager_rescan = false;
            self.rescan_games();
        }
        // A BaseOS update file is on the card root: BaseOS installs it as the console starts.
        if root.join(".baseos-install").is_file() {
            let _ = std::fs::remove_file(root.join(".baseos-install"));
            self.begin_restart();
            return;
        }
        let new = root.join("System.new");
        if !new.join(".complete").is_file() {
            return;
        }
        // The start script swaps it in only while .install is there, so it stays.
        if new.join(".install").is_file() {
            self.begin_restart();
            return;
        }
        let version = std::fs::read_to_string(new.join("version.txt")).unwrap_or_default();
        let fresh = self.list_page.as_mut().is_some_and(|p| p.rom_manager_update(version.trim()));
        if fresh {
            self.hud.toast(Toast::UpdateReady, self.now());
        }
    }

    /// What GRAVY Manager's web page just did, said on the console as a toast (Roy). The
    /// web server (slot-services web.rs NEWS) writes one word a line.
    pub(super) fn manager_news(&mut self) {
        const NEWS: &str = "/tmp/gravy-manager-news";
        let Ok(text) = std::fs::read_to_string(NEWS) else {
            return;
        };
        let _ = std::fs::remove_file(NEWS);
        let words: Vec<&str> = text.lines().map(str::trim).filter(|w| !w.is_empty()).collect();
        self.manager_changed |= !words.is_empty();
        // Games or labels changed: the shelves refill now, not when the Manager page closes.
        if words.iter().any(|w| matches!(*w, "game" | "label" | "gamedeleted" | "discdeleted" | "biosdeleted" | "renamed" | "cart")) {
            self.manager_rescan = true;
        }
        // The Deck or the favourites were changed on the page: read them again.
        if words.contains(&"lists") {
            if let Some(root) = self.root.clone() {
                slot_store::reload_lists(&root, &mut self.state);
                self.restock_favorites();
                self.restock_deck();
            }
        }
        let games = words.iter().filter(|w| **w == "game").count();
        // A failure outranks the rest; several games in one go read as one toast.
        let toast = if words.contains(&"failed") {
            Toast::UploadFailed
        } else if games > 1 {
            Toast::GamesAdded
        } else {
            match words.last().copied() {
                Some("game") => Toast::GameAdded,
                Some("bios") => Toast::BiosAdded,
                Some("wallpaper") => Toast::WallpaperAdded,
                Some("label") => Toast::LabelAdded,
                Some("gamedeleted") => Toast::GameDeleted,
                Some("discdeleted") => Toast::DiscDeleted,
                Some("biosdeleted") => Toast::BiosDeleted,
                // A rename says nothing on the console (Roy); the shelf still refills.
                Some("renamed") => return,
                _ => return,
            }
        };
        self.hud.toast(toast, self.now());
    }

    /// Add Network, My Networks and WPS want Home Wi-Fi on: it is switched on for them.
    pub(super) fn wifi_page(&mut self, row: QuickRow) {
        if !self.state.home_wifi_enabled {
            self.wifi_on_at = self.now();
            self.state.home_wifi_enabled = true;
            self.radio.ask(RadioJob::Home(true));
            self.radio.ask(RadioJob::Time(self.state.auto_time));
            self.persist();
        }
        let now = self.now();
        match row {
            QuickRow::AddNetwork => {
                self.radio.wifi(WifiJob::Scan);
                self.open_list_page(ListPage::nearby(now));
            }
            QuickRow::SavedNetworks => {
                let names = self
                    .root
                    .as_deref()
                    .map(slot_store::wifi::read)
                    .unwrap_or_default()
                    .into_iter()
                    .map(|n| n.ssid)
                    .collect();
                let current = self.radio.home_ssid();
                self.open_list_page(ListPage::saved(names, current.as_deref(), now));
            }
            _ => {
                self.radio.wifi(WifiJob::WpsStart);
                self.wps_poll_at = now + 1000;
                self.open_list_page(ListPage::wps(now));
            }
        }
    }

    /// The joined network's details, the cursor on Forget, its one row that does something.
    pub(super) fn open_network_details(&mut self) {
        if self.home_network().is_some() && self.joining.is_none() {
            self.address = local_address();
            self.phase = Phase::QuickMenu {
                row: QuickRow::NetForget,
            };
        }
    }

    /// A network nearby chosen: a saved or open one joins at once, any other asks its password.
    pub(super) fn choose_nearby(&mut self, row: QuickRow) {
        let Some(seen) = row.nearby_slot().and_then(|k| self.nearby.get(k)).cloned() else {
            return;
        };
        let saved = self
            .root
            .as_deref()
            .map(slot_store::wifi::read)
            .unwrap_or_default()
            .into_iter()
            .find(|n| n.ssid == seen.ssid);
        match (saved, seen.secure) {
            (Some(n), _) => self.join_now(n.ssid, n.password),
            (None, false) => self.join_now(seen.ssid, None),
            (None, true) => {
                let now = self.now();
                self.open_list_page(ListPage::password(seen.ssid, now));
            }
        }
    }

    /// Put `ssid` first on the card and join it; its row on the Network page says Connecting.
    pub(super) fn join_now(&mut self, ssid: String, password: Option<String>) {
        let now = self.now();
        if !self.save_network(&ssid, password) {
            return;
        }
        self.nearby.retain(|n| n.ssid != ssid);
        self.joining = Some(Join::Connecting {
            ssid,
            until: now + JOIN_MS,
        });
        self.phase = Phase::QuickMenu {
            row: QuickRow::ConnectedTo,
        };
    }

    /// Writes `ssid` first in the card's networks and has the service join afresh.
    pub(super) fn save_network(&mut self, ssid: &str, password: Option<String>) -> bool {
        let now = self.now();
        let Some(root) = self.root.clone() else {
            return false;
        };
        let saved = slot_store::wifi::Saved {
            ssid: ssid.to_owned(),
            password,
        };
        match slot_store::wifi::add(&root, saved) {
            Ok(()) => {
                self.radio.wifi(WifiJob::Reload);
                self.radio.fast_status(true);
                true
            }
            Err(e) => {
                eprintln!("slot: wifi add: {e}");
                self.hud.toast(Toast::CardUnwritable, now);
                false
            }
        }
    }

    /// Forget This Network: off the card, and back to the Network page.
    pub(super) fn forget_joined(&mut self) {
        let now = self.now();
        if let (Some(ssid), Some(root)) = (self.home_network(), self.root.clone()) {
            match slot_store::wifi::forget(&root, &ssid) {
                Ok(()) => {
                    self.radio.wifi(WifiJob::Reload);
                    self.hud.toast(Toast::WifiForgotten, now);
                    self.wifi_on_at = now;
                }
                Err(e) => eprintln!("slot: wifi forget: {e}"),
            }
        }
        self.phase = Phase::QuickMenu {
            row: QuickRow::ConnectedTo,
        };
    }

    /// What the joined network's row says, and the name it shows when there is one.
    pub fn joined(&self) -> (Option<String>, slot_ui::Joined) {
        use slot_ui::Joined;
        if let Some(j) = &self.joining {
            return (Some(j.ssid().to_owned()), Joined::Connecting);
        }
        if let Some(name) = self.home_network() {
            return (Some(name), Joined::Connected);
        }
        let p = self.radio.home_progress();
        let busy = matches!(
            p.state.as_str(),
            "AUTHENTICATING" | "ASSOCIATING" | "ASSOCIATED" | "4WAY_HANDSHAKE" | "GROUP_HANDSHAKE"
                | "COMPLETED"
        );
        if busy || self.now().saturating_sub(self.wifi_on_at) < SEARCH_MS {
            (None, Joined::Searching)
        } else {
            (None, Joined::NotConnected)
        }
    }

    /// The joined network as the last scan heard it.
    pub(super) fn joined_seen(&self) -> Option<&Seen> {
        let name = self.home_network()?;
        self.heard.iter().find(|s| s.ssid == name)
    }

    /// The words the Network page and the details need made into faces.
    pub fn network_words(&self) -> NetworkWords {
        let (name, joined) = self.joined();
        let label = match (name, joined) {
            (Some(n), _) => n,
            (None, slot_ui::Joined::Searching) => "SEARCHING".into(),
            (None, _) => "NOT CONNECTED".into(),
        };
        let mut texts = Vec::new();
        if joined == slot_ui::Joined::Connecting {
            texts.push((QuickRow::ConnectedTo, "Connecting".to_owned()));
        }
        texts.push((QuickRow::NightFrom, minutes_text(self.state.night_from, self.state.clock_24h)));
        texts.push((QuickRow::NightTo, minutes_text(self.state.night_to, self.state.clock_24h)));
        let mut title = None;
        if joined == slot_ui::Joined::Connected {
            let seen = self.joined_seen();
            texts.push((QuickRow::NetStatus, label.clone()));
            texts.push((
                QuickRow::NetSignal,
                seen.map_or("—", |s| crate::list_page::strength(s.signal)).to_owned(),
            ));
            texts.push((
                QuickRow::NetSecurity,
                seen.map_or("—", |s| if s.secure { "Secured" } else { "Open" })
                    .to_owned(),
            ));
            texts.push((
                QuickRow::NetAddress,
                self.address.clone().unwrap_or_else(|| "—".to_owned()),
            ));
            title = Some(label.clone());
        }
        // Bluetooth: each device's own name, and whether it is connected.
        let (mine, other) = self.bt_split();
        let mut names = Vec::new();
        for (k, d) in mine.iter().enumerate() {
            names.push((QuickRow::BT_MINE[k], d.name.clone()));
            texts.push((
                QuickRow::BT_MINE[k],
                if d.connected { "Connected" } else { "Not Connected" }.to_owned(),
            ));
        }
        for (k, d) in other.iter().enumerate() {
            names.push((QuickRow::BT_OTHER[k], d.name.clone()));
        }
        for (k, n) in self.mine.iter().enumerate() {
            names.push((QuickRow::MINE[k], n.clone()));
        }
        NetworkWords {
            label,
            names,
            nearby: self
                .nearby
                .iter()
                .map(|n| (n.ssid.clone(), n.secure, bars(n.signal)))
                .collect(),
            texts,
            title,
        }
    }

    pub fn set_network_faces(
        &mut self,
        nearby: Vec<slot_ui::NearbyRow>,
        texts: Vec<(QuickRow, [(TexId, u32, u32); 2])>,
        names: Vec<(QuickRow, [(TexId, u32, u32); 2])>,
        title: Option<(TexId, u32, u32)>,
    ) {
        self.quick_names = names;
        self.quick_nearby = nearby;
        self.quick_texts = texts;
        self.quick_title = title;
    }

    /// A scan heard `seen`: the rows keep their order, gone ones leave, new ones join the end,
    /// and the cursor stays on the network it was on.
    pub(super) fn heard_nearby(&mut self, seen: Vec<Seen>) {
        let skip = [self.home_network(), self.joining.as_ref().map(|j| j.ssid().to_owned())];
        let skipped = |s: &Seen| skip.iter().flatten().any(|n| *n == s.ssid) || self.mine.contains(&s.ssid);
        let mut rows: Vec<Seen> = self
            .nearby
            .iter()
            .filter_map(|old| seen.iter().find(|s| s.ssid == old.ssid).cloned())
            .filter(|s| !skipped(s))
            .collect();
        for s in &seen {
            if !skipped(s) && !rows.iter().any(|r| r.ssid == s.ssid) {
                rows.push(s.clone());
            }
        }
        rows.truncate(QuickRow::NEARBY.len());
        if let Phase::QuickMenu { row } = self.phase {
            if let Some(k) = row.nearby_slot() {
                let was = self.nearby.get(k).map(|s| s.ssid.clone());
                let row = was
                    .and_then(|n| rows.iter().position(|r| r.ssid == n))
                    .map_or(QuickRow::OtherNetwork, |k| QuickRow::NEARBY[k]);
                self.phase = Phase::QuickMenu { row };
            }
        }
        self.nearby = rows;
        self.heard = seen;
    }

    pub(super) fn open_zones(&mut self) {
        let utc = self.utc_secs();
        let here = self.time_zone().city();
        let rows: Vec<(String, String)> = slot_store::ZONES
            .iter()
            .map(|z| {
                let off = slot_ui::TimeZone::City(z).offset_at(utc);
                let sign = if off < 0 { "−" } else { "+" };
                let text = match off {
                    0 => "UTC".to_owned(),
                    m if m % 60 == 0 => format!("UTC{sign}{}", m.abs() / 60),
                    m => format!("UTC{sign}{}:{:02}", m.abs() / 60, m.abs() % 60),
                };
                (z.name.to_owned(), text)
            })
            .collect();
        let at = slot_store::ZONES
            .iter()
            .position(|z| Some(z.name) == here)
            .unwrap_or(9);
        let now = self.now();
        self.open_list_page(ListPage::zones(rows, at, now));
    }

    pub(super) fn list_page_input(&mut self, action: Action) {
        use label_search::Press;
        let press = match action {
            Action::GbaDown(Btn::Left) | Action::ShelfLeft => Press::Left,
            Action::GbaDown(Btn::Right) | Action::ShelfRight => Press::Right,
            Action::GbaDown(Btn::Up) => Press::Up,
            Action::GbaDown(Btn::Down) => Press::Down,
            Action::GbaDown(Btn::A) => Press::Choose,
            Action::GbaDown(Btn::B) => Press::Back,
            Action::GbaDown(Btn::X) => Press::Clear,
            Action::GbaDown(Btn::Y) => Press::Space,
            Action::GbaDown(Btn::Select) => Press::Shift,
            Action::GbaDown(Btn::L1) => Press::CaretLeft,
            Action::GbaDown(Btn::R1) => Press::CaretRight,
            Action::GbaDown(Btn::Start) => Press::Search,
            Action::QuickMenu => Press::Exit,
            _ => return,
        };
        let now = self.now();
        // MENU closes the manual itself, not only this page (Roy 16-nov).
        if action == Action::QuickMenu && matches!(self.phase, Phase::QuickMenu { .. }) {
            self.phase = Phase::Shelf;
        }
        let Some(page) = &mut self.list_page else {
            return;
        };
        match page.press(press, now) {
            list_page::Step::None | list_page::Step::Close => {}
            list_page::Step::Scan => self.radio.wifi(WifiJob::Scan),
            list_page::Step::WpsStop => self.radio.wifi(WifiJob::WpsStop),
            list_page::Step::RomManagerStop => {
                self.radio.wifi(WifiJob::RomManagerOff);
                // Only when the web page changed something: nothing to fill otherwise, and the
                // screen closes at once.
                if std::mem::take(&mut self.manager_changed) {
                    self.rescan_games();
                }
                // Filling the shelves can take a while: the manual stays open as it was, it
                // does not open again on its cover (Roy 22-nov).
                slot_ui::book_keep_open();
            }
            list_page::Step::Zone(city) => {
                self.state.time_zone = slot_store::zone_named(&city).map(|z| z.name);
                tell_libc_the_zone(self.time_zone());
                self.persist();
            }
            list_page::Step::Forget(ssid) => {
                if let Some(root) = self.root.clone() {
                    match slot_store::wifi::forget(&root, &ssid) {
                        Ok(()) => {
                            self.radio.wifi(WifiJob::Reload);
                            self.hud.toast(Toast::WifiForgotten, now);
                        }
                        Err(e) => eprintln!("slot: wifi forget: {e}"),
                    }
                }
            }
            list_page::Step::Join { ssid, password } => {
                if password
                    .as_deref()
                    .is_some_and(|p| !slot_store::wifi::password_ok(p))
                {
                    let ascii = password.as_deref().is_some_and(|p| p.is_ascii());
                    let why = if ascii { Toast::PasswordLength } else { Toast::PasswordMarks };
                    self.hud.toast(why, now);
                    if let Some(p) = &mut self.list_page {
                        p.wrong_password();
                    }
                    return;
                }
                if self.save_network(&ssid, password) {
                    self.nearby.retain(|n| n.ssid != ssid);
                    self.joining = Some(Join::Checking {
                        ssid,
                        until: now + JOIN_MS,
                    });
                }
            }
            list_page::Step::JoinSaved(ssid) => {
                let password = self
                    .root
                    .as_deref()
                    .map(slot_store::wifi::read)
                    .unwrap_or_default()
                    .into_iter()
                    .find(|n| n.ssid == ssid)
                    .and_then(|n| n.password);
                self.join_now(ssid, password);
            }
            list_page::Step::CancelJoin(ssid) => {
                self.joining = None;
                self.radio.fast_status(false);
                self.drop_network(&ssid);
            }
        }
    }

    /// The service's answers, WPS asked after, and a network just added watched until it is
    /// joined or given up on.
    pub(super) fn wifi_timers(&mut self, now: Millis) {
        // Wi-Fi gone: the remembered address may be stale on return.
        if !self.radio.home_connected() {
            self.manager_seen = None;
            self.manager_prefetched = false;
        } else if self.manager_seen.is_none() && !self.manager_prefetched && !self.rom_manager_open() {
            // Address and PIN are fetched once Wi-Fi is up, so the screen shows them at once.
            self.manager_prefetched = true;
            self.radio.wifi(WifiJob::RomManagerOn);
            self.radio.wifi(WifiJob::RomManagerOff);
        }
        while let Some(answer) = self.radio.wifi_answer() {
            let current = self.radio.home_ssid();
            match answer {
                WifiAnswer::Scanned(seen) => match &mut self.list_page {
                    Some(p) if p.kind == list_page::Kind::Nearby => {
                        p.scanned(seen, current.as_deref())
                    }
                    _ => {
                        if let Some(seen) = seen {
                            self.heard_nearby(seen);
                        }
                    }
                },
                WifiAnswer::WpsWaiting(secs) => {
                    if let Some(p) = &mut self.list_page {
                        p.wps_waiting(secs);
                    }
                }
                WifiAnswer::WpsDone(ssid) => {
                    if let Some(p) = &mut self.list_page {
                        p.close(now);
                    }
                    self.joining = Some(Join::Connecting {
                        ssid,
                        until: now + JOIN_MS,
                    });
                    self.radio.fast_status(true);
                }
                WifiAnswer::RomManager(page) => {
                    self.manager_seen = page.clone();
                    if let Some(p) = &mut self.list_page {
                        p.rom_manager_ready(page);
                    }
                }
                WifiAnswer::WpsFailed => {
                    if let Some(p) = &mut self.list_page {
                        p.close(now);
                    }
                    self.hud.toast(Toast::WpsFailed, now);
                }
            }
        }
        let wps_open = self
            .list_page
            .as_ref()
            .is_some_and(|p| p.kind == list_page::Kind::Wps && !p.closing());
        if wps_open && now >= self.wps_poll_at {
            self.wps_poll_at = now + 1000;
            self.radio.wifi(WifiJob::WpsPoll);
        }
        if now >= self.update_poll_at {
            self.update_poll_at = now + 1000;
            self.update_timers();
        }
        self.follow_join(now);
        self.follow_bt(now);
        if matches!(self.phase, Phase::QuickMenu { row } if row.page() == QuickRow::NETWORK) {
            self.refresh_mine();
        }
        // The Network page looks around while it is open.
        let on_network = matches!(self.phase, Phase::QuickMenu { row } if row.page() == QuickRow::NETWORK);
        if !on_network {
            self.nearby_scan_at = 0;
        } else if self.state.home_wifi_enabled
            && self.list_page.is_none()
            && now >= self.nearby_scan_at
        {
            self.nearby_scan_at = now + SCAN_MS;
            self.radio.wifi(WifiJob::Scan);
        }
    }

    /// A network chosen, followed: its password tried, then an address waited for.
    pub(super) fn follow_join(&mut self, now: Millis) {
        let Some(join) = self.joining.clone() else {
            return;
        };
        let p = self.radio.home_progress();
        let ssid = join.ssid().to_owned();
        let on = self.radio.home_ssid().as_deref() == Some(ssid.as_str());
        let wrong = p.wrong.as_deref() == Some(ssid.as_str());
        let checking = self
            .list_page
            .as_mut()
            .filter(|l| l.trying() == Some(ssid.as_str()));
        match join {
            Join::Checking { until, .. } => {
                let taken = on || (p.trying.as_deref() == Some(ssid.as_str()) && p.state == "COMPLETED");
                if wrong {
                    // Turned down: off the card again, and the page asks for it once more.
                    match checking {
                        Some(page) => page.wrong_password(),
                        None => self.hud.toast(Toast::WrongPassword, now),
                    }
                    self.joining = None;
                    self.radio.fast_status(false);
                    self.drop_network(&ssid);
                } else if taken {
                    // The password was right: a check on the page first, then back to the
                    // Network page, where the row says the rest.
                    match checking {
                        Some(page) => match page.taken() {
                            None => {
                                page.password_taken(now);
                                return;
                            }
                            Some(at) if now < at + TAKEN_MS => return,
                            Some(_) => {
                                page.close(now);
                            }
                        },
                        None => {}
                    }
                    self.joining = Some(Join::Connecting {
                        ssid,
                        until: now + JOIN_MS,
                    });
                    self.phase = Phase::QuickMenu {
                        row: QuickRow::ConnectedTo,
                    };
                } else if now >= until {
                    match checking {
                        Some(page) => page.could_not_connect(),
                        None => self.hud.toast(Toast::WifiFailed, now),
                    }
                    self.joining = None;
                    self.radio.fast_status(false);
                }
            }
            Join::Connecting { until, .. } => {
                let on_page = matches!(self.phase, Phase::QuickMenu { row } if row.page() == QuickRow::NETWORK);
                if on {
                    self.joining = None;
                    self.radio.fast_status(false);
                    // On the Network page its row says so; elsewhere the bar does.
                    if !on_page {
                        self.hud.toast(Toast::WifiConnected, now);
                        self.hud.toast(Toast::ManagerOn, now);
                    }
                } else if wrong {
                    self.joining = None;
                    self.radio.fast_status(false);
                    self.hud.toast(Toast::WrongPassword, now);
                } else if now >= until {
                    self.joining = None;
                    self.radio.fast_status(false);
                    self.hud.toast(Toast::WifiFailed, now);
                }
            }
        }
    }

    /// Takes a network off the card again, a password turned down or a try called off.
    pub(super) fn drop_network(&mut self, ssid: &str) {
        if let Some(root) = self.root.clone() {
            if slot_store::wifi::forget(&root, ssid).is_ok() {
                self.radio.wifi(WifiJob::Reload);
            }
        }
    }

    /// The versions the label tab asked for came back, each with its thumbnail and caption
    /// uploaded; None when they could not be looked for. The first is shown at once.
    #[allow(clippy::type_complexity)]
    pub fn versions_found(
        &mut self,
        rom: &Path,
        found: Option<Vec<(std::path::PathBuf, (TexId, u32, u32), (TexId, u32))>>,
    ) {
        let Some(picker) = self.shell_picker.as_mut().filter(|p| p.rom == rom) else {
            return;
        };
        let count = found.as_ref().map(Vec::len);
        picker.found(count);
        let auto = std::mem::take(&mut self.versions_auto);
        match count {
            Some(0) if auto => {}
            Some(0) => self.hud.toast(Toast::NoLabelFound, self.now()),
            None => self.hud.toast(self.failed_toast(), self.now()),
            _ => {}
        }
        self.version_all = found.unwrap_or_default();
        self.offer_versions(rom);
    }

    /// An SNES cart's label is made for one shape: the wide PAL and Super Famicom sticker,
    /// or the taller American one. Whether this one fits the shape picked; any other cart's
    /// label fits.
    pub(super) fn label_fits(&self, label: &Path) -> bool {
        let pal = self.shell_picker.as_ref().and_then(|p| p.snes_pal());
        match (pal, slot_ui::is_wide_snes_label(label)) {
            (Some(pal), Some(wide)) => pal == wide,
            _ => true,
        }
    }

    /// The versions found that fit the cart's shape are the ones the label tab offers, and
    /// when the label the cart wears does not fit, the first of them is shown on it.
    pub(super) fn offer_versions(&mut self, rom: &Path) {
        let fits: Vec<_> = self
            .version_all
            .iter()
            .filter(|v| self.label_fits(&v.0))
            .cloned()
            .collect();
        let worn_fits = self.label_was.as_deref().is_none_or(|l| self.label_fits(l));
        self.version_paths = fits.iter().map(|v| v.0.clone()).collect();
        self.version_thumbs = fits.iter().map(|v| v.1).collect();
        self.version_captions = fits.iter().map(|v| v.2).collect();
        let Some(picker) = self.shell_picker.as_mut().filter(|p| p.rom == rom) else {
            return;
        };
        let sizes: Vec<(u32, u32)> = self.version_thumbs.iter().map(|t| (t.1, t.2)).collect();
        picker.set_label_lines(slot_ui::label_lines(&sizes));
        let was = picker.version();
        let shown = picker.refound(fits.len(), !worn_fits);
        match shown.and_then(|i| self.version_paths.get(i).cloned()) {
            Some(path) => self.relabel(rom, Some(path)),
            None if was.is_some() => self.relabel(rom, self.label_was.clone()),
            None => {}
        }
    }

    /// An SNES cart's shape was picked anew: the label's versions are offered again for it,
    /// looked up first when they were not yet and the label worn does not fit.
    pub(super) fn fit_versions(&mut self, rom: &Path) {
        let Some(picker) = &self.shell_picker else {
            return;
        };
        if picker.snes_pal().is_none() {
            return;
        }
        let worn_fits = self.label_was.as_deref().is_none_or(|l| self.label_fits(l));
        match picker.versions() {
            shell_picker::Versions::Unasked if !worn_fits && self.home_wifi_on() => {
                if let Some(picker) = &mut self.shell_picker {
                    picker.look_up_versions();
                }
                self.ask_versions(rom);
            }
            shell_picker::Versions::Found(_) | shell_picker::Versions::Missing => {
                self.offer_versions(rom)
            }
            _ => {}
        }
    }

    /// Draw every shelf's copy of a cart again in another shell or marker.
    pub(super) fn restyle(
        &mut self,
        rom: &Path,
        choice: Option<slot_store::ShellChoice>,
        marker: Option<[u8; 3]>,
    ) {
        for (_, shelf) in &mut self.shelves {
            for index in 0..shelf.carts.len() {
                let cart = &mut shelf.carts[index];
                if cart.rom != rom || (cart.shell == choice && cart.marker == marker) {
                    continue;
                }
                cart.shell = choice;
                cart.marker = marker;
                shelf.restyled(index);
                self.orphaned.extend(shelf.take_face(index));
                self.orphaned.extend(shelf.take_interior(index));
            }
        }
    }

    /// Y, then A, in the studio: the cart's label file goes, its title is written in marker,
    /// and no label is fetched for it again until one is picked from the label's tab.
    pub(super) fn remove_label(&mut self, rom: &Path) {
        let (Some(root), Some(path)) = (self.root.clone(), self.label_was.clone()) else {
            return;
        };
        let Some(cart) = self.shelf().carts.iter().find(|c| c.rom == rom).cloned() else {
            return;
        };
        if let Err(e) = std::fs::remove_file(&path) {
            eprintln!("slot: labels: could not remove {}: {e}", path.display());
            return;
        }
        slot_store::note_label_removed(&root, cart.platform, &cart.stem);
        self.label_was = None;
        self.relabel(rom, None);
    }

    pub fn take_label_ask(&mut self) -> Option<Cart> {
        self.label_ask.take()
    }

    /// The fetch the shell picker asked for came back: Some(found) or None when it failed
    /// for want of a connection.
    pub fn label_fetched(&mut self, rom: &Path, found: Option<bool>) {
        let toast = match found {
            Some(true) => Toast::LabelDownloaded,
            Some(false) => Toast::NoLabelFound,
            None => self.failed_toast(),
        };
        self.hud.toast(toast, self.now());
        if let Some(picker) = &mut self.shell_picker {
            if picker.rom == rom {
                picker.fetched(found);
            }
        }
    }
}
