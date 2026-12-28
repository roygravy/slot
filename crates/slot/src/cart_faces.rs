use std::collections::{HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;

use slot_gfx::{Compositor, TexId};
use slot_store::Cart;
use slot_ui::{cart_interior, shows_interior, CartFace};

use crate::app::{App, FaceWant};
use crate::label_cache::label_art;

const WORKERS: usize = 2;

type Key = (usize, usize);

/// A cart's face and, for a clear GBA cart, the game-coloured inside it is drawn over, with
/// the cart as it was drawn: one restyled or labelled since is drawn again.
type Built = (Key, CartFace, Option<CartFace>, Option<CartFace>, Cart);

#[derive(Default)]
struct Queue {
    jobs: VecDeque<(Key, Cart)>,
    closed: bool,
}

type Shared = Arc<(Mutex<Queue>, Condvar)>;

pub struct CartFaces {
    queue: Shared,
    built: Receiver<Built>,
    pending: HashSet<Key>,
    asked: Vec<FaceWant>,
    free: Vec<TexId>,
}

impl CartFaces {
    pub fn spawn(root: PathBuf) -> Self {
        let queue: Shared = Arc::default();
        let (outbox, built) = mpsc::channel();
        for n in 0..WORKERS {
            let (queue, outbox, root) = (queue.clone(), outbox.clone(), root.clone());
            let spawned = thread::Builder::new()
                .name(format!("slot-carts-{n}"))
                .spawn(move || work(&queue, &outbox, &root));
            if let Err(e) = spawned {
                eprintln!("slot: cart faces: worker thread failed to start: {e}");
            }
        }
        CartFaces {
            queue,
            built,
            pending: HashSet::new(),
            asked: Vec::new(),
            free: Vec::new(),
        }
    }

    pub fn sync(&mut self, app: &mut App, compositor: &mut Compositor) {
        if let Some(root) = app.root().map(|p| p.to_path_buf()) {
            for (i, platform, stem) in app.recents_photo_wants() {
                let newest = slot_store::Core::ALL
                    .iter()
                    .flat_map(|core| slot_store::StateRing::new(&root, platform, *core, &stem).list().unwrap_or_default())
                    .filter(|e| e.thumb.exists())
                    .max_by(|a, b| a.stamp.cmp(&b.stamp));
                let photo = newest.and_then(|e| slot_ui::polaroid_face(&e.thumb, app.recents_look(platform))).map(|f| {
                    (compositor.create_texture(f.w, f.h, &f.rgba), f.h as f32 / f.w as f32)
                });
                app.set_recents_photo(i, photo);
            }
        }
        self.free.extend(app.shed_faces());
        while let Ok(built) = self.built.try_recv() {
            self.place(app, compositor, built);
        }
        let wants = app.face_wants();
        if wants != self.asked {
            self.requeue(app, &wants);
            self.asked = wants;
        }
        let mut waiting: Vec<Key> = self
            .asked
            .iter()
            .filter(|w| w.on_screen)
            .map(|w| (w.shelf, w.index))
            .collect();
        while !waiting.is_empty() {
            let Ok(built) = self.built.recv() else {
                return;
            };
            let key = built.0;
            if self.place(app, compositor, built) {
                waiting.retain(|k| *k != key);
            } else {
                let wants = app.face_wants();
                self.requeue(app, &wants);
                self.asked = wants;
            }
        }
    }

    fn requeue(&mut self, app: &App, wants: &[FaceWant]) {
        let (lock, wake) = &*self.queue;
        let mut queue = lock.lock().unwrap_or_else(|e| e.into_inner());
        for (key, _) in queue.jobs.drain(..) {
            self.pending.remove(&key);
        }
        for w in wants {
            let key = (w.shelf, w.index);
            if self.pending.contains(&key) {
                continue;
            }
            if let Some(cart) = app.face_cart(w.shelf, w.index) {
                queue.jobs.push_back((key, cart.clone()));
                self.pending.insert(key);
            }
        }
        wake.notify_all();
    }

    fn texture(&mut self, compositor: &mut Compositor, face: &CartFace) -> TexId {
        match self.free.pop() {
            Some(tex) => {
                compositor.update_texture(tex, face.w, face.h, &face.rgba);
                tex
            }
            None => compositor.create_texture(face.w, face.h, &face.rgba),
        }
    }

    fn place(&mut self, app: &mut App, compositor: &mut Compositor, built: Built) -> bool {
        let (key, face, interior, rest, drawn) = built;
        self.pending.remove(&key);
        let now = app.face_cart(key.0, key.1);
        if now.is_some_and(|c| {
            c.shell != drawn.shell || c.marker != drawn.marker || c.label != drawn.label
        }) {
            // Asked for again on the next pass, as the cart is now.
            self.asked.clear();
            return false;
        }
        self.asked.retain(|w| (w.shelf, w.index) != key);
        let tex = self.texture(compositor, &face);
        self.free.extend(app.set_cart_face(key.0, key.1, tex));
        if let Some(interior) = interior {
            let tex = self.texture(compositor, &interior);
            self.free.extend(app.set_cart_interior(key.0, key.1, tex));
        }
        if let Some(rest) = rest {
            let tex = self.texture(compositor, &rest);
            self.free.extend(app.set_cart_rest(key.0, key.1, tex));
        }
        true
    }
}

impl Drop for CartFaces {
    fn drop(&mut self) {
        let (lock, wake) = &*self.queue;
        lock.lock().unwrap_or_else(|e| e.into_inner()).closed = true;
        wake.notify_all();
    }
}

fn work(queue: &Shared, outbox: &Sender<Built>, root: &Path) {
    let (lock, wake) = &**queue;
    loop {
        let (key, cart) = {
            let mut q = lock.lock().unwrap_or_else(|e| e.into_inner());
            loop {
                if q.closed {
                    return;
                }
                if let Some(job) = q.jobs.pop_front() {
                    break job;
                }
                q = wake.wait(q).unwrap_or_else(|e| e.into_inner());
            }
        };
        slot_store::header_index::verify(&cart.rom);
        let face = crate::aging::face(root, &cart, label_art(root, &cart));
        let interior = shows_interior(&cart).then(|| cart_interior(&cart));
        let rest = crate::aging::rest_face(root, &cart);
        if outbox.send((key, face, interior, rest, cart)).is_err() {
            return;
        }
    }
}
