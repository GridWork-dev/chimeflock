# Sound in code

There are no recordings. Every sound is calculated while you play, one sample at a time, from a few simple sources.

## The building blocks

The [engine](../engine/runtime/src/audio.rs) knows only two kinds of short sound:

- **A mode.** A sine wave with a quick start, a fading tail and a pitch that can bend.
- **Friction.** Random noise with the low and high parts removed, so it sounds like cloth, breath or a scrape. It can flutter.

A bank of 72 voices plays them. If the bank is full, a more important sound replaces the least important one, which fades out within a thousandth of a second so you hear no click.

For music there is a small [ensemble](../engine/runtime/src/audio/instruments.rs): plucked strings, bow, clay, drum, reed and a singing vowel. A plucked string is a loop of numbers shaped like a pulled string. Each trip around the loop smooths it a little, and that alone gives the sound of a string dying away.

## Recipes

A sound in the game is a short list of those blocks. The bell is a good example (`bronze` in [sound.rs](../game/app/src/flight/sound.rs)):

- the main note,
- a second one 1.2% higher, so the two beat slowly against each other,
- quieter notes at about 1.5, 2.1 and 2.8 times the pitch. They do not line up neatly, and that is what sounds like metal,
- two very short high notes and a burst of noise for the strike on the rim,
- one soft copy 51 milliseconds later from the other side, as an echo across the square.

The game has 71 such sounds. In the Dev build press O to hear each alone, with or without rain.

## Sound that tells you something

The sounds were written to answer one question with your eyes closed: how much of me is home?

- The call is one breath. Then each group adds its own short note as it arrives, rising in order.
- The low drum plays **only** when all three are home as you land. An early landing is a light tap, and the birds answer afterwards.
- A bell that was only grazed rattles three times, faster and faster.
- When the Ox stops you hear its hoof scrape from the side where it is braced.

Everything also has a visible twin, so the game can be played muted.

## Music

The [score](../game/app/src/flight/sound/music.rs) is written as notes in the code and has its own clock and voices, so a chord can never cut off a bird. Each place has a tempo: 56 beats a minute in the gardens, 72 in the Opera, 76 at home, 84 on the canal, 100 in the street and 112 in the square. It thins out before a warning and keeps its pulse when you miss.

Rain and wind follow your speed, climb and how far the cloak is open.

## Heard twice, the same

The same mixer feeds the speakers and the test tools. Tests render whole scenes into memory and check them: every cue can be heard above the rain, the drum never plays without the last group, and the two chimes stay apart in mono. A [lock-free queue](../engine/runtime/src/audio/transport.rs) carries events to the sound thread, so the picture can stutter without the sound breaking up.

## Listen without playing

On a Mac:

```sh
bun run test:flight
```

writes `landings.wav` (a full landing, then an early one) and `night-cues.wav` (16 sounds in a row) to `target/flight`. This command renders the last dance as two WAV files and single cues in `target/finale-audio`:

```sh
cargo test --offline --locked -p chimeflock render_last_dance -- --ignored --nocapture
```
