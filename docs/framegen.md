# Pictures in between (frame generation)

The title draws 30 pictures a second and its world runs by that count, so it cannot simply run faster. With `frames=60` we show 60: before each picture of the title comes one of ours, halfway between it and the one before. No library and no closed program is used, and any card that runs the rest can do it.

**An experiment, off by default.** The beat, the speed and the menus are good. In fast turns of the camera our pictures are not: see how it runs.

## In short

| | |
|---|---|
| Setting | `frames=60` in `looks.txt` (30 is the original). Needs `upscale`, because that works out how things move; `upscale` may be the same number as `height` |
| Looks like | Smoother movement of the scene. Bars, menus and letters stay exactly as the title draws them |
| Costs | Each of the title's pictures is shown a sixtieth of a second (17 ms) later, because ours needs both neighbours. The world and the controls still run at 30 |
| Card | One more pass per picture and about 360 MB at 4K |

## The menus have a layer of their own

A picture made from two others bends what stands still over a moving scene. So bars and letters must not be in the scene at all:

1. Our upscaling finishes the scene. It goes into a picture of ours.
2. From then on, what the title draws onto the scene lands on a transparent layer. Its three colours hold what is added; the fourth part holds how much of the scene still shows. For the title's ways of mixing (over, added, opaque) that gives the same as drawing on the scene. The first menu draw of each picture is of another kind: it multiplies what is there with its own colour. Such a draw runs twice, once on the layer and once on a second picture, the tint, that the scene is multiplied with. A test does the sums for all of them.
3. When somebody wants the finished picture, scene and layer are put together.

If a draw needs the scene itself (a blur behind a menu, another way of mixing), all is put together at once and drawn the old way; that picture gets none in between. The report counts how often, and the log names the way of mixing.

## How ours is made

- The upscaling also writes down where each point was one picture ago, and how far away it is.
- For what stands still in the world that follows from the two cameras (`upscale::between`). The title keeps a matrix for its own blur too, but a rounded one; it serves as a check, and where the cameras are not known.
- For what moves by itself (the hunter, a weapon) the title writes down its own numbers. They are four times too large, and in a wide picture sideways ones count in parts of a 16:9 one; both are taken out (`upscale.rs`, found 26 December). Until then a weapon that was swung stood in the picture twice. The numbers are still coarse for slow cloth. So three motions are compared for each point: the title's, the camera's and none. For each, 13 points of the new picture are held against the old one; the camera's stays unless another fits clearly better.
- Single points of the hunter choose wrongly between the camera's motion and none: flecks. For the picture in between each point is held against eighteen on three rings around it, as far as they are on the same thing, and goes with most of them (`steady`); who is sure of its motion has more of a voice. The upscaling keeps its own choice.
- At an edge the motion is that of the nearest thing around the point, and never a mixture: nothing moves the way a mixture says.
- For each point of our picture we look for the thing that passes there halfway: motions from 21 places around are tried, the farthest 140 points away (a weapon goes 300 and more from one picture to the next), and from half the ground's own way to both sides (in a fast turn that is how far off a near thing is); of those that lead there the nearest thing wins.
- Its colour is mixed from both pictures. Where something stood in front of it in the old one, only the new one counts. Where the new one has nothing that leads there, the old one goes on as it went. Where both differ much, only the new one is used, so that there are no double lines.
- What leaves the picture lies beyond the edge of the new one already: there only the old one counts.
- The top of a fast swing goes farther than the title can write down, and nothing fits then. Around such a place the new picture is shown as it is: one weapon in one piece, half a step early, instead of shreds.
- A small map of the motion, one field for 32 x 32 points, says where things that move apart may meet (`fields`, `around`). Only there is all this looked for; elsewhere the first try is right.
- The layer goes over it, and the title's own last pass (brightness curves) runs once more for ours.
- After a jump of the camera (three of five places move by more than a quarter of the picture), and while there is no scene, there is none in between. When the camera goes through a board or a shelf, which then fills the view for a picture a hand from the eye, or 8 of 20 places move by more than a quarter of the picture, ours repeats the last one.

## Even steps

The clock of the screen ticks 60 times a second. Ours is shown at the tick of the title's change of pictures, the title's at the next one. The title's comes at the next one also when there is none of ours, so the beat never shifts, and none of the title's is left out. When the title is late and two of its pictures come close together, ours gives way.

The window has its own queue on the card and gets all it needs beforehand, so it does not wait while a picture is being drawn. With `frames=60` pictures stand in line for the screen; otherwise the newest wins. `python tools/even.py logs/tour/DATE` says how far apart they were given to Windows. When the screen really lit up nobody tells us.

## How it looks and runs (24 December 2026)

RTX 3090, `height=1440 upscale=2160 filter=16 stretch=1 rays=3 frames=60`, in a window, no pictures saved meanwhile:

| Stop | The title's per second | Shown per second | Steps of 13 to 21 ms |
|---|---|---|---|
| Opening scene (before the last changes) | 29.6 | 58.0 | 97.5 % |
| Walk | 30.0 | 58.5 | 97.4 % |
| Camera turns | 30.0 | 59.2 | 98.6 % |
| Menu | 30.0 | 51.4 | 88.3 % |

- Without `frames=60` walk and turns give 30.0 as well: ours cost the title nothing that can be measured there.
- The Vulkan checker had nothing to say, one run of the walk. The original look is unchanged.
- Bars and menus: sharp, the same as in the title's own picture.
- Walking: the room is clean; the hunter's edges can be flecked when one of ours is held still and enlarged.
- Fast turns: much better since the movement comes from the cameras, the hunter and the room are whole. A bottle close to the camera that was torn in two is whole since 25 December. Flecks on the cape are fewer since the points agree with each other: in one captured picture the part of the cape for which nothing was found went from 12.4 to 6.3 %. Still wrong: ragged edges around the hunter, some flecks and streaks low on the cape. This is why it is not in the settings meant for playing.
- In the menu some pictures get none in between, because a draw there needs the scene itself.

## Red and blue

The title's finished picture can lie in memory with red first or with blue first, and changes between them. The layer of the menus took the order of whatever it met, so the life bar was blue at 60 (until 27 December). Now the layer remembers in which order its first draw came, and is read that way round.

## Known limits

- A few menu draws take away from the scene instead of adding. Pictures with one get none in between.
- Things without their own motion (fire, smoke, reflections, moving shadows) go with the ground behind them, or stay at 30.
- Marks on things in the world, such as the one on an enemy, belong to the layer: they move 30 times a second.
- 60 is the only step. 120 would need more pictures between the same two, and a faster screen to look at it.
