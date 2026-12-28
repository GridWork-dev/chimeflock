//! The print grid must sit on whole output pixels at any drawable size.
//!
//! One glyph fills every cell of a flat plate, so the printed page repeats
//! exactly one cell to the right and one cell down, apart from the faint
//! vignette and grain. A grid that is a pixel out anywhere tears strokes
//! inside letters and breaks the repeat. Screen derivatives of the page UV
//! drift by up to a pixel beyond about 3,000 px, which the small frames in
//! the client checks never reach.
#![cfg(target_os = "macos")]

use cf_runtime::{
    gpu::{Metal, begin, texture},
    print::{Alphabet, Press},
    readback::{FORMAT, Output},
};
use wgpu as w;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn flat(gpu: &Metal, pixel: [u16; 4]) -> w::TextureView {
    let image = texture(
        &gpu.device,
        "Flat plate",
        1,
        1,
        w::TextureFormat::Rgba16Float,
        w::TextureUsages::COPY_DST | w::TextureUsages::TEXTURE_BINDING,
    );
    gpu.queue.write_texture(
        image.as_image_copy(),
        bytemuck::cast_slice(&pixel),
        w::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(8),
            rows_per_image: None,
        },
        image.size(),
    );
    image.create_view(&Default::default())
}

/// Pixels whose red differs from the pixel one cell away by more than the
/// vignette and grain allow.
fn torn(page: &[u8], width: usize, height: usize, cell: [usize; 2]) -> usize {
    let red = |x: usize, y: usize| page[(y * width + x) * 4];
    let mut count = 0;
    for y in 0..height - cell[1] {
        for x in 0..width - cell[0] {
            let here = red(x, y);
            count += usize::from(
                here.abs_diff(red(x + cell[0], y)) > 8 || here.abs_diff(red(x, y + cell[1])) > 8,
            );
        }
    }
    count
}

#[test]
fn the_full_page_grid_stays_on_whole_pixels_at_large_sizes() -> Result<()> {
    // The derivative's error grows with the square of the width. The wide
    // strip reaches 8K without the cost of a full 8K page.
    for (width, height) in [(3840, 2160), (7680, 1080)] {
        page_repeats(width, height, [0, 0])?;
    }
    Ok(())
}

#[test]
fn an_offset_tile_uses_the_ninth_plate_and_its_own_size() -> Result<()> {
    page_repeats(3840, 1080, [103, 49])
}

fn page_repeats(width: u32, height: u32, offset: [u32; 2]) -> Result<()> {
    let gpu = Metal::connect(&w::Instance::default(), None)?;
    let fonts = std::path::Path::new("/System/Library/Fonts");
    let bytes = std::fs::read(fonts.join("Menlo.ttc"))
        .or_else(|_| std::fs::read(fonts.join("Monaco.ttf")))
        .or_else(|_| std::fs::read(fonts.join("Courier.ttc")))?;
    let face = ttf_parser::Face::parse(&bytes, 0)?;
    let letter = Alphabet {
        tone: [b"####"; 4],
        edges: b"####",
        fit: [1., 0., 0., 0.],
        scale: 1.,
        light: [1.; 4],
    };
    let blank = Alphabet {
        tone: [b"    "; 4],
        edges: b"    ",
        ..letter
    };
    let mut plates = [blank; 9];
    plates[8] = letter;
    let press = Press::new(&gpu.device, &gpu.queue, FORMAT, &face, plates)?;
    let page = press.bind(
        &gpu.device,
        // Half floats. RGB 0.625, material ID 8.
        &flat(&gpu, [0x3900, 0x3900, 0x3900, 0x4800]),
        &flat(&gpu, [0; 4]),
    );
    let [x, y] = offset;
    let output = Output::new(&gpu, width + x, height + y);
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    {
        let mut pass = begin(&mut encoder, "Print", Some(output.destination()), None);
        pass.set_viewport(x as f32, y as f32, width as f32, height as f32, 0., 1.);
        press.draw(&mut pass, &page, [width, height]);
    }
    gpu.queue.submit([encoder.finish()]);
    let pixels: Vec<u8> = output
        .pixels(&gpu)?
        .chunks_exact(((width + x) * 4) as usize)
        .skip(y as usize)
        .flat_map(|row| row[(x * 4) as usize..].iter().copied())
        .collect();
    assert_eq!(pixels.len(), (width * height * 4) as usize);
    // The shader's own cell: 82 rows to the page, 0.6 as wide as tall.
    let rows = (height as f32 / 82.).round().max(6.);
    let cell = [(rows * 0.6).round() as usize, rows as usize];
    // The plate must carry real strokes for the repeat to mean anything.
    let (dark, light) = pixels
        .chunks_exact(4)
        .fold((255, 0), |(lo, hi), p| (lo.min(p[0]), hi.max(p[0])));
    assert!(
        light - dark > 40,
        "flat {width}×{height} page has no strokes: {dark}–{light}"
    );
    let torn = torn(&pixels, width as usize, height as usize, cell);
    assert_eq!(
        torn, 0,
        "{torn} pixels break the {cell:?} pixel cell repeat at {width}×{height}"
    );
    Ok(())
}
