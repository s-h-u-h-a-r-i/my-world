use std::{error::Error, io};

use wgpu::CurrentSurfaceTexture;

use crate::Frame;

pub enum Present {
    Presented,
    Retry,
    Hidden,
}

pub struct SurfaceRender {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    size: [u32; 2],
}

impl SurfaceRender {
    pub async fn new(
        target: impl Into<wgpu::SurfaceTarget<'static>>,
        size: [u32; 2],
    ) -> Result<Self, Box<dyn Error>> {
        let instance =
            wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
        let surface = instance.create_surface(target)?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await?;
        let (device, queue) = adapter.request_device(&Default::default()).await?;
        let config = surface
            .get_default_config(&adapter, size[0].max(1), size[1].max(1))
            .ok_or_else(|| io::Error::other("No supported window surface format"))?;

        let mut renderer = Self {
            surface,
            device,
            queue,
            config,
            size: [0, 0],
        };
        renderer.resize(size);
        Ok(renderer)
    }

    pub fn resize(&mut self, size: [u32; 2]) {
        if self.size == size {
            return;
        }

        self.size = size;
        if !size.contains(&0) {
            [self.config.width, self.config.height] = size;
            self.surface.configure(&self.device, &self.config);
        }
    }

    pub fn present(
        &mut self,
        before_present: impl FnOnce(),
        draw: impl FnOnce(Frame<'_>),
    ) -> io::Result<Present> {
        if self.size.contains(&0) {
            return Ok(Present::Hidden);
        }

        let (frame, suboptimal) = match self.surface.get_current_texture() {
            CurrentSurfaceTexture::Success(frame) => (frame, false),
            CurrentSurfaceTexture::Suboptimal(frame) => (frame, true),
            CurrentSurfaceTexture::Outdated => {
                self.surface.configure(&self.device, &self.config);
                return Ok(Present::Retry);
            }
            CurrentSurfaceTexture::Timeout => return Ok(Present::Retry),
            CurrentSurfaceTexture::Occluded => return Ok(Present::Hidden),
            CurrentSurfaceTexture::Lost => return Err(io::Error::other("Window surface lost")),
            CurrentSurfaceTexture::Validation => {
                return Err(io::Error::other("Window surface validation failed"));
            }
        };

        let view = frame.texture.create_view(&Default::default());
        let mut encoder = self.device.create_command_encoder(&Default::default());
        draw(Frame {
            device: &self.device,
            queue: &self.queue,
            encoder: &mut encoder,
            target: &view,
            format: self.config.format,
            size: self.size,
        });
        self.queue.submit([encoder.finish()]);
        before_present();
        self.queue.present(frame);

        if suboptimal {
            self.surface.configure(&self.device, &self.config);
        }

        Ok(Present::Presented)
    }
}
