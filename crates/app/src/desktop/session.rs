use std::{error::Error, sync::Arc};

use futures_lite::future::block_on;
use my_world_render::{SurfaceRender, ViewportSize};
use winit::{dpi::LogicalSize, event_loop::ActiveEventLoop, window::Window};

pub(super) struct Session {
    pub(super) window: Arc<Window>,
    pub(super) renderer: SurfaceRender,
}

impl Session {
    pub(super) fn open(event_loop: &ActiveEventLoop) -> Result<Self, Box<dyn Error>> {
        let window = Arc::new(
            event_loop.create_window(
                Window::default_attributes()
                    .with_title("MY World")
                    .with_inner_size(LogicalSize::new(960.0, 600.0)),
            )?,
        );
        let size = window.inner_size();
        let renderer = block_on(SurfaceRender::new(
            Arc::clone(&window),
            ViewportSize {
                width: size.width,
                height: size.height,
            },
        ))?;
        Ok(Self { window, renderer })
    }
}
