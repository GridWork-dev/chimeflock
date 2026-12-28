# Tuning

The numbers that shape how the game feels are in text files with a unit beside each one.

| File | Holds |
| --- | --- |
| [camera.toml](../content/tuning/camera.toml) | The chase camera: lens, distance, tilt, how it avoids walls |
| [flight.toml](../content/tuning/flight.toml) | Running, flying, landing, the flock's return, the Ox's timing |
| [layout/](../content/tuning/layout/world.toml) | One file per place: collision boxes, rings, gates, lantern light |

A build turns these files into constants. A file that cannot be read, or a layout with a wall across a starting point, stops the build with the file and line.

## Changing numbers while you play

A debug build watches the files. So does a release build made with one extra feature:

```sh
cargo run --release --locked --features live-tuning -- --flight
```

- **Camera** changes show on the next frame.
- **Feel** changes start with the next run. Press R. A run never changes halfway, so replays stay exact.
- **Layout** changes also wait for the next run, and only some are accepted.

`CHIMEFLOCK_TUNING=/some/folder` reads the files from another folder.

If a value is wrong, the game says which key and keeps the old values.

## Which layout numbers reload

The rule: **a number may change live only if the picture can follow it.** Collision and scenery must never disagree. When a box moves, the game rebuilds the scenery and fits each drawn piece to its box.

| Place | Reloads |
| --- | --- |
| Festival Square | Bridge deck, piers, towers, steps |
| Aviary | Balcony rails, rail posts except their count |
| Lantern Street | Height of the arch beam, and how high it is raised |
| Porcelain Gardens | Gate piers |
| Silk Canal | Bridge rail height and thickness, gap between the rail ends |
| Drowned Opera | Balcony, stage tower, side frames of the stage, columns |

Everything else needs a new build, because something is drawn on it that would stay behind: a curtain tied to a gate, a singer on a seat, people standing on a terrace. The exact keys are in [tuning.rs](../game/app/src/flight/tuning.rs). Lighting reloads for every place.

A [test](../game/app/src/flight/tuning/guard.rs) tries every accepted number, up and down, and checks that each piece follows its box, keeps its shape and leaves nothing hanging in the air.

One known gap: the warm pools of light under the square's lanterns stay where they were built if you move a pier.

## Checking without the game

`bun run validate` checks the same files on Linux or a Mac: every key known, every value in range, every number with a unit. It also runs the game's own layout check.
