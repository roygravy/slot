//! Unlocks that have not reached RetroAchievements yet. An unlock is written to the card before
//! it is sent, so a console that loses power or Wi-Fi keeps it; it is sent again, with the time
//! it was earned, as soon as the server answers, even in a later game session.
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Clocks before this are not set (no battery clock): such an unlock is sent without a time.
const CLOCK_SET_AFTER: u64 = 1_735_689_600; // 2025-01-01

#[derive(Clone, PartialEq, Debug)]
pub(crate) struct Entry {
    pub id: u32,
    pub hash: String,
    /// Unix time it was earned, 0 when the clock was not set.
    pub earned: u64,
    /// The server has it. Kept as a record of what was earned, for a game started offline.
    pub sent: bool,
}

/// The game's network thread and the console outside a game may both send: one at a time,
/// and each reads the file again before it changes it, so neither loses the other's unlock.
static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

pub(crate) struct Outbox {
    path: PathBuf,
    user: String,
    token: String,
    entries: Vec<Entry>,
}

pub(crate) fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// Value of `key` in a urlencoded body.
pub(crate) fn form_get<'a>(post: &'a str, key: &str) -> Option<&'a str> {
    post.split('&').find_map(|kv| kv.strip_prefix(key)?.strip_prefix('='))
}

/// (achievement id, game hash) of an awardachievement request body.
pub(crate) fn award_of(post: &str) -> Option<(u32, String)> {
    if form_get(post, "r")? != "awardachievement" {
        return None;
    }
    Some((form_get(post, "a")?.parse().ok()?, form_get(post, "m")?.to_string()))
}

impl Outbox {
    pub fn open(path: &Path, user: &str, token: &str) -> Outbox {
        let mut o = Outbox { path: path.to_path_buf(), user: user.into(), token: token.into(), entries: Vec::new() };
        o.reload();
        o
    }

    fn reload(&mut self) {
        self.entries = std::fs::read_to_string(&self.path)
            .map(|t| t.lines().filter_map(parse_line).collect())
            .unwrap_or_default();
    }

    pub fn is_empty(&mut self) -> bool {
        self.reload();
        self.entries.iter().all(|e| e.sent)
    }

    /// Keep an unlock until the server has it. False if it could not be written.
    pub fn add(&mut self, id: u32, hash: &str, at: u64) -> bool {
        let _g = LOCK.lock();
        self.reload();
        if self.entries.iter().any(|e| e.id == id && e.hash == hash) {
            return true;
        }
        let earned = if at >= CLOCK_SET_AFTER { at } else { 0 };
        self.entries.push(Entry { id, hash: hash.into(), earned, sent: false });
        self.save()
    }

    /// The server has this unlock: it stays on the card as a record, but is never sent again.
    pub fn remove(&mut self, id: u32, hash: &str) {
        let _g = LOCK.lock();
        self.reload();
        let mut changed = false;
        for e in self.entries.iter_mut().filter(|e| e.id == id && e.hash == hash && !e.sent) {
            e.sent = true;
            changed = true;
        }
        if changed {
            self.save();
        }
    }

    /// Every id kept, sent or not, with the time earned.
    pub fn all(&mut self) -> Vec<(u32, u64)> {
        self.reload();
        self.entries.iter().map(|e| (e.id, e.earned)).collect()
    }

    /// Unlocks earned in this game that the cached start answer of the server may not hold.
    pub fn earned_in(&self, hash: &str) -> Vec<(u32, u64)> {
        self.entries.iter().filter(|e| e.hash == hash).map(|e| (e.id, e.earned)).collect()
    }

    /// The request to send for each kept unlock now: (entry, url, post).
    pub fn requests(&mut self, at: u64) -> Vec<(Entry, String, String)> {
        self.reload();
        self.entries
            .iter()
            .filter(|e| !e.sent)
            .filter_map(|e| {
                let secs = if e.earned > 0 && at >= e.earned { (at - e.earned).min(u32::MAX as u64) as u32 } else { 0 };
                let (url, post) = crate::award_request(&self.user, &self.token, e.id, &e.hash, secs)?;
                Some((e.clone(), url, post))
            })
            .collect()
    }

    fn save(&self) -> bool {
        let text: String = self.entries.iter().map(|e| format!("{} {} {} {}\n", e.id, e.hash, e.earned, u8::from(e.sent))).collect();
        write_atomic(&self.path, text.as_bytes())
    }
}

fn parse_line(line: &str) -> Option<Entry> {
    let mut it = line.split_whitespace();
    Some(Entry {
        id: it.next()?.parse().ok()?,
        hash: it.next()?.into(),
        earned: it.next()?.parse().ok()?,
        sent: it.next() == Some("1"),
    })
}

/// Temp file, flush to the card, rename: a cut-off write never damages the kept unlocks.
fn write_atomic(path: &Path, bytes: &[u8]) -> bool {
    use std::io::Write;
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let tmp = path.with_extension("tmp");
    let done = std::fs::File::create(&tmp)
        .and_then(|mut f| f.write_all(bytes).and_then(|_| f.sync_all()))
        .and_then(|_| std::fs::rename(&tmp, path));
    done.is_ok()
}

/// What the server said about a sent unlock: done with it, or try again later.
pub(crate) fn settled(status: i32, body: &str) -> bool {
    if body.contains("\"Success\":true") {
        return true;
    }
    if status == 401 || status == 403 || status >= 500 || status <= 0 {
        return false;
    }
    let lower = body.to_lowercase();
    // A token or login problem keeps the unlock; anything else the server will never accept.
    !(lower.contains("token") || lower.contains("login"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("slot-outbox-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn kept_across_restart_without_doubles() {
        let f = dir("keep").join("outbox.txt");
        let mut o = Outbox::open(&f, "Roy", "tok");
        assert!(o.add(42, "abc", 1_800_000_000));
        assert!(o.add(42, "abc", 1_800_000_500));
        assert!(o.add(43, "abc", 100)); // clock not set
        let o = Outbox::open(&f, "Roy", "tok");
        assert_eq!(o.entries.len(), 2);
        assert_eq!(o.entries[1].earned, 0);
    }

    #[test]
    fn late_send_carries_seconds_and_signature() {
        let f = dir("late").join("outbox.txt");
        let mut o = Outbox::open(&f, "Roy", "tok");
        o.add(42, "abc", 1_800_000_000);
        o.add(43, "abc", 5);
        let r = o.requests(1_800_000_090);
        assert_eq!(r.len(), 2);
        assert_eq!(form_get(&r[0].2, "o"), Some("90"));
        assert_eq!(form_get(&r[0].2, "a"), Some("42"));
        assert_eq!(form_get(&r[0].2, "h"), Some("0"));
        assert!(form_get(&r[0].2, "v").is_some());
        assert_eq!(form_get(&r[1].2, "o"), None);
        assert!(!r[0].2.contains("&t=tok&t") && r[0].2.contains("t=tok"));
    }

    #[test]
    fn answers() {
        assert!(settled(200, r#"{"Success":true}"#));
        assert!(settled(200, r#"{"Success":false,"Error":"User already has this achievement"}"#));
        assert!(!settled(200, r#"{"Success":false,"Error":"Invalid user token"}"#));
        assert!(!settled(-2, ""));
        assert!(!settled(503, ""));
    }

    #[test]
    fn award_body_is_read() {
        let post = "r=awardachievement&u=Roy&t=tok&a=7&h=0&m=ff&v=11";
        assert_eq!(award_of(post), Some((7, "ff".to_string())));
        assert_eq!(award_of("r=login2&u=Roy"), None);
    }

    #[test]
    fn two_writers_do_not_lose_each_others_unlocks() {
        let f = dir("two").join("outbox.txt");
        let mut game = Outbox::open(&f, "Roy", "tok");
        let mut menu = Outbox::open(&f, "Roy", "tok");
        assert!(game.add(1, "abc", 1_800_000_000));
        // The menu side has an old picture of the file; it must not wipe the new unlock.
        menu.remove(1, "abc");
        assert!(game.add(2, "abc", 1_800_000_001));
        let all = Outbox::open(&f, "Roy", "tok");
        assert_eq!(all.entries.len(), 2);
        assert!(all.entries[0].sent && !all.entries[1].sent);
    }
}
