<div align="center">

<p><picture><source media="(prefers-color-scheme: light)" srcset=".github/resources/gravy/v1.5/logo-light.png"><img src=".github/resources/gravy/v1.3/logo.png" width="220" alt="slot. x GRAVY"></picture></p>

<p><picture><source media="(prefers-color-scheme: light)" srcset=".github/resources/gravy/showcase/slogan-light.png"><img src=".github/resources/gravy/showcase/slogan-dark.png" width="260" alt="Just as you remember it."></picture></p>

A bespoke CFW for Anbernic devices, built&nbsp;on&nbsp;[**slot.**](https://github.com/BrandonKowalski/slot) with extra gravy.<br>
Designed for 4:3 and 3:2 screens.

<p><a href="https://roygravy.github.io/slot-x-gravy/"><picture><source media="(prefers-color-scheme: light)" srcset=".github/resources/gravy/showcase/button-light.png"><img src=".github/resources/gravy/showcase/button-dark.png" width="236" alt="Open the showcase"></picture></a></p>

<p><img src=".github/resources/gravy/v1.5/hero.gif" width="640" alt="Browsing the shelves and pushing a cart into the slot"></p>

[**Download v1.5.0**](https://github.com/roygravy/slot/releases/latest) · [New in 1.5](#new-in-15) · [What it adds](#what-it-adds) · [Install](#install) · [BIOS files](#bios-files) · [Controls](#controls)

</div>

---

## New in 1.5

### Sega Mega Drive / Genesis <img src=".github/resources/gravy/v1.5/pill-new.png" height="22" alt="NEW IN 1.5">

Mega Drive games have their own shelf, slot and carts. The name on screen depends on the region: Genesis or Mega Drive. The 6-button controller is supported.

<img src=".github/resources/gravy/v1.5/genesis.png" width="100%" alt="The Mega Drive shelf, and Sonic 2 locked on to Sonic &amp; Knuckles">

### GRAVY Manager <img src=".github/resources/gravy/v1.5/pill-improved.png" height="22" alt="IMPROVED IN 1.5">

Manage the console in the browser of a phone or computer. Edit carts, download and upload saves, and view screenshots and achievements. The shelf is updated after every change. In v1.5 it has a new design, with a page per game and a BIOS page that shows which files are missing.

<img src=".github/resources/gravy/v1.5/manager.png" width="100%" alt="GRAVY Manager on a phone: the game list, the page of a game and the BIOS checklist">

### Wear <img src=".github/resources/gravy/v1.5/pill-improved.png" height="22" alt="IMPROVED IN 1.5">

Carts wear with play time, in four stages. The label curls and tears, the plastic yellows and the corners become rounder. To reset the wear of a cart, choose Replace Cart in Cart Studio.

<p align="center"><img src=".github/resources/gravy/v1.5/wear-cart.png" width="640" alt="A worn Super Mario Land cart on the Game Boy shelf"></p>

### Special carts <img src=".github/resources/gravy/v1.5/pill-new.png" height="22" alt="NEW IN 1.5">

Pokémon Pinball and Sonic & Knuckles join Super Game Boy as special carts, each with its own cart model. Insert the Super Game Boy into the SNES slot to choose a Game Boy game.

- **Pokémon Pinball:** The cart is taller than other Game Boy Color carts because it holds a battery. The top stays visible above the slot.
- **Sonic & Knuckles:** Insert Sonic & Knuckles first, then place a Sonic cart on top of it. With Sonic the Hedgehog 2 you play as Knuckles.

<img src=".github/resources/gravy/v1.5/special-carts.png" width="100%" alt="Pokémon Pinball on the Game Boy Color shelf, and Sonic &amp; Knuckles on the Mega Drive shelf">

<p align="center"><img src=".github/resources/gravy/v1.5/super-game-boy.gif" width="640" alt="The Super Game Boy going into the SNES slot, followed by the Game Boy shelf"></p>

### Also in 1.5

- **Standardized game titles:** "Legend of Zelda, The - Link's Awakening" is shown as "The Legend of Zelda: Link's Awakening"
- **Various bug fixes**

---

## What it adds

slot. x GRAVY builds on [slot.](https://github.com/slot-cfw/slot) by Brandon Kowalski and is developed independently of it. slot. now supports 3:2 devices only ([README](https://github.com/slot-cfw/slot#but-i-have-a-non-32-device), [1.16.1](https://github.com/slot-cfw/slot/blob/main/CHANGELOG.md)). slot. x GRAVY fully supports 4:3 and 3:2 screens.

- **More consoles:** NES, SNES, Mega Drive / Genesis and PlayStation, each with its own shelf, slot and carts or discs
- **Game Manuals:** scanned manuals, opened from the in-game menu
- **Console-style menus:** in the style of the console you are playing
- **RetroAchievements:** with your progress and the full list in the in-game menu
- **Cheats:** downloaded automatically and switched on per game
- **Realistic screens:** Dot Matrix, LCD and CRT effects, and Sharp Pixels
- **Game Boy palettes:** DMG, Pocket and Light
- **Cart Studio and Slot Studio:** change the colour and label of a cart, and the colour of a slot
- **The Deck, Favorites and Recents:** shelves for the games you are playing now, your favorites and the games you played last
- **Screen Calibration:** with six test cards
- **Wi-Fi:** downloads labels, cart colours, cheats and manuals, and sets the clock
- **Bluetooth audio:** for wireless headphones and speakers
- **Deep Sleep:** standby for days, with your game kept open

<p align="center"><a href="https://roygravy.github.io/slot-x-gravy/"><picture><source media="(prefers-color-scheme: light)" srcset=".github/resources/gravy/showcase/button-light.png"><img src=".github/resources/gravy/showcase/button-dark.png" width="236" alt="Open the showcase"></picture></a></p>

---

## Install

slot. x GRAVY runs on **BaseOS**, a small Linux that boots from the card in `SD1`. Pick one of two ways:

**One SD card**: everything on the card in `SD1`.

1. Write the latest [BaseOS](https://github.com/pvaibhav/BaseOS/releases/latest) `.img` to an SD card (with [Raspberry Pi Imager](https://www.raspberrypi.com/software/) or [Rufus](https://rufus.ie)) and put it in `SD1`.
2. Power on once. BaseOS expands the storage and then says no frontend was found. Power off.
3. Put the card back in your computer and copy the **contents** of the `slot-x-gravy-v1.5.0` folder from **[slot-x-gravy-v1.5.0.zip](https://github.com/roygravy/slot/releases/download/slot-x-gravy-v1.5.0/slot-x-gravy-v1.5.0.zip)** onto it.

**Two SD cards**: BaseOS in `SD1`, your games on a second card in `SD2`.

1. Write BaseOS to the first card as above and put it in `SD1`.
2. Format the second card as `FAT32` or `exFAT` (MBR) and copy the **contents** of the `slot-x-gravy-v1.5.0` folder onto it. Put it in `SD2`.

Then, on the card with slot. x GRAVY:

- Put your games in `Games/GB`, `Games/GBC`, `Games/GBA`, `Games/NES`, `Games/SNES`, `Games/MD` and `Games/PSX`, and optional label art (PNG, named like the ROM) in the matching `Labels` folders.
- BIOS files: see [BIOS files](#bios-files) below.
- Sonic & Knuckles lock-on: put the Sonic & Knuckles ROM in `Games/MD`, Sonic 1, 2 and 3 as separate `.md` or `.bin` files next to it, and your own `sk2chip.bin` in `BIOS/`. Start Sonic & Knuckles and pick the Sonic game to lock on to it (Sonic 1 gives the "No Way!" screen). A Sonic game started on its own plays on its own.

ROMs must be unzipped; `.zip` and `.7z` are not read.

Coming from v1.1.1 or older? Copy this version onto the card once. From v1.2 on, **GRAVY Manager** installs new versions over Wi-Fi.

---

## BIOS files

Most games play without any of these. A few systems and features need one, as marked. Put them in `BIOS/`, or upload them under **BIOS** in GRAVY Manager. Take them from your own console or cart.

| File | Use |
|---|---|
| `scph5501.bin` `scph5502.bin` `scph5500.bin` | **PlayStation, recommended.** The original BIOS for the US (5501), Europe (5502) and Japan (5500). Use these exact names, one for each region you play. Without it a built-in replacement is used, which does not run every game. |
| `gba_bios.bin` | **Game Boy Advance, recommended.** The original startup screen and the best compatibility. |
| `gb_bios.bin` | **Game Boy, optional.** The original boot logo. |
| `gbc_bios.bin` | **Game Boy Color, optional.** The original boot logo. |
| `SGB1.sfc` `SGB2.sfc` | **Super Game Boy, optional.** The original borders. The files may have any name. Without them slot.'s own borders are used. |
| `sk2chip.bin` | **Mega Drive.** Required for Sonic & Knuckles lock-on. |

---

## Controls

<details>
<summary>Show all buttons</summary>

| Shelf | |
|---|---|
| Left / Right | Move along the shelf |
| Up / Down | Jump to the next letter |
| L1 / R1 | Switch shelf |
| Tap A | Play from the last state |
| Hold A | Start the game fresh |
| Y | Favorite or unfavorite |
| B | On or off The Deck |
| X | Emulator choice (GBA) |
| X | Remove from Recents |
| SELECT | Cart Studio |
| START | Slot Studio |
| MENU | Settings |

| Everywhere | |
|---|---|
| SELECT + Up / Down | Brightness |
| SELECT + Left / Right | Temperature |
| VOL+ / VOL− | Volume |
| SELECT + VOL | Mute |
| POWER | Sleep / wake up |
| Hold POWER | Power off |
| VOL+ and POWER | Screenshot |

| In game | |
|---|---|
| Tap MENU | In-game menu |
| Hold MENU | Save and eject |
| Double tap MENU | Save state switcher |
| SELECT + R1 | Save state |
| SELECT + L1 | Load the newest state |
| Hold L2 | Rewind (not PSX) |
| Hold R2 | Fast-forward (not PSX) |
| Double tap R2 | Hold fast-forward |
| SELECT + B | Screen effects on / off |
| SELECT + L2 / R2 | Palette or screen size |
| L1 / R1 | Full screen (GB, GBC) |
| Hold X / Y | Turbo A / B (GB, GBA, NES) |
| SELECT + MENU | Link cable |
| START + SELECT | Reset the game |

</details>

---

## Credits

- **[slot.](https://github.com/BrandonKowalski/slot)** by Brandon Kowalski, with artwork by Markus and contributions from its community: everything slot. x GRAVY is built on, and most of what it does. slot. x GRAVY is developed independently of it
- **mGBA**, **gpSP**, **Gambatte**, **FCEUmm**, **Snes9x**, **PCSX ReARMed** and **Genesis Plus GX**, the emulator cores (their licenses and sources ship in `System/licenses`)
- **Permanent Marker** by Font Diner (Apache 2.0) for the handwritten titles
- **Liberation Sans** by Red Hat (SIL OFL 1.1), subset as "slot Serial", for the serial sticker on the About page
- The CRT shaders and Blargg's NTSC filter from the **[libretro](https://github.com/libretro)** shader collections
- **[RetroAchievements](https://retroachievements.org)** for the achievements
- Label scans and disc art from the **[LaunchBox Games Database](https://gamesdb.launchbox-app.com)** and its contributors
- Manual scans from **[videogamemanual.com](https://www.videogamemanual.com)** and the **[Internet Archive](https://archive.org)**
- The cheats from the **[libretro-database](https://github.com/libretro/libretro-database)** by the libretro team and contributors (CC BY-SA 4.0)
- **Home Wi-Fi**, the label scraping and linking over the home network come from **[Prashant Vaibhav's fork](https://github.com/pvaibhav/slot)** of slot.
- **Goodboy Galaxy** (demo), **Hauntsfield** and **Mud Warriors**, the free games in the screenshots

Licensed under the same terms as slot.; see [LICENSE](LICENSE).

---

## No affiliation

slot. x GRAVY is a free fan project. It has no connection to or collaboration with Nintendo, Sega, Sony, The Pokémon Company, the makers of the games and handhelds, or any other company, project or person named on this page. None of these parties is involved in slot. x GRAVY.

Nintendo, Game Boy, Game Boy Color, Game Boy Advance, Super Game Boy, Nintendo Entertainment System, Super Nintendo and the names and characters of their games are trademarks of Nintendo. Pokémon is a trademark of Nintendo, Creatures and GAME FREAK. Sega, Mega Drive, Genesis and Sonic the Hedgehog are trademarks of Sega. PlayStation is a trademark of Sony Interactive Entertainment. All other names, logos, labels, manuals, artwork and game images belong to their respective owners and are shown only to demonstrate the software. slot. x GRAVY comes without games and BIOS files.

---

## Use of AI

slot. x GRAVY was made with Claude, an AI model by Anthropic. Every line of code, every pixel of the art and every word that GRAVY adds to slot. was generated by Claude under the direction of Roy Gravy. The text of this page was also generated by Claude.

The recordings and screenshots show the real software, running in a simulator on a computer. The achievements, play times, dates and collection in the images are examples.

All the praise and credit goes to [Brandon](https://github.com/BrandonKowalski/slot) and the very special base he built. slot. x GRAVY is a fork of slot. and runs on [BaseOS](https://github.com/pvaibhav/BaseOS) by Prashant Vaibhav. It is not a collaboration with Brandon Kowalski or Prashant Vaibhav.

**Merry Christmas!**
