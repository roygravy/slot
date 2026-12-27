//! The server's answers to starting a game (login, which game, its achievements, what the player
//! already has), kept on the card after each online start. A game started with no connection is
//! answered from them, so it plays and keeps its unlocks like any other.
use std::path::{Path, PathBuf};

/// Requests whose answer is worth keeping. Everything else (ping, awards) is not.
const KEPT: [&str; 5] = ["login2", "gameid", "achievementsets", "patch", "startsession"];

pub(crate) struct Cache {
    dir: PathBuf,
    user: String,
}

/// The request without who asks: `r`, plus the other fields sorted. None if not kept.
fn key(post: &str) -> Option<String> {
    let r = crate::outbox::form_get(post, "r")?;
    if !KEPT.contains(&r) {
        return None;
    }
    let mut rest: Vec<&str> = post.split('&').filter(|kv| !matches!(kv.split('=').next(), Some("u" | "t" | "p"))).collect();
    rest.sort_unstable();
    Some(rest.join("&"))
}

fn fnv(s: &str) -> u64 {
    s.bytes().fold(0xcbf29ce484222325, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3))
}

impl Cache {
    pub fn new(dir: &Path, user: &str) -> Cache {
        Cache { dir: dir.to_path_buf(), user: user.to_lowercase() }
    }

    fn file(&self, post: &str) -> Option<PathBuf> {
        Some(self.dir.join(format!("{:016x}.json", fnv(&format!("{}|{}", self.user, key(post)?)))))
    }

    /// After an answer from the server: keep it if it is one worth keeping.
    pub fn store(&self, post: &str, status: i32, body: &[u8]) {
        if status != 200 || !String::from_utf8_lossy(&body[..body.len().min(64)]).contains("\"Success\":true") {
            return;
        }
        let Some(path) = self.file(post) else { return };
        if std::fs::read(&path).is_ok_and(|old| old == body) {
            return;
        }
        let _ = std::fs::create_dir_all(&self.dir);
        let tmp = path.with_extension("tmp");
        if std::fs::write(&tmp, body).is_ok() {
            let _ = std::fs::rename(&tmp, &path);
        }
    }

    pub fn load(&self, post: &str) -> Option<Vec<u8>> {
        std::fs::read(self.file(post)?).ok()
    }
}

/// The kept answer to `startsession` lists what the player had then: add what was earned since,
/// or the game would hand those out a second time.
pub(crate) fn with_unlocks(body: &[u8], earned: &[(u32, u64)]) -> Vec<u8> {
    let text = String::from_utf8_lossy(body);
    let Some(at) = text.find("\"Unlocks\":[") else { return body.to_vec() };
    let open = at + "\"Unlocks\":[".len();
    let empty = text[open..].trim_start().starts_with(']');
    let items: Vec<String> = earned.iter().map(|(id, when)| format!("{{\"ID\":{id},\"When\":{when}}}")).collect();
    if items.is_empty() {
        return body.to_vec();
    }
    let sep = if empty { "" } else { "," };
    format!("{}{}{}{}", &text[..open], items.join(","), sep, &text[open..]).into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_ignores_who_asks() {
        let a = key("r=startsession&u=Roy&t=abc&g=7&h=0&m=ff&l=1.0").unwrap();
        let b = key("r=startsession&u=Roy&t=zzz&m=ff&g=7&h=0&l=1.0").unwrap();
        assert_eq!(a, b);
        assert!(key("r=ping&u=Roy&t=abc&g=7").is_none());
        assert!(key("r=awardachievement&a=1").is_none());
    }

    #[test]
    fn answers_are_kept_and_given_back() {
        let dir = std::env::temp_dir().join(format!("slot-cache-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let c = Cache::new(&dir, "Roy");
        let post = "r=gameid&u=Roy&t=x&m=ff";
        assert!(c.load(post).is_none());
        c.store(post, 200, br#"{"Success":false}"#);
        assert!(c.load(post).is_none());
        c.store(post, 200, br#"{"Success":true,"GameID":5}"#);
        assert_eq!(c.load("r=gameid&u=Roy&t=y&m=ff").unwrap(), br#"{"Success":true,"GameID":5}"#);
        assert!(Cache::new(&dir, "Other").load(post).is_none());
    }

    #[test]
    fn earned_since_is_added_to_the_kept_start() {
        let body = br#"{"Success":true,"Unlocks":[{"ID":1,"When":5}],"ServerNow":9}"#;
        let out = String::from_utf8(with_unlocks(body, &[(42, 100)])).unwrap();
        assert!(out.contains(r#""Unlocks":[{"ID":42,"When":100},{"ID":1,"When":5}]"#));
        let out = String::from_utf8(with_unlocks(br#"{"Success":true,"Unlocks":[]}"#, &[(42, 100)])).unwrap();
        assert!(out.contains(r#""Unlocks":[{"ID":42,"When":100}]"#));
    }
}
