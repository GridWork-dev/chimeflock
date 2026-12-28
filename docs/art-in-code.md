# Art in code

The picture files in this repository are the app icon and, for the README, three screenshots and a clip. The game loads none of them while it runs. Everything you see in it is built from triangles by Rust functions, lit by a shader, and then printed as text.

## 1. Shapes

All models use one small [mesh builder](../engine/runtime/src/mesh.rs). It can add a triangle, a quad, a block, a beam, a tube with two different ends, a band and an oval. Each face gets its own normal, so everything stays flat-shaded, like folded paper.

Bigger things are functions that call smaller ones.

- **The city** ([city.rs](../game/app/src/flight/city.rs)) starts with helpers such as `lathe` for turned shapes, `rope` for a hanging line and `glyph` for a brush-written sign. On top of those come `lantern`, `window`, `awning` and `shop`, and then whole streets. A seeded random generator picks lattices, goods and signs, so the town looks varied and is still the same on every run.
- **The Bell Ox** ([guardian.rs](../game/app/src/flight/guardian.rs)) is lofted: a row of ellipses along the spine, joined into a skin. Cloth, paint and tufts of fur sit on the same surface because they ask the same function where it is.
- **The Saint** ([dancer.rs](../game/app/src/flight/dancer.rs)) is rebuilt every frame from a pose: feet, bank, stride, how open the robe is and which groups are home. The [cloak](../game/app/src/flight/dancer/mantle.rs) has one row per group, so a missing group is a real gap.

Still scenery is built once at the start. Moving things are rebuilt each frame into a buffer that is kept and reused.

Because models are code, tests can check them. One test measures that a planted foot stays on the stone. Another edits the collision boxes of a district and checks that the drawn railing follows.

## 2. Materials

A face has a colour, a glow and one of a few materials: timber, silk, bronze, feather, porcelain, chime, paving, water. The table is in [ink.rs](../game/app/src/flight/ink.rs). The material decides two separate things: how the surface answers light, and which letters print it.

## 3. A frame

The passes run in this order. Names match [gpu/timing.rs](../game/app/src/flight/gpu/timing.rs).

1. **Shadow.** The moon's shadow map, 2048 pixels square.
2. **Mirror.** The scene again, upside down and at half size, for wet stone and water.
3. **Lit.** The world with lanterns, moon, mist and wet reflections. The material number goes into the alpha channel.
4. **Effects.** Rain and loose letters, tested against the depth of the lit scene.
5. **Glow.** Three small passes that find bright spots and blur them.
6. **Print.** The picture becomes type. The interface is drawn on top.

## 4. The print

This is the part that gives the game its look. The [shader](../engine/runtime/src/print/compose.wgsl) lays a grid of small cells over the picture, about 82 rows high, and chooses one character for each.

- **Which alphabet?** The material under the cell decides. Bronze gets round letters, feathers get slashes and Vs, wet stone gets dashes.
- **Which letter?** Four brightness steps with four characters each. A fixed pattern picks among the four, so a still wall does not flicker. When light moves, one letter fades into the next instead of jumping.
- **Edges.** Where brightness changes sharply, the cell prints a stroke along the edge: a bar, a dash or a slash. This keeps outlines clear.
- **Colour.** The cell takes its ink only from pixels of the same material, so the mask never picks up red from the sash behind it.

| Material | Dark to bright | Edge strokes |
| --- | --- | --- |
| Timber | `.:'i` `+:l-` `H%VE` `MW#@` | `\|-\/` |
| Bronze | `.,:o` `uo()` `cO08` `O@8Q` | `l=)(` |
| Feather | `'i./` `//\v` `vVvY` `VYWX` | `!^\/` |
| Porcelain | `:. '` `(.o)` `cC0O` `oOc%` | `!-\/` |
| Wet stone and rain | ` .,-` `-~_:` `=~~_` `E=##` | `:_\/` |

Each alphabet can also lean, bend its rows and change size. That is why silk looks woven and bronze looks curved.

The letters themselves come from a monospaced font on your Mac. The game draws them into a small texture when it starts.

## 5. Light with a job

- Each district has its own colours, set in its [layout file](../content/tuning/layout/square.toml): amber for the street, rose for the garden, blue for the canal, plum and turquoise for the Opera.
- Takeoff, call and impact look the same everywhere. A gold fan is a hit. Jade means now, or stopped.
- Red in the open lane is kept for the Saint, and a clean ivory oval for the mask.
- The busiest signs sit above head height, so the ground stays easy to read.

## Look closer

In the Dev build press I to freeze a moment and orbit it. B, V, L and P switch glow, reflections, rim light and rain. C compares six print styles on the same frame. U opens live controls for light, mist and type.

To change something, edit the function and run `bun run play`. If you add a function that draws in the world, a test asks you to [register it](guidance.md#the-register).
