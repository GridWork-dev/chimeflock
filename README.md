# Chimeflock

A macOS action game about a flock of birds wearing one mask. You fly apart to slip past things, then call the flock home through them.

**Status:** Paused · [Build it from source](#install-and-play) · [Six-second clip](media/bell-ox.mp4) (silent, 4 MB): watch the birds return through the bell

Two linked chapters play from start to finish. The larger story was never built, and no more work is planned for now. This is source code only. There is no finished app to download.

![The Saint, a masked figure in a cloak of blue feathers with two long red ribbons, stands in a street of lanterns at night. Ahead, a festival float leaves a gap. The goal at the top left reads: Slip through the float.](media/lantern-street.jpg)

*Lantern Street, early in the first night.*

Every building, creature, note and footstep is made by Rust code while the game runs, and the picture is drawn with small printed letters. The only artwork inside the app is its icon. The game reads its three typefaces from macOS when it starts.

## Who it is for

- **Players** with a Mac who like movement games and do not mind building one from source.
- **Developers** curious how a small game can make all of its [art](docs/art-in-code.md) and [sound](docs/sound-in-code.md) in code, or how to test a game without ever opening its window.

## What is playable

- **The First Night.** Learn to fly at the Aviary, follow a lantern procession, answer the Bell Ox in Festival Square, earn a beetle's trust in the Porcelain Gardens and come home by canal.
- **The Second Outing.** A ferryman holds a ticket with your seal. Follow it to the Drowned Opera, or leave it for side trips: a wind carp, a paper fish, a rooftop route, an awning weaver.
- **Opera encore and one last dance.** A race against a lantern boat, a duet played in reverse, silk spiders for your flock, and an ending.
- **Practice.** Free flight, bell practice, two timed lantern runs, a harder rematch, and a comparison of three ways to fly.

The game saves by itself and works offline. The [player guide](docs/playing.md) covers every place and move. It gives the story away.

| The Bell Ox | The title screen |
| --- | --- |
| ![The Saint flies past a six-legged ox made of dark blue paper feathers. A bronze bell swings loose from its horn, and small birds scatter around them.](media/bell-ox.jpg) | ![The title screen. The Saint, in a white mask with red marks, holds a bird on one hand.](media/title.jpg) |

## Install and play

You need a Mac with Metal. This version was tested on Apple silicon (M4 Pro, macOS 27.3). Intel Macs are untested.

1. Install Apple's command line tools: `xcode-select --install`
2. Install [Rust](https://rustup.rs), then the version this project uses:

   ```sh
   rustup toolchain install 1.97.1 --profile minimal --component clippy --component rustfmt
   ```

3. In this folder, download the Rust packages once and start the game:

   ```sh
   cargo fetch --locked
   cargo run --release --locked -- --flight
   ```

4. Choose **New game**, then follow the prompts.

On a Mac mini with an M4 Pro, the download took 4 seconds and the first build 35. An older Mac needs longer. After that everything works offline.

To build a Mac app with an icon for yourself, also install [Bun](https://bun.sh) 1.3.14 and run:

```sh
curl -fsSL https://bun.sh/install | bash -s "bun-v1.3.14"
bun install --frozen-lockfile --ignore-scripts
bun run doctor        # checks the tools above and says what is missing
bun run play          # builds the app and opens it
```

Again, choose **New game**, then follow the prompts. The app is `target/flight/Chimeflock.app`. This **Dev** build also has a scene viewer, a sound browser and a light and print editor. `bun run flight:regular` makes the plain game in `target/regular`. Both are ad hoc signed and not notarized by Apple, so macOS may block them on another Mac. The licences of everything inside are in the app, under `Contents/Resources`.

## Controls

| Action | Keyboard and mouse | Controller |
| --- | --- | --- |
| Run and steer | W A S D | Left stick |
| Look, and climb or dive in flight | Mouse | Right stick |
| Take off | Tap Shift, or hold and release for more speed | RT |
| Call the flock home | Right click or K | LB |
| Land early | E | B |
| Jump | Space | A |
| Walk, or hover in flight | Hold Option | Hold the left stick button |
| Strike, board, accept | Left click or J | X |
| Send one group ahead | Q in flight | RB |
| Face the next goal | Tab | Click the right stick |
| Journal | Enter | D-pad up |
| Pause | Esc | Start |
| Retry | R | Select |

Keys and buttons can be changed under **Settings → Controls**. **Guidance** sets how many hints you see: Full, Light or Off.

## What works and what does not

Works: both chapters with saves and backups, a keyboard and mouse or a controller, sound levels, reduced motion (**Steady camera**), a second species for your flock after the first night and a third after the encore.

Does not, or was never checked:

- macOS only. On Linux the game rules build and their tests run, but there is no window, picture or sound. Windows was never tried.
- The game reads its three typefaces from macOS and includes none, so a version for another system needs its own. See [ASSETS.md](ASSETS.md).
- Source only, there is no app to download. English only.
- No hands-on playthrough from start to finish is recorded for this build. On a Mac, scripts played both chapters.
- It has not been tested with new players, and how long the first night takes was never measured.
- Controller feel, speaker balance and older Macs have not been tested by hand.
- The story stops after the last dance. Two items in Dev's Practice menu, *The robe* and *Velvet bats*, are tests for a chapter that does not exist.

## How it is built

| Part | What it does |
| --- | --- |
| [game/gameplay](game/gameplay/README.md) | The rules: movement, collisions, the flock, the Ox. 120 fixed steps a second, no window, clock or sound |
| [game/app](game/app/README.md) | The Mac game: input, camera, scenery, interface, sound recipes and scripted play-throughs |
| [engine/runtime](engine/runtime/README.md) | Reusable parts that never mention the game: the letter print, glow, mesh builder, synthesizer, save files |
| [content/tuning](docs/tuning.md) | Numbers for the camera, the feel of flight and the layout of each place, in commented text files |
| [tools](docs/testing.md) | Packaging, checks and [recording](docs/recording.md), in TypeScript for Bun |

It uses [wgpu](https://wgpu.rs) for graphics, [winit](https://github.com/rust-windowing/winit) for the window, [gilrs](https://gitlab.com/gilrs-project/gilrs) for controllers and [cpal](https://github.com/RustAudio/cpal) for the sound device. There is no game engine underneath.

Start with [the documentation map](docs/README.md) or the [architecture](docs/architecture.md).

## Checks

On Linux or a Mac, with Git, Rust and Bun. Use a Git clone: some checks ask Git for the list of files, so they fail in an unpacked download. Fetch the packages once first:

```sh
cargo fetch --locked
bun install --frozen-lockfile --ignore-scripts
cargo test -p cf-gameplay --locked
bun run lint && bun run typecheck && bun run validate && bun run test
```

On a Mac, `bun run check` adds the game itself, and `bun run verify` plays both chapters offscreen with scripted input. Neither opens a window or makes a sound. `verify` includes `check`. [More about testing](docs/testing.md).

## How it was made

I'm Liam. I directed this game: I chose how the flight works, how the picture looks and which parts got built. AI agents wrote the code and proposed much of the design. I played earlier builds on a Mac. Several parts of the last version have been checked only by automated tests, which play the game through and compare the pictures and sound it makes.

Built in December 2026. This public repository starts from a clean snapshot.

## Licence

[MIT](LICENSE), for the code and for the art and sound it makes. The Rust packages it uses keep their own licences, listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
