# Runtime

Reusable modules for the native host. None of them names the game. The host supplies its own types through generic parameters, closures and small traits. The [GPU](#gpu) modules, the [print](#print) pass, the vertex layout and the output device build on macOS only. The other modules build on any target.

## GPU

The [gpu module](src/gpu.rs) opens the Metal adapter, device and queue. `Metal::connect` requests no optional features. `Metal::connect_timed` adds timestamp queries for profiling when the adapter offers them. Small helpers create textures, render targets, shaders, bind groups and clearing passes. `pipeline` takes a `Program` that names its vertex layouts, blend and depth state. `stage` copies through a reusable staging belt. `Geometry` holds a vertex buffer and its count and grows a streamed buffer to the next power of two.

[Bloom](src/bloom.rs) reads a host HDR view and returns a glow a quarter of its size. A bright pass thresholds each source texel and averages each block. A horizontal and a vertical blur of two Gaussian lobes follow, using bilinear taps fixed at bind time. `Bloom::draw` asks the host for optional timestamp writes for each step.

[Readback](src/readback.rs) renders into an 8-bit sRGB target, copies it out after the device finishes and returns packed RGBA rows. `write_png` writes them with fast compression. [Timing](src/timing.rs) wraps timestamp queries for passes numbered by the host. Each pass is charged only for time beyond earlier passes, because a tile GPU overlaps the vertex work of one pass with the fragments of the last.

## Lettering

[Glyphs](src/glyphs.rs) rasterize printable ASCII from a sans and a serif face into one atlas, with a solid strip for untextured shapes. `text`, `quad`, `diamond` and `wash` append screen-space `Ink` vertices for the host's screen size. The [lettering shader](src/glyphs.wgsl) filters small type by its footprint. It also draws rounded panels from a signed distance, with an optional border.

## Saves

The [save module](src/save.rs) keeps each `Record` as a primary and a previous copy. A write goes to a sibling file, syncs and renames into place, under a lock file. It proceeds only if both copies still hold the bytes the slot last read, so a stale process cannot replace newer progress. A torn primary falls back to the previous copy. An unknown version blocks the slot and is never replaced. The host supplies the codec, the file names, the folder and every message. This module builds on any target.

## Print

The [print module](src/print/mod.rs) fits fine ASCII marks to a lit 3D scene. The host supplies a linear color texture with an integer material index in alpha, a separate bloom texture, a local font face and one to 32 alphabets, one per material. Each alphabet specifies four tone bands, four directional marks, the fit of the type to the surface, a letter scale relative to the page grid and a linear RGB exposure with a halo multiplier. `PrintStyle::new` validates each row: the scale must lie between 0.5 and 2.5 and each light value between 0 and 4.

`Press` checks printable ASCII, finite tuning and glyph availability. It builds a reusable pipeline and font atlas. The host can sample the same atlas for lettering attached to geometry. Bind a new `Page` when the render targets change. `bind` uses the style the `Press` was built with. `variant` binds a page for another validated `PrintStyle` with the same pipeline and atlas, which lets the host compare treatments on one frame.

The [composition shader](src/print/compose.wgsl) reads material IDs without filtering across edges. The host supplies the drawable or tile size to each draw, keeping the grid on whole output pixels even in an offset viewport ([test](tests/print.rs)). Local brightness and contrast select tone and contour marks. Cell coordinates keep the variation stable at rest. Bloom joins the result after glyph selection.

The host owns frame scheduling, devices and scene content. It draws the interface after composition so the controls remain legible over the print. See [how the game uses the pass](../../docs/art-in-code.md).

## Culling

[Culling](src/cull.rs) bounds fixed geometry in blocks of 256 triangles and draws each run of visible blocks once, in the original order. `Bounds::blocks` reads positions through a closure, so any vertex format works. `Frustum` tests the four side planes and leaves near and far clipping to the GPU. A view mirrored in a horizontal plane can pass a floor and skip blocks wholly below it.

## Geometry

The [mesh builder](src/mesh.rs) appends flat-shaded triangles, quads, folded letters, blocks, tubes, lettered bands and ovals to a vertex list the host owns. Each vertex carries a position, a face normal, color, glow and four impression bytes: object UV, an ASCII code and a sight tag. The host's `Style` turns a face color into a material byte and chooses the tag from the current tag, a player flag and glow. `opaque` reports whether every face kept the default tag.

## Input

The [input timeline](src/input.rs) queues actions and motion at fixed simulation steps. A press and release inside one frame both reach their step, in order. A blocked draw leaves at most half a second pending and each update runs at most a tenth of one. The host's `Controls` applies each action, can flag one for itself, and decides what may relax when a pause drops the queue.

## Sound

The [audio module](src/audio.rs) renders events to samples. A bank of voices plays sine modes and band-passed noise under an attack and an exponential decay. When the bank is full, a new voice replaces the lowest-priority one only if it outranks it, and the displaced voice tapers within a millisecond. The host's cue tag weights that priority.

The transport carries events from one producer thread to the audio callback without locks. Its constructor returns the only `Producer` that can queue events. A mode word holds mute, isolation and a generation that advances on every change, so a late callback cannot play an event from an earlier room. Any other state the callback needs, such as scene parameters, lives in a host value the transport carries. Test setup and inspection hooks exist only under the `test-hooks` feature, which hosts enable from their dev-dependencies. The [ensemble](src/audio/instruments.rs) adds plucked strings and five sustained or struck timbres in a small two-path room. On macOS the device adapter opens the default output through cpal and calls the host's `Render`. Tests and offline captures call the same renderer directly and never open a device.
