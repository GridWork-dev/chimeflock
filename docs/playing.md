# Player guide

This page gives away both chapters. The game teaches all of it as you go, so you can also just press **New game**.

## The basics

- **Take off.** Tap Shift to leave at once, or hold it for about 0.4 seconds and release for a faster start. You stay in the air until you call or land.
- **Fly.** You move forward by yourself. Look up to climb, down to dive, level to hold your height. Steer with W A S D. Hold Option to hover.
- **Call.** Right click once. All three groups come home, each on its own path. Anything between you and them gets touched on the way.
- **Land.** Keep W held through the landing and the first foot is already running. Press E to land before the last group is home.
- **Read the middle of the screen.** The ivory diamond shows where you aim. Its wings tilt with the climb or dive you ask for. A gold X means the flock hit something. A jade cross means the Ox stopped.

If you prefer a camera that does not steer, choose **Settings → Controls → Flight steering → Free look**. Space then climbs and C dives.

Three pieces protect the mask. When the last one breaks, press R to try again close by, or go home. You keep what you learned.

## The First Night

1. **The Aviary.** One starling is still on the windowsill. Fly past it and call. The clasp on your collar shuts. Leave through the gold arch.
2. **Lantern Street.** A parade float swings across the road. Slip through the tear in its paper side. Afterwards, go low and left to call the flock through a child's folded ox, or climb right and fly through the jade chimes.
3. **Festival Square.** The six-legged Bell Ox lowers one shoulder and a bell swings clear. Fly past the lit bell and call the flock back through it. Learn the charge, then the sweep, then both in one pass. [How the Ox works](bell-ox.md).
4. **Porcelain Gardens.** Follow the ticking to a beetle on the rim of the basin. Stay beside it through three wide bends, without cutting across, and it climbs onto your sleeve.
5. **Silk Canal.** Go under the bridge or over it, then home through the far arch. A wind carp dives near the entrance. Send one group (Q) as it dips, and it turns to follow you. Lead it through two pairs of lanterns.
6. **The Aviary again.** Trade one group of starlings for beetles at the low jade perch. Fly past the post with two paper ribbons and call. Starlings cut inside, beetles swing wide. Brush a ribbon and bring all three groups home to finish the night.

## The Second Outing

The green side arch in the Aviary now leads to a ferryman with a ticket stamped with your seal. Cross the canal, find the matching ticket on an empty seat and take the boat to the **Drowned Opera**. Two sisters wait in the front row. Fly past the high loop on the right and call through it, then the low loop on the left. If you miss the second, the first still holds. Then board the boat at the back.

Side trips, in any order:

- **River bend.** After the carp trusts you, call the scout back, take off again by the last lamps, hold Q, steer to one side and release. The scout now flies a curve. You keep the move.
- **The child's paper fish**, low past the steps on the canal.
- **Above the market.** From the crown of the bridge, fly east under the eave, bank left and land on the balcony.
- **The awning weaver.** Draw the fold away with a scout, fly under the hem and call through the knot.
- **The flooded aisles** of the Opera: glass minnows, a lost score and a secret that needs River bend.

## The Opera encore

Ride the ferry home once, then come back.

- **The rain gallery.** Stand on the gold fan and press J to race the oarsman. Fly through three fans, then land on the west balcony before the boat finishes. You have six seconds.
- **A stitch in the air.** Hover in the ring above the glass, send a scout straight at the pearl, cross to the far side and call when the ring turns jade. **Silk spiders** join your flock. They hold a corner for 0.4 seconds when you bank hard.
- **The second song.** The sisters trade places. Catch the west rope first.

## One last dance

When the sisters are home, the marker leads back to Festival Square, where everyone you helped is waiting. Strike in the lit ring, take two steps, take off and call the flock home. Do it twice. Nothing can hurt you here and nothing is timed.

## The journal

Press Enter during the story. The world waits.

| Page | What it does |
| --- | --- |
| 1 · Map | Where you are, where the story goes, how the districts connect |
| 2 · Quests | Follow a side trip, or go back to the main story |
| 3 · Wardrobe | Masks, mantles, sashes and dyes you earned. They change your look, never your strength |
| 4 · Colony | Choose a species for each group, at the Aviary |
| 5 · Techniques | The moves you know, and a wide or tight River bend |

Enter confirms a page. Closing the journal drops changes you did not confirm.

## Five festival stamps

All optional. Your record keeps them even when you start a new game.

| Stamp | How |
| --- | --- |
| Paper swallow | Fly through the kite above the Aviary yard, after the fitting |
| Lost ox | Call the flock through the folded toy in Lantern Street |
| Three steps | After the bow, walk beside the Ox and match three of its steps |
| Lotus lights | Skim past the paper lotus beyond the canal bridge and call through it |
| High sweep | Go back to the gold circle in the square and win the faster dance |

## Practice

- **Free flight.** Six chimes around the square, in any order.
- **Bell practice.** One shoulder of the Ox, again and again.
- **Compare flight.** The same pass with three controls. Press 1 for *Carry* (hold to fly, release to call), 2 for *Launch* (the one the story uses), 3 for *Wingbeat* (tap again for a push).
- **Lantern runs.** Seven rings over the rooftops of Lantern Street, or eight low over Silk Canal. Call at the last ring and cross the seal running, with all three groups home.
- **Bell Ox encore.** The Ox fakes a turn, then commits. Call through the high bell, or strike the planted hoof and take off under the shoulder.

The Dev build adds two unfinished tests, *The robe* and *Velvet bats*.

## Extras in the Dev build

- **Scene viewer** (I). About 50 scenes and recorded replays. Drag to orbit, scroll to zoom, Space to pause, comma and period to step one tick, T for speed, / to search, G to reset the camera.
- **Sound check** (O). All 71 sounds one by one, left or right, with or without rain.
- **Compare** (C in the viewer). Six ways to print the same frame.
- **Tune** (I, then U). Change light, mist and print live. J flips between two versions. Only Save writes a file.

H hides the interface, M mutes, F toggles full screen.

## Where your progress lives

`~/Library/Application Support/Chimeflock/` holds the adventure, the timed runs with their stamps, the sound levels, and whether you have danced the last dance (`last-dance.cf`). From the second save on, each has a backup beside it with the ending `.previous`.

- If the main file is missing or damaged, the game uses its backup, as long as that one is intact. The exceptions, such as a file it may not read, are in the [table for developers](architecture.md).
- If both are missing, it starts fresh and saves as usual.
- If files are there but none can be used, it starts fresh, says so, and saves nothing there until you move them away.
- A file from a newer version of the game is never overwritten, and its backup is not used in its place.

To start over completely, quit the game and move that folder away. Dev and Regular share these files, so run one at a time. The Dev build keeps its print settings in `Chimeflock Dev`.
