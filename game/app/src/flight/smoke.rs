//! Regular has no capture tools. This one test draws its frames with the same
//! renderer, offscreen, and never constructs a window or an audio device.
use super::{
    Result, court,
    gpu::{CAPTURE, Frame, Metal, Renderer},
    hud::Hud,
    mesh::Mesh,
    scene,
    session::Session,
};
use cf_runtime::readback::{Output, write_png};
use std::{fs, path::Path};
use wgpu as w;

#[test]
#[ignore = "offscreen Metal comparison of the two builds"]
fn regular_build_renders_flight() -> Result<()> {
    let (width, height) = (1280, 720);
    let gpu = Metal::connect(&w::Instance::default(), None)?;
    let mut hud = Hud::new()?;
    let mut renderer = Renderer::new(&gpu, CAPTURE, width, height, &court::build(), &hud)?;
    let output = Output::new(&gpu, width, height);
    let mut moving = Mesh::moving();
    let mut s = Session::default();
    // After flight the script presses the Dev shortcuts. Only Regular
    // must ignore them and stay in play.
    let end = if cfg!(feature = "dev-viewer") {
        79
    } else {
        100
    };
    for frame in 0..end {
        s.check_frame(frame);
        assert!(!s.viewing() && !s.listening());
        let (p, v) = s.advance(1. / 60., 16. / 9., |_, _, _| {});
        if frame == 36 {
            let world = s.world();
            scene::animate(&mut moving, world, p, v);
            hud.draw(&s, p, v, s.want_mouse, false);
            renderer.frame(
                &gpu,
                output.destination(),
                Frame::new(world, p, v, &moving, &hud),
            );
        }
    }
    let bytes = output.pixels(&gpu)?;
    let count = bytes.len() / 4;
    let dark = bytes.chunks_exact(4).filter(|p| p[0] < 80).count();
    let bright = bytes.chunks_exact(4).filter(|p| p[0] > 180).count();
    assert!(
        dark >= count / 200 && bright >= count / 3000,
        "unexpected exposure ({dark} dark, {bright} light)"
    );
    // The gate runs this from the package directory. Keep the frame in the
    // ignored workspace target.
    let out = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/flight");
    fs::create_dir_all(&out)?;
    let still = out.join(if cfg!(feature = "dev-viewer") {
        "dev-flight.png"
    } else {
        "regular-flight.png"
    });
    write_png(&still, width, height, &bytes)?;
    Ok(())
}
