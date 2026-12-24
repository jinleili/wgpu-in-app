use app_surface::IASDQContext;

mod boids;
mod cube;
mod hdr_image_view;
mod msaa_line;
mod point_gen;
mod shadow;
mod water;

// 原生平台的示例状态可移交渲染线程，Web 保留 wgpu 的单线程约束。
pub trait Example: wgpu::WasmNotSend {
    fn resize(&mut self, _ctx: &IASDQContext) {}
    fn enter_frame(&mut self, ctx: &IASDQContext);
}

pub fn create_example(ctx: &mut IASDQContext, index: i32) -> Box<dyn Example> {
    match index {
        0 => Box::new(boids::Boids::new(ctx)),
        1 => Box::new(msaa_line::MSAALine::new(ctx)),
        2 => Box::new(cube::Cube::new(ctx)),
        3 => Box::new(water::Water::new(ctx)),
        4 => Box::new(shadow::Shadow::new(ctx)),
        _ => Box::new(hdr_image_view::HDRImageView::new(ctx)),
    }
}
