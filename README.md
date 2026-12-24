# Gaslamp

*Bloodborne (PS4, version 1.00) as a PC build of our own, for people who own the game.*

Gaslamp loads the game's program from your own copy and runs it on Windows. Everything it needs around it is written here from scratch: system functions, files and saves, controllers, and a Vulkan renderer that translates the console's graphics programs. It is written in Rust and uses no outside libraries.

**Early days.** This is a work in progress for curious people, not something to play through.

## State (24 December 2026)

| Works | Not yet |
|---|---|
| Title screen, menus, character creator, opening scene | Sound and films |
| Saving, and going on with a save | Anything beyond the first room is untested |
| Walking and looking around in the first room | Graphics cards other than the RTX 3090 are untested |
| 29 to 30 pictures per second (the game's own limit is 30) | Typing a name, mouse, vibration on PlayStation controllers |

Some system functions are still missing or simplified, so expect it to stop in places nobody has been to.

## Better than the original, if you like

Set in `looks.txt`; delete the file for the original look.

- **Sharper:** drawn with up to 2160 rows, and our own upscaling over several pictures
- **Ultra wide:** more to see at the sides, menus in their right shape
- **Ray tracing:** shade in corners, shadows from lamps, reflections. It makes the scene somewhat darker than the original
- **Pictures in between (experiment, off):** shows close to 60 pictures per second in most scenes, with visible faults at edges in fast camera turns

## What you need

- Your **own copy of the game**, version 1.00, as an unencrypted folder with `eboot.bin` in it. We do not provide it, link to it, or help to get or decrypt one. Encrypted files are refused
- Windows 11 (10 is untested) and a recent Rust toolchain
- A graphics card with Vulkan 1.3; for ray tracing one that can do ray queries. Tested on one PC: i7-12700K, RTX 3090

## Try it

1. `cargo build --release --offline`
2. Write the path of your game folder into `folder.txt`, one line. It is only read, never changed
3. Double-click `Play.cmd`

Saves go into `play-saves`, and are copied before each start. The first minutes stutter while the graphics driver prepares. Keys and controllers: [working notes](docs/notes.md).

## More

- [Working notes](docs/notes.md): every part, tool and setting, and what is known to be missing
- [The look](docs/looks.md): how sharpness, wide pictures, upscaling and ray tracing are built
- [Pictures in between](docs/framegen.md): how 30 become 60, and what is still wrong with it

## Rules

- No game files in this repository, in issues or in pull requests: no programs, pictures, sounds or saves
- No code from other PS4 projects, and we do not read their source. Facts come from AMD's public documents, the Khronos registry, the ELF and System V documents, published papers and our own runs
- Written with the help of an AI (Claude)

Licence: [GPL-3.0-or-later](LICENSE). This is a fan project. It is not connected with or endorsed by Sony Interactive Entertainment or FromSoftware; Bloodborne is a trademark of its owner.
