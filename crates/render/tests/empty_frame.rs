use std::{sync::mpsc, time::Duration};

use futures_lite::future::block_on;
use my_world_render::{Frame, ViewportSize, render_void};

#[test]
fn void_replaces_existing_pixels_with_opaque_black() {
    assert_eq!(render_pixel(render_void), wgpu::Color::BLACK);
}

fn render_pixel(draw: impl FnOnce(Frame<'_>)) -> wgpu::Color {
    let instance =
        wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let adapter =
        block_on(instance.request_adapter(&Default::default())).expect("graphics adapter");
    let (device, queue) =
        block_on(adapter.request_device(&Default::default())).expect("graphics device");
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("Test target"),
        size: wgpu::Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::COPY_SRC
            | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    queue.write_texture(
        target.as_image_copy(),
        &[255, 0, 255, 255],
        wgpu::TexelCopyBufferLayout::default(),
        target.size(),
    );

    let view = target.create_view(&Default::default());
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("Pixel readback"),
        size: u64::from(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });

    let mut encoder = device.create_command_encoder(&Default::default());
    draw(Frame {
        device: &device,
        queue: &queue,
        encoder: &mut encoder,
        target: &view,
        format: target.format(),
        size: ViewportSize {
            width: 1,
            height: 1,
        },
    });
    encoder.copy_texture_to_buffer(
        target.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                bytes_per_row: Some(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT),
                ..Default::default()
            },
        },
        target.size(),
    );

    let submitted = queue.submit([encoder.finish()]);
    let (send, receive) = mpsc::channel();
    readback
        .slice(..)
        .map_async(wgpu::MapMode::Read, move |result| {
            let _ = send.send(result);
        });
    device
        .poll(wgpu::PollType::Wait {
            submission_index: Some(submitted),
            timeout: Some(Duration::from_secs(10)),
        })
        .expect("finish graphics work");
    receive
        .recv_timeout(Duration::from_secs(1))
        .expect("readback callback")
        .expect("map readback");

    let mapped = readback
        .slice(..)
        .get_mapped_range()
        .expect("read mapped pixels");
    let [red, green, blue, alpha]: [u8; 4] = mapped[..4].try_into().expect("one RGBA pixel");
    wgpu::Color {
        r: f64::from(red) / 255.0,
        g: f64::from(green) / 255.0,
        b: f64::from(blue) / 255.0,
        a: f64::from(alpha) / 255.0,
    }
}
