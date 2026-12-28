use super::*;
use crate::flight::{Result, hud::feedback::letters};

#[test]
fn four_named_steering_keys_get_room_without_shrinking_the_move_label() -> Result<()> {
    use winit::keyboard::KeyCode as Key;
    let mut hud = Hud::new()?;
    let mut s = Session::welcome(Default::default(), None);
    s.panel = Panel::Controls;
    for (slot, key) in [Key::AltLeft, Key::ShiftLeft, Key::Space, Key::ControlLeft]
        .into_iter()
        .enumerate()
    {
        assert!(s.keys.bind_key(slot, key));
    }
    let keys = s.keys.movement_label();
    assert_eq!(keys, "Option Shift Space Ctrl");
    for size in [vec2(960., 720.), vec2(1280., 720.)] {
        hud.size = size;
        hud.vertices.clear();
        hud.menu(&s, 0, false);
        assert!(letters(&hud, 320. ..335.).contains("OptionShiftSpaceCtrlMove"));
        let line: Vec<_> = hud
            .vertices
            .chunks_exact(6)
            .filter(|q| {
                let x = (q[0].p[0] + 1.) * size.x * 0.5;
                let y = (1. - q[0].p[1]) * size.y * 0.5;
                x > size.x - 465.
                    && (320. ..335.).contains(&y)
                    && q[0].rgba[3] == 255
                    && q[0].uv[0] < q[1].uv[0]
            })
            .collect();
        let (key, action) = line.split_at(keys.replace(' ', "").len());
        assert_eq!(action.len(), 4);
        let gap =
            (action[0][0].p[0] - key[0][0].p[0]) * size.x * 0.5 - hud.width(&keys, 16., false);
        assert!(
            gap >= 11.9,
            "Move needs a clear gap after {keys}, got {gap}"
        );
    }
    Ok(())
}

#[test]
fn the_resume_keycap_stays_dark_on_the_gold_button() -> Result<()> {
    let mut hud = Hud::new()?;
    let mut s = Session::default();
    s.panel = Panel::Journey;
    for pad in [true, false] {
        s.pad = pad;
        hud.vertices.clear();
        hud.menu_row(&s, Choice::Play, 0, true, false);
        let fills: Vec<_> = hud
            .vertices
            .chunks_exact(6)
            .filter(|face| face[0].edge[3] > 1)
            .map(|face| face[0].rgba)
            .collect();
        assert_eq!(fills.len(), 2);
        assert!(fills[0][0] > 220 && fills[1][0] < 70);
        assert!(letters(&hud, 0. ..720.).ends_with(if pad { "Start" } else { "Esc" }));
    }
    Ok(())
}

#[test]
fn long_menu_pages_clear_the_save_note_and_binding_instructions() -> Result<()> {
    let mut hud = Hud::new()?;
    let mut s = Session::default();
    hud.size = vec2(960., 720.);
    for page in [
        Panel::Journey,
        Panel::Controls,
        Panel::Sound,
        Panel::Trial,
        Panel::Keys,
        Panel::Pad,
    ] {
        s.panel = page;
        s.save_note = Some("Checkpoint pending. Retrying.");
        s.binding = matches!(page, Panel::Keys | Panel::Pad).then_some(0);
        hud.vertices.clear();
        hud.menu(&s, 0, false);
        let last = hud.button(page, page.rows().len() - 1);
        let bottom = last.top.y + last.span.y;
        assert!(bottom + 34. < 650., "{page:?}");
        if page.root() {
            assert!(
                letters(&hud, bottom + 9. ..650.).contains("Checkpointpending.Retrying."),
                "{page:?}"
            );
        }
        if s.binding.is_some() {
            assert!(letters(&hud, 650. ..720.).contains("cancels."), "{page:?}");
        }
    }
    Ok(())
}

#[test]
fn the_binding_note_clears_the_last_button_and_the_footer() -> Result<()> {
    let mut hud = Hud::new()?;
    let mut s = Session::welcome(Default::default(), None);
    for size in [vec2(960., 720.), vec2(960., 1280.), vec2(1680., 720.)] {
        hud.size = size;
        for page in [Panel::Keys, Panel::Pad] {
            s.panel = page;
            let last = page.rows().len() - 1;
            let back = hud.button(page, last);
            let bottom = back.top.y + back.span.y;
            hud.vertices.clear();
            hud.menu(&s, last, false);
            // Read the actual glyphs, including the upper margin of their
            // atlas tiles. A misplaced baseline must fail this check.
            let footer = size.y * 0.5 + 289.;
            assert_eq!(
                letters(&hud, bottom + 10. ..footer),
                "Ifabindingistaken,thetwoactionsswap.",
                "{page:?} {size:?}"
            );
            assert!(letters(&hud, footer..size.y).contains("Choose"));
            assert!(back.span.y >= 32.);
            assert_eq!(
                hud.menu_at(page, (back.top + Vec2::splat(1.75)) / size),
                None
            );
            assert_eq!(
                hud.menu_at(page, (back.top + vec2(1., back.span.y * 0.5)) / size),
                Some((last, 1))
            );
        }
    }
    Ok(())
}

#[test]
fn the_sound_page_reads_in_full_and_takes_clicks_at_every_size() -> Result<()> {
    use crate::flight::levels::{Levels, Part, Volume};
    let mut hud = Hud::new()?;
    let mut s = Session::welcome(Default::default(), None);
    s.panel = Panel::Sound;
    let names = ["Gamesound", "Effects", "Rain&wind", "Music", "Back"];
    for size in [
        vec2(960., 720.),
        vec2(960., 1280.),
        vec2(1280., 720.),
        vec2(1680., 720.),
    ] {
        hud.size = size;
        for (pad, title, muted) in [
            (false, true, false),
            (true, false, false),
            (false, true, true),
        ] {
            (s.pad, s.title, s.options.muted) = (pad, title, muted);
            for level in Volume::ALL {
                s.levels = Levels([level; 3]);
                for chosen in 0..names.len() {
                    s.menu = Some(chosen);
                    hud.vertices.clear();
                    hud.menu(&s, chosen, false);
                    for (row, name) in names.into_iter().enumerate() {
                        let b = hud.button(Panel::Sound, row);
                        let value = match row {
                            0 if muted => "Off",
                            0 => "On",
                            4 if pad => "B",
                            4 => "Esc",
                            _ => level.name(),
                        };
                        assert_eq!(
                            letters(&hud, b.top.y..b.top.y + b.span.y - 8.),
                            format!("{name}{value}"),
                            "{size:?}"
                        );
                        // No label shrinks to clear its left arrow.
                        let label = label::row(&s, s.panel.rows()[row], false).0;
                        assert!(hud.width(label, 19., false) < VALUE - ARROW - 17. - INSET);
                    }
                    let back = hud.button(Panel::Sound, 4);
                    let mid = size.y * 0.5;
                    let note = letters(&hud, back.top.y + back.span.y + 9. ..mid + 289.);
                    assert!((10..46).contains(&note.len()), "{note}");
                    if muted && (1..4).contains(&chosen) {
                        assert!(note.starts_with("Soundisoff."), "{note}");
                    }
                    let footer = letters(&hud, mid + 289. ..mid + 330.);
                    assert!(footer.contains("Adjust"), "{footer}");
                }
            }
        }
        // The pointer path chooses with the direction under the click.
        for part in [Part::Effects, Part::Ambience, Part::Music] {
            s.levels = Levels::default();
            let row = part as usize + 1;
            let y = hud.row_center(Panel::Sound, row);
            for (x, expected) in [
                (VALUE - ARROW, Volume::Medium),
                (VALUE + ARROW, Volume::Full),
                (LEFT + 20., Volume::Off),
            ] {
                let hit = hud.menu_at(Panel::Sound, vec2(x, y) / size);
                let (at, dir) = hit.ok_or("Missed the level row")?;
                assert_eq!(at, row);
                s.menu = Some(at);
                s.choose(dir, true);
                assert_eq!(s.levels.get(part), expected);
            }
        }
    }
    Ok(())
}
