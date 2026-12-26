use std::path::Path;
use std::time::{Duration, Instant};

use slot::panel_rate::PanelRate;

/// The files BaseOS 1.6 has, as plain ones: a write to `reset` changes nothing else here.
fn panel(dir: &Path) {
    for (name, mhz) in [
        ("safe_min_mhz", "48000\n"),
        ("safe_max_mhz", "60500\n"),
        ("refresh_mhz", "59660\n"),
    ] {
        std::fs::write(dir.join(name), mhz).unwrap();
    }
}

fn live(dir: &Path) -> String {
    std::fs::read_to_string(dir.join("refresh_mhz")).unwrap().trim().to_string()
}

fn wait_for(mut done: impl FnMut() -> bool) -> bool {
    let until = Instant::now() + Duration::from_secs(3);
    while Instant::now() < until {
        if done() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    false
}

#[test]
fn an_older_baseos_has_no_panel_rate() {
    let dir = tempfile::tempdir().unwrap();
    assert!(PanelRate::open(dir.path()).is_none());
    assert!(PanelRate::open(&dir.path().join("missing")).is_none());
}

#[test]
fn a_pal_game_gets_its_rate_and_the_stock_one_comes_back() {
    let dir = tempfile::tempdir().unwrap();
    panel(dir.path());
    let mut rate = PanelRate::open(dir.path()).unwrap();
    rate.want(49_701);
    assert!(wait_for(|| live(dir.path()) == "49701"));
    let mut period = None;
    assert!(wait_for(|| {
        period = period.or(rate.changed());
        period.is_some()
    }));
    assert_eq!(period.unwrap().as_micros(), 20_120);
    assert!(rate.changed().is_none(), "one change, told twice");
    rate.want(0);
    assert!(wait_for(|| dir.path().join("reset").exists()));
}

#[test]
fn a_rate_outside_the_safe_range_is_not_set() {
    let dir = tempfile::tempdir().unwrap();
    panel(dir.path());
    let mut rate = PanelRate::open(dir.path()).unwrap();
    rate.want(61_168);
    rate.want(30_000);
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(live(dir.path()), "59660");
}

#[test]
fn the_rate_is_set_again_after_a_deep_sleep_put_the_stock_one_back() {
    let dir = tempfile::tempdir().unwrap();
    panel(dir.path());
    let mut rate = PanelRate::open(dir.path()).unwrap();
    rate.want(50_007);
    assert!(wait_for(|| live(dir.path()) == "50007"));
    std::thread::sleep(Duration::from_millis(50));
    std::fs::write(dir.path().join("refresh_mhz"), "59660\n").unwrap();
    assert!(wait_for(|| live(dir.path()) == "50007"));
}

#[test]
fn closing_leaves_the_stock_rate() {
    let dir = tempfile::tempdir().unwrap();
    panel(dir.path());
    let mut rate = PanelRate::open(dir.path()).unwrap();
    rate.want(50_007);
    assert!(wait_for(|| live(dir.path()) == "50007"));
    drop(rate);
    assert!(dir.path().join("reset").exists());
}
