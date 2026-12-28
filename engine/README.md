# Engine

This folder holds the parts that can be explained without mentioning a festival or a particular creature. They never import the game. `bun run validate` rejects any file here that names a game package or a game path.

It is one crate, the [runtime](runtime/README.md). Its only user is this game, so new parts start as a module and not as another crate.

| Area | Module | Rule |
| --- | --- | --- |
| Print | [print](runtime/src/print/mod.rs) | Choose and fit marks from a material vocabulary. Judge motion stability and legibility at playing size as well as close range. |
| GPU | [gpu](runtime/src/gpu.rs) | Open the device with no optional features unless profiling asks. Name every vertex layout, blend and depth state explicitly. |
| Glow | [bloom](runtime/src/bloom.rs) | Read a host HDR target and return a quarter-size glow. Keep the kernel fixed until the size changes. |
| Readback | [readback](runtime/src/readback.rs) | Read offscreen frames as packed 8-bit RGBA without a window. |
| Profiling | [timing](runtime/src/timing.rs) | Time numbered passes only when asked. An idle timer changes no draw. |
| Lettering | [glyphs](runtime/src/glyphs.rs) | Rasterize local faces into a small atlas and lay out screen-space text and panels. The host picks the faces, colours and screens. |
| Irregularity | [scatter](runtime/src/scatter.rs) | Turn a number into an unrelated one, the same way in Rust and in shaders. |
| Saves | [save](runtime/src/save.rs) | Keep a primary and a previous copy, write through a synced sibling and a lock, and never replace an unknown version. The host owns each codec and message. |
| Culling | [cull](runtime/src/cull.rs) | Exclude unseen detail from every pass. Skip whole blocks only and keep the order of what remains. |
| Geometry | [mesh](runtime/src/mesh.rs) | Build faces from explicit inputs. The host names its materials and tags. |
| Input | [input](runtime/src/input.rs) | Preserve accepted taps between frames and apply them at fixed steps. The host clears stale inputs at focus changes. |
| Sound | [audio](runtime/src/audio.rs) | Keep event scheduling and the mix testable without an output device. The device adapter renders the same samples. |

The game keeps the order of the render passes, the window, the scenery and the scripted captures. See the [architecture](../docs/architecture.md).
