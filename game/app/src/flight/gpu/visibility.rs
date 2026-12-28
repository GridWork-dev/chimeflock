//! Cull fixed scenery with the engine's block frustum test. The client keeps
//! the GPU buffers and the mirror floor that matches world.wgsl.
use super::{Geometry, Mesh, w};
use cf_runtime::cull::{self, Bounds};

// world.wgsl clips fragments below -0.002 in the mirror.
const MIRROR_FLOOR: f32 = -0.003;

/// Fixed scenery. What hangs in reach of the lens is kept apart, so its fade
/// never moves whole walls onto the coverage shader.
pub(super) struct Scenery {
    pub(super) opaque: bool,
    pub(super) standing: Batch,
    pub(super) hanging: Batch,
}

pub(super) struct Batch {
    geometry: Geometry,
    blocks: Vec<Bounds>,
}

pub(super) struct Frustum(cull::Frustum);

impl Frustum {
    pub(super) fn new(matrix: &[f32; 16], reflected: bool) -> Self {
        Self(cull::Frustum::new(
            matrix,
            reflected.then_some(MIRROR_FLOOR),
        ))
    }
}

impl Scenery {
    pub(super) fn new(device: &w::Device, mesh: &Mesh) -> Self {
        let (hanging, standing) = mesh.apart();
        Self {
            opaque: standing.opaque(),
            standing: Batch::new(device, &standing),
            hanging: Batch::new(device, &hanging),
        }
    }
}

impl Batch {
    fn bounds(mesh: &Mesh) -> Vec<Bounds> {
        Bounds::blocks(&mesh.vertices, |vertex| vertex.position)
    }

    fn new(device: &w::Device, mesh: &Mesh) -> Self {
        Self {
            geometry: Geometry::new(device, mesh),
            blocks: Self::bounds(mesh),
        }
    }

    pub(super) fn draw(&self, pass: &mut w::RenderPass<'_>, view: &Frustum) {
        if self.geometry.count() > 0 {
            pass.set_vertex_buffer(0, self.geometry.buffer().slice(..));
            view.0
                .ranges(&self.blocks, self.geometry.count(), |vertices| {
                    pass.draw(vertices, 0..1);
                });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::{Vec3, vec3};

    #[test]
    fn scenery_blocks_follow_the_mesh_positions() {
        let mut mesh = Mesh::default();
        let face = |m: &mut Mesh, x| {
            let a = vec3(x, 0., -1.);
            m.tri(a, a + Vec3::Y, a + Vec3::Z, 0, 0.);
        };
        for i in 0..cull::BLOCK / 3 {
            face(&mut mesh, if i == 0 { -2. } else { 4. });
        }
        face(&mut mesh, 7.);
        let blocks = Batch::bounds(&mesh);
        assert_eq!(blocks.len(), 2);
        assert_eq!(blocks[0].low, vec3(-2., 0., -1.));
        assert_eq!(blocks[0].high, vec3(4., 1., 0.));
        assert_eq!(blocks[1].low.x, 7.);
    }

    #[test]
    fn a_banking_view_its_mirror_and_the_shadow_keep_every_projected_point() {
        use super::super::View;
        let view = View {
            eye: vec3(7., 3., -12.),
            aim: vec3(-3., 2., 4.),
            fov: 0.95,
            aspect: 1.6,
        };
        let sun = glam::camera::rh::proj::directx::orthographic(-42., 42., -42., 42., 0.5, 162.)
            * glam::camera::rh::view::look_at_mat4(
                vec3(-0.54, 0.89, -0.28) * 72.,
                Vec3::ZERO,
                Vec3::Y,
            );
        for (matrix, reflected) in [
            (view.matrix(), false),
            (view.reflected().matrix(), true),
            (sun, false),
        ] {
            let frustum = Frustum::new(&matrix.to_cols_array(), reflected);
            let mut kept = 0;
            let mut skipped = 0;
            for x in -10..=10 {
                for z in -10..=10 {
                    let p = vec3(x as f32 * 6., 1.5, z as f32 * 6.);
                    let clip = matrix * p.extend(1.);
                    let extent = clip.x.abs().max(clip.y.abs());
                    let visible = frustum.0.visible(&Bounds { low: p, high: p });
                    if extent <= clip.w {
                        assert!(visible, "{p:?} in {clip:?}");
                        kept += 1;
                    } else if extent > clip.w + 0.01 {
                        assert!(!visible, "{p:?} beyond {clip:?}");
                        skipped += 1;
                    }
                }
            }
            assert!(kept > 10 && skipped > 10);
        }
        // The bounds straddle the lens. Let the rasterizer clip the near plane.
        let at_eye = Bounds {
            low: view.eye - 0.2,
            high: view.eye + 0.2,
        };
        assert!(
            Frustum::new(&view.matrix().to_cols_array(), false)
                .0
                .visible(&at_eye)
        );
    }

    #[test]
    fn only_the_mirror_skips_scenery_below_the_clipped_water() {
        let projection = glam::Mat4::IDENTITY.to_cols_array();
        let under = |y: f32| Bounds {
            low: vec3(-0.1, y - 0.1, -0.6),
            high: vec3(0.1, y + 0.1, -0.4),
        };
        assert!(Frustum::new(&projection, false).0.visible(&under(-0.2)));
        assert!(!Frustum::new(&projection, true).0.visible(&under(-0.2)));
        assert!(Frustum::new(&projection, true).0.visible(&under(-0.101)));
    }
}
