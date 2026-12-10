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
    /// The game's real manual as a booklet, in the in-game menu (v1.3.3).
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
    Booklet,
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
    pub const ALL: [QuickRow; 166] = [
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
        QuickRow::Booklet,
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
    pub const SLEEP: [QuickRow; 6] = [
        QuickRow::Vibration,
        QuickRow::AutoSleep,
        QuickRow::DeepSleep,
        QuickRow::ResumeGame,
        QuickRow::EjectSave,
        QuickRow::RaToggle,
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
            | QuickRow::Booklet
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
            // On the contents it is a chapter like Game Settings: the booklet stays on the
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
            QuickRow::Booklet => "Menus",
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
            QuickRow::Booklet => "Paper color of the manuals, independent of the theme",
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
            QuickRow::ClearCache => "Deletes saved manuals and covers",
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
                | QuickRow::ClearCache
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
}

impl QuickValue {
    pub const ALL: [QuickValue; 87] = [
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
const QUICK_PX: f32 = 26.0;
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
/// Menu pages at the booklet's row height show this many rows.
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
    // The booklet sets its rows at their natural spacing.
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
    // The booklet's help line: 12 px, set from the left margin.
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

/// A tick box in white, as a booklet prints its options (Roy 16-nov, in place of the switch):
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
    /// The booklet's own faces (`book_faces`).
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

    /// The print of the page behind this one (the next page; the last page shows the one
    /// before), mirrored as it shows through thin paper, faint and a little soft.
    fn ghost_page(&self) -> Vec<Draw> {
        if !SHOW_THROUGH {
            return Vec::new();
        }
        let Some(n) = quick_page_number(self.row, self.hidden) else { return Vec::new() };
        let find = |want: usize| {
            QuickRow::ALL.iter().copied().find(|r| {
                !self.hidden.contains(r) && !half(*r) && quick_page_number(*r, self.hidden) == Some(want)
            })
        };
        let Some(row) = find(n + 1).or_else(|| find(n + 2)).or_else(|| n.checked_sub(1).and_then(find)) else { return Vec::new() };
        let behind = QuickMenu { row, first: 0, busy: None, title: None, locked: None, locked_too: None, ..*self };
        let mut print = Vec::new();
        GHOST.with(|g| g.set(true));
        behind.draw(&mut print);
        GHOST.with(|g| g.set(false));
        let ox = self.canvas.centred(OUT_W as f32).round();
        // mirrored about the print's own middle, so it falls on the same lines
        let axis = 2.0 * ox + BOOK_M + BOOK_R;
        let mut out = Vec::with_capacity(print.len() * 2);
        for d in print {
            let whole = [0.0, 0.0, 1.0, 1.0];
            let (x, y, w, h, tex, colour, uv, flat) = match d {
                Draw::Rect { x, y, w, h, colour } => (x, y, w, h, TexId::WHITE, colour, whole, false),
                Draw::Tex { x, y, w, h, tex, alpha } => (x, y, w, h, tex, [1.0, 1.0, 1.0, alpha], whole, false),
                Draw::Part { x, y, w, h, tex, alpha, uv } => (x, y, w, h, tex, [1.0, 1.0, 1.0, alpha], uv, false),
                Draw::Tint { x, y, w, h, tex, colour } => (x, y, w, h, tex, colour, whole, false),
                Draw::Shade { x, y, w, h, tex, colour } => (x, y, w, h, tex, colour, whole, true),
                Draw::Slice { x, y, w, h, tex, colour, uv, flat, .. } => (x, y, w, h, tex, colour, uv, flat),
                _ => continue,
            };
            // the cursor's black bar and the words on it are not printed on the page behind
            let light = colour[0] > 0.8 && colour[1] > 0.8 && colour[2] > 0.8;
            if (matches!(d, Draw::Rect { .. }) && w > 150.0 && h > 20.0) || (light && !matches!(d, Draw::Tex { .. } | Draw::Part { .. })) {
                continue;
            }
            let mirrored = [uv[0] + uv[2], uv[1], -uv[2], uv[3]];
            let mx = axis - x - w;
            // only what falls on this page's paper (a rule running to the edge stops there)
            let (lo, hi) = (ox + PAPER_L + 2.0, ox + PAPER_R - THUMB_W);
            let (cx0, cx1) = (mx.max(lo), (mx + w).min(hi));
            if cx1 - cx0 < 0.5 {
                continue;
            }
            let (f0, f1) = ((cx0 - mx) / w, (cx1 - mx) / w);
            let mirrored = [mirrored[0] + mirrored[2] * f0, mirrored[1], mirrored[2] * (f1 - f0), mirrored[3]];
            let (mx, w) = (cx0, cx1 - cx0);
            // four copies a pixel apart: soft, as print seen through paper is
            for (dx, dy) in [(-1.0, -0.6), (1.0, -0.6), (-1.0, 0.6), (1.0, 0.6)] {
                let faint = [colour[0], colour[1], colour[2], colour[3] * GHOST_ALPHA * 0.25];
                out.push(Draw::Slice { x: mx + dx, y: y + dy, w, h, tex, colour: faint, uv: mirrored, flat, slant: [0.0, 0.0] });
            }
        }
        out
    }

    fn is_locked(&self, row: QuickRow) -> bool {
        self.locked == Some(row) || self.locked_too == Some(row) || self.locked_rows.contains(&row)
    }

    /// The menu as a page of the instruction booklet (v1.4 experiment).
    pub fn draw(&self, out: &mut Vec<Draw>) {
        let from = out.len();
        if !self.over_game {
            self.draw_classic(out);
        } else {
            self.draw_inner(out);
        }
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

    fn draw_inner(&self, out: &mut Vec<Draw>) {
        let ink = theme::book(self.ink);
        SHADE.with(|c| c.set(None));
        WALL.with(|c| c.set(self.ground.map(|g| (g, self.canvas))));
        let Some(faces) = self.faces else {
            return;
        };
        let book = &faces.book[..];
        let ox = self.canvas.centred(OUT_W as f32).round();
        let (m, r) = (ox + BOOK_M, ox + BOOK_R);
        let pad = MENU_PAD as f32;
        let centre = row_cap_centre();
        let base = row_baseline();
        let is_half = half(self.row);
        let chapter = chapter(self.row, self.hidden);
        remember_hidden(self.hidden);
        let ghosting = GHOST.with(|g| g.get());
        // The page behind this one, its print showing through the paper (Roy 21-nov).
        let ghost = if ghosting || is_half { Vec::new() } else { self.ghost_page() };
        NO_WEAR.with(|c| c.set(!ghost.is_empty()));

        // Paper; over a game the half booklet leaves the game showing above it.
        if !reveal(self.row) && !self.over_game && !ghosting {
            book_veil(out, self.canvas, shelf_veil(self.now));
        }
        let mark = out.len();
        let (rows, top, pitch, head_rule, foot_rule, paper_top) = if is_half {
            let (rows, rows_top, _, rule, paper) = half_page(self.row, self.hidden);
            book_paper(out, self.canvas, ink, paper, true, 1.0);
            (rows, rows_top, HALF_PITCH, rule, HALF_FOOT_RULE, paper)
        } else {
            book_paper(out, self.canvas, ink, 0.0, true, 1.0);
            let (top, _) = page_layout(self.row, self.hidden);
            (self.row.shown(self.hidden), top, if airy(self.row) { AIRY_PITCH } else { BOOK_PITCH }, BOOK_HEAD_RULE, BOOK_FOOT_RULE, 0.0)
        };
        NO_WEAR.with(|c| c.set(false));
        let motion = if ghosting {
            Motion { paper_y: paper_top, paper_x: 0.0, tilt: 0.0, dim: 0.0, turn_x: 0.0, turn_alpha: 1.0, turning: false }
        } else {
            motion(self, paper_top)
        };
        let mut paper: Vec<Draw> = out.drain(mark..).collect();
        paper.extend(ghost);
        let content_start = out.len();
        let visible = if is_half { rows.len() } else { page_layout(self.row, self.hidden).1 };
        let first = quick_first(self.row, self.hidden, self.first);

        // Header: chapter number and the page's name, over a thick rule.
        let head_base = head_rule - 8.0;
        let hx = ox + MANUAL_LEFT;
        let page = self.row.page();
        let mc = page == QuickRow::MAIN && !is_half;
        // Connected To (page 10) is set as a list page too.
        let nd = page == QuickRow::NET_DETAILS && !is_half;
        let ml = (matches!(self.row.tabs(self.hidden), Some((1 | 2, _))) || nd) && !is_half;
        let list_head = match self.row.tabs(self.hidden) {
            _ if nd => 5,
            Some((2, t)) => 3 + t,
            Some((_, t)) => t,
            None => 0,
        };
        let head_mark = out.len();
        let head = if page == QuickRow::MAIN {
            Some(BOOK_HEAD_CONTENTS)
        } else if page == QuickRow::PLAY {
            Some(BOOK_HEAD_GAME)
        } else if page == QuickRow::POWER {
            Some(BOOK_HEAD_POWER)
        } else {
            self.row.parent_in_game().map(|p| book_heads() + p.index())
        };
        match self.title {
            Some((tex, w, h)) => tint(out, tex, hx - pad, head_base - base, w, h, MANUAL_RED),
            None => {
                if let Some(&(tex, w, h)) = head.and_then(|k| book.get(k)) {
                    tint(out, tex, hx - 1.0, head_base - BOOK_LINE_BASE, w, h, MANUAL_RED);
                }
            }
        }
        rect(out, ox + MANUAL_LEFT, head_rule, MANUAL_RIGHT - MANUAL_LEFT, 4.0, ink.text);
        if mc || ml {
            out.truncate(head_mark);
        }
        if ml {
            rect(out, ox + MANUAL_LEFT, head_rule, MANUAL_RIGHT - MANUAL_LEFT, 4.0, ink.text);
            if let Some(&(tex, w, h)) = book.get(book_heads() + QuickRow::ALL.len() + ML_HEADS + list_head) {
                tint(out, tex, ox + MANUAL_LEFT - 1.0, head_rule - 8.0 - BOOK_LINE_BASE, w, h, MANUAL_RED);
            }
        }

        // Tabs under the header: "1.1 Shelf", the open one a block of ink.
        if let Some((g, lit)) = self.row.tabs(self.hidden).filter(|_| !ml) {
            let skip: usize = QuickRow::TAB_GROUPS[..g].iter().map(|t| t.len()).sum();
            let faces: Vec<_> = (0..QuickRow::TAB_GROUPS[g].len())
                .filter_map(|i| book.get(BOOK_TABS + skip + i).copied())
                .collect();
            let widths: Vec<u32> = faces.iter().map(|f| f.1).collect();
            for (i, (&(tex, w, h), (x, cell))) in faces.iter().zip(tab_cells(&widths, m, r)).enumerate() {
                let colour = if i == lit {
                    rect(out, x, BOOK_TABS_Y, cell, BOOK_TABS_H, ink.bar);
                    ink.on_bar
                } else {
                    ink.dim
                };
                tint(out, tex, (x + (cell - w as f32) / 2.0 - 1.0).round(), BOOK_TABS_Y, w, h, colour);
            }
        }

        // The in-game achievements box: always there; see-through and closed when off.
        if is_half && !reveal(self.row) {
            let (bx, by, bw, bh) = book_box(self.hidden, self.canvas);
            let on = !self.hidden.contains(&QuickRow::Achievements);
            let chosen = self.row == QuickRow::Achievements;
            let a = if on { 1.0 } else { 0.45 };
            let colour = if chosen {
                let (gy, gh) = glide_box(by, bh, motion.turning, self.now);
                rect(out, bx, gy, bw, gh, ink.bar);
                ink.on_bar
            } else {
                dashed_box(out, bx, by, bw, bh, fade(ink.text, a));
                fade(ink.text, a)
            };
            let y = by + 22.0 - centre;
            // Its number like every row's: 8.1, the rows under it go on from 8.2.
            let mut name_x = bx + BOOK_IN;
            if let Some(p) = row_path(QuickRow::Achievements, self.hidden) {
                let s = shown_number(&p);
                draw_number(out, book, &s, bx + BOOK_IN, y, colour);
                name_x = ox + BOOK_NAME_X.max(BOOK_M + BOOK_IN + number_width(book, &s) + 14.0);
            }
            if let Some(l) = faces.labels.get(QuickRow::Achievements.index()) {
                let (tex, w, h) = l[chosen as usize];
                tint(out, tex, name_x - pad, y, w, h, colour);
            }
            let [_, (ct, cw, ch)] = faces.carets;
            tint(out, ct, bx + bw - BOOK_IN - cw as f32, y, cw, ch, colour);
        }

        // The selection: a block of ink from margin to margin, the row's full height.
        let sel = rows.iter().position(|x| *x == self.row);
        if let Some(sel) = sel.filter(|s| *s >= first && *s < first + visible && !mc && !ml) {
            let (y, h) = glide_box(top + pitch * (sel - first) as f32, pitch, motion.turning, self.now);
            rect(out, m, y, r - m, h, ink.bar);
        }

        // Where the page carries on above or below.
        let [up, down] = faces.more;
        // Up and down by the page number at the foot (Roy 22-nov: over the rule and the help
        // line they clashed).
        if first > 0 || first + visible < rows.len() {
            book_scroll_marks(up, down, first > 0, first + visible < rows.len());
        }

        let main = page == QuickRow::MAIN;
        // The names start after the widest number on the page: deeper pages' numbers are longer.
        let num_w = rows
            .iter()
            .filter_map(|r| row_path(*r, self.hidden))
            .map(|p| number_width(book, &shown_number(&p)))
            .fold(0.0f32, f32::max);
        // The contents (and the game's first page) have their numbers on the right, like the thumb tabs.
        let contents = main || page == QuickRow::PLAY;
        let name_col = if contents { BOOK_M + BOOK_IN } else { BOOK_NAME_X.max(BOOK_M + BOOK_IN + num_w + 14.0) };
        let mut number = 0usize;
        for (i, row) in rows.iter().copied().enumerate().filter(|_| !mc && !ml) {
            if !row.heading() {
                number += 1;
            }
            if i < first || i >= first + visible {
                continue;
            }
            let row_top = top + pitch * (i - first) as f32;
            let roomy = airy(self.row);
            let name_mid = if roomy { row_top + AIRY_NAME_MID } else { row_top + pitch / 2.0 };
            let y = (name_mid - centre).round();
            let line = y + base;
            let lit = row == self.row;
            let locked = self.is_locked(row);
            let colour = match lit {
                true => ink.on_bar,
                false => ink.text,
            };
            let colour = if locked { fade(colour, 0.45) } else { colour };
            let grey = match lit {
                true => fade(ink.on_bar, 0.7),
                false => ink.dim,
            };
            let grey = if locked { fade(grey, 0.45) } else { grey };
            if row.heading() {
                if let Some(l) = faces.labels.get(row.index()) {
                    let (tex, w, h) = l[0];
                    tint(out, tex, m + BOOK_IN - 1.0, y, w, h, if lit { ink.on_bar } else { ink.dim });
                }
                continue;
            }
            // The number: "3." on the contents, "3.2" on a chapter's page.
            let num = match (main, row_path(row, self.hidden)) {
                (true, _) => format!("{}.", QuickRow::MAIN.iter().position(|x| *x == row).map_or(number, |p| p + 1)),
                (false, Some(p)) => shown_number(&p),
                (false, None) => format!("{number}."),
            };
            if !contents {
                draw_number(out, book, &num, m + BOOK_IN, y, grey);
            }
            let named = self.named_as.iter().find(|(x, _)| *x == row).map_or(row, |&(_, a)| a);
            let named_now = self.names.iter().find(|(x, _)| *x == row).map(|(_, n)| n[lit as usize]);
            let label = match (row, self.network, row.nearby_slot()) {
                _ if named_now.is_some() => named_now,
                (QuickRow::ConnectedTo, Some(n), _) => Some(n[lit as usize]),
                (_, _, Some(k)) => self.nearby.get(k).map(|n| n.name[lit as usize]),
                _ => faces.labels.get(named.index()).map(|l| l[lit as usize]),
            };
            let name_x = ox + name_col;
            let mut name_end = name_x;
            if let Some((tex, w, h)) = label {
                tint(out, tex, name_x - pad, y, w, h, colour);
                name_end = name_x + w as f32 - 2.0 * pad;
            }
            if roomy {
                let help_row = self.named_as.iter().find(|(x, _)| *x == row).map_or(row, |&(_, a)| a);
                if let Some(&Some((tex, w, h))) = faces.help.get(help_row.index()) {
                    let c = if lit { fade(ink.on_bar, 0.7) } else { ink.dim };
                    tint(out, tex, name_x - 1.0, row_top + AIRY_NOTE_TOP, w, h, if locked { fade(c, 0.45) } else { c });
                }
            }
            let right = r - BOOK_IN;
            let mid = name_mid;
            // Draws the row's value and returns where it starts, for the dot leaders.
            let start: Option<f32> = 'value: {
                if let Some(n) = row.nearby_slot().and_then(|k| self.nearby.get(k)) {
                    let bx = right - BARS_W;
                    draw_bars(out, bx, mid, n.bars, colour);
                    let mut x = bx;
                    if n.secure {
                        let (tex, w, h) = faces.lock;
                        x = bx - ICON_GAP - w as f32;
                        tint(out, tex, x, mid - h as f32 / 2.0 + 1.0, w, h, colour);
                    }
                    break 'value Some(x);
                }
                let text = self.texts.iter().find(|(x, _)| *x == row).map(|(_, t)| t[lit as usize]);
                if self.busy == Some(row) {
                    draw_spinner(out, right - SPIN_R, mid, self.now, colour);
                    break 'value Some(right - 2.0 * SPIN_R);
                }
                if row == QuickRow::ConnectedTo {
                    let [_, (rt, rw, rh)] = faces.carets;
                    match self.joined {
                        Joined::Connected => {
                            let rx = right - rw as f32;
                            tint(out, rt, rx, y, rw, rh, colour);
                            let (tex, w, h) = faces.wifi;
                            let wx = rx - CARET_GAP - w as f32;
                            tint(out, tex, wx, mid - h as f32 / 2.0, w, h, colour);
                            break 'value Some(wx);
                        }
                        Joined::Connecting => {
                            let mut x = right + pad;
                            if let Some((tex, w, h)) = text {
                                x -= w as f32 + pad;
                                tint(out, tex, x, mid - h as f32 / 2.0, w, h, colour);
                            }
                            draw_spinner(out, x - ICON_GAP - SPIN_R, mid, self.now, colour);
                            break 'value None;
                        }
                        Joined::Searching => {
                            draw_spinner(out, right - SPIN_R, mid, self.now, colour);
                            break 'value None;
                        }
                        Joined::NotConnected => break 'value None,
                    }
                }
                if let Some((tex, w, h)) = text {
                    let x = right + pad - w as f32;
                    tint(out, tex, x, y, w, h, colour);
                    if row == QuickRow::NetSignal && self.signal > 0 {
                        draw_bars(out, x + pad - ICON_GAP - BARS_W, mid, self.signal, colour);
                        break 'value Some(x + pad - ICON_GAP - BARS_W);
                    }
                    break 'value Some(x + pad);
                }
                let picked = self.values[row.index()];
                // Night Shift on the Screen page: its times when on, an off switch when not.
                if row == QuickRow::NightSchedule && !self.texts.iter().any(|(r, _)| *r == row) {
                    let w = faces.switches[0].1;
                    let sx = right - w as f32;
                    check_box(out, row.index(), false, faces.switches, sx, mid, colour, self.now);
                    break 'value Some(sx);
                }
                if let Some(on) = picked.and_then(QuickValue::switch) {
                    let w = faces.switches[on as usize].1;
                    let sx = right - w as f32;
                    check_box(out, row.index(), on, faces.switches, sx, mid, colour, self.now);
                    break 'value Some(sx);
                }
                if picked == Some(QuickValue::Slider) {
                    let x = draw_slider(out, right, mid, row, colour, self.now);
                    break 'value Some(x);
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
                    _ => picked.and_then(|v| faces.values.get(v.index())).map(|v| v[lit as usize]),
                };
                let [(lt, lw, lh), (rt, rw, rh)] = faces.carets;
                let Some((tex, w, h)) = value else {
                    if row.opens() && contents {
                        let path = row_path(row, self.hidden).unwrap_or_default();
                        let n = book_page_of(&path, 0)
                            .or_else(|| book_page_of(&format!("{path}.1"), 0))
                            .map(page_text)
                            .unwrap_or_default();
                        let nw = draw_thin(out, book, &n, right, y, colour);
                        break 'value Some(right - nw);
                    }
                    if row.opens() {
                        tint(out, rt, right - rw as f32, y, rw, rh, colour);
                        break 'value Some(right - rw as f32);
                    }
                    break 'value None;
                };
                if !lit || row.opens() || row.read_only() || locked {
                    let x = right + pad - w as f32;
                    tint(out, tex, x, y, w, h, colour);
                    break 'value Some(x + pad);
                }
                // Chosen, a value to change: ‹ value ›.
                let rx = right - rw as f32;
                tint(out, rt, rx, y, rw, rh, colour);
                let vx = rx - CARET_GAP + pad - w as f32;
                tint(out, tex, vx, y + value_hop(row.index(), tex, self.now), w, h, colour);
                let lx = vx + pad - CARET_GAP - lw as f32;
                tint(out, lt, lx, y, lw, lh, colour);
                Some(lx)
            };
            if let (Some(end), false) = (start, roomy) {
                leaders(out, book, name_end + 8.0, end - 8.0, line, if lit { fade(ink.on_bar, 0.6) } else { fade(ink.dim, 0.8) });
            }
        }
        if ml {
            // A list page as the manual sets it: "(1) Name" in red, what it does under it in the
            // plain type, the value at the right; the chosen row a red bar and < value >.
            let base0 = book_heads() + QuickRow::ALL.len();
            let t = list_head;
            let (top, pitch, gap) = if t == 0 && !nd { (82.0, 20.0, 1.0) } else if t == 2 { (82.0, 20.0, 2.0) } else if nd { (140.0, 20.0, 6.0) } else { (84.0, 21.0, 4.0) };
            if nd {
                for k in 0..2 {
                    if let Some(f) = book.get(base0 + ML_NET_TEXT + k).copied() {
                        manual_put(out, f, ox + MANUAL_LEFT, 84.0 + 20.0 * k as f32, ink.text);
                    }
                }
            }
            let (x, rr) = (ox + MANUAL_LEFT + 8.0, ox + if t == 0 && !nd { 372.0 } else { MANUAL_RIGHT });
            let face = |k: usize| book.get(base0 + k).copied();
            if t == 0 && !nd {
                shelf_figure(out, book, base0, ox + 400.0, 84.0, ink.text);
            }
            let mut y = top;
            let mut n = 0usize;
            for row in rows.iter().copied() {
                // Connected To's details: the name, leaders, its value at the right.
                const NET: [QuickRow; 4] = [QuickRow::NetStatus, QuickRow::NetSignal, QuickRow::NetSecurity, QuickRow::NetAddress];
                if let Some(k) = NET.iter().position(|r| *r == row) {
                    let l = ox + MANUAL_LEFT;
                    let mut end = l;
                    if let Some((tex, w, h)) = face(ML_NET + k) {
                        tint(out, tex, l - 1.0, y - (MANUAL_PX * 1.1).round(), w, h, ink.text);
                        end = l + w as f32 - 8.0;
                    }
                    let mut start = rr;
                    if let Some((tex, w, h)) = self.texts.iter().find(|(r, _)| *r == row).map(|(_, f)| f[0]) {
                        let vx = rr - w as f32 + MENU_PAD as f32;
                        tint(out, tex, vx, y - row_baseline().round(), w, h, ink.text);
                        start = vx + MENU_PAD as f32;
                    }
                    leaders(out, book, end + 5.0, start - 6.0, y, fade(ink.text, 0.8));
                    y += 26.0;
                    continue;
                }
                if nd && row == QuickRow::NetForget {
                    y += 22.0;
                }
                let Some(mi) = MANUAL_ROWS.iter().position(|r| r.0 == row) else {
                    // A device under My Devices or Other Devices: its name, its state at the right.
                    if row.bt_mine().is_some() || row.bt_other().is_some() {
                        let sel = row == self.row;
                        let c = if sel { MANUAL_RED } else { ink.text };
                        if sel {
                            rect(out, x - 8.0, y - 14.0, 3.0, 18.0, MANUAL_RED);
                        }
                        let top_y = y - row_baseline().round();
                        if let Some((tex, w, h)) = self.names.iter().find(|(r, _)| *r == row).map(|(_, f)| f[0]) {
                            tint(out, tex, x + 24.0 - MENU_PAD as f32, top_y, w, h, c);
                        }
                        if let Some((tex, w, h)) = self.texts.iter().find(|(r, _)| *r == row).map(|(_, f)| f[0]) {
                            tint(out, tex, rr - w as f32 + MENU_PAD as f32, top_y, w, h, c);
                        }
                        y += pitch + gap;
                    }
                    continue;
                };
                n += 1;
                let sel = row == self.row;
                let colour = MANUAL_RED;
                if sel {
                    rect(out, x - 8.0, y - 12.0, 3.0, pitch + 14.0, MANUAL_RED);
                }
                let mut nx = x;
                if nd {
                } else if let Some((tex, w, h)) = face(ML_NUMS + n.min(9) - 1) {
                    tint(out, tex, x - 1.0, y - ((MANUAL_PX + 2.0) * 1.1).round(), w, h, colour);
                    nx = x + w as f32 - 8.0 + 4.0;
                }
                if let Some((tex, w, h)) = face(ML_NAMES + mi) {
                    tint(out, tex, nx - 1.0, y - ((MANUAL_PX + 2.0) * 1.1).round(), w, h, colour);
                }
                if let Some((tex, w, h)) = face(ML_DESCS + mi) {
                    tint(out, tex, x + 24.0 - 1.0, y + pitch - (MANUAL_PX * 1.1).round(), w, h, ink.text);
                }
                // The value: a switch says On or Off, the rest its own words.
                let picked = self.values[row.index()];
                let text = self.texts.iter().find(|(r, _)| *r == row).map(|(_, f)| f[0]);
                let value = if row.opens() || row == QuickRow::DateTime {
                    None
                } else if let Some(on) = picked.and_then(QuickValue::switch) {
                    face(ML_SWITCH + usize::from(!on)).map(|(t, w, h)| (t, w, h, 7.0, false))
                } else {
                    let f = text.or_else(|| match row {
                        QuickRow::TimeZone => self.zone.map(|c| c[0]),
                        QuickRow::Wallpaper => self.wallpaper.map(|c| c[0]),
                        _ => picked.and_then(|v| faces.values.get(v.index())).map(|v| v[0]),
                    });
                    f.map(|(t, w, h)| (t, w, h, MENU_PAD as f32, true))
                };
                if let Some((tex, w, h, pad, quick)) = value {
                    let (vc, right) = if sel { (MANUAL_RED, rr - 16.0) } else { (ink.text, rr) };
                    let vx = right - w as f32 + pad;
                    let vy = if quick { y - row_baseline().round() } else { y - (MANUAL_PX * 1.1).round() };
                    tint(out, tex, vx, vy, w, h, vc);
                    let right = vx + if quick { MENU_PAD as f32 } else { 1.0 };
                    if sel {
                        if let Some((at, aw, ah)) = face(ML_ARROWS + 1) {
                            tint(out, at, rr - aw as f32 + 7.0, y - (MANUAL_PX * 1.1).round(), aw, ah, MANUAL_RED);
                        }
                        if let Some((at, aw, ah)) = face(ML_ARROWS) {
                            tint(out, at, right - aw as f32 + 2.0 - 6.0, y - (MANUAL_PX * 1.1).round(), aw, ah, MANUAL_RED);
                        }
                    }
                }
                y += pitch * 2.0 + gap;
            }
            if nd {
                dashed_box_solid(out, ox + MANUAL_LEFT, y + 6.0, MANUAL_RIGHT - MANUAL_LEFT, 44.0, MANUAL_RED, 1.2);
                for k in 0..2 {
                    if let Some(f) = face(ML_NET_TEXT + 2 + k) {
                        manual_put(out, f, ox + MANUAL_LEFT + 12.0, y + 25.0 + 18.0 * k as f32, MANUAL_RED);
                    }
                }
            }
            if t == 3 {
                dashed_box_solid(out, ox + MANUAL_LEFT, y + 6.0, MANUAL_RIGHT - MANUAL_LEFT, 44.0, MANUAL_RED, 1.2);
                for k in 0..2 {
                    if let Some(f) = face(ML_WIFI_BOX + k) {
                        manual_put(out, f, ox + MANUAL_LEFT + 12.0, y + 25.0 + 18.0 * k as f32, MANUAL_RED);
                    }
                }
            }
            if t == 1 {
                dashed_box_solid(out, ox + MANUAL_LEFT, y + 14.0, MANUAL_RIGHT - MANUAL_LEFT, 26.0, MANUAL_RED, 1.2);
                if let Some((tex, w, h)) = face(ML_BOX) {
                    tint(out, tex, ox + MANUAL_LEFT + 12.0 - 1.0, y + 32.0 - (MANUAL_PX * 1.1).round(), w, h, MANUAL_RED);
                }
            }
            // (the foot's help line is this page's own)
            if let Some((tex, w, h)) = face(if t == 5 { ML_NET_HELP } else if t >= 3 { ML_WIFI_HELP } else { ML_HELP }) {
                tint(out, tex, ox + MANUAL_LEFT - 1.0, BOOK_HELP_BASE - BOOK_LINE_BASE + paper_top, w, h, ink.dim);
            }
        }
        if mc {
            // The contents as the manual sets it: intro, red box, title, the entries with their
            // leaders and page numbers (the chosen chapter red), the tip in a box.
            let base0 = book_heads() + QuickRow::ALL.len();
            let put = |out: &mut Vec<Draw>, k: usize, x: f32, base: f32, colour: [f32; 4]| -> f32 {
                if let Some(&(tex, w, h)) = book.get(base0 + k) {
                    let px = MANUAL_CONTENTS[k].1;
                    tint(out, tex, x - 1.0, base - (px * 1.1).round(), w, h, colour);
                    return w as f32 - 8.0;
                }
                0.0
            };
            let (l, rr) = (ox + MANUAL_LEFT, ox + MANUAL_RIGHT);
            put(out, 0, l, 40.0, ink.text);
            dashed_box_solid(out, l, 50.0, rr - l, 42.0, MANUAL_RED, 1.3);
            put(out, 1, l + 12.0, 67.0, MANUAL_RED);
            put(out, 2, l + 12.0, 85.0, MANUAL_RED);
            put(out, 3, l, 120.0, MANUAL_RED);
            // The focused line: a chapter, or one of its pages (Shelf, Clock, Device, Wi-Fi,
            // Bluetooth), each its own entry (Roy 28-nov).
            let sub = CONTENTS_SUB.with(|c| c.get());
            let chosen = QuickRow::MAIN.iter().position(|x| *x == self.row).and_then(|c| {
                MANUAL_ENTRIES.iter().position(|e| e.3 == Some(c)).map(|i| if c == 0 || c == 3 || c == 6 { i + sub } else { i })
            });
            let mut y = 144.0;
            for (i, (chapter_face, sub_face, pg, _)) in MANUAL_ENTRIES.into_iter().enumerate() {
                let colour = if Some(i) == chosen { MANUAL_RED } else { ink.text };
                let mut end = l;
                if let Some(k) = chapter_face {
                    end = l + put(out, k, l, y, colour);
                }
                if let Some(k) = sub_face {
                    end = l + 170.0 + put(out, k, l + 170.0, y, colour);
                }
                leaders(out, book, end + 5.0, rr - 22.0, y, fade(colour, 0.8));
                let nk = match pg {
                    16 => Some(32),
                    17 => Some(33),
                    _ => MANUAL_NUMBERS.iter().position(|v| *v == pg).map(|n| 18 + n),
                };
                if let Some(nk) = nk {
                    if let Some(&(tex, nw, nh)) = book.get(base0 + nk) {
                        tint(out, tex, rr - nw as f32 + 7.0, y - (MANUAL_PX * 1.1).round(), nw, nh, colour);
                    }
                }
                y += 20.0;
            }
            dashed_box_solid(out, l, y + 2.0, rr - l, 28.0, ink.text, 1.2);
            put(out, 17, l + 12.0, y + 21.0, ink.text);
        }
        // Thumb tabs down the right edge, one per chapter. The half booklet over a game is the
        // top of the same booklet: its tabs keep the full page's size and place under the
        // paper's edge, and the screen's bottom hides the rest (Roy 16-nov).
        let thumbs_from = out.len();
        {
            let (t_top, t_h, t_gap) = (paper_top + THUMB_TOP, THUMB_H, THUMB_GAP);
            // The tabs are printed on the page: the contents has no chapter open, so none is
            // black there and none follows the selection (Roy 16-nov).
            let now = if page == QuickRow::MAIN { None } else { chapter };
            let _ = (t_h, t_gap);
            for (label, c, dy, t_h) in thumb_set(in_game(self.hidden)).into_iter().take(0) {
                let y = t_top + dy;
                let x = ox + THUMB_X;
                let w = THUMB_W;
                let away = false;
                let digit = if Some(c) == now {
                    rect(out, x, y, w, t_h, ink.bar);
                    ink.on_bar
                } else if away {
                    dashes(out, x, y, w, true, 1.0, fade(ink.dim, 0.6));
                    dashes(out, x, y + t_h - 1.0, w, true, 1.0, fade(ink.dim, 0.6));
                    dashes(out, x, y, t_h, false, 1.0, fade(ink.dim, 0.6));
                    dashes(out, x + w - 1.0, y, t_h, false, 1.0, fade(ink.dim, 0.6));
                    fade(ink.dim, 0.45)
                } else {
                    rect(out, x, y, w, t_h, fade(ink.dim, 0.18));
                    ink.dim
                };
                let nw = number_width(book, &label);
                draw_number(out, book, &label, x + (w - nw) / 2.0, y + t_h / 2.0 - centre, digit);
            }
        }

        let thumbs: Vec<Draw> = out.drain(thumbs_from..).collect();
        // Footer: a rule, the help line and the page's number. The half booklet is the top of
        // the page, so its foot (rule, help, number) lies below the screen.
        let _ = foot_rule;
        let help_row = self.named_as.iter().find(|(x, _)| *x == self.row).map_or(self.row, |&(_, a)| a);
        let mut help = faces.help.get(help_row.index()).copied().flatten().filter(|_| !airy(self.row) && !mc && !ml);
        // The Screen page in a game shows only the top of the page: its hint goes right under
        // the rows, where it stays in view (Roy 18-nov), not in the foot below the screen.
        if is_half && reveal(self.row) {
            if let Some((tex, w, h)) = help.take() {
                let x = self.canvas.centred(OUT_W as f32).round() + BOOK_M + BOOK_IN;
                let y = top + pitch * rows.len() as f32 + HALF_HINT_GAP;
                tint(out, tex, x, y, w, h, ink.dim);
            }
        }
        let legend_from = out.len();

        // The legend, as before: arrows or A first, Back after, L1 R1 last.
        let [back, change, open, resume, select, tab, join, forget, connect, disconnect, bt_forget] =
            faces.legend;
        let back = match page == QuickRow::PLAY {
            true => resume,
            false => back,
        };
        let other = match (page == QuickRow::POWER, self.row.opens()) {
            _ if self.row.bt_mine().is_some() && self.bt_connected => disconnect,
            _ if self.row.bt_mine().is_some() || self.row.bt_other().is_some() => connect,
            _ if self.row.joins() => join,
            _ if self.row.acts() => forget,
            _ if self.row == QuickRow::Achievements => open,
            (true, _) => select,
            (false, true) => open,
            (false, false) => change,
        };
        let tabbed = self.row.tab(self.hidden).is_some();
        let hints: &[(TexId, u32)] = match (self.row.read_only() || self.is_locked(self.row), tabbed) {
            (true, false) => &[back],
            (true, true) => &[back, tab],
            (false, false) => &[other, back],
            (false, true) if self.row.bt_mine().is_some() || self.row.mine_slot().is_some() => &[other, bt_forget, back, tab],
            (false, true) => &[other, back, tab],
        };
        book_foot(out, self.canvas, ink, quick_page_number(self.row, self.hidden), help, hints);
        // A dropped page carries its foot down with it.
        shift(&mut out[legend_from..], 0.0, paper_top, 1.0);
        let legend: Vec<Draw> = out.drain(legend_from..).collect();
        if ghosting {
            // only the print, for the page in front
            let mut print: Vec<Draw> = out.drain(content_start..).collect();
            print.extend(legend);
            out.truncate(0);
            out.extend(print);
            let _ = (paper, thumbs, motion, booklet_shadow);
            return;
        }
        out.extend(PRINTED.with(|p| std::mem::take(&mut *p.borrow_mut())));
        // The page's words turn in; the paper, its thumb tabs and legend stay with the booklet.
        let content: Vec<Draw> = out.drain(content_start..).collect();
        let mut page: Vec<Draw> = paper;
        page.extend(thumbs);
        if motion.turn_alpha < 1.0 {
            page.extend(turn_shadow(self.canvas, paper_top, motion.turn_x, motion.turn_alpha));
        }
        let at = page.len();
        page.extend(content);
        shift(&mut page[at..], motion.turn_x, 0.0, motion.turn_alpha);
        page.extend(legend);
        // The booklet comes up over the game, or drops to show it.
        let dy = motion.paper_y - paper_top;
        shift(&mut page, motion.paper_x, dy, 1.0);
        MOVED.with(|c| c.set(((motion.turn_x + motion.paper_x).round(), dy.round(), motion.turn_alpha)));
        if self.over_game {
            if motion.dim > 0.0 {
                rect(out, 0.0, 0.0, self.canvas.w, motion.paper_y.max(0.0), [0.0, 0.0, 0.0, motion.dim]);
            }
            // The paper casts its own soft shadow; a second band over the game floated above
            // its edge (Roy 16-nov).
            let _ = booklet_shadow;
        }
        tilted(out, page_turn(page), motion.tilt, self.canvas.w * 0.5 + motion.paper_x, (motion.paper_y + self.canvas.h) * 0.5);
    }

    /// The 1.3 look, kept for reference while the booklet is tried.
    #[allow(dead_code)]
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
        let other = match (self.row.page() == QuickRow::POWER, self.row.opens()) {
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
// The instruction booklet (v1.4 experiment, Roy): every menu page as a page of a Game Boy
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
/// Settings pages as a booklet explains them, not as a contents page (Roy 16-nov: too busy):
/// each row its name with a line of what it does under it, more room, no dot leaders.
const AIRY: bool = false;
const AIRY_PITCH: f32 = 56.0;
const AIRY_ROWS: usize = 5;
const AIRY_NAME_MID: f32 = 20.0;
const AIRY_NOTE_TOP: f32 = 29.0;
const BOOK_ROWS: usize = 8;
const BOOK_TABBED_ROWS: usize = 8;
/// Where a page's own words end; under it the help line, then the foot rule low on the page
/// with the legend and the page number on one line under it, as a booklet's foot (Roy 16-nov:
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
/// The in-game half booklet: lower rows, and the achievements box over them.
const HALF_PITCH: f32 = BOOK_PITCH;
const HALF_FOOT_RULE: f32 = 430.0;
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
/// Thumb tabs on the right edge, one per chapter.
const THUMB_X: f32 = 586.0;
/// In step with the contents' eight rows (Roy 16-nov).
const THUMB_TOP: f32 = BOOK_ROWS_TOP + 1.0;
const THUMB_H: f32 = 38.0;
const THUMB_GAP: f32 = BOOK_PITCH - THUMB_H;
const CHAPTERS: usize = QuickRow::MAIN.len();
/// The game booklet's own chapters (Roy 19-nov): in game the booklet is another one, with its
/// own thumb tabs: 1 Save States, 2 Cheats, 3 Settings, and the appendix A (Achievements).
const GAME_CHAPTERS: usize = 3;
/// The appendix's chapter number; its thumb stands after the last chapter.
const APPENDIX: usize = 99;
/// A page number from the appendix counts on from here: A1, A2 ...
const APPENDIX_PAGES: usize = 1000;
/// The paper: the booklet is held over the screen (Roy 16-nov), folded back at its spine on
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
/// How far the game booklet comes down to leave the status bar showing (PLATE_H 40 less the
/// paper's own top margin). Off for now (Roy 19-nov: the top bar is disabled while the game
/// booklet is open): 28.0 brings it back.
const GAME_DROP: f32 = 0.0;
const PAPER_R: f32 = 626.0;
const PAPER_B: f32 = 468.0;
const THUMB_W: f32 = PAPER_R - THUMB_X;

/// The booklet was not up last frame. Counted in frames where the app counts them: a slow frame
/// (the achievements page drawn afresh, the shelves filled) is not the booklet put away and
/// opened again (Roy 22-nov: a big achievement set opened and shut the booklet in a loop).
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
    /// The frame the console woke in (0: none): the booklet open before the sleep stays open.
    static BOOK_WAKE: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    static VEIL_AT: std::cell::Cell<Option<u64>> = const { std::cell::Cell::new(None) };
}

/// The open booklet stays open over a long frame (the app was busy): the next frame does not
/// open it afresh with its cover.
pub fn book_keep_open() {
    BOOK_KEEP.with(|k| k.set(true));
}

/// Back from the sleep (Roy 26-nov: the booklet came in again with its cover): the booklet
/// that was open stays open as it was, however long the console slept. Only the next frame.
pub fn book_keep_awake() {
    BOOK_WAKE.with(|w| w.set(FRAME.with(|f| f.get()).max(1)));
}

/// The booklet is not drawn this frame (a picture fills the screen) but stays open: the next
/// frame it is drawn is not a booklet opened afresh, with its cover.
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

/// The veil over the shelf as the booklet opens: it fades in with the booklet coming up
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

/// What the held booklet lies over stays, a little darker; it does not move with the paper.
pub fn book_veil(out: &mut Vec<Draw>, canvas: Canvas, a: f32) {
    rect(out, 0.0, 0.0, canvas.w, OUT_H as f32, [0.0, 0.0, 0.0, GAME_VEIL * a]);
}

/// A faint light glow round the paper: a black shadow does not show on a dark picture, a
/// light one does (Roy 26-nov). Laid under the shadow.
#[allow(dead_code)]
fn paper_halo(out: &mut Vec<Draw>, x0: f32, y0: f32, x1: f32, y1: f32, a: f32) {
    for i in 1..=7 {
        let g = i as f32;
        let k = HALO * (1.0 - g / 8.0) * a;
        round_rect(out, x0 - g, y0 - g, x1 - x0 + 2.0 * g, y1 - y0 + 2.0 * g, 3.0 + g, [1.0, 1.0, 1.0, k]);
    }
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
const HALO: f32 = 0.06;

/// The held booklet's paper, its page origin at `origin` (0 for a full page; the half booklet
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
        // (no light halo round the SNES booklet: on a dark game it read as a glow and, cut by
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
    // (no light halo round any booklet: on a dark picture it read as a glow, Roy 27/28-nov)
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
    // The page, its two corners at the spine rounded as a bound booklet's are.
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
            // a narrower (square) booklet shows only the middle of it, on its own paper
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
    /// How many staples the booklet has: one in the middle (GB, GBC, GBA, NES) or two (SNES).
    static STAPLES: std::cell::Cell<u8> = const { std::cell::Cell::new(1) };
}

// The open page of a game's manual shows the staples: the SNES booklet on its cover, middle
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
/// booklet's as they were.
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

/// The booklet's staples (sim preview), seen from inside: each a short metal bar lying in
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
/// Thin (regular weight) '0'..'9' and 'A', for the page numbers on the contents.
const BOOK_THIN: usize = 12;
const BOOK_HEAD_CONTENTS: usize = 23;
const BOOK_HEAD_GAME: usize = 24;
const BOOK_HEAD_POWER: usize = 25;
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

/// A hint under a page's rows, as the old booklets set them (Roy 18-nov: the bold 15 px was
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

/// Every face the booklet adds, white for tinting, in the order of the BOOK_ constants.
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
    (QuickRow::ClearCache, "Clear Cache", "Removes saved game manuals and covers."),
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
/// The Shelf page's small drawing of the shelf (page 2) and the words on it.
const ML_SHELF_FIG: usize = ML_WIFI_SIGN + 1;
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

/// Draws the Shelf page's drawing with its numbers at `(x, y)`.
fn shelf_figure(out: &mut Vec<Draw>, book: &[(TexId, u32, u32)], base0: usize, x: f32, y: f32, ink: [f32; 4]) {
    let k = SHELF_FIG_W as f32 / 640.0;
    let Some(&(tex, w, h)) = book.get(base0 + ML_SHELF_FIG) else { return };
    tint(out, tex, x, y, w, h, ink);
    let word = |i: usize| book.get(base0 + ML_SHELF_FIG + 1 + i).copied();
    let put = |out: &mut Vec<Draw>, i: usize, px: f32, py: f32, right: bool| {
        if let Some(f) = word(i) {
            let tx = if right { px - (f.1 as f32 - 8.0) } else { px };
            manual_put(out, f, tx, py, ink);
        }
    };
    put(out, 0, x + 50.0 * k - 3.0, y + 110.0 * k + 4.0, true);
    put(out, 1, x + 570.0 * k + 3.0, y + 180.0 * k + 4.0, false);
    put(out, 2, x + 530.0 * k + 3.0, y + 345.0 * k + 4.0, false);
    if let Some(f) = word(3) {
        let cx = x + 320.0 * k;
        manual_put(out, f, cx - (f.1 as f32 - 8.0) / 2.0, y + 452.0 * k + 42.0, ink);
    }
    if let Some(f) = word(4) {
        manual_put(out, f, x + 320.0 * k - (f.1 as f32 - 8.0) / 2.0, y + 397.0 * k * 1.0 + 2.0, ink);
    }
    if let Some(f) = word(5) {
        manual_put(out, f, x + 25.0 * k, y + 456.0 * k, ink);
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

const MANUAL_NUMBERS: [usize; 11] = [2, 3, 4, 5, 6, 7, 12, 13, 14, 15, 18];
/// The contents' rows: (chapter face, sub-page face, page, the main-menu row it is the chapter of).
const MANUAL_ENTRIES: [(Option<usize>, Option<usize>, usize, Option<usize>); 13] = [
    (Some(4), Some(5), 2, Some(0)),
    (None, Some(6), 3, None),
    (None, Some(7), 4, None),
    (Some(8), None, 5, Some(1)),
    (Some(9), None, 6, Some(2)),
    (Some(10), Some(11), 7, Some(3)),
    (None, Some(12), 12, None),
    (Some(13), None, 13, Some(4)),
    (Some(14), None, 14, Some(5)),
    (Some(15), Some(29), 15, Some(6)),
    (None, Some(30), 16, None),
    (None, Some(31), 17, None),
    (Some(16), None, 18, Some(7)),
];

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
/// The SNES booklet's own pair of legs (straight rod), before the crown.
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
/// The RetroAchievements booklet's cover, one before the A.
const TAIL_RA_COVER: usize = 6;
/// ... and its back, one before that.
const TAIL_RA_BACK: usize = 7;

/// The cover (Roy 18-nov): black print that is not quite black on paper that has been
/// opened often, the logo running up the paper band at the spine. Made by
/// tools/booklet_cover.py at the paper's size.
const COVER_PNG: &[u8] = include_bytes!("../../../assets/booklet_cover.png");

/// The RetroAchievements booklet's cover: the same cover with its title in italic caps in the
/// middle (tools/booklet_cover.py assets/ra_cover.png "RETROACHIEVEMENTS|COLLECTION BOOKLET").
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

/// A face counted from the end of the booklet's faces.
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

/// The game booklet's chapter of a row: the row of the first page it hangs under. None on the
/// first page itself, which is the game booklet's contents.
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
/// booklet's Instructions chapter numbers its pages from this.
pub fn set_manual_spreads(n: usize) {
    MANUAL.with(|m| m.set(n));
}

pub fn manual_spreads() -> usize {
    MANUAL.with(|m| m.get())
}

/// How many chapters the game booklet has.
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

/// The thumb tabs down the right edge: the console booklet's chapters, or the game booklet's
/// own with the appendix's A after them. (label, chapter)
fn thumb_set(over_game: bool) -> Vec<(String, usize, f32, f32)> {
    if over_game {
        // In step with the first page (Roy 19-nov): a long A as tall as the achievements box,
        // then 1, 2, 3 beside their rows.
        let mut v = vec![("A".to_string(), APPENDIX, 0.0, BOX_H - 2.0)];
        let below = BOX_H + 8.0;
        v.extend((1..=game_chapters()).map(|c| (c.to_string(), c, below + (THUMB_H + THUMB_GAP) * (c - 1) as f32, THUMB_H)));
        v
    } else {
        (1..=CHAPTERS).map(|c| (c.to_string(), c, (THUMB_H + THUMB_GAP) * (c - 1) as f32, THUMB_H)).collect()
    }
}

/// The chapter a page belongs to: the contents row it hangs under, counted from 1; in game
/// the game booklet's own. None on the contents and the power menu.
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
// Section numbers (Roy 16-nov): every row carries its whole path, as a booklet numbers its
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

/// The rows hidden in the menu drawn last, for pages drawn elsewhere to number alike.
fn remember_hidden(hidden: &[QuickRow]) {
    HIDDEN.with(|h| {
        let mut h = h.borrow_mut();
        if h.as_slice() != hidden {
            *h = hidden.to_vec();
        }
    });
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

/// A number as it is printed: a chapter with its dot ("3."), a section without ("3.1").
pub fn shown_number(path: &str) -> String {
    if path.contains('.') {
        path.to_string()
    } else {
        format!("{path}.")
    }
}

/// The number before a page's title: the row that opened it, or the chapter for a tab page.
fn page_path(row: QuickRow, hidden: &[QuickRow]) -> Option<String> {
    if row.tabs(hidden).is_some() {
        return chapter(row, hidden).map(chapter_text);
    }
    let parent = if in_game(hidden) { row.parent_in_game() } else { row.parent() };
    match parent {
        Some(p) => row_path(p, hidden),
        None => chapter(row, hidden).map(chapter_text),
    }
}

// ---------------------------------------------------------------------------------------------
// Page numbers (Roy 16-nov): the foot counts the booklet's pages as printed, in the order of
// the section numbers: the contents is page 1, every tab and every page a row opens is a page
// of its own, a page that runs over more screens (Buttons) one page per screen. Pop-ups (the
// keyboard, a question) carry none.

/// Every page of the booklet in order, by its section number ("0" is the contents); a page
/// over more screens is listed once per screen.
fn booklet_pages(hidden: &[QuickRow]) -> Vec<String> {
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
    // In game the booklet is the game's own: its first page, then its chapters in order; the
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
        let pages = booklet_pages(&h.borrow());
        let mut p = path.to_string();
        loop {
            if let Some(i) = pages.iter().position(|x| *x == p) {
                return Some(i + 1 + sheet);
            }
            p = p.rsplit_once('.')?.0.to_string();
        }
    })
}

/// The page number at the foot of a menu page.
fn quick_page_number(row: QuickRow, hidden: &[QuickRow]) -> Option<usize> {
    let page = row.page();
    if page == QuickRow::POWER {
        return None;
    }
    if page == QuickRow::MAIN || page == QuickRow::PLAY {
        return Some(1);
    }
    if page == QuickRow::NET_DETAILS {
        return Some(8);
    }
    match (row.tabs(hidden), in_game(hidden)) {
        (Some((1, t)), false) => return Some(MANUAL_LIST_HEADS[t].1),
        (Some((2, t)), false) => return Some(MANUAL_LIST_HEADS[3 + t].1),
        _ => {}
    }
    let path = match row.tabs(hidden) {
        Some((_, t)) => format!("{}.{}", chapter(row, hidden)?, t + 1),
        None => page_path(row, hidden)?,
    };
    if path == "A" || path.starts_with("A.") {
        return Some(APPENDIX_PAGES + 1);
    }
    let pages = booklet_pages(hidden);
    pages.iter().position(|x| *x == path).map(|i| i + 1)
}

/// A page number as printed: the achievements booklet's (the appendix) are plain 1, 2, 3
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

/// The in-game first page: half a booklet over the game.
fn half(row: QuickRow) -> bool {
    row.page() == QuickRow::PLAY || row.page() == QuickRow::PLAY_SCREEN
}

/// The in-game Screen page: the booklet drops low so the game shows above it, undimmed, while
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

/// The half booklet's rows (the achievements box apart), and its parts from the bottom up:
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
    // The top of the full-screen booklet, only partly in view (Roy 16-nov): header rule,
    // first row and thumb tabs sit as far under the paper's edge as on a full page, with the
    // full page's row pitch. The paper rises as far as its rows need, and a little more so the
    // screen's bottom edge falls exactly under a thumb tab, never through one.
    let boxed = if reveal(row) { 0.0 } else { BOX_H + 8.0 };
    // In game the booklet is the very same booklet as on the shelf, the whole page (Roy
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

/// A page number in the thin digits, ending at `right`.
fn draw_thin(out: &mut Vec<Draw>, book: &[(TexId, u32, u32)], s: &str, right: f32, y: f32, colour: [f32; 4]) -> f32 {
    let faces: Vec<_> = s
        .chars()
        .filter_map(|ch| match ch {
            '0'..='9' => book.get(BOOK_THIN + ch as usize - '0' as usize),
            'A' => book.get(BOOK_THIN + 10),
            _ => None,
        })
        .collect();
    let total: f32 = faces.iter().map(|f| f.1 as f32 - 4.0).sum();
    let mut pen = right - total;
    for &&(tex, w, h) in &faces {
        tint(out, tex, pen - 1.0, y, w, h, colour);
        pen += w as f32 - 4.0;
    }
    total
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

// ---------------------------------------------------------------------------------------------
// The booklet moving (Roy 2026-11-16, "maak het levendig"): pages turn in 170 ms, tabs in
// 120 ms, the booklet comes up over the game in 180 ms with a little spring and drops low for
// the Screen page, and the selection block glides from row to row.

/// Slower than first tried (Roy 16-nov and 17-nov: too fast to follow). A turn is a whole
/// leaf flipping over its spine, thumb tabs and all.
const TURN_MS: f32 = 520.0;
const FLAT_TURN_MS: f32 = 700.0;
/// The GB/GBC/GBA/NES reader leaf: the roll in view keeps its 434 ms, the swing behind is cut.
const SWING_TURN_MS: f32 = 460.0;
const TAB_MS: f32 = 420.0;
const PAPER_MS: f32 = 620.0;
/// The roll the leaf turns round, at its widest.
const ROLL_R: f32 = 46.0;
/// The booklet coming in: its slide, how far right it starts, and its cover opening.
const ENTER_MS: f32 = 560.0;
const ENTER_X: f32 = 400.0;
/// It comes in at a slant and swings straight, overshooting a touch the other way, a little
/// after the slide (Roy 18-nov: playful, turning in naturally, not stiff).
const TILT: f32 = -0.22;
const TILT_MS: f32 = 780.0;
/// The closed cover shows a moment before it opens (Roy 20-nov: a little longer).
const COVER_AFTER: u64 = 320;
/// Put away: how long it falls, how far it leans left (radians) and drifts left.
const CLOSE_MS: f32 = 340.0;
const CLOSE_VEIL_MS: f32 = 520.0;
/// Put away for good: it shuts (the page turns back to the cover) while it drops.
const CLOSE_SHUT_MS: f32 = 460.0;
const SHUT_TURN_MS: f32 = 340.0;
/// The quick turn to an explain page before the drop to a screen of its own.
pub const FAST_TURN_MS: f32 = 240.0;
const CLOSE_TILT: f32 = -0.06;
const CLOSE_X: f32 = 24.0;
const COVER_MS: f32 = 960.0;
/// To and from a screen of its own (Screen settings, Save States, Screen Calibration; Roy
/// 21-nov: the focus pull must show on the booklet): one thing after the other. Going: the
/// booklet blurs while it drops, then the screen comes sharp. Coming back: the screen goes
/// soft, then the booklet rises, soft, and comes sharp.
const SLOW_DROP_MS: f32 = 680.0;
/// The screen goes soft first (also the wait before the booklet rises).
pub const SLOW_LEAD: u64 = 80;
/// How soft the booklet is, at most, while it moves.
const SLOW_BLUR: f32 = 0.7;
const BAR_MS: f32 = 150.0;
const TURN_PX: f32 = 64.0;
const TAB_PX: f32 = 32.0;
/// How long the veil over a game fades in before the booklet starts to rise.
const GAME_VEIL_LEAD: u64 = 160;
/// The veil over a game: black, see-through, the clock and battery on it.
pub const GAME_VEIL: f32 = 0.6;
pub const GAME_VEIL_MS: f32 = 200.0;

struct Anim {
    seen: Option<u64>,
    /// The frame it was last drawn in (book_frame).
    seen_frame: u64,
    over_game: bool,
    page: usize,
    depth: usize,
    tab: Option<(usize, usize)>,
    turn_at: Option<u64>,
    turn_ms: f32,
    turn_px: f32,
    paper_from: f32,
    paper_to: f32,
    dim_from: f32,
    dim_to: f32,
    paper_at: Option<u64>,
    bar_from: f32,
    bar_to: f32,
    bar_at: Option<u64>,
    bar_h_from: f32,
    bar_h_to: f32,
    bar_h_at: Option<u64>,
    jump: bool,
    /// The cover is on the leaf being turned: the booklet opening as it comes in.
    cover: bool,
    /// ...and it is the game's own cover, not the console booklet's.
    game_cover: bool,
    /// Coming in from the bottom right (until the paper is sent elsewhere).
    entering: bool,
    /// Where the booklet lies this frame, sideways, as it slides in.
    paper_x: f32,
    /// The page as drawn last frame, and the page being turned away (or back over).
    last: Vec<Draw>,
    leaving: Vec<Draw>,
    /// 0 a spread or page, 1 the narrow cover, 2 the narrow back (SNES reader).
    last_kind: u8,
    /// Whether the page drawn last, and the page turned away from, show the staples.
    last_staples: bool,
    leaving_staples: bool,
    leaving_kind: u8,
    /// Put away: it is falling off the screen, and comes in fresh when opened again.
    closing: bool,
    /// Coming back from a page of its own (Screen Calibration): up from below, already open.
    skip_cover: bool,
    /// Coming back up the way it dropped (no cover): straight up, leaning a touch left.
    rising: bool,
    /// It dropped away to a screen of its own, and comes back up the slow way (soft first).
    slow_out: bool,
    slow_in: bool,
    /// The next page turn is quick (the explain page of a screen of its own, on the way down).
    fast_turn: bool,
    /// Where the paper lay (sideways, up) this frame, and as the last page and the page being
    /// turned away were drawn: the page turned away follows the paper if it moves meanwhile.
    paper_y: f32,
    last_pos: (f32, f32),
    leaving_pos: (f32, f32),
}

thread_local! {
    /// The Instructions reader is drawing (v1.3.3): the booklet opens shut on its cover and stays
    /// there until the reader turns the page.
    static READER: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub fn set_reader(on: bool) {
    READER.with(|r| r.set(on));
}

thread_local! {
    /// The next turn goes forward whatever the page depths say (the last page turns over to the
    /// cover, Roy 21-nov), and the picture on the turning leaf's back (the booklet's back).
    static FORCE_FORWARD: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static FORCE_BACK: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static WRAP_REV: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static LEAF_BACK: std::cell::Cell<Option<TexId>> = const { std::cell::Cell::new(None) };
}

thread_local! {
    /// The reader's pages lie as spreads (the SNES's upright ones) and do not turn: they cross-fade.
    static FLAT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

thread_local! {
    /// The booklet as a whole turns round (last spread to the cover).
    static FLAT_WRAP: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

thread_local! {
    /// How much narrower the reader's paper is on each side: the PlayStation's square booklet
    /// (Roy 28-nov: the Game Boy's, less wide). 0 for every other console.
    static INSET: std::cell::Cell<f32> = const { std::cell::Cell::new(0.0) };
}

/// The PlayStation's manual is square: its paper as wide as it is tall.
pub const SQUARE_INSET: f32 = ((PAPER_R - PAPER_L) - (PAPER_B - PAPER_T)) / 2.0;

/// Narrows the reader's paper by `inset` on each side (0: full width).
pub fn set_book_inset(inset: f32) {
    INSET.with(|i| i.set(inset));
}

fn book_inset() -> f32 {
    if READER.with(|r| r.get()) { INSET.with(|i| i.get()) } else { 0.0 }
}

thread_local! {
    /// The page being drawn is the SNES booklet's cover (1) or back (2), one page wide.
    static NARROW: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
}

pub fn set_reader_narrow(kind: u8) {
    NARROW.with(|n| n.set(kind));
}

pub fn set_reader_flat(on: bool, wrap: bool) {
    FLAT.with(|f| f.set(on));
    FLAT_WRAP.with(|f| f.set(on && wrap));
}

pub fn book_force_back() {
    FORCE_BACK.with(|f| f.set(true));
}

/// The wrap between cover and back runs from the cover to the back.
pub fn set_reader_wrap_rev(on: bool) {
    WRAP_REV.with(|f| f.set(on));
}

pub fn book_force_forward() {
    FORCE_FORWARD.with(|f| f.set(true));
}

/// The achievements booklet's black back as a texture, for the leaf that turns from its last page.
pub fn ra_back_tex() -> Option<TexId> {
    with_book(|b| book_tail(b, TAIL_RA_BACK).map(|f| f.0))
}

pub fn set_leaf_back(tex: Option<TexId>) {
    LEAF_BACK.with(|b| b.set(tex));
}

thread_local! {
    static ANIM: std::cell::RefCell<Anim> = const { std::cell::RefCell::new(Anim {
        seen: None,
        seen_frame: 0,
        over_game: false,
        page: 0,
        depth: 0,
        tab: None,
        turn_at: None,
        turn_ms: TURN_MS,
        turn_px: 0.0,
        paper_from: 0.0,
        paper_to: 0.0,
        dim_from: 0.0,
        dim_to: 0.0,
        paper_at: None,
        bar_from: 0.0,
        bar_to: 0.0,
        bar_at: None,
        bar_h_from: 0.0,
        bar_h_to: 0.0,
        bar_h_at: None,
        jump: true,
        cover: false,
        game_cover: false,
        entering: false,
        paper_x: 0.0,
        last: Vec::new(),
        leaving: Vec::new(),
        last_kind: 0,
        last_staples: true,
        leaving_staples: true,
        leaving_kind: 0,
        closing: false,
        skip_cover: false,
        rising: false,
        slow_out: false,
        slow_in: false,
        fast_turn: false,
        paper_y: 0.0,
        last_pos: (0.0, 0.0),
        leaving_pos: (0.0, 0.0),
    }) };
}

#[derive(Copy, Clone)]
struct Motion {
    /// Where the paper's top edge is now.
    paper_y: f32,
    /// How far right of its place the booklet lies (only while it slides in).
    paper_x: f32,
    /// The booklet's slant while it swings in (radians, 0 at rest).
    tilt: f32,
    /// The game's dimming above the paper.
    dim: f32,
    /// The page's words, sliding in and coming up.
    turn_x: f32,
    turn_alpha: f32,
    turning: bool,
}

fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// Gentler than `ease_out`: the paper is seen travelling, not only arriving (Roy 16-nov).
fn ease_soft(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(2)
}

/// Out with a small overshoot, as a spring settles.
fn spring(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let (c1, c3) = (1.1f32, 2.1f32);
    1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
}

/// How deep a row's page lies in the in-game booklet (for pages turned in after it).
pub fn book_depth(row: QuickRow) -> usize {
    depth(row)
}

fn depth(row: QuickRow) -> usize {
    let mut d = 0;
    let mut r = row;
    while let Some(p) = r.parent_in_game() {
        d += 1;
        r = p;
        if d > 8 {
            break;
        }
    }
    d
}

fn since_ms(at: Option<u64>, now: u64) -> f32 {
    at.map_or(f32::INFINITY, |a| now.saturating_sub(a) as f32)
}

fn motion(menu: &QuickMenu<'_>, paper_top: f32) -> Motion {
    let dim_to = match (menu.over_game, reveal(menu.row), half(menu.row)) {
        (true, false, true) => 0.0,
        _ => 0.0,
    };
    let page = menu.row.page().as_ptr() as usize;
    let tab = menu.row.tabs(menu.hidden);
    motion_for(page, tab, depth(menu.row), menu.over_game, dim_to, paper_top, menu.now)
}

#[allow(clippy::too_many_arguments)]
fn motion_for(
    page: usize,
    tab: Option<(usize, usize)>,
    deep: usize,
    over_game: bool,
    dim_to: f32,
    paper_top: f32,
    now: u64,
) -> Motion {
    struct Menu {
        over_game: bool,
    }
    let menu = Menu { over_game };
    // The game booklet lies under the status bar (Roy 19-nov): the clock and the battery stay
    // in view over the game, so its paper comes down by the bar's height less its own margin.
    let paper_top = if over_game && paper_top < 0.5 { GAME_DROP.max(paper_top) } else { paper_top };
    ANIM.with(|a| {
        let mut a = a.borrow_mut();
        // (a long frame, as after GRAVY Manager fills the shelves afresh, is not a booklet
        // opened again: no cover then, Roy 22-nov)
        let keep = (BOOK_KEEP.with(|k| k.take()) && a.seen.is_some_and(|t| now.saturating_sub(t) < 5000) || book_woke() && a.seen.is_some()) && !a.closing;
        let fresh = !keep
            && (a.seen.is_none_or(|t| away(&a, t, now))
                || a.over_game != menu.over_game
                || a.closing);
        a.closing = false;
        let paper_ms = since_ms(a.paper_at, now);
        let paper_now = a.paper_from + (a.paper_to - a.paper_from) * ease_soft(paper_ms / PAPER_MS);
        let dim_now = a.dim_from + (a.dim_to - a.dim_from) * ease_out(paper_ms / PAPER_MS);
        a.jump = false;
        if fresh {
            // Opened: the booklet is brought up from below and laid on the screen (Roy 16-nov:
            // the held booklet should be felt), over a game as over the shelf.
            a.paper_from = OUT_H as f32;
            a.paper_to = paper_top;
            a.dim_from = 0.0;
            a.dim_to = dim_to;
            // Over a game the dark veil with the clock fades in first, then the booklet comes
            // up (Roy 16-nov).
            // Back from a screen of its own: that goes soft first, then the booklet rises.
            a.slow_in = a.slow_out;
            a.slow_out = false;
            let start = now
                + if a.slow_in {
                    SLOW_LEAD
                } else if menu.over_game {
                    GAME_VEIL_LEAD
                } else {
                    0
                };
            a.paper_at = Some(start);
            // Roy 18-nov: it slides in from the bottom right with a spring, as the carts move,
            // closed, and its cover opens while it comes.
            a.turn_at = Some(start + COVER_AFTER);
            a.turn_ms = COVER_MS;
            a.turn_px = TURN_PX;
            // Over a game the booklet opens from the game's own cover, each time it is opened
            // (Roy 20-nov); without one it is long open: no cover.
            let own = menu.over_game && game_cover_unseen().is_some();
            let reader = READER.with(|r| r.get());
            a.cover = !reader && !a.skip_cover && !a.slow_in && (!menu.over_game || own);
            a.game_cover = (a.cover || reader) && own;
            if a.game_cover {
                game_cover_seen();
            }
            a.entering = true;
            a.leaving = if reader || a.skip_cover || a.slow_in { Vec::new() } else { vec![Draw::Game] };
            // Back from a screen of its own it rises the way it dropped.
            a.rising = a.skip_cover || a.slow_in;
            a.skip_cover = false;
            a.jump = true;
        } else if a.page != page {
            a.cover = false;
            a.leaving_kind = a.last_kind;
            a.leaving_staples = a.last_staples;
            a.leaving = std::mem::take(&mut a.last);
            a.leaving_pos = a.last_pos;
            let same_group = matches!((a.tab, tab), (Some((g0, _)), Some((g1, _))) if g0 == g1);
            match (same_group, a.tab, tab) {
                (true, Some((_, t0)), Some((_, t1))) => {
                    a.turn_ms = TAB_MS;
                    a.turn_px = if t1 > t0 { TAB_PX } else { -TAB_PX };
                }
                _ => {
                    a.turn_ms = if std::mem::take(&mut a.fast_turn) {
                        FAST_TURN_MS
                    } else if !FLAT.with(|f| f.get()) {
                        // the part behind the booklet is shorter: nothing of it is seen, so it
                        // must not feel like a stop (Roy 22-nov)
                        SWING_TURN_MS
                    } else if READER.with(|r| r.get()) {
                        // the reader's leaf: a touch longer, so it flows (Roy 21-nov, all booklets)
                        FLAT_TURN_MS
                    } else {
                        TURN_MS
                    };
                    let (fwd, back) = (FORCE_FORWARD.with(|f| f.take()), FORCE_BACK.with(|f| f.take()));
                    a.turn_px = if !back && (deep >= a.depth || fwd) { TURN_PX } else { -TURN_PX };
                }
            }
            a.turn_at = Some(now);
            a.jump = true;
            if (paper_top - a.paper_to).abs() > 0.5 || (dim_to - a.dim_to).abs() > 0.01 {
                a.paper_from = paper_now;
                a.paper_to = paper_top;
                a.dim_from = dim_now;
                a.dim_to = dim_to;
                // First the page turns, then the booklet moves (Roy 18-nov: turning while it
                // dropped to the Screen page went wrong).
                a.paper_at = Some(now + a.turn_ms as u64);
                a.entering = false;
            }
        } else if (paper_top - a.paper_to).abs() > 0.5 {
            // The same page grew or shrank (a row came or went): settle there.
            a.entering = false;
            a.paper_from = paper_now;
            a.paper_to = paper_top;
            a.paper_at = Some(now);
        }
        a.seen = Some(now);
        a.seen_frame = FRAME.with(|f| f.get());
        a.over_game = menu.over_game;
        a.page = page;
        a.depth = deep;
        a.tab = tab;
        let paper_ms = since_ms(a.paper_at, now);
        let (paper_y, paper_x) = if a.entering {
            // coming in: from low on the right, overshooting a little and settling
            let k = 1.0 - spring(paper_ms / ENTER_MS);
            let x = if a.rising { -CLOSE_X * k } else { ENTER_X * k };
            (a.paper_to + (a.paper_from - a.paper_to) * k, x)
        } else {
            (a.paper_from + (a.paper_to - a.paper_from) * ease_soft(paper_ms / PAPER_MS), 0.0)
        };
        a.paper_x = paper_x;
        a.paper_y = paper_y;
        let tilt = if a.entering && a.rising {
            CLOSE_TILT * (1.0 - spring(paper_ms / ENTER_MS))
        } else if a.entering && (a.cover || READER.with(|r| r.get())) {
            let t = (paper_ms / TILT_MS).clamp(0.0, 1.0);
            if t >= 1.0 { 0.0 } else { TILT * (-3.0 * t).exp() * (1.6 * std::f32::consts::PI * t).cos() * (1.0 - t * t * t) }
        } else {
            0.0
        };
        let dim = a.dim_from + (a.dim_to - a.dim_from) * ease_out(paper_ms / PAPER_MS);
        let turn_t = (since_ms(a.turn_at, now) / a.turn_ms).min(1.0);
        // The words no longer slide: the whole leaf turns (`page_turn`).
        Motion {
            paper_y,
            paper_x,
            tilt,
            dim,
            turn_x: 0.0,
            turn_alpha: 1.0,
            turning: a.jump || turn_t < 1.0,
        }
    })
}

/// The selection block's top: it glides to a new row, and jumps when the page changed.
fn glide(y: f32, jump: bool, now: u64) -> f32 {
    glide_box(y, BOOK_PITCH, jump, now).0
}

/// The selection block's top and height: it glides to a new row and grows or shrinks to it,
/// so the achievements box is chosen as any row is (Roy 18-nov).
fn glide_box(y: f32, h: f32, jump: bool, now: u64) -> (f32, f32) {
    if GHOST.with(|g| g.get()) {
        return (y.round(), h);
    }
    let top = glide_top(y, jump, now);
    ANIM.with(|a| {
        let mut a = a.borrow_mut();
        if jump {
            a.bar_h_from = h;
            a.bar_h_to = h;
            a.bar_h_at = None;
            return (top, h);
        }
        if (h - a.bar_h_to).abs() > 0.5 {
            let t = since_ms(a.bar_h_at, now) / BAR_MS;
            let cur = a.bar_h_from + (a.bar_h_to - a.bar_h_from) * spring(t);
            a.bar_h_from = cur;
            a.bar_h_to = h;
            a.bar_h_at = Some(now);
        }
        let t = since_ms(a.bar_h_at, now) / BAR_MS;
        (top, (a.bar_h_from + (a.bar_h_to - a.bar_h_from) * spring(t)).round())
    })
}

fn glide_top(y: f32, jump: bool, now: u64) -> f32 {
    if GHOST.with(|g| g.get()) {
        return y.round();
    }
    ANIM.with(|a| {
        let mut a = a.borrow_mut();
        if jump {
            a.bar_from = y;
            a.bar_to = y;
            a.bar_at = None;
            return y;
        }
        if (y - a.bar_to).abs() > 0.5 {
            let t = since_ms(a.bar_at, now) / BAR_MS;
            let cur = a.bar_from + (a.bar_to - a.bar_from) * spring(t);
            a.bar_from = cur;
            a.bar_to = y;
            a.bar_at = Some(now);
        }
        let t = since_ms(a.bar_at, now) / BAR_MS;
        (a.bar_from + (a.bar_to - a.bar_from) * spring(t)).round()
    })
}

thread_local! {
    /// Each check box's state as last drawn, when it last changed, and when it was last seen.
    static CHECKS: std::cell::RefCell<std::collections::HashMap<usize, (bool, u64, u64)>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
}
const CHECK_MS: f32 = 260.0;

/// A check box at `x`, centred on `mid` (Roy 18-nov: the tick may move): switched on, the
/// tick is written in from left to right while the box gives a small spring; switched off,
/// the tick fades out. A box not drawn a moment ago just shows how it is.
#[allow(clippy::too_many_arguments)]
fn check_box(out: &mut Vec<Draw>, key: usize, on: bool, faces: [(TexId, u32, u32); 2], x: f32, mid: f32, colour: [f32; 4], now: u64) {
    let ghost = GHOST.with(|g| g.get());
    let changed = if ghost { 0 } else { CHECKS.with(|c| {
        let mut c = c.borrow_mut();
        let e = c.entry(key).or_insert((on, 0, now));
        let fresh = now.saturating_sub(e.2) > 300;
        if e.0 != on && !fresh {
            e.1 = now;
        }
        e.0 = on;
        e.2 = now;
        e.1
    }) };
    let t = if ghost { 1.0 } else { (now.saturating_sub(changed) as f32 / CHECK_MS).clamp(0.0, 1.0) };
    let (off, tick) = (faces[0], faces[1]);
    let (w, h) = (off.1 as f32, off.2 as f32);
    // the box springs a little bigger and settles
    let pop = if t < 1.0 { 1.0 + 0.18 * (std::f32::consts::PI * t).sin() * (1.0 - t) } else { 1.0 };
    let (pw, ph) = (w * pop, h * pop);
    let (bx, by) = (x + (w - pw) / 2.0, mid - ph / 2.0);
    out.push(Draw::Tint { x: bx.round(), y: by.round(), w: pw.round(), h: ph.round(), tex: off.0, colour });
    if on {
        // written in: the tick's face revealed from the left
        let k = if t < 1.0 { (t / 0.8).min(1.0) } else { 1.0 };
        let k = 1.0 - (1.0 - k).powi(2);
        if k > 0.0 {
            out.push(Draw::Slice { x: bx.round(), y: by.round(), w: (pw * k).round().max(1.0), h: ph.round(), tex: tick.0, colour, uv: [0.0, 0.0, k, 1.0], flat: false, slant: [0.0, 0.0] });
        }
    } else if t < 1.0 {
        out.push(Draw::Tint { x: bx.round(), y: by.round(), w: pw.round(), h: ph.round(), tex: tick.0, colour: fade(colour, 1.0 - t) });
    }
}

/// The booklet comes back from a page of its own: next time it is opened, no cover.
/// The game cover's pixels, read from the card.
/// Where a scan's own staple holes lie near its stapled (left) edge, as a shift (x, y) from
/// where the staples are drawn: a scan is cut differently each time, and the staples should
/// sit in its holes (Roy 5-dec). None when no pair of holes is found.
pub fn staple_holes(rgba: &[u8], w: u32, h: u32, staples: u8) -> Option<(f32, f32)> {
    let (w, h) = (w as usize, h as usize);
    if w < 40 || h < 200 || rgba.len() < w * h * 4 {
        return None;
    }
    let len = 62usize;
    let strip = 16usize;
    let luma = |x: usize, y: usize| {
        let i = (y * w + x) * 4;
        (rgba[i] as f32 * 0.3 + rgba[i + 1] as f32 * 0.59 + rgba[i + 2] as f32 * 0.11) as i32
    };
    // how much darker each row of the strip is than the paper around it
    let mut dark = vec![0i32; h];
    for (y, d) in dark.iter_mut().enumerate() {
        let mut row: Vec<i32> = (0..strip).map(|x| luma(x, y)).collect();
        row.sort_unstable();
        let paper = row[strip * 3 / 4];
        *d = (paper - row[0]).max(0);
    }
    let rows: &[f32] = if staples >= 2 { &[0.25, 0.75] } else { &[0.5] };
    let mut found: Vec<(i32, f32)> = Vec::new();
    for c in rows {
        let top = (h as f32 * c - len as f32 / 2.0).round() as i32;
        let mut best: Option<(i32, i32)> = None;
        for dy in -24i32..=24 {
            let (a, b) = (top + dy, top + dy + len as i32);
            if a < 2 || b as usize + 2 >= h {
                continue;
            }
            let hole = |y: i32| (-2..=2).map(|k| dark[(y + k) as usize]).max().unwrap_or(0);
            let (ha, hb) = (hole(a), hole(b));
            // both holes clearly dark, and darker than the paper between them
            let between = (a + 8..b - 8).map(|y| dark[y as usize]).sum::<i32>() / (len as i32 - 16);
            let score = ha.min(hb) - between;
            if ha >= 40 && hb >= 40 && score >= 30 && best.is_none_or(|(_, s)| score > s) {
                best = Some((dy, score));
            }
        }
        let (dy, _) = best?;
        // the holes' column: the darkest in the strip at the top hole
        let y = (top + dy) as usize;
        let mut col = (0usize, i32::MAX);
        for x in 0..strip {
            let v = (y.saturating_sub(2)..=(y + 2).min(h - 1)).map(|yy| luma(x, yy)).min().unwrap_or(255);
            if v < col.1 {
                col = (x, v);
            }
        }
        found.push((dy, col.0 as f32));
    }
    let n = found.len() as f32;
    let dy = found.iter().map(|f| f.0 as f32).sum::<f32>() / n;
    let hx = found.iter().map(|f| f.1).sum::<f32>() / n;
    // the staple's wire is drawn about 1.5 px in from the paper's edge
    Some(((hx - 1.5).round().clamp(0.0, 6.0), dy.round()))
}

thread_local! {
    /// The open page's staple shift (see staple_holes).
    static STAPLE_SHIFT: std::cell::Cell<(f32, f32)> = const { std::cell::Cell::new((0.0, 0.0)) };
}

pub fn set_staple_shift(dx: f32, dy: f32) {
    STAPLE_SHIFT.with(|s| s.set((dx, dy)));
}

pub fn game_cover_face(path: &std::path::Path) -> Option<UndoFace> {
    let bytes = std::fs::read(path).ok()?;
    let (rgba, w, h) = crate::art::decode_png_bytes(&bytes)?;
    Some(UndoFace { rgba, w, h })
}

/// The next page turn is quick.
pub fn book_fast_turn() {
    ANIM.with(|a| a.borrow_mut().fast_turn = true);
}

pub fn book_skip_cover() {
    ANIM.with(|a| a.borrow_mut().skip_cover = true);
}

/// The booklet put away (Roy 19-nov): the last page drawn drops off the bottom of the screen,
/// leaning a touch to the left, with the smallest lift first. Called every frame; it draws only
/// in the frames after the booklet stopped being drawn.
/// `focus`: what lies under the booklet comes into focus as it drops, as over a game
/// (Screen Calibration's picture).
pub fn book_closing(out: &mut Vec<Draw>, now: u64, canvas_w: f32, focus: bool, slow: bool, stay_open: bool) {
    ANIM.with(|a| {
        let mut a = a.borrow_mut();
        let Some(seen) = a.seen else { return };
        if a.last.is_empty() || now <= seen {
            // Only a drop to a screen of its own stays "slow" until the booklet is back.
            a.slow_out = a.slow_out && slow;
            return;
        }
        a.closing = true;
        a.slow_out = slow;
        let ms = (now - seen) as f32;
        // Put away for good, the booklet shuts as it drops (Roy 21-nov); it stays open to a
        // screen of its own and at the instructions.
        let shut = !slow && !stay_open;
        let t = ms / if slow { SLOW_DROP_MS } else if shut { CLOSE_SHUT_MS } else { CLOSE_MS };
        let soft = |x: f32| {
            let x = x.clamp(0.0, 1.0);
            x * x * (3.0 - 2.0 * x)
        };
        // Slow: the booklet goes soft while it drops (what lies under it stays as soft, the two
        // together), and only when it is gone does the screen come sharp. Quick: the focus
        // is pulled at once, as a camera pulls focus from the booklet to the game (Roy 19-nov).
        let (veil, book_soft) = if slow {
            // The camera pulls focus from the booklet to the screen: the booklet is sharp and the
            // screen soft at first, half way both are half soft, at the end the screen is sharp
            // and the booklet soft (Roy 21-nov: one is always out of focus when the other is in).
            let f = soft((t - 0.25) / 0.55);
            (if t < 1.0 { 1.0 - f } else { 0.0 }, if t < 1.0 { SLOW_BLUR * f } else { 0.0 })
        } else {
            let v = 1.0 - ms / CLOSE_VEIL_MS;
            (soft(v), 0.0)
        };
        let live = if slow { ms < SLOW_DROP_MS } else { veil > 0.0 };
        if (a.over_game || focus) && live {
            out.push(Draw::Blur { amount: veil });
        }
        if t >= 1.0 {
            if !live {
                a.last.clear();
                a.leaving.clear();
            }
            return;
        }
        let k = 1.15 * t * t - 0.15 * t;
        let mut page = a.last.clone();
        // Dropping to a screen of its own, the explain page is still being turned in: the turn
        // goes on while the booklet falls, one movement (Roy 21-nov).
        if slow && !a.leaving.is_empty() && since_ms(a.turn_at, now) < a.turn_ms {
            let last = page.clone();
            page = page_turn_in(&mut a, last.clone(), now);
            a.last = last;
        }
        // (shut from the cover itself, there is nothing to fold over)
        // (the SNES booklet has no cover of ours to fold over at all: it goes as it lies)
        // (the achievements booklet has a cover of its own, never the manual's: no fold over it)
        let ra_book = a.page == 0x9fff || a.page == 0x9ffe || (0xa000..0xb000).contains(&a.page);
        let on_cover = ra_book || a.page == 0xb00b_ffff || a.page == 0xb00b_fffe || (READER.with(|r| r.get()) || a.page & 0xffff_0000 == 0xb00b_0000 || a.page & 0xffff_0000 == 0xb00c_0000) && FLAT.with(|f| f.get())
            // (nor one with no cover of its own fetched: it would fold over blank and grey)
            || (a.page & 0xffff_0000 == 0xb00b_0000 || a.page & 0xffff_0000 == 0xb00c_0000) && game_cover_unseen().is_none();
        if shut && !on_cover && ms < SHUT_TURN_MS {
            // The cover, folded round behind the booklet, comes back over the spine and lands on
            // the page (Roy 21-nov: the page rolling off a cover underneath works nowhere), then
            // the closed booklet drops.
            let (last, game_cover) = (a.last.clone(), a.game_cover);
            a.turn_at = Some(seen);
            a.turn_ms = SHUT_TURN_MS;
            a.turn_px = -TURN_PX;
            a.cover = false;
            a.leaving = last.clone();
            a.leaving_pos = a.last_pos;
            let closed = cover_of(&last, game_cover);
            if !closed.is_empty() {
                page = page_turn_in(&mut a, closed, now);
            }
            a.last = last;
        } else if shut && !on_cover {
            let closed = cover_of(&page, a.game_cover);
            if !closed.is_empty() {
                page = closed;
            }
        }
        let top = a.paper_to;
        let dy = (OUT_H as f32 - top + 40.0) * k;
        shift(&mut page, -CLOSE_X * k.max(0.0), dy, 1.0);
        tilted(out, page, CLOSE_TILT * t * t, canvas_w * 0.5 - CLOSE_X * k.max(0.0), (top + OUT_H as f32) * 0.5 + dy);
        if book_soft > 0.0 && (a.over_game || focus) {
            out.push(Draw::Blur { amount: book_soft });
        }
    })
}

/// How soft the booklet is now while it rises back from a screen of its own (0 sharp). The
/// screen under it is drawn that much less soft, so the two together stay as soft as it was.
pub fn book_slow_blur(now: u64) -> f32 {
    ANIM.with(|a| {
        let a = a.borrow();
        let Some(at) = a.paper_at.filter(|at| a.slow_in && a.entering && now >= *at) else { return 0.0 };
        let p = ((now - at) as f32 / ENTER_MS).clamp(0.0, 1.0);
        // the focus stays on the screen until the booklet is half in view, then moves to it
        let q = ((p - 0.5) / 0.5).clamp(0.0, 1.0);
        SLOW_BLUR * (1.0 - q * q * (3.0 - 2.0 * q))
    })
}

/// ...and the booklet itself, made soft as long as that lasts.
pub fn book_slow_blur_draw(out: &mut Vec<Draw>, now: u64) {
    let b = book_slow_blur(now);
    if b > 0.0 {
        out.push(Draw::Blur { amount: b });
    }
}

/// The booklet is coming back (or about to) from a screen of its own: the screen goes soft
/// first, the booklet rises after.
pub fn book_slow_in() -> bool {
    ANIM.with(|a| a.borrow().slow_in)
}

/// The booklet's draws, turned by `tilt` about (x, y) while it swings in.
fn tilted(out: &mut Vec<Draw>, page: Vec<Draw>, tilt: f32, x: f32, y: f32) {
    if tilt.abs() < 0.0005 {
        out.extend(page);
        return;
    }
    out.push(Draw::Tilt { turn: tilt, x, y });
    out.extend(page);
    out.push(Draw::Tilt { turn: 0.0, x: 0.0, y: 0.0 });
}

/// Keeps the part of `draws` that lies between x = `lo` and `hi` (art is cut, not squeezed).
fn clip_x(draws: &[Draw], lo: f32, hi: f32) -> Vec<Draw> {
    let mut out = Vec::new();
    for d in draws {
        match d {
            Draw::Rect { x, y, w, h, colour } => {
                let (a, b) = (x.max(lo), (x + w).min(hi));
                if b > a {
                    out.push(Draw::Rect { x: a, y: *y, w: b - a, h: *h, colour: *colour });
                }
            }
            Draw::Tex { x, y, w, h, tex, alpha } => {
                let (a, b) = (x.max(lo), (x + w).min(hi));
                if a == *x && b == x + w {
                    // wholly inside: kept as it is (a leaf bends whole art, not cuts)
                    out.push(d.clone());
                } else if b > a {
                    out.push(Draw::Part { x: a, y: *y, w: b - a, h: *h, tex: *tex, alpha: *alpha, uv: [(a - x) / w, 0.0, (b - a) / w, 1.0] });
                }
            }
            Draw::Part { x, y, w, h, tex, alpha, uv } => {
                let (a, b) = (x.max(lo), (x + w).min(hi));
                if b > a {
                    out.push(Draw::Part { x: a, y: *y, w: b - a, h: *h, tex: *tex, alpha: *alpha, uv: [uv[0] + uv[2] * (a - x) / w, uv[1], uv[2] * (b - a) / w, uv[3]] });
                }
            }
            Draw::Slice { x, y, w, h, tex, colour, uv, flat, slant } => {
                let (a, b) = (x.max(lo), (x + w).min(hi));
                if b > a {
                    out.push(Draw::Slice { x: a, y: *y, w: b - a, h: *h, tex: *tex, colour: *colour, uv: [uv[0] + uv[2] * (a - x) / w, uv[1], uv[2] * (b - a) / w, uv[3]], flat: *flat, slant: *slant });
                }
            }
            Draw::Tint { x, w, .. } | Draw::Shade { x, w, .. } | Draw::Light { x, w, .. } | Draw::Turned { x, w, .. } => {
                let c = x + w / 2.0;
                if c >= lo && c < hi {
                    out.push(d.clone());
                }
            }
            _ => {}
        }
    }
    out
}

/// Squeezes `draws` toward x = `spine` to `k` of their width.
fn scale_x(draws: &mut [Draw], spine: f32, k: f32) {
    for d in draws.iter_mut() {
        match d {
            Draw::Rect { x, w, .. }
            | Draw::Tex { x, w, .. }
            | Draw::Part { x, w, .. }
            | Draw::Slice { x, w, .. }
            | Draw::Tint { x, w, .. }
            | Draw::Shade { x, w, .. }
            | Draw::Light { x, w, .. }
            | Draw::Turned { x, w, .. } => {
                *x = spine + (*x - spine) * k;
                *w *= k;
            }
            _ => {}
        }
    }
}

/// Moves drawn things by (dx, dy) and fades them by `alpha`.
fn shift(draws: &mut [Draw], dx: f32, dy: f32, alpha: f32) {
    if dx == 0.0 && dy == 0.0 && alpha >= 1.0 {
        return;
    }
    let (dx, dy) = (dx.round(), dy.round());
    for d in draws.iter_mut() {
        match d {
            Draw::Rect { x, y, colour, .. }
            | Draw::Tint { x, y, colour, .. }
            | Draw::Shade { x, y, colour, .. }
            | Draw::Slice { x, y, colour, .. }
            | Draw::Dim { x, y, colour, .. }
            | Draw::Mul { x, y, colour, .. } => {
                *x += dx;
                *y += dy;
                colour[3] *= alpha;
            }
            Draw::Tex { x, y, alpha: a, .. }
            | Draw::Part { x, y, alpha: a, .. }
            | Draw::Turned { x, y, alpha: a, .. }
            | Draw::Light { x, y, alpha: a, .. } => {
                *x += dx;
                *y += dy;
                *a *= alpha;
            }
            Draw::Tilt { x, y, .. } => {
                *x += dx;
                *y += dy;
            }
            Draw::Game | Draw::Shot { .. } | Draw::Blur { .. } => {}
        }
    }
}

/// A page turning as a leaf of paper over its spine at the paper's left edge (Roy 17-nov: the
/// thumb tabs are printed on it and go with it, and more playful). Forward, the page just left
/// lifts off the new one and folds away to the spine; back, the page come back to falls open
/// over the one left, with a little bounce as it lands. `page` is everything on the paper this
/// frame; it is kept to be turned away from next.
fn page_turn(page: Vec<Draw>) -> Vec<Draw> {
    ANIM.with(|a| {
        let mut a = a.borrow_mut();
        let now = a.seen.unwrap_or(0);
        page_turn_in(&mut a, page, now)
    })
}

fn page_turn_in(a: &mut Anim, page: Vec<Draw>, now: u64) -> Vec<Draw> {
    {
        a.last = page.clone();
        a.last_kind = NARROW.with(|n| n.get());
        a.last_staples = STAPLES_ON.with(|s| s.get());
        a.last_pos = (a.paper_x, a.paper_y);
        let t = since_ms(a.turn_at, now) / a.turn_ms;
        if a.leaving.is_empty() || !(0.0..1.0).contains(&t) {
            if t >= 1.0 {
                a.leaving.clear();
                a.cover = false;
            }
            return page;
        }
        // Spreads that stay spreads (stapled in the middle, Roy 21-nov): one half turns over the
        // middle and the book does not move on.
        let mut split: Option<f32> = None;
        let mut preset: Option<(Vec<Draw>, Vec<Draw>, Option<TexId>)> = None;
        // The spread's fold shade and staples (x, top, bottom, alpha): taken off the pages and
        // laid over the whole turn once, so they neither roll along with the leaf nor pop back
        // as it lands (Roy 21-nov: the shadows flickered, the staples went).
        let mut hinge: Option<(f32, f32, f32, f32)> = None;
        // the back's staples, seen from outside as the back comes round (Roy 22-nov: they went)
        let mut back_crown: Option<(f32, f32, f32, f32)> = None;
        // the cover opening: its staples are the crown on its outside until the leaf lifts off
        let mut cover_hinge = false;
        // whether the page turned to has the staples at this hinge (not the cover or the back,
        // which carry their own)
        let mut hinge_after = true;
        // (the shadow draws, whether they lie left of the hinge, the hinge)
        let mut side_shadow: Option<(Vec<Draw>, bool, f32)> = None;
        let strip_fold = |v: Vec<Draw>, at: f32| -> Vec<Draw> {
            v.into_iter().filter(|d| !matches!(d, Draw::Rect { x, w, .. } if *w <= 3.5 && (*x - at).abs() < 50.0) && !is_staple_draw(d)).collect()
        };
        let ys = |v: &[Draw]| {
            v.iter().fold((f32::MAX, f32::MIN), |(a, b), d| match d {
                Draw::Tex { y, h, .. } | Draw::Part { y, h, .. } => (a.min(*y), b.max(*y + *h)),
                _ => (a, b),
            })
        };
        if READER.with(|r| r.get()) && FLAT.with(|f| f.get()) && !a.cover {
            let e = (t * t * (3.0 - 2.0 * t)).clamp(0.0, 1.0);
            let forward = a.turn_px >= 0.0;
            // The fold's shade and staples lie over the pages, but go while the leaf passes over
            // the spine and are back once it lies down (Roy 22-nov: the leaf went under them).
            // Times read off the sim: when the leaf leaves the spine and when it lands past it.
            let sm = |x: f32| {
                let x = x.clamp(0.0, 1.0);
                x * x * (3.0 - 2.0 * x)
            };
            let mut gone = a.leaving.clone();
            shift(&mut gone, a.paper_x - a.leaving_pos.0, a.paper_y - a.leaving_pos.1, 1.0);
            let (mut lo, mut hi) = (f32::MAX, f32::MIN);
            // (the page left too: the back has no picture on its first frame and the booklet
            // showed it whole for that frame, its staples on the wrong side, Roy 4-dec)
            for v in [&page, &gone] {
                if lo < hi {
                    break;
                }
                for d in v.iter() {
                    if let Draw::Tex { x, w, .. } | Draw::Part { x, w, .. } = skip_staple(d) {
                        lo = lo.min(*x);
                        hi = hi.max(*x + *w);
                    }
                }
            }
            if lo >= hi {
                return page;
            }
            let spine = ((lo + hi) / 2.0).round();
            let (big, small) = (f32::MIN / 4.0, f32::MAX / 4.0);
            let (lk, nk) = (a.leaving_kind, NARROW.with(|n| n.get()));
            if (lk == 0) != (nk == 0) {
                // The cover or the back is one page wide and stands centred; the spread
                // slides over as it opens (Roy 21-nov), the stapled edge staying the hinge.
                let (spread, narrow, kind, ee) = match (lk, nk) {
                    (1, 0) | (2, 0) => (page.clone(), gone.clone(), lk, if lk == 1 { e } else { 1.0 - e }),
                    _ => (gone.clone(), page.clone(), nk, if nk == 1 { 1.0 - e } else { e }),
                };
                let (mut slo, mut shi) = (f32::MAX, f32::MIN);
                for d in &spread {
                    if let Draw::Tex { x, w, .. } | Draw::Part { x, w, .. } = skip_staple(d) {
                        slo = slo.min(*x);
                        shi = shi.max(*x + *w);
                    }
                }
                if slo >= shi {
                    return page;
                }
                let (c0, cell) = (((slo + shi) / 2.0).round(), (shi - slo) / 4.0);
                // Playful (Roy 21-nov: not so stiff): the booklet slides with a little
                // overshoot and settles, lifting a touch on the way.
                let back_ease = |x: f32| {
                    let (c, x) = (1.7_f32, x.clamp(0.0, 1.0));
                    1.0 + (c + 1.0) * (x - 1.0).powi(3) + c * (x - 1.0).powi(2)
                };
                let reversed = matches!((lk, nk), (0, 1) | (2, 0));
                let ee = if reversed { 1.0 - back_ease(1.0 - ee) } else { back_ease(ee) };
                let bob = -7.0 * (std::f32::consts::PI * e).sin();
                let (sp, mut sprd, mut nar) = if kind == 1 {
                    (c0 - cell * (1.0 - ee), spread, narrow)
                } else {
                    (c0 + cell * ee, spread, narrow)
                };
                if kind == 1 {
                    shift(&mut sprd, -cell * (1.0 - ee), bob, 1.0);
                    shift(&mut nar, cell * ee, bob, 1.0);
                } else {
                    shift(&mut sprd, cell * ee, bob, 1.0);
                    shift(&mut nar, -cell * (1.0 - ee), bob, 1.0);
                }
                let sp = sp.round();
                let c0s = c0 + if kind == 1 { -cell * (1.0 - ee) } else { cell * ee };
                let sprd = strip_fold(sprd, c0s);
                let (hy0, hy1) = ys(&sprd);
                let open = if kind == 1 { ee } else { 1.0 - ee };
                let _ = open;
                // onto a spread: once the leaf has landed; onto the cover or the back: gone
                // before the leaf comes over the spine
                // (alpha once the leaf has come over the spine: back in after it lands on a
                // spread, the cover or the back then lies over it)
                let land = sm((t - 0.64) / 0.06);
                let ha = if nk == 0 { land } else { 0.0 };
                hinge = Some((sp, hy0, hy1, ha));
                hinge_after = nk == 0;
                cover_hinge = kind == 1;
                if kind == 2 {
                    let (ny0, ny1) = ys(&nar);
                    // (only on the back lying still: over the turning leaf it showed through
                    // it, Roy 22-nov) in once the leaf has landed, out as it lifts
                    let ba = if nk == 2 { land } else { 1.0 - sm(t / 0.06) };
                    let _ = open;
                    back_crown = Some((sp - 3.0, ny0, ny1, ba));
                }
                // the cover and the back are thin paper too: they roll over the stapled edge
                // like a page, the booklet sliding along (Roy 21-nov)
                let lft = |d: &[Draw]| clip_x(d, big, sp);
                let rgt = |d: &[Draw]| clip_x(d, sp, small);
                let first = |d: &[Draw]| {
                    d.iter().find_map(|d| match skip_staple(d) {
                        Draw::Tex { tex, .. } | Draw::Part { tex, .. } => Some(*tex),
                        _ => None,
                    })
                };
                // The spread's shadow on the background on the side the leaf comes down on (or
                // lifts off): laid under the leaf as far as the leaf reaches, so it grows with it
                // instead of popping in as it lands (Roy 22-nov).
                let dark = |v: Vec<Draw>| -> Vec<Draw> {
                    v.into_iter().filter(|d| matches!(d, Draw::Rect { w, colour, .. } if *w > 100.0 && colour[3] < 0.3 && colour[0] < 0.01)).collect()
                };
                side_shadow = Some((if kind == 1 { dark(lft(&sprd)) } else { dark(rgt(&sprd)) }, kind == 1, sp));
                preset = Some(if kind == 1 {
                    let back = first(&lft(&sprd));
                    // (cut at the hinge: the cover's shadow left of it would set the leaf off it)
                    (rgt(&sprd), rgt(&nar), back)
                } else {
                    let back = first(&nar);
                    (lft(&sprd), rgt(&sprd), back)
                });
            }
            if preset.is_none() && FLAT_WRAP.with(|f| f.get()) {
                // the closed booklet turns on its stapled edge (Roy 21-nov): the edge at the
                // camera stays, the other swings to the back, the front opens the other way
                // playful: it swings away, comes back with a little overshoot and pops up
                // a touch as it passes the camera, the turning side a bit darker
                // (cover to back: the same film run backwards, Roy 22-nov)
                let rev = WRAP_REV.with(|f| f.get());
                let (gone, page) = if rev { (page, gone) } else { (gone, page) };
                let e = if rev { 1.0 - e } else { e };
                // Roy 4-dec (it went thick all at once and then was over): it turns as a real
                // booklet does, its width the cosine of the angle, so it narrows evenly to its
                // edge and opens again; playful: a little wind-up the other way first, a touch too
                // far at the end and back, and it hops up a little as it turns.
                let lin = since_ms(a.turn_at, now) / a.turn_ms;
                let lin = if rev { 1.0 - lin.clamp(0.0, 1.0) } else { lin.clamp(0.0, 1.0) };
                let _ = e;
                // (even over the whole turn, not all in the middle frames)
                let tau = 2.0 * std::f32::consts::PI;
                let p = 0.5 - 0.5 * (std::f32::consts::PI * lin).cos() - 0.07 * (tau * lin).sin();
                let ang = std::f32::consts::PI * p;
                let k = ang.cos().abs().max(0.02);
                let e = p.clamp(0.0, 1.0);
                let x = (2.0 * e - 1.0).abs();
                let hop = 12.0 * (std::f32::consts::PI * e).sin();
                let src = if p < 0.5 { gone } else { page };
                // (its staples are laid on again whole at the stapled edge below: cut in strips
                // they went, Roy 22-nov)
                let src: Vec<Draw> = src.into_iter().filter(|d| !matches!(d, Draw::Rect { w, h, .. } if *w <= 3.5 && *h < 60.0) && !is_staple_draw(d)).collect();
                // (the booklet's own shadow on the game is laid again below, round the turning
                // sheet: cut into strips with it, it went for the whole turn, Roy 5-dec)
                let src: Vec<Draw> = src.into_iter().filter(|d| !matches!(d, Draw::Rect { w, colour, .. } if *w > 100.0 && colour[3] <= 0.21 && colour[0] < 0.01 && colour[1] < 0.01 && colour[2] < 0.01)).collect();
                let anchor = hi + (lo - hi) * e;
                let pop = 1.0 + 0.04 * (std::f32::consts::PI * e).sin();
                // Seen in perspective (Roy 21-nov: more 3D): the edge that swings away is
                // farther off, so it stands lower, cut in narrow strips like the bending leaf.
                let mut one: Vec<Draw> = Vec::new();
                // its shadow on the game, as book_paper lays it, round the sheet as it stands now
                {
                    let (sx0, sx1) = (anchor + (lo - anchor) * k, anchor + (hi - anchor) * k);
                    let (sy0, sh) = (240.0 - 228.0 * pop - hop, 456.0 * pop);
                    for i in 1..=7 {
                        let g = i as f32;
                        let kk = 0.20 * (1.0 - g / 8.0);
                        round_rect(&mut one, sx0 - 4.0 - g + 2.0, sy0 - g + 5.0, sx1 - sx0 + 6.0 + 2.0 * g, sh + 2.0 * g, 3.0 + g, [0.0, 0.0, 0.0, kk]);
                    }
                }
                let far_right = anchor > (lo + hi) / 2.0;
                let step = 6.0_f32;
                let mut a = lo;
                while a < hi {
                    let b = (a + step).min(hi);
                    let mut strip = clip_x(&src, a, b);
                    scale_x(&mut strip, anchor, k);
                    // 0 at the anchor, 1 at the far edge
                    let c = (a + b) / 2.0;
                    // (only the side that swings away stands lower: with the distance either way both edges
                    // sank and the sheet turned into a pointed hexagon, Roy 29-nov)
                    let d = (if far_right { anchor - c } else { c - anchor } / (if far_right { anchor - lo } else { hi - anchor }).max(1.0)).clamp(0.0, 1.0);
                    let sc = pop * (1.0 - 0.16 * (1.0 - k) * d);
                    for dr in strip.iter_mut() {
                        match dr {
                            Draw::Rect { y, h, .. } | Draw::Tex { y, h, .. } | Draw::Part { y, h, .. } | Draw::Slice { y, h, .. } => {
                                *y = 240.0 + (*y - 240.0) * sc - hop;
                                *h *= sc;
                            }
                            _ => {}
                        }
                    }
                    one.extend(strip);
                    a = b;
                }
                // The booklet's thickness: the cut edge of the leaves along the far side.
                let far_src = if far_right { lo } else { hi };
                let fx = anchor + (far_src - anchor) * k;
                let sf = pop * (1.0 - 0.16 * (1.0 - k));
                // (a thin booklet: its edge as it stands, never thicker than a few pixels)
                let th = 4.0 * ang.sin().abs();
                if th > 0.5 {
                    let ex = if far_right { fx - th } else { fx };
                    let (ey, eh) = (240.0 - 228.0 * sf - hop, 456.0 * sf);
                    // (in the shade, turned from the light: no white strip, Roy 22-nov)
                    one.push(Draw::Rect { x: ex, y: ey, w: th, h: eh, colour: [0.20, 0.20, 0.21, 1.0] });
                    for n in 1..4 {
                        let lx = ex + th * n as f32 / 4.0;
                        one.push(Draw::Rect { x: lx, y: ey, w: 1.0, h: eh, colour: [1.0, 1.0, 1.0, 0.06] });
                    }
                }
                let shade = 0.22 * ang.sin().abs();
                let _ = x;
                one.push(Draw::Rect { x: anchor + (lo - anchor) * k, y: 240.0 - 240.0 * pop - hop, w: (hi - lo) * k, h: 480.0 * pop, colour: [0.0, 0.0, 0.0, shade] });
                // the staples stay at the stapled edge, toward the camera
                let sx = if far_right { anchor + (hi - anchor) * k - 3.0 } else { anchor + (lo - anchor) * k + 1.0 };
                staple_crown(&mut one, sx, 240.0 - 228.0 * pop - hop, 456.0 * pop, 1.0);
                return one;
            }
            // a spread to a spread: the right page rolls over the fold, as the other
            // booklets' leaves do (Roy 21-nov: thin paper, not stiff)
            let _ = (big, small, forward, e);
            if preset.is_none() {
                split = Some(spine);
                let (hy0, hy1) = ys(&page);
                // (forward the leaf now lands at the end of the turn: the shade and staples come back
                // over it only then, not over the leaf still in the air, Roy 29-nov)
                let ha = if forward { sm((t - 0.88) / 0.12) } else { sm((t - 0.58) / 0.06) };
                hinge = Some((spine, hy0, hy1, ha.clamp(0.0, 1.0)));
            }
        }
        let forward = a.turn_px >= 0.0;
        let mut leaving = if a.cover { cover_of(&page, a.game_cover) } else { a.leaving.clone() };
        // The booklet may still be rising as the page turns: the page left goes with it.
        if !a.cover {
            shift(&mut leaving, a.paper_x - a.leaving_pos.0, a.paper_y - a.leaving_pos.1, 1.0);
        }
        // (the SNES cover and back: thin paper, but blank inside, nothing shows through)
        let blank_inside = preset.is_some();
        let (under, leaf) = match (preset, split) {
            (Some((u, l, back)), _) => {
                LEAF_BACK.with(|b| b.set(back));
                (u, l)
            }
            (None, split) => match split {
            Some(sp) => {
                let (page, leaving) = (strip_fold(page, sp), strip_fold(leaving, sp));
                let l = |d: &[Draw]| clip_x(d, f32::MIN / 4.0, sp);
                let r = |d: &[Draw]| clip_x(d, sp, f32::MAX / 4.0);
                // the leaf's back is the page it lies on once turned: forward the new left
                // page, back the left page now open
                let backside = if forward { l(&page) } else { l(&leaving) };
                LEAF_BACK.with(|b| {
                    b.set(backside.iter().find_map(|d| match skip_staple(d) {
                        Draw::Tex { tex, .. } | Draw::Part { tex, .. } => Some(*tex),
                        _ => None,
                    }))
                });
                if forward {
                    let mut u = l(&leaving);
                    u.extend(r(&page));
                    (u, r(&leaving))
                } else {
                    let mut u = l(&page);
                    u.extend(r(&leaving));
                    (u, r(&page))
                }
            }
            None if forward => (page, leaving),
            None => (leaving, page),
            },
        };
        // Thin paper (Roy 17-nov: "stijf en plat"): the leaf bends as it turns. Each point at
        // `u` from the spine stands at its own angle, the free edge ahead of the spine (a curl
        // that is strongest half way and gone as the leaf lands), and comes up toward the
        // viewer as it stands, so it grows and catches the light across the bend.
        use std::f32::consts::{FRAC_PI_2, PI};
        let t = t.clamp(0.0, 1.0);
        // Roy 18-nov: the leaf rolls over, as paper does round a roll. A fold line travels from
        // the free edge to the spine: the paper before it lies flat, at the fold it wraps
        // round a roll and comes back over itself, its back up. Back, the roll runs the
        // other way and the leaf unrolls onto the page.
        let e = t * t * (3.0 - 2.0 * t);
        // The reader's leaf opens right out first (the fold stops a moment at the spine, the
        // leaf standing open over the left edge) and then rolls on behind (Roy 21-nov).
        // The SNES spread's leaf (Roy 21-nov: it let go and jumped): one even movement over
        // the fold, no hold, landing softly.
        // (Roy 21-nov: what the SNES leaf learnt goes for every booklet in the reader)
        // (Roy 22-nov: the booklet menu turns its leaves as the reader does)
        let flat_reader = true;
        // The other booklets fold back (Roy 21-nov): the leaf rolls over the spine in the first
        // part, then swings on round it to the booklet's back.
        let swing = flat_reader && !FLAT.with(|f| f.get());
        // (times kept in ms: the roll in view as it was, only the unseen part shorter)
        const ROLL_PART: f32 = 434.0 / SWING_TURN_MS;
        // (it starts curling away as the roll lands, no standing still between: Roy 22-nov)
        const CURL_FROM: f32 = 330.0 / SWING_TURN_MS;
        // Back is the same film run backwards (Roy 22-nov): the leaf curls out from behind the
        // booklet first, then rolls open onto the page.
        let tf = if forward || !swing { t } else { 1.0 - t };
        let behind = if swing { ((tf - CURL_FROM) / (1.0 - CURL_FROM)).clamp(0.0, 1.0) } else { 0.0 };
        let e = if flat_reader {
            let x = if swing { (tf / ROLL_PART).min(1.0) } else { t.clamp(0.0, 1.0) };
            // (gentle at both ends, even in between: the roll over the spine gets its frames)
            let ease = 0.5 - 0.5 * (std::f32::consts::PI * x).cos();
            if swing && !forward { 1.0 - ease } else { ease }
        } else if READER.with(|r| r.get()) {
            let sm = |x: f32| {
                let x = x.clamp(0.0, 1.0);
                x * x * (3.0 - 2.0 * x)
            };
            // 0..1 over the first half is the fold crossing the page; the hold; then the rest
            let half = 0.78;
            // (turning back the same movement runs the other way, so the hold stays at the
            // spine and the leaf lands briskly instead of braking before it is flat)
            let g = |t: f32| {
                if t < 0.5 {
                    let x = t / 0.5;
                    half * x * (0.4 + 0.6 * x)
                } else if t < 0.62 {
                    half + 0.02 * (t - 0.5) / 0.12
                } else {
                    (half + 0.02) + (1.0 - half - 0.02) * sm((t - 0.62) / 0.38)
                }
            };
            if forward { g(t) } else { 1.0 - g(1.0 - t) }
        } else {
            e
        };
        let fold_k = if forward { 1.0 - e } else { e };
        let mut out = under;
        // The fold shade and staples also lie on the pages under the leaf, so the leaf covers
        // them only where it really is (Roy 22-nov: they went while the leaf was still beside
        // the spine); the overlay drawn after the leaf takes over while it lies on the spine.
        let hinge_at = out.len();
        // Only the page itself turns (Roy 17-nov): the leaves under it at the right edge and
        // the booklet's shadow stay with the booklet, so the page's own copies of them are left
        // out of the leaf; what lies outside the paper is not on the page.
        let sheet = leaf
            .iter()
            .filter_map(|d| match d {
                // (a sheet, never a staple's wire)
                Draw::Rect { x, y, w, h, colour } if colour[3] > 0.9 && *w > 40.0 => Some((*w * *h, *x, *x + *w, *y, *y + *h)),
                _ => None,
            })
            .max_by(|a, b| a.0.total_cmp(&b.0));
        let leaf: Vec<Draw> = match sheet {
            Some((_, px, px1, sy0, sy1)) => {
                let px0 = px - 8.0;
                // (nor the booklet's shadow above and below it: the leaf would be cut taller)
                let (sy0, sy1) = (sy0 - 4.5, sy1 + 4.5);
                leaf.into_iter()
                    .filter(|d| match d {
                        Draw::Rect { x, w, .. }
                        | Draw::Tint { x, w, .. }
                        | Draw::Shade { x, w, .. }
                        | Draw::Tex { x, w, .. }
                        | Draw::Part { x, w, .. }
                        | Draw::Slice { x, w, .. }
                        | Draw::Light { x, w, .. } => (is_staple_draw(d) && !FLAT.with(|f| f.get())) || (*x >= px0 - 0.5 && *x + *w <= px1 + 0.5),
                        _ => true,
                    })
                    .filter(|d| match d {
                        Draw::Rect { y, h, .. }
                        | Draw::Tint { y, h, .. }
                        | Draw::Shade { y, h, .. }
                        | Draw::Tex { y, h, .. }
                        | Draw::Part { y, h, .. }
                        | Draw::Slice { y, h, .. }
                        | Draw::Light { y, h, .. } => *y >= sy0 && *y + *h <= sy1,
                        // turned art's box is not where it shows (the cover's title)
                        Draw::Turned { .. } => true,
                        _ => true,
                    })
                    .collect()
            }
            None => leaf,
        };
        let Some((x0, y0, x1, y1)) = bounds(&leaf) else { return out };
        let wide = (x1 - x0).max(1.0);
        let mid = (y0 + y1) / 2.0;
        // The leaf's profile, sampled from the spine to the free edge.
        const N: usize = 192;
        // The fold runs on past the spine (Roy 19-nov: the page seemed to vanish at the end):
        // the rolled leaf carries on to the left and goes out of view, as if pulled over.
        // (the reader's leaf is hinged: once it has rolled over the spine it lies still, so the
        // movement ends there instead of in frames where nothing moves, Roy 21-nov)
        // (the reader's roll at the spine tightens as the leaf lands, so its white edge there
        // shrinks away instead of standing still and vanishing at the end, Roy 21-nov)
        let roll = if true { ROLL_R * (1.0 - e * e).max(0.04) } else { ROLL_R };
        // SNES: the fold ends where the tightened roll has just laid the leaf flat, so the leaf
        // lands softly at the end of the turn; it ran on past that and stopped dead at 60 %,
        // the rest standing still (Roy 29-nov: the turn was jerky).
        // (not the cover and the back: their leaf goes with the booklet sliding over and lands
        // with it; landing later it seemed to come loose from the booklet, Roy 4-dec)
        let past = if FLAT.with(|f| f.get()) && !blank_inside { PI * roll } else { PI * ROLL_R };
        let fold = -past + (wide + past) * fold_k;
        let fold_u = fold;
        // A staple lies on the sheet only while the fold has not yet reached the spine; once the
        // sheet rolls over it the staple is gone from it (it is under the sheet, on the page below).
        let leaf: Vec<Draw> = if FLAT.with(|f| f.get()) || fold >= 0.0 { leaf } else { leaf.into_iter().filter(|d| !is_staple_draw(d)).collect() };
        let angle = |u: f32| if u <= fold { 0.0 } else { ((u - fold) / roll).min(PI) };
        // where the spine's point lies when the fold has passed it: as if the leaf went on to
        // the left of the spine and was rolled from there
        // The reader's leaf stays hinged at the spine: past it, it lies open to the left, joined to
        // the booklet (it came away from it, a gap of ground showing, Roy 21-nov).
        let hinged = true;
        let (lead_x, lead_z) = if fold < 0.0 && !hinged {
            let n = 64;
            let dv = -fold / n as f32;
            let (mut x, mut z) = (fold, 0.0f32);
            for i in 0..n {
                let th = (((i as f32 + 0.5) * dv) / roll).min(PI);
                x += th.cos() * dv;
                z += th.sin() * dv;
            }
            (x, z)
        } else {
            (0.0, 0.0)
        };
        let mut xs = [0.0f32; N + 1];
        let mut zs = [0.0f32; N + 1];
        let du = wide / N as f32;
        for i in 1..=N {
            let th = angle((i as f32 - 0.5) * du);
            xs[i] = xs[i - 1] + th.cos() * du;
            zs[i] = zs[i - 1] + th.sin() * du;
        }
        let at = |u: f32| -> (f32, f32, f32) {
            let f = (u / du).clamp(0.0, N as f32);
            let i = (f.floor() as usize).min(N - 1);
            let k = f - i as f32;
            (x0 + lead_x + xs[i] + (xs[i + 1] - xs[i]) * k, lead_z + zs[i] + (zs[i + 1] - zs[i]) * k, angle(u))
        };
        // nearer the viewer is larger, and a little higher
        // (the SNES leaf hardly comes up: thin paper over a flat spread)
        let lift = if flat_reader { 0.12 } else { 0.42 };
        // (and it lands flat: the roll's height comes off as it settles, no step at the end,
        // Roy 21-nov: page 1 stood taller than page 2 at the fold)
        let lift = if flat_reader { lift * (1.0 - e) } else { lift };
        let grow = |z: f32| 1.0 + lift * z / wide;
        let rise = |z: f32| 0.1 * z;
        // The page underneath darkens beside the free edge, where the leaf hangs over it.
        // the farthest the leaf reaches, at the roll
        let edge_x = x0 + lead_x + xs.iter().copied().fold(0.0f32, f32::max);
        // (a soft cast shadow, deepest half way when the leaf stands highest and gone when it
        // lies flat, both ways round: it hardly showed before, Roy 22-nov)
        let shade = (0.2 * (PI * e.clamp(0.0, 1.0)).sin() * ((edge_x - x0) / 60.0).clamp(0.0, 1.0)).max(0.0);
        // (one pixel a column: 16 wider bands overlapped where rounded and showed as stripes,
        // Roy 22-nov)
        let sx = edge_x.max(x0).round();
        for i in 0..56 {
            let f = i as f32 / 56.0;
            out.push(Draw::Rect { x: sx + i as f32, y: y0, w: 1.0, h: y1 - y0, colour: [0.0, 0.0, 0.0, shade * (1.0 - f) * (1.0 - f)] });
        }
        // The paper's own colour, for the back of the leaf where it curls over.
        // The cover has no paper of its own drawn: its inside is the booklet's paper.
        let paper_of = |draws: &[Draw]| {
            draws
                .iter()
                .filter_map(|d| match d {
                    Draw::Rect { w, h, colour, .. } if colour[3] > 0.9 && *w > 40.0 => Some((*w * *h, *colour)),
                    _ => None,
                })
                .max_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(_, c)| c)
        };
        // The cover's inside is white card (Roy 19-nov: on a dark booklet its back was as dark
        // as the page, so it did not seem to wrap round the booklet as a page does).
        let paper = if a.cover { Some([1.0, 1.0, 1.0, 1.0]) } else { paper_of(&leaf).or_else(|| paper_of(&out)) };
        // Everything on the leaf is cut where the bend needs it, so paper and print bend as
        // one sheet; flat stretches stay whole, which keeps the draws few (Roy 18-nov: the
        // turn stuttered on the device with thousands of thin slices).
        // A piece is drawn flat and level, so it is cut until the bend across it and the step in
        // height to its neighbours stay under half a pixel.
        let pos = |u: f32, y: f32| {
            let (x, z, _) = at(u);
            let g = grow(z);
            (x, mid + (y - mid) * g - rise(z))
        };
        let cut = |a: f32, b: f32, y: f32, h: f32| -> Vec<f32> {
            let mut out = vec![a];
            let mut todo = vec![(a, b)];
            while let Some((p, q)) = todo.pop() {
                let m = (p + q) / 2.0;
                let ((xp, tp), (xq, tq), (xm, tm)) = (pos(p, y), pos(q, y), pos(m, y));
                let (bp, bq, bm) = (pos(p, y + h).1, pos(q, y + h).1, pos(m, y + h).1);
                // Each strip is drawn slanted from its left edge to its right, so only how far
                // the bend strays from a straight line inside it counts.
                let off = (xm - (xp + xq) / 2.0).abs() + (tm - (tp + tq) / 2.0).abs().max((bm - (bp + bq) / 2.0).abs());
                if off > 0.8 && q - p > 2.0 {
                    todo.push((m, q));
                    todo.push((p, m));
                } else {
                    out.push(q);
                }
            }
            out
        };
        let mut front: Vec<Draw> = Vec::new();
        let mut bleed: Vec<Draw> = Vec::new();
        for d in leaf.into_iter() {
            let (x, y, w, h) = match &d {
                Draw::Rect { x, y, w, h, .. }
                | Draw::Tint { x, y, w, h, .. }
                | Draw::Shade { x, y, w, h, .. }
                | Draw::Tex { x, y, w, h, .. }
                | Draw::Part { x, y, w, h, .. }
                | Draw::Turned { x, y, w, h, .. }
                | Draw::Slice { x, y, w, h, .. }
                | Draw::Light { x, y, w, h, .. } => (*x, *y, *w, *h),
                _ => continue,
            };
            let (ua, ub) = (x - x0, x + w - x0);
            // turned and light art keep their own shape, at their middle
            if matches!(d, Draw::Turned { .. } | Draw::Light { .. }) {
                let (cx, z, th) = at((ua + ub) / 2.0);
                if th.cos() <= 0.03 {
                    continue;
                }
                let (gw, g) = (w * th.cos(), grow(z));
                let (nx, ny, nh) = (cx - gw / 2.0, mid + (y - mid) * g - rise(z), h * g);
                front.push(match d {
                    // art turned on its side narrows along its own height
                    Draw::Turned { tex, alpha, turn, .. } if turn.sin().abs() > 0.7 => {
                        let (tw, th2) = (w * g, h * th.cos());
                        Draw::Turned { x: cx - tw / 2.0, y: mid + (y + h / 2.0 - mid) * g - rise(z) - th2 / 2.0, w: tw, h: th2, tex, alpha, turn }
                    }
                    Draw::Turned { tex, alpha, turn, .. } => Draw::Turned { x: nx, y: ny, w: gw, h: nh, tex, alpha, turn },
                    Draw::Light { tex, alpha, .. } => Draw::Light { x: nx, y: ny, w: gw, h: nh, tex, alpha },
                    _ => continue,
                });
                continue;
            }
            let cuts = cut(ua, ub, y, h);
            for k in cuts.windows(2) {
                let (pa, pb) = (k[0], k[1]);
                let (xa, _, ta) = at(pa);
                let (xb, _, tb) = at(pb);
                // the print shows faintly through the back of the leaf, mirrored
                let through = SHOW_THROUGH && ta.cos() < -0.03 && tb.cos() < -0.03 && xa - xb > 0.01;
                if !through && (ta.cos() <= 0.03 || tb.cos() <= 0.03 || xb - xa < 0.01) {
                    continue;
                }
                let ((_, ya), (_, yb)) = (pos(pa, y), pos(pb, y));
                let (ha, hb) = (pos(pa, y + h).1 - ya, pos(pb, y + h).1 - yb);
                let (fa, fb) = ((pa - ua) / w.max(0.001), (pb - ua) / w.max(0.001));
                let part = |uv: [f32; 4]| [uv[0] + uv[2] * fa, uv[1], uv[2] * (fb - fa), uv[3]];
                let whole = [0.0, 0.0, 1.0, 1.0];
                let (tex, colour, uv, flat) = match d {
                    Draw::Rect { colour, .. } => (TexId::WHITE, colour, whole, false),
                    Draw::Tex { tex, alpha, .. } => (tex, [1.0, 1.0, 1.0, alpha], whole, false),
                    Draw::Part { tex, alpha, uv, .. } => (tex, [1.0, 1.0, 1.0, alpha], uv, false),
                    Draw::Tint { tex, colour, .. } => (tex, colour, whole, false),
                    Draw::Shade { tex, colour, .. } => (tex, colour, whole, true),
                    Draw::Slice { tex, colour, uv, flat, .. } => (tex, colour, uv, flat),
                    _ => break,
                };
                if through {
                    // (in the reader only the print shows through, as faint as on the page the
                    // leaf lands as: no step when it lands, Roy 21-nov)
                    let in_reader = true;
                    if in_reader && matches!(d, Draw::Rect { .. }) {
                        continue;
                    }
                    let p = part(uv);
                    let mirrored = [p[0] + p[2], p[1], -p[2], p[3]];
                    let faint = [colour[0], colour[1], colour[2], colour[3] * if in_reader { 0.06 } else { 0.07 }];
                    bleed.push(Draw::Slice { x: xb, y: yb, w: xa - xb, h: hb, tex, colour: faint, uv: mirrored, flat, slant: [ya - yb, ha - hb] });
                    continue;
                }
                front.push(Draw::Slice { x: xa, y: ya, w: xb - xa, h: ha, tex, colour, uv: part(uv), flat, slant: [yb - ya, hb - ha] });
            }
        }
        let mut back: Vec<Draw> = Vec::new();
        let mut light: Vec<Draw> = Vec::new();
        // light and shade across the bend, and the back of the leaf where it has curled over
        let strips = (wide / 10.0).ceil() as usize;
        let sw = wide / strips as f32;
        for i in 0..strips {
            let (ua, ub) = (sw * i as f32, sw * (i + 1) as f32);
            let (xa, za, tha) = at(ua);
            let (xb, zb, _) = at(ub);
            let (left, right) = (xa.min(xb), xa.max(xb));
            if right - left < 0.05 {
                continue;
            }
            let _ = (za, zb);
            // slanted like the leaf's own strips, so the shade has no steps at the edges
            let ((_, ta), (_, tb)) = (pos(ua, y0), pos(ub, y0));
            let (ba, bb) = (pos(ua, y1).1, pos(ub, y1).1);
            let (lt, lb, rt, rb) = if xa <= xb { (ta, ba, tb, bb) } else { (tb, bb, ta, ba) };
            let strip = |colour: [f32; 4]| Draw::Slice {
                x: left,
                y: lt,
                w: right - left,
                h: lb - lt,
                tex: TexId::WHITE,
                colour,
                uv: [0.0, 0.0, 1.0, 1.0],
                flat: false,
                slant: [rt - lt, (rb - rt) - (lb - lt)],
            };
            let th = tha;
            if th.cos() <= 0.03 {
                if let Some(p) = paper {
                    // the back of the leaf, lit at the top of the roll, greyer where it lies flat
                    // (in the reader the back lands as bright as the page it becomes)
                    let k = if true { 1.0 - 0.1 * th.sin() } else { 0.9 + 0.08 * th.sin() };
                    let mut st = strip([p[0] * k, p[1] * k, p[2] * k, 1.0]);
                    // the booklet's own back, where the leaf turned is the last one
                    if let (Some(tex), Draw::Slice { tex: t, colour, uv, .. }) = (LEAF_BACK.with(|b| b.get()), &mut st) {
                        *t = tex;
                        *colour = [k, k, k, 1.0];
                        *uv = [1.0 - ub / wide, 0.0, (ub - ua) / wide, 1.0];
                    }
                    back.push(st);
                }
                continue;
            }
            // facing the light a little as it lifts, then darker as it stands on edge
            let dark = 0.38 * th.sin().powf(2.2);
            let glow = 0.07 * (2.0 * th).sin().max(0.0) * (1.0 - th / FRAC_PI_2).max(0.0);
            if dark > 0.01 {
                light.push(strip([0.0, 0.0, 0.0, dark]));
            }
            if glow > 0.005 {
                light.push(strip([1.0, 1.0, 1.0, glow]));
            }
        }
        // Past the spine the leaf goes on round it to the back of the booklet (Roy 21-nov: it let
        // go and was gone): what has gone round is hidden behind the spine, so the leaf slips
        // out of view there, and the cover comes in from there.
        // The reader's leaf opens out over the left edge instead (Roy 21-nov), what runs off the
        // screen is simply gone.
        let reader = READER.with(|r| r.get());
        // (the menu's leaf opens out over the left edge too and curls away behind, Roy 22-nov)
        let spine = |v: Vec<Draw>| v;
        let _ = reader;
        let mut curl: Vec<Draw> = Vec::new();
        if behind > 0.0 {
            // Round the spine to the back, rolling (Roy 22-nov: as the opening rolls): the open
            // leaf's free edge curls away under it and the curl runs to the spine, the paper
            // before it lying still; what has gone round the spine is behind the booklet.
            let q = behind * behind * (2.2 - 1.2 * behind);
            let r = ROLL_R * 1.3;
            let mut flat = wide - (wide + r) * q;
            // (the menu's leaf too lies open off the screen, Roy 22-nov)
            if true {
                // The reader's leaf lies open off the screen: the curl runs fast while unseen and
                // takes its time over the strip left of the spine, so the leaf's edge is seen
                // going over the background into the booklet (Roy 22-nov).
                let m = x0.max(2.0);
                let reach = if behind < 0.25 {
                    let k = behind / 0.25;
                    (wide + r) + (m - wide - r) * k
                } else {
                    m * (1.0 - (behind - 0.25) / 0.75)
                };
                flat = reach - r;
            }
            let edge = x0;
            let roll_one = |v: &Vec<Draw>, shade: bool| -> Vec<Draw> {
                let mut o = if flat > 0.0 { clip_x(v, edge - flat, edge) } else { Vec::new() };
                const STEPS: usize = 14;
                for i in 0..STEPS {
                    let (p1, p2) = (FRAC_PI_2 * i as f32 / STEPS as f32, FRAC_PI_2 * (i + 1) as f32 / STEPS as f32);
                    let (u1, u2) = (flat + r * p1, flat + r * p2);
                    if u2 <= 0.0 || u1 >= wide {
                        continue;
                    }
                    let (u1, u2) = (u1.max(0.0), u2.min(wide));
                    let (s0, s1) = (edge - u2, edge - u1);
                    let at = |u: f32| edge - flat - r * ((u - flat) / r).sin();
                    let (xa, xb) = (at(u2), at(u1).min(edge));
                    if xb <= xa + 0.01 {
                        continue;
                    }
                    let k = (xb - xa) / (s1 - s0).max(0.01);
                    let mut piece = clip_x(v, s0, s1);
                    scale_x(&mut piece, s0, k);
                    for d in piece.iter_mut() {
                        if let Draw::Rect { x, .. } | Draw::Tex { x, .. } | Draw::Part { x, .. } | Draw::Slice { x, .. } | Draw::Tint { x, .. } | Draw::Shade { x, .. } | Draw::Light { x, .. } | Draw::Turned { x, .. } = d {
                            *x += xa - s0;
                        }
                    }
                    let piece = clip_x(&piece, f32::MIN / 4.0, edge);
                    let any = !piece.is_empty();
                    o.extend(piece);
                    if shade && any {
                        // turning from the light as it curls away
                        let ph = (p1 + p2) / 2.0;
                        let a = 0.55 * ph.sin().powf(1.6);
                        o.push(Draw::Rect { x: xa, y: y0, w: xb - xa, h: y1 - y0, colour: [0.0, 0.0, 0.0, a] });
                        // the sheen where it starts to bend
                        let g = 0.16 * (-((ph - 0.35) / 0.18).powi(2)).exp();
                        if g > 0.005 {
                            o.push(Draw::Rect { x: xa, y: y0, w: xb - xa, h: y1 - y0, colour: [1.0, 1.0, 1.0, g] });
                        }
                    }
                }
                o
            };
            front = roll_one(&front, false);
            bleed = roll_one(&bleed, false);
            light = roll_one(&light, false);
            back = roll_one(&back, true);
            // the shade sits over the print that shows through too
            let (sh, paper): (Vec<Draw>, Vec<Draw>) = back.into_iter().partition(|d| matches!(d, Draw::Rect { colour, .. } if colour[3] < 0.99));
            back = paper;
            curl = sh;
            // the curl's rim, where the paper turns out of sight
            let rim = edge - flat - r;
            if rim < edge - 1.0 && !back.is_empty() {
                curl.push(Draw::Rect { x: rim, y: y0, w: 1.0, h: y1 - y0, colour: [0.0, 0.0, 0.0, 0.35] });
            }
        }
        out.extend(spine(front));
        let front_end = out.len();
        out.extend(spine(light));
        // The part curled back over casts its shadow on the flat part of the same leaf, beside
        // its free edge (Roy 22-nov); the curled part itself is drawn over it next.
        {
            let (fx, _, th) = at(wide);
            let k = 0.2 * (PI * e.clamp(0.0, 1.0)).sin();
            if th > FRAC_PI_2 && k > 0.004 {
                let fx = fx.round();
                for i in 0..36 {
                    let x = fx - 1.0 - i as f32;
                    if x < x0 {
                        break;
                    }
                    let f = i as f32 / 36.0;
                    out.push(Draw::Rect { x, y: y0, w: 1.0, h: y1 - y0, colour: [0.0, 0.0, 0.0, k * (1.0 - f) * (1.0 - f)] });
                }
            }
        }
        out.extend(spine(back));
        // the cover's inside is plain paper; a page's print shows through faintly
        // (in the reader: the cover's inside is blank too, the leaf's back then plain paper)
        let blank_back = reader && (blank_inside || LEAF_BACK.with(|b| b.get()).is_none());
        if !a.cover && !blank_back {
            out.extend(spine(bleed));
        }
        out.extend(curl);
        let front_tail = out.len() - front_end;
        // SNES: the leaf coming down casts its soft shadow on the page it lands on, beside its
        // free edge, under the leaf (Roy 27-nov: page 3 must shade page 1).
        if FLAT.with(|f| f.get()) {
            let (mut lo, mut hi) = (f32::MAX, f32::MIN);
            for d in &out[hinge_at..] {
                if let Draw::Slice { x, w, colour: [_, _, _, a], .. } | Draw::Tex { x, w, alpha: a, .. } | Draw::Part { x, w, alpha: a, .. } = skip_staple(d) {
                    if *a > 0.5 && *w > 0.5 {
                        lo = lo.min(*x);
                        hi = hi.max(*x + *w);
                    }
                }
            }
            let k = 0.2 * (PI * e.clamp(0.0, 1.0)).sin();
            if lo < hi && k > 0.004 {
                let mut cast = Vec::new();
                for i in 0..36 {
                    let f = i as f32 / 36.0;
                    let x = if forward { lo.round() - 1.0 - i as f32 } else { hi.round() + i as f32 };
                    cast.push(Draw::Rect { x, y: y0, w: 1.0, h: y1 - y0, colour: [0.0, 0.0, 0.0, k * (1.0 - f) * (1.0 - f)] });
                }
                out.splice(hinge_at..hinge_at, cast);
            }
        }
        if let Some((sh, left, sx)) = side_shadow {
            let (mut lo, mut hi) = (f32::MAX, f32::MIN);
            for d in &out[hinge_at..] {
                if let Draw::Slice { x, w, colour: [_, _, _, a], .. } | Draw::Tex { x, w, alpha: a, .. } | Draw::Part { x, w, alpha: a, .. } = skip_staple(d) {
                    if *a > 0.5 && *w > 0.5 {
                        lo = lo.min(*x);
                        hi = hi.max(*x + *w);
                    }
                }
            }
            if lo < hi {
                let cut = if left { clip_x(&sh, lo - 6.0, sx) } else { clip_x(&sh, sx, hi + 6.0) };
                out.splice(hinge_at..hinge_at, cut);
            }
        }
        if let Some((hx, hy0, hy1, land)) = hinge {
            // Over the leaf as long as it has not come over the spine (it lies in the fold
            // there), then under it, so it covers them only where it really is; back over it
            // once it has landed (Roy 22-nov: they went while the leaf was beside the spine).
            let crossed = out[hinge_at..].iter().any(|d| match skip_staple(d) {
                Draw::Slice { x, w, colour: [_, _, _, a], .. } | Draw::Tex { x, w, alpha: a, .. } | Draw::Part { x, w, alpha: a, .. } if *a > 0.5 && *w > 0.5 => {
                    if forward { *x < hx - 2.0 } else { *x + *w > hx + 2.0 }
                }
                _ => false,
            });
            let ha = if crossed { land.clamp(0.0, 1.0) } else { 1.0 };
            let ua = 1.0 - ha;
            // The fold's shade and sheen reach 46 px to both sides of the spine: where the cover
            // or the back lies alone, the empty side showed them as a light glow over the game
            // (Roy 29-nov). They are cut to where paper is.
            // (all the paper, under the leaf too: cut to the leaf alone, the shade went off the
            // page it does not cover while the leaf lay on the other, Roy 29-nov)
            let (mut plo, mut phi) = (f32::MAX, f32::MIN);
            for d in &out[..] {
                if let Draw::Slice { x, w, colour: [_, _, _, a], .. } | Draw::Tex { x, w, alpha: a, .. } | Draw::Part { x, w, alpha: a, .. } = skip_staple(d) {
                    if *a > 0.5 && *w > 0.5 {
                        plo = plo.min(*x);
                        phi = phi.max(*x + *w);
                    }
                }
            }
            let fold = |v: &mut Vec<Draw>, a: f32| {
                let mut f = Vec::new();
                fold_shade(&mut f, hx, hy0, hy1, a);
                if plo < phi {
                    f = clip_x(&f, plo, phi);
                }
                v.extend(f);
            };
            if ua > 0.01 && hy0 < hy1 {
                let mut u = Vec::new();
                fold(&mut u, ua);
                out.splice(hinge_at..hinge_at, u);
            }
            // SNES spread: right of the spine the leaf lies flat in the fold while it turns: the
            // shade stays on that flat part, under the part that curls over it (Roy 4-dec: it
            // went for a few frames; laid over the whole leaf it lay on the paper in the air).
            let flat_to = x0 + fold_u;
            if split.is_some() && ua > 0.01 && hy0 < hy1 && flat_to > hx + 1.0 {
                let mut f = Vec::new();
                fold_shade(&mut f, hx, hy0, hy1, ua);
                let at = out.len() - front_tail;
                out.splice(at..at, clip_x(&f, hx, flat_to));
            }
            if ha > 0.01 && hy0 < hy1 {
                // (the closed cover keeps its own edge shade: the fold's laid over it darkened
                // the edge at once as the cover began to open, Roy 4-dec)
                if !(cover_hinge && forward && !crossed) {
                    fold(&mut out, ha);
                }
            }
            // The staples (Roy 5-dec): seen as long as no turning leaf lies over them, gone while
            // it does, back once it has gone over them; only where the page has them.
            let (mut left, mut right) = (false, false);
            for d in &out[hinge_at..] {
                if let Draw::Slice { x, w, colour: [_, _, _, a], .. } | Draw::Tex { x, w, alpha: a, .. } | Draw::Part { x, w, alpha: a, .. } = skip_staple(d) {
                    if *a > 0.5 && *w > 0.5 {
                        left |= *x < hx - 2.0;
                        right |= *x + *w > hx + 3.0;
                    }
                }
            }
            let over = left && right;
            let has = if crossed { hinge_after && STAPLES_ON.with(|s| s.get()) } else { a.leaving_staples };
            if has && !over && hy0 < hy1 {
                // (the closed cover's own staples, where and as they lay: the inside pair two
                // pixels left of them made them jump as the cover opened, Roy 4-dec)
                if cover_hinge && forward && !crossed {
                    staple_crown(&mut out, hx + 1.0, hy0, hy1 - hy0, 1.0);
                } else {
                    staple_pair(&mut out, hx - 1.0, hy0, hy1 - hy0, 1.0);
                }
            }
        }
        if let Some((bx, by0, by1, ba)) = back_crown {
            if ba > 0.01 && by0 < by1 {
                staple_crown(&mut out, bx, by0, by1 - by0, ba);
            }
        }
        out
    }
}

/// A turning leaf's pieces cut at the spine `x0`: what lies left of it is round the back.
#[allow(dead_code)]
fn behind_spine(draws: Vec<Draw>, x0: f32) -> Vec<Draw> {
    draws
        .into_iter()
        .filter_map(|d| match d {
            Draw::Slice { x, y, w, h, tex, colour, uv, flat, slant } if x < x0 => {
                if x + w <= x0 || w <= 0.0 {
                    return None;
                }
                let f = (x0 - x) / w;
                Some(Draw::Slice {
                    x: x0,
                    y: y + slant[0] * f,
                    w: w * (1.0 - f),
                    h: h + slant[1] * f,
                    tex,
                    colour,
                    uv: [uv[0] + uv[2] * f, uv[1], uv[2] * (1.0 - f), uv[3]],
                    flat,
                    slant: [slant[0] * (1.0 - f), slant[1] * (1.0 - f)],
                })
            }
            Draw::Turned { x, w, .. } | Draw::Light { x, w, .. } if x + w / 2.0 < x0 => None,
            d => Some(d),
        })
        .collect()
}

/// The booklet's cover over the page (Roy 18-nov, after the Game Boy booklets, the neutral
/// black one): black, a white band at the spine with the title running up it, and
/// INSTRUCTION BOOKLET low on the right. It lies where the page's paper lies.
fn cover_of(page: &[Draw], game: bool) -> Vec<Draw> {
    cover_of_tail(page, game, TAIL_COVER)
}

fn cover_of_tail(page: &[Draw], game: bool, tail: usize) -> Vec<Draw> {
    let Some((_, px, y, px1, h)) = page
        .iter()
        .filter_map(|d| match d {
            Draw::Rect { x, y, w, h, colour } if colour[3] > 0.9 => Some((*w * *h, *x, *y, *x + *w, *h)),
            _ => None,
        })
        .max_by(|a, b| a.0.total_cmp(&b.0))
    else {
        return Vec::new();
    };
    let x0 = px - PAPER_ROUND;
    let w = px1 - x0;
    let own = if tail == TAIL_RA_COVER { RA_COVER.with(|c| c.get()) } else { None };
    let mut out = match game.then(|| GAME_COVER.with(|c| c.get())).flatten().or(own) {
        Some((tex, _, _, _)) => vec![Draw::Tex { x: x0, y, w, h, tex, alpha: 1.0 }],
        None => with_book(|book| match book_tail(book, tail) {
            Some((tex, _, _)) => {
                let mut out = Vec::new();
                // (the achievements booklet's own cover, when its game has no art: the same, Roy 26-nov)
                if tail == TAIL_COVER || tail == TAIL_RA_COVER {
                    // The main cover (Roy 26-nov): the spine band and white ink printed over
                    // the current wallpaper, which lies under the card right of the band
                    // (black when Wallpaper is Off).
                    let bx = x0 + COVER_BAND;
                    match WALL.with(|c| c.get()) {
                        Some((ground, _)) => {
                            let u = Canvas { w: w - COVER_BAND, h }.cover(OUT_W as f32, OUT_H as f32);
                            out.push(Draw::Part { x: bx, y, w: px1 - bx, h, tex: ground, alpha: 1.0, uv: u });
                        }
                        None => rect(&mut out, bx, y, px1 - bx, h, [0.0, 0.0, 0.0, 1.0]),
                    }
                }
                out.push(Draw::Tex { x: x0, y, w, h, tex, alpha: 1.0 });
                out
            }
            None => vec![Draw::Rect { x: x0, y, w, h, colour: [0.17, 0.16, 0.17, 1.0] }],
        }),
    };
    // One staple look for every cover, the game manuals' and the menu booklet's alike.
    cover_staples(&mut out, x0, y, h);
    out
}

/// The spine band's width on the main cover (tools/booklet_cover.py BAND).
const COVER_BAND: f32 = 80.0;

/// The staples seen from the cover (Roy 21-nov): their backs lie along the spine's fold, a
/// glint of wire at the very edge, the card pressed in a little beside each, where the pages'
/// staples are (a quarter of the page from the top and the bottom).
fn cover_staples(out: &mut Vec<Draw>, x0: f32, y0: f32, h: f32) {
    // as the SNES cover's: the straight smooth staple
    staple_crown(out, x0.round() + 1.0, y0, h, 1.0);
}

/// The box around everything drawn.
fn bounds(draws: &[Draw]) -> Option<(f32, f32, f32, f32)> {
    let mut b: Option<(f32, f32, f32, f32)> = None;
    for d in draws {
        // (a staple lies on the paper's edge; it is not part of the sheet's box)
        if is_staple_draw(d) && !FLAT.with(|f| f.get()) {
            continue;
        }
        let (x, y, w, h) = match d {
            Draw::Rect { x, y, w, h, .. }
            | Draw::Tint { x, y, w, h, .. }
            | Draw::Slice { x, y, w, h, .. }
            | Draw::Shade { x, y, w, h, .. }
            | Draw::Tex { x, y, w, h, .. }
            | Draw::Part { x, y, w, h, .. }
            | Draw::Turned { x, y, w, h, .. }
            | Draw::Light { x, y, w, h, .. } => (*x, *y, *w, *h),
            _ => continue,
        };
        b = Some(match b {
            None => (x, y, x + w, y + h),
            Some((a, b0, c, e)) => (a.min(x), b0.min(y), c.max(x + w), e.max(y + h)),
        });
    }
    b
}

/// The soft shadow of the page being turned: a band sweeping across the paper, the way the
/// leaf goes, fading as it lands.
fn turn_shadow(canvas: Canvas, top: f32, turn_x: f32, alpha: f32) -> Vec<Draw> {
    let mut out = Vec::new();
    let strength = (1.0 - alpha) * 0.22;
    if strength <= 0.01 || turn_x == 0.0 {
        return out;
    }
    let w = canvas.w;
    let k = (turn_x.abs() / TURN_PX).clamp(0.0, 1.0);
    // Forward: the leaf's edge travels right to left; back: left to right.
    let edge = if turn_x > 0.0 { w * k } else { w * (1.0 - k) };
    let band = 36.0;
    for i in 0..12 {
        let f = i as f32 / 12.0;
        let a = strength * (1.0 - f) * (1.0 - f);
        let x = if turn_x > 0.0 { edge + f * band } else { edge - (f + 1.0 / 12.0) * band };
        out.push(Draw::Rect { x: x.round(), y: top, w: (band / 12.0).ceil(), h: OUT_H as f32 - top, colour: [0.0, 0.0, 0.0, a] });
    }
    out
}

/// The booklet lying on the game: a soft shadow over the game just above its top edge.
fn booklet_shadow(out: &mut Vec<Draw>, canvas: Canvas, top: f32) {
    if top <= 0.5 {
        return;
    }
    const REACH: usize = 14;
    for i in 0..REACH {
        let f = i as f32 / REACH as f32;
        let a = 0.32 * (1.0 - f) * (1.0 - f);
        out.push(Draw::Rect { x: 0.0, y: (top - 1.0 - i as f32).round(), w: canvas.w, h: 1.0, colour: [0.0, 0.0, 0.0, a] });
    }
}

thread_local! {
    /// Drawing the page behind (its print showing through), not the page itself.
    static GHOST: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// This page has the real page behind it: no stand-in print on the paper.
    static NO_WEAR: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static MOVED: std::cell::Cell<(f32, f32, f32)> = const { std::cell::Cell::new((0.0, 0.0, 1.0)) };
    /// The menu's wallpaper and canvas as last drawn, for the main cover to print on.
    static WALL: std::cell::Cell<Option<(TexId, Canvas)>> = const { std::cell::Cell::new(None) };
    static GAME_COVER: std::cell::Cell<Option<(TexId, u32, u32, bool)>> = const { std::cell::Cell::new(None) };
    /// The achievements booklet's cover made from the game's logo and picture.
    static RA_COVER: std::cell::Cell<Option<(TexId, u32, u32, bool)>> = const { std::cell::Cell::new(None) };
    static PRINTED: std::cell::RefCell<Vec<Draw>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Draws the app prints on the next menu page itself (the achievements box's tally), so they
/// turn and slide with the page's words instead of fading out (Roy 19-nov).
/// The open game's booklet cover (Roy 19-nov), once fetched and uploaded: the booklet shows it
/// the first time it is opened over that game. `None` when the game changes.
pub fn set_ra_cover(cover: Option<(TexId, u32, u32)>) {
    RA_COVER.with(|c| c.set(cover.map(|(t, w, h)| (t, w, h, false))));
}

pub fn set_game_cover(cover: Option<(TexId, u32, u32)>) {
    GAME_COVER.with(|c| c.set(cover.map(|(t, w, h)| (t, w, h, false))));
}

/// The game cover, if there is one (shown every time the booklet opens over the game).
fn game_cover_unseen() -> Option<(TexId, u32, u32)> {
    GAME_COVER.with(|c| c.get().map(|(t, w, h, _)| (t, w, h)))
}

fn game_cover_seen() {
    GAME_COVER.with(|c| c.set(c.get().map(|(t, w, h, _)| (t, w, h, true))));
}

pub fn book_print(draws: Vec<Draw>) {
    PRINTED.with(|p| *p.borrow_mut() = draws);
}

/// How far the booklet's words are moved and faded this frame, for what the app draws on
/// the page itself (the achievements counts): dx, dy, alpha.
pub fn book_moved() -> (f32, f32, f32) {
    MOVED.with(|c| c.get())
}

// ---------------------------------------------------------------------------------------------
// The booklet for every other page: the same paper, header, rows, footer and thumb tabs as the
// settings pages, for the pages drawn elsewhere (cheats, lists, about, buttons...).

thread_local! {
    static BOOK: std::cell::RefCell<Vec<(TexId, u32, u32)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// The booklet's faces once uploaded, for pages that do not get the quick menu's faces.
pub fn set_book_faces(faces: Vec<(TexId, u32, u32)>) {
    BOOK.with(|b| *b.borrow_mut() = faces);
}

fn with_book<R>(f: impl FnOnce(&[(TexId, u32, u32)]) -> R) -> R {
    BOOK.with(|b| f(&b.borrow()))
}

/// What a page's header says after its chapter number.
#[derive(Copy, Clone)]
pub enum BookHead {
    /// A menu row's name, in the label caps.
    Row(QuickRow),
    /// A face of the page's own, as tall as a row's.
    Face((TexId, u32, u32)),
    None,
}

/// What stands at the right end of a row.
#[derive(Copy, Clone)]
pub enum BookValue {
    None,
    /// Words, with the row face's padding.
    Text((TexId, u32, u32)),
    /// A switch, or any icon, centred on the row.
    Icon((TexId, u32, u32)),
    /// A check box (its off and on faces), on or off, and a key of its own for its animation.
    Check([(TexId, u32, u32); 2], bool, usize),
}

pub struct BookPage {
    pub canvas: Canvas,
    /// The theme's ink; the booklet picks its paper from it.
    pub ink: Ink,
    pub chapter: Option<usize>,
    pub head: BookHead,
    /// Over a game the thumb tab 8 is the open one.
    pub over_game: bool,
    pub now: u64,
    /// Which page this is (any number of its own) and how deep it lies, for the page turn.
    pub key: usize,
    pub depth: usize,
    /// Tabs under the header: the rows start lower.
    pub tabbed: bool,
    /// Which screen of a page that runs over more than one (Buttons): each is a page of its
    /// own in the booklet's page numbers.
    pub sheet: usize,
}

/// Where a page's words start in the draw list, and how they move this frame.
pub struct BookCtx {
    start: usize,
    /// Where the paper starts: the whole booklet comes up from below as it opens.
    paper: usize,
    motion: Motion,
}

impl BookPage {
    pub fn ink(&self) -> Ink {
        theme::book(self.ink)
    }

    fn ox(&self) -> f32 {
        self.canvas.centred(OUT_W as f32).round()
    }

    /// The left margin, the right margin.
    pub fn margins(&self) -> (f32, f32) {
        (self.ox() + BOOK_M, self.ox() + BOOK_R)
    }

    pub const ROWS: usize = BOOK_ROWS;
    pub const PITCH: f32 = BOOK_PITCH;
    pub const TOP: f32 = BOOK_ROWS_TOP;
    pub const FOOT: f32 = BOOK_FOOT_RULE;
    pub const INSET: f32 = BOOK_IN;
    pub const M: f32 = BOOK_M;
    pub const R: f32 = BOOK_R;
    pub const HEAD: f32 = BOOK_HEAD_RULE;
    pub const LINE_BASE: f32 = BOOK_LINE_BASE;
    pub const HELP_BASE: f32 = BOOK_HELP_BASE;
    pub const TABBED_TOP: f32 = BOOK_TABBED_TOP;
    pub const FOOT_LINE: f32 = BOOK_FOOT_LINE;

    /// The paper and the header; the page then draws its words.
    pub fn begin(&self, out: &mut Vec<Draw>) -> BookCtx {
        let ink = self.ink();
        if !self.over_game {
            book_veil(out, self.canvas, shelf_veil(self.now));
        }
        let paper = out.len();
        book_paper(out, self.canvas, ink, 0.0, true, 1.0);
        let motion = motion_for(self.key, None, self.depth, self.over_game, 0.0, 0.0, self.now);
        let start = out.len();
        self.draw_header(out);
        BookCtx { start, paper, motion }
    }

    /// The paper's rectangle: where a page that fills it (the manual's scans) is laid.
    pub fn paper(&self) -> (f32, f32, f32, f32) {
        let ox = self.ox();
        let inset = book_inset();
        (ox + PAPER_L + inset, PAPER_T, PAPER_R - PAPER_L - 2.0 * inset, PAPER_B - PAPER_T)
    }

    /// The spine's shade over a scan that fills the paper, so it bends into the binding too.
    pub fn spine_over(&self, out: &mut Vec<Draw>) {
        let (x, y, w, h) = self.paper();
        if READER.with(|r| r.get()) && FLAT.with(|f| f.get()) && NARROW.with(|n| n.get()) == 0 {
            let mid = (x + w / 2.0).round();
            fold_shade(out, mid, y, y + h, 1.0);
            if staples_here() {
                staple_pair(out, mid - 1.0, y, h, 1.0);
            }
            return;
        }
        // Shaded right into the round corners: the scan's own corners are cut round.
        spine_shade(out, x, y, y + h, true, 1.0, false);
        // the booklet's staples over the scan too, where the page has them, in its own
        // holes (Roy 5-dec)
        if staples_here() {
            let (dx, dy) = STAPLE_SHIFT.with(|s| s.get());
            staple_pair(out, x + 1.0 + dx, y + dy, h, 1.0);
        }
    }

    /// The booklet's cover as a page of its own (the Instructions reader opens on it).
    pub fn reader_cover(&self, out: &mut Vec<Draw>) {
        let cx = self.begin_bare(out);
        let (px, py, pw, ph) = self.paper();
        out.extend(cover_of(&[Draw::Rect { x: px + PAPER_ROUND, y: py, w: pw - PAPER_ROUND, h: ph, colour: [1.0, 1.0, 1.0, 1.0] }], true));
        self.finish_bare(out, cx);
    }

    /// The RetroAchievements booklet's cover as a page of its own.
    pub fn reader_ra_cover(&self, out: &mut Vec<Draw>) {
        let cx = self.begin_bare(out);
        let (px, py, pw, ph) = self.paper();
        out.extend(cover_of_tail(&[Draw::Rect { x: px + PAPER_ROUND, y: py, w: pw - PAPER_ROUND, h: ph, colour: [1.0, 1.0, 1.0, 1.0] }], false, TAIL_RA_COVER));
        self.finish_bare(out, cx);
    }

    /// The RetroAchievements booklet's black back, the RA mark low in the middle.
    pub fn reader_ra_back(&self, out: &mut Vec<Draw>) {
        let cx = self.begin_bare(out);
        let (px, py, pw, ph) = self.paper();
        out.extend(cover_of_tail(&[Draw::Rect { x: px + PAPER_ROUND, y: py, w: pw - PAPER_ROUND, h: ph, colour: [1.0, 1.0, 1.0, 1.0] }], false, TAIL_RA_BACK));
        self.finish_bare(out, cx);
    }

    /// The SNES booklet's cover (`back` false) or back: the real scan, one page wide.
    pub fn reader_narrow(&self, out: &mut Vec<Draw>, tex: Option<(TexId, u32, u32)>, alpha: f32, back: bool) {
        let cx = self.begin_bare(out);
        let (px, py, pw, ph) = self.paper();
        let x = if back { px + pw / 2.0 } else { px };
        // While the scan is still coming, a ghost of a cover breathes on the paper, as the
        // pages' text lines do (Roy 21-nov); the scan fades in over it.
        if alpha < 1.0 {
            let ink = self.ink();
            let breathe = 0.5 + 0.5 * (self.now as f32 / 520.0).sin();
            let c = [ink.dim[0], ink.dim[1], ink.dim[2], 0.22 * (1.0 - alpha) * (0.55 + 0.45 * breathe)];
            let w = pw / 2.0;
            let mut block = |bx: f32, by: f32, bw: f32, bh: f32| {
                out.push(Draw::Rect { x: (x + bx).round(), y: (py + by).round(), w: bw.round(), h: bh.round(), colour: c });
            };
            if back {
                block(w * 0.4, ph * 0.70, w * 0.2, w * 0.2);
                block(w * 0.18, ph * 0.70 + w * 0.2 + 16.0, w * 0.64, 6.0);
                block(w * 0.32, ph * 0.70 + w * 0.2 + 30.0, w * 0.36, 6.0);
            } else {
                block(24.0, 28.0, w - 48.0, ph * 0.40);
                block(w * 0.3, ph * 0.62, w * 0.4, 8.0);
                block(24.0, ph - 70.0, 30.0, 30.0);
                block(w - 24.0 - w * 0.42, ph - 52.0, w * 0.42, 14.0);
            }
        }
        if let Some(tex) = tex {
            out.push(Draw::Tex { x: x.round(), y: py.round(), w: tex.1 as f32, h: tex.2 as f32, tex: tex.0, alpha });
        }
        if back {
            staple_crown(out, px + pw - 3.0, py, ph, 1.0);
        } else {
            let (x, y, _, h) = self.paper();
            spine_shade(out, x, y, y + h, true, 1.0, false);
            staple_crown(out, x + 1.0, y, h, 1.0);
        }
        self.finish_bare(out, cx);
    }

    /// The booklet's back: the plain card the cover is printed on, the staples at the spine.
    pub fn reader_back(&self, out: &mut Vec<Draw>) {
        let cx = self.begin_bare(out);
        let (px, py, pw, ph) = self.paper();
        let x0 = px;
        out.push(Draw::Rect { x: x0, y: py, w: pw, h: ph, colour: [0.17, 0.16, 0.17, 1.0] });
        if staples_here() {
            cover_staples(out, x0, py, ph);
        }
        self.finish_bare(out, cx);
    }

    /// The paper alone, for a page that fills it (the manual's scans): no header.
    pub fn begin_bare(&self, out: &mut Vec<Draw>) -> BookCtx {
        let paper = out.len();
        book_paper(out, self.canvas, self.ink(), 0.0, true, 1.0);
        let motion = motion_for(self.key, None, self.depth, self.over_game, 0.0, 0.0, self.now);
        let start = out.len();
        BookCtx { start, paper, motion }
    }

    /// As `finish`, for a page that fills the paper: no foot, no legend.
    pub fn finish_bare(&self, out: &mut Vec<Draw>, cx: BookCtx) {
        let words: Vec<Draw> = out.drain(cx.start..).collect();
        if cx.motion.turn_alpha < 1.0 {
            out.extend(turn_shadow(self.canvas, 0.0, cx.motion.turn_x, cx.motion.turn_alpha));
        }
        let at = out.len();
        out.extend(words);
        shift(&mut out[at..], cx.motion.turn_x, 0.0, cx.motion.turn_alpha);
        MOVED.with(|c| c.set((cx.motion.turn_x.round(), 0.0, cx.motion.turn_alpha)));
        if self.now != 0 {
            shift(&mut out[cx.paper..], cx.motion.paper_x, cx.motion.paper_y, 1.0);
            let mut page: Vec<Draw> = out.drain(cx.paper..).collect();
            let kind = NARROW.with(|n| n.get());
            if kind != 0 {
                // one page wide: half of the paper, centred (the other half is not there)
                // (the paper has already been moved as the booklet comes in: cut where it is now)
                let (px, _, pw, _) = self.paper();
                let mid = px + pw / 2.0 + cx.motion.paper_x.round();
                // (the paper is already one page wide: its shadow reaches past the cut and is
                // kept whole, corners and all; Roy 22-nov: the closed booklet missed it there)
                let is_dark = |d: &Draw| matches!(d, Draw::Rect { w, colour, .. } if *w > 100.0 && colour[3] < 0.1 && colour[0] < 0.01);
                let dark: Vec<Draw> = page.iter().filter(|d| is_dark(d)).cloned().collect();
                let rest: Vec<Draw> = page.into_iter().filter(|d| !is_dark(d)).collect();
                if kind == 1 {
                    page = clip_x(&rest, f32::MIN / 4.0, mid);
                    page.splice(0..0, dark);
                    shift(&mut page, pw / 4.0, 0.0, 1.0);
                } else {
                    page = clip_x(&rest, mid, f32::MAX / 4.0);
                    page.splice(0..0, dark);
                    shift(&mut page, -pw / 4.0, 0.0, 1.0);
                }
            }
            let m = cx.motion;
            tilted(out, page_turn(page), m.tilt, self.canvas.w * 0.5 + m.paper_x, m.paper_y + self.canvas.h * 0.5);
        }
    }

    /// The page's number printed small at (`right`, `bottom`): in a block of ink, or plain.
    pub fn badge(&self, out: &mut Vec<Draw>, right: f32, bottom: f32, boxed: bool) {
        let Some(c) = self.page_number() else { return };
        let ink = self.ink();
        with_book(|book| {
            let s = page_text(c);
            let nw = number_width(book, &s);
            let (bw, bh) = (nw + 16.0, 24.0);
            let (bx, by) = (right - bw, bottom - bh);
            // The digits' ink sits a little low in their face: up, to sit in the middle.
            let y = (by + bh / 2.0 - row_cap_centre()).round() - 2.0;
            if boxed {
                rect(out, bx, by, bw, bh, ink.bar);
                draw_number(out, book, &s, bx + 8.0, y, ink.on_bar);
            } else {
                rect(out, bx, by, bw, bh, fade(ink.wash, 0.85));
                draw_number(out, book, &s, bx + 8.0, y, ink.text);
            }
        });
    }

    fn draw_header(&self, out: &mut Vec<Draw>) {
        let ink = self.ink();
        let (m, r) = self.margins();
        let base = row_baseline();
        let head_base = BOOK_HEAD_RULE - 8.0;
        with_book(|book| {
            // The manual's head is the name alone, in red (no section number, no tabs).
            let hx = self.ox() + MANUAL_LEFT;
            match self.head {
                BookHead::Row(row) => {
                    if let Some(&(tex, w, h)) = book.get(book_heads() + row.index()) {
                        tint(out, tex, hx - 1.0, head_base - BOOK_LINE_BASE, w, h, MANUAL_RED);
                    }
                }
                BookHead::Face((tex, w, h)) => {
                    tint(out, tex, hx - MENU_PAD as f32, head_base - base, w, h, MANUAL_RED)
                }
                BookHead::None => {}
            }
        });
        // The head rule runs as far as the foot rule, out to the page number (Roy 20-nov).
        rect(out, self.ox() + MANUAL_LEFT, BOOK_HEAD_RULE, MANUAL_RIGHT - MANUAL_LEFT, 4.0, ink.text);
    }

    /// This page's section number: the row it was opened from, else its chapter.
    pub fn path(&self) -> Option<String> {
        match self.head {
            BookHead::Row(row) => book_row_number(row).or_else(|| self.chapter.map(chapter_text)),
            _ => self.chapter.map(chapter_text),
        }
    }

    /// This page's number in the booklet, at the foot's right.
    pub fn page_number(&self) -> Option<usize> {
        book_page_of(&self.path()?, self.sheet)
    }

    /// The number of the `i`th row of this page's own list: "8.3.1".
    pub fn sub_number(&self, i: usize) -> String {
        match self.path() {
            Some(p) => format!("{p}.{}", i + 1),
            None => format!("{}.", i + 1),
        }
    }

    /// The top of the `i`th row on screen.
    pub fn row_top(&self, i: usize) -> f32 {
        let top = if self.tabbed { BOOK_TABBED_TOP } else { BOOK_ROWS_TOP };
        top + BOOK_PITCH * i as f32
    }

    /// The tab row under the header, the open one a block of ink: faces as `book_tab_face`.
    pub fn tabs(&self, out: &mut Vec<Draw>, tabs: &[(TexId, u32, u32)], lit: usize) {
        let ink = self.ink();
        let (m, r) = self.margins();
        let widths: Vec<u32> = tabs.iter().map(|t| t.1).collect();
        for (i, (&(tex, w, h), (x, cell))) in tabs.iter().zip(tab_cells(&widths, m, r)).enumerate() {
            let colour = if i == lit {
                rect(out, x, BOOK_TABS_Y, cell, BOOK_TABS_H, ink.bar);
                ink.on_bar
            } else {
                ink.dim
            };
            tint(out, tex, (x + (cell - w as f32) / 2.0 - 1.0).round(), BOOK_TABS_Y, w, h, colour);
        }
    }

    /// One numbered row: the block of ink when chosen, the number, the name, dot leaders and
    /// the value at the right margin. `faded` greys a row that takes no input.
    #[allow(clippy::too_many_arguments)]
    pub fn row(
        &self,
        out: &mut Vec<Draw>,
        cx: &BookCtx,
        i: usize,
        number: &str,
        name: Option<(TexId, u32, u32)>,
        lit: bool,
        faded: bool,
        value: BookValue,
    ) {
        let ink = self.ink();
        let (m, r) = self.margins();
        let row_top = self.row_top(i);
        if lit {
            let y = glide(row_top, cx.motion.turning, self.now);
            rect(out, m, y, r - m, BOOK_PITCH, ink.bar);
        }
        let centre = row_cap_centre();
        let y = (row_top + BOOK_PITCH / 2.0 - centre).round();
        let a = if faded { 0.45 } else { 1.0 };
        let colour = fade(if lit { ink.on_bar } else { ink.text }, a);
        let grey = fade(if lit { fade(ink.on_bar, 0.7) } else { ink.dim }, a);
        let pad = MENU_PAD as f32;
        with_book(|book| {
            draw_number(out, book, number, m + BOOK_IN, y, grey);
            let name_x = self.ox() + BOOK_NAME_X.max(BOOK_M + BOOK_IN + number_width(book, number) + 14.0);
            let mut end = name_x;
            if let Some((tex, w, h)) = name {
                tint(out, tex, name_x - pad, y, w, h, colour);
                end = name_x + w as f32 - 2.0 * pad;
            }
            let right = r - BOOK_IN;
            let start = match value {
                BookValue::None => None,
                BookValue::Text((tex, w, h)) => {
                    let x = right + pad - w as f32;
                    tint(out, tex, x, y, w, h, colour);
                    Some(x + pad)
                }
                BookValue::Icon((tex, w, h)) => {
                    let x = right - w as f32;
                    tint(out, tex, x, (row_top + BOOK_PITCH / 2.0 - h as f32 / 2.0).round(), w, h, colour);
                    Some(x)
                }
                BookValue::Check(faces, on, key) => {
                    let x = right - faces[0].1 as f32;
                    check_box(out, key, on, faces, x, row_top + BOOK_PITCH / 2.0, colour, self.now);
                    Some(x)
                }
            };
            if let Some(s) = start {
                let dots = if lit { fade(ink.on_bar, 0.6) } else { fade(ink.dim, 0.8) };
                leaders(out, book, end + 8.0, s - 8.0, y + row_baseline(), fade(dots, a));
            }
        });
    }

    /// Words of the page's own, white, tinted in the ink (or grey when `dim`).
    pub fn text(&self, out: &mut Vec<Draw>, f: (TexId, u32, u32), x: f32, y: f32, dim: bool) {
        let ink = self.ink();
        tint(out, f.0, x, y, f.1, f.2, if dim { ink.dim } else { ink.text });
    }

    /// The footer and legend; the page's words turn in, the thumb tabs and legend stay.
    pub fn finish(
        &self,
        out: &mut Vec<Draw>,
        cx: BookCtx,
        help: Option<(TexId, u32, u32)>,
        legend: &[(TexId, u32)],
    ) {
        let ink = self.ink();
        let words: Vec<Draw> = out.drain(cx.start..).collect();
        if cx.motion.turn_alpha < 1.0 {
            out.extend(turn_shadow(self.canvas, 0.0, cx.motion.turn_x, cx.motion.turn_alpha));
        }
        let at = out.len();
        out.extend(words);
        shift(&mut out[at..], cx.motion.turn_x, 0.0, cx.motion.turn_alpha);
        MOVED.with(|c| c.set((cx.motion.turn_x.round(), 0.0, cx.motion.turn_alpha)));
        book_foot(out, self.canvas, ink, self.page_number(), help, legend);
        // A page drawn without a clock (now 0) stays where it lies: it cannot come up.
        if self.now != 0 {
            shift(&mut out[cx.paper..], cx.motion.paper_x, cx.motion.paper_y, 1.0);
            let page: Vec<Draw> = out.drain(cx.paper..).collect();
            let m = cx.motion;
            tilted(out, page_turn(page), m.tilt, self.canvas.w * 0.5 + m.paper_x, m.paper_y + self.canvas.h * 0.5);
        }
    }

}

/// The foot of every booklet page: the help line over the rule, then the legend from the left
/// margin and the page number at the right one, on one line under the rule.
pub fn book_foot(out: &mut Vec<Draw>, canvas: Canvas, ink: Ink, page_no: Option<usize>, help: Option<(TexId, u32, u32)>, legend: &[(TexId, u32)]) {
    let ox = canvas.centred(OUT_W as f32).round();
    let (m, r) = (ox + BOOK_M, ox + BOOK_R);
    let page_no = MANUAL_PAGE_NO.with(|c| c.take()).or(page_no);
    if let Some((tex, w, h)) = help {
        tint(out, tex, ox + MANUAL_LEFT - 1.0, BOOK_HELP_BASE - BOOK_LINE_BASE, w, h, ink.dim);
    }
    let _ = r;
    let _ = legend;
    let marks = SCROLL_MARKS.with(|c| c.take());
    if let Some(c) = page_no {
        with_book(|book| {
            let s = page_text(c);
            let nw = number_width(book, &s);
            let y = (BOOK_HELP_BASE - row_baseline()).round();
            let mut right = ox + MANUAL_RIGHT;
            // A page that scrolls: ˄ 4 ˅, close to it; the arrow that leads nowhere is gone, the
            // number stays put (Roy 22-nov).
            if let Some((up, down, can_up, can_down, side)) = marks {
                // (on the digits' middle, which sits 2 px under the legend's: Roy 22-nov)
                let mid = BOOK_LEGEND_TOP + HINT_H as f32 / 2.0 + 2.0;
                // (the arrow's face has room round it: its ink ends where a plain page number's does)
                let (gap, pad) = if side { (PAGE_MARK_GAP, PAGE_MARK_PAD) } else { (SCROLL_MARK_GAP, SCROLL_MARK_PAD) };
                let dx = right + pad - down.1 as f32;
                if can_down {
                    tint(out, down.0, dx.round(), (mid - down.2 as f32 / 2.0).round(), down.1, down.2, ink.dim);
                }
                right = dx - gap;
                let ux = right - nw - gap - up.1 as f32;
                if can_up {
                    tint(out, up.0, ux.round(), (mid - up.2 as f32 / 2.0).round(), up.1, up.2, ink.dim);
                }
            }
            draw_number(out, book, &s, right - nw, y, ink.text);
        });
    }
}

/// The gap between the page number and its scroll arrows.
const SCROLL_MARK_GAP: f32 = -12.0;
/// How far the down arrow's face reaches past its ink on the right, less the digits' own.
const SCROLL_MARK_PAD: f32 = 10.0;

/// The same for pages that turn sideways (< A2 >), whose arrows' faces lie the other way.
const PAGE_MARK_GAP: f32 = 3.0;
const PAGE_MARK_PAD: f32 = -3.0;

type Mark = (TexId, u32, u32);

thread_local! {
    /// A page whose number in the manual is its own: the next foot prints it.
    static MANUAL_PAGE_NO: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}

/// The next foot prints `n` as the page's number (the manual's own numbering).
pub fn manual_page_no(n: usize) {
    MANUAL_PAGE_NO.with(|c| c.set(Some(n)));
}

thread_local! {
    static SCROLL_MARKS: std::cell::Cell<Option<(Mark, Mark, bool, bool, bool)>> = const { std::cell::Cell::new(None) };
}

/// The page being drawn scrolls: the next foot puts up and down arrows round its page number.
pub fn book_scroll_marks(up: Mark, down: Mark, can_up: bool, can_down: bool) {
    SCROLL_MARKS.with(|c| c.set(Some((up, down, can_up, can_down, false))));
}

/// The pages turn sideways (the achievements): the next foot puts < and > round its number.
pub fn book_page_marks(left: Mark, right: Mark, can_left: bool, can_right: bool) {
    SCROLL_MARKS.with(|c| c.set(Some((left, right, can_left, can_right, true))));
}

/// The legend alone, in the foot from the left margin.
pub fn book_legend(out: &mut Vec<Draw>, canvas: Canvas, colour: [f32; 4], legend: &[(TexId, u32)]) {
    let mut x = canvas.centred(OUT_W as f32).round() + BOOK_M;
    for &(tex, w) in legend {
        out.push(Draw::Tint { x: x.round(), y: BOOK_LEGEND_TOP, w: w as f32, h: HINT_H as f32, tex, colour });
        x += w as f32 + BOOK_LEGEND_GAP;
    }
}

/// A help line for a booklet page: 12 px, grey, cut to the page's width.
pub fn book_help_face(line: &str) -> UndoFace {
    book_hint_line(line)
}

/// The chapter a menu row belongs to, for pages opened from it.
/// A page drawn outside `BookPage` (the list pages: Gravy Manager, Time Zone, WPS) still
/// lies on the held booklet: everything from `from` on is its paper, which comes up, turns
/// over from the page before and turns back as every booklet page does (Roy 21-nov).
pub fn book_turn(out: &mut Vec<Draw>, from: usize, key: usize, depth: usize, canvas: Canvas, now: u64) {
    if from > out.len() || now == 0 {
        return;
    }
    let m = motion_for(key, None, depth, false, 0.0, 0.0, now);
    shift(&mut out[from..], m.paper_x, m.paper_y, 1.0);
    let page: Vec<Draw> = out.drain(from..).collect();
    tilted(out, page_turn(page), m.tilt, canvas.w * 0.5 + m.paper_x, m.paper_y + canvas.h * 0.5);
}

pub fn book_chapter(row: QuickRow, in_game_now: bool) -> Option<usize> {
    if in_game_now {
        return game_chapter_of(row).or(Some(game_chapters()));
    }
    if row.page() == QuickRow::MAIN {
        return QuickRow::MAIN.iter().position(|m| *m == row).map(|p| p + 1);
    }
    chapter(row, &[])
}

/// Where the page number ends for a page whose text column ends at `r`: out at the paper's edge.
pub fn book_no_right(r: f32) -> f32 {
    r + (BOOK_NO_R - BOOK_R)
}

pub fn book_page_number(out: &mut Vec<Draw>, page_no: Option<usize>, right: f32, colour: [f32; 4]) {
    let page_no = MANUAL_PAGE_NO.with(|c| c.take()).or(page_no);
    let Some(c) = page_no else { return };
    // (the manual's foot: the number at the right margin, on the help line's baseline)
    let right = right - book_no_right(BOOK_R) + MANUAL_RIGHT;
    with_book(|book| {
        let s = page_text(c);
        let nw = number_width(book, &s);
        let y = (BOOK_HELP_BASE - row_baseline()).round();
        draw_number(out, book, &s, right - nw, y, [colour[0].min(0.1), colour[1].min(0.1), colour[2].min(0.1), colour[3]]);
    });
}

/// A tab's name as the booklet sets it: "1.1  Shelf" (a tab is a section), or the name alone
/// for the steps of one job (Screen Calibration).
pub fn book_tab_face(number: Option<&str>, name: &str) -> UndoFace {
    // All caps, spaced like the headings (Roy 19-nov).
    let line = match number {
        Some(n) => format!("{n}  {}", name.to_uppercase()),
        None => name.to_uppercase(),
    };
    book_line(&line, TAB_CAPS_PX, TAB_CAPS_TRACK, BOOK_TABS_H as u32, 20.0)
}

impl BookPage {
    /// The header alone (number, name, thick rule), for a page that lays its own ground.
    pub fn header_only(&self, out: &mut Vec<Draw>) {
        self.draw_header(out);
    }

    /// The footer alone: its rule, the help line and the page's number.
    pub fn footer_only(&self, out: &mut Vec<Draw>, help: Option<(TexId, u32, u32)>) {
        book_foot(out, self.canvas, self.ink(), self.page_number(), help, &[]);
    }

    /// A row's number in the 13 px digits, on the row face's baseline at `y`.
    pub fn number(&self, out: &mut Vec<Draw>, s: &str, x: f32, y: f32, colour: [f32; 4]) {
        with_book(|book| {
            draw_number(out, book, s, x, y, colour);
        });
    }

    /// Where a row face sits for a row whose top is `row_top`, `pitch` tall.
    pub fn face_y(row_top: f32, pitch: f32) -> f32 {
        (row_top + pitch / 2.0 - row_cap_centre()).round()
    }

    /// Where a row's name starts after its number `s`, as on every page.
    pub fn name_x_for(s: &str) -> f32 {
        with_book(|book| BOOK_NAME_X.max(BOOK_M + BOOK_IN + number_width(book, s) + 14.0))
    }

    pub const LEGEND_TOP: f32 = BOOK_LEGEND_TOP;
    pub const NAME_X: f32 = BOOK_NAME_X;
    pub const TABS_Y: f32 = BOOK_TABS_Y;
}

/// A stand-in print showing through the paper (Roy 21-nov), for pages with no page of the
/// menu behind them: a page of rows, mirrored, faint and soft, on the booklet's own lines.
/// One face the size of the page, made once.
fn wear_face() -> UndoFace {
    let (w, h) = ((PAPER_R - PAPER_L) as usize, (PAPER_B - PAPER_T) as usize);
    let mut ink = vec![0f32; w * h];
    let put = |face: &UndoFace, ox: f32, oy: f32, k: f32, ink: &mut Vec<f32>| {
        let (fw, fh) = (face.w as usize, face.h as usize);
        for y in 0..fh {
            for x in 0..fw {
                let a = face.rgba[(y * fw + x) * 4 + 3] as f32 / 255.0 * k;
                let (tx, ty) = (ox as usize + x, oy as usize + y);
                if a > 0.0 && tx < w && ty < h {
                    // mirrored about the print's middle, as the page behind shows
                    let mx = (MANUAL_LEFT + MANUAL_RIGHT - 2.0 * PAPER_L) as usize - 1 - tx;
                    if mx < w {
                        ink[ty * w + mx] = ink[ty * w + mx].max(a);
                    }
                }
            }
        }
    };
    // The manual's Device page (Roy 28-nov), as the page behind shows it.
    let at = |line: &str, px: f32, bold: bool, x: f32, base: f32, k: f32, ink: &mut Vec<f32>| {
        let f = manual_line(line, px, bold);
        put(&f, x - 1.0 - PAPER_L, base - (px * 1.1).round() - PAPER_T, k, ink);
    };
    at("Device", 18.0, true, MANUAL_LEFT, BOOK_HEAD_RULE - 8.0, 1.0, &mut ink);
    let rule = UndoFace { rgba: [0u8, 0, 0, 255].repeat(((MANUAL_RIGHT - MANUAL_LEFT) * 4.0) as usize), w: (MANUAL_RIGHT - MANUAL_LEFT) as u32, h: 4 };
    put(&rule, MANUAL_LEFT - PAPER_L, BOOK_HEAD_RULE - PAPER_T, 0.9, &mut ink);
    let values = ["On", "1 min", "10 min", "On", "On", "On", "Off", ""];
    let mut y = 82.0;
    for (n, (row, value)) in MANUAL_ROWS[10..18].iter().zip(values).enumerate() {
        at(&format!("({}) {}", n + 1, row.1), 15.0, true, MANUAL_LEFT + 8.0, y, 0.8, &mut ink);
        at(row.2, MANUAL_PX, false, MANUAL_LEFT + 32.0, y + 17.0, 0.8, &mut ink);
        if !value.is_empty() {
            let v = manual_line(value, MANUAL_PX, true);
            put(&v, MANUAL_RIGHT - (v.w as f32 - 8.0) - PAPER_L, y - 16.0 - PAPER_T, 0.8, &mut ink);
        }
        y += 38.0;
    }
    at(MANUAL_LIST_HELP, MANUAL_PX - 2.5, false, MANUAL_LEFT, BOOK_HELP_BASE, 0.7, &mut ink);
    // soft, as print seen through paper is: three box blurs
    for _ in 0..3 {
        let src = ink.clone();
        for py in 2..h - 2 {
            for px in 2..w - 2 {
                let mut sum = 0.0;
                for dy in 0..5 {
                    for dx in 0..5 {
                        sum += src[(py + dy - 2) * w + px + dx - 2];
                    }
                }
                ink[py * w + px] = sum / 25.0;
            }
        }
    }
    let mut rgba = vec![0u8; w * h * 4];
    for i in 0..w * h {
        rgba[i * 4 + 3] = (ink[i] * GHOST_ALPHA * 2.0 * 255.0).min(255.0) as u8;
        // the paper's own grain, as a printed page has it (Roy 28-nov)
        let hsh = (i as u32).wrapping_mul(2654435761).rotate_left(13) ^ 0x9e37_79b9;
        let hsh = hsh.wrapping_mul(0x85eb_ca6b) >> 24;
        if hsh < 9 {
            rgba[i * 4 + 3] = rgba[i * 4 + 3].max(8 + hsh as u8 * 2);
        }
    }
    UndoFace { rgba, w: w as u32, h: h as u32 }
}

/// Sim only (SLOT_SIM_ZOOM=0.5): the booklet drawn smaller and moved right, so a leaf that
/// opens out past the screen's left edge can be watched whole.
fn sim_zoom(draws: &mut [Draw]) {
    static Z: std::sync::OnceLock<Option<f32>> = std::sync::OnceLock::new();
    let Some(k) = *Z.get_or_init(|| std::env::var("SLOT_SIM_ZOOM").ok().and_then(|v| v.parse().ok())) else { return };
    let (ox, oy) = (640.0 - 626.0 * k - 8.0, 240.0 * (1.0 - k));
    for d in draws.iter_mut() {
        match d {
            Draw::Rect { x, y, w, h, .. }
            | Draw::Tex { x, y, w, h, .. }
            | Draw::Part { x, y, w, h, .. }
            | Draw::Turned { x, y, w, h, .. }
            | Draw::Tint { x, y, w, h, .. }
            | Draw::Shade { x, y, w, h, .. }
            | Draw::Light { x, y, w, h, .. } => {
                *x = ox + *x * k;
                *y = oy + *y * k;
                *w *= k;
                *h *= k;
            }
            Draw::Slice { x, y, w, h, slant, .. } => {
                *x = ox + *x * k;
                *y = oy + *y * k;
                *w *= k;
                *h *= k;
                slant[0] *= k;
                slant[1] *= k;
            }
            Draw::Tilt { x, y, .. } => {
                *x = ox + *x * k;
                *y = oy + *y * k;
            }
            _ => {}
        }
    }
}

/// The next pages bring their own print showing through (the achievements booklet draws
/// its neighbour page): no stand-in print on them.
pub fn book_no_wear(on: bool) {
    NO_WEAR.with(|c| c.set(on));
}

// ---- v1.3.2 system menu faces (verbatim from gravy-final) ----
pub fn sys_quick_label_face(row: QuickRow, _lit: bool) -> UndoFace {
    match row {
        QuickRow::Wallpaper => return sys_quick_text_face("Theme", FACE_INK),
        QuickRow::General => return sys_quick_text_face("General Settings", FACE_INK),
        _ => {}
    }
    if row.heading() {
        return sys_heading_face(row.label());
    }
    sys_quick_text_face(row.label(), FACE_INK)
}

/// A list heading on a menu page: the help line's size, low in a row's face so it sits just
/// over the rows it names.
fn sys_heading_face(label: &str) -> UndoFace {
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

/// A network's name as a menu row: its own capitals kept, cut with an ellipsis at `max_w`.
pub fn sys_quick_name_face(name: &str, max_w: u32) -> UndoFace {
    let Some(font) = text::label_font() else {
        return UndoFace { rgba: Vec::new(), w: 0, h: 0 };
    };
    let fit = |s: &str| text::fit_keep_case(font, s, OUT_W as f32, 1, QUICK_PX, QUICK_PX);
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

pub fn sys_quick_value_face(text: &str, _lit: bool) -> UndoFace {
    sys_quick_text_face(text, FACE_INK)
}

pub fn sys_quick_text_face(label: &str, colour: [u8; 3]) -> UndoFace {
    let Some(font) = text::label_font() else {
        return UndoFace {
            rgba: Vec::new(),
            w: 0,
            h: 0,
        };
    };
    let layout = text::fit(font, label, OUT_W as f32, 1, QUICK_PX, QUICK_PX);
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
pub fn sys_quick_help_face(row: QuickRow) -> Option<UndoFace> {
    sys_help_line_face(row.help()?)
}

/// A help line in white for tinting, as the menus' under their rows: for the pages that say
/// what is going on over their legend.
pub fn sys_help_line_face(line: &str) -> Option<UndoFace> {
    let line = &line.to_uppercase();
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

/// The switch in white: off is an outlined pill with the knob on the left, on is a filled pill
/// with the knob cut out on the right.
pub fn sys_quick_switch_face(on: bool) -> UndoFace {
    const SS: usize = 4;
    let (w, h) = (SYS_SWITCH_W as usize, SYS_SWITCH_H as usize);
    let r = h as f32 / 2.0;
    let pill = |x: f32, y: f32| -> f32 {
        // Signed distance to the pill's outline, negative inside.
        let cx = x.clamp(r, w as f32 - r);
        ((x - cx).powi(2) + (y - r).powi(2)).sqrt() - r
    };
    let knob_r = if on { r - 3.0 } else { r - 4.5 };
    let knob_x = if on { w as f32 - r } else { r };
    let mut rgba = vec![0u8; w * h * 4];
    for py in 0..h {
        for px in 0..w {
            let mut cover = 0.0f32;
            for sy in 0..SS {
                for sx in 0..SS {
                    let x = px as f32 + (sx as f32 + 0.5) / SS as f32;
                    let y = py as f32 + (sy as f32 + 0.5) / SS as f32;
                    let d = pill(x, y);
                    let knob = ((x - knob_x).powi(2) + (y - r).powi(2)).sqrt() - knob_r;
                    let ink = if on {
                        d <= 0.0 && knob > 0.0
                    } else {
                        (d <= 0.0 && d > -SWITCH_STROKE) || knob <= 0.0
                    };
                    if ink {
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
        w: SYS_SWITCH_W,
        h: SYS_SWITCH_H,
    }
}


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
