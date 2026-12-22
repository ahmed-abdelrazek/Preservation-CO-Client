//! Client-only F12 capture. Conquer 0x46dec5 and graphic.dll 0x1000ac90.
use super::Renderer;
use std::{fs, io, path::Path, thread, time::SystemTime};
use wgpu::TextureFormat::*;

#[derive(Default)]
pub(super) struct State {
    pub(super) requested: bool,
    job: Option<thread::JoinHandle<io::Result<()>>>,
    error: Option<String>,
}

pub(super) struct Capture {
    pub(super) view: wgpu::TextureView,
    buffer: wgpu::Buffer,
    stride: u32,
}

fn layout(width: u32, height: u32) -> Option<(u32, u64)> {
    let stride = width
        .checked_mul(4)?
        .checked_next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT)?;
    let bytes = u64::from(stride) * u64::from(height);
    (1..=64 * 1024 * 1024)
        .contains(&bytes)
        .then_some((stride, bytes))
}

impl Renderer {
    pub fn request_screenshot(&mut self) {
        if self.screenshot.job.is_none() && self.screenshot.error.is_none() {
            self.screenshot.requested = true;
        }
    }

    pub fn screenshot_notice(&mut self) -> Option<String> {
        if let Some(error) = self.screenshot.error.take() {
            return Some(error);
        }
        if !self.screenshot.job.as_ref()?.is_finished() {
            return None;
        }
        match self.screenshot.job.take()?.join() {
            Ok(Ok(())) => Some("The screenshot has been saved to your Screenshot folder.".into()),
            Ok(Err(e)) => Some(format!("Screenshot failed: {e}")),
            Err(_) => Some("Screenshot failed.".into()),
        }
    }

    pub(super) fn begin_screenshot(&mut self) -> Option<Capture> {
        if self.warming || !std::mem::take(&mut self.screenshot.requested) {
            return None;
        }
        let c = &self.config;
        let Some((stride, size)) = layout(c.width, c.height) else {
            self.screenshot.error = Some("Screenshot is too large.".into());
            return None;
        };
        if !matches!(
            c.format,
            Bgra8Unorm | Bgra8UnormSrgb | Rgba8Unorm | Rgba8UnormSrgb
        ) {
            self.screenshot.error = Some("Unsupported screenshot format.".into());
            return None;
        }
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Screenshot"),
            size: wgpu::Extent3d {
                width: c.width,
                height: c.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: c.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Screenshot readback"),
            size,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Some(Capture {
            view: texture.create_view(&Default::default()),
            buffer,
            stride,
        })
    }

    pub(super) fn save_screenshot(&mut self, capture: Capture) {
        let device = self.device.clone();
        match thread::Builder::new()
            .name("screenshot".into())
            .spawn(move || capture.save(device))
        {
            Ok(job) => self.screenshot.job = Some(job),
            Err(e) => self.screenshot.error = Some(format!("Screenshot failed: {e}")),
        }
    }
}

impl Capture {
    pub(super) fn copy(&self, encoder: &mut wgpu::CommandEncoder) {
        let texture = self.view.texture();
        encoder.copy_texture_to_buffer(
            texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &self.buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(self.stride),
                    rows_per_image: None,
                },
            },
            texture.size(),
        );
    }

    fn save(self, device: wgpu::Device) -> io::Result<()> {
        let texture = self.view.texture();
        let (w, h) = (texture.width(), texture.height());
        let bgra = matches!(texture.format(), Bgra8Unorm | Bgra8UnormSrgb);
        let slice = self.buffer.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |status| {
            let _ = tx.send(status);
        });
        device
            .poll(wgpu::PollType::wait_indefinitely())
            .map_err(io::Error::other)?;
        rx.recv()
            .map_err(io::Error::other)?
            .map_err(io::Error::other)?;
        let bytes = slice.get_mapped_range().map_err(io::Error::other)?;
        let rgb = pixels(&bytes, w, self.stride, bgra);
        drop(bytes);
        let mut jpeg = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 95)
            .encode(&rgb, w, h, image::ExtendedColorType::Rgb8)
            .map_err(io::Error::other)?;
        let number = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u32;
        write_new(Path::new("ScreenShot"), number, &jpeg)
    }
}

fn pixels(bytes: &[u8], width: u32, stride: u32, bgra: bool) -> Vec<u8> {
    let mut rgb = Vec::with_capacity(bytes.len() / 4 * 3);
    for row in bytes.chunks_exact(stride as usize) {
        for p in row.as_chunks::<4>().0.iter().take(width as usize) {
            if bgra {
                rgb.extend_from_slice(&[p[2], p[1], p[0]]);
            } else {
                rgb.extend_from_slice(&p[..3]);
            }
        }
    }
    rgb
}

fn write_new(dir: &Path, number: u32, bytes: &[u8]) -> io::Result<()> {
    use io::Write;
    fs::create_dir_all(dir)?;
    for offset in 0..100 {
        let path = dir.join(format!("{}.jpg", number.wrapping_add(offset)));
        match fs::File::create_new(&path) {
            Ok(mut file) => {
                if let Err(e) = file.write_all(bytes) {
                    drop(file);
                    let _ = fs::remove_file(path);
                    return Err(e);
                }
                return Ok(());
            }
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(io::ErrorKind::AlreadyExists.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn capture_rows_exclude_padding_and_alpha() {
        assert_eq!(layout(65, 2), Some((512, 1024)));
        assert_eq!(layout(0, 1), None);
        assert_eq!(layout(u32::MAX, 1), None);
        assert_eq!(layout(8192, 8192), None);
        let rows = [1, 2, 3, 4, 99, 99, 99, 99, 5, 6, 7, 8, 99, 99, 99, 99];
        assert_eq!(pixels(&rows, 1, 8, true), [3, 2, 1, 7, 6, 5]);
        assert_eq!(pixels(&rows, 1, 8, false), [1, 2, 3, 5, 6, 7]);
    }
    #[test]
    fn repeated_capture_never_overwrites_a_previous_file() {
        let dir = std::env::temp_dir().join(format!(
            "capture-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&dir).unwrap();
        write_new(&dir, 42, b"one").unwrap();
        write_new(&dir, 42, b"two").unwrap();
        assert_eq!(fs::read(dir.join("42.jpg")).unwrap(), b"one");
        assert_eq!(fs::read(dir.join("43.jpg")).unwrap(), b"two");
        fs::remove_dir_all(dir).unwrap();
    }
}
