//! The Metal device and small wgpu helpers for render passes: textures,
//! shaders, pipelines, bind groups, render passes, the upload belt and
//! vertex buffers that grow on demand. The host owns its frame graph.
use bytemuck::Pod;
use std::borrow::Cow;
use wgpu::{self as w, util::DeviceExt};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// One adapter with its device and queue.
pub struct Metal {
    pub device: w::Device,
    pub queue: w::Queue,
    pub adapter: w::Adapter,
}
impl Metal {
    /// The high-performance adapter with no optional features.
    pub fn connect(instance: &w::Instance, surface: Option<&w::Surface<'_>>) -> Result<Self> {
        Self::open(instance, surface, false)
    }
    /// Profiling only. Adds timestamp queries when the adapter offers them.
    pub fn connect_timed(instance: &w::Instance) -> Result<Self> {
        Self::open(instance, None, true)
    }
    fn open(instance: &w::Instance, surface: Option<&w::Surface<'_>>, timed: bool) -> Result<Self> {
        let adapter = pollster::block_on(instance.request_adapter(&w::RequestAdapterOptions {
            compatible_surface: surface,
            power_preference: w::PowerPreference::HighPerformance,
            ..Default::default()
        }))?;
        let (device, queue) = pollster::block_on(adapter.request_device(&w::DeviceDescriptor {
            label: Some("Runtime device"),
            required_features: features(adapter.features(), timed),
            ..Default::default()
        }))?;
        Ok(Self {
            device,
            queue,
            adapter,
        })
    }
}

/// Only a timed device asks for anything beyond the defaults.
fn features(offered: w::Features, timed: bool) -> w::Features {
    if timed {
        offered & w::Features::TIMESTAMP_QUERY
    } else {
        w::Features::empty()
    }
}

/// A single-level 2D texture.
pub fn texture(
    d: &w::Device,
    label: &str,
    w: u32,
    h: u32,
    format: w::TextureFormat,
    usage: w::TextureUsages,
) -> w::Texture {
    d.create_texture(&w::TextureDescriptor {
        label: Some(label),
        size: w::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: w::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
    })
}

/// A view of a texture that one pass renders and a later pass samples.
pub fn target(
    d: &w::Device,
    label: &str,
    w: u32,
    h: u32,
    format: w::TextureFormat,
) -> w::TextureView {
    texture(
        d,
        label,
        w,
        h,
        format,
        w::TextureUsages::RENDER_ATTACHMENT | w::TextureUsages::TEXTURE_BINDING,
    )
    .create_view(&Default::default())
}

pub fn shader(
    device: &w::Device,
    label: &str,
    code: impl Into<Cow<'static, str>>,
) -> w::ShaderModule {
    device.create_shader_module(w::ShaderModuleDescriptor {
        label: Some(label),
        source: w::ShaderSource::Wgsl(code.into()),
    })
}

/// One render pipeline with a single color target. The bind group layout
/// comes from the shader. The pipeline label is the fragment entry point,
/// or the vertex entry point for a depth-only program.
pub struct Program<'a> {
    pub shader: &'a w::ShaderModule,
    pub vertex: &'a str,
    /// `None` writes depth only.
    pub fragment: Option<&'a str>,
    pub buffers: &'a [Option<w::VertexBufferLayout<'a>>],
    pub format: w::TextureFormat,
    pub blend: Option<w::BlendState>,
    pub depth: Option<w::DepthStencilState>,
}

pub fn pipeline(d: &w::Device, program: Program<'_>) -> w::RenderPipeline {
    let targets = [Some(w::ColorTargetState {
        format: program.format,
        blend: program.blend,
        write_mask: w::ColorWrites::ALL,
    })];
    d.create_render_pipeline(&w::RenderPipelineDescriptor {
        label: Some(program.fragment.unwrap_or(program.vertex)),
        layout: None,
        vertex: w::VertexState {
            module: program.shader,
            entry_point: Some(program.vertex),
            compilation_options: Default::default(),
            buffers: program.buffers,
        },
        primitive: w::PrimitiveState::default(),
        multisample: Default::default(),
        depth_stencil: program.depth,
        fragment: program.fragment.map(|name| w::FragmentState {
            module: program.shader,
            entry_point: Some(name),
            compilation_options: Default::default(),
            targets: &targets,
        }),
        cache: None,
        multiview_mask: None,
    })
}

/// Bind `inputs` in order to group 0 of `pipeline`.
pub fn bindings(
    d: &w::Device,
    pipeline: &w::RenderPipeline,
    inputs: &[w::BindingResource<'_>],
) -> w::BindGroup {
    let entries: Vec<_> = inputs
        .iter()
        .enumerate()
        .map(|(i, r)| w::BindGroupEntry {
            binding: i as u32,
            resource: r.clone(),
        })
        .collect();
    d.create_bind_group(&w::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &entries,
    })
}

/// A pass that clears its color target to black and its depth to 1.
pub fn begin<'a>(
    encoder: &'a mut w::CommandEncoder,
    label: &str,
    color: Option<&w::TextureView>,
    depth: Option<(&w::TextureView, w::StoreOp)>,
) -> w::RenderPass<'a> {
    begin_timed(encoder, label, color, depth, None)
}

/// [`begin`] with optional timestamp writes for profiling.
pub fn begin_timed<'a>(
    encoder: &'a mut w::CommandEncoder,
    label: &str,
    color: Option<&w::TextureView>,
    depth: Option<(&w::TextureView, w::StoreOp)>,
    timestamp_writes: Option<w::RenderPassTimestampWrites<'_>>,
) -> w::RenderPass<'a> {
    let colors = [color.map(|v| w::RenderPassColorAttachment {
        view: v,
        depth_slice: None,
        resolve_target: None,
        ops: w::Operations {
            load: w::LoadOp::Clear(w::Color::BLACK),
            store: w::StoreOp::Store,
        },
    })];
    encoder.begin_render_pass(&w::RenderPassDescriptor {
        label: Some(label),
        color_attachments: if color.is_some() { &colors } else { &[] },
        depth_stencil_attachment: depth.map(|(v, store)| w::RenderPassDepthStencilAttachment {
            view: v,
            depth_ops: Some(w::Operations {
                load: w::LoadOp::Clear(1.),
                store,
            }),
            stencil_ops: None,
        }),
        timestamp_writes,
        ..Default::default()
    })
}

/// Copy `bytes` to the start of `target` through the belt. A frame's
/// uploads share one mapped allocation, and wgpu returns each chunk for
/// reuse only after its copy has completed. Empty uploads do nothing.
pub fn stage(
    belt: &mut w::util::StagingBelt,
    encoder: &mut w::CommandEncoder,
    target: &w::Buffer,
    bytes: &[u8],
) {
    if let Some(size) = w::BufferSize::new(bytes.len() as u64) {
        belt.write_buffer(encoder, target, 0, size)
            .copy_from_slice(bytes);
    }
}

/// A vertex buffer and the number of vertices to draw from it. A fixed
/// buffer is written once. A streamed buffer is rewritten each frame and
/// grows to the next power of two when the data outgrows it.
pub struct Geometry {
    buffer: w::Buffer,
    count: u32,
}
impl Geometry {
    pub fn buffer(&self) -> &w::Buffer {
        &self.buffer
    }
    /// Vertices written so far. Never more than the buffer holds.
    pub fn count(&self) -> u32 {
        self.count
    }
    pub fn new<V: Pod>(d: &w::Device, vertices: &impl AsRef<[V]>) -> Self {
        let vertices = vertices.as_ref();
        let buffer = d.create_buffer_init(&w::util::BufferInitDescriptor {
            label: Some("fixed geometry"),
            usage: w::BufferUsages::VERTEX,
            contents: bytemuck::cast_slice(vertices),
        });
        Self {
            buffer,
            count: vertices.len() as u32,
        }
    }
    pub fn dynamic(d: &w::Device, bytes: u64) -> Self {
        Self {
            buffer: d.create_buffer(&w::BufferDescriptor {
                label: Some("streamed geometry"),
                size: bytes,
                usage: w::BufferUsages::VERTEX | w::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            count: 0,
        }
    }
    pub fn stream<T: Pod>(
        &mut self,
        device: &w::Device,
        belt: &mut w::util::StagingBelt,
        encoder: &mut w::CommandEncoder,
        data: &[T],
    ) {
        let bytes = bytemuck::cast_slice(data);
        if bytes.len() as u64 > self.buffer.size() {
            *self = Self::dynamic(device, bytes.len().next_power_of_two() as u64);
        }
        stage(belt, encoder, &self.buffer, bytes);
        self.count = data.len() as u32;
    }
    pub fn draw(&self, pass: &mut w::RenderPass<'_>) {
        self.draw_first(pass, self.count);
    }
    /// Draw the first `count` vertices, for example only the shadow casters.
    pub fn draw_first(&self, pass: &mut w::RenderPass<'_>, count: u32) {
        if count > 0 {
            pass.set_vertex_buffer(0, self.buffer.slice(..));
            pass.draw(0..count, 0..1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_timed_device_requests_timestamp_queries() {
        let offered = w::Features::TIMESTAMP_QUERY | w::Features::DEPTH_CLIP_CONTROL;
        assert_eq!(features(offered, false), w::Features::empty());
        assert_eq!(features(offered, true), w::Features::TIMESTAMP_QUERY);
        assert_eq!(
            features(w::Features::DEPTH_CLIP_CONTROL, true),
            w::Features::empty()
        );
    }
}
