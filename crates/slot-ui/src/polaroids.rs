use slot_gfx::TexId;
use slot_store::{parse_stamp, StateEntry};

use crate::art;
use crate::plate::{hint_row, Hint};

pub const PHOTO_W: u32 = 240;
pub const PHOTO_H: u32 = 160;

const BLANK: [u8; 3] = [0x3a, 0x3a, 0x3e];

pub const DOT: f32 = 6.0;

/// A and Y on the left, Back alone on the right (Roy 2026-11-14).
pub const LEGEND: [(&str, &str); 3] = [("A", "Load"), ("Y", "Delete"), ("B", "Back")];

pub struct PhotoFace {
    pub rgba: Vec<u8>,
    pub w: u32,
    pub h: u32,
}

pub fn photo_face(entry: &StateEntry) -> PhotoFace {
    match art::photo(&entry.thumb, PHOTO_W, PHOTO_H) {
        Some((rgba, w, h)) => PhotoFace { rgba, w, h },
        None => PhotoFace {
            rgba: std::iter::repeat_n(
                [BLANK[0], BLANK[1], BLANK[2], 255],
                (PHOTO_W * PHOTO_H) as usize,
            )
            .flatten()
            .collect(),
            w: PHOTO_W,
            h: PHOTO_H,
        },
    }
}

/// Asking before a state is deleted: B cancels on the left, A deletes on the right, and the
/// question between them.
#[derive(Clone, Copy)]
pub struct ConfirmFaces {
    pub cancel: (TexId, u32),
    pub delete: (TexId, u32),
    pub line: (TexId, u32, u32),
}

pub struct Polaroids {
    pub entries: Vec<StateEntry>,
    pub index: usize,
    faces: Vec<TexId>,
    title: Option<(TexId, u32, u32)>,
    hint_faces: Vec<TexId>,
    pub confirm: Option<ConfirmFaces>,
}

impl Polaroids {
    pub fn new(entries: Vec<StateEntry>) -> Self {
        Polaroids {
            entries,
            index: 0,
            faces: Vec::new(),
            title: None,
            hint_faces: Vec::new(),
            confirm: None,
        }
    }

    pub fn set_faces(&mut self, faces: Vec<TexId>) {
        self.faces = faces;
    }

    pub fn set_title_face(&mut self, face: Option<(TexId, u32, u32)>) {
        self.title = face;
    }

    pub fn set_hint_faces(&mut self, faces: Vec<TexId>) {
        self.hint_faces = faces;
    }

    pub fn hints(&self) -> Vec<Hint> {
        hint_row(&LEGEND)
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn selected(&self) -> Option<&StateEntry> {
        self.entries.get(self.index)
    }

    pub fn dots(&self) -> (usize, usize) {
        (self.entries.len(), self.index)
    }

    pub fn title(&self, now: &str) -> String {
        match self.selected() {
            Some(e) => Self::relative_time(&e.stamp, now),
            None => String::new(),
        }
    }

    pub fn remove_selected(&mut self) {
        if self.index >= self.entries.len() {
            return;
        }
        self.entries.remove(self.index);
        if self.index < self.faces.len() {
            self.faces.remove(self.index);
        }
        self.index = self.index.min(self.entries.len().saturating_sub(1));
    }

    pub fn left(&mut self) {
        self.index = self.index.saturating_sub(1);
    }

    pub fn right(&mut self) {
        self.index = (self.index + 1).min(self.entries.len().saturating_sub(1));
    }

    pub fn relative_time(stamp: &str, now: &str) -> String {
        const RELATIVE_WINDOW: i64 = 12 * 3600;
        let (Some(then), Some(parsed)) = (parse_stamp(stamp), parse_stamp(now)) else {
            return stamp.to_string();
        };
        let delta = parsed - then;
        if delta < 60 {
            return "just now".into();
        }
        if delta < 3600 {
            return format!("{} min ago", delta / 60);
        }
        if delta < RELATIVE_WINDOW {
            return format!("{} hr ago", delta / 3600);
        }
        format!("{} {}:{}", &stamp[..10], &stamp[11..13], &stamp[14..16])
    }
}
