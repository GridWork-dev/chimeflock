//! Flat-shaded world geometry. Distinct normals preserve the planes of the print.
//! The engine builds the faces. The client owns the vertex list, maps colors
//! to ink materials and tags faces for the camera fade.
use super::ink::Material;
use cf_runtime::mesh::{self, Style};
use glam::{Quat, Vec3};

pub(super) use cf_runtime::mesh::Vertex;

/// Only physical hoops receive the broad through-camera fade. A gold
/// glint can use the same alphabet and still remain on the bell.
/// world.wgsl::paint reads the tag from the last impression byte.
#[repr(u8)]
#[derive(Clone, Copy, Default)]
pub(super) enum Sight {
    #[default]
    Fixed = 0,
    /// A lantern the lens can pass through. It fades close to the eye and
    /// nowhere else, even between the lens and the mask.
    Hanging = 32,
    Scenery = 64,
    Guardian = 128,
    Hoop = 192,
    Player = 255,
}

impl From<Sight> for u8 {
    fn from(sight: Sight) -> Self {
        sight as u8
    }
}

pub(super) struct Ink;

impl Style for Ink {
    type Material = Material;
    type Sight = Sight;

    fn material(material: Material, [r, g, b]: [u8; 3]) -> u8 {
        let material = match material {
            Material::Feather | Material::Bronze if r > 100 && r > g.saturating_mul(2) => {
                Material::Silk
            }
            Material::Feather | Material::Bronze if r > 175 && g > 160 && b > 140 => {
                Material::Porcelain
            }
            Material::Feather if r > 170 && g > 105 => Material::Bronze,
            Material::Bronze if r < 80 && g < 95 => Material::Feather,
            m => m,
        };
        material as u8
    }

    // Mesh::pen passes Player for the dancer's own body.
    fn sight(sight: Sight, glow: f32) -> Sight {
        if glow < -1. { Sight::Fixed } else { sight }
    }
}

/// One flat ink mark per instance. Share normal, pigment and impression
/// across the three corners instead of streaming three complete vertices.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub(super) struct Mark {
    pub corners: [[f32; 3]; 3],
    normal: [f32; 3],
    color: [u8; 4],
    glow: f32,
    glyph: [u8; 4],
}
impl Mark {
    pub const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: size_of::<Self>() as u64,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &wgpu::vertex_attr_array![0=>Float32x3,1=>Float32x3,2=>Float32x3,3=>Float32x3,4=>Unorm8x4,5=>Float32,6=>Uint8x4],
    };
}

#[derive(Default)]
pub(super) struct Mesh {
    pub vertices: Vec<Vertex>,
    pub marks: Vec<Mark>,
    pub material: Material,
    pub player: bool,
    sight: Sight,
    casters: Option<u32>,
}
// GPU geometry uploads the vertex list as it stands.
impl AsRef<[Vertex]> for Mesh {
    fn as_ref(&self) -> &[Vertex] {
        &self.vertices
    }
}
impl Mesh {
    // The first night peaks around 32k moving triangles and the closing
    // dance around 41k with the heaviest flock and costume. Size both sides
    // of the upload for that square before flight begins. Larger scenes
    // still grow on demand. Static scenery uses the default mesh.
    const MOVING_VERTICES: usize = 42 * 1024 * 3;
    pub const MOVING_BYTES: usize = Self::MOVING_VERTICES * size_of::<Vertex>();

    /// A single tagged face needs camera clearance even in a baked district.
    pub fn opaque(&self) -> bool {
        mesh::opaque::<Ink>(&self.vertices)
    }

    pub fn moving() -> Self {
        Self {
            vertices: Vec::with_capacity(Self::MOVING_VERTICES),
            marks: Vec::with_capacity(2048),
            ..Self::default()
        }
    }

    fn tag(&mut self, sight: Sight, draw: impl FnOnce(&mut Self)) {
        let previous = std::mem::replace(&mut self.sight, sight);
        draw(self);
        self.sight = previous;
    }

    pub fn guardian(&mut self, draw: impl FnOnce(&mut Self)) {
        self.tag(Sight::Guardian, draw);
    }

    pub fn hanging(&mut self, draw: impl FnOnce(&mut Self)) {
        self.tag(Sight::Hanging, draw);
    }

    /// What hangs within reach of the lens, and everything else.
    pub fn apart(&self) -> (Self, Self) {
        let mut parts = (Self::default(), Self::default());
        for face in self.vertices.chunks_exact(3) {
            let hangs = face[0].impression[3] == Sight::Hanging as u8;
            let part = if hangs { &mut parts.0 } else { &mut parts.1 };
            part.vertices.extend_from_slice(face);
        }
        parts
    }

    pub fn scenery(&mut self, draw: impl FnOnce(&mut Self)) {
        self.tag(Sight::Scenery, draw);
    }

    pub fn hoop(&mut self, draw: impl FnOnce(&mut Self)) {
        self.tag(Sight::Hoop, draw);
    }

    /// The dynamic mesh streams once. Keep wake marks, altitude glints and
    /// rain visible in the lens and mirror without stamping moon shadows.
    pub fn finish_casters(&mut self) {
        self.casters = Some(self.vertices.len() as u32);
    }

    pub fn shadow_count(&self) -> u32 {
        let all = self.vertices.len() as u32;
        self.casters.unwrap_or(all).min(all)
    }

    // Faces go through the engine builder. Keep these forwarders thin.
    fn pen(&mut self) -> mesh::Builder<'_, Ink> {
        mesh::Builder {
            vertices: &mut self.vertices,
            material: self.material,
            // The player's own body takes the broad fade over any other tag.
            sight: if super::ink::wet(self.material as u8) {
                Sight::Fixed
            } else if self.player {
                Sight::Player
            } else {
                self.sight
            },
        }
    }
    pub fn mark(&mut self, [a, b, c]: [Vec3; 3], color: u32, glow: f32, glyph: [u8; 4]) {
        let normal = (b - a).cross(c - a).normalize_or_zero();
        if normal == Vec3::ZERO {
            return;
        }
        let [_, r, g, blue] = color.to_be_bytes();
        self.marks.push(Mark {
            corners: [a, b, c].map(|p| p.to_array()),
            normal: normal.to_array(),
            color: [r, g, blue, Ink::material(self.material, [r, g, blue])],
            glow,
            glyph,
        });
    }
    pub fn loose_letter(&mut self, [a, b, c, d]: [Vec3; 4], color: u32, glow: f32, code: u8) {
        self.mark([a, b, c], color, glow, [code, 0, 0, 0]);
        self.mark([a, c, d], color, glow, [code, 1, 0, 0]);
    }
    pub fn streak(&mut self, a: Vec3, b: Vec3, c: Vec3, color: u32, glow: f32) {
        self.mark([a, b, c], color, glow, [0; 4]);
    }
    pub fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, color: u32, glow: f32) {
        self.pen().tri(a, b, c, color, glow);
    }
    pub fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, color: u32, glow: f32) {
        self.pen().quad(a, b, c, d, color, glow);
    }
    pub fn letter(&mut self, corners: [Vec3; 4], color: u32, glow: f32, code: u8, span: [u8; 2]) {
        self.pen().letter(corners, color, glow, code, span);
    }
    pub fn block(&mut self, center: Vec3, size: Vec3, color: u32, glow: f32) {
        self.pen().block(center, size, color, glow);
    }
    pub fn oriented(&mut self, center: Vec3, size: Vec3, rot: Quat, color: u32, glow: f32) {
        self.pen().oriented(center, size, rot, color, glow);
    }
    pub fn beam(&mut self, a: Vec3, b: Vec3, radius: f32, color: u32, glow: f32) {
        self.pen().beam(a, b, radius, color, glow);
    }
    #[allow(clippy::too_many_arguments)]
    pub fn tube(
        &mut self,
        a: Vec3,
        b: Vec3,
        ra: f32,
        rb: f32,
        sides: usize,
        color: u32,
        glow: f32,
    ) {
        self.pen().tube(a, b, ra, rb, sides, color, glow);
    }
    #[allow(clippy::too_many_arguments)]
    pub fn band(
        &mut self,
        a: Vec3,
        b: Vec3,
        ra: f32,
        rb: f32,
        sides: usize,
        color: u32,
        glow: f32,
        sequence: &[u8],
    ) {
        self.pen().band(a, b, ra, rb, sides, color, glow, sequence);
    }
    pub fn oval(
        &mut self,
        center: Vec3,
        radii: Vec3,
        longitude: usize,
        latitude: usize,
        color: u32,
        glow: f32,
    ) {
        self.pen()
            .oval(center, radii, longitude, latitude, color, glow);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_single_fading_face_keeps_the_whole_batch_on_the_cutout_path() {
        use crate::flight::{court, districts};
        use cf_gameplay::flight::journey::Place;
        // The rail lanterns fade apart from the walls behind them.
        let (hanging, walls) = court::build().apart();
        assert!(walls.opaque() && !hanging.vertices.is_empty());
        for place in districts::SETS {
            assert_eq!(
                districts::bake(place).apart().1.opaque(),
                matches!(place, None | Some(Place::Square)),
                "{place:?}"
            );
        }
        let mut m = Mesh::default();
        let face = |m: &mut Mesh| m.tri(Vec3::ZERO, Vec3::X, Vec3::Y, 0, 0.);
        face(&mut m);
        assert!(m.opaque());
        m.guardian(face);
        face(&mut m);
        assert!(!m.opaque());
    }

    /// A bright face with no fade of its own fills the screen when the lens
    /// swings through it.
    #[test]
    fn nothing_bright_stands_in_reach_of_the_lens_without_a_fade() {
        use crate::flight::{camera::MASK_RADIUS, court, districts};
        use cf_gameplay::flight::{HALF_DEPTH, HALF_WIDTH, layout};
        let city = court::build();
        // As near to a wall as the camera ever comes.
        let bound = Vec3::new(HALF_WIDTH, f32::MAX, HALF_DEPTH) - MASK_RADIUS;
        for place in districts::SETS {
            let solids = districts::court_of(place, &layout::EMBEDDED).solids;
            let shut = |p: Vec3| {
                solids.iter().any(|s| {
                    let level = p.y > s.min.y - MASK_RADIUS && p.y < s.max.y + MASK_RADIUS;
                    level && s.over(p, MASK_RADIUS)
                })
            };
            let set = districts::bake(place);
            let mut hung = 0;
            for face in city
                .vertices
                .chunks_exact(3)
                .chain(set.vertices.chunks_exact(3))
            {
                hung += usize::from(face[0].impression[3] == Sight::Hanging as u8);
                let fades = face[0].impression[3] != Sight::Fixed as u8;
                if face[0].glow < 1. || fades {
                    continue;
                }
                for at in face.iter().map(|v| Vec3::from(v.position)) {
                    let out = at.y < MASK_RADIUS || at.abs().cmpgt(bound).any();
                    assert!(out || shut(at), "{place:?}: a bright face at {at}");
                }
            }
            assert!(hung > 0, "{place:?}");
        }
    }

    #[test]
    fn only_the_idle_and_active_ox_receive_the_guardian_tag() {
        use super::super::guardian;
        use cf_gameplay::flight::{OX, drill::Drill};

        let mut m = Mesh::default();
        m.tri(Vec3::ZERO, Vec3::X, Vec3::Y, 0, 0.);
        let first = m.vertices.len();
        guardian::draw(&mut m, OX, 0.);
        let second = m.vertices.len();
        guardian::practice(&mut m, 0.5, &Drill::default(), None, false);
        let end = m.vertices.len();
        m.tri(Vec3::ZERO, Vec3::X, Vec3::Y, 0, 0.);
        assert!(second > first && end > second);
        assert!(m.vertices[..first].iter().all(|v| v.impression[3] == 0));
        assert!(
            m.vertices[first..end]
                .iter()
                .all(|v| v.impression[3] == 128)
        );
        assert!(m.vertices[first..end].iter().any(|v| v.impression[2] != 0));
        assert!(m.vertices[end..].iter().all(|v| v.impression[3] == 0));
    }

    #[test]
    fn weather_is_after_the_last_shadow_and_only_real_hoops_fade_broadly() {
        use crate::flight::{pageant, scene, session::Session};
        let mut m = Mesh::moving();
        let mut s = Session::default();
        let (p, v) = s.advance(0.05, 1.6, |_, _, _| {});
        scene::animate(&mut m, s.world(), p, v);
        let solid = m.shadow_count() as usize;
        let drops = &m.marks;
        assert!(drops.len() > 200 && drops.iter().any(|v| v.color[3] == Material::Rain as u8));
        assert!(drops.iter().all(|v| v.color[3] != Material::Timber as u8));
        assert!(
            m.vertices[..solid]
                .iter()
                .any(|v| v.impression[3] == Sight::Hoop as u8)
        );
        s.options.effects.particles = false;
        scene::animate(&mut m, s.world(), p, v);
        assert_eq!(m.shadow_count() as usize, m.vertices.len());
        assert!(m.marks.is_empty());
        m.vertices.clear();
        pageant::float(&mut m, Vec3::ZERO, 0.2);
        assert!(
            m.vertices
                .iter()
                .any(|v| v.color[3] == Material::Chime as u8)
        );
        assert!(
            m.vertices
                .iter()
                .all(|v| v.impression[3] == Sight::Scenery as u8)
        );
    }

    #[test]
    fn only_a_real_stop_returns_jade_to_the_sleeves_with_the_hud_and_particles_off() {
        use crate::flight::{rehearsal::return_line, scene, session::Session};
        use cf_gameplay::flight::HZ;
        for bank in [false, true] {
            let mut m = Mesh::moving();
            let mut s = Session::default();
            s.options.effects.particles = false;
            s.options.steady = true;
            s.hidden = true;
            for tick in 0..920 {
                return_line(&mut s, tick, bank);
                let (p, v) = s.advance(1. / f64::from(HZ), 1.6, |_, _, _| {});
                if ![826, 841, 919].contains(&tick) {
                    continue;
                }
                scene::animate(&mut m, s.world(), p, v);
                let jade = m.vertices[m.shadow_count() as usize..]
                    .iter()
                    .filter(|v| v.color[..3] == [0x86, 0xff, 0xe7])
                    .count();
                assert_eq!(
                    jade > 12,
                    bank && tick == 841,
                    "bank={bank}, tick {tick}, jade {jade}"
                );
            }
        }
    }

    #[test]
    fn the_player_and_fixed_glow_override_the_current_tag() {
        let face = |m: &mut Mesh, glow| m.tri(Vec3::ZERO, Vec3::X, Vec3::Y, 0xe13815, glow);
        let mut m = Mesh {
            player: true,
            ..Default::default()
        };
        m.hoop(|m| {
            face(m, 0.2);
            face(m, -2.);
        });
        m.player = false;
        m.hoop(|m| face(m, 0.2));
        face(&mut m, 0.2);
        let tags: Vec<_> = m.vertices.chunks(3).map(|t| t[0].impression[3]).collect();
        assert_eq!(tags, [255, 0, 192, 0]);
    }
}
