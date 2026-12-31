<p align="center"><img src="tools/art/gaslamp.png" width="160" alt="A street lamp in the fog"></p>
<h1 align="center">Gaslamp</h1>
<p align="center"><i>Bloodborne (PS4, version 1.00) as a PC build of our own, for people who own the game.</i></p>
<p align="center"><img src="docs/launcher.png" width="800" alt="The launcher: settings for sharpness, ray tracing, fog, shape and screen, and a button to play"></p>

Gaslamp loads the game's program from your own copy and runs it on Windows. Everything it needs around it is written here from scratch: system functions, files and saves, controllers, and a Vulkan renderer that translates the console's graphics programs. It is written in Rust and uses no outside libraries.

**Early days.** This is a work in progress for curious people, not something to play through.

## State (26 December 2026)

| Works | Not yet |
|---|---|
| Title screen, menus, character creator, opening scene | Sound and films are new and were only tried for minutes |
| Saving, and going on with a save | Most of each place: twelve were visited for under a minute each, and nobody has played for long |
| Walking and looking around in twelve places, among them Central Yharnam, the Hunter's Dream, the Cathedral Ward and Cainhurst | Graphics cards other than the RTX 3090 are untested |
| 29 to 30 pictures per second (the game's own limit is 30); also in the fight in Central Yharnam with ultra wide, ray tracing and the 60 mode all on, except for a second or two on the first visit after an update | Vibration on PlayStation controllers |

Some system functions are still missing or simplified, so expect it to stop in places nobody has been to.

## Better than the original, if you like

Set in the launcher, in the menu over the running game (F1, or both sticks pressed), or by hand in `looks.txt`. Everything can be switched off for the original look.

- **Sharper:** drawn with up to 2160 rows, and our own upscaling over several pictures
- **Ultra wide:** more to see at the sides, menus in their right shape
- **Ray tracing:** shade in corners, shadows from lamps, reflections. It makes the scene somewhat darker than the original
- **Clearer in movement:** the console's movement blur can be switched off
- **No colour fringes:** the console pulls red, green and blue apart towards the sides, like a cheap lens; that can be switched off too
- **Fog in the light (off):** lamps light up the air around them, and what stands in between throws a shadow into it
- **A quiet screen:** health, items and echoes fade away while nothing happens and come back when they matter; if you like, with the items at the bottom, or at the very edges of a wide screen
- **A compass:** with a red mark where you fell and lost your echoes
- **Attacks on the triggers:** if you like, the shoulder buttons and triggers of a controller change places, and so do the hints
- **One switch for all of it:** "How it looks" in the launcher goes from the console's look to the whole remaster, at 30 or at a real 60, and back; a mix of your own is kept in `looks-mine.txt`, the one before it in `looks-mine-before.txt`
- **A real pause:** the game stands still while our menu is open
- **Photo mode:** F3 stops the world, hides the bars and lets you fly the camera, zoom, tilt and keep the picture at full size
- **Mouse and keyboard:** the mouse turns the camera itself, and the hints can show keys, or the buttons of an Xbox controller, drawn sharp
- **A wider view:** the camera can open further than on the console
- **Straight to the title:** without the makers' names
- **Pictures in between (experiment, off):** shows close to 60 pictures per second in most scenes, with visible faults at edges in fast camera turns

## Keys for the curious

The studio left its own test switches in the game, turned off. Here they work, while you play:

| Key | What it does |
| --- | --- |
| F2 | Numbers at the bottom of the picture: pictures per second, then everything, then off |
| F3 | Photo mode |
| F5 | The studio's free camera. First it flies (left stick or W A S D to move, right stick or I J K L to look, L2 and R2 down and up, L1 slow, R1 fast) and your hunter stands still; press again and it stays where it is while you play on; press again and it is off |
| F6 | You cannot die |
| F7 | Enemies stand still |
| F8 | Stamina, bullets and the like do not run out |

F4 opens them as a menu.

**Developer** in the launcher opens our own version of the start menu the studio had: other starts than the title, every place with a lantern, a map viewer that flies from one to the next, and a menu viewer that opens the menus of the game, with the studio's own test menus in English. It always plays with a fresh copy of your saves (`dev-saves`), so nothing you do there touches the real ones.

What is on is written on the picture. Everything is off again at the next start. What you win while they are on is saved as always.

## What you need

- Your **own copy of the game**, version 1.00, as an unencrypted folder with `eboot.bin` in it. We do not provide it, link to it, or help to get or decrypt one. Encrypted files are refused
- Windows 11 (10 is untested) and, to build it yourself, a recent Rust toolchain
- A graphics card with Vulkan 1.3; for ray tracing one that can do ray queries. The game takes about 2 GB of its memory in the original look and about 4 GB with everything on. Tested on one PC: i7-12700K, RTX 3090

## Try it

**Ready-made:** `Gaslamp.zip` from [Releases](https://github.com/Click2x/Gaslamp/releases). Unzip it, start `Gaslamp.exe`, press **Find it**, then Play. It is not signed, so Windows may ask first. It holds nothing of the game.

**Built by yourself:**

1. `cargo build --release --offline`
2. Double-click `Play.cmd`: the launcher opens
3. Press **Find it**: it looks through your disks for your own unpacked copy and checks that it is whole. Or show the folder with **Choose**. Then it offers to copy the game into a folder of Gaslamp's own, on the disk you pick, and to play from there; or play from where it is. Yours is only read, never changed or moved. Then press Play

`python tools/pack.py` puts the built program into a folder of its own, `dist/Gaslamp`. `Gaslamp.exe` there needs nothing else beside it, except your copy of the game.

**Update** in the launcher looks for a newer version when you press it, and only then; a second press fetches and builds it. It needs Git, Rust and a folder that was fetched with `git clone`; with the ready-made one, download the newer one instead. Your saves and settings stay, and if the new version cannot be built, the old one does.

Saves go into `play-saves`, and are copied before each start. The first minutes stutter while the graphics driver prepares. Keys and controllers: [working notes](docs/notes.md).

## More

- [Working notes](docs/notes.md): every part, tool and setting, and what is known to be missing
- [The look](docs/looks.md): how sharpness, wide pictures, upscaling and ray tracing are built
- [Pictures in between](docs/framegen.md): how 30 become 60, and what is still wrong with it

## Rules

- No game files in this repository, in issues or in pull requests: no programs, pictures, sounds or saves
- No code from other PS4 projects, and we do not read their source. One exception that is not a PS4 project: how the console's compressed sound (ATRAC9) is laid out was learned from [FFmpeg](https://ffmpeg.org)'s decoder by Rostislav Pehlivanov (LGPL 2.1 or later), and the format's number tables in `src/at9_tables.rs` are taken from there. The decoder itself is our own. Facts come from AMD's public documents, the Khronos registry, the ELF and System V documents, published papers and our own runs
- Written with the help of an AI (Claude)

Licence: [GPL-3.0-or-later](LICENSE). This is a fan project. It is not connected with or endorsed by Sony Interactive Entertainment or FromSoftware; Bloodborne is a trademark of its owner.
