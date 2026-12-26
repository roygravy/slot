macro_rules! eprintln {
    ($($arg:tt)*) => {{
        use std::io::Write as _;
        let _ = writeln!(std::io::stderr(), $($arg)*);
    }};
}

mod atomic;
mod cart_marker;
pub mod cart_shell;
mod config;
mod core;
pub mod gb;
pub mod header_index;
mod gb_palette;
mod gba;
pub mod ini;
pub mod md;
mod platform;
pub mod rename;
mod ring;
mod scan;
mod slot_state;
pub mod snes;
mod stamp;
pub mod wear;
pub mod wifi;
mod zone;

pub use atomic::{atomic_write, sweep_temps};
pub use cart_marker::{
    forget_label_removed, forget_no_label, has_no_label, label_removed, markers, note_label_removed,
    note_no_label, expire_no_labels, write_marker, CART_MARKER_FILE, NO_LABEL_FILE, REMOVED_LABEL_FILE,
};
pub use cart_shell::{
    write_choice as write_shell_choice, Outline, ShellChoice, ShellFinish, CART_SHELL_FILE,
    LABELS_SHELL_FILE,
};
pub use config::{move_config, CONFIG_DIR};
pub use core::{
    core_for, core_for_platform, read_selected_cores, write_selected_core, Core, SELECTED_CORE_FILE,
};
pub use gb_palette::GbPalette;
pub use gba::{header_clean, header_code, header_title, header_title_code, cached_code as gba_cached_code};
pub use platform::{set_america, Platform, MD_CANVAS, PSX_CANVAS, TV_CANVAS};
/// What a game's achievements stood at when it was last played, for the GRAVY Manager:
/// `<system>/<game>.tsv`, first `unlocked total points points_total`, then the newest unlocked
/// ones as `badge unlock_time points title`.
pub const ACHIEVEMENTS_DIR: &str = "Config/Achievements";
pub use rename::{forget_game, move_game, tidy_game_names};
pub use ring::{StateEntry, StateRing, RING_MAX};
pub use scan::{initial, disc_number, disc_marker, cue_files, disc_files, game_files, platform_dirs, is_hidden, listing, scan, sibling_discs, sort_key, Cart, StoreError, SGB_STEM};
pub use slot_state::{
    list_members, on_list, reload_lists, set_on_list, read_slot_state, write_slot_state, Appearance, SnesScreen, SnesScreenNow, BezelPick, FavoriteMark, NesColors, Recent, Shader, SlotState, TvCable,
    WallpaperPick, WallpaperTint, AUTO_SLEEP_DEFAULT_SECS, AUTO_SLEEP_OPTIONS_SECS, DEEP_SLEEP_DEFAULT_MINS, DEEP_SLEEP_OPTIONS_MINS, BLUE_LIGHT_MAX,
    BRIGHTNESS_MAX, DIM_MAX, FF_SPEEDS, FF_SPEED_DEFAULT, RECENTS_MAX, UTC_OFFSET_MAX,
    UTC_OFFSET_MIN, VOLUME_MAX,
};
pub use zone::{posix_fixed, zone_named, Summer, Zone, ZONES};
pub use stamp::{
    civil_from_days, days_from_civil, days_in_month, format_stamp, parse_stamp, stamp_now,
};
