use std::{error::Error, sync::Arc};

use futures_lite::future::block_on;
use my_world_render::{Frame, Present, SurfaceRender, ViewportSize};
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
    window::{Window, WindowId},
};

pub fn run(draw: impl FnMut(Frame<'_>)) -> Result<(), Box<dyn Error>> {
    let mut app = Desktop {
        draw,
        session: None,
        error: None,
    };
    EventLoop::new()?.run_app(&mut app)?;
    app.error.map_or(Ok(()), Err)
}

struct Desktop<Draw> {
    draw: Draw,
    session: Option<Session>,
    error: Option<Box<dyn Error>>,
}

struct Session {
    window: Arc<Window>,
    renderer: SurfaceRender,
}

impl Session {
    fn open(event_loop: &ActiveEventLoop) -> Result<Self, Box<dyn Error>> {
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

impl<Draw> ApplicationHandler for Desktop<Draw>
where
    Draw: FnMut(Frame<'_>),
{
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.session.is_some() {
            return;
        }

        match Session::open(event_loop) {
            Ok(session) => {
                session.window.request_redraw();
                self.session = Some(session);
            }
            Err(error) => {
                self.error = Some(error);
                event_loop.exit();
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let Some(session) = self
            .session
            .as_mut()
            .filter(|session| session.window.id() == id)
        else {
            return;
        };

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                session.renderer.resize(ViewportSize {
                    width: size.width,
                    height: size.height,
                });
                session.window.request_redraw();
            }
            WindowEvent::Occluded(false) => session.window.request_redraw(),
            WindowEvent::RedrawRequested => {
                match session
                    .renderer
                    .present(|| session.window.pre_present_notify(), &mut self.draw)
                {
                    Ok(Present::Retry) => session.window.request_redraw(),
                    Ok(Present::Presented | Present::Hidden) => {}
                    Err(error) => {
                        self.error = Some(error.into());
                        event_loop.exit();
                    }
                }
            }
            _ => {}
        }
    }
}
