# Working notes

How it is built, every tool and setting, and what is known so far. The short version is the [README](../README.md).

**State, 24 Dec 2026:** the clinic, a part of Central Yharnam and (with a save of the owner's) the Hunter's Dream run, with all ray tracing at about 30 pictures per second, in runs of at most 60 seconds; of the sound only a small part is heard. What follows is the state of the day before.

**State, 23 Dec 2026, 13:58: steps 1 to 3 of 7 done, steps 4 and 5 begun.** The title goes through its whole start; we get through all menus with buttons, make a new save, go through the character creator with the hunter on screen, sign the contract, save, and go on with that save. The first room loads and is drawn as a finished picture: walls, furniture, light, the hunter on the table, the colours, the health bar. The opening scene in the clinic plays on the finished screen, with subtitles; Options skips it. The hunter then gets up from the table and walks through the room with the stick held forward, and the camera follows. The menu and the inventory open. All of this was done by planned buttons in runs of at most 60 seconds; no person has played yet, and nothing has run for longer than about two and a half minutes.

There is a window, with controller and keyboard; there was no sound then. Judged by eye only: nothing has been compared with the console's picture. The Vulkan checker had no complaint over the opening scene, getting up from the table and walking; the character creator was not run under it. The room runs at a steady 30 pictures per second in the window on an RTX 3090, as the original does; without a window the same walk reaches 27 to 28 (why is not known; perhaps Windows gives a program without a window less). Only this room was measured. The opening film was skipped then.

## Playing

1. Build it once: `cargo build --release --offline`.
2. Double-click `Play.cmd`. The launcher opens: choose the folder with `eboot.bin` once (it is kept in `folder.txt`, which stays out of the repository), set how the game looks, press Play. Arrows, Enter and Esc work too.
3. There is no time limit. Close the game's window to end; it waits until saving is over, 30 seconds at most. The launcher then comes back, and says so if the game stopped by itself.

F1, or both sticks of a controller pressed at once: our own menu over the game. Ray tracing (between its steps), fog, movement blur, colour fringes and the whole screen change at once, the rest from the next start; while it is open the game gets no buttons, but goes on.

F11 or Alt+Enter: the whole screen, and back. The title bar shows the pictures per second. Saves lie in `play-saves`, apart from those of test runs. Each start first copies them to `play-saves-kept` with the date (about 15 MB each; nothing deletes old ones), and does not go on if that fails. `Play.cmd` runs its own copy of the program in `play`, so building does not disturb a game. What happened is in `logs/play.txt`, the run before in `logs/play-before.txt`.

How it looks stands in `looks.txt`, which the launcher writes and the game reads at its start. By hand there is a little more; the launcher leaves alone what it does not know. Delete the file for the original look. After a change the first minutes stutter once.

| In looks.txt | Does |
|---|---|
| `height=1440` | draws with so many rows instead of 1080, in steps of 180 up to 2160 (4K), whatever size the window has |
| `width=3440` | beside `height=1440`: a wide picture. The game's camera sees more at the sides; menus and bars keep their shape in the middle. Up to twice as wide as 16 to 9; without it the shape stays |
| `filter=16` | floors and walls at a slant stay sharp; 2, 4, 8 or 16 |
| `stretch=1` | a cleaner stretch when the window has another size than the picture |
| `upscale=2160` | our own upscaling: draws with `height` rows and builds so many out of several pictures; more than `height`, in steps of 180 |
| `rays=3` | ray tracing: 1 for shade in corners by real rays instead of the title's guess, 2 for shadows of the lamps too, 3 for reflections too. Needs a card that can do it; otherwise it is left out and the log says so |
| `frames=60` | shows 60 pictures a second: ours in between the title's 30. Needs `upscale`; see [pictures in between](framegen.md) |
| `smear=0` | what moves fast stays clear; without it the title smears it, as on the console |
| `fringe=0` | red, green and blue stay together at the sides; without it the title pulls them apart, as on the console |
| `full=1` | the game begins on the whole screen |
| `fog=30` | light hangs in the air around lamps, 0 to 100. Needs `rays=3`; see [looks](looks.md) |

Controller: Xbox (shakes too), DualSense or DualShock 4 by cable or Bluetooth (no shaking yet). It counts only while our window is in front. On an Xbox controller the View button is the touch pad, Menu is Options.

| Key | Does | Key | Does |
|---|---|---|---|
| W A S D | walk | I J K L | look |
| Enter | cross | Backspace | circle |
| E | square | Q | triangle |
| 1, 2 | L1, L2 | 3, 4 | R1, R2 |
| F, R | left, right stick pressed | T | touch pad |
| arrows | directions | Tab | Options |

Not tested yet: a real controller in anybody's hands; closing in the middle of a save and going on with it; any long session. `Play.cmd` was tried on 24 Dec 2026 with a new game, up to the end of the opening film: the launcher starts the game, and comes back when it ends. Copying older saves before the start was not part of that.

Not there yet: typing a name (it is always Hunter), the place of a finger on the touch pad, the mouse. The first minutes stutter while the driver makes the graphics programs; it keeps them for the next time.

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
| `src/film.rs` | Films: plain MP4 files, read by Windows' own media parts, given to the title when their time has come |
| `src/services.rs` | Installed parts, dates, dialogs, trophies, and "signed out" for all that is online |
| `src/ajm.rs`, `src/at9.rs`, `src/at9_tables.rs`, `src/audio.rs` | Compressed sound: the title's jobs, our ATRAC9 decoder, the format's numbers. Sound output: all ports mixed into two channels and played by Windows |
| `src/events.rs`, `src/video.rs` | Event queues; the screen's clock at 59.94 Hz and the pictures in line |
| `src/gnm.rs`, `src/gpu.rs` | Writes the few graphics commands the driver writes; reads all of them, one thread per queue |
| `src/looks.rs`, `src/stretch.rs`, `src/upscale.rs`, `src/between.rs`, `src/rays.rs`, `src/pen.rs` | What we draw better than the original: the settings, the stretch into the window, upscaling, pictures in between, rays; the small language our own graphics programs are written in |
| `src/gcn.rs`, `src/shade.rs`, `src/spirv.rs` | Reads the console's graphics programs, translates them, puts the result together |
| `tools/sheet.py` | Puts saved pictures on one overview sheet |
| `tools/values.py` | How bright saved pictures are, and where, in numbers |
| `tools/goon.sh`, `tools/try.sh`, `tools/newgame.sh` | Build and play by themselves: go on with the save into the first room; a new game to the character creator; the same with own folders. `goon.sh` gives each run its own copy of the save kept in `logs/save-after-contract`; `SECONDS_=60` sets the time. The first steps: `BB_FAST="8:sprj_sm24_eng.fsb+250" SECONDS_=60 sh tools/goon.sh FOLDER "sprj_sm24_eng.fsb+200/9" "sprj_sm24_eng.fsb+16:options sprj_sm24_eng.fsb+50:forward*900"` |
| `src/launch.rs` | The launcher: the program without a word behind it. Writes `looks.txt` and `folder.txt`, copies the saves, starts `play` as a program of its own and says how it ended. `launch FILE.png` draws it into a picture |
| `src/watch.rs` | Where the drawing thread spends its time, by function and by line (`BB_WATCH`) |
| `tools/walk.sh`, `tools/speed.sh` | The same walk through the first room each time, for its pictures per second; the second also with the card's clock and the watcher, which slow it down |
| `tools/tour.py`, `tools/tour.json` | A tour without hands: `python tools/tour.py run` visits each stop of the list, measures, takes pictures and says what is wrong; `list` shows the stops, `run walk menu` visits only those, `--looks "height=1440 filter=16"` draws better than the original (default: the original), `--check` runs under the Vulkan checker, `--bare` saves no pictures (saving one holds everything up for a moment, so only this gives the true speed), `--set BB_FLOW=1` hands on one more setting, `busy.txt` names programs it waits for, `--times 3` three rounds. Each stop is a run of at most 60 seconds with its own copy of a save. A stop with `move` puts the hunter somewhere else on the same map, in that copy only: the tour looks for the place `from` in the save (three numbers and a 1.0), which has to be there exactly once, and writes `to` over it. The place for `yharnam` was read off a save editor's list (Noxde's, used as a program; its source was not read), and our file was the same as the one it made, byte for byte. All of it lands in `logs/tour/DATE` (about 300 MB each; may be deleted by hand). First tour, 23 Dec 2026, without a window: all six stops fine; pictures per second: start 30, opening 30, walk 30, camera turns 29 (slowest second 25), menu 27 (slowest 24), character creator 30 |
| `src/looks.rs` | What we draw better than the original, as the player set it; the cameras' shape for wide pictures |
| `tools/steps.py` | One whole picture draw by draw at a stop of the tour: `python tools/steps.py walk sprj_sm24_eng.fsb+620 logs/new "rays=1"` |
| `tools/times.py` | What each picture's time went into, from the logs of one or two runs with `BB_PACE=1` |
| `tools/beside.py` | The same part of several pictures beside each other, however many points each has |
| `tools/sharp.py` | How much fine detail saved pictures hold, against their own brightness (needs numpy and Pillow): `python tools/sharp.py logs/tour/DATE/1-walk` |
| `tools/even.py` | How evenly pictures went into the window: `python tools/even.py logs/tour/DATE` |
| `tools/test_tour.py` | Tests the tour with a made-up program |
| `tools/room.py`, `tools/card.py` | From such a run: counters and times for one picture in the room; what the card worked on |
| `tools/slow.py`, `tools/pieces.py` | Sum up a run with `BB_SLOW`: by draw, by program |
| `build.rs` | For the linker: a setting that keeps the title's memory at the same address in each run (otherwise the driver makes all programs again, 5 seconds), and our icon |
| `tools/art/` | The icon, our own drawing: `python tools/art/icon.py` makes both files anew (needs Pillow) |
| `src/gfx.rs`, `src/draw.rs`, `src/tile.rs` | Vulkan: device and memory; draws and pictures; the order of points in the console's pictures |
| `src/kept.rs` | Keeps each translated program and what it was drawn with; the next start makes them all before they are needed |
| `src/early.rs` | Remembers which parts of the files a session of `play` read, and reads them early the next time |
| `src/ahead.rs` | Makes the drawing programs on threads of their own, and the light's before they are asked for |
| `src/fog.rs` | Air that the lamps light up (`fog=30` in the looks, off by default; see [looks](looks.md)) |
| `src/finer.rs`, `tools/finer.py` | An experiment, off by default: finer pictures of the player's in place of the title's (`BB_TEXTURES_OUT=folder` keeps the title's, `BB_TEXTURES=folder` shows the finer ones). They are the title's pictures still: never in this repository |
| `src/vk.rs`, `src/ops.rs` | Written by `tools/bind.py` from the lists in the Vulkan SDK |
| `tools/readcode.py`, `tools/gcn.py`, `tools/gcn_names.txt` | Show the title's code and its graphics programs in readable form; the names of the operations |
| `src/threads.rs` | Threads, waiting, keys, shared locks, counts |
| `src/run.rs` | Runs the title; reports a gap, a crash or the end of the time |
| `src/main.rs` | The commands |
| `src/tests.rs` | Made-up programs only |

## What a run says

`GAP` a function that is not written, `CRASH` where in which module, `NOTE` something not done as the title expects, `SAYS` what the title writes to its console, `FILE` a file it opened or did not get, `TIME` the time was over; before it, `AT` where each thread stands and which of our functions it is in. `GPU` what the graphics queues did, `SAVE` what happened to saves, `SHOT` a picture that was saved.

Settings for a run, as environment variables: `BB_TRACE=logs/trace` writes all graphics commands; `BB_DRAW=0` leaves the graphics card alone; `BB_SHOT=folder` with `BB_SHOTS="60 300"` saves those pictures as PNG; `BB_LOOK=folder` keeps the graphics programs; `BB_SAVES=folder` puts the saves elsewhere; `BB_KEYS="MOMENT:button ..."` presses buttons (a real controller is then ignored), `MOMENT:forward*20` holds a stick or button for 20 pictures (`forward backward goleft goright lookup lookdown lookleft lookright`); `BB_FAST="4:MOMENT"` lets the title's time run up to 8 times as fast until then (a plain number counts pictures); `BB_SLOW=MOMENT` finishes and times each draw from then on; `BB_STEPS=MOMENT` writes down one whole picture draw by draw and saves each target on the way, with what each program is given and how each list of a vertex program begins (these lines stand before the draw they belong to); `BB_ALL=MOMENT` saves every large picture that draws go into, once; `BB_FORM=37,44` limits the pictures of `BB_STEPS` to those Vulkan forms (the same picture may have another form in another run); `BB_GIVEN=PROGRAM` prints the fixed numbers one graphics program is given, each time they change, and `BB_PEEK="POINTER OFFSET ..."` beside them numbers of the title itself; `BB_WATCH=MOMENT` lists at the end which of our functions and lines the drawing thread spent its time in; `BB_PACE=1` prints the pictures of each second and what they were made of, and after three seconds without a picture where each thread stands and what the sound decoder does (`STILL`, `SOUND`); `BB_CARD=MOMENT` times six pictures on the card itself (`CARD`) and tells each wait for a word in memory (`WAIT`); `BB_STILL=0` turns the mirror off (see below); `BB_WINDOW=1` opens the window for `run`, `BB_WINDOW=full` over the whole screen without taking the keyboard (`--window full` for the tour); `BB_SOFTEN=1` lets the title soften edges before our upscaling, to compare; `BB_LAMPS=1` tells which lamps the lit air knows; `BB_CARD_MANY=50` lets `BB_CARD` look at so many pictures; `BB_GROWN=1` tells each picture made anew with more layers or levels (`GROWN`), each wait of over 9 ms for a drawing program (`WAITED`), whether one made ahead was the right one (`GUESS`), and tables a program reads over the slow way (`SLOWLY`); `BB_KEEP=600` gives unused pictures back from so many MB on; `BB_FLOW=1` also saves, for each picture of `BB_SHOTS`, the scene, how it moved and the title's own numbers for that, unpacked, about 330 MB each; `BB_GATHER=MOMENT` saves what the upscaling is given, picture after picture, unpacked (about 35 MB each), to try others on it without the title; `BB_LOOKS="height=1440"` is what `looks.txt` is for `play`; `BB_EARLY=file` lets a run write down what it reads and read what is in that list early (`play` and the launcher do so with `cache/early.txt`; `BB_EARLY=0` turns it off); `BB_KEPT=file` does the same for translated programs (`play`: `cache/programs.bin`; `BB_KEPT=0` turns it off), and `BB_KEPT_CHECK=1` translates all the same and counts what differs; `BB_LIMIT=55` ends `play` after that many seconds: every test of `play` sets it.

Measure speed on the second run after a change to the graphics programs: in the first the driver makes them all again.

A MOMENT is `5` (seconds, buttons only), `p450` (a shown picture), `name` (a file with that in its name was opened), `name#2` (the second time), `name+30` (30 pictures later); then `/12` (every 12 pictures from there) and `<other` (until that moment). `BB_SHOTS` takes them too. Example: `BB_SHOTS="sprj_xm24.fsb+2/6"`, the start of the first room.

The time limit is firm: the report begins up to 0.6 seconds before it, and at the limit the program ends even if the report is not complete.

## Known so far

- 539 functions of 39 libraries were missing at the start. `check` shows how many are left.
- The title's code holds no direct system call: it reaches the outside only through functions we give it.
- 17,127 places read the thread pointer, all in the same nine-byte form.
- *Saves are safe against a crash (25 Dec 2026).* The title writes over its files in place. Before a file is changed it is copied to `.before-NAME` beside the save; when the title closes the save all is flushed to the disk, then the copies go (at most 47 ms in any one second on arrival). Copies found at the next start, or after a write that failed, are put back. The player is told once in a window when a save fails. `BB_FULL=1` acts as if the disk were full. Tried: a spoiled file with its copy beside it, started with the launcher's Play; a full disk for a whole run.
- Local time is that of Windows, with summer time.
- Not done as on the console: thread priorities and choice of cores are kept but not used. A lock that no thread owns any more is not found out.
- Dialogs are over as soon as they open. Nothing online works, and it says so.
- Graphics programs reach all memory through a table of pages, so they may follow any address as on the console. A mask register holds one lane only: programs that count or pick lanes are not right yet. Two cases are: values passed between the four points of a square, and scalars put aside in lanes.
- Settings that a program loads from a fixed place are read when the draw is prepared, once, and handed over in the card's own memory.
- Tables of up to 128 KB that pixel programs read, such as lights, are copied into the card's own memory once for each stretch of work. Vertices come from the mirror, or from the PC's memory where they change.
- Memory filled with one value (nothing, a grey, two half-size floats) is not written but cleared in the picture that lies there, also when it is a single side of a surrounding. Before that we waited 29 times for the card in one picture of the room, now 6 times.
- Pictures that are made anew in another size give the old one back when the card is done with it (before: 249 left lying in 35 seconds, and the card's memory rose from 3 to 10 GB). From 6 GB on, or with half of the 16,384 places taken, pictures that only stand for memory and were not used for 20 seconds go too, and are read again when needed. All pictures together may take 10 GB; the report names the most they took. In the room they stay at about 1.5 GB.
- Known and open, from the review of 23 Dec: textures that the title changes in a small place may show up to 31 pictures late (`calm`, `glance`); plain ones of one level and up to 8 MB, such as the letters of the font, are looked at whole each time since letters were seen missing; a small table changed between two draws of the same stretch of work is read as it was (`near`); a target with several layers that was made larger forgets how far its layers lie apart (`grow`).
- The mirror: a second copy of the title's memory in the card's own (6 GB, only on cards with at least 11 GB). Blocks of 64 KB that did not change at two looks are copied there and read from there. This took the card's work for one picture from 83 to 26 ms. A block that was still for long is looked at in only 8 places each time, and whole every 32nd time: a small change to it may show up to 31 pictures late. None was seen.
- Three small programs of the title that only copy or fill memory are known by the sum of their words and done as plain copies. Signs that the card writes are gathered and written at the next break between draws.
- Stutters, found and mended in the night of 24 Dec 2026 in Central Yharnam, with all rays, 1440 rows made into 2160:
  - *The small memory all graphics programs share (24 Dec 2026).* The title's particles are moved by five small programs that hand out places in a list by two counters there. We left all five out until now. It is 64 KB at the end of the title's range (`ours::small`), so copies and counting work as in any memory; one lane of ours is one lane, so a counter goes up by one and the count of lanes before it is none.
  - *The first time in a place* the card's driver makes each drawing program for 50 to 150 ms; later it has them on the disk. Threads make them now. An object of the scene comes a few pictures later instead of holding everything up (at most 8 ms are waited per picture); what fills the screen, and shadows, may not be left out. The title's light has about forty programs beside each other in memory: from the first ones we tell what the others will be asked for and make them ahead, again whenever that changes. First visit: 24.9 pictures per second and 1 in the slowest second before, 29.1 and 12 now. To get a true first visit again, start the program under another name: the driver keeps what it made by that.
  - *A second with 7 pictures at always the same spot* had two causes. Small levels of pictures that programs had just written each made the picture anew and waited for the card (116 times); now there is room for them from the start (`lengthen`). And the title's grid of light, 65 KB, which the card itself writes in each picture, was read by every point of the screen from the PC's memory: 81 ms instead of 0.2 for twelve pictures, when much of the screen was lit by it. The card copies it for itself first (`carried`). Now 29.8, slowest 28.
- For one picture a dark shape lay across the view in Yharnam (24 Dec 2026). The card's own copy of the title's memory was looked over in a few places only where nothing had changed for long, and wholly every 32nd picture: a list just loaded there could be the old one for up to a second. Now a list that was not in use a moment before has its whole stretch compared (`State::still`).
- Cape and straps of the hunter were see-through, even when he stood still (mended 24 Dec 2026). They were drawn right; the title's own blur for movement smeared them. Their vertex program has an if and an else, and `gcn::needs` read on from the first half into the second as if both ran: a register that only the first half writes over counted as changed, the list of bones of one picture ago was not found, and all points came from one far place. What holds behind a jump that is always taken now comes from where it is jumped from.
- Some pixel programs read more places than their vertex program writes. The console gives something, Vulkan allows none of it: we write 0 there (`missing` in `State::draw`).
- The upscaling remembers how far away each point was, and lets go of old pictures where something else stood, or where all around became darker or brighter (`src/upscale.rs`).
- *What is heard (24 Dec 2026).* Of 266 banks of sound 238 (928 of about 1,010 MB) are in the console's own ATRAC9, decoded by `src/at9.rs`. The rest the title decodes itself: Vorbis (11 banks, the background of places), plain samples and MPEG (some creatures). Test runs are silent unless `BB_SOUND=1`; `BB_HEAR=file` keeps what is played, as plain 16-bit samples, two channels, 48000 a second. `play` is always heard.
- *How the decoder was checked (24 Dec 2026).* All 266 banks go through it without a block it refuses. Against FFmpeg 13 streams of 9 banks spread over all of them, up to 2 MB each: alike to 136 dB and more, which is rounding. One exception, on purpose: FFmpeg reads the values of the deep channel (six channels, three streams in the game) as never below zero. Read with a sign the peak is 1.02 and nothing lies below 20 Hz; without, 4.3 and a third of it does. Highs that are made of noise (ways 0 and 1 of `make_high`) use another noise than FFmpeg, so they would only be as loud, not alike; none was met in those streams. `bb-port at9 SETTINGS IN OUT` decodes a file of whole blocks. In a bank the start of a sound is kept divided by 32.
- *The first way into a place (25 Dec 2026).* The way into Yharnam reads over a thousand small files, about 1.1 GB; from a slow hard disk that takes nearly a minute the first time after a restart. The order of the files on the disk hardly mattered (12 and 11 s for 400 of them), reading four at once did (12.7 and 8.0 s), and so does beginning early. So `play` writes the parts it read into `cache/early.txt` every ten seconds (names and places in steps of 256 KB, no contents, 4 GB at most): first what the first 40 s wanted, then what was read last, then what older sessions wanted. The launcher reads them as soon as it is open, the game goes on with it, and takes no more than a third of the free memory; Windows gives that memory back when somebody wants it. With Windows' memory of these files emptied first (each opened once without buffering, which is close to a restart but not the same): not there after 54 s before, 31.2 s with the list and no head start, 11.1 s with the launcher open for 20 s. With everything in memory it was 18.7 to 24.1 s without the list; in truth two large files were still read from the disk then, so about 11 s is what a place takes with all in memory. Pieces of a file are kept together and read forwards, one reader takes up to 4 MB at a time, and after 48 parts in a row that the list does not know the reading stops: the player went somewhere else (tried only by its tests). With that 10.8 s, once. The very first visit to a place is as slow as before.
- *Films (24 Dec 2026).* Four MP4 files, H.264 with 1920 by 1080 dots and AAC with six channels. Media Foundation, a part of Windows, reads them (`src/film.rs`); ten pictures and seven seconds of sound of `sprj_advertise` were the same as FFmpeg's to the last bit. Without those parts of Windows (its N editions) films are over at once, as before. In test runs that is always so unless `BB_FILM=1`: a film would take most of a run. The tour's stop `film` plays the opening one. Windows may list a film's streams backwards, and the title counts languages by their order, so ours are put into the order of the file by the lengths of their first pieces. `bb-port film FILE [STREAM OUT]` says what is in a film or writes out its beginning. Its sound goes out through a port of its own, 1024 samples at a time; with 1024 kept ready that ran dry about once a second and the sound slipped 1 ms a second behind the picture. Two and a half pieces are kept now, and the first picture stands for 64 ms until the sound is there. Over 40 s of the opening film (stop `film`) and 33 s of the one that comes when nobody presses anything on the start screen (stop `waiting`, about two and a half minutes of waiting, run fast) no gap was counted, and the sound stayed at one and the same distance, 6 to 17 ms before its picture, without the way through Windows and the screen. A test run loses about three pictures of a film each time it saves one. The credits were only read, not seen in the game. After a restart of the PC the first way into Yharnam took over 54 s from a slow hard disk, and about 19 s the next time, when Windows had the files in memory: a tour that never arrives is then worth a second try.
- *Even steps at 30 (25 Dec 2026).* The count can be right and the steps still uneven: when one picture is late, the next came a single tick after it, and that went on for up to a second (50, 17, 50, 17 ms). One picture is now held for a tick, at most three times in a row (`clock` in `src/video.rs`), so that loading at 60 goes on. The last 22 s of the same way through Yharnam, once each: 44 of 660 steps were off before, 15 of 661 now.
- *Read by eleven reviewers (25 Dec 2026), changed:* 30 ms of sound lie ready instead of 21 (a recording had 16 holes of 32 samples in 34 s of a busy scene; none in the runs since, but the run before had none either); a place for sound that stops answering is opened anew, and shaking rests while another window is in front or our menu is open (neither tried by hand); packing to small numbers keeps the brightest that fits, as the console does; places of corners are marked as invariant; lists of buffers not drawn for 20 s are forgotten; how much pictures may take goes by the size of the card; an end that the title asks for waits for a save.
- *Translated programs are kept (25 Dec 2026).* The way into Yharnam needs 417 programs and 358 ways to use them. `cache/programs.bin` holds them under a name made of the title's own words and of what was asked for; it belongs to one build of ours, one set of settings, and stays on this PC. About 30 MB for one place. At the start threads make them all in half a second, while the logos show. One run each through the same place: objects left out because their program was not ready: 124 before (386 when the programs were also new to the driver), none after; in the second of the arrival 127 ms of translating and 142 ms of waiting for the driver before, at most 3 and 61 ms in any second after. In a third run all 409 that were compared were the same as a new translation. In a later run 39 objects still came late: what was not met before is not in the file. The first visit to a place is as before.
- *Found by them and open:* offsets when sampling a smaller level are as long as on the largest; questions what was seen are never answered truly; pictures the title drew into and dropped are not given back; the title cannot show its message that a save failed.
- *How it keeps in step.* The title gives pieces of 256 samples and waits as long as each lasts. Windows' clock runs a little differently, so a piece lasts up to 0.4 % longer or shorter, by how much lies ready (`Port::lasts`). About 60 ms lie between the title and the speaker by design; not measured. Speakers at the sides and behind go into the two at 0.7, the deep one is left out.
- A sound with one channel made the title hang for good, first seen in Yharnam: its decoders are made for two channels, we counted two, so nothing ever fitted and the title asked again and again while it held a lock. The sound's own settings say how many it has.
- What the title's commands wait for is left to the card's own order where possible. In the room we now wait about twice per picture: for settings that the card makes, and at its end.
- Tried and taken out again: letting the card copy those settings itself. It broke the draws into pieces and brought the room down to 9 pictures per second.
- Work is handed to the card in portions while the rest is prepared; at the end of each picture we still wait for it.
- A program is compared with memory once per picture, a picture that never changed is looked at whole only every 32nd time and at 64 places otherwise. A change in between could be missed; none was seen.
- Fills of memory that belongs to a target are put off until somebody reads it there. The title itself, reading such memory, would see the old values.
- *Particles that are more than a point (24 Dec 2026).* Two kinds of draws were left out until now. Mist, smoke and dust: one point that the console divides into twelve triangles round a middle. Sparks and trails: one point that a third program makes a strip of up to 8 corners of, or longer ribbons (40, added 25 Dec 2026). We put the title's two or three programs one behind the other into one vertex program and run it for each corner (36 for each point, or three times two less than the corners of the strip); what one leaves for the next stays in the program's own memory (`shade::disc`, `shade::strip`). A triangle that was not made has all its corners at 0. Only these two forms are written; other finely divided surfaces are still refused with a note.
- *Reads that name their own form (24 Dec 2026).* A list says in which order its parts are taken (`x, 0, 0, 1` for one number). That holds for `buffer_load_format`, not for `tbuffer_load_format` and its stores, which name the form themselves and take the parts as they come (AMD, Sea Islands programming guide, table of buffer instructions). We used the order for both: the title's particles lost three of each four numbers and stood 220 metres away. Seen by reading the list of particles in a picture taken apart (`tools/steps.py`): each group of four was `x, 0, 0, 1`. A draw without a complaint from the checker is no proof that it can be seen.
- *Merged programs need both sets of numbers (24 Dec 2026).* Each of the title's programs gets 16 numbers at its start. Of merged ones we handed over only the main one's; the first found the size and spacing of its lists in the wrong ones, and every point read particle 0. Now the first one's 16 stand behind the main one's (`given` in `shade.rs`). Found with squares drawn in fixed places, as high as corners were made: all were equally high. The dust in the clinic is seen since then. `tools/steps.py` drops every `BB_` setting from outside; one for a trial goes at the end of its line.
- *And once more in the Hunter's Dream (24 Dec 2026).* Four of those large particle programs were asked for at once, 10 to 13 seconds each, and took all four threads; every drawing program waited behind them. The first arrival stood still for 7 to 9 seconds. They have threads of their own now (`Pipe::slowly`), and the first arrival goes on without a stop; its slowest second had 13 pictures.
- *A picture that stood still for eight seconds, once (24 Dec 2026).* The first time the title moves its larger particles, NVIDIA's driver works 7.6 s on that one program (`10d52e8e00`, 5,000 instructions, many branches), and later has it on the disk; so it was seen once and never again. All compute programs are now made on threads; the large ones for particles are left out until they are ready, all others are waited for (`State::compute`). What the driver needs more than 200 ms for is said in the log. For such things always run under another program name as well.
- Not written: other surfaces divided finely and other geometry programs, tiles spread over the memory's channels.
- Also not written: a program that reads a drawn picture as plain memory sees old data; a draw that reads its own target is only reported; targets that are several layers at once; more than one rectangle per draw.
- A jump over instructions that no lane does is not followed; number-only instructions in between still run. No such case is known to matter yet.
- The graphics card may write everywhere in the title's memory, also where the title itself may only read.
- A word in a graphics buffer that is no command (0x242) meant that the title had already used that buffer again: we were too late with a slow picture. We now wait up to 5 seconds before a buffer is given back.
- The question what was seen of a draw is always answered with yes.
- *Open: a wall lamp, papers and the tops of pillars were missing in one picture (24 Dec 2026).* Seen once in the clinic with the full look (run 081230, picture 1514); 75 pictures later all was there. Not found again in 608 pictures taken one after the other there. It is not the answer above: with "not seen" as the answer to all, the lamp and pillars stay. No program was being made in that second, and no draws were counted as left out.
- Between the last file of the first room and its start the title waits about 90 pictures (3 seconds). Not explained; all its threads are idle then.
- Test runs must begin with the same save: a run cut off while the title saves can leave one it does not go on with.
- After 20 seconds without an answer from the card, drawing stops for the rest of the run.
- After a crash nothing ever goes on: Windows writes its report over the 128 bytes below the stack that the title may still use.
- The title counts on addresses of at most 40 bits: its own lock keeps the owner's thread in 40 bits. What we hand out as a handle comes from `keep_low`.
- Memory: 5 GB that the title places itself and 1 GB that we place. While a part is taken out of a mapped area, the rest of that area is gone for a moment; another thread that reads it just then would crash.

## Next

1. Sound: whether it keeps step with the picture and how it sounds by ear, over a longer time.
2. What it still lacks: finely divided surfaces, particle counters.
3. Better than the original: [docs/looks.md](looks.md). Its table says which steps are built.

## Rules

- No code from other PS4 projects, and their source is not read. Facts come from AMD's public documents (for graphics: Sea Islands Series Instruction Set Architecture, 1.3), Khronos' lists for Vulkan and SPIR-V, the ELF and System V documents, the owner's own dump and our own runs.
- No file of the title in this repository. No library from outside so far.
- Licence: GPL-3.0-or-later.
