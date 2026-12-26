//! Sonic & Knuckles, the lock-on cart (Roy 20-dec): A puts it in the Genesis, the camera
//! closes in until its top is the slot band, and a shelf of the Sonic carts comes down. A Sonic
//! cart goes in with the lid rolling back; the empty place plays Sonic & Knuckles alone.

use super::*;

/// Snappy, as Roy asked: the camera in and out, and the lid.
const SK_ZOOM_MS: f32 = 650.0;
const SK_UNZOOM_MS: f32 = 500.0;
const SK_LID_MS: f32 = 150.0;
/// The title on the Sonic shelf fading in.
pub(super) const SK_TITLE_IN_MS: f32 = 400.0;

impl App {
    pub fn set_sk_sets(&mut self, sets: Vec<(TexId, TexId)>) {
        self.sk_sets = Some(sets);
    }

    /// Sonic & Knuckles is going in by X: no game of its own runs then.
    pub(super) fn sk_entering(&self) -> bool {
        self.sk_entering
            && matches!(self.phase, Phase::Inserting { .. })
            && self.seated_cart().is_some_and(slot_ui::is_sk)
    }

    fn md_at(&self) -> Option<usize> {
        self.shelves.iter().position(|(r, _)| *r == Rack::Of(Platform::Md))
    }

    pub(super) fn lock_on_at(&self) -> Option<usize> {
        self.shelves.iter().position(|(r, _)| *r == Rack::LockOn)
    }

    /// The Sonic & Knuckles cart that is in: the empty place on the Sonic shelf.
    fn sk_cart(&self) -> Option<&Cart> {
        let at = self.lock_on_at()?;
        self.shelves[at].1.carts.iter().find(|c| slot_ui::is_sk(c))
    }

    /// For the core: the Sonic & Knuckles cart a seated Sonic cart is locked on to.
    pub fn sk_partner(&self) -> Option<PathBuf> {
        if !self.sk {
            return None;
        }
        // The cart chosen counts already, so the core never starts before it is known.
        let shelf = self.shelf();
        let seated = self.seated_cart().or(shelf.carts.get(shelf.index))?;
        (!slot_ui::is_sk(seated)).then(|| self.sk_cart().map(|c| c.rom.clone())).flatten()
    }

    /// Sonic & Knuckles is in: on to the shelf of the Sonic carts, the empty place first.
    pub(super) fn seat_sk(&mut self) {
        self.sk_entering = false;
        // In by now: the cart is the one chosen on the Genesis shelf.
        let chosen = self.shelf().carts.get(self.shelf().index).filter(|c| slot_ui::is_sk(c)).cloned();
        let (Some(md), Some(sk)) = (self.md_at(), chosen) else {
            return;
        };
        let mut carts: Vec<Cart> = self.shelves[md]
            .1
            .carts
            .iter()
            .filter(|c| slot_store::md::cached_is_sonic(&c.rom))
            .map(|c| Cart {
                stem: crate::core::lock_on_stem(&c.stem),
                ..c.clone()
            })
            .collect();
        // The empty place first, and chosen (Roy): S&K alone unless a Sonic cart is picked.
        carts.insert(0, sk.clone());
        let shelf = self.shelves[md].1.restocked(carts, Some(sk.stem.clone()));
        let at = match self.lock_on_at() {
            Some(at) => {
                self.shelves[at].1 = shelf;
                at
            }
            None => {
                self.shelves.push((Rack::LockOn, shelf));
                self.shelves.len() - 1
            }
        };
        self.sk = true;
        self.sk_zoom_at = Some(self.now());
        self.sk_lid.set((0.0, 0.0, self.now()));
        self.shelf_at = at;
        self.shelf_platform = slot_ui::Printed::default();
        self.slot_letter = None;
        self.shelf_named = None;
        self.name_pending = true;
    }

    /// B: Sonic & Knuckles comes out, the camera pulling back to the Genesis first.
    pub(super) fn eject_sk(&mut self) {
        let sk = self.sk_cart().cloned();
        self.sk = false;
        let (Some(md), Some(sk)) = (self.md_at(), sk) else {
            return;
        };
        let Some(i) = self.shelves[md].1.carts.iter().position(|c| c.rom == sk.rom) else {
            return;
        };
        self.shelf_mut().release_hold();
        self.sk_unzoom = Some((self.now(), self.shelf_at));
        self.sk_zoom_at = None;
        self.shelf_at = md;
        self.shelf_mut().select(i);
        self.shelf_platform = slot_ui::Printed::default();
        self.slot_letter = None;
        self.shelf_named = None;
        self.name_pending = true;
        self.phase = Phase::Ejecting {
            cart: sk.stem,
            t: -(SK_UNZOOM_MS / 1000.0 + 0.05),
        };
    }

    /// How far the camera has closed in on Sonic & Knuckles, 0 to 1; None once it has.
    pub(super) fn sk_zoom(&self) -> Option<f32> {
        let u = self.now().saturating_sub(self.sk_zoom_at?) as f32 / SK_ZOOM_MS;
        (u < 1.0).then_some(u)
    }

    pub(super) fn sk_unzoom(&self) -> Option<(f32, usize)> {
        let (at, shelf) = self.sk_unzoom?;
        let s = self.now().saturating_sub(at) as f32 / SK_UNZOOM_MS;
        (s < 1.0).then_some((s, shelf))
    }

    /// The band is Sonic & Knuckles' top now.
    pub(super) fn sk_band(&self) -> bool {
        self.sk && self.sk_zoom().is_none()
    }

    /// The lid, 0 shut to 1 rolled back: open while a Sonic cart is in or going in, shut
    /// again once it is out.
    fn sk_lid_open(&self) -> f32 {
        let want = match self.sk && self.seated_cart().is_some_and(|c| !slot_ui::is_sk(c)) {
            true => 1.0,
            false => 0.0,
        };
        let now = self.now();
        let (from, to, at) = self.sk_lid.get();
        let u = (now.saturating_sub(at) as f32 / SK_LID_MS).min(1.0);
        let here = from + (to - from) * (1.0 - (1.0 - u).powi(3));
        if want != to {
            self.sk_lid.set((here, want, now));
        }
        here
    }

    /// The band's art now: the lid's step behind, the front over the cart; once the cart is
    /// all the way in, the lid open with the cart's shade on the back.
    pub(super) fn sk_faces(&self) -> Option<(TexId, TexId)> {
        let sets = self.sk_sets.as_ref()?;
        let open = self.sk_lid_open();
        let last = slot_ui::SK_LID_FRAMES - 1;
        let step = match (open >= 1.0, &self.phase) {
            (true, Phase::Playing { .. } | Phase::Polaroids { .. }) => slot_ui::SK_LID_FRAMES,
            _ => (open * last as f32).round() as usize,
        };
        // Three models' sets, one after the other; the European is the original.
        let per = slot_ui::SK_LID_FRAMES + 1;
        let model = self.sk_cart().map_or(slot_ui::SkModel::Pal, slot_ui::sk_model_of) as usize;
        sets.get(model * per + step.min(per - 1)).copied()
    }

    /// The camera `e` of the way from Sonic & Knuckles in the Genesis to its top as the band,
    /// the Sonic shelf `come` of the way down.
    pub(super) fn draw_sk_camera(&self, e: f32, come: f32, shelf: usize, out: &mut Vec<Draw>) {
        self.draw_background(out);
        let canvas = self.canvas();
        let Some(md) = self.md_at() else {
            return;
        };
        let Some(sk) = self.shelves.get(shelf).and_then(|(_, s)| s.carts.iter().find(|c| slot_ui::is_sk(c))) else {
            return;
        };
        let a = slot_ui::sgb_seated_rect(Mould::MdSk, canvas);
        let k = slot_ui::SK_SCALE;
        let (w, h) = (slot_ui::MD_SK_CART_W as f32 * k, slot_ui::MD_SK_CART_H as f32 * k);
        let b = (
            canvas.w / 2.0 - w / 2.0,
            OUT_H as f32 - slot_ui::SK_BAND_H as f32 + slot_ui::SK_TOP,
            w,
            h,
        );
        let k = (b.2 / a.2).powf(e);
        let (x, y) = (a.0 + (b.0 - a.0) * e, a.1 + (b.1 - a.1) * e);
        let (dx, dy) = (x - k * a.0, y - k * a.1);
        if come > 0.0 {
            slot_ui::set_sk_band(true);
            self.shelves[shelf].1.draw_row_coming_down(canvas, come, out);
        }
        slot_ui::set_sk_band(false);
        let genesis = self.slot_sets.as_ref().and_then(|s| s.get(self.slot_index()).copied());
        let from = out.len();
        slot_ui::draw_slot_part(canvas, genesis, false, out);
        if let Some((_, Some(tex))) = self.shelves[md].1.find(&sk.stem) {
            out.push(Draw::Tex { x: a.0, y: a.1, w: a.2, h: a.3, tex, alpha: 1.0 });
        }
        slot_ui::draw_slot_part(canvas, genesis, true, out);
        self.draw_shelf_footer(out);
        for d in &mut out[from..] {
            zoom_draw(d, k, dx, dy, 1.0);
        }
        slot_ui::set_sk_band(self.sk_band());
    }
}
