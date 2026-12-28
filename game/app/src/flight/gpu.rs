//! Metal render passes shared by the interactive app and offline frame captures.
#[cfg(feature = "dev-viewer")]
mod proof;
mod timing;
mod visibility;
pub(super) use timing::Pass;
#[cfg(feature = "dev-viewer")]
pub(super) use timing::PassTimes;
use visibility::{Frustum, Scenery};

use super::districts;
use super::{
    Result,
    camera::View,
    hud::{Hud, Ink},
    mesh::{Mark, Mesh, Vertex},
    scene::{Accent, World},
};
use bytemuck::{Pod, Zeroable};
use cf_gameplay::flight::{Pose, journey::Place};
#[cfg(feature = "dev-viewer")]
use cf_runtime::gpu::begin;
pub(super) use cf_runtime::gpu::{Metal, texture};
use cf_runtime::{
    bloom::{Bloom, Glow},
    gpu::{self, Geometry, begin_timed, bindings, shader, stage, target},
    print::{Page, Press, PrintStyle},
};
use glam::{Vec3, vec3};
use wgpu as w;
const HDR: w::TextureFormat = w::TextureFormat::Rgba16Float;
const Z: w::TextureFormat = w::TextureFormat::Depth32Float;
#[cfg(any(feature = "dev-viewer", test))]
pub const CAPTURE: w::TextureFormat = cf_runtime::readback::FORMAT;
const MARK_BYTES: usize = 2048 * size_of::<Mark>();
pub(super) const UPLOAD_BYTES: u64 =
    (Mesh::MOVING_BYTES + MARK_BYTES + Hud::RESERVED_BYTES + 2 * size_of::<Scene>()) as u64;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Scene {
    view: [f32; 16],
    light: [f32; 16],
    eye_time: [f32; 4],
    actor: [f32; 4],
    origin: [f32; 4],
    plane: [f32; 4],
    details: [f32; 4],
    accent: Accent,
    studio: [f32; 4],
    response: [f32; 4],
    wash: [f32; 4],
    lamps: Lamps,
    surfaces: [[u32; 4]; super::ink::SURFACES.len()],
}
#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Lamps {
    positions: [[f32; 4]; 3],
    colours: [[f32; 4]; 3],
    spacing: [f32; 4],
}
impl From<cf_gameplay::flight::layout::Lighting> for Lamps {
    fn from(l: cf_gameplay::flight::layout::Lighting) -> Self {
        Self {
            positions: std::array::from_fn(|i| {
                Vec3::from(l.positions[i]).extend(l.radius[i]).to_array()
            }),
            colours: l.colours.map(|c| Vec3::from(c).extend(0.).to_array()),
            spacing: Vec3::from(l.spacing).extend(f32::from(l.count)).to_array(),
        }
    }
}

impl Scene {
    fn new(v: View, frame: &Frame, w: u32, h: u32, mirror: bool) -> Self {
        let (p, time, light) = (frame.pose, frame.clock, frame.effects);
        let [red, green, blue] = frame.lighting.horizon;
        let matrix = v.matrix();
        let sun = glam::camera::rh::proj::directx::orthographic(-42., 42., -42., 42., 0.5, 162.)
            * glam::camera::rh::view::look_at_mat4(
                vec3(-0.54, 0.89, -0.28) * 72.,
                Vec3::ZERO,
                Vec3::Y,
            );
        Self {
            view: matrix.to_cols_array(),
            light: sun.to_cols_array(),
            eye_time: v.eye.extend(time).to_array(),
            actor: p.feet.extend(p.landing).to_array(),
            origin: frame.ox.extend(f32::from(light.rim)).to_array(),
            details: [
                f32::from(light.inspection),
                f32::from(light.particles),
                1.60 - 0.58 * p.scatter,
                f32::from(frame.title),
            ],
            accent: frame.accent,
            studio: frame.study.tuning.light(),
            response: [frame.recall, red, green, blue],
            wash: frame.lighting.wash,
            lamps: frame.lighting.into(),
            surfaces: super::ink::SURFACES,
            plane: [
                w as f32,
                h as f32,
                u8::from(mirror) as f32,
                f32::from(light.reflections),
            ],
        }
    }
}
#[derive(Clone, Copy)]
enum Draw {
    Sky,
    Solid,
    Moving,
    Shadow,
    Marks,
    Interface,
}

fn pipeline(
    d: &w::Device,
    shader: &w::ShaderModule,
    draw: Draw,
    format: w::TextureFormat,
) -> w::RenderPipeline {
    let (vs, fs) = match draw {
        Draw::Sky => ("backdrop", Some("sky")),
        Draw::Solid => ("shape", Some("opaque")),
        Draw::Moving => ("shape", Some("paint")),
        Draw::Shadow => ("caster", None),
        Draw::Marks => ("mark", Some("paint")),
        Draw::Interface => ("ink", Some("letter")),
    };
    let hud = matches!(draw, Draw::Interface);
    let geometry = !matches!(draw, Draw::Sky | Draw::Interface);
    gpu::pipeline(
        d,
        gpu::Program {
            shader,
            vertex: vs,
            fragment: fs,
            buffers: if matches!(draw, Draw::Marks) {
                &[Some(Mark::LAYOUT)]
            } else if geometry {
                &[Some(Vertex::LAYOUT)]
            } else if hud {
                &[Some(Ink::LAYOUT)]
            } else {
                &[]
            },
            format,
            blend: hud.then_some(w::BlendState::ALPHA_BLENDING),
            depth: (!hud).then_some(w::DepthStencilState {
                format: Z,
                depth_write_enabled: Some(geometry),
                depth_compare: Some(w::CompareFunction::LessEqual),
                stencil: Default::default(),
                bias: if fs.is_none() {
                    w::DepthBiasState {
                        constant: 2,
                        slope_scale: 1.5,
                        clamp: 0.,
                    }
                } else {
                    Default::default()
                },
            }),
        },
    )
}
struct Programs {
    opaque: w::RenderPipeline,
    world: w::RenderPipeline,
    marks: w::RenderPipeline,
    sky: w::RenderPipeline,
    shadow: w::RenderPipeline,
    bloom: Bloom,
    finish: Press,
    styles: Vec<PrintStyle>,
    ui: w::RenderPipeline,
    filter: w::Sampler,
    compare: w::Sampler,
}
impl Programs {
    fn new(gpu: &Metal, format: w::TextureFormat) -> Result<Self> {
        let d = &gpu.device;
        let fonts = std::path::Path::new("/System/Library/Fonts");
        let bytes = std::fs::read(fonts.join("Menlo.ttc"))
            .or_else(|_| std::fs::read(fonts.join("Monaco.ttf")))
            .or_else(|_| std::fs::read(fonts.join("Courier.ttc")))?;
        let font =
            ttf_parser::Face::parse(&bytes, 0).map_err(|_| "Unable to read the monospaced font")?;
        let world = [cf_runtime::scatter::WGSL, include_str!("world.wgsl")].concat();
        let mesh = shader(d, "Ox and city", world);
        let overlay = shader(d, "Lettering", cf_runtime::glyphs::SHADER);
        Ok(Self {
            sky: pipeline(d, &mesh, Draw::Sky, HDR),
            opaque: pipeline(d, &mesh, Draw::Solid, HDR),
            world: pipeline(d, &mesh, Draw::Moving, HDR),
            marks: pipeline(d, &mesh, Draw::Marks, HDR),
            shadow: pipeline(d, &mesh, Draw::Shadow, HDR),
            bloom: Bloom::new(d, HDR),
            #[cfg(feature = "dev-viewer")]
            styles: (1..super::study::NAMES.len())
                .map(|idx| PrintStyle::new(super::study::alphabet(idx)))
                .collect::<std::result::Result<_, _>>()?,
            #[cfg(not(feature = "dev-viewer"))]
            styles: Vec::new(),
            finish: Press::new(d, &gpu.queue, format, &font, super::study::illuminated())?,
            ui: pipeline(d, &overlay, Draw::Interface, format),
            filter: d.create_sampler(&w::SamplerDescriptor {
                mag_filter: w::FilterMode::Linear,
                min_filter: w::FilterMode::Linear,
                ..Default::default()
            }),
            compare: d.create_sampler(&w::SamplerDescriptor {
                mag_filter: w::FilterMode::Linear,
                min_filter: w::FilterMode::Linear,
                compare: Some(w::CompareFunction::LessEqual),
                ..Default::default()
            }),
        })
    }
}
struct Layer {
    color: w::TextureView,
    depth: w::TextureView,
    scene: w::Buffer,
    opaque: w::BindGroup,
    world: w::BindGroup,
    marks: w::BindGroup,
    sky: w::BindGroup,
}
impl Layer {
    fn new(
        d: &w::Device,
        p: &Programs,
        w: u32,
        h: u32,
        shadow: &w::TextureView,
        reflection: &w::TextureView,
        mirror: bool,
    ) -> Self {
        let color = target(d, "Lantern light", w, h, HDR);
        // Only the mirror finishes all its marks within one pass.
        let depth = texture(
            d,
            "Court depth",
            w,
            h,
            Z,
            w::TextureUsages::RENDER_ATTACHMENT
                | if mirror {
                    w::TextureUsages::TRANSIENT_ATTACHMENT
                } else {
                    w::TextureUsages::empty()
                },
        )
        .create_view(&Default::default());
        let scene = d.create_buffer(&w::BufferDescriptor {
            label: Some("camera"),
            size: size_of::<Scene>() as u64,
            usage: w::BufferUsages::UNIFORM | w::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let surface = |program| {
            bindings(
                d,
                program,
                &[
                    scene.as_entire_binding(),
                    w::BindingResource::TextureView(shadow),
                    w::BindingResource::Sampler(&p.compare),
                    w::BindingResource::TextureView(reflection),
                    w::BindingResource::Sampler(&p.filter),
                    w::BindingResource::TextureView(p.finish.atlas()),
                ],
            )
        };
        let opaque = surface(&p.opaque);
        let world = surface(&p.world);
        let marks = surface(&p.marks);
        let sky = bindings(d, &p.sky, &[scene.as_entire_binding()]);
        Self {
            color,
            depth,
            scene,
            opaque,
            world,
            marks,
            sky,
        }
    }
}
struct Targets {
    width: u32,
    height: u32,
    lit: Layer,
    mirror: Layer,
    shadow: w::TextureView,
    shadow_group: w::BindGroup,
    glow: Glow,
    pages: Vec<[Page; 2]>,
}
impl Targets {
    fn new(d: &w::Device, p: &Programs, width: u32, height: u32) -> Self {
        let width = width.max(4);
        let height = height.max(4);
        let shadow = target(d, "Moon shadows", 2048, 2048, Z);
        let dummy = target(d, "No recursion", 1, 1, HDR);
        let mirror = Layer::new(d, p, width / 2, height / 2, &shadow, &dummy, true);
        let lit = Layer::new(d, p, width, height, &shadow, &mirror.color, false);
        let shadow_group = bindings(d, &p.shadow, &[lit.scene.as_entire_binding()]);
        let glow = p.bloom.bind(d, &lit.color, [width, height]);
        let mut pages = vec![[
            p.finish.bind(d, &lit.color, &dummy),
            p.finish.bind(d, &lit.color, glow.view()),
        ]];
        for style in &p.styles {
            let bind = |view| p.finish.variant(d, &lit.color, view, style);
            pages.push([bind(&dummy), bind(glow.view())]);
        }
        Self {
            width,
            height,
            lit,
            mirror,
            shadow,
            shadow_group,
            glow,
            pages,
        }
    }
}
pub(super) struct Renderer {
    programs: Programs,
    targets: Targets,
    city: Scenery,
    sets: [Scenery; districts::SETS.len()],
    moving: Geometry,
    marks: Geometry,
    caption: Geometry,
    glyphs: w::BindGroup,
    uploads: w::util::StagingBelt,
    probe: timing::Probe,
}
impl Renderer {
    pub fn new(
        gpu: &Metal,
        format: w::TextureFormat,
        width: u32,
        height: u32,
        scenery: &Mesh,
        hud: &Hud,
    ) -> Result<Self> {
        let d = &gpu.device;
        let programs = Programs::new(gpu, format)?;
        let targets = Targets::new(d, &programs, width, height);
        let atlas = hud.texture(gpu);
        let glyphs = bindings(
            d,
            &programs.ui,
            &[
                w::BindingResource::TextureView(&atlas),
                w::BindingResource::Sampler(&programs.filter),
            ],
        );
        Ok(Self {
            programs,
            targets,
            city: Scenery::new(d, scenery),
            sets: districts::SETS.map(|place| Scenery::new(d, &districts::bake(place))),
            marks: Geometry::dynamic(d, MARK_BYTES as u64),
            moving: Geometry::dynamic(d, Mesh::MOVING_BYTES as u64),
            caption: Geometry::dynamic(d, Hud::RESERVED_BYTES as u64),
            glyphs,
            uploads: w::util::StagingBelt::new(d.clone(), UPLOAD_BYTES),
            probe: timing::Probe::default(),
        })
    }
    /// Replace one district's baked scenery, after a layout reload.
    pub fn rebake(
        &mut self,
        gpu: &Metal,
        place: Option<cf_gameplay::flight::journey::Place>,
        mesh: &Mesh,
    ) {
        self.sets[districts::index(place)] = Scenery::new(&gpu.device, mesh);
    }
    #[cfg(feature = "dev-viewer")]
    /// Profiling only. Write a timestamp pair around every pass.
    pub fn time_passes(&mut self, gpu: &Metal, on: bool) -> Result<()> {
        self.probe.time(gpu, on)
    }
    #[cfg(feature = "dev-viewer")]
    /// Profiling only. Blocks until the last submitted frame completes.
    pub fn pass_times(&self, gpu: &Metal) -> Result<Option<PassTimes>> {
        self.probe.read(gpu)
    }
    #[cfg(feature = "dev-viewer")]
    /// Profiling only. Skip the timestamp writes while paused.
    pub fn pause_timing(&mut self, paused: bool) {
        self.probe.paused = paused;
    }
    #[cfg(feature = "dev-viewer")]
    /// Profiling only. Draw just the moving casters into the shadow map.
    pub fn skip_static_shadows(&mut self, skip: bool) {
        self.probe.skip_static_shadows = skip;
    }
    #[cfg(feature = "dev-viewer")]
    pub fn caption_bytes(&self) -> u64 {
        self.caption.buffer().size()
    }
    #[cfg(feature = "dev-viewer")]
    pub fn mark_bytes(&self) -> u64 {
        self.marks.buffer().size()
    }
    #[cfg(feature = "dev-viewer")]
    pub fn moving_bytes(&self) -> u64 {
        self.moving.buffer().size()
    }
    pub fn resize(&mut self, gpu: &Metal, width: u32, height: u32) {
        if width != self.targets.width || height != self.targets.height {
            self.targets = Targets::new(&gpu.device, &self.programs, width, height);
        }
    }
    fn draw_marks(&self, pass: &mut w::RenderPass<'_>, layer: &Layer) {
        if self.marks.count() == 0 {
            return;
        }
        pass.set_pipeline(&self.programs.marks);
        pass.set_bind_group(0, &layer.marks, &[]);
        pass.set_vertex_buffer(0, self.marks.buffer().slice(..));
        pass.draw(0..3, 0..self.marks.count());
    }
    pub fn frame(&mut self, gpu: &Metal, dest: &w::TextureView, frame: Frame<'_>) {
        let set = &self.sets[districts::index(frame.place)];
        let p = &self.programs;
        let t = &self.targets;
        let probe = &self.probe;
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        let uploads = &mut self.uploads;
        self.moving
            .stream(&gpu.device, uploads, &mut encoder, &frame.moving.vertices);
        self.marks
            .stream(&gpu.device, uploads, &mut encoder, &frame.moving.marks);
        self.caption
            .stream(&gpu.device, uploads, &mut encoder, &frame.hud.vertices);
        let lit = Scene::new(frame.camera, &frame, t.width, t.height, false);
        let mirror = frame
            .effects
            .reflections
            .then(|| Scene::new(frame.camera.reflected(), &frame, t.width, t.height, true));
        // Encoder copies execute in order. Even the first shadow draw needs
        // the light matrix from the lit camera block, before either colour pass.
        stage(
            uploads,
            &mut encoder,
            &t.lit.scene,
            bytemuck::bytes_of(&lit),
        );
        if let Some(scene) = &mirror {
            stage(
                uploads,
                &mut encoder,
                &t.mirror.scene,
                bytemuck::bytes_of(scene),
            );
        }
        uploads.finish_and_recall_on_submit(&encoder);
        {
            let mut pass = begin_timed(
                &mut encoder,
                "Shadow",
                None,
                Some((&t.shadow, w::StoreOp::Store)),
                probe.writes(Pass::Shadow),
            );
            pass.set_pipeline(&p.shadow);
            pass.set_bind_group(0, &t.shadow_group, &[]);
            let light = Frustum::new(&lit.light, false);
            if !probe.skip_static_shadows {
                for scenery in [&self.city, set] {
                    scenery.standing.draw(&mut pass, &light);
                    scenery.hanging.draw(&mut pass, &light);
                }
            }
            self.moving
                .draw_first(&mut pass, frame.moving.shadow_count());
        }
        for (layer, scene, reflected) in [
            (&t.mirror, mirror.as_ref(), true),
            (&t.lit, Some(&lit), false),
        ] {
            let Some(scene) = scene else { continue };
            let frustum = Frustum::new(&scene.view, reflected);
            let mut pass = begin_timed(
                &mut encoder,
                "Festival Square",
                Some(&layer.color),
                Some((
                    &layer.depth,
                    if reflected || self.marks.count() == 0 {
                        w::StoreOp::Discard
                    } else {
                        w::StoreOp::Store
                    },
                )),
                probe.writes(if reflected { Pass::Mirror } else { Pass::Lit }),
            );
            // Let Metal reject covered walls before lighting them. The
            // mirror clips at water level, even for otherwise solid walls.
            let opaque = !reflected && self.city.opaque;
            if opaque {
                pass.set_pipeline(&p.opaque);
                pass.set_bind_group(0, &layer.opaque, &[]);
                self.city.standing.draw(&mut pass, &frustum);
                if set.opaque {
                    set.standing.draw(&mut pass, &frustum);
                }
            }
            pass.set_pipeline(&p.world);
            pass.set_bind_group(0, &layer.world, &[]);
            if !opaque {
                self.city.standing.draw(&mut pass, &frustum);
            }
            if !opaque || !set.opaque {
                set.standing.draw(&mut pass, &frustum);
            }
            self.city.hanging.draw(&mut pass, &frustum);
            set.hanging.draw(&mut pass, &frustum);
            self.moving.draw(&mut pass);
            // The reflected marks share the mirror pass and its transient depth.
            if reflected {
                self.draw_marks(&mut pass, layer);
            }
            pass.set_pipeline(&p.sky);
            pass.set_bind_group(0, &layer.sky, &[]);
            pass.draw(0..3, 0..1);
        }
        if self.marks.count() > 0 {
            let mut pass = encoder.begin_render_pass(&w::RenderPassDescriptor {
                label: Some("Loose type and weather"),
                color_attachments: &[Some(w::RenderPassColorAttachment {
                    view: &t.lit.color,
                    depth_slice: None,
                    resolve_target: None,
                    ops: w::Operations {
                        load: w::LoadOp::Load,
                        store: w::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(w::RenderPassDepthStencilAttachment {
                    view: &t.lit.depth,
                    depth_ops: Some(w::Operations {
                        load: w::LoadOp::Load,
                        store: w::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: probe.writes(Pass::Effects),
                ..Default::default()
            });
            self.draw_marks(&mut pass, &t.lit);
        }
        if frame.effects.bloom {
            p.bloom.draw(&mut encoder, &t.glow, |step| {
                probe.writes(Pass::BLOOM[step as usize])
            });
        }
        {
            let mut pass = begin_timed(
                &mut encoder,
                "Print",
                Some(dest),
                None,
                probe.writes(Pass::Print),
            );
            let page = |i: usize| &t.pages[i][usize::from(frame.effects.bloom)];
            #[cfg(feature = "dev-viewer")]
            if frame.study.grid && t.pages.len() == super::study::NAMES.len() {
                let w = dest.texture().width() as f32;
                let h = dest.texture().height() as f32;
                // One pose, one light buffer and one bloom. Six viewport-local
                // print grids, each retaining the full camera aspect ratio.
                for i in 0..6 {
                    let (x, y, k) = super::study::tile(i);
                    pass.set_viewport(x * w, y * h, w * k, h * k, 0., 1.);
                    p.finish.draw(
                        &mut pass,
                        page(i + 1),
                        [(w * k).round() as u32, (h * k).round() as u32],
                    );
                }
                pass.set_viewport(0., 0., w, h, 0., 1.);
            } else {
                p.finish.draw(
                    &mut pass,
                    page(frame.study.pick.min(t.pages.len() - 1)),
                    [dest.texture().width(), dest.texture().height()],
                );
            }
            #[cfg(not(feature = "dev-viewer"))]
            p.finish.draw(
                &mut pass,
                page(0),
                [dest.texture().width(), dest.texture().height()],
            );
            pass.set_pipeline(&p.ui);
            pass.set_bind_group(0, &self.glyphs, &[]);
            self.caption.draw(&mut pass);
        }
        gpu.queue.submit([encoder.finish()]);
    }
}
// Keep the scene budget independent of Retina scaling. The glyph pass and
// the interface still run at the full drawable resolution.
pub(super) fn render_size(width: u32, height: u32) -> (u32, u32) {
    render_size_within(width, height, SCENE_PIXELS)
}
pub(super) const SCENE_PIXELS: f32 = 2_800_000.;
/// The profile varies the scene budget. The game always uses `SCENE_PIXELS`.
pub(super) fn render_size_within(width: u32, height: u32, pixels: f32) -> (u32, u32) {
    let scale = (pixels / (width.max(1) as f32 * height.max(1) as f32))
        .sqrt()
        .min(1.);
    (
        ((width as f32 * scale).round() as u32).max(4),
        ((height as f32 * scale).round() as u32).max(4),
    )
}

pub(super) struct Frame<'a> {
    lighting: cf_gameplay::flight::layout::Lighting,
    pub study: super::study::Study,
    pub place: Option<Place>,
    pub title: bool,
    pub ox: Vec3,
    pub pose: Pose,
    pub camera: View,
    pub moving: &'a Mesh,
    pub hud: &'a Hud,
    pub clock: f32,
    pub effects: Effects,
    pub accent: Accent,
    recall: f32,
}
impl<'a> Frame<'a> {
    pub(super) fn new(
        world: World<'_>,
        pose: Pose,
        camera: View,
        moving: &'a Mesh,
        hud: &'a Hud,
    ) -> Self {
        Self {
            lighting: world
                .place()
                .unwrap_or(Place::Square)
                .lighting(&world.game.layout),
            study: world.study,
            recall: if world.steady || world.game.slipping() || world.title {
                0.
            } else {
                4. * pose.scatter * (1. - pose.scatter)
            },
            place: world.place(),
            title: world.title,
            ox: world.ox(pose.time),
            pose,
            camera,
            moving,
            hud,
            clock: pose.time,
            effects: world.effects,
            accent: world.accent(pose.time),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Effects {
    pub bloom: bool,
    pub reflections: bool,
    pub rim: bool,
    pub particles: bool,
    pub inspection: bool,
}
impl Default for Effects {
    fn default() -> Self {
        Self {
            bloom: true,
            reflections: true,
            rim: true,
            particles: true,
            inspection: false,
        }
    }
}
