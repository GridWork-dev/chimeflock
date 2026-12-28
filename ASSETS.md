# Assets

Where everything you see and hear comes from.

| What | Where | Origin | Licence |
| --- | --- | --- | --- |
| App icon | [mark.svg](game/app/mac/mark.svg) | Written as SVG code for this project | MIT |
| Models, places, creatures, clothes | Rust functions in [game/app/src/flight](game/app/src/flight/mod.rs) | Written for this project, [made in code](docs/art-in-code.md) | MIT |
| Brush-written shop signs | Stroke lists in [city.rs](game/app/src/flight/city.rs) | Written for this project. Twelve common characters such as lamp, moon, tea and market, drawn as lines, not taken from a font | MIT |
| Shaders | [world.wgsl](game/app/src/flight/world.wgsl) and the `.wgsl` files in [engine/runtime](engine/README.md) | Written for this project. The tone curve is adapted from a published one (CC0). That and a few known ideas are [credited](THIRD_PARTY_NOTICES.md#published-ideas) | MIT |
| Sounds and music | [sound.rs](game/app/src/flight/sound.rs) and its folder | Written for this project, [calculated in code](docs/sound-in-code.md). No recordings or samples. The noise generator is [credited](THIRD_PARTY_NOTICES.md#published-ideas) | MIT |
| Place layouts and tuning numbers | [content/tuning](docs/tuning.md) | Written for this project | MIT |
| Pictures and clip for the README | [lantern-street.jpg](media/lantern-street.jpg), [bell-ox.jpg](media/bell-ox.jpg), [title.jpg](media/title.jpg), [bell-ox.mp4](media/bell-ox.mp4) | Rendered by the game on a Mac, as described in [Recording](docs/recording.md). Only compressed, nothing retouched. The letters in them are pixels, drawn with the macOS fonts below | MIT for our work, see Fonts |

The game itself loads none of the files in `media`. There are no photos, textures, 3D model files, sound files or font files in this repository, and nothing was made with an image or sound generator.

## Fonts

No font file is included, in this repository or in the app you build. The game reads three typefaces that come with macOS and draws them into a texture when it starts. The screenshots and the clip show the result as pixels. No font is embedded in them.

| Used for | Font | If it is missing |
| --- | --- | --- |
| The letters of the print | Menlo | Monaco, then Courier |
| Labels and buttons | Avenir Next Medium | Helvetica |
| Titles | Georgia | Helvetica |

They are supplied with macOS and stay under their own terms. The [macOS licence](https://www.apple.com/legal/sla/docs/macOS27.pdf) (section 2E) lets you use them to display and print content while running macOS. The MIT licence covers this project's work, not the fonts. Do not copy them into this repository or into a build for another system.

The game stops with an error if none of the fonts in a row is found. A version for another system needs its own fonts: one monospaced, one sans and one serif. The paths are in [gpu.rs](game/app/src/flight/gpu.rs) and [hud.rs](game/app/src/flight/hud.rs). Menus were only checked with the fonts above.

## Record for checking

[ASSETS.json](ASSETS.json) lists each media file with its SHA-256 digest. Add a line there and here when you add one.
