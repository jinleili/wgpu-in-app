use crate::examples::{Example, create_example};
use app_surface::{AppSurface, SurfaceFrame};

pub struct WgpuCanvas {
    pub app_surface: AppSurface,
    example: Box<dyn Example>,
}

pub(crate) fn create_initial_example(surface: &mut AppSurface, index: i32) -> Box<dyn Example> {
    let example = create_example(&mut surface.ctx, index);
    if let Some(callback) = surface.callback_to_app {
        callback(0);
    }
    example
}

impl WgpuCanvas {
    pub fn new(mut app_surface: AppSurface, idx: i32) -> Self {
        let example = create_initial_example(&mut app_surface, idx);
        Self {
            app_surface,
            example,
        }
    }

    pub fn enter_frame(&mut self) {
        self.example.enter_frame(&self.app_surface.ctx);
    }

    pub fn resize(&mut self) {
        self.app_surface.resize_surface();
        self.example.resize(&self.app_surface.ctx);
    }

    pub fn change_example(&mut self, index: i32) {
        self.example = create_example(&mut self.app_surface.ctx, index);
    }
}
