//! Local recording helper. Keep an entire 25 GB reel out of the JS stream
//! implementation. Only the final byte count crosses the Bun boundary.
//! The game never needs to discover, link, or launch FFmpeg.
use std::{
    env, io,
    io::Read,
    process::{Child, Command, Stdio},
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn pump(input: &mut Child, output: &mut Child, expected: u64) -> Result<u64> {
    let bytes = {
        let frames = input.stdout.take().ok_or("No frame stream")?;
        let mut sink = output.stdin.take().ok_or("No encoder input")?;
        io::copy(&mut frames.take(expected + 1), &mut sink)?
    };
    if bytes != expected {
        return Err(format!("Expected {expected} frame bytes, received {bytes}").into());
    }
    if !input.wait()?.success() {
        return Err("Offscreen render failed".into());
    }
    if !output.wait()?.success() {
        return Err("Movie encoding failed".into());
    }
    Ok(bytes)
}

fn stop(child: &mut Child) {
    let _ = child.kill();
    let _ = child.wait();
}

fn is_reel(route: Option<&str>) -> bool {
    matches!(
        route,
        Some(
            "--reel"
                | "--bell-reel"
                | "--night-reel"
                | "--styles-reel"
                | "--dance-reel"
                | "--rival-reel"
                | "--bats-reel"
        )
    )
}

fn main() -> Result<()> {
    let mut args = env::args_os().skip(1);
    let binary = args.next().ok_or("Missing local renderer")?;
    let route = args.next().ok_or("Missing route")?;
    if !is_reel(route.to_str()) {
        return Err("Only an offscreen reel can feed the encoder".into());
    }
    let size = args.next().ok_or("Missing stream length")?;
    let expected = size
        .to_str()
        .ok_or("Invalid stream length")?
        .parse::<u64>()?;
    if !(1..=32_000_000_000).contains(&expected) {
        return Err("Invalid frame budget".into());
    }
    let encoder = args.next().ok_or("Missing encoder")?;
    let mut output = Command::new(encoder)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()?;
    let result = (|| {
        let mut input = Command::new(binary)
            .arg(route)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .spawn()?;
        let count = pump(&mut input, &mut output, expected);
        if count.is_err() {
            stop(&mut input);
        }
        count
    })();
    if result.is_err() {
        stop(&mut output);
    }
    println!("{}", result?);
    Ok(())
}

#[test]
fn only_explicit_offscreen_frame_streams_can_reach_the_encoder() {
    for route in [
        "--reel",
        "--bell-reel",
        "--night-reel",
        "--styles-reel",
        "--dance-reel",
        "--rival-reel",
        "--bats-reel",
    ] {
        assert!(is_reel(Some(route)), "{route}");
    }
    for route in [
        "--flight",
        "--styles-score",
        "--dance-score",
        "--night-capture",
        "--other-reel",
    ] {
        assert!(!is_reel(Some(route)), "{route}");
    }
    assert!(!is_reel(None));
}
