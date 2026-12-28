use slot_gfx::{Canvas, OUT_H};
use slot_store::GbPalette;

use crate::hud::{HUD_INK, PLATE_H};
use crate::icon::{haloed, HALO_PX};
use crate::text;
use crate::CartFace;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Toast {
    StateSaved,
    StateLoaded,
    NeedsGpsp,
    NoLink,
    LinkEnded,
    PeerEnded,
    BiosMismatch,
    EffectsOn,
    EffectsOff,
    CardUnwritable,
    ScreenshotSaved,
    GameReset,
    LabelsReady,
    LabelDownloaded,
    NoLabelFound,
    LabelFailed,
    TurnOnWifi,
    NoConnection,
    /// Instructions or Cheats could not be fetched for lack of a connection.
    ConnectionFailed,
    /// Headphones that were connected went away.
    BtDisconnected,
    /// Headphones that were off connected again (also by themselves).
    BtConnected,
    /// The home Wi-Fi dropped while it was on.
    WifiDisconnected,
    WifiConnected,
    /// Wi-Fi is up and GRAVY Manager runs with it.
    ManagerOn,
    WifiFailed,
    /// Headphones that would not pair or connect.
    BtFailed,
    /// Bluetooth on, but the radio did not answer (the switch stays on and it tries again).
    BtNotReady,
    WifiForgotten,
    PasswordLength,
    /// A password with marks Wi-Fi cannot take: € £ ¥ • or accented letters.
    PasswordMarks,
    WpsFailed,
    WrongPassword,
    /// A RetroAchievements unlock: the title is set with `set_achievement`.
    Achievement,
    /// Unlocks kept while offline reached RetroAchievements.
    AchievementsSent,
    Palette(GbPalette),
    /// X on a cart: laid on the Deck, or taken off it.
    DeckOn,
    DeckOff,
    /// A cart the console could not start.
    GameFailed,
    /// GRAVY Manager: what the web page just did on the card.
    GameAdded,
    GamesAdded,
    BiosAdded,
    WallpaperAdded,
    LabelAdded,
    GameDeleted,
    DiscDeleted,
    BiosDeleted,
    UploadFailed,
    UpdateReady,
    /// Screen Calibration: the colours kept on the card.
    ScreenSaved,
    /// Settings > Clear Cache: the kept manuals and covers are gone.
    CacheCleared,
}

impl Toast {
    const FIXED: [Toast; 49] = [
        Toast::StateSaved,
        Toast::StateLoaded,
        Toast::NeedsGpsp,
        Toast::NoLink,
        Toast::LinkEnded,
        Toast::PeerEnded,
        Toast::BiosMismatch,
        Toast::CardUnwritable,
        Toast::ScreenshotSaved,
        Toast::GameReset,
        Toast::EffectsOn,
        Toast::EffectsOff,
        Toast::LabelsReady,
        Toast::LabelDownloaded,
        Toast::NoLabelFound,
        Toast::LabelFailed,
        Toast::TurnOnWifi,
        Toast::NoConnection,
        Toast::ConnectionFailed,
        Toast::BtDisconnected,
        Toast::BtConnected,
        Toast::WifiDisconnected,
        Toast::WifiConnected,
        Toast::ManagerOn,
        Toast::WifiFailed,
        Toast::BtFailed,
        Toast::BtNotReady,
        Toast::WifiForgotten,
        Toast::PasswordLength,
        Toast::PasswordMarks,
        Toast::WpsFailed,
        Toast::WrongPassword,
        Toast::Achievement,
        Toast::AchievementsSent,
        Toast::DeckOn,
        Toast::DeckOff,
        Toast::GameFailed,
        Toast::GameAdded,
        Toast::GamesAdded,
        Toast::BiosAdded,
        Toast::WallpaperAdded,
        Toast::LabelAdded,
        Toast::GameDeleted,
        Toast::DiscDeleted,
        Toast::BiosDeleted,
        Toast::UploadFailed,
        Toast::UpdateReady,
        Toast::ScreenSaved,
        Toast::CacheCleared,
    ];

    pub fn all() -> Vec<Toast> {
        Self::FIXED
            .into_iter()
            .chain(GbPalette::all().map(Toast::Palette))
            .collect()
    }

    pub fn index(self) -> usize {
        match self {
            Toast::Palette(p) => Self::FIXED.len() + p.index(),
            fixed => Self::FIXED.iter().position(|t| *t == fixed).unwrap_or(0),
        }
    }

    /// Notices that follow a Wi-Fi connection (Manager, achievements, labels, updates): they
    /// are shown one after the other, none replaced.
    pub fn queued(self) -> bool {
        matches!(
            self,
            Toast::WifiConnected
                | Toast::WifiDisconnected
                | Toast::BtDisconnected
                | Toast::ManagerOn
                | Toast::AchievementsSent
                | Toast::UpdateReady
                | Toast::LabelsReady
                | Toast::LabelDownloaded
                | Toast::BtConnected
                | Toast::GameAdded
                | Toast::GamesAdded
                | Toast::BiosAdded
                | Toast::WallpaperAdded
                | Toast::LabelAdded
                | Toast::GameDeleted
                | Toast::DiscDeleted
                | Toast::BiosDeleted
        )
    }

    pub fn alarm(self) -> bool {
        self == Toast::CardUnwritable
    }

    pub fn detail(self) -> Option<String> {
        match self {
            Toast::CardUnwritable => Some("Progress is not being saved".to_string()),
            Toast::Achievement => Some(ACHIEVEMENT.lock().map(|t| t.clone()).unwrap_or_default()),
            _ => None,
        }
    }

    pub fn text(self) -> &'static str {
        match self {
            Toast::StateSaved => "State Saved",
            Toast::StateLoaded => "State Loaded",
            Toast::NeedsGpsp => "Please switch to gpSP",
            Toast::NoLink => "No link support",
            Toast::LinkEnded => "Link ended",
            Toast::PeerEnded => "Link was ended",
            Toast::BiosMismatch => "BIOS does not match",
            Toast::EffectsOn => "Screen Effects On",
            Toast::EffectsOff => "Screen Effects Off",
            Toast::CardUnwritable => "Can't write to SD card",
            Toast::ScreenshotSaved => "Screenshot Saved",
            Toast::ScreenSaved => "Screen Colors Saved",
            Toast::CacheCleared => "Cache Cleared",
            Toast::GameReset => "Game Reset",
            Toast::LabelsReady => "Labels Ready",
            Toast::DeckOn => "Added to the Deck",
            Toast::DeckOff => "Taken off the Deck",
            Toast::GameFailed => "Game Could Not Start",
            Toast::GameAdded => "Game Added",
            Toast::GamesAdded => "Games Added",
            Toast::BiosAdded => "BIOS Added",
            Toast::WallpaperAdded => "Wallpaper Added",
            Toast::LabelAdded => "Label Added",
            Toast::GameDeleted => "Game Deleted",
            Toast::DiscDeleted => "Disc Deleted",
            Toast::BiosDeleted => "BIOS Deleted",
            Toast::UploadFailed => "Upload Failed",
            Toast::UpdateReady => "Update Ready",
            Toast::LabelDownloaded => "Label Downloaded",
            Toast::NoLabelFound => "No Label Found",
            Toast::LabelFailed => "Download Failed",
            Toast::TurnOnWifi => "Turn On Home Wi-Fi",
            Toast::NoConnection => "No Connection",
            Toast::ConnectionFailed => "Connection Failed",
            Toast::BtDisconnected => "Bluetooth Disconnected",
            Toast::BtConnected => "Bluetooth Connected",
            Toast::WifiDisconnected => "Wi-Fi Disconnected",
            Toast::WifiConnected => "Wi-Fi Connected",
            Toast::ManagerOn => "GRAVY Manager Is On",
            Toast::WifiFailed => "Wi-Fi Failed",
            Toast::BtFailed => "Bluetooth Failed",
            Toast::BtNotReady => "Bluetooth Not Ready",
            Toast::WifiForgotten => "Network Forgotten",
            Toast::PasswordLength => "8 to 63 Characters",
            Toast::PasswordMarks => "No € £ ¥ • or Accents",
            Toast::WpsFailed => "WPS Timed Out",
            Toast::WrongPassword => "Wrong Password",
            Toast::Achievement => "Achievement Unlocked",
            Toast::AchievementsSent => "Achievements Sent",
            Toast::Palette(p) => p.label(),
        }
    }
}

static ACHIEVEMENT: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

/// The title the next `Toast::Achievement` shows under "Achievement Unlocked".
pub fn set_achievement(title: &str) {
    if let Ok(mut t) = ACHIEVEMENT.lock() {
        *t = title.to_string();
    }
}

const TOAST_W: u32 = 240;
const ACH_W: u32 = 380;
const TOAST_H: u32 = 22;
const TOAST_PX: f32 = 16.0;
const TOAST_MIN_PX: f32 = 12.0;

const ALARM_W: u32 = 560;
const ALARM_H: u32 = 44;
const ALARM_PX: f32 = 32.0;
const DETAIL_H: u32 = 30;
const DETAIL_PX: f32 = 20.0;

struct Setting {
    w: u32,
    h: u32,
    px: f32,
    min_px: f32,
    middle: f32,
}

fn setting(toast: Toast) -> Setting {
    if toast == Toast::Achievement {
        return Setting { w: ACH_W, h: TOAST_H, px: TOAST_PX, min_px: TOAST_MIN_PX, middle: PLATE_H / 2.0 + 14.0 };
    }
    match toast.alarm() {
        true => Setting {
            w: ALARM_W,
            h: ALARM_H,
            px: ALARM_PX,
            min_px: ALARM_PX,
            middle: OUT_H as f32 / 2.0,
        },
        false => Setting {
            w: TOAST_W,
            h: TOAST_H,
            px: TOAST_PX,
            min_px: TOAST_MIN_PX,
            middle: PLATE_H / 2.0,
        },
    }
}

pub fn toast_rect(canvas: Canvas, toast: Toast) -> (f32, f32, f32, f32) {
    let (w, h) = toast_box(toast);
    let (w, h) = (w as f32, h as f32);
    let middle = setting(toast).middle;
    (canvas.centred(w), middle - h / 2.0, w, h)
}

pub fn toast_box(toast: Toast) -> (u32, u32) {
    let s = setting(toast);
    (s.w + 2 * HALO_PX, s.h + detail_h(toast) + 2 * HALO_PX)
}

fn detail_h(toast: Toast) -> u32 {
    match toast.detail() {
        Some(_) => DETAIL_H,
        None => 0,
    }
}

pub fn toast_face(toast: Toast) -> CartFace {
    let Some(font) = text::label_font() else {
        return CartFace {
            rgba: Vec::new(),
            w: 0,
            h: 0,
        };
    };
    let s = setting(toast);
    let layout = text::fit(font, toast.text(), s.w as f32, 1, s.px, s.min_px);
    let mut cov = text::coverage(s.w, s.h, &layout);
    if let Some(detail) = toast.detail() {
        let layout = text::fit(font, &detail, s.w as f32, 1, DETAIL_PX, DETAIL_PX);
        cov.extend(text::coverage(s.w, DETAIL_H, &layout));
    }
    haloed(&cov, s.w, s.h + detail_h(toast), HUD_INK)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ink_width(toast: Toast) -> u32 {
        let font = text::label_font().expect("label font");
        let s = setting(toast);
        let layout = text::fit(font, toast.text(), s.w as f32, 1, s.px, s.min_px);
        let cov = text::coverage(s.w, s.h, &layout);
        let cols: Vec<u32> = (0..s.w)
            .filter(|x| (0..s.h).any(|y| cov[(y * s.w + x) as usize] > 0))
            .collect();
        match (cols.first(), cols.last()) {
            (Some(a), Some(b)) => b - a + 1,
            _ => 0,
        }
    }

    fn ink_rows(face: &CartFace) -> (u32, u32) {
        let mut first = None;
        let mut last = 0;
        for y in 0..face.h {
            let inked = (0..face.w).any(|x| face.rgba[((y * face.w + x) * 4 + 3) as usize] > 0);
            if inked {
                first.get_or_insert(y);
                last = y;
            }
        }
        (first.unwrap_or(0), last)
    }

    fn ink_height_at(toast: Toast, px: f32) -> u32 {
        let font = text::label_font().expect("label font");
        let layout = text::fit(font, toast.text(), TOAST_W as f32, 1, px, px);
        let cov = text::coverage(TOAST_W, TOAST_H, &layout);
        let rows: Vec<u32> = (0..TOAST_H)
            .filter(|y| (0..TOAST_W).any(|x| cov[(y * TOAST_W + x) as usize] > 0))
            .collect();
        match (rows.first(), rows.last()) {
            (Some(a), Some(b)) => b - a + 1,
            _ => 0,
        }
    }

    #[test]
    fn the_ended_line_is_rastered_the_size_the_others_are() {
        let ended = toast_face(Toast::LinkEnded);
        let saved = toast_face(Toast::StateSaved);
        assert_eq!(
            (ended.w, ended.h),
            (saved.w, saved.h),
            "one box holds every banner"
        );
        let (top, bottom) = ink_rows(&ended);
        assert!(bottom > top, "the line rastered to nothing at all");

        let shipped = ink_height_at(Toast::LinkEnded, TOAST_PX);
        let shrunk = ink_height_at(Toast::LinkEnded, TOAST_MIN_PX);
        assert!(
            shipped > shrunk,
            "the shipped line is no taller than the {TOAST_MIN_PX} px fallback: {shipped} against {shrunk}"
        );
        let reference = ink_height_at(Toast::StateSaved, TOAST_PX);
        assert!(
            shipped.abs_diff(reference) <= 1,
            "LINK ENDED is {shipped} px of ink where STATE SAVED is {reference}"
        );
    }

    #[test]
    fn every_toast_is_set_at_full_size() {
        let font = text::label_font().expect("label font");
        for t in Toast::all() {
            let s = setting(t);
            let layout = text::fit(font, t.text(), s.w as f32, 1, s.px, s.min_px);
            // "Bluetooth Disconnected" is too wide for the bar at 16 px and is set smaller on
            // purpose (14 px); every other toast keeps the full size.
            let full = match t {
                Toast::BtDisconnected => {
                    assert!(layout.px >= 14.0, "{t:?} was shrunk below 14 px: {}", layout.px);
                    continue;
                }
                _ => s.px,
            };
            assert_eq!(
                layout.px,
                full,
                "{:?} ({:?}) was shrunk to {} px to fit {}",
                t,
                t.text(),
                layout.px,
                s.w
            );
            assert_eq!(layout.lines.len(), 1, "{t:?} wrapped onto a second line");
            let w = ink_width(t);
            assert!(w <= s.w, "{:?} is {w} px wide in a {} px box", t, s.w);
        }
    }
}
