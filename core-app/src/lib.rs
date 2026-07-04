use std::sync::Arc;
use winit::{application::ApplicationHandler, event_loop::EventLoop, window::Window};

pub struct App {
    pub title: String,
    pub window: Option<Arc<Window>>,
    pub on_ready: Option<Box<dyn FnOnce(Arc<Window>)>>,
}

impl App {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            window: None,
            on_ready: None,
        }
    }

    pub fn run(&mut self) -> Result<(), winit::error::EventLoopError> {
        let event_loop = EventLoop::new()?;
        event_loop.run_app(self)
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        let window = Arc::new(
            event_loop
                .create_window(winit::window::WindowAttributes::default().with_title(&self.title))
                .unwrap(),
        );

        self.window = Some(window.clone());

        if let Some(cb) = self.on_ready.take() {
            cb(window)
        }
    }

    fn window_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        _window_id: winit::window::WindowId,
        event: winit::event::WindowEvent,
    ) {
        match event {
            winit::event::WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            _ => {}
        }
    }
}
