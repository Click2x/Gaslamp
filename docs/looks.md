# Better than the original: sharper, wide screens, upscaling, ray tracing

Design, 23 Dec 2026; the table below says what is built. The owner asked for all four and for "getting this thing looking amazing".

## What we know (from earlier runs, first room, 1920 x 1080, RTX 3090)

| Fact | Where from | What follows |
|---|---|---|
| Per picture the card works 13 ms and has nothing to do for 27 ms (seven pictures, with the timer on, which slows a run) | `tools/card.py logs/card8.txt` | The card has room. What holds us at 30 is our own preparing |
| Work goes to the card in portions while we prepare the rest, so both already work at the same time. In the walk we wait only 4 ms per picture; preparing 1,500 draws takes 20 to 23 ms | `tools/times.py` on a tour's log | New effects can fill the card's free time. An earlier version of this page said we prepare and wait in turns: that was wrong |
| The title draws depth and several 1920 x 1080 pictures of surface properties first and lights them afterwards | `BB_STEPS` logs | Good ground for ray tracing: position and direction of each surface are already there |
| The card offers `VK_KHR_ray_query` and `VK_KHR_acceleration_structure`; our Vulkan list holds them | `vulkaninfo`, `src/vk.rs` | Rays need no outside library |
| Textures are filtered as the title asks; the card can do 16 times | `src/draw.rs`, `vulkaninfo` | Sharper floors and walls at a slant are a small change |
| The finished picture is stretched to the window in the simplest way | `src/screen.rs` | A better stretch is small and stands alone |
| Windows runs at 1920 x 1080; the connected screens also report 3840 x 2160 and 2560 x 1080 | Windows, 23 Dec | 4K and 21:9 can probably be seen here, after changing the Windows setting |

Upscaling makes a game faster only when the card is what holds it back. That is not so now: drawing smaller would gain nothing. It pays once we draw for 4K or trace rays.

## Order

Each step has a switch, is off until it passed its gate, and leaves the original look one key away.

| Step | What you see | What we do | Gate |
|---|---|---|---|
| 1. Room to work | Steadier 30, fewer dips | Make preparing a draw cheaper. **Built:** 12 % less (22.4 to 19.8 ms per picture) | Slowest second 29 or more: **not reached**, 21 to 25 in the walk |
| 2. Sharper | Clean floors and walls, fewer stair steps; a better stretch in the window | 16 times filtering; our own sharp stretch (Keys' cubic, `src/stretch.rs`). **Built:** `filter`, `stretch`. Larger shadow pictures: not done | Before and after side by side; 30 held |
| 3. More points | 1440p or 4K drawn for real | Every picture of screen size is made larger; programs that count in points are told so. **Built:** `height`; 29.5 pictures per second at 4K in the walk | Tour at each size; 30 held at 1440p |
| 4. Wide screens | 21:9 without bars, seeing more at the sides | The camera's width in the title's memory; what is left out at the edges; menus and bars stay in shape. **Built:** `width`; 28.5 per second at 3440 x 1440, walk and menu only | Tour at 21:9; nothing appears late at the edges; menus not stretched |
| 5. Upscaling | 4K look at the cost of 1440p | Our own, over several pictures: shift the camera by parts of a point, follow what moves, keep the history. **Built:** `upscale` (`src/upscale.rs`); 27 to 30 per second from 1440p to 4K at all six stops, no trails found by eye | No trails behind the hunter; better than step 2's stretch side by side |
| 6. Ray tracing | Soft contact shadows, real shadows from lamps, then reflections on wet stone and glass | See below. **Built:** the shade in corners, `rays=1`, shadows of lamps, `rays=2`, and reflections, `rays=3` (`src/rays.rs`, `gcn::lamps`); 28.4 per second in the walk with upscaling to 4K | Each effect alone, side by side; 30 held at 1440p with step 5 |
| 7. Pictures in between | Smoother movement: 60 shown a second | One of ours between two of the title's, menus on a layer of their own. **Built, off by default:** `frames`; see [its own page](framegen.md) | Even steps, 30 held: reached in most scenes. No holes or ghosts: **not reached** in fast turns |

Step 4 may change places with 3 or 5.

## Ray tracing, in three parts

1. **The world as triangles for rays. Built.** While the title draws a solid object, its own program also writes down where each corner went. That needs no knowledge of the object, and people with bones come out right. In the first room: 1.47 million triangles in 256 objects, built anew for each picture in 4 ms of the card's time; since 26 Dec 2026 what stands still is built once and moved along with the camera. What is behind the camera or beside the picture is not drawn by the title, so rays that go there find nothing. Objects with holes in their texture (leaves, torn cloth) are left out.
2. **Shade in corners and shadows from lamps.** Few rays for each point, then smoothed. The shade in corners is built: six rays for each point, up to 1.5 long, then the mean of 16 neighbours, about 2 ms at 1440p. It takes the place of the title's own shade, so nothing is darkened twice. **Shadows from lamps are built too** (`rays=2`): every lamp in the title's lighting programs works out the way from the point to the lamp and then fades with one over its reach squared. `gcn::lamps` finds that pattern in the programs themselves (26 of them, 1 to 12 lamps each), and the translation adds one ray there. All four numbers of a lamp must come from one load: other programs hold a gloss between 0 and 1 in the same way, and until 30 Dec 2026 the cobwebs of the Lecture Building shone where that was taken for a lamp. Whatever stands between makes the lamp fade out fully. The last 0.45 before the lamp do not count, or a lantern would shadow itself. With upscaling on the edges are soft, without it hard. Not covered: a family of four programs (38 of 350 lamp draws in the first room) that works differently, and the main light, which keeps the title's own shadow picture.
3. **Reflections. Built** (`rays=3`). The title's first program of light mixes the light of the surroundings with a picture of reflections, by its own mirror law and each surface's gloss. In the rooms seen so far it gets a single empty point there; ours goes into that slot. One ray for each point, spread as the gloss says. The colour of what it meets comes from the last finished scene, if that spot could be seen there; if not, only 15 % of the surroundings' light is taken away. The answer is smoothed over neighbours and carried along from picture to picture. Dull stone and the sky send no ray, and where it is not a clear mirror half of the points send one in one picture and the other half in the next. Limits: nothing outside the picture has a colour, and mirrors run one picture behind.

**While the card is late** (`State::ease`): when pictures come late and the card is what is waited for, it is spared something for three seconds: two rays a point for the corners' shade instead of six, rays for reflections at one point of four, and no shadows where a lamp gives less than about 4 % of its light. In the first second, and when that is not enough, there are no pictures in between either. In a fight in Yharnam's alleys at 21:9 with everything on this takes the card's work from 38.6 to 28.9 ms. `BB_EASE=number` asks for it in every picture (1 shade, 2 reflections, 4 lamps, 8 in between, together 15; 0 never).

All light replaced by traced light is not planned: the title's light is set by hand, and the look would no longer be its own.

## Lit air

`fog=0..100` in the looks, off by default, needs `rays=3` (`src/fog.rs`). After an idea seen in the PS5 version of Demon's Souls, where light hangs in the air around lamps and in shafts. The title's programs for light are given each lamp's place, reach and colour; `gcn::lamps_given` finds these numbers, so nothing is placed by hand. For each second point across and down one lamp is picked by chance and one place on the way there, one ray says whether the lamp reaches it, and neighbours and earlier pictures are brought together. Where something moved away (a weapon that was swung) there is no earlier light for the air; such a point goes on with that of the air around it at the same depth. Begun anew instead, it was ahead of everything around it while the light changed, and the weapon left a dark print on the wall. `BB_HAZE=1` makes the light in the air swell up and down, which shows such a print at once. A faint grey lamp that the title hangs on the player is left out. 30 suits Central Yharnam. Not covered: the sun and the moon, lamps of the family of four programs, and what is see-through (flames, glass) lies above the air. The Dream and the Lecture Building had no ray tracing until 30 Dec 2026: there the title uses another program for the shade in corners (`0x3485c7654b965a8`), which also mixes in the shade of the picture before. The camera stands in its numbers too, its turn four places further on (52 instead of 48), so both programs are known now (`rays::SHADE`, `rays::SHADE_MIXED`).

A third fault, mended on 30 Dec 2026: **a blue veil over dark rooms**, and an orange one over the garden of the Dream. The makers tint dark walls with faint lights that reach 5 to 15 metres, without a lamp to be seen; with the camera inside such a light all of the air before it shone. Real lamps are strong (8 to 25 in their own numbers) or small (2 metres). So a light counts in full from a strength of 7 or up to a reach of 2.5 metres, and a faint, wide one for a tenth. What it cost: the pale light over the pool in Old Yharnam is gone from the air as well.

Two faults of it showed in the film of arrival at Cainhurst and were mended on 29 Dec 2026:

- **A huge yellow light over half the castle.** The film hangs a light without a lamp far before the camera, to colour what is there, with a reach of 40 metres. In our air the whole ball glowed. Real lamps reach 15 metres at most in the 12 places looked at, so a light counts in full up to a reach of 16, less and less above that, and from 24 not at all (`Lamp::hangs`). The one other light left out by this is a faint one of 30 metres in the first ward.
- **A far tower stood out as a pale shape.** The title paints its sky and clouds over the scene after that is put together. The air went in before, so the sky covered it and the tower did not. Now the air waits until something reads the finished scene (`airless` in `draw.rs`). For some days it went in before smoke and sparks; but the title first copies the scene, then draws the panes of lanterns looking through that copy, and behind a gate far off in thick air they stood out as black specks, puffs of dust as black clouds (30 Dec 2026).

## Finer textures: tried, not worth it so far

182 colour textures of Central Yharnam made twice as fine with Real-ESRGAN (x4plus, then halved) and corrected back so that the title's own grain stays (`tools/finer.py`). By themselves they have clearer cracks and edges; in the game, at the usual distance, there is hardly a difference: the relief of stone comes from the textures for direction and gloss, which were left as they are. Loading them made the slowest second 13 instead of 25 pictures. They are the title's pictures still and never part of this repository.

## What the title's own names tell

The program holds no remarks of its makers, but some 2,900 names of drawing programs and labels of tools that were left inside. They show what the title does, and so where better ways exist today:

| Name in the title | What it is | Better way |
|---|---|---|
| `GXSsr` | reflections taken from what is on the screen | ours: traced (`rays=3`) |
| `AlchemySsao` | shade in corners, guessed from depth | ours: traced (`rays=1`) |
| `TemporalAntialias`, `FXAA` | smooth edges | ours: upscaling over time |
| `ScreenSpaceCascadedShadow_Soft`, `_PCF9` | shadows of sun and moon from maps in steps | none needed: see below |
| `GXFfxLightShaft` | shafts of light, painted | next: sun and moon in our lit air |
| `mg_TessellationMode` | surfaces divided finely, pushed out by a texture | the soft discs of mist and dust are drawn since 24 Dec; walls pushed out by a texture have not been met yet |
| `GXSss` | light that goes through skin | later: more samples |
| `BokehBlur` | what is out of focus | later: more samples |
| lens names: chromatic aberration, vignette, noise, distortion | faults of a lens, added on purpose | a switch for those who want it sharper |

"20Fps", "30Fps" and "60Fps" also stand there. They belong to a window for tests, not to a hidden faster mode.

**Why the shadows of sun and moon stay as they are (30 Dec 2026).** Taken apart in four places, their map (4096 by 4096, four steps up to 2, 8, 15 and 25 or 30 metres) holds only what moves: people, animals, a carriage, a door. The shadows of the houses are painted into the light of the walls beforehand. Rays that meet the whole world would darken those a second time, and the hunter alone has fine enough a shadow there already.

## What lies over the scene (30 December 2026)

After what the makers' later games do. All of it is off unless asked for.

- **Health and items** (`hud`) go away while nothing happens. The title draws them itself, on the layer that keeps menus apart from the scene (`between.rs`); where a piece lies, our program takes it out, moves it or lets it fade.
- **The compass** (`compass`) is drawn by the same program from distances to its strokes, so it is sharp at any size. Where the camera looks comes from the numbers for the corners' shade; where the hunter is, and on which map, stands in the title's own object for the hunter (0xc0 and 0x3f8). North is where the third number of a place grows: nobody says whether the makers meant it so. It shows only while the title shows the bar of health, so not in films.
- **The mark** is set where health falls to 0. In this title an enemy may pick up what was lost and walk away with it, so it says where one fell, not where the echoes are.

## How it looks and runs (24 December 2026)

- `looks.txt` holds the settings meant for playing: 1440 rows made into 2160, `rays=3`. Five stops while screenshots were saved: 28.9 to 29.6 pictures per second (the title's own limit is 30); walk and turns without screenshots 30; 21:9, the walk, 28.9 with screenshots. These hold only while nothing else loads the PC: during a large build of another project the same runs fell to 26 and below.
- A blocked lamp keeps part of its light (the fade goes only 40 % of the way to dark). Many lamps stand behind furniture to brighten a corner; blocked in full, shelves went black. The walk is about 11 % darker than without rays.
- **Upscaling was softer than no upscaling until the night of 23 Dec 2026.** The title's matrix for movement is rounded: with the camera at rest it still was 0.7 of a point off, so each picture was laid a little beside the last. Now the movement comes from the cameras themselves (`upscale::between`), and the title's matrix is the check and the way out. Then: a narrower mix, wider limits for what only the camera moves, twice the sharpening, and for things that move by themselves the kept picture counts only where it really fits.
- Fine detail in the walk, against its own brightness (mean of eight pictures): 4.68 before, **7.17 now**, 1440p without upscaling 6.68, real 4K 7.70. Camera turns: 4.22, without upscaling 3.94. In movement part of what the plain picture scores is false ripple and jagged edges.
- **Shade in corners and reflections were not drawn from the evening of 23 Dec 2026 until the next night**, the first public version included, and numbers from between (also the 7.17 and 4.22 above) are without them. A check for equal sizes threw both out in silence: the directions of surfaces are twice as fine as the shade. Now what is left out is said in the log, and the tour calls it wrong.
- Put right with it: the camera's turn leads from the world to the camera, not back (directions from depth fit the title's to 0.98 at five angles, before anywhere from 0.80 to -0.90); reflections took distances from a picture half as fine; in about one picture of ten they were one picture late.
- With all three parts drawn: fine detail in the walk 6.96, without rays 7.14; in turns 4.27.
- **Colour fringes, 24 Dec 2026.** The title lays the finished scene over itself three times, once for each colour, green 0.3 % and blue 0.6 % narrower than red. At the sides that is up to 6 points of 1920 between them. At 1080 rows it looks like a cheap lens; at 2160 the bars of a distant fence become stripes of all colours, and leaves run together. It also came before our upscaling, which follows how things move and cannot follow three pictures at once. With `fringe=0` all three get the size of red. In the Hunter's Dream, 15 places, everything on: fine detail 10 to 50 % higher in each. Left on without the setting, as it is the title's own look; our `looks.txt` switches it off. All eight places: 28.8 to 29.6 pictures per second, two of them under the checker without a complaint.
- **Two switches that missed whole places, 30 Dec 2026.** `smear=0` did nothing in Yahar'gul, the Forbidden Woods, the nightmare and the Lecture Building: the title has a second program for the blur there. The cathedral and Cainhurst load both. `fringe=0` did nothing in the cathedral and what lies above it: there the colours are pulled apart in five steps of the same width, not three. Both twins are known now (`SMEAR_TOO`, `FRINGE_TOO`). Red and blue at the sides lay 3 points of 1920 apart in both cathedral stops, now 0. How it was found: the tour's logs count how often a switch acts, and a place where it acts less often than once for each picture has a twin.
- **Movement blur and softened edges, 24 Dec 2026.** The title smears what moves fast, twice in a row, and softens edges before our upscaling sees the picture. The first is a choice now (`smear=0`), the second is left out whenever we upscale. Both programs are only given another number, with which they do nothing. Fine detail over nine places in Central Yharnam: 4.06 before, 4.36 without the early softening, **5.12** without both; in two camera turns 3.2 and 2.3 before, 6.9 and 4.2 now.
- The upscaled picture is sharpened as it is shown; the kept one is not.
- **Small teeth along the hunter's outline, mended 24 Dec 2026.** Where something moves in front of the background, old pictures are known to be wrong and count for next to nothing. But a point of the new picture that has no fresh one close by counted for even less, so about every third point still showed the old picture: a comb. Now the new picture counts in full where the old ones do not, and there it is mixed smoothly between points, as is the direction of the edge. Fine detail at that spot in Yharnam: 3.59 before, 3.57 now. Whole runs, all rays: the walk 7.93 before, 7.55 now, Yharnam 4.91 and 4.72; how much of that was teeth is not measured. All seven places run as fast as before (28.8 to 29.8).
- The light streaks on the back of the cape are no fault: folds that catch the light from the right, as the right side of the hood does. The original look has them too.
- The Vulkan checker started (the tour script now demands proof of that) and had nothing to say, one run of the walk.
- In 21:9 the sides beside the character creator were grey. The title begins its screen in grey and its menu lies over all of it, on a screen of 16:9; in a wide picture we begin black (30 Dec 2026).
- Seen so far: the first room only.

## What may go wrong

- **Movement.** Step 5 needs to know where each point was one picture ago. The title's blur gives the camera's movement exactly, but that of objects only in steps of about 2 points (7 was our reading of numbers that are four times too large). So moving objects keep less history and are a little less sharp.
- **Sizes fixed in the title.** Some programs may count on 1920 x 1080. We find them only by looking.
- **30 pictures per second stay.** The title's movement may be tied to that pace. More is a question of its own.
- **Only one room is known.** Larger places may already need the card's free time.
- **Original faults look like ours.** No picture was compared with the console yet. Every step is compared with our own picture before it.

## The owner decides

- **The game itself at 60** (`pace=60`, 29 Dec 2026). A choice, off unless asked for. The makers' own setting for a picture on every tick of the screen is still in the program; but the main loop told the game's world in two places that a thirtieth had gone by, whatever the pace, and all ran twice as fast. There it now reads how long the last picture stood (`sixty` in `dev.rs`), so when 60 is not reached the game keeps its speed. Measured on 30 Dec 2026 on an RTX 3090 with the launcher's whole remaster look (1440 made into 4K, `rays=3`, `fog=30`): a steady 60 in Central Yharnam, the woods, the Dream and Yahar'gul, 44 in the cathedral. There the shadows of its many candles cost the most: 60 with `rays=1`, 49 with 2, 45 with 3. What the card is spared when it is late (see above) only knew the pace of 30; since it knows 60 too, the cathedral runs at 50, and Yharnam at 60 without it. Later that day, with needless wiping left out (see `notes.md`), the cathedral runs at 56 to 59, 45 to 55 in its worst second.
  - Compared with 30: the walk through the first room, the opening scene with its subtitles, a turn, the drop at the first lamp and the fight below it. Nothing broken was seen. Fights never go the same way twice, and the step off an edge comes at a slightly different moment.
- **DLSS.** Not in this version. Nvidia's upscaler is a closed library, and whether a version that can open it may be given away under the GPL is not settled.
- **Sound first or looks first.** Sound was next on the list and does not depend on any of this.

## Sources

Khronos' Vulkan and SPIR-V documents; published papers on filtering, upscaling over time and smoothing of traced light; our own runs. No code of other PS4 projects.
