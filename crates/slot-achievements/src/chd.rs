//! PlayStation .chd disc images, read sector by sector for the game hash. A CD hunk holds
//! whole 2448-byte frames: 2352 bytes of sector and 96 of subcode. Track 1 starts at frame 0.
use std::ffi::{c_char, c_void, CStr};
use std::io::BufReader;

const FRAME: usize = 2448;

pub struct Disc {
    chd: chd::Chd<BufReader<std::fs::File>>,
    hunk: Vec<u8>,
    packed: Vec<u8>,
    loaded: Option<u32>,
    per_hunk: u32,
}

impl Disc {
    pub fn open(path: &std::path::Path) -> Option<Disc> {
        let file = BufReader::new(std::fs::File::open(path).ok()?);
        let chd = chd::Chd::open(file, None).ok()?;
        let size = chd.header().hunk_size() as usize;
        if size % FRAME != 0 || size == 0 {
            return None;
        }
        Some(Disc { hunk: chd.get_hunksized_buffer(), packed: Vec::new(), loaded: None, per_hunk: (size / FRAME) as u32, chd })
    }

    /// The user data of one sector (2048 bytes; raw sectors skip sync, header and subheader).
    pub fn read(&mut self, sector: u32, out: &mut [u8]) -> usize {
        let n = sector / self.per_hunk;
        if self.loaded != Some(n) {
            let Ok(mut h) = self.chd.hunk(n) else { return 0 };
            if h.read_hunk_in(&mut self.packed, &mut self.hunk).is_err() {
                return 0;
            }
            self.loaded = Some(n);
        }
        let at = (sector % self.per_hunk) as usize * FRAME;
        let raw = &self.hunk[at..at + FRAME];
        let skip = if raw[..12] == [0, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 0] {
            if raw[15] == 2 { 24 } else { 16 }
        } else {
            0
        };
        let n = out.len().min(2048);
        out[..n].copy_from_slice(&raw[skip..skip + n]);
        n
    }
}

#[no_mangle]
unsafe extern "C" fn slot_chd_open(path: *const c_char) -> *mut c_void {
    let Ok(path) = CStr::from_ptr(path).to_str() else { return std::ptr::null_mut() };
    match Disc::open(std::path::Path::new(path)) {
        Some(d) => Box::into_raw(Box::new(d)).cast(),
        None => std::ptr::null_mut(),
    }
}

#[no_mangle]
unsafe extern "C" fn slot_chd_read(h: *mut c_void, sector: u32, buf: *mut u8, n: usize) -> usize {
    (*h.cast::<Disc>()).read(sector, std::slice::from_raw_parts_mut(buf, n))
}

#[no_mangle]
unsafe extern "C" fn slot_chd_close(h: *mut c_void) {
    drop(Box::from_raw(h.cast::<Disc>()));
}
