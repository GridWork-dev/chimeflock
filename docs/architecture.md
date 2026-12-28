# Architecture

Three Rust packages in one workspace, and a few scripts.

```text
content/tuning        numbers in text files, checked and built in
        │
game/gameplay         the rules: 120 steps a second, no devices
        │
game/app              the Mac game: input, camera, scenery, print, sound, saves
        │
engine/runtime        reusable modules that never name the game
```

- The rules cannot import the app, the engine, or anything that opens a window, a graphics device or a sound device.
- The engine cannot import the game.
- `bun run validate` checks both by following the package links and by reading the engine's source.

## From a key press to a picture

1. **Input.** The [window](../game/app/src/flight/window.rs) receives keys, mouse and controller. A [timeline](../engine/runtime/src/input.rs) gives each press to one exact step, so a quick tap during a slow frame is not lost.
2. **Rules.** The [session](../game/app/src/flight/session.rs) advances [Flight](../game/gameplay/src/flight.rs) in steps of 1/120 second. Distances are metres and Y is up. The rules move the mask and the three groups, test contacts between the previous and the current pose, and report what happened as one-time events.
3. **Pose.** The app blends the last two steps for a smooth picture. [Guidance](guidance.md) decides once what the player should be told, and every hint reads that one answer.
4. **Scene.** [scene.rs](../game/app/src/flight/scene.rs) turns the pose into triangles. Nothing drawn here can change a contact.
5. **Picture.** [gpu.rs](../game/app/src/flight/gpu.rs) runs the passes described in [Art in code](art-in-code.md).
6. **Sound.** The same events go to the [mixer](../game/app/src/flight/sound.rs).

Graphics settings cannot change the outcome of a run, and drawing a frame twice cannot ring a bell twice.

## The same input, the same run

The rules use no clock and no outside randomness. The same inputs give the same run on the same machine. Much is built on that:

- the replays in the scene viewer are recorded inputs, not films, so you can orbit them,
- [recordings](recording.md) run the game twice, once for the picture and once for the sound,
- tests fly whole chapters and check the result.

## Dev and Regular

The `dev-viewer` feature is on by default. It adds the scene viewer, print comparison, tuning, sound check and all capture commands. Without it you get the plain game. Both use the same rules, renderer and saves. A test searches the Regular program for leftovers of the Dev tools, and another requires one shared frame to be identical in both, byte for byte.

## Places

Six districts are listed once in [districts.rs](../game/gameplay/src/districts.rs). That list connects each layout file to its collision, scenery, music and save number. A new place needs a line there, a layout file, a function that builds its scenery, and its own rules.

## Saves

Files live in `~/Library/Application Support/Chimeflock/`.

| File | Holds | Format |
| --- | --- | --- |
| `adventure.cf` | Story, discoveries, flock, outfit, controls | `CFAV`, version 3, 50 bytes |
| `lantern-runs.cf` | Best times, festival stamps, flight steering | `CFRL`, version 1, 18 bytes |
| `sound-levels.cf` | Three sound levels | `CFSL`, version 1, 12 bytes |
| `last-dance.cf` | Whether the last dance is done | `CFLD`, version 1, 10 bytes |

Each ends with a checksum. From the second save on there is also a `.previous` copy, for example `last-dance.previous`. The [save module](../engine/runtime/src/save.rs) writes a new file beside the old one, waits until it is safely on disk, then swaps the names, all under a lock.

| What the game finds | What it does |
| --- | --- |
| Neither file | Starts fresh and saves as usual |
| Main file missing or damaged, previous one intact | Uses the previous one and saves as usual |
| One file far too large, the other intact | Uses the intact one but saves nothing until you move the large one away |
| Files, but no intact one | Starts fresh, says so, and saves nothing there until you move them away |
| Main file from a newer version | The same. It does not use the previous one instead |
| Main file intact, previous one from a newer version | Uses the main file but saves nothing |
| A file it may not read, or a link or folder in its place | Starts fresh, says so, and saves nothing there, even if the other file is intact |

Nothing that is refused gets overwritten. For the last dance, starting fresh only means that the square gathers once more. Adventure files of version 1 and 2 still open.

Only safe points are saved: the start of a district or a finished lesson, never the middle of a jump.

## Frame by frame

The window redraws while something moves. A quiet menu waits for input. If a frame is late, the game catches up by at most a tenth of a second per update and drops anything beyond half a second. When the window loses focus, the game pauses and lets go of all keys.
