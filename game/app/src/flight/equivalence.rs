//! Moving code between crates must not change what the game draws or plays.
//! These hashes pin the offline sound mix, the vertex bytes of a small
//! fixture and the saved bytes. Update one only for an intended change to
//! the sound, geometry or save format, and say why in the commit.
use super::{
    Result,
    hud::Hud,
    ink::Material,
    mesh::{Mesh, Sight},
    panel::Panel,
    session::Session,
    sound::{Cue, Score, Theme},
};
use glam::{Quat, Vec3, vec2, vec3};

const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

fn fnv1a(bytes: impl IntoIterator<Item = u8>) -> u64 {
    bytes.into_iter().fold(FNV_OFFSET, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(FNV_PRIME)
    })
}

/// Every cue up to `Silk` once, under four rooms with moving wind and the
/// ensemble, plus one isolated pass. Cues added after it would move the hash. 800-sample buffers match the offline captures.
fn mix() -> Vec<f32> {
    let mut score = Score::new();
    let mut samples = Vec::new();
    let mut buffer = [0f32; 800];
    let mut listen = |score: &mut Score, ticks: usize, speed: f32, rise: f32, scatter: f32| {
        for _ in 0..ticks {
            score.mix(speed, rise, scatter, &mut buffer);
            samples.extend_from_slice(&buffer);
        }
    };
    let rooms = [Theme::Street, Theme::Opera, Theme::Canal, Theme::Garden];
    let pinned = &Cue::ALL[..=Cue::Silk as usize];
    for (room, cues) in rooms
        .into_iter()
        .zip(pinned.chunks(pinned.len().div_ceil(4)))
    {
        score.theme(room);
        listen(&mut score, 120, 18., 4., 0.2);
        for (i, &cue) in cues.iter().enumerate() {
            let pan = (i as f32 * 0.37).sin();
            score.play(cue, 0.4 + 0.05 * (i % 12) as f32, pan);
            listen(&mut score, 3, 26., -9., 0.6);
        }
        listen(&mut score, 120, 6., 0., 0.);
    }
    score.solo(true);
    score.play(Cue::Ring, 1., 0.);
    score.play(Cue::Land, 0.8, -0.3);
    listen(&mut score, 40, 0., 0., 0.);
    samples
}

fn fixture() -> Mesh {
    let mut mesh = Mesh::default();
    let (a, b, c, d) = (
        vec3(0., 0., 0.),
        vec3(1., 0., 0.),
        vec3(1., 1., 0.2),
        vec3(0., 1., 0.),
    );
    mesh.material = Material::Feather;
    mesh.tri(a, b, c, 0xd8_a0_40, 0.);
    mesh.quad(a, b, c, d, 0xc0_30_30, 0.4);
    mesh.material = Material::Bronze;
    mesh.block(vec3(2., 0.5, -1.), vec3(0.5, 1., 0.25), 0x40_50_60, 0.);
    mesh.oriented(
        vec3(-2., 1., 0.),
        vec3(0.3, 0.6, 0.9),
        Quat::from_rotation_y(0.7),
        0xf0_e0_d0,
        0.1,
    );
    mesh.guardian(|m| m.beam(a, vec3(0., 3., 1.), 0.1, 0x20_20_20, 0.));
    mesh.hoop(|m| {
        m.tube(a, Vec3::Y * 2., 0.4, 0.2, 7, 0xb0_90_30, 1.2);
        m.tri(a, b, d, 0xb0_90_30, -2.);
    });
    mesh.material = Material::Silk;
    mesh.scenery(|m| {
        m.band(a, Vec3::Z * 3., 0.5, 0.5, 5, 0x90_20_20, 0., b"FESTA");
        m.letter([a, b, c, d], 0xff_ff_ff, 0.2, b'Q', [3, 7]);
    });
    mesh.player = true;
    mesh.material = Material::Porcelain;
    mesh.oval(vec3(0., 2., 0.), vec3(0.4, 0.6, 0.5), 9, 5, 0xe0_d8_c8, 0.);
    mesh
}

#[test]
fn the_offline_mix_matches_its_pinned_hash() {
    let samples = mix();
    assert_eq!(samples.len(), 944_000);
    assert!(samples.iter().any(|s| s.abs() > 0.05), "the mix is silent");
    let hash = fnv1a(samples.iter().flat_map(|s| s.to_bits().to_le_bytes()));
    assert_eq!(hash, 0x7a0a_4253_05da_1bd6, "offline mix hash {hash:#018x}");
}

#[test]
fn the_mesh_fixture_matches_its_pinned_vertex_bytes() {
    let mesh = fixture();
    assert_eq!(mesh.vertices.len(), 546);
    let hash = fnv1a(
        bytemuck::cast_slice::<_, u8>(&mesh.vertices)
            .iter()
            .copied(),
    );
    assert_eq!(hash, 0x134a_78e1_d65f_9f3f, "vertex hash {hash:#018x}");
}

/// The interface as drawn for three screens at three aspects, plus loose
/// lettering in light and dark ink. Letter advances come from the system
/// faces on this Mac, so the hash is specific to its font versions.
fn hud_fixture() -> Result<Vec<u8>> {
    let mut hud = Hud::new()?;
    let mut s = Session::default();
    let mut bytes = Vec::new();
    let mut draw = |hud: &mut Hud, s: &mut Session, aspect: f32| {
        let (p, v) = s.advance(0., aspect, |_, _, _| {});
        hud.draw(s, p, v, false, false);
        bytes.extend_from_slice(bytemuck::cast_slice(&hud.vertices));
    };
    draw(&mut hud, &mut s, 16. / 9.);
    s.panel = Panel::Controls;
    s.menu = Some(0);
    draw(&mut hud, &mut s, 4. / 3.);
    s.front();
    draw(&mut hud, &mut s, 1.6);
    hud.vertices.clear();
    hud.text("Glyphs ~ pqyz 0129", vec2(40., 80.), 17., 0xfff3dd, false);
    hud.text("Serif & dark", vec2(40., 120.), 27., 0x08141d, true);
    bytes.extend_from_slice(bytemuck::cast_slice(&hud.vertices));
    Ok(bytes)
}

#[test]
fn the_hud_fixture_matches_its_pinned_vertex_bytes() -> Result<()> {
    let bytes = hud_fixture()?;
    // The title screen is in the fixture, and only Dev offers Scene viewer.
    let (length, pinned) = if cfg!(feature = "dev-viewer") {
        (210_816, 0x0531_dd88_fccf_c85d)
    } else {
        (205_776, 0x1feb_1ee8_d65c_9fb2)
    };
    assert_eq!(bytes.len(), length);
    let hash = fnv1a(bytes);
    assert_eq!(
        hash, pinned,
        "hud vertex hash {hash:#018x}. The pinned value depends on this Mac's system fonts. \
         After a macOS font update a different hash is expected; \
         otherwise it means the glyph or panel vertices changed."
    );
    Ok(())
}

/// The adventure record as written to disk through two saves, so the
/// previous copy rotates, and how each known version reads back. Runs in a
/// fresh temporary folder and never opens the player's save folder.
fn save_fixture() -> Result<String> {
    use super::archive::{Archive, Profile, Record};
    use cf_gameplay::flight::{
        Species,
        ceremony::Lesson,
        journey::{Outing, Place, Progress},
    };
    let mut trip = Profile {
        journey: Some(Progress {
            fitted: true,
            through: true,
            place: Place::Canal,
            lesson: Lesson::Final,
            wins: 3,
            toy: true,
            trusted: true,
            finished: true,
            groups: [Species::Starling, Species::Beetle, Species::Beetle],
            upstream: true,
            outing: Outing::default(),
        }),
        distance: 6.4,
        ..Profile::default()
    };
    trip.options.muted = true;
    trip.options.steady = true;
    trip.options.effects.bloom = false;
    trip.keys.bind_key(4, winit::keyboard::KeyCode::KeyG);
    trip.keys.bind_pad(3, gilrs::Button::South);
    let later = Profile {
        distance: 5.5,
        ..trip
    };
    let folder = std::env::temp_dir().join(format!(
        "cf-equivalence-save-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos())
    ));
    std::fs::create_dir(&folder)?;
    let mut archive = Archive::open(folder.clone());
    archive.sync(trip);
    archive.sync(later);
    let primary = std::fs::read(folder.join(Profile::NAME));
    let previous = std::fs::read(folder.join(Profile::PRIOR));
    // A version 4 file must be refused and left exactly as it was.
    let future = b"CFAV\x04future".to_vec();
    std::fs::write(folder.join(Profile::NAME), &future)?;
    let mut refused = Archive::open(folder.clone());
    refused.sync(trip);
    let untouched = std::fs::read(folder.join(Profile::NAME));
    std::fs::remove_dir_all(&folder)?;
    let (primary, previous, untouched) = (primary?, previous?, untouched?);
    assert_eq!(untouched, future);
    let sealed = |mut bytes: Vec<u8>| {
        let sum = bytes.iter().fold(2_166_136_261u32, |a, b| {
            (a ^ u32::from(*b)).wrapping_mul(16_777_619)
        });
        bytes.extend(sum.to_le_bytes());
        bytes
    };
    let v3 = trip.bytes();
    let mut v2 = v3[..v3.len() - 4].to_vec();
    v2[4] = 2;
    let mut v1 = v3[..42].to_vec();
    v1[4] = 1;
    // The closing dance is stored in a file of its own. Leave its name out,
    // so the pinned record covers exactly the bytes and fields of this one.
    let reads = [sealed(v1), sealed(v2), v3]
        .map(|bytes| format!("{:?}", Profile::parse(&bytes)).replace(" danced: false,", ""));
    Ok(format!(
        "{primary:?}\n{previous:?}\n{}\n{:?}",
        reads.join("\n"),
        refused.notice()
    ))
}

#[test]
fn saved_bytes_and_version_reads_match_the_pinned_record() -> Result<()> {
    let record = save_fixture()?;
    let hash = fnv1a(record.bytes());
    assert_eq!(
        hash, 0xa83f_bd2b_2d8e_fba4,
        "save record hash {hash:#018x}\n{record}"
    );
    Ok(())
}

/// The city and every district's baked set, as drawn from the tracked
/// layout. Drawing a piece from its rules box instead of a literal must
/// reproduce these bytes exactly.
#[test]
fn every_baked_set_matches_the_vertex_bytes_drawn_from_literals() -> Result<()> {
    use super::{court, districts};
    use cf_gameplay::flight::journey::Place;
    let mut sets = vec![(String::from("city"), court::build())];
    for place in districts::SETS {
        sets.push((format!("{place:?}"), districts::bake(place)));
    }
    // Translate the new surface IDs to the old encoding only for this
    // fixture. Preserve every pinned byte, including the old pigment ID.
    for (i, (_, mesh)) in sets.iter_mut().enumerate() {
        let place = i.checked_sub(1).and_then(|slot| districts::SETS[slot]);
        for v in &mut mesh.vertices {
            if v.color[3] == Material::Paving as u8 {
                assert_eq!((i, v.glow), (0, 0.));
                v.color[3] = Material::Timber as u8;
                v.glow = -2.;
            } else if v.color[3] == Material::Water as u8 {
                assert_eq!(v.glow, 0.);
                v.color[3] = match place {
                    Some(Place::Garden) => Material::Porcelain,
                    Some(Place::Canal) => Material::Timber,
                    Some(Place::Opera) => Material::Rain,
                    _ => return Err(format!("unexpected water in {place:?}").into()),
                } as u8;
                v.glow = -3.;
            }
            // A lantern's fade tag is newer than the pinned bytes.
            if v.impression[3] == Sight::Hanging as u8 {
                assert!(i < 2, "a hanging lantern in {place:?}");
                v.impression[3] = Sight::Fixed as u8;
            }
        }
    }
    let found: Vec<(usize, u64)> = sets
        .iter()
        .map(|(_, m)| {
            let bytes = bytemuck::cast_slice::<_, u8>(&m.vertices);
            (m.vertices.len(), fnv1a(bytes.iter().copied()))
        })
        .collect();
    let pinned = [
        (421_347, 0xb434_2cce_f214_2d6a), // Festival Square lantern knots and split tails
        (26_496, 0xa956_ad4b_1bd2_49a1),
        (123_450, 0x5e45_9410_e86a_0cf2), // Sixteen rail vines in the Aviary
        (161_208, 0xa7db_6d37_ca21_12f3),
        (12_024, 0x491f_60a4_7a20_0891),
        (142_554, 0x105a_60a6_99f1_b192),
        (152_187, 0x82c4_4c83_5d5b_0e2e),
        (157_416, 0x2355_2988_61ed_9f54),
    ];
    for (((name, _), got), want) in sets.iter().zip(&found).zip(pinned) {
        assert_eq!(*got, want, "{name} {:#018x}", got.1);
    }
    assert_eq!(found.len(), pinned.len());
    Ok(())
}
