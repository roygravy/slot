mod common;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use slot::app::Phase;
use slot::session::Session;
use slot_input::{Btn, Millis, RawEvent};
use slot_store::{read_slot_state, Core, Platform, StateRing};

const FRAME_MS: Millis = 16;
const DT: f32 = 1.0 / 60.0;

struct Pass {
    session: Session,
    root: PathBuf,
    now: Millis,
}

impl Pass {
    fn boot(root: &Path) -> Self {
        Pass {
            session: Session::boot(root.to_path_buf()),
            root: root.to_path_buf(),
            now: 0,
        }
    }

    fn step(&mut self) {
        self.now += FRAME_MS;
        self.session.feed([], self.now);
        self.session.update(DT);
    }

    fn event(&mut self, ev: RawEvent) {
        self.now += FRAME_MS;
        self.session.feed([ev], self.now);
        self.session.update(DT);
    }

    fn tap(&mut self, b: Btn) {
        self.event(RawEvent::Down(b));
        self.event(RawEvent::Up(b));
    }

    fn chord(&mut self, b: Btn) {
        self.event(RawEvent::Down(Btn::Select));
        self.event(RawEvent::Down(b));
        self.event(RawEvent::Up(b));
        self.event(RawEvent::Up(Btn::Select));
    }

    fn until(&mut self, what: &str, cond: impl Fn(&Session) -> bool) {
        let deadline = Instant::now() + Duration::from_secs(10);
        while !cond(&self.session) {
            assert!(Instant::now() < deadline, "timed out waiting for {what}");
            self.step();
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    fn playing(&self) -> Option<&str> {
        match self.session.app().phase() {
            Phase::Playing { cart } => Some(cart),
            _ => None,
        }
    }

    fn frame(&self) -> Option<Vec<u8>> {
        self.session.frame().map(|f| f.to_vec())
    }

    fn expect_running(&mut self) {
        self.until("a first frame", |s| s.frame().is_some());
        let held = self.frame();
        self.until("the picture to move", move |s| {
            s.frame().map(|f| f.to_vec()) != held
        });
    }

    fn ring(&self, stem: &str) -> StateRing {
        StateRing::new(&self.root, Platform::Gba, Core::Mgba, stem)
    }
}

