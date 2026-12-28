# Recording

Stills and clips are rendered offscreen from recorded input. They show the real game with its own camera, but nobody has to play. You need a Mac and the [setup from the README](../README.md#install-and-play), including Bun.

## Stills

```sh
bun run test:flight
```

writes 177 PNG files to `target/flight`: every scene at 1600 × 900, and the menus and journal a second time at 960 × 720.

Start with `night-cart.png`. It explains itself: the Saint in the middle, the lantern street around them, the gap in the float ahead, and the goal in words at the top left. `night-in-reach.png` is a good second, with the Ox, the bell and the flock in one frame. After those, `split.png`, `night-garden.png`, `night-canal.png` and `night-title.png`.

Pick pictures where a stranger can find the character, the place and the goal. Leave out the ones with the scene viewer's panels.

## Clips

Clips also need [FFmpeg](https://ffmpeg.org) with H.264 and AAC, for example from `brew install ffmpeg`. Each is 1600 × 900 at 60 frames a second with sound. The files are large: the first night is about 360 MB and took 53 seconds to record on an M4 Pro.

| Command | Shows | Length | File in `target/flight` |
| --- | --- | ---: | --- |
| `bun run flight:video` | Six chimes around the square | 18 s | `flight.mp4` |
| `bun run flight:video --bells` | One bell: a clean stop, a late ring, a rescue | 18 s | `bells.mp4` |
| `bun run night:video` | The first night from start to finish | 72 s | `night.mp4` |
| `bun run flight:video --styles` | Three ways to fly, one after the other | 45 s | `Compare-Flight.mp4` |
| `bun run flight:video --dance` | The last dance. Shows the ending | 30 s | `dance.mp4` |
| `bun run flight:video --rival` | The robe, an unfinished test | 40 s | `rival.mp4` |
| `bun run flight:video --bats` | Velvet bats, an unfinished test | 28 s | `bats.mp4` |

The script checks the finished film for its length, size and sound before it replaces an older one.

To cut a short silent loop for a web page:

```sh
ffmpeg -ss 23 -t 6 -i target/flight/night.mp4 -an -vf fps=30,scale=1280:-2 \
  -c:v libx264 -preset slow -crf 28 -pix_fmt yuv420p -map_metadata -1 \
  -fflags +bitexact -flags:v +bitexact -empty_hdlr_name 1 -metadata:s:v encoder= \
  -movflags +faststart draft.mp4
```

The encoder also writes its name and settings between the frames. This copies the same frames without that message:

```sh
ffmpeg -i draft.mp4 -c copy -bsf:v filter_units=remove_types=6 -map_metadata -1 \
  -fflags +bitexact -empty_hdlr_name 1 -movflags +faststart clip.mp4
```

To be sure that no frame changed, run `ffmpeg -i draft.mp4 -f framemd5 -` and the same for `clip.mp4`. Both print the same list.

Seconds 23 to 29 of `night.mp4` show the Saint flying in, the first stopped charge a moment later, and the turn to the second bell. That is how `media/bell-ox.mp4` was made.
