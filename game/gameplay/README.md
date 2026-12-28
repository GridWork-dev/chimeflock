# The rules

Everything that decides what happens, with no window, clock, picture or sound. It builds and tests on Linux and macOS:

```sh
cargo test -p cf-gameplay --locked
```

| File in [src/flight](src/flight.rs) | Job |
| --- | --- |
| [flight.rs](src/flight.rs) | Steering, climbing, collision and landing at 120 steps a second |
| [course.rs](src/flight/course.rs), [layout.rs](src/flight/layout.rs) | Solid boxes, read from the [layout files](../../docs/tuning.md) |
| [colony.rs](src/flight/colony.rs) | The three groups and [how each species returns](../../docs/movement-and-flock.md) |
| [ceremony.rs](src/flight/ceremony.rs) | [The Bell Ox](../../docs/bell-ox.md) |
| [drill.rs](src/flight/drill.rs), [lantern.rs](src/flight/lantern.rs) | Bell practice and the timed runs |
| [journey.rs](src/flight/journey.rs) and its folder | The two chapters, six places, trust, checkpoints |
| [rival.rs](src/flight/rival.rs) | *The robe*, an unfinished test that only the Dev build shows |

A bell is hit when the path of a group between two steps crosses the moving rim. Birds drawn around a group never count.

Text for the player lives in the app, not here. [A test](tests/player_text.rs) looks for sentences that slipped in.
