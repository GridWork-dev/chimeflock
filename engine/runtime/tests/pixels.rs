//! A committed rendered result for the GPU modules. A tiny HDR sheet with
//! three hot texels goes through the engine bloom, then a composite through
//! the `gpu` helpers into a `readback` target. The packed pixels are hashed.
//!
//! Covers: device connection, texture and target creation, shader and
//! pipeline building, bind groups, the clearing pass, all three bloom
//! passes with their kernels, and readback row unpadding. Does not cover:
//! the PNG writer (unit tested in readback), streamed geometry, timing,
//! the print pass or any client shader. An Apple M4 Pro
//! and an M5 Pro give the same hash. Another GPU may round the half floats
//! or filtering differently, so the hash is compared on those two only. The range checks
//! run everywhere.
#![cfg(target_os = "macos")]

use cf_runtime::{
    bloom::Bloom,
    gpu::{self, Metal, Program, begin, bindings, shader, texture},
    readback::Output,
};
use wgpu as w;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const WIDTH: u32 = 64;
const HEIGHT: u32 = 32;
/// The adapter names wgpu reports for the GPUs that render the pinned hash.
const PINNED_GPUS: [&str; 2] = ["Apple M4 Pro", "Apple M5 Pro"];

const COMPOSITE: &str = "
@group(0) @binding(0) var sheet: texture_2d<f32>;
@group(0) @binding(1) var glow: texture_2d<f32>;
@group(0) @binding(2) var tap: sampler;
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let p = vec2(f32((i << 1u) & 2u), f32(i & 2u)) * 2. - 1.;
    return vec4(p, 0., 1.);
}
@fragment fn fs(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    let uv = at.xy / vec2<f32>(textureDimensions(sheet));
    let base = textureLoad(sheet, vec2<i32>(at.xy), 0).rgb * 0.1;
    let c = base + textureSampleLevel(glow, tap, uv, 0.).rgb * 6.;
    return vec4(c / (1. + c), 1.);
}
";

/// Half floats for the few values the sheet uses. Anything else is NaN.
fn half(value: f32) -> u16 {
    const TABLE: [(f32, u16); 5] = [
        (0., 0),
        (0.25, 0x3400),
        (1., 0x3c00),
        (4., 0x4400),
        (8., 0x4800),
    ];
    TABLE
        .iter()
        .find(|(v, _)| *v == value)
        .map_or(0x7e00, |(_, bits)| *bits)
}

fn sheet() -> Vec<u16> {
    let mut texels = vec![0u16; (WIDTH * HEIGHT * 4) as usize];
    let mut put = |x: u32, y: u32, rgb: [f32; 3]| {
        let i = ((y * WIDTH + x) * 4) as usize;
        for (c, v) in rgb.into_iter().enumerate() {
            texels[i + c] = half(v);
        }
        texels[i + 3] = half(1.);
    };
    put(10, 8, [8., 4., 0.25]);
    put(40, 20, [0.25, 4., 8.]);
    put(57, 5, [4., 4., 4.]);
    for x in 0..WIDTH {
        put(x, 28, [1., 0.25, 0.25]);
    }
    texels
}

fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

fn render() -> Result<Vec<u8>> {
    render_sheet(WIDTH, HEIGHT, &sheet())
}

fn render_sheet(width: u32, height: u32, texels: &[u16]) -> Result<Vec<u8>> {
    let gpu = Metal::connect(&w::Instance::default(), None)?;
    let d = &gpu.device;
    let source = texture(
        d,
        "Pixel sheet",
        width,
        height,
        w::TextureFormat::Rgba16Float,
        w::TextureUsages::TEXTURE_BINDING | w::TextureUsages::COPY_DST,
    );
    gpu.queue.write_texture(
        source.as_image_copy(),
        bytemuck::cast_slice(texels),
        w::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(width * 8),
            rows_per_image: None,
        },
        source.size(),
    );
    let source = source.create_view(&Default::default());
    let bloom = Bloom::new(d, w::TextureFormat::Rgba16Float);
    let glow = bloom.bind(d, &source, [width, height]);
    let output = Output::new(&gpu, width, height);
    let module = shader(d, "Composite", COMPOSITE);
    let composite = gpu::pipeline(
        d,
        Program {
            shader: &module,
            vertex: "vs",
            fragment: Some("fs"),
            buffers: &[],
            format: cf_runtime::readback::FORMAT,
            blend: None,
            depth: None,
        },
    );
    let filter = d.create_sampler(&w::SamplerDescriptor {
        mag_filter: w::FilterMode::Linear,
        min_filter: w::FilterMode::Linear,
        ..Default::default()
    });
    let group = bindings(
        d,
        &composite,
        &[
            w::BindingResource::TextureView(&source),
            w::BindingResource::TextureView(glow.view()),
            w::BindingResource::Sampler(&filter),
        ],
    );
    let mut encoder = d.create_command_encoder(&Default::default());
    bloom.draw(&mut encoder, &glow, |_| None);
    {
        let mut pass = begin(&mut encoder, "Composite", Some(output.destination()), None);
        pass.set_pipeline(&composite);
        pass.set_bind_group(0, &group, &[]);
        pass.draw(0..3, 0..1);
    }
    gpu.queue.submit([encoder.finish()]);
    output.pixels(&gpu)
}

#[test]
fn a_tiny_sheet_blooms_and_reads_back_to_the_pinned_pixels() -> Result<()> {
    let pixels = render()?;
    assert_eq!(pixels.len(), (WIDTH * HEIGHT * 4) as usize);
    // The glow reaches well past each hot texel and fades with distance.
    let at = |x: u32, y: u32| pixels[((y * WIDTH + x) * 4) as usize..][..3].to_vec();
    assert!(at(10, 8)[0] > 150, "{:?}", at(10, 8));
    assert!(at(14, 8)[0] > 40, "{:?}", at(14, 8));
    assert!(at(40, 20)[2] > 150, "{:?}", at(40, 20));
    assert!(
        at(0, 0)[0] < at(14, 8)[0] && at(0, 0)[0] < 60,
        "{:?}",
        at(0, 0)
    );
    let hash = fnv1a(&pixels);
    let gpu = Metal::connect(&w::Instance::default(), None)?
        .adapter
        .get_info()
        .name;
    if PINNED_GPUS.contains(&gpu.as_str()) {
        assert_eq!(
            hash, 0x3812_5931_cead_5ab3,
            "pixel hash {hash:#018x}. Bloom, the GPU helpers or readback changed."
        );
    } else {
        println!("Pixel hash {hash:#018x} on {gpu} not compared. It is pinned on {PINNED_GPUS:?}.");
    }
    Ok(())
}

#[test]
fn a_source_under_four_pixels_still_gets_one_glow_texel() -> Result<()> {
    // Three by two: one hot texel. The glow is a single texel holding the
    // average of the whole source, so every output pixel lights evenly.
    let mut texels = vec![half(0.); 3 * 2 * 4];
    texels[..4].copy_from_slice(&[half(8.), half(8.), half(8.), half(1.)]);
    let pixels = render_sheet(3, 2, &texels)?;
    assert_eq!(pixels.len(), 3 * 2 * 4);
    let glow: Vec<u8> = pixels.chunks_exact(4).skip(1).map(|p| p[0]).collect();
    assert!(glow.iter().all(|&v| v > 20), "{pixels:?}");
    assert!(glow.windows(2).all(|p| p[0] == p[1]), "{pixels:?}");
    Ok(())
}
