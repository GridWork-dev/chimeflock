# The Mac game

`cargo run --release --locked -- --flight` starts it. Without a flag the program prints a short help text. On other systems only that text is built.

| Folder or file in [src/flight](src/flight/mod.rs) | Job |
| --- | --- |
| [window.rs](src/flight/window.rs), [session.rs](src/flight/session.rs), [commands.rs](src/flight/commands.rs) | Events, fixed steps, menus and pause |
| [gesture.rs](src/flight/gesture.rs), [bindings.rs](src/flight/bindings.rs) | What a hold, tap or button means |
| [camera.rs](src/flight/camera.rs) | The chase camera |
| [guidance.rs](src/flight/guidance.rs) | [What the player is told](../../docs/guidance.md) |
| [scene.rs](src/flight/scene.rs), [dancer.rs](src/flight/dancer.rs), [guardian.rs](src/flight/guardian.rs), [city.rs](src/flight/city.rs) and one file per place | [Models and motion](../../docs/art-in-code.md) |
| [gpu.rs](src/flight/gpu.rs), [world.wgsl](src/flight/world.wgsl), [ink.rs](src/flight/ink.rs) | Render passes, light and the print alphabets |
| [hud.rs](src/flight/hud.rs) | Interface, menus and the journal |
| [sound.rs](src/flight/sound.rs) | [Sound recipes and music](../../docs/sound-in-code.md) |
| [archive.rs](src/flight/archive.rs) | Save formats |
| [capture.rs](src/flight/capture.rs), [inspect.rs](src/flight/inspect.rs) | Scripted play, stills, clips and the scene viewer. Dev build only |

[mac](mac/Info.plist) holds the app description and the icon.
