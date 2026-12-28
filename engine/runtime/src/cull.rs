//! Cull fixed geometry in contiguous blocks of triangles. Adjacent visible
//! blocks share a draw and the surviving triangles keep their original order.
//! The host owns the vertex format, so blocks read positions through a closure.
use glam::{Mat4, Vec3, Vec4};
use std::ops::Range;

/// Vertices in one culling block: 256 whole triangles.
pub const BLOCK: usize = 256 * 3;

/// Axis-aligned bounds of one block.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub low: Vec3,
    pub high: Vec3,
}

impl Bounds {
    /// Bounds of each run of [`BLOCK`] vertices. The last block may be partial.
    pub fn blocks<V>(vertices: &[V], position: impl Fn(&V) -> [f32; 3]) -> Vec<Self> {
        vertices
            .chunks(BLOCK)
            .map(|batch| {
                let mut low = Vec3::splat(f32::INFINITY);
                let mut high = Vec3::splat(f32::NEG_INFINITY);
                for vertex in batch {
                    let point = Vec3::from_array(position(vertex));
                    low = low.min(point);
                    high = high.max(point);
                }
                Self { low, high }
            })
            .collect()
    }
}

/// The four side planes of a view-projection matrix. A view reflected in a
/// horizontal plane can also skip blocks that lie wholly below a floor.
pub struct Frustum {
    sides: [Vec4; 4],
    floor: Option<f32>,
}

impl Frustum {
    /// `matrix` is column-major. `floor` is the lowest height a mirrored view
    /// still draws, including any margin the host's clip plane needs.
    pub fn new(matrix: &[f32; 16], floor: Option<f32>) -> Self {
        let m = Mat4::from_cols_array(matrix);
        let (x, y, w) = (m.row(0), m.row(1), m.row(3));
        Self {
            sides: [w + x, w - x, w + y, w - y],
            floor,
        }
    }

    pub fn visible(&self, b: &Bounds) -> bool {
        if let Some(floor) = self.floor
            && b.high.y < floor
        {
            return false;
        }
        // For each clip plane test the corner furthest inside it. Leave
        // near/far clipping to the GPU and a small margin for rounding.
        self.sides.iter().all(|plane| {
            let n = plane.truncate();
            let corner = Vec3::select(n.cmpge(Vec3::ZERO), b.high, b.low);
            n.dot(corner) + plane.w >= -0.005
        })
    }

    /// Call `draw` once for each run of visible blocks. `count` is the total
    /// number of vertices, so a partial last block ends at the real tail.
    pub fn ranges(&self, blocks: &[Bounds], count: u32, mut draw: impl FnMut(Range<u32>)) {
        let mut start = None;
        for (index, block) in blocks.iter().enumerate() {
            let first = (index * BLOCK) as u32;
            if self.visible(block) {
                start.get_or_insert(first);
            } else if let Some(from) = start.take() {
                draw(from..first);
            }
        }
        if let Some(from) = start {
            draw(from..count);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec3;

    fn at(x: f32, y: f32) -> Bounds {
        let center = vec3(x, y, -0.5);
        Bounds {
            low: center - 0.1,
            high: center + 0.1,
        }
    }

    #[test]
    fn a_triangle_at_either_end_can_keep_the_entire_batch_in_view() {
        let mut positions = Vec::new();
        let mut face = |x| {
            let a = vec3(x, 0., -1.);
            positions.extend([a, a + Vec3::Y, a + Vec3::Z].map(|v| v.to_array()));
        };
        for i in 0..BLOCK / 3 {
            face(if i == 0 { -2. } else { 4. });
        }
        face(7.);
        let blocks = Bounds::blocks(&positions, |p| *p);
        assert_eq!(blocks.len(), 2);
        assert_eq!(blocks[0].low, vec3(-2., 0., -1.));
        assert_eq!(blocks[0].high, vec3(4., 1., 0.));
        assert_eq!(blocks[1].low.x, 7.);
        let view = Frustum::new(&Mat4::IDENTITY.to_cols_array(), None);
        assert!(view.visible(&blocks[0]));
        assert!(!view.visible(&blocks[1]));
    }

    #[test]
    fn only_wholly_hidden_blocks_split_a_run_including_a_partial_tail() {
        let view = Frustum::new(&Mat4::IDENTITY.to_cols_array(), None);
        let blocks = [
            at(-2., 0.),
            at(-1.09, 0.),
            at(1.09, 0.),
            at(0., 2.),
            at(0., 0.),
        ];
        let step = BLOCK as u32;
        let mut runs = Vec::new();
        view.ranges(&blocks, 4 * step + 3, |r| runs.push(r));
        assert_eq!(runs, [step..3 * step, 4 * step..4 * step + 3]);
    }

    #[test]
    fn only_the_mirror_can_skip_entirely_submerged_scenery() {
        let projection = Mat4::IDENTITY.to_cols_array();
        let eye = Frustum::new(&projection, None);
        let mirror = Frustum::new(&projection, Some(-0.003));
        assert!(eye.visible(&at(0., -0.2)));
        assert!(!mirror.visible(&at(0., -0.2)));
        assert!(mirror.visible(&at(0., -0.101)));
        assert!(mirror.visible(&at(0., 0.1)));
    }
}
