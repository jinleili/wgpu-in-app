use crate::examples::{Example, create_example};
use crate::wgpu_canvas::create_initial_example;
use app_surface::{AppSurface, IASDQContext, IOSViewObj};
use libc::c_void;

// 传给宿主的句柄只持有渲染所需的状态，UIView 指针留在主线程。
struct RenderCanvas {
    ctx: IASDQContext,
    example: Box<dyn Example>,
}

// C 指针不携带 Rust 的线程约束，在擦除类型前确保画布可以移交渲染线程。
const _: fn() = || {
    fn assert_send<T: Send>() {}
    assert_send::<RenderCanvas>();
};

/// # Safety
/// 宿主必须在 UIKit 主线程调用，提供有效的回调，并遵守 [`AppSurface::new`]
/// 的生命周期要求。跨线程移交返回的画布时必须同步。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn create_wgpu_canvas(ios_obj: IOSViewObj) -> *mut c_void {
    println!(
        "create_wgpu_canvas, maximum frames: {}",
        ios_obj.maximum_frames
    );
    crate::init_logger();

    // SAFETY: 宿主保证当前在主线程，且视图和图层在画布存活期间有效。
    let mut surface = unsafe { AppSurface::new(ios_obj) };
    let example = create_initial_example(&mut surface, 0);
    let canvas = RenderCanvas {
        ctx: surface.ctx,
        example,
    };
    Box::into_raw(Box::new(canvas)).cast()
}

/// 可在渲染线程绘制一帧。
///
/// # Safety
/// 必须独占访问 `create_wgpu_canvas` 返回的有效画布。与同一画布的绘制和切换
/// 操作须同步串行执行，禁止重入。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn enter_frame(obj: *mut c_void) {
    // SAFETY: 宿主保证画布有效且本次调用独占访问。
    let canvas = unsafe { &mut *obj.cast::<RenderCanvas>() };
    canvas.example.enter_frame(&canvas.ctx);
}

/// 可在渲染线程切换示例。
///
/// # Safety
/// 画布的有效性和独占访问要求与 [`enter_frame`] 相同。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn change_example(obj: *mut c_void, idx: i32) {
    // SAFETY: 宿主保证画布有效且本次调用独占访问。
    let canvas = unsafe { &mut *obj.cast::<RenderCanvas>() };
    canvas.example = create_example(&mut canvas.ctx, idx);
}
