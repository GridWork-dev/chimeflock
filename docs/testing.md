# Testing

No check opens a window, moves your pointer, plays a sound or touches your saved game. Pictures are rendered to memory, sound to a buffer, and saves go to a temporary folder.

## What runs where

| Command | Needs | Covers |
| --- | --- | --- |
| `cargo test -p cf-gameplay --locked` | Linux or Mac | The rules: flight, contacts, the Ox. The first night is flown with scripted input, the second outing by its rules and some of its routes |
| `bun run test` | Linux or Mac | The scripts: packaging, licence texts, sound files, recording, checks |
| `bun run lint`, `bun run typecheck` | Linux or Mac | The scripts' style and types |
| `bun run validate` | Linux or Mac, after `cargo fetch --locked` | Package borders, links in these pages, tuning files, the list of packages and a licence text for each linked one. Needs a Git clone |
| `bun run check` | Mac | All of the above, plus the game in both builds and their shared frame |
| `bun run test:flight` | Mac | Both chapters played offscreen from start to finish by the scripted pilot, 177 stills, all 71 sounds |
| `bun run verify` | Mac | `test:flight`, then `check`, and reads their reports to make sure nothing was skipped |

Run `bun run doctor` first. It lists missing tools and installs nothing.

`bun run check` and `bun run verify` work offline, so run `cargo fetch --locked` and `bun install --frozen-lockfile --ignore-scripts` once before.

The checks that run on every change on GitHub are in [checks.yml](../.github/workflows/checks.yml).

## Tests that depend on the machine

- One test pins the exact pixels of the glow. It compares them only on the two chips known to give the same result (Apple M4 Pro and M5 Pro). Elsewhere it checks brightness ranges.
- Five tests in [equivalence.rs](../game/app/src/flight/equivalence.rs) compare with fixed values: a small model, the interface, the sound mix, a saved record, and the finished scenery of the city and every district. Only the interface depends on the fonts installed with macOS. The model, the sound and the scenery depend on its maths library. On an Intel Mac or a later macOS these four may differ without anything being broken. The saved record should not.
- The Regular and Dev builds are compared on your own machine, so that check works on any Mac.

## Reading a failure

`bun run test:flight` prints one `PASS` line per part, such as *First night*, *Second outing* or *Wet mirror*. If one is missing, `verify` names the part. The stills are in `target/flight`.

Checks prove what an input leads to. They cannot tell whether a turn feels good, whether a cue is easy to notice or whether the speakers are balanced. That needs a person.

## Frame times

The Dev program can fly the first night at a fixed pace and write down how long each part of a frame took.

```sh
cargo build --release --offline --locked --bin chimeflock
target/release/chimeflock --frame-profile --size 3024x1986 --rate 120
bun run frame-profile target/frame-profile/3024x1986-120hz.csv
```

Useful options: `--rate 60|120`, `--size WxH`, `--mirror on|off`, `--cap default|none|PIXELS` and `--alternate mirror`, which switches one setting on every other frame for a fair comparison.

The numbers end when the graphics card is done. They do not include showing the frame on a display.

As a rough guide, on one Apple M5 Pro at 1920 × 1080 the first night took a median of about 6 to 7 milliseconds per frame, and 95 of 100 frames were done within about 10. Other programs were running at the time.
