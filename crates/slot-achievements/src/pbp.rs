//! PlayStation EBOOT.PBP disc images, read sector by sector for the game hash.
//! Layout (as PCSX ReARMed reads it): the PSAR part starts with "PSISOIMG00" (one disc) or
//! "PSTITLEIMG" (several discs, the first is used); an index table at +0x4000 lists blocks of
//! 16 raw sectors, zlib-packed, stored from +0x100000.
use std::ffi::{c_char, c_void, CStr};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};

const RAW: usize = 2352;
const BLOCK_SECTORS: u32 = 16;
const BLOCK: usize = RAW * BLOCK_SECTORS as usize;

pub struct Pbp {
    file: File,
    base: u64,
    index: Vec<(u32, u16)>,
    cache: Option<(u32, Vec<u8>)>,
}

fn u32_at(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]])
}

impl Pbp {
    pub fn open(path: &std::path::Path) -> Option<Pbp> {
        let mut file = File::open(path).ok()?;
        let mut head = [0u8; 0x28];
        file.read_exact(&mut head).ok()?;
        if &head[..4] != b"\0PBP" {
            return None;
        }
        let mut at = u64::from(u32_at(&head, 0x24));
        let mut sig = [0u8; 16];
        file.seek(SeekFrom::Start(at)).ok()?;
        file.read_exact(&mut sig).ok()?;
        if &sig[..10] == b"PSTITLEIMG" {
            let mut first = [0u8; 4];
            file.seek(SeekFrom::Start(at + 0x200)).ok()?;
            file.read_exact(&mut first).ok()?;
            at += u64::from(u32::from_le_bytes(first));
            file.seek(SeekFrom::Start(at)).ok()?;
            file.read_exact(&mut sig).ok()?;
        }
        if &sig[..10] != b"PSISOIMG00" {
            return None;
        }
        let mut table = vec![0u8; 0x100000 - 0x4000];
        file.seek(SeekFrom::Start(at + 0x4000)).ok()?;
        file.read_exact(&mut table).ok()?;
        let mut index = Vec::new();
        for e in table.chunks_exact(32) {
            let (off, len) = (u32_at(e, 0), u16::from_le_bytes([e[4], e[5]]));
            if len == 0 {
                break;
            }
            index.push((off, len));
        }
        if index.is_empty() {
            return None;
        }
        Some(Pbp { file, base: at + 0x100000, index, cache: None })
    }

    fn block(&mut self, n: u32) -> Option<&[u8]> {
        if self.cache.as_ref().map(|c| c.0) != Some(n) {
            let (off, len) = *self.index.get(n as usize)?;
            let mut packed = vec![0u8; usize::from(len)];
            self.file.seek(SeekFrom::Start(self.base + u64::from(off))).ok()?;
            self.file.read_exact(&mut packed).ok()?;
            let data = if usize::from(len) == BLOCK {
                packed
            } else {
                let mut out = Vec::with_capacity(BLOCK);
                flate2::read::ZlibDecoder::new(&packed[..]).read_to_end(&mut out).ok()?;
                out
            };
            self.cache = Some((n, data));
        }
        self.cache.as_ref().map(|c| &c.1[..])
    }

    /// The user data of one sector (2048 bytes of a mode 1 or mode 2 form 1 sector).
    pub fn read(&mut self, sector: u32, out: &mut [u8]) -> usize {
        let Some(block) = self.block(sector / BLOCK_SECTORS) else { return 0 };
        let at = (sector % BLOCK_SECTORS) as usize * RAW;
        let Some(raw) = block.get(at..at + RAW) else { return 0 };
        let skip = if raw[15] == 2 { 24 } else { 16 };
        let n = out.len().min(2048);
        out[..n].copy_from_slice(&raw[skip..skip + n]);
        n
    }
}

#[no_mangle]
unsafe extern "C" fn slot_pbp_open(path: *const c_char) -> *mut c_void {
    let Ok(path) = CStr::from_ptr(path).to_str() else { return std::ptr::null_mut() };
    match Pbp::open(std::path::Path::new(path)) {
        Some(p) => Box::into_raw(Box::new(p)).cast(),
        None => std::ptr::null_mut(),
    }
}

#[no_mangle]
unsafe extern "C" fn slot_pbp_read(h: *mut c_void, sector: u32, buf: *mut u8, n: usize) -> usize {
    (*h.cast::<Pbp>()).read(sector, std::slice::from_raw_parts_mut(buf, n))
}

#[no_mangle]
unsafe extern "C" fn slot_pbp_close(h: *mut c_void) {
    drop(Box::from_raw(h.cast::<Pbp>()));
}
