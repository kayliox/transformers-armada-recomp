<p align="center">
  <img src="docs/images/hero.jpg" alt="Optimus Prime on the jungle path in Amazon Basin, Direct3D 12 renderer at 21:9" width="100%">
</p>

<h1 align="center">Transformers (PS2): Static Recompilation</h1>

<p align="center">
  <b>Part of Project: Matrix</b>, the project that brings this game to PC. This repository holds the <b>recomp</b> build.<br>
  A second build, made from a full <b>decompilation</b> of the game, is on its way. <a href="#project-matrix">What that means</a>
</p>

<p align="center">
  The 2004 PlayStation 2 game <i>Transformers</i> (released in North America as
  <i>Transformers Armada: Prelude to Energon</i>), statically recompiled to run on Windows and Linux.
</p>

<p align="center">
  <a href="https://github.com/kayliox/transformers-armada-recomp/releases/latest/download/tfa-setup.exe"><img src="https://img.shields.io/badge/Download-Setup%20for%20Windows-2b7bd6?style=for-the-badge&logo=windows&logoColor=white" alt="Download the setup for Windows" height="56"></a>
  &nbsp;
  <a href="https://github.com/kayliox/transformers-armada-recomp/releases/latest/download/tfa-setup-linux"><img src="https://img.shields.io/badge/Download-Setup%20for%20Linux-2b7bd6?style=for-the-badge&logo=linux&logoColor=white" alt="Download the setup for Linux, SteamOS and Bazzite" height="56"></a>
  &nbsp;
  <a href="https://github.com/kayliox/transformers-armada-recomp/releases"><img src="https://img.shields.io/github/downloads/kayliox/transformers-armada-recomp/total?style=for-the-badge&label=downloads&color=444" alt="Total downloads" height="56"></a>
</p>

<p align="center">
  <b>This project is free, and it stays free.</b><br>
  Every coffee goes back into the project: test hardware, tools and hosting.<br>
  If you enjoy it, a coffee helps keep it going.*<br><br>
  <a href="https://buymeacoffee.com/kayliox"><img src="https://cdn.buymeacoffee.com/buttons/v2/default-yellow.png" alt="Buy me a coffee (optional, see the note at the bottom)" height="80"></a>
</p>

<p align="center">
  <a href="https://discord.gg/zgtZ7gBFmQ"><img src="https://img.shields.io/badge/Join%20us%20on-Discord-5865F2?style=for-the-badge&logo=discord&logoColor=white" alt="Join the project's Discord server" height="28"></a>
</p>

<p align="center">
  <a href="https://recomplauncher.com/game/transformers-armada-recomp"><img src="https://recomplauncher.com/assets/press/launcher/badge-dark.svg" alt="Get it on RecompLauncher" height="48"></a>
</p>

<p align="center">
  <b>The setup contains no game.</b> You need your own copy of <b>Transformers (USA, SLUS-20668)</b> as an
  <code>.iso</code> disc image (the European release, SLES-52388, works too, experimentally). The setup installs the tools it needs and builds the game on your PC from your disc.
</p>

<p align="center">
  <a href="https://github.com/kayliox/transformers-armada-recomp/releases"><img src="https://img.shields.io/github/v/release/kayliox/transformers-armada-recomp?label=version" alt="Latest version"></a>
  <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-blue" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/renderer-Direct3D%2012-purple" alt="Direct3D 12">
  <img src="https://img.shields.io/badge/license-GPL--3.0-green" alt="GPL-3.0">
</p>

---

## Trailer

<p align="center">
  <a href="https://www.youtube.com/watch?v=i5nzhxsKbaU"><img src="docs/images/trailer.jpg" alt="Watch the trailer" width="80%"></a>
</p>

## What you get

- **A static recompilation.** The game's PS2 code is translated ahead of time into a Windows program. No emulator to set up.
- **A new Direct3D 12 renderer** with high resolutions, anti-aliasing, supersampling and sharp textures.
- **Widescreen and ultrawide:** 16:9, 21:9 and wider, with the HUD at the screen edges and a field of view slider.
- **High frame rates:** smooth motion up to your screen's refresh rate. The game always runs at its true speed.
- **Longer draw distances:** the forest, the grass and the scenery reach much further than on the PS2.
- **HD textures**, made on your own graphics card from your own disc.
- **Sharp text and new button prompts** for PlayStation, Xbox and keyboard.
- **Keyboard and mouse**, DualSense, DualShock 4 and Xbox controllers, all at the same time.
- **Sound without PS2 emulation**, a settings menu (F1), photo mode (F8) and built-in updates.

## The PS2 and the recomp

Each pair shows the same place. On the left, the original game as it looks on the PlayStation 2 (4:3).
On the right, the recomp at 21:9 with every graphics setting at its maximum.

<table>
  <tr>
    <th>PlayStation 2</th>
    <th>Recomp, 21:9, Ultra</th>
  </tr>
  <tr>
    <td width="36%"><img src="docs/images/ps2-hq.jpg" width="100%" alt="The Autobot HQ on the PS2"></td>
    <td width="64%"><img src="docs/images/pc-hq.jpg" width="100%" alt="The Autobot HQ in the recomp at 21:9"></td>
  </tr>
  <tr>
    <td width="36%"><img src="docs/images/ps2-minicons.jpg" width="100%" alt="The HQ Mini-Con menu on the PS2"></td>
    <td width="64%"><img src="docs/images/pc-minicons.jpg" width="100%" alt="The HQ Mini-Con menu in the recomp at 21:9"></td>
  </tr>
  <tr>
    <td width="36%"><img src="docs/images/ps2-globe.jpg" width="100%" alt="The mission globe, Amazon selected on the PS2"></td>
    <td width="64%"><img src="docs/images/pc-globe.jpg" width="100%" alt="The mission globe, Amazon selected in the recomp at 21:9"></td>
  </tr>
  <tr>
    <td width="36%"><img src="docs/images/ps2-gate.jpg" width="100%" alt="The warp gate to Amazon Basin on the PS2"></td>
    <td width="64%"><img src="docs/images/pc-gate.jpg" width="100%" alt="The warp gate to Amazon Basin in the recomp at 21:9"></td>
  </tr>
  <tr>
    <td width="36%"><img src="docs/images/ps2-jungle.jpg" width="100%" alt="The jungle path in Amazon Basin on the PS2"></td>
    <td width="64%"><img src="docs/images/pc-jungle.jpg" width="100%" alt="The same jungle path in the recomp at 21:9"></td>
  </tr>
  <tr>
    <td width="36%"><img src="docs/images/ps2-pause.jpg" width="100%" alt="The pause menu in Amazon Basin on the PS2"></td>
    <td width="64%"><img src="docs/images/pc-pause.jpg" width="100%" alt="The pause menu in Amazon Basin in the recomp at 21:9"></td>
  </tr>
</table>

### Text and button prompts

The game's fonts are redrawn sharp, and the button prompts follow the device you use.

<table>
  <tr>
    <td width="22%"><b>PlayStation 2</b></td>
    <td><img src="docs/images/prompts-ps2.jpg" width="100%" alt="The original prompt bar on the PS2"></td>
  </tr>
  <tr>
    <td><b>PC, PlayStation controller</b></td>
    <td><img src="docs/images/prompts-playstation.jpg" width="100%" alt="Sharp text with PlayStation buttons"></td>
  </tr>
  <tr>
    <td><b>PC, Xbox controller</b></td>
    <td><img src="docs/images/prompts-xbox.jpg" width="100%" alt="Sharp text with Xbox buttons"></td>
  </tr>
  <tr>
    <td><b>PC, keyboard and mouse</b></td>
    <td><img src="docs/images/prompts-keyboard.jpg" width="100%" alt="Sharp text with keyboard keys"></td>
  </tr>
</table>

### The settings menu

Press **F1** at any time. Most settings change at once, while you play.

<p align="center">
  <img src="docs/images/menu-graphics.jpg" width="100%" alt="The F1 menu, Graphics page">
</p>

## Project: Matrix

**Project: Matrix** is the whole effort to bring this game to PC. It has two builds:

| | Recomp (this repository) | Decomp build (in development) |
|---|---|---|
| **How it is made** | The PS2 program, translated to C++ by a tool | The game's source code, rebuilt from the original program |
| **Runs on** | A runtime that stands in for the PS2's hardware | The PC directly, with nothing of the PS2 in between |
| **Status** | Released. You can play it today | Being tested by a small group. Public release to come |

The decomp build is planned as a big step up: a new renderer with dynamic shadows and ray tracing, better speed,
online co-op and support for mods. It will have its own download, and it will need your own disc too.

The recomp stays available.

## Limits of the recomp

The recomp plays the whole game, but it still carries part of the PlayStation 2 with it:

- **The PS2's processor is still imitated.** The translated code works on the console's registers and 32 MB of memory,
  so it costs more processor time than a normal PC game.
- **Graphics start from the PS2's drawing commands.** The Direct3D 12 renderer reads them and redraws them in high
  quality. That limits new effects, such as dynamic shadows or ray tracing.
- **No mod support.** Texture packs work.

These come from the method itself. Removing them is what the decomp build is for.

## Original PS2 bugs fixed

Some bugs are in the original game on the PlayStation 2 too. This version fixes them:

- **Antarctica, played again after finishing it, has no music from the first warp gate.** The level music starts at
  a spot on the cliff edge that the game places only on a first visit, so a finished Antarctica stays silent to the
  end. Confirmed on the original game. Here a finished Antarctica keeps that spot, for the music only, without the
  story's radio call. `TF_REVISIT_MUSIC=0` in settings.ini gives the PS2's behaviour back.
- **Deep Amazon: skip the temple, and Cyclonus's fight plays the temple's music.** The level's music moves one step
  at certain spots (the temple, the fight), so a spot you skip leaves the music a step behind. Confirmed on the
  original game. Here each of those spots brings in its own music, whichever way you came. The same holds for
  Antarctica's cliff edge and Starscream's fight. `TF_MUSIC_STEPS=0` in settings.ini gives the PS2's behaviour back.
- **Decepticlones dropped by a dropship can hang frozen in the air.** If a cutscene that freezes the enemies (for
  example a Mini-Con's discovery) starts while a dropship is still carrying Decepticlones in, the game wipes their
  "fall when dropped" instruction, so they stay in mid-air when the ship lets them go. Rare on the PS2 too. Here the
  passengers keep that instruction through the cutscene, so they land and fight.

## Differences from the PS2

A few things behave differently from the original on purpose. Each one can be turned off:

- **Transforming fades the vehicle's engine out over 0.15 seconds.** On the PS2 the engine stops dead.
  `TF_ENGINE_SOFT_STOP=0` in settings.ini gives the cut back.
- **Textures stay smooth up close.** The PS2 shows hard, blocky texels there. F1 > Graphics > Smooth textures, Off.
- **The game starts in its 16:9 mode.** The PS2 starts in 4:3. The game's own Options > Widescreen switches it off.
- **A light touch of the stick walks, a third of the stick runs.** F1 > Controls > Stick response, Off.
- **Moving the mouse up looks up,** whatever a save's Invert Y option says (that option is the controller's).
  F1 > Controls > Invert mouse up / down.

## Requirements

- Windows 10 or 11, 64-bit.
- A graphics card with DirectX 12 and Vulkan (any recent AMD, NVIDIA or Intel card).
- About 15 GB of free disk space.
- Your own disc image of **Transformers (USA)**, `SLUS-20668`. The European release, `SLES-52388` (English,
  French, German, Spanish, Italian), works too, experimentally. The Japanese release does not work yet.

The setup installs everything else for you (Git, Python and the Visual Studio C++ build tools).

**Why the setup builds the game, and where the space goes.** No game code may be shared, so the game is built on
your PC from your own disc. That needs exactly three programs, installed only when missing: Git (0.4 GB), Python
(0.4 GB with its parts) and Microsoft's free C++ Build Tools (6 GB, about 2 GB to download). Then the disc's files
(2.7 GB), the build (2.3 GB, 10 to 25 minutes) and, if you want them, the HD textures (0.6 to 2.3 GB). About 13 GB
in all. After the build, the build's leftover files can be deleted to save space (the setup offers it); the next
update then takes as long as the first build. The setup says all of this before it starts:

<p align="center">
  <img src="docs/images/setup-plan.jpg" width="70%" alt="The setup window: the disc image, the install folder, HD textures, and what the setup does: each program it installs, why, and the space and time in all">
</p>

**On Linux or a Steam Deck** the game can also run without Windows or Proton: see
[Linux and Steam Deck](#linux-and-steam-deck) below.

## Install

1. **Download** `tfa-setup.exe` with the button above.
2. **Run it**, pick your disc image and an install folder, then press **Install**.
   The first build takes about 15 to 25 minutes. Making the HD textures takes longer: pick **Fast** for a quicker
   set, or skip them. Once they start, **Play now** lets you play while the rest is made: the ones you see first
   (the menus, the HQ, the first levels) are made first.
3. **Play.** The setup ends with a Play button. Later, start the game with the desktop shortcut, or with
   **`Transformers Armada.exe`** in the folder you installed into. That is the program to give to Steam or any other
   launcher.

The game checks for updates by itself. When there is one, **F1 > About > Update now** installs it and puts you
back where you were.

Prefer the command line, or want to build it yourself? See **[docs/BUILDING.md](docs/BUILDING.md)**.

## Play from Steam, another launcher, or a Steam Deck

**RecompLauncher:** use the Windows ZIP from Releases. It includes the setup and a
`recomplauncher.json` manifest, so [RecompLauncher](https://github.com/elripalda/RecompLauncher)
can build from your USA disc, show settings and back up saves. See
[the integration guide](docs/RECOMPLAUNCHER.md).

**Any other launcher:** give it **`Transformers Armada.exe`** in the folder you installed into. It starts the game
and stays open until the game closes, so the launcher (and Steam) sees how long you play.

Once the game is built, starting `tfa-setup.exe` again also starts the game, so a launcher such as
[Quiver](https://quiverlauncher.com) that keeps the setup can use it as the game's Play button. Hold **Shift** while
starting it to open the setup's window instead (updates, repair).

**Steam on Windows**

1. In Steam: **Games > Add a Non-Steam Game to My Library > Browse**, pick **`Transformers Armada.exe`** in the
   folder you installed into, then **Add Selected Programs**.
2. Start it from your Steam library like any other game. Steam shows you in game until the game closes, and Steam
   Input (your controller's dead zones, remapping) works in it.

Added the game to Steam before? An entry that points at `tfa-setup.exe` or `TransformersRecomp.exe` keeps working.
If you move or copy the game's folder, point the entry at `Transformers Armada.exe` in the new place.

**Steam Deck (the Windows build, under Proton)**

These steps play the Windows build through Proton. The game also runs on Linux and SteamOS without
Proton: build it in a container and play it there, as in [Linux and Steam Deck](#linux-and-steam-deck)
below. For this Proton route, build the Windows version on a Windows PC first: its setup compiles the game from your
disc.

1. On your Windows PC, install the game with the setup as described above, and play it once.
2. Copy the **whole** folder you installed into (the one with `Transformers Armada.exe` in it) to the Steam Deck, for
   example with a USB drive, a microSD card or a network share. Keep everything inside it: the game finds its saves,
   settings and disc files from where it is, so the copy works on another drive or PC.
   Already have the game on the Deck? Copy its `saves` folder somewhere safe first: copying the PC's folder over it
   replaces the Deck's saves with the PC's.
3. On the Deck, switch to **Desktop Mode**, open **Steam**, then **Games > Add a Non-Steam Game to My Library >
   Browse**. Set the file type to **All Files**, pick **`Transformers Armada.exe`** in the copied folder, then
   **Add Selected Programs**.
4. In your Steam library, open the game's **Properties > Compatibility**, tick **Force the use of a specific Steam
   Play compatibility tool** and choose **Proton Experimental** (or the newest Proton).
5. Go back to **Gaming Mode** and start the game.

Tips for the Deck:

- The settings menu opens with **F1**, or by holding **View** and **Menu** together on the Deck's controls (the
  Deck's buttons work like an Xbox controller).
- In **F1 > Graphics**, the **Low** or **Medium** preset suits the Deck best.
- The game checks for updates under Proton too (**F1 > About**) and says when a new version is out, but it cannot
  update itself there: building needs Windows. Update it on your Windows PC, then copy the folder again (step 2).
- You can also run the game on the Deck without Proton: see the next section.

## Linux and Steam Deck

The game also builds as a Linux program, with both renderers: the new one (as on Windows, drawn through
Vulkan) and "Emulated (PS2)". HD textures and sharp fonts work too: make them with `./tools/make_hd_textures.sh`.

**On a Linux PC:**

1. Get the code: `git clone --recursive https://github.com/kayliox/transformers-armada-recomp`
2. In that folder run `./setup.sh --iso "/path/to/Transformers (USA).iso"`. If tools are missing, it lists them with
   the command that installs them on your distribution; install them and run it again. The first build takes about
   15 to 25 minutes.
3. Play with `./play.sh`. Update with `./update.sh`, or in the game with **F1 > About > Update now**.

**On a Steam Deck:** SteamOS cannot install the build tools: its system is read-only and has no compiler. Build it on
another Linux PC, or on the Deck inside a container (Desktop Mode, Konsole):

```sh
distrobox create -n tfa-build -i ubuntu:24.04
distrobox enter tfa-build        # from here on, in the container: install the tools setup.sh lists, then
./setup.sh --iso "/path/to/Transformers (USA).iso"
```

The container builds the game and nothing else: the build puts the FFmpeg libraries it found beside the executable,
so the folder plays on SteamOS whichever machine or container built it. Add `play.sh` to Steam as a non-Steam game
(**Games > Add a Non-Steam Game to My Library > Browse**, file type **All Files**) and start it from Gaming Mode.
Use Steam's menu for this: on Bazzite 45 and other systems with a newer KDE, the file manager's right-click **Add to
Steam** refuses `play.sh` ("Unsupported file type"). Updates (`./update.sh`, or the game's own **F1 > About > Update
now**) build in the same container by themselves.

A save state is tied to the memory layout of the build that made it, so do not count on moving one between the
Windows and Linux builds; the memory cards move freely (see [docs/PLAYING.md](docs/PLAYING.md#function-keys)).

## Controls

A controller, the keyboard and the mouse all work at the same time. Click into the game window to use the mouse.
Esc gives the mouse back.

| Action | PlayStation | Xbox | Keyboard and mouse |
|---|---|---|---|
| Move | Left stick | Left stick | W A S D |
| Camera | Right stick | Right stick | Mouse |
| Fire | R1 | RB | Left mouse button |
| Jump | L1 | LB | Space |
| Transform | Triangle | Y | T or F |
| Mini-Con abilities | L2 / R2 | LT / RT | Left Shift / E |
| Aiming view | R3 | Right stick click | Right mouse button |
| Confirm / Back | Cross / Circle | A / B | X / C |
| Pause | Options (Start) | Menu | Enter or P |

Every key can be changed in **F1 > Controls**. The full list, with the function keys, is in
**[docs/PLAYING.md](docs/PLAYING.md)**.

## Where things are

Everything you need is in the folder you installed into:

| What | Where |
|---|---|
| **`Transformers Armada.exe`** | Starts the game. Give this one to Steam or any other launcher. |
| **`tfa-setup.exe`** | The setup: updates and repair. |
| **`settings.ini`** | Your settings (F1 in the game changes them). Delete it to go back to the defaults. |
| **`saves\`** | Everything you would back up: your memory cards (`mc0`, `mc1`), your save states (`states`), and what F1 > Saves makes (`backups`, `exports`). In the game, F1 > Saves > "Open saves folder" takes you there. |
| **`logs\`** | The game's logs, and the setup's and the updates'. |
| **`data\`** | The game's files from your disc (`game`), the HD movies and the shader cache. Never share this folder. |
| `transformers-armada-recomp\` | The game's program and what the setup builds. The HD textures are in its `hd_textures` folder, and a texture pack goes in its `replacements` folder. With the mods version, the mods are in its `Mods` folder. |

To back up your saves, copy the `saves` folder. To move the game to another drive or PC, or to a Steam Deck, copy
the whole folder you installed into.

On Linux, an install made with the setup program (`tfa-setup-linux`) has the same folders: `Transformers Armada`
starts the game (give it to Steam), `tfa-setup` is the setup, and `settings.ini`, `saves`, `logs` and `data` are as
above; an install made before they existed is moved at its next update, the same way. A checkout cloned and set up by
hand (`setup.sh`) keeps everything in the checkout, as before: `settings.ini` in its root, the disc's files in `game`,
the memory cards in `game/mc0` and `game/mc1`, save states in `states`, logs in `runs`, and F1 > Saves' backups and
exports in `Saves`. To give it the same folders, run `python3 tools/move_layout.py --game-folder . --root ..` in it
once: the folder above it becomes the install folder.

**Logs, for a bug report:** in the game, **F1 > About > "Make a report"** makes one zip file with the logs, your
settings and your PC's details (no saves, nothing of the game's files) and opens its folder. Attach that file. If
the game does not start, zip the newest `play_...out` and `play_...err` files from `logs`. If the install or an
update failed, also attach `setup.log`, `update.log` or `update-setup.log` (in `logs`, or beside `tfa-setup.exe`).

**Never attach** save files, save states or anything from the `data` folder: they contain game data.

Installed the game before these folders existed? The next update moves your saves, settings and the disc's files
into them by itself, after making a backup of your saves and settings in `saves\backups`. Nothing is deleted: the
old files stay in `transformers-armada-recomp` as they were.

## Help

- **Player guide:** [docs/PLAYING.md](docs/PLAYING.md) (settings, controls, updates)
- **Problems:** [docs/TROUBLESHOOTING.md](docs/TROUBLESHOOTING.md) (common fixes and FAQ)
- **Windows 11 Smart App Control** can refuse the game or parts of it, because you build the game yourself and it is
  not signed. What it looks like and what to do: [docs/TROUBLESHOOTING.md](docs/TROUBLESHOOTING.md).
- **The setup or an update stopped?** It saves a report on your Desktop (`tfa-report-....txt`). Attach it when you ask
  for help: it holds no game files, and your user name is taken out.
- **Bugs and ideas:** open an [issue](https://github.com/kayliox/transformers-armada-recomp/issues).
  Never attach disc images, save states or memory card files: they contain game data.

## How it works

The game's PlayStation 2 program (MIPS code for the Emotion Engine) is translated to C++ ahead of time with
[PS2Recomp](https://github.com/ran-j/PS2Recomp), then built into a Windows program. A runtime stands in for the
console hardware. On top of that, the recomp replaces the PS2's graphics with a Direct3D 12 renderer and its
sound with a PC sound mixer.

The translation happens on your PC, from your disc. This repository holds only the recipe: the tools, the
runtime and the recomp's own code.

## No game data

This repository contains no game data: no disc images, no executables, no extracted files and no code generated
from the game. Everything is built from your own copy. A commit check keeps it that way.

## Contributing

Issues and pull requests are welcome. See **[docs/CONTRIBUTING.md](docs/CONTRIBUTING.md)**.

## Credits

- **[PS2Recomp](https://github.com/ran-j/PS2Recomp)** by ran-j: the recompiler and runtime this recomp is built on (GPL-3.0).
- **kayliox:** the recomp, the renderer and the sound.
- **Jenvery:** the HQ frame-rate fix.
- **TPepperoni666:** the stick response and the Xbox button prompts.
- **galaxyawesome:** the ARM groundwork and the CPU thread placement setting.
- **SirCebollo:** testing, and finding and reporting bugs.
- The approach follows [Project Amp](https://gitlab.com/ztpeditor/project-amp), which brought *Amplitude* to PC the same way.
- Third-party components and their licences: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

## Licence

The code in this repository is licensed under the GNU General Public License v3.0, like PS2Recomp. See
[LICENSE](LICENSE).

This is an unofficial fan project. It is not affiliated with or endorsed by Hasbro, Atari, Melbourne House or
Sony Interactive Entertainment. *Transformers* is a trademark of Hasbro. The screenshots are captured from the
game for illustration.

<sub>* Buy Me a Coffee is optional. It never unlocks anything, and the project is free and stays free. Every coffee goes back into the project, for things like test hardware, tools and hosting. It's not for personal gain. <i>Transformers</i> is a trademark of Hasbro. This project is not affiliated with Hasbro, Atari or Melbourne House, and it contains no game files: you need your own disc.</sub>
