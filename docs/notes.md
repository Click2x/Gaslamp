# Working notes

How it is built, every tool and setting, and what is known so far. The short version is the [README](../README.md).

**State, 23 Dec 2026, 13:58: steps 1 to 3 of 7 done, steps 4 and 5 begun.** The title goes through its whole start; we get through all menus with buttons, make a new save, go through the character creator with the hunter on screen, sign the contract, save, and go on with that save. The first room loads and is drawn as a finished picture: walls, furniture, light, the hunter on the table, the colours, the health bar. The opening scene in the clinic plays on the finished screen, with subtitles; Options skips it. The hunter then gets up from the table and walks through the room with the stick held forward, and the camera follows. The menu and the inventory open. All of this was done by planned buttons in runs of at most 60 seconds; no person has played yet, and nothing has run for longer than about two and a half minutes.

There is a window, with controller and keyboard; there is no sound. Judged by eye only: nothing has been compared with the console's picture. The Vulkan checker had no complaint over the opening scene, getting up from the table and walking; the character creator was not run under it. The room runs at a steady 30 pictures per second in the window on an RTX 3090, as the original does; without a window the same walk reaches 27 to 28 (why is not known; perhaps Windows gives a program without a window less). Only this room was measured. The opening film is skipped.

## Playing

1. Build it once: `cargo build --release --offline`.
2. Write the folder with `eboot.bin` into `folder.txt` (one line; the file stays out of the repository).
3. Double-click `Play.cmd`. There is no time limit. Close the window to end; it waits until saving is over, 30 seconds at most.

F11 or Alt+Enter: the whole screen, and back. The title bar shows the pictures per second. Saves lie in `play-saves`, apart from those of test runs. Each start first copies them to `play-saves-kept` with the date (about 15 MB each; nothing deletes old ones). `Play.cmd` runs its own copy of the program in `play`, so building does not disturb a game. What happened is in `logs/play.txt`, the run before in `logs/play-before.txt`.

How it looks stands in `looks.txt`, read at the start; delete the file for the original look. After a change the first minutes stutter once.

| In looks.txt | Does |
|---|---|
| `height=1440` | draws with so many rows instead of 1080, in steps of 180 up to 2160 (4K), whatever size the window has |
| `width=3440` | beside `height=1440`: a wide picture. The game's camera sees more at the sides; menus and bars keep their shape in the middle. Up to twice as wide as 16 to 9; without it the shape stays |
| `filter=16` | floors and walls at a slant stay sharp; 2, 4, 8 or 16 |
| `stretch=1` | a cleaner stretch when the window has another size than the picture |
| `upscale=2160` | our own upscaling: draws with `height` rows and builds so many out of several pictures; more than `height`, in steps of 180 |
| `rays=3` | ray tracing: 1 for shade in corners by real rays instead of the title's guess, 2 for shadows of the lamps too, 3 for reflections too. Needs a card that can do it; otherwise it is left out and the log says so |
| `frames=60` | shows 60 pictures a second: ours in between the title's 30. Needs `upscale`; see [pictures in between](framegen.md) |

Controller: Xbox (shakes too), DualSense or DualShock 4 by cable or Bluetooth (no shaking yet). It counts only while our window is in front. On an Xbox controller the View button is the touch pad, Menu is Options.

| Key | Does | Key | Does |
|---|---|---|---|
| W A S D | walk | I J K L | look |
| Enter | cross | Backspace | circle |
| E | square | Q | triangle |
| 1, 2 | L1, L2 | 3, 4 | R1, R2 |
| F, R | left, right stick pressed | T | touch pad |
| arrows | directions | Tab | Options |

Not tested yet: a real controller in anybody's hands; closing in the middle of a save and going on with it; `Play.cmd` since it copies saves and program (before that it worked); any long session.

Not there yet: sound, films (each is over at once), typing a name (it is always Hunter), the place of a finger on the touch pad, the mouse. The first minutes stutter while the driver makes the graphics programs; it keeps them for the next time.

## Commands

```
cargo test --offline
cargo run --release --offline -- check <folder with eboot.bin>    # loads it, runs nothing
cargo run --release --offline -- gaps <folder>                    # what is missing, by module
cargo run --release --offline -- run <folder>                     # runs to the first gap, 20 seconds; a number after it sets another time, 60 at most
cargo run --release --offline -- play [<folder>]                  # a window, no limit; without a folder the one in folder.txt
cargo run --release --offline -- shaders <folder>                 # translates graphics programs kept with BB_LOOK; no title, no graphics card
```

| File | Does |
|---|---|
| `src/image.rs` | Reads a program: wrapper table, segments, names, relocations. Refuses encrypted parts |
| `src/memory.rs` | Memory from Windows at a fixed place; nothing is ever writable and executable at once |
| `src/link.rs` | Connects the modules; what nobody has leads to a numbered stub |
| `src/thread.rs` | Thread data: the places that read fs:[0] are changed to a Windows thread slot, in memory only |
| `src/names.rs`, `names.txt` | Finds a function's name from its hash |
| `src/ours.rs` | The system functions that are written: the list, locks, clocks, user, settings, services that are still empty |
| `src/arena.rs` | The title's memory: one block that can be shown at several addresses |
| `src/files.rs` | Files: the title's folder as /app0, only for reading; an open save as /savedata0, the only place that is written |
| `src/saves.rs` | Saves in our own folder `saves` |
| `src/screen.rs` | Our window, the way of a finished picture into it, and closing it without harming a save |
| `src/pad.rs`, `src/sony.rs` | Controllers: Xbox through XInput; DualSense and DualShock 4 by their own messages; the keyboard |
| `Play.cmd` | Starts it for playing |
| `tools/peek.ps1`, `tools/type.ps1` | Save what our window shows; press keys in it, only while it is in front. Both leave a game started with `Play.cmd` alone unless told `-Play` |
| `src/services.rs` | Installed parts, dates, dialogs, trophies, films, and "signed out" for all that is online |
| `src/ajm.rs`, `src/audio.rs` | Compressed sound: counted right, silent. Sound output: keeps time, plays nothing |
| `src/events.rs`, `src/video.rs` | Event queues; the screen's clock at 59.94 Hz and the pictures in line |
| `src/gnm.rs`, `src/gpu.rs` | Writes the few graphics commands the driver writes; reads all of them, one thread per queue |
| `src/looks.rs`, `src/stretch.rs`, `src/upscale.rs`, `src/between.rs`, `src/rays.rs`, `src/pen.rs` | What we draw better than the original: the settings, the stretch into the window, upscaling, pictures in between, rays; the small language our own graphics programs are written in |
| `src/gcn.rs`, `src/shade.rs`, `src/spirv.rs` | Reads the console's graphics programs, translates them, puts the result together |
| `tools/sheet.py` | Puts saved pictures on one overview sheet |
| `tools/values.py` | How bright saved pictures are, and where, in numbers |
| `tools/goon.sh`, `tools/try.sh`, `tools/newgame.sh` | Build and play by themselves: go on with the save into the first room; a new game to the character creator; the same with own folders. `goon.sh` gives each run its own copy of the save kept in `logs/save-after-contract`; `SECONDS_=60` sets the time. The first steps: `BB_FAST="8:sprj_sm24_eng.fsb+250" SECONDS_=60 sh tools/goon.sh FOLDER "sprj_sm24_eng.fsb+200/9" "sprj_sm24_eng.fsb+16:options sprj_sm24_eng.fsb+50:forward*900"` |
| `src/watch.rs` | Where the drawing thread spends its time, by function and by line (`BB_WATCH`) |
| `tools/walk.sh`, `tools/speed.sh` | The same walk through the first room each time, for its pictures per second; the second also with the card's clock and the watcher, which slow it down |
| `tools/tour.py`, `tools/tour.json` | A tour without hands: `python tools/tour.py run` visits each stop of the list, measures, takes pictures and says what is wrong; `list` shows the stops, `run walk menu` visits only those, `--looks "height=1440 filter=16"` draws better than the original (default: the original), `--check` runs under the Vulkan checker, `--bare` saves no pictures (saving one holds everything up for a moment, so only this gives the true speed), `--set BB_FLOW=1` hands on one more setting, `busy.txt` names programs it waits for, `--times 3` three rounds. Each stop is a run of at most 60 seconds with its own copy of a save. All of it lands in `logs/tour/DATE` (about 300 MB each; may be deleted by hand). First tour, 23 Dec 2026, without a window: all six stops fine; pictures per second: start 30, opening 30, walk 30, camera turns 29 (slowest second 25), menu 27 (slowest 24), character creator 30 |
| `src/looks.rs` | What we draw better than the original, as the player set it; the cameras' shape for wide pictures |
| `tools/steps.py` | One whole picture draw by draw at a stop of the tour: `python tools/steps.py walk sprj_sm24_eng.fsb+620 logs/new "rays=1"` |
| `tools/times.py` | What each picture's time went into, from the logs of one or two runs with `BB_PACE=1` |
| `tools/beside.py` | The same part of several pictures beside each other, however many points each has |
| `tools/sharp.py` | How much fine detail saved pictures hold, against their own brightness (needs numpy and Pillow): `python tools/sharp.py logs/tour/DATE/1-walk` |
| `tools/even.py` | How evenly pictures went into the window: `python tools/even.py logs/tour/DATE` |
| `tools/test_tour.py` | Tests the tour with a made-up program |
| `tools/room.py`, `tools/card.py` | From such a run: counters and times for one picture in the room; what the card worked on |
| `tools/slow.py`, `tools/pieces.py` | Sum up a run with `BB_SLOW`: by draw, by program |
| `build.rs` | One linker setting that keeps the title's memory at the same address in each run; otherwise the driver makes all programs again (5 seconds) |
| `src/gfx.rs`, `src/draw.rs`, `src/tile.rs` | Vulkan: device and memory; draws and pictures; the order of points in the console's pictures |
| `src/vk.rs`, `src/ops.rs` | Written by `tools/bind.py` from the lists in the Vulkan SDK |
| `tools/readcode.py`, `tools/gcn.py`, `tools/gcn_names.txt` | Show the title's code and its graphics programs in readable form; the names of the operations |
| `src/threads.rs` | Threads, waiting, keys, shared locks, counts |
| `src/run.rs` | Runs the title; reports a gap, a crash or the end of the time |
| `src/main.rs` | The commands |
| `src/tests.rs` | Made-up programs only |

## What a run says

`GAP` a function that is not written, `CRASH` where in which module, `NOTE` something not done as the title expects, `SAYS` what the title writes to its console, `FILE` a file it opened or did not get, `TIME` the time was over; before it, `AT` where each thread stands and which of our functions it is in. `GPU` what the graphics queues did, `SAVE` what happened to saves, `SHOT` a picture that was saved.

Settings for a run, as environment variables: `BB_TRACE=logs/trace` writes all graphics commands; `BB_DRAW=0` leaves the graphics card alone; `BB_SHOT=folder` with `BB_SHOTS="60 300"` saves those pictures as PNG; `BB_LOOK=folder` keeps the graphics programs; `BB_SAVES=folder` puts the saves elsewhere; `BB_KEYS="MOMENT:button ..."` presses buttons (a real controller is then ignored), `MOMENT:forward*20` holds a stick or button for 20 pictures (`forward backward goleft goright lookup lookdown lookleft lookright`); `BB_FAST="4:MOMENT"` lets the title's time run up to 8 times as fast until then (a plain number counts pictures); `BB_SLOW=MOMENT` finishes and times each draw from then on; `BB_STEPS=MOMENT` writes down one whole picture draw by draw and saves each target on the way; `BB_ALL=MOMENT` saves every large picture that draws go into, once; `BB_FORM=37,44` limits the pictures of `BB_STEPS` to those Vulkan forms (the same picture may have another form in another run); `BB_GIVEN=PROGRAM` prints the fixed numbers one graphics program is given, each time they change, and `BB_PEEK="POINTER OFFSET ..."` beside them numbers of the title itself; `BB_WATCH=MOMENT` lists at the end which of our functions and lines the drawing thread spent its time in; `BB_PACE=1` prints the pictures of each second and what they were made of; `BB_CARD=MOMENT` times six pictures on the card itself (`CARD`) and tells each wait for a word in memory (`WAIT`); `BB_STILL=0` turns the mirror off (see below); `BB_WINDOW=1` opens the window for `run`; `BB_KEEP=600` gives unused pictures back from so many MB on; `BB_FLOW=1` also saves, for each picture of `BB_SHOTS`, the scene, how it moved and the title's own numbers for that, unpacked, about 270 MB each; `BB_GATHER=MOMENT` saves what the upscaling is given, picture after picture, unpacked (about 35 MB each), to try others on it without the title; `BB_LOOKS="height=1440"` is what `looks.txt` is for `play`; `BB_LIMIT=55` ends `play` after that many seconds: every test of `play` sets it.

Measure speed on the second run after a change to the graphics programs: in the first the driver makes them all again.

A MOMENT is `5` (seconds, buttons only), `p450` (a shown picture), `name` (a file with that in its name was opened), `name#2` (the second time), `name+30` (30 pictures later); then `/12` (every 12 pictures from there) and `<other` (until that moment). `BB_SHOTS` takes them too. Example: `BB_SHOTS="sprj_xm24.fsb+2/6"`, the start of the first room.

The time limit is firm: the report begins up to 0.6 seconds before it, and at the limit the program ends even if the report is not complete.

## Known so far

- 539 functions of 39 libraries were missing at the start. `check` shows how many are left.
- The title's code holds no direct system call: it reaches the outside only through functions we give it.
- 17,127 places read the thread pointer, all in the same nine-byte form.
- Not done as on the console: thread priorities and choice of cores are kept but not used; the time zone is UTC. A lock that no thread owns any more is not found out.
- Dialogs are over as soon as they open, films too. Nothing online works, and it says so.
- Graphics programs reach all memory through a table of pages, so they may follow any address as on the console. A mask register holds one lane only: programs that count or pick lanes are not right yet. Two cases are: values passed between the four points of a square, and scalars put aside in lanes.
- Settings that a program loads from a fixed place are read when the draw is prepared, once, and handed over in the card's own memory.
- Tables of up to 128 KB that pixel programs read, such as lights, are copied into the card's own memory once for each stretch of work. Vertices come from the mirror, or from the PC's memory where they change.
- Memory filled with one value (nothing, a grey, two half-size floats) is not written but cleared in the picture that lies there, also when it is a single side of a surrounding. Before that we waited 29 times for the card in one picture of the room, now 6 times.
- Pictures that are made anew in another size give the old one back when the card is done with it (before: 249 left lying in 35 seconds, and the card's memory rose from 3 to 10 GB). From 6 GB on, or with half of the 16,384 places taken, pictures that only stand for memory and were not used for 20 seconds go too, and are read again when needed. All pictures together may take 10 GB; the report names the most they took. In the room they stay at about 1.5 GB.
- Known and open, from the review of 23 Dec: textures that the title changes in a small place may show up to 31 pictures late (`calm`, `glance`); plain ones of one level and up to 8 MB, such as the letters of the font, are looked at whole each time since letters were seen missing; a small table changed between two draws of the same stretch of work is read as it was (`near`); a target with several layers that was made larger forgets how far its layers lie apart (`grow`).
- The mirror: a second copy of the title's memory in the card's own (6 GB, only on cards with at least 11 GB). Blocks of 64 KB that did not change at two looks are copied there and read from there. This took the card's work for one picture from 83 to 26 ms. A block that was still for long is looked at in only 8 places each time, and whole every 32nd time: a small change to it may show up to 31 pictures late. None was seen.
- Three small programs of the title that only copy or fill memory are known by the sum of their words and done as plain copies. Signs that the card writes are gathered and written at the next break between draws.
- What the title's commands wait for is left to the card's own order where possible. In the room we now wait about twice per picture: for settings that the card makes, and at its end.
- Tried and taken out again: letting the card copy those settings itself. It broke the draws into pieces and brought the room down to 9 pictures per second.
- Work is handed to the card in portions while the rest is prepared; at the end of each picture we still wait for it.
- A program is compared with memory once per picture, a picture that never changed is looked at whole only every 32nd time and at 64 places otherwise. A change in between could be missed; none was seen.
- Fills of memory that belongs to a target are put off until somebody reads it there. The title itself, reading such memory, would see the old values.
- Not written: programs of more than two kinds per draw (surfaces divided finely, geometry programs), the shared memory of the whole card (counters for particles), tiles spread over the memory's channels.
- Also not written: a program that reads a drawn picture as plain memory sees old data; a draw that reads its own target is only reported; targets that are several layers at once; more than one rectangle per draw.
- A jump over instructions that no lane does is not followed; number-only instructions in between still run. No such case is known to matter yet.
- The graphics card may write everywhere in the title's memory, also where the title itself may only read.
- A word in a graphics buffer that is no command (0x242) meant that the title had already used that buffer again: we were too late with a slow picture. We now wait up to 5 seconds before a buffer is given back.
- The question what was seen of a draw is always answered with yes.
- Between the last file of the first room and its start the title waits about 90 pictures (3 seconds). Not explained; all its threads are idle then.
- Test runs must begin with the same save: a run cut off while the title saves can leave one it does not go on with.
- After 20 seconds without an answer from the card, drawing stops for the rest of the run.
- After a crash nothing ever goes on: Windows writes its report over the 128 bytes below the stack that the title may still use.
- The title counts on addresses of at most 40 bits: its own lock keeps the owner's thread in 40 bits. What we hand out as a handle comes from `keep_low`.
- Memory: 5 GB that the title places itself and 1 GB that we place. While a part is taken out of a mapped area, the rest of that area is gone for a moment; another thread that reads it just then would crash.

## Next

1. Real sound.
2. What it still lacks: finely divided surfaces, particle counters.
3. Better than the original: [docs/looks.md](looks.md). Its table says which steps are built.

## Rules

- No code from other PS4 projects, and their source is not read. Facts come from AMD's public documents (for graphics: Sea Islands Series Instruction Set Architecture, 1.3), Khronos' lists for Vulkan and SPIR-V, the ELF and System V documents, the owner's own dump and our own runs.
- No file of the title in this repository. No library from outside so far.
- Licence: GPL-3.0-or-later.
