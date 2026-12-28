# Guidance

**Settings → Controls → Guidance** has three levels.

- **Full** shows marks, words and keys.
- **Light** shows the same marks without words or keys.
- **Off** hides everything that points or times a press. The world itself stays readable.

## What belongs to which level

Everything drawn in the world has one of six classes.

| Class | Meaning | Follows the level? |
| --- | --- | --- |
| Guidance | Says where to go or when to press | Yes |
| Telegraph | Shows what the Ox or a creature is about to do | No, always drawn |
| State | Shows what has happened: an open gate, a caught rope | No |
| Scenery | Bodies, cloth and animals with their own motion | No |
| Level art | Fixed patterns on the set | No |
| Primitive | A shape helper. The caller decides its class | No |

A few examples:

| Cue | Full | Light | Off |
| --- | --- | --- | --- |
| Goal title | Yes | Yes | Yes |
| Key names beside the mask | Yes | No | No |
| Aiming diamond, strike wings, gold X, jade cross | Yes | Yes | No |
| Arrow to a goal outside the view | Yes | Yes | No |
| Lit rings of a timed run | Lit and pulsing | Lit and pulsing | Lit and still |
| Lane of the Ox, planted hoof, leading bell | Yes | Yes | Yes |

## One answer for every hint

An earlier version had about seventeen hints that each worked out the goal alone, and sometimes disagreed. Now [one function](../game/app/src/flight/guidance.rs) decides the goal and [another](../game/app/src/flight/guidance/prompt.rs) decides the words. The title, the arrow, the camera turn and the key prompt all read the same result.

Words and route marks fade when you travel a familiar way and come back when you hesitate, miss or change controllers.

## The register

[World marks](world-marks.md) lists every function that draws in the world, with its class and a reason. A [test](../game/app/src/flight/guidance/audit.rs) reads the source code and fails when

- a drawing function is not on the list, or a listed one is gone,
- a guidance function ignores the level,
- any other function reads the level.

It is a simple text reader and not a proof. It cannot follow a colour or a strength that one function hands to another.

After adding a drawing function, add a line to [registry.rs](../game/app/src/flight/guidance/audit/registry.rs) and rewrite the page on a Mac:

```sh
CF_WRITE_WORLD_MARKS=1 cargo test --offline --locked -p chimeflock every_world_drawing_function
```
