use crate::draw::{Canvas, Draw, TexId, OUT_H, OUT_W};
use crate::plate::{
    arrows_hint_face, centred_hints, hint_face, tint_mask, UndoFace, HINT_H, LEGEND_GAP,
};
use crate::power_menu::{MENU_H, MENU_INK, MENU_PAD};
use crate::text;
use crate::theme::{self, Ink};

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum QuickRow {
    /// RetroAchievements: the big button on top of the in-game menu.
    Achievements,
    /// Game Settings' Gameplay tab: RetroAchievements on or off (main menu only).
    RaToggle,
    FastForward,
    Screen,
    Rumble,
    GbcBlackBorder,
    GbBlackBorder,
    GbaBlackBorder,
    BlackBorder,
    GbcLight,
    ScreenLight,
    GbcColour,
    ScreenColour,
    GbTransparency,
    GbcTransparency,
    GbaTransparency,
    GbGhosting,
    GbcGhosting,
    GbaGhosting,
    DateTime,
    About,
    GbaShader,
    GbShader,
    Game,
    EjectSave,
    Turbo,
    FpsCounter,
    Rewind,
    GbPalettes,
    Theme,
    Wallpaper,
    General,
    Recents,
    Deck,
    ShowTitles,
    DustWear,
    WallpaperTint,
    GbcShader,
    Resume,
    States,
    Cheats,
    /// The game's real manual as a manual, in the in-game menu (v1.3.3).
    Instructions,
    /// General > Settings: forget the saved manuals and covers (they are fetched again).
    ClearCache,
    Settings,
    ExitGame,
    Screenshots,
    GameScreenshots,
    PlayScreen,
    PlayGameplay,
    Shader,
    Palette,
    ScreenGba,
    GbBezel,
    GbcBezel,
    Bezel,
    GbaBezel,
    ScreenGbc,
    ScreenGb,
    AutoSleep,
    DeepSleep,
    PixelTransparency,
    LcdGhosting,
    RememberPosition,
    ResumeGame,
    BootPicture,
    FavoriteMark,
    FavoriteGold,
    Vibration,
    Buttons,
    Sleep,
    Restart,
    PowerOff,
    HomeWifi,
    Network,
    ConnectedTo,
    AddNetwork,
    SavedNetworks,
    Wps,
    RomManager,
    AutoTime,
    TimeZone,
    Clock24,
    Brightness,
    Temperature,
    NightShift,
    NightSchedule,
    NightFrom,
    NightTo,
    NightTemp,
    ScreenNes,
    ScreenSnes,
    NesCable,
    NesColors,
    NesScanlines,
    NesMask,
    NesAfterglow,
    SnesCable,
    SnesColors,
    SnesScanlines,
    SnesMask,
    SnesAfterglow,
    PsxCable,
    PsxColors,
    PsxScanlines,
    PsxMask,
    PsxAfterglow,
    Cable,
    Colors,
    Scanlines,
    Mask,
    Afterglow,
    SgbBorder,
    Nearby0,
    Nearby1,
    Nearby2,
    Nearby3,
    Nearby4,
    Nearby5,
    Nearby6,
    Nearby7,
    NearbyHeading,
    OtherNetwork,
    /// The networks the console has joined before, listed under their heading.
    MineHeading,
    Mine0,
    Mine1,
    Mine2,
    Mine3,
    NetStatus,
    NetSignal,
    NetSecurity,
    NetAddress,
    NetForget,
    GbSharp,
    GbcSharp,
    GbaSharp,
    GbaShape,
    /// Screen Size of the Game Boy and the Game Boy Color: 4:3, 10:9 or whole steps.
    GbSize,
    GbcSize,
    SharpPixels,
    /// In game: the GBA's Screen Shape row (other systems have none).
    ScreenShape,
    /// General: Screen Calibration, the panel's colours set by eye on the console itself.
    ScreenColors,
    /// Wi-Fi & Bluetooth's second tab: the radio, the headphones paired, and others nearby.
    Bluetooth,
    BtMineHeading,
    BtMine0,
    BtMine1,
    BtMine2,
    BtMine3,
    BtOtherHeading,
    BtOther0,
    BtOther1,
    BtOther2,
    BtOther3,
    BtOther4,
    BtOther5,
    /// Sharp Pixels and, on a 3:2 panel, Screen Size for the NES and SNES; in game TvSize
    /// stands for whichever of the two is in the slot.
    NesSharp,
    SnesSharp,
    NesSize,
    SnesSize,
    /// The PlayStation's own screen rows, in game only.
    PsxSharp,
    PsxSize,
    TvSize,
    /// A multi-disc PlayStation game: the disc in the drive, swapped as on the console.
    Disc,
    /// Names only: what the empty States, Cheats and Instructions rows are called.
    NoStates,
    NoCheats,
    NoInstructions,
}

impl QuickRow {
    pub const ALL: [QuickRow; 165] = [
        QuickRow::Achievements,
        QuickRow::RaToggle,
        QuickRow::FastForward,
        QuickRow::Screen,
        QuickRow::Rumble,
        QuickRow::GbcBlackBorder,
        QuickRow::GbBlackBorder,
        QuickRow::GbaBlackBorder,
        QuickRow::BlackBorder,
        QuickRow::GbcLight,
        QuickRow::ScreenLight,
        QuickRow::GbcColour,
        QuickRow::ScreenColour,
        QuickRow::GbTransparency,
        QuickRow::GbcTransparency,
        QuickRow::GbaTransparency,
        QuickRow::GbGhosting,
        QuickRow::GbcGhosting,
        QuickRow::GbaGhosting,
        QuickRow::DateTime,
        QuickRow::About,
        QuickRow::GbaShader,
        QuickRow::GbShader,
        QuickRow::Game,
        QuickRow::EjectSave,
        QuickRow::Turbo,
        QuickRow::FpsCounter,
        QuickRow::Rewind,
        QuickRow::GbPalettes,
        QuickRow::Theme,
        QuickRow::Wallpaper,
        QuickRow::General,
        QuickRow::Recents,
        QuickRow::Deck,
        QuickRow::ShowTitles,
        QuickRow::DustWear,
        QuickRow::WallpaperTint,
        QuickRow::GbcShader,
        QuickRow::Resume,
        QuickRow::States,
        QuickRow::Cheats,
        QuickRow::Instructions,
        QuickRow::ClearCache,
        QuickRow::Settings,
        QuickRow::ExitGame,
        QuickRow::Screenshots,
        QuickRow::GameScreenshots,
        QuickRow::PlayScreen,
        QuickRow::PlayGameplay,
        QuickRow::Shader,
        QuickRow::Palette,
        QuickRow::ScreenGba,
        QuickRow::GbBezel,
        QuickRow::GbcBezel,
        QuickRow::Bezel,
        QuickRow::GbaBezel,
        QuickRow::ScreenGbc,
        QuickRow::ScreenGb,
        QuickRow::AutoSleep,
        QuickRow::DeepSleep,
        QuickRow::PixelTransparency,
        QuickRow::LcdGhosting,
        QuickRow::RememberPosition,
        QuickRow::ResumeGame,
        QuickRow::BootPicture,
        QuickRow::FavoriteMark,
        QuickRow::FavoriteGold,
        QuickRow::Vibration,
        QuickRow::Buttons,
        QuickRow::Sleep,
        QuickRow::Restart,
        QuickRow::PowerOff,
        QuickRow::HomeWifi,
        QuickRow::Network,
        QuickRow::ConnectedTo,
        QuickRow::AddNetwork,
        QuickRow::SavedNetworks,
        QuickRow::Wps,
        QuickRow::RomManager,
        QuickRow::AutoTime,
        QuickRow::TimeZone,
        QuickRow::Clock24,
        QuickRow::Brightness,
        QuickRow::Temperature,
        QuickRow::NightShift,
        QuickRow::NightSchedule,
        QuickRow::NightFrom,
        QuickRow::NightTo,
        QuickRow::NightTemp,
        QuickRow::ScreenNes,
        QuickRow::ScreenSnes,
        QuickRow::NesCable,
        QuickRow::NesColors,
        QuickRow::NesScanlines,
        QuickRow::NesMask,
        QuickRow::NesAfterglow,
        QuickRow::SnesCable,
        QuickRow::SnesColors,
        QuickRow::SnesScanlines,
        QuickRow::SnesMask,
        QuickRow::SnesAfterglow,
        QuickRow::PsxCable,
        QuickRow::PsxColors,
        QuickRow::PsxScanlines,
        QuickRow::PsxMask,
        QuickRow::PsxAfterglow,
        QuickRow::Cable,
        QuickRow::Colors,
        QuickRow::Scanlines,
        QuickRow::Mask,
        QuickRow::Afterglow,
        QuickRow::SgbBorder,
        QuickRow::Nearby0,
        QuickRow::Nearby1,
        QuickRow::Nearby2,
        QuickRow::Nearby3,
        QuickRow::Nearby4,
        QuickRow::Nearby5,
        QuickRow::Nearby6,
        QuickRow::Nearby7,
        QuickRow::NearbyHeading,
        QuickRow::OtherNetwork,
        QuickRow::MineHeading,
        QuickRow::Mine0,
        QuickRow::Mine1,
        QuickRow::Mine2,
        QuickRow::Mine3,
        QuickRow::NetStatus,
        QuickRow::NetSignal,
        QuickRow::NetSecurity,
        QuickRow::NetAddress,
        QuickRow::NetForget,
        QuickRow::GbSharp,
        QuickRow::GbcSharp,
        QuickRow::GbaSharp,
        QuickRow::GbaShape,
        QuickRow::GbSize,
        QuickRow::GbcSize,
        QuickRow::SharpPixels,
        QuickRow::ScreenShape,
        QuickRow::ScreenColors,
        QuickRow::Bluetooth,
        QuickRow::BtMineHeading,
        QuickRow::BtMine0,
        QuickRow::BtMine1,
        QuickRow::BtMine2,
        QuickRow::BtMine3,
        QuickRow::BtOtherHeading,
        QuickRow::BtOther0,
        QuickRow::BtOther1,
        QuickRow::BtOther2,
        QuickRow::BtOther3,
        QuickRow::BtOther4,
        QuickRow::BtOther5,
        QuickRow::NesSharp,
        QuickRow::SnesSharp,
        QuickRow::NesSize,
        QuickRow::SnesSize,
        QuickRow::PsxSharp,
        QuickRow::PsxSize,
        QuickRow::TvSize,
        QuickRow::Disc,
        QuickRow::NoStates,
        QuickRow::NoCheats,
        QuickRow::NoInstructions,
    ];

    /// The power menu, held POWER.
    pub const POWER: [QuickRow; 3] = [QuickRow::Sleep, QuickRow::Restart, QuickRow::PowerOff];

    pub const MAIN: [QuickRow; 8] = [
        QuickRow::General,
        // Game Settings: the Screen and Gameplay pages, as two tabs.
        QuickRow::Screen,
        // The screen's own colours, straight from the contents page; no on/off switch: off is
        // the sliders back on standard (Roy 21-nov).
        QuickRow::ScreenColors,
        QuickRow::Network,
        QuickRow::RomManager,
        QuickRow::Screenshots,
        QuickRow::Buttons,
        QuickRow::About,
    ];

    /// General's first tab, Shelf: how the shelf looks.
    pub const GENERAL: [QuickRow; 8] = [
        QuickRow::Wallpaper,
        QuickRow::Theme,
        // Right under Slot Color, then the shelves (Roy, 2026-11-13); Vibration moved to Settings.
        // Recents, the Deck, then Favorites (Roy 2026-11-17).
        QuickRow::Recents,
        QuickRow::Deck,
        QuickRow::FavoriteMark,
        QuickRow::FavoriteGold,
        // Game Titles and Start Shelf on the Shelf page (Roy 29-nov).
        QuickRow::ShowTitles,
        QuickRow::RememberPosition,
        // Dust & Wear has no row: wear is a hidden easter egg, dust is gone (Roy, xg1 xg2).
    ];

    /// General's Screen tab: the backlight and the picture's warmth, each a slider.
    pub const GENERAL_SCREEN: [QuickRow; 6] = [
        QuickRow::Brightness,
        QuickRow::Temperature,
        QuickRow::NightShift,
        QuickRow::NightFrom,
        QuickRow::NightTo,
        QuickRow::NightTemp,
    ];

    /// The Night Shift rows that wait for its switch.
    pub const NIGHT_ROWS: [QuickRow; 3] = [QuickRow::NightFrom, QuickRow::NightTo, QuickRow::NightTemp];

    /// Night Shift's schedule: when it starts and ends.
    pub const NIGHT_SCHEDULE: [QuickRow; 4] = [QuickRow::NightShift, QuickRow::NightFrom, QuickRow::NightTo, QuickRow::NightTemp];

    /// General's Clock tab.
    pub const CLOCK: [QuickRow; 4] = [
        QuickRow::AutoTime,
        QuickRow::TimeZone,
        QuickRow::Clock24,
        QuickRow::DateTime,
    ];

    /// General's Settings tab (Roy 21-nov): vibration, sleeping, and waking back into a game.
    pub const SLEEP: [QuickRow; 7] = [
        QuickRow::Vibration,
        QuickRow::AutoSleep,
        QuickRow::DeepSleep,
        QuickRow::ResumeGame,
        QuickRow::EjectSave,
        QuickRow::RaToggle,
        QuickRow::ClearCache,
    ];

    /// The pages shown as tabs of one row, each with its tab's name.
    pub const TAB_GROUPS: [&'static [(&'static [QuickRow], &'static str)]; 3] = [
        &[
            (&QuickRow::SCREEN, "Screen"),
            (&QuickRow::GAME, "Gameplay"),
        ],
        &[
            (&QuickRow::GENERAL, "Shelf"),
            (&QuickRow::CLOCK, "Clock"),
            (&QuickRow::GENERAL_SCREEN, "Screen"),
            (&QuickRow::SLEEP, "Device"),
        ],
        &[(&QuickRow::NETWORK, "Wi-Fi"), (&QuickRow::BLUETOOTH, "Bluetooth")],
    ];

    /// Home Wi-Fi, the network joined, My Networks (saved), Other Networks (heard nearby), and
    /// Other... at the end, which asks for a network's name, as on a phone.
    pub const NETWORK: [QuickRow; 17] = [
        QuickRow::HomeWifi,
        QuickRow::ConnectedTo,
        QuickRow::MineHeading,
        QuickRow::Mine0,
        QuickRow::Mine1,
        QuickRow::Mine2,
        QuickRow::Mine3,
        QuickRow::NearbyHeading,
        QuickRow::Nearby0,
        QuickRow::Nearby1,
        QuickRow::Nearby2,
        QuickRow::Nearby3,
        QuickRow::Nearby4,
        QuickRow::Nearby5,
        QuickRow::Nearby6,
        QuickRow::Nearby7,
        QuickRow::OtherNetwork,
    ];

    /// The rows for the saved networks.
    pub const MINE: [QuickRow; 4] = [QuickRow::Mine0, QuickRow::Mine1, QuickRow::Mine2, QuickRow::Mine3];

    /// Which saved network this row stands for.
    pub fn mine_slot(self) -> Option<usize> {
        QuickRow::MINE.iter().position(|r| *r == self)
    }

    /// Bluetooth: the switch, the headphones paired before, then others nearby.
    pub const BLUETOOTH: [QuickRow; 13] = [
        QuickRow::Bluetooth,
        QuickRow::BtMineHeading,
        QuickRow::BtMine0,
        QuickRow::BtMine1,
        QuickRow::BtMine2,
        QuickRow::BtMine3,
        QuickRow::BtOtherHeading,
        QuickRow::BtOther0,
        QuickRow::BtOther1,
        QuickRow::BtOther2,
        QuickRow::BtOther3,
        QuickRow::BtOther4,
        QuickRow::BtOther5,
    ];

    pub const BT_MINE: [QuickRow; 4] = [
        QuickRow::BtMine0,
        QuickRow::BtMine1,
        QuickRow::BtMine2,
        QuickRow::BtMine3,
    ];

    pub const BT_OTHER: [QuickRow; 6] = [
        QuickRow::BtOther0,
        QuickRow::BtOther1,
        QuickRow::BtOther2,
        QuickRow::BtOther3,
        QuickRow::BtOther4,
        QuickRow::BtOther5,
    ];

    /// Which paired device, or which device nearby, this row stands for.
    pub fn bt_mine(self) -> Option<usize> {
        QuickRow::BT_MINE.iter().position(|r| *r == self)
    }

    pub fn bt_other(self) -> Option<usize> {
        QuickRow::BT_OTHER.iter().position(|r| *r == self)
    }

    /// The rows that stand for the networks heard nearby, in the order they were heard.
    pub const NEARBY: [QuickRow; 8] = [
        QuickRow::Nearby0,
        QuickRow::Nearby1,
        QuickRow::Nearby2,
        QuickRow::Nearby3,
        QuickRow::Nearby4,
        QuickRow::Nearby5,
        QuickRow::Nearby6,
        QuickRow::Nearby7,
    ];

    /// The joined network's details, A on its row.
    pub const NET_DETAILS: [QuickRow; 5] = [
        QuickRow::NetStatus,
        QuickRow::NetSignal,
        QuickRow::NetSecurity,
        QuickRow::NetAddress,
        QuickRow::NetForget,
    ];

    /// Which network nearby this row stands for.
    pub fn nearby_slot(self) -> Option<usize> {
        QuickRow::NEARBY.iter().position(|r| *r == self)
    }

    /// A line of the page that only names what is under it: the cursor passes it by.
    pub fn heading(self) -> bool {
        matches!(
            self,
            QuickRow::NearbyHeading | QuickRow::MineHeading | QuickRow::BtMineHeading | QuickRow::BtOtherHeading
        )
    }

    /// Every screen setting belongs to one system: nothing here reaches across all three.
    pub const SCREEN: [QuickRow; 5] = [
        QuickRow::ScreenGb,
        QuickRow::ScreenGbc,
        QuickRow::ScreenGba,
        QuickRow::ScreenNes,
        QuickRow::ScreenSnes,
    ];

    pub const SCREEN_NES: [QuickRow; 5] = [
        QuickRow::NesScanlines,
        QuickRow::NesCable,
        QuickRow::NesColors,
        QuickRow::NesSharp,
        QuickRow::NesSize,
    ];

    pub const SCREEN_SNES: [QuickRow; 5] = [
        QuickRow::SnesScanlines,
        QuickRow::SnesCable,
        QuickRow::SnesColors,
        QuickRow::SnesSharp,
        QuickRow::SnesSize,
    ];

    pub const SCREEN_PSX: [QuickRow; 4] = [
        QuickRow::PsxScanlines,
        QuickRow::PsxCable,
        QuickRow::PsxColors,
        QuickRow::PsxSharp,
    ];

    pub const SCREEN_GBA: [QuickRow; 6] = [
        QuickRow::GbaShader,
        QuickRow::GbaTransparency,
        QuickRow::GbaSharp,
        QuickRow::GbaGhosting,
        QuickRow::GbaShape,
        QuickRow::GbaBlackBorder,
    ];

    pub const SCREEN_GBC: [QuickRow; 8] = [
        QuickRow::GbcShader,
        QuickRow::GbcColour,
        QuickRow::GbcLight,
        QuickRow::GbcTransparency,
        QuickRow::GbcSharp,
        QuickRow::GbcGhosting,
        QuickRow::GbcSize,
        QuickRow::GbcBlackBorder,
    ];

    pub const SCREEN_GB: [QuickRow; 7] = [
        QuickRow::GbShader,
        QuickRow::GbPalettes,
        QuickRow::GbTransparency,
        QuickRow::GbSharp,
        QuickRow::GbGhosting,
        QuickRow::GbSize,
        QuickRow::GbBlackBorder,
    ];

    pub const CALIBRATION: [QuickRow; 1] = [QuickRow::ScreenColors];

    pub const GAME: [QuickRow; 5] = [
        QuickRow::FastForward,
        QuickRow::Rewind,
        QuickRow::Turbo,
        QuickRow::Rumble,
        QuickRow::FpsCounter,
    ];

    /// Achievements on top as the big button, then Cheats, Save States, Game Manual, Screen,
    /// Gameplay, Exit (Roy 27-nov).
    pub const PLAY: [QuickRow; 10] = [
        QuickRow::Achievements,
        QuickRow::Resume,
        QuickRow::Disc,
        QuickRow::Cheats,
        QuickRow::States,
        QuickRow::GameScreenshots,
        QuickRow::Instructions,
        QuickRow::PlayScreen,
        QuickRow::PlayGameplay,
        QuickRow::ExitGame,
    ];

    /// The in-game Screen page: the playing system's own settings, through rows that stand
    /// for whichever system is in the slot.
    /// One fixed order for every console: look (CRT Filter, Cable), colours, Pixel Transparency, Pixel Correction, other effects, size,
    /// Black Border. Only the rows of the playing system show.
    pub const PLAY_SCREEN: [QuickRow; 14] = [
        QuickRow::SgbBorder,
        QuickRow::Shader,
        QuickRow::Scanlines,
        QuickRow::Cable,
        QuickRow::ScreenColour,
        QuickRow::ScreenLight,
        QuickRow::Palette,
        QuickRow::Colors,
        QuickRow::PixelTransparency,
        QuickRow::SharpPixels,
        QuickRow::LcdGhosting,
        QuickRow::ScreenShape,
        QuickRow::TvSize,
        QuickRow::BlackBorder,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn page(self) -> &'static [QuickRow] {
        match self {
            QuickRow::ScreenGba
            | QuickRow::ScreenGbc
            | QuickRow::ScreenGb
            | QuickRow::ScreenNes
            | QuickRow::ScreenSnes => &QuickRow::SCREEN,
            QuickRow::NesCable
            | QuickRow::NesColors
            | QuickRow::NesScanlines
            | QuickRow::NesMask
            | QuickRow::NesAfterglow
            | QuickRow::NesSharp
            | QuickRow::NesSize => &QuickRow::SCREEN_NES,
            QuickRow::SnesCable
            | QuickRow::SnesColors
            | QuickRow::SnesScanlines
            | QuickRow::SnesMask
            | QuickRow::SnesAfterglow
            | QuickRow::SnesSharp
            | QuickRow::SnesSize => &QuickRow::SCREEN_SNES,
            QuickRow::PsxCable
            | QuickRow::PsxColors
            | QuickRow::PsxScanlines
            | QuickRow::PsxMask
            | QuickRow::PsxAfterglow
            | QuickRow::PsxSharp
            | QuickRow::PsxSize => &QuickRow::SCREEN_PSX,
            QuickRow::GbaShader
            | QuickRow::GbaTransparency
            | QuickRow::GbaGhosting
            | QuickRow::GbaSharp
            | QuickRow::GbaShape
            | QuickRow::GbaBlackBorder
            | QuickRow::GbaBezel => &QuickRow::SCREEN_GBA,
            QuickRow::GbcShader
            | QuickRow::GbcTransparency
            | QuickRow::GbcGhosting
            | QuickRow::GbcSharp
            | QuickRow::GbcSize
            | QuickRow::GbcBlackBorder
            | QuickRow::GbcLight
            | QuickRow::GbcColour
            | QuickRow::GbcBezel => &QuickRow::SCREEN_GBC,
            QuickRow::GbShader
            | QuickRow::GbTransparency
            | QuickRow::GbGhosting
            | QuickRow::GbSharp
            | QuickRow::GbPalettes
            | QuickRow::GbSize
            | QuickRow::GbBlackBorder
            | QuickRow::GbBezel => &QuickRow::SCREEN_GB,
            QuickRow::FastForward
            | QuickRow::Rewind
            | QuickRow::Turbo
            | QuickRow::FpsCounter
            | QuickRow::Rumble => &QuickRow::GAME,
            QuickRow::RaToggle | QuickRow::EjectSave => &QuickRow::SLEEP,
            QuickRow::Wallpaper
            | QuickRow::WallpaperTint
            | QuickRow::Theme
            | QuickRow::Recents
            | QuickRow::Deck
            | QuickRow::FavoriteMark
            | QuickRow::FavoriteGold
            | QuickRow::ShowTitles
            | QuickRow::RememberPosition
            | QuickRow::DustWear
            | QuickRow::BootPicture
            => &QuickRow::GENERAL,
            // On the contents it is a chapter like Game Settings: the manual stays on the
            // contents until A (Roy 28-nov); its own page only through the tabs.
            QuickRow::ScreenColors if !CALIB_TAB.with(|c| c.get()) => &QuickRow::MAIN,
            QuickRow::ScreenColors => &QuickRow::CALIBRATION,
            QuickRow::DateTime | QuickRow::AutoTime | QuickRow::TimeZone | QuickRow::Clock24 => {
                &QuickRow::CLOCK
            }
            QuickRow::Brightness
            | QuickRow::Temperature
            | QuickRow::NightShift
            | QuickRow::NightFrom
            | QuickRow::NightTo
            | QuickRow::NightTemp => &QuickRow::GENERAL_SCREEN,
            QuickRow::Vibration
            | QuickRow::AutoSleep
            | QuickRow::DeepSleep
            | QuickRow::ResumeGame
            | QuickRow::ClearCache => &QuickRow::SLEEP,
            QuickRow::HomeWifi
            | QuickRow::ConnectedTo
            | QuickRow::AddNetwork
            | QuickRow::SavedNetworks
            | QuickRow::Wps
            | QuickRow::NearbyHeading
            | QuickRow::OtherNetwork
            | QuickRow::MineHeading
            | QuickRow::Mine0
            | QuickRow::Mine1
            | QuickRow::Mine2
            | QuickRow::Mine3
            | QuickRow::Nearby0
            | QuickRow::Nearby1
            | QuickRow::Nearby2
            | QuickRow::Nearby3
            | QuickRow::Nearby4
            | QuickRow::Nearby5
            | QuickRow::Nearby6
            | QuickRow::Nearby7 => &QuickRow::NETWORK,
            QuickRow::Bluetooth
            | QuickRow::BtMineHeading
            | QuickRow::BtMine0
            | QuickRow::BtMine1
            | QuickRow::BtMine2
            | QuickRow::BtMine3
            | QuickRow::BtOtherHeading
            | QuickRow::BtOther0
            | QuickRow::BtOther1
            | QuickRow::BtOther2
            | QuickRow::BtOther3
            | QuickRow::BtOther4
            | QuickRow::BtOther5
                => &QuickRow::BLUETOOTH,
            QuickRow::NetStatus
            | QuickRow::NetSignal
            | QuickRow::NetSecurity
            | QuickRow::NetAddress
            | QuickRow::NetForget => &QuickRow::NET_DETAILS,
            QuickRow::Resume
            | QuickRow::States
            | QuickRow::Instructions
            | QuickRow::Cheats
            | QuickRow::Achievements
            | QuickRow::GameScreenshots
            | QuickRow::Settings
            | QuickRow::PlayScreen
            | QuickRow::PlayGameplay
            | QuickRow::Disc
            | QuickRow::ExitGame => &QuickRow::PLAY,
            QuickRow::Sleep | QuickRow::Restart | QuickRow::PowerOff => &QuickRow::POWER,
            QuickRow::Shader
            | QuickRow::ScreenLight
            | QuickRow::ScreenColour
            | QuickRow::PixelTransparency
            | QuickRow::LcdGhosting
            | QuickRow::SharpPixels
            | QuickRow::Palette
            | QuickRow::BlackBorder
            | QuickRow::Bezel
            | QuickRow::Cable
            | QuickRow::Colors
            | QuickRow::Scanlines
            | QuickRow::Mask
            | QuickRow::Afterglow
            | QuickRow::ScreenShape
            | QuickRow::TvSize
            | QuickRow::SgbBorder => &QuickRow::PLAY_SCREEN,
            _ => &QuickRow::MAIN,
        }
    }

    pub fn parent(self) -> Option<QuickRow> {
        match self.page()[0] {
            QuickRow::ScreenGb => Some(QuickRow::Screen),
            QuickRow::GbaShader => Some(QuickRow::ScreenGba),
            QuickRow::GbcShader => Some(QuickRow::ScreenGbc),
            QuickRow::GbShader => Some(QuickRow::ScreenGb),
            QuickRow::NesScanlines => Some(QuickRow::ScreenNes),
            QuickRow::SnesScanlines | QuickRow::PsxScanlines => Some(QuickRow::ScreenSnes),
            // Gameplay is Game Settings' second tab.
            QuickRow::FastForward => Some(QuickRow::Screen),
            QuickRow::Wallpaper => Some(QuickRow::General),
            QuickRow::HomeWifi | QuickRow::Bluetooth => Some(QuickRow::Network),
            QuickRow::NetStatus => Some(QuickRow::ConnectedTo),
            QuickRow::Vibration => Some(QuickRow::General),
            QuickRow::AutoTime | QuickRow::Brightness => Some(QuickRow::General),
            QuickRow::RememberPosition => Some(QuickRow::General),
            QuickRow::SgbBorder | QuickRow::Shader => Some(QuickRow::PlayScreen),
            _ => None,
        }
    }

    pub fn parent_in_game(self) -> Option<QuickRow> {
        match self.page() == QuickRow::GAME {
            true => Some(QuickRow::PlayGameplay),
            false => self.parent(),
        }
    }

    /// Which tab group this row's page belongs to, and which tab it is. None off those pages,
    /// and in game, where the shelf's Game Settings row is hidden and Settings has its own
    /// two rows instead.
    pub fn tabs(self, hidden: &[QuickRow]) -> Option<(usize, usize)> {
        if hidden.contains(&QuickRow::Screen) {
            return None;
        }
        let page = self.page();
        QuickRow::TAB_GROUPS.iter().enumerate().find_map(|(g, tabs)| {
            tabs.iter().position(|(p, _)| *p == page).map(|t| (g, t))
        })
    }

    pub fn tab(self, hidden: &[QuickRow]) -> Option<usize> {
        self.tabs(hidden).map(|(_, t)| t)
    }

    /// The next tab's first row shown (R1), or the one before (L1), round the end.
    pub fn other_tab(self, hidden: &[QuickRow], forward: bool) -> Option<QuickRow> {
        let (g, t) = self.tabs(hidden)?;
        let group = QuickRow::TAB_GROUPS[g];
        let n = group.len();
        let next = if forward { (t + 1) % n } else { (t + n - 1) % n };
        group[next].0[0].shown(hidden).first().copied()
    }

    pub fn centred(self) -> bool {
        [
            &QuickRow::MAIN[..],
            &QuickRow::PLAY,
            &QuickRow::POWER,
        ]
        .contains(&self.page())
    }

    pub fn child(self) -> Option<QuickRow> {
        match self {
            QuickRow::Screen => Some(QuickRow::SCREEN[0]),
            QuickRow::Game => Some(QuickRow::GAME[0]),
            QuickRow::General => Some(QuickRow::GENERAL[0]),
            QuickRow::Network => Some(QuickRow::NETWORK[0]),
            QuickRow::PlayScreen => Some(QuickRow::PLAY_SCREEN[0]),
            QuickRow::PlayGameplay => Some(QuickRow::GAME[0]),
            QuickRow::ScreenGba => Some(QuickRow::SCREEN_GBA[0]),
            QuickRow::ScreenGbc => Some(QuickRow::SCREEN_GBC[0]),
            QuickRow::ScreenGb => Some(QuickRow::SCREEN_GB[0]),
            QuickRow::ScreenNes => Some(QuickRow::SCREEN_NES[0]),
            QuickRow::ScreenSnes => Some(QuickRow::SCREEN_SNES[0]),
            _ => None,
        }
    }

    pub fn shown(self, hidden: &[QuickRow]) -> Vec<QuickRow> {
        self.page()
            .iter()
            .copied()
            .filter(|r| !hidden.contains(r))
            .collect()
    }

    pub fn position(self, hidden: &[QuickRow]) -> usize {
        self.shown(hidden)
            .iter()
            .position(|r| *r == self)
            .unwrap_or(0)
    }

    pub fn label(self) -> &'static str {
        match self {
            QuickRow::FastForward => "Fast Forward",
            QuickRow::Screen => "Game Settings",
            QuickRow::ScreenColors => "Screen Calibration",
            QuickRow::Rumble => "Rumble",
            QuickRow::RaToggle => "RetroAchievements",
            QuickRow::GbcBlackBorder
            | QuickRow::GbBlackBorder
            | QuickRow::GbaBlackBorder
            | QuickRow::BlackBorder => {
                "Black Border"
            }
            QuickRow::GbcLight | QuickRow::ScreenLight => "Screen Light",
            QuickRow::GbcColour | QuickRow::ScreenColour => "Colors",
            QuickRow::DateTime => "Date & Time",
            QuickRow::AutoTime => "Auto Time",
            QuickRow::TimeZone => "Time Zone",
            QuickRow::Clock24 => "24-Hour Time",
            QuickRow::Brightness => "Brightness",
            QuickRow::Temperature => "Temperature",
            QuickRow::NightShift => "Night Shift",
            QuickRow::NightSchedule => "Night Shift",
            QuickRow::NightFrom => "From",
            QuickRow::NightTo => "To",
            QuickRow::NightTemp => "Night Temperature",
            QuickRow::About => "About",
            QuickRow::Screenshots | QuickRow::GameScreenshots => "Screenshots",
            QuickRow::GbaShader | QuickRow::GbcShader | QuickRow::Shader => "LCD Filter",
            // The Game Boy's own screen; with its game's GBC colors it takes the GBC's filter.
            QuickRow::GbShader => "Dot Matrix",
            QuickRow::Game => "Gameplay",
            QuickRow::EjectSave => "Auto Save on Eject",
            QuickRow::Turbo => "Turbo Buttons",
            QuickRow::FpsCounter => "FPS Counter",
            QuickRow::Rewind => "Rewind",
            QuickRow::GbPalettes => "Palette",
            QuickRow::Theme => "Slot Color",
            QuickRow::Wallpaper => "Wallpaper",
            QuickRow::General => "General Settings",
            QuickRow::Recents => "Recents",
            QuickRow::Deck => "Deck",
            QuickRow::FavoriteMark => "Favorites",
            QuickRow::FavoriteGold => "Gold Slots",
            QuickRow::ShowTitles => "Game Titles",
            QuickRow::DustWear => "Dust & Wear",
            QuickRow::WallpaperTint => "Theme Tint",
            QuickRow::AutoSleep => "Light Sleep",
            QuickRow::DeepSleep => "Deep Sleep",
            QuickRow::Vibration => "Vibration",
            QuickRow::PixelTransparency
            | QuickRow::GbTransparency
            | QuickRow::GbcTransparency
            | QuickRow::GbaTransparency => "Pixel Transparency",
            QuickRow::LcdGhosting
            | QuickRow::GbGhosting
            | QuickRow::GbcGhosting
            | QuickRow::GbaGhosting => "Ghosting",
            QuickRow::SharpPixels
            | QuickRow::GbSharp
            | QuickRow::GbcSharp
            | QuickRow::GbaSharp
            | QuickRow::NesSharp
            | QuickRow::SnesSharp | QuickRow::PsxSharp => "Pixel Correction",
            QuickRow::GbaShape
            | QuickRow::GbSize
            | QuickRow::GbcSize
            | QuickRow::ScreenShape
            | QuickRow::NesSize
            | QuickRow::SnesSize | QuickRow::PsxSize
            | QuickRow::TvSize => "Screen Size",
            QuickRow::RememberPosition => "Start Shelf",
            QuickRow::ResumeGame => "Resume Game",
            QuickRow::BootPicture => "Game as Boot Screen",
            QuickRow::Resume => "Resume",
            QuickRow::States => "Save States",
            QuickRow::NoStates => "No Save States",
            QuickRow::NoCheats => "No Cheats",
            QuickRow::NoInstructions => "No Instructions",
            QuickRow::Cheats => "Cheats",
            QuickRow::Instructions => "Game Manual",
            QuickRow::ClearCache => "Clear Cache",
            QuickRow::Achievements => "Achievements",
            QuickRow::Settings => "Settings",
            QuickRow::ExitGame => "Exit Game",
            QuickRow::Disc => "Disc",
            QuickRow::PlayScreen => "Screen Settings",
            QuickRow::PlayGameplay => "Gameplay Settings",
            QuickRow::Palette => "Palette",
            QuickRow::ScreenGba => "Game Boy Advance",
            QuickRow::ScreenGbc => "Game Boy Color",
            QuickRow::ScreenGb => "Game Boy",
            QuickRow::GbBezel | QuickRow::GbcBezel | QuickRow::GbaBezel | QuickRow::Bezel => {
                "Bezel"
            }
            QuickRow::Buttons => "Buttons",
            QuickRow::Sleep => "Sleep",
            QuickRow::Restart => "Restart",
            QuickRow::PowerOff => "Power Off",
            QuickRow::HomeWifi => "Wi-Fi",
            QuickRow::Network => "Wi-Fi & Bluetooth",
            QuickRow::Bluetooth => "Bluetooth",
            QuickRow::BtMineHeading => "My Devices",
            QuickRow::BtOtherHeading => "Other Devices",
            // Each device row carries the device's own name instead.
            QuickRow::BtMine0
            | QuickRow::BtMine1
            | QuickRow::BtMine2
            | QuickRow::BtMine3
            | QuickRow::BtOther0
            | QuickRow::BtOther1
            | QuickRow::BtOther2
            | QuickRow::BtOther3
            | QuickRow::BtOther4
            | QuickRow::BtOther5 => "",
            // Shown as the network's own name; this stands in where a name is wanted.
            QuickRow::ConnectedTo => "Connected To",
            QuickRow::AddNetwork => "Other Networks",
            QuickRow::SavedNetworks => "My Networks",
            QuickRow::Wps => "WPS",
            // Shown as the network's own name, like Connected To.
            QuickRow::Nearby0
            | QuickRow::Nearby1
            | QuickRow::Nearby2
            | QuickRow::Nearby3
            | QuickRow::Nearby4
            | QuickRow::Nearby5
            | QuickRow::Nearby6
            | QuickRow::Nearby7 => "Network",
            QuickRow::NearbyHeading => "Other Networks",
            QuickRow::OtherNetwork => "Other...",
            QuickRow::MineHeading => "My Networks",
            // Each saved network row carries the network's own name instead.
            QuickRow::Mine0 | QuickRow::Mine1 | QuickRow::Mine2 | QuickRow::Mine3 => "",
            QuickRow::NetStatus => "Status",
            QuickRow::NetSignal => "Signal",
            QuickRow::NetSecurity => "Security",
            QuickRow::NetAddress => "Address",
            QuickRow::NetForget => "Forget This Network",
            QuickRow::RomManager => "Gravy Manager",
            QuickRow::ScreenNes => "NES",
            QuickRow::ScreenSnes => "Super Nintendo",
            QuickRow::NesCable | QuickRow::SnesCable | QuickRow::PsxCable | QuickRow::Cable => "Cable",
            QuickRow::NesColors | QuickRow::SnesColors | QuickRow::PsxColors | QuickRow::Colors => "Colors",
            QuickRow::NesScanlines | QuickRow::SnesScanlines | QuickRow::PsxScanlines | QuickRow::Scanlines => "CRT Filter",
            QuickRow::NesMask | QuickRow::SnesMask | QuickRow::PsxMask | QuickRow::Mask => "Mask",
            QuickRow::NesAfterglow | QuickRow::SnesAfterglow | QuickRow::PsxAfterglow | QuickRow::Afterglow => "Afterglow",
            QuickRow::SgbBorder => "Border",
        }
    }

    /// One plain line under the menu saying what the selected row does.
    pub fn help(self) -> Option<&'static str> {
        Some(match self {
            QuickRow::General => "Shelf, clock and device settings",
            QuickRow::Screen => "Screen settings for each console",
            QuickRow::ScreenColors => "Color calibration of this screen",
            QuickRow::Game => "Gameplay settings for all consoles",
            QuickRow::Buttons => "Button and shortcut reference",
            QuickRow::About => "Version, credits and system information",
            QuickRow::Screenshots => "Hold VOL+ and press POWER to take a screenshot",
            QuickRow::GameScreenshots => "Screenshots taken in this game",
            QuickRow::NesCable | QuickRow::SnesCable | QuickRow::PsxCable | QuickRow::Cable => {
                "Video cable type. SELECT + B switches effects off."
            }
            QuickRow::NesColors | QuickRow::SnesColors | QuickRow::PsxColors | QuickRow::Colors => {
                "Color reproduction of a TV set"
            }
            QuickRow::SgbBorder => {
                "Border around the picture. Auto uses the border of the game."
            }
            QuickRow::NesScanlines | QuickRow::SnesScanlines | QuickRow::PsxScanlines | QuickRow::Scanlines => {
                "Simulates CRT scanlines, phosphor dots and glow"
            }
            QuickRow::NesMask | QuickRow::SnesMask | QuickRow::PsxMask | QuickRow::Mask => {
                "Simulates the red, green and blue dot mask of a CRT"
            }
            QuickRow::NesAfterglow | QuickRow::SnesAfterglow | QuickRow::PsxAfterglow | QuickRow::Afterglow => {
                "Simulates the phosphor persistence of a CRT"
            }
            QuickRow::ScreenGb
            | QuickRow::ScreenGbc
            | QuickRow::ScreenGba
            | QuickRow::ScreenNes
            | QuickRow::ScreenSnes => "Screen settings for this console",
            QuickRow::GbShader => "Dot matrix LCD grid. SELECT + B switches effects off.",
            QuickRow::GbaShader | QuickRow::GbcShader | QuickRow::Shader => {
                "LCD pixel grid. SELECT + B switches effects off."
            }
            QuickRow::GbPalettes | QuickRow::Palette => {
                "Off uses the colors of the game. SELECT + L2/R2 selects a palette."
            }
            QuickRow::PixelTransparency
            | QuickRow::GbTransparency
            | QuickRow::GbcTransparency
            | QuickRow::GbaTransparency => {
                "Simulates light passing through pale pixels"
            }
            QuickRow::LcdGhosting
            | QuickRow::GbGhosting
            | QuickRow::GbcGhosting
            | QuickRow::GbaGhosting => "Simulates the slow response of an LCD",
            QuickRow::SharpPixels
            | QuickRow::GbSharp
            | QuickRow::GbcSharp
            | QuickRow::GbaSharp
            | QuickRow::NesSharp
            | QuickRow::SnesSharp | QuickRow::PsxSharp => "Scales all pixels to the same size at every screen size",
            QuickRow::GbaShape | QuickRow::ScreenShape => {
                "Aspect ratio of the picture. SELECT + L2/R2 changes it."
            }
            QuickRow::GbSize | QuickRow::GbcSize => {
                "Picture size: 4:3, 10:9 or Integer (whole-pixel scaling)"
            }
            QuickRow::NesSize | QuickRow::SnesSize | QuickRow::PsxSize | QuickRow::TvSize => {
                "Picture size: 4:3 or 8:7 (pixel ratio of the console)"
            }
            QuickRow::FastForward => "Game speed while R2 is held",
            QuickRow::Rewind => "Hold L2 during a game to rewind",
            QuickRow::Turbo => "Hold X for rapid-fire A, hold Y for rapid-fire B",
            QuickRow::FpsCounter => "Shows frames per second in the lower left corner",
            QuickRow::Rumble => "Enables vibration in games that support it",
            QuickRow::RaToggle => "Requires a login in the GRAVY Manager",
            QuickRow::GbcBlackBorder
            | QuickRow::GbBlackBorder
            | QuickRow::GbaBlackBorder
            | QuickRow::BlackBorder => {
                "Fills the area around the picture with black"
            }
            QuickRow::GbcLight | QuickRow::ScreenLight => {
                "Simulates a screen without backlight"
            }
            QuickRow::EjectSave => "Save your place when you eject a cart.",
            QuickRow::Wallpaper => "Dark, Light or an image from the Wallpapers folder",
            QuickRow::Theme => "Menu colors: Dark, Light or per console",
            QuickRow::Recents => "The 10 most recently played games. X removes one.",
            QuickRow::Deck => "Games queued to play next. B adds or removes one.",
            QuickRow::FavoriteMark => "Look of marked favorites. Y marks a cart as favorite.",
            QuickRow::FavoriteGold => "Gold slots for the Favorites shelf",
            QuickRow::ShowTitles => "Shows the game title below the shelf",
            QuickRow::DustWear => "Carts collect dust and wear through play",
            QuickRow::DateTime => "Sets date and time manually",
            QuickRow::AutoTime => "Sets date and time over Wi-Fi",
            QuickRow::TimeZone => "Time zone by city. A shows the full list.",
            QuickRow::Clock24 => "Off shows 12-hour time with AM and PM",
            QuickRow::Brightness => "Screen brightness",
            QuickRow::Temperature => "Color temperature. Warmer reduces blue light.",
            QuickRow::NightShift => "Shifts the color temperature at night",
            QuickRow::NightSchedule => "Sets the times of the night color shift",
            QuickRow::NightFrom => "Time at which the warm color is reached",
            QuickRow::NightTo => "Time at which the color returns to normal",
            QuickRow::NightTemp => "Color temperature at night",
            QuickRow::HomeWifi => "Connects to saved networks and sets the clock",
            QuickRow::AddNetwork => "Searches for networks and enters a password",
            QuickRow::SavedNetworks => "A connects. Y removes the network.",
            QuickRow::Nearby0
            | QuickRow::Nearby1
            | QuickRow::Nearby2
            | QuickRow::Nearby3
            | QuickRow::Nearby4
            | QuickRow::Nearby5
            | QuickRow::Nearby6
            | QuickRow::Nearby7 => "A connects. Saved networks need no password.",
            QuickRow::OtherNetwork => "Enter a network name manually",
            QuickRow::Mine0 | QuickRow::Mine1 | QuickRow::Mine2 | QuickRow::Mine3 => {
                "A connects. X removes the network."
            }
            QuickRow::MineHeading => return None,
            QuickRow::NetStatus
            | QuickRow::NetSignal
            | QuickRow::NetSecurity
            | QuickRow::NetAddress => "Details of the current network",
            QuickRow::NetForget => "Removes the saved password from the card",
            QuickRow::Wps => "Connects with the WPS button on the router",
            QuickRow::RomManager => "Manage games and screenshots from a web browser",
            QuickRow::Network => "Wi-Fi and Bluetooth settings",
            QuickRow::Bluetooth => "Plays sound through Bluetooth headphones",
            QuickRow::BtMine0 | QuickRow::BtMine1 | QuickRow::BtMine2 | QuickRow::BtMine3 => {
                "Paired headphones. A connects, X removes."
            }
            QuickRow::BtOther0
            | QuickRow::BtOther1
            | QuickRow::BtOther2
            | QuickRow::BtOther3
            | QuickRow::BtOther4
            | QuickRow::BtOther5 => "Press A with the headphones in pairing mode",
            QuickRow::BtMineHeading | QuickRow::BtOtherHeading => return None,
            QuickRow::ConnectedTo => "Current network. A shows its details.",
            QuickRow::AutoSleep => {
                "Idle time until the screen switches off. Any button wakes it."
            }
            QuickRow::DeepSleep => {
                "Idle time until Deep Sleep, the lowest power state"
            }
            QuickRow::RememberPosition => "Shelf shown at start-up",
            QuickRow::Vibration => "Vibrates when charging, on warnings and for achievements",
            QuickRow::ResumeGame => {
                "Starts the last game directly at power on"
            }
            QuickRow::BootPicture => "Picture shown at start-up after power off in a game",
            QuickRow::Resume => "Returns to the game",
            QuickRow::States => "Saves and loads save states",
            QuickRow::Instructions => "Original manual of this game",
            QuickRow::Cheats => "Switches the cheats of this game on or off",
            QuickRow::Instructions => "Original manual of this game",
            QuickRow::ClearCache => "Deletes saved manuals, covers and misses",
            QuickRow::Achievements => "RetroAchievements for this game",
            QuickRow::Settings => "Screen and gameplay settings for the running game",
            QuickRow::ExitGame => "Saves the game and returns the cart to the shelf",
            QuickRow::Disc => "Changes the disc when the game asks for the next one",
            QuickRow::PlayScreen => "Screen settings for this game",
            QuickRow::PlayGameplay => "Gameplay settings for all consoles",
            QuickRow::Sleep => "Turns the screen off and pauses the game. POWER wakes it.",
            QuickRow::Restart => "Saves the game and restarts it",
            QuickRow::PowerOff => "Saves the game and switches off",
            _ => return None,
        })
    }

    /// A row that shows a value and takes no input.
    pub fn read_only(self) -> bool {
        matches!(
            self,
            QuickRow::NetStatus | QuickRow::NetSignal | QuickRow::NetSecurity | QuickRow::NetAddress
        )
    }

    /// A row that joins a network: the legend says so.
    pub fn joins(self) -> bool {
        self.nearby_slot().is_some() || self.mine_slot().is_some() || self == QuickRow::OtherNetwork
    }

    /// A row that does what it says at once: the legend says Select.
    pub fn acts(self) -> bool {
        self == QuickRow::NetForget
    }

    pub fn opens(self) -> bool {
        matches!(
            self,
            QuickRow::DateTime
                | QuickRow::NightFrom
                | QuickRow::NightTo
                | QuickRow::ConnectedTo
                | QuickRow::AddNetwork
                | QuickRow::OtherNetwork
                | QuickRow::SavedNetworks
                | QuickRow::Wps
                | QuickRow::RomManager
                | QuickRow::About
                | QuickRow::Screenshots
                | QuickRow::Screen
                | QuickRow::ScreenColors
                | QuickRow::Game
                | QuickRow::General
                | QuickRow::Network
                | QuickRow::Resume
                | QuickRow::States
                | QuickRow::Instructions
                | QuickRow::Cheats
                | QuickRow::Achievements
                | QuickRow::GameScreenshots
                | QuickRow::Settings
                | QuickRow::ExitGame
                | QuickRow::PlayScreen
                | QuickRow::PlayGameplay
                | QuickRow::ScreenGba
                | QuickRow::ScreenGbc
                | QuickRow::ScreenGb
                | QuickRow::ScreenNes
                | QuickRow::ScreenSnes
                | QuickRow::Buttons
                | QuickRow::Sleep
                | QuickRow::Restart
                | QuickRow::PowerOff
        )
    }

    pub fn up(self, hidden: &[QuickRow]) -> QuickRow {
        self.step(hidden, false)
    }

    pub fn down(self, hidden: &[QuickRow]) -> QuickRow {
        self.step(hidden, true)
    }

    /// The next row up or down, round the end, passing headings by.
    fn step(self, hidden: &[QuickRow], down: bool) -> QuickRow {
        self.step_on(self.page(), hidden, down)
    }

    /// The same, on a page named by the caller: Calibrate Screen is a row of the contents
    /// page and also the Calibration tab, so the row alone cannot say which page it stands on.
    pub fn step_on(self, page: &[QuickRow], hidden: &[QuickRow], down: bool) -> QuickRow {
        let rows: Vec<QuickRow> = page.iter().copied().filter(|r| !hidden.contains(r)).collect();
        let n = rows.len();
        let mut at = rows.iter().position(|r| *r == self).unwrap_or(0);
        for _ in 0..n {
            at = if down { (at + 1) % n } else { (at + n - 1) % n };
            if !rows[at].heading() {
                return rows[at];
            }
        }
        self
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum QuickValue {
    Speed1_5,
    Speed2,
    Speed3,
    Speed4,
    Speed6,
    On,
    Off,
    Lcd3x,
    GbaLcd,
    Grid,
    Dot,
    Simpletex,
    Frames1,
    Dark,
    Light,
    Originals,
    Show,
    Hide,
    Low,
    Medium,
    High,
    Sleep30s,
    Sleep1m,
    Sleep5m,
    Sleep10m,
    Sleep30m,
    WhiteGlow,
    StarMark,
    Authentic,
    Clean,
    Custom,
    Rf,
    Composite,
    SVideo,
    Rgb,
    Standard,
    Sony,
    BorderAuto,
    BorderGravy,
    Disc1,
    Disc2,
    Disc3,
    Disc4,
    Disc5,
    /// "Off" as a word on the row, not a switch: for rows that go round more than on and off.
    BorderOff,
    Border1,
    Border2,
    Border3,
    Border4,
    Border5,
    Border6,
    Border7,
    Border8,
    /// The Super Game Boy 2's own borders after its Classic (Border1).
    Border2Circuit,
    Border2Beach,
    Border2Stone,
    Border2Gears,
    Border2Jungle,
    Border2Dolphins,
    Border2Temple,
    /// How much light falls on the GBC's screen.
    Bright,
    Soft,
    Dim,
    Raw,
    Strong,
    /// The GBA picture's shape: filling the 4:3 screen, or the GBA's own 3:2.
    Ratio4x3,
    Ratio3x2,
    Ratio8x7,
    Ratio10x9,
    /// Whole steps: every pixel an exact multiple.
    Integer,
    /// Game titles: always under the shelf, or fading in and out with each pick.
    Always,
    Fade,
    /// An "Off" among named choices (the Deck, the favourite mark).
    OffChoice,
    /// The Deck: in its spotlight, or plain.
    Spotlight,
    NoSpotlight,
    /// A row set with a bar: its face is empty, the bar is drawn from `set_sliders`.
    Slider,
    /// A row whose value is a text the menu is given (a time).
    Text,
    /// Start Shelf: the last game's shelf, or one fixed shelf.
    StartLast,
    StartRecents,
    StartDeck,
    StartFavorites,
    StartGb,
    StartGbc,
    StartGba,
    StartNes,
    StartSnes,
    StartPsx,
    StartMd,
}

impl QuickValue {
    pub const ALL: [QuickValue; 88] = [
        QuickValue::Speed1_5,
        QuickValue::Speed2,
        QuickValue::Speed3,
        QuickValue::Speed4,
        QuickValue::Speed6,
        QuickValue::On,
        QuickValue::Off,
        QuickValue::Lcd3x,
        QuickValue::GbaLcd,
        QuickValue::Grid,
        QuickValue::Dot,
        QuickValue::Simpletex,
        QuickValue::Frames1,
        QuickValue::Dark,
        QuickValue::Light,
        QuickValue::Originals,
        QuickValue::Show,
        QuickValue::Hide,
        QuickValue::Low,
        QuickValue::Medium,
        QuickValue::High,
        QuickValue::Sleep30s,
        QuickValue::Sleep1m,
        QuickValue::Sleep5m,
        QuickValue::Sleep10m,
        QuickValue::Sleep30m,
        QuickValue::WhiteGlow,
        QuickValue::StarMark,
        QuickValue::Authentic,
        QuickValue::Clean,
        QuickValue::Custom,
        QuickValue::Rf,
        QuickValue::Composite,
        QuickValue::SVideo,
        QuickValue::Rgb,
        QuickValue::Standard,
        QuickValue::Sony,
        QuickValue::BorderAuto,
        QuickValue::BorderGravy,
        QuickValue::Disc1,
        QuickValue::Disc2,
        QuickValue::Disc3,
        QuickValue::Disc4,
        QuickValue::Disc5,
        QuickValue::BorderOff,
        QuickValue::Border1,
        QuickValue::Border2,
        QuickValue::Border3,
        QuickValue::Border4,
        QuickValue::Border5,
        QuickValue::Border6,
        QuickValue::Border7,
        QuickValue::Border8,
        QuickValue::Border2Circuit,
        QuickValue::Border2Beach,
        QuickValue::Border2Stone,
        QuickValue::Border2Gears,
        QuickValue::Border2Jungle,
        QuickValue::Border2Dolphins,
        QuickValue::Border2Temple,
        QuickValue::Bright,
        QuickValue::Soft,
        QuickValue::Dim,
        QuickValue::Raw,
        QuickValue::Strong,
        QuickValue::Ratio4x3,
        QuickValue::Ratio3x2,
        QuickValue::Ratio8x7,
        QuickValue::Ratio10x9,
        QuickValue::Integer,
        QuickValue::Always,
        QuickValue::Fade,
        QuickValue::OffChoice,
        QuickValue::Spotlight,
        QuickValue::NoSpotlight,
        QuickValue::Slider,
        QuickValue::Text,
        QuickValue::StartLast,
        QuickValue::StartRecents,
        QuickValue::StartDeck,
        QuickValue::StartFavorites,
        QuickValue::StartGb,
        QuickValue::StartGbc,
        QuickValue::StartGba,
        QuickValue::StartNes,
        QuickValue::StartSnes,
        QuickValue::StartPsx,
        QuickValue::StartMd,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn text(self) -> &'static str {
        match self {
            QuickValue::Speed1_5 => "1.5×",
            QuickValue::Speed2 => "2×",
            QuickValue::Speed3 => "3×",
            QuickValue::Speed4 => "4×",
            QuickValue::Speed6 => "6×",
            QuickValue::On => "On",
            QuickValue::Off => "Off",
            QuickValue::Lcd3x => "LCD3x",
            QuickValue::GbaLcd => "GBA LCD",
            QuickValue::Grid => "Grid",
            QuickValue::Dot => "Dot",
            QuickValue::Simpletex => "Simpletex",
            QuickValue::Frames1 => "1 Frame",
            QuickValue::Dark => "Dark",
            QuickValue::Light => "Light",
            QuickValue::Originals => "Originals",
            QuickValue::Show => "On",
            QuickValue::Hide => "Off",
            QuickValue::OffChoice => "Off",
            QuickValue::Low => "25%",
            QuickValue::Medium => "45%",
            QuickValue::High => "65%",
            QuickValue::Sleep30s => "30 sec",
            QuickValue::Sleep1m => "1 min",
            QuickValue::Sleep5m => "5 min",
            QuickValue::Sleep10m => "10 min",
            QuickValue::Sleep30m => "30 min",
            QuickValue::WhiteGlow => "Highlight",
            QuickValue::StarMark => "Star",
            QuickValue::Authentic => "Authentic",
            QuickValue::Clean => "Clean",
            QuickValue::Custom => "Custom",
            QuickValue::Rf => "RF",
            QuickValue::Composite => "Composite",
            QuickValue::SVideo => "S-Video",
            QuickValue::Rgb => "RGB",
            QuickValue::Standard => "Standard",
            // A Trinitron's own colour decoder (Roy chose the name).
            QuickValue::Sony => "Trinitron",
            QuickValue::Bright => "Bright",
            QuickValue::Soft => "Soft",
            QuickValue::Dim => "Dim",
            QuickValue::Raw => "Raw",
            QuickValue::Strong => "Strong",
            QuickValue::Ratio4x3 => "4:3",
            QuickValue::Ratio3x2 => "3:2",
            QuickValue::Ratio8x7 => "8:7",
            QuickValue::Ratio10x9 => "10:9",
            QuickValue::Integer => "Integer",
            QuickValue::Always => "Always",
            QuickValue::Fade => "Fade",
            QuickValue::Spotlight => "Spotlight",
            QuickValue::NoSpotlight => "No Spotlight",
            QuickValue::Slider | QuickValue::Text => "",
            QuickValue::StartLast => "Last Position",
            QuickValue::StartRecents => "Recents",
            QuickValue::StartDeck => "Deck",
            QuickValue::StartFavorites => "Favorites",
            QuickValue::StartGb => "GB",
            QuickValue::StartGbc => "GBC",
            QuickValue::StartGba => "GBA",
            QuickValue::StartNes => "NES",
            QuickValue::StartSnes => "SNES",
            QuickValue::StartPsx => "PSX",
            QuickValue::StartMd => "MD",
            QuickValue::BorderAuto => "Auto",
            QuickValue::BorderGravy => "GRAVY",
            QuickValue::Disc1 => "Disc 1",
            QuickValue::Disc2 => "Disc 2",
            QuickValue::Disc3 => "Disc 3",
            QuickValue::Disc4 => "Disc 4",
            QuickValue::Disc5 => "Disc 5",
            QuickValue::BorderOff => "Off",
            QuickValue::Border1 => "Classic",
            QuickValue::Border2 => "Windows",
            QuickValue::Border3 => "Cork",
            QuickValue::Border4 => "Forest",
            QuickValue::Border5 => "Theatre",
            QuickValue::Border6 => "Cats",
            QuickValue::Border7 => "Desk",
            QuickValue::Border8 => "Shapes",
            QuickValue::Border2Circuit => "Circuit",
            QuickValue::Border2Beach => "Beach",
            QuickValue::Border2Stone => "Stone",
            QuickValue::Border2Gears => "Gears",
            QuickValue::Border2Jungle => "Jungle",
            QuickValue::Border2Dolphins => "Dolphins",
            QuickValue::Border2Temple => "Temple",
        }
    }

    /// `quarters`: quarter frames per frame, as the state keeps it.
    pub fn speed(quarters: u8) -> Option<QuickValue> {
        match quarters {
            6 => Some(QuickValue::Speed1_5),
            8 => Some(QuickValue::Speed2),
            12 => Some(QuickValue::Speed3),
            16 => Some(QuickValue::Speed4),
            24 => Some(QuickValue::Speed6),
            _ => None,
        }
    }

    pub fn frames(frames: u8) -> Option<QuickValue> {
        match frames {
            0 => Some(QuickValue::Off),
            1 => Some(QuickValue::Frames1),
            _ => None,
        }
    }

    /// Values that read as a switch rather than a word. Every "Off" is the switch off, also on
    /// rows whose other choices are words (Roy).
    pub fn switch(self) -> Option<bool> {
        match self {
            QuickValue::On | QuickValue::Show => Some(true),
            QuickValue::Off | QuickValue::Hide | QuickValue::OffChoice | QuickValue::BorderOff => {
                Some(false)
            }
            _ => None,
        }
    }

    pub fn flag(on: bool) -> QuickValue {
        if on {
            QuickValue::On
        } else {
            QuickValue::Off
        }
    }
}

pub const QUICK_PITCH: f32 = 52.0;

/// RetroAchievements is on for the playing game: the in-game menu's first row is a big flat
/// button, 116 px tall, with the other rows below it (set by the app each frame).
pub static TOP_BUTTON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub const BUTTON_TOP: f32 = 56.0;
pub const BUTTON_H: f32 = 116.0;
const BUTTON_ROWS_TOP: f32 = 196.0;
const BUTTON_ROWS: usize = 3;

fn top_button(row: QuickRow) -> bool {
    row.page() == QuickRow::PLAY && TOP_BUTTON.load(std::sync::atomic::Ordering::Relaxed)
}
pub const QUICK_EDGE: f32 = 32.0;
pub const QUICK_LABEL_X: f32 = QUICK_EDGE;

/// The 1.6 menu look: a smaller face than the power menu, so a label and its value never run into each other.
pub const QUICK_PX: f32 = 26.0;
const POINTER_SCALE: usize = 4;
const POINTER: [&str; 11] = [
    "X.......", "XX......", "XoX.....", "XooX....", "XoooX...", "XooooX..", "XoooX...", "XooX....",
    "XoX.....", "XX......", "X.......",
];
const POINTER_BLEED: u32 = 4;
const TYPE_DROP: f32 = 4.0;
const BAR_INSET: f32 = 4.0;
const CARET_GAP: f32 = 14.0;
const CARET_PX: f32 = 24.0;
pub(crate) const LEGEND_Y: f32 = 427.0;
/// The help line sits between the rows and the legend.
pub const HELP_Y: f32 = 392.0;
const HELP_H: u32 = 24;
pub const HELP_PX: f32 = 16.0;
/// One size everywhere: help texts are written to fit; only an odd dynamic line shrinks.
pub const HELP_MIN_PX: f32 = 13.0;
const HELP_MAX_W: f32 = 600.0;
/// Rows fill the space above the help line.
const PANEL_GAP: f32 = 12.0;
/// Every menu sits centred on this line, between the top and the help line.
pub(crate) const MENU_CENTRE: f32 = 202.0;
/// A sub-page shows this many rows at once and scrolls the rest.
pub const SUB_ROWS: usize = 6;
/// Menu pages at the manual's row height show this many rows.
const MENU_ROWS: usize = 6;
/// A tabbed page's rows start under the tabs, and show one row fewer.
const TABBED_TOP: f32 = 84.0;
const TABBED_ROWS: usize = 5;
/// The tab row, as on the Buttons page.
const TAB_Y: f32 = 22.0;
const TAB_PAD: f32 = 22.0;
const TAB_GAP: f32 = 0.0;
/// Room between a scroll arrow and the rows it points past.
pub(crate) const MORE_GAP: f32 = 8.0;

/// The first row of a scrolling list shown so that `sel` is on screen, keeping the list still
/// while it can.
pub fn window_first(sel: usize, count: usize, first: usize, rows: usize) -> usize {
    let rows = rows.min(count);
    let mut first = first.min(count.saturating_sub(rows));
    if sel < first {
        first = sel;
    }
    if sel >= first + rows {
        first = sel + 1 - rows;
    }
    first
}

/// Which row of `row`'s page shows first, given the one shown first last time.
pub fn quick_first(row: QuickRow, hidden: &[QuickRow], prev: usize) -> usize {
    if half(row) {
        return 0;
    }
    if row.page() != QuickRow::POWER {
        let n = row.shown(hidden).len();
        let (_, rows) = page_layout(row, hidden);
        return window_first(row.position(hidden), n, prev, rows);
    }
    if top_button(row) {
        let n = row.shown(hidden).len().saturating_sub(1);
        let sel = row.position(hidden).saturating_sub(1);
        return window_first(sel, n, prev, BUTTON_ROWS);
    }
    if row.centred() || row.page() == QuickRow::PLAY_SCREEN {
        return 0;
    }
    let n = row.shown(hidden).len();
    let (_, rows) = page_layout(row, hidden);
    window_first(row.position(hidden), n, prev, rows)
}

/// A settings page laid out roomy, each row with its explanation.
fn airy(row: QuickRow) -> bool {
    AIRY && row.page() != QuickRow::MAIN && row.page() != QuickRow::POWER && !half(row)
}

/// The top of the first row shown, and how many rows show, for `row`'s page.
fn page_layout(row: QuickRow, hidden: &[QuickRow]) -> (f32, usize) {
    let n = row.shown(hidden).len();
    if half(row) {
        let (rows, top, ..) = half_page(row, hidden);
        return (top, rows.len());
    }
    // v1.3.2 system menu: the main menu is the old list again (Roy 3-dec).
    if !half(row) {
        if top_button(row) {
            return (BUTTON_ROWS_TOP, n.saturating_sub(1).min(BUTTON_ROWS));
        }
        if row.tab(hidden).is_some() {
            return (TABBED_TOP, n.min(TABBED_ROWS));
        }
        let shown = if row.centred() && row.page() == QuickRow::POWER { n } else { n.min(MENU_ROWS) };
        return (MENU_CENTRE - SYS_PITCH * shown as f32 / 2.0, shown);
    }
    if airy(row) {
        let top = if row.tab(hidden).is_some() { BOOK_TABBED_TOP } else { BOOK_ROWS_TOP };
        return (top, n.min(AIRY_ROWS));
    }
    if half(row) {
        let (rows, top, ..) = half_page(row, hidden);
        return (top, rows.len());
    }
    if row.tab(hidden).is_some() {
        return (BOOK_TABBED_TOP, n.min(BOOK_TABBED_ROWS));
    }
    if true {
        return (BOOK_ROWS_TOP, n.min(BOOK_ROWS));
    }
    if top_button(row) {
        return (BUTTON_ROWS_TOP, n.saturating_sub(1).min(BUTTON_ROWS));
    }
    let page = row.page();
    if page == QuickRow::PLAY_SCREEN {
        return (HELP_Y - PANEL_GAP - QUICK_PITCH * n as f32, n);
    }
    if row.tab(hidden).is_some() {
        return (TABBED_TOP, n.min(TABBED_ROWS));
    }
    let shown = if row.centred() { n } else { n.min(MENU_ROWS) };
    (MENU_CENTRE - QUICK_PITCH * shown as f32 / 2.0, shown)
}
/// Faces are rendered white and tinted with the theme's ink when drawn.
const FACE_INK: [u8; 3] = [0xff, 0xff, 0xff];

/// The on/off switch: a flat pill in one colour, as on a phone.
pub const SWITCH_W: u32 = 20;
pub const SWITCH_H: u32 = 20;
const SWITCH_STROKE: f32 = 2.0;

pub fn quick_label_face(row: QuickRow, _lit: bool) -> UndoFace {
    if row.heading() {
        return heading_face(row.label());
    }
    quick_text_face(row.label(), FACE_INK)
}

/// A list heading on a menu page: the help line's size, low in a row's face so it sits just
/// over the rows it names.
fn heading_face(label: &str) -> UndoFace {
    if true {
        return book_line(&label.to_uppercase(), LABEL_PX, LABEL_TRACK, MENU_H, row_baseline());
    }
    let Some(font) = text::label_font() else {
        return UndoFace { rgba: Vec::new(), w: 0, h: 0 };
    };
    let layout = text::fit(font, label, OUT_W as f32, 1, HELP_PX, HELP_PX);
    let set = layout
        .lines
        .iter()
        .map(|l| text::line_width(font, l, layout.px, layout.tracking))
        .fold(0.0, f32::max);
    let w = set.ceil() as u32 + 2 * MENU_PAD;
    let mut rgba = vec![0u8; (w * MENU_H * 4) as usize];
    text::draw_centred(&mut rgba, w, MENU_H, &layout, FACE_INK);
    // Down so it sits over the next row rather than in the middle of its own.
    let drop = (MENU_H as usize / 5) * (w as usize) * 4;
    let mut low = vec![0u8; rgba.len()];
    low[drop..].copy_from_slice(&rgba[..rgba.len() - drop]);
    UndoFace { rgba: low, w, h: MENU_H }
}

pub fn quick_name_face(name: &str, max_w: u32) -> UndoFace {
    // The manual's type: cut with an ellipsis to fit.
    if let Some(font) = text::manual_bold_font() {
        let mut s = name.to_owned();
        let mut chars: Vec<char> = name.chars().collect();
        while text::line_width(font, &s, MANUAL_PX, -0.2) + 2.0 * MENU_PAD as f32 > max_w as f32 && !chars.is_empty() {
            chars.pop();
            s = format!("{}…", chars.iter().collect::<String>().trim_end());
        }
        return quick_value_face(&s, false);
    }
    let Some(font) = text::label_font() else {
        return UndoFace { rgba: Vec::new(), w: 0, h: 0 };
    };
    let fit = |s: &str| {
        let mut l = text::fit_keep_case(font, s, OUT_W as f32, 1, QUICK_PX, QUICK_PX);
        l.tracking = 0.4;
        l
    };
    let width = |l: &text::Layout| {
        l.lines
            .iter()
            .map(|t| text::line_width(font, t, l.px, l.tracking))
            .fold(0.0, f32::max)
    };
    let mut layout = fit(name);
    let mut chars: Vec<char> = name.chars().collect();
    while width(&layout) > max_w as f32 && !chars.is_empty() {
        chars.pop();
        layout = fit(&format!("{}…", chars.iter().collect::<String>().trim_end()));
    }
    let w = width(&layout).ceil() as u32 + 2 * MENU_PAD;
    let mut rgba = vec![0u8; (w * MENU_H * 4) as usize];
    text::draw_centred(&mut rgba, w, MENU_H, &layout, FACE_INK);
    UndoFace { rgba, w, h: MENU_H }
}

/// A small padlock, drawn smooth, white to be tinted: a network that wants a password.
pub fn lock_face() -> UndoFace {
    const SS: u32 = 4;
    let (w, h) = (12u32, 15u32);
    let lit = |x: f32, y: f32| -> bool {
        // The body, rounded a little.
        let body = x >= 0.5 && x <= 11.5 && y >= 6.5 && y <= 14.5;
        // The shackle: a ring's top half and its legs, 2 px thick.
        let (cx, cy, r) = (6.0, 6.5, 4.0);
        let d = ((x - cx).powi(2) + (y - cy).powi(2)).sqrt();
        let ring = y <= cy && d >= r - 1.0 && d <= r + 1.0;
        let legs = y > cy - 0.5 && y < 7.0 && ((x - 2.0).abs() <= 1.0 || (x - 10.0).abs() <= 1.0);
        body || ring || legs
    };
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for py in 0..h {
        for px in 0..w {
            let mut hits = 0;
            for sy in 0..SS {
                for sx in 0..SS {
                    let x = px as f32 + (sx as f32 + 0.5) / SS as f32;
                    let y = py as f32 + (sy as f32 + 0.5) / SS as f32;
                    hits += u32::from(lit(x, y));
                }
            }
            let a = (hits * 255 / (SS * SS)) as u8;
            rgba.extend_from_slice(&[255, 255, 255, a]);
        }
    }
    UndoFace { rgba, w, h }
}

fn cap_centre(label: &fontdue::Font, h: u32) -> f32 {
    match label.horizontal_line_metrics(QUICK_PX) {
        Some(v) => {
            (h as f32 - v.new_line_size) / 2.0 + v.ascent
                - label.metrics('H', QUICK_PX).height as f32 / 2.0
        }
        None => h as f32 / 2.0,
    }
}

fn row_cap_centre() -> f32 {
    match text::label_font() {
        Some(label) => cap_centre(label, MENU_H),
        None => MENU_H as f32 / 2.0,
    }
}

pub fn quick_pointer_face() -> UndoFace {
    let s = POINTER_SCALE;
    let w = POINTER[0].len() * s;
    let h = (MENU_H + 2 * POINTER_BLEED) as usize;
    let centre = row_cap_centre() + POINTER_BLEED as f32;
    let tip = POINTER.len() / 2 * s + s / 2;
    let top = (centre - tip as f32).round() as usize;
    let mut rgba = vec![0u8; w * h * 4];
    for (y, row) in POINTER.iter().enumerate() {
        for (x, _) in row.chars().enumerate().filter(|(_, ch)| *ch != '.') {
            for py in top + y * s..top + (y + 1) * s {
                for px in x * s..(x + 1) * s {
                    let at = (py * w + px) * 4;
                    rgba[at..at + 4].copy_from_slice(&[
                        MENU_INK[0],
                        MENU_INK[1],
                        MENU_INK[2],
                        0xff,
                    ]);
                }
            }
        }
    }
    UndoFace {
        rgba,
        w: w as u32,
        h: h as u32,
    }
}

pub fn quick_value_face(text: &str, _lit: bool) -> UndoFace {
    // The manual's value: FreeSans Bold, on the row's baseline.
    let Some(font) = text::manual_bold_font() else {
        return UndoFace { rgba: Vec::new(), w: 0, h: 0 };
    };
    let w = text::line_width(font, text, MANUAL_PX, -0.2).ceil() as u32 + 2 * MENU_PAD;
    let mut rgba = vec![0u8; (w * MENU_H * 4) as usize];
    let base = row_baseline().round();
    let mut pen = MENU_PAD as f32;
    for ch in text.chars() {
        let (m, cov) = font.rasterize(ch, MANUAL_PX);
        let gx = (pen + m.xmin as f32).round() as i32;
        let gy = (base - (m.height as f32 + m.ymin as f32)).round() as i32;
        for y in 0..m.height {
            for x in 0..m.width {
                let (qx, qy) = (gx + x as i32, gy + y as i32);
                if qx < 0 || qy < 0 || qx >= w as i32 || qy >= MENU_H as i32 {
                    continue;
                }
                let at = ((qy as u32 * w + qx as u32) * 4) as usize;
                let a = cov[y * m.width + x].max(rgba[at + 3]);
                rgba[at..at + 4].copy_from_slice(&[255, 255, 255, a]);
            }
        }
        pen += m.advance_width - 0.2;
    }
    print_ink(&mut rgba, w as usize, text);
    UndoFace { rgba, w, h: MENU_H }
}

fn quick_text_face(label: &str, colour: [u8; 3]) -> UndoFace {
    let Some(font) = text::label_font() else {
        return UndoFace {
            rgba: Vec::new(),
            w: 0,
            h: 0,
        };
    };
    let mut layout = text::fit_keep_case(font, label, OUT_W as f32, 1, QUICK_PX, QUICK_PX);
    // The manual sets its rows at their natural spacing.
    layout.tracking = 0.4;
    let set = layout
        .lines
        .iter()
        .map(|l| text::line_width(font, l, layout.px, layout.tracking))
        .fold(0.0, f32::max);
    let w = set.ceil() as u32 + 2 * MENU_PAD;
    let mut rgba = vec![0u8; (w * MENU_H * 4) as usize];
    text::draw_centred(&mut rgba, w, MENU_H, &layout, colour);
    UndoFace { rgba, w, h: MENU_H }
}

/// The help line for a row, in white for tinting. Rows with nothing to say have none.
pub fn quick_help_face(row: QuickRow) -> Option<UndoFace> {
    let line = row.help()?;
    Some(book_hint_line(line))
}

/// A help line in white for tinting, as the menus' under their rows: for the pages that say
/// what is going on over their legend.
pub fn help_line_face(line: &str) -> Option<UndoFace> {
    // The manual's help line: 12 px, set from the left margin.
    if true {
        return Some(book_help_face(line));
    }
    let font = text::label_font()?;
    let layout = text::fit(font, line, HELP_MAX_W, 1, HELP_PX, HELP_MIN_PX);
    let set = layout
        .lines
        .iter()
        .map(|l| text::line_width(font, l, layout.px, layout.tracking))
        .fold(0.0, f32::max);
    let w = (set.ceil() as u32 + 4).min(HELP_MAX_W as u32);
    let mut rgba = vec![0u8; (w * HELP_H * 4) as usize];
    text::draw_centred(&mut rgba, w, HELP_H, &layout, FACE_INK);
    Some(UndoFace { rgba, w, h: HELP_H })
}

/// A tick box in white, as a manual prints its options (Roy 16-nov, in place of the switch):
/// an outlined square, with a tick in it when on.
pub fn quick_switch_face(on: bool) -> UndoFace {
    const SS: usize = 4;
    let (w, h) = (SWITCH_W as usize, SWITCH_H as usize);
    let n = w as f32;
    let seg = |px: f32, py: f32, a: (f32, f32), b: (f32, f32)| -> f32 {
        let (vx, vy) = (b.0 - a.0, b.1 - a.1);
        let t = (((px - a.0) * vx + (py - a.1) * vy) / (vx * vx + vy * vy)).clamp(0.0, 1.0);
        ((px - a.0 - t * vx).powi(2) + (py - a.1 - t * vy).powi(2)).sqrt()
    };
    let tick = [(n * 0.24, n * 0.52), (n * 0.42, n * 0.70), (n * 0.77, n * 0.30)];
    let mut rgba = vec![0u8; w * h * 4];
    for py in 0..h {
        for px in 0..w {
            let mut cover = 0.0f32;
            for sy in 0..SS {
                for sx in 0..SS {
                    let x = px as f32 + (sx as f32 + 0.5) / SS as f32;
                    let y = py as f32 + (sy as f32 + 0.5) / SS as f32;
                    let edge = x < SWITCH_STROKE || y < SWITCH_STROKE || x > n - SWITCH_STROKE || y > n - SWITCH_STROKE;
                    let ticked = on && (seg(x, y, tick[0], tick[1]) < 1.4 || seg(x, y, tick[1], tick[2]) < 1.4);
                    if edge || ticked {
                        cover += 1.0;
                    }
                }
            }
            let a = (cover / (SS * SS) as f32 * 255.0).round() as u8;
            let at = (py * w + px) * 4;
            rgba[at..at + 4].copy_from_slice(&[0xff, 0xff, 0xff, a]);
        }
    }
    UndoFace {
        rgba,
        w: SWITCH_W,
        h: SWITCH_H,
    }
}

pub fn quick_caret_face(right: bool) -> UndoFace {
    let glyph = if right { '\u{f0da}' } else { '\u{f0d9}' };
    let (Some(symbols), Some(label)) = (crate::icon::symbols_font(), text::label_font()) else {
        return UndoFace {
            rgba: Vec::new(),
            w: 0,
            h: 0,
        };
    };
    let (m, cov) = symbols.rasterize(glyph, CARET_PX);
    let (w, h) = (m.width as u32, MENU_H);
    let centre = cap_centre(label, h);
    let top = (centre - m.height as f32 / 2.0).round() as i32;
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    for gy in 0..m.height {
        let y = top + gy as i32;
        if y < 0 || y >= h as i32 {
            continue;
        }
        for gx in 0..m.width {
            let at = ((y as u32 * w + gx as u32) * 4) as usize;
            let a = cov[gy * m.width + gx];
            rgba[at..at + 4].copy_from_slice(&[FACE_INK[0], FACE_INK[1], FACE_INK[2], a]);
        }
    }
    UndoFace { rgba, w, h }
}

pub fn quick_legend_faces() -> [UndoFace; 11] {
    [
        tint_mask(hint_face("B", "Back")),
        tint_mask(arrows_hint_face("Change")),
        tint_mask(hint_face("A", "Open")),
        tint_mask(hint_face("B", "Resume")),
        tint_mask(hint_face("A", "Select")),
        tint_mask(crate::plate::keys_hint_face(&["L1", "R1"], "Tab")),
        tint_mask(hint_face("A", "Join")),
        tint_mask(hint_face("A", "Forget")),
        tint_mask(hint_face("A", "Connect")),
        tint_mask(hint_face("A", "Disconnect")),
        tint_mask(hint_face("X", "Forget")),
    ]
}

/// Every tab name, white, in the Buttons page's tab face, in TAB_GROUPS order.
pub fn quick_tab_faces() -> Vec<UndoFace> {
    QuickRow::TAB_GROUPS
        .iter()
        .flat_map(|g| g.iter())
        .map(|(_, name)| crate::buttons_help::tab_face(name))
        .collect()
}

pub struct QuickMenuFaces {
    pub labels: Vec<[(TexId, u32, u32); 2]>,
    pub pointer: (TexId, u32, u32),
    pub values: Vec<[(TexId, u32, u32); 2]>,
    pub carets: [(TexId, u32, u32); 2],
    pub legend: [(TexId, u32); 11],
    /// The Wi-Fi mark and a padlock, white, for the network rows.
    pub wifi: (TexId, u32, u32),
    pub lock: (TexId, u32, u32),
    /// Every tab's name in white, in TAB_GROUPS order.
    pub tabs: Vec<(TexId, u32, u32)>,
    /// Off, on.
    pub switches: [(TexId, u32, u32); 2],
    pub help: Vec<Option<(TexId, u32, u32)>>,
    /// Pointing up and down, where a page carries on.
    pub more: [(TexId, u32, u32); 2],
    /// The manual's own faces (`book_faces`).
    pub book: Vec<(TexId, u32, u32)>,
}

/// A network heard nearby, as its row shows it.
pub struct NearbyRow {
    pub name: [(TexId, u32, u32); 2],
    pub secure: bool,
    /// One to three bars.
    pub bars: u8,
}

/// What the joined network's row says while Wi-Fi is on.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Joined {
    /// Looking for a saved network to join.
    Searching,
    /// None of the saved networks is near, or none is saved.
    NotConnected,
    /// The password was taken; waiting for an address.
    Connecting,
    Connected,
}

pub struct QuickMenu<'a> {
    pub row: QuickRow,
    /// The networks nearby, Nearby0 first.
    pub nearby: &'a [NearbyRow],
    pub joined: Joined,
    /// The joined network's signal, one to three bars; 0 when unknown.
    pub signal: u8,
    /// Values made for this moment, like an address or CONNECTING, by row.
    pub texts: &'a [(QuickRow, [(TexId, u32, u32); 2])],
    /// Rows named for this moment, like a Bluetooth device's own name.
    pub names: &'a [(QuickRow, [(TexId, u32, u32); 2])],
    /// A row whose work is under way: a spinner where its value goes.
    pub busy: Option<QuickRow>,
    /// A second row at work, like Cheats while its codes are fetched next to Instructions.
    pub busy_too: Option<QuickRow>,
    /// The Bluetooth device under the cursor is connected: A disconnects it.
    pub bt_connected: bool,
    /// Over a page that is about one thing: the joined network's name over its details.
    pub title: Option<(TexId, u32, u32)>,
    /// For what turns: the spinner.
    pub now: u64,
    pub hidden: &'a [QuickRow],
    pub values: [Option<QuickValue>; QuickRow::ALL.len()],
    pub clock: Option<[(TexId, u32, u32); 2]>,
    /// The connected network's name, or that there is none.
    pub network: Option<[(TexId, u32, u32); 2]>,
    /// The clock's city, on Time Zone.
    pub zone: Option<[(TexId, u32, u32); 2]>,
    /// A row shown faded that takes no input, like Date & Time while Auto Time is on.
    pub locked: Option<QuickRow>,
    /// A second faded row, on General: Calibrate Screen while Screen Calibration is off.
    pub locked_too: Option<QuickRow>,
    /// Any number of further faded rows: in game, whatever has nothing to open (no manual, no
    /// cheats, nothing saved).
    pub locked_rows: &'a [QuickRow],
    pub wallpaper: Option<[(TexId, u32, u32); 2]>,
    pub faces: Option<&'a QuickMenuFaces>,
    pub ground: Option<TexId>,
    pub palette: Option<[(TexId, u32, u32); 2]>,
    pub gba_bezel: Option<[(TexId, u32, u32); 2]>,
    pub gb_bezel: Option<[(TexId, u32, u32); 2]>,
    pub gbc_bezel: Option<[(TexId, u32, u32); 2]>,
    pub bezel: Option<[(TexId, u32, u32); 2]>,
    pub over_game: bool,
    pub canvas: Canvas,
    pub ink: Ink,
    /// The first row shown on a page that scrolls (see `quick_first`).
    pub first: usize,
    /// Rows shown under another row's name: in game, LCD Filter reads Dot Matrix on a GBA.
    pub named_as: &'a [(QuickRow, QuickRow)],
}

impl QuickMenu<'_> {
    fn is_busy(&self, row: QuickRow) -> bool {
        self.busy == Some(row) || self.busy_too == Some(row)
    }

    fn is_locked(&self, row: QuickRow) -> bool {
        self.locked == Some(row) || self.locked_too == Some(row) || self.locked_rows.contains(&row)
    }

    /// The menu as a page of the instruction manual (v1.4 experiment).
    pub fn draw(&self, out: &mut Vec<Draw>) {
        let from = out.len();
        self.draw_classic(out);
        let k = page_in(self.row.page().as_ptr() as usize, self.now, 0);
        if k < 1.0 {
            for d in &mut out[from..] {
                match d {
                    Draw::Rect { w, h, .. } if *w >= self.canvas.w && *h >= OUT_H as f32 => {}
                    Draw::Rect { colour, .. } | Draw::Tint { colour, .. } | Draw::Shade { colour, .. } | Draw::Slice { colour, .. } => colour[3] *= k,
                    Draw::Tex { alpha, .. } | Draw::Part { alpha, .. } => *alpha *= k,
                    _ => {}
                }
            }
        }
        sim_zoom(&mut out[from..]);
    }

    fn draw_classic(&self, out: &mut Vec<Draw>) {
        let ink = if self.over_game {
            theme::OVER_GAME
        } else {
            self.ink
        };
        // Over a wallpaper (or a game) the menu's words carry the shelf's soft shadow (Roy).
        SHADE.with(|c| c.set((ink.wash[3] < 1.0).then_some(ink.on_bar)));
        match (self.over_game, self.row.page() == QuickRow::PLAY_SCREEN) {
            // No ground of its own over the shelf's wallpaper: only a dark see-through layer (Roy 7-dec).
            (false, _) if CLEAR_GROUND.with(|c| c.get()) => out.push(Draw::Rect { x: 0.0, y: 0.0, w: self.canvas.w, h: OUT_H as f32, colour: ink.wash }),
            (false, _) => draw_menu_ground(self.canvas, self.ground, ink, out),
            (true, panel) => {
                let y = match panel {
                    true => quick_row_top(self.row.page()[0], self.hidden) - PANEL_GAP,
                    false => 0.0,
                };
                out.push(Draw::Rect {
                    x: 0.0,
                    y,
                    w: self.canvas.w,
                    h: OUT_H as f32 - y,
                    colour: ink.wash,
                });
            }
        }
        let all_rows = self.row.shown(self.hidden);
        let mut shown_rows: &[QuickRow] = &all_rows;
        let pitch = SYS_PITCH;
        let (top, visible) = page_layout(self.row, self.hidden);
        let first = quick_first(self.row, self.hidden, self.first);
        let mut sel = self.row.position(self.hidden);
        let button = top_button(self.row);
        if button {
            // The big button is drawn by the app on top; its rows start under it.
            shown_rows = &shown_rows[1..];
            sel = sel.saturating_sub(1);
            if self.row == QuickRow::Achievements {
                out.push(Draw::Rect {
                    x: 0.0,
                    y: BUTTON_TOP,
                    w: self.canvas.w,
                    h: BUTTON_H,
                    colour: ink.bar,
                });
            }
        }
        if self.row != QuickRow::Achievements || !button {
            out.push(Draw::Rect {
                x: 0.0,
                y: top + pitch * (sel - first) as f32 + BAR_INSET,
                w: self.canvas.w,
                h: pitch - 2.0 * BAR_INSET,
                colour: ink.bar,
            });
        }
        let Some(faces) = self.faces else {
            return;
        };
        if let Some((g, lit)) = self.row.tabs(self.hidden) {
            let skip: usize = QuickRow::TAB_GROUPS[..g].iter().map(|t| t.len()).sum();
            let group = faces.tabs.iter().skip(skip).take(QuickRow::TAB_GROUPS[g].len());
            let total: f32 = group.clone().map(|t| t.1 as f32 + 2.0 * TAB_PAD).sum::<f32>()
                + TAB_GAP;
            let mut x = self.canvas.centred(total).round();
            for (i, &(tex, w, h)) in group.enumerate() {
                let cell = w as f32 + 2.0 * TAB_PAD;
                if i == lit {
                    let (bx, bw) = tab_glide(x, cell, self.now);
                    out.push(Draw::Rect { x: bx, y: TAB_Y, w: bw, h: h as f32, colour: ink.bar });
                }
                let colour = if i == lit { ink.on_bar } else { ink.dim };
                tint(out, tex, x + TAB_PAD, TAB_Y, w, h, colour);
                x += cell + TAB_GAP;
            }
        }
        let (right, pad) = (self.canvas.w - QUICK_EDGE, MENU_PAD as f32);
        let centre = row_cap_centre();
        // Arrows where the page carries on above or below.
        let [up, down] = faces.more;
        if first > 0 {
            let (x, y) = (self.canvas.centred(up.1 as f32), top - MORE_GAP - up.2 as f32);
            tint(
                out,
                up.0,
                x,
                y,
                up.1,
                up.2,
                ink.dim,
            );
        }
        if first + visible < shown_rows.len() {
            let (x, y) = (self.canvas.centred(down.1 as f32), top + pitch * visible as f32 + MORE_GAP);
            tint(
                out,
                down.0,
                x,
                y,
                down.1,
                down.2,
                ink.dim,
            );
        }
        for (i, row) in shown_rows.iter().copied().enumerate() {
            if i < first || i >= first + visible {
                continue;
            }
            let y = top + pitch * (i - first) as f32 + TYPE_DROP;
            let lit = row == self.row;
            let colour = match (lit, self.is_locked(row)) {
                (true, true) => [
                    ink.on_bar[0],
                    ink.on_bar[1],
                    ink.on_bar[2],
                    ink.on_bar[3] * 0.45,
                ],
                (true, false) => ink.on_bar,
                (false, true) => [ink.dim[0], ink.dim[1], ink.dim[2], ink.dim[3] * 0.45],
                (false, false) => ink.dim,
            };
            let named = self
                .named_as
                .iter()
                .find(|(r, _)| *r == row)
                .map_or(row, |&(_, as_row)| as_row);
            // The network joined: its own name is the row, like a phone's Wi-Fi list.
            let named_now = self.names.iter().find(|(r, _)| *r == row).map(|(_, n)| n[lit as usize]);
            let label = match (row, self.network, row.nearby_slot()) {
                _ if named_now.is_some() => named_now,
                (QuickRow::ConnectedTo, Some(n), _) => Some(n[lit as usize]),
                (_, _, Some(k)) => self.nearby.get(k).map(|n| n.name[lit as usize]),
                _ => faces.labels.get(named.index()).map(|l| l[lit as usize]),
            };
            if let Some((tex, w, h)) = label {
                let x = match row.centred() {
                    true => self.canvas.centred(w as f32),
                    false => QUICK_LABEL_X - pad,
                };
                tint(out, tex, x, y, w, h, colour);
                // A centred row at work: its spinner beside the words.
                if row.centred() && self.is_busy(row) {
                    draw_spinner(out, x + w as f32 + ICON_GAP + SPIN_R, y + centre, self.now, colour);
                }
            }
            if row.centred() || row.heading() {
                continue;
            }
            let mid = y + centre;
            // A network nearby: a padlock when it wants a password, and its signal.
            if let Some(n) = row.nearby_slot().and_then(|k| self.nearby.get(k)) {
                let bx = right - BARS_W;
                draw_bars(out, bx, mid, n.bars, colour);
                if n.secure {
                    let (tex, w, h) = faces.lock;
                    let lx = bx - ICON_GAP - w as f32;
                    tint(out, tex, lx, mid - h as f32 / 2.0 + 1.0, w, h, colour);
                }
                continue;
            }
            let text = self
                .texts
                .iter()
                .find(|(r, _)| *r == row)
                .map(|(_, t)| t[lit as usize]);
            if self.is_busy(row) {
                draw_spinner(out, right - SPIN_R, mid, self.now, colour);
                continue;
            }
            if row == QuickRow::ConnectedTo {
                let [_, (right_tex, rw, rh)] = faces.carets;
                match self.joined {
                    Joined::Connected => {
                        let rx = right - rw as f32;
                        tint(out, right_tex, rx, y, rw, rh, colour);
                        let (tex, w, h) = faces.wifi;
                        let wx = rx - CARET_GAP - w as f32;
                        tint(out, tex, wx, mid - h as f32 / 2.0, w, h, colour);
                    }
                    Joined::Connecting => {
                        let mut x = right + pad;
                        // A small word, at the help line's size, centred on the row.
                        if let Some((tex, w, h)) = text {
                            x -= w as f32 + pad;
                            tint(out, tex, x, mid - h as f32 / 2.0, w, h, colour);
                        }
                        draw_spinner(out, x - ICON_GAP - SPIN_R, mid, self.now, colour);
                    }
                    Joined::Searching => {
                        draw_spinner(out, right - SPIN_R, mid, self.now, colour)
                    }
                    Joined::NotConnected => {}
                }
                continue;
            }
            if let Some((tex, w, h)) = text {
                let x = right + pad - w as f32;
                tint(out, tex, x, y, w, h, colour);
                // Signal: its bars ahead of the word.
                if row == QuickRow::NetSignal && self.signal > 0 {
                    draw_bars(out, x + pad - ICON_GAP - BARS_W, mid, self.signal, colour);
                }
                continue;
            }
            let picked = self.values[row.index()];
            if row == QuickRow::NightSchedule && !self.texts.iter().any(|(r, _)| *r == row) {
                let (tex, w, h) = faces.switches[0];
                tint(out, tex, right - w as f32, y + centre - h as f32 / 2.0, w, h, colour);
                continue;
            }
            if let Some(on) = picked.and_then(QuickValue::switch) {
                let (tex, w, h) = faces.switches[on as usize];
                let sy = y + centre - h as f32 / 2.0;
                let (k, pop, nudge) = switch_flip(row.index(), on, self.now);
                if k < 1.0 {
                    // the old look dissolves into the new one, the whole switch pops and the
                    // knob's side leans the way it goes
                    let (otex, ..) = faces.switches[!on as usize];
                    let (pw, ph) = (w as f32 * pop, h as f32 * pop);
                    let (bx, by) = (right - w as f32 + (w as f32 - pw) / 2.0 + nudge, sy + (h as f32 - ph) / 2.0);
                    out.push(Draw::Tint { x: bx.round(), y: by.round(), w: pw.round(), h: ph.round(), tex: otex, colour: fade(colour, 1.0 - k) });
                    out.push(Draw::Tint { x: bx.round(), y: by.round(), w: pw.round(), h: ph.round(), tex, colour: fade(colour, k) });
                } else {
                    tint(out, tex, right - w as f32, sy, w, h, colour);
                }
                continue;
            }
            if picked == Some(QuickValue::Slider) {
                draw_slider(out, right, y + centre, row, colour, self.now);
                continue;
            }
            let value = match row {
                QuickRow::NightFrom | QuickRow::NightTo | QuickRow::NightSchedule => {
                    self.texts.iter().find(|(r, _)| *r == row).map(|(_, t)| t[lit as usize])
                }
                QuickRow::DateTime => self.clock.map(|c| c[lit as usize]),
                QuickRow::TimeZone => self.zone.map(|c| c[lit as usize]),
                QuickRow::Wallpaper => self.wallpaper.map(|c| c[lit as usize]),
                QuickRow::Palette | QuickRow::GbPalettes => self.palette.map(|c| c[lit as usize]),
                QuickRow::GbaBezel => self.gba_bezel.map(|c| c[lit as usize]),
                QuickRow::GbBezel => self.gb_bezel.map(|c| c[lit as usize]),
                QuickRow::GbcBezel => self.gbc_bezel.map(|c| c[lit as usize]),
                QuickRow::Bezel => self.bezel.map(|c| c[lit as usize]),
                _ => picked
                    .and_then(|v| faces.values.get(v.index()))
                    .map(|v| v[lit as usize]),
            };
            let [(left_tex, lw, lh), (right_tex, rw, rh)] = faces.carets;
            let Some((tex, w, h)) = value else {
                // A row that opens a page of its own: a caret says there is more inside.
                if row.opens() {
                    tint(out, right_tex, right - rw as f32, y, rw, rh, colour);
                }
                continue;
            };
            if !lit || row.opens() || row.read_only() || self.is_locked(row) {
                tint(out, tex, right + pad - w as f32, y, w, h, colour);
                continue;
            }
            let rx = right - rw as f32;
            tint(out, right_tex, rx, y, rw, rh, colour);
            let vx = rx - CARET_GAP + pad - w as f32;
            tint(out, tex, vx, y + value_hop(row.index(), tex, self.now), w, h, colour);
            tint(
                out,
                left_tex,
                vx + pad - CARET_GAP - lw as f32,
                y,
                lw,
                lh,
                colour,
            );
        }
        if let Some((tex, w, h)) = self.title {
            tint(out, tex, self.canvas.centred(w as f32), TITLE_Y, w, h, ink.text);
        }
        let help_row = self
            .named_as
            .iter()
            .find(|(r, _)| *r == self.row)
            .map_or(self.row, |&(_, as_row)| as_row);
        if let Some(&Some((tex, w, h))) = faces.help.get(help_row.index()) {
            let x = self.canvas.centred(w as f32).round();
            crate::plate::shaded_hint(out, tex, x, HELP_Y.round(), w as f32, h as f32, ink.dim, ink.wash);
        }
        let [back, change, open, resume, select, tab, join, forget, connect, disconnect, bt_forget] =
            faces.legend;
        let back = match self.row.page() == QuickRow::PLAY {
            true => resume,
            false => back,
        };
        let other = match (self.row.page() == QuickRow::POWER || self.row == QuickRow::ClearCache, self.row.opens()) {
            _ if self.row.bt_mine().is_some() && self.bt_connected => disconnect,
            _ if self.row.bt_mine().is_some() || self.row.bt_other().is_some() => connect,
            _ if self.row.joins() => join,
            _ if self.row.acts() => forget,
            (true, _) => select,
            (false, true) => open,
            (false, false) => change,
        };
        // A row that only tells, like Connected To, has nothing to change.
        let tabbed = self.row.tab(self.hidden).is_some();
        let hints: &[(TexId, u32)] = match (self.row.read_only() || self.is_locked(self.row), tabbed) {
            (true, false) => &[back],
            // Arrows or A first, Back after, L1 R1 last (Roy 2026-11-14).
            (true, true) => &[back, tab],
            (false, false) => &[other, back],
            // A paired device can be forgotten: X, beside A.
            (false, true) if self.row.bt_mine().is_some() || self.row.mine_slot().is_some() => &[other, bt_forget, back, tab],
            (false, true) => &[other, back, tab],
        };
        for (tex, w, x) in centred_hints(self.canvas, hints, LEGEND_GAP) {
            crate::plate::shaded_hint(out, tex, x.round(), LEGEND_Y.round(), w as f32, HINT_H as f32, ink.text, ink.wash);
        }
    }
}

/// The menu's ground: the theme's wallpaper under a light wash, or plain black when Wallpaper
/// is Off.
pub fn draw_menu_ground(canvas: Canvas, ground: Option<TexId>, ink: Ink, out: &mut Vec<Draw>) {
    let (w, h) = (canvas.w, OUT_H as f32);
    match ground {
        Some(tex) => {
            out.push(Draw::Part {
                x: 0.0,
                y: 0.0,
                w,
                h,
                tex,
                alpha: 1.0,
                uv: canvas.cover(OUT_W as f32, OUT_H as f32),
            });
            out.push(Draw::Rect {
                x: 0.0,
                y: 0.0,
                w,
                h,
                colour: ink.wash,
            });
        }
        None => out.push(Draw::Rect {
            x: 0.0,
            y: 0.0,
            w,
            h,
            colour: [0.0, 0.0, 0.0, 1.0],
        }),
    }
}

/// The row height: every menu uses the full pitch; longer pages scroll instead.
pub fn quick_pitch(_rows: usize) -> f32 {
    SYS_PITCH
}

/// Where `row` sits with its page scrolled to the top.
pub fn quick_row_top(row: QuickRow, hidden: &[QuickRow]) -> f32 {
    if half(row) {
        let (rows, top, box_top, ..) = half_page(row, hidden);
        return match rows.iter().position(|r| *r == row) {
            Some(i) => top + HALF_PITCH * i as f32,
            None => box_top,
        };
    }
    let (top, _) = page_layout(row, hidden);
    top + book_pitch(row) * row.position(hidden) as f32
}

/// A page's title, over its rows, where the tabs sit on a tabbed page.
const TITLE_Y: f32 = 12.0;
/// Signal bars: three, rising, as wide as this together.
const BAR_W: f32 = 4.0;
const BAR_STEP: f32 = 7.0;
const BARS_W: f32 = BAR_STEP * 2.0 + BAR_W;
/// Room between a row's icons.
const ICON_GAP: f32 = 10.0;
/// The spinner's reach from its centre.
const SPIN_R: f32 = 9.0;

/// Up to three signal bars, rising left to right, the rest faint; `mid` is the row's centre.
pub fn draw_bars(out: &mut Vec<Draw>, x: f32, mid: f32, bars: u8, colour: [f32; 4]) {
    for i in 0..3u8 {
        let h = 6.0 + 4.0 * i as f32;
        let c = match i < bars {
            true => colour,
            false => [colour[0], colour[1], colour[2], colour[3] * 0.3],
        };
        out.push(Draw::Rect {
            x: (x + BAR_STEP * i as f32).round(),
            y: (mid + 7.0 - h).round(),
            w: BAR_W,
            h,
            colour: c,
        });
    }
}

/// Eight dots round a ring, the lit one going round once a second with a fading tail.
pub fn draw_spinner(out: &mut Vec<Draw>, cx: f32, cy: f32, now: u64, colour: [f32; 4]) {
    draw_spinner_sized(out, cx, cy, SPIN_R, 4.0, now, colour);
}

/// The spinner at any size: `r` its radius, `dot` each dot's width.
pub fn draw_spinner_sized(
    out: &mut Vec<Draw>,
    cx: f32,
    cy: f32,
    r: f32,
    dot: f32,
    now: u64,
    colour: [f32; 4],
) {
    let head = ((now % 1000) * 8 / 1000) as usize;
    for i in 0..8usize {
        let a = i as f32 * std::f32::consts::FRAC_PI_4 - std::f32::consts::FRAC_PI_2;
        let age = (head + 8 - i) % 8;
        let fade = 1.0 - age as f32 / 8.0;
        let x = (cx + a.cos() * (r - dot / 2.0) - dot / 2.0).round();
        let y = (cy + a.sin() * (r - dot / 2.0) - dot / 2.0).round();
        round_dot(out, x, y, dot, [colour[0], colour[1], colour[2], colour[3] * (0.15 + 0.85 * fade)]);
    }
}

/// A round dot `d` across with its top left at (x, y): each pixel lit as much as the disc
/// covers it, so the edge is smooth and the dot reads round, not square.
pub(crate) fn round_dot(out: &mut Vec<Draw>, x: f32, y: f32, d: f32, colour: [f32; 4]) {
    const SUB: usize = 4;
    let r = d / 2.0;
    let n = d.ceil() as usize;
    for py in 0..n {
        for px in 0..n {
            let mut hit = 0;
            for sy in 0..SUB {
                for sx in 0..SUB {
                    let fx = px as f32 + (sx as f32 + 0.5) / SUB as f32 - r;
                    let fy = py as f32 + (sy as f32 + 0.5) / SUB as f32 - r;
                    if fx * fx + fy * fy <= r * r {
                        hit += 1;
                    }
                }
            }
            if hit > 0 {
                let cover = hit as f32 / (SUB * SUB) as f32;
                out.push(Draw::Rect {
                    x: x + px as f32,
                    y: y + py as f32,
                    w: 1.0,
                    h: 1.0,
                    colour: [colour[0], colour[1], colour[2], colour[3] * cover],
                });
            }
        }
    }
}

thread_local! {
    /// While a menu draws over the wallpaper: the ink of the words on the selection bar, which
    /// sit on the bar and need no shadow. None on a flat ground.
    static SHADE: std::cell::Cell<Option<[f32; 4]>> = const { std::cell::Cell::new(None) };
}

fn tint(out: &mut Vec<Draw>, tex: TexId, x: f32, y: f32, w: u32, h: u32, colour: [f32; 4]) {
    let (x, y) = (x.round(), y.round());
    if SHADE.with(|c| c.get()).is_some_and(|on_bar| on_bar != colour) {
        crate::slot_chrome::soft_shadow(tex, x, y, w as f32, h as f32, colour, 1.0, out);
    }
    out.push(Draw::Tint {
        x,
        y,
        w: w as f32,
        h: h as f32,
        tex,
        colour,
    });
}

// ---------------------------------------------------------------------------------------------
// The instruction manual (v1.4 experiment, Roy): every menu page as a page of a Game Boy
// manual. Paper and ink, a header with a rule, numbered rows with dot leaders, a footer with
// the help line, and thumb tabs for the chapters down the right edge.

/// The page's margins, in a 640 wide column.
const BOOK_M: f32 = 44.0;
const BOOK_R: f32 = 554.0;
/// The page number's right edge, out at the paper's edge (Roy 19-nov), under the thumb tabs.
pub const BOOK_NO_R: f32 = PAPER_R - 20.0;
/// Content in a block sits this far in.
const BOOK_IN: f32 = 12.0;
const BOOK_HEAD_RULE: f32 = 52.0;
const BOOK_TABS_Y: f32 = 62.0;
const BOOK_TABS_H: f32 = 30.0;
/// A tab's words sit this far in its block.
const TAB_IN: f32 = 10.0;

/// Tabs spread over the whole line from `m` to `r`: each cell its text plus the same extra, a
/// 2 px gap between them. Returns each cell's left edge and width.
fn tab_cells(widths: &[u32], m: f32, r: f32) -> Vec<(f32, f32)> {
    let n = widths.len().max(1) as f32;
    let base: f32 = widths.iter().map(|&w| w as f32 + 2.0 * TAB_IN).sum();
    let extra = ((r - m) - base - 2.0 * (n - 1.0)).max(0.0) / n;
    let mut x = m;
    widths
        .iter()
        .map(|&w| {
            let cell = (w as f32 + 2.0 * TAB_IN + extra).round();
            let out = (x.round(), cell);
            x += cell + 2.0;
            out
        })
        .collect()
}
const BOOK_ROWS_TOP: f32 = 64.0;
const BOOK_TABBED_TOP: f32 = 100.0;
const BOOK_PITCH: f32 = 40.0;
/// Settings pages as a manual explains them, not as a contents page (Roy 16-nov: too busy):
/// each row its name with a line of what it does under it, more room, no dot leaders.
const AIRY: bool = false;
const AIRY_ROWS: usize = 5;
const BOOK_ROWS: usize = 8;
const BOOK_TABBED_ROWS: usize = 8;
/// Where a page's own words end; under it the help line, then the foot rule low on the page
/// with the legend and the page number on one line under it, as a manual's foot (Roy 16-nov:
/// the foot sat too high).
const BOOK_FOOT_RULE: f32 = 392.0;
pub(crate) const BOOK_HELP_BASE: f32 = 452.0;
/// The manual's red (Game Boy owner's manual heads and numbers).
pub const MANUAL_RED: [f32; 4] = [220.0 / 255.0, 28.0 / 255.0, 20.0 / 255.0, 1.0];
/// The page number's and the help line's right edge, as the manual's margin.
pub const MANUAL_RIGHT: f32 = 602.0;
/// ... and its left one.
pub const MANUAL_LEFT: f32 = 38.0;
const BOOK_FOOT_LINE: f32 = 420.0;
const BOOK_LEGEND_TOP: f32 = 430.0;
/// The legend's keys, closer than the menus' own: they share the foot with the page number.
pub const BOOK_LEGEND_GAP: f32 = 22.0;
/// The in-game half manual: lower rows, and the achievements box over them.
const HALF_PITCH: f32 = BOOK_PITCH;
/// On the Screen page in a game, the hint's gap under the last row.
const HALF_HINT_GAP: f32 = 2.0;
const BOX_H: f32 = 86.0;
/// Where the label for the number column ends and the row's name starts.
const BOOK_NAME_X: f32 = BOOK_M + BOOK_IN + 42.0;
/// The type scale (ontwerpregels.md, size A, Roy 16-nov): rows 22, text 16, meta 15, labels 13 caps.
const TEXT_PX: f32 = 16.0;
const LABEL_PX: f32 = 13.0;
const LABEL_TRACK: f32 = 3.0;
const TAB_CAPS_PX: f32 = 13.0;
const TAB_CAPS_TRACK: f32 = 2.0;
const BOOK_LINE_H: u32 = 24;
pub(crate) const BOOK_LINE_BASE: f32 = 18.0;
const LEADER_STEP: f32 = 6.0;
const DOT_D: u32 = 3;
/// In step with the contents' eight rows (Roy 16-nov).
const THUMB_TOP: f32 = BOOK_ROWS_TOP + 1.0;
const THUMB_H: f32 = 38.0;
const THUMB_GAP: f32 = BOOK_PITCH - THUMB_H;
/// The game manual's own chapters (Roy 19-nov): in game the manual is another one, with its
/// own thumb tabs: 1 Save States, 2 Cheats, 3 Settings, and the appendix A (Achievements).
const GAME_CHAPTERS: usize = 3;
/// The appendix's chapter number; its thumb stands after the last chapter.
const APPENDIX: usize = 99;
/// A page number from the appendix counts on from here: A1, A2 ...
const APPENDIX_PAGES: usize = 1000;
/// The paper: the manual is held over the screen (Roy 16-nov), folded back at its spine on
/// the left, the leaves under the page showing at its right edge. The thumb tabs are cut into
/// the paper's own edge, never sticking out of it.
const PAPER_L: f32 = 14.0;
/// How strongly the page behind shows through (Roy 21-nov: a little clearer than first tried).
const GHOST_ALPHA: f32 = 0.06;
/// Print showing through the paper (the page behind, or a stand-in): on (Roy 22-nov).
/// (A switch, so it can be turned off in one place.)
pub(crate) const SHOW_THROUGH: bool = false;
const PAPER_ROUND: f32 = 7.0;
const PAPER_T: f32 = 12.0;
/// How far the game manual comes down to leave the status bar showing (PLATE_H 40 less the
/// paper's own top margin). Off for now (Roy 19-nov: the top bar is disabled while the game
/// manual is open): 28.0 brings it back.
const GAME_DROP: f32 = 0.0;
const PAPER_R: f32 = 626.0;
const PAPER_B: f32 = 468.0;

/// The manual was not up last frame. Counted in frames where the app counts them: a slow frame
/// (the achievements page drawn afresh, the shelves filled) is not the manual put away and
/// opened again (Roy 22-nov: a big achievement set opened and shut the manual in a loop).
fn away(a: &Anim, seen: u64, now: u64) -> bool {
    let frame = FRAME.with(|f| f.get());
    if frame > 0 {
        return a.seen_frame + 1 < frame || seen > now;
    }
    now.saturating_sub(seen) > 250 || seen > now
}

/// A new frame is being drawn.
pub fn book_frame() {
    FRAME.with(|f| f.set(f.get() + 1));
}

thread_local! {
    static FRAME: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    static BOOK_KEEP: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// The frame the console woke in (0: none): the manual open before the sleep stays open.
    static BOOK_WAKE: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    static VEIL_AT: std::cell::Cell<Option<u64>> = const { std::cell::Cell::new(None) };
}

/// The open manual stays open over a long frame (the app was busy): the next frame does not
/// open it afresh with its cover.
pub fn book_keep_open() {
    BOOK_KEEP.with(|k| k.set(true));
}

/// Back from the sleep (Roy 26-nov: the manual came in again with its cover): the manual
/// that was open stays open as it was, however long the console slept. Only the next frame.
pub fn book_keep_awake() {
    BOOK_WAKE.with(|w| w.set(FRAME.with(|f| f.get()).max(1)));
}

/// The manual is not drawn this frame (a picture fills the screen) but stays open: the next
/// frame it is drawn is not a manual opened afresh, with its cover.
pub fn book_hold(now: u64) {
    ANIM.with(|a| {
        let mut a = a.borrow_mut();
        if a.seen.is_some() {
            a.seen = Some(now);
            a.seen_frame = FRAME.with(|f| f.get());
        }
    });
}

fn book_woke() -> bool {
    let w = BOOK_WAKE.with(|w| w.get());
    w > 0 && FRAME.with(|f| f.get()) <= w + 1
}

/// The veil over the shelf as the manual opens: it fades in with the manual coming up
/// instead of falling at once (Roy 22-nov: the dimmed background jumped).
pub fn shelf_veil(now: u64) -> f32 {
    ANIM.with(|a| {
        let a = a.borrow();
        let keep = (BOOK_KEEP.with(|k| k.get()) && a.seen.is_some_and(|t| now.saturating_sub(t) < 5000) || book_woke() && a.seen.is_some()) && !a.closing;
        let fresh = !keep && (a.seen.is_none_or(|t| away(&a, t, now)) || a.over_game || a.closing);
        if fresh {
            VEIL_AT.with(|v| v.set(Some(now)));
            return 0.0;
        }
        let t = (since_ms(VEIL_AT.with(|v| v.get()), now) / GAME_VEIL_MS).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    })
}

/// What the held manual lies over stays, a little darker; it does not move with the paper.
pub fn book_veil(out: &mut Vec<Draw>, canvas: Canvas, a: f32) {
    rect(out, 0.0, 0.0, canvas.w, OUT_H as f32, [0.0, 0.0, 0.0, GAME_VEIL * a]);
}

/// A rectangle with stepped round corners (radius `r`), for the soft rings round the paper:
/// square rings stuck out past the paper's round corners.
fn round_rect(out: &mut Vec<Draw>, x: f32, y: f32, w: f32, h: f32, r: f32, colour: [f32; 4]) {
    let r = r.min(w / 2.0).min(h / 2.0);
    let n = (r.ceil() as usize).max(1);
    let st = r / n as f32;
    rect(out, x, y + r, w, h - 2.0 * r, colour);
    for j in 0..n {
        let dy = r - (j as f32 + 0.5) * st;
        let d = r - (r * r - dy * dy).max(0.0).sqrt();
        rect(out, x + d, y + j as f32 * st, w - 2.0 * d, st, colour);
        rect(out, x + d, y + h - (j as f32 + 1.0) * st, w - 2.0 * d, st, colour);
    }
}

/// The held manual's paper, its page origin at `origin` (0 for a full page; the half manual
/// in a game starts lower and runs off the screen's bottom edge).
pub fn book_paper(out: &mut Vec<Draw>, canvas: Canvas, ink: Ink, origin: f32, full: bool, a: f32) {
    let ox = canvas.centred(OUT_W as f32).round();
    let (x0, x1) = (ox + PAPER_L + book_inset(), ox + PAPER_R - book_inset());
    let y0 = origin + PAPER_T;
    let y1 = if full { origin + PAPER_B } else { OUT_H as f32 + 8.0 };
    let paper = fade(ink.wash, a);
    let solid = |c: [f32; 4], k: f32| [c[0] * k, c[1] * k, c[2] * k, c[3]];
    // The SNES reader (Roy 21-nov): a spread stapled in its middle, or the cover or back alone,
    // one page wide; every outer corner the small round.
    if READER.with(|r| r.get()) && FLAT.with(|f| f.get()) {
        let kind = NARROW.with(|n| n.get());
        let mid = ((x0 + x1) / 2.0).round();
        let (x0, x1) = match kind {
            1 => (x0, mid),
            2 => (mid, x1),
            _ => (x0, x1),
        };
        // (no light halo round the SNES manual: on a dark game it read as a glow and, cut by
        // the turning leaf, lost its corners, Roy 27-nov)
        for i in 1..=7 {
            let g = i as f32;
            let k = 0.20 * (1.0 - g / 8.0) * a;
            round_rect(out, x0 - 4.0 - g + 2.0, y0 - g + 5.0, x1 - x0 + 6.0 + 2.0 * g, y1 - y0 + 2.0 * g, 3.0 + g, [0.0, 0.0, 0.0, k]);
        }
        const R: f32 = 3.0;
        // (the full-width middle is the sheet a turning leaf is cut by: its scan reaches the edge)
        rect(out, x0, y0 + R, x1 - x0, y1 - y0 - 2.0 * R, paper);
        rect(out, x0 + R, y0, x1 - x0 - 2.0 * R, R, paper);
        rect(out, x0 + R, y1 - R, x1 - x0 - 2.0 * R, R, paper);
        for (cx, cy) in [(x0, y0), (x1 - 2.0 * R, y0), (x0, y1 - 2.0 * R), (x1 - 2.0 * R, y1 - 2.0 * R)] {
            round_dot(out, cx, cy, 2.0 * R, paper);
        }
        if kind == 0 {
            fold_shade(out, mid, y0, y1, a);
            if staples_here() {
                staple_pair(out, mid - 1.0, y0, y1 - y0, a);
            }
        }
        return;
    }
    // (no light halo round any manual: on a dark picture it read as a glow, Roy 27/28-nov)
    // Its soft shadow, a little down and right.
    for i in 1..=7 {
        let g = i as f32;
        let k = 0.07 * (1.0 - g / 8.0) * a;
        round_rect(out, x0 - 4.0 - g + 2.0, y0 - g + 5.0, x1 - x0 + 14.0 + 2.0 * g, y1 - y0 + 2.0 * g, PAPER_ROUND + g, [0.0, 0.0, 0.0, k]);
    }
    // The leaves under the page, right edge only: fine edges, each a touch darker.
    for i in (1..=5).rev() {
        let g = i as f32;
        let (lx, ly, lh) = (x1 - 10.0, y0 + 0.9 * g, y1 - y0 - 1.8 * g);
        let w = 10.0 + 1.7 * g;
        rect(out, lx, ly, w, lh, fade(solid(ink.wash, 1.0 - 0.04 * g), a));
        rect(out, lx + w - 0.5, ly, 0.5, lh, fade(ink.dim, 0.35 * a));
    }
    // The page, its two corners at the spine rounded as a bound manual's are.
    const ROUND: f32 = PAPER_ROUND;
    rect(out, x0 + ROUND, y0, x1 - x0 - ROUND, y1 - y0, paper);
    rect(out, x0, y0 + ROUND, ROUND, y1 - y0 - 2.0 * ROUND, paper);
    // The two corners at the spine (Roy 18-nov: they were untidy): one quarter round each,
    // already as dark as the spine there, so corner and spine meet without a seam.
    let corner = with_book(|b| book_tail(b, TAIL_CORNER)).filter(|f| f.1 == PAPER_ROUND as u32);
    match corner {
        Some((tex, w, h)) => {
            let (w, h) = (w as f32, h as f32);
            out.push(Draw::Tint { x: x0, y: y0, w, h, tex, colour: paper });
            if full {
                out.push(Draw::Slice { x: x0, y: y1 - h, w, h, tex, colour: paper, uv: [0.0, 1.0, 1.0, -1.0], flat: false, slant: [0.0, 0.0] });
            }
        }
        None => {
            round_dot(out, x0, y0, 2.0 * ROUND, paper);
            if full {
                round_dot(out, x0, y1 - 2.0 * ROUND, 2.0 * ROUND, paper);
            }
        }
    }
    // A page with no page of the menu behind it shows a stand-in print through the paper.
    if SHOW_THROUGH && !NO_WEAR.with(|c| c.get()) {
        if let Some((tex, w, h)) = with_book(|b| book_tail(b, TAIL_WEAR)).filter(|f| f.1 > 1) {
            let h = (h as f32).min(y1 - y0);
            // a narrower (square) manual shows only the middle of it, on its own paper
            let inset = book_inset();
            let k = inset / w as f32;
            out.push(Draw::Part { x: x0, y: y0, w: w as f32 - 2.0 * inset, h, tex, alpha: a, uv: [k, 0.0, 1.0 - 2.0 * k, h / (PAPER_B - PAPER_T)] });
        }
    }
    spine_shade(out, x0, y0, y1, full, a, corner.is_some());
    // (on the edge, Roy 22-nov)
    if staples_here() {
        staple_pair(out, x0 + 1.0, y0, PAPER_B - PAPER_T, a);
    }
}

/// The fold in the middle of an open spread: both pages bend into it.
fn fold_shade(out: &mut Vec<Draw>, mid: f32, y0: f32, y1: f32, a: f32) {
    let r = 46;
    for x in 0..r {
        let u = x as f32 / r as f32;
        let dark = spine_dark(x);
        let sheen = 0.035 * (-((u - 0.30) / 0.10).powi(2)).exp();
        for px in [mid + x as f32, mid - 1.0 - x as f32] {
            if dark > 0.004 {
                rect(out, px, y0, 1.0, y1 - y0, [0.0, 0.0, 0.0, dark * a]);
            }
            if sheen > 0.004 {
                rect(out, px, y0, 1.0, y1 - y0, [1.0, 1.0, 1.0, sheen * 2.0 * a]);
            }
        }
    }
}

thread_local! {
    /// How many staples the manual has: one in the middle (GB, GBC, GBA, NES) or two (SNES).
    static STAPLES: std::cell::Cell<u8> = const { std::cell::Cell::new(1) };
}

// The open page of a game's manual shows the staples: the SNES manual on its cover, middle
// spread and back, the others on the cover and the middle page (Roy 5-dec).
thread_local! {
    static STAPLES_ON: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}

pub fn set_staples_on(on: bool) {
    STAPLES_ON.with(|s| s.set(on));
}

/// Whether this page draws its staples (menus that are no manual always do).
fn staples_here() -> bool {
    !READER.with(|r| r.get()) || STAPLES_ON.with(|s| s.get())
}

// The open page is the cover: its staples are seen from outside, one straight bar each.
thread_local! {
    static STAPLES_OUTSIDE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub fn set_staples_outside(on: bool) {
    STAPLES_OUTSIDE.with(|s| s.set(on));
}

/// Whether a draw is one of the smooth staples (a picture, not paper): the turning leaf and
/// the wrap turn cut them off the page and lay them on again whole, as they did the old wire.
fn is_staple_draw(d: &Draw) -> bool {
    let (Draw::Tex { tex, w, .. } | Draw::Part { tex, w, .. }) = d else { return false };
    *w <= LEG_W as f32 + 0.5
        && with_book(|b| [TAIL_STAPLE, TAIL_STAPLE_SNES, TAIL_CROWN].iter().any(|k| book_tail(b, *k).is_some_and(|f| f.0 == *tex)))
}

static NOT_A_DRAW: Draw = Draw::Rect { x: 0.0, y: 0.0, w: 0.0, h: 0.0, colour: [0.0; 4] };
/// The draw itself, or nothing where it is a staple: the page's extent and the leaf's gating
/// look at paper only, as they did when the staples were thin rectangles.
fn skip_staple(d: &Draw) -> &Draw {
    if is_staple_draw(d) { &NOT_A_DRAW } else { d }
}

pub fn set_staples(n: u8) {
    STAPLES.with(|s| s.set(n));
}

/// A staple's length: as the holes in a real Game Boy manual's scan (Roy 5-dec), the SNES
/// manual's as they were.
#[allow(non_snake_case)]
fn staple_len() -> f32 {
    if READER.with(|r| r.get()) && FLAT.with(|f| f.get()) { 52.0 } else { 62.0 }
}

/// Where the staples sit, as a fraction of the page height.
fn staple_rows() -> &'static [f32] {
    if STAPLES.with(|s| s.get()) >= 2 {
        &[0.25, 0.75]
    } else {
        &[0.5]
    }
}

/// The manual's staples (sim preview), seen from inside: each a short metal bar lying in
/// the fold, its two legs bent in at the ends, a quarter of the page from the top and bottom.
fn staple_pair(out: &mut Vec<Draw>, x: f32, y0: f32, page_h: f32, a: f32) {
    if STAPLES_OUTSIDE.with(|s| s.get()) {
        staple_crown(out, x - 1.0, y0, page_h, a);
        return;
    }
    #[allow(non_snake_case)]
    let LEN = staple_len();
    for c in staple_rows() {
        let top = (y0 + page_h * c - LEN / 2.0).round();
        let x = x.round() - 1.0;
        // Two metal bridges lying on the paper (a real staple seen from inside), drawn smooth:
        // a round rod arched over its shadow, dark where it goes through the paper.
        let Some((tex, _, _)) = with_book(|b| book_tail(b, if FLAT.with(|f| f.get()) { TAIL_STAPLE_SNES } else { TAIL_STAPLE })).filter(|f| f.1 == LEG_W && f.2 == 2 * LEG_H) else { continue };
        let gap = 9.0;
        let h = ((LEN + 4.0 - gap) / 2.0).floor();
        let y = top - 2.0;
        // (a page's staple lies on the paper, never over its edge: what would stand out left of
        // the paper is cut off, or it showed on the ground and over the turning leaf)
        let (sx, cut) = if FLAT.with(|f| f.get()) { (x - 4.0, 0.0) } else { (x - 3.0, 3.0) };
        let (px, pw, u0, uw) = (sx + cut, LEG_W as f32 - cut, cut / LEG_W as f32, 1.0 - cut / LEG_W as f32);
        out.push(Draw::Part { x: px, y, w: pw, h, tex, alpha: a, uv: [u0, 0.0, uw, 0.5] });
        out.push(Draw::Part { x: px, y: y + LEN + 4.0 - h, w: pw, h, tex, alpha: a, uv: [u0, 0.5, uw, 0.5] });
    }
}

/// A staple seen from outside (the SNES cover and back, Roy 21-nov: not half off the edge): the
/// flat crown lies on the paper a few pixels in from the stapled edge, its shadow beside it.
fn staple_crown(out: &mut Vec<Draw>, x: f32, y0: f32, page_h: f32, a: f32) {
    #[allow(non_snake_case)]
    let LEN = staple_len();
    for c in staple_rows() {
        let top = (y0 + page_h * c - LEN / 2.0).round();
        let x = x.round();
        let Some((tex, _, _)) = with_book(|b| book_tail(b, TAIL_CROWN)).filter(|f| f.1 == LEG_W && f.2 == CROWN_H) else { continue };
        if FLAT.with(|f| f.get()) {
            out.push(Draw::Tex { x: x - 3.5, y: top - 2.0, w: LEG_W as f32, h: LEN + 4.0, tex, alpha: a });
        } else {
            // (not over the paper's edge, as the page staples: left of it there is only ground)
            let cut = 3.0;
            out.push(Draw::Part { x: x - 3.5 + cut, y: top - 2.0, w: LEG_W as f32 - cut, h: LEN + 4.0, tex, alpha: a, uv: [cut / LEG_W as f32, 0.0, 1.0 - cut / LEG_W as f32, 1.0] });
        }
    }
}

/// The page bending away into the spine: the darkening and the sheen along its left edge.
fn spine_shade(out: &mut Vec<Draw>, x0: f32, y0: f32, y1: f32, full: bool, a: f32, has_corner: bool) {
    const ROUND: f32 = PAPER_ROUND;
    // The page bends away into the spine (semi-real, like the carts): flat to ~46 px from
    // the edge, then turning darker, with a soft sheen where it turns and the very edge in its
    // own shade.
    let r = 46;
    for x in 0..r {
        let u = x as f32 / r as f32;
        let dark = spine_dark(x);
        let sheen = 0.035 * (-((u - 0.30) / 0.10).powi(2)).exp();
        // Beside the corners the corner faces carry the shade; without them, round in.
        let c = match (x as f32) < ROUND {
            true if has_corner => ROUND,
            true => {
                let dx = ROUND - x as f32 - 0.5;
                ROUND - (ROUND * ROUND - dx * dx).max(0.0).sqrt()
            }
            false => 0.0,
        };
        let (cy0, ch) = (y0 + c, y1 - y0 - if full { 2.0 * c } else { c });
        if dark > 0.004 {
            rect(out, x0 + x as f32, cy0, 1.0, ch, [0.0, 0.0, 0.0, dark * a]);
        }
        if sheen > 0.004 {
            rect(out, x0 + x as f32, cy0, 1.0, ch, [1.0, 1.0, 1.0, sheen * 2.0 * a]);
        }
    }
}

/// How dark the page is `x` px from its spine edge, where it bends away into the binding.
fn spine_dark(x: usize) -> f32 {
    let u = x as f32 / 46.0;
    0.30 * (1.0 - u).powf(2.2) + 0.06 * (-(x as f32 / 2.0).powi(2)).exp()
}

/// The page's top corner at the spine: a quarter round, smooth, its colour already darkened
/// as the spine there is (tinted with the paper). The bottom corner is the same, flipped.
fn spine_corner_face() -> UndoFace {
    const SS: u32 = 6;
    let n = PAPER_ROUND as u32;
    let r = PAPER_ROUND;
    let mut rgba = Vec::with_capacity((n * n * 4) as usize);
    for py in 0..n {
        for px in 0..n {
            let mut hit = 0;
            for sy in 0..SS {
                for sx in 0..SS {
                    // the circle's centre at (r, r): this quarter is its top left
                    let dx = px as f32 + (sx as f32 + 0.5) / SS as f32 - r;
                    let dy = py as f32 + (sy as f32 + 0.5) / SS as f32 - r;
                    hit += u32::from(dx * dx + dy * dy <= r * r);
                }
            }
            let v = (255.0 * (1.0 - spine_dark(px as usize))).round() as u8;
            rgba.extend_from_slice(&[v, v, v, (hit * 255 / (SS * SS)) as u8]);
        }
    }
    UndoFace { rgba, w: n, h: n }
}

/// Where each face sits in `QuickMenuFaces::book`.
const BOOK_DIGITS: usize = 0; // '0'..'9', then '.'
const BOOK_DOT: usize = 11;
const BOOK_TABS: usize = 27;
fn tab_count() -> usize {
    QuickRow::TAB_GROUPS.iter().map(|g| g.len()).sum()
}
fn book_heads() -> usize {
    BOOK_TABS + tab_count()
}

/// The baseline of a row face (its 18 px words, centred in MENU_H as `quick_text_face` sets
/// them), so smaller words can stand on the same line.
fn row_baseline() -> f32 {
    match text::label_font().and_then(|f| f.horizontal_line_metrics(QUICK_PX)) {
        Some(v) => (MENU_H as f32 - v.new_line_size) / 2.0 + v.ascent,
        None => MENU_H as f32 * 0.7,
    }
}

/// One line of words, white, left aligned, standing on `base` in a face `h` tall; cut with an
/// ellipsis where it would pass the page's width (never set smaller).
pub fn book_line(line: &str, px: f32, tracking: f32, h: u32, base: f32) -> UndoFace {
    book_line_in(text::label_font(), line, px, tracking, h, base)
}

/// A hint under a page's rows, as the old manuals set them (Roy 18-nov: the bold 15 px was
/// too heavy and too small): Open Sans Italic at 16 px.
pub fn book_hint_line(line: &str) -> UndoFace {
    book_line_in(text::manual_font(), &line.to_uppercase(), MANUAL_PX - 2.5, -0.2, BOOK_LINE_H, BOOK_LINE_BASE)
}

fn book_line_in(font: Option<&'static fontdue::Font>, line: &str, px: f32, tracking: f32, h: u32, base: f32) -> UndoFace {
    let Some(font) = font else {
        return UndoFace { rgba: vec![0; 4], w: 1, h: 1 };
    };
    let max = BOOK_R - BOOK_M - 2.0 * BOOK_IN;
    let mut s: String = line.to_owned();
    let mut chars: Vec<char> = line.chars().collect();
    while text::line_width(font, &s, px, tracking) > max && !chars.is_empty() {
        chars.pop();
        s = format!("{}…", chars.iter().collect::<String>().trim_end());
    }
    let w = (text::line_width(font, &s, px, tracking).ceil() as u32 + 4).max(1);
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    let mut pen = 1.0f32;
    for ch in s.chars() {
        let (m, cov) = font.rasterize(ch, px);
        let gx = (pen + m.xmin as f32).round() as i32;
        let gy = (base - (m.height as f32 + m.ymin as f32)).round() as i32;
        for y in 0..m.height {
            for x in 0..m.width {
                let (px_, py_) = (gx + x as i32, gy + y as i32);
                if px_ < 0 || py_ < 0 || px_ >= w as i32 || py_ >= h as i32 {
                    continue;
                }
                let at = ((py_ as u32 * w + px_ as u32) * 4) as usize;
                let a = cov[y * m.width + x].max(rgba[at + 3]);
                rgba[at..at + 4].copy_from_slice(&[255, 255, 255, a]);
            }
        }
        pen += m.advance_width + tracking;
    }
    let manual = [text::manual_font(), text::manual_bold_font()].iter().flatten().any(|f| std::ptr::eq(*f, font));
    if manual {
        print_ink(&mut rgba, w as usize, &s);
    }
    UndoFace { rgba, w, h }
}

fn round_dot_face(d: u32) -> UndoFace {
    const SS: u32 = 4;
    let r = d as f32 / 2.0;
    let mut rgba = Vec::with_capacity((d * d * 4) as usize);
    for py in 0..d {
        for px in 0..d {
            let mut hit = 0;
            for sy in 0..SS {
                for sx in 0..SS {
                    let x = px as f32 + (sx as f32 + 0.5) / SS as f32 - r;
                    let y = py as f32 + (sy as f32 + 0.5) / SS as f32 - r;
                    hit += u32::from(x * x + y * y <= (r - 0.3) * (r - 0.3));
                }
            }
            rgba.extend_from_slice(&[255, 255, 255, (hit * 255 / (SS * SS)) as u8]);
        }
    }
    UndoFace { rgba, w: d, h: d }
}

/// Every face the manual adds, white for tinting, in the order of the BOOK_ constants.
pub fn book_faces() -> Vec<UndoFace> {
    let base = row_baseline();
    let mut out: Vec<UndoFace> = "0123456789."
        .chars()
        .map(|c| book_line_in(text::manual_bold_font(), &c.to_string(), 17.0, 0.0, MENU_H, base))
        .collect();
    out.push(round_dot_face(DOT_D));
    for c in "0123456789A".chars() {
        out.push(book_line_in(text::regular_font(), &c.to_string(), TEXT_PX, 0.0, MENU_H, base));
    }
    for head in ["Contents", "In This Game", "Power"] {
        out.push(book_line_in(text::manual_bold_font(), head, 18.0, -0.4, BOOK_LINE_H, BOOK_LINE_BASE));
    }
    out.push(quick_text_face("In This Game", FACE_INK));
    for group in QuickRow::TAB_GROUPS.iter() {
        for (i, (page, name)) in group.iter().enumerate() {
            let number = chapter(page[0], &[]).map(|c| format!("{c}.{}", i + 1));
            out.push(book_tab_face(number.as_deref(), name));
        }
    }
    for row in QuickRow::ALL {
        out.push(book_line_in(text::manual_bold_font(), row.label(), 18.0, -0.4, BOOK_LINE_H, BOOK_LINE_BASE));
    }
    for (t, px, bold) in MANUAL_CONTENTS {
        out.push(manual_line(t, *px, *bold));
    }
    for (_, name, _) in MANUAL_ROWS {
        out.push(manual_line(name, MANUAL_PX + 2.0, true));
    }
    for (_, _, desc) in MANUAL_ROWS {
        out.push(manual_line(desc, MANUAL_PX, false));
    }
    for n in 1..=9 {
        out.push(manual_line(&format!("({n})"), MANUAL_PX + 2.0, true));
    }
    for t in ["On", "Off", "◀", "▶"] {
        out.push(manual_line(t, MANUAL_PX, true));
    }
    for (head, _) in MANUAL_LIST_HEADS {
        out.push(book_line_in(text::manual_bold_font(), head, 18.0, -0.4, BOOK_LINE_H, BOOK_LINE_BASE));
    }
    out.push(book_hint_line(MANUAL_LIST_HELP));
    out.push(manual_line(MANUAL_CLOCK_BOX, MANUAL_PX, false));
    for n in 1..=4 {
        out.push(manual_line(&format!("({n})"), MANUAL_PX, true));
    }
    for t in MANUAL_MGR_BOX {
        out.push(manual_line(t, MANUAL_PX, false));
    }
    out.push(book_hint_line("Press B to close."));
    out.push(book_hint_line("Press A to view a screenshot. Press Y to delete it."));
    out.push(book_hint_line("Press Up or Down to select, then press A."));
    for t in MANUAL_WIFI_BOX {
        out.push(manual_line(t, MANUAL_PX, false));
    }
    for d in HALFTONES {
        out.push(halftone_face(d));
    }
    for t in MANUAL_NET {
        out.push(manual_line(t, MANUAL_PX, false));
    }
    for t in MANUAL_NET_TEXT {
        out.push(manual_line(t, MANUAL_PX, false));
    }
    out.push(book_hint_line("Press A to forget this network."));
    out.push(book_hint_line("Press Left or Right to select, Up or Down to change. Press A to set."));
    out.push(halftone_sign(crate::icon::icon_plain_face(crate::icon::Icon::Wifi, 120.0), HALFTONES[2]));
    out.push(shelf_figure_face());
    for (t, px) in SHELF_FIG_WORDS {
        out.push(manual_line_tr(t, px, false, 0.0));
    }
    out.push(book_hint_line("Press Left or Right, or L1 or R1, to turn the page."));
    // Last, read from the end (book_tail): a whole line of leader dots, cut to length when
    // drawn, and the paper's round corner, so neither costs a draw per dot or per pixel.
    out.push(staple_leg_face(false));
    out.push(staple_crown_face());
    out.push(staple_leg_face(true));
    out.push(ra_back_face());
    out.push(ra_cover_face());
    out.push(book_line("A", TEXT_PX, 0.0, MENU_H, base));
    out.push(cover_face());
    out.push(leader_line_face());
    out.push(spine_corner_face());
    out.push(wear_face());
    out
}

/// The contents page's lines, as the manual sets them (text, size, bold): the intro, the
/// title, the entries, the tip.
/// Body size of the manual pages (Roy 28-nov: the type was too small).
pub(crate) const MANUAL_PX: f32 = 17.5;
const MANUAL_CONTENTS: &[(&str, f32, bool)] = &[
    ("Thank you for choosing slot. x GRAVY.", 17.0, false),
    ("Please read this booklet carefully to get the most out of your console,", 16.0, false),
    ("and then keep it for future reference.", 16.0, false),
    ("Table of Contents", 17.0, true),
    ("General Settings", MANUAL_PX, false),
    ("Shelf", MANUAL_PX, false),
    ("Clock", MANUAL_PX, false),
    ("Device", MANUAL_PX, false),
    ("Game Settings", MANUAL_PX, false),
    ("Screen Calibration", MANUAL_PX, false),
    ("Wi-Fi & Bluetooth", MANUAL_PX, false),
    ("Wi-Fi", MANUAL_PX, false),
    ("Bluetooth", MANUAL_PX, false),
    ("Gravy Manager", MANUAL_PX, false),
    ("Screenshots", MANUAL_PX, false),
    ("Buttons", MANUAL_PX, false),
    ("About", MANUAL_PX, false),
    ("For a list of all buttons, see page 15.", 16.0, false),
    ("2", MANUAL_PX, false),
    ("3", MANUAL_PX, false),
    ("4", MANUAL_PX, false),
    ("5", MANUAL_PX, false),
    ("6", MANUAL_PX, false),
    ("7", MANUAL_PX, false),
    ("12", MANUAL_PX, false),
    ("13", MANUAL_PX, false),
    ("14", MANUAL_PX, false),
    ("15", MANUAL_PX, false),
    ("18", MANUAL_PX, false),
    ("Everywhere", MANUAL_PX, false),
    ("Cart and Game", MANUAL_PX, false),
    ("While Playing", MANUAL_PX, false),
    ("16", MANUAL_PX, false),
    ("17", MANUAL_PX, false),
];
/// The manual's list pages (Shelf, Clock, Device): each row's name and what it does.
const MANUAL_ROWS: [(QuickRow, &str, &str); 28] = [
    (QuickRow::Wallpaper, "Wallpaper", "The picture behind the shelf."),
    (QuickRow::Theme, "Slot Color", "Dark, light, or each console's own color."),
    (QuickRow::Recents, "Recents", "A shelf with the last 10 games you played."),
    (QuickRow::Deck, "Deck", "Games laid out to play next."),
    (QuickRow::FavoriteMark, "Favorites", "Sets how favorite games are marked."),
    (QuickRow::FavoriteGold, "Gold Slots", "Gives the Favorites shelf gold slots."),
    (QuickRow::ShowTitles, "Game Titles", "Shows the game title below the shelf"),
    (QuickRow::AutoTime, "Auto Time", "Sets the clock automatically over Wi-Fi."),
    (QuickRow::TimeZone, "Time Zone", "Select your city. Summer time is set automatically."),
    (QuickRow::Clock24, "24-Hour Time", "When OFF, the time is shown as 6:00 PM."),
    (QuickRow::DateTime, "Date & Time", "Sets the date and time manually."),
    (QuickRow::Vibration, "Vibration", "The console vibrates when charging, on warnings and on achievements."),
    (QuickRow::AutoSleep, "Light Sleep", "The screen turns off when no button is pressed for this time."),
    (QuickRow::DeepSleep, "Deep Sleep", "After this time the console enters Deep Sleep to save battery."),
    (QuickRow::RememberPosition, "Start Shelf", "The console starts on the shelf of the last game you selected, or on a fixed shelf."),
    (QuickRow::ResumeGame, "Resume Game", "When you turn the power ON, the last game continues."),
    (QuickRow::EjectSave, "Auto Save on Eject", "The game is saved when you eject the cart."),
    (QuickRow::RaToggle, "RetroAchievements", "Turns RetroAchievements ON. Log in with the Gravy Manager first."),
    (QuickRow::ClearCache, "Clear Cache", "Removes saved manuals and covers. Missing labels, cheats and manuals are searched for again."),
    (QuickRow::HomeWifi, "Wi-Fi", "Joins your saved networks."),
    (QuickRow::ConnectedTo, "Connected To", "The network the console is connected to."),
    (QuickRow::OtherNetwork, "Other Networks", "Select a network nearby and enter its password."),
    (QuickRow::SavedNetworks, "My Networks", "Networks the console has joined before."),
    (QuickRow::Wps, "WPS", "Connects when you press the WPS button on your router."),
    (QuickRow::Bluetooth, "Bluetooth", "Turns Bluetooth ON for wireless headphones."),
    (QuickRow::BtMineHeading, "My Devices", "Headphones paired before. Press A to connect."),
    (QuickRow::BtOtherHeading, "Other Devices", "Put your headphones in pairing mode, then press A."),
    (QuickRow::NetForget, "Forget This Network", "Its password is removed from the SD card."),
];
/// The list pages' heads and page numbers, and their help line.
const MANUAL_LIST_HEADS: [(&str, usize); 6] = [("Shelf", 2), ("Clock", 3), ("Device", 4), ("Wi-Fi", 7), ("Bluetooth", 12), ("Connected To", 8)];
const MANUAL_LIST_HELP: &str = "Press Up or Down to select a setting and Left or Right to change it.";
/// Where the list pages' faces start after the contents' (names, texts, numbers, On/Off, arrows, heads, help).
const ML_NAMES: usize = MANUAL_CONTENTS.len();
const ML_DESCS: usize = ML_NAMES + MANUAL_ROWS.len();
const ML_NUMS: usize = ML_DESCS + MANUAL_ROWS.len();
const ML_SWITCH: usize = ML_NUMS + 9;
const ML_ARROWS: usize = ML_SWITCH + 2;
const ML_HEADS: usize = ML_ARROWS + 2;
const ML_HELP: usize = ML_HEADS + MANUAL_LIST_HEADS.len();
const ML_BOX: usize = ML_HELP + 1;
const MANUAL_CLOCK_BOX: &str = "Auto Time needs Wi-Fi. See Wi-Fi on page 7.";
/// Step numbers (1)-(4) in bold 14.5, the Manager's caution and its help line.
const ML_STEPS: usize = ML_BOX + 1;
const ML_MGR_BOX: usize = ML_STEPS + 4;
const ML_MGR_HELP: usize = ML_MGR_BOX + 2;
const ML_SHOT_HELP: usize = ML_MGR_HELP + 1;
const ML_WIFI_HELP: usize = ML_SHOT_HELP + 1;
const ML_WIFI_BOX: usize = ML_WIFI_HELP + 1;
/// Halftone screens (Roy 28-nov: printed, not flat): the greys of the figures and the table
/// are dots of ink, as an offset print sets them.
const ML_HALF: usize = ML_WIFI_BOX + 2;
/// Connected To (page 10): the details' names, its help line; Date & Time's help line (page
/// 4); the Wi-Fi sign printed as a halftone (WPS, page 13).
const ML_NET: usize = ML_HALF + HALFTONES.len();
const MANUAL_NET: [&str; 4] = ["Network", "Signal", "Security", "Address"];
/// Connected To's opening lines and its red box.
const MANUAL_NET_TEXT: [&str; 4] = [
    "The console is connected to the network below.",
    "It joins this network again each time Wi-Fi is ON.",
    "When the signal is Weak, move the console closer to the router.",
    "To join another network, select it under Other Networks (page 9).",
];
const ML_NET_TEXT: usize = ML_NET + MANUAL_NET.len();
const ML_NET_HELP: usize = ML_NET_TEXT + MANUAL_NET_TEXT.len();
const ML_DT_HELP: usize = ML_NET_HELP + 1;
const ML_WIFI_SIGN: usize = ML_DT_HELP + 1;
const SHELF_FIG_WORDS: [(&str, f32); 6] = [("1", 12.0), ("5", 12.0), ("3, 4, 7", 12.0), ("2, 6", 12.0), ("GAME BOY", 5.2), ("16:00", 8.5)];
/// The drawing's size on the page: the shelf screen at 202 / 640, the callouts as printed.
const SHELF_FIG_W: u32 = 202;
const SHELF_FIG_H: u32 = 176;

/// The shelf as the manual draws it: the screen with a cart on its shelf, in ink only,
/// the callout lines to the settings' numbers (the numbers are faces of their own).
fn shelf_figure_face() -> UndoFace {
    let k = SHELF_FIG_W as f32 / 640.0;
    let w = |x: f32| x / k;
    let body = "196,75 425,75 425,82 435,82 435,91 448,91 448,190 438,192 438,363 434,367 206,367 202,363 202,192 192,190 192,79";
    let mut g = String::new();
    for y in [102, 110, 117, 125, 132, 140] {
        g += &format!(r#"<path d="M194 {y}H218M424 {y}H446" stroke-width="{}"/>"#, w(0.9));
    }
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}">
<g transform="scale({k})" fill="none" stroke="#fff" stroke-width="{w15}">
<rect x="0" y="0" width="640" height="480" stroke-width="{w15}"/>
<rect x="0" y="422" width="640" height="58" fill="#fff" fill-opacity="0.12" stroke="none"/>
<rect x="0" y="422" width="204" height="58" fill="#fff" fill-opacity="0.06" stroke-width="{w11}"/>
<rect x="435" y="422" width="205" height="58" fill="#fff" fill-opacity="0.06" stroke-width="{w11}"/>
<rect x="204" y="424" width="231" height="56" fill="#fff" fill-opacity="0.2" stroke="none"/>
<path d="M257 426V480M382 426V480" stroke-opacity="0.5" stroke-width="{w08}"/>
<path d="M434 422a8 8 0 0 1 16 0z" fill="#fff" fill-opacity="0.06" stroke-width="{w09}"/>
<polygon points="{body}" fill="#fff" fill-opacity="0.08" stroke-width="{w15}" stroke-linejoin="round"/>
{g}
<rect x="220" y="96" width="202" height="54" rx="27" stroke-width="{w11}"/>
<rect x="220" y="157" width="199" height="177" stroke-width="{w12}"/>
<circle cx="320" cy="227" r="6" stroke-width="{w08}"/>
<polygon points="300,341 340,341 320,359" stroke-width="{w10}"/>
<rect x="574" y="443" width="38" height="17" rx="8" stroke-width="{w10}"/>
</g>
<g fill="#fff" stroke="#fff" stroke-width="0.9">
<circle cx="{c1x}" cy="{c1y}" r="1.8" stroke="none"/><path d="M{c1x} {c1y}L{t1x} {t1y}"/>
<circle cx="{c5x}" cy="{c5y}" r="1.8" stroke="none"/><path d="M{c5x} {c5y}L{t5x} {t5y}"/>
<circle cx="{c3x}" cy="{c3y}" r="1.8" stroke="none"/><path d="M{c3x} {c3y}L{t3x} {t3y}"/>
<circle cx="{c2x}" cy="{c2y}" r="1.8" stroke="none"/><path d="M{c2x} {c2y}V{t2y}"/>
</g></svg>"##,
        W = SHELF_FIG_W,
        H = SHELF_FIG_H,
        w15 = w(1.5),
        w11 = w(1.1),
        w12 = w(1.2),
        w10 = w(1.0),
        w09 = w(0.9),
        w08 = w(0.8),
        c1x = 100.0 * k, c1y = 200.0 * k, t1x = 50.0 * k, t1y = 110.0 * k,
        c5x = 320.0 * k, c5y = 260.0 * k, t5x = 570.0 * k, t5y = 180.0 * k,
        c3x = 392.0 * k, c3y = 397.0 * k, t3x = 530.0 * k, t3y = 345.0 * k,
        c2x = 320.0 * k, c2y = 452.0 * k, t2y = 452.0 * k + 30.0,
    );
    match crate::art::render_svg(&svg, SHELF_FIG_W, SHELF_FIG_H) {
        Some(rgba) => UndoFace { rgba, w: SHELF_FIG_W, h: SHELF_FIG_H },
        None => UndoFace { rgba: vec![0; 4], w: 1, h: 1 },
    }
}

pub const HALFTONES: [f32; 4] = [0.10, 0.25, 0.45, 0.65];
const HALF_W: u32 = 640;
const HALF_H: u32 = 240;
const HALF_CELL: f32 = 4.0;

/// A screen of round dots at 45 degrees covering `density` of the face, white for tinting.
fn halftone_face(density: f32) -> UndoFace {
    let (w, h) = (HALF_W, HALF_H);
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    let r = HALF_CELL * (density / std::f32::consts::PI).sqrt();
    let (c, s) = (std::f32::consts::FRAC_1_SQRT_2, std::f32::consts::FRAC_1_SQRT_2);
    const SS: u32 = 3;
    for y in 0..h {
        for x in 0..w {
            let mut hit = 0;
            for sy in 0..SS {
                for sx in 0..SS {
                    let px = x as f32 + (sx as f32 + 0.5) / SS as f32;
                    let py = y as f32 + (sy as f32 + 0.5) / SS as f32;
                    let (u, v) = ((px * c + py * s) / HALF_CELL, (-px * s + py * c) / HALF_CELL);
                    let (du, dv) = ((u - u.round()) * HALF_CELL, (v - v.round()) * HALF_CELL);
                    hit += u32::from(du * du + dv * dv <= r * r);
                }
            }
            let at = ((y * w + x) * 4) as usize;
            rgba[at..at + 4].copy_from_slice(&[255, 255, 255, (hit * 255 / (SS * SS)) as u8]);
        }
    }
    UndoFace { rgba, w, h }
}

/// A sign printed as a halftone screen: its ink kept only where the screen's dots fall.
fn halftone_sign(mut f: UndoFace, density: f32) -> UndoFace {
    let r = HALF_CELL * (density / std::f32::consts::PI).sqrt();
    let c = std::f32::consts::FRAC_1_SQRT_2;
    const SS: u32 = 3;
    for y in 0..f.h {
        for x in 0..f.w {
            let mut hit = 0;
            for sy in 0..SS {
                for sx in 0..SS {
                    let px = x as f32 + (sx as f32 + 0.5) / SS as f32;
                    let py = y as f32 + (sy as f32 + 0.5) / SS as f32;
                    let (u, v) = ((px * c + py * c) / HALF_CELL, (-px * c + py * c) / HALF_CELL);
                    let (du, dv) = ((u - u.round()) * HALF_CELL, (v - v.round()) * HALF_CELL);
                    hit += u32::from(du * du + dv * dv <= r * r);
                }
            }
            let at = ((y * f.w + x) * 4 + 3) as usize;
            f.rgba[at] = (f.rgba[at] as u32 * hit / (SS * SS)) as u8;
        }
    }
    f
}

/// The Wi-Fi sign as the manual prints it (WPS, page 13).
pub fn manual_wifi_sign() -> Option<(TexId, u32, u32)> {
    manual_face(ML_WIFI_SIGN)
}

/// A grey area printed as a halftone screen of `ink` (`HALFTONES[k]` of it), dots on whole
/// pixels so they stay crisp.
pub fn halftone(out: &mut Vec<Draw>, x: f32, y: f32, w: f32, h: f32, k: usize, ink: [f32; 4]) {
    let Some((tex, fw, fh)) = manual_face(ML_HALF + k.min(HALFTONES.len() - 1)) else {
        return;
    };
    let (x, y) = (x.round(), y.round());
    let (w, h) = (w.round().min(fw as f32 - 8.0), h.round().min(fh as f32 - 8.0));
    let (u0, v0) = ((x.rem_euclid(8.0)) / fw as f32, (y.rem_euclid(8.0)) / fh as f32);
    out.push(Draw::Slice { x, y, w, h, tex, colour: ink, uv: [u0, v0, w / fw as f32, h / fh as f32], flat: false, slant: [0.0, 0.0] });
}

const MANUAL_WIFI_BOX: [&str; 2] = ["The Gravy Manager and Auto Time only work", "once Wi-Fi is connected."];

pub fn manual_shot_help() -> Option<(TexId, u32, u32)> {
    manual_face(ML_SHOT_HELP)
}
const MANUAL_MGR_BOX: [&str; 2] = ["The Manager only works on your own Wi-Fi. Your phone", "and slot. have to be on the same network."];

fn manual_face(k: usize) -> Option<(TexId, u32, u32)> {
    with_book(|book| book.get(book_heads() + QuickRow::ALL.len() + k).copied())
}

/// A manual line face (`manual_line`) set on its baseline.
pub fn manual_put(out: &mut Vec<Draw>, f: (TexId, u32, u32), x: f32, base: f32, colour: [f32; 4]) {
    let px = f.2 as f32 / 1.5;
    tint(out, f.0, x - 1.0, base - (px * 1.1).round(), f.1, f.2, colour);
}

/// A step's number, "(1)", in the manual's red.
pub fn manual_step(out: &mut Vec<Draw>, n: usize, x: f32, base: f32, a: f32) {
    if let Some(f) = manual_face(ML_STEPS + n.clamp(1, 4) - 1) {
        manual_put(out, f, x, base, fade(MANUAL_RED, a));
    }
}

/// The Manager page's caution: a red box of two lines from `l` to `r`, its top at `y`, and
/// the page's help line in the foot.
pub fn manual_manager_box(out: &mut Vec<Draw>, l: f32, r: f32, y: f32, a: f32, ink: [f32; 4]) {
    let red = fade(MANUAL_RED, a);
    dashed_box_solid(out, l, y, r - l, 44.0, red, 1.2);
    for k in 0..2 {
        if let Some(f) = manual_face(ML_MGR_BOX + k) {
            manual_put(out, f, l + 12.0, y + 19.0 + 18.0 * k as f32, red);
        }
    }
    if let Some((tex, w, h)) = manual_face(ML_MGR_HELP) {
        tint(out, tex, l - 1.0, BOOK_HELP_BASE - BOOK_LINE_BASE, w, h, ink);
    }
}

/// Printed ink is never quite even (Roy 28-nov: a print feel): each pixel of a line's ink a
/// little lighter or not, the same every time for the same words.
pub(crate) fn print_ink(rgba: &mut [u8], w: usize, seed: &str) {
    let mut k: u32 = seed.bytes().fold(2166136261u32, |h, b| (h ^ b as u32).wrapping_mul(16777619));
    let mut rnd = move || {
        k ^= k << 13;
        k ^= k >> 17;
        k ^= k << 5;
        (k >> 8) as f32 / 16777215.0
    };
    let src: Vec<u8> = rgba.chunks_exact(4).map(|p| p[3]).collect();
    let h = if w == 0 { 0 } else { src.len() / w };
    let (ph, pv) = (rnd() * std::f32::consts::TAU, rnd() * std::f32::consts::TAU);
    for (i, px) in rgba.chunks_exact_mut(4).enumerate() {
        let (x, y) = (i % w.max(1), i / w.max(1));
        let a = src[i] as f32 / 255.0;
        // Ink soaks into the paper a little: the edge of a letter spreads one soft pixel out.
        let mut spread = a;
        if a < 1.0 && w > 2 && h > 2 {
            let n = [(x.wrapping_sub(1), y), (x + 1, y), (x, y.wrapping_sub(1)), (x, y + 1)]
                .iter()
                .filter(|(qx, qy)| *qx < w && *qy < h)
                .map(|(qx, qy)| src[qy * w + qx] as f32 / 255.0)
                .fold(0.0f32, f32::max);
            spread = a.max(n * 0.15);
        }
        // Uneven ink: a slow blotch over the line, a grain of the paper's tooth, now and then a
        // speck where the ink did not take.
        let blotch = 0.95 + 0.05 * ((x as f32 * 0.21 + ph).sin() * (y as f32 * 0.35 + pv).cos());
        let g = rnd();
        let tooth = 0.82 + 0.18 * g;
        let speck = if rnd() < 0.02 { 0.6 } else { 1.0 };
        px[3] = (spread * blotch * tooth * speck * 255.0).clamp(0.0, 255.0).round() as u8;
    }
}

/// A page head in the manual's red bold type (white, for tinting).
pub fn manual_head_face(text: &str) -> UndoFace {
    book_line_in(text::manual_bold_font(), text, 18.0, -0.4, BOOK_LINE_H, BOOK_LINE_BASE)
}

/// Where a page's head stands and its rule: the manual's own, for pages drawn their own way.
pub fn manual_header(out: &mut Vec<Draw>, canvas: Canvas, head: Option<(TexId, u32, u32)>, ink: [f32; 4], a: f32) {
    let ox = canvas.centred(OUT_W as f32).round();
    if let Some((tex, w, h)) = head {
        tint(out, tex, ox + MANUAL_LEFT - 1.0, BOOK_HEAD_RULE - 8.0 - BOOK_LINE_BASE, w, h, fade(MANUAL_RED, a));
    }
    rect(out, ox + MANUAL_LEFT, BOOK_HEAD_RULE, MANUAL_RIGHT - MANUAL_LEFT, 4.0, ink);
}

/// One line in the manual's type, tall enough for its size, never cut.
pub fn manual_line(line: &str, px: f32, bold: bool) -> UndoFace {
    manual_line_tr(line, px, bold, if bold { -0.4 } else { -0.2 })
}

/// As `manual_line`, with its own letter spacing (the spaced caps of a subhead).
pub fn manual_line_tr(line: &str, px: f32, bold: bool, tr: f32) -> UndoFace {
    let font = if bold { text::manual_bold_font() } else { text::manual_font() }.unwrap();
    let h = (px * 1.5).ceil() as u32;
    let w = text::line_width(font, line, px, tr).ceil() as u32 + 8;
    let base = (px * 1.1).round();
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    let mut pen = 1.0f32;
    for ch in line.chars() {
        let (m, cov) = font.rasterize(ch, px);
        let gx = (pen + m.xmin as f32).round() as i32;
        let gy = (base - (m.height as f32 + m.ymin as f32)).round() as i32;
        for y in 0..m.height {
            for x in 0..m.width {
                let (qx, qy) = (gx + x as i32, gy + y as i32);
                if qx < 0 || qy < 0 || qx >= w as i32 || qy >= h as i32 {
                    continue;
                }
                let at = ((qy as u32 * w + qx as u32) * 4) as usize;
                let a = cov[y * m.width + x].max(rgba[at + 3]);
                rgba[at..at + 4].copy_from_slice(&[255, 255, 255, a]);
            }
        }
        pen += m.advance_width + tr;
    }
    print_ink(&mut rgba, w as usize, line);
    UndoFace { rgba, w, h }
}

const LEG_W: u32 = 12;
const LEG_H: u32 = 34;
/// The staple's two legs, first of the tail (read from the end, so the others keep their place).
const TAIL_STAPLE: usize = 8;
/// The SNES manual's own pair of legs (straight rod), before the crown.
const TAIL_STAPLE_SNES: usize = 10;

/// One leg of a staple seen from inside, drawn smooth (8x, averaged down): a round metal rod
/// lit from the upper left, bent over flat as an arch bridge, its shadow slipping out from under
/// the arch, and the small dark hole it comes out of at the top. The other leg is this one upside down.
fn staple_leg_face(bow: bool) -> UndoFace {
    const SS: u32 = 8;
    let (cx, rw) = (if bow { 6.0f32 } else { 5.0f32 }, if bow { 4.8f32 } else { 4.0f32 });
    let (y0, y1) = (2.6f32, LEG_H as f32 - 2.5);
    let mut rgba = Vec::with_capacity((LEG_W * LEG_H * 4) as usize);
    let sm = |e0: f32, e1: f32, v: f32| {
        let t = ((v - e0) / (e1 - e0)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    for py in 0..LEG_H {
        for px in 0..LEG_W {
            let (mut sr, mut sg, mut sb, mut sa) = (0.0f32, 0.0, 0.0, 0.0);
            for sy in 0..SS {
                for sx in 0..SS {
                    let x = px as f32 + (sx as f32 + 0.5) / SS as f32;
                    let y = py as f32 + (sy as f32 + 0.5) / SS as f32;
                    let t = ((y - y0) / (y1 - y0)).clamp(0.0, 1.0);
                    let h = (std::f32::consts::PI * t).sin();
                    // the colour so far, over transparent: (r, g, b, a)
                    let mut c = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
                    // shadow: the rod's shape moved right as it lifts, soft at its edge
                    let off = if bow { 0.9 + 0.9 * h } else { 0.9 + 2.6 * h };
                    let sd = ((x - cx - off).abs() - rw * if bow { 0.18 } else { 0.5 }).max(0.0);
                    let sdy = (if y < y0 { y0 - y } else if y > y1 { y - y1 } else { 0.0 }).max(0.0);
                    let d = (sd * sd + sdy * sdy).sqrt();
                    let sa_ = if bow { 0.34 } else { 0.30 } * (1.0 - 0.35 * h) * (1.0 - sm(0.0, 1.8, d));
                    c = (0.0, 0.0, 0.0, sa_);
                    // the hole
                    let hd = ((x - cx).powi(2) + (y - 2.4).powi(2)).sqrt();
                    let ha = 1.0 - sm(1.9, 2.3, hd);
                    if ha > 0.0 {
                        let a = ha + c.3 * (1.0 - ha);
                        c = (0.20 * ha / a, 0.20 * ha / a, 0.23 * ha / a, a);
                    }
                    // the rod
                    let u = (x - if bow { cx - 2.4 * h } else { cx }) / (rw * 0.5);
                    let end = if y > y1 { ((y - y1) / (rw * 0.5)).powi(2) } else { 0.0 };
                    let r2 = u * u + end;
                    if y >= y0 - 0.2 && r2 < 1.0 {
                        let cover = 1.0 - sm(0.82, 1.0, r2);
                        let nz = (1.0 - r2).max(0.0).sqrt();
                        let nx = u;
                        let ny = if y > y1 { (y - y1) / (rw * 0.5) } else { 0.0 };
                        let dot = (-0.55 * nx - 0.35 * ny + 0.76 * nz).max(0.0);
                        let g = 0.80 + 0.20 * h;
                        let l = ((0.42 + 0.58 * dot) * g + 0.45 * dot.powi(18) * h).min(1.0);
                        let (rr, gg, bb) = (0.93 * l, 0.94 * l, 0.95 * l);
                        let a = cover + c.3 * (1.0 - cover);
                        if a > 0.0 {
                            c = ((rr * cover + c.0 * c.3 * (1.0 - cover)) / a, (gg * cover + c.1 * c.3 * (1.0 - cover)) / a, (bb * cover + c.2 * c.3 * (1.0 - cover)) / a, a);
                        }
                    }
                    sr += c.0 * c.3;
                    sg += c.1 * c.3;
                    sb += c.2 * c.3;
                    sa += c.3;
                }
            }
            let n = (SS * SS) as f32;
            let a = sa / n;
            let (r, g, b) = if sa > 0.0 { (sr / sa, sg / sa, sb / sa) } else { (0.0, 0.0, 0.0) };
            rgba.extend_from_slice(&[(r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8, (a * 255.0) as u8]);
        }
    }
    // below it, the same turned upside down, for the staple's other leg
    let top = rgba.clone();
    for row in (0..LEG_H as usize).rev() {
        rgba.extend_from_slice(&top[row * LEG_W as usize * 4..(row + 1) * LEG_W as usize * 4]);
    }
    UndoFace { rgba, w: LEG_W, h: 2 * LEG_H }
}

/// A staple seen from outside, drawn smooth (8x, averaged down): one straight round rod lit from
/// the upper left, its soft shadow beside it, dark where the legs bend away at its two ends.
const CROWN_H: u32 = 66;
const TAIL_CROWN: usize = 9;
fn staple_crown_face() -> UndoFace {
    const SS: u32 = 8;
    let (cx, rw) = (5.0f32, 3.6f32);
    let (y0, y1) = (2.5f32, CROWN_H as f32 - 2.5);
    let sm = |e0: f32, e1: f32, v: f32| {
        let t = ((v - e0) / (e1 - e0)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let mut rgba = Vec::with_capacity((LEG_W * CROWN_H * 4) as usize);
    for py in 0..CROWN_H {
        for px in 0..LEG_W {
            let (mut sr, mut sg, mut sb, mut sa) = (0.0f32, 0.0, 0.0, 0.0);
            for sy in 0..SS {
                for sx in 0..SS {
                    let x = px as f32 + (sx as f32 + 0.5) / SS as f32;
                    let y = py as f32 + (sy as f32 + 0.5) / SS as f32;
                    // shadow: the rod's shape moved right, soft at its edge
                    let sd = ((x - cx - 1.3).abs() - rw * 0.5).max(0.0);
                    let sdy = (if y < y0 { y0 - y } else if y > y1 { y - y1 } else { 0.0 }).max(0.0);
                    let d = (sd * sd + sdy * sdy).sqrt();
                    let shadow = 0.26 * (1.0 - sm(0.0, 1.8, d));
                    let mut c = (0.0f32, 0.0f32, 0.0f32, shadow);
                    // the rod, rounded at both ends
                    let u = (x - cx) / (rw * 0.5);
                    let end = if y < y0 { (y0 - y) / (rw * 0.5) } else if y > y1 { (y - y1) / (rw * 0.5) } else { 0.0 };
                    let r2 = u * u + end * end;
                    if r2 < 1.0 {
                        let cover = 1.0 - sm(0.82, 1.0, r2);
                        let nz = (1.0 - r2).max(0.0).sqrt();
                        let ny = if y < y0 { -end } else { end };
                        let dot = (-0.55 * u - 0.35 * ny + 0.76 * nz).max(0.0);
                        // darker where the legs bend away at the ends
                        let bend = 1.0 - 0.55 * (sm(5.5, 1.5, y.min(CROWN_H as f32 - y)));
                        let l = ((0.42 + 0.58 * dot) * 0.95 * bend + 0.45 * dot.powi(18)).min(1.0);
                        let (rr, gg, bb) = (0.93 * l, 0.94 * l, 0.95 * l);
                        let a = cover + c.3 * (1.0 - cover);
                        if a > 0.0 {
                            c = ((rr * cover + c.0 * c.3 * (1.0 - cover)) / a, (gg * cover + c.1 * c.3 * (1.0 - cover)) / a, (bb * cover + c.2 * c.3 * (1.0 - cover)) / a, a);
                        }
                    }
                    sr += c.0 * c.3;
                    sg += c.1 * c.3;
                    sb += c.2 * c.3;
                    sa += c.3;
                }
            }
            let n = (SS * SS) as f32;
            let a = sa / n;
            let (r, g, b) = if sa > 0.0 { (sr / sa, sg / sa, sb / sa) } else { (0.0, 0.0, 0.0) };
            rgba.extend_from_slice(&[(r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8, (a * 255.0) as u8]);
        }
    }
    UndoFace { rgba, w: LEG_W, h: CROWN_H }
}

const TAIL_COVER: usize = 4;
/// The letter A of the appendix's numbers.
const TAIL_A: usize = 5;
/// The RetroAchievements manual's cover, one before the A.
const TAIL_RA_COVER: usize = 6;
/// ... and its back, one before that.
const TAIL_RA_BACK: usize = 7;

/// The cover (Roy 18-nov): black print that is not quite black on paper that has been
/// opened often, the logo running up the paper band at the spine. Made by
/// tools/manual_cover.py at the paper's size.
const COVER_PNG: &[u8] = include_bytes!("../../../assets/manual_cover.png");

/// The RetroAchievements manual's cover: the same cover with its title in italic caps in the
/// middle (tools/manual_cover.py assets/ra_cover.png "RETROACHIEVEMENTS|COLLECTION MANUAL").
const RA_COVER_PNG: &[u8] = include_bytes!("../../../assets/ra_cover.png");

const RA_BACK_PNG: &[u8] = include_bytes!("../../../assets/ra_back.png");

fn ra_back_face() -> UndoFace {
    match crate::art::decode_png_bytes(RA_BACK_PNG) {
        Some((rgba, w, h)) => UndoFace { rgba, w, h },
        None => UndoFace { rgba: vec![0; 4], w: 1, h: 1 },
    }
}

fn ra_cover_face() -> UndoFace {
    match crate::art::decode_png_bytes(RA_COVER_PNG) {
        Some((rgba, w, h)) => UndoFace { rgba, w, h },
        None => UndoFace { rgba: vec![0; 4], w: 1, h: 1 },
    }
}

fn cover_face() -> UndoFace {
    match crate::art::decode_png_bytes(COVER_PNG) {
        Some((rgba, w, h)) => UndoFace { rgba, w, h },
        None => UndoFace { rgba: vec![0; 4], w: 1, h: 1 },
    }
}

const LEADER_FACE_W: u32 = 600;
const TAIL_LEADERS: usize = 3;
const TAIL_CORNER: usize = 2;
const TAIL_WEAR: usize = 1;

/// A face counted from the end of the manual's faces.
fn book_tail(book: &[(TexId, u32, u32)], k: usize) -> Option<(TexId, u32, u32)> {
    book.len().checked_sub(k).and_then(|i| book.get(i)).copied()
}

/// Leader dots one LEADER_STEP apart, the first at the face's left edge.
fn leader_line_face() -> UndoFace {
    let dot = round_dot_face(DOT_D);
    let (w, h) = (LEADER_FACE_W, DOT_D);
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    let mut x0 = 0u32;
    while x0 + DOT_D <= w {
        for py in 0..h {
            for px in 0..DOT_D {
                let s = ((py * DOT_D + px) * 4) as usize;
                let d = ((py * w + x0 + px) * 4) as usize;
                rgba[d..d + 4].copy_from_slice(&dot.rgba[s..s + 4]);
            }
        }
        x0 += LEADER_STEP as u32;
    }
    UndoFace { rgba, w, h }
}

/// The game manual's chapter of a row: the row of the first page it hangs under. None on the
/// first page itself, which is the game manual's contents.
fn game_chapter(row: QuickRow) -> Option<usize> {
    if row.page() == QuickRow::PLAY {
        return None;
    }
    let mut r = row;
    for _ in 0..8 {
        if r.page() == QuickRow::PLAY {
            return game_chapter_of(r);
        }
        r = r.parent_in_game()?;
    }
    None
}

thread_local! {
    static MANUAL: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many spreads the open game's manual runs to (0: it has none, or none is kept): the
/// manual's Instructions chapter numbers its pages from this.
pub fn set_manual_spreads(n: usize) {
    MANUAL.with(|m| m.set(n));
}

pub fn manual_spreads() -> usize {
    MANUAL.with(|m| m.get())
}

/// How many chapters the game manual has.
fn game_chapters() -> usize {
    GAME_CHAPTERS + usize::from(manual_spreads() > 0)
}

/// The chapter a first-page row opens.
fn game_chapter_of(row: QuickRow) -> Option<usize> {
    let more = usize::from(manual_spreads() > 0);
    match row {
        QuickRow::States => Some(1),
        QuickRow::Instructions if more == 1 => Some(2),
        QuickRow::Cheats => Some(2 + more),
        QuickRow::Settings => Some(3 + more),
        QuickRow::Achievements => Some(APPENDIX),
        _ => None,
    }
}

/// The chapter a page belongs to: the contents row it hangs under, counted from 1; in game
/// the game manual's own. None on the contents and the power menu.
fn chapter(row: QuickRow, hidden: &[QuickRow]) -> Option<usize> {
    let page = row.page();
    if page == QuickRow::POWER || page == QuickRow::MAIN {
        return None;
    }
    if in_game(hidden) || page == QuickRow::PLAY {
        return game_chapter(row);
    }
    let mut r = row;
    for _ in 0..8 {
        if r.page() == QuickRow::MAIN {
            return QuickRow::MAIN.iter().position(|m| *m == r).map(|p| p + 1);
        }
        r = r.parent()?;
    }
    None
}

// ---------------------------------------------------------------------------------------------
// Section numbers (Roy 16-nov): every row carries its whole path, as a manual numbers its
// sections: chapter 2, its rows 2.1, 2.2; the page Game Boy (2.1) opens has 2.1.1, 2.1.2, and
// its title says 2.1. A chapter's tabs are pages of the same chapter: their rows count on
// from the tab before, so no two rows share a number.

thread_local! {
    static CALIB_TAB: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static CONTENTS_SUB: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Which page of General (Shelf, Clock, Device) or Wi-Fi & Bluetooth the contents' focus is on.
pub fn set_contents_sub(n: usize) {
    CONTENTS_SUB.with(|c| c.set(n));
}

/// True while the Calibration page is open as a tab (not as the contents' entry).
pub fn set_calib_tab(on: bool) {
    CALIB_TAB.with(|c| c.set(on));
}

thread_local! {
    static HIDDEN: std::cell::RefCell<Vec<QuickRow>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn numbered(page: &[QuickRow], hidden: &[QuickRow]) -> Vec<QuickRow> {
    page.iter()
        .copied()
        .filter(|r| (!hidden.contains(r) || *r == QuickRow::Achievements) && !r.heading())
        .collect()
}

/// A row's section number without its last dot: "3", "2.1", "2.1.4". None on the power menu.
pub fn row_path(row: QuickRow, hidden: &[QuickRow]) -> Option<String> {
    let page = row.page();
    if page == QuickRow::POWER {
        return None;
    }
    if page == QuickRow::MAIN {
        return QuickRow::MAIN.iter().position(|m| *m == row).map(|p| (p + 1).to_string());
    }
    if page == QuickRow::PLAY {
        return game_chapter_of(row).map(|c| if c == APPENDIX { "A".to_string() } else { c.to_string() });
    }
    let mine = numbered(page, hidden);
    let at = mine.iter().position(|r| *r == row)?;
    let (prefix, before): (String, usize) = match row.tabs(hidden) {
        Some((_, t)) => (format!("{}.{}", chapter_text(chapter(row, hidden)?), t + 1), 0),
        None => {
            let parent = if in_game(hidden) { row.parent_in_game() } else { row.parent() };
            match parent {
                Some(p) => (row_path(p, hidden)?, 0),
                None => (chapter_text(chapter(row, hidden)?), 0),
            }
        }
    };
    Some(format!("{prefix}.{}", before + at + 1))
}

fn chapter_text(c: usize) -> String {
    if c == APPENDIX {
        "A".to_string()
    } else {
        c.to_string()
    }
}

// ---------------------------------------------------------------------------------------------
// Page numbers (Roy 16-nov): the foot counts the manual's pages as printed, in the order of
// the section numbers: the contents is page 1, every tab and every page a row opens is a page
// of its own, a page that runs over more screens (Buttons) one page per screen. Pop-ups (the
// keyboard, a question) carry none.

/// Every page of the manual in order, by its section number ("0" is the contents); a page
/// over more screens is listed once per screen.
fn manual_menu_pages(hidden: &[QuickRow]) -> Vec<String> {
    fn opens_page(row: QuickRow) -> bool {
        (row.child().is_some() || row.opens())
            && !matches!(row, QuickRow::Resume | QuickRow::ExitGame | QuickRow::Sleep | QuickRow::Restart | QuickRow::PowerOff)
    }
    fn walk(row: QuickRow, path: String, hidden: &[QuickRow], out: &mut Vec<String>) {
        // Game Settings is one page now: its explain page, then the console's own menu (Roy 28-nov).
        if row == QuickRow::Screen {
            out.push(path);
            return;
        }
        if let Some(first) = row.child() {
            if let Some((g, _)) = first.tabs(hidden) {
                for (t, (page, _)) in QuickRow::TAB_GROUPS[g].iter().enumerate() {
                    out.push(format!("{path}.{}", t + 1));
                    for r in numbered(page, hidden) {
                        if opens_page(r) {
                            if let Some(p) = row_path(r, hidden) {
                                walk(r, p, hidden, out);
                            }
                        }
                    }
                }
                return;
            }
            out.push(path);
            for r in numbered(first.page(), hidden) {
                if opens_page(r) {
                    if let Some(p) = row_path(r, hidden) {
                        walk(r, p, hidden, out);
                    }
                }
            }
            return;
        }
        let screens = match row {
            QuickRow::Buttons => crate::buttons_help::BUTTON_PAGES.len(),
            QuickRow::Instructions => manual_spreads().max(1),
            _ => 1,
        };
        for _ in 0..screens {
            out.push(path.clone());
        }
    }
    let mut out = vec!["0".to_string()];
    // In game the manual is the game's own: its first page, then its chapters in order; the
    // appendix (Achievements) counts apart, A1, A2 ... (see `book_page_of`).
    if in_game(hidden) {
        for r in numbered(&QuickRow::PLAY, hidden) {
            if r != QuickRow::Achievements && opens_page(r) {
                if let Some(p) = row_path(r, hidden) {
                    walk(r, p, hidden, &mut out);
                }
            }
        }
        return out;
    }
    for (i, row) in QuickRow::MAIN.iter().enumerate() {
        walk(*row, (i + 1).to_string(), hidden, &mut out);
    }
    out
}

/// The page number of the page numbered `path`, its `sheet`th screen. A page not in the list
/// (one opened from a row that comes and goes) takes the page it was opened from.
pub fn book_page_of(path: &str, sheet: usize) -> Option<usize> {
    if path == "A" || path.starts_with("A.") {
        return Some(APPENDIX_PAGES + 1 + sheet);
    }
    HIDDEN.with(|h| {
        let pages = manual_menu_pages(&h.borrow());
        let mut p = path.to_string();
        loop {
            if let Some(i) = pages.iter().position(|x| *x == p) {
                return Some(i + 1 + sheet);
            }
            p = p.rsplit_once('.')?.0.to_string();
        }
    })
}

/// A page number as printed: the achievements manual's (the appendix) are plain 1, 2, 3
/// (Roy 22-nov).
fn page_text(n: usize) -> String {
    if n > APPENDIX_PAGES {
        (n - APPENDIX_PAGES).to_string()
    } else {
        n.to_string()
    }
}

/// A row's number for pages drawn elsewhere, with the hidden rows of the menu drawn last.
pub fn book_row_number(row: QuickRow) -> Option<String> {
    HIDDEN.with(|h| row_path(row, &h.borrow()))
}

/// In game, the shelf's Game Settings row is hidden.
fn in_game(hidden: &[QuickRow]) -> bool {
    hidden.contains(&QuickRow::Screen)
}

/// The in-game first page: half a manual over the game.
fn half(row: QuickRow) -> bool {
    row.page() == QuickRow::PLAY || row.page() == QuickRow::PLAY_SCREEN
}

/// The in-game Screen page: the manual drops low so the game shows above it, undimmed, while
/// its look is changed (Roy 2026-11-16).
fn reveal(row: QuickRow) -> bool {
    row.page() == QuickRow::PLAY_SCREEN
}

fn book_pitch(row: QuickRow) -> f32 {
    if half(row) {
        HALF_PITCH
    } else {
        BOOK_PITCH
    }
}

/// The half manual's rows (the achievements box apart), and its parts from the bottom up:
/// rows' top, box top, header rule, paper top.
fn half_layout(hidden: &[QuickRow]) -> (Vec<QuickRow>, f32, f32, f32, f32) {
    half_page(QuickRow::Achievements, hidden)
}

fn half_page(row: QuickRow, hidden: &[QuickRow]) -> (Vec<QuickRow>, f32, f32, f32, f32) {
    let page = if reveal(row) { &QuickRow::PLAY_SCREEN[..] } else { &QuickRow::PLAY[..] };
    let rows: Vec<QuickRow> = page
        .iter()
        .copied()
        .filter(|r| *r != QuickRow::Achievements && !hidden.contains(r))
        .collect();
    // The top of the full-screen manual, only partly in view (Roy 16-nov): header rule,
    // first row and thumb tabs sit as far under the paper's edge as on a full page, with the
    // full page's row pitch. The paper rises as far as its rows need, and a little more so the
    // screen's bottom edge falls exactly under a thumb tab, never through one.
    let boxed = if reveal(row) { 0.0 } else { BOX_H + 8.0 };
    // In game the manual is the very same manual as on the shelf, the whole page (Roy
    // 16-nov); only the Screen page lets it drop to show the game.
    if !reveal(row) {
        let box_top = BOOK_ROWS_TOP;
        return (rows, box_top + boxed, box_top, BOOK_HEAD_RULE, 0.0);
    }
    // Roy 18-nov: lower, as low as the rows and the hint under them allow.
    let need = BOOK_ROWS_TOP + boxed + HALF_PITCH * rows.len() as f32 + HALF_HINT_GAP + BOOK_LINE_H as f32 + 4.0;
    let room = OUT_H as f32 - need;
    let pitch = THUMB_H + THUMB_GAP;
    let flush = OUT_H as f32 - THUMB_TOP - THUMB_H;
    let paper = flush - pitch * ((flush - room) / pitch).ceil().max(0.0);
    let box_top = paper + BOOK_ROWS_TOP;
    (rows, box_top + boxed, box_top, paper + BOOK_HEAD_RULE, paper)
}

/// The in-game achievements box: x, y, width, height on the canvas. The app sets its counts
/// in it, at the bottom, `BOOK_IN` in.
pub fn book_box(hidden: &[QuickRow], canvas: Canvas) -> (f32, f32, f32, f32) {
    let (_, _, box_top, _, _) = half_layout(hidden);
    let ox = canvas.centred(OUT_W as f32).round();
    (ox + BOOK_M, box_top, BOOK_R - BOOK_M, BOX_H)
}
pub const BOOK_BOX_IN: f32 = BOOK_IN;

thread_local! {
    /// The levels of the slider rows: Brightness and Temperature, each (step, last step).
    static SLIDERS: std::cell::Cell<[(u8, u8); 3]> = const { std::cell::Cell::new([(0, 1); 3]) };
}

pub fn set_sliders(brightness: (u8, u8), temperature: (u8, u8), night: (u8, u8)) {
    SLIDERS.with(|c| c.set([brightness, temperature, night]));
}

/// A bar for a row set in steps: a thin track, filled up to the step, a square knob on it.
/// Ends at `right`; gives back the bar's left edge.
thread_local! {
    /// Each slider's knob: where it was, where it goes, when it left, and when it was last drawn.
    static KNOBS: std::cell::RefCell<[(f32, f32, u64, u64); 3]> = const { std::cell::RefCell::new([(0.0, 0.0, 0, 0); 3]) };
}
const KNOB_MS: f32 = 180.0;

thread_local! {
    /// Each on/off switch's state as last drawn, when it flipped, and when it was last seen.
    static FLIPS: std::cell::RefCell<std::collections::HashMap<usize, (bool, u64, u64)>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
}
const FLIP_MS: f32 = 200.0;

/// How far a switch has flipped (0 to 1), its pop (scale) and a lean of a few pixels toward
/// the side it goes to. A switch not drawn a moment ago just shows how it is.
fn switch_flip(key: usize, on: bool, now: u64) -> (f32, f32, f32) {
    if GHOST.with(|g| g.get()) {
        return (1.0, 1.0, 0.0);
    }
    let at = FLIPS.with(|f| {
        let mut f = f.borrow_mut();
        let e = f.entry(key).or_insert((on, 0, now));
        let fresh = now.saturating_sub(e.2) > 300;
        if e.0 != on && !fresh {
            e.1 = now;
        }
        e.0 = on;
        e.2 = now;
        e.1
    });
    let t = now.saturating_sub(at) as f32 / FLIP_MS;
    if at == 0 || t >= 1.0 {
        return (1.0, 1.0, 0.0);
    }
    let bump = (std::f32::consts::PI * t).sin() * (1.0 - t);
    let lean = (if on { 1.0 } else { -1.0 }) * 3.0 * bump;
    (spring(t).clamp(0.0, 1.0), 1.0 + 0.2 * bump, lean)
}

thread_local! {
    static CLEAR_GROUND: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
/// The menu page lies on the shelf's wallpaper with a dark see-through layer, not its own ground.
pub fn set_clear_ground(on: bool) {
    CLEAR_GROUND.with(|c| c.set(on));
}

thread_local! {
    /// Each row's chosen value as last drawn, when it changed, and when it was last seen.
    static VALUES: std::cell::RefCell<std::collections::HashMap<usize, (TexId, u64, u64)>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
}
const HOP_MS: f32 = 170.0;

thread_local! {
    /// The open tab's box: where it was (x, width), where it goes, when it left, last drawn.
    static TABBOX: std::cell::Cell<(f32, f32, f32, f32, u64, u64)> = const { std::cell::Cell::new((0.0, 0.0, 0.0, 0.0, 0, 0)) };
}
const TABBOX_MS: f32 = 160.0;

/// The black box under the open tab slides to the next tab with a small spring.
fn tab_glide(x: f32, w: f32, now: u64) -> (f32, f32) {
    let (fx, fw, tx, tw, at, seen) = TABBOX.with(|c| c.get());
    let fresh = GHOST.with(|g| g.get()) || now.saturating_sub(seen) > 300;
    if fresh {
        TABBOX.with(|c| c.set((x, w, x, w, now, now)));
        return (x, w);
    }
    let k = |t: f32| if t >= 1.0 { 1.0 } else { spring(t) };
    let t = now.saturating_sub(at) as f32 / TABBOX_MS;
    let (cx, cw) = (fx + (tx - fx) * k(t), fw + (tw - fw) * k(t));
    let moved = (x - tx).abs() > 0.5 || (w - tw).abs() > 0.5;
    let (fx, fw, at) = if moved { (cx, cw, now) } else { (fx, fw, at) };
    let (tx, tw) = if at == now { (x, w) } else { (tx, tw) };
    TABBOX.with(|c| c.set((fx, fw, tx, tw, at, now)));
    let t = now.saturating_sub(at) as f32 / TABBOX_MS;
    ((fx + (tx - fx) * k(t)).round(), (fw + (tw - fw) * k(t)).round())
}

thread_local! {
    /// The page last drawn, when it came, and when it was last drawn.
    static PAGE: std::cell::Cell<[(usize, u64, u64); 2]> = const { std::cell::Cell::new([(0, 0, 0); 2]) };
}
const PAGE_MS: f32 = 150.0;

/// A page that comes after another (a tab, an opened row): the whole page fades in as one.
/// A menu that has just come up from the shelf is left alone.
pub fn page_in(key: usize, now: u64, slot: usize) -> f32 {
    if GHOST.with(|g| g.get()) {
        return 1.0;
    }
    let (k, at, seen) = PAGE.with(|c| c.get())[slot];
    let fresh = now.saturating_sub(seen) > 300;
    let at = if fresh { 0 } else if k != key { now } else { at };
    PAGE.with(|c| {
        let mut v = c.get();
        v[slot] = (key, at, now);
        c.set(v);
    });
    if at == 0 {
        return 1.0;
    }
    let t = (now.saturating_sub(at) as f32 / PAGE_MS).clamp(0.0, 1.0);
    0.25 + 0.75 * t * t * (3.0 - 2.0 * t)
}

/// A changed value hops up a few pixels and settles with a spring; a value not drawn a moment
/// ago (a page just opened) stands still.
fn value_hop(key: usize, tex: TexId, now: u64) -> f32 {
    if GHOST.with(|g| g.get()) {
        return 0.0;
    }
    let at = VALUES.with(|v| {
        let mut v = v.borrow_mut();
        let e = v.entry(key).or_insert((tex, 0, now));
        let fresh = now.saturating_sub(e.2) > 300;
        if e.0 != tex && !fresh {
            e.1 = now;
        }
        e.0 = tex;
        e.2 = now;
        e.1
    });
    let t = now.saturating_sub(at) as f32 / HOP_MS;
    if at == 0 || t >= 1.0 { 0.0 } else { -(5.0 * (std::f32::consts::PI * t).sin() * (1.0 - t)).round() }
}

fn draw_slider(out: &mut Vec<Draw>, right: f32, mid: f32, row: QuickRow, colour: [f32; 4], now: u64) -> f32 {
    let idx = match row {
        QuickRow::Brightness => 0,
        QuickRow::Temperature => 1,
        _ => 2,
    };
    let (step, last) = SLIDERS.with(|c| c.get())[idx];
    // The knob glides to its new step with a small spring and pops a little while it moves;
    // a slider not drawn a moment ago just shows where it stands.
    let goal = f32::from(step.min(last));
    let ghost = GHOST.with(|g| g.get());
    let (pos, pop) = KNOBS.with(|k| {
        let mut k = k.borrow_mut();
        let e = &mut k[idx];
        let fresh = ghost || now.saturating_sub(e.3) > 300;
        let t = now.saturating_sub(e.2) as f32 / KNOB_MS;
        let cur = if t >= 1.0 { e.1 } else { e.0 + (e.1 - e.0) * spring(t) };
        if fresh {
            *e = (goal, goal, now, now);
            return (goal, 0.0);
        }
        if (goal - e.1).abs() > 0.01 {
            *e = (cur, goal, now, now);
        }
        e.3 = now;
        let t = (now.saturating_sub(e.2) as f32 / KNOB_MS).clamp(0.0, 1.0);
        let cur = if t >= 1.0 { e.1 } else { e.0 + (e.1 - e.0) * spring(t) };
        (cur, if t < 1.0 { (std::f32::consts::PI * t).sin() * (1.0 - t) } else { 0.0 })
    });
    let (w, h, knob) = (180.0f32, 6.0f32, 20.0f32);
    let x = right - w;
    let at = x + (w - knob) * pos / f32::from(last.max(1)) + knob / 2.0;
    let mut faint = colour;
    faint[3] *= 0.3;
    let top = (mid - h / 2.0).round();
    // The track and its filled part: a bar with round ends.
    // The bar stops where the knob starts, so nothing shows through the knob's own light.
    // Each end is a cap, a column per pixel as tall as the circle is there; no layers overlap.
    let mut seg = |from: f32, to: f32, left: bool, right: bool, c: [f32; 4]| {
        if to <= from {
            return;
        }
        let r = h / 2.0;
        let cap = r.ceil();
        let (lo, hi) = (from + if left { cap } else { 0.0 }, to - if right { cap } else { 0.0 });
        for i in 0..cap as i32 {
            let dx = r - (i as f32 + 0.5);
            let tall = 2.0 * (r * r - dx * dx).max(0.0).sqrt();
            if left {
                rect(out, from + i as f32, mid - tall / 2.0, 1.0, tall, c);
            }
            if right {
                rect(out, to - 1.0 - i as f32, mid - tall / 2.0, 1.0, tall, c);
            }
        }
        if hi > lo {
            rect(out, lo, top, hi - lo, h, c);
        }
    };
    let (centre, edge) = (at, (knob / 2.0) * 0.95);
    seg(x, centre - edge, true, false, colour);
    seg(centre + edge, x + w, false, true, faint);
    let kd = (knob * (1.0 + 0.2 * pop)).round();
    round_dot(out, (at - kd / 2.0).round(), (mid - kd / 2.0).round(), kd, colour);
    x
}

fn rect(out: &mut Vec<Draw>, x: f32, y: f32, w: f32, h: f32, colour: [f32; 4]) {
    out.push(Draw::Rect { x, y, w, h, colour });
}

/// A dashed line along one side: dashes 6, gaps 4, stretched a little so a dash closes each end.
fn dashes(out: &mut Vec<Draw>, x: f32, y: f32, len: f32, across: bool, t: f32, colour: [f32; 4]) {
    let (dash, gap) = (6.0f32, 4.0f32);
    let n = ((len + gap) / (dash + gap)).round().max(1.0);
    let step = if n > 1.0 { (len - dash) / (n - 1.0) } else { 0.0 };
    for i in 0..n as usize {
        let at = (i as f32 * step).round();
        match across {
            true => rect(out, x + at, y, dash, t, colour),
            false => rect(out, x, y + at, t, dash, colour),
        }
    }
}

/// A dashed box, for pages drawn elsewhere (the Manager's PIN cheque).
pub fn dashed_rect(out: &mut Vec<Draw>, x: f32, y: f32, w: f32, h: f32, colour: [f32; 4]) {
    dashed_box(out, x, y, w, h, colour);
}

/// A plain box of `t` px lines.
pub(crate) fn dashed_box_solid(out: &mut Vec<Draw>, x: f32, y: f32, w: f32, h: f32, colour: [f32; 4], t: f32) {
    rect(out, x, y, w, t, colour);
    rect(out, x, y + h - t, w, t, colour);
    rect(out, x, y, t, h, colour);
    rect(out, x + w - t, y, t, h, colour);
}

fn dashed_box(out: &mut Vec<Draw>, x: f32, y: f32, w: f32, h: f32, colour: [f32; 4]) {
    let t = 2.0;
    dashes(out, x, y, w, true, t, colour);
    dashes(out, x, y + h - t, w, true, t, colour);
    dashes(out, x, y, h, false, t, colour);
    dashes(out, x + w - t, y, h, false, t, colour);
}

fn fade(c: [f32; 4], a: f32) -> [f32; 4] {
    [c[0], c[1], c[2], c[3] * a]
}

/// Digits in the 13 px face, set from `x`, with the row's baseline; returns the width.
fn draw_number(out: &mut Vec<Draw>, book: &[(TexId, u32, u32)], s: &str, x: f32, y: f32, colour: [f32; 4]) -> f32 {
    let mut pen = x;
    for ch in s.chars() {
        if ch == 'A' {
            if let Some((tex, w, h)) = book_tail(book, TAIL_A) {
                tint(out, tex, pen - 1.0, y, w, h, colour);
                pen += w as f32 - 4.0;
            }
            continue;
        }
        let k = match ch {
            '0'..='9' => ch as usize - '0' as usize,
            '.' => 10,
            _ => continue,
        };
        if let Some(&(tex, w, h)) = book.get(BOOK_DIGITS + k) {
            tint(out, tex, pen - 1.0, y, w, h, colour);
            pen += w as f32 - 4.0;
        }
    }
    pen - x
}

fn number_width(book: &[(TexId, u32, u32)], s: &str) -> f32 {
    s.chars()
        .filter_map(|ch| match ch {
            '0'..='9' => book.get(ch as usize - '0' as usize),
            '.' => book.get(10),
            'A' => book_tail(book, TAIL_A).as_ref().and_then(|_| book.get(book.len().wrapping_sub(TAIL_A))),
            _ => None,
        })
        .map(|&(_, w, _)| w as f32 - 4.0)
        .sum()
}

fn leaders(out: &mut Vec<Draw>, book: &[(TexId, u32, u32)], x0: f32, x1: f32, base: f32, colour: [f32; 4]) {
    let Some(&(tex, w, h)) = book.get(BOOK_DOT) else {
        return;
    };
    let first = (x0 / LEADER_STEP).ceil() * LEADER_STEP;
    // One draw for the whole line when the line face is there.
    if let Some((line, lw, lh)) = book_tail(book, TAIL_LEADERS).filter(|f| f.1 == LEADER_FACE_W) {
        let n = ((x1 - first - w as f32) / LEADER_STEP).floor() + 1.0;
        if n >= 1.0 {
            let span = (n - 1.0) * LEADER_STEP + w as f32;
            out.push(Draw::Slice { x: first, y: (base - lh as f32).round(), w: span, h: lh as f32, tex: line, colour, uv: [0.0, 0.0, span / lw as f32, 1.0], flat: false, slant: [0.0, 0.0] });
        }
        return;
    }
    let mut x = first;
    while x + w as f32 <= x1 {
        out.push(Draw::Tint { x, y: (base - h as f32).round(), w: w as f32, h: h as f32, tex, colour });
        x += LEADER_STEP;
    }
}

mod motion;
pub use self::motion::*;
mod pages;
pub use self::pages::*;

const SYS_SWITCH_W: u32 = 40;
const SYS_SWITCH_H: u32 = 22;

/// The v1.3.2 menu's row height.
pub const SYS_PITCH: f32 = 52.0;

#[cfg(test)]
mod page_of_rows {
    use super::*;

    /// Every row of a menu page maps back to that page, or Up/Down would leave it.
    #[test]
    fn rows_belong_to_their_page() {
        let pages: [&[QuickRow]; 8] = [
            &QuickRow::GENERAL,
            &QuickRow::CLOCK,
            &QuickRow::SLEEP,
            &QuickRow::SCREEN,
            &QuickRow::GAME,
            &QuickRow::NETWORK,
            &QuickRow::BLUETOOTH,
            &QuickRow::MAIN,
        ];
        for page in pages {
            for row in page {
                if *row == QuickRow::ScreenColors {
                    continue;
                }
                assert_eq!(row.page(), page, "{row:?}");
            }
        }
    }
}
