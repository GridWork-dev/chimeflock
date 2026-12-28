use std::process::Command;

#[test]
fn explains_the_project_stage_without_starting_play() -> std::io::Result<()> {
    let output = Command::new(env!("CARGO_BIN_EXE_chimeflock")).output()?;
    assert!(output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("Chimeflock"));
    assert!(text.contains("bun run doctor"));
    assert!(output.stderr.is_empty());
    Ok(())
}

#[cfg(target_os = "macos")]
#[test]
fn help_and_the_diagnostic_cli_lead_with_the_native_night() -> std::io::Result<()> {
    for args in [&[][..], &["--help"][..]] {
        let output = Command::new(env!("CARGO_BIN_EXE_chimeflock"))
            .args(args)
            .output()?;
        let text = String::from_utf8_lossy(&output.stdout);
        assert!(output.status.success() && output.stderr.is_empty());
        assert!(text.contains("The First Night") && text.contains("The Second Outing"));
        assert!(text.contains("bun run flight"));
        assert!(
            text.contains("target/flight/Chimeflock.app") && text.contains("bun run test:flight")
        );
    }
    Ok(())
}

#[test]
fn rejects_unknown_modes_and_extra_arguments() -> std::io::Result<()> {
    for args in [&["--play"][..], &["--help", "extra"][..]] {
        let output = Command::new(env!("CARGO_BIN_EXE_chimeflock"))
            .args(args)
            .output()?;
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains("Usage:"));
    }
    Ok(())
}

#[cfg(all(target_os = "macos", not(feature = "dev-viewer")))]
#[test]
fn regular_build_refuses_developer_commands() -> std::io::Result<()> {
    for arg in [
        "--capture",
        "--offscreen",
        "--cues",
        "--night-capture",
        "--frame-profile",
        "--rival-reel",
        "--bats-reel",
        "--bats-score",
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_chimeflock"))
            .arg(arg)
            .output()?;
        assert_eq!(output.status.code(), Some(2), "{arg}");
        assert!(output.stdout.is_empty(), "{arg}");
    }
    Ok(())
}

/// Module paths, developer commands and viewer wording. Regular must carry none
/// of them. Dev carries every one, which shows the search can find each.
#[cfg(target_os = "macos")]
#[test]
fn regular_build_binary_carries_no_dev_entry_point() -> std::io::Result<()> {
    let binary = std::fs::read(env!("CARGO_BIN_EXE_chimeflock"))?;
    for mark in [
        // The symbol path of every item compiled under the Dev module.
        "6flight3dev",
        "--frame-profile",
        "--night-capture",
        "Scene viewer",
        "Sound check",
        "Watch move",
        "Chimeflock Dev/Print",
        // The robe's trial, in the client and in the rules.
        "6flight5rival",
        "--rival-reel",
        "--bats-reel",
        "--bats-score",
        "It flies where you flew",
        "Velvet bats",
        "VELVET BATS",
        "Send bats ahead",
        "6colony4bats6travel",
    ] {
        let found = binary.windows(mark.len()).any(|w| w == mark.as_bytes());
        assert_eq!(found, cfg!(feature = "dev-viewer"), "{mark}");
    }
    Ok(())
}
