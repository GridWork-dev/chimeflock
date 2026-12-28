use super::*;

#[test]
fn the_mask_cutout_accounts_for_the_feet_and_trailing_silk() {
    for held in [false, true] {
        for frame in 0..29 {
            for forward in [Vec3::ZERO, Vec3::Y, vec3(-0.5, 0.7, 1.)] {
                let mut m = Mesh::default();
                m.material = Material::Timber;
                let at = vec3(3., 1.6, -1.);
                let radius = 0.16;
                spider(&mut m, at, forward, radius, frame as f32 * 0.072, held);
                assert!(m.material == Material::Timber);
                assert!((60..=112).contains(&(m.vertices.len() / 3)));
                for p in m.vertices {
                    let span = Vec3::from_array(p.position).distance(at) / radius;
                    assert!(span <= 1.75, "Flock guard failed at {span} radii");
                }
            }
        }
    }
}

#[test]
fn the_keeper_hangs_from_its_cap_and_works_both_knots_deterministically() {
    let mut m = Mesh::default();
    let mut peak = 0;
    for (load, join) in [(0., 0.), (0.5, 0.), (1., 0.), (1., 0.5), (1., 1.)] {
        for i in 0..42 {
            let t = i as f32 * 0.122;
            m.material = Material::Timber;
            m.vertices.clear();
            let (hook, _) = keeper(&mut m, Vec3::ZERO, t, load, join);
            let all = m.vertices.as_slice();
            let high = all.iter().map(|v| v.position[1]).fold(0., f32::max);
            assert!(hook.y + 0.23 > high && hook.y > 1.08);
            assert!(
                m.material == Material::Timber
                    && all.iter().all(|v| Vec3::from_array(v.position).is_finite())
            );
            peak = peak.max(all.len() / 3);
        }
    }
    assert!(peak < 4300);
    let draw = |t| {
        let mut mesh = Mesh::default();
        keeper(&mut mesh, Vec3::ZERO, t, 1., 0.);
        bytemuck::cast_slice::<_, u8>(&mesh.vertices).to_vec()
    };
    assert!(draw(0.) == draw(f32::NAN));
    assert!(draw(0.) != draw(0.4));
    eprintln!("Pearl keeper peak {peak} triangles.");
}
