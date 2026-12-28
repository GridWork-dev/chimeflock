//! Offscreen frames read back to the CPU. The host renders into
//! [`Output::destination`], then reads tightly packed 8-bit RGBA rows and
//! can write them as a PNG. Nothing here needs a window.
use crate::gpu::{Metal, Result, texture};
use std::{fs::File, io::BufWriter, path::Path, sync::mpsc};
use wgpu as w;

/// The readback format: four 8-bit sRGB channels per pixel.
pub const FORMAT: w::TextureFormat = w::TextureFormat::Rgba8UnormSrgb;

/// A render target in [`FORMAT`] with a mapped copy buffer.
pub struct Output {
    texture: w::Texture,
    destination: w::TextureView,
    buffer: w::Buffer,
    /// Bytes per copied row, padded to wgpu's row alignment.
    row: u32,
}
impl Output {
    pub fn new(gpu: &Metal, width: u32, height: u32) -> Self {
        let texture = texture(
            &gpu.device,
            "Readback target",
            width,
            height,
            FORMAT,
            w::TextureUsages::COPY_SRC | w::TextureUsages::RENDER_ATTACHMENT,
        );
        let destination = texture.create_view(&Default::default());
        let row = padded_row(width);
        let buffer = gpu.device.create_buffer(&w::BufferDescriptor {
            label: Some("Readback"),
            size: u64::from(row) * u64::from(height),
            usage: w::BufferUsages::MAP_READ | w::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            texture,
            destination,
            buffer,
            row,
        }
    }

    /// The target texture, for its size.
    pub fn texture(&self) -> &w::Texture {
        &self.texture
    }
    /// Render into this view, then call [`pixels`](Self::pixels).
    pub fn destination(&self) -> &w::TextureView {
        &self.destination
    }

    /// Copy the target out after all submitted work, blocking until the
    /// device finishes. Rows come back top first without padding.
    pub fn pixels(&self, gpu: &Metal) -> Result<Vec<u8>> {
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        let layout = w::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(self.row),
            rows_per_image: None,
        };
        encoder.copy_texture_to_buffer(
            self.texture.as_image_copy(),
            w::TexelCopyBufferInfo {
                buffer: &self.buffer,
                layout,
            },
            self.texture.size(),
        );
        gpu.queue.submit([encoder.finish()]);
        let (tx, rx) = mpsc::channel();
        let slice = self.buffer.slice(..);
        slice.map_async(w::MapMode::Read, move |value| {
            let _ = tx.send(value);
        });
        gpu.device.poll(w::PollType::wait_indefinitely())?;
        rx.recv()??;
        let rgba = {
            let bytes = slice.get_mapped_range()?;
            unpad(&bytes, self.row, self.texture.width())
        };
        self.buffer.unmap();
        Ok(rgba)
    }
}

fn padded_row(width: u32) -> u32 {
    (width * 4).next_multiple_of(w::COPY_BYTES_PER_ROW_ALIGNMENT)
}

fn unpad(bytes: &[u8], row: u32, width: u32) -> Vec<u8> {
    let used = width as usize * 4;
    let mut rgba = Vec::with_capacity(bytes.len() / row.max(1) as usize * used);
    for line in bytes.chunks_exact(row as usize) {
        rgba.extend_from_slice(&line[..used]);
    }
    rgba
}

/// Write tightly packed 8-bit RGBA as a PNG with fast compression.
pub fn write_png(path: &Path, width: u32, height: u32, rgba: &[u8]) -> Result<()> {
    let mut encoder = png::Encoder::new(BufWriter::new(File::create(path)?), width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    encoder.write_header()?.write_image_data(rgba)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_are_padded_for_the_copy_and_unpadded_for_the_host() {
        assert_eq!(padded_row(1), 256);
        assert_eq!(padded_row(64), 256);
        assert_eq!(padded_row(65), 512);
        let (width, row) = (3, padded_row(3));
        let mut bytes = vec![0u8; 2 * row as usize];
        for (y, line) in bytes.chunks_exact_mut(row as usize).enumerate() {
            for (x, byte) in line.iter_mut().enumerate() {
                *byte = if x < 12 { (y * 12 + x) as u8 } else { 0xee };
            }
        }
        let rgba = unpad(&bytes, row, width);
        assert_eq!(rgba, (0..24).collect::<Vec<u8>>());
    }

    #[test]
    fn a_png_round_trips_its_pixels() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("cf-readback-{}", std::process::id()));
        std::fs::create_dir_all(&dir)?;
        let path = dir.join("frame.png");
        let rgba: Vec<u8> = (0..2 * 3 * 4).map(|i| (i * 11) as u8).collect();
        write_png(&path, 2, 3, &rgba)?;
        let mut reader =
            png::Decoder::new(std::io::BufReader::new(File::open(&path)?)).read_info()?;
        let mut back = vec![0; reader.output_buffer_size().ok_or("no size")?];
        let info = reader.next_frame(&mut back)?;
        std::fs::remove_file(&path)?;
        std::fs::remove_dir(&dir)?;
        assert_eq!((info.width, info.height), (2, 3));
        assert_eq!(&back[..info.buffer_size()], rgba.as_slice());
        Ok(())
    }
}
