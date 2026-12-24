//! Measure memory through construction, viewport uploads, edits and undo.
//! See docs/TESTING_GUIDE.md for presets and hardware requirements.

use oxy_render::{RenderTarget, ViewSettings, ViewportRenderer};

#[path = "mesh_capacity/lifecycle.rs"]
mod lifecycle;

const SIZE: (u32, u32) = (1440, 900);
const USAGE: &str = "mesh_capacity [smoke|1m|10m|25m-quads|capacity-smoke|capacity-20m|325m|650m|900m|1b|human-lN[-preview]|project.oxb] (default: smoke)
Large presets can exhaust system or GPU memory. Start with smoke. Human levels range from 1 to 8 (4 to 8 with -preview).";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let arg = args.next();
    if args.next().is_some() {
        return Err(USAGE.into());
    }
    if matches!(arg.as_deref().and_then(|s| s.to_str()), Some("-h" | "--help")) {
        println!("{USAGE}");
        return Ok(());
    }
    let input = lifecycle::Input::parse(arg)?;

    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        ..Default::default()
    }))?;
    let info = adapter.get_info();
    println!(
        "Adapter: {} ({:?}, {:?}, {} {})",
        info.name, info.device_type, info.backend, info.driver, info.driver_info
    );
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("mesh capacity"),
        required_limits: adapter.limits(),
        required_features: adapter.features() & oxy_render::optional_features(),
        ..Default::default()
    }))?;
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let color = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("mesh capacity offscreen color"),
        size: wgpu::Extent3d { width: SIZE.0, height: SIZE.1, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let view = color.create_view(&Default::default());
    let rt = RenderTarget { view: &view, size: SIZE, viewport: [206.0, 70.0, 844.0, 800.0], clear: true };
    let settings = ViewSettings { ambient_occlusion: 0.0, cavity: 0.0, ..Default::default() };
    let renderer = ViewportRenderer::new(&device, &queue, format);
    lifecycle::run(input, &device, &queue, renderer, rt, settings)
}
