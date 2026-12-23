# What's new

## 1.0.9

**Fixed**
- The setup no longer stops at "Tools" when Windows' package manager (winget) is missing or cannot download. It gets Git, Python and the Build Tools straight from their makers instead, and checks their signatures first.
- When a download fails, the setup says so and names what to check, instead of speaking of a damaged package list.

## 1.0.8

**Fixed**
- Touching Unicron on Cybertron no longer leaves you stuck in the ground at 60 frames a second and above. The blue shield throws you back out, as on the PS2.

## 1.0.7

**Fixed**
- Built-in graphics (Intel UHD / Iris, AMD APUs) are no longer treated as a card with 128 MB of video memory. The game now counts the shared memory Windows gives them, so texture pack images are no longer cut down to 1024 pixels. The quality preset stays on Low there.
- On a busy built-in graphics chip with a fixed-refresh screen, the screen was sometimes reported as FreeSync / G-Sync and then as fixed again. It is now reported as variable only when its refresh really follows the game.
- Green flashes while the F1 menu is open on built-in graphics: the automatic render scale no longer changes while the menu is open.
- Low now uses the cheapest trees setting (Console, as on the PS2).

**New**
- After a restart for a setting, the menu reopens where you were.

**Changed**
- Built-in graphics (Intel UHD and similar): the native renderer runs faster on large screens. FSR 1 now enlarges the picture to at most 1080 lines and the screen stretches it the rest of the way, instead of doing all of its work at the window's full size. On an Intel UHD 630 at 2560x1440 this took the game from 21 to 23.5 frames a second in the Amazon. The new setting F1 > Graphics > "Upscaler output" sets the size (Full, 1440p, 1080p, 900p, 720p); graphics cards keep Full.
- HD textures and texture packs appear sooner on PCs with 4 to 10 processor threads: more of them are loaded at once, and the ones that just came into view go first. On a six-core PC the wait for a newly seen texture went from about 1.1 s to 0.6 s (the slowest from 2.7 s to 1.0 s).

**Removed**
- The software renderer option (it no longer worked); the game always uses the native renderer.

## 1.0.6

**Fixed**
- Updating from the game works on PCs where Git isn't on the system PATH (it stopped with 'git is not recognized'). This happened right after a fresh install, when the game was started from the setup before Windows was restarted.
- The setup's build progress and time left are now accurate: the file count comes from the build itself (a first build said "about 469" and compiled 739), and the time left keeps counting down while the last files finish and the game is linked.

## 1.0.5

**Fixed**
- The setup now starts on a fresh Windows install (it no longer needs the Microsoft Visual C++ runtime).

## 1.0.4

**Fixed**
- The setup works with the European disc again (it stopped with a Python error).

## 1.0.3

**Fixed**
- F1 > Controls: Shift, Ctrl and Alt (left and right) can now be chosen for a game button, for example Left Shift for Transform. A key you choose is taken off any other button that had it, and the page tells you. The keys the game window keeps for itself (F1, F3, F6, F7, F8, F9, F11) are refused with a short note. Thanks to TheOldKingCole.
- The Starship, Starscream's fight: his shoulder-cannon attack lifts him as high as at 30 frames a second. Above 60 he shot up far into the air and fired his cannons way over your head. Thanks to Venkai.
- Enemies shoot at the same pace at every frame rate. Above 60 frames a second the shots of a burst came almost all at once and their steady fire was about a tenth faster. Thanks to Venkai.

**Changed**
- F1 > Saves: a PCSX2 or PS2 save put in the game's own memory card folders (saves\mc0 or mc1) instead of the import folder is now found and offered for import ("Found Mcd001.ps2 in mc0 ... Import it?"); the file itself is left where it is. Each card folder gets a short README that says where imports go. After an import the menu says to restart the game and has a "Restart the game" button: the running game keeps the memory card it read at the start, so it loads the imported save only after a restart. Thanks to kevddiaz.

## 1.0.2

**New**
- F1 > Graphics: "Use a PCSX2 texture pack" on every PC, next to Make HD textures. Pick the pack's folder and restart: the pack is used where it is, nothing is copied. While it is chosen it is used instead of the HD textures made on your PC; "Stop using the pack" goes back to them. A line under the buttons says which textures are in use. Thanks to Venkai.

## 1.0.1

**Fixed**
- Deep Amazon, the Cyclonus fight: his spinning grab turns at the same speed at every frame rate and throws you off the Sun Temple as it should. Above 60 frames a second he spun several times too fast and often let go facing the wrong way. Thanks to Venkai.

## 1.0.0

**Fixed**
- Checking for updates works on a Steam Deck (under Proton) and on a PC without Git: the game asks GitHub over the web instead of stopping at "Git was not found". Under Proton the game cannot update itself, so F1 > About says how to update it on a Windows PC instead. Thanks to galaxyawesome.
- Amazon, the Heavy Unit boss: the shockwave rings of his ground slam are a clear, glass-like ripple again, as on the PS2, instead of a flat brown band. Thanks to wayneng1997.
- The pictures in the Extras gallery (concept art, toy photos, instruction sheets) are shown at their own shape again: with the widescreen option on they were squeezed (round wheels looked oval), and with "Menus and movies" set to Stretched they were stretched across a wide screen. They are never shown wider than 16:9; a wider screen gets black at the sides. Thanks to wayneng1997.

## 0.9.9 hotfix

**Fixed**
- The setup no longer stops at the step that prepares the recompiler with "patch does not apply" on PCs where Git is set to keep line endings as they are (core.autocrlf false or input).

## 0.9.9

**New**
- Updating from the game now shows a small window in the style of the F1 menu, with the patch notes and the progress, and no command window. If an update stops, the window says why and offers the report to attach when you ask for help. Installs made with an older setup program get the new window a little later: from the update after the next one, or at once if you download the setup program again.

**Fixed**
- The camera behind your robot springs back out again after you leave the scope view or bump into a wall or a rock. At 30 frames a second it could stay pulled in close behind the robot (or almost inside it) until the next transform.

**Changed**
- From the next update on, updating also brings the setup program in your install folder up to date. The new copy is checked against the release before it is used, and the old one is kept beside it.

## 0.9.8

**Fixed**
- The game no longer opens an empty command window next to it when it starts.
- Trees far away now take the same distance haze as the hills they stand on. With a long Forest distance (Far 3D, Very far 3D) most of the far 3D trees stayed dark and sharp against the hazy hills, while the flat trees they replace blended in. Near trees look as before.

## 0.9.7

**Fixed**
- The setup no longer fails at "Disc and game" on PCs that have only an old Visual Studio 2017 (or an early Visual Studio 2019): the build stopped in a library with "C1012: unmatched parenthesis". The setup now uses a new enough Visual Studio (2022, or 2019 version 16.11 or newer) and installs Visual Studio 2022 Build Tools beside the old one when there is none; your old Visual Studio stays as it is. An update or a build that finds only a too-old Visual Studio now says so at once, in plain words.

## 0.9.6

**New**
- The troubleshooting page has an entry for a game that crashes right at start on a laptop with NVIDIA graphics: update
  the NVIDIA driver, and if Windows keeps putting the old one back, how to remove it fully first.

**Changed**
- The game's log now names each big step of the start, so a report of a start that freezes or crashes shows how far it got.

## 0.9.5

**Fixed**
- Mini-Cons in a level (Deflector, Kickback, Shieldwall and the other Mini-Cons built on the same model) have their lower legs textured again: dark brown panels with their pattern, as on the PlayStation 2, instead of plain flat orange.

## 0.9.4

**Fixed**
- The scope (aiming) view: if the camera stays inside the robot after you leave the scope, it now goes back to the normal view right away, and transforming always resets the camera again. The game's log also notes the camera's choices, so a report of this can show what happened.
- The F1 menu no longer freezes after you have played a while, and no longer does your old clicks a minute or two later: the clicks and Shift / Alt presses from playing were kept and played back into the menu when it opened (worst on slower PCs).
- F1 > Controls, changing a key: the row you are changing now says so, Esc or the controller's Circle / B cancels it, and it stops waiting by itself after 8 seconds. The click that sets a key no longer starts another change. A new Default button puts one row back as it was (Clear empties a row, and "Reset all to the default layout" below the list puts every row back). If a key of yours was changed to a mouse button by this, press Default on that row.

## 0.9.3

**Fixed**
- Exclusive full screen fills the screen again when the game starts in it. Since 0.8.7, on PCs where the game shows its pictures without the DXGI swap chain (most laptops with Intel graphics), the game left exclusive full screen right after the start and the picture sat in the lower right of the screen with the desktop around it. Switching to exclusive full screen in the game was not affected.

## 0.9.2

**New**
- Before it installs anything, the setup now checks the free space, the folder you chose (cloud folders like OneDrive, network drives, very long paths) and your disc image (a wrong disc or a damaged copy is found at once, not after half an hour), and says plainly what to change.
- When the setup or an update stops, it saves a report on your Desktop (tfa-report-....txt) to attach when you ask for help on Discord or GitHub. It holds no game files, and your user name is taken out.
- The setup says its plan before it starts: each program it installs, why it is needed, and the space and time in all.
- After the install, the setup offers to delete the build's leftover files (about 2 GB) that playing never needs. Nothing is deleted unless you press the button; the next update then takes as long as the first build.

**Changed**
- The install is about 1 GB smaller and a little faster: the build now downloads the libraries it uses as small checked files instead of their whole development histories, and no longer needs GitHub in the middle of the build.

**Fixed**
- The setup's "Scanning for SDK functions" step can no longer run for hours: after 30 minutes it stops and says why in plain words (a copy of the disc the game is not built from, or an antivirus, Windows' Controlled Folder Access or a slow external drive holding it). The step also no longer writes its long log to the game's drive line by line while it runs, which was very slow on external drives.
- A wrong game file left in the game folder by an earlier try (a different or damaged copy of the disc) is now found before the build starts: the setup extracts it again from your disc image, or asks for it. A wrong disc image is now refused before anything is copied.
- The setup now says when the game's folder is on an external drive, or when Windows' Controlled Folder Access is on, before it starts.
- When Windows' drive (C:) is too full for Microsoft's C++ Build Tools, the setup now says so in plain words (they need about 7 GB on C: even when the game goes on another drive) instead of stopping with "Cannot convert value 2147942512 to type System.Int32". It also checks that space before it installs anything, and other installer errors (no download, another install running, Visual Studio open) are explained too.
- The setup no longer chooses the Microsoft Store's Python, which Windows does not let other programs start (the setup stopped at "Disc and game" with "Access denied" for python.exe). It uses another Python on the PC, or installs Python 3.12 as on a PC without one, and the build now runs exactly the Python the setup chose.
- Antarctica: snowflakes close to the camera no longer show a dark, blocky outline where they pass in front of a light (the warp gate's light column, glows).
- The red-brown glow ring around bright spots in dark places (most visible riding the lift down the Deep Amazon temple shaft, around the lit floor) is gone: the game's glow now fades out there as on the PS2. Elsewhere (sunsets) the glow is a little softer than before, as strong as on the PS2.
- The build no longer fails on PCs where other programs left compiler or build settings behind (for example a Visual Studio developer prompt, or the "Platform" setting some HP PCs have).
- If files of the recompiler were changed or put back after the setup (for example by an antivirus), the build now puts its fixes back by itself instead of failing (one way the "C7595" error could come back).
- Linux and the Steam Deck: the same two fixes as above (settings other programs left behind, the recompiler's files put back), and an update now says plainly when there is not enough free space before it rebuilds.

## 0.9.1

**Fixed**
- Linux: the build no longer stops on PCs without the native renderer's build tools (no vkd3d), with errors like "'largeImageCap' marked 'override', but does not override". Builds with vkd3d (including the Steam Deck setup) and Windows were not affected.

## 0.9.0

**Fixed**
- Linux and Steam Deck: the game builds again. Since 0.8.8 a fresh install or an update stopped at the very end with "undefined reference to nr::glshare::finish()". Windows was not affected.

## 0.8.9

**Fixed**
- A setup or update step that is stuck ("Scanning for SDK functions" sitting for an hour) now says so after 5 minutes, with what usually causes it and what to try: an antivirus holding a program the setup just built, the disc image, a slow disk. Running the setup again keeps the finished steps. The first setup also says how long the scan and the translation usually take.

## 0.8.8

**Fixed**
- The setup no longer stops at Tools when Windows' package manager (winget) has a damaged package list ("0x8a15000f: Data required by the source is missing"). It now repairs the list itself (Windows asks for permission once: click Yes) and tries again; if that does not help, it says how to repair it by hand or where to download Git, Python and the Build Tools yourself. Python and the Build Tools then come straight from their makers.
- Chrome characters (Optimus' face, Red Alert's chest and the like): the bright streaks along their edges are gone. The reflection now stops at the edge of its picture as on the PS2, instead of reaching back into its bright middle.

## 0.8.7

**New**
- Updates started from the game (F1 > About > Update now): a "Start the game when the update is done" choice, ticked by default, in F1 > About and in the update window. Untick it to leave an update running (overnight, say): it then ends on "Update done" and the game stays closed. The choice is remembered, and works from the update after this one. The setup's own Update button still never starts the game.
- Updates now say before they start how much of the game they rebuild on your PC, for example "This update rebuilds only a few of the game's files: about 3 min on this PC". Most updates rebuild a few files; now and then one changes a part that all of the game's code uses and rebuilds most of it (0.8.4 was one), and it now says so up front, with the time it should take. Shown in the setup's update window, in F1 > About and in the update's log.

**Fixed**
- PCs with Intel built-in graphics: levels no longer get stuck at 20 or 30 frames a second while the menus and the HQ run at 60. The game drew pictures the window could not show in time, and they held back the ones it did show; it now draws only what the window can show (on one test laptop: 20 frames a second before, 40 now, in a large window at a limit of 60).
- A frame rate limit above 60, or Unlimited, no longer makes a slower PC do worse than a limit of 60: the game itself kept dropping to 30 updates a second there. It now stays at 60 and only the pictures the PC cannot draw in time are left out.
- PCs with Intel built-in graphics (Windows): F1's VSync setting now works there too (VSync stayed on whatever the setting).
- When the game starts itself again (a setting that needs a restart, the HD textures, or F1's Restart game), the new start no longer keeps the old start's files open.
- Photo mode (F8): the mouse now turns the camera as far as the same move turns it while playing. On slower PCs it hardly turned (at 30 frames a second about an eighth as far).
- The scope view: if the camera ever stays in the scope after the robot has left it, it now goes back to the normal view by itself within half a second (before, it could stay there).
- Esc now closes the F1 menu every time. On slower PCs it often did nothing, because the key was only looked at for about a thousandth of a second each frame.
- Photo mode (F8): every notch of the mouse wheel now zooms (most were lost), and H (HUD), R (back to the game's view) and Esc (leave) work on every press.
- Pressing F8 while the F1 menu is open no longer turns photo mode on or off the moment the menu closes.

## 0.8.6

**Fixed**
- Setup (Windows): it no longer stops at "Disc and game" on PCs with Visual Studio 2019. The build failed there because Visual Studio 2019 comes with an older Windows SDK.

## 0.8.5

**Fixed**
- Setup (Windows): it stopped at "Tools" on every PC with Visual Studio, saying CMake "does not know" Visual Studio 2022 (or another version), even with a CMake that does. A new install and a setup run again could not finish since 0.8.3. Updating an installed game was not affected.

## 0.8.4

**Changed**
- The European disc now also starts without the emulated PS2 sound processor, like the USA disc: its sound, movies and memory card all run natively on the PC (tested by TheBrousse on the European release).

**Fixed**
- The game no longer crashes at start-up on some PCs with Intel built-in graphics (a crash inside the graphics driver a moment after the window opened). Thanks to TheBrousse, who found the exact step that crashed.
- The sun's lens flare is right at frame rates above 30: its rings run from the sun across the middle of the screen, as
  on the console, instead of going missing or bunching up near the sun.
- Trees: a tree standing on its own (one tree away from the others, like the pines on the small island in Alaska's sea)
  was never drawn as its flat far picture, so it vanished entirely past the 3D trees' reach. It now shows at every Trees
  setting.
- The time shown for a save in the Saved Games list is right again (it was several hours early: 8 hours at UTC+1). Saves made before keep the old time.
- Loading a save state in the middle of play no longer draws a burst of garbage in the first pictures after it (which could stall the graphics card for seconds and leave the picture full of noise).
- F1 > Display > Aspect ratio 4:3 now stays 4:3 after you load a save: a save made in widescreen switched the game back to its wide mode, and the picture then followed the window's shape when it was resized or made full screen.
- Cloaked enemies and the cloak Mini-Con look see-through again: you see the scene behind them, as on the console. They
  showed the Autobot's red and yellow when you stood below them, and were drawn fully black when they were low on the
  screen (Alaska's Sarges, the cloaking Guerrillas, the cloak with Powerlinx).
- Deep Amazon: Cyclonus (and many of the level's enemies) no longer go missing after you played another level you had not finished yet. The game kept one list of defeated enemies and used it in the wrong level; now each level keeps its own.
- Loading a save state in the middle of play (F9, or a state from the pause menu) no longer leaves the graphics card short of video memory: the extra video memory a load can take is freed again within seconds (before, it stayed taken until the game was closed, and on 8 GB cards the picture could fill with green noise or the graphics driver could restart).

## 0.8.3

**New**
- The game's window is now called just "Transformers Armada" (no mouse hint after the name) and shows the game's own icon in its title bar and the taskbar (the same picture as the .exe's icon).
- Settings, Graphics: "Soft particles (native renderer)". Smoke, spray and glows fade out smoothly where they meet the water,
  ground or rocks, instead of ending in a straight cut (the Amazon waterfall's spray ended in a blocky bar at the river).
  Medium by default; Off is the console's own look; Small, Medium and Large are how long a stretch they fade over.
- Trees: with Trees above Console, trees the level gives no leaves of their own (bare trunks up close, as on the
  console) now stay a full tree in the distance instead of turning into rows of bare 3D trunks. Two new Graphics
  settings, both off by default and experimental: "Trunk-only trees: picture to 3D" (Cross-fade blends the far picture
  into the trunk as you come nearer) and "Leaves on trunk-only trees" (gives those trees the leaves of their kind).
- Options, Audio (the game's own Start menu page): a "Surround Mix" row, Plain stereo or Pro Logic II, the same choice as F1 > Sound > Surround encoding.
- The game's own Options pages have more of F1's settings: Menu Shape and Menu Speed (Other, Start menu), Crosshair Mode (Gameplay; Start-up leaves the pause menu to make room) and Scope Speed (Controls > Mouse, from the HQ). The other F1-only settings stay in F1 on purpose.

**Fixed**
- Antarctica: turning the camera with the mouse no longer flashes the screen black (with one white line) or smears it
  after visiting the HQ or another level first.
- The Mini-Con ring in the bottom-left corner no longer jumps toward the middle of the screen (with a red streak) when a warp gate opens and its name appears, at every screen shape.
- After alt-tabbing, if the picture stops reaching the screen for a while (seen on some AMD graphics cards), the game
  window no longer turns black for good or stops responding: it keeps showing the game and carries on as soon as the
  graphics card does.
- Setup: when the game does not build, the setup now says which Visual Studio and compiler version it used, so a report tells us which one failed. With Visual Studio 2026 as the only Visual Studio and an older CMake, the setup updates CMake by itself, and with Visual Studio 2022 and 2026 both installed it builds with 2022, the version the game is tested with.
- The camera no longer jumps behind or into walls for a moment when you stand against them and move the mouse
  (Antarctica's ice walls showed the inside of the wall for a picture now and then). It now eases out from the wall
  instead of popping out; walls still push it in at once, as before.
- Photo mode (F8): Mini-Cons, Data-Cons and the other pickups no longer slowly rise into the air while it is on (and fall back when you leave it). A pickup that drops now falls at the same speed at every frame rate.
- Make HD textures: while broken images are waiting to be made again another way, the screen no longer says "about 1 min left" (it was minutes off); it says a few more minutes.
- On Linux, SteamOS and Bazzite, a USB receiver for a keyboard and mouse no longer takes the controller slot: a
  Steam Controller now works with one plugged in. Thanks to TPepperoni666.
- HQ, Select Autobot: the chosen Autobot no longer flickers for a picture when the camera swings to his page (Red
  Alert's head showed flat dark purple, his guns flat brown). After a menu change the game sends the same textures
  again, and on a busy frame they were drawn as one flat colour each for a moment; now the copy already loaded is used.
- F1 menu: holding an arrow key moves through the list again, and tooltips, scrolling and double-clicks work at normal
  speed again. Since 0.7.4 the menu ran slow, at a fraction of real time.

**Removed**
- The "Emulated (IOP)" sound engine choice is gone: the game's sound always runs natively on the PC, and with the USA disc the game no longer starts the emulated PS2 sound processor at all. A settings file that still asks for the emulated engine gets the native one. (The European disc keeps starting it for now, until it is tested without.)

## 0.8.2

**Fixed**
- Setup: the game builds again with newer Visual Studio versions. Setup stopped at "Disc and game" with errors C7595 ("call to immediate function is not a constant expression").

## 0.8.1

**Fixed**
- Photo mode (F8) moves the camera again. In 0.8.0 it could only turn: W, A, S, D, Space and Q did nothing.

## 0.8.0

**Fixed**
- With the frame rate limit set to 30 during a level, going back to the HQ through a warp gate no longer makes the
  HQ run at half speed.
- Going back to a shorter tree distance (for example from Very far 3D to Far 3D) now takes effect at once: the trees
  come back to the chosen setting and the frame rate climbs back right away. Before, some trees stayed as the heavier
  setting had left them and the frame rate stayed low until the game was restarted.
- At any frame rate cap (60, 120, 144, 240) some pictures were shown twice as long as others, several times a
  second, worst in the Amazon (Deep Amazon could hold almost a third of its pictures twice as long). Every picture
  now stays up equally long, and the lowest frame rates are higher.
- With the mouse, looking left and right in vehicle mode was the wrong way round.
- Turning the mouse while zoomed in to aim no longer stutters.
- With Enemy detail on Full (the default), a distant enemy no longer flickers out for a single picture now and then.
- Turning the mouse very fast while aiming (the sniper Mini-Con's scope too) keeps up with the mouse instead of lagging
  behind, also when the game runs at a lower frame rate.
- Music and voices are now read from the disk ahead of time, in the background, so a slow disk read can no longer
  hold up a frame while they play or when one starts. The sound itself is exactly the same.
- Enemies thrown by a melee combo or a blast fly as far as at 30 frames a second again. Above 30 frames a second
  they barely left the ground.
- With the native renderer, the trees drawn as 3D models far into the distance (Far 3D, Very far 3D, Full 3D) now take
  the same distance haze as the hills behind them. Before, they stayed full colour and dark against pale, hazy
  mountains.

**New**
- On Linux, SteamOS and Bazzite, saves, settings, logs and the disc's files now sit in the install folder, as on
  Windows (one saves folder to back up). The move happens at the next update, with a checked backup first. Thanks to
  TPepperoni666.
- F1 > Gameplay > Menu speed: menus can open and close two or four times as fast. The default is the original
  speed.
- F1 > Gameplay > Scope sensitivity: how fast the mouse turns the view while you aim (the zoom steps and the sniper
  Mini-Con's scope), from 100% (the game's own speed, the default) down to 25%.
- F1 > Graphics > Distance haze (native renderer): how strong the haze is on far hills, mountains and trees, from 0%
  (none, the far land clear and colourful) to 150%. 100% is the game's own haze, the default.

**Changed**
- On the US disc the game no longer starts the PS2's sound and input processor at all: everything it did already runs
  on the PC, so it was only started to be put to sleep. The sound, the memory card and the controls are the same.

## 0.7.9

**New**
- A setup program for Linux, SteamOS and Bazzite (tfa-setup-linux on the release page): the same steps as on
  Windows, builds the game in a container on SteamOS and Bazzite, and can add it to Steam. Thanks to TPepperoni666.

## 0.7.8

**Fixed**
- On a processor without SSE4.1 (older than 2008) the game now says so in a message instead of closing without a
  word, and the setup says it before the long build.
- The native renderer uses less video memory in some levels (about 150 MB less in the Amazon and Antarctica at
  3440 x 1440).
- With a frame rate cap of 240 (or 144 and other capped rates), a short heavy moment no longer drops the frame rate
  by a third for half a minute. A few slow frames used to make the game step far down and stay there; now it steps
  down only as far as the game needs.
- Updates are quicker: every update set the game's build up again from scratch (deleting what the last build had
  configured), on most PCs, even when nothing about it had changed. It now keeps it, as it was meant to.
- Far 3D and Very far 3D (and Full 3D) no longer stutter when you turn into thick forest. The game could make a few
  hundred trees 3D in a single frame; now it makes at most 32 a frame, nearest first, so the rest follow over the next
  frames. Trees right at the edge of the tree distance also switch between flat and 3D less often when you move
  a little.
- The HD textures' small window no longer closes without a word when the upscaler stops on the graphics card: it says
  what happened and stays open, and it writes logs\hd_textures.log (with the graphics card and its driver version) to
  attach to a report. A failed or very slow sharp-text step, or Python's numpy, no longer stops the HD textures; the
  sharp text is tried again next time. Clicking inside the window no longer pauses it. Thanks to a7xshayne-lgtm.
- HD textures that stopped at the same count every time (416 of 1707, 525 of 1707 and similar) now finish. The upscaler
  turns textures smaller than 12 pixels black and, on some graphics cards, then loses the card for the rest of its
  batch; those few textures are now made without the graphics card. If one texture still stops the upscaler, it keeps
  its original look and the rest of the set is made.
- On a graphics card whose upscaler stops in every run, the game no longer tries again at each start for nothing:
  after three runs in a row that made nothing on the same driver it stops trying, and the F1 menu says so (what was
  made stays in use). F1 > Graphics > Make HD textures tries again, and so does a new graphics driver.
- With FSR (Upscaler: FSR 3 / 4) the game could freeze for a moment about 20 seconds into a level, as FSR
  restarted itself for a larger picture; it no longer restarts.

**Changed**
- The game runs a little faster: about 1 to 3 percent less processor time per frame.
- Thick forest at the higher tree distances (Trees: Far 3D and beyond) costs the processor less: the 3D trees are now
  drawn in far fewer batches. Slower processors and laptops gain the most.

## 0.7.7

**New**
- F1 > Graphics > Softer sunlight on characters (native renderer): Off (the default, as the game has it), Soft or
  Softer. The game lights the Autobots and their vehicles far more strongly in direct sun than in shade, until bright
  paint turns almost white; this tones that strong light down. Shade and the enemies are not changed.

**Changed**
- Local contrast no longer makes what is already bright brighter: a sunlit car in the grass was lifted as a whole and
  its paint went white. Rocks, ice and metal keep their extra detail.
- Windows: the movie decoder (FFmpeg, cut down to what the game uses) is now built into the game, so no FFmpeg files sit
  beside it any more: fewer files that Windows' Smart App Control can refuse. It cannot stop Smart App Control from
  judging the game itself; see the troubleshooting page.

**Fixed**
- An update that stopped at the link with "LNK1136" (a damaged file) no longer stops there every time you press Try
  again. When a compiled file in the build folder was damaged after it was made (a crash or the PC switched off before
  the file reached the disk, an antivirus, a disk fault), every later build took it as finished and failed at the same
  place. The build now finds such a file, makes it again by itself and says so. Thanks to SirCebollo.
- Very far 3D (and Full 3D) no longer drop the game to half speed in thick forest. Since 0.7.3 they could make so many
  trees 3D that the picture fell to about 15 a second; now at most 2,200 trees are 3D at once and the farthest stay
  flat. Near 3D, the default, is not changed.
- Photo mode (F8): the Autobot knocked down no longer keeps tumbling while photo mode is on, looping sounds no longer
  play on, and F8 does nothing during a cutscene or a movie (a short note says so). Thanks to bbatts.
- The flying enemies' motion trails were drawn too bright. With Motion trails set to Original they now look as on the
  console, thin dark streaks behind the body, instead of large pale sheets over it; with Smooth (the default) the soft
  trail now takes the body's own colour instead of white. Thanks to bbatts.
- Shiny metal (such as Hot Shot's chrome) no longer shows black and white dots on faces turned away from the
  camera, a speckle that came with 0.7.1's sharper reflections. Thanks to bbatts.

## 0.7.6

**Fixed**
- 0.7.5 could fail to build in its last step ("Unknown arguments specified" in CopyFfmpegDlls.cmake) on PCs that
  have an older CMake, version 3, such as Visual Studio's own. If your update to 0.7.5 said the build failed, update
  again.

## 0.7.5

**New**
- Linux: the optional Vulkan renderer (built with TF_VULKAN and SDL3) now builds and runs; its shaders are made at build
  time as on Windows, and the game quits at once on Ctrl+C or when the session ends. Thanks to TPepperoni.
- Linux (SteamOS, Bazzite): `./update.sh` and the game's own F1 > About > Update now build in the build container by
  themselves when the system has no build tools, and the game starts on the system afterwards. `./setup.sh --packages
  ubuntu` (or debian, fedora, arch) prints the packages the build needs. The README says how to add `play.sh` to Steam
  where the file manager's "Add to Steam" refuses it. Thanks to TPepperoni.

**Fixed**
- When Windows 11's Smart App Control refuses the game or one of its files (the game is built on your PC and is not
  signed), the setup, the updater, the launcher and Play.bat now say so in plain words, with where to see what was
  refused and where the switch is, instead of a bare "Bad Image" or "Application Control policy" error. If only the HD
  texture maker is refused, the setup and the update finish without HD textures. Fewer files are copied beside the game.
- With a frame rate cap of 240 (or any cap the game runs right at), a few pictures a second were left out since
  0.7.2, which could show as tiny hitches on fast screens. Every picture is shown again; loading screens and menus
  still keep to the cap.
- The setup's launcher (Steam and other launchers) could, in rare cases, keep waiting on an unrelated program after
  the game had restarted itself and closed.
- Vibration after the game restarts to apply a setting is now exactly as the game set it: save states remember the
  controller's motor setup. Thanks to TPepperoni.
- In vehicle mode the mouse turns the camera freely all the way round the car; the camera eases back behind the car
  only after the mouse has been still for a moment (1.5 seconds), instead of pulling against the mouse while it
  turns. A controller works as before.
- The game's Look Spring option now takes effect at once when you change it in a level (before, the camera kept
  springing back, or kept still, until the next level).

## 0.7.4

**Fixed**
- On some PCs the game showed only a black window, with sound (and F1 did not show either). When the usual way of
  showing the picture fails, the game now switches to another one, and the log says what failed.

## 0.7.3

**New**
- F1: a Back to game button beside Quit game closes the menu.
- F1 > Gameplay > Crosshair: Original (the game's own crosshair, the default: it moves with your aim and with what is
  under it) or Fixed (it stays still in the exact centre of the screen, and shots go where it points; with mouse or
  controller). It changes at once, no restart, and is remembered.
- F1 > Gameplay > Crosshair size: a slider under it that makes the crosshair smaller, from 100% (the game's own size,
  the default) down to 25%. It shrinks in place: where it points does not change. The row under it, Crosshair look,
  is the old Crosshair row (Small cross or the game's ring).
- F1 > Graphics > Trees: one choice for how far the trees are real 3D models: Console (as on the PS2), Near 3D (the
  default, the same look as before), Far 3D, Very far 3D and Full 3D (every tree). The separate Forest distance, Far
  trees and Every tree 3D rows are still there under Show all settings.
- F1 > Display > "Menus and movies": the shape of the start screens, the main menu, its loading and save screens and
  the movies. Original (4:3), the default, shows them at the shape they were made for, with black at the sides. 16:9
  widens them to 16:9, and Stretched fills the screen. Levels and the headquarters are not changed by it. It replaces
  the two start screen rows of 0.7.2 (if you had set those to Stretched, the new row starts as Stretched).

**Changed**
- The crosshair moves as in the original game again by default (choose Fixed in the new Crosshair row to keep it
  still).
- On laptops with built-in graphics the picture's resolution now adjusts itself to keep the frame rate up: it drops
  where the graphics chip cannot keep up and comes back when there is room. F1 shows it as Render scale: Auto; pick a
  value there to fix it.
- The Low preset (the start on laptops with built-in graphics) now leaves Smooth edges off, for a higher frame rate.
  You can turn it back on in F1 (Graphics).
- In a window on Intel graphics (and other cards that hand pictures over through the processor), the pictures are
  now spaced more evenly, so play looks smoother at a frame rate cap. Thanks to TheBrousse.

**Fixed**
- Waterfalls, rivers and the jungle's background sounds no longer fade away during a long session (after about half
  an hour a waterfall could go silent). Thanks to bbatts.
- Movies no longer lose their top and bottom edges and no longer look squeezed tall: with the game's widescreen
  setting on, every movie was cut and shown too narrow, and the films inside the levels were cut at 4:3 as well. A
  movie now has the same shape whatever the aspect ratio setting. Thanks to wayneng1997.
- HD movies: the Melbourne House logo no longer looks squeezed flat, with thin black bars above and below it.
- The main menu's background and the save and loading screens around it are no longer stretched on a wide screen.
  Thanks to wayneng1997.
- After loading a saved state from the title screen, the picture no longer stays at the title's narrow shape for a
  while.
- A hint on screen no longer mixes controller and keyboard prompts for a moment (a keyboard key beside "Left analog
  stick") when you switch between the two.
- F1 > Make HD textures now says what really happens: the HD textures are made in a small window after you close the
  game. A line under the button shows where it stands (waiting for the game to close, how many are made, done), the
  small window's title shows its progress, and when it is done it comes up and says so.
- Waterfalls, rivers and other continuous sounds could go silent after a big fight and stay silent until the level
  was loaded again. Now a sound crowded out by the battle comes back as soon as there is room, as on the PS2. (A
  waterfall that had already gone silent in an older version comes back when the level is loaded again.)
- F1: a long help text at the bottom of the menu is no longer cut off by the window's edge (most noticeable in a
  4:3 or small window), and no longer runs into the Restart button.
- Starting the game over Remote Desktop, or on a PC whose graphics driver is not installed at that moment, no longer
  resets your graphics settings and no longer removes your HD textures.
- F1 > Graphics > HD textures no longer shows a third button "1" when the settings file says TF_HIRES=1 (written by
  hand or by an older version): it shows On, as the game treats it.
- The farther 3D trees no longer lose their crowns: beyond a certain distance many 3D trees were drawn as bare
  trunks, because the game's budget for leaves and fronds was made for the console's shorter tree distance. In thick
  forest this can cost a few percent of the frame rate on mid-range graphics cards; laptops on the Low preset are not
  changed by this.
- Trees at the far edge of the 3D trees no longer turn half see-through and then pop in as flat trees (also when you
  zoom in with the aim view): a 3D tree now stays solid until its flat picture is in place behind it.
- A wide screen (21:9 and wider) or a wider Field of view no longer shortens how far the trees are 3D. On a 21:9
  screen at Field of view 1.2 thick forest now shows about 30 to 70% more 3D trees, as the setting promises, for a
  frame rate about 2 to 3% lower there. At 16:9 and the normal Field of view nothing changes.

## 0.7.2

**New**
- F1 > Graphics > Upscaler: AMD FSR 3 and FSR 4 (FSR 4 on Radeon RX 7000 / 9000 drivers that offer it) with Quality /
  Balanced / Performance presets; the setup downloads AMD's upscaler files.
- Setup: "Go easy on my PC (slower)" now covers the whole setup and every update: the game is built with half the
  processor at low priority, for laptops that overheat or shut down while building. If a setup stops partway, the
  setup now shows the step it stopped at.

**Fixed**
- The copyright screen at start shows the Transformers and Hasbro logos at their real shape, no longer stretched wide
  (at 4:3 a little, on wide screens a lot). F1 > Display > Copyright screen logos: As on the PS2 brings the old look
  back. Thanks to wayneng1997.
- On a wide screen the title ("Press Start") and the memory card notices at start are shown at 4:3 with black at the
  sides, no longer stretched. F1 > Display > Start screens on a wide screen: Stretched brings the old look back.
  Thanks to wayneng1997.
- The cutscenes and logos now play at the shape they were made at (16:9). The HD movies were shown about a fifth
  too narrow, and the game's own movies a little narrow, as on the PS2. Thanks to wayneng1997.
- Forest distance 4x and Far trees "3D to the edge" no longer go back to Auto at every start. Your settings
  are now moved to the new Ultra preset's forest at most once, and anything you set after that stays. Thanks to
  wayneng1997.
- The frame rate cap now also holds on loading screens, in the menus and at start-up, also with Intel graphics: a
  30 cap no longer shows 60 or 120 frames a second there. Thanks to bbatts.

## 0.7.1

**New**
- An objective guide (off by default, Gameplay in the Options): a small arrow at the bottom of the screen points to
  your next objective in the story, with its name and distance. It follows each level's own story order, also when
  you start from a later warp gate.
- The PC settings are now also pages in the game's own Options menus (the Start menu, the HQ and the pause menu), with
  QUIT GAME in the main menu on every platform. The mouse now also works on the saved games list, the HQ's
  hologram panels and the button bar at the bottom of a menu. Thanks to TPepperoni.
- A native Linux and Steam Deck version, no Proton needed: set up with `./setup.sh --iso <your disc>`, play with
  `./play.sh`, update with `./update.sh`. On the Steam Deck it starts full screen with Deck button prompts and Deck
  controls (R2 fires, L2 jumps), and uses less CPU and battery. Thanks to ravioli-gh.
- Xbox button prompts are drawn like the pad plugged in: Xbox One / Series or Xbox 360. The update also repairs an
  install whose font images went missing. Thanks to TheBrousse.

**Changed**
- Laptops and PCs with built-in graphics: this update puts the graphics settings back to the recommended laptop
  settings once (the frame rate cap to 60, field of view, picture shape and texture pack too; controls, sound and
  gameplay stay). Your old settings are kept in settings.ini.bak-071. The renderer goes back to Native, except on Intel
  drivers older than 2023, which keep your choice.
- Frame rate cap Unlimited now follows what your PC can draw, smoothly and from the first moment of a level: no
  more slow motion in a level's first seconds or after a movie, and about 10-16% more frames on PCs that cannot
  hold the very top rate. Capped rates (60, 144, 240 ...) work as before.
- Built-in graphics (Intel, and AMD's in the processor) now start on the Low preset, drawn at a render scale of
  67% and enlarged with FSR 1: about 40 frames a second instead of 29 on a UHD 620 laptop, still sharper than the
  PS2. Only settings you never changed start there; your own choices stay. Stronger built-in graphics can raise the
  preset in F1 > Graphics.
- VSync now reads "On (no tearing)" or "Off (may tear)", and a new Screen line under it in F1 > Display tells your
  screen's refresh rate, its FreeSync range and whether the screen is following the game. If you see the picture
  tear (a line across the screen), turn VSync On. With FreeSync and a frame rate cap at your screen's rate or above,
  the game now stays a little under the screen's top so FreeSync keeps working.

**Fixed**
- First person: the HQ calls, the Mini-Con and Data-Con discoveries and the other cutscenes now play out in their own
  view to the end (an HQ call up to your Confirm), then the view eases into first person, instead of jumping into first
  person while the scene was still up.
- With the mouse and keyboard the crosshair now stays on one spot of the screen while you turn, aim with the right
  button or look at near and far things, in first and third person: the game's reticle and the small cross alike.
- Crashes, black screens and loads that never finish while the HD textures were still being made: the game started
  making the rest of them beside itself, and on some graphics cards (a GTX 1660 SUPER) the two together stalled the
  card until Windows reset it. Now the rest is made in its small window once you close the game; it waits while you
  play. (To make them during play anyway: "Keep making HD textures while I play" in the setup.) Thanks to SirCebollo.
- The Autobot no longer spins during the HQ calls, the Mini-Con and Data-Con discoveries and the other cutscenes, his
  back turned to the moving camera (new in 0.7.0, with the still crosshair): he stays where the scene puts him, as on
  the PS2. Thanks to wayneng1997.
- The very first start after installing (or after a graphics driver update) no longer freezes for about half a minute
  on some Intel laptops: the main menu now comes as quickly as on any later start. A save state made in the first
  seconds after the start is also no longer slow there.
- The first level after installing (or after a graphics driver update) no longer freezes for a few seconds at its
  start while the graphics driver prepares the game's shaders: they are prepared ahead, while the title and the menus
  show. Most noticeable on Intel laptops.
- Invert Y set with a controller (or the keys, or the mouse) in the game's own Options is now kept: it went back to No
  after Accept, in the HQ's Controller Settings and in the pause menu's Options alike. Thanks to bbatts.
- Intel graphics: the start-up movies no longer stutter (a picture held about a fifth of a second every few seconds).
  Some NVIDIA cards also show their pictures through a faster path now.
- The game window no longer uploads an unused placeholder picture every frame while the native renderer is on (a
  little less CPU work).
- Motion trails (the after-image behind flying enemies, dashes and melee swings) are now a soft blur instead of
  sharp slivers, so flyers no longer look doubled. F1 > Graphics > Motion trails: Smooth (default), Original, Off.
- Intel graphics: boxes of flat colour no longer flash over the HUD (the health and weapon bars, the insignia) after an
  autosave.
- The sun's glare now fades out smoothly when something moves in front of the sun, instead of switching off at once.
- Sounds beside or behind you (waterfalls, ambiences) no longer fade out on laptop and TV speakers: the game's Pro
  Logic II surround encoding is replaced by plain stereo by default (F1 > Sound > Surround encoding).
- Antarctica, played again after finishing it: crossing the cliff edge no longer changes the music (from the Research
  Center end it switched to Starscream's theme there).
- Deep Amazon: if you skip the temple, Cyclonus's fight now plays its own music, not the temple's (the original game's
  own slip).
- Looking at the sun no longer hides the crosshair, shots, blasts, the warp gate's light and the Mini-Con glow (on every
  graphics card).
- Characters' chrome reflections no longer flash single bright triangles; they now match the original's reflection.
- The Tractor Mini-Con's beam no longer shows a solid white ball.
- Save states: a state made with mods on and loaded without them (or the other way round) is now refused with a clear
  message, instead of the game getting stuck in its next load.
- Sharpening no longer over-sharpens bright, near-white areas. Thanks to TheBrousse.
- The river no longer seems to rush: the HD textures' reflection maps (the sky seen in water and chrome) had thin bright
  lines the upscaler added, which the waves swept across the water. Reflections now use the game's own soft maps.
- HQ: Cybertron's Situation text in More Info is shown whole (it stopped mid-word, at "Autobot mis").
- Vibration now works after "Restart to apply" and on Proton / Steam's virtual pad under Wine. Thanks to TPepperoni.
- European disc: the keyboard and mouse hints now also name the mouse wheel and cover the Mini-Con texts in French,
  German, Italian and Spanish. Thanks to TheBrousse.

## 0.7.0

**New**
- HD texture presets: Fast, Balanced and Best. Choose one in the setup window (it suggests one for your graphics
  card), on its update screen, or later in F1 > Graphics > HD texture preset. Fast is about 0.6 GB and the quickest
  to make, Balanced (the default) about 1.4 GB, Best about 2.3 GB. Each kind of texture is now enlarged only as far
  as it visibly needs, so the sets are smaller and quicker to make. Thanks to galaxyisme.
- Setup: "Go easy on my graphics card", for a PC that restarts or freezes while the HD textures are made. The
  graphics card then works in short bursts with rests in between; making them takes about three times as long.

**Changed**
- Best now uses a size for each kind of texture instead of the largest size for all of them, so an existing HD set
  becomes smaller. The update adjusts it once: most images are shrunk on the processor in a few minutes and a few
  are made again on the graphics card. Changing the preset later only shrinks or makes what changes.

**Fixed**
- HD textures: when the graphics driver kept resetting while they were made, the set was marked finished with many
  of them missing. It now stays unfinished, and the next start of the game (or an update) makes the rest.

## 0.6.9

**Fixed**
- Warping from the HQ into a level no longer sometimes stops on a "Generic fatal error" screen when you play with
  keyboard and mouse.

## 0.6.8

**New**
- F1 > Display > Low-latency pacing: shows each picture as soon as it is drawn, for a little less input delay at the
  cost of less even frame pacing (best with FreeSync / G-Sync). Off by default.
- F1 > Controls > Mouse > Right-click aim: Click (as before) or Hold (aim while you hold the button; the mouse wheel
  steps the zoom then). The mouse wheel can now be bound to any action in Controls > Keys, for example Jump.
- F1 > Graphics > Upscaler: AMD FSR 1 for a sharper picture when the render scale is under 100% (choose FSR 1 or
  Auto; Bilinear, the old stretch, stays the default for now). At 100% nothing changes.
- F1 > Graphics > Sharpening: a sharper picture when the render scale is under 100%, at no cost to the
  frame rate (Auto sharpens only then; On always; Off never). Thanks to TheBrousse.

**Fixed**
- Keyboard and mouse: the Mini-Con descriptions and the equip page now name your keys ("Press E to launch a missile",
  "Left-click to fire") instead of controller buttons.
- European disc: with the keyboard, the hints in French, German, Italian and Spanish name your keys too. Thanks to
  TheBrousse.
- Built-in graphics (Intel and similar): a finished picture no longer waits before it reaches the screen, so the
  stutter at a steady 60 is much smaller (the lowest frame rates rose from about 30 to about 45 on an Iris Xe laptop).
- The setup window no longer uses a slice of your processor the whole time it builds (about 40 times less now).
- First-person view: the camera no longer jolts with your robot's landing, skidding and shooting animations.
- If the game cannot find a screen when it starts (a monitor switched off or unplugged), it now says so instead of
  crashing.
- Save states made in another folder or on another PC now find their files again when loaded.
- Mouse: the crosshair (the game's original one too) stays still and no longer shakes while you turn and aim, near
  or far, and your shots go where it points.
  (F1 > Controls, "Still crosshair", with Show all settings: With the mouse / Always / Off.)
- Mouse: right click now enters the aiming view while walking or running too (it only worked standing still), and
  quick clicks are no longer lost.
- Mouse: the game's Look Spring no longer pulls the camera back to level while you walk; it stays on for the
  controller's right stick.
- Mouse: in Greenland the camera no longer swings into the cliffs, high above or straight down on your robot when you
  turn quickly, and moving the mouse while a level loads no longer throws the view around when it starts.
- Deep Amazon temple: the wall torch's fire no longer shows as flickering white blocks with the DX12 renderer.
- When the graphics driver restarts in the middle of play (a GPU hang), the game no longer goes on with the slow
  emulated drawing for the rest of the session: it saves where you are, starts itself again and carries on from that
  moment, and says so. If it happens again in the same session it suggests lower graphics settings.
- If the graphics driver restarts too often and the game goes on with the emulated drawing, you now see the game
  instead of a black screen. After the settings' Restart now, the menus are drawn at your screen's size again (they
  were drawn at full Resolution, slower), and a Renderer changed to Emulated before the restart is used.

**Changed**
- The frame rate is capped at 60 by default. Choose a higher limit or Unlimited in F1 > Display > Frame rate limit
  (a limit you already chose is kept).
- Built-in graphics: lowering the render scale now saves much more graphics time, because the game's effect passes are
  drawn at the lowered size too (a ThinkPad T480s at 720p and 50% needs about a third less per frame).
- Behind the scenes: more of the Vulkan renderer (the way to Linux and the Steam Deck), still off by default. Thanks to TPepperoni.
- "Straight to the main menu" now gets you to the menu in about 1.5 seconds instead of about 14.

## 0.6.7

**Fixed**
- The setup could stop at "Disc and game" with "Cannot convert ... to type System.Version" on a PC with more than one
  Visual Studio installed. Installing and updating work again.

## 0.6.6

**New**
- Your things now have their own folders in the folder you installed into: `saves` (memory cards, save states,
  backups and exports), `logs`, `settings.ini` and `data` (the game's files from your disc and the HD movies). The
  game itself stays in `transformers-armada-recomp`. The README's "Where things are" shows what is where.
- `Transformers Armada.exe` in the folder you installed into starts the game. Give it to Steam or any other
  launcher: it stays open until the game closes.
- The whole folder can be copied to another drive, another PC or a Steam Deck and plays from there.

**Changed**
- This update moves your saves, settings and the disc's files into the new folders, once, by itself. It first makes
  a backup of your saves and settings in `saves\backups`. If the backup cannot be made (for example a full disk),
  nothing moves and the game plays on as before; the next update tries again. Your desktop shortcut keeps working.
- Playing on a Steam Deck or another PC with a copied folder? After this update copy the whole game folder again
  (not only the folder inside it), back up the Deck's saves first, and point Steam at `Transformers Armada.exe` in
  the main folder.
- RecompLauncher: its manifest names the new folders, so its save backups keep working after the move.

**Fixed**
- On the USA disc a change of picture shape (4:3 and 16:9) shows at once again, as in 0.5.0; the European disc
  keeps its 50 Hz fixes. Thanks to TheBrousse.

## 0.6.5

**Fixed**
- On PCs held back by the graphics card, the frame rate no longer keeps stepping up and down (felt as stutter); it
  settles on a rate the card can draw. On an RX 5700 XT at 3440x1440 the dropped frames fell by about 80%.

**Changed**
- The Ultra preset keeps the forest at 2x. A longer forest and "every tree in full 3D" are now only under
  Graphics > Advanced, with a warning: they are very heavy, even on strong graphics cards. If you chose Ultra
  before, the new Ultra applies at your next start (forest settings you set by hand are kept).
- The 1% low in the frame-rate log now counts the pictures you see, not the game's internal frames.

## 0.6.4

**Changed**
- Sounds now fade out with the PS2 sound chip's own curves instead of straight lines, so menu clicks, impacts,
  engines and the dropship end as they do on the console.

**Fixed**
- On ultrawide screens the sun's glare is round again instead of a tall oval.

## 0.6.3

**Fixed**
- Updates no longer stop at the HD textures with "upscale_textures.py failed with exit code 1" when one of their
  record files was left empty (for example after the window was closed or the graphics driver restarted while they
  were being made): the file is made again. Those files are now always written whole or not at all.

## 0.6.2

**New**
- On built-in graphics, F1 > Graphics > "I have HD textures (PCSX2 pack)" uses a PCSX2 texture pack you already
  have: pick its folder, restart, and the game uses its textures. The pack is used where it is, not copied.
- F1 > Controls > Mouse in the game: turn it off to play with a controller without the mouse moving the camera or
  pressing buttons.

**Changed**
- When you transform, the vehicle's engine now fades out over a moment instead of stopping dead (on the PS2 it
  cuts off). Set TF_ENGINE_SOFT_STOP=0 in settings.ini for the original cut. The README now lists what differs from
  the PS2 on purpose, and how to turn each one off.
- The FPS counter on built-in graphics now shows the real number of new pictures, so it can read lower than before.
  The game itself is not slower: it now shows more frames.
- The old-driver warning reads more clearly, and its link fits on one line.

**Fixed**
- Built-in graphics (Intel and others): no more coloured boxes around HUD pieces and see-through effects, and no
  more flicker on effects such as an opening warp gate, while textures load.
- Built-in graphics: the window no longer redraws the same picture over and over. In full screen on slow laptops
  the game runs faster (about 16% more frames on a ThinkPad T480s). Thanks to TheBrousse.
- The setup no longer stops with "prerequisites installed, but not found yet". It installs each tool and checks it
  at once, it no longer trusts Windows' "already installed" for Python or the Visual Studio Build Tools, it says
  clearly when Windows asked for permission and nobody answered, and it says which file your antivirus blocked.
  Its log now records what it found, so problems can be solved quickly.

## 0.6.1

**Fixed**
- 0.6.0 could not be installed with the European disc: the setup stopped while building the game. Thanks to
  TheBrousse for the fix.

## 0.6.0

**New**
- F1 is redesigned: each setting has one kind of control (a switch, a slider or a list), the default list is
  short, and one "Show all settings" switch shows everything. Quit is now its own tab.
- F1 > Graphics > "Trees close to you": the trees near the camera fade out (as on the console) or stay.
- F1 > HD textures: making them now says first what it costs (disk space and time on your graphics card). A
  finished set can be verified, and any broken images can be made again.
- On laptops with two graphics chips, the game now uses the stronger one.
- If your Intel graphics driver is very old, the game says so at start and shows where to get a new one. Old
  Intel drivers scrambled the picture and the F1 menu.

**Changed**
- HD textures are no longer made on built-in graphics or cards with under 3.5 GB of video memory: making them
  in the background made the game stutter or crash there. The update removes an HD set made on such a PC (once),
  and the game uses its own textures.

**Fixed**
- The warp gates in levels now swirl, as in the HQ. On every graphics card the swirl stood still.
- The electric shock effect (EMP grenades, the electric weapons) crackles and flickers again instead of showing a
  still purple coat, and at the same speed at any frame rate.
- Intel graphics no longer start with a black screen for a moment.
- The FPS counter showed 600 or more on some PCs instead of the real rate.
- The bright band in the sky with the modern glow (bloom) is gone.
- The European disc: "Press ENTER" now works with the keyboard in all five languages.
- A rare crash when a warp tunnel started.
- F1 > Graphics > Resolution showed a size that is not the game's ("Auto (2560 x 1344)") with the native renderer.
  It now says the game is drawn at the screen's size.

## 0.5.4

**Fixed**
- An update could crash a PC (the screen went black and the graphics driver restarted) while it was making HD
  textures, and the update stopped half way. The texture maker now works in smaller pieces on graphics cards that
  need it, notices a driver restart, and carries on where it was instead of stopping.
- If the setup window closes or crashes during an update, the update keeps going and finishes. Opening the setup
  again shows how it went. (This part reaches you from the next update on, since an update runs with the setup
  from the update before.)
- A setup run as administrator now puts the shortcuts where every user of the PC sees them, and the player who is
  signed in can change the game's files (settings, saves, HD textures).
- If Windows asks for permission during the install, the setup now says so, instead of looking stuck.

**New**
- The game is also in the Start menu, so Steam's "Add a Non-Steam Game" lists it. Started from Steam or another
  launcher, the game now counts as running until you quit it.

## 0.5.3

**Fixed**
- F1 > Controls showed "Invert mouse up / down" twice, with an error message, and changing it (above all with a
  controller) could switch straight back. It is one row again and keeps your choice.

## 0.5.2

**Fixed**
- The setup window now accepts the European disc (SLES-52388). In 0.5.1 it still asked for the USA disc and kept
  the Install button greyed out, so the European support could not be installed. Download the new tfa-setup.exe.

## 0.5.1

**New**
- The European disc (SLES-52388) is supported, as an experimental option: the setup accepts it and marks it as
  experimental. It plays in all five of its languages (F1 > Gameplay > Language, text and voices), and its 50 Hz
  mode now runs at the right speed. Thanks to TheBrousse, who maintains it.

## 0.5.0

**New**
- F1 > Graphics > Advanced has Smooth textures (on by default): characters and water no longer look blocky when
  the game's own textures are drawn at high resolutions. Thanks to galaxyawesome.
- F1 > Controls has "Invert mouse up / down". The game's own Invert Y option now only turns the controller stick
  around, so a save that had it on no longer turns the mouse upside down.

**Changed**
- Quit game is now a button at the bottom right of F1, and the top right shows the game's own frame rate.

**Fixed**
- When the frame rate stepped down because the PC could not keep up, the game froze for a moment at each step,
  which could look like the jet bike or the camera jumping. The steps no longer freeze the game.
- With F1 open, mouse clicks no longer reach the game's menus behind it.

## 0.4.9

**New**
- "Match screen" now also fills screens narrower than 16:9, such as 16:10 (1920x1200), 3:2 and 4:3, instead of
  showing bars above and below.
- The stick dead zones in F1 > Controls have an Auto choice, now the default: it measures where each stick rests
  when you do not touch it, so a worn stick no longer moves you on its own. Thanks to TheBrousse.
- F1 > About has "Make a report", which puts your logs, your settings and a short summary of your PC into one
  zip file to send with a bug report (no saves and no game files), and "Open logs folder". F1 > Saves has
  "Open saves folder".

**Changed**
- VSync is now off by default, so the frame rate is no longer held at your screen's refresh rate. The picture may
  tear; turn VSync on in F1 > Graphics if you prefer. If you turned VSync on before, it stays on. On FreeSync and
  G-Sync screens the game still stays just under the screen's top rate.

**Fixed**
- On some Intel integrated graphics the game window stayed black from start to end. It now notices this and
  shows the game another way. Thanks to TheBrousse.
- Changing VSync or the frame rate limit while in the HQ now takes effect at once. Before, the HQ kept its old
  frame rate until you left it.
- Exclusive full screen now fills the whole screen. On some screens it was a few lines short.
- A level loaded from a state that was saved at 30 frames a second now runs at your frame rate.

## 0.4.8

**Fixed**
- 0.4.7 could turn a good set of HD textures off and say "this graphics card makes broken HD images" when the
  card was fine. The card is now tested properly, and a set that 0.4.7 turned off comes back with this update.
- After "Restart to apply", or after an update that brings you back where you were, the game could stay at
  30 frames a second, and the HQ's Drop Zones screen at 15. It now comes back at your frame rate.
- Choosing 30 in the frame rate limit list, even in passing, no longer keeps the game at 30 after you pick
  another limit.
- After alt-tabbing out and back, the frame rate returns at once to what it was before.

## 0.4.7

**New**
- F1 > Controls has dead zone settings for the left and the right stick. Raise them if a stick that rests a
  little off centre moves you or the camera on its own.
- F1 has a Quit game page at the bottom of the list. It closes the game after you confirm.
- F1 > Graphics has a Thread placement setting (Off by default) that places the game's threads on the processor's
  cores. On some processors it gives a slightly steadier frame rate. It takes a restart. Thanks to galaxyawesome.
- The README has a "Where things are" section: where your saves, settings and logs are, and what to send with a
  bug report.

**Fixed**
- Deep Amazon, the boss on the temple roof: when he grabs you and spins, you are now held and spun with him.
  Above 30 frames a second you stayed standing on the ground.
- A stick that rests slightly off centre no longer keeps the menus scrolling on its own.
- HD textures made on a graphics card that gives broken images (some GTX 16 series cards) are now set aside, and
  the game draws its own textures instead of wrong ones (green and purple floors, a riverbed with another
  picture). Nothing is deleted. After a graphics driver update, F1 > Graphics > Check HD textures tries again.
- The HD texture check also catches an image that shows another picture, or is wrong in one part.
- Photo mode: turning HD textures on or off there, or loading a state saved there, no longer leaves the world
  frozen or the game running slow.
- The menus no longer drop to half the screen's refresh rate and stay there on some graphics cards.

## 0.4.6

**New**
- While the HD textures are being made, a small line in the bottom-right corner shows how far along they are. When
  they are done it tells you to restart, and F1 has a button for it that brings you back where you were.
- F1 > Graphics can stop making the HD textures for this session, and carry on again.

**Changed**
- The HD textures are now made only while the game is open. They stop when you close it and carry on from where
  they left off the next time you start it.

**Fixed**
- HD textures that came out with the wrong colours (green and purple floors in Antarctica on some graphics cards)
  are no longer used: the game draws its own texture there instead, and the next HD check makes them again.
- With a DualSense, the HQ's first-time messages (the warp gate, the first Data-Con and the like) now come from the
  controller's speaker, like the other radio calls.

## 0.4.5

**Fixed**
- The setup now also checks for the Windows SDK, which the C++ build needs next to Visual Studio's C++ tools.
  Without it the setup stopped at "Disc and game" with "No CMAKE_C_COMPILER could be found". When it is
  missing, the setup adds it to your Visual Studio (Windows asks for permission once). Run the setup again; the
  steps it already finished are kept.

## 0.4.4

**New**
- Render scale (F1 > Graphics, native renderer): draws the picture with fewer pixels and enlarges it to fill the
  window, at 100%, 85%, 75%, 67% or 50%. Softer, but much lighter for the graphics card: on integrated graphics
  that cannot keep up at the screen's resolution it can more than double the frames you see. 100% by default, so
  nothing changes unless you pick it. Thanks to TheBrousse.
- VSync setting (F1 > Graphics). On, as before, the game draws at most one picture per screen refresh. Off, it
  draws as many as your PC can, even on a 60 Hz screen (lower input delay, the picture may tear). The frame rate
  cap still applies.
- Local contrast (F1 > Graphics, native renderer, off by default): gives rocks, ice and metal more depth while
  keeping the colours and the overall brightness. It has a strength slider. The HUD and the menus are not changed.

**Changed**
- Faster start-up with the native renderer: its shaders are now made while the game is built and stored inside
  it, so even the very first start on a PC no longer spends several seconds (up to 20 seconds on low-end PCs)
  preparing them. The grass shaders, which were prepared again at every start, are now kept too. Thanks to
  TheBrousse.

**Fixed**
- On a 60 Hz screen the HQ's Drop Zones screen no longer drops to 15 or 30 frames a second; it now runs at 60 like
  the rest of the HQ.
- The game's film player now finds the sound of films whose sound is marked a little differently. On the European
  disc this made the Melbourne House logo and the intro movie stop the game with an error screen; the US disc's
  films were not affected. Thanks to TheBrousse.

## 0.4.3

**Fixed**
- The setup no longer stops at "Disc and game" with "No CMAKE_CXX_COMPILER could be found" on PCs that have
  more than one Visual Studio installed. It now uses the one that has the C++ tools. Run the setup again; the
  steps it already finished are kept.

## 0.4.2

**New**
- Discord status: while you play, your Discord profile can show the level you are in (or the HQ, the main menu,
  or a film), the Autobot you play with a small picture, and for how long. It needs the Discord app running on
  your PC; without it nothing happens. On by default; switch it off in F1 > Other > Discord status.
- Two new looks for the native renderer in F1 > Graphics, both off by default: "Glow: Modern bloom" draws the
  game's glow at your screen's full resolution, and "Tone mapping: Filmic" gives the 3D world a film-like look with
  more contrast and richer colour. Each has a strength slider under it. The HUD and the menus stay as they are.
- The button pictures in the game's prompts now follow your controller layout (F1 > Controls > Controller
  buttons): with "Triggers fire", a Jump prompt shows L2 and a Fire prompt shows R2. The L1 / L2 / R1 / R2 labels
  of the Mini-Con loadout in the HQ follow it too.

**Fixed**
- Playing with keyboard and mouse, the prompts could show PlayStation buttons (for example "(X) Open" at a
  Mini-Con) when a controller that never rests was plugged in, such as a pedal, a flight stick or a virtual pad
  from a mapping tool. Such a device now only counts once it has been seen at rest, so your keys are shown.
  Thanks to SirCebollo for the report.
- Antarctica: the whole picture could turn bright bluish white for a single frame.
- A texture could sometimes be drawn from an older picture that had already been replaced. This was found while
  looking into SirCebollo's report of a green and purple pattern on Antarctica's canyon floors; if you still see
  that pattern, please tell us.
- With a DualSense, a radio call you replay with Show Objective in the pause menu now plays from the controller's
  speaker again, like the first time.
- If something goes wrong while the game is starting, it now stops right away and its log says why. Before, the
  game could start and then close on its own about 5 seconds later.

**Changed**
- More of the native renderer is now split into a game part and a graphics-card part, on the way to a Vulkan
  renderer. Nothing should look different.

## 0.4.1

**Fixed**
- The films (intro, story and ending movies) now fill the screen at their own wide shape. Before, they sat small in
  the middle inside a 4:3 box.
- With the "one-hit kills" cheat on, the boss fights (Starscream, Megatron, Cyclonus, Tidal Wave) could never end:
  the boss lost all his health at the first hit but was never knocked down, so the level stayed stuck. The bosses
  now take normal hits with that cheat (F1 > Mods & cheats > "One-hit kills on bosses" brings back the original
  behaviour). This was in the original game too.
- Loading a save state made at a higher frame rate while the game is limited to 30 fps no longer makes everything run
  twice as fast.
- The darker patches on some jungle ground have softer edges instead of hard straight lines.

**New**
- RecompLauncher support (thanks to Xarishark): a release now also comes as a small ZIP that RecompLauncher can
  install and start. It uses your own USA disc image and builds the game for you, the same way as the setup, and
  RecompLauncher can show and change the main display, graphics and controller settings. In RecompLauncher's
  Big Picture mode the game starts in full screen, unless you already picked a display mode yourself.
- "Smooth pictures between frames" (off by default) now moves body parts along their turn instead of in a straight
  line, so they no longer shrink for a moment while turning.

**Changed**
- Behind the scenes the native renderer is being split into a game part and a graphics-card part, the first step
  toward a Vulkan renderer for Linux, the Steam Deck and Android. Nothing should look different.

## 0.4.0

**Fixed**
- The setup no longer stops at once with "powershell could not be started: program not found" on PCs whose PATH
  is missing Windows' own folders. Download the new tfa-setup.exe and run it again.

## 0.3.9

**Fixed**
- The setup no longer stops with "prerequisites installed, but not found yet: vs" on PCs that already have Visual
  Studio (or its Build Tools) without the C++ tools. The setup now adds the C++ tools itself; Windows asks for
  permission once. If it still fails, the message explains how to add them by hand.

## 0.3.8

**Fixed**
- HD textures on graphics cards that make them black (some NVIDIA GTX 16 series): the HD texture maker now checks
  every image and tries safer ways on such cards. Existing HD sets are checked once after this update; broken images
  are made again (or, if the card cannot make them, the game's own textures are used).
- The desktop shortcut is now made by the update too (it did not appear for installs updated from inside the game).

**New**
- Controller buttons can be changed: F1 > Controls > Controller buttons, with a "Triggers fire" preset (swaps the
  bumpers and triggers) and "Reset to default". The adaptive triggers follow your layout.
- F1 > Graphics: an "HD textures: On / Off" setting. The "Texture pack" settings only show with the Emulated
  renderer, which they belong to.

## 0.3.7

**Fixed**
- Hot Shot's red parts (and other dark textures) no longer turn black or navy on some NVIDIA cards (GTX 16 series).
  The HD texture maker can produce broken images on those cards; the game now notices a black, colour-missing or
  colour-swapped HD image and uses the game's own texture instead. A repair for the HD set itself comes next.

## 0.3.6

**Fixed**
- HUD Off (F1 > Gameplay) now hides the whole HUD at once, with no restart: the bars, the Mini-Con ring, the insignia,
  the messages and the crosshair. Photo mode hides it too.
- Recon mode on the keyboard: the right mouse button goes in, zooms in two steps, then goes out. Quick clicks are no
  longer missed, and B no longer does recon (you can still bind a key to it in F1 > Controls).
- First person: the car now uses its normal car camera instead of a broken view from inside the car. First person
  comes back when you transform back into the robot.

## 0.3.5

**New**
- Playing with keyboard and mouse, the game's help texts name your keys: "W A S D - Move/Strafe" and "Mouse -
  Look/Aim" instead of the analog sticks, also for steering, recon mode and the Glide Mini-Con. With a controller the
  original words come back.
- Existing installs also get the desktop shortcut, with their next update.

## 0.3.4

**New**
- You can play while the HD textures are being made: the setup has a "Play now" button during that step. The
  textures you see first (menus, the HQ, your Autobots, the first levels) are made first, and new ones appear in the
  game while you play. Making them pauses while the game runs and carries on when you close it, unless you tick
  "Keep making HD textures while I play".
- A "Fast" choice for the HD textures: about 9 minutes instead of about an hour on a GTX 1080, a little less sharp
  on the ground. The setup suggests Fast or Best for your graphics card.
- If the game is started before the HD textures are finished, a small window finishes them in the background.
- F1 > Graphics: "Open texture folder", and "Make HD textures" for anyone who skipped them. F1 shows how many are made.

**Fixed**
- "Sharp text" now says so when its fonts have not been made yet, instead of quietly showing the old text.

## 0.3.3

**Fixed**
- HQ with Hot Shot in a 4:3 picture: the character select showed jumbled letters where his car pictures belong, and
  the QUIT station showed a big grey panel after leaving Options. Both show the right pictures now.

## 0.3.2

**Fixed**
- Closing the setup before it finished and starting it again no longer opens the game. The setup opens instead,
  with a "Finish the setup" button that carries on where it stopped.

**New**
- The setup puts a "Transformers Armada" shortcut on your desktop after the first install (it starts the game).

## 0.3.1

**Fixed**
- The frame rate no longer stays at 60 in levels and the HQ when the frame rate limit is set higher (for example 144
  or 165). The "Frame rate limit" setting now always decides.

**New**
- The settings menu (F1) works with a controller: open it with the PS button (on Xbox, hold View and Menu), move with
  the D-pad, Cross (A) to choose, Circle (B) to go back.
- DualSense and DualShock 4: the light bar shows your Autobot's colour (Optimus red, Hot Shot yellow, Red Alert blue).
- DualSense: adaptive triggers for weapon Mini-Cons (missiles click, cannons click harder, the sniper rifle resists
  steadily), off in car mode. The shot fires at the click. "Trigger strength" in F1 > Controls.
- DualSense: the controller's speaker plays the transform sound, enemies spotting you, the low-health warning and HQ
  calls (Bluetooth or cable). "Surround" plays all sound from both the PC and the controller, with a delay setting
  for Bluetooth. Both are in F1 > Controls.

## 0.3.0

**Fixed**
- Linux and Steam Deck (Proton): the screen no longer turns pink after the Atari logo. The game now shows its picture
  under Proton (checked on Linux with GE-Proton). Building the game still needs Windows.

**New**
- DualSense and DualShock 4: the PS button opens and closes the settings menu (F1). On an Xbox controller, hold View
  and Menu together.
- DualSense and DualShock 4: the light bar blinks blue and red while your health is low, and blinks while your Autobot
  is destroyed. It can be turned off in F1 > Controls ("Light bar warnings").

## 0.2.9

**New**
- Once the game is built, starting the setup again starts the game straight away, so a game launcher (for example
  Quiver) can use the setup as its Play button. Hold Shift while starting it to open the setup's window instead.

**Fixed**
- Emulated renderer: a single garbled frame (red and green bands) that sometimes showed a second or two after
  loading a save state.

## 0.2.8

**Fixed**
- The setup no longer stops at "Disc and game" with "detected dubious ownership" when the game is installed on a
  drive formatted as exFAT or FAT32 (many external drives and memory cards).

## 0.2.7

**New**
- The game can be started straight from its .exe, for example as a non-Steam game in Steam (Steam Deck with Proton).
  It finds its own folder and makes its settings file on the first start, like Play.bat. Building the game still
  needs Windows.

## 0.2.6

**Fixed**
- The setup no longer stops at "Tools" with "pip install cmake failed" when another program (for example Inkscape)
  has put its own Python on your PC. It now uses a full Python install, or installs one.

## 0.2.5

**Fixed**
- The setup no longer stops at "Tools" with "no newer package versions are available" when Git is already
  installed but Windows can't find it. It now finds and uses the Git you have.
- Native renderer: the HQ warp gate's tunnel no longer flickers dark every few frames. It pulses smoothly, like on
  the PS2.

## 0.2.4

**Fixed**
- With the Emulated renderer (Graphics > Renderer), your Autobot's shadow on the ground was missing. It's back.
- The setup program now builds and publishes itself automatically again.

**Changed**
- The setup program now carries proper Windows file details and avoids things antivirus programs tend to dislike,
  so it should be flagged far less often.

## 0.2.3 (first public release)

**New**
- Settings menu (F1) tidied up: presets at the top of Graphics (Low, Medium, High, Ultra), related options merged,
  and the fine details under "Advanced".
- "Trees: Full 3D at any distance" option: no more flat trees popping in the distance (heavy; Ultra turns it on).
- Xbox controllers vibrate, and the button prompts follow your controller (PlayStation or Xbox symbols, or your
  keyboard keys). Thanks to TPepperoni.
- Modern stick response: a light touch walks, running starts at about a third of the stick. Thanks to TPepperoni.
- The game's .exe now has its own icon, made from your disc.

**Fixed**
- Ragdolls behave as on the PS2 at every frame rate: Megatron's kick throws you into the lava again instead of
  kicking you over and over, and falls no longer spin in the air.
- Human mode: enemies now aim at your size instead of shooting over your head.
- First-person view: walking, running and jumping work like in third person.
- The crosshair is no longer cut in half by the ground.
- Movies no longer stutter when the game is in the background (alt-tab).
- Less input delay at 30, 60 and 90 fps frame caps.
- A busy PC (a video render, a big download) no longer turns the main menu black; the game just runs slower.
- The HQ's Options screen no longer flashes pixelated blocks during its camera move.
- The Emulated renderer at very high settings no longer crashes on graphics cards with less memory.
- Antarctica's music plays again when you replay the level after finishing it (an original PS2 bug).
- Decepticlones dropped by a dropship no longer hang frozen in the air after a cutscene (an original PS2 bug).
