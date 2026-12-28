//! A running RetroAchievements session: the client, plus the one thread that talks to the
//! network. The game thread calls [`Session::pump`] (or [`Session::frame`]) every frame; it
//! never waits for the network.
use std::mem::ManuallyDrop;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread::JoinHandle;
use std::time::Duration;

use crate::cache::{with_unlocks, Cache};
use crate::outbox::{self, Outbox};
use crate::{Client, Completer, Console, CoreMemory, Event, Info, Request, State};
use std::ffi::c_void;

/// Status 0 never reaches rcheevos: a request that got no answer is reported as a retryable
/// error (-2), which rcheevos retries on its own.
const RETRYABLE: i32 = -2;
/// Wait for the network this long when an earlier answer is kept.
const QUICK_SECS: u64 = 4;
/// After a failed request nothing goes out for this long (the rest of a game start).
const DOWN_SECS: u64 = 30;

/// What identifies the game: the ROM's bytes, or a disc file read in place.
enum Source {
    Bytes(Vec<u8>),
    File(std::path::PathBuf),
}

pub struct Session {
    // Freed by Drop, after the network thread is done with it.
    client: ManuallyDrop<Client>,
    to_net: Option<Sender<Request>>,
    net: Option<JoinHandle<()>>,
    waiting_to_load: Option<(Console, Source)>,
    synced: Receiver<usize>,
}

impl Session {
    /// Start the network thread and log in with the saved token. `version` is slot's own
    /// version ("1.3"), sent in the User-Agent.
    pub fn new(user: &str, token: &str, version: &str, dir: &std::path::Path) -> Option<Session> {
        let mut client = Client::new()?;
        let (to_net, requests) = channel::<Request>();
        // The network thread hands each answer to rcheevos itself: reading Pokémon's 1.7 MB
        // set took 2.4 s, and on the game thread the game stood still that long (Roy). The
        // thread is joined before the client is dropped (see Drop).
        let completer = unsafe { client.completer() };
        // RetroAchievements asks every client to name itself, its version and rcheevos;
        // an unnamed client is counted as an unknown emulator.
        let agent = format!("slot-x-gravy/{version} (Linux) {}", client.user_agent_clause());
        let (synced_tx, synced) = channel::<usize>();
        let outbox = Outbox::open(&dir.join(format!("outbox-{}.txt", user.to_lowercase())), user, token);
        let cache = Cache::new(&dir.join("start"), user);
        let net = std::thread::Builder::new()
            .name("slot-ra-net".into())
            .spawn(move || net_loop(requests, completer, agent, outbox, cache, synced_tx))
            .ok()?;
        client.login_token(user, token);
        let mut session = Session {
            client: ManuallyDrop::new(client),
            to_net: Some(to_net),
            net: Some(net),
            waiting_to_load: None,
            synced,
        };
        session.forward_requests();
        Some(session)
    }

    /// See [`Client::set_memory`].
    ///
    /// # Safety
    /// Same rules as [`Client::set_memory`].
    pub unsafe fn set_memory(&mut self, console: Console, mmap: *const c_void, core: CoreMemory, ud: *mut c_void) {
        self.client.set_memory(console, mmap, core, ud);
    }

    /// Identify and load this game; it waits for the login if that is not done yet.
    pub fn load_game(&mut self, console: Console, rom: Vec<u8>) {
        self.waiting_to_load = Some((console, Source::Bytes(rom)));
        self.start_pending_load();
    }

    /// Same for a disc, from its file.
    pub fn load_game_file(&mut self, console: Console, path: std::path::PathBuf) {
        self.waiting_to_load = Some((console, Source::File(path)));
        self.start_pending_load();
    }

    fn start_pending_load(&mut self) {
        if self.waiting_to_load.is_none() {
            return;
        }
        match self.client.info().state {
            State::LoggedIn | State::GameReady | State::UnknownGame => {
                if let Some((console, source)) = self.waiting_to_load.take() {
                    let at = std::time::Instant::now();
                    let size = match source {
                        Source::Bytes(rom) => {
                            self.client.load_game(console, &rom);
                            rom.len()
                        }
                        Source::File(path) => {
                            self.client.load_game_file(console, &path);
                            0
                        }
                    };
                    slow("game identified", size, at);
                }
            }
            State::Failed => self.waiting_to_load = None,
            _ => {}
        }
    }

    fn forward_requests(&mut self) {
        while let Some(req) = self.client.take_request() {
            if let Some(tx) = &self.to_net {
                if tx.send(req).is_err() {
                    break;
                }
            }
        }
    }

    /// Start a waiting game load, then send out whatever rcheevos asked for.
    pub fn pump(&mut self) {
        self.start_pending_load();
        self.forward_requests();
    }

    /// One emulated frame. `run` false (cheats on, game paused) keeps the session alive but
    /// checks no achievements.
    pub fn frame(&mut self, run: bool) {
        self.pump();
        if run && self.client.info().state == State::GameReady {
            let at = std::time::Instant::now();
            self.client.do_frame();
            slow("frame checked", 0, at);
        } else {
            self.client.idle();
        }
        self.forward_requests();
    }

    pub fn take_event(&mut self) -> Option<Event> {
        if let Ok(n) = self.synced.try_recv() {
            return Some(Event::Synced(n));
        }
        self.client.take_event()
    }

    pub fn info(&mut self) -> Info {
        self.client.info()
    }

    pub fn client(&mut self) -> &mut Client {
        &mut self.client
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        // The game is gone at once: no memory reads, no game. The network thread may still
        // be in a request (up to 15 s on a weak Wi-Fi), longer than a closing game may take:
        // it finishes in the background and the client is freed after it, never before.
        self.client.unload_game();
        self.client.forget_memory();
        self.to_net = None;
        // SAFETY: taken once, here; the field is not used after.
        let client = unsafe { ManuallyDrop::take(&mut self.client) };
        let Some(net) = self.net.take() else { return };
        let held = std::sync::Arc::new(std::sync::Mutex::new(Some((net, client))));
        let mine = held.clone();
        let ended = std::thread::Builder::new().name("slot-ra-end".into()).spawn(move || {
            if let Some((net, client)) = mine.lock().ok().and_then(|mut h| h.take()) {
                let _ = net.join();
                drop(client);
            }
        });
        if ended.is_err() {
            // No thread to spare: wait here, as before.
            if let Some((net, client)) = held.lock().ok().and_then(|mut h| h.take()) {
                let _ = net.join();
                drop(client);
            }
        }
    }
}

fn net_loop(requests: Receiver<Request>, client: Completer, user_agent: String, mut outbox: Outbox, cache: Cache, synced: Sender<usize>) {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(15)))
        .http_status_as_error(false)
        .user_agent(&user_agent)
        .build()
        .into();
    // With a kept answer to fall back on, waiting long for the network is pointless.
    let quick: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(QUICK_SECS)))
        .http_status_as_error(false)
        .user_agent(&user_agent)
        .build()
        .into();
    // When the network last failed: for a while nothing is tried again, the kept answers are used.
    let mut link = Link::default();
    let mut last_flush = std::time::Instant::now() - Duration::from_secs(60);
    loop {
        let req = match requests.recv_timeout(Duration::from_secs(if outbox.is_empty() { 60 } else { 15 })) {
            Ok(req) => req,
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                // Wi-Fi may be back while the game runs and asks for nothing.
                flush(&agent, &mut outbox, Some(&synced));
                last_flush = std::time::Instant::now();
                continue;
            }
            Err(_) => break,
        };
        // An unlock goes to the card first; the answer decides if it may leave again.
        let award = req.post.as_deref().and_then(outbox::award_of);
        let kept = award.as_ref().is_some_and(|(id, hash)| outbox.add(*id, hash, outbox::now()));
        let kept_answer = req.post.as_deref().is_some_and(|p| cache.load(p).is_some());
        let (mut status, mut body) = match link.plan(std::time::Instant::now(), kept_answer) {
            Plan::Skip => (RETRYABLE, Vec::new()),
            plan => {
                let answer = send(if plan == Plan::Quick { &quick } else { &agent }, &req);
                link.result(std::time::Instant::now(), answer.0 == RETRYABLE);
                answer
            }
        };
        if let Some((id, hash)) = award.filter(|_| kept) {
            if outbox::settled(status, &String::from_utf8_lossy(&body)) {
                outbox.remove(id, &hash);
            } else if status == RETRYABLE || status >= 500 {
                // Offline: rcheevos is told it went through, the outbox sends it later.
                status = 200;
                body = br#"{"Success":true}"#.to_vec();
            }
        }
        if let Some(post) = req.post.as_deref() {
            cache.store(post, status, &body);
            // No connection: a game started before is answered from what the server said then.
            if status == RETRYABLE {
                if let Some(kept) = cache.load(post) {
                    status = 200;
                    body = match outbox::form_get(post, "r") {
                        Some("startsession") => match outbox::form_get(post, "m") {
                            Some(hash) => with_unlocks(&kept, &outbox.earned_in(hash)),
                            None => kept,
                        },
                        _ => kept,
                    };
                }
            }
        }
        let online = status > 0 && status < 500;
        let at = std::time::Instant::now();
        client.complete(req.id, status, &body);
        slow("answer (network thread)", body.len(), at);
        if online && !outbox.is_empty() && last_flush.elapsed() > Duration::from_secs(5) {
            flush(&agent, &mut outbox, Some(&synced));
            last_flush = std::time::Instant::now();
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Plan {
    Normal,
    /// A kept answer exists: do not wait long for the network.
    Quick,
    /// The network just failed: answer from what is kept, without trying.
    Skip,
}

/// Whether the network is worth trying: after one failure the rest of a game start does not wait.
#[derive(Default)]
struct Link {
    down_since: Option<std::time::Instant>,
}

impl Link {
    fn plan(&self, now: std::time::Instant, kept_answer: bool) -> Plan {
        if self.down_since.is_some_and(|d| now.duration_since(d) < Duration::from_secs(DOWN_SECS)) {
            Plan::Skip
        } else if kept_answer {
            Plan::Quick
        } else {
            Plan::Normal
        }
    }

    fn result(&mut self, now: std::time::Instant, failed: bool) {
        self.down_since = failed.then_some(now);
    }
}

fn send(agent: &ureq::Agent, req: &Request) -> (i32, Vec<u8>) {
    let result = match &req.post {
        Some(body) => agent
            .post(&req.url)
            .header("Content-Type", req.content_type.as_deref().unwrap_or("application/x-www-form-urlencoded"))
            .send(body.as_bytes()),
        None => agent.get(&req.url).call(),
    };
    match result {
        Ok(mut resp) => {
            let status = resp.status().as_u16() as i32;
            match resp.body_mut().read_to_vec() {
                Ok(body) => (status, body),
                Err(_) => (RETRYABLE, Vec::new()),
            }
        }
        Err(_) => (RETRYABLE, Vec::new()),
    }
}

/// Send the kept unlocks, with the time they were earned. Stops at the first sign of no network.
pub(crate) fn flush(agent: &ureq::Agent, outbox: &mut Outbox, synced: Option<&Sender<usize>>) -> usize {
    let mut sent = 0;
    for (entry, url, post) in outbox.requests(outbox::now()) {
        let req = Request { id: 0, url, post: Some(post), content_type: None };
        let (status, body) = send(agent, &req);
        if status == RETRYABLE {
            break;
        }
        if outbox::settled(status, &String::from_utf8_lossy(&body)) {
            outbox.remove(entry.id, &entry.hash);
            sent += 1;
        }
    }
    if sent > 0 {
        if let Some(tx) = synced {
            let _ = tx.send(sent);
        }
    }
    sent
}

/// Outside a game: send what is kept on the card, if anything. Returns how many went.
pub fn send_kept(dir: &std::path::Path, user: &str, token: &str, version: &str) -> usize {
    let mut outbox = Outbox::open(&dir.join(format!("outbox-{}.txt", user.to_lowercase())), user, token);
    if outbox.is_empty() {
        return 0;
    }
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(QUICK_SECS)))
        .http_status_as_error(false)
        .user_agent(format!("slot-x-gravy/{version} (Linux) rcheevos"))
        .build()
        .into();
    flush(&agent, &mut outbox, None)
}

/// slot.log: which step of achievements held the game up, and on how many bytes.
fn slow(what: &str, bytes: usize, at: std::time::Instant) {
    let ms = at.elapsed().as_secs_f64() * 1000.0;
    if ms > 50.0 {
        eprintln!("slot: ra: {what} took {ms:.1} ms ({bytes} bytes)");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[test]
    fn one_failure_ends_the_waiting_for_the_rest_of_the_start() {
        let t0 = Instant::now();
        let mut link = Link::default();
        // The first request waits only briefly when an answer is kept, long when not.
        assert_eq!(link.plan(t0, true), Plan::Quick);
        assert_eq!(link.plan(t0, false), Plan::Normal);
        link.result(t0, true);
        // The next requests of this start do not touch the network at all.
        for s in 1..DOWN_SECS {
            assert_eq!(link.plan(t0 + Duration::from_secs(s), true), Plan::Skip);
            assert_eq!(link.plan(t0 + Duration::from_secs(s), false), Plan::Skip);
        }
        // Later one request tries again; a good answer clears it.
        let later = t0 + Duration::from_secs(DOWN_SECS);
        assert_eq!(link.plan(later, true), Plan::Quick);
        link.result(later, false);
        assert_eq!(link.plan(later, true), Plan::Quick);
        // Worst case for a game start: one short wait, however many requests follow.
        assert!(QUICK_SECS <= 5);
    }
}

/// Ids of the achievements kept on the card as earned (sent or not), with the time earned.
/// Achievement ids are the same in every game, so no game is needed to look them up.
pub fn kept_ids(dir: &std::path::Path, user: &str) -> Vec<(u32, u64)> {
    let mut outbox = Outbox::open(&dir.join(format!("outbox-{}.txt", user.to_lowercase())), user, "");
    outbox.all()
}
