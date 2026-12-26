use super::*;

impl App {
    /// GRAVY Manager left a RetroAchievements login on the card.
    pub(super) fn ra_login(&self) -> bool {
        #[cfg(feature = "retroachievements")]
        {
            self.root.as_deref().is_some_and(|r| crate::ra::read_login(r).is_some())
        }
        #[cfg(not(feature = "retroachievements"))]
        {
            false
        }
    }

    /// This build has RetroAchievements at all.
    pub(super) fn ra_capable() -> bool {
        cfg!(feature = "retroachievements")
    }

    /// RetroAchievements counts for the playing game.
    pub(super) fn ra_on() -> bool {
        #[cfg(feature = "retroachievements")]
        {
            crate::ra::active()
        }
        #[cfg(not(feature = "retroachievements"))]
        {
            false
        }
    }

    /// The chosen card, whether its detail shows, and whether the picture needs drawing again.
    pub fn ra_view(&self) -> Option<(usize, usize, bool)> {
        self.ra_view
    }

    pub fn ra_playing_on(&self) -> bool {
        Self::ra_on()
    }

    pub fn ra_button_chosen(&self) -> bool {
        self.in_game_menu == Some(QuickRow::Achievements)
    }

    pub fn ra_button(&self) -> Option<(TexId, u32, u32)> {
        self.ra_button
    }

    pub fn set_ra_button(&mut self, t: (TexId, u32, u32)) {
        self.ra_button = Some(t);
    }

    /// The achievements of this game are still being fetched (login, set): the button shows
    /// a spinner until the list is there or RetroAchievements has answered no.
    pub(super) fn ach_loading(&self) -> bool {
        #[cfg(feature = "retroachievements")]
        {
            use slot_achievements::State;
            if Self::ra_paused() {
                return false;
            }
            let st = crate::ra::STATUS.lock().unwrap();
            st.list.is_empty() && st.info.as_ref().is_some_and(|i| matches!(i.state, State::LoggingIn | State::LoggedIn | State::Loading))
        }
        #[cfg(not(feature = "retroachievements"))]
        {
            false
        }
    }

    /// Achievements wait while cheats are on.
    pub fn ra_paused() -> bool {
        #[cfg(feature = "retroachievements")]
        {
            crate::ra::CHEATS.load(std::sync::atomic::Ordering::Relaxed)
        }
        #[cfg(not(feature = "retroachievements"))]
        {
            false
        }
    }

    /// An unlock bar is still on screen.
    pub fn ra_toast_busy(&self) -> bool {
        self.ra_toast_at.is_some_and(|at| self.now().saturating_sub(at) < RA_TOAST_MS)
    }

    /// Show an unlock: a tab drawn into the game picture at the console's own pixels.
    pub fn show_ra_unlock(&mut self, title: String) {
        self.ra_unlock = Some(title);
        self.ra_toast_at = Some(self.now());
        self.buzz(Buzz::Achievement);
    }

    /// The tab drops in with a little overshoot, waits, and slides back up: how far down it is.
    pub(super) fn ra_unlock_down(&self) -> Option<f32> {
        Self::tab_down(self.now().saturating_sub(self.ra_toast_at?), RA_TOAST_MS)
    }

    pub(super) fn tab_down(t: Millis, total: Millis) -> Option<f32> {
        if t >= total {
            return None;
        }
        let ease_back = |x: f32| {
            let (c1, c3) = (1.70158, 2.70158);
            1.0 + c3 * (x - 1.0).powi(3) + c1 * (x - 1.0).powi(2)
        };
        Some(match t {
            t if t < 320 => ease_back(t as f32 / 320.0),
            t if t > total - 260 => 1.0 - ((t - (total - 260)) as f32 / 260.0).powi(2),
            _ => 1.0,
        })
    }

    /// The picture shape was switched in play: a tab with its name drops into the picture.
    pub(super) fn show_ratio_note(&mut self, text: &str) {
        self.ratio_note = Some((text.to_string(), self.now()));
    }

    /// What the console draws over its own picture while playing: the unlock's tab and the
    /// struck trophy while cheats keep RetroAchievements waiting. None with a menu over it.
    pub fn show_fps(&self) -> bool {
        self.state.show_fps
    }

    /// The tab for a toast or a switched picture shape, and how far it is down.
    pub fn console_note(&self) -> Option<(String, f32)> {
        let said = self.hud.said_at().filter(|(t, _)| *t != Toast::Achievement).map(|(t, at)| (t.text().to_uppercase(), at));
        self.ratio_note.iter().cloned().chain(said).max_by_key(|(_, at)| *at).and_then(|(t, at)| {
            Self::tab_down(self.now().saturating_sub(at), RATIO_NOTE_MS).map(|d| (t, d))
        })
    }

    /// Whether the console paints toasts into the picture (also over its own menu).
    pub fn toast_in_picture(&self) -> bool {
        matches!(self.phase, Phase::Playing { .. })
            && self.screen >= 1.0
            && !self.shot_pending
            && (self.console_marks().is_some() || self.screen_menu().is_some())
    }

    pub fn console_marks(&self) -> Option<(slot_ui::ConsoleLook, Option<(String, f32)>, bool, Option<(String, f32)>)> {
        if !matches!(self.phase, Phase::Playing { .. })
            || self.screen < 1.0
            || self.in_game_menu_shown().is_some()
            || self.game_menu.is_some()
            || self.shot_pending
        {
            return None;
        }
        let unlock = self.ra_unlock_down().and_then(|d| self.ra_unlock.clone().map(|t| (t, d)));
        let off = self.cheat_icon_shown();
        let note = self.console_note();
        (unlock.is_some() || off || note.is_some() || self.state.show_fps || self.console_speed().is_some())
            .then(|| (self.console_look(), unlock, off, note))
    }

    /// Fast-forward (0 off, 1 held, 2 latched) and the rewind fill, drawn as the console's marks.
    pub fn console_speed(&self) -> Option<(u8, Option<u8>)> {
        let ff = match self.hud.ff() {
            FfState::Off => 0,
            FfState::Held => 1,
            FfState::Latched => 2,
        };
        let rw = self.hud.rewind_fill();
        (ff > 0 || rw.is_some()).then_some((ff, rw))
    }

    pub fn ra_take_dirty(&mut self) -> bool {
        std::mem::take(&mut self.ra_dirty)
    }

    pub fn set_ra_tex(&mut self, tex: (TexId, u32, u32)) {
        self.ra_tex = Some(tex);
    }

    pub fn ra_tex(&self) -> Option<(TexId, u32, u32)> {
        self.ra_tex
    }

    pub(super) fn ra_input(&mut self, action: Action) {
        let Some((page, sel, detail)) = self.ra_view else {
            return;
        };
        // The cover and the black back: the manual opens on its cover; arrows and A turn on,
        // and past the last page comes the back, then round to the cover again (Roy 22-nov).
        if self.ra_cover > 0 {
            let total: usize = {
                #[cfg(feature = "retroachievements")]
                {
                    crate::ra_page::pages(&crate::ra::STATUS.lock().unwrap().list)
                }
                #[cfg(not(feature = "retroachievements"))]
                {
                    1
                }
            };
            match (action, self.ra_cover) {
                (Action::GbaDown(Btn::B), _) => self.ra_view = None,
                (Action::QuickMenu, _) => self.ra_put_away(),
                (Action::GbaDown(Btn::Right | Btn::R1 | Btn::Down), 1) => {
                    self.ra_cover = 0;
                    self.ra_view = Some((0, 0, false));
                }
                (Action::GbaDown(Btn::Left | Btn::L1 | Btn::Up), 1) => {
                    slot_ui::book_force_back();
                    self.ra_cover = 2;
                }
                (Action::GbaDown(Btn::Right | Btn::R1 | Btn::Down), _) => {
                    slot_ui::book_force_forward();
                    self.ra_cover = 1;
                }
                (Action::GbaDown(Btn::Left | Btn::L1 | Btn::Up), _) => {
                    self.ra_cover = 0;
                    self.ra_view = Some((total.saturating_sub(1), 0, false));
                }
                _ => {}
            }
            self.ra_dirty = true;
            return;
        }
        let dir = match (action, detail) {
            // Pages one after another (Roy 19-nov): the arrows move over the grid and turn the
            // page only past its outermost card left or right; L1 / R1 a page at a time.
            (Action::GbaDown(Btn::Left), false) => 'L',
            (Action::GbaDown(Btn::Right), false) => 'R',
            (Action::GbaDown(Btn::Up), false) => 'U',
            (Action::GbaDown(Btn::Down), false) => 'D',
            (Action::GbaDown(Btn::L1), false) => '<',
            (Action::GbaDown(Btn::R1), false) => '>',
            (Action::GbaDown(Btn::Left | Btn::L1), true) => 'p',
            (Action::GbaDown(Btn::Right | Btn::R1), true) => 'n',
            (Action::GbaDown(Btn::A), false) => 'a',
            (Action::GbaDown(Btn::B), true) => 'b',
            (Action::GbaDown(Btn::B), false) => {
                self.ra_view = None;
                return;
            }
            (Action::Eject, _) => return,
            (Action::QuickMenu, _) => {
                self.ra_put_away();
                return;
            }
            _ => return,
        };
        let (cur_page, cur_sel) = (page, sel);
        let (page, sel, detail) = match dir {
            'a' => (page, sel, Self::ra_step(page, sel, 'x') != (usize::MAX, 0)),
            'b' => (page, sel, false),
            d => {
                let (p, s) = Self::ra_step(page, sel, d);
                (p, s, detail)
            }
        };
        // Past the outermost card of the first page: the cover; past the last page: the back.
        if !detail && (page, sel) == (cur_page, cur_sel) {
            let total = {
                #[cfg(feature = "retroachievements")]
                {
                    crate::ra_page::pages(&crate::ra::STATUS.lock().unwrap().list)
                }
                #[cfg(not(feature = "retroachievements"))]
                {
                    1
                }
            };
            match dir {
                'L' | '<' if page == 0 => self.ra_cover = 1,
                'R' | '>' if page + 1 >= total => self.ra_cover = 2,
                _ => {}
            }
        }
        self.ra_view = Some((page, sel, detail));
        self.ra_dirty = true;
    }

    /// MENU tap in the manual: it goes away to the game as the manual does, and a MENU tap in
    /// the game brings it back at the same page (Roy 22-nov).
    pub(super) fn ra_put_away(&mut self) {
        self.ra_last = self.ra_view.map(|v| (v, self.ra_cover));
        self.reader_drop_until = self.now() + 720;
        self.ra_view = None;
        self.tap_in_game_menu(None);
    }

    /// MENU tapped in the game after the achievements manual was put away: back at its page.
    pub(super) fn ra_back(&mut self) -> bool {
        let Some((view, cover)) = self.ra_last.take() else { return false };
        if !Self::ra_on() || Self::ra_paused() {
            return false;
        }
        self.tap_in_game_menu(Some(QuickRow::Achievements));
        self.ra_view = Some(view);
        self.ra_cover = cover;
        self.ra_dirty = true;
        self.reader_since = self.now();
        self.reader_hint_at = self.now();
        self.reader_from_menu = false;
        self.reader_drop_until = 0;
        slot_ui::book_skip_cover();
        true
    }

    /// One step on the achievements pages; 'x' only asks whether there is any.
    pub(super) fn ra_step(page: usize, sel: usize, dir: char) -> (usize, usize) {
        #[cfg(feature = "retroachievements")]
        {
            let st = crate::ra::STATUS.lock().unwrap();
            if dir == 'x' {
                return if st.list.is_empty() { (usize::MAX, 0) } else { (page, sel) };
            }
            crate::ra_page::step(&st.list, page, sel, dir)
        }
        #[cfg(not(feature = "retroachievements"))]
        {
            let _ = dir;
            (page, sel)
        }
    }


    /// The manual is being looked for or fetched: Instructions shows a spinner.
    /// The game's cheats are being fetched (a spinner on Cheats while it has none).
    pub fn set_cheats_busy(&mut self, busy: bool) {
        self.cheats_busy = busy;
    }

    /// Looks again for the cheat file of the game in the slot while the list is empty.
    pub fn reload_cheats(&mut self) {
        if self.cheats.is_empty() {
            self.load_cheats();
        }
    }

    pub fn set_net_failed(&mut self, manual: bool, cheats: bool) {
        self.man_net_failed = manual;
        self.cheats_net_failed = cheats;
    }

    pub fn set_man_busy(&mut self, busy: bool) {
        self.man_busy = busy;
    }

    /// The manual's page count (0: none), as the card's note on it says.
    pub fn set_man_count(&mut self, n: usize) {
        self.man_count = n;
    }

    pub fn man_count(&self) -> usize {
        self.man_count
    }

    pub fn set_man_whole(&mut self, whole: bool) {
        self.man_whole = whole;
    }

    /// The manual can be opened: its page count is known and all its pages are on the card.
    pub fn man_ready_now(&self) -> bool {
        self.man_ready()
    }

    pub(super) fn man_ready(&self) -> bool {
        self.man_count > 0 && self.man_whole
    }

    /// The manual a different game brought: nothing of the last one stays.
    pub fn man_reset(&mut self) {
        self.man_count = 0;
        self.man_whole = false;
        self.reader = None;
        self.reader_away = None;
        self.man_pages.clear();
        self.man_failed.clear();
    }

    /// Spreads in the manual: a page of the manual each. The cover is not one (the manual has
    /// its own); SNES pages stand two to a spread.
    pub fn man_spreads(&self) -> usize {
        // SNES (Roy 21-nov): the first scan is the cover, the last the back, both on their own
        if self.manual_flat() { self.man_count.saturating_sub(2).div_ceil(2) } else { self.man_count.saturating_sub(2) }
    }

    /// The manual's pages (counted from the cover as 0) a spread shows.
    pub(super) fn man_pages_of(&self, spread: usize) -> Vec<usize> {
        if self.manual_flat() {
            [1 + 2 * spread, 2 + 2 * spread].into_iter().filter(|p| *p + 1 < self.man_count).collect()
        } else {
            // (the first page is the cover's inside, Roy 22-nov: the manual opens on page 2)
            vec![2 + spread]
        }
    }

    /// Pages the open spread and the next one still need, the open one first.
    pub fn man_wanted(&self) -> Vec<usize> {
        let Some(r) = self.reader else { return Vec::new() };
        let s = r.saturating_sub(1);
        let missing = |p: &usize| !self.man_failed.contains(p) && !self.man_pages.iter().any(|m| m.0 == *p);
        let snes = self.manual_flat();
        let back = self.man_back_page();
        let mut out = Vec::new();
        // The page open first (Roy 21-nov: pages stayed away while the back came), then the
        // ones ahead, then the cover and the back.
        if snes && r == 0 {
            out.push(0);
        }
        // the cover's inside, as it turns
        if !snes && r <= 1 {
            out.push(1);
        }
        if r > 0 && r > self.man_spreads() {
            out.extend(back);
        }
        for spread in [s, s + 1, s + 2] {
            if spread >= self.man_spreads() {
                break;
            }
            out.extend(self.man_pages_of(spread));
        }
        if snes {
            out.push(0);
            // (the back too, from the cover on: turned round to before it had come, the leaf
            // went blank and the scan faded in after, Roy 5-dec)
            out.extend(back);
        }
        // The spread before the open one, last of all, so turning back finds its pages ready
        // as turning on does (Roy 26-nov: back was slower than forward).
        if s >= 1 {
            out.extend(self.man_pages_of(s - 1));
        }
        // The backs of the leaves near the open one: a leaf's back is a page far off in the
        // manual (Roy 7-dec: past a few pages the back stayed empty when turning back).
        if !snes {
            for spread in [Some(s), s.checked_sub(1), Some(s + 1)].into_iter().flatten() {
                if spread < self.man_spreads() {
                    out.extend(self.man_pages_of(spread).into_iter().map(|p| self.man_leaf_back(p)));
                }
            }
        }
        // The manual's back is wanted once the last pages are near.
        if r + 2 >= self.reader_pages() {
            out.extend(back);
        }
        let mut seen = Vec::new();
        out.retain(|p| missing(p) && !seen.contains(p) && {
            seen.push(*p);
            true
        });
        out
    }

    /// Pages worth keeping a texture for: the spread open, its neighbours.
    pub fn man_keep(&self) -> Vec<usize> {
        let Some(s) = self.reader.map(|r| r.saturating_sub(1)) else { return Vec::new() };
        let mut out: Vec<usize> = self.man_back_page().into_iter().collect();
        if self.manual_flat() {
            out.push(0);
        } else if s <= 1 {
            out.push(1);
        }
        for spread in [s.saturating_sub(1), s, s + 1, s + 2] {
            out.extend(self.man_pages_of(spread));
        }
        if !self.manual_flat() {
            for spread in [s.saturating_sub(1), s, s + 1, s + 2] {
                if spread < self.man_spreads() {
                    out.extend(self.man_pages_of(spread).into_iter().map(|p| self.man_leaf_back(p)));
                }
            }
        }
        out
    }

    pub fn man_has(&self, page: usize) -> Option<(TexId, u32, u32)> {
        self.man_pages.iter().find(|m| m.0 == page).map(|m| m.1)
    }

    pub fn man_land(&mut self, page: usize, tex: (TexId, u32, u32)) {
        let now = self.now();
        self.man_pages.retain(|m| m.0 != page);
        self.man_pages.push((page, tex, now));
    }

    pub fn man_set_holes(&mut self, page: usize, shift: Option<(f32, f32)>) {
        self.man_holes.retain(|m| m.0 != page);
        if let Some(s) = shift {
            self.man_holes.push((page, s));
        }
    }

    pub fn man_drop(&mut self, page: usize) {
        self.man_pages.retain(|m| m.0 != page);
    }

    pub fn man_fail(&mut self, page: usize) {
        if !self.man_failed.contains(&page) {
            self.man_failed.push(page);
        }
    }

    pub fn man_set_faces(&mut self, faces: slot_ui::ManualFaces) {
        self.man_faces = Some(faces);
    }

    pub fn man_faces_wanted(&self) -> bool {
        self.man_faces.is_none()
    }


    /// A on Instructions: the manual comes in on its cover.
    pub(super) fn open_reader(&mut self) {
        self.man_failed.clear();
        self.reader = Some(0);
        self.reader_since = self.now();
        self.reader_hint_at = self.now();
        self.reader_from_menu = true;
        self.reader_away = None;
    }

    /// Clear Cache: asked for here, done by the front end (which owns the workers).
    pub(super) fn clear_cache(&mut self) {
        self.cache_clear = true;
        self.man_reset();
        self.show_toast(Toast::CacheCleared);
    }

    /// The front end takes the ask to empty the manual cache.
    pub fn take_cache_clear(&mut self) -> bool {
        std::mem::take(&mut self.cache_clear)
    }

    /// The manual put away is still on its way off the screen.
    pub fn manual_leaving(&self) -> bool {
        self.now() < self.reader_drop_until
    }

    /// The console menu behind a manual fades with it: out as the manual is put away, in as it
    /// comes back from the game; every other opening and closing is at once.
    pub fn menu_fades(&self) -> bool {
        self.manual_leaving() || ((self.reader.is_some() || self.ra_view.is_some()) && !self.reader_from_menu) || self.snes_reader_open()
    }

    /// The SNES manual slides over the screen and leaves the picture beside it open: the
    /// console menu left behind it, blurred, read as a light glow beside the spine (Roy 28-nov).
    /// It fades out as the manual opens.
    pub(super) fn snes_reader_open(&self) -> bool {
        self.reader.is_some() && self.manual_flat()
    }

    pub fn reader_open(&self) -> bool {
        self.reader.is_some()
    }

    /// The reader's pages: the cover, then the manual's spreads.
    /// The cover and the manual's spreads. The last scan of a handheld's manual is the manual's
    /// back: it is no page, but the back of the last leaf (Roy 21-nov).
    pub(super) fn reader_pages(&self) -> usize {
        if self.manual_flat() { 1 + self.man_spreads() + usize::from(self.man_back_page().is_some()) } else { self.man_spreads().max(1) }
    }

    /// The pdf page that is the manual's back, where there is one.
    /// The scan on the back of a leaf whose front is scan `p` (Roy 27-nov): every 4th page, so
    /// page 1 has page 4 behind it, counting on round to the first pages at the end; the cover's
    /// inside (scan 1) and the SNES's two-page spreads keep their own.
    pub(super) fn man_leaf_back(&self, p: usize) -> usize {
        // (not the cover nor the back page: they are no leaf's back, Roy 7-dec)
        let n = self.man_spreads() - usize::from(self.man_back_page().is_some() && self.man_spreads() > 0);
        if self.manual_flat() || p < 2 || n < 4 || p - 2 >= n {
            return p;
        }
        2 + (p - 2 + 3) % n
    }

    pub(crate) fn man_back_page(&self) -> Option<usize> {
        let least = if self.manual_flat() { 3 } else { 2 };
        (self.man_count > least).then(|| self.man_count - 1)
    }

    pub(super) fn reader_input(&mut self, action: Action) {
        let before = self.reader;
        // The legend comes up with the manual, and again on Y only (Roy 22-nov).
        if matches!(action, Action::GbaDown(Btn::Y)) {
            self.reader_hint_at = self.now();
        }
        self.reader_turn_input(action);
        // A page that could not be had is tried again each time it is turned to.
        if self.reader != before {
            if let Some(r) = self.reader {
                let mut again: Vec<usize> = self.man_pages_of(r.saturating_sub(1));
                again.push(0);
                again.extend(self.man_back_page());
                self.man_failed.retain(|p| !again.contains(p));
            }
        }
    }

    pub(super) fn reader_turn_input(&mut self, action: Action) {
        let Some(page) = self.reader else { return };
        let last = self.reader_pages() - 1;
        match action {
            // The last page turns over to the cover: its back is the manual's back.
            Action::GbaDown(Btn::Right | Btn::Down | Btn::R1) if page == last && (self.man_back_page().is_some() || self.manual_flat()) => {
                self.reader_wrap_at = self.now();
                self.reader_wrap_rev = false;
                slot_ui::book_force_forward();
                self.reader = Some(0);
            }
            Action::GbaDown(Btn::Right | Btn::Down | Btn::R1) if page < last => self.reader = Some(page + 1),
            Action::GbaDown(Btn::Left | Btn::Up | Btn::L1) if page > 0 => self.reader = Some(page - 1),
            // Back from the cover goes round to the back: the same turn as the one from the back
            // to the cover, run the other way (Roy 22-nov). B and the arrows alike.
            Action::GbaDown(Btn::Left | Btn::Up | Btn::L1) => {
                if self.man_back_page().is_some() || self.manual_flat() {
                    self.reader_wrap_at = self.now();
                    self.reader_wrap_rev = true;
                }
                slot_ui::book_force_back();
                self.reader = Some(last);
            }
            // B closes the manual: the menu is back (Roy 22-nov). A and MENU hold do nothing.
            Action::GbaDown(Btn::B) => self.reader = None,
            // MENU tapped: back to the game, the manual put away at this page; MENU tapped in
            // the game brings it back there.
            Action::QuickMenu => {
                self.reader_away = Some(page);
                self.reader_drop_until = self.now() + 720;
                self.reader = None;
                self.tap_in_game_menu(None);
            }
            _ => {}
        }
    }

    /// MENU tapped in the game after the manual was put away: it comes back at its page.
    pub(super) fn reader_back(&mut self) -> bool {
        let Some(page) = self.reader_away.take() else { return false };
        if self.man_count == 0 {
            return false;
        }
        self.tap_in_game_menu(Some(QuickRow::Instructions));
        self.reader = Some(page.min(self.reader_pages() - 1));
        self.reader_since = self.now();
        self.reader_hint_at = self.now();
        self.reader_from_menu = false;
        self.reader_drop_until = 0;
        slot_ui::book_skip_cover();
        true
    }

    /// The manual's scan blur over the game while it is read.
    pub(super) fn reader_blur(&self) -> f32 {
        let now = self.now();
        let since = now.saturating_sub(self.reader_since) as f32;
        if !self.reader_from_menu {
            // Back from the game: the screen goes soft at once and stays soft for as long as
            // the manual is up (the manual itself comes in from soft to sharp).
            let t = (since / 200.0).clamp(0.0, 1.0);
            return t * t * (3.0 - 2.0 * t);
        }
        // From the menu: the focus moves to the manual as it comes in, and stays there.
        let t = ((since - 220.0) / 300.0).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    /// Sim only (SLOT_SIM_ZOOM=0.5): the reader drawn smaller and moved right, so a leaf that
    /// opens out past the screen's left edge can be watched whole.
    pub(super) fn sim_zoom(draws: &mut [Draw]) {
        static Z: std::sync::OnceLock<Option<f32>> = std::sync::OnceLock::new();
        let Some(k) = *Z.get_or_init(|| std::env::var("SLOT_SIM_ZOOM").ok().and_then(|v| v.parse().ok())) else { return };
        let (ox, oy) = (640.0 - 626.0 * k - 8.0, 240.0 * (1.0 - k));
        for d in draws.iter_mut() {
            match d {
                Draw::Rect { x, y, w, h, .. }
                | Draw::Tex { x, y, w, h, .. }
                | Draw::Part { x, y, w, h, .. }
                | Draw::Turned { x, y, w, h, .. }
                | Draw::Tint { x, y, w, h, .. }
                | Draw::Shade { x, y, w, h, .. }
                | Draw::Light { x, y, w, h, .. } => {
                    *x = ox + *x * k;
                    *y = oy + *y * k;
                    *w *= k;
                    *h *= k;
                }
                Draw::Slice { x, y, w, h, slant, .. } => {
                    *x = ox + *x * k;
                    *y = oy + *y * k;
                    *w *= k;
                    *h *= k;
                    slant[0] *= k;
                    slant[1] *= k;
                }
                Draw::Tilt { x, y, .. } => {
                    *x = ox + *x * k;
                    *y = oy + *y * k;
                }
                _ => {}
            }
        }
    }

    pub(super) fn draw_reader(&self, page: usize, out: &mut Vec<Draw>) {
        slot_ui::set_manual_spreads(self.man_spreads());
        slot_ui::set_reader_flat(self.manual_flat(), self.reader_wrap_at > 0 && self.now() < self.reader_wrap_at + 800);
        slot_ui::set_reader_wrap_rev(self.reader_wrap_rev);
        // The leaf that turned from the last page shows the manual's back.
        let back = self.man_back_page().filter(|_| self.now() < self.reader_wrap_at + 800 && self.reader_wrap_at > 0);
        // Otherwise the turning leaf's back is the next page, mirrored (Roy 21-nov), as its
        // print shows through; not off the cover, whose inside is blank.
        let (seen, hi) = self.reader_turn.get();
        let hi = if seen != page { page.max(seen) } else { hi };
        self.reader_turn.set((page, hi));
        // (Roy 21-nov, later: the leaf's back carries the leaf's own page, the same as its front)
        // (and the cover's inside carries the first page, Roy 22-nov: not a white inside)
        let next = (hi >= 1 && !self.manual_flat()).then(|| self.man_leaf_back(hi));
        slot_ui::set_leaf_back(back.or(next).and_then(|b| self.man_pages.iter().find(|m| m.0 == b)).map(|m| m.1 .0));
        slot_ui::set_reader(true);
        // The PlayStation's manual is square: the Game Boy's manual, less wide (Roy 28-nov).
        let square = self.manual_platform() == Platform::Psx
            || self.seated_cart().zip(self.root.as_deref()).is_some_and(|(c, r)| slot_labels::manual_square(r, c));
        slot_ui::set_book_inset(if square { slot_ui::SQUARE_INSET } else { 0.0 });
        let snes = self.manual_flat();
        // Two staples on the SNES and the PlayStation manuals (Roy 28-nov).
        slot_ui::set_staples(if snes || self.manual_platform() == Platform::Psx { 2 } else { 1 });
        // The staples show on the cover and the middle page only, and on the SNES back (Roy 5-dec).
        let middle = if snes { (self.man_count.saturating_sub(2) / 2).saturating_sub(1) / 2 + 1 } else { (self.man_count / 2).saturating_sub(1).max(1) };
        slot_ui::set_staples_on(page == 0 || page == middle || (snes && page > self.man_spreads()));
        slot_ui::set_staples_outside(page == 0 && !snes);
        // (in the scan's own holes, not the SNES's: Roy 5-dec)
        let open = if page >= 1 && !snes { self.man_pages_of(page - 1).first().copied() } else { None };
        let (dx, dy) = open.and_then(|p| self.man_holes.iter().find(|m| m.0 == p)).map_or((0.0, 0.0), |m| m.1);
        slot_ui::set_staple_shift(dx, dy);
        // SNES: the cover and the back are the real scans, one page wide (Roy 21-nov).
        // (never the label cover: the scan's page stands there, plain until it has come)
        let got = |p: usize| self.man_pages.iter().find(|m| m.0 == p).map(|m| (m.1, ((self.now().saturating_sub(m.2)) as f32 / 320.0).min(1.0)));
        let narrow = if !snes || self.man_count == 0 {
            None
        } else if page == 0 {
            Some((got(0), false))
        } else if page > self.man_spreads() {
            self.man_back_page().map(|b| (got(b), true))
        } else {
            None
        };
        slot_ui::set_reader_narrow(narrow.map_or(0, |(_, back)| if back { 2 } else { 1 }));
        if let Some((scan, back)) = narrow {
            slot_ui::BookPage {
                canvas: self.canvas(),
                ink: self.book_ink(),
                chapter: None,
                head: slot_ui::BookHead::None,
                over_game: true,
                now: self.now(),
                key: 0xb00b_fff0 + usize::from(back),
                depth: if back { page } else { 0 },
                tabbed: false,
                sheet: page,
            }
            .reader_narrow(out, scan.map(|s| s.0), scan.map_or(0.0, |s| s.1), back);
        } else if page == 0 {
            slot_ui::BookPage {
                canvas: self.canvas(),
                ink: self.book_ink(),
                chapter: None,
                head: slot_ui::BookHead::None,
                over_game: true,
                now: self.now(),
                key: 0xb00b_ffff,
                depth: 0,
                tabbed: false,
                sheet: 0,
            }
            .reader_cover(out);
        } else {
            let spread = page - 1;
            let sides: Vec<slot_ui::ManualSide> = self
                .man_pages_of(spread)
                .into_iter()
                .map(|p| {
                    let got = self.man_pages.iter().find(|m| m.0 == p);
                    slot_ui::ManualSide { tex: got.map(|m| m.1), since: got.map_or(0, |m| m.2), failed: self.man_failed.contains(&p) }
                })
                .collect();
            // What shows through from the other side of each leaf (Roy 21-nov: subtle).
            let two = self.manual_flat();
            let through: Vec<Option<(slot_ui::TexId, u32, u32)>> = self
                .man_pages_of(spread)
                .into_iter()
                .enumerate()
                .map(|(i, p)| {
                    // (the cover's and the back's insides are blank: nothing of theirs shows)
                    let q = if two && i == 0 { p.checked_sub(1).filter(|q| *q > 0) } else { Some(self.man_leaf_back(p)).filter(|q| Some(*q) != self.man_back_page()) };
                    q.and_then(|q| self.man_pages.iter().find(|m| m.0 == q)).map(|m| m.1)
                })
                .collect();
            slot_ui::ManualPage { spread, through: &through, two, sides: &sides, faces: self.man_faces.as_ref(), canvas: self.canvas(), ink: self.book_ink(), now: self.now() }.draw(out);
        }
        slot_ui::set_reader(false);
        slot_ui::set_book_inset(0.0);
        slot_ui::set_staples(1);
        slot_ui::set_staples_on(true);
        slot_ui::set_staples_outside(false);
        slot_ui::set_staple_shift(0.0, 0.0);
        slot_ui::set_reader_narrow(0);
        self.draw_reader_legend(out);
    }

    /// A dim black strip along the foot with what the keys do; it fades in as the manual
    /// comes up (or a key is pressed) and out again after a few seconds.
    /// The achievements manual: its cover, the pages on white paper, the black back; turned
    /// like the instructions reader (the same leaf), no thumb tabs, plain page numbers.
    pub(super) fn draw_ra_manual(&self, out: &mut Vec<Draw>) {
        slot_ui::set_reader_flat(false, false);
        slot_ui::set_reader_wrap_rev(false);
        slot_ui::set_reader_narrow(0);
        slot_ui::set_reader(true);
        let (page, sel, detail) = self.ra_view.unwrap_or((0, 0, false));
        // The leaf that turns from the last page has the manual's black back on its reverse.
        #[cfg(feature = "retroachievements")]
        let total = crate::ra_page::pages(&crate::ra::STATUS.lock().unwrap().list);
        #[cfg(not(feature = "retroachievements"))]
        let total = 1;
        let last = self.ra_cover == 2 || (self.ra_cover == 0 && page + 1 >= total);
        slot_ui::set_leaf_back(if last { slot_ui::ra_back_tex() } else { None });
        let back = self.ra_cover == 2;
        let mk = |key: usize, depth: usize, sheet: usize| slot_ui::BookPage {
            canvas: self.canvas(),
            ink: self.book_ink(),
            chapter: None,
            head: slot_ui::BookHead::Row(slot_ui::BookRow::Achievements),
            over_game: true,
            now: self.now(),
            key,
            depth,
            tabbed: false,
            sheet,
        };
        if self.ra_cover > 0 {
            let book = mk(if back { 0x9ffe } else { 0x9fff }, if back { 1000 } else { 0 }, 0);
            if back {
                book.reader_ra_back(out);
            } else {
                book.reader_ra_cover(out);
            }
        } else if let Some((tex, w, h)) = self.ra_tex {
            let book = mk(0xa000 + page * 64 + if detail { sel + 1 } else { 0 }, page * 2 + 1 + usize::from(detail), page);
            slot_ui::book_no_wear(true);
            let cx = book.begin(out);
            slot_ui::book_no_wear(false);
            if let Some(f) = &self.quick_menu_faces {
                let (back, on) = if detail { ('p', 'n') } else { ('<', '>') };
                let can = |d| Self::ra_step(page, sel, d) != (page, sel);
                slot_ui::book_page_marks(f.carets[0], f.carets[1], can(back), can(on));
            }
            let x = self.canvas().centred(w as f32);
            let cut = slot_ui::BookPage::LEGEND_TOP - 4.0;
            let v = cut / h as f32;
            out.push(Draw::Part { x, y: 0.0, w: w as f32, h: cut, tex, alpha: 1.0, uv: [0.0, 0.0, 1.0, v] });
            book.finish(out, cx, None, &[]);
            out.push(Draw::Part { x, y: cut, w: w as f32, h: h as f32 - cut, tex, alpha: 1.0, uv: [0.0, v, 1.0, 1.0 - v] });
        }
        self.draw_reader_legend(out);
    }

    pub(super) fn draw_reader_legend(&self, out: &mut Vec<Draw>) {
        let Some(faces) = self.man_faces.as_ref().filter(|f| !f.legend.is_empty()) else { return };
        let t = self.now().saturating_sub(self.reader_hint_at) as f32;
        let a = (t / 250.0).min(1.0) * (1.0 - ((t - 2800.0) / 400.0).clamp(0.0, 1.0));
        if a <= 0.0 {
            return;
        }
        out.push(Draw::Rect { x: 0.0, y: 408.0, w: 640.0, h: 72.0, colour: [0.0, 0.0, 0.0, 0.62 * a] });
        for (tex, w, x) in slot_ui::centred_hints(self.canvas(), &faces.legend, 28.0) {
            out.push(Draw::Tex { x, y: 431.0, w: w as f32, h: slot_ui::HINT_H as f32, tex, alpha: a });
        }
    }

    pub fn cheat_page_open(&self) -> bool {
        self.cheat_page.is_some()
    }

    pub(super) fn open_cheats(&mut self) {
        self.load_cheats();
        // No cheats for this game (yet): shake no, like States with nothing saved (Roy).
        if self.cheats.is_empty() {
            if self.cheats_net_failed && !self.cheats_busy {
                return self.hud.toast(Toast::ConnectionFailed, self.now());
            }
            return self.refuse();
        }
        self.cheat_page = Some((0, 0));
    }

    pub(super) fn cheats_changed(&mut self) {
        if let Some((platform, stem)) = self.cheats_for.clone() {
            if let Some(root) = self.root() {
                crate::cheats::save(root, platform, &stem, &self.cheats);
            }
        }
        self.cheats_pending = Some(crate::cheats::codes(&self.cheats));
    }

    pub(super) fn cheat_page_input(&mut self, action: Action) {
        let Some((sel, first)) = self.cheat_page else {
            return;
        };
        let n = self.cheats.len();
        match action {
            Action::GbaDown(Btn::Up) if n > 0 => {
                let sel = if sel == 0 { n - 1 } else { sel - 1 };
                self.cheat_page = Some((sel, slot_ui::first_shown(sel, n, first)));
            }
            Action::GbaDown(Btn::Down) if n > 0 => {
                let sel = if sel + 1 >= n { 0 } else { sel + 1 };
                self.cheat_page = Some((sel, slot_ui::first_shown(sel, n, first)));
            }
            Action::GbaDown(Btn::A | Btn::Left | Btn::Right) if sel < n => {
                self.cheats[sel].on = !self.cheats[sel].on;
                self.cheats_changed();
            }
            Action::GbaDown(Btn::Y) if self.cheats.iter().any(|c| c.on) => {
                for c in &mut self.cheats {
                    c.on = false;
                }
                self.cheats_changed();
            }
            Action::GbaDown(Btn::B) => self.cheat_page = None,
            Action::QuickMenu => {
                self.cheat_page = None;
                self.tap_in_game_menu(None);
            }
            _ => {}
        }
    }

    /// The in-game Screen page is up: the console's own menu, painted into the game's frame.
    pub fn screen_menu_on(&self) -> bool {
        if matches!(self.phase, Phase::GameSettings { .. }) {
            return self.in_game_menu.is_some();
        }
        matches!(self.phase, Phase::Playing { .. })
            && self.screen >= 1.0
            && self.in_game_menu_shown().is_some_and(Self::console_page)
    }

    /// The in-game Screen and Gameplay pages are the console's own menu, painted into the game.
    pub(super) fn console_page(row: QuickRow) -> bool {
        row.page() == QuickRow::PLAY.as_slice()
            || row.page() == QuickRow::PLAY_SCREEN.as_slice()
            || row.page() == QuickRow::GAME.as_slice()
    }

    /// The picture behind the console menu goes dark, but not behind a manual: there the focus
    /// blur alone shows what is behind (Roy 26-nov).
    pub(super) fn menu_dim(&self) -> u8 {
        if self.reader.is_some() || self.ra_view.is_some() { (45.0 * (1.0 - self.reader_blur())) as u8 } else { 45 }
    }

    /// The lines and look of that menu.
    pub fn screen_menu(&self) -> Option<slot_ui::ConsoleMenu> {
        if !self.screen_menu_on() || self.snes_reader_open() {
            return None;
        }
        let row = self.in_game_menu_shown()?;
        if let (Some((sel, _)), true) = (self.cheat_page, self.screen_menu_on()) {
            let rows = self
                .cheats
                .iter()
                .map(|c| slot_ui::MenuRow { label: c.name.clone(), value: if c.on { "ON" } else { "OFF" }.to_string(), choice: false, dim: false, busy: false, book: false })
                .collect();
            let look = match self.playing_platform() {
                Platform::Gb => slot_ui::ConsoleLook::Gb,
                Platform::Gbc => slot_ui::ConsoleLook::Gbc,
                Platform::Gba => slot_ui::ConsoleLook::Gba,
                Platform::Nes => slot_ui::ConsoleLook::Nes,
                Platform::Snes => slot_ui::ConsoleLook::Snes,
            Platform::Psx => slot_ui::ConsoleLook::Psx,
            Platform::Md => slot_ui::ConsoleLook::Md,
            };
            return Some(slot_ui::ConsoleMenu { look, rows, sel, tab: slot_ui::TAB_CHEATS, head: "", centred: true, now: self.now() as u64, dim: self.menu_dim(), big: None, ach: None });
        }
        if let Some((sel, detail, todo)) = self.ach_page {
            let (entries, sum) = self.ach_entries();
            let shown: Vec<usize> = (0..entries.len()).filter(|i| !todo || !entries[*i].got).collect();
            let sel = sel.min(shown.len().saturating_sub(1));
            let ach = slot_ui::AchMenu { entries, sum, shown, sel, detail, todo };
            return Some(slot_ui::ConsoleMenu { look: self.console_look(), rows: vec![], sel: 0, tab: "", head: "", centred: true, now: self.now() as u64, dim: self.menu_dim(), big: None, ach: Some(ach) });
        }
        let hidden = self.in_game_hidden();
        let shown = row.shown(&hidden);
        let sel = shown.iter().position(|r| *r == row)?;
        let rows = shown
            .iter()
            .map(|r| {
                let stood = self.playing_row(*r);
                let value = self.quick_value(*r);
                let (text, choice) = match (stood, value) {
                    // The Game Boy palettes: off, or the one chosen.
                    (QuickRow::Palette | QuickRow::GbPalettes, _) => (
                        if self.state.gb_palettes { self.state.gb_palette.label().to_string() } else { "Off".to_string() },
                        true,
                    ),
                    (_, Some(v)) => (v.text().to_string(), v.switch().is_none()),
                    _ => (String::new(), false),
                };
                // The main menu's rows that have nothing to open say so and are drawn faded,
                // as before: no saves, no cheats, no manual, achievements off or waiting.
                let (label, dim) = match stood {
                    QuickRow::States if self.link_active() || self.entries().is_empty() => ("No Save States", true),
                    QuickRow::Cheats if self.cheats.is_empty() => ("No Cheats", true),
                    QuickRow::Instructions if !self.man_ready() => ("No Game Manual", true),
                    QuickRow::Achievements if Self::ra_paused() || !Self::ra_on() => ("Achievements", true),
                    other => (other.label(), false),
                };
                let busy = match stood {
                    QuickRow::Cheats => self.cheats.is_empty() && self.cheats_busy,
                    QuickRow::Instructions => !self.man_ready() && self.man_busy,
                    QuickRow::Achievements => self.ach_loading(),
                    _ => false,
                };
                let (label, dim, busy) = if busy { (stood.label(), true, true) } else { (label, dim, busy) };
                let book = stood == QuickRow::Instructions && !label.starts_with("No ");
                slot_ui::MenuRow { label: label.to_string(), value: text.to_uppercase(), choice, dim, busy, book }
            })
            .collect();
        let look = match self.playing_platform() {
            Platform::Gb => slot_ui::ConsoleLook::Gb,
            Platform::Gbc => slot_ui::ConsoleLook::Gbc,
            Platform::Gba => slot_ui::ConsoleLook::Gba,
            Platform::Nes => slot_ui::ConsoleLook::Nes,
            Platform::Snes => slot_ui::ConsoleLook::Snes,
            Platform::Psx => slot_ui::ConsoleLook::Psx,
            Platform::Md => slot_ui::ConsoleLook::Md,
        };
        let tab = if row.page() == QuickRow::PLAY.as_slice() {
            slot_ui::TAB_RESUME
        } else {
            slot_ui::TAB_CLOSE
        };
        let head = if row.page() == QuickRow::PLAY.as_slice() { "PAUSED" } else { "" };
        // Game Settings from the main menu: the console's name on top between L1 and R1, which go round them.
        let (head, tab) = match self.phase {
            Phase::GameSettings { .. } if row.page() == QuickRow::GAME.as_slice() => ("GAMEPLAY  ALL CONSOLES", tab),
            Phase::GameSettings { console } => (
                match console {
                    Platform::Gb => "L1 < GAME BOY > R1",
                    Platform::Gbc => "L1 < GAME BOY COLOR > R1",
                    Platform::Gba => "L1 < GAME BOY ADVANCE > R1",
                    Platform::Nes => "L1 < NES > R1",
                    Platform::Snes => "L1 < SUPER NINTENDO > R1",
                    Platform::Psx => "L1 < PLAYSTATION > R1",
                    Platform::Md if console.name() == "Genesis" => "L1 < GENESIS > R1",
                    Platform::Md => "L1 < MEGA DRIVE > R1",
                },
                if row.page() == QuickRow::PLAY.as_slice() { "A SELECT   B CLOSE" } else { tab },
            ),
            _ => (head, tab),
        };
        // The big Achievements button on top of the main page (Roy 27-nov).
        let big = (row.page() == QuickRow::PLAY.as_slice() && shown.first() == Some(&QuickRow::Achievements)).then(|| self.ach_entries().1);
        Some(slot_ui::ConsoleMenu { look, rows, sel, tab, head, centred: true, now: self.now() as u64, dim: self.menu_dim(), big, ach: None })
    }

    pub(super) fn console_look(&self) -> slot_ui::ConsoleLook {
        match self.playing_platform() {
            Platform::Gb => slot_ui::ConsoleLook::Gb,
            Platform::Gbc => slot_ui::ConsoleLook::Gbc,
            Platform::Gba => slot_ui::ConsoleLook::Gba,
            Platform::Nes => slot_ui::ConsoleLook::Nes,
            Platform::Snes => slot_ui::ConsoleLook::Snes,
            Platform::Psx => slot_ui::ConsoleLook::Psx,
            Platform::Md => slot_ui::ConsoleLook::Md,
        }
    }

    /// The game's achievements for the console window, with their badges made small, and the
    /// progress over them. Made again only when the list, the unlocks or the badges change.
    pub(super) fn ach_entries(&self) -> (std::sync::Arc<Vec<slot_ui::AchEntry>>, slot_ui::AchSum) {
        #[cfg(feature = "retroachievements")]
        {
            let st = crate::ra::STATUS.lock().unwrap();
            let list = &st.list;
            let sum = slot_ui::AchSum {
                got: list.iter().filter(|a| a.unlocked).count() as u32,
                total: list.len() as u32,
                points: list.iter().filter(|a| a.unlocked).map(|a| a.points).sum(),
                points_total: list.iter().map(|a| a.points).sum(),
                beaten: st.info.as_ref().is_some_and(|i| i.beaten_time > 0),
            };
            let badges = crate::ra_page::BADGES.lock().ok();
            let nb = badges.as_ref().and_then(|b| b.as_ref().map(|b| b.len())).unwrap_or(0);
            let key = (list.len(), sum.got, nb, list.iter().map(|a| a.progress_pct as u32).sum::<u32>());
            if let Some((k, e)) = self.ach_cache.borrow().as_ref() {
                if *k == key {
                    return (e.clone(), sum);
                }
            }
            let offset = i64::from(self.state.utc_offset_min) * 60;
            let entries: Vec<slot_ui::AchEntry> = list
                .iter()
                .map(|a| {
                    let name = if a.unlocked { a.badge.clone() } else { format!("{}_lock", a.badge) };
                    let px = badges.as_ref().and_then(|b| b.as_ref()?.get(&name).or_else(|| b.as_ref()?.get(&a.badge)).cloned());
                    let small = |n: usize| px.as_deref().map(|p| shrink_rgba(p, n)).unwrap_or_default();
                    let date = if a.unlocked && a.unlock_time > 0 {
                        let (_, m, d) = slot_store::civil_from_days((a.unlock_time + offset).div_euclid(86400));
                        let month = ["JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC"][((m - 1).clamp(0, 11)) as usize];
                        format!("{d} {month}")
                    } else {
                        String::new()
                    };
                    slot_ui::AchEntry { title: a.title.clone(), description: a.description.clone(), points: a.points, got: a.unlocked, rarity: a.rarity, date, badge16: small(16), badge32: small(32), progress: a.progress.clone(), progress_pct: a.progress_pct }
                })
                .collect();
            let entries = std::sync::Arc::new(entries);
            *self.ach_cache.borrow_mut() = Some((key, entries.clone()));
            (entries, sum)
        }
        #[cfg(not(feature = "retroachievements"))]
        {
            (std::sync::Arc::new(Vec::new()), slot_ui::AchSum::default())
        }
    }

    /// Keys in the achievements window: up/down over the list, A one open, left/right from
    /// one to the next, Y all or only those to earn, B back.
    pub(super) fn ach_input(&mut self, action: Action) {
        let Some((sel, detail, todo)) = self.ach_page else { return };
        let (entries, _) = self.ach_entries();
        let n = (0..entries.len()).filter(|i| !todo || !entries[*i].got).count();
        let next = |s: usize| if n == 0 { 0 } else if s + 1 >= n { 0 } else { s + 1 };
        let prev = |s: usize| if n == 0 { 0 } else if s == 0 { n - 1 } else { s - 1 };
        self.ach_page = match (action, detail) {
            (Action::GbaDown(Btn::Up), false) => Some((prev(sel), false, todo)),
            (Action::GbaDown(Btn::Down), false) => Some((next(sel), false, todo)),
            (Action::GbaDown(Btn::L1), false) => Some((sel.saturating_sub(4), false, todo)),
            (Action::GbaDown(Btn::R1), false) => Some(((sel + 4).min(n.saturating_sub(1)), false, todo)),
            (Action::GbaDown(Btn::A), false) if n > 0 => Some((sel, true, todo)),
            (Action::GbaDown(Btn::Y), false) => Some((0, false, !todo)),
            (Action::GbaDown(Btn::Left | Btn::Up | Btn::L1), true) => Some((prev(sel), true, todo)),
            (Action::GbaDown(Btn::Right | Btn::Down | Btn::R1), true) => Some((next(sel), true, todo)),
            (Action::GbaDown(Btn::B), true) => Some((sel, false, todo)),
            (Action::GbaDown(Btn::B), false) => None,
            (Action::QuickMenu, _) => {
                self.ach_page = None;
                return self.tap_in_game_menu(None);
            }
            _ => return,
        };
    }

    pub(super) fn tap_in_game_menu(&mut self, to: Option<QuickRow>) {
        if let (None, Some(row)) = (to, self.in_game_menu) {
            self.game_menu_last = Some((row, self.man_view));
        }
        self.menu_tap = Some((self.now(), self.in_game_menu));
        self.in_game_menu = to;
    }

    pub(super) fn in_game_menu_shown(&self) -> Option<QuickRow> {
        match self.menu_tap {
            Some((at, None)) if self.now().saturating_sub(at) < MENU_REVEAL_MS => None,
            _ => self.in_game_menu,
        }
    }

    pub(super) fn double_tap_states(&mut self) {
        if let Some((at, before)) = self.menu_tap.take() {
            if self.now().saturating_sub(at) <= MENU_DOUBLE_TAP_MS {
                self.in_game_menu = before;
            }
        }
        match self.in_game_menu {
            Some(_) => self.open_states(),
            None => self.open_polaroids(),
        }
    }

    pub(super) fn open_states(&mut self) {
        self.in_game_menu = None;
        self.open_polaroids();
        match self.phase {
            Phase::Polaroids { .. } => self.states_from_menu = true,
            _ => self.in_game_menu = Some(QuickRow::States),
        }
    }

    /// Auto Time only sets the clock while Home Wi-Fi is on; without it the
    /// clock is set by hand.
    pub(super) fn auto_time_on(&self) -> bool {
        self.state.auto_time && self.state.home_wifi_enabled
    }

    pub(super) fn open_quick_row(&mut self, row: QuickRow) {
        match row {
            // Auto Time keeps the clock; Date & Time only opens when it is off.
            QuickRow::DateTime if self.auto_time_on() => {}
            QuickRow::DateTime => {
                self.phase = clock_screen(
                    self.utc_secs(),
                    self.time_zone(),
                    self.state.clock_24h,
                    true,
                );
            }
            // The sliders move with the arrows only (Roy 6-dec).
            QuickRow::Brightness | QuickRow::Temperature | QuickRow::NightTemp => {}
            QuickRow::NightFrom | QuickRow::NightTo => {
                let at = if row == QuickRow::NightFrom { self.state.night_from } else { self.state.night_to };
                self.phase = Phase::SetClock {
                    picker: ClockPicker::of_minutes(at, self.state.clock_24h),
                    seed: 0,
                    from_menu: true,
                    night: Some(row),
                };
            }
            QuickRow::AddNetwork | QuickRow::SavedNetworks | QuickRow::Wps => self.wifi_page(row),
            QuickRow::Nearby0
            | QuickRow::Nearby1
            | QuickRow::Nearby2
            | QuickRow::Nearby3
            | QuickRow::Nearby4
            | QuickRow::Nearby5
            | QuickRow::Nearby6
            | QuickRow::Nearby7 => self.choose_nearby(row),
            QuickRow::OtherNetwork => {
                let now = self.now();
                self.open_list_page(ListPage::other_network(now));
            }
            QuickRow::Mine0 | QuickRow::Mine1 | QuickRow::Mine2 | QuickRow::Mine3 => {
                if let Some(ssid) = row.mine_slot().and_then(|k| self.mine.get(k)).cloned() {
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
            }
            QuickRow::MineHeading => {}
            QuickRow::BtMine0
            | QuickRow::BtMine1
            | QuickRow::BtMine2
            | QuickRow::BtMine3
            | QuickRow::BtOther0
            | QuickRow::BtOther1
            | QuickRow::BtOther2
            | QuickRow::BtOther3
            | QuickRow::BtOther4
            | QuickRow::BtOther5 => self.choose_bt(row),
            QuickRow::BtMineHeading | QuickRow::BtOtherHeading => {}
            QuickRow::NetForget => self.forget_joined(),
            QuickRow::NearbyHeading
            | QuickRow::NetStatus
            | QuickRow::NetSignal
            | QuickRow::NetSecurity
            | QuickRow::NetAddress => {}
            QuickRow::RomManager => self.open_rom_manager(),
            QuickRow::ConnectedTo => self.open_network_details(),
            QuickRow::TimeZone => self.open_zones(),
            QuickRow::About => self.phase = Phase::About,
            QuickRow::ClearCache => self.clear_cache(),
            // Straight to the screen; the menu fades out over it (Roy 3-dec).
            QuickRow::ScreenColors => {
                self.explain_row = row;
                self.menu_leave = Some((self.now() as u64, row));
                self.open_explained();
            }
            QuickRow::Screen if row.page() == QuickRow::MAIN.as_slice() => {
                self.explain_row = row;
                self.menu_leave = Some((self.now() as u64, row));
                self.open_explained();
            }
            QuickRow::Screenshots => self.open_shots(false),
            QuickRow::Buttons => self.phase = Phase::Buttons { page: 0 },
            QuickRow::Screen
            | QuickRow::Game
            | QuickRow::General
            | QuickRow::Network
            | QuickRow::ScreenGba
            | QuickRow::ScreenGbc
            | QuickRow::ScreenGb
            | QuickRow::ScreenNes
            | QuickRow::NightSchedule
            | QuickRow::ScreenSnes => {
                if let Some(row) = row.child() {
                    let row = row.shown(&self.hidden_rows())[0];
                    self.phase = Phase::QuickMenu { row };
                }
            }
            QuickRow::EjectSave
            | QuickRow::SgbBorder
            | QuickRow::Turbo
            | QuickRow::FpsCounter
            | QuickRow::Rewind
            | QuickRow::FastForward
            | QuickRow::GbaShader
            | QuickRow::GbShader
            | QuickRow::GbcShader
            | QuickRow::GbPalettes
            | QuickRow::Rumble
            | QuickRow::HomeWifi
            | QuickRow::Bluetooth
            | QuickRow::AutoTime
            | QuickRow::Clock24
            | QuickRow::NightShift
            | QuickRow::RaToggle
            | QuickRow::GbcBlackBorder
            | QuickRow::GbBlackBorder
            | QuickRow::GbaBlackBorder
            | QuickRow::Theme
            | QuickRow::Recents
            | QuickRow::Deck
            | QuickRow::FavoriteMark
            | QuickRow::FavoriteGold
            | QuickRow::ShowTitles
            | QuickRow::DustWear
            | QuickRow::Wallpaper
            | QuickRow::WallpaperTint
            | QuickRow::Resume
            | QuickRow::States
            | QuickRow::Instructions
            | QuickRow::Cheats
            | QuickRow::NoStates
            | QuickRow::NoCheats
            | QuickRow::NoInstructions
            | QuickRow::Achievements
            | QuickRow::GameScreenshots
            | QuickRow::Settings
            | QuickRow::ExitGame
            | QuickRow::PlayScreen
            | QuickRow::PlayGameplay
            | QuickRow::Shader
            | QuickRow::Palette
            | QuickRow::GbBezel
            | QuickRow::GbcBezel
            | QuickRow::GbaBezel
            | QuickRow::Bezel
            | QuickRow::ScreenLight
            | QuickRow::GbcLight
            | QuickRow::ScreenColour
            | QuickRow::GbcColour
            | QuickRow::PixelTransparency
            | QuickRow::LcdGhosting
            | QuickRow::SharpPixels
            | QuickRow::BlackBorder
            | QuickRow::GbTransparency
            | QuickRow::GbcTransparency
            | QuickRow::GbaTransparency
            | QuickRow::GbGhosting
            | QuickRow::GbcGhosting
            | QuickRow::GbaGhosting
            | QuickRow::GbSharp
            | QuickRow::GbcSharp
            | QuickRow::GbaSharp
            | QuickRow::GbaShape
            | QuickRow::GbSize
            | QuickRow::GbcSize
            | QuickRow::ScreenShape
            | QuickRow::NesSharp
            | QuickRow::SnesSharp
            | QuickRow::PsxSharp
            | QuickRow::Disc
            | QuickRow::NesSize
            | QuickRow::SnesSize
            | QuickRow::PsxSize
            | QuickRow::TvSize
            | QuickRow::AutoSleep
            | QuickRow::DeepSleep
            | QuickRow::RememberPosition
            | QuickRow::ResumeGame
            | QuickRow::Vibration
            | QuickRow::BootPicture
            | QuickRow::Sleep
            | QuickRow::Restart
            | QuickRow::PowerOff
            | QuickRow::NesCable
            | QuickRow::SnesCable
            | QuickRow::PsxCable
            | QuickRow::NesColors
            | QuickRow::SnesColors
            | QuickRow::PsxColors
            | QuickRow::NesScanlines
            | QuickRow::SnesScanlines
            | QuickRow::PsxScanlines
            | QuickRow::NesMask
            | QuickRow::SnesMask
            | QuickRow::PsxMask
            | QuickRow::NesAfterglow
            | QuickRow::SnesAfterglow
            | QuickRow::PsxAfterglow
            | QuickRow::Cable
            | QuickRow::Colors
            | QuickRow::Scanlines
            | QuickRow::Mask
            | QuickRow::Afterglow => {
                // A steps a setting on, as Right does: a switch flips, a choice goes round
                // (Roy 19-nov).
                if self.quick_value(row).is_some() {
                    self.change_setting(row, true);
                }
            }
        }
    }

    pub(super) fn change_setting(&mut self, row: QuickRow, right: bool) {
        let row = self.playing_row(row);
        if row == QuickRow::Disc {
            let n = self.disc_count().clamp(1, 5);
            let at = self.current_disc();
            let to = if right { (at + 1) % n } else { (at + n - 1) % n };
            if let Some(c) = self.seated_cart() {
                self.disc = (c.stem.clone(), to);
                self.disc_pending = Some(to);
            }
            return;
        }
        let now_ms = self.now();
        if row == QuickRow::SgbBorder {
            // Auto, the SGB's own that are in BIOS, slot.'s, none, and round again.
            let mut all = vec![0u8];
            if let Some(root) = &self.root {
                all.extend(
                    crate::core::sgb_borders_on_card(root, self.sgb_two())
                        .into_iter()
                        .map(|n| 10 + n),
                );
            }
            all.extend([1, 2]);
            let at = all
                .iter()
                .position(|b| *b == self.state.sgb_border)
                .unwrap_or(0);
            let n = all.len();
            self.state.sgb_border = all[if right {
                (at + 1) % n
            } else {
                (at + n - 1) % n
            }];
            self.sgb_border_changed = true;
            self.persist();
            return;
        }
        if row == QuickRow::GbcColour {
            let s = &mut self.state;
            s.gbc_colour = if right {
                (s.gbc_colour.min(2) + 1) % 3
            } else {
                (s.gbc_colour.min(2) + 2) % 3
            };
            self.gbc_colour_pending = Some(s.gbc_colour);
            self.persist();
            return;
        }
        if row == QuickRow::GbcLight {
            let s = &mut self.state;
            s.gbc_light = if right {
                (s.gbc_light.min(2) + 1) % 3
            } else {
                (s.gbc_light.min(2) + 2) % 3
            };
            self.persist();
            return;
        }
        if self.change_tv_setting(row, right) {
            self.tv_changed = true;
            self.persist();
            return;
        }
        if let QuickRow::Palette | QuickRow::GbPalettes = row {
            // Off, then each palette in turn, and round again.
            let s = &mut self.state;
            let at = if s.gb_palettes {
                s.gb_palette.index() + 1
            } else {
                0
            };
            let n = GbPalette::COUNT + 1;
            let to = if right {
                (at + 1) % n
            } else {
                (at + n - 1) % n
            };
            s.gb_palettes = to > 0;
            if to > 0 {
                s.gb_palette = GbPalette::all().nth(to - 1).unwrap_or(GbPalette::DEFAULT);
            }
            if self.palette_capable && row == QuickRow::Palette {
                self.palette_live = self.state.gb_palettes;
                self.palette_pending = Some(self.gb_palette());
            }
            self.persist();
            return;
        }
        if let QuickRow::GbaBezel | QuickRow::GbBezel | QuickRow::GbcBezel = row {
            let platform = match row {
                QuickRow::GbaBezel => Platform::Gba,
                QuickRow::GbBezel => Platform::Gb,
                _ => Platform::Gbc,
            };
            self.cycle_bezel(platform, right);
            self.persist();
            return;
        }
        if row == QuickRow::Wallpaper {
            self.cycle_wallpaper(right);
            self.persist();
            return;
        }
        if row == QuickRow::Recents {
            // On or off (Roy 2026-11-27: the memory and colour looks are gone).
            let _ = right;
            self.state.show_recents = !self.state.show_recents;
            self.restock_recents();
            self.persist();
            return;
        }
        if row == QuickRow::Deck {
            // On or off (Roy 29-nov); the Deck always has its spotlight.
            let _ = right;
            self.state.show_deck = !self.state.show_deck;
            self.state.deck_spotlight = true;
            self.restock_deck();
            self.persist();
            return;
        }
        if row == QuickRow::FavoriteGold && self.state.favorite_mark == FavoriteMark::Off {
            return;
        }
        if QuickRow::NIGHT_ROWS.contains(&row) && !self.state.night_shift {
            return;
        }
        if row == QuickRow::FavoriteGold {
            self.state.favorite_gold = !self.state.favorite_gold;
            self.persist();
            return;
        }
        if row == QuickRow::FavoriteMark {
            self.state.favorite_mark = self.state.favorite_mark.step(right);
            // Favourites off: the Favorites shelf goes too (Roy 2026-11-13).
            self.restock_favorites();
            self.persist();
            return;
        }
        if row == QuickRow::DustWear {
            self.state.dust_wear = !self.state.dust_wear;
            self.reface_all();
            self.persist();
            return;
        }
        if row == QuickRow::ShowTitles {
            // Fade, Always, Off, round either way: Fade first (Roy 2026-11-13).
            let at = match (self.state.show_titles, self.state.fade_titles) {
                (true, true) => 0,
                (true, false) => 1,
                (false, _) => 2,
            };
            let to = (at + if right { 1 } else { 2 }) % 3;
            self.state.show_titles = to != 2;
            self.state.fade_titles = to == 0;
            self.title_picked = None;
            self.persist();
            return;
        }
        if row == QuickRow::TimeZone {
            self.state.time_zone = self.time_zone().next(right).city();
            tell_libc_the_zone(self.time_zone());
            self.persist();
            return;
        }
        // No login from GRAVY Manager: nothing to switch on, the row shakes no.
        if row == QuickRow::RaToggle && !self.ra_login() {
            return self.refuse();
        }
        let gb_now = [self.picture_mode(false), self.picture_mode(true)];
        let tv_now = [self.tv_size(false), self.tv_size(true)];
        let framed = slot_gfx::framed(self.panel);
        let md = self.md_screen();
        let s = &mut self.state;
        match row {
            QuickRow::FastForward => {
                let to = ff_next(s.ff_speed, right);
                if to == s.ff_speed {
                    return;
                }
                s.ff_speed = to;
            }
            QuickRow::GbaShader => {
                let to = s.shader_gba.step(&Shader::GBA, right);
                if to == s.shader_gba {
                    return;
                }
                s.shader_gba = to;
            }
            QuickRow::GbShader => {
                let to = s.shader_gb.step(&Shader::GB, right);
                if to == s.shader_gb {
                    return;
                }
                s.shader_gb = to;
            }
            QuickRow::GbcShader => {
                let to = s.shader_gbc.step(&Shader::GBC, right);
                if to == s.shader_gbc {
                    return;
                }
                s.shader_gbc = to;
            }
            // Vibration off is off for the games too: Rumble stays off and locked.
            QuickRow::Rumble if !s.vibration => return,
            QuickRow::Rumble => s.rumble = !s.rumble,
            QuickRow::HomeWifi => {
                s.home_wifi_enabled = !s.home_wifi_enabled;
                self.wifi_on_at = now_ms;
                // Off: nothing is being joined any more, and what was heard is stale.
                if !s.home_wifi_enabled {
                    self.joining = None;
                    self.nearby.clear();
                    self.radio.fast_status(false);
                }
                self.radio.ask(RadioJob::Home(s.home_wifi_enabled));
                self.radio.ask(RadioJob::Time(s.auto_time && s.home_wifi_enabled));
            }
            QuickRow::Bluetooth => {
                s.bluetooth_enabled = !s.bluetooth_enabled;
                self.bt_devices.clear();
                self.bt_busy = None;
                self.bt_list_at = 0;
                self.bt_scan_at = 0;
                self.radio.bt(BtJob::Power(s.bluetooth_enabled));
            }
            // Without Wi-Fi there is no time to fetch: Auto Time stays off.
            QuickRow::AutoTime if !s.home_wifi_enabled => return,
            QuickRow::AutoTime => {
                s.auto_time = !s.auto_time;
                self.radio.ask(RadioJob::Time(s.auto_time));
            }
            QuickRow::Clock24 => s.clock_24h = !s.clock_24h,
            QuickRow::Brightness => {
                self.in_menu_slider = true;
                self.step_brightness(right);
                self.in_menu_slider = false;
                return;
            }
            QuickRow::NightShift => s.night_shift = !s.night_shift,
            // From and To are set with A, on the clock page (Roy 6-dec).
            QuickRow::NightFrom | QuickRow::NightTo => return,
            QuickRow::NightTemp => {
                s.night_temp = if right { up(s.night_temp, 1, BLUE_LIGHT_MAX) } else { s.night_temp.saturating_sub(1) };
                self.night_preview = Some((s.night_temp, self.now() + 1500));
            }
            QuickRow::Temperature => {
                self.in_menu_slider = true;
                self.adjust(if right { Action::BlueLightUp } else { Action::BlueLightDown });
                self.in_menu_slider = false;
                return;
            }
            QuickRow::RaToggle => s.achievements = !s.achievements,
            QuickRow::GbcBlackBorder => s.gbc_black_border = !s.gbc_black_border,
            QuickRow::GbBlackBorder => s.gb_black_border = !s.gb_black_border,
            QuickRow::GbaBlackBorder => s.gba_black_border = !s.gba_black_border,
            QuickRow::EjectSave => s.eject_save = !s.eject_save,
            QuickRow::Turbo => s.turbo = !s.turbo,
            QuickRow::FpsCounter => s.show_fps = !s.show_fps,
            QuickRow::Rewind => s.rewind = !s.rewind,

            QuickRow::Theme => s.appearance = s.appearance.step(right),
            QuickRow::WallpaperTint => s.wallpaper_tint = s.wallpaper_tint.step(right),
            QuickRow::Wallpaper
            | QuickRow::Recents
            | QuickRow::Deck
            | QuickRow::FavoriteMark
            | QuickRow::FavoriteGold
            | QuickRow::ShowTitles
            | QuickRow::DustWear
            | QuickRow::DateTime
            | QuickRow::TimeZone
            | QuickRow::AddNetwork
            | QuickRow::SavedNetworks
            | QuickRow::Wps
            | QuickRow::RomManager
            | QuickRow::About
            | QuickRow::TvSize
            | QuickRow::ScreenColors
            | QuickRow::SgbBorder
            | QuickRow::Nearby0
            | QuickRow::Nearby1
            | QuickRow::Nearby2
            | QuickRow::Nearby3
            | QuickRow::Nearby4
            | QuickRow::Nearby5
            | QuickRow::Nearby6
            | QuickRow::Nearby7
            | QuickRow::NearbyHeading
            | QuickRow::OtherNetwork
            | QuickRow::MineHeading
            | QuickRow::Mine0
            | QuickRow::Mine1
            | QuickRow::Mine2
            | QuickRow::Mine3
            | QuickRow::NetStatus
            | QuickRow::NetSignal
            | QuickRow::NetSecurity
            | QuickRow::NetAddress
            | QuickRow::NetForget
            | QuickRow::BtMineHeading
            | QuickRow::BtOtherHeading
            | QuickRow::BtMine0
            | QuickRow::BtMine1
            | QuickRow::BtMine2
            | QuickRow::BtMine3
            | QuickRow::BtOther0
            | QuickRow::BtOther1
            | QuickRow::BtOther2
            | QuickRow::BtOther3
            | QuickRow::BtOther4
            | QuickRow::BtOther5
            | QuickRow::Screenshots
            | QuickRow::Screen
            | QuickRow::Game
            | QuickRow::General
            | QuickRow::Network
            | QuickRow::ConnectedTo
            | QuickRow::Resume
            | QuickRow::States
            | QuickRow::Instructions
            | QuickRow::Cheats
            | QuickRow::NoStates
            | QuickRow::NoCheats
            | QuickRow::NoInstructions
            | QuickRow::ClearCache
            | QuickRow::Achievements
            | QuickRow::GameScreenshots
            | QuickRow::Settings
            | QuickRow::ExitGame
            | QuickRow::PlayScreen
            | QuickRow::PlayGameplay
            | QuickRow::Disc
            | QuickRow::Shader
            | QuickRow::Palette
            | QuickRow::ScreenGba
            | QuickRow::ScreenGbc
            | QuickRow::ScreenGb
            | QuickRow::GbBezel
            | QuickRow::GbcBezel
            | QuickRow::GbaBezel
            | QuickRow::Bezel
            | QuickRow::Buttons
            | QuickRow::Sleep
            | QuickRow::Restart
            | QuickRow::PowerOff
            | QuickRow::GbPalettes
            // Mapped to this system's own row above.
            | QuickRow::ScreenLight
            | QuickRow::GbcLight
            | QuickRow::ScreenColour
            | QuickRow::GbcColour
            | QuickRow::PixelTransparency
            | QuickRow::LcdGhosting
            | QuickRow::SharpPixels
            | QuickRow::BlackBorder
            | QuickRow::ScreenNes
            | QuickRow::NightSchedule
            | QuickRow::ScreenSnes
            | QuickRow::NesCable
            | QuickRow::SnesCable
            | QuickRow::PsxCable
            | QuickRow::NesColors
            | QuickRow::SnesColors
            | QuickRow::PsxColors
            | QuickRow::NesScanlines
            | QuickRow::SnesScanlines
            | QuickRow::PsxScanlines
            | QuickRow::NesMask
            | QuickRow::SnesMask
            | QuickRow::PsxMask
            | QuickRow::NesAfterglow
            | QuickRow::SnesAfterglow
            | QuickRow::PsxAfterglow
            | QuickRow::Cable
            | QuickRow::Colors
            | QuickRow::Scanlines
            | QuickRow::Mask
            | QuickRow::Afterglow => return,

            QuickRow::GbTransparency => s.pixel_transparency_gb = !s.pixel_transparency_gb,
            QuickRow::GbcTransparency => s.pixel_transparency_gbc = !s.pixel_transparency_gbc,
            QuickRow::GbaTransparency => s.pixel_transparency_gba = !s.pixel_transparency_gba,
            QuickRow::GbSharp => s.sharp_pixels_gb = !s.sharp_pixels_gb,
            QuickRow::GbcSharp => s.sharp_pixels_gbc = !s.sharp_pixels_gbc,
            QuickRow::GbaSharp => s.sharp_pixels_gba = !s.sharp_pixels_gba,
            QuickRow::GbaShape | QuickRow::ScreenShape => s.gba_shape = !s.gba_shape,
            QuickRow::GbSize | QuickRow::GbcSize => {
                let gbc = row == QuickRow::GbcSize;
                let order = [VideoMode::Stretch, VideoMode::FillHeight, VideoMode::Actual];
                let at = order.iter().position(|m| *m == gb_now[usize::from(gbc)]).unwrap_or(2);
                let to = order[if right { (at + 1) % 3 } else { (at + 2) % 3 }];
                let (full, tall) = (to == VideoMode::Stretch, to == VideoMode::FillHeight);
                if gbc {
                    s.gbc_fullscreen = full;
                    s.gbc_fill_height = tall;
                } else {
                    s.gb_fullscreen = full;
                    s.gb_fill_height = tall;
                }
            }
            QuickRow::NesSharp => s.sharp_pixels_nes = !s.sharp_pixels_nes,
            QuickRow::SnesSharp => {
                let t = s.snes_screen(md);
                *t.sharp_pixels = !*t.sharp_pixels;
            }
            QuickRow::PsxSharp => s.sharp_pixels_psx = !s.sharp_pixels_psx,
            // 4:3, or on a 3:2 panel the whole screen too.
            QuickRow::PsxSize => s.tv_full_psx = framed && !s.tv_full_psx,
            QuickRow::NesSize | QuickRow::SnesSize => {
                let snes = row == QuickRow::SnesSize;
                // 4:3, 8:7, and on a 3:2 panel the whole screen too.
                let order: &[TvSize] = if framed {
                    &[TvSize::Tv, TvSize::Native, TvSize::Full]
                } else {
                    &[TvSize::Tv, TvSize::Native]
                };
                let at = order.iter().position(|v| *v == tv_now[usize::from(snes)]).unwrap_or(0);
                let n = order.len();
                let to = order[if right { (at + 1) % n } else { (at + n - 1) % n }];
                let (full, narrow) = (to == TvSize::Full, to == TvSize::Native);
                if snes {
                    let t = s.snes_screen(md);
                    *t.tv_full = full;
                    *t.tv_8x7 = narrow;
                } else {
                    s.tv_full_nes = full;
                    s.tv_8x7_nes = narrow;
                }
            }
            QuickRow::GbGhosting | QuickRow::GbcGhosting | QuickRow::GbaGhosting => {
                let on = match row {
                    QuickRow::GbGhosting => &mut s.lcd_ghosting_gb,
                    QuickRow::GbcGhosting => &mut s.lcd_ghosting_gbc,
                    _ => &mut s.lcd_ghosting_gba,
                };
                *on = !*on;
                self.lcd_ghosting_pending = Some(self.lcd_ghosting());
            }
            QuickRow::AutoSleep => {
                let at = AUTO_SLEEP_OPTIONS_SECS
                    .iter()
                    .position(|secs| *secs == s.auto_sleep_secs)
                    .unwrap_or(0);
                let next = if right {
                    (at + 1) % AUTO_SLEEP_OPTIONS_SECS.len()
                } else {
                    (at + AUTO_SLEEP_OPTIONS_SECS.len() - 1) % AUTO_SLEEP_OPTIONS_SECS.len()
                };
                s.auto_sleep_secs = AUTO_SLEEP_OPTIONS_SECS[next];
            }
            QuickRow::DeepSleep => {
                let n = DEEP_SLEEP_OPTIONS_MINS.len();
                let at = DEEP_SLEEP_OPTIONS_MINS
                    .iter()
                    .position(|mins| *mins == s.deep_sleep_mins)
                    .unwrap_or(0);
                let next = if right { (at + 1) % n } else { (at + n - 1) % n };
                s.deep_sleep_mins = DEEP_SLEEP_OPTIONS_MINS[next];
            }
            QuickRow::RememberPosition => {
                // Last Position, then the fixed shelves (GB by default).
                let n = START_SHELVES.len() + 1;
                let at = match s.start_shelf.as_deref().and_then(|k| START_SHELVES.iter().position(|(key, _)| *key == k)) {
                    Some(i) => i + 1,
                    None => 0,
                };
                let next = if right { (at + 1) % n } else { (at + n - 1) % n };
                s.remember_position = next == 0;
                s.start_shelf = next.checked_sub(1).map(|i| START_SHELVES[i].0.to_string());
            }
            QuickRow::Vibration => s.vibration = !s.vibration,
            QuickRow::ResumeGame => s.resume_game = !s.resume_game,
            QuickRow::BootPicture => s.boot_picture = !s.boot_picture,
        }
        if matches!(row, QuickRow::Theme) {
            self.mark_stars();
        }
        self.persist();
    }

    pub fn apply_at(&mut self, action: Action, now: Millis) {
        self.clock = now as f64;
        self.apply(action);
    }

    /// SELECT + B: the screen effects chosen for this system off, or those same ones back on.
    /// With none chosen, on brings the standard look: Dot Matrix in the DMG palette for the GB,
    /// the LCD filter for the GBC and GBA. The NES and SNES switch their TV look.
    pub(super) fn toggle_effects(&mut self) {
        if !matches!(self.phase, Phase::Inserting { .. } | Phase::Playing { .. }) {
            return;
        }
        const SHADER: u8 = 1;
        const TRANSPARENCY: u8 = 2;
        const GHOSTING: u8 = 4;
        const BORDER: u8 = 8;
        let platform = self.playing_platform();
        if platform == Platform::Psx {
            // The PlayStation's TV look, the same way as the SNES's below.
            let s = &mut self.state;
            s.tv_filter_psx = !s.tv_filter_psx;
            let chosen = s.tv_cable_psx != TvCable::Off
                || s.psx_colors != NesColors::Authentic
                || s.tv_scanlines_psx
                || s.tv_mask_psx
                || s.tv_afterglow_psx;
            let on = if !s.tv_filter_psx && !chosen {
                let d = SlotState::default();
                s.tv_filter_psx = true;
                s.tv_cable_psx = d.tv_cable_psx;
                s.psx_colors = d.psx_colors;
                s.tv_scanlines_psx = d.tv_scanlines_psx;
                s.tv_mask_psx = d.tv_mask_psx;
                s.tv_afterglow_psx = d.tv_afterglow_psx;
                true
            } else {
                s.tv_filter_psx
            };
            self.tv_changed = true;
            self.persist();
            self.hud.toast(if on { Toast::EffectsOn } else { Toast::EffectsOff }, self.now());
            return;
        }
        if platform.tv() {
            // A TV console's chosen screen effects go off and back on together; with none
            // chosen, on brings the standard TV look.
            let s = &mut self.state;
            let nes = platform == Platform::Nes;
            let md = platform == Platform::Md;
            let on = match nes {
                true => &mut s.tv_filter_nes,
                false => s.snes_screen(md).tv_filter,
            };
            *on = !*on;
            let on = *on;
            let chosen = match nes {
                true => {
                    s.tv_cable_nes != TvCable::Off
                        || s.nes_colors != NesColors::Standard
                        || s.tv_scanlines_nes
                        || s.tv_mask_nes
                        || s.tv_afterglow_nes
                }
                false => {
                    let t = s.snes_screen_now(md);
                    t.tv_cable != TvCable::Off
                        || t.colors != NesColors::Authentic
                        || t.tv_scanlines
                        || t.tv_mask
                        || t.tv_afterglow
                }
            };
            let on = if !on && !chosen {
                // Nothing was chosen to switch off: switch the standard look on instead.
                let d = SlotState::default();
                match nes {
                    true => {
                        s.tv_filter_nes = true;
                        s.tv_cable_nes = d.tv_cable_nes;
                        s.nes_colors = d.nes_colors;
                        s.tv_scanlines_nes = d.tv_scanlines_nes;
                        s.tv_mask_nes = d.tv_mask_nes;
                        s.tv_afterglow_nes = d.tv_afterglow_nes;
                    }
                    false => {
                        let t = s.snes_screen(md);
                        *t.tv_filter = true;
                        *t.tv_cable = d.tv_cable_snes;
                        *t.colors = d.snes_colors;
                        *t.tv_scanlines = d.tv_scanlines_snes;
                        *t.tv_mask = d.tv_mask_snes;
                        *t.tv_afterglow = d.tv_afterglow_snes;
                    }
                }
                true
            } else {
                on
            };
            self.tv_changed = true;
            self.persist();
            let said = if on {
                Toast::EffectsOn
            } else {
                Toast::EffectsOff
            };
            self.hud.toast(said, self.now());
            return;
        }
        let s = &mut self.state;
        let mut no_border = false;
        let (shader, transparency, ghosting, border, saved, filter) = match platform {
            Platform::Gb => (
                &mut s.shader_gb,
                &mut s.pixel_transparency_gb,
                &mut s.lcd_ghosting_gb,
                &mut s.gb_black_border,
                &mut s.effects_saved_gb,
                Shader::Grid,
            ),
            Platform::Gbc => (
                &mut s.shader_gbc,
                &mut s.pixel_transparency_gbc,
                &mut s.lcd_ghosting_gbc,
                &mut s.gbc_black_border,
                &mut s.effects_saved_gbc,
                Shader::GbcLcd,
            ),
            Platform::Gba => (
                &mut s.shader_gba,
                &mut s.pixel_transparency_gba,
                &mut s.lcd_ghosting_gba,
                &mut s.gba_black_border,
                &mut s.effects_saved_gba,
                Shader::GbaLcd,
            ),
            Platform::Nes | Platform::Snes | Platform::Psx | Platform::Md => (
                &mut s.shader_gba,
                &mut s.pixel_transparency_gba,
                &mut s.lcd_ghosting_gba,
                &mut no_border,
                &mut s.effects_saved_gba,
                Shader::GbaLcd,
            ),
        };
        let shown = (*shader != Shader::Off) as u8 * SHADER
            | *transparency as u8 * TRANSPARENCY
            | *ghosting as u8 * GHOSTING
            | *border as u8 * BORDER;
        let mut standard = false;
        let (to, on) = match shown {
            0 => match *saved {
                0 => {
                    standard = true;
                    (SHADER, true)
                }
                kept => (kept, true),
            },
            chosen => {
                *saved = chosen;
                (0, false)
            }
        };
        *shader = if to & SHADER != 0 {
            filter
        } else {
            Shader::Off
        };
        *transparency = to & TRANSPARENCY != 0;
        *ghosting = to & GHOSTING != 0;
        *border = to & BORDER != 0 && !platform.tv();
        self.lcd_ghosting_pending = Some(*ghosting);
        self.effects_off = !on;
        if standard && platform == Platform::Gb && !self.state.gb_palettes {
            self.state.gb_palettes = true;
            self.state.gb_palette = GbPalette::DEFAULT;
            if self.palette_capable {
                self.palette_live = true;
                self.palette_pending = Some(Some(GbPalette::DEFAULT));
            }
        }
        self.persist();
        let said = if on {
            Toast::EffectsOn
        } else {
            Toast::EffectsOff
        };
        self.hud.toast(said, self.now());
    }

    pub(super) fn adjust(&mut self, action: Action) -> bool {
        if action == Action::MuteToggle {
            self.mute_toggle();
            return true;
        }
        if self.in_game_menu.is_some()
            && matches!(
                action,
                Action::ShaderNext | Action::ShaderPrev | Action::PaletteNext | Action::PalettePrev
            )
        {
            return true;
        }
        // On the GBA there are no palettes: SELECT + L2 / R2 switches its screen size instead.
        let action = match action {
            Action::PaletteNext | Action::PalettePrev if self.playing_platform() == Platform::Gba => {
                Action::ScreenShape
            }
            _ => action,
        };
        // NES and SNES have no palettes either: SELECT + L2 / R2 steps the picture size.
        if let Action::PaletteNext | Action::PalettePrev = action {
            if matches!(self.playing_platform(), Platform::Nes | Platform::Snes | Platform::Md) {
                if matches!(self.phase, Phase::Playing { .. }) {
                    self.change_setting(QuickRow::TvSize, action == Action::PaletteNext);
                    let ratio = match self.tv_size(self.playing_platform() != Platform::Nes) {
                        TvSize::Tv => "4:3",
                        TvSize::Native => "8:7",
                        TvSize::Full => "3:2",
                    };
                    self.show_ratio_note(&format!("SCREEN SIZE {ratio}"));
                }
                return true;
            }
        }
        if action == Action::ShaderPrev {
            self.toggle_effects();
            return true;
        }
        if let Action::PaletteNext | Action::PalettePrev = action {
            if self.palette_live && matches!(self.phase, Phase::Playing { .. }) {
                let to = match action {
                    Action::PalettePrev => self.state.gb_palette.prev(),
                    _ => self.state.gb_palette.next(),
                };
                self.state.gb_palette = to;
                self.palette_pending = Some(Some(to));
                self.persist();
                self.hud.toast(Toast::Palette(to), self.now());
            }
            return true;
        }
        if action == Action::ScreenShape {
            if self.playing_platform() == Platform::Gba
                && !self.framed_panel()
                && matches!(self.phase, Phase::Playing { .. })
            {
                self.state.gba_shape = !self.state.gba_shape;
                self.persist_soon();
                let ratio = if self.state.gba_shape { "3:2" } else { "4:3" };
                self.show_ratio_note(&format!("SCREEN SIZE {ratio}"));
            }
            return true;
        }
        if let Action::BrightnessUp | Action::BrightnessDown = action {
            self.step_brightness(action == Action::BrightnessUp);
            return true;
        }
        let s = &self.state;
        let (kind, value) = match action {
            Action::BlueLightUp => (HudKind::BlueLight, up(s.blue_light, 1, BLUE_LIGHT_MAX)),
            Action::BlueLightDown => (HudKind::BlueLight, s.blue_light.saturating_sub(1)),
            Action::VolumeUp => (HudKind::Volume, up(self.level(), VOLUME_STEP, VOLUME_MAX)),
            Action::VolumeDown => (HudKind::Volume, self.level().saturating_sub(VOLUME_STEP)),
            _ => return false,
        };
        if kind == HudKind::Volume {
            self.remember_volume();
        }
        let level = match kind {
            HudKind::Brightness => &mut self.state.brightness,
            HudKind::BlueLight => &mut self.state.blue_light,
            HudKind::Volume if self.headphones => &mut self.state.volume_hp,
            HudKind::Volume => &mut self.state.volume,
            HudKind::Rewind | HudKind::Power => return false,
        };
        let moved = *level != value;
        *level = value;
        let unmuted = kind == HudKind::Volume && std::mem::take(self.muted_mut());
        let (shown, now) = (self.hud_value(kind, value), self.now());
        if !self.in_menu_slider {
            self.hud.show(kind, shown, self.muted(), now);
        }
        if let (HudKind::Brightness, Some(power)) = (kind, &mut self.power) {
            power.set_backlight(value + 1);
        }
        if moved || unmuted {
            self.persist_soon();
        }
        true
    }

    pub(super) fn remember_volume(&mut self) {
        if self.vol_before.len() == 2 {
            self.vol_before.remove(0);
        }
        self.vol_before
            .push((self.level(), self.muted(), self.now()));
    }

    pub(super) fn mute_toggle(&mut self) {
        let now = self.now();
        if let Some((volume, muted, _)) = self
            .vol_before
            .iter()
            .find(|(_, _, at)| now.saturating_sub(*at) <= MUTE_CHORD_MS)
            .copied()
        {
            *self.level_mut() = volume;
            *self.muted_mut() = muted;
        }
        self.vol_before.clear();
        let muted = !self.muted();
        *self.muted_mut() = muted;
        self.hud
            .show(HudKind::Volume, self.output_volume(), muted, now);
        self.persist_soon();
    }

    /// Below the lowest backlight step the picture dims in software, six steps down. The
    /// HUD shows both as one bar: dim steps first, then the backlight.
    pub(super) fn step_brightness(&mut self, brighter: bool) {
        let s = &self.state;
        let dim = match brighter {
            true => s.dim.saturating_sub(1),
            false if s.brightness == 0 => up(s.dim, 1, DIM_MAX),
            false => s.dim,
        };
        let brightness = match (brighter, dim != s.dim) {
            (_, true) => s.brightness,
            (true, false) => up(s.brightness, 1, BRIGHTNESS_MAX),
            (false, false) => s.brightness.saturating_sub(1),
        };
        let moved = (dim, brightness) != (s.dim, s.brightness);
        self.state.dim = dim;
        self.state.brightness = brightness;
        let now = self.now();
        if !self.in_menu_slider {
            self.hud
                .show(HudKind::Brightness, self.brightness_level(), self.muted(), now);
        }
        if let Some(power) = &mut self.power {
            power.set_backlight(brightness + 1);
        }
        if moved {
            self.persist_soon();
        }
    }

    /// The whole screen's colour, set in Screen Calibration.
    /// Screen Calibration's white point, curves and contrast, for the final blit.
    pub fn screen_calibration(&self) -> &slot_gfx::Calibration {
        self.calibrate.shown()
    }
}
