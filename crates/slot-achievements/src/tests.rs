use super::*;

#[test]
fn login_goes_through_the_request_queue() {
    let mut c = Client::new().unwrap();
    c.login_token("Roy", "tok");
    assert_eq!(c.info().state, State::LoggingIn);
    let req = c.take_request().expect("a login request");
    assert!(req.url.contains("retroachievements.org"), "{}", req.url);
    let post = req.post.clone().unwrap_or_default();
    assert!(post.contains("r=login2") && post.contains("u=Roy"), "{post}");
    c.complete(req.id, 200, br#"{"Success":true,"User":"Roy","DisplayName":"Roy","Token":"tok","Score":10,"SoftcoreScore":0,"Messages":0}"#);
    let info = c.info();
    assert_eq!(info.state, State::LoggedIn, "{info:?}");
    assert_eq!(info.user, "Roy");
}

#[test]
fn a_gb_rom_is_hashed_whole() {
    let mut c = Client::new().unwrap();
    c.login_token("Roy", "tok");
    let login = c.take_request().unwrap();
    c.complete(login.id, 200, br#"{"Success":true,"User":"Roy","DisplayName":"Roy","Token":"tok","Score":10,"SoftcoreScore":0,"Messages":0}"#);
    let rom = vec![0u8; 32 * 1024];
    c.load_game(Console::GameBoy, &rom);
    assert_eq!(c.info().state, State::Loading);
    let req = c.take_request().expect("a game id request");
    let post = req.post.unwrap_or_default();
    assert!(post.contains("r=achievementsets"), "{post}");
    // MD5 of 32 KiB of zeros, the whole ROM for Game Boy
    assert!(post.contains("m=bb7df04e1b0a2570657527a7e108ae23"), "{post}");
}

#[test]
fn a_bad_login_fails_cleanly() {
    let mut c = Client::new().unwrap();
    c.login_token("Roy", "nope");
    let req = c.take_request().unwrap();
    c.complete(req.id, 200, br#"{"Success":false,"Error":"Invalid token"}"#);
    let info = c.info();
    assert_eq!(info.state, State::Failed);
    assert!(info.error.contains("Invalid") || !info.error.is_empty());
}

/// A tiny mode 2 disc: SYSTEM.CNF and a PS-X EXE in an ISO 9660 root, raw 2352-byte sectors.
fn tiny_disc() -> Vec<u8> {
    fn dir_rec(name: &str, lba: u32, size: u32) -> Vec<u8> {
        let mut r = vec![0u8; 33 + name.len() + (1 - name.len() % 2)];
        r[0] = r.len() as u8;
        r[2..6].copy_from_slice(&lba.to_le_bytes());
        r[10..14].copy_from_slice(&size.to_le_bytes());
        r[32] = name.len() as u8;
        r[33..33 + name.len()].copy_from_slice(name.as_bytes());
        r
    }
    let mut sectors: Vec<[u8; 2048]> = vec![[0u8; 2048]; 40];
    sectors[16][0] = 1;
    sectors[16][1..6].copy_from_slice(b"CD001");
    let root = dir_rec("\0", 20, 2048);
    sectors[16][156..156 + root.len()].copy_from_slice(&root);
    let cnf = b"BOOT = cdrom:\\SLUS_000.01;1\r\nTCB = 4\r\n";
    let mut exe = vec![0u8; 2048 + 2048];
    exe[..8].copy_from_slice(b"PS-X EXE");
    exe[0x1c..0x20].copy_from_slice(&2048u32.to_le_bytes());
    for (i, b) in exe[2048..].iter_mut().enumerate() {
        *b = (i * 7) as u8;
    }
    let mut at = 0;
    for rec in [dir_rec("\0", 20, 2048), dir_rec("\u{1}", 20, 2048), dir_rec("SYSTEM.CNF;1", 21, cnf.len() as u32), dir_rec("SLUS_000.01;1", 22, exe.len() as u32)] {
        sectors[20][at..at + rec.len()].copy_from_slice(&rec);
        at += rec.len();
    }
    sectors[21][..cnf.len()].copy_from_slice(cnf);
    sectors[22].copy_from_slice(&exe[..2048]);
    sectors[23].copy_from_slice(&exe[2048..]);
    let mut raw = Vec::new();
    for (lba, s) in sectors.iter().enumerate() {
        let mut r = vec![0u8; 24];
        r[1..11].fill(0xff);
        // The header carries the sector's time, in BCD, 150 sectors (two seconds) after the start.
        let t = lba + 150;
        let bcd = |v: usize| ((v / 10) << 4 | v % 10) as u8;
        r[12..15].copy_from_slice(&[bcd(t / 4500), bcd(t / 75 % 60), bcd(t % 75)]);
        r[15] = 2;
        raw.extend(r);
        raw.extend_from_slice(s);
        raw.extend([0u8; 280]);
    }
    raw
}

fn pbp_of(raw: &[u8]) -> Vec<u8> {
    use std::io::Write;
    let psar = 0x28usize;
    let mut out = vec![0u8; psar + 0x100000];
    out[..4].copy_from_slice(b"\0PBP");
    out[0x24..0x28].copy_from_slice(&(psar as u32).to_le_bytes());
    out[psar..psar + 10].copy_from_slice(b"PSISOIMG00");
    let mut packed_all = Vec::new();
    for (i, block) in raw.chunks(2352 * 16).enumerate() {
        let mut block = block.to_vec();
        block.resize(2352 * 16, 0);
        let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        z.write_all(&block).unwrap();
        let z = z.finish().unwrap();
        let e = psar + 0x4000 + i * 32;
        out[e..e + 4].copy_from_slice(&(packed_all.len() as u32).to_le_bytes());
        out[e + 4..e + 6].copy_from_slice(&(z.len() as u16).to_le_bytes());
        packed_all.extend(z);
    }
    out.extend(packed_all);
    out
}

fn chd_of(raw: &[u8]) -> Vec<u8> {
    let mut frames = Vec::new();
    for s in raw.chunks(2352) {
        frames.extend_from_slice(s);
        frames.extend([0u8; 96]);
    }
    let hunk = 8 * 2448;
    frames.resize(frames.len().div_ceil(hunk) * hunk, 0);
    let opts = ::chd::write::ChdWriteOptions::cd().logical_bytes(frames.len() as u64);
    let mut w = ::chd::write::ChdWriter::new(std::io::Cursor::new(Vec::new()), opts).unwrap();
    for h in frames.chunks(hunk) {
        w.write_hunk(h).unwrap();
    }
    w.finish().unwrap().into_inner()
}

fn disc_hash(path: &std::path::Path) -> String {
    let mut c = Client::new().unwrap();
    c.login_token("Roy", "tok");
    let login = c.take_request().unwrap();
    c.complete(login.id, 200, br#"{"Success":true,"User":"Roy","DisplayName":"Roy","Token":"tok","Score":10,"SoftcoreScore":0,"Messages":0}"#);
    c.load_game_file(Console::PlayStation, path);
    let info = c.info();
    let post = c.take_request().unwrap_or_else(|| panic!("no game id request: {info:?}")).post.unwrap_or_default();
    post.split('&').find_map(|p| p.strip_prefix("m=")).unwrap_or("").to_string()
}

#[test]
fn a_playstation_disc_is_hashed_from_cue_bin_iso_pbp_and_m3u() {
    let dir = std::env::temp_dir().join(format!("slot-ra-disc-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let raw = tiny_disc();
    std::fs::write(dir.join("g.bin"), &raw).unwrap();
    std::fs::write(dir.join("g.cue"), "FILE \"g.bin\" BINARY\n  TRACK 01 MODE2/2352\n    INDEX 01 00:00:00\n").unwrap();
    std::fs::write(dir.join("g.pbp"), pbp_of(&raw)).unwrap();
    std::fs::write(dir.join("g.chd"), chd_of(&raw)).unwrap();
    std::fs::write(dir.join("g.m3u"), format!("{}\n", dir.join("g.cue").display())).unwrap();
    let cue = disc_hash(&dir.join("g.cue"));
    assert_eq!(cue.len(), 32, "{cue}");
    assert_eq!(disc_hash(&dir.join("g.pbp")), cue, "pbp");
    assert_eq!(disc_hash(&dir.join("g.chd")), cue, "chd");
    assert_eq!(disc_hash(&dir.join("g.m3u")), cue, "m3u");
    let _ = std::fs::remove_dir_all(&dir);
}

/// By hand: `SLOT_TEST_DISC=/path/Game.cue cargo test -p slot-achievements real_disc -- --ignored --nocapture`
#[test]
#[ignore]
fn real_disc_hash_is_printed() {
    let Some(path) = std::env::var_os("SLOT_TEST_DISC") else { return };
    println!("HASH {}", disc_hash(std::path::Path::new(&path)));
}
