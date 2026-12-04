mod surface;

pub use surface::{Present, SurfaceRender};

pub struct Frame<'a> {
    pub device: &'a wgpu::Device,
    pub queue: &'a wgpu::Queue,
    pub encoder: &'a mut wgpu::CommandEncoder,
    pub target: &'a wgpu::TextureView,
    pub format: wgpu::TextureFormat,
    pub size: [u32; 2],
}

impl Frame<'_> {
    pub fn begin_scene_pass<'pass>(
        &'pass mut self,
        depth: Option<wgpu::RenderPassDepthStencilAttachment<'pass>>,
    ) -> wgpu::RenderPass<'pass> {
        self.encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("My World scene"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: self.target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: depth,
            ..Default::default()
        })
    }
}

pub fn render_void(mut frame: Frame<'_>) {
    drop(frame.begin_scene_pass(None));
}
